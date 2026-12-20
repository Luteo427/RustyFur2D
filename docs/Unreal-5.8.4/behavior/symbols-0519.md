# Записи 518001–519000

[По модулям](README.md) · [Предыдущий том](symbols-0518.md) · [Следующий том](symbols-0520.md)

<a id="sym-518001"></a>

## FCustomizableObjectInstanceDescriptor::RemoveLayerAt

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 3071 · function

```
void FCustomizableObjectInstanceDescriptor::RemoveLayerAt(const FName & ProjectorParamName,int32 RangeIndex)
```

AST · строки 3071–3093

```
3073 Объявляет — const FString ParamName = ProjectorParamName.ToString();
3074 Объявляет — const int32 NumLayers = NumProjectorLayers(ProjectorParamName);
3075 Вызывает check(RangeIndex >= 0 && RangeIndex < NumLayers)
3077 Если (!IsMultilayerProjector(ParamName))
3079   Завершает вызов без значения
3083 Вызывает SetFloatParameterSelectedOption(ParamName + NUM_LAYERS_PARAMETER_POSTFIX, NumLayers - 1)
3086 Вызывает RemoveValueFromProjectorRange(ParamName, RangeIndex)
3089 Вызывает RemoveValueFromIntRange(ParamName + IMAGE_PARAMETER_POSTFIX, RangeIndex)
3092 Вызывает RemoveValueFromFloatRange(ParamName + OPACITY_PARAMETER_POSTFIX, RangeIndex)
```

<a id="sym-518002"></a>

## FCustomizableObjectInstanceDescriptor::GetLayer

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 3096 · function

```
FMultilayerProjectorLayer FCustomizableObjectInstanceDescriptor::GetLayer(const FName & ProjectorParamName,int32 Index) const
```

AST · строки 3096–3108

```
3098 Объявляет — const FString ParamName = ProjectorParamName.ToString();
3100 Объявляет — FMultilayerProjectorLayer ProjectorLayer;
3102 Если (IsMultilayerProjector(ParamName))
3104   Вызывает ProjectorLayer.Read(*this, ParamName, Index)
3107 Возвращает ProjectorLayer
```

<a id="sym-518003"></a>

## FCustomizableObjectInstanceDescriptor::UpdateLayer

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceDescriptor.cpp, строка 3111 · function

```
void FCustomizableObjectInstanceDescriptor::UpdateLayer(const FName & ProjectorParamName,int32 Index,const FMultilayerProjectorLayer & Layer)
```

AST · строки 3111–3121

```
3113 Объявляет — const FString& ParamName = ProjectorParamName.ToString();
3115 Если (!IsMultilayerProjector(ParamName))
3117   Завершает вызов без значения
3120 Вызывает Layer.Write(*this, ParamName, Index)
```

<a id="sym-518004"></a>

## UCustomizableObjectInstanceUsagePrivate::Callbacks

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 15 · function

```
void UCustomizableObjectInstanceUsagePrivate::Callbacks()
```

AST · строки 15–18

```
17 Вызывает GetPublic()->UpdatedDelegate.ExecuteIfBound()
```

<a id="sym-518005"></a>

## UCustomizableObjectInstanceUsage::UCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 21 · function

```
UCustomizableObjectInstanceUsage::UCustomizableObjectInstanceUsage()
```

AST · строки 21–24

```
23 Записывает в Private значение CreateDefaultSubobject<UCustomizableObjectInstanceUsagePrivate>(FName("Private"))
```

<a id="sym-518006"></a>

## UCustomizableObjectInstanceUsage::PostDuplicate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 27 · function

```
void UCustomizableObjectInstanceUsage::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 27–35

```
29 Вызывает Super::PostDuplicate(bDuplicateForPIE)
31 Если (UsedCustomizableObjectInstance)
33   Вызывает UsedCustomizableObjectInstance->GetPrivate()->RegisterCustomizableObjectInstanceUsage(*this)
```

<a id="sym-518007"></a>

## UCustomizableObjectInstanceUsage::PostLoad

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 37 · function

```
void UCustomizableObjectInstanceUsage::PostLoad()
```

AST · строки 37–45

```
39 Вызывает Super::PostLoad()
41 Если (UsedCustomizableObjectInstance)
43   Вызывает UsedCustomizableObjectInstance->GetPrivate()->RegisterCustomizableObjectInstanceUsage(*this)
```

<a id="sym-518008"></a>

## UCustomizableObjectInstanceUsage::BeginDestroy

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 47 · function

```
void UCustomizableObjectInstanceUsage::BeginDestroy()
```

AST · строки 47–55

```
49 Если (UsedCustomizableObjectInstance)
51   Вызывает UsedCustomizableObjectInstance->GetPrivate()->UnregisterCustomizableObjectInstanceUsage(*this)
54 Вызывает Super::BeginDestroy()
```

<a id="sym-518009"></a>

## UCustomizableObjectInstanceUsage::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 58 · function

```
void UCustomizableObjectInstanceUsage::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 58–85

```
60 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
62 Если (PropertyChangedEvent.Property == nullptr)
64   Завершает вызов без значения
67 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectInstanceUsage, UsedCustomizableObjectInstance))
69   Объявляет — UCustomizableObjectInstance* Instance = UsedCustomizableObjectInstance;
70   Записывает в UsedCustomizableObjectInstance значение OldCustomizableObjectInstance.Get(true)
71   Вызывает SetCustomizableObjectInstance(Instance)
73 Иначе
73   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectInstanceUsage, UsedComponentName))
75     Вызывает SetComponentName(UsedComponentName)
77   Иначе
77     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectInstanceUsage, bUsedSkipSetReferenceSkeletalMesh))
79       Вызывает SetSkipSetReferenceSkeletalMesh(bUsedSkipSetReferenceSkeletalMesh)
81     Иначе
81       Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableObjectInstanceUsage, bUsedSkipSetSkeletalMeshOnAttach))
83         Вызывает SetSkipSetSkeletalMeshOnAttach(bUsedSkipSetSkeletalMeshOnAttach)
```

<a id="sym-518010"></a>

## UCustomizableObjectInstanceUsage::SetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 88 · function

```
void UCustomizableObjectInstanceUsage::SetCustomizableObjectInstance(UCustomizableObjectInstance * InCustomizableObjectInstance)
```

AST · строки 88–108

```
90 Если (UsedCustomizableObjectInstance != InCustomizableObjectInstance)
92   Если (UsedCustomizableObjectInstance)
94     Вызывает UsedCustomizableObjectInstance->GetPrivate()->UnregisterCustomizableObjectInstanceUsage(*this)
97   Записывает в UsedCustomizableObjectInstance значение InCustomizableObjectInstance
99   Если (IsValid(UsedCustomizableObjectInstance))
101     Вызывает UsedCustomizableObjectInstance->GetPrivate()->RegisterCustomizableObjectInstanceUsage(*this)
104   Ветка препроцессора — #if WITH_EDITOR
105     Записывает в OldCustomizableObjectInstance значение MakeWeakObjectPtr(UsedCustomizableObjectInstance)
```

<a id="sym-518011"></a>

## UCustomizableObjectInstanceUsage::GetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 111 · function

```
UCustomizableObjectInstance * UCustomizableObjectInstanceUsage::GetCustomizableObjectInstance() const
```

AST · строки 111–114

```
113 Возвращает UsedCustomizableObjectInstance
```

<a id="sym-518012"></a>

## UCustomizableObjectInstanceUsage::SetComponentName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 117 · function

```
void UCustomizableObjectInstanceUsage::SetComponentName(const FName & Name)
```

Выполняет присваивание UsedComponentName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в UsedComponentName значение Name
```

<a id="sym-518013"></a>

## UCustomizableObjectInstanceUsage::GetComponentName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 123 · function

```
FName UCustomizableObjectInstanceUsage::GetComponentName() const
```

AST · строки 123–126

```
125 Возвращает UsedComponentName
```

<a id="sym-518014"></a>

## UCustomizableObjectInstanceUsagePrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 129 · function

```
UCustomizableObjectInstanceUsage * UCustomizableObjectInstanceUsagePrivate::GetPublic()
```

AST · строки 129–135

```
131 Объявляет — UCustomizableObjectInstanceUsage* Public = StaticCast<UCustomizableObjectInstanceUsage*>(GetOuter());
132 Вызывает check(Public)
134 Возвращает Public
```

<a id="sym-518015"></a>

## UCustomizableObjectInstanceUsagePrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 138 · function

```
const UCustomizableObjectInstanceUsage * UCustomizableObjectInstanceUsagePrivate::GetPublic() const
```

AST · строки 138–144

```
140 Объявляет — UCustomizableObjectInstanceUsage* Public = StaticCast<UCustomizableObjectInstanceUsage*>(GetOuter());
141 Вызывает check(Public)
143 Возвращает Public
```

<a id="sym-518016"></a>

## UCustomizableObjectInstanceUsage::SetSkipSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 147 · function

```
void UCustomizableObjectInstanceUsage::SetSkipSetReferenceSkeletalMesh(bool bSkip)
```

Выполняет присваивание bUsedSkipSetReferenceSkeletalMesh из bSkip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в bUsedSkipSetReferenceSkeletalMesh значение bSkip
```

<a id="sym-518017"></a>

## UCustomizableObjectInstanceUsage::GetSkipSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 153 · function

```
bool UCustomizableObjectInstanceUsage::GetSkipSetReferenceSkeletalMesh() const
```

AST · строки 153–156

```
155 Возвращает bUsedSkipSetReferenceSkeletalMesh
```

<a id="sym-518018"></a>

## UCustomizableObjectInstanceUsage::SetSkipSetSkeletalMeshOnAttach

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 159 · function

```
void UCustomizableObjectInstanceUsage::SetSkipSetSkeletalMeshOnAttach(bool bSkip)
```

Выполняет присваивание bUsedSkipSetSkeletalMeshOnAttach из bSkip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в bUsedSkipSetSkeletalMeshOnAttach значение bSkip
```

<a id="sym-518019"></a>

## UCustomizableObjectInstanceUsage::AttachTo

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 165 · function

```
void UCustomizableObjectInstanceUsage::AttachTo(USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 165–182

```
167 Если (IsValid(SkeletalMeshComponent))
169   Записывает в UsedSkeletalMeshComponent значение SkeletalMeshComponent
170   Записывает в GetPrivate()->bIsNetModeDedicatedServer значение SkeletalMeshComponent->IsNetMode(NM_DedicatedServer)
172 Иначе
174   Записывает в UsedSkeletalMeshComponent значение nullptr
175   Записывает в GetPrivate()->bIsNetModeDedicatedServer значение false
178 Если (!bUsedSkipSetSkeletalMeshOnAttach)
180   Записывает в GetPrivate()->bPendingSetReferenceSkeletalMesh значение true
```

<a id="sym-518020"></a>

## UCustomizableObjectInstanceUsage::GetAttachParent

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 185 · function

```
USkeletalMeshComponent * UCustomizableObjectInstanceUsage::GetAttachParent() const
```

AST · строки 185–193

```
187 Если (UsedSkeletalMeshComponent.IsValid())
189   Возвращает UsedSkeletalMeshComponent.Get()
192 Возвращает nullptr
```

<a id="sym-518021"></a>

## UCustomizableObjectInstanceUsagePrivate::GetSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 196 · function

```
USkeletalMesh * UCustomizableObjectInstanceUsagePrivate::GetSkeletalMesh() const
```

AST · строки 196–201

```
198 Объявляет — UCustomizableObjectInstance* CustomizableObjectInstance = GetPublic()->GetCustomizableObjectInstance();
200 Возвращает CustomizableObjectInstance ? CustomizableObjectInstance->GetComponentMeshSkeletalMesh(GetPublic()->GetComponentName()) : nullptr
```

<a id="sym-518022"></a>

## UCustomizableObjectInstanceUsagePrivate::GetAttachedSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 204 · function

```
USkeletalMesh * UCustomizableObjectInstanceUsagePrivate::GetAttachedSkeletalMesh() const
```

AST · строки 204–214

```
206 Объявляет — USkeletalMeshComponent* Parent = Cast<USkeletalMeshComponent>(GetPublic()->GetAttachParent());
208 Если (Parent)
210   Возвращает Parent->GetSkeletalMeshAsset()
213 Возвращает nullptr
```

<a id="sym-518023"></a>

## UCustomizableObjectInstanceUsage::UpdateSkeletalMeshAsync

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 217 · function

```
void UCustomizableObjectInstanceUsage::UpdateSkeletalMeshAsync(bool bNeverSkipUpdate_DEPRECATED,bool bIgnoreCloseDist_DEPRECATED,bool bForceHighPriority)
```

AST · строки 217–223

```
219 Если (UsedCustomizableObjectInstance)
221   Вызывает UsedCustomizableObjectInstance->UpdateSkeletalMeshAsync(bIgnoreCloseDist_DEPRECATED, bForceHighPriority)
```

<a id="sym-518024"></a>

## UCustomizableObjectInstanceUsage::UpdateSkeletalMeshAsyncResult

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 226 · function

```
void UCustomizableObjectInstanceUsage::UpdateSkeletalMeshAsyncResult(FInstanceUpdateDelegate Callback,bool bIgnoreCloseDist_DEPRECATED,bool bForceHighPriority)
```

AST · строки 226–232

```
228 Если (UsedCustomizableObjectInstance)
230   Вызывает UsedCustomizableObjectInstance->UpdateSkeletalMeshAsyncResult(Callback, bIgnoreCloseDist_DEPRECATED, bForceHighPriority)
```

<a id="sym-518025"></a>

## UCustomizableObjectInstanceUsage::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 235 · function

```
UCustomizableObjectInstanceUsagePrivate * UCustomizableObjectInstanceUsage::GetPrivate()
```

AST · строки 235–238

```
237 Возвращает Private
```

<a id="sym-518026"></a>

## UCustomizableObjectInstanceUsage::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectInstanceUsage.cpp, строка 241 · function

```
const UCustomizableObjectInstanceUsagePrivate * UCustomizableObjectInstanceUsage::GetPrivate() const
```

AST · строки 241–244

```
243 Возвращает Private
```

<a id="sym-518027"></a>

## FCustomizableObjectMeshStreamIn::FCustomizableObjectMeshStreamIn

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 40 · function

```
FCustomizableObjectMeshStreamIn::FCustomizableObjectMeshStreamIn(const UCustomizableObjectSkeletalMesh * InMesh,EThreadType CreateResourcesThread)
```

AST · строки 40–54

```
42 Инициализирует — : FSkeletalMeshStreamIn(InMesh, CreateResourcesThread)
45 Вызывает check(InMesh->MeshContext)
47 Записывает в UpdateContext значение MakeShared<FMutableMeshUpdateContext>()
49 Записывает в UpdateContext->MeshContext значение InMesh->MeshContext
50 Записывает в UpdateContext->CurrentFirstLODIdx значение CurrentFirstLODIdx
51 Записывает в UpdateContext->PendingFirstLODIdx значение PendingFirstLODIdx
53 Вызывает PushTask(FContext(InMesh, TT_None), TT_Async, SRA_UPDATE_CALLBACK(DoInitiate), TT_None, nullptr)
```

<a id="sym-518028"></a>

## FCustomizableObjectMeshStreamIn::OnUpdateMeshFinished

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 57 · function

```
void FCustomizableObjectMeshStreamIn::OnUpdateMeshFinished()
```

AST с фрагментами · строки 57–74

```
59 Если (!IsCancelled())
61   Вызывает check(TaskSynchronization.GetValue() > 0)
64   Вызывает TaskSynchronization.Decrement()
68   Вызывает Tick(FSkeletalMeshUpdate::TT_None)
70 Иначе
72   Вызывает UpdateContext->LODs.Empty()
```

<a id="sym-518029"></a>

## FCustomizableObjectMeshStreamIn::Abort

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 77 · function

```
void FCustomizableObjectMeshStreamIn::Abort()
```

AST · строки 77–99

```
79 Если (!IsCancelled() && !IsCompleted())
81   Вызывает FSkeletalMeshStreamIn::Abort()
84   Вызывает TaskSynchronization.Set(0)
86   Если (MutableTaskId != FMutableTaskGraph::INVALID_ID && UCustomizableObjectSystem::IsCreated())
88     Если (UCustomizableObjectSystemPrivate* CustomizableObjectSystem = UCustomizableObjectSystem::GetInstance()->GetPrivate())
91       Вызывает CustomizableObjectSystem->MutableTaskGraph.CancelMutableThreadTaskLowPriority(MutableTaskId)
95 Иначе
97   Вызывает FSkeletalMeshStreamIn::Abort()
```

<a id="sym-518030"></a>

## FCustomizableObjectMeshStreamIn::DoInitiate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 102 · function

```
void FCustomizableObjectMeshStreamIn::DoInitiate(const FContext & Context)
```

AST с фрагментами · строки 102–112

```
104 Вызывает check(Context.CurrentThread == TT_Async)
106 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectMeshStreamIn::DoInitiate)
109 Вызывает RequestMeshUpdate(Context)
111 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(DoConvertResources), TT_Async, SRA_UPDATE_CALLBACK(DoCancel))
```

<a id="sym-518031"></a>

## FCustomizableObjectMeshStreamIn::DoConvertResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 115 · function

```
void FCustomizableObjectMeshStreamIn::DoConvertResources(const FContext & Context)
```

AST с фрагментами · строки 115–132

```
117 Вызывает check(Context.CurrentThread == TT_Async)
119 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectMeshStreamIn::DoConvertResources)
121 Объявляет — bool bMarkRenderStateDirty = false;
122 Вызывает ConvertMesh(Context, bMarkRenderStateDirty)
124 Если (bMarkRenderStateDirty)
126   Вызывает PushTask(Context, TT_GameThread, SRA_UPDATE_CALLBACK(MarkRenderStateDirty), (EThreadType)Context.CurrentThread, SRA_UPDATE_CALLBACK(DoCancel))
128 Иначе
130   Вызывает PushTask(Context, CreateResourcesThread, SRA_UPDATE_CALLBACK(DoCreateBuffers), static_cast<EThreadType>(Context.CurrentThread), SRA_UPDATE_CALLBACK(DoCancel))
```

<a id="sym-518032"></a>

## FCustomizableObjectMeshStreamIn::DoCreateBuffers

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 135 · function

```
void FCustomizableObjectMeshStreamIn::DoCreateBuffers(const FContext & Context)
```

AST с фрагментами · строки 135–148

```
137 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectMeshStreamIn::DoCreateBuffers)
139 Вызывает CreateBuffers(Context)
141 Вызывает check(!TaskSynchronization.GetValue())
145 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(DoFinishUpdate), TT_Render, SRA_UPDATE_CALLBACK(DoFinishUpdate))
```

<a id="sym-518033"></a>

## impl::Task_Mutable_UpdateMesh_End

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 153 · function

```
void impl::Task_Mutable_UpdateMesh_End(const TSharedPtr<FMutableMeshUpdateContext> & UpdateContext,TRefCountPtr<FCustomizableObjectMeshStreamIn> & StreamingTask)
```

AST · строки 153–165

```
155 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_UpdateMesh_End)
158 Объявляет — const bool bClearRoms = UCustomizableObjectSystem::ShouldClearWorkingMemoryOnUpdateEnd();
159 Объявляет — const bool bFreeCache = true;
160 Вызывает UpdateContext->MeshContext->System->EndUpdate(UpdateContext->MeshContext->LiveInstance, bClearRoms, bFreeCache)
162 Вызывает StreamingTask->OnUpdateMeshFinished()
164 Вызывает TRACE_END_REGION(UE_MUTABLE_UPDATE_MESH_REGION)
```

<a id="sym-518034"></a>

## impl::Task_Mutable_UpdateMesh_Loop

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 168 · function

```
void impl::Task_Mutable_UpdateMesh_Loop(const TSharedPtr<FMutableMeshUpdateContext> & UpdateContext,TRefCountPtr<FCustomizableObjectMeshStreamIn> & Task,int32 LODIndex)
```

AST · строки 168–195

```
173 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_UpdateMesh_Loop)
175 Если (Task->IsCancelled() || LODIndex == UpdateContext->CurrentFirstLODIdx + UpdateContext->AssetLODBias)
177   Вызывает Task_Mutable_UpdateMesh_End(UpdateContext, Task)
178   Завершает вызов без значения
181 Объявляет — const uint16 ExecutionOptions = UE::Mutable::Private::SkeletalMeshObjectOptionsPack(false, true, LODIndex);
182 Объявляет — UE::Tasks::TTask<UE::Mutable::Private::FGetSkeletalMeshResult> GetMeshTask = UpdateContext->MeshContext->System->GetSkeletalMesh({}, UpdateContext->MeshContext->LiveInstance, UpdateContext->MeshContext->SkeletalMeshId, ExecutionOptions);
184 Вызывает UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("Task_MutableGetMeshes_GetSkeletalMesh_Post"), [=]() mutable { const UE::Mutable::Private::FGetSkeletalMeshResult& Result = GetMeshTask.GetResult(); check(Result.MutableSkeletalMesh); UpdateContext->LODs[LODIndex] = Result.MutableSkeletalMesh->LODs[LODIndex]; Task_Mutable_UpdateMesh_Loop(UpdateContext, Task, LODIndex + 1); }, GetMeshTask, LowLevelTasks::ETaskPriority::Inherit))
```

<a id="sym-518035"></a>

## impl::Task_Mutable_UpdateMesh_Loop::__anondf5accbe0102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 185 · function

```
impl::Task_Mutable_UpdateMesh_Loop::__anondf5accbe0102()
```

Лямбда AST · строки 185–192

```
184 Захват лямбды — [=]
186 Объявляет — const UE::Mutable::Private::FGetSkeletalMeshResult& Result = GetMeshTask.GetResult();
187 Вызывает check(Result.MutableSkeletalMesh)
189 Записывает в UpdateContext->LODs[LODIndex] значение Result.MutableSkeletalMesh->LODs[LODIndex]
191 Вызывает Task_Mutable_UpdateMesh_Loop(UpdateContext, Task, LODIndex + 1)
```

<a id="sym-518036"></a>

## impl::Task_Mutable_UpdateMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 198 · function

```
void impl::Task_Mutable_UpdateMesh(const TSharedPtr<FMutableMeshUpdateContext> UpdateContext,TRefCountPtr<FCustomizableObjectMeshStreamIn> & Task)
```

AST · строки 198–232

```
200 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_UpdateMesh)
202 Если (Task->IsCancelled())
204   Завершает вызов без значения
207 Вызывает TRACE_BEGIN_REGION(UE_MUTABLE_UPDATE_MESH_REGION)
209 Объявляет — TSharedPtr<UE::Mutable::Private::FSystem> System = UpdateContext->MeshContext->System;
210 Объявляет — TSharedRef<UE::Mutable::Private::FLiveInstance> LiveInstance = UpdateContext->MeshContext->LiveInstance;
212 Ветка препроцессора — #if WITH_EDITOR
213   Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel, ESPMode::ThreadSafe> Model = LiveInstance->Model;
215   Если (!Model || !Model->IsValid())
217     Вызывает TRACE_END_REGION(UE_MUTABLE_UPDATE_MESH_REGION)
218     Вызывает Task->Abort()
219     Завершает вызов без значения
224 Если (!CVarRollbackReuseProgramCacheBetweenUpdates.GetValueOnAnyThread())
226   Вызывает LiveInstance->Cache->Clear(UE::Mutable::Private::FProgramCache::EClearFlags::Full)
229 Вызывает UpdateContext->LODs.SetNum(UpdateContext->CurrentFirstLODIdx + UpdateContext->AssetLODBias)
231 Вызывает Task_Mutable_UpdateMesh_Loop(UpdateContext, Task, UpdateContext->PendingFirstLODIdx + UpdateContext->AssetLODBias)
```

<a id="sym-518037"></a>

## FCustomizableObjectMeshStreamIn::RequestMeshUpdate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 237 · function

```
void FCustomizableObjectMeshStreamIn::RequestMeshUpdate(const FContext & Context)
```

AST с фрагментами · строки 237–297

```
239 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectMeshStreamIn::RequestMeshUpdate)
241 Объявляет — FSoftObjectPath Path(Cast<UCustomizableObjectSkeletalMesh>(Context.Mesh)->CustomizableObjectPathName);
242 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*Path.GetAssetName())
244 Если (IsCancelled())
246   Завершает вызов без значения
249 Если (!UCustomizableObjectSystem::IsActive())
251   Вызывает Abort()
252   Завершает вызов без значения
255 Вызывает check(UpdateContext.IsValid())
257 Ветка препроцессора — #if WITH_EDITOR
259   Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel> Model = UpdateContext->MeshContext->LiveInstance->Model;
260   Если (!Model || !Model->IsValid())
262     Вызывает Abort()
263     Завершает вызов без значения
267 Записывает в UpdateContext->AssetLODBias значение Context.AssetLODBias
269 Объявляет — UCustomizableObjectSystemPrivate* CustomizableObjectSystem = UCustomizableObjectSystem::GetInstance()->GetPrivate();
271 Вызывает TaskSynchronization.Increment()
273 Если (CVarEnableParallelUpdates.GetValueOnAnyThread())
275   Вызывает CustomizableObjectSystem->MutableTaskGraph.AddMeshStreamingTask( TEXT("Mutable_MeshUpdate"), [SharedUpdateContext = UpdateContext, RefThis = TRefCountPtr<FCustomizableObjectMeshStreamIn>(this)]() mutable { impl::Task_Mutable_UpdateMesh(SharedUpdateContext, RefThis); })
282 Иначе
284   Записывает в MutableTaskId значение CustomizableObjectSystem->MutableTaskGraph.AddMutableThreadTaskLowPriority( TEXT("Mutable_MeshUpdate"), [SharedUpdateContext = UpdateContext, RefThis = TRefCountPtr<FCustomizableObjectMeshStreamIn>(this)]() mutable { impl::Task_Mutable_UpdateMesh(SharedUpdateContext, RefThis); })
293 Если (IsCancelled() && TaskSynchronization.GetValue() > 0)
295   Вызывает TaskSynchronization.Set(0)
```

<a id="sym-518038"></a>

## FCustomizableObjectMeshStreamIn::RequestMeshUpdate::__anondf5accbe0202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 278 · function

```
FCustomizableObjectMeshStreamIn::RequestMeshUpdate::__anondf5accbe0202()
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [SharedUpdateContext = UpdateContext, RefThis = TRefCountPtr<FCustomizableObjectMeshStreamIn>(this)]
279 Вызывает impl::Task_Mutable_UpdateMesh(SharedUpdateContext, RefThis)
```

<a id="sym-518039"></a>

## FCustomizableObjectMeshStreamIn::RequestMeshUpdate::__anondf5accbe0302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 287 · function

```
FCustomizableObjectMeshStreamIn::RequestMeshUpdate::__anondf5accbe0302()
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [SharedUpdateContext = UpdateContext, RefThis = TRefCountPtr<FCustomizableObjectMeshStreamIn>(this)]
288 Вызывает impl::Task_Mutable_UpdateMesh(SharedUpdateContext, RefThis)
```

<a id="sym-518040"></a>

## FCustomizableObjectMeshStreamIn::ConvertMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 300 · function

```
void FCustomizableObjectMeshStreamIn::ConvertMesh(const FContext & Context,bool & bOutMarkRenderStateDirty)
```

AST · строки 300–395

```
302 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectMeshStreamIn::ConvertMesh)
304 Вызывает check(!TaskSynchronization.GetValue())
306 Объявляет — const UCustomizableObjectSkeletalMesh* Mesh = Cast<UCustomizableObjectSkeletalMesh>(Context.Mesh);
307 Объявляет — FSkeletalMeshRenderData* RenderData = Context.RenderData;
308 Если (IsCancelled() || !Mesh || !RenderData)
310   Завершает вызов без значения
313 Цикл — for (int32 LODIndex = PendingFirstLODIdx; LODIndex < CurrentFirstLODIdx; ++LODIndex)
315   Объявляет — const int32 LODIndexAbsolute = LODIndex + Context.AssetLODBias;
317   Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FLOD> LOD = UpdateContext->LODs[LODIndexAbsolute];
319   Если (!LOD || LOD->Meshes.IsEmpty())
322     Вызывает Abort()
323     Завершает вызов без значения
326   Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMesh> MutableMesh = LOD->Meshes[0];
328   Если (!MutableMesh || MutableMesh->GetVertexCount() == 0 || MutableMesh->GetSurfaceCount() == 0 || MutableMesh->GetVertexBuffers().IsDescriptor())
330     Вызывает check(false)
331     Вызывает Abort()
332     Завершает вызов без значения
336   Объявляет — const bool bNeedsCPUAccess = Mesh->NeedCPUData(LODIndexAbsolute);
337   Объявляет — const bool bGenerateCPUMorphTargetsIfNeeded = bEnableCPUMorphTargetStreaming;
339   Объявляет — FSkeletalMeshLODRenderData& LODResource = *Context.LODResourcesView[LODIndex];
341   Объявляет — TOptional<TConstArrayView<int32>> RenderToMutableSectionIndexMap;
343   Объявляет — TArray<int32, TInlineAllocator<16>> RenderToMutableSectionIndexMapStorage;
344   Если (LODResource.RenderSections.Num() != MutableMesh->Surfaces.Num())
346     Объявляет — const int32 NumRenderSections = LODResource.RenderSections.Num();
347     Вызывает RenderToMutableSectionIndexMapStorage.Init(INDEX_NONE, NumRenderSections)
349     Объявляет — TArray<uint32>& SurfaceIDs = UpdateContext->MeshContext->SurfaceIDs[LODIndexAbsolute];
351     Вызывает check(SurfaceIDs.Num() == NumRenderSections)
352     Цикл — for (int32 SectionIndex = 0; SectionIndex < NumRenderSections; ++SectionIndex)
354       Объявляет — const int32 SurfaceID = SurfaceIDs[SectionIndex];
356       Записывает в RenderToMutableSectionIndexMapStorage[SectionIndex] значение MutableMesh->Surfaces.IndexOfByPredicate( [SurfaceID](const UE::Mutable::Private::FMeshSurface& Surface) { return Surface.Id == SurfaceID; })
363     Вызывает RenderToMutableSectionIndexMap.Emplace(RenderToMutableSectionIndexMapStorage)
366   Вызывает UnrealConversionUtils::CopyMutableVertexBuffers(LODResource, MutableMesh.Get(), bNeedsCPUAccess, true)
368   Объявляет — bool bLODRenderSectionsModified = false;
369   Если (!UnrealConversionUtils::CopyMutableIndexBuffers(LODResource, MutableMesh.Get(), bLODRenderSectionsModified, RenderToMutableSectionIndexMap))
371     Вызывает Abort()
372     Завершает вызов без значения
375   Если (bLODRenderSectionsModified)
377     Вызывает check(LODIndexAbsolute >= 0 && LODIndexAbsolute < MAX_MESH_LOD_COUNT)
378     Вызывает UpdateContext->MeshContext->AddPendingRenderStateDirtyLODs(1u << LODIndexAbsolute)
383   Обновляет bOutMarkRenderStateDirty операцией |= с UpdateContext->MeshContext->HasPendingRenderStateDirtyLODs()
385   Вызывает UnrealConversionUtils::CopyMutableSkinWeightProfilesBuffers(LODResource, *const_cast<UCustomizableObjectSkeletalMesh*>(Mesh), LODIndexAbsolute, MutableMesh.Get())
386   Вызывает UnrealConversionUtils::MorphTargetVertexInfoBuffers(LODResource, *Mesh, *MutableMesh.Get(), LODIndexAbsolute, bGenerateCPUMorphTargetsIfNeeded, RenderToMutableSectionIndexMap)
387   Вызывает UnrealConversionUtils::ClothVertexBuffers(LODResource, *MutableMesh.Get(), RenderToMutableSectionIndexMap)
389   Вызывает UnrealConversionUtils::UpdateSkeletalMeshLODRenderDataBuffersSize(LODResource)
394 Вызывает UpdateContext->LODs.Empty()
```

<a id="sym-518041"></a>

## FCustomizableObjectMeshStreamIn::ConvertMesh::__anondf5accbe0402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 358 · function

```
FCustomizableObjectMeshStreamIn::ConvertMesh::__anondf5accbe0402(const UE::Mutable::Private::FMeshSurface& Surface)
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [SurfaceID]
359 Возвращает Surface.Id == SurfaceID
```

<a id="sym-518042"></a>

## FCustomizableObjectMeshStreamIn::MarkRenderStateDirty

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.cpp, строка 398 · function

```
void FCustomizableObjectMeshStreamIn::MarkRenderStateDirty(const FContext & Context)
```

AST · строки 398–433

```
400 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectMeshStreamIn::ModifyRenderData)
402 Вызывает check(Context.CurrentThread == TT_GameThread)
404 Объявляет — const USkeletalMesh* Mesh = Context.Mesh;
405 Объявляет — FSkeletalMeshRenderData* RenderData = Context.RenderData;
407 Если (!IsCancelled() && Mesh && RenderData)
409   Объявляет — TArray<const IPrimitiveComponent*> Components;
410   Вызывает IStreamingManager::Get().GetRenderAssetStreamingManager().GetAssetComponents(Mesh, Components)
412   Перебор — for (const IPrimitiveComponent* ConstComponent : Components)
414     Объявляет — IPrimitiveComponent* Component = const_cast<IPrimitiveComponent*>(ConstComponent);
415     Вызывает Component->MarkRenderStateDirty()
421   Если (!Components.IsEmpty())
423     Вызывает UpdateContext->MeshContext->ClearPendingRenderStateDirtyLODs()
426 Иначе
429   Вызывает Abort()
432 Вызывает PushTask(Context, CreateResourcesThread, SRA_UPDATE_CALLBACK(DoCreateBuffers), (EThreadType)TT_Async, SRA_UPDATE_CALLBACK(DoCancel))
```

<a id="sym-518043"></a>

## FCustomizableObjectMeshStreamIn::FCustomizableObjectMeshStreamIn

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.h, строка 57 · prototype

```
FCustomizableObjectMeshStreamIn::FCustomizableObjectMeshStreamIn(const UCustomizableObjectSkeletalMesh * InMesh,EThreadType CreateResourcesThread)
```

[Разбор связанной реализации](symbols-0519.md#sym-518027)

<a id="sym-518044"></a>

## FCustomizableObjectMeshStreamIn::OnUpdateMeshFinished

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.h, строка 61 · prototype

```
void FCustomizableObjectMeshStreamIn::OnUpdateMeshFinished()
```

[Разбор связанной реализации](symbols-0519.md#sym-518028)

<a id="sym-518045"></a>

## FCustomizableObjectMeshStreamIn::Abort

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.h, строка 64 · prototype

```
void FCustomizableObjectMeshStreamIn::Abort()
```

[Разбор связанной реализации](symbols-0519.md#sym-518029)

Комментарий исходника

```
Decrement TaskSynchronization counter and cancel pending low-priority tasks.
```

<a id="sym-518046"></a>

## FCustomizableObjectMeshStreamIn::DoInitiate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.h, строка 68 · prototype

```
void FCustomizableObjectMeshStreamIn::DoInitiate(const FContext & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518030)

<a id="sym-518047"></a>

## FCustomizableObjectMeshStreamIn::DoConvertResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.h, строка 70 · prototype

```
void FCustomizableObjectMeshStreamIn::DoConvertResources(const FContext & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518031)

<a id="sym-518048"></a>

## FCustomizableObjectMeshStreamIn::DoCreateBuffers

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.h, строка 72 · prototype

```
void FCustomizableObjectMeshStreamIn::DoCreateBuffers(const FContext & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518032)

<a id="sym-518049"></a>

## FCustomizableObjectMeshStreamIn::RequestMeshUpdate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.h, строка 75 · prototype

```
void FCustomizableObjectMeshStreamIn::RequestMeshUpdate(const FContext & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518037)

Комментарий исходника

```
Creates a MeshUpdate task to generate the meshes for the LODs to stream in.
```

<a id="sym-518050"></a>

## FCustomizableObjectMeshStreamIn::ConvertMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.h, строка 78 · prototype

```
void FCustomizableObjectMeshStreamIn::ConvertMesh(const FContext & Context,bool & bOutMarkRenderStateDirty)
```

[Разбор связанной реализации](symbols-0519.md#sym-518040)

Комментарий исходника

```
Converts from UE::Mutable::Private::FMesh to FSkeletalMeshLODRenderData.
```

<a id="sym-518051"></a>

## FCustomizableObjectMeshStreamIn::MarkRenderStateDirty

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMeshUpdate.h, строка 80 · prototype

```
void FCustomizableObjectMeshStreamIn::MarkRenderStateDirty(const FContext & Context)
```

[Разбор связанной реализации](symbols-0519.md#sym-518042)

<a id="sym-518052"></a>

## MutableTextureUsesOfflineProcessedData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 23 · prototype

```
bool MutableTextureUsesOfflineProcessedData()
```

Реализация для этой записи пока не установлена.

<a id="sym-518053"></a>

## UMutableTextureMipDataProviderFactory::ShouldAllowPlatformTiling

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 24 · function

```
bool UMutableTextureMipDataProviderFactory::ShouldAllowPlatformTiling(const UTexture * Owner) const
```

Возвращает результат MutableTextureUsesOfflineProcessedData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MutableTextureUsesOfflineProcessedData()
```

<a id="sym-518054"></a>

## UMutableTextureMipDataProviderFactory::UMutableTextureMipDataProviderFactory

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 29 · function

```
UMutableTextureMipDataProviderFactory::UMutableTextureMipDataProviderFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–33

```
30 Инициализирует — : Super(ObjectInitializer)
31 Пустое тело функции.
```

<a id="sym-518055"></a>

## FMutableTextureMipDataProvider::FMutableTextureMipDataProvider

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 43 · function

```
FMutableTextureMipDataProvider::FMutableTextureMipDataProvider(const UTexture * Texture,UCustomizableObjectInstance * InCustomizableObjectInstance,const FMutableImageReference & InImageRef)
```

AST · строки 43–48

```
44 Инициализирует — : FTextureMipDataProvider(Texture, ETickState::Init, ETickThread::Async), CustomizableObjectInstance(InCustomizableObjectInstance), ImageRef(InImageRef)
47 Вызывает check(ImageRef.ImageID)
```

<a id="sym-518056"></a>

## FMutableTextureMipDataProvider::PrintWarningAndAdvanceToCleanup

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 51 · function

```
void FMutableTextureMipDataProvider::PrintWarningAndAdvanceToCleanup()
```

AST · строки 51–55

```
53 Вызывает UE_LOGF(LogMutable, Warning, "Tried to update a mip from a Customizable Object being compiled, cancelling mip update.")
54 Вызывает AdvanceTo(ETickState::CleanUp, ETickThread::Async)
```

<a id="sym-518057"></a>

## FMutableTextureMipDataProvider::Init

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 58 · function

```
void FMutableTextureMipDataProvider::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 58–72

```
60 Ветка препроцессора — #if WITH_EDITOR
61   Вызывает check(Context.Texture->HasPendingInitOrStreaming())
62   Вызывает check(CustomizableObjectInstance->GetCustomizableObject())
63   Если (CustomizableObjectInstance->GetCustomizableObject()->GetPrivate()->IsLocked())
65     Вызывает PrintWarningAndAdvanceToCleanup()
67     Завершает вызов без значения
71 Вызывает AdvanceTo(ETickState::GetMips, ETickThread::Async)
```

<a id="sym-518058"></a>

## Impl::Task_Mutable_UpdateImage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 77 · function

```
void Impl::Task_Mutable_UpdateImage(TSharedPtr<FMutableImageOperationData> OperationData)
```

AST с фрагментами · строки 77–232

```
79 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_UpdateImage)
81 Если (OperationData->bIsCancelled)
83   Завершает вызов без значения
86 Объявляет — const double StartTime = FPlatformTime::Seconds();
88 Если (FLogBenchmarkUtil::IsBenchmarkingReportingEnabled())
91   Записывает в OperationData->ImageUpdateStartBytes значение UE::Mutable::Private::FGlobalMemoryCounter::GetAbsoluteCounter()
92   Вызывает UE::Mutable::Private::FGlobalMemoryCounter::Zero()
99 Вызывает check(OperationData.IsValid())
100 Вызывает check(OperationData->UpdateContext->System)
101 Вызывает check(OperationData->UpdateContext->LiveInstance->Model)
102 Вызывает check(OperationData->UpdateContext->LiveInstance->Parameters)
104 Если (!OperationData.IsValid())
106   Завершает вызов без значения
109 Вызывает TRACE_BEGIN_REGION(UE_MUTABLE_MIPDATA_PROVIDER_UPDATE_IMAGE_REGION)
111 Объявляет — const TSharedRef<UE::Mutable::Private::FLiveInstance> LiveInstance = OperationData->UpdateContext->LiveInstance;
113 Объявляет — TSharedPtr<UE::Mutable::Private::FSystem> System = OperationData->UpdateContext->System;
114 Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel, ESPMode::ThreadSafe> Model = LiveInstance->Model;
116 Объявляет — auto EndUpdateImage = [](TSharedPtr<FMutableImageOperationData>& OperationData) { // The request could be canceled in parallel from CancelAsyncTasks and its value be changed // between reading it and actually running Decrement() and RescheduleCallback(), so lock FScopeLock Lock(&OperationData->CounterTaskLock); if (!OperationData->bIsCancelled) { // Make the FMutableTextureMipDataProvider continue OperationData->Counter->Decrement(); check(OperationData->Counter->GetValue() == 0); OperationData->RescheduleCallback(); } TRACE_END_REGION(UE_MUTABLE_MIPDATA_PROVIDER_UPDATE_IMAGE_REGION); };
133 Ветка препроцессора — #if WITH_EDITOR
135   Если (!(Model && Model->IsValid()))
137     Вызывает EndUpdateImage(OperationData)
138     Завершает вызов без значения
142 Объявляет — const FMutableImageReference& ImageRef = OperationData->RequestedImage;
144 Объявляет — UE::Tasks::TTask<UE::Mutable::Private::FGetImageResult> GetImageTask = System->GetImage({}, LiveInstance, ImageRef.ImageID, ImageRef.BaseMip + OperationData->MipsToSkip);
146 Вызывает UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("MipDataProvider_EndUpdateImagesTask"), [System, OperationData, StartTime, GetImageTask, EndUpdateImage]() mutable { check(GetImageTask.IsCompleted()); const UE::Mutable::Private::FGetImageResult Result = GetImageTask.GetResult(); UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FImage> ResultImage = Result.MutableImage; check(ResultImage); const int32 FullMipCount = ResultImage->GetMipmapCount(ResultImage->GetSizeX(), ResultImage->GetSizeY()); const int32 RealMipCount = ResultImage->GetLODCount(); // Did we fail to generate the entire mipchain (if we have mips at all)? if (bool bForceMipChain = (RealMipCount != 1) && (RealMipCount != FullMipCount)) { MUTABLE_CPUPROFILER_SCOPE(GetImage_MipFix); UE_LOGF(LogMutable, Warning, "Mutable generated an incomplete mip chain for image."); // Force the right number of mips. The missing data will be black. UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> NewImage = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>(ResultImage->GetSizeX(), ResultImage->GetSizeY(), FullMipCount, ResultImage->GetFormat(), UE::Mutable::Private::EInitializationType::Black); // Formats with BytesPerBlock == 0 will not allocate memory. This type of images are not expected here. check(!NewImage->DataStorage.IsEmpty()); for (int32 L = 0; L < RealMipCount; ++L) { TArrayView<uint8> DestView = NewImage->DataStorage.GetLOD(L); TArrayView<const uint8> SrcView = ResultImage->DataStorage.GetLOD(L); check(DestView.Num() == SrcView.Num()); FMemory::Memcpy(DestView.GetData(), SrcView.GetData(), DestView.Num()); } ResultImage = NewImage; } OperationData->Result = ResultImage; // End update { MUTABLE_CPUPROFILER_SCOPE(EndUpdate); const bool bClearRoms = UCustomizableObjectSystem::ShouldClearWorkingMemoryOnUpdateEnd(); const bool bFreeCache = true; System->EndUpdate(OperationData->UpdateContext->LiveInstance, bClearRoms, bFreeCache); } if (FLogBenchmarkUtil::IsBenchmarkingReportingEnabled()) { double Time = FPlatformTime::Seconds() - StartTime; // Report the peak memory used by the operation const int64 PeakMemory = UE::Mutable::Private::FGlobalMemoryCounter::GetPeak(); // Report the peak memory used during the operation (operation + baseline) const int64 RealMemoryPeak = PeakMemory + OperationData->ImageUpdateStartBytes; const FString& CustomizableObjectPathName = OperationData->UpdateContext->CustomizableObjectPathName; const FString& InstancePathName = OperationData->UpdateContext->InstancePathName; const FString& Descriptor = OperationData->UpdateContext->CapturedDescriptor; const bool bDidLevelBeginPlay = OperationData->UpdateContext->bLevelBegunPlay; ExecuteOnGameThread(UE_SOURCE_LOCATION, [CustomizableObjectPathName, InstancePathName, bDidLevelBeginPlay, Time, PeakMemory, RealMemoryPeak, Descriptor ] { if (!UCustomizableObjectSystem::IsCreated()) // We are shutting down { return; } UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance(); if (!System) { return; } System->GetPrivate()->LogBenchmarkUtil.FinishUpdateImage(CustomizableObjectPathName, InstancePathName, Descriptor, bDidLevelBeginPlay, Time, PeakMemory, RealMemoryPeak); }); } EndUpdateImage(OperationData); }, UE::Tasks::Prerequisites(GetImageTask), UE::Tasks::ETaskPriority::Inherit, UE::Tasks::EExtendedTaskPriority::Inline))
```

<a id="sym-518059"></a>

## Impl::Task_Mutable_UpdateImage::__anon8a9503390102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 117 · function

```
Impl::Task_Mutable_UpdateImage::__anon8a9503390102(TSharedPtr<FMutableImageOperationData>& OperationData)
```

Лямбда AST · строки 117–131

```
116 Захват лямбды — []
120 Объявляет — FScopeLock Lock(&OperationData->CounterTaskLock);
121 Если (!OperationData->bIsCancelled)
124   Вызывает OperationData->Counter->Decrement()
125   Вызывает check(OperationData->Counter->GetValue() == 0)
127   Вызывает OperationData->RescheduleCallback()
130 Вызывает TRACE_END_REGION(UE_MUTABLE_MIPDATA_PROVIDER_UPDATE_IMAGE_REGION)
```

<a id="sym-518060"></a>

## Impl::Task_Mutable_UpdateImage::__anon8a9503390202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 148 · function

```
Impl::Task_Mutable_UpdateImage::__anon8a9503390202()
```

Лямбда AST · строки 148–228

```
147 Захват лямбды — [System, OperationData, StartTime, GetImageTask, EndUpdateImage]
149 Вызывает check(GetImageTask.IsCompleted())
151 Объявляет — const UE::Mutable::Private::FGetImageResult Result = GetImageTask.GetResult();
153 Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FImage> ResultImage = Result.MutableImage;
154 Вызывает check(ResultImage)
156 Объявляет — const int32 FullMipCount = ResultImage->GetMipmapCount(ResultImage->GetSizeX(), ResultImage->GetSizeY());
157 Объявляет — const int32 RealMipCount = ResultImage->GetLODCount();
160 Если (bool bForceMipChain = (RealMipCount != 1) && (RealMipCount != FullMipCount))
162   Вызывает MUTABLE_CPUPROFILER_SCOPE(GetImage_MipFix)
164   Вызывает UE_LOGF(LogMutable, Warning, "Mutable generated an incomplete mip chain for image.")
167   Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> NewImage = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>(ResultImage->GetSizeX(), ResultImage->GetSizeY(), FullMipCount, ResultImage->GetFormat(), UE::Mutable::Private::EInitializationType::Black);
171   Вызывает check(!NewImage->DataStorage.IsEmpty())
173   Цикл — for (int32 L = 0; L < RealMipCount; ++L)
175     Объявляет — TArrayView<uint8> DestView = NewImage->DataStorage.GetLOD(L);
176     Объявляет — TArrayView<const uint8> SrcView = ResultImage->DataStorage.GetLOD(L);
178     Вызывает check(DestView.Num() == SrcView.Num())
179     Вызывает FMemory::Memcpy(DestView.GetData(), SrcView.GetData(), DestView.Num())
182   Записывает в ResultImage значение NewImage
185 Записывает в OperationData->Result значение ResultImage
189 Вызывает MUTABLE_CPUPROFILER_SCOPE(EndUpdate)
190 Объявляет — const bool bClearRoms = UCustomizableObjectSystem::ShouldClearWorkingMemoryOnUpdateEnd();
191 Объявляет — const bool bFreeCache = true;
192 Вызывает System->EndUpdate(OperationData->UpdateContext->LiveInstance, bClearRoms, bFreeCache)
195 Если (FLogBenchmarkUtil::IsBenchmarkingReportingEnabled())
197   Объявляет — double Time = FPlatformTime::Seconds() - StartTime;
199   Объявляет — const int64 PeakMemory = UE::Mutable::Private::FGlobalMemoryCounter::GetPeak();
201   Объявляет — const int64 RealMemoryPeak = PeakMemory + OperationData->ImageUpdateStartBytes;
203   Объявляет — const FString& CustomizableObjectPathName = OperationData->UpdateContext->CustomizableObjectPathName;
204   Объявляет — const FString& InstancePathName = OperationData->UpdateContext->InstancePathName;
206   Объявляет — const FString& Descriptor = OperationData->UpdateContext->CapturedDescriptor;
207   Объявляет — const bool bDidLevelBeginPlay = OperationData->UpdateContext->bLevelBegunPlay;
209   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [CustomizableObjectPathName, InstancePathName, bDidLevelBeginPlay, Time, PeakMemory, RealMemoryPeak, Descriptor ] { if (!UCustomizableObjectSystem::IsCreated()) // We are shutting down { return; } UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance(); if (!System) { return; } System->GetPrivate()->LogBenchmarkUtil.FinishUpdateImage(CustomizableObjectPathName, InstancePathName, Descriptor, bDidLevelBeginPlay, Time, PeakMemory, RealMemoryPeak); })
227 Вызывает EndUpdateImage(OperationData)
```

<a id="sym-518061"></a>

## Impl::Task_Mutable_UpdateImage::__anon8a9503390202::__anon8a9503390302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 211 · function

```
Impl::Task_Mutable_UpdateImage::__anon8a9503390202::__anon8a9503390302
```

Лямбда AST · строки 211–224

```
210 Захват лямбды — [CustomizableObjectPathName, InstancePathName, bDidLevelBeginPlay, Time, PeakMemory, RealMemoryPeak, Descriptor ]
212 Если (!UCustomizableObjectSystem::IsCreated())
214   Завершает вызов без значения
217 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
218 Если (!System)
220   Завершает вызов без значения
223 Вызывает System->GetPrivate()->LogBenchmarkUtil.FinishUpdateImage(CustomizableObjectPathName, InstancePathName, Descriptor, bDidLevelBeginPlay, Time, PeakMemory, RealMemoryPeak)
```

<a id="sym-518062"></a>

## FMutableTextureMipDataProvider::GetMips

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 236 · function

```
int32 FMutableTextureMipDataProvider::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST с фрагментами · строки 236–439

```
238 Вызывает MUTABLE_CPUPROFILER_SCOPE(FMutableTextureMipDataProvider::GetMips)
240 Объявляет — FSoftObjectPath Path(UpdateContext->CustomizableObjectPathName);
241 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*Path.GetAssetName())
243 Если (!UCustomizableObjectSystem::IsActive())
246   Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
247   Возвращает CurrentFirstLODIdx
250 Ветка препроцессора — #if WITH_EDITOR
251   Вызывает check(Context.Texture->HasPendingInitOrStreaming())
252   Вызывает check(CustomizableObjectInstance->GetCustomizableObject())
253   Если (CustomizableObjectInstance->GetCustomizableObject()->GetPrivate()->IsLocked())
255     Вызывает PrintWarningAndAdvanceToCleanup()
257     Возвращает CurrentFirstLODIdx
261 Объявляет — const UTexture2D* Texture = Cast<UTexture2D>(Context.Texture);
262 Вызывает check(Texture)
263 Вызывает check(!Texture->NeverStream)
264 Объявляет — const TIndirectArray<FTexture2DMipMap>& OwnerMips = Texture->GetPlatformMips();
266 Объявляет — const int32 NumMips = OwnerMips.Num();
267 Вызывает check(ImageRef.ImageID)
270 Объявляет — int32 MipsToSkip = 256;
272 Объявляет — uint32 AllocatedMemorySize = 0;
273 Объявляет — uint8* AllocatedMemory = nullptr;
275 Цикл — for (int32 MipIndex = StartingMipIndex; MipIndex < CurrentFirstLODIdx; ++MipIndex)
277   Вызывает check(Context.MipsView.IsValidIndex(MipIndex) && MipInfos.IsValidIndex(MipIndex))
279   Объявляет — const FTexture2DMipMap& MipMap = *Context.MipsView[MipIndex];
280   Объявляет — FByteBulkData* AuxBulkData = const_cast<FByteBulkData*>(&MipMap.BulkData);
282   Объявляет — const FTextureMipInfo& MipInfo = MipInfos[MipIndex];
283   Объявляет — void* Dest = MipInfo.DestData;
285   Если (AuxBulkData->GetBulkDataSize() > 0)
288     Вызывает AuxBulkData->GetCopy(&Dest, false)
290   Иначе
292     Если (!OperationData.IsValid())
294       Записывает в OperationData значение MakeShared<FMutableImageOperationData>()
297     Объявляет — const int32 LODBias = static_cast<int32>(Context.MipsView.GetData() - Texture->GetPlatformData()->Mips.GetData());
298     Вызывает check(LODBias >= 0)
299     Вызывает check(NumMips == Context.MipsView.Num() + LODBias)
301     Объявляет — const uint64 MipDataSize = MipInfo.DataSize > 0 ? MipInfo.DataSize : GPixelFormats[MipInfo.Format].Get2DTextureMipSizeInBytes(MipInfo.SizeX, MipInfo.SizeY, 0);
304     Если (MipDataSize > AllocatedMemorySize)
306       Записывает в AllocatedMemorySize значение MipDataSize
307       Записывает в AllocatedMemory значение reinterpret_cast<uint8*>(MipInfo.DestData)
310     Вызывает OperationData->Levels.Add({ MipIndex + LODBias, Dest, (int32)MipInfo.SizeX, (int32)MipInfo.SizeY, (int32)MipDataSize, MipInfo.Format })
311     Записывает в MipsToSkip значение FMath::Min(MipsToSkip, MipIndex + LODBias)
315 Если (OperationData.IsValid())
317   Записывает в OperationData->RequestedImage значение ImageRef
318   Записывает в OperationData->UpdateContext значение UpdateContext
319   Записывает в OperationData->MipsToSkip значение MipsToSkip
320   Записывает в OperationData->Counter значение SyncOptions.Counter
321   Записывает в OperationData->RescheduleCallback значение SyncOptions.RescheduleCallback
326   Вызывает check(OperationData->Counter)
327   Вызывает check(OperationData->Counter->GetValue() == 0)
328   Вызывает OperationData->Counter->Increment()
329   Вызывает OperationData->Counter->Increment()
331   Вызывает MUTABLE_CPUPROFILER_SCOPE(ImagePrefetch)
332   Объявляет — const TSharedPtr<FModelStreamableBulkData>& ModelStreamableBulkData = OperationData->UpdateContext->ModelStreamableBulkData;
334   Записывает в PrefetchRequest значение MakeUnique<FMutableStreamRequest>(ModelStreamableBulkData)
336   Если (bPrefetchHighQualityMips)
338     Объявляет — TArray<int32> RomsToPrefetch;
340     Объявляет — uint32 MaxBlockSize = 0;
342     Объявляет — TSharedPtr<const UE::Mutable::Private::FModel, ESPMode::ThreadSafe> Model = UpdateContext->LiveInstance->Model;
343     Вызывает check(Model)
345     Если (!OperationData->Levels.IsEmpty())
347       Объявляет — const int32 LODIndex = OperationData->Levels[0].MipLevel;
349       Перебор — for (int32 ImageToLoadIndex : ImageRef.ConstantImagesNeededToGenerate)
351         Объявляет — const int32 RomId = Model->GetProgram().GetConstantImageRomId(ImageToLoadIndex, LODIndex);
353         Если (RomId >= 0 && Model->GetProgram().IsRomHighRes(RomId))
355           Объявляет — FMutableStreamableBlock& Block = ModelStreamableBulkData->ModelStreamables[RomId];
356           Если (!Block.IsPrefetched)
358             Записывает в Block.IsPrefetched значение true
360             Записывает в MaxBlockSize значение FMath::Max(MaxBlockSize, Model->GetProgram().GetRomSize(RomId))
361             Вызывает RomsToPrefetch.Add(RomId)
367     Если (AllocatedMemorySize < MaxBlockSize)
369       Вызывает OperationData->AllocatedMemory.SetNum(MaxBlockSize)
370       Записывает в AllocatedMemory значение OperationData->AllocatedMemory.GetData()
373     Перебор — for (int32 RomId : RomsToPrefetch)
375       Объявляет — const FMutableStreamableBlock& Block = ModelStreamableBulkData->ModelStreamables[RomId];
376       Вызывает PrefetchRequest->AddBlock( ModelStreamableBulkData->ModelStreamables[RomId], UE::Mutable::Private::EStreamableDataType::Model, (uint16)UE::Mutable::Private::EDataType::Image, TArrayView<uint8>(AllocatedMemory, Model->GetProgram().GetRomSize(RomId)))
384   Объявляет — UE::Tasks::FTask StreamTask = PrefetchRequest->Stream();
386   Объявляет — UE::Tasks::TTask PrefetchTask = UE::Tasks::Launch(TEXT("MutableImagePrefetchTask"), [OperationData = this->OperationData]() { MUTABLE_CPUPROFILER_SCOPE(ImagePrefetchTask); OperationData->AllocatedMemory.Empty(); FScopeLock Lock(&OperationData->CounterTaskLock); // Decrement counter after completing the prefetch task. OperationData->Counter->Decrement(); if (OperationData->bIsCancelled) { check(OperationData->Counter->GetValue() == 0); return; } UCustomizableObjectSystemPrivate* CustomizableObjectSystem = UCustomizableObjectSystem::GetInstance()->GetPrivate(); if (CustomizableObjectSystem) { if (CVarEnableParallelUpdates.GetValueOnAnyThread()) { CustomizableObjectSystem->MutableTaskGraph.AddImageStreamingTask( TEXT("Mutable_MipUpdate"), [OperationData = OperationData]() { Impl::Task_Mutable_UpdateImage(OperationData); }); } else { OperationData->MutableTaskId = CustomizableObjectSystem->MutableTaskGraph.AddMutableThreadTaskLowPriority( TEXT("Mutable_MipUpdate"), [OperationData = OperationData]() { Impl::Task_Mutable_UpdateImage(OperationData); }); } } }, StreamTask, UE::Tasks::ETaskPriority::Inherit, UE::Tasks::EExtendedTaskPriority::Inline);
431   Вызывает AdvanceTo(ETickState::PollMips, ETickThread::Async)
433 Иначе
435   Вызывает AdvanceTo(ETickState::CleanUp, ETickThread::Async)
438 Возвращает CurrentFirstLODIdx
```

<a id="sym-518063"></a>

## FMutableTextureMipDataProvider::GetMips::__anon8a9503390402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 388 · function

```
FMutableTextureMipDataProvider::GetMips::__anon8a9503390402()
```

Лямбда AST · строки 388–426

```
387 Захват лямбды — [OperationData = this->OperationData]
389 Вызывает MUTABLE_CPUPROFILER_SCOPE(ImagePrefetchTask)
391 Вызывает OperationData->AllocatedMemory.Empty()
393 Объявляет — FScopeLock Lock(&OperationData->CounterTaskLock);
396 Вызывает OperationData->Counter->Decrement()
398 Если (OperationData->bIsCancelled)
400   Вызывает check(OperationData->Counter->GetValue() == 0)
401   Завершает вызов без значения
404 Объявляет — UCustomizableObjectSystemPrivate* CustomizableObjectSystem = UCustomizableObjectSystem::GetInstance()->GetPrivate();
405 Если (CustomizableObjectSystem)
407   Если (CVarEnableParallelUpdates.GetValueOnAnyThread())
409     Вызывает CustomizableObjectSystem->MutableTaskGraph.AddImageStreamingTask( TEXT("Mutable_MipUpdate"), [OperationData = OperationData]() { Impl::Task_Mutable_UpdateImage(OperationData); })
416   Иначе
418     Записывает в OperationData->MutableTaskId значение CustomizableObjectSystem->MutableTaskGraph.AddMutableThreadTaskLowPriority( TEXT("Mutable_MipUpdate"), [OperationData = OperationData]() { Impl::Task_Mutable_UpdateImage(OperationData); })
```

<a id="sym-518064"></a>

## FMutableTextureMipDataProvider::GetMips::__anon8a9503390402::__anon8a9503390502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 412 · function

```
FMutableTextureMipDataProvider::GetMips::__anon8a9503390402::__anon8a9503390502()
```

Лямбда AST · строки 412–414

```
411 Захват лямбды — [OperationData = OperationData]
413 Вызывает Impl::Task_Mutable_UpdateImage(OperationData)
```

<a id="sym-518065"></a>

## FMutableTextureMipDataProvider::GetMips::__anon8a9503390402::__anon8a9503390602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 421 · function

```
FMutableTextureMipDataProvider::GetMips::__anon8a9503390402::__anon8a9503390602()
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [OperationData = OperationData]
422 Вызывает Impl::Task_Mutable_UpdateImage(OperationData)
```

<a id="sym-518066"></a>

## FMutableTextureMipDataProvider::PollMips

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 442 · function

```
bool FMutableTextureMipDataProvider::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

AST с фрагментами · строки 442–530

```
444 Вызывает MUTABLE_CPUPROFILER_SCOPE(FMutableTextureMipDataProvider::PollMips)
449 Ветка препроцессора — #if WITH_EDITOR
450   Вызывает check(CustomizableObjectInstance->GetCustomizableObject())
451   Если (CustomizableObjectInstance->GetCustomizableObject()->GetPrivate()->IsLocked())
453     Вызывает PrintWarningAndAdvanceToCleanup()
455     Возвращает false
459 Если (bRequestAborted)
461   Записывает в OperationData значение nullptr
462   Вызывает AdvanceTo(ETickState::CleanUp, ETickThread::Async)
463   Возвращает false
466 Если (OperationData && OperationData->Levels.Num())
469   Вызывает check(SyncOptions.Counter->GetValue() == 0)
471   Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FImage> Image = OperationData->Result;
473   Объявляет — int32 ImageLODCount = 0;
474   Если (Image)
476     Записывает в ImageLODCount значение Image->GetLODCount()
482     Если (Image->GetSizeX() != OperationData->Levels[0].SizeX || Image->GetSizeY() != OperationData->Levels[0].SizeY)
486       Записывает в OperationData значение nullptr
487       Вызывает AdvanceTo(ETickState::CleanUp, ETickThread::Async)
488       Возвращает false
492   Объявляет — int32 MipIndex = 0;
493   Перебор — for (FMutableMipUpdateLevel& Level : OperationData->Levels)
495     Объявляет — void* Dest = Level.Dest;
497     Если (MipIndex < ImageLODCount)
499       Объявляет — int32 MipDataSize = Image->GetLODDataSize(MipIndex);
502       Объявляет — bool bCorrectDataSize = (Level.DataSize == 0 || MipDataSize == Level.DataSize);
503       Если (bCorrectDataSize)
505         Вызывает FMemory::Memcpy(Dest, Image->GetMipData(MipIndex), MipDataSize)
507       Иначе
509         Вызывает UE_LOGF(LogMutable, Warning, "Mip data has incorrect size.")
510         Вызывает FMemory::Memzero(Dest, Level.DataSize)
513     Иначе
516       Вызывает UE_LOGF(LogMutable, Warning, "Mutable image is missing mips.")
517       Вызывает FMemory::Memzero(Dest, Level.DataSize)
519     Операция — ++MipIndex
523   Записывает в Image значение nullptr
524   Записывает в OperationData->Result значение nullptr
527 Записывает в OperationData значение nullptr
528 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
529 Возвращает true
```

<a id="sym-518067"></a>

## FMutableTextureMipDataProvider::CleanUp

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 533 · function

```
void FMutableTextureMipDataProvider::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 533–537

```
535 Вызывает check(!SyncOptions.Counter || SyncOptions.Counter->GetValue() == 0)
536 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
```

<a id="sym-518068"></a>

## FMutableTextureMipDataProvider::Cancel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 540 · function

```
void FMutableTextureMipDataProvider::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 540–545

```
542 Записывает в bRequestAborted значение true
544 Вызывает CancelAsyncTasks()
```

<a id="sym-518069"></a>

## FMutableTextureMipDataProvider::GetCancelThread

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 548 · function

```
FTextureMipDataProvider::ETickThread FMutableTextureMipDataProvider::GetCancelThread() const
```

AST · строки 548–552

```
551 Возвращает FTextureMipDataProvider::ETickThread::None
```

<a id="sym-518070"></a>

## FMutableTextureMipDataProvider::AbortPollMips

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 555 · function

```
void FMutableTextureMipDataProvider::AbortPollMips()
```

AST · строки 555–560

```
557 Записывает в bRequestAborted значение true
559 Вызывает CancelAsyncTasks()
```

<a id="sym-518071"></a>

## FMutableTextureMipDataProvider::CancelAsyncTasks

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectMipDataProvider.cpp, строка 563 · function

```
void FMutableTextureMipDataProvider::CancelAsyncTasks()
```

AST · строки 563–589

```
565 Если (PrefetchRequest)
567   Вызывает PrefetchRequest->Cancel()
570 Если (OperationData.IsValid())
573   Объявляет — FScopeLock Lock(&OperationData->CounterTaskLock);
574   Если (!OperationData->bIsCancelled)
576     Записывает в OperationData->bIsCancelled значение true
579     Если (OperationData->Counter->GetValue() > 0)
581       Вызывает OperationData->Counter->Decrement()
584   Если (UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance())
586     Вызывает System->GetPrivate()->MutableTaskGraph.CancelMutableThreadTaskLowPriority(OperationData->MutableTaskId)
```

<a id="sym-518072"></a>

## FCustomizableObjectModule::StartupModule

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 35 · prototype

```
void FCustomizableObjectModule::StartupModule()
```

[Разбор связанной реализации](symbols-0519.md#sym-518088)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-518073"></a>

## FCustomizableObjectModule::ShutdownModule

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 36 · prototype

```
void FCustomizableObjectModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0519.md#sym-518089)

<a id="sym-518074"></a>

## FCustomizableObjectModule::GetPluginVersion

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 39 · prototype

```
FString FCustomizableObjectModule::GetPluginVersion() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518090)

Комментарий исходника

```
ICustomizableObjectModule interface
```

<a id="sym-518075"></a>

## FCustomizableObjectModule::GetNumBoneInfluences

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 40 · prototype

```
ECustomizableObjectNumBoneInfluences FCustomizableObjectModule::GetNumBoneInfluences() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518091)

<a id="sym-518076"></a>

## FCustomizableObjectModule::RegisterExtension

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 41 · prototype

```
void FCustomizableObjectModule::RegisterExtension(const UCustomizableObjectExtension * Extension)
```

[Разбор связанной реализации](symbols-0519.md#sym-518092)

<a id="sym-518077"></a>

## FCustomizableObjectModule::UnregisterExtension

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 42 · prototype

```
void FCustomizableObjectModule::UnregisterExtension(const UCustomizableObjectExtension * Extension)
```

[Разбор связанной реализации](symbols-0519.md#sym-518093)

<a id="sym-518078"></a>

## FCustomizableObjectModule::GetRegisteredExtensions

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 43 · prototype

```
TArrayView<const UCustomizableObjectExtension * const> FCustomizableObjectModule::GetRegisteredExtensions() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518094)

<a id="sym-518079"></a>

## FCustomizableObjectModule::GetExtendedPinTypes

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 44 · prototype

```
TArrayView<const FRegisteredCustomizableObjectPinType> FCustomizableObjectModule::GetExtendedPinTypes() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518095)

<a id="sym-518080"></a>

## FCustomizableObjectModule::GetAdditionalObjectNodePins

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 45 · prototype

```
TArrayView<const FRegisteredObjectNodeInputPin> FCustomizableObjectModule::GetAdditionalObjectNodePins() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518096)

<a id="sym-518081"></a>

## FCustomizableObjectModule::RegisterExternalOperation

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 46 · prototype

```
void FCustomizableObjectModule::RegisterExternalOperation(const UScriptStruct * Operation)
```

[Разбор связанной реализации](symbols-0519.md#sym-518098)

<a id="sym-518082"></a>

## FCustomizableObjectModule::UnregisterExternalOperation

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 47 · prototype

```
void FCustomizableObjectModule::UnregisterExternalOperation(const UScriptStruct * Operation)
```

[Разбор связанной реализации](symbols-0519.md#sym-518099)

<a id="sym-518083"></a>

## FCustomizableObjectModule::GetRegisteredExternalOperations

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 50 · prototype

```
TSet<TStrongObjectPtr<const UScriptStruct>> FCustomizableObjectModule::GetRegisteredExternalOperations() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518100)

Комментарий исходника

```
ICustomizableObjectModulePrivate interface
```

<a id="sym-518084"></a>

## FCustomizableObjectModule::RefreshExtensionData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 53 · prototype

```
void FCustomizableObjectModule::RefreshExtensionData()
```

[Разбор связанной реализации](symbols-0519.md#sym-518101)

<a id="sym-518085"></a>

## FCustomizableObjectModule::InitializeSystem

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 55 · prototype

```
void FCustomizableObjectModule::InitializeSystem()
```

[Разбор связанной реализации](symbols-0519.md#sym-518102)

<a id="sym-518086"></a>

## FCustomizableObjectModule::ToggleDGGUI

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 59 · prototype

```
void FCustomizableObjectModule::ToggleDGGUI(const TArray<FString> & Arguments)
```

[Разбор связанной реализации](symbols-0519.md#sym-518104)

<a id="sym-518087"></a>

## IMPLEMENT_MODULE

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 73 · prototype

```
IMPLEMENT_MODULE(FCustomizableObjectModule,CustomizableObject)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-518088"></a>

## FCustomizableObjectModule::StartupModule

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 75 · function

```
void FCustomizableObjectModule::StartupModule()
```

AST · строки 75–83

```
77 Записывает в LaunchDGGUICommand значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("mutable.ToggleDGGUI"), TEXT("Looks for a Customizable Object Instance within the player pawn and opens a UI to modify its parameters, or closes it if it's open. Specify slot ID to control which component is modified."), FConsoleCommandWithArgsDelegate::CreateStatic(&FCustomizableObjectModule::ToggleDGGUI))
82 Вызывает FCoreDelegates::GetOnPostEngineInit().AddStatic(&FCustomizableObjectModule::InitializeSystem)
```

<a id="sym-518089"></a>

## FCustomizableObjectModule::ShutdownModule

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 86 · function

```
void FCustomizableObjectModule::ShutdownModule()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-518090"></a>

## FCustomizableObjectModule::GetPluginVersion

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 91 · function

```
FString FCustomizableObjectModule::GetPluginVersion() const
```

AST · строки 91–100

```
93 Объявляет — FString Version = "x.x";
94 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin("Mutable");
95 Если (Plugin.IsValid() && Plugin->IsEnabled())
97   Записывает в Version значение Plugin->GetDescriptor().VersionName
99 Возвращает Version
```

<a id="sym-518091"></a>

## FCustomizableObjectModule::GetNumBoneInfluences

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 103 · function

```
ECustomizableObjectNumBoneInfluences FCustomizableObjectModule::GetNumBoneInfluences() const
```

AST · строки 103–149

```
105 Объявляет — bool bAreExtraBoneInfluencesEnabled = false;
107 Ветка препроцессора — #if WITH_EDITOR
108   Вызывает ensure((int32)ECustomizableObjectNumBoneInfluences::Eight == EXTRA_BONE_INFLUENCES)
109   Вызывает ensure((int32)ECustomizableObjectNumBoneInfluences::Twelve == MAX_TOTAL_INFLUENCES)
112 Объявляет — FConfigFile* PluginConfig = GConfig->FindConfigFileWithBaseName("Mutable");
113 Если (PluginConfig)
115   Объявляет — FString Value;
117   Если (PluginConfig->GetString(TEXT("Features"), TEXT("CustomizableObjectNumBoneInfluences"), Value))
119     Объявляет — int32 NumInfluences = Value.IsNumeric() ? FCString::Atoi(*Value) : -1;
121     Если (NumInfluences == 4 || Value.Equals(FString("Four"), ESearchCase::IgnoreCase))
123       Возвращает ECustomizableObjectNumBoneInfluences::Four
125     Иначе
125       Если (NumInfluences == 8 || Value.Equals(FString("Eight"), ESearchCase::IgnoreCase))
127         Возвращает ECustomizableObjectNumBoneInfluences::Eight
129       Иначе
129         Если (NumInfluences == 12 || Value.Equals(FString("Twelve"), ESearchCase::IgnoreCase))
131           Возвращает ECustomizableObjectNumBoneInfluences::Twelve
134     Вызывает UE_LOGF(LogMutable, Warning, "The Mutable Plugin config. variable CustomizableObjectNumBoneInfluences has the invalid value [%ls]." "Only 4, 8, 12, Four, Eight, Twelve are valid values.", *Value)
138   Объявляет — bool bValue = false;
139   Если (PluginConfig->GetBool(TEXT("Features"), TEXT("bExtraBoneInfluencesEnabled"), bValue))
141     Если (bValue)
143       Возвращает ECustomizableObjectNumBoneInfluences::Eight
148 Возвращает ECustomizableObjectNumBoneInfluences::Four
```

<a id="sym-518092"></a>

## FCustomizableObjectModule::RegisterExtension

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 151 · function

```
void FCustomizableObjectModule::RegisterExtension(const UCustomizableObjectExtension * Extension)
```

AST · строки 151–159

```
153 Вызывает check(IsInGameThread())
155 Вызывает StrongExtensions.Add(TStrongObjectPtr<const UCustomizableObjectExtension>(Extension))
156 Вызывает Extensions.Add(Extension)
158 Вызывает RefreshExtensionData()
```

<a id="sym-518093"></a>

## FCustomizableObjectModule::UnregisterExtension

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 161 · function

```
void FCustomizableObjectModule::UnregisterExtension(const UCustomizableObjectExtension * Extension)
```

AST · строки 161–169

```
163 Вызывает check(IsInGameThread())
165 Вызывает StrongExtensions.Remove(TStrongObjectPtr<const UCustomizableObjectExtension>(Extension))
166 Вызывает Extensions.Remove(Extension)
168 Вызывает RefreshExtensionData()
```

<a id="sym-518094"></a>

## FCustomizableObjectModule::GetRegisteredExtensions

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 171 · function

```
TArrayView<const UCustomizableObjectExtension * const> FCustomizableObjectModule::GetRegisteredExtensions() const
```

AST · строки 171–175

```
173 Вызывает check(IsInGameThread())
174 Возвращает MakeArrayView(Extensions)
```

<a id="sym-518095"></a>

## FCustomizableObjectModule::GetExtendedPinTypes

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 177 · function

```
TArrayView<const FRegisteredCustomizableObjectPinType> FCustomizableObjectModule::GetExtendedPinTypes() const
```

AST · строки 177–181

```
179 Вызывает check(IsInGameThread())
180 Возвращает MakeArrayView(ExtendedPinTypes)
```

<a id="sym-518096"></a>

## FCustomizableObjectModule::GetAdditionalObjectNodePins

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 183 · function

```
TArrayView<const FRegisteredObjectNodeInputPin> FCustomizableObjectModule::GetAdditionalObjectNodePins() const
```

AST · строки 183–187

```
185 Вызывает check(IsInGameThread())
186 Возвращает MakeArrayView(AdditionalObjectNodePins)
```

<a id="sym-518097"></a>

## ContainsUObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 190 · function

```
bool ContainsUObject(const UScriptStruct * ScriptStruct)
```

AST · строки 190–216

```
192 Если (!ScriptStruct)
194   Возвращает false
197 Цикл — for (TFieldIterator<FProperty> It(ScriptStruct); It; ++It)
199   Объявляет — const FProperty* Prop = *It;
201   Если (Prop->HasAnyPropertyFlags(CPF_TObjectPtr | CPF_UObjectWrapper))
203     Возвращает true
206   Если (const FStructProperty* StructProp = CastField<FStructProperty>(Prop))
208     Если (ContainsUObject(StructProp->Struct))
210       Возвращает true
215 Возвращает false
```

<a id="sym-518098"></a>

## FCustomizableObjectModule::RegisterExternalOperation

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 219 · function

```
void FCustomizableObjectModule::RegisterExternalOperation(const UScriptStruct * Operation)
```

AST · строки 219–238

```
221 Если (!Operation)
223   Завершает вызов без значения
226 Если (!Operation->IsChildOf(UE::Mutable::FExternalOperation::StaticStruct()))
228   Вызывает UE_LOGF(LogMutable, Error, "Unable to register operation. Operation that does not inherit from FMutableOperation: %ls", *Operation->GetName())
229   Завершает вызов без значения
232 Вызывает RegisteredOperations.Add(TStrongObjectPtr(Operation))
234 Если (ICustomizableObjectEditorModule* EditorModule = ICustomizableObjectEditorModule::Get())
236   Вызывает EditorModule->RegisterExternalOperation(Operation)
```

<a id="sym-518099"></a>

## FCustomizableObjectModule::UnregisterExternalOperation

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 241 · function

```
void FCustomizableObjectModule::UnregisterExternalOperation(const UScriptStruct * Operation)
```

AST · строки 241–259

```
243 Если (IsEngineExitRequested())
245   Завершает вызов без значения
248 Если (!Operation)
250   Завершает вызов без значения
253 Вызывает RegisteredOperations.Remove(TStrongObjectPtr(Operation))
255 Если (ICustomizableObjectEditorModule* EditorModule = ICustomizableObjectEditorModule::Get())
257   Вызывает EditorModule->UnregisterExternalOperation(Operation)
```

<a id="sym-518100"></a>

## FCustomizableObjectModule::GetRegisteredExternalOperations

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 262 · function

```
TSet<TStrongObjectPtr<const UScriptStruct>> FCustomizableObjectModule::GetRegisteredExternalOperations() const
```

AST · строки 262–265

```
264 Возвращает RegisteredOperations
```

<a id="sym-518101"></a>

## FCustomizableObjectModule::RefreshExtensionData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 268 · function

```
void FCustomizableObjectModule::RefreshExtensionData()
```

AST · строки 268–314

```
270 Вызывает ExtendedPinTypes.Reset()
271 Вызывает AdditionalObjectNodePins.Reset()
273 Перебор — for (const UCustomizableObjectExtension* Extension : Extensions)
275   Перебор — for (const FCustomizableObjectPinType& PinType : Extension->GetPinTypes())
277     Объявляет — FRegisteredCustomizableObjectPinType& RegisteredPinType = ExtendedPinTypes.AddDefaulted_GetRef();
279     Записывает в RegisteredPinType.Extension значение TWeakObjectPtr<const UCustomizableObjectExtension>(Extension)
280     Записывает в RegisteredPinType.PinType значение PinType
283   Перебор — for (const FObjectNodeInputPin& Pin : Extension->GetAdditionalObjectNodePins())
285     Объявляет — FRegisteredObjectNodeInputPin RegisteredPin;
286     Записывает в RegisteredPin.Extension значение TWeakObjectPtr<const UCustomizableObjectExtension>(Extension)
289     Записывает в RegisteredPin.GlobalPinName значение FName(Extension->GetPathName() + TEXT("__") + Pin.PinName.ToString())
290     Записывает в RegisteredPin.InputPin значение Pin
292     Объявляет — const FRegisteredObjectNodeInputPin* MatchingPin = Algo::FindBy(AdditionalObjectNodePins, RegisteredPin.GlobalPinName, &FRegisteredObjectNodeInputPin::GlobalPinName);
295     Если (MatchingPin)
298       Вызывает check(MatchingPin->Extension.Get())
300       Вызывает UE_LOGF(LogMutable, Error, "Object node pin %ls from extension %ls has the same name as pin %ls from extension %ls. Please rename one of the two.", *Pin.PinName.ToString(), *Extension->GetPathName(), *MatchingPin->InputPin.PinName.ToString(), *MatchingPin->Extension.Get()->GetPathName())
308       Переходит к следующей итерации — continue;
311     Вызывает AdditionalObjectNodePins.Add(RegisteredPin)
```

<a id="sym-518102"></a>

## FCustomizableObjectModule::InitializeSystem

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 317 · function

```
void FCustomizableObjectModule::InitializeSystem()
```

Передаёт управление UCustomizableObjectSystem::GetInstance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает UCustomizableObjectSystem::GetInstance()
```

<a id="sym-518103"></a>

## GetPlayerCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 323 · function

```
UCustomizableObjectInstanceUsage * GetPlayerCustomizableObjectInstanceUsage(const int32 SlotID,const UWorld * CurrentWorld,const int32 PlayerIndex)
```

AST · строки 323–384

```
326 Объявляет — UCustomizableObjectInstanceUsage* SelectedCustomizableObjectInstanceUsage = nullptr;
328 Объявляет — AActor* PlayerPawn = Cast<AActor>(UGameplayStatics::GetPlayerPawn(CurrentWorld, PlayerIndex));
329 Объявляет — int32 IndexFound = INDEX_NONE;
330 Цикл — for (TObjectIterator<UCustomizableObjectInstanceUsage> CustomizableObjectInstanceUsage; CustomizableObjectInstanceUsage; ++CustomizableObjectInstanceUsage)
332   Ветка препроцессора — #if WITH_EDITOR
333     Если (IsValid(*CustomizableObjectInstanceUsage) && CustomizableObjectInstanceUsage->GetPrivate()->bIsNetModeDedicatedServer)
335       Переходит к следующей итерации — continue;
339   Если (IsValid(*CustomizableObjectInstanceUsage) && !CustomizableObjectInstanceUsage->IsTemplate() && CustomizableObjectInstanceUsage->GetAttachParent())
342     Объявляет — AActor* CustomizableActor = CustomizableObjectInstanceUsage->GetAttachParent()->GetAttachmentRootActor();
343     Если (CustomizableActor && PlayerPawn == CustomizableActor)
345       Операция — ++IndexFound
346       Записывает в SelectedCustomizableObjectInstanceUsage значение *CustomizableObjectInstanceUsage
347       Если (IndexFound == SlotID)
349         Выходит из ближайшего цикла или switch — break;
358 Если (!SelectedCustomizableObjectInstanceUsage)
360   Объявляет — AActor* PlayerPawn = Cast<AActor>(UGameplayStatics::GetPlayerPawn(CurrentWorld, PlayerIndex));
361   Объявляет — int32 IndexFound = INDEX_NONE;
362   Цикл — for (TObjectIterator<UCustomizableObjectInstanceUsage> CustomizableObjectInstanceUsage; CustomizableObjectInstanceUsage; ++CustomizableObjectInstanceUsage)
364     Ветка препроцессора — #if WITH_EDITOR
365       Если (IsValid(*CustomizableObjectInstanceUsage) && CustomizableObjectInstanceUsage->GetPrivate()->bIsNetModeDedicatedServer)
367         Переходит к следующей итерации — continue;
371     Если (IsValid(*CustomizableObjectInstanceUsage) && !CustomizableObjectInstanceUsage->IsTemplate())
373       Операция — ++IndexFound
374       Записывает в SelectedCustomizableObjectInstanceUsage значение *CustomizableObjectInstanceUsage
375       Если (IndexFound == SlotID)
377         Выходит из ближайшего цикла или switch — break;
383 Возвращает SelectedCustomizableObjectInstanceUsage
```

<a id="sym-518104"></a>

## FCustomizableObjectModule::ToggleDGGUI

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 387 · function

```
void FCustomizableObjectModule::ToggleDGGUI(const TArray<FString> & Arguments)
```

AST · строки 387–426

```
389 Объявляет — int32 SlotID = INDEX_NONE;
390 Если (Arguments.Num() >= 1)
392   Записывает в SlotID значение FCString::Atoi(*Arguments[0])
395 Объявляет — const UWorld* CurrentWorld = []() -> const UWorld* { UWorld* WorldForCurrentCOI = nullptr; if (GEngine) { const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts(); for (const FWorldContext& Context : WorldContexts) { if ((Context.WorldType == EWorldType::Game) && (Context.World() != NULL)) { WorldForCurrentCOI = Context.World(); } } // Fall back to GWorld if we don't actually have a world. if (WorldForCurrentCOI == nullptr) { WorldForCurrentCOI = GWorld; } } return WorldForCurrentCOI; }();
417 Объявляет — const int32 PlayerIndex = 0;
418 Если (UDGGUI::CloseExistingDGGUI(CurrentWorld))
420   Завершает вызов без значения
422 Иначе
422   Если (UCustomizableObjectInstanceUsage* SelectedCustomizableObjectInstanceUsage = GetPlayerCustomizableObjectInstanceUsage(SlotID, CurrentWorld, PlayerIndex))
424     Вызывает UDGGUI::OpenDGGUI(SlotID, SelectedCustomizableObjectInstanceUsage, CurrentWorld, PlayerIndex)
```

<a id="sym-518105"></a>

## FCustomizableObjectModule::ToggleDGGUI::__anon1c1a4bf40102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 396 · function

```
const UWorld * FCustomizableObjectModule::ToggleDGGUI::__anon1c1a4bf40102()
```

Лямбда AST · строки 396–415

```
395 Захват лямбды — []
397 Объявляет — UWorld* WorldForCurrentCOI = nullptr;
398 Если (GEngine)
400   Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
401   Перебор — for (const FWorldContext& Context : WorldContexts)
403     Если ((Context.WorldType == EWorldType::Game) && (Context.World() != NULL))
405       Записывает в WorldForCurrentCOI значение Context.World()
409   Если (WorldForCurrentCOI == nullptr)
411     Записывает в WorldForCurrentCOI значение GWorld
414 Возвращает WorldForCurrentCOI
```

<a id="sym-518106"></a>

## PrintParticipatingPackagesDiff

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectModule.cpp, строка 429 · function

```
void PrintParticipatingPackagesDiff(const TArray<FName> & OutOfDatePackages,const TArray<FName> & AddedPackages,const TArray<FName> & RemovedPackages,bool bReleaseVersion)
```

AST · строки 429–467

```
431 Объявляет — constexpr int32 MaxLogLines = 10;
433 Если (bReleaseVersion)
435   Вызывает UE_LOGF(LogMutable, Display, "Release Version changed.")
438 Если (OutOfDatePackages.Num())
440   Вызывает UE_LOGF(LogMutable, Display, "Packages out of date (%i):", OutOfDatePackages.Num())
443 Цикл — for (int32 Index = 0; Index < FMath::Min(MaxLogLines, OutOfDatePackages.Num()); ++Index)
445   Вызывает UE_LOGF(LogMutable, Display, "%ls", *OutOfDatePackages[Index].ToString())
448 Если (AddedPackages.Num())
450   Вызывает UE_LOGF(LogMutable, Display, "Added packages (%i):", AddedPackages.Num())
453 Цикл — for (int32 Index = 0; Index < FMath::Min(MaxLogLines, AddedPackages.Num()); ++Index)
455   Вызывает UE_LOGF(LogMutable, Display, "%ls", *AddedPackages[Index].ToString())
458 Если (RemovedPackages.Num())
460   Вызывает UE_LOGF(LogMutable, Display, "Removed packages (%i):", RemovedPackages.Num())
463 Цикл — for (int32 Index = 0; Index < FMath::Min(MaxLogLines, RemovedPackages.Num()); ++Index)
465   Вызывает UE_LOGF(LogMutable, Display, "%ls", *RemovedPackages[Index].ToString())
```

<a id="sym-518107"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectParameterTypeDefinitions.cpp, строка 8 · function

```
uint32 GetTypeHash(const FCustomizableObjectExternalTypeParameterValue & Key)
```

AST · строки 8–20

```
10 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
12 Записывает в Hash значение HashCombine(Hash, UE::Mutable::Private::GetTypeHash(Key.ParameterValue))
14 Перебор — for (const FInstancedStruct& Value : Key.ParameterRangeValues)
16   Записывает в Hash значение HashCombine(Hash, UE::Mutable::Private::GetTypeHash(Key.ParameterValue))
19 Возвращает Hash
```

<a id="sym-518108"></a>

## FMutableMeshContext::AddPendingRenderStateDirtyLODs

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSkeletalMesh.cpp, строка 17 · function

```
void FMutableMeshContext::AddPendingRenderStateDirtyLODs(uint32 LODMask)
```

AST · строки 17–20

```
19 Обновляет PendingRenderStateDirtyLODs операцией |= с LODMask
```

<a id="sym-518109"></a>

## FMutableMeshContext::HasPendingRenderStateDirtyLODs

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSkeletalMesh.cpp, строка 22 · function

```
bool FMutableMeshContext::HasPendingRenderStateDirtyLODs() const
```

Результат определяет оператор != для левого операнда PendingRenderStateDirtyLODs и правого операнда 0.

AST · строки 22–25

```
24 Возвращает PendingRenderStateDirtyLODs != 0
```

<a id="sym-518110"></a>

## FMutableMeshContext::ClearPendingRenderStateDirtyLODs

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSkeletalMesh.cpp, строка 27 · function

```
void FMutableMeshContext::ClearPendingRenderStateDirtyLODs()
```

Выполняет присваивание PendingRenderStateDirtyLODs из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в PendingRenderStateDirtyLODs значение 0
```

<a id="sym-518111"></a>

## UCustomizableObjectSkeletalMesh::InitMutableStreamingData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSkeletalMesh.cpp, строка 33 · function

```
void UCustomizableObjectSkeletalMesh::InitMutableStreamingData(const TSharedRef<FUpdateContextPrivate> & InOperationData,const int32 ComponentIndex,const int32 InstanceUpdateFirstLOD,const int32 LODCount)
```

AST · строки 33–68

```
35 Объявляет — UCustomizableObject& CustomizableObject = *InOperationData->Object;
38 Записывает в CustomizableObjectPathName значение GetNameSafe(&CustomizableObject)
41 Вызывает check(InOperationData->LiveInstance.IsValid())
42 Записывает в MeshContext значение MakeShared<FMutableMeshContext>(InOperationData->LiveInstance.ToSharedRef())
45 Вызывает check(UCustomizableObjectSystem::IsCreated())
46 Записывает в MeshContext->System значение UCustomizableObjectSystem::GetInstance()->GetPrivate()->MutableSystem
47 Записывает в MeshContext->ModelStreamableBulkData значение CustomizableObject.GetPrivate()->GetModelStreamableBulkData()
49 Объявляет — const TSharedRef<FInstanceUpdateData::FComponent>& Component = InOperationData->InstanceUpdateData.Components[ComponentIndex];
51 Записывает в MeshContext->SkeletalMeshId значение InOperationData->InstanceUpdateData.Components[ComponentIndex]->SkeletalMeshId
52 Вызывает MeshContext->SurfaceIDs.SetNum(LODCount)
54 Объявляет — const FName ComponentName = InOperationData->ComponentNames[Component->Id];
56 Цикл — for (int32 LODIndex = InOperationData->FirstLODAvailable[ComponentName]; LODIndex < LODCount; ++LODIndex)
58   Объявляет — const TSharedRef<const FInstanceUpdateData::FLOD>& LOD = InOperationData->InstanceUpdateData.LODs[InstanceUpdateFirstLOD + LODIndex];
60   Вызывает MeshContext->SurfaceIDs[LODIndex].SetNum(LOD->SurfaceCount)
61   Вызывает check(LOD->Mesh && LOD->Mesh->GetSurfaceCount() == LOD->SurfaceCount)
63   Цикл — for (int32 SurfaceIndex = 0; SurfaceIndex < LOD->SurfaceCount; ++SurfaceIndex)
65     Записывает в MeshContext->SurfaceIDs[LODIndex][SurfaceIndex] значение LOD->Mesh->GetSurfaceId(SurfaceIndex)
```

<a id="sym-518112"></a>

## UCustomizableObjectSkeletalMesh::StreamIn

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSkeletalMesh.cpp, строка 71 · function

```
bool UCustomizableObjectSkeletalMesh::StreamIn(int32 NewMipCount,bool bHighPrio)
```

AST · строки 71–92

```
73 Вызывает check(IsInGameThread())
75 Объявляет — FSkeletalMeshRenderData* RenderData = GetResourceForRendering();
76 Если (!RenderData || !RenderData->IsInitialized())
78   Возвращает false
81 Если (!HasPendingInitOrStreaming() && CachedSRRState.StreamIn(NewMipCount))
83   Объявляет — FRenderAssetUpdate::EThreadType CreateResourcesThread = GRHISupportsAsyncTextureCreation ? FRenderAssetUpdate::TT_Async : FRenderAssetUpdate::TT_Render;
87   Записывает в PendingUpdate значение new FCustomizableObjectMeshStreamIn(this, CreateResourcesThread)
89   Возвращает !PendingUpdate->IsCancelled()
91 Возвращает false
```

<a id="sym-518113"></a>

## GetOnScreenMessageKey

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 164 · function

```
int64 GetOnScreenMessageKey(const TWeakObjectPtr<const UCustomizableObject> & Object,TMap<TWeakObjectPtr<const UCustomizableObject>,uint64> & KeyMap)
```

AST · строки 164–183

```
166 Объявляет — uint64 Key;
167 Если (uint64* Result = KeyMap.Find(Object))
169   Записывает в Key значение *Result
171 Иначе
173   Записывает в Key значение 0
174   Цикл с условием — while (GEngine->OnScreenDebugMessageExists(Key))
176     Операция — ++Key
179   Вызывает KeyMap.Add(Object, Key)
182 Возвращает Key
```

<a id="sym-518114"></a>

## RemoveUnusedOnScreenMessages

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 186 · function

```
void RemoveUnusedOnScreenMessages(TMap<TWeakObjectPtr<const UCustomizableObject>,uint64> & KeyMap)
```

AST · строки 186–196

```
188 Цикл — for (TMap<TWeakObjectPtr<const UCustomizableObject>, uint64>::TIterator It = KeyMap.CreateIterator(); It; ++It)
190   Если (!It->Key.IsValid())
192     Вызывает GEngine->RemoveOnScreenDebugMessage(It->Value)
193     Вызывает It.RemoveCurrent()
```

<a id="sym-518115"></a>

## CanUpdate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 199 · function

```
bool CanUpdate(UCustomizableObjectInstance * Instance)
```

AST · строки 199–225

```
201 Если (!IsValid(Instance))
203   Возвращает false
206 Объявляет — UCustomizableObject* Object = Instance->GetCustomizableObject();
207 Если (!IsValid(Object))
209   Возвращает false
212 Если (!Object->IsCompiled())
214   Возвращает false
217 Ветка препроцессора — #if WITH_EDITOR
218   Если (Object->GetPrivate()->IsLocked())
220     Возвращает false
224 Возвращает true
```

<a id="sym-518116"></a>

## FUpdateContextPrivate::Init

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 228 · function

```
void FUpdateContextPrivate::Init(bool bUseCommitedDescriptor)
```

AST · строки 228–266

```
230 Вызывает check(IsInGameThread())
232 Объявляет — UCustomizableObjectInstance* StrongInstance = Instance.Get();
233 Вызывает check(IsValid(StrongInstance))
235 Объявляет — UCustomizableObject* StrongObject = StrongInstance->GetCustomizableObject();
236 Вызывает check(IsValid(StrongObject))
238 Записывает в Object значение StrongObject
240 Объявляет — const FDescriptorHash& CommittedHash = StrongInstance->GetPrivate()->CommittedDescriptorHash;
241 Если (bUseCommitedDescriptor && CommittedHash != FDescriptorHash())
243   Записывает в CapturedDescriptor значение StrongInstance->GetPrivate()->CommittedDescriptor
244   Записывает в CapturedDescriptorHash значение CommittedHash
246 Иначе
248   Записывает в CapturedDescriptor значение StrongInstance->GetPrivate()->GetDescriptor()
249   Вызывает StrongObject->GetPrivate()->ApplyStateForcedValuesToParameters(CapturedDescriptor)
250   Записывает в CapturedDescriptorHash значение FDescriptorHash(CapturedDescriptor)
253 Если (const UModelResources* ModelResources = StrongObject->GetPrivate()->GetModelResources())
255   Записывает в ComponentNames значение ModelResources->ComponentNamesPerObjectComponent
259 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstanceChecked();
260 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = System->GetPrivate();
262 Записывает в MutableSystem значение SystemPrivate->MutableSystem
263 Вызывает check(MutableSystem)
265 Записывает в bKeepOwnershipOfGeneratedResources значение StrongInstance->GetPrivate()->bKeepOwnershipOfGeneratedResources
```

<a id="sym-518117"></a>

## OutOfDateWarning_Async

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 285 · function

```
void OutOfDateWarning_Async(const TSharedRef<FOutOfDateWarningContext> & Context)
```

AST с фрагментами · строки 285–374

```
287 Вызывает MUTABLE_CPUPROFILER_SCOPE(OutOfDateWarning_Async)
289 Вызывает check(IsInGameThread())
291 Объявляет — static TMap<TWeakObjectPtr<const UCustomizableObject>, uint64> KeysOutOfDate;
293 Объявляет — constexpr float MaxTime = 1.0f / 1000.0f * 2.0f;
295 Если (FPlatformTime::Seconds() - Context->StartTime >= MaxTime)
298   Если (GEditor)
300     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([=]() { Context->StartTime = FPlatformTime::Seconds(); OutOfDateWarning_Async(Context); })
307   Завершает вызов без значения
310 Объявляет — const ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get();
311 Если (!Module)
313   Записывает в bOutOfDateAsync значение false
314   Завершает вызов без значения
318 Объявляет — const UCustomizableObject* Object = nullptr;
319 Цикл с условием — while (Context->IndexObject < Context->Objects.Num())
321   Записывает в Object значение Context->Objects[Context->IndexObject].Get()
323   Если (Object)
325     Выходит из ближайшего цикла или switch — break;
328   Операция — ++Context->IndexObject
332 Если (Context->IndexObject == Context->Objects.Num())
334   Вызывает RemoveUnusedOnScreenMessages(KeysOutOfDate)
336   Записывает в bOutOfDateAsync значение false
337   Завершает вызов без значения
340 Объявляет — ICustomizableObjectEditorModule::IsCompilationOutOfDateCallback Callback = [Context](bool bOutOfDate, bool bVersionDiff, const TArray<FName>& OutOfDatePackages, const TArray<FName>& AddedPackages, const TArray<FName>& RemovedPackages) { check(IsInGameThread()); const TWeakObjectPtr<const UCustomizableObject>& WeakObject = Context->Objects[Context->IndexObject]; if (const UCustomizableObject* Object = WeakObject.Get()) { if (bOutOfDate) { const uint64 Key = GetOnScreenMessageKey(WeakObject, KeysOutOfDate); if (!GEngine->OnScreenDebugMessageExists(Key)) { UE_LOGF(LogMutable, Display, "Customizable Object [%ls] compilation out of date. Changes since last compilation:", *Object->GetName()); PrintParticipatingPackagesDiff(OutOfDatePackages, AddedPackages, RemovedPackages, bVersionDiff); } FString Msg = FString::Printf(TEXT("Customizable Object [%s] compilation out of date. See the Output Log for more information."), *Object->GetName()); GEngine->AddOnScreenDebugMessage(Key, WarningDisplayTime, FColor::Yellow, Msg); } else if (uint64* Key = KeysOutOfDate.Find(WeakObject)) { GEngine->RemoveOnScreenDebugMessage(*Key); } } // Process the next Customizable Object. ++Context->IndexObject; OutOfDateWarning_Async(Context); };
373 Вызывает Module->IsCompilationOutOfDate(*Object, true, MaxTime, Callback)
```

<a id="sym-518118"></a>

## OutOfDateWarning_Async::__anon3c5400d30102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 301 · function

```
OutOfDateWarning_Async::__anon3c5400d30102()
```

Лямбда AST · строки 301–304

```
300 Захват лямбды — [=]
302 Записывает в Context->StartTime значение FPlatformTime::Seconds()
303 Вызывает OutOfDateWarning_Async(Context)
```

<a id="sym-518119"></a>

## OutOfDateWarning_Async::__anon3c5400d30202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 342 · function

```
OutOfDateWarning_Async::__anon3c5400d30202(bool bOutOfDate, bool bVersionDiff, const TArray<FName>& OutOfDatePackages, const TArray<FName>& AddedPackages, const TArray<FName>& RemovedPackages)
```

Лямбда AST · строки 342–371

```
340 Захват лямбды — [Context]
343 Вызывает check(IsInGameThread())
345 Объявляет — const TWeakObjectPtr<const UCustomizableObject>& WeakObject = Context->Objects[Context->IndexObject];
347 Если (const UCustomizableObject* Object = WeakObject.Get())
349   Если (bOutOfDate)
351     Объявляет — const uint64 Key = GetOnScreenMessageKey(WeakObject, KeysOutOfDate);
353     Если (!GEngine->OnScreenDebugMessageExists(Key))
355       Вызывает UE_LOGF(LogMutable, Display, "Customizable Object [%ls] compilation out of date. Changes since last compilation:", *Object->GetName())
356       Вызывает PrintParticipatingPackagesDiff(OutOfDatePackages, AddedPackages, RemovedPackages, bVersionDiff)
359     Объявляет — FString Msg = FString::Printf(TEXT("Customizable Object [%s] compilation out of date. See the Output Log for more information."), *Object->GetName());
360     Вызывает GEngine->AddOnScreenDebugMessage(Key, WarningDisplayTime, FColor::Yellow, Msg)
362   Иначе
362     Если (uint64* Key = KeysOutOfDate.Find(WeakObject))
364       Вызывает GEngine->RemoveOnScreenDebugMessage(*Key)
369 Операция — ++Context->IndexObject
370 Вызывает OutOfDateWarning_Async(Context)
```

<a id="sym-518120"></a>

## TickWarnings

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 378 · function

```
bool TickWarnings(float DeltaTime)
```

AST · строки 378–474

```
380 Вызывает MUTABLE_CPUPROFILER_SCOPE(TickWarnings)
382 Объявляет — const double StartTime = FPlatformTime::Seconds();
384 Объявляет — static TMap<TWeakObjectPtr<const UCustomizableObject>, uint64> KeysNotCompiled;
385 Объявляет — static TMap<TWeakObjectPtr<const UCustomizableObject>, uint64> KeysNotOptimized;
387 Объявляет — TSet<const UCustomizableObject*> Objects;
389 Перебор — for (UCustomizableObjectInstance* Instance : UCustomizableObjectSystemPrivate::GetCustomizableObjectInstances())
391   Если (!IsValid(Instance))
393     Переходит к следующей итерации — continue;
396   Если (Instance->GetPrivate()->InstanceUsages.IsEmpty())
398     Переходит к следующей итерации — continue;
401   Объявляет — const UCustomizableObject* Object = Cast<UCustomizableObject>(Instance->GetCustomizableObject());
402   Если (!Object)
404     Переходит к следующей итерации — continue;
407   Если (Object->GetPrivate()->Status.Get() != FCustomizableObjectStatus::EState::ModelLoaded)
409     Переходит к следующей итерации — continue;
412   Вызывает Objects.Add(Object)
417 Перебор — for (const UCustomizableObject* Object : Objects)
419   Объявляет — TWeakObjectPtr<const UCustomizableObject> WeakObject = TWeakObjectPtr(Object);
421   Если (!Object->IsLoading() && !Object->IsCompiled())
423     Объявляет — const uint64 Key = GetOnScreenMessageKey(WeakObject, KeysNotCompiled);
424     Объявляет — FString Msg = FString::Printf(TEXT("Customizable Object [%s] not compiled."), *Object->GetName());
425     Вызывает GEngine->AddOnScreenDebugMessage(Key, WarningDisplayTime, FColor::Red, Msg)
427   Иначе
427     Если (uint64* Key = KeysNotCompiled.Find(TWeakObjectPtr(Object)))
429       Вызывает GEngine->RemoveOnScreenDebugMessage(*Key)
433 Вызывает RemoveUnusedOnScreenMessages(KeysNotCompiled)
436 Ветка препроцессора — #if WITH_EDITOR
438   Перебор — for (const UCustomizableObject* Object : Objects)
440     Объявляет — TWeakObjectPtr<const UCustomizableObject> WeakObject = TWeakObjectPtr(Object);
442     Если (!Object->GetPrivate()->GetModelResourcesChecked().bIsCompiledWithOptimization)
444       Объявляет — const uint64 Key = GetOnScreenMessageKey(WeakObject, KeysNotOptimized);
445       Объявляет — FString Msg = FString::Printf(TEXT("Customizable Object [%s] was compiled without optimization."), *Object->GetName());
446       Вызывает GEngine->AddOnScreenDebugMessage(Key, WarningDisplayTime, FColor::Yellow, Msg)
448     Иначе
448       Если (uint64* Key = KeysNotOptimized.Find(TWeakObjectPtr(Object)))
450         Вызывает GEngine->RemoveOnScreenDebugMessage(*Key)
454   Вызывает RemoveUnusedOnScreenMessages(KeysNotOptimized)
457   Если (!bOutOfDateAsync)
459     Записывает в bOutOfDateAsync значение true
461     Объявляет — TSharedRef<FOutOfDateWarningContext> Context = MakeShareable(new FOutOfDateWarningContext);
462     Записывает в Context->StartTime значение StartTime
464     Перебор — for (const UCustomizableObject* Object : Objects)
466       Вызывает Context->Objects.Add(Object)
469     Вызывает OutOfDateWarning_Async(Context)
473 Возвращает true
```

<a id="sym-518121"></a>

## FUpdateContextPrivate::GetCapturedDescriptor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 477 · function

```
const FCustomizableObjectInstanceDescriptor & FUpdateContextPrivate::GetCapturedDescriptor() const
```

Границы Ctags · строки 477–480

```
479 Возвращает CapturedDescriptor
```

<a id="sym-518122"></a>

## FUpdateContextPrivate::GetCapturedDescriptorHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 483 · function

```
const FDescriptorHash & FUpdateContextPrivate::GetCapturedDescriptorHash() const
```

Границы Ctags · строки 483–486

```
485 Возвращает CapturedDescriptorHash
```

<a id="sym-518123"></a>

## FUpdateContextPrivate::MoveCommittedDescriptor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 489 · function

```
const FCustomizableObjectInstanceDescriptor && FUpdateContextPrivate::MoveCommittedDescriptor()
```

Возвращает результат MoveTemp с аргументами CapturedDescriptor. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 489–492

```
491 Возвращает MoveTemp(CapturedDescriptor)
```

<a id="sym-518124"></a>

## UCustomizableObjectSystem::GetInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 495 · function

```
UCustomizableObjectSystem * UCustomizableObjectSystem::GetInstance()
```

AST · строки 495–512

```
497 Если (!UCustomizableObjectSystemPrivate::SSystem)
499   Вызывает UE_LOGF(LogMutable, Log, "Creating Mutable Customizable Object System.")
501   Вызывает check(IsInGameThread())
503   Записывает в UCustomizableObjectSystemPrivate::SSystem значение NewObject<UCustomizableObjectSystem>(UCustomizableObjectSystem::StaticClass())
504   Вызывает check(UCustomizableObjectSystemPrivate::SSystem != nullptr)
505   Вызывает checkf(!GUObjectArray.IsDisregardForGC(UCustomizableObjectSystemPrivate::SSystem), TEXT("Mutable was initialized too early in the UE init process, for instance, in the constructor of a default UObject."))
506   Вызывает UCustomizableObjectSystemPrivate::SSystem->AddToRoot()
507   Вызывает checkf(!GUObjectArray.IsDisregardForGC(UCustomizableObjectSystemPrivate::SSystem), TEXT("Mutable was initialized too early in the UE init process, for instance, in the constructor of a default UObject."))
508   Вызывает UCustomizableObjectSystemPrivate::SSystem->InitSystem()
511 Возвращает UCustomizableObjectSystemPrivate::SSystem
```

<a id="sym-518125"></a>

## UCustomizableObjectSystem::GetInstanceChecked

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 515 · function

```
UCustomizableObjectSystem * UCustomizableObjectSystem::GetInstanceChecked()
```

AST · строки 515–521

```
517 Объявляет — UCustomizableObjectSystem* System = GetInstance();
518 Вызывает check(System)
520 Возвращает System
```

<a id="sym-518126"></a>

## UCustomizableObjectSystem::IsUpdateResultValid

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 524 · function

```
bool UCustomizableObjectSystem::IsUpdateResultValid(const EUpdateResult UpdateResult)
```

AST · строки 524–527

```
526 Возвращает UpdateResult == EUpdateResult::Success || UpdateResult == EUpdateResult::Warning
```

<a id="sym-518127"></a>

## UCustomizableObjectSystem::GetPluginVersion

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 530 · function

```
FString UCustomizableObjectSystem::GetPluginVersion() const
```

AST · строки 530–534

```
533 Возвращает ICustomizableObjectModule::Get().GetPluginVersion()
```

<a id="sym-518128"></a>

## UCustomizableObjectSystem::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 537 · function

```
UCustomizableObjectSystemPrivate * UCustomizableObjectSystem::GetPrivate()
```

AST · строки 537–541

```
539 Вызывает check(Private)
540 Возвращает Private
```

<a id="sym-518129"></a>

## UCustomizableObjectSystem::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 544 · function

```
const UCustomizableObjectSystemPrivate * UCustomizableObjectSystem::GetPrivate() const
```

AST · строки 544–548

```
546 Вызывает check(Private)
547 Возвращает Private
```

<a id="sym-518130"></a>

## UCustomizableObjectSystem::IsCreated

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 551 · function

```
bool UCustomizableObjectSystem::IsCreated()
```

Результат определяет оператор != для левого операнда UCustomizableObjectSystemPrivate::SSystem и правого операнда 0.

AST · строки 551–554

```
553 Возвращает UCustomizableObjectSystemPrivate::SSystem != 0
```

<a id="sym-518131"></a>

## UCustomizableObjectSystem::IsActive

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 556 · function

```
bool UCustomizableObjectSystem::IsActive()
```

AST · строки 556–559

```
558 Возвращает IsCreated() && bIsMutableEnabled
```

<a id="sym-518132"></a>

## UCustomizableObjectSystem::InitSystem

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 562 · function

```
void UCustomizableObjectSystem::InitSystem()
```

AST · строки 562–582

```
565 Записывает в Private значение NewObject<UCustomizableObjectSystemPrivate>(this, FName("Private"))
566 Вызывает check(Private != nullptr)
568 Записывает в Private->CurrentMutableOperation значение nullptr
570 Записывает в Private->LastWorkingMemoryBytes значение CVarWorkingMemoryKB->GetInt() * 1024
572 Объявляет — UE::Mutable::Private::FSettings Settings;
573 Вызывает Settings.SetProfile(false)
574 Вызывает Settings.SetWorkingMemoryBytes(Private->LastWorkingMemoryBytes)
575 Записывает в Private->MutableSystem значение MakeShared<UE::Mutable::Private::FSystem>(Settings)
576 Вызывает check(Private->MutableSystem)
578 Записывает в Private->Streamer значение MakeShared<FUnrealMutableModelBulkReader>()
579 Вызывает check(Private->Streamer != nullptr)
580 Вызывает Private->MutableSystem->SetStreamingInterface(Private->Streamer)
581 Вызывает Private->OnMutableEnabledChanged()
```

<a id="sym-518133"></a>

## UCustomizableObjectSystem::BeginDestroy

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 585 · function

```
void UCustomizableObjectSystem::BeginDestroy()
```

AST · строки 585–621

```
588 Если (Private)
590   Ветка препроцессора — #if WITH_EDITOR
591     Если (ICustomizableObjectEditorModule* EditorModule = FModuleManager::GetModulePtr<ICustomizableObjectEditorModule>("CustomizableObjectEditor"))
593       Вызывает EditorModule->CancelCompileRequests()
597   Ветка препроцессора — #if !UE_SERVER
598     Вызывает FStreamingManagerCollection::Get().RemoveStreamingManager(GetPrivate())
600     Вызывает FTSTicker::RemoveTicker(Private->TickWarningsDelegateHandle)
604   Вызывает Private->MutableTaskGraph.AllowLaunchingMutableTaskLowPriority(false, false)
605   Вызывает check(Private->Streamer)
606   Вызывает Private->MutableTaskGraph.AddMutableThreadTask(TEXT("EndStream"), [Streamer = Private->Streamer]() { Streamer->EndStreaming(); })
610   Вызывает Private->MutableTaskGraph.WaitForMutableTasks()
613   Записывает в Private->CurrentMutableOperation значение nullptr
615   Записывает в UCustomizableObjectSystemPrivate::SSystem значение nullptr
617   Записывает в Private значение nullptr
620 Вызывает Super::BeginDestroy()
```

<a id="sym-518134"></a>

## UCustomizableObjectSystem::BeginDestroy::__anon3c5400d30302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 607 · function

```
UCustomizableObjectSystem::BeginDestroy::__anon3c5400d30302()
```

Лямбда AST · строки 607–609

```
606 Захват лямбды — [Streamer = Private->Streamer]
608 Вызывает Streamer->EndStreaming()
```

<a id="sym-518135"></a>

## UCustomizableObjectSystem::GetDesc

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 624 · function

```
FString UCustomizableObjectSystem::GetDesc()
```

Возвращает результат TEXT с аргументами "Customizable Object System Singleton". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает TEXT("Customizable Object System Singleton")
```

<a id="sym-518136"></a>

## UCustomizableObjectSystemPrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 630 · function

```
UCustomizableObjectSystem * UCustomizableObjectSystemPrivate::GetPublic() const
```

AST · строки 630–636

```
632 Объявляет — UCustomizableObjectSystem* Public = StaticCast<UCustomizableObjectSystem*>(GetOuter());
633 Вызывает check(Public)
635 Возвращает Public
```

<a id="sym-518137"></a>

## impl::Task_Mutable_EndUpdate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 709 · prototype

```
void impl::Task_Mutable_EndUpdate(TSharedPtr<UE::Mutable::Private::FLiveInstance> LiveInstance,TSharedPtr<UE::Mutable::Private::FSystem> MutableSystem)
```

[Разбор связанной реализации](symbols-0519.md#sym-518175)

<a id="sym-518138"></a>

## FinishUpdateGlobal

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 713 · function

```
void FinishUpdateGlobal(const TSharedRef<FUpdateContextPrivate> & Context)
```

AST с фрагментами · строки 713–874

```
715 Вызывает MUTABLE_CPUPROFILER_SCOPE(FinishUpdateGlobal)
716 Объявляет — check(IsInGameThread())
718 Объявляет — UCustomizableObjectInstance* Instance = Context->Instance.Get();
719 Объявляет — UCustomizableObject* Object = IsValid(Instance) ? Instance->GetCustomizableObject() : nullptr;
721 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
722 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = System ? System->GetPrivate() : nullptr;
724 Если (System && Context->UpdateStarted)
727   Записывает в SystemPrivate->CurrentMutableOperation значение nullptr
729   Записывает в SystemPrivate->LastUpdateMutableTask значение SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_EndUpdate"), [LiveInstance = Context->LiveInstance, MutableSystem = SystemPrivate->MutableSystem]() { impl::Task_Mutable_EndUpdate(LiveInstance, MutableSystem); })
737 Если (IsValid(Instance))
739   Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance->GetPrivate();
741   Выбор ветви — switch (Context->UpdateResult)
743     Ветка EUpdateResult::Success
744     Ветка EUpdateResult::Warning
745       Записывает в InstancePrivate->SkeletalMeshStatus значение ESkeletalMeshStatus::Success
747       Записывает в InstancePrivate->CommittedDescriptor значение Context->MoveCommittedDescriptor()
748       Записывает в InstancePrivate->CommittedDescriptorHash значение Context->GetCapturedDescriptorHash()
751       Вызывает Instance->UpdatedDelegate.Broadcast(Instance)
752       Вызывает Instance->UpdatedNativeDelegate.Broadcast(Instance)
754       Вызывает UCustomizableObjectSystemPrivate::RegisterInstanceToGeneratedList(*Instance)
755       Выходит из ближайшего цикла или switch — break;
757     Ветка EUpdateResult::ErrorOptimized
758       Выходит из ближайшего цикла или switch — break;
760     Ветка EUpdateResult::ErrorDiscarded
761       Выходит из ближайшего цикла или switch — break;
763     Ветка EUpdateResult::ErrorUncompiled
764       Выходит из ближайшего цикла или switch — break;
766     Ветка EUpdateResult::Error
767     Ветка EUpdateResult::Error16BitBoneIndex
769       Вызывает InstancePrivate->InvalidateGeneratedData()
770       Записывает в InstancePrivate->SkeletalMeshStatus значение ESkeletalMeshStatus::Error
772       Выходит из ближайшего цикла или switch — break;
774     Ветка EUpdateResult::ErrorReplaced
775       Выходит из ближайшего цикла или switch — break;
777     Ветка default
778       Вызывает unimplemented()
782   Если (UCustomizableObjectSystem::IsUpdateResultValid(Context->UpdateResult))
784     Вызывает MUTABLE_CPUPROFILER_SCOPE(FinishUpdateGlobal_Callbacks)
785     Объявляет — TArrayView<UCustomizableObjectInstanceUsage*> InstanceUsagesView(InstancePrivate->InstanceUsages);
787     Если (Context->bOptimizedUpdate)
789       Записывает в InstanceUsagesView значение TArrayView<UCustomizableObjectInstanceUsage*>(Context->AttachedParentUpdated)
792     Перебор — for (UCustomizableObjectInstanceUsage* InstanceUsage : InstanceUsagesView)
794       Если (!IsValid(InstanceUsage))
796         Переходит к следующей итерации — continue;
799       Ветка препроцессора — #if WITH_EDITOR
800         Если (InstanceUsage->GetPrivate()->bIsNetModeDedicatedServer)
802           Переходит к следующей итерации — continue;
806       Вызывает InstanceUsage->GetPrivate()->Callbacks()
811 Объявляет — FUpdateContext ContextPublic;
812 Записывает в ContextPublic.UpdateResult значение Context->UpdateResult
813 Записывает в ContextPublic.Instance значение Instance
815 Вызывает Context->UpdateCallback.ExecuteIfBound(ContextPublic)
816 Вызывает Context->UpdateNativeCallback.Broadcast(ContextPublic)
818 Если (CVarFixLowPriorityTasksOverlap.GetValueOnGameThread())
820   Если (SystemPrivate && Context->bLowPriorityTasksBlocked)
822     Вызывает SystemPrivate->MutableTaskGraph.AllowLaunchingMutableTaskLowPriority(true, false)
825 Иначе
827   Если (SystemPrivate)
829     Вызывает SystemPrivate->MutableTaskGraph.AllowLaunchingMutableTaskLowPriority(true, false)
833 Если (Context->StartUpdateTime != 0.0)
835   Записывает в Context->UpdateTime значение FPlatformTime::Seconds() - Context->StartUpdateTime
838 Если (SystemPrivate)
840   Объявляет — const FName ObjectName = GetFNameSafe(Object);
841   Объявляет — const FName InstanceName = GetFNameSafe(Instance);
843   Объявляет — FString Message = FString::Printf(TEXT("Finished Update Skeletal Mesh Async. CustomizableObject=%s Instance=%s, Frame=%d  QueueTime=%f, UpdateTime=%f"), *ObjectName.ToString(), *InstanceName.ToString(), GFrameNumber, Context->QueueTime, Context->UpdateTime);
844   Вызывает SystemPrivate->LogUpdateMessage(Message, ELogVerbosity::Verbose, Instance)
847 Если (SystemPrivate && FLogBenchmarkUtil::IsBenchmarkingReportingEnabled())
849   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( // Calling Benchmark in a task so we make sure we exited all scopes. [Context]() { if (!UCustomizableObjectSystem::IsCreated()) // We are shutting down { return; } UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance(); if (!System) { return; } System->GetPrivate()->LogBenchmarkUtil.FinishUpdateMesh(Context); }, TStatId{}, nullptr, ENamedThreads::GameThread)
870 Если (Context->UpdateStarted)
872   Вызывает TRACE_END_REGION(UE_MUTABLE_UPDATE_REGION)
```

<a id="sym-518139"></a>

## FinishUpdateGlobal::__anon3c5400d30402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 732 · function

```
FinishUpdateGlobal::__anon3c5400d30402()
```

Лямбда AST · строки 732–734

```
731 Захват лямбды — [LiveInstance = Context->LiveInstance, MutableSystem = SystemPrivate->MutableSystem]
733 Вызывает impl::Task_Mutable_EndUpdate(LiveInstance, MutableSystem)
```

<a id="sym-518140"></a>

## FinishUpdateGlobal::__anon3c5400d30502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 851 · function

```
FinishUpdateGlobal::__anon3c5400d30502()
```

Лямбда AST · строки 851–864

```
850 Захват лямбды — [Context]
852 Если (!UCustomizableObjectSystem::IsCreated())
854   Завершает вызов без значения
857 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
858 Если (!System)
860   Завершает вызов без значения
863 Вызывает System->GetPrivate()->LogBenchmarkUtil.FinishUpdateMesh(Context)
```

<a id="sym-518141"></a>

## FinishUpdateGlobal::__anon3c5400d30602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 865 · function

```
FinishUpdateGlobal::__anon3c5400d30602()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518141)

<a id="sym-518142"></a>

## RequiresReinitPose

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 877 · function

```
bool RequiresReinitPose(USkeletalMesh * CurrentSkeletalMesh,USkeletalMesh * NewSkeletalMesh)
```

AST · строки 877–957

```
879 Вызывает MUTABLE_CPUPROFILER_SCOPE(RequiresReinitPose)
881 Если (CurrentSkeletalMesh == NewSkeletalMesh)
883   Возвращает false
886 Если (!CurrentSkeletalMesh || !NewSkeletalMesh)
888   Возвращает NewSkeletalMesh != nullptr
891 Если (CurrentSkeletalMesh->GetLODNum() != NewSkeletalMesh->GetLODNum())
893   Возвращает true
896 Объявляет — const FSkeletalMeshRenderData* CurrentRenderData = CurrentSkeletalMesh->GetResourceForRendering();
897 Объявляет — const FSkeletalMeshRenderData* NewRenderData = NewSkeletalMesh->GetResourceForRendering();
898 Если (!CurrentRenderData || !NewRenderData)
900   Возвращает false
904 Если (CVarRequiresReinitCompareBoneNames.GetValueOnAnyThread())
906   Объявляет — const FReferenceSkeleton& NewSkeletalMeshRefSkeleton = NewSkeletalMesh->GetRefSkeleton();
907   Объявляет — const FReferenceSkeleton& CurrentSkeletalMeshRefSkeleton = CurrentSkeletalMesh->GetRefSkeleton();
909   Объявляет — const int32 NumLODs = NewSkeletalMesh->GetLODNum();
910   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
912     Объявляет — const TArrayView<const FBoneIndexType> CurrentRequiredBones (CurrentRenderData->LODRenderData[LODIndex].RequiredBones);
913     Объявляет — const TArrayView<const FBoneIndexType> NewRequiredBones (NewRenderData->LODRenderData[LODIndex].RequiredBones);
915     Если (CurrentRequiredBones.Num() != NewRequiredBones.Num())
917       Возвращает true
923     Объявляет — const TArray<FMeshBoneInfo>& CurrentBoneInfo = CurrentSkeletalMeshRefSkeleton.GetRefBoneInfo();
924     Объявляет — const TArray<FMeshBoneInfo>& NewBoneInfo = NewSkeletalMeshRefSkeleton.GetRefBoneInfo();
926     Объявляет — const int32 RequiredBoneCount = CurrentRequiredBones.Num();
927     Цикл — for (int32 Index = 0; Index < RequiredBoneCount; ++Index)
929       Объявляет — const FBoneIndexType& NewBoneIndex = NewRequiredBones[Index];
930       Объявляет — const FBoneIndexType& CurrentBoneIndex = CurrentRequiredBones[Index];
932       Если (NewBoneIndex == CurrentBoneIndex)
934         Переходит к следующей итерации — continue;
937       Если (NewBoneInfo[NewBoneIndex].Name != CurrentBoneInfo[CurrentBoneIndex].Name)
939         Возвращает true
944 Иначе
946   Объявляет — const int32 NumLODs = NewSkeletalMesh->GetLODNum();
947   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
949     Если (CurrentRenderData->LODRenderData[LODIndex].RequiredBones != NewRenderData->LODRenderData[LODIndex].RequiredBones)
951       Возвращает true
956 Возвращает false
```

<a id="sym-518143"></a>

## UpdateSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 961 · function

```
void UpdateSkeletalMesh(const TSharedRef<FUpdateContextPrivate> & Context)
```

AST · строки 961–1104

```
963 Вызывает MUTABLE_CPUPROFILER_SCOPE(UpdateSkeletalMesh)
965 Вызывает check(IsInGameThread())
967 Объявляет — UCustomizableObjectInstance* CustomizableObjectInstance = Context->Instance.Get();
968 Объявляет — UCustomizableObject* CustomizableObject = Context->Object.Get();
970 Если (!CustomizableObjectInstance || !CustomizableObject)
972   Завершает вызов без значения
975 Объявляет — UCustomizableInstancePrivate* InstancePrivate = CustomizableObjectInstance->GetPrivate();
976 Вызывает check(InstancePrivate != nullptr)
978 Перебор — for (const TTuple<FName, TObjectPtr<USkeletalMesh>>& Pair : InstancePrivate->SkeletalMeshes)
980   Объявляет — FPreSetSkeletalMeshParams Params;
981   Записывает в Params.Instance значение CustomizableObjectInstance
982   Записывает в Params.SkeletalMesh значение Pair.Value
984   Вызывает CustomizableObjectInstance->PreSetSkeletalMeshDelegate.Broadcast(Params)
985   Вызывает CustomizableObjectInstance->PreSetSkeletalMeshNativeDelegate.Broadcast(Params)
988 Объявляет — uint32 ParentsWithOverrideMaterialsUpdatedCount = 0;
990 Перебор — for (UCustomizableObjectInstanceUsage* InstanceUsage : InstancePrivate->InstanceUsages)
992   Если (!IsValid(InstanceUsage))
994     Переходит к следующей итерации — continue;
997   Ветка препроцессора — #if WITH_EDITOR
998     Если (InstanceUsage->GetPrivate()->bIsNetModeDedicatedServer)
1000       Переходит к следующей итерации — continue;
1003   Объявляет — USkeletalMeshComponent* Parent = Cast<USkeletalMeshComponent>(InstanceUsage->GetAttachParent());
1004   Если (!Parent)
1006     Переходит к следующей итерации — continue;
1009   Вызывает MUTABLE_CPUPROFILER_SCOPE(UpdateSkeletalMesh_SetSkeletalMesh)
1011   Объявляет — bool bAttachedParentUpdated = false;
1013   Записывает в InstanceUsage->GetPrivate()->bPendingSetReferenceSkeletalMesh значение false
1015   Объявляет — USkeletalMesh* SkeletalMesh = CustomizableObjectInstance->GetComponentMeshSkeletalMesh(InstanceUsage->GetComponentName());
1016   Если (SkeletalMesh != Parent->GetSkeletalMeshAsset())
1018     Вызывает Parent->SetSkeletalMesh(SkeletalMesh, RequiresReinitPose(Parent->GetSkeletalMeshAsset(), SkeletalMesh))
1019     Записывает в bAttachedParentUpdated значение true
1023   Если (!bAttachedParentUpdated && Context->bOptimizedUpdate)
1025     Переходит к следующей итерации — continue;
1028   Объявляет — TArray<TObjectPtr<UMaterialInterface>> NewOverridenMaterials;
1030   Объявляет — FCustomizableInstanceComponentData* ComponentData = CustomizableObjectInstance->GetPrivate()->GetComponentData(InstanceUsage->GetComponentName());
1032   Если (ComponentData)
1034     Записывает в NewOverridenMaterials значение ComponentData->OverrideMaterials
1037   Если (Parent->OverrideMaterials != NewOverridenMaterials)
1041     Вызывает Parent->EmptyOverrideMaterials()
1044     Цикл — for (int32 Index = 0; Index < NewOverridenMaterials.Num(); ++Index)
1046       Вызывает Parent->SetMaterial(Index, NewOverridenMaterials[Index])
1049     Операция — ParentsWithOverrideMaterialsUpdatedCount++
1051     Записывает в bAttachedParentUpdated значение true
1056   Объявляет — UMaterialInterface* OverlayMaterial = nullptr;
1057   Если (ComponentData)
1059     Записывает в OverlayMaterial значение ComponentData->OverlayMaterial
1062   Обновляет bAttachedParentUpdated операцией |= с Parent->GetOverlayMaterial() != OverlayMaterial
1063   Вызывает Parent->SetOverlayMaterial(OverlayMaterial)
1066   Если (ComponentData)
1068     Цикл — for (int32 OverlayMaterialIndex = 0; OverlayMaterialIndex < ComponentData->OverlayMaterials.Num(); ++OverlayMaterialIndex)
1070       Объявляет — UMaterialInterface* OverlayMaterial = ComponentData->OverlayMaterials[OverlayMaterialIndex];
1072       Обновляет bAttachedParentUpdated операцией |= с Parent->GetOverlayMaterial(true, OverlayMaterialIndex) != OverlayMaterial
1073       Вызывает Parent->SetOverlayMaterial(OverlayMaterial, true, OverlayMaterialIndex)
1077   Если (InstancePrivate->HasCOInstanceFlags(ReplacePhysicsAssets) && SkeletalMesh && Parent->GetWorld())
1081     Объявляет — UPhysicsAsset* PhysicsAsset = SkeletalMesh->GetPhysicsAsset();
1082     Если (PhysicsAsset != Parent->GetPhysicsAsset())
1084       Вызывает Parent->SetPhysicsAsset(PhysicsAsset, true)
1085       Записывает в bAttachedParentUpdated значение true
1089   Если (bAttachedParentUpdated)
1091     Вызывает Context->AttachedParentUpdated.Add(InstanceUsage)
1094   Перебор — for (const UCustomizableObjectExtension* Extension : ICustomizableObjectModule::Get().GetRegisteredExtensions())
1096     Вызывает Extension->OnCustomizableObjectInstanceUsageUpdated(*InstanceUsage, InstancePrivate->ExtensionData)
1100 Если (ParentsWithOverrideMaterialsUpdatedCount > 0)
1102   Вызывает UE_LOGF(LogMutable, Verbose, "A total of %u Skeletal Mesh Components got their override materials updated.", ParentsWithOverrideMaterialsUpdatedCount)
```

<a id="sym-518144"></a>

## UCustomizableObjectSystemPrivate::UpdateViewLocations

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1107 · function

```
void UCustomizableObjectSystemPrivate::UpdateViewLocations()
```

AST · строки 1107–1125

```
1109 Если (!bGenerateInstancesWithinRange)
1111   Завершает вызов без значения
1114 Вызывает MUTABLE_CPUPROFILER_SCOPE(UpdateViewLocations)
1115 Вызывает ViewLocations.Reset(ViewCenters.Num())
1116 Объявляет — const int32 NumViewCenters = ViewCenters.Num();
1118 Перебор — for (const TWeakObjectPtr<const AActor> ViewCenter : ViewCenters)
1120   Если (ViewCenter.IsValid())
1122     Вызывает ViewLocations.Add(ViewCenter->GetActorLocation())
```

<a id="sym-518145"></a>

## UCustomizableObjectSystemPrivate::IsDiscardedByDistance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1128 · function

```
bool UCustomizableObjectSystemPrivate::IsDiscardedByDistance(const UCustomizableObjectInstance & Instance) const
```

AST · строки 1128–1192

```
1130 Если (!bGenerateInstancesWithinRange)
1132   Возвращает false
1135 Ветка препроцессора — #if !WITH_EDITOR
1136   Если (ViewLocations.IsEmpty())
1138     Возвращает false
1142 Вызывает MUTABLE_CPUPROFILER_SCOPE(IsDiscardedByDistance)
1144 Объявляет — float MinSquareDistFromComponentToPlayer = FLT_MAX;
1145 Перебор — for (UCustomizableObjectInstanceUsage* InstanceUsage : Instance.GetPrivate()->InstanceUsages)
1147   Если (!IsValid(InstanceUsage))
1149     Переходит к следующей итерации — continue;
1152   Объявляет — USkeletalMeshComponent* Parent = InstanceUsage->GetAttachParent();
1153   Если (!Parent)
1155     Переходит к следующей итерации — continue;
1157   Объявляет — const AActor* ParentActor = Parent->GetAttachmentRootActor();
1158   Если (!IsValid(ParentActor))
1160     Переходит к следующей итерации — continue;
1162   Объявляет — const APawn* Pawn = Cast<const APawn>(ParentActor);
1163   Если (Pawn && Pawn->IsPlayerControlled())
1165     Возвращает false
1167   Объявляет — const FVector ActorLocation = ParentActor->GetActorLocation();
1168   Перебор — for (const FVector& ViewLocation : ViewLocations)
1170     Записывает в MinSquareDistFromComponentToPlayer значение FMath::Min(FVector::DistSquared(ViewLocation, ActorLocation), MinSquareDistFromComponentToPlayer)
1172   Ветка препроцессора — #if WITH_EDITOR
1173     Объявляет — UWorld* LocalWorld = Parent->GetWorld();
1174     Если (LocalWorld && LocalWorld->WorldType == EWorldType::Editor)
1176       Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
1178         Если (LevelVC && LevelVC->IsPerspective() && LevelVC->GetWorld() == LocalWorld)
1180           Записывает в MinSquareDistFromComponentToPlayer значение FMath::Min(FVector::DistSquared(LevelVC->GetViewLocation(), ActorLocation), MinSquareDistFromComponentToPlayer)
1181           Выходит из ближайшего цикла или switch — break;
1186   Если (MinSquareDistFromComponentToPlayer <= GenerationRangeSquare)
1188     Возвращает false
1191 Возвращает true
```

<a id="sym-518146"></a>

## UCustomizableObjectSystemPrivate::DiscardInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1195 · function

```
void UCustomizableObjectSystemPrivate::DiscardInstance(UCustomizableObjectInstance & Instance)
```

AST · строки 1195–1235

```
1197 Вызывает MUTABLE_CPUPROFILER_SCOPE(DiscardInstance)
1199 Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance.GetPrivate();
1200 Вызывает InstancePrivate->InvalidateGeneratedData()
1202 Объявляет — UCustomizableObject* Object = Instance.GetCustomizableObject();
1203 Вызывает check(Object)
1205 Перебор — for (UCustomizableObjectInstanceUsage* InstanceUsage : InstancePrivate->InstanceUsages)
1207   Если (!IsValid(InstanceUsage))
1209     Переходит к следующей итерации — continue;
1212   Объявляет — USkeletalMeshComponent* Parent = InstanceUsage->GetAttachParent();
1213   Если (!Parent)
1215     Переходит к следующей итерации — continue;
1218   Вызывает Parent->EmptyOverrideMaterials()
1219   Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
1221   Если (!InstanceUsage->GetSkipSetReferenceSkeletalMesh() && Object->bEnableUseRefSkeletalMeshAsPlaceholder)
1224     Объявляет — const FName& ComponentName = InstanceUsage->GetComponentName();
1225     Записывает в SkeletalMesh значение Object->GetComponentMeshReferenceSkeletalMesh(ComponentName)
1228   Вызывает Parent->SetSkeletalMesh(SkeletalMesh)
1230   Перебор — for (const UCustomizableObjectExtension* Extension : ICustomizableObjectModule::Get().GetRegisteredExtensions())
1232     Вызывает Extension->OnCustomizableObjectInstanceUsageDiscarded(*InstanceUsage)
```

<a id="sym-518147"></a>

## TryAutomaticCompilation

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1238 · function

```
void TryAutomaticCompilation(UCustomizableObjectInstance * Instance)
```

AST · строки 1238–1264

```
1240 Ветка препроцессора — #if WITH_EDITOR
1241   Если (!IsValid(Instance))
1243     Завершает вызов без значения
1246   Объявляет — UCustomizableObject* Object = Instance->GetCustomizableObject();
1247   Если (!IsValid(Object))
1249     Завершает вызов без значения
1252   Если (!Object->IsCompiled() && Object->GetPrivate()->CompilationResult != ECompilationResultPrivate::Errors)
1255     Если (ICustomizableObjectEditorModule* EditorModule = ICustomizableObjectEditorModule::Get())
1257       Объявляет — FCompileParams CompileParams;
1258       Записывает в CompileParams.bSkipIfCompiled значение true
1260       Вызывает EditorModule->CompileCustomizableObject(*Object, &CompileParams, true, false)
```

<a id="sym-518148"></a>

## UCustomizableObjectSystemPrivate::EnqueueUpdateSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1267 · function

```
void UCustomizableObjectSystemPrivate::EnqueueUpdateSkeletalMesh(const TSharedRef<FUpdateContextPrivate> & Context)
```

AST · строки 1267–1422

```
1269 Вызывает MUTABLE_CPUPROFILER_SCOPE(FCustomizableObjectSystemPrivate::EnqueueUpdateSkeletalMesh)
1270 Вызывает check(IsInGameThread())
1272 Объявляет — UCustomizableObjectInstance* Instance = Context->Instance.Get();
1274 Вызывает TryAutomaticCompilation(Instance)
1276 Если (!CanUpdate(Instance))
1278   Записывает в Context->UpdateResult значение EUpdateResult::Error
1279   Вызывает FinishUpdateGlobal(Context)
1280   Завершает вызов без значения
1284 Вызывает Context->Init(false)
1286 Объявляет — UCustomizableObject* Object = Context->Object.Get();
1287 Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance->GetPrivate();
1289 Вызывает UE_LOGF(LogMutable, Verbose, "Enqueue Update Skeletal Mesh Async. CustomizableObject=%ls Instance=%ls, Frame=%d", *Object->GetFName().ToString(), *Instance->GetFName().ToString(), GFrameNumber)
1291 Если (!bIsMutableEnabled)
1294   Записывает в Context->UpdateResult значение EUpdateResult::Success
1295   Вызывает InstancePrivate->ForceSetReferenceSkeletalMesh()
1296   Вызывает FinishUpdateGlobal(Context)
1297   Завершает вызов без значения
1300 Если (!Context->bForce)
1302   Если (CurrentMutableOperation && Instance == CurrentMutableOperation->Instance && Context->GetCapturedDescriptorHash() == CurrentMutableOperation->GetCapturedDescriptorHash())
1306     Записывает в Context->bOptimizedUpdate значение true
1307     Записывает в Context->UpdateResult значение EUpdateResult::ErrorOptimized
1308     Вызывает FinishUpdateGlobal(Context)
1309     Завершает вызов без значения
1312   Если (Context->GetCapturedDescriptorHash() == InstancePrivate->CommittedDescriptorHash && !(CurrentMutableOperation && Instance == CurrentMutableOperation->Instance))
1316     Если (CVarEnableUpdateOptimization.GetValueOnGameThread())
1318       Записывает в Context->bOptimizedUpdate значение true
1322       Вызывает UpdateSkeletalMesh(Context)
1323       Записывает в Context->UpdateResult значение Context->AttachedParentUpdated.IsEmpty() ? EUpdateResult::ErrorOptimized : EUpdateResult::Success
1325       Вызывает FinishUpdateGlobal(Context)
1326       Завершает вызов без значения
1328     Иначе
1332       Вызывает UpdateSkeletalMesh(Context)
1333       Вызывает FinishUpdateGlobal(Context)
1334       Завершает вызов без значения
1339 Если (CVarDescriptorDebugPrint->GetBool())
1341   Объявляет — FString String = TEXT("DESCRIPTOR DEBUG PRINT\n");
1342   Обновляет String операцией += с "================================\n"
1343   Обновляет String операцией += с FString::Printf(TEXT("=== DESCRIPTOR HASH ===\n%s\n"), *Context->GetCapturedDescriptorHash().ToString())
1344   Обновляет String операцией += с FString::Printf(TEXT("=== DESCRIPTOR ===\n%s"), *Instance->GetPrivate()->GetDescriptor().ToString())
1345   Обновляет String операцией += с "================================"
1347   Вызывает UE_LOGF(LogMutable, Log, "%ls", *String)
1350 Записывает в Context->StartQueueTime значение FPlatformTime::Seconds()
1352 Объявляет — auto EnqueueUpdate = [&]() { InstancePrivate->ClearCOInstanceFlags(ECOInstanceFlags::HasPendingHighPriorityUpdate | ECOInstanceFlags::HasPendingLowPriorityUpdate); if (Context->bIsHighPriority) { HighPriorityInstanceUpdates.PushLast(Context); InstancePrivate->SetCOInstanceFlags(ECOInstanceFlags::HasPendingHighPriorityUpdate); } else { LowPriorityInstanceUpdates.PushLast(Context); InstancePrivate->SetCOInstanceFlags(ECOInstanceFlags::HasPendingLowPriorityUpdate); } ++PendingInstanceUpdates; };
1370 Если (InstancePrivate->HasCOInstanceFlags(ECOInstanceFlags::HasPendingHighPriorityUpdate))
1372   Перебор — for (FMutableInstanceUpdate& HighPriorityUpdate : HighPriorityInstanceUpdates)
1374     Если (HighPriorityUpdate && HighPriorityUpdate->Instance == Context->Instance)
1376       Записывает в HighPriorityUpdate->bOptimizedUpdate значение true
1377       Записывает в HighPriorityUpdate->UpdateResult значение EUpdateResult::ErrorOptimized
1378       Вызывает FinishUpdateGlobal(HighPriorityUpdate.ToSharedRef())
1380       Если (Context->bIsHighPriority)
1382         Записывает в HighPriorityUpdate значение Context
1384       Иначе
1386         Вызывает HighPriorityUpdate.Reset()
1387         Вызывает EnqueueUpdate()
1390       Выходит из ближайшего цикла или switch — break;
1394 Иначе
1394   Если (InstancePrivate->HasCOInstanceFlags(ECOInstanceFlags::HasPendingLowPriorityUpdate))
1396     Перебор — for (FMutableInstanceUpdate& LowPriorityUpdate : LowPriorityInstanceUpdates)
1398       Если (LowPriorityUpdate && LowPriorityUpdate->Instance == Context->Instance)
1400         Записывает в LowPriorityUpdate->bOptimizedUpdate значение true
1401         Записывает в LowPriorityUpdate->UpdateResult значение EUpdateResult::ErrorOptimized
1402         Вызывает FinishUpdateGlobal(LowPriorityUpdate.ToSharedRef())
1404         Если (!Context->bIsHighPriority)
1406           Записывает в LowPriorityUpdate значение Context
1408         Иначе
1410           Вызывает LowPriorityUpdate.Reset()
1411           Вызывает EnqueueUpdate()
1414         Выходит из ближайшего цикла или switch — break;
1418   Иначе
1420     Вызывает EnqueueUpdate()
```

<a id="sym-518149"></a>

## UCustomizableObjectSystemPrivate::EnqueueUpdateSkeletalMesh::__anon3c5400d30702

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1353 · function

```
UCustomizableObjectSystemPrivate::EnqueueUpdateSkeletalMesh::__anon3c5400d30702()
```

Лямбда AST · строки 1353–1368

```
1352 Захват лямбды — [&]
1354 Вызывает InstancePrivate->ClearCOInstanceFlags(ECOInstanceFlags::HasPendingHighPriorityUpdate | ECOInstanceFlags::HasPendingLowPriorityUpdate)
1356 Если (Context->bIsHighPriority)
1358   Вызывает HighPriorityInstanceUpdates.PushLast(Context)
1359   Вызывает InstancePrivate->SetCOInstanceFlags(ECOInstanceFlags::HasPendingHighPriorityUpdate)
1361 Иначе
1363   Вызывает LowPriorityInstanceUpdates.PushLast(Context)
1364   Вызывает InstancePrivate->SetCOInstanceFlags(ECOInstanceFlags::HasPendingLowPriorityUpdate)
1367 Операция — ++PendingInstanceUpdates
```

<a id="sym-518150"></a>

## UCustomizableObjectSystem::LockObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1426 · function

```
bool UCustomizableObjectSystem::LockObject(UCustomizableObject * InObject)
```

AST · строки 1426–1503

```
1428 Вызывает check(InObject != nullptr)
1429 Вызывает check(InObject->GetPrivate())
1430 Вызывает check(!InObject->GetPrivate()->bLocked)
1431 Вызывает check(IsInGameThread() && !IsInParallelGameThread())
1433 Если (Private)
1436   Если (Private->CurrentMutableOperation && Private->CurrentMutableOperation->Object.Get() == InObject)
1439     Вызывает UE_LOGF(LogMutable, Warning, "---- failed to lock object %ls", *InObject->GetName())
1441     Возвращает false
1444   Объявляет — FString Message = FString::Printf(TEXT("Customizable Object %s has pending texture streaming operations. Please wait a few seconds and try again."), *InObject->GetName());
1451   Если (CheckIfDiskOrMipUpdateOperationsPending(*InObject))
1453     Вызывает UE_LOGF(LogMutable, Warning, "%ls", *Message)
1455     Возвращает false
1459   Записывает в InObject->GetPrivate()->bLocked значение true
1462   Если (InObject->GetPrivate()->GetModel())
1464     Вызывает InObject->GetPrivate()->GetModel()->Invalidate()
1468   Если (CheckIfDiskOrMipUpdateOperationsPending(*InObject))
1470     Вызывает UE_LOGF(LogMutable, Warning, "%ls", *Message)
1474     Записывает в InObject->GetPrivate()->bLocked значение false
1476     Возвращает false
1480   Вызывает check(GetPrivate() != nullptr)
1481   Если (GetPrivate()->Streamer)
1483     Объявляет — UE::Tasks::FTask Task = Private->MutableTaskGraph.AddMutableThreadTask(TEXT("EndStream"), [InObject, Streamer = GetPrivate()->Streamer]() { Streamer->CancelStreamingForObject(InObject); });
1489     Вызывает Task.Wait()
1492   Вызывает check(InObject->GetPrivate()->bLocked)
1494   Возвращает true
1496 Иначе
1498   Объявляет — FString ObjectName = InObject ? InObject->GetName() : FString("null");
1499   Вызывает UE_LOGF(LogMutable, Warning, "Failed to lock the object [%ls] because it was null or the system was null or partially destroyed.", *ObjectName)
1501   Возвращает false
```

<a id="sym-518151"></a>

## UCustomizableObjectSystem::LockObject::__anon3c5400d30802

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1484 · function

```
UCustomizableObjectSystem::LockObject::__anon3c5400d30802()
```

Лямбда AST · строки 1484–1486

```
1483 Захват лямбды — [InObject, Streamer = GetPrivate()->Streamer]
1485 Вызывает Streamer->CancelStreamingForObject(InObject)
```

<a id="sym-518152"></a>

## UCustomizableObjectSystem::UnlockObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1506 · function

```
void UCustomizableObjectSystem::UnlockObject(UCustomizableObject * Obj)
```

AST · строки 1506–1514

```
1508 Вызывает check(Obj != nullptr)
1509 Вызывает check(Obj->GetPrivate())
1510 Вызывает check(Obj->GetPrivate()->bLocked)
1511 Вызывает check(IsInGameThread() && !IsInParallelGameThread())
1513 Записывает в Obj->GetPrivate()->bLocked значение false
```

<a id="sym-518153"></a>

## UCustomizableObjectSystem::CheckIfDiskOrMipUpdateOperationsPending

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1517 · function

```
bool UCustomizableObjectSystem::CheckIfDiskOrMipUpdateOperationsPending(const UCustomizableObject & Object) const
```

AST · строки 1517–1544

```
1519 Цикл — for (TObjectIterator<UCustomizableObjectInstance> CustomizableObjectInstance; CustomizableObjectInstance; ++CustomizableObjectInstance)
1521   Если (IsValid(*CustomizableObjectInstance) && CustomizableObjectInstance->GetCustomizableObject() == &Object)
1523     Перебор — for (const TObjectPtr<UTexture>& GeneratedTexture : CustomizableObjectInstance->GetPrivate()->Textures) // TODO GMT This approach is incorrect. An update may clear the generated Textures array but these may live longer.
1525       Если (GeneratedTexture && GeneratedTexture->HasPendingInitOrStreaming())
1527         Возвращает true
1534 Вызывает check(GetPrivate())
1535 Если (const FUnrealMutableModelBulkReader* Streamer = GetPrivate()->Streamer.Get())
1537   Если (Streamer->AreTherePendingStreamingOperationsForObject(&Object))
1539     Возвращает true
1543 Возвращает false
```

<a id="sym-518154"></a>

## UCustomizableObjectSystem::EditorSettingsChanged

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1547 · function

```
void UCustomizableObjectSystem::EditorSettingsChanged(const FEditorCompileSettings & InEditorSettings)
```

AST · строки 1547–1552

```
1549 Записывает в GetPrivate()->EditorSettings значение InEditorSettings
1551 Вызывает CVarMutableEnabled->Set(InEditorSettings.bIsMutableEnabled)
```

<a id="sym-518155"></a>

## UCustomizableObjectSystem::IsAutoCompileEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1554 · function

```
bool UCustomizableObjectSystem::IsAutoCompileEnabled() const
```

AST · строки 1554–1557

```
1556 Возвращает GetPrivate()->EditorSettings.bEnableAutomaticCompilation
```

<a id="sym-518156"></a>

## UCustomizableObjectSystem::IsAutoCompileCommandletEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1560 · function

```
bool UCustomizableObjectSystem::IsAutoCompileCommandletEnabled() const
```

AST · строки 1560–1563

```
1562 Возвращает GetPrivate()->bAutoCompileCommandletEnabled
```

<a id="sym-518157"></a>

## UCustomizableObjectSystem::SetAutoCompileCommandletEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1566 · function

```
void UCustomizableObjectSystem::SetAutoCompileCommandletEnabled(bool bValue)
```

AST · строки 1566–1569

```
1568 Записывает в GetPrivate()->bAutoCompileCommandletEnabled значение bValue
```

<a id="sym-518158"></a>

## UCustomizableObjectSystem::IsAutoCompilationSync

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1572 · function

```
bool UCustomizableObjectSystem::IsAutoCompilationSync() const
```

AST · строки 1572–1575

```
1574 Возвращает GetPrivate()->EditorSettings.bCompileObjectsSynchronously
```

<a id="sym-518159"></a>

## UCustomizableObjectSystemPrivate::UpdateMemoryLimit

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1579 · function

```
void UCustomizableObjectSystemPrivate::UpdateMemoryLimit()
```

AST · строки 1579–1591

```
1582 Вызывает check(IsInGameThread())
1584 Объявляет — const uint64 MemoryBytes = uint64(CVarWorkingMemoryKB->GetInt()) * 1024;
1585 Если (MemoryBytes != LastWorkingMemoryBytes)
1587   Записывает в LastWorkingMemoryBytes значение MemoryBytes
1588   Вызывает check(MutableSystem)
1589   Вызывает MutableSystem->SetWorkingMemoryBytes(MemoryBytes)
```

<a id="sym-518160"></a>

## impl::Task_Mutable_UpdateParameterRelevancy

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1596 · function

```
void impl::Task_Mutable_UpdateParameterRelevancy(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST с фрагментами · строки 1596–1618

```
1598 Вызывает MUTABLE_CPUPROFILER_SCOPE(Subtask_Mutable_UpdateParameterRelevancy)
1600 Если (OperationData->bIsUpdateAborted)
1602   Завершает вызов без значения
1605 Вызывает check(OperationData->Parameters)
1608 Вызывает check(UCustomizableObjectSystem::GetInstance() != nullptr)
1609 Вызывает check(UCustomizableObjectSystem::GetInstance()->GetPrivate() != nullptr)
1613 Вызывает MUTABLE_CPUPROFILER_SCOPE(ParameterRelevancy)
1614 Вызывает OperationData->MutableSystem->GetParameterRelevancy(OperationData->LiveInstance.ToSharedRef(), OperationData->RelevantParameters)
1617 Записывает в OperationData->TaskGetMeshesTime значение FPlatformTime::Seconds() - OperationData->TaskGetMeshesTimeStart
```

<a id="sym-518161"></a>

## impl::Task_Mutable_PrepareSkeletonData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1622 · function

```
void impl::Task_Mutable_PrepareSkeletonData(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST · строки 1622–1678

```
1624 Вызывает MUTABLE_CPUPROFILER_SCOPE(Subtask_Mutable_PrepareSkeletonData)
1626 Если (OperationData->bIsUpdateAborted)
1628   Завершает вызов без значения
1631 Перебор — for (const TSharedRef<FInstanceUpdateData::FComponent>& Component : OperationData->InstanceUpdateData.Components)
1633   Цикл — for (int32 LODIndex = 0; LODIndex < Component->LODCount; ++LODIndex)
1635     Объявляет — TSharedRef<FInstanceUpdateData::FLOD>& LOD = OperationData->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
1637     Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMesh> Mesh = LOD->Mesh;
1638     Если (!Mesh || Mesh->IsReference())
1640       Переходит к следующей итерации — continue;
1643     Если (!Mesh->GetSkeleton())
1645       Переходит к следующей итерации — continue;
1648     Объявляет — const TArray<FName>& BoneNames = Mesh->GetSkeleton()->BoneNames;
1651     Объявляет — const TArray<UE::Mutable::Private::FBoneIdOrIndex>& BoneMap = Mesh->GetBoneMap();
1652     Записывает в LOD->FirstBoneMap значение OperationData->InstanceUpdateData.BoneMaps.Num()
1653     Записывает в LOD->BoneMapCount значение BoneMap.Num()
1655     Перебор — for (UE::Mutable::Private::FBoneIdOrIndex Bone : BoneMap)
1657       Вызывает OperationData->InstanceUpdateData.BoneMaps.Add(BoneNames[Bone.Index])
1661     Записывает в LOD->FirstActiveBone значение OperationData->InstanceUpdateData.ActiveBones.Num()
1662     Записывает в LOD->ActiveBoneCount значение Mesh->GetBonePoseCount()
1663     Цикл — for (uint32 BoneIndex = 0; BoneIndex < LOD->ActiveBoneCount; ++BoneIndex)
1665       Объявляет — FName BoneName = BoneNames[Mesh->GetBonePoseId(BoneIndex).Index];
1667       Вызывает OperationData->InstanceUpdateData.ActiveBones.Add(BoneName)
1669       Если (!Component->BonePose.FindByKey(BoneName))
1671         Объявляет — FTransform3f Transform;
1672         Вызывает Mesh->GetBonePoseTransform(BoneIndex, Transform)
1673         Вызывает Component->BonePose.Add({ BoneName,Transform.Inverse().ToMatrixWithScale() })
```

<a id="sym-518162"></a>

## impl::Subtask_Mutable_PrepareRealTimeMorphData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1681 · function

```
void impl::Subtask_Mutable_PrepareRealTimeMorphData(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST · строки 1681–1764

```
1683 Вызывает MUTABLE_CPUPROFILER_SCOPE(BuildMorphTargetsData)
1685 Объявляет — FInstanceUpdateData& UpdateData = OperationData->InstanceUpdateData;
1687 Объявляет — const int32 NumComponents = OperationData->InstanceUpdateData.Components.Num();
1689 Вызывает UpdateData.RealTimeMorphTargets.Reserve(NumComponents)
1690 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
1692   Объявляет — TSharedRef<FInstanceUpdateData::FComponent>& Component = OperationData->InstanceUpdateData.Components[ComponentIndex];
1693   Вызывает check(Component->Id != INDEX_NONE)
1695   Объявляет — const FName ComponentName = OperationData->ComponentNames[Component->Id];
1697   Объявляет — FSkeletalMeshMorphTargets& ComponentMorphTargets = UpdateData.RealTimeMorphTargets.Add(Component->Id);
1700   Объявляет — const int32 NumLODsAvailable = OperationData->NumLODsAvailable[ComponentName];
1703   Цикл — for (int32 LODIndex = OperationData->FirstLODAvailable[ComponentName]; LODIndex < NumLODsAvailable; ++LODIndex)
1705     Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = UpdateData.LODs[Component->FirstLOD + LODIndex];
1707     Если (!(LOD->Mesh && LOD->Mesh->HasMorphs()))
1709       Переходит к следующей итерации — continue;
1712     Объявляет — const UE::Mutable::Private::FMeshMorph& Morph = LOD->Mesh->Morph;
1714     Цикл — for (int32 LODMorphIndex = 0, NumMorphs = Morph.Names.Num(); LODMorphIndex < NumMorphs; ++LODMorphIndex)
1716       Если (!EnumHasAnyFlags(Morph.UsageFlagsPerMorph[LODMorphIndex], UE::Mutable::Private::EMorphUsageFlags::RealTime) || Morph.BatchesPerMorph[LODMorphIndex] == 0)
1718         Переходит к следующей итерации — continue;
1721       Объявляет — const FName MorphName = Morph.Names[LODMorphIndex];
1723       Объявляет — int32 MorphIndex = ComponentMorphTargets.RealTimeMorphTargetNames.IndexOfByKey(MorphName);
1724       Если (MorphIndex == INDEX_NONE)
1726         Вызывает ComponentMorphTargets.RealTimeMorphsLODData.AddDefaulted_GetRef().SetNum(NumLODsAvailable)
1727         Записывает в MorphIndex значение ComponentMorphTargets.RealTimeMorphTargetNames.Add(MorphName)
1730       Записывает в ComponentMorphTargets.RealTimeMorphsLODData[MorphIndex][LODIndex].SectionIndices значение Morph.SurfacesInUsePerMorph[LODMorphIndex]
1735   Цикл — for (int32 LODIndex = OperationData->FirstResidentLOD[ComponentName]; LODIndex < NumLODsAvailable; ++LODIndex)
1737     Объявляет — const TSharedRef<FInstanceUpdateData::FLOD>& LOD = UpdateData.LODs[Component->FirstLOD + LODIndex];
1739     Если (!(LOD->Mesh && LOD->Mesh->HasMorphs()))
1741       Переходит к следующей итерации — continue;
1745     Вызывает check(LOD->Mesh->MorphDataBuffer.Num())
1747     Объявляет — TArray<FMorphTargetLODModel> MorphTargets;
1748     Вызывает ReconstructMorphTargetsFromMeshCompressedData(*LOD->Mesh, MorphTargets, UE::Mutable::Private::EMorphUsageFlags::RealTime)
1750     Объявляет — const UE::Mutable::Private::FMeshMorph& Morph = LOD->Mesh->Morph;
1752     Цикл — for (int32 LODMorphIndex = 0, NumMorphs = Morph.Names.Num(); LODMorphIndex < NumMorphs; ++LODMorphIndex)
1754       Если (MorphTargets[LODMorphIndex].Vertices.Num())
1756         Объявляет — const int32 MorphIndex = ComponentMorphTargets.RealTimeMorphTargetNames.IndexOfByKey(Morph.Names[LODMorphIndex]);
1757         Вызывает check(MorphIndex != INDEX_NONE)
1759         Записывает в ComponentMorphTargets.RealTimeMorphsLODData[MorphIndex][LODIndex] значение MoveTemp(MorphTargets[LODMorphIndex])
```

<a id="sym-518163"></a>

## impl::Task_Mutable_GetSurfaces

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1767 · function

```
void impl::Task_Mutable_GetSurfaces(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST с фрагментами · строки 1767–1866

```
1769 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_GetSurfaces)
1771 Если (OperationData->bIsUpdateAborted)
1773   Завершает вызов без значения
1776 Объявляет — const UE::Mutable::Private::FInstance* MutableInstance = OperationData->MutableInstance.Get();
1778 Объявляет — TArray<uint32> GeneratedSurfaceIds;
1780 Объявляет — UE::Tasks::FTask LastTask = UE::Tasks::MakeCompletedTask<void>();
1782 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < OperationData->InstanceUpdateData.Components.Num(); ++ComponentIndex)
1784   Объявляет — TSharedRef<FInstanceUpdateData::FComponent>& Component = OperationData->InstanceUpdateData.Components[ComponentIndex];
1785   Объявляет — const FName& ComponentName = OperationData->ComponentNames[Component->Id];
1787   Объявляет — const int32 ComponentFirstSurfaceIndex = OperationData->InstanceUpdateData.Surfaces.Num();
1789   Цикл — for (int32 MutableLODIndex = OperationData->FirstLODAvailable[ComponentName]; MutableLODIndex < Component->LODCount; ++MutableLODIndex)
1791     Объявляет — TSharedRef<FInstanceUpdateData::FLOD>& LOD = OperationData->InstanceUpdateData.LODs[Component->FirstLOD + MutableLODIndex];
1793     Записывает в LOD->FirstSurface значение OperationData->InstanceUpdateData.Surfaces.Num()
1794     Записывает в LOD->SurfaceCount значение 0
1796     Если (!LOD->Mesh)
1798       Переходит к следующей итерации — continue;
1802     Объявляет — const int32 SurfaceCount = LOD->Mesh->GetSurfaceCount();
1803     Цикл — for (int32 MeshSurfaceIndex = 0; MeshSurfaceIndex < SurfaceCount; ++MeshSurfaceIndex)
1805       Объявляет — const uint32 SurfaceId = LOD->Mesh->GetSurfaceId(MeshSurfaceIndex);
1807       Объявляет — const int32 MaterialSlotIndex = Component->SkeletalMesh->MaterialSlotIds.IndexOfByKey(SurfaceId);
1808       Вызывает check(LOD->Mesh->GetVertexCount() > 0 || MaterialSlotIndex >= 0)
1810       Если (MaterialSlotIndex < 0)
1812         Переходит к следующей итерации — continue;
1815       Операция — ++LOD->SurfaceCount
1817       Объявляет — const int32 ComponentSurfaceIndex = GeneratedSurfaceIds.Find(SurfaceId);
1818       Вызывает GeneratedSurfaceIds.Add(SurfaceId)
1820       Если (ComponentSurfaceIndex != INDEX_NONE)
1822         Объявляет — const int32 SurfaceIndex = ComponentFirstSurfaceIndex + ComponentSurfaceIndex;
1823         Объявляет — TSharedRef<FInstanceUpdateData::FSurface> GeneratedSurface = OperationData->InstanceUpdateData.Surfaces[SurfaceIndex];
1824         Вызывает OperationData->InstanceUpdateData.Surfaces.Add(GeneratedSurface)
1825         Переходит к следующей итерации — continue;
1828       Объявляет — TSharedRef<FInstanceUpdateData::FSurface>& Surface = OperationData->InstanceUpdateData.Surfaces.Add_GetRef(MakeShared<FInstanceUpdateData::FSurface>());
1830       Записывает в Surface->SurfaceId значение SurfaceId
1831       Записывает в Surface->MaterialSlotName значение Component->SkeletalMesh->MaterialSlotNames[MaterialSlotIndex]
1832       Записывает в Surface->MaterialIndex значение INDEX_NONE
1834       Объявляет — const TVariant<UE::Mutable::Private::FOperation::ADDRESS, UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMaterial>>& MaterialOrAddress = Component->SkeletalMesh->MaterialSlotMaterials[MaterialSlotIndex];
1837       Объявляет — UE::Mutable::Private::FMaterialId MaterialId;
1839       Если (MaterialOrAddress.IsType<UE::Mutable::Private::FOperation::ADDRESS>())
1841         Объявляет — const UE::Mutable::Private::FOperation::ADDRESS Address = Component->SkeletalMesh->MaterialSlotMaterials[MaterialSlotIndex].Get<UE::Mutable::Private::FOperation::ADDRESS>();
1842         Записывает в MaterialId значение UE::Mutable::Private::FSystem::GetMaterialId(OperationData->LiveInstance->MaterialIdRegistry, *OperationData->Model.Get(), *OperationData->Parameters.Get(), Address)
1845       Если (MaterialId || MaterialOrAddress.IsType<UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMaterial>>())
1847         Записывает в Surface->MaterialIndex значение OperationData->InstanceUpdateData.Materials.Add(MakeShared<FInstanceUpdateData::FMaterial>())
1849         Если (MaterialOrAddress.IsType<UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMaterial>>())
1851           Записывает в OperationData->InstanceUpdateData.Materials[Surface->MaterialIndex]->Material значение MaterialOrAddress.Get<UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMaterial>>()
1854           Записывает в OperationData->InstanceUpdateData.Materials[Surface->MaterialIndex]->MaterialId значение {}
1856         Иначе
1858           Записывает в OperationData->InstanceUpdateData.Materials[Surface->MaterialIndex]->MaterialId значение MaterialId
1864   Вызывает GeneratedSurfaceIds.SetNum(0, EAllowShrinking::No)
```

<a id="sym-518164"></a>

## impl::Task_Mutable_GetMaterials

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1869 · function

```
void impl::Task_Mutable_GetMaterials(const TSharedRef<FUpdateContextPrivate> & Context)
```

AST с фрагментами · строки 1869–1956

```
1871 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_GetMaterials)
1873 Если (Context->bIsUpdateAborted)
1875   Завершает вызов без значения
1879 Объявляет — const TStrongObjectPtr<UCustomizableObject> CustomizableObject = Context->Object.Pin();
1880 Если (!IsValid(CustomizableObject.Get()))
1882   Записывает в Context->bIsUpdateAborted значение true
1883   Завершает вызов без значения
1887 Объявляет — const TStrongObjectPtr<UModelResources> ModelResources = TStrongObjectPtr(CustomizableObject->GetPrivate()->GetModelResources());
1888 Если (!IsValid(ModelResources.Get()))
1890   Записывает в Context->bIsUpdateAborted значение true
1891   Завершает вызов без значения
1894 Объявляет — UE::Tasks::FTask LastTask = UE::Tasks::MakeCompletedTask<void>();
1896 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Context->InstanceUpdateData.Materials.Num(); ++MaterialIndex)
1898   Объявляет — TSharedRef<FInstanceUpdateData::FMaterial> Material = Context->InstanceUpdateData.Materials[MaterialIndex];
1900   Объявляет — UE::Tasks::TTask<UE::Mutable::Private::FGetMaterialResult> GetMaterialTask;
1901   Если (Material->Material)
1903     Вызывает check(!Material->MaterialId)
1904     Записывает в GetMaterialTask значение UE::Tasks::MakeCompletedTask<UE::Mutable::Private::FGetMaterialResult>(UE::Mutable::Private::FGetMaterialResult { .MutableMaterial = Material->Material, .bWasOperationSuccessful = !!Material->Material, })
1910   Иначе
1912     Записывает в GetMaterialTask значение Context->MutableSystem->GetMaterial(LastTask, Context->LiveInstance.ToSharedRef(), Material->MaterialId)
1915   Записывает в LastTask значение UE::Tasks::Launch(TEXT("GetMaterialResult"), [Context, ModelResources, Material, GetMaterialTask]() mutable { const UE::Mutable::Private::FGetMaterialResult Result = GetMaterialTask.GetResult(); check(Result.MutableMaterial); // The material could not be found so just skip the processing of it if (!Result.bWasOperationSuccessful) { Context->bIsUpdateAborted = true; return; } Material->Material = Result.MutableMaterial; // Images Material->FirstImage = Context->InstanceUpdateData.Images.Num(); Material->ImageCount = Material->Material->ImageParameters.Num(); for (TTuple<UE::Mutable::Private::FParameterKey, UE::Mutable::Private::FMaterial::FImageParameterData> ImageParameter : Material->Material->ImageParameters) { const UE::Mutable::Private::FOperation::ADDRESS Address = ImageParameter.Value.ImageParameter.Get<UE::Mutable::Private::FOperation::ADDRESS>(); TSharedRef<FInstanceUpdateData::FImage>& Image = Context->InstanceUpdateData.Images.Add_GetRef(MakeShared<FInstanceUpdateData::FImage>()); Image->ParameterName = ImageParameter.Key.ParameterName; Image->MaterialLayer = (int32)ImageParameter.Key.LayerIndex; Image->ImageID = UE::Mutable::Private::FSystem::GetImageId(Context->LiveInstance->ImageIdRegistry, *Context->Model.Get(), *Context->Parameters.Get(), Address); Image->FullImageSizeX = 0; Image->FullImageSizeY = 0; Image->BaseMip = 0; Image->ImagePropertiesIndex = ImageParameter.Value.ImagePropertyIndex; check(ModelResources->ImageProperties.IsValidIndex(Image->ImagePropertiesIndex)) const FMutableModelImageProperties& Props = ModelResources->ImageProperties[Image->ImagePropertiesIndex]; Image->bIsNonProgressive = Props.MipGenSettings == TMGS_NoMipmaps; Image->bIsPassThrough = Props.IsPassThrough; } }, UE::Tasks::Prerequisites(GetMaterialTask, LastTask), // Careful here. MakeCompletedTask breaks the chain of task dependencies, hence why we need two prerequisites. LowLevelTasks::ETaskPriority::Inherit)
1954   Вызывает UE::Tasks::AddNested(LastTask)
```

<a id="sym-518165"></a>

## impl::Task_Mutable_GetMaterials::__anon3c5400d30902

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1916 · function

```
impl::Task_Mutable_GetMaterials::__anon3c5400d30902()
```

Лямбда AST с фрагментами · строки 1916–1950

```
1915 Захват лямбды — [Context, ModelResources, Material, GetMaterialTask]
1917 Объявляет — const UE::Mutable::Private::FGetMaterialResult Result = GetMaterialTask.GetResult();
1918 Вызывает check(Result.MutableMaterial)
1921 Если (!Result.bWasOperationSuccessful)
1923   Записывает в Context->bIsUpdateAborted значение true
1924   Завершает вызов без значения
1927 Записывает в Material->Material значение Result.MutableMaterial
1930 Записывает в Material->FirstImage значение Context->InstanceUpdateData.Images.Num()
1931 Записывает в Material->ImageCount значение Material->Material->ImageParameters.Num()
1932 Перебор — for (TTuple<UE::Mutable::Private::FParameterKey, UE::Mutable::Private::FMaterial::FImageParameterData> ImageParameter : Material->Material->ImageParameters)
1934   Объявляет — const UE::Mutable::Private::FOperation::ADDRESS Address = ImageParameter.Value.ImageParameter.Get<UE::Mutable::Private::FOperation::ADDRESS>();
1936   Объявляет — TSharedRef<FInstanceUpdateData::FImage>& Image = Context->InstanceUpdateData.Images.Add_GetRef(MakeShared<FInstanceUpdateData::FImage>());
1937   Записывает в Image->ParameterName значение ImageParameter.Key.ParameterName
1938   Записывает в Image->MaterialLayer значение (int32)ImageParameter.Key.LayerIndex
1939   Записывает в Image->ImageID значение UE::Mutable::Private::FSystem::GetImageId(Context->LiveInstance->ImageIdRegistry, *Context->Model.Get(), *Context->Parameters.Get(), Address)
1940   Записывает в Image->FullImageSizeX значение 0
1941   Записывает в Image->FullImageSizeY значение 0
1942   Записывает в Image->BaseMip значение 0
1943   Записывает в Image->ImagePropertiesIndex значение ImageParameter.Value.ImagePropertyIndex
1945   Вызывает check(ModelResources->ImageProperties.IsValidIndex(Image->ImagePropertiesIndex))
1946   Объявляет — const FMutableModelImageProperties& Props = ModelResources->ImageProperties[Image->ImagePropertiesIndex];
1947   Записывает в Image->bIsNonProgressive значение Props.MipGenSettings == TMGS_NoMipmaps
1948   Записывает в Image->bIsPassThrough значение Props.IsPassThrough
```

<a id="sym-518166"></a>

## impl::Task_Mutable_GetSkeletalMeshes

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 1959 · function

```
void impl::Task_Mutable_GetSkeletalMeshes(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST с фрагментами · строки 1959–2066

```
1961 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_GetSkeletalMeshes)
1963 Если (OperationData->bIsUpdateAborted)
1965   Завершает вызов без значения
1968 Записывает в OperationData->TaskGetMeshesTimeStart значение FPlatformTime::Seconds()
1970 Вызывает check(OperationData->Parameters)
1971 Вызывает OperationData->InstanceUpdateData.Clear()
1973 Вызывает check(OperationData->LiveInstance)
1976 Если (!CVarRollbackReuseProgramCacheBetweenUpdates.GetValueOnAnyThread())
1978   Вызывает OperationData->LiveInstance->Cache->Clear(UE::Mutable::Private::FProgramCache::EClearFlags::Full)
1981 Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FInstance> Instance = OperationData->MutableSystem->BeginUpdate_MutableThread( OperationData->LiveInstance.ToSharedRef(), OperationData->bClearCacheLayer1);
1985 Записывает в OperationData->MutableInstance значение Instance
1987 Записывает в OperationData->ExtensionData значение Instance->ExtensionData
1989 Объявляет — UE::Tasks::FTask LastTask;
1991 Объявляет — const int32 NumComponents = OperationData->MutableInstance->GetComponentCount();
1993 Вызывает OperationData->InstanceUpdateData.Components.Reserve(NumComponents)
1994 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
1996   Объявляет — TSharedRef<FInstanceUpdateData::FComponent>& Component = OperationData->InstanceUpdateData.Components.Add_GetRef(MakeShared<FInstanceUpdateData::FComponent>());
1997   Объявляет — UE::Mutable::Private::FComponentId MutableComponentId = Instance->GetComponentId(ComponentIndex);
1998   Записывает в Component->Id значение MutableComponentId
2000   Записывает в Component->SkeletalMeshId значение Instance->GetSkeletalMeshId(ComponentIndex)
2002   Если (OperationData->bUseSkeletalMeshCache)
2004     Объявляет — TStrongObjectPtr<UCustomizableObjectSkeletalMesh> SkeletalMesh = OperationData->Object->GetPrivate()->SkeletalMeshCache.Get(Component->SkeletalMeshId);
2005     Если (SkeletalMesh)
2007       Вызывает OperationData->Objects.Emplace(SkeletalMesh)
2011   Объявляет — const uint16 ExecutionOptions = UE::Mutable::Private::SkeletalMeshObjectOptionsPack(true, OperationData->bStreamMeshLODs, MAX_uint8);
2012   Объявляет — UE::Tasks::TTask<UE::Mutable::Private::FGetSkeletalMeshResult> GetSkeletalMeshTask = OperationData->MutableSystem->GetSkeletalMesh(LastTask, OperationData->LiveInstance.ToSharedRef(), Component->SkeletalMeshId, ExecutionOptions);
2013   Вызывает UE::Tasks::AddNested(GetSkeletalMeshTask)
2014   Записывает в LastTask значение GetSkeletalMeshTask
2016   Вызывает UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("GetSkeletalMeshResult"), [=]() mutable { const UE::Mutable::Private::FGetSkeletalMeshResult Result = GetSkeletalMeshTask.GetResult(); check(Result.MutableSkeletalMesh); Component->SkeletalMesh = Result.MutableSkeletalMesh; }, GetSkeletalMeshTask, LowLevelTasks::ETaskPriority::Inherit))
2025   Если (UE::Mutable::Private::FMaterialId MaterialId = Instance->GetOverlayMaterialId(ComponentIndex))
2027     Записывает в Component->OverlayMaterialIndex значение OperationData->InstanceUpdateData.Materials.Num()
2028     Объявляет — TSharedRef<FInstanceUpdateData::FMaterial> Material = OperationData->InstanceUpdateData.Materials.Add_GetRef(MakeShared<FInstanceUpdateData::FMaterial>());
2029     Записывает в Material->MaterialId значение MaterialId
2033   Объявляет — const int32 OverlayMaterialCount = Instance->GetOverlayMaterialCount(ComponentIndex);
2034   Записывает в Component->FirstOverlayMaterial значение OperationData->InstanceUpdateData.OverlayMaterials.Num()
2035   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < OverlayMaterialCount; ++MaterialIndex)
2037     Если (UE::Mutable::Private::FMaterialId SlotMaterialId = Instance->GetOverlayMaterialId(ComponentIndex, MaterialIndex))
2039       Объявляет — FInstanceUpdateData::FOverlayMaterial& OverlayMaterial = OperationData->InstanceUpdateData.OverlayMaterials.AddDefaulted_GetRef();
2040       Операция — ++Component->OverlayMaterialCount
2041       Записывает в OverlayMaterial.SlotName значение Instance->GetOverlayMaterialSlotSlotName(ComponentIndex, MaterialIndex)
2043       Записывает в OverlayMaterial.MaterialIndex значение OperationData->InstanceUpdateData.Materials.Num()
2044       Объявляет — TSharedRef<FInstanceUpdateData::FMaterial> Material = OperationData->InstanceUpdateData.Materials.Add_GetRef(MakeShared<FInstanceUpdateData::FMaterial>());
2045       Записывает в Material->MaterialId значение SlotMaterialId
2050   Объявляет — const int32 OverrideMaterialCount = Instance->GetOverrideMaterialCount(ComponentIndex);
2051   Записывает в Component->FirstOverrideMaterial значение OperationData->InstanceUpdateData.OverrideMaterials.Num()
2052   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < OverrideMaterialCount; ++MaterialIndex)
2054     Если (UE::Mutable::Private::FMaterialId MaterialId = Instance->GetOverrideMaterialId(ComponentIndex, MaterialIndex))
2056       Объявляет — FInstanceUpdateData::FOverrideMaterial& OverrideMaterial = OperationData->InstanceUpdateData.OverrideMaterials.AddDefaulted_GetRef();
2057       Операция — ++Component->OverrideMaterialCount
2058       Записывает в OverrideMaterial.SlotName значение Instance->GetOverrideMaterialSlotSlotName(ComponentIndex, MaterialIndex)
2060       Записывает в OverrideMaterial.MaterialIndex значение OperationData->InstanceUpdateData.Materials.Num()
2061       Объявляет — TSharedRef<FInstanceUpdateData::FMaterial> Material = OperationData->InstanceUpdateData.Materials.Add_GetRef(MakeShared<FInstanceUpdateData::FMaterial>());
2062       Записывает в Material->MaterialId значение MaterialId
```

<a id="sym-518167"></a>

## impl::Task_Mutable_GetSkeletalMeshes::__anon3c5400d30a02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2017 · function

```
impl::Task_Mutable_GetSkeletalMeshes::__anon3c5400d30a02()
```

Лямбда AST · строки 2017–2021

```
2016 Захват лямбды — [=]
2018 Объявляет — const UE::Mutable::Private::FGetSkeletalMeshResult Result = GetSkeletalMeshTask.GetResult();
2019 Вызывает check(Result.MutableSkeletalMesh)
2020 Записывает в Component->SkeletalMesh значение Result.MutableSkeletalMesh
```

<a id="sym-518168"></a>

## impl::Task_Mutable_GetLODs

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2069 · function

```
void impl::Task_Mutable_GetLODs(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST с фрагментами · строки 2069–2144

```
2071 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_GetLODs)
2073 Если (OperationData->bIsUpdateAborted)
2075   Завершает вызов без значения
2078 Объявляет — UE::Tasks::FTask LastTask;
2080 Объявляет — const int32 NumComponents = OperationData->MutableInstance->GetComponentCount();
2081 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
2083   Объявляет — TSharedRef<FInstanceUpdateData::FComponent>& Component = OperationData->InstanceUpdateData.Components[ComponentIndex];
2085   Объявляет — const FName ComponentName = OperationData->ComponentNames[Component->Id];
2087   Объявляет — uint8& FirstLODAvailable = OperationData->FirstLODAvailable.FindOrAdd(ComponentName, 0);
2088   Объявляет — uint8& NumLODsAvailable = OperationData->NumLODsAvailable.FindOrAdd(ComponentName, 0);
2089   Объявляет — uint8& FirstResidentLOD = OperationData->FirstResidentLOD.FindOrAdd(ComponentName, 0);
2091   Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FSkeletalMesh> SkeletalMesh = Component->SkeletalMesh;
2092   Если (!SkeletalMesh)
2094     Переходит к следующей итерации — continue;
2097   Объявляет — bool bNoGeometry = false;
2099   Цикл — for (int32 LODIndex = SkeletalMesh->FirstLODResident; LODIndex < SkeletalMesh->LODs.Num(); ++LODIndex)
2101     Объявляет — const UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FLOD>& LOD = SkeletalMesh->LODs[LODIndex];
2102     Если (!LOD || !LOD->Meshes.Num())
2104       Записывает в bNoGeometry значение true
2105       Выходит из ближайшего цикла или switch — break;
2108     Объявляет — UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FMesh> Mesh = LOD->Meshes[0];
2109     Если (!Mesh || !Mesh->GetVertexCount())
2111       Записывает в bNoGeometry значение true
2112       Выходит из ближайшего цикла или switch — break;
2116   Если (bNoGeometry)
2118     Переходит к следующей итерации — continue;
2121   Записывает в FirstLODAvailable значение SkeletalMesh->FirstLODAvailable
2122   Записывает в NumLODsAvailable значение SkeletalMesh->LODs.Num()
2123   Записывает в FirstResidentLOD значение SkeletalMesh->FirstLODResident
2125   Записывает в Component->FirstLOD значение OperationData->InstanceUpdateData.LODs.Num()
2126   Записывает в Component->LODCount значение NumLODsAvailable
2129   Вызывает OperationData->InstanceUpdateData.LODs.Reserve(Component->FirstLOD + Component->LODCount)
2130   Цикл — for (int32 Index = OperationData->InstanceUpdateData.LODs.Num(); Index < Component->FirstLOD + Component->LODCount; ++Index)
2132     Вызывает OperationData->InstanceUpdateData.LODs.Add(MakeShared<FInstanceUpdateData::FLOD>())
2135   Цикл — for (int32 LODIndex = FirstLODAvailable; LODIndex < Component->LODCount; ++LODIndex)
2137     Вызывает MUTABLE_CPUPROFILER_SCOPE(GetMesh)
2139     Объявляет — TSharedRef<FInstanceUpdateData::FLOD>& LOD = OperationData->InstanceUpdateData.LODs[Component->FirstLOD + LODIndex];
2140     Записывает в LOD->Mesh значение Component->SkeletalMesh->LODs[LODIndex]->Meshes[0]
```

<a id="sym-518169"></a>

## impl::Task_Mutable_GetImageDescriptors

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2147 · function

```
void impl::Task_Mutable_GetImageDescriptors(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST с фрагментами · строки 2147–2206

```
2149 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_GetImageDescriptros)
2151 Если (OperationData->bIsUpdateAborted)
2153   Завершает вызов без значения
2156 Записывает в OperationData->TaskGetImagesTimeStart значение FPlatformTime::Seconds()
2158 Объявляет — const TSharedPtr<TArray<UE::Mutable::Private::FImageId>> ImagesInThisInstance = MakeShared<TArray<UE::Mutable::Private::FImageId>>();
2160 Объявляет — UE::Tasks::FTask LastTask;
2161 Цикл — for (int32 ImageIndex = 0; ImageIndex < OperationData->InstanceUpdateData.Images.Num(); ++ImageIndex)
2163   Объявляет — TSharedRef<FInstanceUpdateData::FImage> Image = OperationData->InstanceUpdateData.Images[ImageIndex];
2165   Если (Image->bIsPassThrough)
2167     Переходит к следующей итерации — continue;
2170   Объявляет — UE::Tasks::TTask<UE::Mutable::Private::FExtendedImageDesc> GetImageDescTask = OperationData->MutableSystem->GetImageDesc(LastTask, OperationData->LiveInstance.ToSharedRef(), Image->ImageID);
2171   Вызывает UE::Tasks::AddNested(GetImageDescTask)
2172   Записывает в LastTask значение GetImageDescTask
2174   Вызывает UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("GetImageDescResult"), [GetImageDescTask, Image]() mutable { UE::Mutable::Private::FExtendedImageDesc& ImageDesc = GetImageDescTask.GetResult(); Image->Format = ImageDesc.m_format; Image->ConstantImagesNeededToGenerate = MoveTemp(ImageDesc.ConstantImagesNeededToGenerate); const UCustomizableObjectSystemPrivate* CustomizableObjectSystemPrivate = UCustomizableObjectSystem::GetInstanceChecked()->GetPrivate(); const uint16 MaxTextureSizeToGenerate = static_cast<uint16>(CustomizableObjectSystemPrivate->MaxTextureSizeToGenerate); const uint16 MaxSize = FMath::Max(ImageDesc.m_size[0], ImageDesc.m_size[1]); Image->BaseMip = 0; if (MaxTextureSizeToGenerate > 0 && MaxSize > MaxTextureSizeToGenerate) { // Find the reduction factor, and the BaseMip of the texture. const uint32 NextPowerOfTwo = FMath::RoundUpToPowerOfTwo(FMath::DivideAndRoundUp(MaxSize, MaxTextureSizeToGenerate)); uint16 Reduction = FMath::Max(NextPowerOfTwo, 2U); // At least divide the texture by a factor of two Image->BaseMip = FMath::FloorLog2(Reduction); } if (!CVarIgnoreFirstAvailableLODCalculation.GetValueOnAnyThread()) { Image->BaseMip = FMath::Max<uint8>(Image->BaseMip, ImageDesc.FirstLODAvailable); } Image->FullImageSizeX = ImageDesc.m_size[0] >> Image->BaseMip; Image->FullImageSizeY = ImageDesc.m_size[1] >> Image->BaseMip; }, GetImageDescTask, UE::Tasks::ETaskPriority::Inherit))
```

<a id="sym-518170"></a>

## impl::Task_Mutable_GetImageDescriptors::__anon3c5400d30b02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2175 · function

```
impl::Task_Mutable_GetImageDescriptors::__anon3c5400d30b02()
```

Лямбда AST · строки 2175–2202

```
2174 Захват лямбды — [GetImageDescTask, Image]
2176 Объявляет — UE::Mutable::Private::FExtendedImageDesc& ImageDesc = GetImageDescTask.GetResult();
2178 Записывает в Image->Format значение ImageDesc.m_format
2179 Записывает в Image->ConstantImagesNeededToGenerate значение MoveTemp(ImageDesc.ConstantImagesNeededToGenerate)
2181 Объявляет — const UCustomizableObjectSystemPrivate* CustomizableObjectSystemPrivate = UCustomizableObjectSystem::GetInstanceChecked()->GetPrivate();
2183 Объявляет — const uint16 MaxTextureSizeToGenerate = static_cast<uint16>(CustomizableObjectSystemPrivate->MaxTextureSizeToGenerate);
2184 Объявляет — const uint16 MaxSize = FMath::Max(ImageDesc.m_size[0], ImageDesc.m_size[1]);
2186 Записывает в Image->BaseMip значение 0
2187 Если (MaxTextureSizeToGenerate > 0 && MaxSize > MaxTextureSizeToGenerate)
2190   Объявляет — const uint32 NextPowerOfTwo = FMath::RoundUpToPowerOfTwo(FMath::DivideAndRoundUp(MaxSize, MaxTextureSizeToGenerate));
2191   Объявляет — uint16 Reduction = FMath::Max(NextPowerOfTwo, 2U);
2192   Записывает в Image->BaseMip значение FMath::FloorLog2(Reduction)
2195 Если (!CVarIgnoreFirstAvailableLODCalculation.GetValueOnAnyThread())
2197   Записывает в Image->BaseMip значение FMath::Max<uint8>(Image->BaseMip, ImageDesc.FirstLODAvailable)
2200 Записывает в Image->FullImageSizeX значение ImageDesc.m_size[0] >> Image->BaseMip
2201 Записывает в Image->FullImageSizeY значение ImageDesc.m_size[1] >> Image->BaseMip
```

<a id="sym-518171"></a>

## impl::Task_Mutable_GetImages

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2209 · function

```
void impl::Task_Mutable_GetImages(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST с фрагментами · строки 2209–2341

```
2211 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_GetImages)
2213 Если (OperationData->bIsUpdateAborted)
2215   Завершает вызов без значения
2219 Объявляет — const TStrongObjectPtr<UCustomizableObject> StrongObject = OperationData->Object.Pin();
2220 Если (!IsValid(StrongObject.Get()))
2222   Записывает в OperationData->bIsUpdateAborted значение true
2223   Завершает вызов без значения
2226 Объявляет — const TSharedPtr<TArray<UE::Mutable::Private::FImageId>> RequestedGetImages = MakeShared<TArray<UE::Mutable::Private::FImageId>>();
2228 Объявляет — UE::Tasks::FTask LastTask;
2229 Цикл — for (int32 ImageIndex = 0; ImageIndex < OperationData->InstanceUpdateData.Images.Num(); ++ImageIndex)
2231   Объявляет — TSharedRef<FInstanceUpdateData::FImage> Image = OperationData->InstanceUpdateData.Images[ImageIndex];
2233   Если (Image->bIsPassThrough)
2235     Объявляет — UE::Tasks::TTask<UE::Mutable::Private::FGetImageResult> GetImageTask = OperationData->MutableSystem->GetImage(LastTask, OperationData->LiveInstance.ToSharedRef(), Image->ImageID, 0);
2236     Вызывает UE::Tasks::AddNested(GetImageTask)
2237     Записывает в LastTask значение GetImageTask
2239     Вызывает UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("GetImageResult"), [Image, GetImageTask]() mutable { const UE::Mutable::Private::FGetImageResult Result = GetImageTask.GetResult(); check(Result.MutableImage); Image->Image = Result.MutableImage; check(Image->Image->IsReference()); }, GetImageTask, LowLevelTasks::ETaskPriority::Inherit))
2249   Иначе
2252     Если (OperationData->bUseCaches)
2254       Объявляет — FTextureCache& TextureCache = StrongObject->GetPrivate()->TextureCache;
2255       Объявляет — const FTextureCache::FId TextureCacheKey = FTextureCache::FId(Image->ImageID, OperationData->MipsToSkip, OperationData->bBake);
2257       Если (const TStrongObjectPtr<const UTexture> CachedTexture = TextureCache.Get(TextureCacheKey))
2259         Вызывает UE_LOGF(LogMutable, VeryVerbose, "Texture resource with id [%ls] is cached.", *Image->ImageID.ToString())
2260         Вызывает OperationData->Objects.Add(CachedTexture)
2261         Переходит к следующей итерации — continue;
2266     Если (RequestedGetImages->Contains(Image->ImageID))
2268       Переходит к следующей итерации — continue;
2271     Вызывает RequestedGetImages->Add(Image->ImageID)
2273     Объявляет — const int32 MaxSize = FMath::Max(Image->FullImageSizeX, Image->FullImageSizeY);
2274     Объявляет — const int32 FullLODCount = FMath::CeilLogTwo(MaxSize) + 1;
2275     Объявляет — const int32 MinMipsInImage = FMath::Min(FullLODCount, UTexture::GetStaticMinTextureResidentMipCount());
2276     Объявляет — const int32 MaxMipsToSkip = FullLODCount - MinMipsInImage;
2277     Объявляет — int32 MipsToSkip = FMath::Min(MaxMipsToSkip, OperationData->MipsToSkip);
2279     Если (Image->bIsNonProgressive || !FMath::IsPowerOfTwo(Image->FullImageSizeX) || !FMath::IsPowerOfTwo(Image->FullImageSizeY))
2282       Записывает в MipsToSkip значение 0
2285     Объявляет — const int32 MipSizeX = FMath::Max(Image->FullImageSizeX >> MipsToSkip, 1);
2286     Объявляет — const int32 MipSizeY = FMath::Max(Image->FullImageSizeY >> MipsToSkip, 1);
2288     Объявляет — UE::Tasks::TTask<UE::Mutable::Private::FGetImageResult> GetImageTask = OperationData->MutableSystem->GetImage(LastTask, OperationData->LiveInstance.ToSharedRef(), Image->ImageID, Image->BaseMip + MipsToSkip);
2289     Вызывает UE::Tasks::AddNested(GetImageTask)
2290     Записывает в LastTask значение GetImageTask
2292     Вызывает UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("GetImageResult"), [Image, GetImageTask, MipSizeX, MipSizeY, FullLODCount, MipsToSkip]() mutable { const UE::Mutable::Private::FGetImageResult Result = GetImageTask.GetResult(); Image->Image = Result.MutableImage; check(Image->Image); // We should have generated exactly this size. if (const bool bSizeMissmatch = Image->Image->GetSizeX() != MipSizeX || Image->Image->GetSizeY() != MipSizeY) { // Generate a correctly-sized but empty image instead, to avoid crashes. UE_LOGF(LogMutable, Warning, "Mutable generated a wrongly-sized image %ls.", *Image->ImageID.ToString()); Image->Image = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>(MipSizeX, MipSizeY, FullLODCount - MipsToSkip, Image->Image->GetFormat(), UE::Mutable::Private::EInitializationType::Black); } // We need one mip or the complete chain. Otherwise, there was a bug. const int32 FullMipCount = Image->Image->GetMipmapCount(Image->Image->GetSizeX(), Image->Image->GetSizeY()); const int32 RealMipCount = Image->Image->GetLODCount(); bool bForceMipchain = // Did we fail to generate the entire mipchain (if we have mips at all)? (RealMipCount != 1) && (RealMipCount != FullMipCount); if (bForceMipchain) { MUTABLE_CPUPROFILER_SCOPE(GetImage_MipFix); UE_LOGF(LogMutable, Warning, "Mutable generated an incomplete mip chain for image %ls.", *Image->ImageID.ToString()); // Force the right number of mips. The missing data will be black. const UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> NewImage = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>(Image->Image->GetSizeX(), Image->Image->GetSizeY(), FullMipCount, Image->Image->GetFormat(), UE::Mutable::Private::EInitializationType::Black); check(NewImage); // Formats with BytesPerBlock == 0 will not allocate memory. This type of images are not expected here. check(!NewImage->DataStorage.IsEmpty()); for (int32 L = 0; L < RealMipCount; ++L) { TArrayView<uint8> DestView = NewImage->DataStorage.GetLOD(L); TArrayView<const uint8> SrcView = Image->Image->DataStorage.GetLOD(L); check(DestView.Num() == SrcView.Num()); FMemory::Memcpy(DestView.GetData(), SrcView.GetData(), DestView.Num()); } Image->Image = NewImage; } }, GetImageTask, UE::Tasks::ETaskPriority::Inherit))
```

<a id="sym-518172"></a>

## impl::Task_Mutable_GetImages::__anon3c5400d30c02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2240 · function

```
impl::Task_Mutable_GetImages::__anon3c5400d30c02()
```

Лямбда AST · строки 2240–2245

```
2239 Захват лямбды — [Image, GetImageTask]
2241 Объявляет — const UE::Mutable::Private::FGetImageResult Result = GetImageTask.GetResult();
2242 Вызывает check(Result.MutableImage)
2243 Записывает в Image->Image значение Result.MutableImage
2244 Вызывает check(Image->Image->IsReference())
```

<a id="sym-518173"></a>

## impl::Task_Mutable_GetImages::__anon3c5400d30d02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2293 · function

```
impl::Task_Mutable_GetImages::__anon3c5400d30d02()
```

Лямбда AST · строки 2293–2336

```
2292 Захват лямбды — [Image, GetImageTask, MipSizeX, MipSizeY, FullLODCount, MipsToSkip]
2294 Объявляет — const UE::Mutable::Private::FGetImageResult Result = GetImageTask.GetResult();
2295 Записывает в Image->Image значение Result.MutableImage
2296 Вызывает check(Image->Image)
2299 Если (const bool bSizeMissmatch = Image->Image->GetSizeX() != MipSizeX || Image->Image->GetSizeY() != MipSizeY)
2302   Вызывает UE_LOGF(LogMutable, Warning, "Mutable generated a wrongly-sized image %ls.", *Image->ImageID.ToString())
2303   Записывает в Image->Image значение UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>(MipSizeX, MipSizeY, FullLODCount - MipsToSkip, Image->Image->GetFormat(), UE::Mutable::Private::EInitializationType::Black)
2307 Объявляет — const int32 FullMipCount = Image->Image->GetMipmapCount(Image->Image->GetSizeX(), Image->Image->GetSizeY());
2308 Объявляет — const int32 RealMipCount = Image->Image->GetLODCount();
2310 Объявляет — bool bForceMipchain = // Did we fail to generate the entire mipchain (if we have mips at all)? (RealMipCount != 1) && (RealMipCount != FullMipCount);
2314 Если (bForceMipchain)
2316   Вызывает MUTABLE_CPUPROFILER_SCOPE(GetImage_MipFix)
2318   Вызывает UE_LOGF(LogMutable, Warning, "Mutable generated an incomplete mip chain for image %ls.", *Image->ImageID.ToString())
2321   Объявляет — const UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> NewImage = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>(Image->Image->GetSizeX(), Image->Image->GetSizeY(), FullMipCount, Image->Image->GetFormat(), UE::Mutable::Private::EInitializationType::Black);
2322   Вызывает check(NewImage)
2324   Вызывает check(!NewImage->DataStorage.IsEmpty())
2326   Цикл — for (int32 L = 0; L < RealMipCount; ++L)
2328     Объявляет — TArrayView<uint8> DestView = NewImage->DataStorage.GetLOD(L);
2329     Объявляет — TArrayView<const uint8> SrcView = Image->Image->DataStorage.GetLOD(L);
2331     Вызывает check(DestView.Num() == SrcView.Num())
2332     Вызывает FMemory::Memcpy(DestView.GetData(), SrcView.GetData(), DestView.Num())
2334   Записывает в Image->Image значение NewImage
```

<a id="sym-518174"></a>

## impl::Task_Mutable_PrepareTextures

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2344 · function

```
void impl::Task_Mutable_PrepareTextures(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST с фрагментами · строки 2344–2379

```
2346 Вызывает MUTABLE_CPUPROFILER_SCOPE(Subtask_Mutable_PrepareTextures)
2348 Если (OperationData->bIsUpdateAborted)
2350   Завершает вызов без значения
2353 Перебор — for (const TSharedRef<FInstanceUpdateData::FMaterial>& Material : OperationData->InstanceUpdateData.Materials)
2355   Цикл — for (int32 ImageIndex = 0; ImageIndex < Material->ImageCount; ++ImageIndex)
2357     Объявляет — const TSharedRef<FInstanceUpdateData::FImage>& Image = OperationData->InstanceUpdateData.Images[Material->FirstImage + ImageIndex];
2359     Если (Image->Image)
2362       Если (!Image->Image->IsReference())
2364         Если (!OperationData->ImageToPlatformDataMap.Contains(Image->ImageID))
2366           Вызывает OperationData->ImageToPlatformDataMap.Add(Image->ImageID, MutableCreateImagePlatformData(Image->Image, -1, Image->FullImageSizeX, Image->FullImageSizeY))
2368         Иначе
2378 Записывает в OperationData->TaskGetImagesTime значение FPlatformTime::Seconds() - OperationData->TaskGetImagesTimeStart
```

<a id="sym-518175"></a>

## impl::Task_Mutable_EndUpdate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2383 · function

```
void impl::Task_Mutable_EndUpdate(TSharedPtr<UE::Mutable::Private::FLiveInstance> LiveInstance,TSharedPtr<UE::Mutable::Private::FSystem> MutableSystem)
```

AST с фрагментами · строки 2383–2395

```
2385 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Mutable_ReleaseInstance)
2387 Если (LiveInstance && MutableSystem)
2389   Объявляет — const bool bClearRoms = UCustomizableObjectSystem::ShouldClearWorkingMemoryOnUpdateEnd();
2390   Объявляет — const bool bFreeCache = true;
2391   Вызывает MutableSystem->EndUpdate(LiveInstance.ToSharedRef(), bClearRoms, bFreeCache)
2394 Вызывает UCustomizableObjectSystem::GetInstance()->GetPrivate()->MutableTaskGraph.AllowLaunchingMutableTaskLowPriority(true, true)
```

<a id="sym-518176"></a>

## impl::Task_Game_Callbacks

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2398 · function

```
void impl::Task_Game_Callbacks(const TSharedRef<FUpdateContextPrivate> & Context)
```

AST с фрагментами · строки 2398–2444

```
2400 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Game_Callbacks)
2401 Объявляет — FMutableScopeTimer Timer(Context->TaskCallbacksTime);
2403 Вызывает check(IsInGameThread())
2405 Если (Context->bIsUpdateAborted)
2407   Записывает в Context->UpdateResult значение EUpdateResult::Error
2408   Вызывает FinishUpdateGlobal(Context)
2409   Завершает вызов без значения
2412 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
2413 Если (!IsValid(System))
2415   Записывает в Context->UpdateResult значение EUpdateResult::Error
2416   Вызывает FinishUpdateGlobal(Context)
2417   Завершает вызов без значения
2420 Объявляет — UCustomizableObjectInstance* CustomizableObjectInstance = Context->Instance.Get();
2421 Если (!IsValid(CustomizableObjectInstance))
2423   Записывает в Context->UpdateResult значение EUpdateResult::Error
2424   Вызывает FinishUpdateGlobal(Context)
2425   Завершает вызов без значения
2428 Объявляет — UCustomizableObject* CustomizableObject = Context->Object.Get();
2429 Если (!IsValid(CustomizableObject))
2431   Записывает в Context->UpdateResult значение EUpdateResult::Error
2432   Вызывает FinishUpdateGlobal(Context)
2433   Завершает вызов без значения
2436 Записывает в CustomizableObjectInstance->GetPrivate()->RelevantParameters значение MoveTemp(Context->RelevantParameters)
2440 Вызывает UpdateSkeletalMesh(Context)
2443 Вызывает FinishUpdateGlobal(Context)
```

<a id="sym-518177"></a>

## impl::Task_Game_ConvertResources

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2447 · function

```
void impl::Task_Game_ConvertResources(const TSharedRef<FUpdateContextPrivate> & OperationData)
```

AST с фрагментами · строки 2447–2576

```
2449 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Game_ConvertResources)
2450 Объявляет — FMutableScopeTimer Timer(OperationData->TaskConvertResourcesTime);
2452 Вызывает check(IsInGameThread())
2454 Если (OperationData->bIsUpdateAborted)
2456   Записывает в OperationData->UpdateResult значение EUpdateResult::Error
2457   Вызывает FinishUpdateGlobal(OperationData)
2458   Завершает вызов без значения
2461 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
2462 Если (!IsValid(System))
2464   Записывает в OperationData->UpdateResult значение EUpdateResult::Error
2465   Вызывает FinishUpdateGlobal(OperationData)
2466   Завершает вызов без значения
2469 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = System->GetPrivate();
2471 Объявляет — UCustomizableObject* Object = OperationData->Object.Get();
2472 Если (!IsValid(Object))
2474   Записывает в OperationData->UpdateResult значение EUpdateResult::Error
2475   Вызывает FinishUpdateGlobal(OperationData)
2476   Завершает вызов без значения
2479 Объявляет — UCustomizableObjectInstance* Instance = OperationData->Instance.Get();
2480 Если (!IsValid(Instance))
2482   Записывает в OperationData->UpdateResult значение EUpdateResult::Error
2483   Вызывает FinishUpdateGlobal(OperationData)
2484   Завершает вызов без значения
2487 Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance->GetPrivate();
2489 Если (CVarEnableRealTimeMorphTargets.GetValueOnAnyThread())
2493   Вызывает Subtask_Mutable_PrepareRealTimeMorphData(OperationData)
2498 Вызывает InstancePrivate->ExtensionData.Empty(OperationData->ExtensionData.Num())
2499 Перебор — for (UE::Mutable::Private::TManagedPtr<const UE::Mutable::Private::FExtensionData>& Data : OperationData->ExtensionData)
2501   Если (UObject* PassthroughObject = Data->PassthroughObject.Get())
2503     Вызывает InstancePrivate->ExtensionData.Add(PassthroughObject)
2511 Объявляет — const UModelResources& ModelResources = Object->GetPrivate()->GetModelResourcesChecked();
2513 Объявляет — const int32 NumComponents = OperationData->MutableInstance->GetComponentCount();
2514 Вызывает InstancePrivate->ComponentsData.SetNum(NumComponents)
2516 Объявляет — TArray<FName> ComponentNames;
2517 Вызывает ComponentNames.Reserve(NumComponents)
2519 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
2521   Объявляет — const UE::Mutable::Private::FComponentId ComponentId = OperationData->MutableInstance->GetComponentId(ComponentIndex);
2522   Объявляет — const FName& ComponentName = ModelResources.ComponentNamesPerObjectComponent[ComponentId];
2524   Если (ComponentNames.Contains(ComponentName))
2526     Вызывает UE_LOGF(LogMutable, Error, "Update error. Trying to generate multiple components with the same name: %ls", *ComponentName.ToString())
2529     Записывает в OperationData->UpdateResult значение EUpdateResult::Error
2530     Вызывает FinishUpdateGlobal(OperationData)
2531     Завершает вызов без значения
2534   Вызывает ComponentNames.Add(ComponentName)
2536   Записывает в InstancePrivate->ComponentsData[ComponentIndex].ComponentId значение ComponentId
2537   Записывает в InstancePrivate->ComponentsData[ComponentIndex].ComponentName значение ComponentName
2541 Объявляет — const bool bSuccess = InstancePrivate->UpdateSkeletalMesh_PostBeginUpdate0(Instance, OperationData);
2542 Если (!bSuccess)
2544   Записывает в OperationData->UpdateResult значение EUpdateResult::Error
2545   Вызывает FinishUpdateGlobal(OperationData)
2546   Завершает вызов без значения
2549 Вызывает InstancePrivate->BuildResources(OperationData, Instance)
2551 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2552   Вызывает InstancePrivate->RegenerateImportedModels(OperationData)
2555 Вызывает InstancePrivate->PostEditChangePropertyWithoutEditor()
2557 Если (FLogBenchmarkUtil::IsBenchmarkingReportingEnabled())
2560   Записывает в OperationData->UpdateEndPeakBytes значение UE::Mutable::Private::FGlobalMemoryCounter::GetPeak()
2562   Записывает в OperationData->UpdateEndRealPeakBytes значение OperationData->UpdateEndPeakBytes + OperationData->UpdateStartBytes
2566 Вызывает OperationData->ImageToPlatformDataMap.Empty()
2570 Вызывает SystemPrivate->MutableTaskGraph.AddGameThreadTask( TEXT("Task_Game_Callbacks"), [OperationData](float RemainingTime) { Task_Game_Callbacks(OperationData); })
```

<a id="sym-518178"></a>

## impl::Task_Game_ConvertResources::__anon3c5400d30e02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2573 · function

```
impl::Task_Game_ConvertResources::__anon3c5400d30e02(float RemainingTime)
```

Лямбда AST · строки 2573–2575

```
2572 Захват лямбды — [OperationData]
2574 Вызывает Task_Game_Callbacks(OperationData)
```

<a id="sym-518179"></a>

## impl::Task_Game_StartUpdate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2580 · function

```
void impl::Task_Game_StartUpdate(const TSharedRef<FUpdateContextPrivate> & Operation)
```

AST с фрагментами · строки 2580–2938

```
2582 Вызывает MUTABLE_CPUPROFILER_SCOPE(Task_Game_StartUpdate)
2584 Вызывает check(IsInGameThread())
2586 Записывает в Operation->StartUpdateTime значение FPlatformTime::Seconds()
2588 Записывает в Operation->UpdateStarted значение true
2589 Вызывает TRACE_BEGIN_REGION(UE_MUTABLE_UPDATE_REGION)
2592 Если (FLogBenchmarkUtil::IsBenchmarkingReportingEnabled() && GWorld)
2594   Записывает в Operation->bLevelBegunPlay значение GWorld->GetBegunPlay()
2597 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
2598 Если (!IsValid(System))
2600   Записывает в Operation->UpdateResult значение EUpdateResult::Error
2601   Вызывает FinishUpdateGlobal(Operation)
2602   Завершает вызов без значения
2605 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = System->GetPrivate();
2607 Объявляет — UCustomizableObject* Object = Operation->Object.Get();
2608 Если (!IsValid(Object))
2610   Записывает в Operation->UpdateResult значение EUpdateResult::Error
2611   Вызывает FinishUpdateGlobal(Operation)
2612   Завершает вызов без значения
2615 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*Object->GetName())
2617 Объявляет — UCustomizableObjectPrivate* ObjectPrivate = Object->GetPrivate();
2620 Если (ObjectPrivate->bLocked)
2622   Записывает в Operation->UpdateResult значение EUpdateResult::Error
2623   Вызывает FinishUpdateGlobal(Operation)
2624   Завершает вызов без значения
2627 Объявляет — UCustomizableObjectInstance* Instance = Operation->Instance.Get();
2628 Если (!IsValid(Instance))
2630   Записывает в Operation->UpdateResult значение EUpdateResult::Error
2631   Вызывает FinishUpdateGlobal(Operation)
2632   Завершает вызов без значения
2635 Ветка препроцессора — #if WITH_EDITOR
2636   Если (CVarMutableLogObjectMemoryOnUpdate.GetValueOnAnyThread())
2638     Вызывает ObjectPrivate->LogMemory()
2642 Объявляет — const UModelResources& ModelResources = Operation->Object->GetPrivate()->GetModelResourcesChecked();
2644 Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance->GetPrivate();
2645 Вызывает check(InstancePrivate)
2647 Объявляет — const int32 State = InstancePrivate->GetState();
2648 Объявляет — const FString& StateName = ObjectPrivate->GetStateName(State);
2649 Объявляет — const FMutableStateData* StateData = ModelResources.StateUIDataMap.Find(StateName);
2652 Ветка препроцессора — #if PLATFORM_SUPPORTS_TEXTURE_STREAMING
2653   Фрагмент с неоднозначным синтаксисом — if (!System->IsProgressiveMipStreamingEnabled() || !IStreamingManager::Get().IsTextureStreamingEnabled() ||
2655   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2656     Фрагмент с неоднозначным синтаксисом — ModelResources.bIsTextureStreamingDisabled || // Was streaming disabled at object-compilation time? #endif Operation->bBake) { Operation->bNeverStreamMips = true; } else { Operation->bNeverStreamMips = StateData ? StateData->bLiveUpdateMode || StateData->bDisableTextureStreaming : false; }
2666     Ветка препроцессора — #else
2667       Записывает в Operation->bNeverStreamMips значение true
2670   Записывает в Operation->MipsToSkip значение !Operation->bNeverStreamMips ? 255 : 0
2672   Записывает в Operation->bUseCaches значение Operation->bKeepOwnershipOfGeneratedResources && !Operation->bBake && !FLogBenchmarkUtil::IsBenchmarkingReportingEnabled() && CVarEnableCaches.GetValueOnGameThread()
2673   Записывает в Operation->bUseSkeletalMeshCache значение Operation->bUseCaches && Object->bEnableMeshCache && !Operation->bLiveUpdateMode && CVarEnableMeshCache.GetValueOnGameThread()
2674   Записывает в Operation->bUseResueTextureCache значение Operation->bUseCaches && Operation->bNeverStreamMips && CVarEnableMutableReuseInstanceTextures.GetValueOnGameThread()
2676   Записывает в Operation->Model значение ObjectPrivate->GetModel().ToSharedRef()
2678   Объявляет — UE::Tasks::FTask CacheRuntimeTexturesEvent = UE::Tasks::MakeCompletedTask<void>();
2680   Ветка препроцессора — #if WITH_EDITOR
2682     Объявляет — const TArray<TSoftObjectPtr<UTexture2D>>& RuntimeReferencedTextures = ModelResources.RuntimeReferencedTextures;
2683     Если (!RuntimeReferencedTextures.IsEmpty())
2685       Объявляет — UE::Tasks::FTaskEvent Event = UE::Tasks::FTaskEvent(TEXT("Texture"));
2686       Записывает в CacheRuntimeTexturesEvent значение Event
2688       Объявляет — TArray<FSoftObjectPath> Textures;
2689       Вызывает Textures.Reserve(RuntimeReferencedTextures.Num())
2690       Перебор — for (const TSoftObjectPtr<UTexture2D>& Texture : RuntimeReferencedTextures)
2692         Вызывает Textures.Add(Texture.ToSoftObjectPath())
2695       Вызывает SystemPrivate->StreamableManager->RequestAsyncLoad(Textures, FStreamableDelegate::CreateLambda([Operation, Event]() mutable { UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance(); if (!System) { Event.Trigger(); return; } UCustomizableObject* Object = Operation->Object.Get(); if (!Object) { Event.Trigger(); return; } const UModelResources& ModelResources = Object->GetPrivate()->GetModelResourcesChecked(); Operation->ExternalResourceProvider->CacheRuntimeReferencedImages(ModelResources.RuntimeReferencedTextures); Event.Trigger(); }))
2720   Если (FLogBenchmarkUtil::IsBenchmarkingReportingEnabled())
2723     Записывает в Operation->UpdateStartBytes значение UE::Mutable::Private::FGlobalMemoryCounter::GetAbsoluteCounter()
2725     Вызывает UE::Mutable::Private::FGlobalMemoryCounter::Zero()
2729   Вызывает check(SystemPrivate->Streamer != nullptr)
2730   Вызывает SystemPrivate->Streamer->PrepareStreamingForObject(Operation->Object.Get())
2732   Записывает в Operation->bLowPriorityTasksBlocked значение true
2733   Вызывает SystemPrivate->MutableTaskGraph.AllowLaunchingMutableTaskLowPriority(false, false)
2735   Объявляет — const TSharedPtr<UE::Mutable::Private::FSystem> MutableSystem = SystemPrivate->MutableSystem;
2737   Записывает в Operation->ExternalResourceProvider значение MakeShared<FUnrealMutableResourceProvider>()
2738   Записывает в Operation->PassthroughObjectLoader значение MakeShared<UE::Mutable::Private::FPassthroughObjectLoader>()
2740   Записывает в Operation->bLiveUpdateMode значение SystemPrivate->EnableMutableLiveUpdate && (StateData ? StateData->bLiveUpdateMode : false)
2742   Записывает в Operation->bStreamMeshLODs значение IsStreamingEnabled(*Object, State) && !Operation->bLiveUpdateMode && !Operation->bBake
2744   Объявляет — TSharedPtr<UE::Mutable::Private::FLiveInstanceLogger> UpdateInstanceLogger = MakeShared<UE::Mutable::Private::FLiveInstanceLogger>();
2745   Вызывает UpdateInstanceLogger->SetLogger(InstancePrivate->UpdateLogger)
2747   Записывает в Operation->Parameters значение Operation->GetCapturedDescriptor().GetParameters()
2750   Вызывает check(!Operation->bLiveUpdateMode || Operation->bNeverStreamMips)
2751   Вызывает check(!Operation->bLiveUpdateMode || Operation->MipsToSkip == 0)
2752   Вызывает check(!Operation->bLiveUpdateMode || !Operation->bStreamMeshLODs)
2754   Записывает в Operation->LiveInstance значение MutableSystem->NewInstance( Operation->Model, ObjectPrivate->ImageIdRegistry, ObjectPrivate->MaterialIdRegistry, ObjectPrivate->SkeletalMeshIdRegistry, Operation->ExternalResourceProvider, Operation->PassthroughObjectLoader, Operation->PixelFormatOverride, UpdateInstanceLogger)
2764   Записывает в Operation->LiveInstance->Parameters значение Operation->Parameters
2765   Записывает в Operation->LiveInstance->State значение Operation->GetCapturedDescriptor().GetState()
2767   Если (Operation->bLiveUpdateMode)
2769     Если (Instance->GetPrivate()->LiveInstance.IsValid())
2773       Записывает в Operation->LiveInstance->Cache значение Instance->GetPrivate()->LiveInstance->Cache
2775       Объявляет — const TSharedPtr<const UE::Mutable::Private::FParameters> PreviousParameters = Instance->GetPrivate()->LiveInstance->Parameters;
2776       Объявляет — const int32 PreviousState = Instance->GetPrivate()->LiveInstance->State;
2778       Записывает в Operation->bClearCacheLayer1 значение PreviousState != Operation->LiveInstance->State || UE::Mutable::Private::FSystem::CheckForUpdatedParameters(Operation->LiveInstance.ToSharedRef(), PreviousParameters)
2782     Записывает в Instance->GetPrivate()->LiveInstance значение Operation->LiveInstance
2784   Иначе
2786     Записывает в Instance->GetPrivate()->LiveInstance значение nullptr
2789   Вызывает MutableSystem->BeginUpdate_GameThread( Operation->LiveInstance.ToSharedRef(), UE::Mutable::Private::FSystem::AllLODs)
2794   Объявляет — TArray< UE::Tasks::FTask> Prerequisites;
2795   Вызывает Prerequisites.Add(CacheRuntimeTexturesEvent)
2797   Ветка препроцессора — #if WITH_EDITOR
2802     Объявляет — const int32 ParameterCount = Operation->Parameters->Values.Num();
2803     Цикл — for (int32 ParameterIndex = 0; ParameterIndex < ParameterCount; ++ParameterIndex)
2805       Объявляет — auto AddToPrerequisites = [SystemPrivate, &Prerequisites](USkeletalMesh* SkeletalMesh) -> void { // If the skeletal mesh is compiling wait for it to be done before proceeding if (SkeletalMesh && SkeletalMesh->IsCompiling()) { UE::Tasks::FTaskEvent Event { UE_SOURCE_LOCATION }; Prerequisites.Add(Event); SystemPrivate->MutableTaskGraph.AddGameThreadTask(TEXT("FinishMeshCompilation"), [ Event, SkeletalMesh = TStrongObjectPtr(SkeletalMesh) ](float) mutable { FSkinnedAssetCompilingManager::Get().FinishCompilation({ SkeletalMesh.Get() }); Event.Trigger(); }); } };
2825       Если (!Operation->Parameters->HasMultipleValues(ParameterIndex))
2828         Объявляет — UE::Mutable::Private::FParameterValue& ParameterValue = Operation->Parameters->Values[ParameterIndex];
2829         Если (TStrongObjectPtr<USkeletalMesh>* SkeletalMeshParameterValue = ParameterValue.TryGet<UE::Mutable::Private::FParamSkeletalMeshType>())
2831           Вызывает AddToPrerequisites(SkeletalMeshParameterValue->Get())
2834       Иначе
2836         Объявляет — const TMap<TArray<int32>, UE::Mutable::Private::FParameterValue>& MultiValueParameterData = Operation->Parameters->MultiValues[ParameterIndex];
2838         Объявляет — TArray<UE::Mutable::Private::FParameterValue> MultiDimensionalParameterValues;
2839         Вызывает MultiValueParameterData.GenerateValueArray(MultiDimensionalParameterValues)
2841         Перебор — for (UE::Mutable::Private::FParameterValue& MultiDimensionalParameterValue : MultiDimensionalParameterValues)
2843           Если (TStrongObjectPtr<USkeletalMesh>* MultiDimensionalSkeletalMeshParameterValue = MultiDimensionalParameterValue.TryGet<UE::Mutable::Private::FParamSkeletalMeshType>())
2845             Вызывает AddToPrerequisites(MultiDimensionalSkeletalMeshParameterValue->Get())
2853   Объявляет — UE::Tasks::FTask Mutable_GetSkeletalMeshesTask = SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_GetSkeletalMeshes"), [Operation]() { Task_Mutable_GetSkeletalMeshes(Operation); }, { Prerequisites});
2861   Объявляет — UE::Tasks::FTask Mutable_GetLODsTask = SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_GetLODs"), [Operation]() { Task_Mutable_GetLODs(Operation); }, { Mutable_GetSkeletalMeshesTask });
2869   Объявляет — UE::Tasks::FTask Mutable_GetSurfacesTask = SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_GetSurfaces"), [Operation]() { Task_Mutable_GetSurfaces(Operation); }, { Mutable_GetLODsTask });
2877   Объявляет — UE::Tasks::FTask Mutable_GetMaterialsTask = SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_GetMaterials"), [Operation]() { Task_Mutable_GetMaterials(Operation); }, { Mutable_GetSurfacesTask });
2885   Объявляет — UE::Tasks::FTask Mutable_PrepareSkeletonDataTask = SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_PrepareSkeletonData"), [Operation]() { Task_Mutable_PrepareSkeletonData(Operation); }, { Mutable_GetMaterialsTask });
2893   Объявляет — UE::Tasks::FTask Mutable_UpdateParameterRelevancy = SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_UpdateParameterRelevancy"), [Operation]() { Task_Mutable_UpdateParameterRelevancy(Operation); }, {Mutable_PrepareSkeletonDataTask});
2901   Объявляет — UE::Tasks::FTask Mutable_GetImageDescriptors_Task = SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_GetImageDescriptors"), [Operation]() { Task_Mutable_GetImageDescriptors(Operation); }, {Mutable_UpdateParameterRelevancy});
2909   Объявляет — UE::Tasks::FTask Mutable_GetImagesTask = SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_GetImages"), [Operation]() { Task_Mutable_GetImages(Operation); }, {Mutable_GetImageDescriptors_Task});
2917   Объявляет — UE::Tasks::FTask Mutable_PrepareTextures = SystemPrivate->MutableTaskGraph.AddMutableThreadTask( TEXT("Task_Mutable_PrepareTextures"), [Operation]() { Task_Mutable_PrepareTextures(Operation); }, {Mutable_GetImagesTask});
2927   Объявляет — UE::Tasks::FTask Game_LoadUnrealAssets = LoadAdditionalAssetsAndData(Operation);
2931   Вызывает SystemPrivate->MutableTaskGraph.AddGameThreadTask( TEXT("Task_Game_ConvertResources"), [Operation](float RemainingTime) { Task_Game_ConvertResources(Operation); }, {Game_LoadUnrealAssets, Mutable_PrepareTextures})
```

<a id="sym-518180"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d30f02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2696 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d30f02()
```

Лямбда AST · строки 2696–2714

```
2695 Захват лямбды — [Operation, Event]
2697 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
2698 Если (!System)
2700   Вызывает Event.Trigger()
2701   Завершает вызов без значения
2704 Объявляет — UCustomizableObject* Object = Operation->Object.Get();
2705 Если (!Object)
2707   Вызывает Event.Trigger()
2708   Завершает вызов без значения
2711 Объявляет — const UModelResources& ModelResources = Object->GetPrivate()->GetModelResourcesChecked();
2712 Вызывает Operation->ExternalResourceProvider->CacheRuntimeReferencedImages(ModelResources.RuntimeReferencedTextures)
2713 Вызывает Event.Trigger()
```

<a id="sym-518181"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31002

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2806 · function

```
void impl::Task_Game_StartUpdate::__anon3c5400d31002(USkeletalMesh* SkeletalMesh)
```

Лямбда AST · строки 2806–2823

```
2805 Захват лямбды — [SystemPrivate, &Prerequisites]
2808 Если (SkeletalMesh && SkeletalMesh->IsCompiling())
2810   Объявляет — UE::Tasks::FTaskEvent Event { UE_SOURCE_LOCATION };
2811   Вызывает Prerequisites.Add(Event)
2813   Вызывает SystemPrivate->MutableTaskGraph.AddGameThreadTask(TEXT("FinishMeshCompilation"), [ Event, SkeletalMesh = TStrongObjectPtr(SkeletalMesh) ](float) mutable { FSkinnedAssetCompilingManager::Get().FinishCompilation({ SkeletalMesh.Get() }); Event.Trigger(); })
```

<a id="sym-518182"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31002::__anon3c5400d31102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2818 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31002::__anon3c5400d31102(float)
```

Лямбда AST · строки 2818–2821

```
2814 Захват лямбды — [ Event, SkeletalMesh = TStrongObjectPtr(SkeletalMesh) ]
2819 Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation({ SkeletalMesh.Get() })
2820 Вызывает Event.Trigger()
```

<a id="sym-518183"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2856 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31202()
```

Лямбда AST · строки 2856–2858

```
2855 Захват лямбды — [Operation]
2857 Вызывает Task_Mutable_GetSkeletalMeshes(Operation)
```

<a id="sym-518184"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2859 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518184)

<a id="sym-518185"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2864 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31402()
```

Лямбда AST · строки 2864–2866

```
2863 Захват лямбды — [Operation]
2865 Вызывает Task_Mutable_GetLODs(Operation)
```

<a id="sym-518186"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2867 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31502()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518186)

<a id="sym-518187"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2872 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31602()
```

Лямбда AST · строки 2872–2874

```
2871 Захват лямбды — [Operation]
2873 Вызывает Task_Mutable_GetSurfaces(Operation)
```

<a id="sym-518188"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31702

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2875 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31702()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518188)

<a id="sym-518189"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31802

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2880 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31802()
```

Лямбда AST · строки 2880–2882

```
2879 Захват лямбды — [Operation]
2881 Вызывает Task_Mutable_GetMaterials(Operation)
```

<a id="sym-518190"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31902

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2883 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31902()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518190)

<a id="sym-518191"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31a02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2888 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31a02()
```

Лямбда AST · строки 2888–2890

```
2887 Захват лямбды — [Operation]
2889 Вызывает Task_Mutable_PrepareSkeletonData(Operation)
```

<a id="sym-518192"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31b02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2891 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31b02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518192)

<a id="sym-518193"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31c02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2896 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31c02()
```

Лямбда AST · строки 2896–2898

```
2895 Захват лямбды — [Operation]
2897 Вызывает Task_Mutable_UpdateParameterRelevancy(Operation)
```

<a id="sym-518194"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31d02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2899 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31d02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518194)

<a id="sym-518195"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31e02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2904 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31e02()
```

Лямбда AST · строки 2904–2906

```
2903 Захват лямбды — [Operation]
2905 Вызывает Task_Mutable_GetImageDescriptors(Operation)
```

<a id="sym-518196"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d31f02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2907 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d31f02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518196)

<a id="sym-518197"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d32002

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2912 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d32002()
```

Лямбда AST · строки 2912–2914

```
2911 Захват лямбды — [Operation]
2913 Вызывает Task_Mutable_GetImages(Operation)
```

<a id="sym-518198"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d32102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2915 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d32102()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518198)

<a id="sym-518199"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d32202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2920 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d32202()
```

Лямбда AST · строки 2920–2922

```
2919 Захват лямбды — [Operation]
2921 Вызывает Task_Mutable_PrepareTextures(Operation)
```

<a id="sym-518200"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d32302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2923 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d32302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518200)

<a id="sym-518201"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d32402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2934 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d32402(float RemainingTime)
```

Лямбда AST · строки 2934–2936

```
2933 Захват лямбды — [Operation]
2935 Вызывает Task_Game_ConvertResources(Operation)
```

<a id="sym-518202"></a>

## impl::Task_Game_StartUpdate::__anon3c5400d32502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2937 · function

```
impl::Task_Game_StartUpdate::__anon3c5400d32502(float RemainingTime)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518202)

<a id="sym-518203"></a>

## UCustomizableObjectSystemPrivate::UpdateTick

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 2942 · function

```
void UCustomizableObjectSystemPrivate::UpdateTick(const bool bBlocking)
```

AST · строки 2942–3007

```
2944 Вызывает TickPendingSetReferenceSkeletalMesh()
2946 Объявляет — bool bPendingCompilation = false;
2947 Ветка препроцессора — #if WITH_EDITOR
2948   Объявляет — ICustomizableObjectEditorModule* EditorModule = ICustomizableObjectEditorModule::Get();
2949   Записывает в bPendingCompilation значение EditorModule && EditorModule->GetNumCompileRequests() > 0
2952 Вызывает TickDiscardInstances()
2955 Если (!CurrentMutableOperation && bIsMutableEnabled && !bPendingCompilation)
2957   Объявляет — bool bUpdatingInstance = false;
2959   Вызывает MUTABLE_CPUPROFILER_SCOPE(UpdateTick_Queue)
2961   Цикл с условием — while (!bUpdatingInstance)
2963     Объявляет — FMutableInstanceUpdate InstanceUpdate;
2964     Если (!HighPriorityInstanceUpdates.TryPopFirst(InstanceUpdate))
2966       Выходит из ближайшего цикла или switch — break;
2969     Если (InstanceUpdate)
2971       Записывает в bUpdatingInstance значение TryStartUpdate(InstanceUpdate.ToSharedRef())
2973     Операция — --PendingInstanceUpdates
2976   Цикл с условием — while (!bUpdatingInstance)
2978     Объявляет — FMutableInstanceUpdate InstanceUpdate;
2979     Если (!LowPriorityInstanceUpdates.TryPopFirst(InstanceUpdate))
2981       Выходит из ближайшего цикла или switch — break;
2984     Если (InstanceUpdate)
2986       Записывает в bUpdatingInstance значение TryStartUpdate(InstanceUpdate.ToSharedRef())
2988     Операция — --PendingInstanceUpdates
2992   Если (!bUpdatingInstance)
2994     Вызывает TickAutomaticUpdateInstances()
2998   Вызывает UpdateMemoryLimit()
3001 Вызывает LogBenchmarkUtil.UpdateStats()
3003 Если (!bIsMutableEnabled && !CurrentMutableOperation)
3005   Вызывает FStreamingManagerCollection::Get().RemoveStreamingManager(this)
```

<a id="sym-518204"></a>

## UCustomizableObjectSystemPrivate::MainTick

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3010 · function

```
void UCustomizableObjectSystemPrivate::MainTick(const bool bBlocking)
```

AST с фрагментами · строки 3010–3050

```
3012 Вызывает MUTABLE_CPUPROFILER_SCOPE(UCustomizableObjectSystem::Tick)
3014 Вызывает check(IsInGameThread())
3017 Ветка препроцессора — #if UE_SERVER
3018   Завершает вызов без значения
3019   Ветка препроцессора — #else // !UE_SERVER
3021     Если (!IsValid(GetPublic()))
3023       Завершает вызов без значения
3026     Если (IsEngineExitRequested())
3029       Вызывает MutableTaskGraph.AllowLaunchingMutableTaskLowPriority(true, false)
3032       Завершает вызов без значения
3036     Если (!IsRunningCookCommandlet())
3038       Вызывает UpdateTick(bBlocking)
3041     Вызывает MutableTaskGraph.Tick()
3043     Если (ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
3045       Вызывает Module->Tick(bBlocking)
3048     Вызывает StreamableManager->Tick(bBlocking)
```

<a id="sym-518205"></a>

## UCustomizableObjectSystemPrivate::GetRemainingWork

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3053 · function

```
int32 UCustomizableObjectSystemPrivate::GetRemainingWork() const
```

AST · строки 3053–3088

```
3055 Ветка препроцессора — #if UE_SERVER
3056   Возвращает 0
3057   Ветка препроцессора — #else // !UE_SERVER
3059     Если (!IsValid(GetPublic()))
3061       Возвращает 0
3064     Если (IsEngineExitRequested())
3066       Возвращает 0
3069     Объявляет — int32 RemainingWork = 0;
3072     Если (!IsRunningCookCommandlet())
3074       Обновляет RemainingWork операцией += с CurrentMutableOperation.IsValid() + PendingInstanceUpdates
3077     Обновляет RemainingWork операцией += с MutableTaskGraph.GetRemainingWork()
3079     Если (ICustomizableObjectEditorModule* Module = ICustomizableObjectEditorModule::Get())
3081       Обновляет RemainingWork операцией += с Module->GetRemainingWork()
3084     Обновляет RemainingWork операцией += с StreamableManager->GetRemainingWork()
3086     Возвращает RemainingWork
```

<a id="sym-518206"></a>

## UCustomizableObjectSystem::IsUpdating

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3091 · function

```
bool UCustomizableObjectSystem::IsUpdating(const UCustomizableObjectInstance * Instance) const
```

AST · строки 3091–3099

```
3093 Если (!Instance)
3095   Возвращает false
3098 Возвращает GetPrivate()->IsUpdating(*Instance)
```

<a id="sym-518207"></a>

## UCustomizableObjectSystemPrivate::RegisterCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3103 · function

```
void UCustomizableObjectSystemPrivate::RegisterCustomizableObjectInstance(UCustomizableObjectInstance & Obj)
```

AST · строки 3103–3110

```
3105 Если (!Obj.IsTemplate())
3107   Вызывает check(!UCustomizableObjectSystemPrivate::CustomizableObjectInstances.Contains(&Obj))
3108   Вызывает UCustomizableObjectSystemPrivate::CustomizableObjectInstances.Add(&Obj)
```

<a id="sym-518208"></a>

## UCustomizableObjectSystemPrivate::UnregisterCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3113 · function

```
void UCustomizableObjectSystemPrivate::UnregisterCustomizableObjectInstance(UCustomizableObjectInstance & Obj)
```

AST · строки 3113–3122

```
3115 Если (!Obj.IsTemplate())
3117   Вызывает UCustomizableObjectSystemPrivate::CustomizableObjectInstances.RemoveSingleSwap(&Obj)
3118   Вызывает UCustomizableObjectSystemPrivate::PendingSetReferenceSkeletalMesh.RemoveSingleSwap(&Obj)
3119   Вызывает UCustomizableObjectSystemPrivate::GeneratedInstances.RemoveSingleSwap(&Obj)
3120   Вызывает UCustomizableObjectSystemPrivate::AutomaticUpdateInstances.RemoveSingleSwap(&Obj)
```

<a id="sym-518209"></a>

## UCustomizableObjectSystemPrivate::RegisterInstanceToPendinSetReferenceSkeletalMeshList

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3128 · function

```
void UCustomizableObjectSystemPrivate::RegisterInstanceToPendinSetReferenceSkeletalMeshList(UCustomizableObjectInstance & Obj)
```

AST · строки 3128–3134

```
3130 Если (!Obj.IsTemplate())
3132   Вызывает UCustomizableObjectSystemPrivate::PendingSetReferenceSkeletalMesh.AddUnique(&Obj)
```

<a id="sym-518210"></a>

## UCustomizableObjectSystemPrivate::RegisterInstanceToGeneratedList

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3137 · function

```
void UCustomizableObjectSystemPrivate::RegisterInstanceToGeneratedList(UCustomizableObjectInstance & Obj)
```

AST · строки 3137–3143

```
3139 Если (!Obj.IsTemplate())
3141   Вызывает UCustomizableObjectSystemPrivate::GeneratedInstances.AddUnique(&Obj)
```

<a id="sym-518211"></a>

## UCustomizableObjectSystemPrivate::UnregisterInstancefromGeneratedList

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3146 · function

```
void UCustomizableObjectSystemPrivate::UnregisterInstancefromGeneratedList(UCustomizableObjectInstance & Obj)
```

AST · строки 3146–3152

```
3148 Если (!Obj.IsTemplate())
3150   Вызывает UCustomizableObjectSystemPrivate::GeneratedInstances.RemoveSingleSwap(&Obj)
```

<a id="sym-518212"></a>

## UCustomizableObjectSystemPrivate::RegisterInstanceToAutomaticUpdateList

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3155 · function

```
void UCustomizableObjectSystemPrivate::RegisterInstanceToAutomaticUpdateList(UCustomizableObjectInstance & Obj)
```

AST · строки 3155–3161

```
3157 Если (!Obj.IsTemplate())
3159   Вызывает UCustomizableObjectSystemPrivate::AutomaticUpdateInstances.AddUnique(&Obj)
```

<a id="sym-518213"></a>

## UCustomizableObjectSystemPrivate::UnregisterInstanceFromAutomaticUpdateList

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3164 · function

```
void UCustomizableObjectSystemPrivate::UnregisterInstanceFromAutomaticUpdateList(UCustomizableObjectInstance & Obj)
```

AST · строки 3164–3170

```
3166 Если (!Obj.IsTemplate())
3168   Вызывает UCustomizableObjectSystemPrivate::AutomaticUpdateInstances.RemoveSingleSwap(&Obj)
```

<a id="sym-518214"></a>

## UCustomizableObjectSystemPrivate::TickPendingSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3173 · function

```
void UCustomizableObjectSystemPrivate::TickPendingSetReferenceSkeletalMesh()
```

AST · строки 3173–3230

```
3175 Вызывает MUTABLE_CPUPROFILER_SCOPE(TickPendingSetReferenceSkeletalMesh)
3177 Цикл — for (int32 Index = PendingSetReferenceSkeletalMesh.Num() - 1; Index >= 0; --Index)
3179   Объявляет — UCustomizableObjectInstance* Instance = PendingSetReferenceSkeletalMesh.Pop(EAllowShrinking::No);
3180   Если (!IsValid(Instance))
3182     Переходит к следующей итерации — continue;
3185   Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance->GetPrivate();
3187   Объявляет — UCustomizableObject* Object = Instance->GetCustomizableObject();
3188   Если (!Object || !Object->bEnableUseRefSkeletalMeshAsPlaceholder)
3190     Переходит к следующей итерации — continue;
3193   Перебор — for (UCustomizableObjectInstanceUsage* InstanceUsage : InstancePrivate->InstanceUsages)
3195     Если (!IsValid(InstanceUsage))
3197       Переходит к следующей итерации — continue;
3200     Объявляет — UCustomizableObjectInstanceUsagePrivate* InstanceUsagePrivate = InstanceUsage->GetPrivate();
3202     Если (!InstanceUsagePrivate->bPendingSetReferenceSkeletalMesh)
3204       Переходит к следующей итерации — continue;
3207     Если (InstanceUsage->GetSkipSetReferenceSkeletalMesh())
3209       Переходит к следующей итерации — continue;
3212     Объявляет — USkeletalMeshComponent* Parent = Cast<USkeletalMeshComponent>(InstanceUsage->GetAttachParent());
3213     Если (!Parent)
3215       Переходит к следующей итерации — continue;
3218     Объявляет — const FName& ComponentName = InstanceUsage->GetComponentName();
3219     Если (USkeletalMesh* ReferenceSkeletalMesh = Object->GetComponentMeshReferenceSkeletalMesh(ComponentName))
3221       Вызывает Parent->EmptyOverrideMaterials()
3222       Вызывает Parent->SetSkeletalMesh(ReferenceSkeletalMesh)
3225     Записывает в InstanceUsagePrivate->bPendingSetReferenceSkeletalMesh значение false
3229 Вызывает PendingSetReferenceSkeletalMesh.Shrink()
```

<a id="sym-518215"></a>

## UCustomizableObjectSystemPrivate::TickDiscardInstances

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3233 · function

```
void UCustomizableObjectSystemPrivate::TickDiscardInstances()
```

AST · строки 3233–3284

```
3235 Если (!bGenerateInstancesWithinRange)
3237   Завершает вызов без значения
3240 Вызывает MUTABLE_CPUPROFILER_SCOPE(TickDiscardInstances)
3242 Вызывает UpdateViewLocations()
3244 Объявляет — int32 MaxNumInstancesToDiscard = CVarMaxNumInstancesToDiscardPerTick.GetValueOnGameThread();
3246 Объявляет — constexpr int32 NumInstancesPerTick = 25;
3247 Объявляет — const int32 NumInstances = GeneratedInstances.Num();
3248 Объявляет — int32 NumRemainingInstances = FMath::Min(NumInstances, NumInstancesPerTick);
3250 Цикл с условием — while (NumRemainingInstances > 0)
3252   Операция — --NumRemainingInstances
3254   Записывает в DiscardIndex значение DiscardIndex < GeneratedInstances.Num() ? DiscardIndex : 0
3256   Объявляет — UCustomizableObjectInstance* Instance = GeneratedInstances[DiscardIndex];
3257   Операция — ++DiscardIndex
3259   Если (!IsValid(Instance))
3261     Переходит к следующей итерации — continue;
3264   Если (IsDiscardedByDistance(*Instance))
3266     Вызывает DiscardInstance(*Instance)
3268     Вызывает GeneratedInstances.RemoveSingleSwap(Instance, EAllowShrinking::No)
3269     Операция — --DiscardIndex
3271     Вызывает AutomaticUpdateInstances.AddUnique(Instance)
3273     Если (--MaxNumInstancesToDiscard == 0)
3275       Выходит из ближайшего цикла или switch — break;
3280 Если (GeneratedInstances.Num() < (GeneratedInstances.GetAllocatedSize() / 2) / GeneratedInstances.GetTypeSize())
3282   Вызывает GeneratedInstances.Shrink()
```

<a id="sym-518216"></a>

## UCustomizableObjectSystemPrivate::TickAutomaticUpdateInstances

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3287 · function

```
void UCustomizableObjectSystemPrivate::TickAutomaticUpdateInstances()
```

AST · строки 3287–3326

```
3289 Вызывает MUTABLE_CPUPROFILER_SCOPE(TickAutomaticUpdateInstances)
3291 Объявляет — constexpr int32 NumInstancesPerTick = 50;
3293 Объявляет — const int32 NumInstances = AutomaticUpdateInstances.Num();
3294 Объявляет — int32 NumRemainingInstances = FMath::Min(NumInstances, NumInstancesPerTick);
3296 Цикл с условием — while (NumRemainingInstances > 0)
3298   Операция — --NumRemainingInstances
3299   Записывает в AutomaticUpdateIndex значение AutomaticUpdateIndex < AutomaticUpdateInstances.Num() ? AutomaticUpdateIndex : 0
3301   Объявляет — UCustomizableObjectInstance* Instance = AutomaticUpdateInstances[AutomaticUpdateIndex];
3302   Операция — ++AutomaticUpdateIndex
3304   Если (!IsValid(Instance))
3306     Переходит к следующей итерации — continue;
3309   Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance->GetPrivate();
3311   Объявляет — const bool bNeedsAutomaticUpdate = InstancePrivate->SkeletalMeshStatus != ESkeletalMeshStatus::Error && !IsDiscardedByDistance(*Instance);
3314   Если (bNeedsAutomaticUpdate && TryStartAutomaticUpdateForInstance(*Instance))
3316     Вызывает AutomaticUpdateInstances.RemoveSingleSwap(Instance, EAllowShrinking::No)
3317     Операция — --AutomaticUpdateIndex
3318     Выходит из ближайшего цикла или switch — break;
3322 Если (AutomaticUpdateInstances.Num() < (AutomaticUpdateInstances.GetAllocatedSize() / 2) / AutomaticUpdateInstances.GetTypeSize())
3324   Вызывает AutomaticUpdateInstances.Shrink()
```

<a id="sym-518217"></a>

## UCustomizableObjectSystemPrivate::IsUsingBenchmarkingSettings

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3329 · function

```
bool UCustomizableObjectSystemPrivate::IsUsingBenchmarkingSettings()
```

AST · строки 3329–3332

```
3331 Возвращает bUseBenchmarkingSettings
```

<a id="sym-518218"></a>

## UCustomizableObjectSystemPrivate::SetUsageOfBenchmarkingSettings

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3335 · function

```
void UCustomizableObjectSystemPrivate::SetUsageOfBenchmarkingSettings(bool bUseBenchmarkingOptimizedSettings)
```

Выполняет присваивание bUseBenchmarkingSettings из bUseBenchmarkingOptimizedSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3335–3338

```
3337 Записывает в bUseBenchmarkingSettings значение bUseBenchmarkingOptimizedSettings
```

<a id="sym-518219"></a>

## UCustomizableObjectSystem::GetNumInstances

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3342 · function

```
int32 UCustomizableObjectSystem::GetNumInstances() const
```

AST · строки 3342–3350

```
3344 Объявляет — int32 NumInstances;
3345 Объявляет — int32 NumBuiltInstances;
3346 Объявляет — int32 NumAllocatedSkeletalMeshes;
3347 Вызывает GetPrivate()->LogBenchmarkUtil.GetInstancesStats(NumInstances, NumBuiltInstances, NumAllocatedSkeletalMeshes)
3349 Возвращает NumBuiltInstances
```

<a id="sym-518220"></a>

## UCustomizableObjectSystem::GetNumPendingInstances

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3353 · function

```
int32 UCustomizableObjectSystem::GetNumPendingInstances() const
```

AST · строки 3353–3356

```
3355 Возвращает GetPrivate()->PendingInstanceUpdates
```

<a id="sym-518221"></a>

## UCustomizableObjectSystem::GetTotalInstances

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3359 · function

```
int32 UCustomizableObjectSystem::GetTotalInstances() const
```

AST · строки 3359–3362

```
3361 Возвращает UCustomizableObjectSystemPrivate::GetCustomizableObjectInstances().Num()
```

<a id="sym-518222"></a>

## UCustomizableObjectSystem::GetTextureMemoryUsed

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3365 · function

```
int64 UCustomizableObjectSystem::GetTextureMemoryUsed() const
```

AST · строки 3365–3368

```
3367 Возвращает GetPrivate()->LogBenchmarkUtil.TextureGPUSize.GetValue()
```

<a id="sym-518223"></a>

## UCustomizableObjectSystem::GetAverageBuildTime

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3371 · function

```
int32 UCustomizableObjectSystem::GetAverageBuildTime() const
```

AST · строки 3371–3374

```
3373 Возвращает GetPrivate()->LogBenchmarkUtil.InstanceBuildTimeAvrg.GetValue() * 1000
```

<a id="sym-518224"></a>

## UCustomizableObjectSystem::IsSupport16BitBoneIndexEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3378 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UCustomizableObjectSystem::IsSupport16BitBoneIndexEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3378–3381

```
3380 Возвращает true
```

<a id="sym-518225"></a>

## UCustomizableObjectSystem::IsProgressiveMipStreamingEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3385 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UCustomizableObjectSystem::IsProgressiveMipStreamingEnabled() const
```

AST · строки 3385–3388

```
3387 Возвращает GetPrivate()->EnableMutableProgressiveMipStreaming != 0
```

<a id="sym-518226"></a>

## UCustomizableObjectSystem::SetProgressiveMipStreamingEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3391 · function

```
void UCustomizableObjectSystem::SetProgressiveMipStreamingEnabled(bool bIsEnabled)
```

AST · строки 3391–3394

```
3393 Записывает в GetPrivate()->EnableMutableProgressiveMipStreaming значение bIsEnabled ? 1 : 0
```

<a id="sym-518227"></a>

## UCustomizableObjectSystem::SetGenerateInstancesWithinRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3397 · function

```
void UCustomizableObjectSystem::SetGenerateInstancesWithinRange(bool bActive)
```

AST · строки 3397–3400

```
3399 Записывает в GetPrivate()->bGenerateInstancesWithinRange значение bActive
```

<a id="sym-518228"></a>

## UCustomizableObjectSystem::SetInstanceGenerationRange

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3403 · function

```
void UCustomizableObjectSystem::SetInstanceGenerationRange(float GenerationRange)
```

AST · строки 3403–3406

```
3405 Записывает в GetPrivate()->GenerationRangeSquare значение GenerationRange * GenerationRange
```

<a id="sym-518229"></a>

## UCustomizableObjectSystem::AddViewCenter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3409 · function

```
void UCustomizableObjectSystem::AddViewCenter(const AActor * const InViewCenter)
```

AST · строки 3409–3415

```
3411 Если (IsValid(InViewCenter))
3413   Вызывает GetPrivate()->ViewCenters.Add(InViewCenter)
```

<a id="sym-518230"></a>

## UCustomizableObjectSystem::RemoveViewCenter

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3418 · function

```
void UCustomizableObjectSystem::RemoveViewCenter(const AActor * const InViewCenter)
```

AST · строки 3418–3424

```
3420 Если (IsValid(InViewCenter))
3422   Вызывает GetPrivate()->ViewCenters.Remove(InViewCenter)
```

<a id="sym-518231"></a>

## UCustomizableObjectSystem::ClearViewCenters

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3427 · function

```
void UCustomizableObjectSystem::ClearViewCenters()
```

AST · строки 3427–3430

```
3429 Вызывает GetPrivate()->ViewCenters.Empty()
```

<a id="sym-518232"></a>

## UCustomizableObjectSystem::AddUncompiledCOWarning

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3433 · function

```
void UCustomizableObjectSystem::AddUncompiledCOWarning(const UCustomizableObject & InObject,FString const * OptionalLogInfo)
```

AST · строки 3433–3474

```
3435 Объявляет — FString Msg;
3436 Обновляет Msg операцией += с FString::Printf(TEXT("Warning: Customizable Object [%s] not loaded or compiled."), *InObject.GetName())
3438 Ветка препроцессора — #if WITH_EDITOR
3440   Если (GetPrivate()->UncompiledCustomizableObjectIds.Find(InObject.GetPrivate()->GetVersionId()) != INDEX_NONE)
3442     Завершает вызов без значения
3446   Вызывает GetPrivate()->UncompiledCustomizableObjectIds.Add(InObject.GetPrivate()->GetVersionId())
3448   Объявляет — FMessageLog MessageLog("Mutable");
3449   Вызывает MessageLog.Warning(FText::FromString(Msg))
3451   Если (!GetPrivate()->UncompiledCustomizableObjectsNotificationPtr.IsValid())
3453     Объявляет — FNotificationInfo Info(FText::FromString("Customizable Object/s not loaded or compiled. Please, check the Message Log - Mutable for more information."));
3454     Записывает в Info.bFireAndForget значение true
3455     Записывает в Info.bUseThrobber значение true
3456     Записывает в Info.FadeOutDuration значение 1.0f
3457     Записывает в Info.ExpireDuration значение 5.0f
3459     Записывает в GetPrivate()->UncompiledCustomizableObjectsNotificationPtr значение FSlateNotificationManager::Get().AddNotification(Info)
3462   Объявляет — const FString ErrorString = FString::Printf( TEXT("Customizable Object [%s] not loaded or not compiled. Compile via the editor or via code before instancing.  %s"), *InObject.GetName(), OptionalLogInfo ? **OptionalLogInfo : TEXT(""));
3466   Ветка препроцессора — #else // !WITH_EDITOR
3467     Объявляет — const FString ErrorString = FString::Printf( TEXT("Customizable Object [%s] not loaded or compiled. This is not an Editor build, so this is an unrecoverable bad state; could be due to code or a cook failure.  %s"), *InObject.GetName(), OptionalLogInfo ? **OptionalLogInfo : TEXT(""));
3473 Вызывает UE_LOGF(LogMutable, Error, "%ls", *ErrorString)
```

<a id="sym-518233"></a>

## UCustomizableObjectSystem::EnableBenchmark

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3477 · function

```
void UCustomizableObjectSystem::EnableBenchmark()
```

Передаёт управление FLogBenchmarkUtil::SetBenchmarkReportingStateOverride с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 3477–3481

```
3480 Вызывает FLogBenchmarkUtil::SetBenchmarkReportingStateOverride(true)
```

<a id="sym-518234"></a>

## UCustomizableObjectSystem::EndBenchmark

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3484 · function

```
void UCustomizableObjectSystem::EndBenchmark()
```

Передаёт управление FLogBenchmarkUtil::SetBenchmarkReportingStateOverride с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 3484–3488

```
3487 Вызывает FLogBenchmarkUtil::SetBenchmarkReportingStateOverride(false)
```

<a id="sym-518235"></a>

## UCustomizableObjectSystem::ShouldClearWorkingMemoryOnUpdateEnd

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3491 · function

```
bool UCustomizableObjectSystem::ShouldClearWorkingMemoryOnUpdateEnd()
```

AST · строки 3491–3494

```
3493 Возвращает UCustomizableObjectSystemPrivate::IsUsingBenchmarkingSettings() ? true : CVarClearWorkingMemoryOnUpdateEnd.GetValueOnAnyThread()
```

<a id="sym-518236"></a>

## UCustomizableObjectSystem::SetWorkingMemory

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3497 · function

```
void UCustomizableObjectSystem::SetWorkingMemory(int32 KBytes)
```

AST · строки 3497–3501

```
3499 Вызывает CVarWorkingMemoryKB->Set( KBytes )
3500 Вызывает UE_LOGF(LogMutable, Log, "Working Memory set to %i kilobytes.", KBytes)
```

<a id="sym-518237"></a>

## UCustomizableObjectSystem::GetWorkingMemory

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3504 · function

```
int32 UCustomizableObjectSystem::GetWorkingMemory() const
```

AST · строки 3504–3507

```
3506 Возвращает UCustomizableObjectSystemPrivate::IsUsingBenchmarkingSettings() ? 16384 : CVarWorkingMemoryKB->GetInt()
```

<a id="sym-518238"></a>

## UCustomizableObjectSystemPrivate::OnMutableEnabledChanged

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3510 · function

```
void UCustomizableObjectSystemPrivate::OnMutableEnabledChanged(IConsoleVariable * MutableEnabled)
```

AST · строки 3510–3532

```
3512 Если (!UCustomizableObjectSystem::IsCreated())
3514   Завершает вызов без значения
3517 Объявляет — UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstance();
3518 Объявляет — UCustomizableObjectSystemPrivate* SystemPrivate = System->GetPrivate();
3520 Если (bIsMutableEnabled)
3522   Ветка препроцессора — #if !UE_SERVER
3523     Вызывает FStreamingManagerCollection::Get().RemoveStreamingManager(SystemPrivate)
3524     Вызывает FStreamingManagerCollection::Get().AddStreamingManager(SystemPrivate)
3526     Если (!SystemPrivate->TickWarningsDelegateHandle.IsValid())
3528       Записывает в SystemPrivate->TickWarningsDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&TickWarnings), OnScreenWarningsTickerTime)
```

<a id="sym-518239"></a>

## UCustomizableObjectSystemPrivate::TryStartUpdate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3535 · function

```
bool UCustomizableObjectSystemPrivate::TryStartUpdate(const TSharedRef<FUpdateContextPrivate> & Context)
```

AST · строки 3535–3586

```
3537 Вызывает MUTABLE_CPUPROFILER_SCOPE(TryStartUpdate)
3539 Вызывает check(!CurrentMutableOperation)
3541 Объявляет — UCustomizableObjectInstance* Instance = Context->Instance.Get();
3542 Если (!CanUpdate(Instance))
3544   Записывает в Context->UpdateResult значение EUpdateResult::Error
3545   Вызывает FinishUpdateGlobal(Context)
3546   Возвращает false
3549 Объявляет — UCustomizableInstancePrivate* InstancePrivate = Instance->GetPrivate();
3550 Вызывает InstancePrivate->ClearCOInstanceFlags(ECOInstanceFlags::HasPendingHighPriorityUpdate | ECOInstanceFlags::HasPendingLowPriorityUpdate)
3553 Если (IsDiscardedByDistance(*Instance))
3555   Записывает в Context->UpdateResult значение EUpdateResult::ErrorDiscarded
3556   Вызывает FinishUpdateGlobal(Context)
3557   Возвращает false
3561 Если (Context->GetCapturedDescriptorHash() == InstancePrivate->CommittedDescriptorHash)
3563   Если (CVarEnableUpdateOptimization.GetValueOnGameThread())
3565     Записывает в Context->bOptimizedUpdate значение true
3569     Вызывает UpdateSkeletalMesh(Context)
3570     Записывает в Context->UpdateResult значение Context->AttachedParentUpdated.IsEmpty() ? EUpdateResult::ErrorOptimized : EUpdateResult::Success
3572     Вызывает FinishUpdateGlobal(Context)
3573     Возвращает true
3575   Иначе
3577     Вызывает UpdateSkeletalMesh(Context)
3578     Вызывает FinishUpdateGlobal(Context)
3579     Возвращает true
3583 Вызывает StartUpdate(Context)
3585 Возвращает true
```

<a id="sym-518240"></a>

## UCustomizableObjectSystemPrivate::TryStartAutomaticUpdateForInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3589 · function

```
bool UCustomizableObjectSystemPrivate::TryStartAutomaticUpdateForInstance(UCustomizableObjectInstance & Instance)
```

AST · строки 3589–3622

```
3591 Вызывает MUTABLE_CPUPROFILER_SCOPE(TryStartAutomaticUpdateForInstance)
3593 Вызывает TryAutomaticCompilation(&Instance)
3595 Вызывает check(!CurrentMutableOperation)
3597 Если (!CanUpdate(&Instance))
3599   Возвращает false
3602 Объявляет — const TSharedRef<FUpdateContextPrivate> Context = MakeShared<FUpdateContextPrivate>();
3603 Записывает в Context->Instance значение &Instance
3604 Вызывает Context->Init(true)
3606 Если (Context->GetCapturedDescriptorHash() == Instance.GetPrivate()->CommittedDescriptorHash)
3608   Записывает в Context->bOptimizedUpdate значение true
3612   Вызывает UpdateSkeletalMesh(Context)
3613   Записывает в Context->UpdateResult значение Context->AttachedParentUpdated.IsEmpty() ? EUpdateResult::ErrorOptimized : EUpdateResult::Success
3615   Вызывает FinishUpdateGlobal(Context)
3616   Возвращает true
3619 Вызывает StartUpdate(Context)
3621 Возвращает true
```

<a id="sym-518241"></a>

## UCustomizableObjectSystemPrivate::StartUpdate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3625 · function

```
void UCustomizableObjectSystemPrivate::StartUpdate(const TSharedRef<FUpdateContextPrivate> & Context)
```

AST · строки 3625–3662

```
3627 Если (FPlatformTime::Seconds() > LogStartedUpdateUnmute)
3629   Вызывает MUTABLE_CPUPROFILER_SCOPE(LogStartedUpdate)
3631   Объявляет — UCustomizableObjectInstance* Instance = Context->Instance.Get();
3632   Объявляет — const UCustomizableObject* Object = Context->Object.Get();
3633   Объявляет — const FName AssetName = !Instance->HasAnyFlags(RF_Transient) ? Instance->GetFName() : Object->GetFName();
3635   Объявляет — FString Message = FString::Printf(TEXT("Started Update Skeletal Mesh Async. CO/COI = %s"), *AssetName.ToString());
3636   Вызывает LogUpdateMessage(Message, ELogVerbosity::Log, Instance)
3638   Объявляет — const float CurrentTime = FPlatformTime::Seconds();
3639   Объявляет — constexpr float LogInterval = 1.0 / 2.0;
3640   Объявляет — const bool bMute = CurrentTime - LogStartedUpdateLast < LogInterval;
3641   Записывает в LogStartedUpdateLast значение CurrentTime
3643   Если (bMute)
3645     Вызывает UE_LOGF(LogMutable, Log, "Disabling \"Started Update Skeletal Mesh Async\" log during 5 seconds due to spam")
3646     Записывает в LogStartedUpdateUnmute значение CurrentTime + 5.0
3651 Вызывает UpdateMemoryLimit()
3653 Записывает в CurrentMutableOperation значение Context
3655 Вызывает MutableTaskGraph.AddGameThreadTask( TEXT("Task_Game_StartUpdate"), [Context](float RemainingTime) { impl::Task_Game_StartUpdate(Context); }, { LastUpdateMutableTask })
```

<a id="sym-518242"></a>

## UCustomizableObjectSystemPrivate::StartUpdate::__anon3c5400d32602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3658 · function

```
UCustomizableObjectSystemPrivate::StartUpdate::__anon3c5400d32602(float RemainingTime)
```

Лямбда AST · строки 3658–3660

```
3657 Захват лямбды — [Context]
3659 Вызывает impl::Task_Game_StartUpdate(Context)
```

<a id="sym-518243"></a>

## UCustomizableObjectSystemPrivate::StartUpdate::__anon3c5400d32702

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3661 · function

```
UCustomizableObjectSystemPrivate::StartUpdate::__anon3c5400d32702(float RemainingTime)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518243)

<a id="sym-518244"></a>

## UCustomizableObjectSystemPrivate::IsUpdating

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3665 · function

```
bool UCustomizableObjectSystemPrivate::IsUpdating(const UCustomizableObjectInstance & Instance) const
```

AST · строки 3665–3673

```
3667 Если (CurrentMutableOperation && CurrentMutableOperation->Instance.Get() == &Instance)
3669   Возвращает true
3672 Возвращает false
```

<a id="sym-518245"></a>

## UCustomizableObjectSystemPrivate::UpdateResourceStreaming

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3676 · function

```
void UCustomizableObjectSystemPrivate::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything)
```

Передаёт управление MainTick с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 3676–3679

```
3678 Вызывает MainTick(false)
```

<a id="sym-518246"></a>

## UCustomizableObjectSystemPrivate::BlockTillAllRequestsFinished

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3682 · function

```
int32 UCustomizableObjectSystemPrivate::BlockTillAllRequestsFinished(float TimeLimit,bool bLogResults)
```

AST · строки 3682–3711

```
3684 Объявляет — const double BlockEndTime = FPlatformTime::Seconds() + TimeLimit;
3686 Объявляет — int32 LocalRemainingWork = TNumericLimits<int32>::Max();
3688 Если (TimeLimit == 0.0f)
3690   Цикл с условием — while (LocalRemainingWork > 0)
3692     Вызывает MainTick(true)
3693     Записывает в LocalRemainingWork значение GetRemainingWork()
3696 Иначе
3698   Цикл с условием — while (LocalRemainingWork > 0)
3700     Если (FPlatformTime::Seconds() > BlockEndTime)
3702       Возвращает LocalRemainingWork
3705     Вызывает MainTick(true)
3706     Записывает в LocalRemainingWork значение GetRemainingWork()
3710 Возвращает 0
```

<a id="sym-518247"></a>

## UCustomizableObjectSystemPrivate::LogUpdateMessage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3714 · function

```
void UCustomizableObjectSystemPrivate::LogUpdateMessage(const FString & Message,ELogVerbosity::Type Verbosity,UCustomizableObjectInstance * Instance,bool bClearMessageList)
```

AST · строки 3714–3766

```
3716 Выбор ветви — switch (Verbosity)
3718   Ветка ELogVerbosity::Error
3719     Вызывает UE_LOGF(LogMutable, Error, "%ls", *Message)
3720     Выходит из ближайшего цикла или switch — break;
3721   Ветка ELogVerbosity::Warning
3722     Вызывает UE_LOGF(LogMutable, Warning, "%ls", *Message)
3723     Выходит из ближайшего цикла или switch — break;
3724   Ветка ELogVerbosity::Verbose
3725     Вызывает UE_LOGF(LogMutable, Verbose, "%ls", *Message)
3726     Выходит из ближайшего цикла или switch — break;
3727   Ветка ELogVerbosity::Display
3728     Вызывает UE_LOGF(LogMutable, Verbose, "%ls", *Message)
3729     Выходит из ближайшего цикла или switch — break;
3730   Ветка ELogVerbosity::Log
3731   Ветка default
3732     Вызывает UE_LOGF(LogMutable, Log, "%ls", *Message)
3733     Выходит из ближайшего цикла или switch — break;
3736 Если (Instance && Instance->GetPrivate()->UpdateLogger)
3738   Если (bClearMessageList)
3740     Вызывает Instance->GetPrivate()->UpdateLogger->ClearLogMessageList()
3744   Объявляет — EMessageSeverity::Type MessageSeverity;
3746   Выбор ветви — switch(Verbosity)
3748     Ветка ELogVerbosity::Error
3749       Записывает в MessageSeverity значение EMessageSeverity::Error
3750       Выходит из ближайшего цикла или switch — break;
3751     Ветка ELogVerbosity::Warning
3752       Записывает в MessageSeverity значение EMessageSeverity::Warning
3753       Выходит из ближайшего цикла или switch — break;
3754     Ветка ELogVerbosity::Verbose
3755     Ветка ELogVerbosity::Log
3756     Ветка ELogVerbosity::Display
3757     Ветка default
3758       Записывает в MessageSeverity значение EMessageSeverity::Info
3759       Выходит из ближайшего цикла или switch — break;
3762   Объявляет — TSharedRef<FTokenizedMessage> LogMessage = FTokenizedMessage::Create(MessageSeverity, FText::FromString(Message));
3763   Вызывает LogMessage->SetIndentationLevel(MessageSeverity == EMessageSeverity::Info ? 0 : 1)
3764   Вызывает Instance->GetPrivate()->UpdateLogger->LogMessage(LogMessage)
```

<a id="sym-518248"></a>

## CalculateMorphNumVertices

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3768 · function

```
int32 CalculateMorphNumVertices(TConstArrayView<uint32> MorphHeadersDataView)
```

AST · строки 3768–3793

```
3770 Объявляет — using namespace UE::MorphTargetVertexCodec;
3772 Если (MorphHeadersDataView.Num() == 0)
3774   Возвращает 0
3777 Объявляет — int32 NumBatches = MorphHeadersDataView.Num() / UE::MorphTargetVertexCodec::NumBatchHeaderDwords;
3779 Объявляет — int32 NumMorphVertices = 0;
3780 Цикл — for (int32 BatchHeaderIndex = 0; BatchHeaderIndex < NumBatches; ++BatchHeaderIndex)
3782   Объявляет — TConstArrayView<uint32> BatchHeaderData( MorphHeadersDataView.GetData() + BatchHeaderIndex * UE::MorphTargetVertexCodec::NumBatchHeaderDwords, UE::MorphTargetVertexCodec::NumBatchHeaderDwords);
3786   Объявляет — FDeltaBatchHeader BatchHeader;
3787   Вызывает ReadHeader(BatchHeader, BatchHeaderData)
3789   Обновляет NumMorphVertices операцией += с BatchHeader.NumElements
3792 Возвращает NumMorphVertices
```

<a id="sym-518249"></a>

## ReconstructMorphTargetsFromMeshCompressedData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3796 · function

```
void ReconstructMorphTargetsFromMeshCompressedData(const UE::Mutable::Private::FMesh & Mesh,TArray<FMorphTargetCompressedLODModel> & OutMorphTargets,UE::Mutable::Private::EMorphUsageFlags UsageFilter)
```

AST · строки 3796–3857

```
3798 Вызывает MUTABLE_CPUPROFILER_SCOPE(ReconstructMorphTargetsFromMeshCompressedData_ToCompressed)
3800 Объявляет — using namespace UE::MorphTargetVertexCodec;
3802 Объявляет — const int32 NumMorphs = Mesh.Morph.Names.Num();
3803 Вызывает OutMorphTargets.SetNum(NumMorphs)
3805 Цикл — for (int32 MorphIndex = 0; MorphIndex < NumMorphs; ++MorphIndex)
3807   Если (EnumHasAnyFlags(Mesh.Morph.UsageFlagsPerMorph[MorphIndex], UsageFilter))
3809     Объявляет — const float PositionPrecision = Mesh.Morph.PositionPrecision;
3810     Объявляет — const float TangentZPrecision = Mesh.Morph.TangentZPrecision;
3812     Записывает в OutMorphTargets[MorphIndex].PositionPrecision значение PositionPrecision
3813     Записывает в OutMorphTargets[MorphIndex].TangentPrecision значение TangentZPrecision
3815     Объявляет — const uint32 BatchStartOffset = Mesh.Morph.BatchStartOffsetPerMorph[MorphIndex];
3816     Объявляет — const uint32 MorphNumBatches = Mesh.Morph.BatchesPerMorph[MorphIndex];
3818     Вызывает OutMorphTargets[MorphIndex].PackedDeltaHeaders.SetNumUninitialized(MorphNumBatches)
3820     Объявляет — int32 MorphDeltaDataBeginInDwords = 0;
3821     Объявляет — int32 MorphDeltaDataEndInDwords = 0;
3823     Если (MorphNumBatches > 0)
3826       Записывает в MorphDeltaDataBeginInDwords значение Mesh.MorphDataBuffer[BatchStartOffset * NumBatchHeaderDwords] / sizeof(uint32)
3828       Цикл — for (uint32 BatchHeaderIndex = 0; BatchHeaderIndex < MorphNumBatches; ++BatchHeaderIndex)
3830         Объявляет — TConstArrayView<uint32> BatchHeaderData( &Mesh.MorphDataBuffer[(BatchStartOffset + BatchHeaderIndex) * NumBatchHeaderDwords], NumBatchHeaderDwords);
3834         Объявляет — FDeltaBatchHeader& Header = OutMorphTargets[MorphIndex].PackedDeltaHeaders[BatchHeaderIndex];
3835         Вызывает ReadHeader(Header, BatchHeaderData)
3838       Записывает в MorphDeltaDataEndInDwords значение OutMorphTargets[MorphIndex].PackedDeltaHeaders.Last().DataOffset / sizeof(uint32) + CalculateBatchDwords(OutMorphTargets[MorphIndex].PackedDeltaHeaders.Last())
3843       Цикл — for (uint32 BatchHeaderIndex = 0; BatchHeaderIndex < MorphNumBatches; ++BatchHeaderIndex)
3845         Объявляет — FDeltaBatchHeader& Header = OutMorphTargets[MorphIndex].PackedDeltaHeaders[BatchHeaderIndex];
3846         Обновляет Header.DataOffset операцией -= с MorphDeltaDataBeginInDwords * sizeof(uint32)
3850     Вызывает OutMorphTargets[MorphIndex].PackedDeltaData.SetNumUninitialized(MorphDeltaDataEndInDwords - MorphDeltaDataBeginInDwords)
3851     Вызывает FMemory::Memcpy( OutMorphTargets[MorphIndex].PackedDeltaData.GetData(), Mesh.MorphDataBuffer.GetData() + MorphDeltaDataBeginInDwords, (MorphDeltaDataEndInDwords - MorphDeltaDataBeginInDwords) * sizeof(uint32))
```

<a id="sym-518250"></a>

## ReconstructMorphTargetsFromMeshCompressedData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3860 · function

```
void ReconstructMorphTargetsFromMeshCompressedData(const UE::Mutable::Private::FMesh & Mesh,TArray<FMorphTargetLODModel> & OutMorphTargets,UE::Mutable::Private::EMorphUsageFlags UsageFilter)
```

AST · строки 3860–3930

```
3862 Вызывает MUTABLE_CPUPROFILER_SCOPE(ReconstructMorphTargetsFromMeshCompressedData_ToUncompressed)
3864 Объявляет — using namespace UE::MorphTargetVertexCodec;
3866 Объявляет — const int32 NumMorphs = Mesh.Morph.Names.Num();
3867 Вызывает OutMorphTargets.SetNum(NumMorphs)
3869 Цикл — for (int32 MorphIndex = 0; MorphIndex < NumMorphs; ++MorphIndex)
3871   Если (EnumHasAnyFlags(Mesh.Morph.UsageFlagsPerMorph[MorphIndex], UsageFilter))
3873     Записывает в OutMorphTargets[MorphIndex].SectionIndices значение Mesh.Morph.SurfacesInUsePerMorph[MorphIndex]
3875     Объявляет — const float PositionPrecision = Mesh.Morph.PositionPrecision;
3876     Объявляет — const float TangentZPrecision = Mesh.Morph.TangentZPrecision;
3878     Объявляет — const int32 BatchStartOffset = Mesh.Morph.BatchStartOffsetPerMorph[MorphIndex];
3879     Объявляет — const int32 MorphNumBatches = Mesh.Morph.BatchesPerMorph[MorphIndex];
3881     Вызывает check((BatchStartOffset + MorphNumBatches)*NumBatchHeaderDwords <= (uint32)Mesh.MorphDataBuffer.Num())
3882     Объявляет — TConstArrayView<uint32> MorphHeadersView = TConstArrayView<uint32>( Mesh.MorphDataBuffer.GetData() + BatchStartOffset * NumBatchHeaderDwords, MorphNumBatches * NumBatchHeaderDwords);
3886     Объявляет — int32 NumMorphVertices = CalculateMorphNumVertices(MorphHeadersView);
3888     Вызывает OutMorphTargets[MorphIndex].Vertices.SetNumUninitialized(NumMorphVertices)
3889     Записывает в OutMorphTargets[MorphIndex].NumVertices значение NumMorphVertices
3891     Объявляет — TConstArrayView<uint32> MorphDataBufferView = Mesh.MorphDataBuffer;
3893     Объявляет — int32 MorphVertexIndex = 0;
3894     Цикл — for (int32 BatchHeaderIndex = 0; BatchHeaderIndex < MorphNumBatches; ++BatchHeaderIndex)
3896       Вызывает check((BatchStartOffset + BatchHeaderIndex) * NumBatchHeaderDwords + NumBatchHeaderDwords <= (uint32)MorphDataBufferView.Num())
3897       Объявляет — TConstArrayView<uint32> BatchHeaderData( MorphDataBufferView.GetData() + (BatchStartOffset + BatchHeaderIndex) * NumBatchHeaderDwords, NumBatchHeaderDwords);
3901       Объявляет — FDeltaBatchHeader BatchHeader;
3902       Вызывает ReadHeader(BatchHeader, BatchHeaderData)
3904       Если (BatchHeader.NumElements == 0)
3906         Переходит к следующей итерации — continue;
3909       Объявляет — TArray<FQuantizedDelta, TInlineAllocator<UE::MorphTargetVertexCodec::BatchSize>> QuantizedDeltas;
3910       Вызывает QuantizedDeltas.SetNumUninitialized(BatchHeader.NumElements)
3912       Объявляет — const uint32 BatchSizeInDwords = CalculateBatchDwords(BatchHeader);
3914       Вызывает check(BatchHeader.DataOffset / sizeof(uint32) + BatchSizeInDwords <= (uint32)MorphDataBufferView.Num())
3915       Объявляет — TConstArrayView<uint32> Data( MorphDataBufferView.GetData() + (BatchHeader.DataOffset / sizeof(uint32)), BatchSizeInDwords);
3919       Вызывает ReadQuantizedDeltas(QuantizedDeltas, BatchHeader, Data)
3920       Перебор — for (FQuantizedDelta& QuantizedDelta : QuantizedDeltas)
3922         Объявляет — FMorphTargetDelta& Delta = OutMorphTargets[MorphIndex].Vertices[MorphVertexIndex++];
3923         Вызывает DequantizeDelta(Delta, BatchHeader.bTangents, QuantizedDelta, Mesh.Morph.PositionPrecision, Mesh.Morph.TangentZPrecision)
3927     Вызывает check(MorphVertexIndex == NumMorphVertices)
```

<a id="sym-518251"></a>

## IsStreamingEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectSystem.cpp, строка 3932 · function

```
bool IsStreamingEnabled(const UCustomizableObject & Object,const int32 State)
```

AST · строки 3932–3943

```
3934 Объявляет — const UModelResources& ModelResources = Object.GetPrivate()->GetModelResourcesChecked();
3935 Объявляет — const FString& StateName = Object.GetPrivate()->GetStateName(State);
3936 Объявляет — const FMutableStateData* StateData = ModelResources.StateUIDataMap.Find(StateName);
3938 Объявляет — const bool bStateAllowsStreaming = StateData ? !StateData->bDisableMeshStreaming : true;
3940 Возвращает (bStateAllowsStreaming || bForceStreamMeshLODs) && bStreamMeshLODs && IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::SkeletalMesh)
```

<a id="sym-518252"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectUIData.cpp, строка 10 · function

```
FArchive & operator <<(FArchive & Ar,FMutableUIMetadata & Metadata)
```

Границы Ctags · строки 10–75

```
12 Вызывает Ar.UsingCustomVersion(FCustomizableObjectCustomVersion::GUID)
14 Операция — Ar << Metadata.ObjectFriendlyName
15 Операция — Ar << Metadata.UISectionName
16 Операция — Ar << Metadata.UIOrder
18 Если (Ar.IsLoading())
20   Объявляет — FString StringRef;
21   Операция — Ar << StringRef
22   Записывает в Metadata.UIThumbnail значение TSoftObjectPtr<UTexture2D>(FSoftObjectPath(StringRef))
24 Иначе
26   Объявляет — FString StringRef = Metadata.UIThumbnail.ToSoftObjectPath().ToString();
27   Операция — Ar << StringRef
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Если (Ar.IsLoading())
33     Объявляет — FString StringRef;
34     Операция — Ar << StringRef
35     Записывает в Metadata.EditorUIThumbnailObject значение TSoftObjectPtr<UObject>(FSoftObjectPath(StringRef))
37   Иначе
39     Объявляет — FString StringRef = Metadata.EditorUIThumbnailObject.ToSoftObjectPath().ToString();
40     Операция — Ar << StringRef
44 Операция — Ar << Metadata.ExtraInformation
46 Если (Ar.IsLoading())
48   Объявляет — int32 NumReferencedAssets = 0;
49   Операция — Ar << NumReferencedAssets
50   Вызывает Metadata.ExtraAssets.Empty(NumReferencedAssets)
52   Цикл — for (int32 i = 0; i < NumReferencedAssets; ++i)
54     Объявляет — FString Key, StringRef;
55     Операция — Ar << Key
56     Операция — Ar << StringRef
58     Вызывает Metadata.ExtraAssets.Add(Key, TSoftObjectPtr<UObject>(FSoftObjectPath(StringRef)))
61 Иначе
63   Объявляет — int32 NumReferencedAssets = Metadata.ExtraAssets.Num();
64   Операция — Ar << NumReferencedAssets
66   Перебор — for (TPair<FString, TSoftObjectPtr<UObject>>& AssetPair : Metadata.ExtraAssets)
68     Объявляет — FString StringRef = AssetPair.Value.ToSoftObjectPath().ToString();
69     Операция — Ar << AssetPair.Key
70     Операция — Ar << StringRef
74 Возвращает Ar
```

<a id="sym-518253"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectUIData.cpp, строка 78 · function

```
FArchive & operator <<(FArchive & Ar,FMutableParamUIMetadata & Struct)
```

Границы Ctags · строки 78–102

```
80 Операция — Ar << *static_cast<FMutableUIMetadata*>(&Struct)
82 Операция — Ar << Struct.MinimumValue
83 Операция — Ar << Struct.MaximumValue
85 Объявляет — FString ExportString;
86 Если (Ar.IsSaving())
88   Записывает в ExportString значение Struct.GameplayTags.ToString()
91 Операция — Ar << ExportString
93 Если (Ar.IsLoading())
95   Если (!ExportString.IsEmpty())
97     Вызывает Struct.GameplayTags.FromExportString(ExportString)
101 Возвращает Ar
```

<a id="sym-518254"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableObjectUIData.cpp, строка 105 · function

```
FArchive & operator <<(FArchive & Ar,FMutableStateUIMetadata & Struct)
```

Границы Ctags · строки 105–110

```
107 Операция — Ar << *static_cast<FMutableUIMetadata*>(&Struct)
109 Возвращает Ar
```

<a id="sym-518255"></a>

## UCustomizableSkeletalComponent::UCustomizableSkeletalComponent

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 16 · function

```
UCustomizableSkeletalComponent::UCustomizableSkeletalComponent()
```

AST · строки 16–19

```
18 Записывает в Private значение CreateDefaultSubobject<UCustomizableSkeletalComponentPrivate>(TEXT("Private"))
```

<a id="sym-518256"></a>

## UCustomizableSkeletalComponent::PostLoad

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 22 · function

```
void UCustomizableSkeletalComponent::PostLoad()
```

AST · строки 22–30

```
24 Вызывает Super::PostLoad()
26 Вызывает SetCustomizableObjectInstance(CustomizableObjectInstance)
27 Вызывает SetComponentName(ComponentName)
28 Вызывает SetSkipSetReferenceSkeletalMesh(bSkipSetReferenceSkeletalMesh)
29 Вызывает SetSkipSetSkeletalMeshOnAttach(bSkipSetSkeletalMeshOnAttach)
```

<a id="sym-518257"></a>

## UCustomizableSkeletalComponent::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 32 · function

```
void UCustomizableSkeletalComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 32–56

```
34 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
36 Если (PropertyChangedEvent.Property == nullptr)
38   Завершает вызов без значения
40 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableSkeletalComponent, CustomizableObjectInstance))
42   Вызывает SetCustomizableObjectInstance(CustomizableObjectInstance)
44 Иначе
44   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableSkeletalComponent, ComponentName))
46     Вызывает SetComponentName(ComponentName)
48   Иначе
48     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableSkeletalComponent, bSkipSetReferenceSkeletalMesh))
50       Вызывает SetSkipSetReferenceSkeletalMesh(bSkipSetReferenceSkeletalMesh)
52     Иначе
52       Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCustomizableSkeletalComponent, bSkipSetSkeletalMeshOnAttach))
54         Вызывает SetSkipSetSkeletalMeshOnAttach(bSkipSetSkeletalMeshOnAttach)
```

<a id="sym-518258"></a>

## UCustomizableSkeletalComponentPrivate::UCustomizableSkeletalComponentPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 59 · function

```
UCustomizableSkeletalComponentPrivate::UCustomizableSkeletalComponentPrivate()
```

AST · строки 59–62

```
61 Записывает в InstanceUsage значение CreateDefaultSubobject<UCustomizableObjectInstanceUsage>(TEXT("InstanceUsage"))
```

<a id="sym-518259"></a>

## UCustomizableSkeletalComponent::GetInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 65 · function

```
UCustomizableObjectInstanceUsage * UCustomizableSkeletalComponent::GetInstanceUsage()
```

AST · строки 65–68

```
67 Возвращает GetPrivate()->InstanceUsage
```

<a id="sym-518260"></a>

## UCustomizableSkeletalComponent::SetComponentName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 71 · function

```
void UCustomizableSkeletalComponent::SetComponentName(const FName & Name)
```

AST · строки 71–75

```
73 Записывает в ComponentName значение Name
74 Вызывает GetPrivate()->InstanceUsage->SetComponentName(Name)
```

<a id="sym-518261"></a>

## UCustomizableSkeletalComponent::GetComponentName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 78 · function

```
FName UCustomizableSkeletalComponent::GetComponentName() const
```

AST · строки 78–81

```
80 Возвращает ComponentName
```

<a id="sym-518262"></a>

## UCustomizableSkeletalComponent::GetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 84 · function

```
UCustomizableObjectInstance * UCustomizableSkeletalComponent::GetCustomizableObjectInstance() const
```

AST · строки 84–87

```
86 Возвращает CustomizableObjectInstance
```

<a id="sym-518263"></a>

## UCustomizableSkeletalComponent::SetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 90 · function

```
void UCustomizableSkeletalComponent::SetCustomizableObjectInstance(UCustomizableObjectInstance * Instance)
```

AST · строки 90–94

```
92 Записывает в CustomizableObjectInstance значение Instance
93 Вызывает GetPrivate()->InstanceUsage->SetCustomizableObjectInstance(Instance)
```

<a id="sym-518264"></a>

## UCustomizableSkeletalComponent::SetSkipSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 97 · function

```
void UCustomizableSkeletalComponent::SetSkipSetReferenceSkeletalMesh(bool bSkip)
```

AST · строки 97–101

```
99 Записывает в bSkipSetReferenceSkeletalMesh значение bSkip
100 Вызывает GetPrivate()->InstanceUsage->SetSkipSetReferenceSkeletalMesh(bSkip)
```

<a id="sym-518265"></a>

## UCustomizableSkeletalComponent::SetSkipSetSkeletalMeshOnAttach

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 104 · function

```
void UCustomizableSkeletalComponent::SetSkipSetSkeletalMeshOnAttach(bool bSkip)
```

AST · строки 104–108

```
106 Записывает в bSkipSetSkeletalMeshOnAttach значение bSkip
107 Вызывает GetPrivate()->InstanceUsage->SetSkipSetSkeletalMeshOnAttach(bSkip)
```

<a id="sym-518266"></a>

## UCustomizableSkeletalComponent::UpdateSkeletalMeshAsync

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 111 · function

```
void UCustomizableSkeletalComponent::UpdateSkeletalMeshAsync(bool bNeverSkipUpdate)
```

AST · строки 111–114

```
113 Вызывает GetPrivate()->InstanceUsage->UpdateSkeletalMeshAsync(bNeverSkipUpdate)
```

<a id="sym-518267"></a>

## UCustomizableSkeletalComponent::UpdateSkeletalMeshAsyncResult

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 117 · function

```
void UCustomizableSkeletalComponent::UpdateSkeletalMeshAsyncResult(FInstanceUpdateDelegate Callback,bool bIgnoreCloseDist,bool bForceHighPriority)
```

AST · строки 117–120

```
119 Вызывает GetPrivate()->InstanceUsage->UpdateSkeletalMeshAsyncResult(Callback, bIgnoreCloseDist, bForceHighPriority)
```

<a id="sym-518268"></a>

## UCustomizableSkeletalComponent::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 123 · function

```
UCustomizableSkeletalComponentPrivate * UCustomizableSkeletalComponent::GetPrivate()
```

AST · строки 123–127

```
125 Вызывает check(Private)
126 Возвращает Private
```

<a id="sym-518269"></a>

## UCustomizableSkeletalComponent::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 130 · function

```
const UCustomizableSkeletalComponentPrivate * UCustomizableSkeletalComponent::GetPrivate() const
```

AST · строки 130–134

```
132 Вызывает check(Private)
133 Возвращает Private
```

<a id="sym-518270"></a>

## UCustomizableSkeletalComponent::OnAttachmentChanged

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalComponent.cpp, строка 137 · function

```
void UCustomizableSkeletalComponent::OnAttachmentChanged()
```

AST · строки 137–142

```
139 Вызывает Super::OnAttachmentChanged()
141 Вызывает GetPrivate()->InstanceUsage->AttachTo(Cast<USkeletalMeshComponent>(GetAttachParent()))
```

<a id="sym-518271"></a>

## ACustomizableSkeletalMeshActor::GetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 23 · function

```
UCustomizableObjectInstance * ACustomizableSkeletalMeshActor::GetCustomizableObjectInstance()
```

AST · строки 23–34

```
25 Перебор — for (const UCustomizableSkeletalComponent* Component : CustomizableSkeletalComponents)
27   Если (UCustomizableObjectInstance* COInstance = Component->GetCustomizableObjectInstance())
29     Возвращает COInstance
33 Возвращает nullptr
```

<a id="sym-518272"></a>

## ACustomizableSkeletalMeshActor::ACustomizableSkeletalMeshActor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 37 · function

```
ACustomizableSkeletalMeshActor::ACustomizableSkeletalMeshActor(const FObjectInitializer & Initializer)
```

AST · строки 37–52

```
39 Записывает в Private значение CreateDefaultSubobject<UCustomizableSkeletalMeshActorPrivate>(TEXT("Private"))
44 Объявляет — UCustomizableSkeletalComponent* CustomizableSkeletalComponent = CreateDefaultSubobject<UCustomizableSkeletalComponent>(TEXT("CustomizableSkeletalComponent0"));
45 Вызывает CustomizableSkeletalComponents.Add(CustomizableSkeletalComponent)
46 Если (USkeletalMeshComponent* SkeletalMeshComp = Super::GetSkeletalMeshComponent())
48   Вызывает SkeletalMeshComponents.Add(SkeletalMeshComp)
49   Вызывает CustomizableSkeletalComponents[0]->AttachToComponent(SkeletalMeshComp, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-518273"></a>

## ACustomizableSkeletalMeshActor::GetSkeletalMeshComponent

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 55 · function

```
USkeletalMeshComponent * ACustomizableSkeletalMeshActor::GetSkeletalMeshComponent(const FName & ComponentName)
```

AST · строки 55–68

```
57 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < CustomizableSkeletalComponents.Num(); ComponentIndex++)
59   Объявляет — const UCustomizableSkeletalComponent* Component = CustomizableSkeletalComponents[ComponentIndex];
61   Если (Component->GetComponentName() == ComponentName)
63     Возвращает SkeletalMeshComponents[ComponentIndex]
67 Возвращает nullptr
```

<a id="sym-518274"></a>

## UCustomizableSkeletalMeshActorPrivate::Init

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 71 · function

```
void UCustomizableSkeletalMeshActorPrivate::Init(UCustomizableObjectInstance * Instance)
```

AST · строки 71–134

```
73 Объявляет — UCustomizableObject* Object = Instance->GetCustomizableObject();
74 Если (!Object)
76   Завершает вызов без значения
81 Объявляет — const FTransform ActorTransform = GetPublic()->GetActorTransform();
83 Объявляет — const int32 NumComponents = Object->GetComponentCount();
85 Перебор — for (TObjectPtr<USkeletalMeshComponent> Component : GetPublic()->SkeletalMeshComponents)
87   Вызывает Component->DestroyComponent()
90 Вызывает GetPublic()->SkeletalMeshComponents.Empty(NumComponents)
92 Перебор — for (TObjectPtr<UCustomizableSkeletalComponent> Component : GetPublic()->CustomizableSkeletalComponents)
94   Вызывает Component->DestroyComponent()
97 Вызывает GetPublic()->CustomizableSkeletalComponents.Empty(NumComponents)
99 Цикл — for (UE::Mutable::Private::FComponentId ComponentId = 0; ComponentId < NumComponents; ++ComponentId)
101   Объявляет — const FName& ComponentName = Object->GetComponentName(ComponentId);
102   Объявляет — const FString ComponentNameString = ComponentName.ToString();
104   Объявляет — const FString SkeletalMeshComponentName = FString::Printf(TEXT("SkeletalMeshComponent %s"), *ComponentNameString);
105   Объявляет — USkeletalMeshComponent* Component = NewObject<USkeletalMeshComponent>(GetPublic(), USkeletalMeshComponent::StaticClass(), FName(*SkeletalMeshComponentName));
106   Записывает в Component->CreationMethod значение EComponentCreationMethod::Native
108   Если (ComponentId == 0)
110     Вызывает GetPublic()->SetRootComponent(Component)
112   Иначе
114     Вызывает Component->AttachToComponent(GetPublic()->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
117   Вызывает Component->RegisterComponent()
119   Объявляет — UCustomizableSkeletalComponent* CustomizableComponent;
120   Объявляет — const FString CustomizableComponentName = FString::Printf(TEXT("CustomizableSkeletalComponent %s"), *ComponentNameString);
121   Записывает в CustomizableComponent значение NewObject<UCustomizableSkeletalComponent>(GetPublic(), UCustomizableSkeletalComponent::StaticClass(), FName(CustomizableComponentName))
123   Вызывает CustomizableComponent->AttachToComponent(Component, FAttachmentTransformRules::KeepRelativeTransform)
124   Вызывает CustomizableComponent->SetCustomizableObjectInstance(Instance)
125   Вызывает CustomizableComponent->SetComponentName(ComponentName)
126   Вызывает CustomizableComponent->RegisterComponent()
128   Вызывает GetPublic()->SkeletalMeshComponents.Add(Component)
129   Вызывает GetPublic()->CustomizableSkeletalComponents.Add(CustomizableComponent)
132 Вызывает GetPublic()->SetActorTransform(ActorTransform)
133 Вызывает Instance->UpdateSkeletalMeshAsync()
```

<a id="sym-518275"></a>

## ACustomizableSkeletalMeshActor::SetDebugMaterial

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 137 · function

```
void ACustomizableSkeletalMeshActor::SetDebugMaterial(UMaterialInterface * InDebugMaterial)
```

AST · строки 137–145

```
139 Если (!InDebugMaterial)
141   Завершает вызов без значения
144 Записывает в DebugMaterial значение InDebugMaterial
```

<a id="sym-518276"></a>

## ACustomizableSkeletalMeshActor::EnableDebugMaterial

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 148 · function

```
void ACustomizableSkeletalMeshActor::EnableDebugMaterial(bool bEnableDebugMaterial)
```

AST · строки 148–159

```
150 Записывает в bRemoveDebugMaterial значение bDebugMaterialEnabled && !bEnableDebugMaterial
151 Записывает в bDebugMaterialEnabled значение bEnableDebugMaterial
153 Если (UCustomizableObjectInstance* COInstance = GetCustomizableObjectInstance())
156   Вызывает COInstance->UpdatedDelegate.AddUniqueDynamic(this, &ACustomizableSkeletalMeshActor::SwitchComponentsMaterials)
157   Вызывает SwitchComponentsMaterials(COInstance)
```

<a id="sym-518277"></a>

## ACustomizableSkeletalMeshActor::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 162 · function

```
UCustomizableSkeletalMeshActorPrivate * ACustomizableSkeletalMeshActor::GetPrivate()
```

AST · строки 162–166

```
164 Вызывает check(Private)
165 Возвращает Private
```

<a id="sym-518278"></a>

## ACustomizableSkeletalMeshActor::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 169 · function

```
const UCustomizableSkeletalMeshActorPrivate * ACustomizableSkeletalMeshActor::GetPrivate() const
```

AST · строки 169–173

```
171 Вызывает check(Private)
172 Возвращает Private
```

<a id="sym-518279"></a>

## ACustomizableSkeletalMeshActor::SwitchComponentsMaterials

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 176 · function

```
void ACustomizableSkeletalMeshActor::SwitchComponentsMaterials(UCustomizableObjectInstance * Instance)
```

AST · строки 176–227

```
178 Если (!DebugMaterial)
180   Завершает вызов без значения
183 Если (bDebugMaterialEnabled || bRemoveDebugMaterial)
185   Объявляет — UCustomizableObjectInstance* COInstance = GetCustomizableObjectInstance();
187   Если (!COInstance)
189     Завершает вызов без значения
192   Цикл — for (UE::Mutable::Private::FComponentId ComponentId = 0; ComponentId < SkeletalMeshComponents.Num(); ++ComponentId)
194     Объявляет — int32 NumMaterials = SkeletalMeshComponents[ComponentId]->GetNumMaterials();
196     Если (bDebugMaterialEnabled)
198       Цикл — for (int32 MatIndex = 0; MatIndex < NumMaterials; ++MatIndex)
200         Вызывает SkeletalMeshComponents[ComponentId]->SetMaterial(MatIndex, DebugMaterial)
203     Иначе
205       Объявляет — const FName ComponentName = CustomizableSkeletalComponents[ComponentId]->GetComponentName();
208       Объявляет — const TArray<UMaterialInterface*> OverrideMaterials = COInstance->GetSkeletalMeshComponentOverrideMaterials(ComponentName);
209       Объявляет — const bool bUseOverrideMaterials = COInstance->GetCustomizableObject()->bEnableMeshCache && CVarEnableMeshCache.GetValueOnAnyThread();
211       Если (bUseOverrideMaterials && OverrideMaterials.Num() > 0)
213         Цикл — for (int32 MatIndex = 0; MatIndex < OverrideMaterials.Num(); ++MatIndex)
215           Вызывает SkeletalMeshComponents[ComponentId]->SetMaterial(MatIndex, OverrideMaterials[MatIndex])
218       Иначе
220         Вызывает SkeletalMeshComponents[ComponentId]->EmptyOverrideMaterials()
223       Записывает в bRemoveDebugMaterial значение false
```

<a id="sym-518280"></a>

## UCustomizableSkeletalMeshActorPrivate::GetPublic

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 229 · function

```
ACustomizableSkeletalMeshActor * UCustomizableSkeletalMeshActorPrivate::GetPublic()
```

AST · строки 229–232

```
231 Возвращает CastChecked<ACustomizableSkeletalMeshActor>(GetOuter())
```

<a id="sym-518281"></a>

## UCustomizableSkeletalMeshActorPrivate::GetComponents

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/CustomizableSkeletalMeshActor.cpp, строка 235 · function

```
TArray<TObjectPtr<UCustomizableSkeletalComponent>> & UCustomizableSkeletalMeshActorPrivate::GetComponents()
```

Границы Ctags · строки 235–238

```
237 Возвращает GetPublic()->CustomizableSkeletalComponents
```

<a id="sym-518282"></a>

## FDescriptorHash::FDescriptorHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/DescriptorHash.cpp, строка 8 · function

```
FDescriptorHash::FDescriptorHash(const FCustomizableObjectInstanceDescriptor & Descriptor)
```

AST · строки 8–69

```
10 Ветка препроцессора — #if WITH_EDITORONLY_DATA
11   Если (Descriptor.CustomizableObject)
13     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Descriptor.CustomizableObject->GetPathName()))
17 Перебор — for (const FCustomizableObjectBoolParameterValue& Value : Descriptor.BoolParameters)
19   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
22 Перебор — for (const FCustomizableObjectIntParameterValue& Value : Descriptor.IntParameters)
24   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
27 Перебор — for (const FCustomizableObjectFloatParameterValue& Value : Descriptor.FloatParameters)
29   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
32 Перебор — for (const FCustomizableObjectTextureParameterValue& Value : Descriptor.TextureParameters)
34   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
37 Перебор — for (const FCustomizableObjectSkeletalMeshParameterValue& Value : Descriptor.SkeletalMeshParameters)
39   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
42 Перебор — for (const FCustomizableObjectVectorParameterValue& Value : Descriptor.VectorParameters)
44   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
47 Перебор — for (const FCustomizableObjectProjectorParameterValue& Value : Descriptor.ProjectorParameters)
49   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
52 Перебор — for (const FCustomizableObjectTransformParameterValue& Value : Descriptor.TransformParameters)
54   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
57 Перебор — for (const FCustomizableObjectExternalTypeParameterValue& Value : Descriptor.ExternalTypeParameters)
59   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
62 Перебор — for (const FCustomizableObjectMaterialParameterValue& Value : Descriptor.MaterialParameters)
64   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
67 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Descriptor.State))
68 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Descriptor.GetBuildParameterRelevancy()))
```

<a id="sym-518283"></a>

## FDescriptorHash::ToString

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/DescriptorHash.cpp, строка 72 · function

```
FString FDescriptorHash::ToString() const
```

AST · строки 72–75

```
74 Возвращает FString::Printf(TEXT("(Hash=%u,"), Hash)
```

<a id="sym-518284"></a>

## UE::Mutable::Private::FExternalOperationProvider::FExternalOperationProvider

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/ExternalOperationProvider.cpp, строка 10 · function

```
UE::Mutable::Private::FExternalOperationProvider::FExternalOperationProvider(UModelResources & InModelResources)
```

Выполняет присваивание ExternalOperations из InModelResources.ExternalOperations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в ExternalOperations значение InModelResources.ExternalOperations
```

<a id="sym-518285"></a>

## UE::Mutable::Private::FExternalOperationProvider::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/ExternalOperationProvider.cpp, строка 16 · function

```
void UE::Mutable::Private::FExternalOperationProvider::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 16–25

```
18 Перебор — for (TPair<FOperation::ADDRESS, FInstancedStruct>& Pair : ExternalOperations)
20   Если (const UScriptStruct* ScriptStruct = Pair.Value.GetScriptStruct())
22     Вызывает Collector.AddPropertyReferences(ScriptStruct, Pair.Value.GetMutableMemory())
```

<a id="sym-518286"></a>

## UE::Mutable::Private::FExternalOperationProvider::Get

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/ExternalOperationProvider.cpp, строка 28 · function

```
const FInstancedStruct & UE::Mutable::Private::FExternalOperationProvider::Get(FOperation::ADDRESS Address) const
```

Возвращает результат индексирования ExternalOperations значением Address. Проверка допустимости индекса внутри оператора [] зависит от типа ExternalOperations.

Границы Ctags · строки 28–31

```
30 Возвращает ExternalOperations[Address]
```

<a id="sym-518287"></a>

## UE::Mutable::Private::FExternalOperationProvider::AddReferencedObjects

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/ExternalOperationProvider.h, строка 19 · prototype

```
void UE::Mutable::Private::FExternalOperationProvider::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0519.md#sym-518285)

<a id="sym-518288"></a>

## UE::Mutable::Private::FExternalOperationProvider::GetReferencerName

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/ExternalOperationProvider.h, строка 20 · function

```
FString UE::Mutable::Private::FExternalOperationProvider::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FExternalOperationProvider". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("FExternalOperationProvider")
```

<a id="sym-518289"></a>

## UE::Mutable::Private::FExternalOperationProvider::Get

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/ExternalOperationProvider.h, строка 26 · prototype

```
const FInstancedStruct & UE::Mutable::Private::FExternalOperationProvider::Get(FOperation::ADDRESS Address) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518286)

Комментарий исходника

```
IExternalOperationProvider interface
```

<a id="sym-518290"></a>

## UE::Mutable::Private::FExternalOperationProvider::FExternalOperationProvider

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/ExternalOperationProvider.h, строка 29 · prototype

```
UE::Mutable::Private::FExternalOperationProvider::FExternalOperationProvider(UModelResources & InModelResources)
```

[Разбор связанной реализации](symbols-0519.md#sym-518284)

Комментарий исходника

```
Own interface
```

<a id="sym-518291"></a>

## FMutableTaskGraph::FGameThreadTask::AreDependenciesComplete

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 41 · function

```
bool FMutableTaskGraph::FGameThreadTask::AreDependenciesComplete() const
```

Границы Ctags · строки 41–52

```
43 Перебор — for (const UE::Tasks::FTask& Dependency : Prerequisites)
45   Если (!Dependency.IsCompleted())
47     Возвращает false
51 Возвращает true
```

<a id="sym-518292"></a>

## FMutableTaskGraph::~FMutableTaskGraph

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 55 · function

```
FMutableTaskGraph::~FMutableTaskGraph()
```

Передаёт управление GameThreadTasks.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает GameThreadTasks.Empty()
```

<a id="sym-518293"></a>

## FMutableTaskGraph::AddGameThreadTask

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 61 · function

```
void FMutableTaskGraph::AddGameThreadTask(const TCHAR * DebugName,TUniqueFunction<void (float)> && TaskBody,const TArray<UE::Tasks::FTask> & Prerequisites)
```

AST · строки 61–64

```
63 Вызывает GameThreadTasks.Enqueue({ DebugName, Forward<TUniqueFunction<void(float)>>(TaskBody), Prerequisites })
```

<a id="sym-518294"></a>

## FMutableTaskGraph::AddMutableThreadTask

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 67 · function

```
UE::Tasks::FTask FMutableTaskGraph::AddMutableThreadTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<UE::Tasks::FTask> & InPrerequisites)
```

AST · строки 67–87

```
69 Если (CVarEnableParallelUpdates.GetValueOnAnyThread())
71   Возвращает AddGenerationTask(DebugName, Forward<TUniqueFunction<void()>>(TaskBody), InPrerequisites)
73 Иначе
75   Объявляет — FScopeLock Lock(&MutableTaskLock);
77   Объявляет — TArray<UE::Tasks::FTask, TInlineAllocator<1>> Prerequisites = LastMutableTask.IsValid() ? TArray<UE::Tasks::FTask, TInlineAllocator<1>>{ LastMutableTask } : TArray<UE::Tasks::FTask, TInlineAllocator<1>>{};
81   Вызывает Prerequisites.Append(InPrerequisites)
83   Записывает в LastMutableTask значение UE::Tasks::Launch(DebugName, Forward<TUniqueFunction<void()>>(TaskBody), Prerequisites, TASKGRAPH_PRIORITY)
85   Возвращает LastMutableTask
```

<a id="sym-518295"></a>

## FMutableTaskGraph::AddGenerationTask

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 90 · function

```
UE::Tasks::FTask FMutableTaskGraph::AddGenerationTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<UE::Tasks::FTask> & InPrerequisites)
```

AST · строки 90–102

```
92 Объявляет — FScopeLock Lock(&CriticalSectionLastGenerationTask);
94 Объявляет — TArray<UE::Tasks::FTask, TInlineAllocator<1>> Prerequisites = LastMutableTask.IsValid() ? TArray<UE::Tasks::FTask, TInlineAllocator<1>>{ LastMutableTask } : TArray<UE::Tasks::FTask, TInlineAllocator<1>>{};
98 Вызывает Prerequisites.Append(InPrerequisites)
100 Записывает в LastGenerationTask значение UE::Tasks::Launch(DebugName, Forward<TUniqueFunction<void()>>(TaskBody), Prerequisites, TASKGRAPH_PRIORITY)
101 Возвращает LastGenerationTask
```

<a id="sym-518296"></a>

## FMutableTaskGraph::AddImageStreamingTask

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 105 · function

```
UE::Tasks::FTask FMutableTaskGraph::AddImageStreamingTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<UE::Tasks::FTask> & InPrerequisites)
```

AST · строки 105–117

```
107 Объявляет — FScopeLock Lock(&CriticalSectionLastImageStreaming);
109 Объявляет — TArray<UE::Tasks::FTask, TInlineAllocator<1>> Prerequisites = LastImageStreamingTask.IsValid() ? TArray<UE::Tasks::FTask, TInlineAllocator<1>>{ LastImageStreamingTask } : TArray<UE::Tasks::FTask, TInlineAllocator<1>>{};
113 Вызывает Prerequisites.Append(InPrerequisites)
115 Записывает в LastImageStreamingTask значение UE::Tasks::Launch(DebugName, Forward<TUniqueFunction<void()>>(TaskBody), Prerequisites, TASKGRAPH_PRIORITY)
116 Возвращает LastImageStreamingTask
```

<a id="sym-518297"></a>

## FMutableTaskGraph::AddMeshStreamingTask

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 120 · function

```
UE::Tasks::FTask FMutableTaskGraph::AddMeshStreamingTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody,const TArray<UE::Tasks::FTask> & InPrerequisites)
```

AST · строки 120–132

```
122 Объявляет — FScopeLock Lock(&CriticalSectionLastMeshStreamingTask);
124 Объявляет — TArray<UE::Tasks::FTask, TInlineAllocator<1>> Prerequisites = LastMeshStreamingTask.IsValid() ? TArray<UE::Tasks::FTask, TInlineAllocator<1>>{ LastMeshStreamingTask } : TArray<UE::Tasks::FTask, TInlineAllocator<1>>{};
128 Вызывает Prerequisites.Append(InPrerequisites)
130 Записывает в LastMeshStreamingTask значение UE::Tasks::Launch(DebugName, Forward<TUniqueFunction<void()>>(TaskBody), Prerequisites, TASKGRAPH_PRIORITY)
131 Возвращает LastMeshStreamingTask
```

<a id="sym-518298"></a>

## FMutableTaskGraph::AddMutableThreadTaskLowPriority

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 135 · function

```
uint32 FMutableTaskGraph::AddMutableThreadTaskLowPriority(const TCHAR * DebugName,TFunction<void ()> && TaskBody)
```

AST · строки 135–154

```
137 Объявляет — FScopeLock Lock(&MutableTaskLock);
139 Если (CVarEnableMutableTaskLowPriority.GetValueOnAnyThread())
141   Объявляет — const uint32 Id = ++TaskIdGenerator;
142   Объявляет — const FMutableThreadLowPriorityTask Task { Id, DebugName, MoveTemp(TaskBody)};
143   Вызывает QueueMutableTasksLowPriority.Add(Task)
145   Вызывает TryLaunchMutableTaskLowPriority(false)
147   Возвращает Id
149 Иначе
151   Вызывает AddMutableThreadTask(DebugName, TaskBody)
152   Возвращает INVALID_ID
```

<a id="sym-518299"></a>

## FMutableTaskGraph::CancelMutableThreadTaskLowPriority

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 157 · function

```
bool FMutableTaskGraph::CancelMutableThreadTaskLowPriority(uint32 Id)
```

AST · строки 157–171

```
159 Объявляет — FScopeLock Lock(&MutableTaskLock);
161 Цикл — for (int32 Index = 0; Index < QueueMutableTasksLowPriority.Num(); ++Index)
163   Если (QueueMutableTasksLowPriority[Index].Id == Id)
165     Вызывает QueueMutableTasksLowPriority.RemoveAt(Index)
166     Возвращает true
170 Возвращает false
```

<a id="sym-518300"></a>

## FMutableTaskGraph::WaitForMutableTasks

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 174 · function

```
void FMutableTaskGraph::WaitForMutableTasks()
```

AST · строки 174–183

```
176 Объявляет — FScopeLock Lock(&MutableTaskLock);
178 Если (LastMutableTask.IsValid())
180   Вызывает LastMutableTask.Wait()
181   Записывает в LastMutableTask значение {}
```

<a id="sym-518301"></a>

## FMutableTaskGraph::WaitForLaunchedLowPriorityTask

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 186 · function

```
void FMutableTaskGraph::WaitForLaunchedLowPriorityTask(uint32 TaskID)
```

AST · строки 186–203

```
188 Объявляет — UE::Tasks::FTask Task;
191 Объявляет — FScopeLock Lock(&MutableTaskLock);
193 Если (LastMutableTaskLowPriorityID == TaskID)
195   Записывает в Task значение LastMutableTaskLowPriority
199 Если (Task.IsValid())
201   Вызывает Task.Wait()
```

<a id="sym-518302"></a>

## FMutableTaskGraph::TryLaunchMutableTaskLowPriority

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 206 · function

```
void FMutableTaskGraph::TryLaunchMutableTaskLowPriority(bool bFromMutableTask)
```

AST с фрагментами · строки 206–298

```
208 Вызывает MUTABLE_CPUPROFILER_SCOPE(TryLaunchMutableTaskLowPriority)
210 Если (QueueMutableTasksLowPriority.IsEmpty())
212   Завершает вызов без значения
215 Если (!IsTaskCompleted(LastMutableTaskLowPriority))
217   Завершает вызов без значения
220 Объявляет — double TimeLimit;
221 Объявляет — double TimeElapsed;
223 Объявляет — bool bTimeLimit;
226 Объявляет — FScopeLock Lock(&MutableTaskLock);
228 Если (QueueMutableTasksLowPriority.IsEmpty())
230   Завершает вызов без значения
233 Если (!IsTaskCompleted(LastMutableTaskLowPriority))
235   Завершает вызов без значения
238 Объявляет — FMutableThreadLowPriorityTask& NextTask = QueueMutableTasksLowPriority[0];
240 Записывает в TimeLimit значение CVarMutableTaskLowPriorityMaxWaitTime.GetValueOnAnyThread()
241 Записывает в TimeElapsed значение FPlatformTime::Seconds() - NextTask.CreationTime
243 Записывает в bTimeLimit значение TimeElapsed >= TimeLimit
244 Если (!bAllowLaunchMutableTaskLowPriority || // Check #2 (bFromMutableTask && IsTaskCompleted(LastMutableTask) && !bTimeLimit))
247   Завершает вызов без значения
250 Если (CVarFixLowPriorityTasksOverlap.GetValueOnAnyThread())
252   Записывает в LastMutableTaskLowPriorityID значение NextTask.Id
253   Записывает в LastMutableTaskLowPriority значение AddMutableThreadTask(*NextTask.DebugName, [this, Task = MoveTemp(NextTask)]() // Moves the task, not the pointer. { MUTABLE_CPUPROFILER_SCOPE(LowPriorityTaskBody) Task.Body(); })
259   Объявляет — const FString TaskName = NextTask.DebugName + TEXT(" End");
260   Вызывает AddMutableThreadTask(*TaskName, [this]() { MUTABLE_CPUPROFILER_SCOPE(LowPriorityTaskBodyEnd) FScopeLock Lock(&MutableTaskLock); LastMutableTaskLowPriorityID = INVALID_ID; LastMutableTaskLowPriority = {}; TryLaunchMutableTaskLowPriority(true); }, { LastMutableTaskLowPriority })
273 Иначе
275   Записывает в LastMutableTaskLowPriorityID значение NextTask.Id
276   Записывает в LastMutableTaskLowPriority значение AddMutableThreadTask(*NextTask.DebugName, [this, Task = MoveTemp(NextTask)]() // Moves the task, not the pointer. { MUTABLE_CPUPROFILER_SCOPE(LowPriorityTaskBody) Task.Body(); { FScopeLock Lock(&MutableTaskLock); LastMutableTaskLowPriorityID = INVALID_ID; LastMutableTaskLowPriority = {}; TryLaunchMutableTaskLowPriority(true); } })
291 Вызывает QueueMutableTasksLowPriority.RemoveAt(0)
294 Если (bTimeLimit)
296   Вызывает UE_LOGF(LogMutable, Verbose, "Low Priority Mutable Task launched due to time limit (%f)! Waited for: %f", TimeLimit, TimeElapsed)
```

<a id="sym-518303"></a>

## FMutableTaskGraph::TryLaunchMutableTaskLowPriority::__anon376ad7da0102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 254 · function

```
FMutableTaskGraph::TryLaunchMutableTaskLowPriority::__anon376ad7da0102()
```

Лямбда AST с фрагментами · строки 254–257

```
253 Захват лямбды — [this, Task = MoveTemp(NextTask)]
255 Вызывает MUTABLE_CPUPROFILER_SCOPE(LowPriorityTaskBody) Task.Body()
```

<a id="sym-518304"></a>

## FMutableTaskGraph::TryLaunchMutableTaskLowPriority::__anon376ad7da0202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 261 · function

```
FMutableTaskGraph::TryLaunchMutableTaskLowPriority::__anon376ad7da0202()
```

Лямбда AST с фрагментами · строки 261–269

```
260 Захват лямбды — [this]
262 Вызывает MUTABLE_CPUPROFILER_SCOPE(LowPriorityTaskBodyEnd)
264 Объявляет — FScopeLock Lock(&MutableTaskLock);
265 Записывает в LastMutableTaskLowPriorityID значение INVALID_ID
266 Записывает в LastMutableTaskLowPriority значение {}
268 Вызывает TryLaunchMutableTaskLowPriority(true)
```

<a id="sym-518305"></a>

## FMutableTaskGraph::TryLaunchMutableTaskLowPriority::__anon376ad7da0302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 270 · function

```
FMutableTaskGraph::TryLaunchMutableTaskLowPriority::__anon376ad7da0302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518305)

<a id="sym-518306"></a>

## FMutableTaskGraph::TryLaunchMutableTaskLowPriority::__anon376ad7da0402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 277 · function

```
FMutableTaskGraph::TryLaunchMutableTaskLowPriority::__anon376ad7da0402()
```

Лямбда AST с фрагментами · строки 277–288

```
276 Захват лямбды — [this, Task = MoveTemp(NextTask)]
278 Вызывает MUTABLE_CPUPROFILER_SCOPE(LowPriorityTaskBody) Task.Body()
282 Объявляет — FScopeLock Lock(&MutableTaskLock);
283 Записывает в LastMutableTaskLowPriorityID значение INVALID_ID
284 Записывает в LastMutableTaskLowPriority значение {}
286 Вызывает TryLaunchMutableTaskLowPriority(true)
```

<a id="sym-518307"></a>

## FMutableTaskGraph::IsTaskCompleted

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 301 · function

```
bool FMutableTaskGraph::IsTaskCompleted(const UE::Tasks::FTask & Task) const
```

Возвращает результат Task.IsCompleted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает Task.IsCompleted()
```

<a id="sym-518308"></a>

## FMutableTaskGraph::AllowLaunchingMutableTaskLowPriority

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 307 · function

```
void FMutableTaskGraph::AllowLaunchingMutableTaskLowPriority(bool bAllow,bool bFromMutableTask)
```

AST · строки 307–317

```
309 Объявляет — FScopeLock Lock(&MutableTaskLock);
311 Записывает в bAllowLaunchMutableTaskLowPriority значение bAllow
313 Если (bAllowLaunchMutableTaskLowPriority)
315   Вызывает TryLaunchMutableTaskLowPriority(bFromMutableTask)
```

<a id="sym-518309"></a>

## FMutableTaskGraph::TryLaunchGameThreadTask

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 320 · function

```
void FMutableTaskGraph::TryLaunchGameThreadTask()
```

AST · строки 320–353

```
322 Вызывает MUTABLE_CPUPROFILER_SCOPE(AdvanceCurrentOperation)
324 Объявляет — const double TickTime = CVarGameThreadTaskMaxTime.GetValueOnGameThread();
326 Объявляет — const double StartTime = FPlatformTime::Seconds();
327 Объявляет — double RemainingTime = TickTime;
328 Объявляет — bool bLoop = true;
330 Цикл с условием — while (bLoop)
332   Объявляет — const FGameThreadTask* PendingTask = GameThreadTasks.Peek();
333   Если (!PendingTask)
335     Выходит из ближайшего цикла или switch — break;
338   Если (!PendingTask->AreDependenciesComplete())
340     Выходит из ближайшего цикла или switch — break;
343   Объявляет — FGameThreadTask CurrentTask;
344   Вызывает GameThreadTasks.Dequeue(CurrentTask)
348   Вызывает CurrentTask.Body(RemainingTime)
350   Записывает в RemainingTime значение TickTime - (FPlatformTime::Seconds() - StartTime)
351   Записывает в bLoop значение RemainingTime > 0.0
```

<a id="sym-518310"></a>

## FMutableTaskGraph::Tick

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 356 · function

```
void FMutableTaskGraph::Tick()
```

AST с фрагментами · строки 356–363

```
358 Объявляет — check(IsInGameThread())
360 Вызывает TryLaunchGameThreadTask()
362 Вызывает TryLaunchMutableTaskLowPriority(false)
```

<a id="sym-518311"></a>

## FMutableTaskGraph::GetRemainingWork

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/FMutableTaskGraph.cpp, строка 366 · function

```
int32 FMutableTaskGraph::GetRemainingWork() const
```

AST · строки 366–369

```
368 Возвращает !IsTaskCompleted(LastMutableTask) + !IsTaskCompleted(LastMutableTaskLowPriority) + QueueMutableTasksLowPriority.Num() + !GameThreadTasks.IsEmpty()
```

<a id="sym-518312"></a>

## UE::Mutable::Private::LoadObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LoadUtils.cpp, строка 10 · function

```
UObject * UE::Mutable::Private::LoadObject(const FAssetData & DataAsset)
```

AST · строки 10–17

```
12 Ветка препроцессора — #if WITH_EDITOR
13   Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
16 Возвращает DataAsset.GetAsset()
```

<a id="sym-518313"></a>

## UE::Mutable::Private::LoadObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LoadUtils.cpp, строка 20 · function

```
UObject * UE::Mutable::Private::LoadObject(const FSoftObjectPath & Path)
```

AST · строки 20–27

```
22 Ветка препроцессора — #if WITH_EDITOR
23   Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
26 Возвращает Path.TryLoad()
```

<a id="sym-518314"></a>

## UE::Mutable::Private::LoadObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LoadUtils.cpp, строка 30 · function

```
UObject * UE::Mutable::Private::LoadObject(const FSoftObjectPtr & SoftObject)
```

AST · строки 30–37

```
32 Ветка препроцессора — #if WITH_EDITOR
33   Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
36 Возвращает SoftObject.LoadSynchronous()
```

<a id="sym-518315"></a>

## LogBenchmarkUtil::Write

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 36 · function

```
void LogBenchmarkUtil::Write(FArchive & Archive,const FString & Text)
```

AST · строки 36–44

```
38 Объявляет — const FString LogUID = TEXT("MUTABLE_BENCHMARK");
39 Вызывает UE_LOGF(LogMutable, Display, "%ls : %ls",*LogUID, *Text)
41 Объявляет — const FString ComposedString = FString::Printf(TEXT("%s\n"),*Text);
42 Объявляет — const FStringView StringView = ComposedString;
43 Вызывает Archive.Serialize(const_cast<ANSICHAR*>(StringCast<ANSICHAR>(StringView.GetData(), StringView.Len()).Get()), StringView.Len() * sizeof(ANSICHAR))
```

<a id="sym-518316"></a>

## CreateFile

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 48 · function

```
TSharedPtr<FArchive> CreateFile()
```

AST · строки 48–69

```
50 Объявляет — const FString Directory = FPaths::ProfilingDir() + TEXT("Mutable/Benchmark");
51 Вызывает IFileManager::Get().MakeDirectory(*Directory, true)
53 Объявляет — const FDateTime FileDate = FDateTime::Now();
54 Объявляет — const FString Filename = FString::Printf(TEXT("%s/%s.csv"), *Directory, *FileDate.ToString());
56 Объявляет — TSharedPtr<FArchive> Archive = MakeShareable(IFileManager::Get().CreateFileWriter(*Filename, FILEWRITE_AllowRead | FILEWRITE_NoFail));
57 Вызывает check(Archive)
59 Объявляет — const FString HeaderRow = TEXT( "ID_CO;ID_COI;ID_UpdateType;ID_Descriptor;ID_UpdateResult;" // Basic identifying data "Context_LevelBegunPlay;TriangleCount;" // The context of the update "Time_Queue;Time_Update;Time_TaskGetMesh;" // Time and memory data ... "Time_TaskGetImages;Time_TaskConvertResources;Time_TaskCallbacks;Memory_Update;Memory_Update_Real;" "Time_TaskUpdateImage;Memory_TaskUpdateImage;Memory_TaskUpdateImage_Real");
66 Вызывает LogBenchmarkUtil::Write(*Archive, HeaderRow)
68 Возвращает Archive
```

<a id="sym-518317"></a>

## FLogBenchmarkUtil::~FLogBenchmarkUtil

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 72 · function

```
FLogBenchmarkUtil::~FLogBenchmarkUtil()
```

AST · строки 72–78

```
74 Если (Archive)
76   Вызывает Archive->Close()
```

<a id="sym-518318"></a>

## FLogBenchmarkUtil::GetInstancesStats

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 81 · function

```
void FLogBenchmarkUtil::GetInstancesStats(int32 & OutNumInstances,int32 & OutNumBuiltInstances,int32 & OutNumAllocatedSkeletalMeshes) const
```

AST · строки 81–115

```
83 Записывает в OutNumInstances значение 0
84 Записывает в OutNumBuiltInstances значение 0
85 Записывает в OutNumAllocatedSkeletalMeshes значение 0
87 Цикл — for (TObjectIterator<UCustomizableObjectInstance> Instance; Instance; ++Instance)
89   Если (!IsValid(*Instance) || Instance->HasAnyFlags(RF_ClassDefaultObject))
92     Переходит к следующей итерации — continue;
95   Операция — ++OutNumInstances
97   Если (Instance->GetPrivate()->SkeletalMeshStatus == ESkeletalMeshStatus::Success)
99     Операция — ++OutNumBuiltInstances
102   Объявляет — UCustomizableObject* CO = Instance->GetCustomizableObject();
103   Если (CO)
105     Объявляет — TArray<FName> InstanceComponents = Instance->GetComponentNames();
106     Перебор — for (FName ComponentName: InstanceComponents)
108       Если (Instance->GetComponentMeshSkeletalMesh(ComponentName))
110         Операция — ++OutNumAllocatedSkeletalMeshes
```

<a id="sym-518319"></a>

## FLogBenchmarkUtil::AddTexture

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 118 · function

```
void FLogBenchmarkUtil::AddTexture(UTexture2D & Texture)
```

AST · строки 118–128

```
120 Вызывает check(IsInGameThread())
122 Если (!IsBenchmarkingReportingEnabled())
124   Завершает вызов без значения
127 Вызывает TextureTrackerArray.Add(&Texture)
```

<a id="sym-518320"></a>

## FLogBenchmarkUtil::UpdateStats

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 131 · function

```
void FLogBenchmarkUtil::UpdateStats()
```

AST · строки 131–180

```
133 Вызывает check(IsInGameThread())
135 Если (!IsBenchmarkingReportingEnabled())
137   Завершает вызов без значения
140 Объявляет — const UCustomizableObjectSystem* System = UCustomizableObjectSystem::GetInstanceChecked();
143 Объявляет — int32 LocalNumInstances = 0;
144 Объявляет — int32 LocalNumBuiltInstances = 0;
145 Объявляет — int32 LocalNumAllocatedSkeletalMeshes = 0;
147 Вызывает GetInstancesStats(LocalNumInstances, LocalNumBuiltInstances, LocalNumAllocatedSkeletalMeshes)
149 Записывает в NumInstances значение LocalNumInstances
150 Записывает в NumBuiltInstances значение LocalNumBuiltInstances
151 Записывает в NumAllocatedSkeletalMeshes значение LocalNumAllocatedSkeletalMeshes
153 Записывает в NumPendingInstanceUpdates значение System->GetNumPendingInstances()
156 Объявляет — uint32 LocalNumAllocatedTextures = 0;
157 Объявляет — uint64 LocalTextureGPUSize = 0;
159 Цикл — for (auto Iterator = TextureTrackerArray.CreateIterator(); Iterator; ++Iterator)
161   Если (Iterator->IsStale())
163     Вызывает Iterator.RemoveCurrent()
165   Иначе
165     Если (Iterator->IsValid())
167       Операция — ++LocalNumAllocatedTextures
169       Объявляет — UTexture2D* ActualTexture = Iterator->Get();
171       Если (ActualTexture && ActualTexture->GetResource())
173         Обновляет LocalTextureGPUSize операцией += с (*Iterator)->CalcTextureMemorySizeEnum(ETextureMipCount::TMC_ResidentMips)
178 Записывает в NumAllocatedTextures значение LocalNumAllocatedTextures
179 Записывает в TextureGPUSize значение LocalTextureGPUSize
```

<a id="sym-518321"></a>

## FLogBenchmarkUtil::FinishUpdateMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 183 · function

```
void FLogBenchmarkUtil::FinishUpdateMesh(const TSharedRef<FUpdateContextPrivate> & Context)
```

AST · строки 183–274

```
185 Вызывает check(IsInGameThread())
187 Если (!IsBenchmarkingReportingEnabled())
189   Завершает вызов без значения
192 Обновляет TotalUpdateTime операцией += с Context->UpdateTime
193 Операция — ++NumUpdates
195 Записывает в InstanceBuildTimeAvrg значение TotalUpdateTime / NumUpdates
197 Объявляет — const UCustomizableObjectInstance* Instance = Context->Instance.Get();
198 Если (!Instance)
200   Завершает вызов без значения
203 Объявляет — const UCustomizableObject* Object = Instance->GetCustomizableObject();
204 Если (!Object)
206   Завершает вызов без значения
209 Если (!Archive)
211   Записывает в Archive значение CreateFile()
215 Объявляет — uint32 TriangleCount = 0;
216 Перебор — for (const FName& ComponentName : Instance->GetComponentNames())
219   Если (const USkeletalMesh* InstanceSkeletalMesh = Instance->GetComponentMeshSkeletalMesh(ComponentName))
221     Объявляет — const FSkeletalMeshRenderData* RenderData = InstanceSkeletalMesh->GetResourceForRendering();
222     Вызывает check(RenderData)
225     Перебор — for (const FSkeletalMeshLODRenderData& RenderDataObject : RenderData->LODRenderData)
227       Перебор — for (const FSkelMeshRenderSection& Section : RenderDataObject.RenderSections)
229         Обновляет TriangleCount операцией += с Section.NumTriangles
236 Объявляет — FInstanceUpdateStats UpdateData;
237 Записывает в UpdateData.UpdateType значение TEXT("Mesh")
238 Записывает в UpdateData.CustomizableObjectPathName значение Context->Instance->GetCustomizableObject()->GetPathName()
239 Записывает в UpdateData.CustomizableObjectInstancePathName значение Instance->GetPathName()
240 Записывает в UpdateData.Descriptor значение Context->GetCapturedDescriptor().ToString()
241 Записывает в UpdateData.UpdateResult значение Context->UpdateResult
242 Записывает в UpdateData.bLevelBegunPlay значение Context->bLevelBegunPlay
243 Записывает в UpdateData.TriangleCount значение TriangleCount
244 Записывает в UpdateData.QueueTime значение Context->QueueTime * 1000
245 Записывает в UpdateData.UpdateTime значение Context->UpdateTime * 1000
246 Записывает в UpdateData.TaskGetMeshesTime значение Context->TaskGetMeshesTime * 1000
247 Записывает в UpdateData.TaskGetImagesTime значение Context->TaskGetImagesTime * 1000
248 Записывает в UpdateData.TaskConvertResourcesTime значение Context->TaskConvertResourcesTime * 1000
249 Записывает в UpdateData.TaskCallbacksTime значение Context->TaskCallbacksTime * 1000
250 Записывает в UpdateData.UpdatePeakMemory значение (Context->UpdateEndPeakBytes / 1024.0) / 1024.0
251 Записывает в UpdateData.UpdateRealPeakMemory значение (Context->UpdateEndRealPeakBytes / 1024.0) / 1024.0
254 Объявляет — const FString UpdateString = FString::Printf(TEXT("%s;%s;%s;%s;%s;%s;%u;%f;%f;%f;%f;%f;%f;%f;%f"), *UpdateData.CustomizableObjectPathName, *UpdateData.CustomizableObjectInstancePathName, *UpdateData.UpdateType, *UpdateData.Descriptor, *StaticEnum<EUpdateResult>()->GetValueAsString(UpdateData.UpdateResult), (UpdateData.bLevelBegunPlay ? TEXT("true") : TEXT("false")), UpdateData.TriangleCount, UpdateData.QueueTime, UpdateData.UpdateTime, UpdateData.TaskGetMeshesTime, UpdateData.TaskGetImagesTime, UpdateData.TaskConvertResourcesTime, UpdateData.TaskCallbacksTime, UpdateData.UpdatePeakMemory, UpdateData.UpdateRealPeakMemory);
270 Вызывает LogBenchmarkUtil::Write(*Archive, UpdateString)
271 Вызывает Archive->Flush()
273 Вызывает OnMeshUpdateReported.Broadcast(Context, UpdateData)
```

<a id="sym-518322"></a>

## FLogBenchmarkUtil::FinishUpdateImage

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 277 · function

```
void FLogBenchmarkUtil::FinishUpdateImage(const FString & CustomizableObjectPathName,const FString & InstancePathName,const FString & InstanceDescriptor,const bool bDidLevelBeginPlay,const double TaskUpdateImageTime,const int64 TaskUpdateImageMemoryPeak,const int64 TaskUpdateImageRealMemoryPeak)
```

AST · строки 277–316

```
279 Вызывает check(IsInGameThread())
281 Если (!IsBenchmarkingReportingEnabled())
283   Завершает вызов без значения
286 Если (!Archive)
288   Записывает в Archive значение CreateFile()
291 Объявляет — FInstanceUpdateStats MipsUpdateData;
292 Записывает в MipsUpdateData.UpdateType значение TEXT("Image")
293 Записывает в MipsUpdateData.CustomizableObjectPathName значение CustomizableObjectPathName
294 Записывает в MipsUpdateData.CustomizableObjectInstancePathName значение InstancePathName
295 Записывает в MipsUpdateData.Descriptor значение InstanceDescriptor
296 Записывает в MipsUpdateData.bLevelBegunPlay значение bDidLevelBeginPlay
297 Записывает в MipsUpdateData.TaskUpdateImageTime значение TaskUpdateImageTime * 1000
298 Записывает в MipsUpdateData.TaskUpdateImagePeakMemory значение (TaskUpdateImageMemoryPeak / 1024.0) / 1024.0
299 Записывает в MipsUpdateData.TaskUpdateImageRealPeakMemory значение (TaskUpdateImageRealMemoryPeak / 1024.0) / 1024.0
303 Объявляет — const FString UpdateString = FString::Printf(TEXT("%s;%s;%s;%s;;%s;;;;;;;;;;%f;%f;%f"), *MipsUpdateData.CustomizableObjectPathName, *MipsUpdateData.CustomizableObjectInstancePathName, *MipsUpdateData.UpdateType, *MipsUpdateData.Descriptor, (MipsUpdateData.bLevelBegunPlay ? TEXT("true") : TEXT("false")), MipsUpdateData.TaskUpdateImageTime, MipsUpdateData.TaskUpdateImagePeakMemory, MipsUpdateData.TaskUpdateImageRealPeakMemory);
312 Вызывает LogBenchmarkUtil::Write(*Archive, UpdateString)
313 Вызывает Archive->Flush()
315 Вызывает OnImageUpdateReported.Broadcast(MipsUpdateData)
```

<a id="sym-518323"></a>

## FLogBenchmarkUtil::SetBenchmarkReportingStateOverride

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 318 · function

```
void FLogBenchmarkUtil::SetBenchmarkReportingStateOverride(bool bIsEnabled)
```

Выполняет присваивание bIsEnabledOverride из bIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 318–321

```
320 Записывает в bIsEnabledOverride значение bIsEnabled
```

<a id="sym-518324"></a>

## FLogBenchmarkUtil::IsBenchmarkingReportingEnabled

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/LogBenchmarkUtil.cpp, строка 323 · function

```
bool FLogBenchmarkUtil::IsBenchmarkingReportingEnabled()
```

AST · строки 323–326

```
325 Возвращает CVarEnableBenchmark.GetValueOnAnyThread() || bIsEnabledOverride
```

<a id="sym-518325"></a>

## FMultilayerProjectorLayer::Read

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MultilayerProjector.cpp, строка 12 · function

```
void FMultilayerProjectorLayer::Read(const FCustomizableObjectInstanceDescriptor & Descriptor,const FString & ParamName,const int32 LayerIndex)
```

AST · строки 12–36

```
14 Если (!Descriptor.IsMultilayerProjector(ParamName))
16   Вызывает ensureAlwaysMsgf(false, TEXT("%s"), *MULTILAYER_PROJECTOR_PARAMETERS_INVALID)
17   Завершает вызов без значения
20 Вызывает check(LayerIndex >= 0 && LayerIndex < Descriptor.NumProjectorLayers(*ParamName))
23 Объявляет — ECustomizableObjectProjectorType DummyType;
24 Вызывает Descriptor.GetProjectorValue(ParamName, Position, Direction, Up, Scale, Angle, DummyType, LayerIndex)
28 Объявляет — const int32 ImageParamIndex = Descriptor.FindTypedParameterIndex(ParamName + IMAGE_PARAMETER_POSTFIX, EMutableParameterType::Int);
29 Записывает в Image значение Descriptor.IntParameters[ImageParamIndex].ParameterRangeValueNames[LayerIndex]
33 Объявляет — const int32 OpacityParamIndex = Descriptor.FindTypedParameterIndex(ParamName + OPACITY_PARAMETER_POSTFIX, EMutableParameterType::Float);
34 Записывает в Opacity значение Descriptor.FloatParameters[OpacityParamIndex].ParameterRangeValues[LayerIndex]
```

<a id="sym-518326"></a>

## FMultilayerProjectorLayer::Write

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MultilayerProjector.cpp, строка 39 · function

```
void FMultilayerProjectorLayer::Write(FCustomizableObjectInstanceDescriptor & Descriptor,const FString & ParamName,int32 LayerIndex) const
```

AST · строки 39–54

```
41 Если (!Descriptor.IsMultilayerProjector(ParamName))
43   Вызывает ensureAlwaysMsgf(false, TEXT("%s"), *MULTILAYER_PROJECTOR_PARAMETERS_INVALID)
44   Завершает вызов без значения
47 Вызывает check(LayerIndex >= 0 && LayerIndex < Descriptor.NumProjectorLayers(*ParamName))
50 Вызывает Descriptor.SetProjectorValue(ParamName, Position, Direction, Up, Scale, Angle, LayerIndex)
51 Вызывает Descriptor.SetIntParameterSelectedOption(ParamName + IMAGE_PARAMETER_POSTFIX, Image, LayerIndex)
52 Вызывает Descriptor.SetFloatParameterSelectedOption(ParamName + OPACITY_PARAMETER_POSTFIX, Opacity, LayerIndex)
```

<a id="sym-518327"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MultilayerProjector.cpp, строка 57 · function

```
uint32 GetTypeHash(const FMultilayerProjectorLayer & Key)
```

AST · строки 57–69

```
59 Объявляет — uint32 Hash = GetTypeHash(Key.Position);
61 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Direction))
62 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Up))
63 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Scale))
64 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Angle))
65 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Image))
66 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Opacity))
68 Возвращает Hash
```

<a id="sym-518328"></a>

## ProjectorUtils::GetEquivalentProjectorType

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableProjectorTypeUtils.cpp, строка 8 · function

```
ECustomizableObjectProjectorType ProjectorUtils::GetEquivalentProjectorType(UE::Mutable::Private::EProjectorType ProjectorType)
```

AST · строки 8–27

```
11 Выбор ветви — switch (ProjectorType)
13   Ветка UE::Mutable::Private::EProjectorType::Planar
14     Возвращает ECustomizableObjectProjectorType::Planar
16   Ветка UE::Mutable::Private::EProjectorType::Cylindrical
17     Возвращает ECustomizableObjectProjectorType::Cylindrical
19   Ветка UE::Mutable::Private::EProjectorType::Wrapping
20     Возвращает ECustomizableObjectProjectorType::Wrapping
22   Ветка UE::Mutable::Private::EProjectorType::Count
23   Ветка default
24     Вызывает checkNoEntry()
25     Возвращает ECustomizableObjectProjectorType::Planar
```

<a id="sym-518329"></a>

## ProjectorUtils::GetEquivalentProjectorType

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableProjectorTypeUtils.cpp, строка 30 · function

```
UE::Mutable::Private::EProjectorType ProjectorUtils::GetEquivalentProjectorType(ECustomizableObjectProjectorType ProjectorType)
```

AST · строки 30–47

```
32 Если (GetEquivalentProjectorType(UE::Mutable::Private::EProjectorType::Planar) == ProjectorType)
34   Возвращает UE::Mutable::Private::EProjectorType::Planar
36 Если (GetEquivalentProjectorType(UE::Mutable::Private::EProjectorType::Wrapping) == ProjectorType)
38   Возвращает UE::Mutable::Private::EProjectorType::Wrapping
40 Если (GetEquivalentProjectorType(UE::Mutable::Private::EProjectorType::Cylindrical) == ProjectorType)
42   Возвращает UE::Mutable::Private::EProjectorType::Cylindrical
45 Вызывает checkNoEntry()
46 Возвращает UE::Mutable::Private::EProjectorType::Count
```

<a id="sym-518330"></a>

## FMutableStreamRequest::FMutableStreamRequest

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 16 · function

```
FMutableStreamRequest::FMutableStreamRequest(const TSharedPtr<FModelStreamableBulkData> & InModelStreamableBulkData)
```

AST · строки 16–19

```
16 Инициализирует — : ModelStreamableBulkData(InModelStreamableBulkData)
18 Пустое тело функции.
```

<a id="sym-518331"></a>

## FMutableStreamRequest::GetModelStreamableBulkData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 22 · function

```
const TSharedPtr<FModelStreamableBulkData> & FMutableStreamRequest::GetModelStreamableBulkData() const
```

Границы Ctags · строки 22–25

```
24 Возвращает ModelStreamableBulkData
```

<a id="sym-518332"></a>

## FMutableStreamRequest::AddBlock

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 28 · function

```
void FMutableStreamRequest::AddBlock(const FMutableStreamableBlock & Block,UE::Mutable::Private::EStreamableDataType DataType,uint16 ResourceType,TArrayView<uint8> AllocatedMemoryView)
```

AST · строки 28–60

```
30 Если (bIsStreaming)
32   Вызывает check(false)
33   Завершает вызов без значения
36 Объявляет — IAsyncReadFileHandle* FileHandle = nullptr;
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (!ModelStreamableBulkData->bIsStoredInDDC)
41     Объявляет — int32 FileHandleIndex = OpenFilesIds.Find(Block.FileId);
42     Если (FileHandleIndex == INDEX_NONE)
44       Объявляет — const FString& FullFileName = ModelStreamableBulkData->FullFilePath + GetDataTypeExtension(DataType);
45       Объявляет — IAsyncReadFileHandle* ReadFileHandle = FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(*FullFileName);
46       Вызывает OpenFileHandles.Emplace(ReadFileHandle)
48       Записывает в FileHandleIndex значение OpenFilesIds.Add(Block.FileId)
49       Вызывает check(OpenFileHandles.Num() == OpenFilesIds.Num())
52     Если (OpenFileHandles.IsValidIndex(FileHandleIndex))
54       Записывает в FileHandle значение OpenFileHandles[FileHandleIndex].Get()
59 Вызывает BlockReadInfos.Emplace(Block.Offset, FileHandle, AllocatedMemoryView, Block.FileId, DataType, ResourceType, Block.Flags)
```

<a id="sym-518333"></a>

## FMutableStreamRequest::Stream

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 63 · function

```
UE::Tasks::FTask FMutableStreamRequest::Stream()
```

AST · строки 63–265

```
65 Если (bIsStreaming)
67   Вызывает check(false)
68   Возвращает UE::Tasks::MakeCompletedTask<void>()
71 Записывает в bIsStreaming значение true
73 Если (BlockReadInfos.IsEmpty())
75   Возвращает UE::Tasks::MakeCompletedTask<void>()
78 Перебор — for (const FBlockReadInfo& Block : BlockReadInfos)
80   Вызывает HeapMemory->CompletionEvents.Emplace(TEXT("AsyncReadDataReadyEvent"))
83 Вызывает UE::Tasks::Launch(TEXT("CustomizableObjectReadRequestTask"), [ ModelStreamableBulkData = ModelStreamableBulkData, BlockReadInfos = MoveTemp(BlockReadInfos), HeapMemory = this->HeapMemory ]() mutable { MUTABLE_CPUPROFILER_SCOPE(CustomizableInstanceLoadBlocksAsyncRead_Request); FScopeLock Lock(&HeapMemory->ReadRequestLock); // Task cancelled, early out. if (HeapMemory->bIsCancelled) { // Trigger preallocated events to complete GatherStreamingRequestsCompletionTask prerequisites for (UE::Tasks::FTaskEvent& CompletionEvent : HeapMemory->CompletionEvents) { CompletionEvent.Trigger(); } return; } #if WITH_EDITOR if (ModelStreamableBulkData->bIsStoredInDDC) { using namespace UE::DerivedData; UE::FSharedString SharedName = UE::FSharedString(TEXT("MutableStreamRequest")); TArray<FCacheGetValueRequest> Requests; Requests.Reserve(BlockReadInfos.Num()); TArray<uint32> UniqueFileIds; for (const FBlockReadInfo& Block : BlockReadInfos) { if (UniqueFileIds.Find(Block.FileId) == INDEX_NONE) { FCacheGetValueRequest Request; Request.Name = SharedName; Request.Key = ModelStreamableBulkData->DDCKey; Request.Key.Hash = ModelStreamableBulkData->DDCValues[Block.FileId]; Request.UserData = (uint32)Block.FileId; Request.Policy = ModelStreamableBulkData->DDCDefaultPolicy; Requests.Add(MoveTemp(Request)); UniqueFileIds.Add(Block.FileId); } } HeapMemory->DDCRequestOwner = MakeShared<FRequestOwner>(EPriority::High); HeapMemory->DDCRequestOwner->KeepAlive(); GetCache().GetValue(Requests, *HeapMemory->DDCRequestOwner, [HeapMemory, BlockReadInfos = MoveTemp(BlockReadInfos)](FCacheGetValueResponse&& Response) mutable { MUTABLE_CPUPROFILER_SCOPE(MutableStreamRequest_DDC_Callback); bool bSuccess = Response.Status == EStatus::Ok; if (!bSuccess) { for (UE::Tasks::FTaskEvent& CompletionEvent : HeapMemory->CompletionEvents) { CompletionEvent.Trigger(); } return; } for (int32 Index = 0; Index < BlockReadInfos.Num(); ++Index) { const FBlockReadInfo& Block = BlockReadInfos[Index]; if (Block.FileId == Response.UserData) { const FCompressedBuffer& CompressedBuffer = Response.Value.GetData(); if (!CompressedBuffer.IsNull()) { const uint64 Size = Block.AllocatedMemoryView.Num(); if (Size == CompressedBuffer.GetRawSize()) { bSuccess = CompressedBuffer.TryDecompressTo(MakeMemoryView(Block.AllocatedMemoryView.GetData(), Size)); } else if (Block.Offset + Size <= CompressedBuffer.GetRawSize()) { FCompressedBufferReader BufferReader(CompressedBuffer); bSuccess = BufferReader.TryDecompressTo(MakeMemoryView(Block.AllocatedMemoryView.GetData(), Size), Block.Offset); } } HeapMemory->CompletionEvents[Index].Trigger(); } } }); return; } #endif const bool bUseFBulkData = !ModelStreamableBulkData->StreamableBulkData.IsEmpty(); const EAsyncIOPriorityAndFlags Priority = CVarMutableHighPriorityLoading.GetValueOnAnyThread() ? AIOP_High : AIOP_Normal; const int32 NumBlocks = BlockReadInfos.Num(); for (int32 Index = 0; Index < NumBlocks; ++Index) { const FBlockReadInfo& Block = BlockReadInfos[Index]; UE::Tasks::FTaskEvent& CompletionEvent = HeapMemory->CompletionEvents[Index]; if (bUseFBulkData) { FBulkDataIORequestCallBack IOCallback = [CompletionEvent, FileId = Block.FileId](bool bWasCancelled, IBulkDataIORequest*) mutable { CompletionEvent.Trigger(); }; check(ModelStreamableBulkData->StreamableBulkData.IsValidIndex(Block.FileId)); FByteBulkData& ByteBulkData = ModelStreamableBulkData->StreamableBulkData[Block.FileId]; HeapMemory->BulkReadRequests.Add(TSharedPtr<IBulkDataIORequest>(ByteBulkData.CreateStreamingRequest( BulkDataFileOffset + Block.Offset, (int64)Block.AllocatedMemoryView.Num(), Priority, &IOCallback, Block.AllocatedMemoryView.GetData()))); } else if (Block.FileHandle) { FAsyncFileCallBack ReadRequestCallBack = [CompletionEvent, FileId = Block.FileId](bool bWasCancelled, IAsyncReadRequest*) mutable { CompletionEvent.Trigger(); }; HeapMemory->ReadRequests.Add(TSharedPtr<IAsyncReadRequest>(Block.FileHandle->ReadRequest( BulkDataFileOffset + Block.Offset, (int64)Block.AllocatedMemoryView.Num(), Priority, &ReadRequestCallBack, Block.AllocatedMemoryView.GetData()))); } else { ensure(false); CompletionEvent.Trigger(); } } }, UE::Tasks::ETaskPriority::High)
232 Возвращает UE::Tasks::Launch(TEXT("GatherStreamingRequestsCompletionTask"), [ OpenFileHandles = OpenFileHandles, HeapMemory = this->HeapMemory ]() mutable { { FScopeLock Lock(&HeapMemory->ReadRequestLock); for (TSharedPtr<IAsyncReadRequest>& ReadRequest : HeapMemory->ReadRequests) { if (ReadRequest) { ReadRequest->WaitCompletion(); } } for (TSharedPtr<IBulkDataIORequest>& BulkReadRequest : HeapMemory->BulkReadRequests) { if (BulkReadRequest) { BulkReadRequest->WaitCompletion(); } } HeapMemory->BulkReadRequests.Empty(); HeapMemory->ReadRequests.Empty(); } OpenFileHandles.Empty(); }, HeapMemory->CompletionEvents, UE::Tasks::ETaskPriority::High)
```

<a id="sym-518334"></a>

## FMutableStreamRequest::Stream::__anon99563d840102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 89 · function

```
FMutableStreamRequest::Stream::__anon99563d840102()
```

Лямбда AST · строки 89–228

```
84 Захват лямбды — [ ModelStreamableBulkData = ModelStreamableBulkData, BlockReadInfos = MoveTemp(BlockReadInfos), HeapMemory = this->HeapMemory ]
90 Вызывает MUTABLE_CPUPROFILER_SCOPE(CustomizableInstanceLoadBlocksAsyncRead_Request)
91 Объявляет — FScopeLock Lock(&HeapMemory->ReadRequestLock);
94 Если (HeapMemory->bIsCancelled)
97   Перебор — for (UE::Tasks::FTaskEvent& CompletionEvent : HeapMemory->CompletionEvents)
99     Вызывает CompletionEvent.Trigger()
102   Завершает вызов без значения
105 Ветка препроцессора — #if WITH_EDITOR
106   Если (ModelStreamableBulkData->bIsStoredInDDC)
108     Объявляет — using namespace UE::DerivedData;
110     Объявляет — UE::FSharedString SharedName = UE::FSharedString(TEXT("MutableStreamRequest"));
112     Объявляет — TArray<FCacheGetValueRequest> Requests;
113     Вызывает Requests.Reserve(BlockReadInfos.Num())
115     Объявляет — TArray<uint32> UniqueFileIds;
116     Перебор — for (const FBlockReadInfo& Block : BlockReadInfos)
118       Если (UniqueFileIds.Find(Block.FileId) == INDEX_NONE)
120         Объявляет — FCacheGetValueRequest Request;
121         Записывает в Request.Name значение SharedName
122         Записывает в Request.Key значение ModelStreamableBulkData->DDCKey
123         Записывает в Request.Key.Hash значение ModelStreamableBulkData->DDCValues[Block.FileId]
124         Записывает в Request.UserData значение (uint32)Block.FileId
125         Записывает в Request.Policy значение ModelStreamableBulkData->DDCDefaultPolicy
126         Вызывает Requests.Add(MoveTemp(Request))
128         Вызывает UniqueFileIds.Add(Block.FileId)
132     Записывает в HeapMemory->DDCRequestOwner значение MakeShared<FRequestOwner>(EPriority::High)
133     Вызывает HeapMemory->DDCRequestOwner->KeepAlive()
135     Вызывает GetCache().GetValue(Requests, *HeapMemory->DDCRequestOwner, [HeapMemory, BlockReadInfos = MoveTemp(BlockReadInfos)](FCacheGetValueResponse&& Response) mutable { MUTABLE_CPUPROFILER_SCOPE(MutableStreamRequest_DDC_Callback); bool bSuccess = Response.Status == EStatus::Ok; if (!bSuccess) { for (UE::Tasks::FTaskEvent& CompletionEvent : HeapMemory->CompletionEvents) { CompletionEvent.Trigger(); } return; } for (int32 Index = 0; Index < BlockReadInfos.Num(); ++Index) { const FBlockReadInfo& Block = BlockReadInfos[Index]; if (Block.FileId == Response.UserData) { const FCompressedBuffer& CompressedBuffer = Response.Value.GetData(); if (!CompressedBuffer.IsNull()) { const uint64 Size = Block.AllocatedMemoryView.Num(); if (Size == CompressedBuffer.GetRawSize()) { bSuccess = CompressedBuffer.TryDecompressTo(MakeMemoryView(Block.AllocatedMemoryView.GetData(), Size)); } else if (Block.Offset + Size <= CompressedBuffer.GetRawSize()) { FCompressedBufferReader BufferReader(CompressedBuffer); bSuccess = BufferReader.TryDecompressTo(MakeMemoryView(Block.AllocatedMemoryView.GetData(), Size), Block.Offset); } } HeapMemory->CompletionEvents[Index].Trigger(); } } })
176     Завершает вызов без значения
180 Объявляет — const bool bUseFBulkData = !ModelStreamableBulkData->StreamableBulkData.IsEmpty();
181 Объявляет — const EAsyncIOPriorityAndFlags Priority = CVarMutableHighPriorityLoading.GetValueOnAnyThread() ? AIOP_High : AIOP_Normal;
183 Объявляет — const int32 NumBlocks = BlockReadInfos.Num();
184 Цикл — for (int32 Index = 0; Index < NumBlocks; ++Index)
186   Объявляет — const FBlockReadInfo& Block = BlockReadInfos[Index];
187   Объявляет — UE::Tasks::FTaskEvent& CompletionEvent = HeapMemory->CompletionEvents[Index];
189   Если (bUseFBulkData)
191     Объявляет — FBulkDataIORequestCallBack IOCallback = [CompletionEvent, FileId = Block.FileId](bool bWasCancelled, IBulkDataIORequest*) mutable { CompletionEvent.Trigger(); };
197     Вызывает check(ModelStreamableBulkData->StreamableBulkData.IsValidIndex(Block.FileId))
198     Объявляет — FByteBulkData& ByteBulkData = ModelStreamableBulkData->StreamableBulkData[Block.FileId];
200     Вызывает HeapMemory->BulkReadRequests.Add(TSharedPtr<IBulkDataIORequest>(ByteBulkData.CreateStreamingRequest( BulkDataFileOffset + Block.Offset, (int64)Block.AllocatedMemoryView.Num(), Priority, &IOCallback, Block.AllocatedMemoryView.GetData())))
207   Иначе
207     Если (Block.FileHandle)
209       Объявляет — FAsyncFileCallBack ReadRequestCallBack = [CompletionEvent, FileId = Block.FileId](bool bWasCancelled, IAsyncReadRequest*) mutable { CompletionEvent.Trigger(); };
215       Вызывает HeapMemory->ReadRequests.Add(TSharedPtr<IAsyncReadRequest>(Block.FileHandle->ReadRequest( BulkDataFileOffset + Block.Offset, (int64)Block.AllocatedMemoryView.Num(), Priority, &ReadRequestCallBack, Block.AllocatedMemoryView.GetData())))
222     Иначе
224       Вызывает ensure(false)
225       Вызывает CompletionEvent.Trigger()
```

<a id="sym-518335"></a>

## FMutableStreamRequest::Stream::__anon99563d840102::__anon99563d840202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 137 · function

```
FMutableStreamRequest::Stream::__anon99563d840102::__anon99563d840202(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 137–174

```
136 Захват лямбды — [HeapMemory, BlockReadInfos = MoveTemp(BlockReadInfos)]
138 Вызывает MUTABLE_CPUPROFILER_SCOPE(MutableStreamRequest_DDC_Callback)
139 Объявляет — bool bSuccess = Response.Status == EStatus::Ok;
141 Если (!bSuccess)
143   Перебор — for (UE::Tasks::FTaskEvent& CompletionEvent : HeapMemory->CompletionEvents)
145     Вызывает CompletionEvent.Trigger()
148   Завершает вызов без значения
151 Цикл — for (int32 Index = 0; Index < BlockReadInfos.Num(); ++Index)
153   Объявляет — const FBlockReadInfo& Block = BlockReadInfos[Index];
154   Если (Block.FileId == Response.UserData)
156     Объявляет — const FCompressedBuffer& CompressedBuffer = Response.Value.GetData();
157     Если (!CompressedBuffer.IsNull())
159       Объявляет — const uint64 Size = Block.AllocatedMemoryView.Num();
160       Если (Size == CompressedBuffer.GetRawSize())
162         Записывает в bSuccess значение CompressedBuffer.TryDecompressTo(MakeMemoryView(Block.AllocatedMemoryView.GetData(), Size))
164       Иначе
164         Если (Block.Offset + Size <= CompressedBuffer.GetRawSize())
166           Объявляет — FCompressedBufferReader BufferReader(CompressedBuffer);
167           Записывает в bSuccess значение BufferReader.TryDecompressTo(MakeMemoryView(Block.AllocatedMemoryView.GetData(), Size), Block.Offset)
171     Вызывает HeapMemory->CompletionEvents[Index].Trigger()
```

<a id="sym-518336"></a>

## FMutableStreamRequest::Stream::__anon99563d840102::__anon99563d840302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 193 · function

```
FMutableStreamRequest::Stream::__anon99563d840102::__anon99563d840302(bool bWasCancelled, IBulkDataIORequest*)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [CompletionEvent, FileId = Block.FileId]
194 Вызывает CompletionEvent.Trigger()
```

<a id="sym-518337"></a>

## FMutableStreamRequest::Stream::__anon99563d840102::__anon99563d840402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 211 · function

```
FMutableStreamRequest::Stream::__anon99563d840102::__anon99563d840402(bool bWasCancelled, IAsyncReadRequest*)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [CompletionEvent, FileId = Block.FileId]
212 Вызывает CompletionEvent.Trigger()
```

<a id="sym-518338"></a>

## FMutableStreamRequest::Stream::__anon99563d840502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 237 · function

```
FMutableStreamRequest::Stream::__anon99563d840502()
```

Лямбда AST · строки 237–262

```
233 Захват лямбды — [ OpenFileHandles = OpenFileHandles, HeapMemory = this->HeapMemory ]
239 Объявляет — FScopeLock Lock(&HeapMemory->ReadRequestLock);
241 Перебор — for (TSharedPtr<IAsyncReadRequest>& ReadRequest : HeapMemory->ReadRequests)
243   Если (ReadRequest)
245     Вызывает ReadRequest->WaitCompletion()
249 Перебор — for (TSharedPtr<IBulkDataIORequest>& BulkReadRequest : HeapMemory->BulkReadRequests)
251   Если (BulkReadRequest)
253     Вызывает BulkReadRequest->WaitCompletion()
257 Вызывает HeapMemory->BulkReadRequests.Empty()
258 Вызывает HeapMemory->ReadRequests.Empty()
261 Вызывает OpenFileHandles.Empty()
```

<a id="sym-518339"></a>

## FMutableStreamRequest::Cancel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 268 · function

```
void FMutableStreamRequest::Cancel()
```

AST · строки 268–292

```
270 Объявляет — FScopeLock Lock(&HeapMemory->ReadRequestLock);
272 Если (!HeapMemory->bIsCancelled)
274   Записывает в HeapMemory->bIsCancelled значение true
276   Перебор — for (TSharedPtr<IAsyncReadRequest>& ReadRequest : HeapMemory->ReadRequests)
278     Если (ReadRequest)
280       Вызывает ReadRequest->Cancel()
284   Перебор — for (TSharedPtr<IBulkDataIORequest>& BulkReadRequest : HeapMemory->BulkReadRequests)
286     Если (BulkReadRequest)
288       Вызывает BulkReadRequest->Cancel()
```

<a id="sym-518340"></a>

## FMutableStreamRequest::FBlockReadInfo::FBlockReadInfo

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.cpp, строка 295 · function

```
FMutableStreamRequest::FBlockReadInfo::FBlockReadInfo(uint64 InOffset,IAsyncReadFileHandle * InFileHandle,TArrayView<uint8> & InAllocatedMemoryView,uint32 InFileId,UE::Mutable::Private::EStreamableDataType InDataType,uint16 InResourceType,uint16 InResourceFlags)
```

Границы Ctags · строки 295–305

```
304 Пустое тело функции.
```

<a id="sym-518341"></a>

## FMutableStreamRequest::FMutableStreamRequest

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.h, строка 28 · prototype

```
FMutableStreamRequest::FMutableStreamRequest(const TSharedPtr<FModelStreamableBulkData> & InModelStreamableBulkData)
```

[Разбор связанной реализации](symbols-0519.md#sym-518330)

<a id="sym-518342"></a>

## FMutableStreamRequest::GetModelStreamableBulkData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.h, строка 30 · prototype

```
const TSharedPtr<FModelStreamableBulkData> & FMutableStreamRequest::GetModelStreamableBulkData() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518331)

<a id="sym-518343"></a>

## FMutableStreamRequest::AddBlock

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.h, строка 33 · prototype

```
void FMutableStreamRequest::AddBlock(const FMutableStreamableBlock & Block,UE::Mutable::Private::EStreamableDataType DataType,uint16 InResourceType,TArrayView<uint8> AllocatedMemoryView)
```

[Разбор связанной реализации](symbols-0519.md#sym-518332)

Комментарий исходника

```
Add a block to stream.
```

<a id="sym-518344"></a>

## FMutableStreamRequest::Stream

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.h, строка 36 · prototype

```
UE::Tasks::FTask FMutableStreamRequest::Stream()
```

[Разбор связанной реализации](symbols-0519.md#sym-518333)

Комментарий исходника

```
Stream the previously requested data.
```

<a id="sym-518345"></a>

## FMutableStreamRequest::Cancel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.h, строка 39 · prototype

```
void FMutableStreamRequest::Cancel()
```

[Разбор связанной реализации](symbols-0519.md#sym-518339)

Комментарий исходника

```
Cancel pending requests
```

<a id="sym-518346"></a>

## FMutableStreamRequest::FBlockReadInfo::FBlockReadInfo

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.h, строка 44 · prototype

```
FMutableStreamRequest::FBlockReadInfo::FBlockReadInfo()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-518347"></a>

## FMutableStreamRequest::FBlockReadInfo::FBlockReadInfo

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamRequest.h, строка 45 · prototype

```
FMutableStreamRequest::FBlockReadInfo::FBlockReadInfo(uint64 InOffset,IAsyncReadFileHandle * InFileHandle,TArrayView<uint8> & InAllocatedMemoryView,uint32 InFileId,UE::Mutable::Private::EStreamableDataType InDataType,uint16 InResourceType,uint16 InResourceFlags)
```

[Разбор связанной реализации](symbols-0519.md#sym-518340)

<a id="sym-518348"></a>

## FMutableStreamableManager::Tick

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamableManager.cpp, строка 6 · function

```
void FMutableStreamableManager::Tick(bool bBlocking)
```

AST · строки 6–27

```
8 Если (bBlocking)
10   Перебор — for (const TSharedRef<FMutableStreamableHandle>& MutableStreamableHandle : StreamableHandles)
12     Если (!MutableStreamableHandle->bCompleted)
14       Объявляет — TArray<FSoftObjectPath> RequestedAssets;
15       Вызывает MutableStreamableHandle->Handle->GetRequestedAssets(RequestedAssets)
17       Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
18       Вызывает StreamableManager.RequestSyncLoad(RequestedAssets)
20       Вызывает MutableStreamableHandle->Delegate.ExecuteIfBound()
21       Вызывает MutableStreamableHandle->Handle->CancelHandle()
25   Вызывает StreamableHandles.Empty()
```

<a id="sym-518349"></a>

## FMutableStreamableManager::GetRemainingWork

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/MutableStreamableManager.cpp, строка 30 · function

```
int32 FMutableStreamableManager::GetRemainingWork() const
```

Возвращает результат StreamableHandles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает StreamableHandles.Num()
```

<a id="sym-518350"></a>

## UnrealConversionUtils::__anon465684c30111::FStaticMeshVertexBuffers_InitWithMutableData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 49 · function

```
void UnrealConversionUtils::__anon465684c30111::FStaticMeshVertexBuffers_InitWithMutableData(FStaticMeshVertexBuffers & OutVertexBuffers,const int32 NumVertices,const int32 NumTexCoords,const bool bUseFullPrecisionUVs,const bool bUseFullPrecisionTangentBasis,const bool bNeedCPUAccess,const void * InMutablePositionData,const void * InMutableTangentData,const void * InMutableTextureData)
```

AST · строки 49–75

```
61 Вызывает OutVertexBuffers.PositionVertexBuffer.Init(NumVertices, bNeedCPUAccess)
62 Вызывает FMemory::Memcpy(OutVertexBuffers.PositionVertexBuffer.GetVertexData(), InMutablePositionData, NumVertices * OutVertexBuffers.PositionVertexBuffer.GetStride())
66 Вызывает check(!OutVertexBuffers.StaticMeshVertexBuffer.IsInitialized() || OutVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs() == bUseFullPrecisionUVs)
67 Вызывает OutVertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(bUseFullPrecisionUVs)
69 Вызывает check(!OutVertexBuffers.StaticMeshVertexBuffer.IsInitialized() || OutVertexBuffers.StaticMeshVertexBuffer.GetUseHighPrecisionTangentBasis() == bUseFullPrecisionTangentBasis)
70 Вызывает OutVertexBuffers.StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(bUseFullPrecisionTangentBasis)
72 Вызывает OutVertexBuffers.StaticMeshVertexBuffer.Init(NumVertices, NumTexCoords, bNeedCPUAccess)
73 Вызывает FMemory::Memcpy(OutVertexBuffers.StaticMeshVertexBuffer.GetTangentData(), InMutableTangentData, OutVertexBuffers.StaticMeshVertexBuffer.GetTangentSize())
74 Вызывает FMemory::Memcpy(OutVertexBuffers.StaticMeshVertexBuffer.GetTexCoordData(), InMutableTextureData, OutVertexBuffers.StaticMeshVertexBuffer.GetTexCoordSize())
```

<a id="sym-518351"></a>

## UnrealConversionUtils::__anon465684c30111::FColorVertexBuffers_InitWithMutableData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 84 · function

```
void UnrealConversionUtils::__anon465684c30111::FColorVertexBuffers_InitWithMutableData(FStaticMeshVertexBuffers & OutVertexBuffers,const int32 NumVertices,const void * InMutableColorData)
```

AST · строки 84–93

```
91 Вызывает OutVertexBuffers.ColorVertexBuffer.Init(NumVertices)
92 Вызывает FMemory::Memcpy(OutVertexBuffers.ColorVertexBuffer.GetVertexData(), InMutableColorData, NumVertices * OutVertexBuffers.ColorVertexBuffer.GetStride())
```

<a id="sym-518352"></a>

## UnrealConversionUtils::__anon465684c30111::FSkinWeightVertexBuffer_InitWithMutableData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 107 · function

```
void UnrealConversionUtils::__anon465684c30111::FSkinWeightVertexBuffer_InitWithMutableData(FSkinWeightVertexBuffer & OutVertexWeightBuffer,const int32 NumVertices,const int32 NumBoneInfluences,const bool bNeedCPUAccess,const void * InMutableData,const int32 BoneIndexSizeSource,const int32 BoneWeightSizeSource,const bool bIsStreaming)
```

AST · строки 107–273

```
117 Вызывает MUTABLE_CPUPROFILER_SCOPE(InitSkinWeightVertexBuffer)
119 Вызывает OutVertexWeightBuffer.SetNeedsCPUAccess(bNeedCPUAccess)
121 Вызывает check(BoneIndexSizeSource == 1 || BoneIndexSizeSource == 2)
122 Вызывает check(BoneWeightSizeSource == 1 || BoneWeightSizeSource == 2)
124 Объявляет — FSkinWeightDataVertexBuffer* VertexBuffer = OutVertexWeightBuffer.GetDataVertexBuffer();
126 Если (!bIsStreaming)
128   Вызывает OutVertexWeightBuffer.SetUse16BitBoneIndex(BoneIndexSizeSource == sizeof(uint16))
129   Вызывает OutVertexWeightBuffer.SetUse16BitBoneWeight(BoneWeightSizeSource == sizeof(uint16))
131   Вызывает VertexBuffer->SetMetaData(NumVertices, NumBoneInfluences, VertexBuffer->Use16BitBoneIndex(), VertexBuffer->Use16BitBoneWeight())
134 Если (!NumVertices)
136   Завершает вызов без значения
139 Объявляет — int32 MaxBoneInfluences = VertexBuffer->GetMaxBoneInfluences();
141 Объявляет — bool bIsVariableBonesPerVertex = VertexBuffer->GetVariableBonesPerVertex();
143 Если (!bIsVariableBonesPerVertex)
145   Вызывает VertexBuffer->Init(MaxBoneInfluences * NumVertices, NumVertices)
148   Объявляет — const int32 BoneIndexSize = OutVertexWeightBuffer.GetBoneIndexByteSize();
149   Объявляет — const int32 BoneWeightSize = OutVertexWeightBuffer.GetBoneWeightByteSize();
151   Объявляет — const int32 BoneIndicesStride = BoneIndexSize * MaxBoneInfluences;
152   Объявляет — const int32 BoneWeightsStride = BoneWeightSize * MaxBoneInfluences;
153   Объявляет — const int32 DestDataStride = BoneIndicesStride + BoneWeightsStride;
155   Объявляет — const int32 SourceBoneIndicesStride = BoneIndexSizeSource * NumBoneInfluences;
156   Объявляет — const int32 SourceBoneWeightsStride = BoneWeightSizeSource * NumBoneInfluences;
157   Объявляет — const int32 SourceDataStride = SourceBoneIndicesStride + SourceBoneWeightsStride;
159   Объявляет — const int32 NumBoneInfluencesToCopy = FMath::Min(MaxBoneInfluences, NumBoneInfluences);
161   Объявляет — uint8* DestData = VertexBuffer->GetWeightData();
162   Объявляет — const uint8* SourceData = reinterpret_cast<const uint8*>(InMutableData);
164   Если (BoneIndexSize == BoneIndexSizeSource && BoneWeightSize == BoneWeightSizeSource)
167     Если (MaxBoneInfluences == NumBoneInfluences)
169       Объявляет — uint32 OutVertexWeightBufferSize = VertexBuffer->GetVertexDataSize();
170       Вызывает FMemory::Memcpy(DestData, SourceData, OutVertexWeightBufferSize)
172     Иначе
174       Вызывает FMemory::Memzero(DestData, DestDataStride * NumVertices)
176       Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
178         Вызывает FMemory::Memcpy(DestData, SourceData, BoneIndexSizeSource * NumBoneInfluencesToCopy)
179         Вызывает FMemory::Memcpy(DestData + BoneIndicesStride, SourceData + SourceBoneIndicesStride, BoneWeightSizeSource * NumBoneInfluencesToCopy)
181         Обновляет DestData операцией += с DestDataStride
182         Обновляет SourceData операцией += с SourceDataStride
186   Иначе
188     Вызывает FMemory::Memzero(DestData, DestDataStride * NumVertices)
190     Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
192       Если (BoneIndexSize == BoneIndexSizeSource)
195         Вызывает FMemory::Memcpy(DestData, SourceData, BoneIndexSizeSource * NumBoneInfluencesToCopy)
197       Иначе
200         Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBoneInfluencesToCopy; ++BoneIndex)
202           Записывает в *(((uint16*)DestData) + BoneIndex) значение *(SourceData + BoneIndex)
206       Обновляет DestData операцией += с BoneIndicesStride
207       Обновляет SourceData операцией += с SourceBoneIndicesStride
210       Если (BoneWeightSize == BoneWeightSizeSource)
212         Вызывает FMemory::Memcpy(DestData, SourceData, BoneWeightSizeSource * NumBoneInfluencesToCopy)
214       Иначе
217         Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBoneInfluencesToCopy; ++BoneIndex)
219           Записывает в *(((uint16*)DestData) + BoneIndex) значение (*(SourceData + BoneIndex) * 257)
223       Обновляет DestData операцией += с BoneWeightsStride
224       Обновляет SourceData операцией += с SourceBoneWeightsStride
228 Иначе
230   Объявляет — TArray<FSkinWeightInfo> TempVertices;
231   Вызывает TempVertices.SetNumZeroed(NumVertices)
233   Объявляет — const uint8* MutableData = reinterpret_cast<const uint8*>(InMutableData);
234   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
236     Объявляет — FSkinWeightInfo& SkinWeightInfo = TempVertices[VertexIndex];
239     Если (BoneIndexSizeSource == sizeof(FBoneIndexType))
241       Вызывает FMemory::Memcpy(&SkinWeightInfo.InfluenceBones[0], MutableData, NumBoneInfluences * BoneIndexSizeSource)
242       Обновляет MutableData операцией += с NumBoneInfluences * BoneIndexSizeSource
244     Иначе
246       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumBoneInfluences; ++InfluenceIndex)
248         Записывает в SkinWeightInfo.InfluenceBones[InfluenceIndex] значение static_cast<FBoneIndexType>(*MutableData)
249         Обновляет MutableData операцией += с BoneIndexSizeSource
254     Если (BoneWeightSizeSource == sizeof(uint16))
256       Вызывает FMemory::Memcpy(&SkinWeightInfo.InfluenceWeights[0], MutableData, NumBoneInfluences * BoneWeightSizeSource)
257       Обновляет MutableData операцией += с NumBoneInfluences * BoneWeightSizeSource
259     Иначе
261       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumBoneInfluences; ++InfluenceIndex)
263         Объявляет — const uint16 SourceWeight = *MutableData;
264         Записывает в SkinWeightInfo.InfluenceWeights[InfluenceIndex] значение static_cast<uint16>((SourceWeight << 8) | SourceWeight)
265         Обновляет MutableData операцией += с BoneWeightSizeSource
271   Записывает в OutVertexWeightBuffer значение TempVertices
```

<a id="sym-518353"></a>

## UnrealConversionUtils::__anon465684c30111::ComputeMorphTargetsMinAndMaxValues

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 282 · function

```
void UnrealConversionUtils::__anon465684c30111::ComputeMorphTargetsMinAndMaxValues(TConstArrayView<const FMorphTargetLODModel * > MorphTargets,TArrayView<FVector4f> OutMinimumValues,TArrayView<FVector4f> OutMaximumValues)
```

AST · строки 282–320

```
284 Вызывает check(OutMinimumValues.Num() == MorphTargets.Num())
285 Вызывает check(OutMaximumValues.Num() == MorphTargets.Num())
287 Цикл — for (int32 MorphIndex = 0; MorphIndex < MorphTargets.Num(); ++MorphIndex)
289   Объявляет — const FMorphTargetLODModel* MorphLODModel = MorphTargets[MorphIndex];
291   Объявляет — FVector4f MaximumValues = FVector4f(0.0f, 0.0f, 0.0f, 0.0f);
292   Объявляет — FVector4f MinimumValues = FVector4f(0.0f, 0.0f, 0.0f, 0.0f);
294   Если (MorphLODModel && MorphLODModel->Vertices.Num())
296     Записывает в MaximumValues значение FVector4f(-FLT_MAX, -FLT_MAX, -FLT_MAX, -FLT_MAX)
297     Записывает в MinimumValues значение FVector4f( FLT_MAX, FLT_MAX, FLT_MAX, FLT_MAX)
299     Перебор — for (const FMorphTargetDelta& MorphDelta : MorphLODModel->Vertices)
301       Объявляет — const FVector3f& PositionDelta = MorphDelta.PositionDelta;
302       Объявляет — const FVector3f& TangentZDelta = MorphDelta.TangentZDelta;
304       Записывает в MaximumValues[0] значение FMath::Max(MaximumValues[0], PositionDelta.X)
305       Записывает в MaximumValues[1] значение FMath::Max(MaximumValues[1], PositionDelta.Y)
306       Записывает в MaximumValues[2] значение FMath::Max(MaximumValues[2], PositionDelta.Z)
307       Записывает в MaximumValues[3] значение FMath::Max(MaximumValues[3], FMath::Max(TangentZDelta.X, FMath::Max(TangentZDelta.Y, TangentZDelta.Z)))
309       Записывает в MinimumValues[0] значение FMath::Min(MinimumValues[0], PositionDelta.X)
310       Записывает в MinimumValues[1] значение FMath::Min(MinimumValues[1], PositionDelta.Y)
311       Записывает в MinimumValues[2] значение FMath::Min(MinimumValues[2], PositionDelta.Z)
312       Записывает в MinimumValues[3] значение FMath::Min(MinimumValues[3], FMath::Min(TangentZDelta.X, FMath::Min(TangentZDelta.Y, TangentZDelta.Z)))
317   Записывает в OutMinimumValues[MorphIndex] значение MinimumValues
318   Записывает в OutMaximumValues[MorphIndex] значение MaximumValues
```

<a id="sym-518354"></a>

## UnrealConversionUtils::SetupRenderSections

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 323 · function

```
bool UnrealConversionUtils::SetupRenderSections(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * InMutableMesh,const FReferenceSkeleton & InRefSkeleton,const TArray<FName> & InBoneMap,const int32 InFirstBoneMapIndex)
```

AST · строки 323–408

```
330 Вызывает check(InMutableMesh)
332 Объявляет — const int32 SurfaceCount = InMutableMesh->GetSurfaceCount();
333 Если (SurfaceCount != LODResource.RenderSections.Num())
335   Вызывает UE_LOGF(LogMutable, Error, "The amount of surfaces of the Mutable Mesh differs with the amount of RenderSections of the provided LODResource.")
336   Вызывает checkNoEntry()
337   Возвращает false
340 Объявляет — const UE::Mutable::Private::FMeshBufferSet& MutableMeshVertexBuffers = InMutableMesh->GetVertexBuffers();
343 Объявляет — int32 NumBoneInfluences = 0;
344 Объявляет — int32 boneIndexBuffer = -1;
345 Объявляет — int32 boneIndexChannel = -1;
346 Вызывает MutableMeshVertexBuffers.FindChannel(UE::Mutable::Private::EMeshBufferSemantic::BoneIndices, 0, &boneIndexBuffer, &boneIndexChannel)
347 Если (boneIndexBuffer >= 0 || boneIndexChannel >= 0)
349   Вызывает MutableMeshVertexBuffers.GetChannel(boneIndexBuffer, boneIndexChannel, nullptr, nullptr, nullptr, &NumBoneInfluences, nullptr)
353 Цикл — for (int32 SurfaceIndex = 0; SurfaceIndex < SurfaceCount; ++SurfaceIndex)
355   Вызывает MUTABLE_CPUPROFILER_SCOPE(SetupRenderSections)
357   Объявляет — int32 FirstIndex;
358   Объявляет — int32 IndexCount;
359   Объявляет — int32 FirstVertex;
360   Объявляет — int32 VertexCount;
361   Объявляет — int32 FirstBone;
362   Объявляет — int32 BoneCount;
363   Вызывает InMutableMesh->GetSurface(SurfaceIndex, FirstVertex, VertexCount, FirstIndex, IndexCount, FirstBone, BoneCount)
364   Объявляет — FSkelMeshRenderSection& Section = LODResource.RenderSections[SurfaceIndex];
366   Вызывает Section.DuplicatedVerticesBuffer.Init(1, TMap<int, TArray<int32>>())
368   Если (!InMutableMesh->Surfaces.IsValidIndex(SurfaceIndex) || VertexCount == 0 || IndexCount == 0)
370     Записывает в Section.bDisabled значение true
371     Переходит к следующей итерации — continue;
374   Записывает в Section.BaseIndex значение FirstIndex
375   Записывает в Section.NumTriangles значение IndexCount / 3
376   Записывает в Section.BaseVertexIndex значение FirstVertex
377   Записывает в Section.MaxBoneInfluences значение NumBoneInfluences
378   Записывает в Section.NumVertices значение VertexCount
379   Записывает в Section.bCastShadow значение InMutableMesh->Surfaces[SurfaceIndex].bCastShadow
380   Записывает в Section.bRecomputeTangent значение InMutableMesh->Surfaces[SurfaceIndex].bRecomputeTangent
383   Обновляет FirstBone операцией += с InFirstBoneMapIndex
385   Если (InBoneMap.IsValidIndex(FirstBone + BoneCount - 1))
387     Вызывает Section.BoneMap.Reserve(BoneCount)
388     Цикл — for (int32 BoneMapIndex = 0; BoneMapIndex < BoneCount; ++BoneMapIndex, ++FirstBone)
390       Объявляет — const int32 BoneIndex = InRefSkeleton.FindBoneIndex(InBoneMap[FirstBone]);
391       Если (BoneIndex != INDEX_NONE)
393         Вызывает Section.BoneMap.Add(BoneIndex)
395       Иначе
397         Вызывает Section.BoneMap.Add(0)
401   Иначе
403     Вызывает Section.BoneMap.Init(0, BoneCount)
407 Возвращает true
```

<a id="sym-518355"></a>

## UnrealConversionUtils::IsUseFullPrecisionUVs

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 411 · function

```
bool UnrealConversionUtils::IsUseFullPrecisionUVs(const UE::Mutable::Private::FMesh & Mesh)
```

AST · строки 411–422

```
413 Объявляет — int32 TexCoordsBufferIndex = -1;
414 Объявляет — int32 TexCoordsChannelIndex = -1;
415 Вызывает Mesh.VertexBuffers.FindChannel(UE::Mutable::Private::EMeshBufferSemantic::TexCoords, 0, &TexCoordsBufferIndex, &TexCoordsChannelIndex)
416 Если (TexCoordsBufferIndex >= 0 && TexCoordsChannelIndex >= 0)
418   Возвращает Mesh.VertexBuffers.Buffers[TexCoordsBufferIndex].Channels[TexCoordsChannelIndex].Format == UE::Mutable::Private::EMeshBufferFormat::Float32
421 Возвращает true
```

<a id="sym-518356"></a>

## UnrealConversionUtils::IsUseFullPrecisionTangentBasis

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 425 · function

```
bool UnrealConversionUtils::IsUseFullPrecisionTangentBasis(const UE::Mutable::Private::FMesh & Mesh)
```

AST · строки 425–436

```
427 Объявляет — int32 BufferIndex = -1;
428 Объявляет — int32 ChannelIndex = -1;
429 Вызывает Mesh.VertexBuffers.FindChannel(UE::Mutable::Private::EMeshBufferSemantic::Tangent, 0, &BufferIndex, &ChannelIndex)
430 Если (BufferIndex >= 0 && ChannelIndex >= 0)
432   Возвращает Mesh.VertexBuffers.Buffers[BufferIndex].Channels[ChannelIndex].Format == UE::Mutable::Private::EMeshBufferFormat::Float32
435 Возвращает false
```

<a id="sym-518357"></a>

## UnrealConversionUtils::InitVertexBuffersWithDummyData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 439 · function

```
void UnrealConversionUtils::InitVertexBuffersWithDummyData(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * InMutableMesh,const bool bAllowCPUAccess)
```

AST · строки 439–532

```
444 Вызывает MUTABLE_CPUPROFILER_SCOPE(InitVertexBuffersWithDummyData)
446 Объявляет — const UE::Mutable::Private::FMeshBufferSet& MutableMeshVertexBuffers = InMutableMesh->GetVertexBuffers();
447 Вызывает check(MutableMeshVertexBuffers.GetElementCount() > 0)
449 Объявляет — const bool bUseFullPrecisionUVs = IsUseFullPrecisionUVs(*InMutableMesh);
450 Объявляет — const bool bUseFullPrecisionTangentBasis = IsUseFullPrecisionTangentBasis(*InMutableMesh);
452 Объявляет — const uint32 NumVertices = MutableMeshVertexBuffers.GetElementCount();
453 Объявляет — const uint32 NumTexCoords = MutableMeshVertexBuffers.GetBufferChannelCount(MUTABLE_VERTEXBUFFER_TEXCOORDS);
455 Объявляет — const uint32 DummyNumVertices = 1;
459 Вызывает LODResource.StaticVertexBuffers.PositionVertexBuffer.Init(DummyNumVertices, bAllowCPUAccess)
460 Вызывает LODResource.StaticVertexBuffers.PositionVertexBuffer.SetMetaData(LODResource.StaticVertexBuffers.PositionVertexBuffer.GetStride(), NumVertices)
463 Вызывает LODResource.StaticVertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(bUseFullPrecisionUVs)
464 Вызывает LODResource.StaticVertexBuffers.StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(bUseFullPrecisionTangentBasis)
465 Вызывает LODResource.StaticVertexBuffers.StaticMeshVertexBuffer.Init(DummyNumVertices, NumTexCoords, bAllowCPUAccess)
466 Вызывает LODResource.StaticVertexBuffers.StaticMeshVertexBuffer.SetMetaData(NumTexCoords, NumVertices, bUseFullPrecisionUVs, bUseFullPrecisionTangentBasis)
469 Объявляет — UE::Mutable::Private::EMeshBufferFormat BoneIndexFormat = UE::Mutable::Private::EMeshBufferFormat::None;
470 Объявляет — int32 NumBoneInfluences = 0;
471 Объявляет — int32 BoneIndexBuffer = -1;
472 Объявляет — int32 BoneIndexChannel = -1;
473 Вызывает MutableMeshVertexBuffers.FindChannel(UE::Mutable::Private::EMeshBufferSemantic::BoneIndices, 0, &BoneIndexBuffer, &BoneIndexChannel)
474 Если (BoneIndexBuffer >= 0 || BoneIndexChannel >= 0)
476   Вызывает MutableMeshVertexBuffers.GetChannel(BoneIndexBuffer, BoneIndexChannel, nullptr, nullptr, &BoneIndexFormat, &NumBoneInfluences, nullptr)
480 Объявляет — UE::Mutable::Private::EMeshBufferFormat BoneWeightFormat = UE::Mutable::Private::EMeshBufferFormat::None;
481 Объявляет — int32 BoneWeightBuffer = -1;
482 Объявляет — int32 BoneWeightChannel = -1;
483 Вызывает MutableMeshVertexBuffers.FindChannel(UE::Mutable::Private::EMeshBufferSemantic::BoneWeights, 0, &BoneWeightBuffer, &BoneWeightChannel)
484 Если (BoneWeightBuffer >= 0 || BoneWeightChannel >= 0)
486   Вызывает MutableMeshVertexBuffers.GetChannel(BoneWeightBuffer, BoneWeightChannel, nullptr, nullptr, &BoneWeightFormat, nullptr, nullptr)
492 Объявляет — const bool bUse16BitBoneIndex = BoneIndexFormat == UE::Mutable::Private::EMeshBufferFormat::UInt16;
493 Объявляет — const bool bUse16BitBoneWeights = BoneWeightFormat == UE::Mutable::Private::EMeshBufferFormat::NUInt16;
495 Вызывает LODResource.SkinWeightVertexBuffer.SetUse16BitBoneIndex(bUse16BitBoneIndex)
496 Вызывает LODResource.SkinWeightVertexBuffer.SetUse16BitBoneWeight(bUse16BitBoneWeights)
497 Вызывает LODResource.SkinWeightVertexBuffer.SetNeedsCPUAccess(bAllowCPUAccess)
499 Объявляет — FSkinWeightDataVertexBuffer* VertexBuffer = LODResource.SkinWeightVertexBuffer.GetDataVertexBuffer();
501 Вызывает VertexBuffer->SetMetaData(NumVertices, NumBoneInfluences, bUse16BitBoneIndex, bUse16BitBoneWeights)
503 Если (VertexBuffer->GetVariableBonesPerVertex())
505   Объявляет — FSkinWeightLookupVertexBuffer* LookUpVertexBuffer = const_cast<FSkinWeightLookupVertexBuffer*>(LODResource.SkinWeightVertexBuffer.GetLookupVertexBuffer());
506   Вызывает LookUpVertexBuffer->SetMetaData(NumVertices)
511 Цикл — for (int32 Buffer = MUTABLE_VERTEXBUFFER_TEXCOORDS + 1; Buffer < MutableMeshVertexBuffers.GetBufferCount(); ++Buffer)
513   Если (MutableMeshVertexBuffers.GetBufferChannelCount(Buffer) > 0)
515     Объявляет — UE::Mutable::Private::EMeshBufferSemantic Semantic;
516     Объявляет — UE::Mutable::Private::EMeshBufferFormat Format;
517     Объявляет — int32 SemanticIndex;
518     Объявляет — int32 ComponentCount;
519     Объявляет — int32 Offset;
520     Вызывает MutableMeshVertexBuffers.GetChannel(Buffer, 0, &Semantic, &SemanticIndex, &Format, &ComponentCount, &Offset)
523     Если (Semantic == UE::Mutable::Private::EMeshBufferSemantic::Color)
525       Вызывает LODResource.StaticVertexBuffers.ColorVertexBuffer.Init(1, bAllowCPUAccess)
526       Вызывает LODResource.StaticVertexBuffers.ColorVertexBuffer.SetMetaData(LODResource.StaticVertexBuffers.ColorVertexBuffer.GetStride(), NumVertices)
528       Вызывает check(LODResource.StaticVertexBuffers.ColorVertexBuffer.GetStride() == MutableMeshVertexBuffers.GetElementSize(Buffer))
```

<a id="sym-518358"></a>

## UnrealConversionUtils::CopyMutableVertexBuffers

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 535 · function

```
void UnrealConversionUtils::CopyMutableVertexBuffers(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * MutableMesh,const bool bAllowCPUAccess,const bool bIsStreaming)
```

AST · строки 535–620

```
542 Вызывает MUTABLE_CPUPROFILER_SCOPE(CopyMutableVertexBuffers)
544 Объявляет — const UE::Mutable::Private::FMeshBufferSet& MutableMeshVertexBuffers = MutableMesh->GetVertexBuffers();
545 Объявляет — const int32 NumVertices = MutableMeshVertexBuffers.IsDescriptor() ? 0 : MutableMeshVertexBuffers.GetElementCount();
549 Объявляет — const bool bUseFullPrecisionUVs = IsUseFullPrecisionUVs(*MutableMesh);
550 Объявляет — const bool bUseFullPrecisionTangentBasis = IsUseFullPrecisionTangentBasis(*MutableMesh);
552 Объявляет — const int NumTexCoords = MutableMeshVertexBuffers.GetBufferChannelCount(MUTABLE_VERTEXBUFFER_TEXCOORDS);
554 Вызывает FStaticMeshVertexBuffers_InitWithMutableData( LODResource.StaticVertexBuffers, NumVertices, NumTexCoords, bUseFullPrecisionUVs, bUseFullPrecisionTangentBasis, bAllowCPUAccess, MutableMeshVertexBuffers.GetBufferData(MUTABLE_VERTEXBUFFER_POSITION), MutableMeshVertexBuffers.GetBufferData(MUTABLE_VERTEXBUFFER_TANGENT), MutableMeshVertexBuffers.GetBufferData(MUTABLE_VERTEXBUFFER_TEXCOORDS) )
566 Объявляет — UE::Mutable::Private::EMeshBufferFormat BoneIndexFormat = UE::Mutable::Private::EMeshBufferFormat::None;
567 Объявляет — int32 NumBoneInfluences = 0;
568 Объявляет — int32 BoneIndexBuffer = -1;
569 Объявляет — int32 BoneIndexChannel = -1;
570 Вызывает MutableMeshVertexBuffers.FindChannel(UE::Mutable::Private::EMeshBufferSemantic::BoneIndices, 0, &BoneIndexBuffer, &BoneIndexChannel)
571 Если (BoneIndexBuffer >= 0 || BoneIndexChannel >= 0)
573   Вызывает MutableMeshVertexBuffers.GetChannel(BoneIndexBuffer, BoneIndexChannel, nullptr, nullptr, &BoneIndexFormat, &NumBoneInfluences, nullptr)
577 Объявляет — UE::Mutable::Private::EMeshBufferFormat BoneWeightFormat = UE::Mutable::Private::EMeshBufferFormat::None;
578 Объявляет — int32 BoneWeightBuffer = -1;
579 Объявляет — int32 BoneWeightChannel = -1;
580 Вызывает MutableMeshVertexBuffers.FindChannel(UE::Mutable::Private::EMeshBufferSemantic::BoneWeights, 0, &BoneWeightBuffer, &BoneWeightChannel)
581 Если (BoneWeightBuffer >= 0 || BoneWeightChannel >= 0)
583   Вызывает MutableMeshVertexBuffers.GetChannel(BoneWeightBuffer, BoneWeightChannel, nullptr, nullptr, &BoneWeightFormat, nullptr, nullptr)
588 Вызывает FSkinWeightVertexBuffer_InitWithMutableData( LODResource.SkinWeightVertexBuffer, NumVertices, NumBoneInfluences, bAllowCPUAccess, MutableMeshVertexBuffers.GetBufferData(BoneIndexBuffer), GetMeshFormatData(BoneIndexFormat).SizeInBytes, GetMeshFormatData(BoneWeightFormat).SizeInBytes, bIsStreaming )
600 Цикл — for (int32 Buffer = MUTABLE_VERTEXBUFFER_TEXCOORDS + 1; Buffer < MutableMeshVertexBuffers.GetBufferCount(); ++Buffer)
602   Если (MutableMeshVertexBuffers.GetBufferChannelCount(Buffer) > 0)
604     Объявляет — UE::Mutable::Private::EMeshBufferSemantic Semantic;
605     Объявляет — UE::Mutable::Private::EMeshBufferFormat Format;
606     Объявляет — int32 SemanticIndex;
607     Объявляет — int32 ComponentCount;
608     Объявляет — int32 Offset;
609     Вызывает MutableMeshVertexBuffers.GetChannel(Buffer, 0, &Semantic, &SemanticIndex, &Format, &ComponentCount, &Offset)
612     Если (Semantic == UE::Mutable::Private::EMeshBufferSemantic::Color)
614       Объявляет — const void* DataPtr = MutableMeshVertexBuffers.GetBufferData(Buffer);
615       Вызывает FColorVertexBuffers_InitWithMutableData(LODResource.StaticVertexBuffers, NumVertices, DataPtr)
616       Вызывает check(LODResource.StaticVertexBuffers.ColorVertexBuffer.GetStride() == MutableMeshVertexBuffers.GetElementSize(Buffer))
```

<a id="sym-518359"></a>

## UnrealConversionUtils::InitIndexBuffersWithDummyData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 622 · function

```
void UnrealConversionUtils::InitIndexBuffersWithDummyData(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * InMutableMesh)
```

AST · строки 622–633

```
624 Вызывает MUTABLE_CPUPROFILER_SCOPE(InitIndexBuffersWithDummyData)
626 Вызывает check(InMutableMesh->GetIndexBuffers().GetElementCount() > 0)
628 Объявляет — const int32 NumIndices = InMutableMesh->GetIndexBuffers().GetElementCount();
629 Объявляет — const int32 ElementSize = InMutableMesh->GetIndexBuffers().GetElementSize(0);
631 Вызывает LODResource.MultiSizeIndexContainer.CreateIndexBuffer(ElementSize)
632 Вызывает LODResource.MultiSizeIndexContainer.GetIndexBuffer()->SetMetaData(NumIndices)
```

<a id="sym-518360"></a>

## UnrealConversionUtils::CopyMutableIndexBuffers

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 635 · function

```
bool UnrealConversionUtils::CopyMutableIndexBuffers(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh * InMutableMesh,bool & bOutMarkRenderStateDirty,TOptional<TConstArrayView<int32>> RenderToMutableSectionIndexMap)
```

AST с фрагментами · строки 635–767

```
641 Вызывает MUTABLE_CPUPROFILER_SCOPE(CopyMutableIndexBuffers)
643 Объявляет — const int32 MutableIndexCount = InMutableMesh->GetIndexBuffers().GetElementCount();
645 Если (MutableIndexCount == 0)
648   Вызывает UE_LOGF(LogMutable, Error, "CopyMutableIndexBuffers is converting an empty mesh.")
649   Возвращает false
652 Если (InMutableMesh->GetIndexBuffers().IsDescriptor())
654   Вызывает UE_LOGF(LogMutable, Error, "CopyMutableIndexBuffers is converting a mesh descriptor.")
655   Возвращает false
658 Объявляет — const uint8* DataPtr = InMutableMesh->GetIndexBuffers().GetBufferData(0);
659 Объявляет — const int32 ElementSize = InMutableMesh->GetIndexBuffers().GetElementSize(0);
661 Если (!LODResource.MultiSizeIndexContainer.IsIndexBufferValid())
663   Вызывает LODResource.MultiSizeIndexContainer.CreateIndexBuffer(ElementSize)
667 Объявляет — const bool bAddCollapsedTriangle = LODResource.RenderSections.Num() != InMutableMesh->Surfaces.Num();
671 Объявляет — const int32 NumIndices = MutableIndexCount + 3*(int32)bAddCollapsedTriangle;
672 Вызывает LODResource.MultiSizeIndexContainer.GetIndexBuffer()->Empty(NumIndices)
673 Вызывает LODResource.MultiSizeIndexContainer.GetIndexBuffer()->Insert(0, NumIndices)
678 Объявляет — const int32 DestElementSize = LODResource.MultiSizeIndexContainer.GetDataTypeSize();
680 Если (DestElementSize == ElementSize)
682   Вызывает FMemory::Memcpy(LODResource.MultiSizeIndexContainer.GetIndexBuffer()->GetPointerTo(0), DataPtr, MutableIndexCount * ElementSize)
684 Иначе
684   Если (ElementSize == static_cast<int32>(sizeof(uint16)) && DestElementSize == static_cast<int32>(sizeof(uint32)))
687     Объявляет — const uint16* Src = reinterpret_cast<const uint16*>(DataPtr);
688     Объявляет — uint32* Dest = static_cast<uint32*>(LODResource.MultiSizeIndexContainer.GetIndexBuffer()->GetPointerTo(0));
689     Цикл — for (int32 Index = 0; Index < MutableIndexCount; ++Index)
691       Записывает в Dest[Index] значение Src[Index]
694   Иначе
696     Вызывает check(false)
697     Возвращает false
700 Если (bAddCollapsedTriangle)
702   Вызывает FMemory::Memzero(LODResource.MultiSizeIndexContainer.GetIndexBuffer()->GetPointerTo(MutableIndexCount), 3 * DestElementSize)
705 Вызывает check(!RenderToMutableSectionIndexMap || RenderToMutableSectionIndexMap->Num() == LODResource.RenderSections.Num())
706 Цикл — for (int32 SectionIndex = 0; SectionIndex < LODResource.RenderSections.Num(); ++SectionIndex)
708   Объявляет — FSkelMeshRenderSection& Section = LODResource.RenderSections[SectionIndex];
710   Объявляет — int32 MutableSectionIndex = SectionIndex;
711   Если (RenderToMutableSectionIndexMap)
713     Записывает в MutableSectionIndex значение (*RenderToMutableSectionIndexMap)[SectionIndex]
716   Объявляет — const UE::Mutable::Private::FMeshSurface* Surface = nullptr;
717   Если (MutableSectionIndex != INDEX_NONE)
719     Записывает в Surface значение &InMutableMesh->Surfaces[MutableSectionIndex]
722   Если (Surface)
724     Объявляет — const int32 NumVertices = Surface->SubMeshes.Last().VertexEnd - Surface->SubMeshes[0].VertexBegin;
726     Обновляет bOutMarkRenderStateDirty операцией |= с Section.NumVertices != NumVertices
727     Записывает в Section.NumVertices значение NumVertices
729     Объявляет — const int32 IndexBegin = Surface->SubMeshes[0].IndexBegin;
730     Объявляет — const int32 IndexEnd = Surface->SubMeshes.Last().IndexEnd;
732     Вызывает check(IndexBegin <= IndexEnd)
733     Вызывает check(IndexEnd * DestElementSize <= LODResource.MultiSizeIndexContainer.GetIndexBuffer()->GetResourceDataSize())
735     Вызывает check((IndexEnd - IndexBegin) % 3 == 0)
736     Объявляет — const int32 NumTriangles = (IndexEnd - IndexBegin) / 3;
738     Обновляет bOutMarkRenderStateDirty операцией |= с Section.NumTriangles != NumTriangles
739     Записывает в Section.NumTriangles значение NumTriangles
741     Обновляет bOutMarkRenderStateDirty операцией |= с Section.BaseIndex != IndexBegin
742     Записывает в Section.BaseIndex значение IndexBegin
744     Объявляет — const int32 VertexBegin = Surface->SubMeshes[0].VertexBegin;
746     Обновляет bOutMarkRenderStateDirty операцией |= с Section.BaseVertexIndex != VertexBegin
747     Записывает в Section.BaseVertexIndex значение VertexBegin
749   Иначе
754     Обновляет bOutMarkRenderStateDirty операцией |= с Section.NumTriangles != 1 || Section.NumVertices != 0 || Section.BaseIndex != MutableIndexCount || Section.BaseVertexIndex != 0
759     Записывает в Section.NumTriangles значение 1
760     Записывает в Section.NumVertices значение 0
761     Записывает в Section.BaseIndex значение MutableIndexCount
762     Записывает в Section.BaseVertexIndex значение 0
766 Возвращает true
```

<a id="sym-518361"></a>

## UnrealConversionUtils::CopyMutableSkinWeightProfilesBuffers

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 770 · function

```
void UnrealConversionUtils::CopyMutableSkinWeightProfilesBuffers(FSkeletalMeshLODRenderData & LODResource,USkeletalMesh & SkeletalMesh,int32 LODIndex,const UE::Mutable::Private::FMesh * InMutableMesh)
```

AST · строки 770–919

```
776 Вызывает MUTABLE_CPUPROFILER_SCOPE(CopyMutableSkinWeightProfilesBuffers)
778 Объявляет — const uint8 NumInfluences = LODResource.GetVertexBufferMaxBoneInfluences();
779 Объявляет — const bool b16BitBoneIndices = LODResource.SkinWeightVertexBuffer.Use16BitBoneIndex();
780 Объявляет — const bool b16BitBoneWeights = LODResource.SkinWeightVertexBuffer.Use16BitBoneWeight();
782 Объявляет — const int32 BoneIndexByteSize = LODResource.SkinWeightVertexBuffer.GetBoneIndexByteSize();
783 Объявляет — const int32 BoneWeightByteSize = LODResource.SkinWeightVertexBuffer.GetBoneWeightByteSize();
785 Объявляет — const uint8 BoneIndicesStride = NumInfluences * BoneIndexByteSize;
786 Объявляет — const uint8 BoneWeightsStride = NumInfluences * BoneWeightByteSize;
788 Перебор — for (const UE::Mutable::Private::FSkinWeightProfile& Profile : InMutableMesh->SkinWeightProfiles)
790   Если (Profile.VertexIndexToInfluenceOffset.IsEmpty())
792     Переходит к следующей итерации — continue;
795   Если (Profile.NumBoneInfluences == 0)
797     Вызывает check(false)
798     Переходит к следующей итерации — continue;
802   Объявляет — FRuntimeSkinWeightProfileData& Override = LODResource.SkinWeightProfilesData.AddOverrideData(Profile.Name);
803   Записывает в Override.NumWeightsPerVertex значение NumInfluences
804   Записывает в Override.b16BitBoneIndices значение b16BitBoneIndices
807   Объявляет — const uint8 SourceBoneIndexByteSize = Profile.bUse16BitBoneIndex ? 2 : 1;
808   Объявляет — const uint8 SourceBoneIndicesStride = SourceBoneIndexByteSize * Profile.NumBoneInfluences;
811   Объявляет — const uint8 SourceBoneWeightByteSize = Profile.bUse16BitBoneWeight ? 2 : 1;
812   Объявляет — const uint8 SourceBoneWeightsStride = SourceBoneWeightByteSize * Profile.NumBoneInfluences;
814   Вызывает check(b16BitBoneIndices == Profile.bUse16BitBoneIndex)
815   Вызывает check(b16BitBoneWeights == Profile.bUse16BitBoneWeight)
816   Вызывает check(NumInfluences >= Profile.NumBoneInfluences)
818   Объявляет — const int32 NumBoneWeights = Profile.BoneIDs.Num() / SourceBoneIndicesStride;
821   Если (BoneIndexByteSize == SourceBoneIndexByteSize)
823     Если (NumInfluences == Profile.NumBoneInfluences)
825       Записывает в Override.BoneIDs значение Profile.BoneIDs
827     Иначе
829       Вызывает Override.BoneIDs.SetNumZeroed(NumBoneWeights * BoneIndicesStride)
831       Объявляет — uint8* BoneIDsData = Override.BoneIDs.GetData();
832       Объявляет — const uint8* SourceBoneIDsData = Profile.BoneIDs.GetData();
834       Цикл — for (int32 WeightIndex = 0; WeightIndex < NumBoneWeights; ++WeightIndex)
836         Вызывает FMemory::Memcpy(BoneIDsData, SourceBoneIDsData, SourceBoneIndicesStride)
838         Обновляет BoneIDsData операцией += с BoneIndicesStride
839         Обновляет SourceBoneIDsData операцией += с SourceBoneIndicesStride
843   Иначе
845     Вызывает Override.BoneIDs.SetNumZeroed(NumBoneWeights * BoneIndicesStride)
847     Объявляет — uint16* TypedDestBoneIDsData = reinterpret_cast<uint16*>(Override.BoneIDs.GetData());
848     Объявляет — const uint8* SourceBoneIDsData = Profile.BoneIDs.GetData();
850     Цикл — for (int32 WeightIndex = 0; WeightIndex < NumBoneWeights; ++WeightIndex)
852       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < Profile.NumBoneInfluences; ++InfluenceIndex)
854         Записывает в *(TypedDestBoneIDsData + InfluenceIndex) значение *(SourceBoneIDsData + InfluenceIndex)
857       Обновляет TypedDestBoneIDsData операцией += с NumInfluences
858       Обновляет SourceBoneIDsData операцией += с SourceBoneIndicesStride
863   Если (BoneWeightByteSize == SourceBoneWeightByteSize)
865     Если (NumInfluences == Profile.NumBoneInfluences)
867       Записывает в Override.BoneWeights значение Profile.BoneWeights
869     Иначе
871       Вызывает Override.BoneWeights.SetNumZeroed(NumBoneWeights * BoneWeightsStride)
873       Объявляет — uint8* DestBoneWeights = Override.BoneWeights.GetData();
874       Объявляет — const uint8* SourceBoneWeights = Profile.BoneWeights.GetData();
876       Цикл — for (int32 WeightIndex = 0; WeightIndex < NumBoneWeights; ++WeightIndex)
878         Вызывает FMemory::Memzero(DestBoneWeights, BoneWeightsStride)
879         Вызывает FMemory::Memcpy(DestBoneWeights, SourceBoneWeights, SourceBoneWeightsStride)
881         Обновляет DestBoneWeights операцией += с BoneWeightsStride
882         Обновляет SourceBoneWeights операцией += с SourceBoneWeightsStride
886   Иначе
888     Вызывает Override.BoneWeights.SetNumZeroed(NumBoneWeights * BoneWeightsStride)
890     Объявляет — uint16* TypedDestBoneWeights = reinterpret_cast<uint16*>(Override.BoneWeights.GetData());
891     Объявляет — const uint8* SourceBoneWeights = Profile.BoneWeights.GetData();
893     Цикл — for (int32 SourceWeightIndex = 0; SourceWeightIndex < NumBoneWeights; ++SourceWeightIndex)
895       Вызывает FMemory::Memzero(TypedDestBoneWeights, BoneWeightsStride)
897       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < Profile.NumBoneInfluences; ++InfluenceIndex)
899         Записывает в *(TypedDestBoneWeights + InfluenceIndex) значение static_cast<uint16>(*(SourceBoneWeights + InfluenceIndex)) * 257
902       Обновляет TypedDestBoneWeights операцией += с NumInfluences
903       Обновляет SourceBoneWeights операцией += с SourceBoneWeightsStride
908   Объявляет — const int32 NumVertices = Profile.VertexIndexToInfluenceOffset.Num();
909   Вызывает Override.VertexIndexToInfluenceOffset.Reserve(NumVertices)
911   Перебор — for (const UE::Mutable::Private::FSkinWeightProfile::FVertexInfo& VertexInfo : Profile.VertexIndexToInfluenceOffset)
913     Вызывает Override.VertexIndexToInfluenceOffset.Add(VertexInfo.VertexIndex, VertexInfo.InfluenceOffset)
917 Вызывает LODResource.SkinWeightProfilesData.Init(&LODResource.SkinWeightVertexBuffer)
918 Вызывает SkeletalMesh.SetSkinWeightProfilesData(LODIndex, LODResource.SkinWeightProfilesData)
```

<a id="sym-518362"></a>

## UnrealConversionUtils::CopySkeletalMeshLODRenderData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 922 · function

```
void UnrealConversionUtils::CopySkeletalMeshLODRenderData(FSkeletalMeshLODRenderData & LODResource,FSkeletalMeshLODRenderData & SourceLODResource,USkeletalMesh & SkeletalMesh,int32 LODIndex,const bool bAllowCPUAccess)
```

AST · строки 922–1052

```
930 Вызывает MUTABLE_CPUPROFILER_SCOPE(CopySkeletalMeshLODRenderData)
934 Объявляет — const int32 SurfaceCount = SourceLODResource.RenderSections.Num();
935 Цикл — for (int32 SurfaceIndex = 0; SurfaceIndex < SurfaceCount; ++SurfaceIndex)
937   Объявляет — const FSkelMeshRenderSection& SrcSection = SourceLODResource.RenderSections[SurfaceIndex];
938   Объявляет — FSkelMeshRenderSection* DestSection = new(LODResource.RenderSections) FSkelMeshRenderSection();
940   Вызывает DestSection->DuplicatedVerticesBuffer.Init(1, TMap<int, TArray<int32>>())
941   Записывает в DestSection->bDisabled значение SrcSection.bDisabled
943   Если (!DestSection->bDisabled)
945     Записывает в DestSection->BaseIndex значение SrcSection.BaseIndex
946     Записывает в DestSection->NumTriangles значение SrcSection.NumTriangles
947     Записывает в DestSection->BaseVertexIndex значение SrcSection.BaseVertexIndex
948     Записывает в DestSection->MaxBoneInfluences значение SrcSection.MaxBoneInfluences
949     Записывает в DestSection->NumVertices значение SrcSection.NumVertices
950     Записывает в DestSection->BoneMap значение SrcSection.BoneMap
951     Записывает в DestSection->bCastShadow значение SrcSection.bCastShadow
952     Записывает в DestSection->bRecomputeTangent значение SrcSection.bRecomputeTangent
957 Объявляет — const FStaticMeshVertexBuffers& SrcStaticVertexBuffer = SourceLODResource.StaticVertexBuffers;
958 Объявляет — FStaticMeshVertexBuffers& DestStaticVertexBuffer = LODResource.StaticVertexBuffers;
960 Объявляет — const int32 NumVertices = SrcStaticVertexBuffer.PositionVertexBuffer.GetNumVertices();
961 Объявляет — const int32 NumTexCoords = SrcStaticVertexBuffer.StaticMeshVertexBuffer.GetNumTexCoords();
966 Вызывает DestStaticVertexBuffer.PositionVertexBuffer.Init(NumVertices, bAllowCPUAccess)
967 Вызывает FMemory::Memcpy(DestStaticVertexBuffer.PositionVertexBuffer.GetVertexData(), SrcStaticVertexBuffer.PositionVertexBuffer.GetVertexData(), NumVertices * DestStaticVertexBuffer.PositionVertexBuffer.GetStride())
970 Объявляет — const bool bUseFullPrecisionUVs = SrcStaticVertexBuffer.StaticMeshVertexBuffer.GetUseFullPrecisionUVs();
971 Вызывает DestStaticVertexBuffer.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(bUseFullPrecisionUVs)
973 Объявляет — const bool bUseHighPrecisionTangentBasis = SrcStaticVertexBuffer.StaticMeshVertexBuffer.GetUseHighPrecisionTangentBasis();
974 Вызывает DestStaticVertexBuffer.StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(bUseHighPrecisionTangentBasis)
976 Вызывает DestStaticVertexBuffer.StaticMeshVertexBuffer.Init(NumVertices, NumTexCoords, bAllowCPUAccess)
977 Вызывает FMemory::Memcpy(DestStaticVertexBuffer.StaticMeshVertexBuffer.GetTangentData(), SrcStaticVertexBuffer.StaticMeshVertexBuffer.GetTangentData(), DestStaticVertexBuffer.StaticMeshVertexBuffer.GetTangentSize())
978 Вызывает FMemory::Memcpy(DestStaticVertexBuffer.StaticMeshVertexBuffer.GetTexCoordData(), SrcStaticVertexBuffer.StaticMeshVertexBuffer.GetTexCoordData(), DestStaticVertexBuffer.StaticMeshVertexBuffer.GetTexCoordSize())
981 Если (LODResource.StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > 0)
983   Вызывает DestStaticVertexBuffer.ColorVertexBuffer.Init(NumVertices)
984   Вызывает FMemory::Memcpy(DestStaticVertexBuffer.ColorVertexBuffer.GetVertexData(), SrcStaticVertexBuffer.ColorVertexBuffer.GetVertexData(), NumVertices * DestStaticVertexBuffer.ColorVertexBuffer.GetStride())
990 Объявляет — const FSkinWeightVertexBuffer& SrcSkinWeightBuffer = SourceLODResource.SkinWeightVertexBuffer;
991 Объявляет — FSkinWeightVertexBuffer& DestSkinWeightBuffer = LODResource.SkinWeightVertexBuffer;
993 Объявляет — int32 NumBoneInfluences = SrcSkinWeightBuffer.GetDataVertexBuffer()->GetMaxBoneInfluences();
994 Объявляет — int32 NumBones = SrcSkinWeightBuffer.GetDataVertexBuffer()->GetNumBoneWeights();
996 Вызывает DestSkinWeightBuffer.SetUse16BitBoneIndex(SrcSkinWeightBuffer.Use16BitBoneIndex())
997 Вызывает DestSkinWeightBuffer.SetNeedsCPUAccess(bAllowCPUAccess)
999 Объявляет — FSkinWeightDataVertexBuffer* SkinWeightDataVertexBuffer = DestSkinWeightBuffer.GetDataVertexBuffer();
1000 Вызывает SkinWeightDataVertexBuffer->SetMaxBoneInfluences(NumBoneInfluences)
1001 Вызывает SkinWeightDataVertexBuffer->Init(NumBones, NumVertices)
1003 Если (NumVertices)
1006   Объявляет — const void* SrcData = SrcSkinWeightBuffer.GetDataVertexBuffer()->GetWeightData();
1007   Объявляет — void* Data = SkinWeightDataVertexBuffer->GetWeightData();
1008   Вызывает check(SrcData)
1009   Вызывает check(Data)
1011   Вызывает FMemory::Memcpy(Data, SrcData, DestSkinWeightBuffer.GetVertexDataSize())
1017 Объявляет — const int32 NumSkinWeightProfiles = SkeletalMesh.GetSkinWeightProfiles().Num();
1018 Цикл — for (int32 ProfileIndex = 0; ProfileIndex < NumSkinWeightProfiles; ++ProfileIndex)
1020   Объявляет — const FName& ProfileName = SkeletalMesh.GetSkinWeightProfiles()[ProfileIndex].Name;
1022   Объявляет — const FRuntimeSkinWeightProfileData* SourceProfile = SourceLODResource.SkinWeightProfilesData.GetOverrideData(ProfileName);
1023   Объявляет — FRuntimeSkinWeightProfileData& DestProfile = LODResource.SkinWeightProfilesData.AddOverrideData(ProfileName);
1025   Записывает в DestProfile значение *SourceProfile
1028 Вызывает LODResource.SkinWeightProfilesData.Init(&LODResource.SkinWeightVertexBuffer)
1029 Вызывает SkeletalMesh.SetSkinWeightProfilesData(LODIndex, LODResource.SkinWeightProfilesData)
1034 Если (SourceLODResource.MultiSizeIndexContainer.IsIndexBufferValid())
1036   Объявляет — int32 IndexCount = SourceLODResource.MultiSizeIndexContainer.GetIndexBuffer()->Num();
1037   Объявляет — int32 ElementSize = SourceLODResource.MultiSizeIndexContainer.GetDataTypeSize();
1039   Объявляет — const void* Data = SourceLODResource.MultiSizeIndexContainer.GetIndexBuffer()->GetPointerTo(0);
1041   Вызывает LODResource.MultiSizeIndexContainer.CreateIndexBuffer(ElementSize)
1042   Вызывает LODResource.MultiSizeIndexContainer.GetIndexBuffer()->Insert(0, IndexCount)
1043   Вызывает FMemory::Memcpy(LODResource.MultiSizeIndexContainer.GetIndexBuffer()->GetPointerTo(0), Data, IndexCount * ElementSize)
1047 Вызывает LODResource.ActiveBoneIndices.Append(SourceLODResource.ActiveBoneIndices)
1048 Вызывает LODResource.RequiredBones.Append(SourceLODResource.RequiredBones)
1049 Записывает в LODResource.bIsLODOptional значение SourceLODResource.bIsLODOptional
1050 Записывает в LODResource.bStreamedDataInlined значение SourceLODResource.bStreamedDataInlined
1051 Записывает в LODResource.BuffersSize значение SourceLODResource.BuffersSize
```

<a id="sym-518363"></a>

## UnrealConversionUtils::UpdateSkeletalMeshLODRenderDataBuffersSize

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 1055 · function

```
void UnrealConversionUtils::UpdateSkeletalMeshLODRenderDataBuffersSize(FSkeletalMeshLODRenderData & LODResource)
```

AST · строки 1055–1075

```
1057 Записывает в LODResource.BuffersSize значение 0
1060 Обновляет LODResource.BuffersSize операцией += с LODResource.StaticVertexBuffers.PositionVertexBuffer.GetAllocatedSize()
1061 Обновляет LODResource.BuffersSize операцией += с LODResource.StaticVertexBuffers.StaticMeshVertexBuffer.GetResourceSize()
1062 Обновляет LODResource.BuffersSize операцией += с LODResource.StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize()
1063 Обновляет LODResource.BuffersSize операцией += с LODResource.SkinWeightVertexBuffer.GetVertexDataSize()
1066 Обновляет LODResource.BuffersSize операцией += с LODResource.ClothVertexBuffer.GetVertexDataSize()
1067 Обновляет LODResource.BuffersSize операцией += с LODResource.SkinWeightProfilesData.GetResourcesSize()
1068 Обновляет LODResource.BuffersSize операцией += с LODResource.MorphTargetVertexInfoBuffers.GetMorphDataSizeInBytes()
1071 Если (LODResource.MultiSizeIndexContainer.IsIndexBufferValid())
1073   Обновляет LODResource.BuffersSize операцией += с LODResource.MultiSizeIndexContainer.GetIndexBuffer()->GetResourceDataSize()
```

<a id="sym-518364"></a>

## UnrealConversionUtils::MorphTargetVertexInfoBuffers

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 1077 · function

```
void UnrealConversionUtils::MorphTargetVertexInfoBuffers(FSkeletalMeshLODRenderData & LODResource,const USkeletalMesh & Owner,const UE::Mutable::Private::FMesh & MutableMesh,int32 LODIndex,bool bGenerateCPUMorphTargetsIfNeeded,TOptional<TConstArrayView<int32>> RenderToMutableSectionIndexMap)
```

AST · строки 1077–1212

```
1086 Если (Owner.GetMorphTargets().IsEmpty())
1088   Завершает вызов без значения
1091 Если (!MutableMesh.HasMorphs())
1093   Завершает вызов без значения
1096 Объявляет — TOptional<TArray<int32, TInlineAllocator<16>>> ReverseSectionIndexMap;
1097 Если (RenderToMutableSectionIndexMap)
1099   Вызывает ReverseSectionIndexMap.Emplace()
1100   Вызывает ReverseSectionIndexMap->Init(INDEX_NONE, MutableMesh.Surfaces.Num())
1102   Цикл — for (int32 I = 0; I < RenderToMutableSectionIndexMap->Num(); ++I)
1104     Объявляет — int32 SectionIndex = (*RenderToMutableSectionIndexMap)[I];
1105     Если (SectionIndex != INDEX_NONE)
1107       Записывает в (*ReverseSectionIndexMap)[SectionIndex] значение I
1113 Объявляет — const TMap<FName, int32>& IndexMap = Owner.GetMorphTargetIndexMap();
1117 Объявляет — const bool bGenerateCPUMorphTargets = bGenerateCPUMorphTargetsIfNeeded && !FMorphTargetVertexInfoBuffers::IsPlatformShaderSupported(GMaxRHIShaderPlatform);
1120 Ветка препроцессора — #if WITH_EDITOR
1121   Объявляет — TArray<FMorphTargetLODModel> MorphTargetLODs;
1122   Вызывает ReconstructMorphTargetsFromMeshCompressedData(MutableMesh, MorphTargetLODs, UE::Mutable::Private::EMorphUsageFlags::RealTime)
1123   Ветка препроцессора — #else
1124     Объявляет — TArray<FMorphTargetCompressedLODModel> CompressedMorphs;
1125     Вызывает ReconstructMorphTargetsFromMeshCompressedData(MutableMesh, CompressedMorphs, UE::Mutable::Private::EMorphUsageFlags::RealTime)
1128 Ветка препроцессора — #if WITH_EDITOR
1129   Объявляет — TArray<FMorphTargetLODModel*> MorphsToInit;
1130   Вызывает MorphsToInit.Init(nullptr, Owner.GetMorphTargets().Num())
1132   Цикл — for (int32 MorphIndex = MutableMesh.Morph.Names.Num() - 1; MorphIndex >= 0; --MorphIndex)
1134     Объявляет — const int32* FoundIndex = IndexMap.Find(MutableMesh.Morph.Names[MorphIndex]);
1136     Если (FoundIndex && MorphTargetLODs[MorphIndex].NumVertices)
1138       Записывает в MorphsToInit[*FoundIndex] значение &MorphTargetLODs[MorphIndex]
1142   Объявляет — const float ErrorTolerance = Owner.GetLODInfo(LODIndex)->MorphTargetPositionErrorTolerance;
1143   Объявляет — const int32 NumVertices = LODResource.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumVertices();
1145   Объявляет — const TBitArray UsesBuiltinMorphTargetCompression(true, MorphTargetLODs.Num());
1146   Вызывает LODResource.MorphTargetVertexInfoBuffers.InitMorphResourcesStreaming(GMaxRHIShaderPlatform, LODResource.RenderSections, MorphsToInit, NumVertices, ErrorTolerance)
1147   Ветка препроцессора — #else
1148     Объявляет — TArray<FVector4f> MorphTargetMinimumValues;
1149     Объявляет — TArray<FVector4f> MorphTargetMaximumValues;
1151     Вызывает MorphTargetMinimumValues.SetNum(Owner.GetMorphTargets().Num())
1152     Вызывает MorphTargetMaximumValues.SetNum(Owner.GetMorphTargets().Num())
1154     Объявляет — TArray<FMorphTargetCompressedLODModel*> CompressedMorphsToInit;
1155     Вызывает CompressedMorphsToInit.Init(nullptr, Owner.GetMorphTargets().Num())
1157     Цикл — for (int32 MorphIndex = MutableMesh.Morph.Names.Num() - 1; MorphIndex >= 0; --MorphIndex)
1159       Объявляет — const int32* FoundIndex = IndexMap.Find(MutableMesh.Morph.Names[MorphIndex]);
1162       Если (FoundIndex && CompressedMorphs[MorphIndex].PackedDeltaHeaders.Num())
1164         Записывает в CompressedMorphsToInit[*FoundIndex] значение &CompressedMorphs[MorphIndex]
1165         Записывает в MorphTargetMinimumValues[*FoundIndex] значение MutableMesh.Morph.MinimumValuePerMorph[MorphIndex]
1166         Записывает в MorphTargetMaximumValues[*FoundIndex] значение MutableMesh.Morph.MaximumValuePerMorph[MorphIndex]
1168         Вызывает check(Owner.GetMorphTargets().IsValidIndex(*FoundIndex))
1169         Объявляет — UMorphTarget* MorphLOD = Owner.GetMorphTargets()[*FoundIndex];
1171         Вызывает check(MorphLOD->GetMorphLODModels().IsValidIndex(LODIndex))
1173         Записывает в MorphLOD->GetMorphLODModels()[LODIndex].SectionIndices значение MutableMesh.Morph.SurfacesInUsePerMorph[MorphIndex]
1174         Если (ReverseSectionIndexMap)
1176           Перебор — for (int32& SectionIndex : MorphLOD->GetMorphLODModels()[LODIndex].SectionIndices)
1178             Записывает в SectionIndex значение (*ReverseSectionIndexMap)[SectionIndex]
1184     Вызывает LODResource.MorphTargetVertexInfoBuffers.InitMorphResourcesStreaming(GMaxRHIShaderPlatform, CompressedMorphsToInit, MorphTargetMinimumValues, MorphTargetMaximumValues)
1186 Если (bGenerateCPUMorphTargets)
1188   Ветка препроцессора — #if !WITH_EDITOR
1189     Цикл — for (int32 Index = 0, NumMorphs = Owner.GetMorphTargets().Num(); Index < NumMorphs; ++Index)
1191       Если (CompressedMorphsToInit[Index])
1193         Объявляет — UMorphTarget* MorphLOD = Owner.GetMorphTargets()[Index];
1194         Вызывает check(MorphLOD->GetCompressedLODModels().IsValidIndex(LODIndex))
1195         Записывает в MorphLOD->GetCompressedLODModels()[LODIndex] значение MoveTemp(*CompressedMorphsToInit[Index])
1198     Ветка препроцессора — #else
1199       Цикл — for (int32 Index = 0, NumMorphs = Owner.GetMorphTargets().Num(); Index < NumMorphs; ++Index)
1201         Если (MorphsToInit[Index])
1203           Объявляет — UMorphTarget* MorphLOD = Owner.GetMorphTargets()[Index];
1205           Вызывает check(MorphLOD->GetMorphLODModels().IsValidIndex(LODIndex))
1206           Записывает в MorphLOD->GetMorphLODModels()[LODIndex].NumVertices значение MorphsToInit[Index]->Vertices.Num()
1207           Записывает в MorphLOD->GetMorphLODModels()[LODIndex].Vertices значение MoveTemp(MorphsToInit[Index]->Vertices)
```

<a id="sym-518365"></a>

## UnrealConversionUtils::SetMorphData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 1214 · function

```
void UnrealConversionUtils::SetMorphData(TNotNull<UE::Mutable::Private::FMesh * > Result,TNotNull<const USkeletalMesh * > SkeletalMesh,int32 LODIndex,int32 SectionIndex,uint32 SourceSectionBaseVertexIndex,uint32 SourceSectionNumVertices,uint32 SourceMeshNumVertices,FMorphTargetVertexInfoBuffers * OptionalMorphTargetVertexBuffer)
```

AST с фрагментами · строки 1214–1599

```
1221 Объявляет — using namespace UE::MorphTargetVertexCodec;
1222 Объявляет — const FSkeletalMeshLODInfo* SkeletalMeshLODInfo = SkeletalMesh->GetLODInfo(LODIndex);
1224 Объявляет — const TArray<TObjectPtr<UMorphTarget>>& MorphTargets = SkeletalMesh->GetMorphTargets();
1225 Перебор — for (UMorphTarget* MorphTarget : MorphTargets)
1227   Если (!MorphTarget)
1229     Переходит к следующей итерации — continue;
1232   Объявляет — TArray<FMorphTargetLODModel>& MorphLODModels = MorphTarget->GetMorphLODModels();
1234   Если (MorphLODModels.IsValidIndex(LODIndex) && MorphLODModels[LODIndex].SectionIndices.Contains(SectionIndex))
1236     Вызывает Result->Morph.Names.Add(MorphTarget->GetFName())
1237     Вызывает Result->Morph.UsageFlagsPerMorph.Add(UE::Mutable::Private::EMorphUsageFlags::None)
1240     Вызывает Result->Morph.SurfacesInUsePerMorph.Emplace_GetRef().Init(0, 1)
1244 Объявляет — TArray<uint32> RuntimeCompressedMorphData;
1245 Если (!OptionalMorphTargetVertexBuffer)
1247   Вызывает MUTABLE_CPUPROFILER_SCOPE(CompressMorphs)
1250   Объявляет — TArray<const FMorphTargetLODModel*> MorphTargetLODs;
1251   Вызывает MorphTargetLODs.Reserve(MorphTargets.Num())
1253   Перебор — for (UMorphTarget* MorphTarget : MorphTargets)
1255     Если (!MorphTarget)
1257       Переходит к следующей итерации — continue;
1260     Объявляет — TArray<FMorphTargetLODModel>& MorphLODModels = MorphTarget->GetMorphLODModels();
1261     Если (MorphLODModels.IsValidIndex(LODIndex) && MorphLODModels[LODIndex].SectionIndices.Contains(SectionIndex))
1263       Вызывает MorphTargetLODs.Add(&MorphLODModels[LODIndex])
1267   Вызывает check(MorphTargetLODs.Num() == Result->Morph.Names.Num())
1269   Вызывает Result->Morph.BatchStartOffsetPerMorph.Empty(MorphTargetLODs.Num())
1270   Вызывает Result->Morph.BatchesPerMorph.Empty(MorphTargetLODs.Num())
1271   Вызывает Result->Morph.MaximumValuePerMorph.Empty(MorphTargetLODs.Num())
1272   Вызывает Result->Morph.MinimumValuePerMorph.Empty(MorphTargetLODs.Num())
1278   Объявляет — const float PositionPrecision = ComputePositionPrecision(SkeletalMeshLODInfo->MorphTargetPositionErrorTolerance);
1279   Объявляет — const float TangentZPrecision = ComputeTangentPrecision();
1281   Объявляет — TArray<FDeltaBatchHeader> BatchHeaders;
1282   Объявляет — TArray<uint32> BitstreamData;
1284   Перебор — for (const FMorphTargetLODModel* MorphModel : MorphTargetLODs)
1286     Если (!MorphModel)
1288       Переходит к следующей итерации — continue;
1291     Объявляет — uint32 BatchStartOffset = BatchHeaders.Num();
1293     Объявляет — FVector4f MinimumValues;
1294     Объявляет — FVector4f MaximumValues;
1296     Вызывает ComputeMorphTargetsMinAndMaxValues( TConstArrayView<const FMorphTargetLODModel*>(&MorphModel, 1), TArrayView<FVector4f>(&MinimumValues, 1), TArrayView<FVector4f>(&MaximumValues, 1))
1303     Вызывает Encode(MorphModel->Vertices, nullptr, PositionPrecision, TangentZPrecision, BatchHeaders, BitstreamData)
1305     Объявляет — const uint32 MorphNumBatches = BatchHeaders.Num() - BatchStartOffset;
1306     Вызывает Result->Morph.BatchStartOffsetPerMorph.Add(BatchStartOffset)
1307     Вызывает Result->Morph.BatchesPerMorph.Add(MorphNumBatches)
1308     Вызывает Result->Morph.MaximumValuePerMorph.Add(MaximumValues)
1309     Вызывает Result->Morph.MinimumValuePerMorph.Add(MinimumValues)
1312   Записывает в Result->Morph.PositionPrecision значение PositionPrecision
1313   Записывает в Result->Morph.TangentZPrecision значение TangentZPrecision
1314   Записывает в Result->Morph.NumTotalBatches значение BatchHeaders.Num()
1317   Перебор — for (FDeltaBatchHeader& BatchHeader : BatchHeaders)
1319     Обновляет BatchHeader.DataOffset операцией += с BatchHeaders.Num() * NumBatchHeaderDwords*sizeof(uint32)
1321     Объявляет — TStaticArray<uint32, NumBatchHeaderDwords> HeaderData;
1322     Вызывает WriteHeader(BatchHeader, HeaderData)
1323     Вызывает RuntimeCompressedMorphData.Append(HeaderData)
1326   Вызывает RuntimeCompressedMorphData.Append(BitstreamData)
1329 Объявляет — const TConstArrayView<uint32> SourceMorphDataView = !OptionalMorphTargetVertexBuffer ? TConstArrayView<uint32>(RuntimeCompressedMorphData) : TConstArrayView<uint32>(OptionalMorphTargetVertexBuffer->GetData(), OptionalMorphTargetVertexBuffer->GetMorphDataSizeInBytes()/sizeof(uint32));
1333 Если (SourceMorphDataView.GetData())
1335   Вызывает MUTABLE_CPUPROFILER_SCOPE(ExtractSectionMorphs)
1336   Объявляет — UE::Mutable::Private::FMeshMorph& Morph = Result->Morph;
1338   Если (OptionalMorphTargetVertexBuffer)
1340     Вызывает check(OptionalMorphTargetVertexBuffer->IsMorphCPUDataValid())
1342     Объявляет — const int32 NumMorphs = OptionalMorphTargetVertexBuffer->GetNumMorphs();
1343     Вызывает Morph.MaximumValuePerMorph.SetNumUninitialized(NumMorphs)
1344     Вызывает Morph.MinimumValuePerMorph.SetNumUninitialized(NumMorphs)
1345     Вызывает Morph.BatchStartOffsetPerMorph.SetNumUninitialized(NumMorphs)
1346     Вызывает Morph.BatchesPerMorph.SetNumUninitialized(NumMorphs)
1348     Цикл — for (int32 MorphIndex = 0; MorphIndex < NumMorphs; ++MorphIndex)
1350       Записывает в Morph.MaximumValuePerMorph[MorphIndex] значение OptionalMorphTargetVertexBuffer->GetMaximumMorphScale(MorphIndex)
1351       Записывает в Morph.MinimumValuePerMorph[MorphIndex] значение OptionalMorphTargetVertexBuffer->GetMinimumMorphScale(MorphIndex)
1352       Записывает в Morph.BatchStartOffsetPerMorph[MorphIndex] значение OptionalMorphTargetVertexBuffer->GetBatchStartOffset(MorphIndex)
1353       Записывает в Morph.BatchesPerMorph[MorphIndex] значение OptionalMorphTargetVertexBuffer->GetNumBatches(MorphIndex)
1354       Записывает в Morph.NumTotalBatches значение OptionalMorphTargetVertexBuffer->GetNumBatches()
1355       Записывает в Morph.PositionPrecision значение OptionalMorphTargetVertexBuffer->GetPositionPrecision()
1356       Записывает в Morph.TangentZPrecision значение OptionalMorphTargetVertexBuffer->GetTangentZPrecision()
1361   Объявляет — const int32 SectionVertexRangeBegin = SourceSectionBaseVertexIndex;
1362   Объявляет — const int32 SectionVertexRangeEnd = SourceSectionBaseVertexIndex + SourceSectionNumVertices;
1364   Объявляет — uint32 TotalNumBatches = 0;
1365   Объявляет — uint32 CumulativeDataOffsetInDwords = 0;
1367   Объявляет — int32 NumMorphs = Morph.BatchStartOffsetPerMorph.Num();
1368   Цикл — for (int32 MorphIndex = 0; MorphIndex < NumMorphs; ++MorphIndex)
1370     Объявляет — const int32 SourceMorphNumBatches = Morph.BatchesPerMorph[MorphIndex];
1371     Объявляет — const int32 SourceBatchOffset = Morph.BatchStartOffsetPerMorph[MorphIndex];
1373     Если (SourceMorphNumBatches == 0)
1375       Переходит к следующей итерации — continue;
1378     Объявляет — int32 BatchIndex = 0;
1379     Цикл — for ( ; BatchIndex < SourceMorphNumBatches; ++BatchIndex)
1381       Объявляет — FDeltaBatchHeader BatchHeader;
1382       Объявляет — TConstArrayView<uint32> BatchHeaderDataView( SourceMorphDataView.GetData() + (SourceBatchOffset + BatchIndex) * NumBatchHeaderDwords, NumBatchHeaderDwords);
1386       Вызывает ReadHeader(BatchHeader, BatchHeaderDataView)
1388       Если (BatchHeader.IndexMin >= (uint32)SectionVertexRangeBegin)
1390         Выходит из ближайшего цикла или switch — break;
1395     Объявляет — int32 FirstSectionBatchIndex = FMath::Max(0, BatchIndex - 1);
1397     Цикл — for ( ; BatchIndex < SourceMorphNumBatches; ++BatchIndex)
1399       Объявляет — FDeltaBatchHeader BatchHeader;
1400       Объявляет — TConstArrayView<uint32> BatchHeaderDataView( SourceMorphDataView.GetData() + (SourceBatchOffset + BatchIndex) * NumBatchHeaderDwords, NumBatchHeaderDwords);
1404       Вызывает ReadHeader(BatchHeader, BatchHeaderDataView)
1406       Если (BatchHeader.IndexMin >= (uint32)SectionVertexRangeEnd)
1408         Выходит из ближайшего цикла или switch — break;
1412     Объявляет — int32 LastSectionBatchIndex = FMath::Max(0, BatchIndex - 1);
1414     Объявляет — uint32 NumSectionMorphBatches = LastSectionBatchIndex + 1 - FirstSectionBatchIndex;
1416     Объявляет — TConstArrayView<uint32> SectionMorphHeadersView( SourceMorphDataView.GetData() + (SourceBatchOffset + FirstSectionBatchIndex) * NumBatchHeaderDwords, NumSectionMorphBatches * NumBatchHeaderDwords);
1420     Вызывает Result->MorphDataBuffer.Append(SectionMorphHeadersView)
1422     Записывает в Result->Morph.BatchStartOffsetPerMorph[MorphIndex] значение CumulativeDataOffsetInDwords / NumBatchHeaderDwords
1423     Записывает в Result->Morph.BatchesPerMorph[MorphIndex] значение NumSectionMorphBatches
1424     Обновляет TotalNumBatches операцией += с NumSectionMorphBatches
1425     Обновляет CumulativeDataOffsetInDwords операцией += с SectionMorphHeadersView.Num()
1428   Записывает в Result->Morph.NumTotalBatches значение TotalNumBatches
1430   Объявляет — auto TrimBatchDeltasNotInRange = []( int32 VertexRangeBegin, int32 VertexRangeEnd, FDeltaBatchHeader& InOutBatchHeader, TConstArrayView<uint32> DeltasData, TArrayView<uint32> OutBatchDeltasData) { TConstArrayView<uint32> BatchDeltasData( DeltasData.GetData() + (InOutBatchHeader.DataOffset / sizeof(uint32)), CalculateBatchDwords(InOutBatchHeader)); TArray<FQuantizedDelta, TInlineAllocator<UE::MorphTargetVertexCodec::BatchSize>> QuantizedDeltas; QuantizedDeltas.SetNumUninitialized(UE::MorphTargetVertexCodec::BatchSize); ReadQuantizedDeltas(QuantizedDeltas, InOutBatchHeader, BatchDeltasData); int32 NewIndexMin = InOutBatchHeader.IndexMin; uint32 DeltaIndex = 0; for ( ; DeltaIndex < InOutBatchHeader.NumElements; ++DeltaIndex) { int32 DeltaVertexIdx = QuantizedDeltas[DeltaIndex].Index; if (DeltaVertexIdx >= VertexRangeBegin) { NewIndexMin = DeltaVertexIdx; break; } } int32 DeltaIndexBegin = DeltaIndex; for ( ; DeltaIndex < InOutBatchHeader.NumElements; ++DeltaIndex) { int32 DeltaVertexIdx = QuantizedDeltas[DeltaIndex].Index; if (DeltaVertexIdx >= VertexRangeEnd) { break; } } InOutBatchHeader.IndexMin = NewIndexMin; InOutBatchHeader.NumElements = DeltaIndex - DeltaIndexBegin; check(InOutBatchHeader.NumElements * sizeof(FQuantizedDelta) <= QuantizedDeltas.NumBytes()); FMemory::Memmove( QuantizedDeltas.GetData(), QuantizedDeltas.GetData() + DeltaIndexBegin, InOutBatchHeader.NumElements * sizeof(FQuantizedDelta)); WriteQuantizedDeltas(QuantizedDeltas, InOutBatchHeader, OutBatchDeltasData); };
1482   Цикл — for (int32 MorphIndex = 0; MorphIndex < NumMorphs; ++MorphIndex)
1484     Объявляет — const int32 MorphNumBatches = Result->Morph.BatchesPerMorph[MorphIndex];
1485     Объявляет — const int32 BatchOffset = Result->Morph.BatchStartOffsetPerMorph[MorphIndex];
1487     Если (MorphNumBatches == 0)
1489       Переходит к следующей итерации — continue;
1492     Объявляет — TArrayView<uint32> MorphBatchHeadersView( Result->MorphDataBuffer.GetData() + BatchOffset * NumBatchHeaderDwords, MorphNumBatches * NumBatchHeaderDwords);
1497     Объявляет — FDeltaBatchHeader FirstBatchHeader;
1498     Объявляет — TArrayView<uint32> FirstBatchHeaderDataView( MorphBatchHeadersView.GetData(), NumBatchHeaderDwords);
1500     Вызывает ReadHeader(FirstBatchHeader, FirstBatchHeaderDataView)
1502     Объявляет — FDeltaBatchHeader LastBatchHeader;
1503     Объявляет — TArrayView<uint32> LastBatchHeaderDataView( MorphBatchHeadersView.GetData() + (MorphNumBatches - 1)*NumBatchHeaderDwords, NumBatchHeaderDwords);
1505     Вызывает ReadHeader(LastBatchHeader, LastBatchHeaderDataView)
1507     Объявляет — FDeltaBatchHeader FirstFullBatchHeader;
1508     Объявляет — FDeltaBatchHeader LastFullBatchHeader;
1510     Объявляет — TConstArrayView<uint32> SourceFullBatchesDataView;
1511     Если (MorphNumBatches > 2)
1513       Объявляет — TArrayView<uint32> FirstFullBatchHeaderDataView( MorphBatchHeadersView.GetData() + 1*NumBatchHeaderDwords, NumBatchHeaderDwords);
1515       Вызывает ReadHeader(FirstFullBatchHeader, FirstFullBatchHeaderDataView)
1517       Объявляет — TArrayView<uint32> LastFullBatchHeaderDataView( MorphBatchHeadersView.GetData() + (MorphNumBatches - 2)*NumBatchHeaderDwords, NumBatchHeaderDwords);
1519       Вызывает ReadHeader(LastFullBatchHeader, LastFullBatchHeaderDataView)
1521       Записывает в SourceFullBatchesDataView значение TConstArrayView<uint32>( SourceMorphDataView.GetData() + (FirstFullBatchHeader.DataOffset / sizeof(uint32)), ((LastFullBatchHeader.DataOffset - FirstFullBatchHeader.DataOffset) / sizeof(uint32)) + CalculateBatchDwords(LastFullBatchHeader))
1526     Объявляет — TArray<uint32, TInlineAllocator<BatchSize*sizeof(FQuantizedDelta)/sizeof(uint32)>> PartialBatchDeltaStorage;
1527     Объявляет — uint32 PartialBatchDeltaStorageDwords = FMath::Max(CalculateBatchDwords(FirstBatchHeader), CalculateBatchDwords(LastBatchHeader));
1528     Вызывает PartialBatchDeltaStorage.SetNumUninitialized(PartialBatchDeltaStorageDwords)
1533     Вызывает Result->MorphDataBuffer.Reserve( MorphBatchHeadersView.Num() + SourceFullBatchesDataView.Num() + CalculateBatchDwords(FirstBatchHeader) + CalculateBatchDwords(LastBatchHeader))
1537     Вызывает TrimBatchDeltasNotInRange( SectionVertexRangeBegin, SectionVertexRangeEnd, FirstBatchHeader, SourceMorphDataView, PartialBatchDeltaStorage)
1540     Записывает в FirstBatchHeaderDataView значение TArrayView<uint32>( Result->MorphDataBuffer.GetData() + BatchOffset*NumBatchHeaderDwords, NumBatchHeaderDwords)
1542     Вызывает WriteHeader(FirstBatchHeader, FirstBatchHeaderDataView)
1545     Вызывает Result->MorphDataBuffer.Append( TArrayView<uint32>(PartialBatchDeltaStorage.GetData(), CalculateBatchDwords(FirstBatchHeader)))
1549     Вызывает Result->MorphDataBuffer.Append(SourceFullBatchesDataView)
1551     Если (MorphNumBatches > 1)
1553       Вызывает PartialBatchDeltaStorage.SetNumUninitialized(CalculateBatchDwords(LastBatchHeader), EAllowShrinking::No)
1555       Вызывает TrimBatchDeltasNotInRange( SectionVertexRangeBegin, SectionVertexRangeEnd, LastBatchHeader, SourceMorphDataView, PartialBatchDeltaStorage)
1558       Записывает в LastBatchHeaderDataView значение TArrayView<uint32>( Result->MorphDataBuffer.GetData() + (BatchOffset + MorphNumBatches - 1)*NumBatchHeaderDwords, NumBatchHeaderDwords)
1560       Вызывает WriteHeader(LastBatchHeader, LastBatchHeaderDataView)
1563       Вызывает Result->MorphDataBuffer.Append( TArrayView<uint32>(PartialBatchDeltaStorage.GetData(), CalculateBatchDwords(LastBatchHeader)))
1567     Объявляет — int32 NumMorphBatches = Result->Morph.BatchesPerMorph[MorphIndex];
1570     Объявляет — TArrayView<uint32> BatchHeadersData( Result->MorphDataBuffer.GetData() + Result->Morph.BatchStartOffsetPerMorph[MorphIndex] * NumBatchHeaderDwords, NumMorphBatches * NumBatchHeaderDwords);
1574     Цикл — for (int32 BatchIndex = 0; BatchIndex < NumMorphBatches; ++BatchIndex)
1576       Объявляет — TArrayView<uint32> BatchHeaderData( BatchHeadersData.GetData() + BatchIndex*NumBatchHeaderDwords, NumBatchHeaderDwords);
1579       Объявляет — FDeltaBatchHeader BatchHeader;
1580       Вызывает ReadHeader(BatchHeader, BatchHeaderData)
1582       Если (BatchHeader.NumElements != 0)
1584         Вызывает check(BatchHeader.IndexMin >= (uint32)SectionVertexRangeBegin)
1585         Записывает в BatchHeader.IndexMin значение BatchHeader.IndexMin - SectionVertexRangeBegin
1586         Записывает в BatchHeader.DataOffset значение CumulativeDataOffsetInDwords * sizeof(uint32)
1587         Обновляет CumulativeDataOffsetInDwords операцией += с CalculateBatchDwords(BatchHeader)
1589       Иначе
1591         Записывает в BatchHeader.IndexMin значение 0
1592         Записывает в BatchHeader.DataOffset значение CumulativeDataOffsetInDwords * sizeof(uint32)
1595       Вызывает WriteHeader(BatchHeader, BatchHeaderData)
```

<a id="sym-518366"></a>

## UnrealConversionUtils::SetMorphData::__anon465684c30202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 1435 · function

```
UnrealConversionUtils::SetMorphData::__anon465684c30202( int32 VertexRangeBegin, int32 VertexRangeEnd, FDeltaBatchHeader& InOutBatchHeader, TConstArrayView<uint32> DeltasData, TArrayView<uint32> OutBatchDeltasData)
```

Лямбда AST · строки 1435–1480

```
1430 Захват лямбды — []
1436 Объявляет — TConstArrayView<uint32> BatchDeltasData( DeltasData.GetData() + (InOutBatchHeader.DataOffset / sizeof(uint32)), CalculateBatchDwords(InOutBatchHeader));
1440 Объявляет — TArray<FQuantizedDelta, TInlineAllocator<UE::MorphTargetVertexCodec::BatchSize>> QuantizedDeltas;
1441 Вызывает QuantizedDeltas.SetNumUninitialized(UE::MorphTargetVertexCodec::BatchSize)
1443 Вызывает ReadQuantizedDeltas(QuantizedDeltas, InOutBatchHeader, BatchDeltasData)
1445 Объявляет — int32 NewIndexMin = InOutBatchHeader.IndexMin;
1446 Объявляет — uint32 DeltaIndex = 0;
1447 Цикл — for ( ; DeltaIndex < InOutBatchHeader.NumElements; ++DeltaIndex)
1449   Объявляет — int32 DeltaVertexIdx = QuantizedDeltas[DeltaIndex].Index;
1451   Если (DeltaVertexIdx >= VertexRangeBegin)
1453     Записывает в NewIndexMin значение DeltaVertexIdx
1454     Выходит из ближайшего цикла или switch — break;
1458 Объявляет — int32 DeltaIndexBegin = DeltaIndex;
1460 Цикл — for ( ; DeltaIndex < InOutBatchHeader.NumElements; ++DeltaIndex)
1462   Объявляет — int32 DeltaVertexIdx = QuantizedDeltas[DeltaIndex].Index;
1464   Если (DeltaVertexIdx >= VertexRangeEnd)
1466     Выходит из ближайшего цикла или switch — break;
1470 Записывает в InOutBatchHeader.IndexMin значение NewIndexMin
1471 Записывает в InOutBatchHeader.NumElements значение DeltaIndex - DeltaIndexBegin
1473 Вызывает check(InOutBatchHeader.NumElements * sizeof(FQuantizedDelta) <= QuantizedDeltas.NumBytes())
1474 Вызывает FMemory::Memmove( QuantizedDeltas.GetData(), QuantizedDeltas.GetData() + DeltaIndexBegin, InOutBatchHeader.NumElements * sizeof(FQuantizedDelta))
1479 Вызывает WriteQuantizedDeltas(QuantizedDeltas, InOutBatchHeader, OutBatchDeltasData)
```

<a id="sym-518367"></a>

## UnrealConversionUtils::ExtractSkeletalMeshSection

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 1612 · function

```
void UnrealConversionUtils::ExtractSkeletalMeshSection(TNotNull<FMeshConversionContext * > Context,int32 SectionIndex,EMutableMeshConversionFlags ConversionFlags,TNotNull<UE::Mutable::Private::FMesh * > OutResult)
```

AST с фрагментами · строки 1612–2111

```
1614 Вызывает MUTABLE_CPUPROFILER_SCOPE(MeshConversion)
1616 Объявляет — using namespace UE::Mutable::Private;
1618 Объявляет — const int32 LODIndex = Context->LODIndex;
1619 Объявляет — USkeletalMesh *const SkeletalMesh = Context->SkeletalMesh.Get();
1621 Если (!Context->OriginalLOD->RenderSections.IsValidIndex(SectionIndex) || Context->OriginalLOD->RenderSections[SectionIndex].bDisabled)
1624   Завершает вызов без значения
1627 Объявляет — const FSkelMeshRenderSection& Section = Context->OriginalLOD->RenderSections[SectionIndex];
1629 Объявляет — const bool bIgnoreSkinning = EnumHasAnyFlags(ConversionFlags, EMutableMeshConversionFlags::IgnoreSkinning);
1630 Объявляет — const bool bIgnorePhysics = bIgnoreSkinning || EnumHasAnyFlags(ConversionFlags, EMutableMeshConversionFlags::IgnorePhysics);
1631 Объявляет — const bool bIgnoreMorphs = EnumHasAnyFlags(ConversionFlags, EMutableMeshConversionFlags::IgnoreMorphs);
1632 Объявляет — const bool bIgnoreTexCoords = EnumHasAnyFlags(ConversionFlags, EMutableMeshConversionFlags::IgnoreTexCoords);
1634 Записывает в OutResult->MeshIDPrefix значение UINT32_MAX
1636 Если (!bIgnoreSkinning)
1638   Операция — MUTABLE_CPUPROFILER_SCOPE(MeshConversion_Skeleton) USkeleton* Skeleton = SkeletalMesh->GetSkeleton()
1640   Если (!Skeleton)
1642     Вызывает ensure(false)
1643     Завершает вызов без значения
1646   Вызывает OutResult->SkeletonObjects.Add(TPassthroughObjectPtr(Skeleton))
1649   Объявляет — TManagedPtr<FSkeleton> MutableSkeleton = MakeManaged<FSkeleton>();
1651   Вызывает OutResult->SetSkeleton(MutableSkeleton)
1653   Объявляет — const TArray<uint16>& RequiredBones = Context->OriginalLOD->RequiredBones;
1654   Объявляет — const int32 NumRequiredBones = RequiredBones.Num();
1655   Вызывает OutResult->SetBonePoseCount(NumRequiredBones)
1657   Вызывает MutableSkeleton->BoneNames.Reserve(NumRequiredBones)
1658   Вызывает MutableSkeleton->BoneParents.Reserve(NumRequiredBones)
1660   Объявляет — const TArray<uint16>& BoneMap = Section.BoneMap;
1661   Объявляет — const int32 NumBonesInBoneMap = BoneMap.Num();
1663   Объявляет — TArray<FBoneIdOrIndex> MutableBoneMap;
1664   Вызывает MutableBoneMap.SetNum(NumBonesInBoneMap)
1666   Объявляет — TArray<FMatrix> ComposedRefPoseMatrices;
1667   Вызывает ComposedRefPoseMatrices.SetNum(NumRequiredBones)
1669   Объявляет — const TArray<FMeshBoneInfo>& RefBoneInfo = SkeletalMesh->GetRefSkeleton().GetRefBoneInfo();
1670   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumRequiredBones; ++BoneIndex)
1672     Объявляет — const int32 RefSkeletonBoneIndex = RequiredBones[BoneIndex];
1674     Объявляет — const FMeshBoneInfo& BoneInfo = RefBoneInfo[RefSkeletonBoneIndex];
1675     Объявляет — const int32 ParentBoneIndex = RequiredBones.Find(BoneInfo.ParentIndex);
1677     Объявляет — FBoneIdOrIndex MutableBoneIndex;
1678     Записывает в MutableBoneIndex.Index значение MutableSkeleton->AddBone(BoneInfo.Name, ParentBoneIndex)
1681     Объявляет — const int32 BoneMapIndex = BoneMap.Find(RefSkeletonBoneIndex);
1682     Если (BoneMapIndex != INDEX_NONE)
1684       Записывает в MutableBoneMap[BoneMapIndex] значение MutableBoneIndex
1687     Если (ParentBoneIndex >= 0)
1689       Записывает в ComposedRefPoseMatrices[BoneIndex] значение SkeletalMesh->GetRefPoseMatrix(RefSkeletonBoneIndex) * ComposedRefPoseMatrices[ParentBoneIndex]
1691     Иначе
1693       Записывает в ComposedRefPoseMatrices[BoneIndex] значение SkeletalMesh->GetRefPoseMatrix(RefSkeletonBoneIndex)
1697     Объявляет — FTransform3f BoneTransform;
1698     Вызывает BoneTransform.SetFromMatrix(FMatrix44f(ComposedRefPoseMatrices[BoneIndex]))
1700     Объявляет — EBoneUsageFlags BoneUsageFlags = EBoneUsageFlags::None;
1701     Вызывает EnumAddFlags(BoneUsageFlags, BoneMapIndex != INDEX_NONE ? EBoneUsageFlags::Skinning : EBoneUsageFlags::None)
1702     Вызывает EnumAddFlags(BoneUsageFlags, ParentBoneIndex == INDEX_NONE ? EBoneUsageFlags::Root : EBoneUsageFlags::None)
1704     Вызывает OutResult->SetBonePose(BoneIndex, MutableBoneIndex, BoneTransform, BoneUsageFlags)
1707   Вызывает OutResult->SetBoneMap(MutableBoneMap)
1710 Если (!bIgnoreSkinning)
1712   Цикл — for (int32 SocketIndex = 0; SocketIndex < SkeletalMesh->NumSockets(); ++SocketIndex)
1714     Объявляет — const USkeletalMeshSocket* Socket = SkeletalMesh->GetSocketByIndex(SocketIndex);
1715     Вызывает check(Socket)
1717     Объявляет — FMeshSocket MutableSocket;
1718     Записывает в MutableSocket.SocketName значение Socket->SocketName
1719     Записывает в MutableSocket.BoneName значение Socket->BoneName
1720     Записывает в MutableSocket.RelativeLocation значение Socket->RelativeLocation
1721     Записывает в MutableSocket.RelativeRotation значение Socket->RelativeRotation
1722     Записывает в MutableSocket.RelativeScale значение Socket->RelativeScale
1723     Записывает в MutableSocket.bForceAlwaysAnimated значение Socket->bForceAlwaysAnimated
1725     Вызывает OutResult->Sockets.Add(MutableSocket)
1730 Объявляет — TObjectPtr<UPhysicsAsset> PhysicsAsset = SkeletalMesh->GetPhysicsAsset();
1731 Если (!bIgnorePhysics && PhysicsAsset && OutResult->GetSkeleton())
1733   Объявляет — TManagedPtr<FPhysicsBody> PhysicsBody = UnrealConversionUtils::CreatePhysicsBodyForMesh(*PhysicsAsset, *OutResult);
1735   Если (PhysicsBody)
1737     Вызывает OutResult->SetPhysicsBody(PhysicsBody)
1738     Вызывает OutResult->PhysicsAssets.Emplace(TPassthroughObjectPtr(PhysicsAsset.Get()))
1741     Объявляет — const int32 NumBodySetups = PhysicsBody->GetBodyCount();
1742     Цикл — for (int32 BodyIndex = 0; BodyIndex < NumBodySetups; ++BodyIndex)
1744       Объявляет — const int32 PoseIndex = OutResult->Skeleton->BoneNames.Find(PhysicsBody->BodiesBoneNames[BodyIndex]);
1745       Вызывает check(PoseIndex != INDEX_NONE)
1746       Вызывает EnumAddFlags(OutResult->BonePoses[PoseIndex].BoneUsageFlags, EBoneUsageFlags::Physics)
1753 Объявляет — int32 FirstVertexIndex = Section.BaseVertexIndex;
1754 Объявляет — int32 VertexCount = Section.GetNumVertices();
1756 Объявляет — FMeshBufferSet& Vertices = OutResult->GetVertexBuffers();
1757 Если (!Context->DataLOD)
1759   Вызывает EnumAddFlags(Vertices.Flags, EMeshBufferSetFlags::IsDescriptor)
1762 Вызывает Vertices.SetElementCount(VertexCount, EMemoryInitPolicy::Zeroed)
1763 Вызывает Vertices.SetBufferCount(5)
1765 Объявляет — int32 CurrentVertexBuffer = 0;
1769 Вызывает MUTABLE_CPUPROFILER_SCOPE(MeshConversion_Positions)
1770 Вызывает MeshBufferUtils::SetupVertexPositionsBuffer(CurrentVertexBuffer, Vertices)
1772 Если (Context->DataLOD)
1774   Объявляет — int32 ElementSize = Vertices.Buffers[CurrentVertexBuffer].ElementSize;
1775   Объявляет — const uint8* SourceVertexData = ((const uint8*)Context->DataLOD->StaticVertexBuffers.PositionVertexBuffer.GetVertexData()) + FirstVertexIndex * ElementSize;
1777   Вызывает check(ElementSize * (FirstVertexIndex + VertexCount) <= Context->DataLOD->StaticVertexBuffers.PositionVertexBuffer.GetAllocatedSize())
1778   Вызывает FMemory::Memcpy(Vertices.GetBufferData(CurrentVertexBuffer), SourceVertexData, ElementSize * VertexCount)
1782 Операция — ++CurrentVertexBuffer
1787 Вызывает MUTABLE_CPUPROFILER_SCOPE(MeshConversion_Tangent)
1789 Объявляет — bool bIsHighPrecision = Context->OriginalLOD->StaticVertexBuffers.StaticMeshVertexBuffer.GetUseHighPrecisionTangentBasis();
1791 Объявляет — const EMeshBufferSemantic Semantics[2] = { EMeshBufferSemantic::Tangent, EMeshBufferSemantic::Normal };
1792 Объявляет — const int32 SemanticIndices[2] = { 0, 0 };
1793 Объявляет — const int32 Components[2] = { 4, 4 };
1794 Объявляет — EMeshBufferFormat Formats[2] = { EMeshBufferFormat::PackedDirS8, EMeshBufferFormat::PackedDirS8_W_TangentSign };
1795 Объявляет — int32 Offsets[2] = { 0, 4 };
1796 Объявляет — int32 ElementSize = 8;
1798 Если (bIsHighPrecision)
1801   Вызывает ensure(false)
1802   Записывает в Formats[0] значение EMeshBufferFormat::Int16
1803   Записывает в Formats[1] значение EMeshBufferFormat::Int16
1804   Записывает в Offsets[1] значение 8
1805   Записывает в ElementSize значение 16
1807 Вызывает Vertices.SetBuffer(CurrentVertexBuffer, ElementSize, 2, Semantics, SemanticIndices, Formats, Components, Offsets)
1809 Если (Context->DataLOD)
1811   Объявляет — const uint8* SourceVertexData = ((const uint8*)Context->DataLOD->StaticVertexBuffers.StaticMeshVertexBuffer.GetTangentData()) + FirstVertexIndex * ElementSize;
1813   Вызывает check((int32)ElementSize * (FirstVertexIndex + VertexCount) <= Context->DataLOD->StaticVertexBuffers.StaticMeshVertexBuffer.GetTangentSize())
1814   Вызывает FMemory::Memcpy(Vertices.GetBufferData(CurrentVertexBuffer), SourceVertexData, ElementSize * VertexCount)
1817 Операция — ++CurrentVertexBuffer
1821 Если (!bIgnoreTexCoords)
1823   Вызывает MUTABLE_CPUPROFILER_SCOPE(MeshConversion_TexCoords)
1825   Объявляет — int32 NumTexCoords = Context->OriginalLOD->GetNumTexCoords();
1827   Объявляет — constexpr int32 MaxChannelCount = 4;
1828   Объявляет — EMeshBufferSemantic Semantics[MaxChannelCount];
1829   Объявляет — int32 SemanticIndices[MaxChannelCount];
1830   Объявляет — EMeshBufferFormat Formats[MaxChannelCount];
1831   Объявляет — int32 Components[MaxChannelCount];
1832   Объявляет — int32 Offsets[MaxChannelCount];
1834   Объявляет — int32 UVSize = Context->OriginalLOD->StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs() ? 8 : 4;
1835   Объявляет — const int32 ElementSize = UVSize * NumTexCoords;
1837   Цикл — for (int32 UV = 0; UV < NumTexCoords; ++UV)
1839     Записывает в Semantics[UV] значение EMeshBufferSemantic::TexCoords
1840     Записывает в SemanticIndices[UV] значение UV
1841     Записывает в Formats[UV] значение (UVSize == 8) ? EMeshBufferFormat::Float32 : EMeshBufferFormat::Float16
1842     Записывает в Components[UV] значение 2
1843     Записывает в Offsets[UV] значение UVSize * UV
1845   Вызывает Vertices.SetBuffer(CurrentVertexBuffer, ElementSize, NumTexCoords, Semantics, SemanticIndices, Formats, Components, Offsets)
1847   Если (Context->DataLOD)
1849     Вызывает check(Context->OriginalLOD->StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs() == Context->DataLOD->StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs())
1850     Объявляет — const uint8* SourceVertexData = ((const uint8*)Context->DataLOD->StaticVertexBuffers.StaticMeshVertexBuffer.GetTexCoordData()) + FirstVertexIndex * UVSize * NumTexCoords;
1851     Вызывает check(UVSize * NumTexCoords * (FirstVertexIndex + VertexCount) <= Context->DataLOD->StaticVertexBuffers.StaticMeshVertexBuffer.GetTexCoordSize())
1853     Вызывает FMemory::Memcpy(Vertices.GetBufferData(CurrentVertexBuffer), SourceVertexData, Vertices.Buffers[CurrentVertexBuffer].ElementSize * VertexCount)
1856   Операция — ++CurrentVertexBuffer
1860 Если (!bIgnoreSkinning)
1862   Если (Section.MaxBoneInfluences > 0)
1864     Фрагмент с неоднозначным синтаксисом — MUTABLE_CPUPROFILER_SCOPE(MeshConversion_Skin) const
1866     Объявляет — FSkinWeightVertexBuffer* OriginalSkinBuffer = Context->OriginalLOD->GetSkinWeightVertexBuffer();
1867     Объявляет — const int32 MaxBoneIndexTypeSizeBytes = OriginalSkinBuffer->GetBoneIndexByteSize();
1868     Объявляет — const int32 MaxBoneWeightTypeSizeBytes = OriginalSkinBuffer->GetBoneWeightByteSize();
1869     Объявляет — const int32 MaxBonesPerVertex = OriginalSkinBuffer->GetMaxBoneInfluences();
1870     Вызывает MeshBufferUtils::SetupSkinBuffer(CurrentVertexBuffer, MaxBoneIndexTypeSizeBytes, MaxBoneWeightTypeSizeBytes, MaxBonesPerVertex, Vertices)
1872     Если (Context->DataLOD)
1874       Объявляет — const FSkinWeightVertexBuffer* SkinBuffer = Context->DataLOD->GetSkinWeightVertexBuffer();
1875       Выбор ветви — switch (SkinBuffer->GetBoneInfluenceType())
1877         Ветка GPUSkinBoneInfluenceType::DefaultBoneInfluence
1879           Объявляет — int32 ElementSize = Vertices.Buffers[CurrentVertexBuffer].ElementSize;
1880           Объявляет — const uint8* SourceVertexData = ((const uint8*)SkinBuffer->GetDataVertexBuffer()->GetWeightData()) + FirstVertexIndex * ElementSize;
1882           Вызывает check(ElementSize * (FirstVertexIndex + VertexCount) <= (int32)SkinBuffer->GetVertexDataSize())
1884           Вызывает FMemory::Memcpy(Vertices.GetBufferData(CurrentVertexBuffer), SourceVertexData, ElementSize * VertexCount)
1885           Выходит из ближайшего цикла или switch — break;
1887         Ветка GPUSkinBoneInfluenceType::UnlimitedBoneInfluence
1889           Вызывает check(SkinBuffer->GetVariableBonesPerVertex())
1891           Объявляет — int32 ElementSize = Vertices.Buffers[CurrentVertexBuffer].ElementSize;
1892           Объявляет — uint8* DestVertexData = Vertices.GetBufferData(CurrentVertexBuffer);
1893           Вызывает FMemory::Memzero(DestVertexData, VertexCount * ElementSize)
1895           Объявляет — const uint8* SourceVertexData = (const uint8*)SkinBuffer->GetDataVertexBuffer()->GetWeightData();
1896           Объявляет — const FSkinWeightLookupVertexBuffer* LookUpVertexBuffer = SkinBuffer->GetLookupVertexBuffer();
1897           Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
1899             Объявляет — uint32 WeightOffset = 0;
1900             Объявляет — uint32 InfluenceCount = 0;
1901             Вызывает SkinBuffer->GetVertexInfluenceOffsetCount(FirstVertexIndex + VertexIndex, WeightOffset, InfluenceCount)
1904             Объявляет — int32 SourceIndicesDataSize = InfluenceCount * MaxBoneIndexTypeSizeBytes;
1905             Вызывает FMemory::Memcpy(DestVertexData, SourceVertexData + WeightOffset, SourceIndicesDataSize)
1906             Обновляет DestVertexData операцией += с MaxBonesPerVertex * MaxBoneIndexTypeSizeBytes
1910             Объявляет — int32 SourceWeightDataSize = InfluenceCount * MaxBoneWeightTypeSizeBytes;
1911             Вызывает FMemory::Memcpy(DestVertexData, SourceVertexData + WeightOffset + SourceIndicesDataSize, SourceWeightDataSize)
1912             Обновляет DestVertexData операцией += с MaxBonesPerVertex * MaxBoneWeightTypeSizeBytes
1915           Вызывает check((int32)(DestVertexData - Vertices.GetBufferData(CurrentVertexBuffer)) == (int32)(VertexCount * ElementSize))
1916           Выходит из ближайшего цикла или switch — break;
1918         Ветка default
1919           Вызывает unimplemented()
1920           Выходит из ближайшего цикла или switch — break;
1924     Операция — ++CurrentVertexBuffer
1929 Если (Context->OriginalLOD->StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > 0)
1931   Вызывает MUTABLE_CPUPROFILER_SCOPE(MeshConversion_Color)
1933   Вызывает MeshBufferUtils::SetupVertexColorBuffer(CurrentVertexBuffer, Vertices)
1935   Если (Context->DataLOD)
1937     Объявляет — const FColorVertexBuffer& ColorBuffer = Context->DataLOD->StaticVertexBuffers.ColorVertexBuffer;
1939     Объявляет — int32 ElementSize = Vertices.Buffers[CurrentVertexBuffer].ElementSize;
1940     Объявляет — const uint8* SourceVertexData = ((const uint8*)ColorBuffer.GetVertexData()) + FirstVertexIndex * ElementSize;
1942     Вызывает check(ElementSize * (FirstVertexIndex + VertexCount) <= (int32)ColorBuffer.GetAllocatedSize())
1943     Вызывает check(ElementSize == ColorBuffer.GetStride())
1945     Вызывает FMemory::Memcpy(Vertices.GetBufferData(CurrentVertexBuffer), SourceVertexData, ElementSize * VertexCount)
1948   Операция — ++CurrentVertexBuffer
1954 Вызывает MUTABLE_CPUPROFILER_SCOPE(MeshConversion_Indices)
1956 Объявляет — int32 FirstIndexIndex = Section.BaseIndex;
1957 Объявляет — int32 IndexCount = Section.NumTriangles * 3;
1958 Объявляет — int32 ElementSize = Context->OriginalLOD->MultiSizeIndexContainer.GetDataTypeSize();
1960 Объявляет — FMeshBufferSet& Indices = OutResult->GetIndexBuffers();
1962 Если (!Context->DataLOD)
1964   Вызывает EnumAddFlags(Indices.Flags, EMeshBufferSetFlags::IsDescriptor)
1967 Вызывает Indices.SetBufferCount(1)
1968 Вызывает Indices.SetElementCount(IndexCount)
1969 Объявляет — constexpr int32 ChannelCount = 1;
1970 Объявляет — const EMeshBufferSemantic Semantics[ChannelCount] = { EMeshBufferSemantic::VertexIndex };
1971 Объявляет — const int32 SemanticIndices[ChannelCount] = { 0 };
1972 Объявляет — EMeshBufferFormat Formats[ChannelCount] = { ElementSize == 4 ? EMeshBufferFormat::UInt32 : EMeshBufferFormat::UInt16 };
1973 Объявляет — const int32 Components[ChannelCount] = { 1 };
1974 Объявляет — const int32 Offsets[ChannelCount] = { 0 };
1975 Вызывает Indices.SetBuffer(0, ElementSize, ChannelCount, Semantics, SemanticIndices, Formats, Components, Offsets)
1978 Если (Context->DataLOD)
1980   Объявляет — const uint8* SourceData = (const uint8*)Context->DataLOD->MultiSizeIndexContainer.GetIndexBuffer()->GetPointerTo(FirstIndexIndex);
1981   Объявляет — uint8* TargetData = Indices.GetBufferData(0);
1983   Если (FirstVertexIndex == 0)
1985     Вызывает FMemory::Memcpy(TargetData, SourceData, IndexCount * ElementSize)
1987   Иначе
1990     Выбор ветви — switch (ElementSize)
1992       Ветка 2
1993         Цикл — for (int32 Index = 0; Index < IndexCount; ++Index)
1995           Объявляет — const uint16* Source = ((const uint16*)SourceData) + Index;
1996           Объявляет — uint16* Target = ((uint16*)TargetData) + Index;
1997           Вызывает check(*Source >= FirstVertexIndex)
1998           Записывает в *Target значение *Source - FirstVertexIndex
2000         Выходит из ближайшего цикла или switch — break;
2001       Ветка 4
2002         Цикл — for (int32 Index = 0; Index < IndexCount; ++Index)
2004           Объявляет — const uint32* Source = ((const uint32*)SourceData) + Index;
2005           Объявляет — uint32* Target = ((uint32*)TargetData) + Index;
2006           Вызывает check(*Source >= uint32(FirstVertexIndex))
2007           Записывает в *Target значение *Source - FirstVertexIndex
2009         Выходит из ближайшего цикла или switch — break;
2010       Ветка default
2012         Выходит из ближайшего цикла или switch — break;
2018 Если (!bIgnoreMorphs)
2020   Объявляет — FMorphTargetVertexInfoBuffers* MorphTargetBuffers = nullptr;
2021   Если (Context->DataLOD && Context->DataLOD->MorphTargetVertexInfoBuffers.IsMorphCPUDataValid())
2023     Записывает в MorphTargetBuffers значение &Context->DataLOD->MorphTargetVertexInfoBuffers
2026   Вызывает SetMorphData( OutResult, SkeletalMesh, LODIndex, SectionIndex, (int32)Section.BaseVertexIndex, (int32)Section.NumVertices, (int32)Context->OriginalLOD->GetNumVertices(), MorphTargetBuffers)
2032   Если (EnumHasAnyFlags(ConversionFlags, EMutableMeshConversionFlags::AddMorphsAsRealTime))
2034     Перебор — for (EMorphUsageFlags& UsageFlags : OutResult->Morph.UsageFlagsPerMorph)
2036       Вызывает EnumAddFlags(UsageFlags, EMorphUsageFlags::RealTime)
2041 Вызывает OutResult->EnsureSurfaceData()
2042 Если (OutResult->Surfaces.Num())
2044   Объявляет — int32 MaterialIndex = Section.MaterialIndex;
2045   Объявляет — const FSkeletalMeshLODInfo* SourceLODInfo = SkeletalMesh->GetLODInfo(Context->LODIndex);
2046   Если (SourceLODInfo && SourceLODInfo->LODMaterialMap.IsValidIndex(SectionIndex) && SourceLODInfo->LODMaterialMap[SectionIndex] != INDEX_NONE)
2048     Записывает в MaterialIndex значение SourceLODInfo->LODMaterialMap[SectionIndex]
2051   Вызывает check(OutResult->Surfaces.Num() == 1)
2052   Записывает в OutResult->Surfaces[0].Id значение MaterialIndex
2053   Записывает в OutResult->Surfaces[0].bCastShadow значение Section.bCastShadow
2054   Записывает в OutResult->Surfaces[0].bRecomputeTangent значение Section.bRecomputeTangent
2058 Если (!bIgnoreSkinning)
2060   Объявляет — FSkeletalMeshVertexClothBuffer& ClothVertexBuffer = Context->OriginalLOD->ClothVertexBuffer;
2062   Объявляет — const TArray<FClothBufferIndexMapping>& SectionClothIndexMappings = ClothVertexBuffer.GetClothIndexMapping();
2064   Объявляет — const bool bHasClothData = SectionClothIndexMappings.IsValidIndex(SectionIndex);
2066   Объявляет — UClothingAssetBase* ClothingAsset = SkeletalMesh->GetClothingAsset(Section.ClothingData.AssetGuid);
2067   Если (bHasClothData && ClothingAsset)
2069     Записывает в OutResult->ClothSections[0].ClothingAsset значение TPassthroughObjectPtr(ClothingAsset)
2070     Записывает в OutResult->ClothSections[0].AssetLODIndex значение Section.ClothingData.AssetLodIndex
2072     Объявляет — const FClothBufferIndexMapping& SectionClothIndexMapping = ClothVertexBuffer.GetClothIndexMapping()[SectionIndex];
2074     Объявляет — uint32 FirstClothVertexNextSection = ClothVertexBuffer.GetNumVertices();
2075     Цикл — for (int32 MappingIndex = SectionIndex + 1; MappingIndex < SectionClothIndexMappings.Num(); ++MappingIndex)
2077       Объявляет — const int32 MappingOffset = SectionClothIndexMappings[MappingIndex].MappingOffset;
2078       Если (MappingOffset)
2080         Записывает в FirstClothVertexNextSection значение MappingOffset
2081         Выходит из ближайшего цикла или switch — break;
2085     Объявляет — const uint32 NumClothVertex = FirstClothVertexNextSection - SectionClothIndexMapping.MappingOffset;
2086     Объявляет — const uint32 NumInfluences = SectionClothIndexMapping.LODBiasStride / Section.NumVertices;
2088     Объявляет — uint32 NumClothLOD = NumClothVertex / (NumInfluences * Section.NumVertices);
2089     Если (NumClothLOD > 1)
2091       Записывает в NumClothLOD значение 1
2092       Вызывает UE_LOGF(LogMutable, Error, "\"Mappings to Same LOD\" only supported in Ray Tracing \"Cloth LODBias Mode\" option for [%ls] Skeletal Mesh", *SkeletalMesh->GetName())
2095     Если (Context->DataLOD)
2097       Объявляет — uint32 NumVertices = SectionClothIndexMapping.LODBiasStride * NumClothLOD;
2099       Вызывает OutResult->ClothSections[0].Data.SetNumUninitialized(NumVertices)
2100       Вызывает FMemory::Memcpy(OutResult->ClothSections[0].Data.GetData(), &Context->DataLOD->ClothVertexBuffer.MappingData(SectionClothIndexMapping.MappingOffset), NumVertices * sizeof(FMeshToMeshVertData))
2107 Перебор — for (UAssetUserData* AssetUserData : *SkeletalMesh->GetAssetUserDataArray())
2109   Вызывает OutResult->AssetUserData.Add(AssetUserData)
```

<a id="sym-518368"></a>

## UnrealConversionUtils::LaunchLoadSkeletalMeshLODRenderDataTask

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2113 · function

```
UE::Tasks::FTask UnrealConversionUtils::LaunchLoadSkeletalMeshLODRenderDataTask(TSharedPtr<FMeshConversionContext> Context)
```

AST с фрагментами · строки 2113–2220

```
2115 Объявляет — USkeletalMesh* SkeletalMesh = Context->SkeletalMesh.Get();
2117 Ветка препроцессора — #if WITH_EDITOR
2118   Если (!ensure(!SkeletalMesh->IsCompiling()))
2120     Возвращает UE::Tasks::MakeCompletedTask<void>()
2124 Возвращает UE::Tasks::Launch(TEXT("SkeletalMeshLoadTask"), [ Context ]() { const int32 LODIndex = Context->LODIndex; USkeletalMesh *const SkeletalMesh = Context->SkeletalMesh.Get(); #if WITH_EDITOR const bool bNeedsCPUData = true; #else const bool bNeedsCPUData = SkeletalMesh->NeedCPUData(LODIndex); #endif if (Context->OriginalLOD->bStreamedDataInlined && bNeedsCPUData) { Context->DataLOD = Context->OriginalLOD; } else if (Context->OriginalLOD->StreamingBulkData.CanLoadFromDisk()) { MUTABLE_CPUPROFILER_SCOPE(MeshStreaming); UE::Tasks::FTaskEvent LoadedEvent(TEXT("MutableMeshParamLoadCompleted")); UE::Tasks::AddNested(LoadedEvent); const int32 NumRenderSections = Context->OriginalLOD->RenderSections.Num(); Context->StreamedLOD.RenderSections.SetNum(NumRenderSections); for (int32 SectionIndex = 0; SectionIndex < NumRenderSections; ++SectionIndex) { const FSkelMeshRenderSection& OriginalSection = Context->OriginalLOD->RenderSections[SectionIndex]; FSkelMeshRenderSection& StreamedSection = Context->StreamedLOD.RenderSections[SectionIndex]; if (OriginalSection.HasClothingData()) { StreamedSection.ClothMappingDataLODs.SetNum(1); StreamedSection.ClothMappingDataLODs[0].SetNum(1); } } FBulkDataIORequestCallBack RequestCallback = [ LoadedEvent, SkeletalMesh, WeakContext = Context.ToWeakPtr(), LODIndex ](bool bWasCancelled, IBulkDataIORequest* IORequest) mutable { uint8* BulkData = IORequest->GetReadResults(); ON_SCOPE_EXIT { LoadedEvent.Trigger(); FMemory::Free(BulkData); }; if (!bWasCancelled) { check(BulkData != nullptr); TSharedPtr<FMeshConversionContext> Context = WeakContext.Pin(); if (Context) { MUTABLE_CPUPROFILER_SCOPE(MeshStreamingSerialization); FMemoryReaderView Ar(TArrayView<uint8>(BulkData, IORequest->GetSize()), true); constexpr uint8 DummyStripFlags = 0; const bool bForceKeepCPUResources = false; const bool bNeedsCPUAccess = false; Context->StreamedLOD.SerializeStreamedData(Ar, SkeletalMesh, LODIndex, DummyStripFlags, bNeedsCPUAccess, bForceKeepCPUResources); if (!Ar.IsError() && !Ar.IsCriticalError()) { Context->DataLOD = &Context->StreamedLOD; } else { UE_LOGF(LogMutable, Error, "Error in SerializeStreamedData LOD %d Data from Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName()); } } else { check(false); // Context is owned by the conversion task. It should be always valid. } } else { UE_LOGF(LogMutable, Error, "Request for LOD %d Data from Skeletal Mesh %ls was cancelled.", LODIndex, *SkeletalMesh->GetName()); } }; Context->Request.Reset(Context->OriginalLOD->StreamingBulkData.CreateStreamingRequest(EAsyncIOPriorityAndFlags::AIOP_High, &RequestCallback, nullptr) ); } })
```

<a id="sym-518369"></a>

## UnrealConversionUtils::LaunchLoadSkeletalMeshLODRenderDataTask::__anon465684c30302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2128 · function

```
UnrealConversionUtils::LaunchLoadSkeletalMeshLODRenderDataTask::__anon465684c30302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518369)

<a id="sym-518370"></a>

## UnrealConversionUtils::LaunchLoadSkeletalMeshLODRenderDataTask::__anon465684c30302::__anon465684c30402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2171 · function

```
UnrealConversionUtils::LaunchLoadSkeletalMeshLODRenderDataTask::__anon465684c30302::__anon465684c30402(bool bWasCancelled, IBulkDataIORequest* IORequest)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-518370)

<a id="sym-518371"></a>

## UnrealConversionUtils::FindSectionAtLOD

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2222 · function

```
int32 UnrealConversionUtils::FindSectionAtLOD(USkeletalMesh & SkeletalMesh,int32 BaseLODIndex,int32 BaseSectionIndex,int32 LODBias)
```

AST · строки 2222–2270

```
2224 Объявляет — const int32 TargetLODIndex = BaseLODIndex + LODBias;
2225 Если (TargetLODIndex < 0 || TargetLODIndex >= SkeletalMesh.GetLODNum())
2227   Возвращает INDEX_NONE
2230 Объявляет — const FSkeletalMeshRenderData* RenderData = SkeletalMesh.GetResourceForRendering();
2231 Если (!RenderData || !RenderData->LODRenderData.IsValidIndex(BaseLODIndex) || !RenderData->LODRenderData[BaseLODIndex].RenderSections.IsValidIndex(BaseSectionIndex))
2234   Возвращает INDEX_NONE
2237 Если (LODBias == 0)
2239   Возвращает BaseSectionIndex
2242 Объявляет — const FSkeletalMeshLODInfo* SourceLODInfo = SkeletalMesh.GetLODInfo(BaseLODIndex);
2243 Объявляет — const FSkeletalMeshLODInfo* TargetLODInfo = SkeletalMesh.GetLODInfo(BaseLODIndex + LODBias);
2244 Если (!SourceLODInfo || !TargetLODInfo)
2246   Возвращает INDEX_NONE
2249 Объявляет — const int32 SourceMaterialIndex = SourceLODInfo->LODMaterialMap.IsValidIndex(BaseSectionIndex) && SourceLODInfo->LODMaterialMap[BaseSectionIndex] != INDEX_NONE ? SourceLODInfo->LODMaterialMap[BaseSectionIndex] : RenderData->LODRenderData[BaseLODIndex].RenderSections[BaseSectionIndex].MaterialIndex;
2253 Объявляет — const FSkeletalMeshLODRenderData& TargetLODRenderData = RenderData->LODRenderData[TargetLODIndex];
2255 Объявляет — const int32 NumSections = TargetLODRenderData.RenderSections.Num();
2256 Цикл — for (int32 Index = 0; Index < NumSections; ++Index)
2258   Объявляет — const int32 MaterialIndex = TargetLODInfo->LODMaterialMap.IsValidIndex(Index) && TargetLODInfo->LODMaterialMap[Index] != INDEX_NONE ? TargetLODInfo->LODMaterialMap[Index] : TargetLODRenderData.RenderSections[Index].MaterialIndex;
2263   Если (MaterialIndex == SourceMaterialIndex)
2265     Возвращает Index
2269 Возвращает INDEX_NONE
```

<a id="sym-518372"></a>

## UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2272 · function

```
UE::Tasks::FTask UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData(USkeletalMesh * SkeletalMesh,int32 BaseLODIndex,int32 BaseSectionIndex,int32 LODBias,uint8 ConversionFlags,UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FMesh> Result)
```

AST · строки 2272–2327

```
2274 Вызывает MUTABLE_CPUPROFILER_SCOPE(ConvertSkeletalMeshFromRuntimeData)
2276 Если (!SkeletalMesh)
2278   Возвращает UE::Tasks::MakeCompletedTask<void>()
2281 Объявляет — const int32 LODIndex = BaseLODIndex + LODBias;
2282 Объявляет — const int32 SectionIndex = FindSectionAtLOD(*SkeletalMesh, BaseLODIndex, BaseSectionIndex, LODBias);
2283 Если (SectionIndex == INDEX_NONE)
2285   Возвращает UE::Tasks::MakeCompletedTask<void>()
2288 Объявляет — TSharedPtr<FMeshConversionContext> Context = MakeShared<FMeshConversionContext>();
2289 Записывает в Context->SkeletalMesh значение TStrongObjectPtr(SkeletalMesh)
2290 Записывает в Context->LODIndex значение LODIndex
2291 Записывает в Context->OriginalLOD значение &SkeletalMesh->GetResourceForRendering()->LODRenderData[Context->LODIndex]
2293 Объявляет — UE::Tasks::FTask SkeletalMeshLoadRenderDataTask = LaunchLoadSkeletalMeshLODRenderDataTask(Context);
2295 Возвращает UE::Tasks::Launch( TEXT("MutableRuntimeMeshConversionTask"), [Context, SectionIndex, ConversionFlags = (EMutableMeshConversionFlags)ConversionFlags, Result]() { MUTABLE_CPUPROFILER_SCOPE(MeshConversion); const int32 LODIndex = Context->LODIndex; USkeletalMesh *const SkeletalMesh = Context->SkeletalMesh.Get(); if (!Context->DataLOD) { if (Context->OriginalLOD->bStreamedDataInlined && !SkeletalMesh->NeedCPUData(LODIndex)) { UE_LOGF(LogMutable, Error, "Unable to read LOD %d Data from the CPU. Enable bAllowCPUAccess on the Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName()); } else if (Context->OriginalLOD->StreamingBulkData.CanLoadFromDisk()) { UE_LOGF(LogMutable, Error, "Unable to load LOD %d Data from Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName()); } else { UE_LOGF(LogMutable, Error, "Unable to load LOD %d for Skeletal Mesh %ls. Ensure SKM LOD settings are compatible with the LOD settings of the Customizable Object.", LODIndex, *SkeletalMesh->GetName()); } return; } ExtractSkeletalMeshSection(Context.Get(), SectionIndex, ConversionFlags, Result.Get()); }, UE::Tasks::Prerequisites(SkeletalMeshLoadRenderDataTask))
```

<a id="sym-518373"></a>

## UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData::__anon465684c30502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2297 · function

```
UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData::__anon465684c30502()
```

Лямбда AST · строки 2297–2325

```
2296 Захват лямбды — [Context, SectionIndex, ConversionFlags = (EMutableMeshConversionFlags)ConversionFlags, Result]
2298 Вызывает MUTABLE_CPUPROFILER_SCOPE(MeshConversion)
2300 Объявляет — const int32 LODIndex = Context->LODIndex;
2301 Объявляет — USkeletalMesh *const SkeletalMesh = Context->SkeletalMesh.Get();
2303 Если (!Context->DataLOD)
2305   Если (Context->OriginalLOD->bStreamedDataInlined && !SkeletalMesh->NeedCPUData(LODIndex))
2307     Вызывает UE_LOGF(LogMutable, Error, "Unable to read LOD %d Data from the CPU. Enable bAllowCPUAccess on the Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName())
2309   Иначе
2309     Если (Context->OriginalLOD->StreamingBulkData.CanLoadFromDisk())
2311       Вызывает UE_LOGF(LogMutable, Error, "Unable to load LOD %d Data from Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName())
2313     Иначе
2315       Вызывает UE_LOGF(LogMutable, Error, "Unable to load LOD %d for Skeletal Mesh %ls. Ensure SKM LOD settings are compatible with the LOD settings of the Customizable Object.", LODIndex, *SkeletalMesh->GetName())
2321   Завершает вызов без значения
2324 Вызывает ExtractSkeletalMeshSection(Context.Get(), SectionIndex, ConversionFlags, Result.Get())
```

<a id="sym-518374"></a>

## UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2329 · function

```
UE::Tasks::FTask UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData(USkeletalMesh * SkeletalMesh,int32 LODBegin,int32 LODEnd,int32 GeometryLODBegin,int32 GeometryLODEnd,uint8 ConversionFlags,UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FSkeletalMesh> Result)
```

AST · строки 2329–2452

```
2331 Вызывает MUTABLE_CPUPROFILER_SCOPE(ConvertSkeletalMeshFromRuntimeData_LODRange)
2333 Объявляет — using namespace UE::Mutable::Private;
2335 Вызывает check(Result)
2336 Если (!(SkeletalMesh && Result))
2338   Возвращает UE::Tasks::MakeCompletedTask<void>()
2341 Объявляет — UE::Tasks::FTask SkeletalMeshConvertTask = UE::Tasks::Launch(TEXT("SkeletalMeshConvertTask"), [ SkeletalMesh = TStrongObjectPtr(SkeletalMesh), LODBegin, LODEnd, GeometryLODBegin, GeometryLODEnd, ConversionFlags, Result ]() { Result->LODs.SetNum(LODEnd); for (int32 LODIndex = LODBegin; LODIndex < LODEnd; ++LODIndex) { if (!SkeletalMesh->GetResourceForRendering()->LODRenderData.IsValidIndex(LODIndex)) { continue; } TSharedPtr<FMeshConversionContext> Context = MakeShared<FMeshConversionContext>(); Context->SkeletalMesh = SkeletalMesh; Context->LODIndex = LODIndex; Context->OriginalLOD = &SkeletalMesh->GetResourceForRendering()->LODRenderData[Context->LODIndex]; UE::Tasks::FTask SkeletalMeshLoadRenderDataTask; if (LODIndex >= GeometryLODBegin && LODIndex < GeometryLODEnd) { SkeletalMeshLoadRenderDataTask = LaunchLoadSkeletalMeshLODRenderDataTask(Context); } else { SkeletalMeshLoadRenderDataTask = UE::Tasks::MakeCompletedTask<void>(); } UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("MutableRuntimeMeshLODConversionTask"), [ Result, Context, GeometryLODBegin, GeometryLODEnd, ConversionFlags = (EMutableMeshConversionFlags)ConversionFlags ]() { MUTABLE_CPUPROFILER_SCOPE(MeshConversion); const int32 LODIndex = Context->LODIndex; USkeletalMesh *const SkeletalMesh = Context->SkeletalMesh.Get(); int32 NumRenderSections = Context->OriginalLOD->RenderSections.Num(); if (LODIndex >= GeometryLODBegin && LODIndex < GeometryLODEnd) { if (!Context->DataLOD) { if (Context->OriginalLOD->bStreamedDataInlined && !SkeletalMesh->NeedCPUData(LODIndex)) { UE_LOGF(LogMutable, Error, "Unable to read LOD %d Data from the CPU. Enable bAllowCPUAccess on the Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName()); } else if (Context->OriginalLOD->StreamingBulkData.CanLoadFromDisk()) { UE_LOGF(LogMutable, Error, "Unable to read LOD %d Data from Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName()); } else { UE_LOGF(LogMutable, Error, "Unable to load LOD %d for Skeletal Mesh %ls. Ensure SKM LOD settings are compatible with the LOD settings of the Customizable Object.", LODIndex, *SkeletalMesh->GetName()); } return; } } TManagedPtr<FLOD> MutableLOD = MakeManaged<FLOD>(); MutableLOD->Meshes.SetNum(NumRenderSections); for (int32 SectionIndex = 0; SectionIndex < NumRenderSections; ++SectionIndex) //ParallelFor(NumRenderSections, //[ // Context, // ConversionFlags, // &MutableLOD //](int32 SectionIndex) { TManagedPtr<FMesh> MutableMesh = MakeManaged<FMesh>(); ExtractSkeletalMeshSection(Context.Get(), SectionIndex, ConversionFlags, MutableMesh.Get()); MutableLOD->Meshes[SectionIndex] = MutableMesh; } //); Result->LODs[LODIndex] = MutableLOD; }, UE::Tasks::Prerequisites(SkeletalMeshLoadRenderDataTask))); } });
2437 Объявляет — const TArray<FSkeletalMaterial>& Materials = SkeletalMesh->GetMaterials();
2439 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Materials.Num(); ++MaterialIndex)
2441   Объявляет — const FSkeletalMaterial& Material = Materials[MaterialIndex];
2443   Объявляет — TManagedPtr<UE::Mutable::Private::FMaterial> PassthroughMaterial = MakeManaged<UE::Mutable::Private::FMaterial>();
2444   Записывает в PassthroughMaterial->PassthroughObject значение TPassthroughObjectPtr<UMaterialInterface>(Material.MaterialInterface)
2446   Вызывает Result->MaterialSlotMaterials.Emplace(TInPlaceType<TManagedPtr<const UE::Mutable::Private::FMaterial>>{}, PassthroughMaterial)
2447   Вызывает Result->MaterialSlotNames.Add(Material.MaterialSlotName)
2448   Вызывает Result->MaterialSlotIds.Add(MaterialIndex)
2451 Возвращает SkeletalMeshConvertTask
```

<a id="sym-518375"></a>

## UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData::__anon465684c30602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2349 · function

```
UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData::__anon465684c30602()
```

Лямбда AST · строки 2349–2435

```
2342 Захват лямбды — [ SkeletalMesh = TStrongObjectPtr(SkeletalMesh), LODBegin, LODEnd, GeometryLODBegin, GeometryLODEnd, ConversionFlags, Result ]
2350 Вызывает Result->LODs.SetNum(LODEnd)
2351 Цикл — for (int32 LODIndex = LODBegin; LODIndex < LODEnd; ++LODIndex)
2353   Если (!SkeletalMesh->GetResourceForRendering()->LODRenderData.IsValidIndex(LODIndex))
2355     Переходит к следующей итерации — continue;
2358   Объявляет — TSharedPtr<FMeshConversionContext> Context = MakeShared<FMeshConversionContext>();
2359   Записывает в Context->SkeletalMesh значение SkeletalMesh
2360   Записывает в Context->LODIndex значение LODIndex
2361   Записывает в Context->OriginalLOD значение &SkeletalMesh->GetResourceForRendering()->LODRenderData[Context->LODIndex]
2363   Объявляет — UE::Tasks::FTask SkeletalMeshLoadRenderDataTask;
2364   Если (LODIndex >= GeometryLODBegin && LODIndex < GeometryLODEnd)
2366     Записывает в SkeletalMeshLoadRenderDataTask значение LaunchLoadSkeletalMeshLODRenderDataTask(Context)
2368   Иначе
2370     Записывает в SkeletalMeshLoadRenderDataTask значение UE::Tasks::MakeCompletedTask<void>()
2373   Вызывает UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("MutableRuntimeMeshLODConversionTask"), [ Result, Context, GeometryLODBegin, GeometryLODEnd, ConversionFlags = (EMutableMeshConversionFlags)ConversionFlags ]() { MUTABLE_CPUPROFILER_SCOPE(MeshConversion); const int32 LODIndex = Context->LODIndex; USkeletalMesh *const SkeletalMesh = Context->SkeletalMesh.Get(); int32 NumRenderSections = Context->OriginalLOD->RenderSections.Num(); if (LODIndex >= GeometryLODBegin && LODIndex < GeometryLODEnd) { if (!Context->DataLOD) { if (Context->OriginalLOD->bStreamedDataInlined && !SkeletalMesh->NeedCPUData(LODIndex)) { UE_LOGF(LogMutable, Error, "Unable to read LOD %d Data from the CPU. Enable bAllowCPUAccess on the Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName()); } else if (Context->OriginalLOD->StreamingBulkData.CanLoadFromDisk()) { UE_LOGF(LogMutable, Error, "Unable to read LOD %d Data from Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName()); } else { UE_LOGF(LogMutable, Error, "Unable to load LOD %d for Skeletal Mesh %ls. Ensure SKM LOD settings are compatible with the LOD settings of the Customizable Object.", LODIndex, *SkeletalMesh->GetName()); } return; } } TManagedPtr<FLOD> MutableLOD = MakeManaged<FLOD>(); MutableLOD->Meshes.SetNum(NumRenderSections); for (int32 SectionIndex = 0; SectionIndex < NumRenderSections; ++SectionIndex) //ParallelFor(NumRenderSections, //[ // Context, // ConversionFlags, // &MutableLOD //](int32 SectionIndex) { TManagedPtr<FMesh> MutableMesh = MakeManaged<FMesh>(); ExtractSkeletalMeshSection(Context.Get(), SectionIndex, ConversionFlags, MutableMesh.Get()); MutableLOD->Meshes[SectionIndex] = MutableMesh; } //); Result->LODs[LODIndex] = MutableLOD; }, UE::Tasks::Prerequisites(SkeletalMeshLoadRenderDataTask)))
```

<a id="sym-518376"></a>

## UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData::__anon465684c30602::__anon465684c30702

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2381 · function

```
UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData::__anon465684c30602::__anon465684c30702()
```

Лямбда AST · строки 2381–2432

```
2374 Захват лямбды — [ Result, Context, GeometryLODBegin, GeometryLODEnd, ConversionFlags = (EMutableMeshConversionFlags)ConversionFlags ]
2382 Вызывает MUTABLE_CPUPROFILER_SCOPE(MeshConversion)
2384 Объявляет — const int32 LODIndex = Context->LODIndex;
2385 Объявляет — USkeletalMesh *const SkeletalMesh = Context->SkeletalMesh.Get();
2387 Объявляет — int32 NumRenderSections = Context->OriginalLOD->RenderSections.Num();
2388 Если (LODIndex >= GeometryLODBegin && LODIndex < GeometryLODEnd)
2390   Если (!Context->DataLOD)
2392     Если (Context->OriginalLOD->bStreamedDataInlined && !SkeletalMesh->NeedCPUData(LODIndex))
2394       Вызывает UE_LOGF(LogMutable, Error, "Unable to read LOD %d Data from the CPU. Enable bAllowCPUAccess on the Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName())
2396     Иначе
2396       Если (Context->OriginalLOD->StreamingBulkData.CanLoadFromDisk())
2398         Вызывает UE_LOGF(LogMutable, Error, "Unable to read LOD %d Data from Skeletal Mesh %ls.", LODIndex, *SkeletalMesh->GetName())
2400       Иначе
2402         Вызывает UE_LOGF(LogMutable, Error, "Unable to load LOD %d for Skeletal Mesh %ls. Ensure SKM LOD settings are compatible with the LOD settings of the Customizable Object.", LODIndex, *SkeletalMesh->GetName())
2408     Завершает вызов без значения
2412 Объявляет — TManagedPtr<FLOD> MutableLOD = MakeManaged<FLOD>();
2414 Вызывает MutableLOD->Meshes.SetNum(NumRenderSections)
2416 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumRenderSections; ++SectionIndex) //ParallelFor(NumRenderSections, //[ // Context, // ConversionFlags, // &MutableLOD //](int32 SectionIndex)
2424   Объявляет — TManagedPtr<FMesh> MutableMesh = MakeManaged<FMesh>();
2425   Вызывает ExtractSkeletalMeshSection(Context.Get(), SectionIndex, ConversionFlags, MutableMesh.Get())
2427   Записывает в MutableLOD->Meshes[SectionIndex] значение MutableMesh
2431 Записывает в Result->LODs[LODIndex] значение MutableLOD
```

<a id="sym-518377"></a>

## UnrealConversionUtils::ClothVertexBuffers

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2454 · function

```
void UnrealConversionUtils::ClothVertexBuffers(FSkeletalMeshLODRenderData & LODResource,const UE::Mutable::Private::FMesh & MutableMesh,TOptional<TConstArrayView<int32>> RenderToMutableSectionIndexMap)
```

AST · строки 2454–2523

```
2459 Объявляет — const int32 NumSections = MutableMesh.ClothSections.Num();
2460 Вызывает check(MutableMesh.Surfaces.Num() == MutableMesh.ClothSections.Num())
2462 Объявляет — int32 DataSize = 0;
2463 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
2465   Обновляет DataSize операцией += с MutableMesh.ClothSections[SectionIndex].Data.Num()
2468 Если (DataSize)
2470   Объявляет — TArray<FMeshToMeshVertData> Data;
2471   Вызывает Data.Reserve(DataSize)
2473   Перебор — for (const UE::Mutable::Private::FCloth& Cloth : MutableMesh.ClothSections)
2475     Вызывает Data.Append(Cloth.Data)
2478   Объявляет — int32 NumRenderSections = LODResource.RenderSections.Num();
2480   Объявляет — TArray<FClothBufferIndexMapping> Mappings;
2481   Вызывает Mappings.SetNumZeroed(NumRenderSections)
2483   Вызывает check(!RenderToMutableSectionIndexMap || RenderToMutableSectionIndexMap->Num() == NumRenderSections)
2484   Объявляет — uint32 VertexOffset = 0;
2485   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumRenderSections; ++SectionIndex)
2487     Объявляет — int32 MutableSectionIndex = SectionIndex;
2488     Если (RenderToMutableSectionIndexMap)
2490       Записывает в MutableSectionIndex значение (*RenderToMutableSectionIndexMap)[SectionIndex]
2493     Если (MutableSectionIndex == INDEX_NONE)
2495       Переходит к следующей итерации — continue;
2498     Объявляет — const UE::Mutable::Private::FCloth& Cloth = MutableMesh.ClothSections[MutableSectionIndex];
2499     Объявляет — const uint32 BaseVertexIndex = LODResource.RenderSections[SectionIndex].BaseVertexIndex;
2501     Объявляет — FClothBufferIndexMapping& Mapping = Mappings[SectionIndex];
2503     Объявляет — const int32 NumClothVertices = Cloth.Data.Num();
2504     Если (Cloth.IsValid() && NumClothVertices)
2506       Записывает в Mapping.BaseVertexIndex значение BaseVertexIndex
2507       Записывает в Mapping.MappingOffset значение VertexOffset
2508       Записывает в Mapping.LODBiasStride значение VertexOffset
2510       Обновляет VertexOffset операцией += с NumClothVertices
2513       Объявляет — FSkelMeshRenderSection& RenderSection = LODResource.RenderSections[SectionIndex];
2514       Вызывает RenderSection.ClothMappingDataLODs.SetNum(1, EAllowShrinking::No)
2515       Вызывает RenderSection.ClothMappingDataLODs[0].SetNum(NumClothVertices, EAllowShrinking::No)
2516       Вызывает FMemory::Memcpy(&RenderSection.ClothMappingDataLODs[0][0], Cloth.Data.GetData(), NumClothVertices * sizeof(FMeshToMeshVertData))
2521   Вызывает LODResource.ClothVertexBuffer.Init(Data, Mappings)
```

<a id="sym-518378"></a>

## UnrealConversionUtils::PropagateBoneUsageFlagsThroughMeshPose

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2526 · function

```
void UnrealConversionUtils::PropagateBoneUsageFlagsThroughMeshPose(UE::Mutable::Private::FMesh & Mesh)
```

AST · строки 2526–2566

```
2528 Если (!Mesh.Skeleton)
2530   Завершает вызов без значения
2533 Объявляет — const int32 NumBonePoses = Mesh.BonePoses.Num();
2534 Вызывает check(NumBonePoses == Mesh.Skeleton->GetNumBones())
2536 Цикл — for (int32 PoseIndex = NumBonePoses - 1; PoseIndex >= 0; --PoseIndex)
2538   Объявляет — const UE::Mutable::Private::EBoneUsageFlags BoneUsageFlags = Mesh.BonePoses[PoseIndex].BoneUsageFlags;
2540   Объявляет — constexpr UE::Mutable::Private::EBoneUsageFlags FlagsToPropagate = UE::Mutable::Private::EBoneUsageFlags::Skinning | UE::Mutable::Private::EBoneUsageFlags::Physics | UE::Mutable::Private::EBoneUsageFlags::Deform;
2542   Если (EnumHasAnyFlags(BoneUsageFlags, FlagsToPropagate))
2544     Объявляет — const UE::Mutable::Private::EBoneUsageFlags ParentPropagationFlags = (EnumHasAnyFlags(BoneUsageFlags, UE::Mutable::Private::EBoneUsageFlags::Skinning) ? UE::Mutable::Private::EBoneUsageFlags::SkinningParent : UE::Mutable::Private::EBoneUsageFlags::None) | (EnumHasAnyFlags(BoneUsageFlags, UE::Mutable::Private::EBoneUsageFlags::Physics) ? UE::Mutable::Private::EBoneUsageFlags::PhysicsParent : UE::Mutable::Private::EBoneUsageFlags::None) | (EnumHasAnyFlags(BoneUsageFlags, UE::Mutable::Private::EBoneUsageFlags::Deform) ? UE::Mutable::Private::EBoneUsageFlags::DeformParent : UE::Mutable::Private::EBoneUsageFlags::None);
2552     Объявляет — int32 ParentPoseIndex = Mesh.Skeleton->BoneParents[PoseIndex];
2553     Цикл с условием — while (ParentPoseIndex != INDEX_NONE)
2555       Если (EnumHasAllFlags(Mesh.BonePoses[ParentPoseIndex].BoneUsageFlags, ParentPropagationFlags))
2557         Выходит из ближайшего цикла или switch — break;
2560       Вызывает EnumAddFlags(Mesh.BonePoses[ParentPoseIndex].BoneUsageFlags, ParentPropagationFlags)
2562       Записывает в ParentPoseIndex значение Mesh.Skeleton->BoneParents[ParentPoseIndex]
```

<a id="sym-518379"></a>

## UnrealConversionUtils::CreatePhysicsBodyForMesh

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2569 · function

```
UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FPhysicsBody> UnrealConversionUtils::CreatePhysicsBodyForMesh(const UPhysicsAsset & PhysicsAsset,const UE::Mutable::Private::FMesh & Mesh)
```

AST · строки 2569–2707

```
2571 Объявляет — const TArray<TObjectPtr<USkeletalBodySetup>>& BodySetups = PhysicsAsset.SkeletalBodySetups;
2572 Объявляет — const int32 NumBodySetups = BodySetups.Num();
2574 Объявляет — TArray<int32> ActiveBodySetups;
2575 Вызывает ActiveBodySetups.Reserve(NumBodySetups)
2577 Вызывает check(Mesh.Skeleton)
2579 Цикл — for (int32 BodyIndex = 0; BodyIndex < NumBodySetups; ++BodyIndex)
2581   Объявляет — const TObjectPtr<USkeletalBodySetup>& BodySetup = BodySetups[BodyIndex];
2582   Если (ensure(BodySetup))
2584     Объявляет — const int32 BoneIndex = Mesh.Skeleton->BoneNames.Find(BodySetup->BoneName);
2585     Если (BoneIndex != INDEX_NONE)
2587       Вызывает ActiveBodySetups.Add(BodyIndex)
2592 Если (ActiveBodySetups.IsEmpty())
2594   Возвращает nullptr
2597 Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FPhysicsBody> PhysicsBody = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FPhysicsBody>();
2600 Объявляет — const int32 NumActiveBodySetups = ActiveBodySetups.Num();
2601 Вызывает PhysicsBody->SetBodyCount(NumActiveBodySetups)
2603 Объявляет — auto GetKBodyElemFlags = [](const FKShapeElem& KElem) -> uint32 { uint8 ElemCollisionEnabled = static_cast<uint8>(KElem.GetCollisionEnabled()); uint32 Flags = static_cast<uint32>(ElemCollisionEnabled); Flags = Flags | (static_cast<uint32>(KElem.GetContributeToMass()) << 8); return Flags; };
2613 Цикл — for (int32 BodyIndex = 0; BodyIndex < NumActiveBodySetups; ++BodyIndex)
2615   Объявляет — const TObjectPtr<USkeletalBodySetup>& BodySetup = BodySetups[ActiveBodySetups[BodyIndex]];
2617   Вызывает PhysicsBody->SetBody(BodyIndex, BodySetup->BoneName)
2619   Объявляет — const int32 NumSpheres = BodySetup->AggGeom.SphereElems.Num();
2620   Вызывает PhysicsBody->SetSphereCount(BodyIndex, NumSpheres)
2622   Цикл — for (int32 I = 0; I < NumSpheres; ++I)
2624     Объявляет — const FKSphereElem& SphereElem = BodySetup->AggGeom.SphereElems[I];
2625     Вызывает PhysicsBody->SetSphere(BodyIndex, I, FVector3f(SphereElem.Center), SphereElem.Radius)
2627     Объявляет — const FString ElemName = SphereElem.GetName().ToString();
2628     Вызывает PhysicsBody->SetSphereName(BodyIndex, I, StringCast<ANSICHAR>(*ElemName).Get())
2629     Вызывает PhysicsBody->SetSphereFlags(BodyIndex, I, GetKBodyElemFlags(SphereElem))
2632   Объявляет — const int32 NumBoxes = BodySetup->AggGeom.BoxElems.Num();
2633   Вызывает PhysicsBody->SetBoxCount(BodyIndex, NumBoxes)
2635   Цикл — for (int32 I = 0; I < NumBoxes; ++I)
2637     Объявляет — const FKBoxElem& BoxElem = BodySetup->AggGeom.BoxElems[I];
2638     Вызывает PhysicsBody->SetBox(BodyIndex, I, FVector3f(BoxElem.Center), FQuat4f(BoxElem.Rotation.Quaternion()), FVector3f(BoxElem.X, BoxElem.Y, BoxElem.Z))
2643     Объявляет — const FString KElemName = BoxElem.GetName().ToString();
2644     Вызывает PhysicsBody->SetBoxName(BodyIndex, I, StringCast<ANSICHAR>(*KElemName).Get())
2645     Вызывает PhysicsBody->SetBoxFlags(BodyIndex, I, GetKBodyElemFlags(BoxElem))
2648   Объявляет — const int32 NumConvex = BodySetup->AggGeom.ConvexElems.Num();
2649   Вызывает PhysicsBody->SetConvexCount(BodyIndex, NumConvex)
2650   Цикл — for (int32 I = 0; I < NumConvex; ++I)
2652     Объявляет — const FKConvexElem& ConvexElem = BodySetup->AggGeom.ConvexElems[I];
2655     Объявляет — TArray<FVector3f> VertexData;
2656     Вызывает VertexData.SetNumUninitialized(ConvexElem.VertexData.Num())
2657     Цикл — for (int32 Elem = VertexData.Num() - 1; Elem >= 0; --Elem)
2659       Записывает в VertexData[Elem] значение FVector3f(ConvexElem.VertexData[Elem])
2662     Вызывает PhysicsBody->SetConvexMesh(BodyIndex, I, TArrayView<const FVector3f>(VertexData.GetData(), ConvexElem.VertexData.Num()), TArrayView<const int32>(ConvexElem.IndexData.GetData(), ConvexElem.IndexData.Num()))
2666     Вызывает PhysicsBody->SetConvexTransform(BodyIndex, I, FTransform3f(ConvexElem.GetTransform()))
2668     Объявляет — const FString KElemName = ConvexElem.GetName().ToString();
2669     Вызывает PhysicsBody->SetConvexName(BodyIndex, I, StringCast<ANSICHAR>(*KElemName).Get())
2670     Вызывает PhysicsBody->SetConvexFlags(BodyIndex, I, GetKBodyElemFlags(ConvexElem))
2673   Объявляет — const int32 NumSphyls = BodySetup->AggGeom.SphylElems.Num();
2674   Вызывает PhysicsBody->SetSphylCount(BodyIndex, NumSphyls)
2676   Цикл — for (int32 I = 0; I < NumSphyls; ++I)
2678     Объявляет — const FKSphylElem& SphylElem = BodySetup->AggGeom.SphylElems[I];
2679     Вызывает PhysicsBody->SetSphyl(BodyIndex, I, FVector3f(SphylElem.Center), FQuat4f(SphylElem.Rotation.Quaternion()), SphylElem.Radius, SphylElem.Length)
2684     Объявляет — const FString KElemName = SphylElem.GetName().ToString();
2685     Вызывает PhysicsBody->SetSphylName(BodyIndex, I, StringCast<ANSICHAR>(*KElemName).Get())
2686     Вызывает PhysicsBody->SetSphylFlags(BodyIndex, I, GetKBodyElemFlags(SphylElem))
2689   Объявляет — const int32 NumTaperedCapsules = BodySetup->AggGeom.TaperedCapsuleElems.Num();
2690   Вызывает PhysicsBody->SetTaperedCapsuleCount(BodyIndex, NumTaperedCapsules)
2692   Цикл — for (int32 I = 0; I < NumTaperedCapsules; ++I)
2694     Объявляет — const FKTaperedCapsuleElem& TaperedCapsuleElem = BodySetup->AggGeom.TaperedCapsuleElems[I];
2695     Вызывает PhysicsBody->SetTaperedCapsule(BodyIndex, I, FVector3f(TaperedCapsuleElem.Center), FQuat4f(TaperedCapsuleElem.Rotation.Quaternion()), TaperedCapsuleElem.Radius0, TaperedCapsuleElem.Radius1, TaperedCapsuleElem.Length)
2700     Объявляет — const FString KElemName = TaperedCapsuleElem.GetName().ToString();
2701     Вызывает PhysicsBody->SetTaperedCapsuleName(BodyIndex, I, StringCast<ANSICHAR>(*KElemName).Get())
2702     Вызывает PhysicsBody->SetTaperedCapsuleFlags(BodyIndex, I, GetKBodyElemFlags(TaperedCapsuleElem))
2706 Возвращает PhysicsBody
```

<a id="sym-518380"></a>

## UnrealConversionUtils::CreatePhysicsBodyForMesh::__anon465684c30802

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealConversionUtils.cpp, строка 2604 · function

```
uint32 UnrealConversionUtils::CreatePhysicsBodyForMesh::__anon465684c30802(const FKShapeElem& KElem)
```

Лямбда AST · строки 2604–2611

```
2603 Захват лямбды — []
2605 Объявляет — uint8 ElemCollisionEnabled = static_cast<uint8>(KElem.GetCollisionEnabled());
2607 Объявляет — uint32 Flags = static_cast<uint32>(ElemCollisionEnabled);
2608 Записывает в Flags значение Flags | (static_cast<uint32>(KElem.GetContributeToMass()) << 8)
2610 Возвращает Flags
```

<a id="sym-518381"></a>

## __anon4ab0f9c40111::ConvertTextureUnrealPlatformToMutable

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 31 · function

```
void __anon4ab0f9c40111::ConvertTextureUnrealPlatformToMutable(UE::Mutable::Private::FImage * OutResult,UTexture2D * Texture,uint8 MipmapsToSkip)
```

AST · строки 31–68

```
33 Вызывает check(Texture->GetPlatformData()->Mips[MipmapsToSkip].BulkData.IsBulkDataLoaded())
35 Объявляет — int32 LODs = 1;
36 Объявляет — int32 SizeX = Texture->GetSizeX() >> MipmapsToSkip;
37 Объявляет — int32 SizeY = Texture->GetSizeY() >> MipmapsToSkip;
38 Вызывает check(SizeX > 0 && SizeY > 0)
40 Объявляет — EPixelFormat Format = Texture->GetPlatformData()->PixelFormat;
41 Объявляет — UE::Mutable::Private::EImageFormat MutableFormat = UE::Mutable::Private::EImageFormat::None;
43 Выбор ветви — switch (Format)
45   Ветка EPixelFormat::PF_B8G8R8A8
45     Записывает в MutableFormat значение UE::Mutable::Private::EImageFormat::BGRA_UByte
45     Выходит из ближайшего цикла или switch — break;
48   Ветка EPixelFormat::PF_G8
48     Записывает в MutableFormat значение UE::Mutable::Private::EImageFormat::L_UByte
48     Выходит из ближайшего цикла или switch — break;
49   Ветка default
50     Выходит из ближайшего цикла или switch — break;
55 Объявляет — const void* pSource = Texture->GetPlatformData()->Mips[MipmapsToSkip].BulkData.LockReadOnly();
57 Если (pSource)
59   Вызывает OutResult->Init(SizeX, SizeY, LODs, MutableFormat, UE::Mutable::Private::EInitializationType::NotInitialized)
60   Вызывает FMemory::Memcpy(OutResult->GetLODData(0), pSource, OutResult->GetLODDataSize(0))
61   Вызывает Texture->GetPlatformData()->Mips[MipmapsToSkip].BulkData.Unlock()
63 Иначе
65   Вызывает check(false)
66   Вызывает OutResult->Init(SizeX, SizeY, LODs, MutableFormat, UE::Mutable::Private::EInitializationType::Black)
```

<a id="sym-518382"></a>

## GetMutablePixelFormat

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 72 · function

```
UE::Mutable::Private::EImageFormat GetMutablePixelFormat(EPixelFormat InTextureFormat)
```

AST · строки 72–96

```
74 Выбор ветви — switch (InTextureFormat)
76   Ветка PF_B8G8R8A8
76     Возвращает UE::Mutable::Private::EImageFormat::BGRA_UByte
77   Ветка PF_R8G8B8A8
77     Возвращает UE::Mutable::Private::EImageFormat::RGBA_UByte
78   Ветка PF_DXT1
78     Возвращает UE::Mutable::Private::EImageFormat::BC1
79   Ветка PF_DXT3
79     Возвращает UE::Mutable::Private::EImageFormat::BC2
80   Ветка PF_DXT5
80     Возвращает UE::Mutable::Private::EImageFormat::BC3
81   Ветка PF_BC4
81     Возвращает UE::Mutable::Private::EImageFormat::BC4
82   Ветка PF_BC5
82     Возвращает UE::Mutable::Private::EImageFormat::BC5
83   Ветка PF_G8
83     Возвращает UE::Mutable::Private::EImageFormat::L_UByte
84   Ветка PF_ASTC_4x4
84     Возвращает UE::Mutable::Private::EImageFormat::ASTC_4x4_RGBA_LDR
85   Ветка PF_ASTC_4x4_NORM_RG
85     Возвращает UE::Mutable::Private::EImageFormat::ASTC_4x4_RG_LDR
86   Ветка PF_ASTC_6x6
86     Возвращает UE::Mutable::Private::EImageFormat::ASTC_6x6_RGBA_LDR
87   Ветка PF_ASTC_6x6_NORM_RG
87     Возвращает UE::Mutable::Private::EImageFormat::ASTC_6x6_RG_LDR
88   Ветка PF_ASTC_8x8
88     Возвращает UE::Mutable::Private::EImageFormat::ASTC_8x8_RGBA_LDR
89   Ветка PF_ASTC_8x8_NORM_RG
89     Возвращает UE::Mutable::Private::EImageFormat::ASTC_8x8_RG_LDR
90   Ветка PF_ASTC_10x10
90     Возвращает UE::Mutable::Private::EImageFormat::ASTC_10x10_RGBA_LDR
91   Ветка PF_ASTC_10x10_NORM_RG
91     Возвращает UE::Mutable::Private::EImageFormat::ASTC_10x10_RG_LDR
92   Ветка PF_ASTC_12x12
92     Возвращает UE::Mutable::Private::EImageFormat::ASTC_12x12_RGBA_LDR
93   Ветка PF_ASTC_12x12_NORM_RG
93     Возвращает UE::Mutable::Private::EImageFormat::ASTC_12x12_RG_LDR
94   Ветка default
94     Возвращает UE::Mutable::Private::EImageFormat::None
```

<a id="sym-518383"></a>

## UnrealMutableImageProviderInteranl::CheckBulkSizesAreValid

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 101 · function

```
bool UnrealMutableImageProviderInteranl::CheckBulkSizesAreValid(TNotNull<UTexture2D * > Texture,TNotNull<UE::Mutable::Private::FImage * > Image,int32 TextureMipIndexBegin,int32 TextureMipIndexEnd)
```

AST · строки 101–123

```
103 Объявляет — int32 TextureNumMips = TextureMipIndexEnd - TextureMipIndexBegin;
105 Если (TextureNumMips != Image->DataStorage.GetNumLODs())
107   Возвращает false
110 Цикл — for (int32 TextureMipIndex = TextureMipIndexBegin; TextureMipIndex < TextureMipIndexEnd; ++TextureMipIndex)
112   Объявляет — FByteBulkData& BulkData = Texture->GetPlatformData()->Mips[TextureMipIndex].BulkData;
113   Объявляет — int32 BulkDataSize = BulkData.GetBulkDataSize();
114   Объявляет — int32 ImageDataSize = Image->DataStorage.GetLOD(TextureMipIndex - TextureMipIndexBegin).Num();
116   Если (BulkDataSize < ImageDataSize)
118     Возвращает false
122 Возвращает true
```

<a id="sym-518384"></a>

## FUnrealMutableResourceProvider::GetImageAsync

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 127 · function

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetImageAsync(UTexture * Texture,uint8 MipmapsToSkip,bool bLoadMipTail,TFunction<void (UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage>)> & ResultCallback)
```

AST с фрагментами · строки 127–284

```
129 Объявляет — using namespace UnrealMutableImageProviderInteranl;
132 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableImageProvider::GetImageAsync)
135 Объявляет — EPixelFormat Format = EPixelFormat::PF_Unknown;
137 Объявляет — UE::Mutable::Private::EImageFormat MutImageFormat = UE::Mutable::Private::EImageFormat::None;
138 Объявляет — int32 MutImageDataSize = 0;
140 Объявляет — auto TrivialReturn = []() -> TTuple<UE::Tasks::FTask, TFunction<void()>> { return MakeTuple(UE::Tasks::MakeCompletedTask<void>(), []() -> void {}); };
145 Если (!Texture)
147   Вызывает UE_LOGF(LogMutable, Warning, "Invalid Image Parameter. Nullptr")
148   Вызывает ResultCallback(CreateDummy())
149   Возвращает Invoke(TrivialReturn)
152 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
153 Если (!Texture2D)
155   Вызывает UE_LOGF(LogMutable, Warning, "Invalid Image Parameter [%ls]. Is not a UTexture2D.", *Texture->GetName())
156   Вызывает ResultCallback(CreateDummy())
157   Возвращает Invoke(TrivialReturn)
160 Ветка препроцессора — #if WITH_EDITOR
161   Объявляет — FTextureSource Source = Texture->Source.CopyTornOff();
163   Объявляет — const int32 MipIndex = FMath::Min(static_cast<int32>(MipmapsToSkip), Source.GetNumMips() - 1);
164   Вызывает check(MipIndex >= 0)
167   Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> Image = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>();
169   Объявляет — FMutableSourceTextureData TextureData(*Texture2D);
170   Объявляет — EUnrealToMutableConversionError Error = ConvertTextureUnrealSourceToMutable(Image.Get(), TextureData, MipIndex, bLoadMipTail);
171   Если (Error != EUnrealToMutableConversionError::Success)
175     Вызывает UE_LOGF(LogMutable, Warning, "Failed to load some source texture data for image [%ls]. Some materials may look corrupted.", *Texture->GetName())
178   Вызывает ResultCallback(Image)
179   Возвращает Invoke(TrivialReturn)
180   Ветка препроцессора — #else
187     Записывает в Format значение Texture2D->GetPlatformData()->PixelFormat
188     Записывает в MutImageFormat значение GetMutablePixelFormat(Format)
191     Если (MutImageFormat == UE::Mutable::Private::EImageFormat::None)
193       Вызывает UE_LOGF(LogMutable, Warning, "Failed to get Image Parameter [%ls]. Unexpected image format. EImageFormat [%ls].", *Texture2D->GetName(), GetPixelFormatString(Format))
194       Вызывает ResultCallback(CreateDummy())
195       Возвращает Invoke(TrivialReturn)
198     Объявляет — const int32 TextureNumMips = Texture2D->GetPlatformData()->Mips.Num();
200     Объявляет — int32 TextureMipIndexBegin = MipmapsToSkip < TextureNumMips ? MipmapsToSkip : TextureNumMips - 1;
201     Вызывает check(TextureMipIndexBegin >= 0)
203     Объявляет — int32 NumMipsToLoad = bLoadMipTail ? TextureMipIndexBegin - TextureNumMips : 1;
204     Объявляет — int32 LastMipToLoad = bLoadMipTail ? TextureNumMips - 1 : TextureMipIndexBegin;
207     Цикл — for (; LastMipToLoad > 0; --LastMipToLoad)
209       Если (Texture2D->GetPlatformData()->Mips[LastMipToLoad].BulkData.CanLoadFromDisk())
211         Выходит из ближайшего цикла или switch — break;
215     Записывает в TextureMipIndexBegin значение FMath::Min(LastMipToLoad, TextureMipIndexBegin)
216     Объявляет — int32 TextureMipIndexEnd = LastMipToLoad + 1;
218     Объявляет — int32 SizeX = FMath::Max(Texture2D->GetSizeX() >> TextureMipIndexBegin, 1);
219     Объявляет — int32 SizeY = FMath::Max(Texture2D->GetSizeY() >> TextureMipIndexBegin, 1);
221     Объявляет — int32 NumImageLODs = TextureMipIndexEnd - TextureMipIndexBegin;
222     Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> Image = MakeManaged<UE::Mutable::Private::FImage>(SizeX, SizeY, NumImageLODs, MutImageFormat, UE::Mutable::Private::EInitializationType::NotInitialized);
224     Если (!CheckBulkSizesAreValid(Texture2D, Image.Get(), TextureMipIndexBegin, TextureMipIndexEnd))
226       Вызывает UE_LOGF(LogMutable, Warning, "Failed to get Image Parameter [%ls]. Bulk data does not match expected image data sizes.", *Texture2D->GetName())
227       Вызывает ResultCallback(CreateDummy())
229       Возвращает Invoke(TrivialReturn)
232     Объявляет — const int32 BatchCount = TextureMipIndexEnd - TextureMipIndexBegin;
233     Объявляет — FBulkDataBatchRequest::FBatchBuilder Batch = FBulkDataBatchRequest::NewBatch(BatchCount);
235     Цикл — for (int32 TextureMipIndex = TextureMipIndexBegin; TextureMipIndex < TextureMipIndexEnd; ++TextureMipIndex)
237       Объявляет — FByteBulkData& BulkData = Texture2D->GetPlatformData()->Mips[TextureMipIndex].BulkData;
238       Объявляет — int32 BulkDataSize = BulkData.GetBulkDataSize();
239       Если (BulkDataSize > 0)
241         Объявляет — TArrayView<uint8> ImageDataView = Image->DataStorage.GetLOD(TextureMipIndex - TextureMipIndexBegin);
244         Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG(FName(Texture->GetPathName()))
245         Объявляет — FIoBuffer Dst(FIoBuffer::Wrap, ImageDataView.GetData(), ImageDataView.Num());
246         Вызывает Batch.Read(BulkData, 0, ImageDataView.Num(), AIOP_High | AIOP_FLAG_DONTCACHE, Dst)
250     Объявляет — UE::Tasks::FTaskEvent RequestCompletionEvent(TEXT("Mutable_ImageParamRequestCompletionEvent"));
251     Объявляет — TSharedPtr<FBulkDataBatchRequest> ResultBulkDataRequest = MakeShared<FBulkDataBatchRequest>();
252     Вызывает Batch.Issue( [ Image, RequestCompletionEvent, ResultCallback // captured by copy ](FBulkDataBatchRequest::EStatus Status) mutable { ON_SCOPE_EXIT { RequestCompletionEvent.Trigger(); }; // Should we do someting different than returning a dummy image if cancelled? if (Status == FBulkDataRequest::EStatus::Cancelled) { UE_LOGF(LogMutable, Warning, "Failed to get external image. Cancelled Bulk Data Request"); ResultCallback(CreateDummy()); return; } if (Status != FBulkDataRequest::EStatus::Ok) { UE_LOGF(LogMutable, Warning, "Failed to get external image parameter."); ResultCallback(CreateDummy()); return; } ResultCallback(Image); }, *ResultBulkDataRequest)
282     Возвращает MakeTuple(RequestCompletionEvent, [BulkDataRequest = MoveTemp(ResultBulkDataRequest)](){})
```

<a id="sym-518385"></a>

## FUnrealMutableResourceProvider::GetImageAsync::__anon4ab0f9c40202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 141 · function

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetImageAsync::__anon4ab0f9c40202()
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — []
142 Возвращает MakeTuple(UE::Tasks::MakeCompletedTask<void>(), []() -> void {})
```

<a id="sym-518386"></a>

## FUnrealMutableResourceProvider::GetImageAsync::__anon4ab0f9c40202::__anon4ab0f9c40302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 142 · function

```
void FUnrealMutableResourceProvider::GetImageAsync::__anon4ab0f9c40202::__anon4ab0f9c40302()
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — []
142 Пустое тело функции.
```

<a id="sym-518387"></a>

## FUnrealMutableResourceProvider::GetImageAsync::__anon4ab0f9c40402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 258 · function

```
FUnrealMutableResourceProvider::GetImageAsync::__anon4ab0f9c40402(FBulkDataBatchRequest::EStatus Status)
```

Лямбда AST с фрагментами · строки 258–280

```
253 Захват лямбды — [ Image, RequestCompletionEvent, ResultCallback // captured by copy ]
259 Операция — ON_SCOPE_EXIT { RequestCompletionEvent.Trigger(); }
265 Если (Status == FBulkDataRequest::EStatus::Cancelled)
267   Вызывает UE_LOGF(LogMutable, Warning, "Failed to get external image. Cancelled Bulk Data Request")
268   Вызывает ResultCallback(CreateDummy())
269   Завершает вызов без значения
272 Если (Status != FBulkDataRequest::EStatus::Ok)
274   Вызывает UE_LOGF(LogMutable, Warning, "Failed to get external image parameter.")
275   Вызывает ResultCallback(CreateDummy())
276   Завершает вызов без значения
279 Вызывает ResultCallback(Image)
```

<a id="sym-518388"></a>

## FUnrealMutableResourceProvider::GetImageAsync::__anon4ab0f9c40502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 282 · function

```
FUnrealMutableResourceProvider::GetImageAsync::__anon4ab0f9c40502()
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [BulkDataRequest = MoveTemp(ResultBulkDataRequest)]
282 Пустое тело функции.
```

<a id="sym-518389"></a>

## FUnrealMutableResourceProvider::GetReferencedImageAsync

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 288 · function

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetReferencedImageAsync(int32 Id,uint8 MipmapsToSkip,TFunction<void (UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage>)> & ResultCallback)
```

AST · строки 288–356

```
291 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableImageProvider::GetReferencedImageAsync)
293 Объявляет — auto TrivialReturn = []() -> TTuple<UE::Tasks::FTask, TFunction<void()>> { return MakeTuple(UE::Tasks::MakeCompletedTask<void>(), []() -> void {}); };
298 Ветка препроцессора — #if WITH_EDITOR
299   Объявляет — FScopeLock Lock(&RuntimeReferencedLock);
301   Если (!Images.IsValidIndex(Id))
305     Вызывает UE_LOGF(LogMutable, Warning, "Failed to load Referenced Image [%i]. Invalid id.", Id)
306     Вызывает ResultCallback(CreateDummy())
307     Возвращает Invoke(TrivialReturn)
310   Объявляет — UTexture* Texture = Images[Id].Get();
311   Если (!Texture)
313     Вызывает UE_LOGF(LogMutable, Warning, "Invalid Referenced Image [%i]. Nullptr.", Id)
314     Вызывает ResultCallback(CreateDummy())
315     Возвращает Invoke(TrivialReturn)
318   Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
319   Если (!Texture2D)
321     Вызывает UE_LOGF(LogMutable, Warning, "Invalid Referenced Image [%i, %ls]. Is not a UTexture2D.", Id, *Texture->GetName())
322     Вызывает ResultCallback(CreateDummy())
323     Возвращает Invoke(TrivialReturn)
326   Объявляет — const int32 MipIndex = FMath::Min(static_cast<int32>(MipmapsToSkip), Texture2D->Source.CopyTornOff().GetNumMips() - 1);
327   Вызывает check(MipIndex >= 0)
329   Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> Image = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>();
331   Объявляет — FMutableSourceTextureData Tex(*Texture2D);
333   Объявляет — constexpr bool bLoadMipTail = false;
334   Объявляет — EUnrealToMutableConversionError Error = ConvertTextureUnrealSourceToMutable(Image.Get(), Tex, MipIndex, bLoadMipTail);
335   Если (Error != EUnrealToMutableConversionError::Success)
339     Вызывает UE_LOGF(LogMutable, Warning, "Failed to load some source texture data for Referenced Image [%i, %ls]. Some textures may be corrupted.", Id, *Texture->GetName())
341     Вызывает ResultCallback(CreateDummy())
342     Возвращает Invoke(TrivialReturn)
345   Вызывает ResultCallback(Image)
346   Возвращает Invoke(TrivialReturn)
347   Ветка препроцессора — #else // WITH_EDITOR
350     Вызывает UE_LOGF(LogMutable, Warning, "Failed to get Reference Image. Only supported in editor.")
352     Вызывает ResultCallback(CreateDummy())
353     Возвращает Invoke(TrivialReturn)
```

<a id="sym-518390"></a>

## FUnrealMutableResourceProvider::GetReferencedImageAsync::__anon4ab0f9c40602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 294 · function

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetReferencedImageAsync::__anon4ab0f9c40602()
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — []
295 Возвращает MakeTuple(UE::Tasks::MakeCompletedTask<void>(), []() -> void {})
```

<a id="sym-518391"></a>

## FUnrealMutableResourceProvider::GetReferencedImageAsync::__anon4ab0f9c40602::__anon4ab0f9c40702

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 295 · function

```
void FUnrealMutableResourceProvider::GetReferencedImageAsync::__anon4ab0f9c40602::__anon4ab0f9c40702()
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Пустое тело функции.
```

<a id="sym-518392"></a>

## FUnrealMutableResourceProvider::GetImageDesc

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 360 · function

```
UE::Mutable::Private::FExtendedImageDesc FUnrealMutableResourceProvider::GetImageDesc(UTexture * Texture)
```

AST · строки 360–418

```
362 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableImageProvider::GetImageDesc)
364 Если (!Texture)
366   Возвращает CreateDummyDesc()
369 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
370 Если (!Texture2D)
372   Возвращает CreateDummyDesc()
375 Ветка препроцессора — #if WITH_EDITOR
376   Объявляет — const FTextureSource& Source = Texture->Source.CopyTornOff();
378   Объявляет — const UE::Mutable::Private::FImageSize ImageSize = UE::Mutable::Private::FImageSize(Source.GetSizeX(), Source.GetSizeY());
379   Объявляет — const uint8 LODs = 1;
381   Возвращает UE::Mutable::Private::FExtendedImageDesc { UE::Mutable::Private::FImageDesc { ImageSize, UE::Mutable::Private::EImageFormat::None, UE::Mutable::Private::EImageFormat::None, LODs }, 0 }
382   Ветка препроцессора — #else
383     Объявляет — UE::Mutable::Private::FExtendedImageDesc Result;
389     Объявляет — const int32 TextureToLoadNumMips = Texture2D->GetPlatformData()->Mips.Num();
391     Объявляет — int32 FirstLODAvailable = 0;
392     Цикл — for (; FirstLODAvailable < TextureToLoadNumMips; ++FirstLODAvailable)
394       Если (Texture2D->GetPlatformData()->Mips[FirstLODAvailable].BulkData.DoesExist())
396         Выходит из ближайшего цикла или switch — break;
401     Объявляет — const EPixelFormat Format = Texture2D->GetPlatformData()->PixelFormat;
402     Объявляет — const UE::Mutable::Private::EImageFormat MutableFormat = GetMutablePixelFormat(Format);
405     Если (MutableFormat == UE::Mutable::Private::EImageFormat::None)
407       Вызывает UE_LOGF(LogMutable, Warning, "Failed to get Image Parameter descriptor. Unexpected image format. EImageFormat [%ls].", GetPixelFormatString(Format))
408       Возвращает CreateDummyDesc()
411     Объявляет — const UE::Mutable::Private::FImageDesc ImageDesc = UE::Mutable::Private::FImageDesc { UE::Mutable::Private::FImageSize(Texture2D->GetSizeX(), Texture2D->GetSizeY()), MutableFormat, UE::Mutable::Private::EImageFormat::None, 1 };
414     Записывает в Result значение UE::Mutable::Private::FExtendedImageDesc { ImageDesc, (uint8)FirstLODAvailable }
416     Возвращает Result
```

<a id="sym-518393"></a>

## FUnrealMutableResourceProvider::GetMeshAsync

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 421 · function

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetMeshAsync(USkeletalMesh * SkeletalMesh,int32 BaseLODIndex,int32 BaseSectionIndex,int32 LODBias,uint8 ConversionFlags,TFunction<void (UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FMesh>)> & ResultCallback)
```

AST · строки 421–455

```
424 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableImageProvider::GetMeshAsync)
426 Объявляет — auto TrivialReturn = []() -> TTuple<UE::Tasks::FTask, TFunction<void()>> { return MakeTuple(UE::Tasks::MakeCompletedTask<void>(), []() -> void {}); };
431 Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FMesh> Result = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FMesh>();
433 Если (!SkeletalMesh)
435   Вызывает ResultCallback(Result)
436   Возвращает Invoke(TrivialReturn)
439 Объявляет — UE::Tasks::FTask ConversionTask = UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData(SkeletalMesh, BaseLODIndex, BaseSectionIndex, LODBias, ConversionFlags, Result);
441 Возвращает MakeTuple( // Some post-game conversion stuff can happen here in a worker thread UE::Tasks::Launch(TEXT("MutableMeshParameterLoadPostGame"), [ResultCallback, Result]() { ResultCallback(Result); }, ConversionTask), // Cleanup code that will be called after the result is received in calling code. []() { } )
```

<a id="sym-518394"></a>

## FUnrealMutableResourceProvider::GetMeshAsync::__anon4ab0f9c40802

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 427 · function

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetMeshAsync::__anon4ab0f9c40802()
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — []
428 Возвращает MakeTuple(UE::Tasks::MakeCompletedTask<void>(), []() -> void {})
```

<a id="sym-518395"></a>

## FUnrealMutableResourceProvider::GetMeshAsync::__anon4ab0f9c40802::__anon4ab0f9c40902

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 428 · function

```
void FUnrealMutableResourceProvider::GetMeshAsync::__anon4ab0f9c40802::__anon4ab0f9c40902()
```

Лямбда AST · строки 428–428

```
428 Захват лямбды — []
428 Пустое тело функции.
```

<a id="sym-518396"></a>

## FUnrealMutableResourceProvider::GetMeshAsync::__anon4ab0f9c40a02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 445 · function

```
FUnrealMutableResourceProvider::GetMeshAsync::__anon4ab0f9c40a02()
```

Лямбда AST · строки 445–447

```
444 Захват лямбды — [ResultCallback, Result]
446 Вызывает ResultCallback(Result)
```

<a id="sym-518397"></a>

## FUnrealMutableResourceProvider::GetMeshAsync::__anon4ab0f9c40b02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 452 · function

```
FUnrealMutableResourceProvider::GetMeshAsync::__anon4ab0f9c40b02()
```

Лямбда AST · строки 452–453

```
451 Захват лямбды — []
452 Пустое тело функции.
```

<a id="sym-518398"></a>

## FUnrealMutableResourceProvider::GetSkeletalMeshAsync

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 458 · function

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetSkeletalMeshAsync(USkeletalMesh * SkeletalMesh,int32 LODBegin,int32 LODEnd,int32 GeometryLODBegin,int32 GeometryLODEnd,uint8 ConversionFlags,TFunction<void (UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FSkeletalMesh>)> & ResultCallback)
```

AST · строки 458–498

```
461 Объявляет — using namespace UE::Mutable::Private;
464 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableImageProvider::GetSkeletalMeshAsync)
466 Объявляет — auto TrivialReturn = []() -> TTuple<UE::Tasks::FTask, TFunction<void()>> { return MakeTuple(UE::Tasks::MakeCompletedTask<void>(), []() -> void {}); };
471 Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FSkeletalMesh> Result = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FSkeletalMesh>();
474 Если (!SkeletalMesh)
476   Вызывает ResultCallback(Result)
477   Возвращает Invoke(TrivialReturn)
480 Объявляет — UE::Tasks::FTask SkeletalMeshTask = UnrealConversionUtils::ConvertSkeletalMeshFromRuntimeData( SkeletalMesh, LODBegin, LODEnd, GeometryLODBegin, GeometryLODEnd, ConversionFlags, Result);
483 Возвращает MakeTuple( // Some post-game conversion stuff can happen here in a worker thread UE::Tasks::Launch(TEXT("MutableMeshParameterLoadPostGame"), [ ResultCallback, Result ]() { ResultCallback(Result); }, UE::Tasks::Prerequisites(SkeletalMeshTask)), // Cleanup code that will be called after the result is received in calling code. [](){} )
```

<a id="sym-518399"></a>

## FUnrealMutableResourceProvider::GetSkeletalMeshAsync::__anon4ab0f9c40c02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 467 · function

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> FUnrealMutableResourceProvider::GetSkeletalMeshAsync::__anon4ab0f9c40c02()
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — []
468 Возвращает MakeTuple(UE::Tasks::MakeCompletedTask<void>(), []() -> void {})
```

<a id="sym-518400"></a>

## FUnrealMutableResourceProvider::GetSkeletalMeshAsync::__anon4ab0f9c40c02::__anon4ab0f9c40d02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 468 · function

```
void FUnrealMutableResourceProvider::GetSkeletalMeshAsync::__anon4ab0f9c40c02::__anon4ab0f9c40d02()
```

Лямбда AST · строки 468–468

```
468 Захват лямбды — []
468 Пустое тело функции.
```

<a id="sym-518401"></a>

## FUnrealMutableResourceProvider::GetSkeletalMeshAsync::__anon4ab0f9c40e02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 490 · function

```
FUnrealMutableResourceProvider::GetSkeletalMeshAsync::__anon4ab0f9c40e02()
```

Лямбда AST · строки 490–492

```
486 Захват лямбды — [ ResultCallback, Result ]
491 Вызывает ResultCallback(Result)
```

<a id="sym-518402"></a>

## FUnrealMutableResourceProvider::GetSkeletalMeshAsync::__anon4ab0f9c40f02

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 496 · function

```
FUnrealMutableResourceProvider::GetSkeletalMeshAsync::__anon4ab0f9c40f02()
```

Лямбда AST · строки 496–496

```
496 Захват лямбды — []
496 Пустое тело функции.
```

<a id="sym-518403"></a>

## FUnrealMutableResourceProvider::CacheRuntimeReferencedImages

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 501 · function

```
void FUnrealMutableResourceProvider::CacheRuntimeReferencedImages(const TArray<TSoftObjectPtr<UTexture2D>> & RuntimeReferencedTextures)
```

AST · строки 501–527

```
503 Вызывает check(IsInGameThread())
505 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableImageProvider::CacheRuntimeReferencedImages)
507 Объявляет — FScopeLock Lock(&RuntimeReferencedLock);
509 Вызывает Images.Reset()
510 Перебор — for (const TSoftObjectPtr<UTexture2D>& RuntimeReferencedTexture : RuntimeReferencedTextures)
512   Объявляет — UTexture2D* Texture = RuntimeReferencedTexture.Get();
513   Если (!Texture)
515     Вызывает UE_LOGF(LogMutable, Warning, "Runtime Referenced Texture [%ls] was not async loaded. Forcing load sync.", *RuntimeReferencedTexture->GetPathName())
517     Записывает в Texture значение UE::Mutable::Private::LoadObject(RuntimeReferencedTexture)
518     Если (!Texture)
520       Вызывает UE_LOGF(LogMutable, Warning, "Failed to force load sync [%ls].", *RuntimeReferencedTexture->GetPathName())
521       Переходит к следующей итерации — continue;
525   Вызывает Images.Add(TStrongObjectPtr(Texture))
```

<a id="sym-518404"></a>

## FUnrealMutableResourceProvider::CreateDummy

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 531 · function

```
UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> FUnrealMutableResourceProvider::CreateDummy()
```

AST · строки 531–564

```
534 Объявляет — const int32 Size = DUMMY_IMAGE_DESC.m_size[0];
535 Объявляет — const int32 CheckerSize = 4;
536 Объявляет — constexpr int32 CheckerTileCount = 2;
538 Ветка препроцессора — #if !UE_BUILD_SHIPPING
539   Объявляет — uint8 Colors[CheckerTileCount][4] = {{255, 255, 0, 255}, {0, 0, 255, 255}};
540   Ветка препроцессора — #else
541     Объявляет — uint8 Colors[CheckerTileCount][4] = {{255, 255, 0, 0}, {0, 0, 255, 0}};
544 Объявляет — UE::Mutable::Private::TManagedPtr<UE::Mutable::Private::FImage> pResult = UE::Mutable::Private::MakeManaged<UE::Mutable::Private::FImage>(Size, Size, DUMMY_IMAGE_DESC.m_lods, DUMMY_IMAGE_DESC.m_format, UE::Mutable::Private::EInitializationType::NotInitialized);
547 Вызывает check(pResult->GetLODCount() == 1)
548 Вызывает check(pResult->GetFormat() == UE::Mutable::Private::EImageFormat::RGBA_UByte || pResult->GetFormat() == UE::Mutable::Private::EImageFormat::BGRA_UByte)
549 Объявляет — uint8* pData = pResult->GetLODData(0);
550 Цикл — for (int32 X = 0; X < Size; ++X)
552   Цикл — for (int32 Y = 0; Y < Size; ++Y)
554     Объявляет — int32 CheckerIndex = ((X / CheckerSize) + (Y / CheckerSize)) % CheckerTileCount;
555     Записывает в pData[0] значение Colors[CheckerIndex][0]
556     Записывает в pData[1] значение Colors[CheckerIndex][1]
557     Записывает в pData[2] значение Colors[CheckerIndex][2]
558     Записывает в pData[3] значение Colors[CheckerIndex][3]
559     Обновляет pData операцией += с 4
563 Возвращает pResult
```

<a id="sym-518405"></a>

## FUnrealMutableResourceProvider::CreateDummyDesc

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableImageProvider.cpp, строка 567 · function

```
UE::Mutable::Private::FExtendedImageDesc FUnrealMutableResourceProvider::CreateDummyDesc()
```

AST · строки 567–570

```
569 Возвращает UE::Mutable::Private::FExtendedImageDesc{ {DUMMY_IMAGE_DESC}, 0 }
```

<a id="sym-518406"></a>

## UnrealMutableOutputStream::UnrealMutableOutputStream

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 28 · function

```
UnrealMutableOutputStream::UnrealMutableOutputStream(FArchive & ar)
```

AST · строки 28–31

```
29 Инициализирует — : m_ar(ar)
30 Пустое тело функции.
```

<a id="sym-518407"></a>

## UnrealMutableOutputStream::Write

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 34 · function

```
void UnrealMutableOutputStream::Write(const void * pData,uint64 size)
```

AST · строки 34–38

```
37 Вызывает m_ar.Serialize(const_cast<void*>(pData), size)
```

<a id="sym-518408"></a>

## FUnrealMutableInputStream::FUnrealMutableInputStream

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 43 · function

```
FUnrealMutableInputStream::FUnrealMutableInputStream(FArchive & ar)
```

AST · строки 43–46

```
44 Инициализирует — : m_ar(ar)
45 Пустое тело функции.
```

<a id="sym-518409"></a>

## FUnrealMutableInputStream::Read

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 49 · function

```
void FUnrealMutableInputStream::Read(void * pData,uint64 size)
```

Передаёт управление m_ar.Serialize с аргументами pData, size. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает m_ar.Serialize(pData, size)
```

<a id="sym-518410"></a>

## FUnrealMutableModelBulkReader::~FUnrealMutableModelBulkReader

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 56 · function

```
FUnrealMutableModelBulkReader::~FUnrealMutableModelBulkReader()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-518411"></a>

## FUnrealMutableModelBulkReader::PrepareStreamingForObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 60 · function

```
bool FUnrealMutableModelBulkReader::PrepareStreamingForObject(UCustomizableObject * CustomizableObject)
```

AST · строки 60–116

```
62 Если (!CustomizableObject)
64   Вызывает check(false)
65   Возвращает false
68 Объявляет — FScopeLock Lock(&CriticalSection);
71 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Objects.Num(); )
73   Если (!Objects[ObjectIndex].Model.Pin() && Objects[ObjectIndex].CurrentReadRequests.IsEmpty())
75     Вызывает Objects.RemoveAtSwap(ObjectIndex)
77   Иначе
79     Операция — ++ObjectIndex
83 Объявляет — const TSharedPtr<FModelStreamableBulkData> ModelStreamableBulkData = CustomizableObject->GetPrivate()->GetModelStreamableBulkData();
86 Если (!ModelStreamableBulkData || ModelStreamableBulkData->ModelStreamables.IsEmpty())
88   Возвращает true
91 Вызывает ModelStreamableBulkData->BulkDataFlags.SetNumZeroed(ModelStreamableBulkData->StreamableBulkData.Num())
93 Объявляет — const TSharedPtr<const UE::Mutable::Private::FModel>& Model = CustomizableObject->GetPrivate()->GetModel();
96 Объявляет — bool bAlreadyStreaming = Objects.FindByPredicate( [Model](const FObjectData& d) { return d.Model.Pin().Get() == Model.Get(); }) != nullptr;
102 Если (!bAlreadyStreaming)
104   Объявляет — FObjectData NewData;
105   Записывает в NewData.Model значение TWeakPtr<const UE::Mutable::Private::FModel>(Model)
106   Записывает в NewData.ModelStreamableBulkData значение TWeakPtr<FModelStreamableBulkData>(ModelStreamableBulkData)
108   Ветка препроцессора — #if WITH_EDITOR
109     Объявляет — FString FullFileName = CustomizableObject->GetPrivate()->GetCompiledDataFileName(nullptr, true);
110     Записывает в NewData.BulkFilePrefix значение *FullFileName + GetDataTypeExtension(UE::Mutable::Private::EStreamableDataType::Model)
112   Вызывает Objects.Add(MoveTemp(NewData))
115 Возвращает true
```

<a id="sym-518412"></a>

## FUnrealMutableModelBulkReader::PrepareStreamingForObject::__anon79b891f50102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 98 · function

```
FUnrealMutableModelBulkReader::PrepareStreamingForObject::__anon79b891f50102(const FObjectData& d)
```

Лямбда AST · строки 98–98

```
97 Захват лямбды — [Model]
98 Возвращает d.Model.Pin().Get() == Model.Get()
```

<a id="sym-518413"></a>

## FUnrealMutableModelBulkReader::CancelStreamingForObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 120 · function

```
void FUnrealMutableModelBulkReader::CancelStreamingForObject(const UCustomizableObject * CustomizableObject)
```

AST · строки 120–140

```
122 Если (!CustomizableObject)
124   Вызывает check(false)
127 Объявляет — FScopeLock Lock(&CriticalSection);
130 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Objects.Num(); ++ObjectIndex)
132   Если (Objects[ObjectIndex].Model.Pin() == CustomizableObject->GetPrivate()->GetModel())
134     Вызывает check(Objects[ObjectIndex].CurrentReadRequests.IsEmpty())
136     Вызывает Objects.RemoveAtSwap(ObjectIndex)
137     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-518414"></a>

## FUnrealMutableModelBulkReader::AreTherePendingStreamingOperationsForObject

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 143 · function

```
bool FUnrealMutableModelBulkReader::AreTherePendingStreamingOperationsForObject(const UCustomizableObject * CustomizableObject) const
```

AST · строки 143–168

```
146 Вызывает check(IsInGameThread())
148 Если (!CustomizableObject)
150   Вызывает check(false)
151   Возвращает false
154 Объявляет — FScopeLock Lock(&CriticalSection);
156 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Objects.Num(); ++ObjectIndex)
158   Если (Objects[ObjectIndex].Model.Pin() == CustomizableObject->GetPrivate()->GetModel())
160     Если (!Objects[ObjectIndex].CurrentReadRequests.IsEmpty())
162       Возвращает true
167 Возвращает false
```

<a id="sym-518415"></a>

## FUnrealMutableModelBulkReader::EndStreaming

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 173 · function

```
void FUnrealMutableModelBulkReader::EndStreaming()
```

AST · строки 173–192

```
175 Объявляет — FScopeLock Lock(&CriticalSection);
177 Перебор — for (FObjectData& o : Objects)
179   Перебор — for (TPair<FOperationID, FReadRequest>& it : o.CurrentReadRequests)
181     Если (it.Value.FileReadRequest)
183       Вызывает it.Value.FileReadRequest->WaitCompletion()
185     Иначе
185       Если (it.Value.BulkReadRequest)
187         Вызывает it.Value.BulkReadRequest->WaitCompletion()
191 Вызывает Objects.Empty()
```

<a id="sym-518416"></a>

## Private::MakeBlockFilePath

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 203 · function

```
FString Private::MakeBlockFilePath(const FString & Prefix,const FMutableStreamableBlock & Block)
```

AST · строки 203–218

```
205 Объявляет — FString Result;
207 Ветка препроцессора — #if WITH_EDITOR
208   Записывает в Result значение Prefix
209   Ветка препроцессора — #else
210     Записывает в Result значение FString::Printf(TEXT("%s-%08x.mut"), *Prefix, Block.FileId)
211     Если (Block.Flags == uint16(EMutableFileFlags::HighRes))
213       Обновляет Result операцией += с TEXT(".high")
217 Возвращает Result
```

<a id="sym-518417"></a>

## FUnrealMutableModelBulkReader::DoesBlockExist

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 221 · function

```
bool FUnrealMutableModelBulkReader::DoesBlockExist(const UE::Mutable::Private::FModel * Model,uint32 Key)
```

AST с фрагментами · строки 221–285

```
223 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableModelBulkReader::DoesBlockExist)
225 Объявляет — FScopeLock Lock(&CriticalSection);
227 Объявляет — FObjectData* ObjectData = Objects.FindByPredicate( [Model](const FObjectData& ObjectData) { return ObjectData.Model.Pin().Get() == Model; });
230 Если (!ObjectData)
232   Возвращает false
235 Объявляет — const TSharedPtr<FModelStreamableBulkData> PinnedModelStreamableBulkData = ObjectData->ModelStreamableBulkData.Pin();
237 Если (!PinnedModelStreamableBulkData)
239   Возвращает false
242 Объявляет — const FMutableStreamableBlock* Block = PinnedModelStreamableBulkData->ModelStreamables.Find(Key);
244 Если (!Block)
246   Возвращает false
249 Ветка препроцессора — #if !WITH_EDITOR
250   Если (ensure(PinnedModelStreamableBulkData->BulkDataFlags.IsValidIndex(Block->FileId)))
252     Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableModelBulkReader::DoesBlockExist_Bulk)
254     Объявляет — EMutableFileFlags BulkDataFlags = PinnedModelStreamableBulkData->BulkDataFlags[Block->FileId];
255     Если (EnumHasAnyFlags(BulkDataFlags, EMutableFileFlags::DoesExistCached))
257       Возвращает EnumHasAnyFlags(BulkDataFlags, EMutableFileFlags::DoesExist)
259     Иначе
261       Объявляет — const bool bDoesExist = PinnedModelStreamableBulkData->StreamableBulkData[Block->FileId].DoesExist();
262       Вызывает EnumAddFlags(BulkDataFlags, bDoesExist ? EMutableFileFlags::DoesExist : EMutableFileFlags::None)
263       Вызывает EnumAddFlags(BulkDataFlags, EMutableFileFlags::DoesExistCached)
264       Записывает в PinnedModelStreamableBulkData->BulkDataFlags[Block->FileId] значение BulkDataFlags
265       Возвращает bDoesExist
268   Иначе
270     Возвращает false
272   Ветка препроцессора — #else
273     Если (PinnedModelStreamableBulkData->bIsStoredInDDC)
275       Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableModelBulkReader::DoesBlockExist_DDC)
276       Возвращает true
278     Иначе
280       Фрагмент с неоднозначным синтаксисом — MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableModelBulkReader::DoesBlockExist_File) const
281       Объявляет — FString FilePath = Private::MakeBlockFilePath(ObjectData->BulkFilePrefix, *Block);
282       Возвращает FPlatformFileManager::Get().GetPlatformFile().FileExists(*FilePath)
```

<a id="sym-518418"></a>

## FUnrealMutableModelBulkReader::DoesBlockExist::__anon79b891f50202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 228 · function

```
FUnrealMutableModelBulkReader::DoesBlockExist::__anon79b891f50202(const FObjectData& ObjectData)
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [Model]
228 Возвращает ObjectData.Model.Pin().Get() == Model
```

<a id="sym-518419"></a>

## FUnrealMutableModelBulkReader::BeginReadBlock

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 288 · function

```
UE::Mutable::Private::FModelReader::FOperationID FUnrealMutableModelBulkReader::BeginReadBlock(const UE::Mutable::Private::FModel * Model,uint32 Key,void * Buffer,uint64 Size,UE::Mutable::Private::EDataType ResourceType,TFunction<void (bool bSuccess)> * CompletionCallback)
```

AST · строки 288–467

```
290 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableModelBulkStreamer::OpenReadFile)
292 Объявляет — FScopeLock Lock(&CriticalSection);
294 Вызывает UE_LOGF(LogMutable, VeryVerbose, "Streaming: reading data %08u.", Key)
297 Объявляет — FObjectData* ObjectData = Objects.FindByPredicate( [Model](const FObjectData& d) { return d.Model.Pin().Get() == Model; });
300 Если (!ObjectData)
305   Если (CompletionCallback)
307     Вызывает (*CompletionCallback)(false)
309   Возвращает -1
312 Объявляет — const TSharedPtr<FModelStreamableBulkData> PinnedModelStreamableBulkData = ObjectData->ModelStreamableBulkData.Pin();
313 Если (!PinnedModelStreamableBulkData)
315   Вызывает UE_LOGF(LogMutable, Error, "Streamable Bulk Data not available!")
316   Если (CompletionCallback)
318     Вызывает (*CompletionCallback)(false)
320   Возвращает -1
323 Объявляет — const FMutableStreamableBlock* Block = PinnedModelStreamableBulkData->ModelStreamables.Find(Key);
324 Если (!Block)
327   Вызывает UE_LOGF(LogMutable, Error, "Streaming Block not found!")
328   Вызывает check(false)
330   Если (CompletionCallback)
332     Вызывает (*CompletionCallback)(false)
334   Возвращает -1
337 Объявляет — FOperationID Result = ++LastOperationID;
339 Ветка препроцессора — #if !WITH_EDITOR
340   Если (ensure(PinnedModelStreamableBulkData->StreamableBulkData.IsValidIndex(Block->FileId)))
342     Объявляет — FByteBulkData& BulkData = PinnedModelStreamableBulkData->StreamableBulkData[Block->FileId];
344     Объявляет — FBulkDataIORequestCallBack IOCallback;
346     Если (CompletionCallback)
348       Записывает в IOCallback значение [CompletionCallbackCapture = *CompletionCallback](bool bWasCancelled, IBulkDataIORequest*) { CompletionCallbackCapture(!bWasCancelled); }
354     Объявляет — FReadRequest& Request = ObjectData->CurrentReadRequests.Add(Result);
356     Записывает в Request.BulkReadRequest значение MakeShareable(BulkData.CreateStreamingRequest( Block->Offset, Size, (EAsyncIOPriorityAndFlags)StreamPriority, &IOCallback, reinterpret_cast<uint8*>(Buffer)))
363   Иначе
365     Возвращает INDEX_NONE
367   Ветка препроцессора — #else
368     Если (PinnedModelStreamableBulkData->bIsStoredInDDC)
370       Объявляет — using namespace UE::DerivedData;
372       Объявляет — UE::FSharedString SharedName = UE::FSharedString(TEXT("UnrealMutableModelBulkReader"));
374       Объявляет — FCacheGetValueRequest Request;
375       Записывает в Request.Name значение SharedName
376       Записывает в Request.Key значение PinnedModelStreamableBulkData->DDCKey
377       Записывает в Request.Key.Hash значение PinnedModelStreamableBulkData->DDCValues[Block->FileId]
378       Записывает в Request.Policy значение PinnedModelStreamableBulkData->DDCDefaultPolicy
380       Объявляет — FReadRequest ReadRequest;
381       Записывает в ReadRequest.DDCReadRequest значение MakeShared<FDDCReadRequest>()
382       Вызывает GetCache().GetValue(MakeArrayView(&Request,1), ReadRequest.DDCReadRequest->RequestOwner, [Request = ReadRequest.DDCReadRequest, CompletionCallbackCapture = *CompletionCallback, Block, Buffer, Size](FCacheGetValueResponse&& Response) { MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableModelBulkStreamer::OpenReadFile_DDC_Callback); bool bSuccess = Response.Status == EStatus::Ok; if (bSuccess) { const FCompressedBuffer& CompressedBuffer = Response.Value.GetData(); if (ensure(!CompressedBuffer.IsNull())) { if (Size == CompressedBuffer.GetRawSize()) { bSuccess = CompressedBuffer.TryDecompressTo(MakeMemoryView(Buffer, Size)); } else if (Block->Offset + Size <= CompressedBuffer.GetRawSize()) { FCompressedBufferReader BufferReader(CompressedBuffer); bSuccess = BufferReader.TryDecompressTo(MakeMemoryView(Buffer, Size), Block->Offset); } else { bSuccess = false; } } } Request->bSuccess = bSuccess; CompletionCallbackCapture(bSuccess); })
413       Вызывает ObjectData->CurrentReadRequests.Add(Result, ReadRequest)
415     Иначе
417       Объявляет — FReadRequest ReadRequest;
419       Если (CompletionCallback)
421         Записывает в ReadRequest.FileCallback значение MakeShared<TFunction<void(bool, IAsyncReadRequest*)>>([CompletionCallbackCapture = *CompletionCallback](bool bWasCancelled, IAsyncReadRequest*) -> void { CompletionCallbackCapture(!bWasCancelled); })
427       Объявляет — TSharedPtr<IAsyncReadFileHandle> FileHandle;
428       Перебор — for (const TTuple<FOperationID, FReadRequest>& Pair : ObjectData->CurrentReadRequests)
430         Если (Pair.Value.FileId == Block->FileId)
432           Записывает в FileHandle значение Pair.Value.FileHandle
433           Выходит из ближайшего цикла или switch — break;
437       Если (!FileHandle)
439         Объявляет — const FString FilePath = Private::MakeBlockFilePath(ObjectData->BulkFilePrefix, *Block);
440         Записывает в FileHandle значение MakeShareable(FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(*FilePath))
442         Если (!FileHandle)
444           Вызывает UE_LOGF(LogMutable, Error, "Failed to create AsyncReadFileHandle. File Path [%ls].", *FilePath)
445           Вызывает check(false)
446           Возвращает -1
450       Записывает в ReadRequest.FileId значение Block->FileId
451       Записывает в ReadRequest.FileHandle значение FileHandle
452       Записывает в ReadRequest.FileReadRequest значение MakeShareable(FileHandle->ReadRequest( sizeof(MutableCompiledDataStreamHeader) + Block->Offset, Size, (EAsyncIOPriorityAndFlags)StreamPriority, ReadRequest.FileCallback.Get(), reinterpret_cast<uint8*>(Buffer)))
459       Вызывает ObjectData->CurrentReadRequests.Add(Result, ReadRequest)
464 Вызывает INC_DWORD_STAT(STAT_MutableStreamingOps)
466 Возвращает Result
```

<a id="sym-518420"></a>

## FUnrealMutableModelBulkReader::BeginReadBlock::__anon79b891f50302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 298 · function

```
FUnrealMutableModelBulkReader::BeginReadBlock::__anon79b891f50302(const FObjectData& d)
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [Model]
298 Возвращает d.Model.Pin().Get() == Model
```

<a id="sym-518421"></a>

## FUnrealMutableModelBulkReader::BeginReadBlock::__anon79b891f50402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 349 · function

```
FUnrealMutableModelBulkReader::BeginReadBlock::__anon79b891f50402(bool bWasCancelled, IBulkDataIORequest*)
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — [CompletionCallbackCapture = *CompletionCallback]
350 Вызывает CompletionCallbackCapture(!bWasCancelled)
```

<a id="sym-518422"></a>

## FUnrealMutableModelBulkReader::BeginReadBlock::__anon79b891f50502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 384 · function

```
FUnrealMutableModelBulkReader::BeginReadBlock::__anon79b891f50502(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 384–411

```
383 Захват лямбды — [Request = ReadRequest.DDCReadRequest, CompletionCallbackCapture = *CompletionCallback, Block, Buffer, Size]
385 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableModelBulkStreamer::OpenReadFile_DDC_Callback)
386 Объявляет — bool bSuccess = Response.Status == EStatus::Ok;
388 Если (bSuccess)
390   Объявляет — const FCompressedBuffer& CompressedBuffer = Response.Value.GetData();
391   Если (ensure(!CompressedBuffer.IsNull()))
393     Если (Size == CompressedBuffer.GetRawSize())
395       Записывает в bSuccess значение CompressedBuffer.TryDecompressTo(MakeMemoryView(Buffer, Size))
397     Иначе
397       Если (Block->Offset + Size <= CompressedBuffer.GetRawSize())
399         Объявляет — FCompressedBufferReader BufferReader(CompressedBuffer);
400         Записывает в bSuccess значение BufferReader.TryDecompressTo(MakeMemoryView(Buffer, Size), Block->Offset)
402       Иначе
404         Записывает в bSuccess значение false
409 Записывает в Request->bSuccess значение bSuccess
410 Вызывает CompletionCallbackCapture(bSuccess)
```

<a id="sym-518423"></a>

## FUnrealMutableModelBulkReader::BeginReadBlock::__anon79b891f50602

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 422 · function

```
void FUnrealMutableModelBulkReader::BeginReadBlock::__anon79b891f50602(bool bWasCancelled, IAsyncReadRequest*)
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — [CompletionCallbackCapture = *CompletionCallback]
423 Вызывает CompletionCallbackCapture(!bWasCancelled)
```

<a id="sym-518424"></a>

## FUnrealMutableModelBulkReader::IsReadCompleted

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 470 · function

```
bool FUnrealMutableModelBulkReader::IsReadCompleted(UE::Mutable::Private::FModelReader::FOperationID OperationId)
```

AST с фрагментами · строки 470–500

```
472 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableModelBulkStreamer::IsReadCompleted)
474 Объявляет — FScopeLock Lock(&CriticalSection);
476 Перебор — for (FObjectData& o : Objects)
478   Если (FReadRequest* ReadRequest = o.CurrentReadRequests.Find(OperationId))
480     Если (ReadRequest->FileReadRequest)
482       Возвращает ReadRequest->FileReadRequest->PollCompletion()
484     Иначе
484       Если (ReadRequest->BulkReadRequest)
486         Возвращает ReadRequest->BulkReadRequest->PollCompletion()
488     Ветка препроцессора — #if WITH_EDITORONLY_DATA
489       Объявляет — else if (ReadRequest->DDCReadRequest)
491       Возвращает ReadRequest->DDCReadRequest->RequestOwner.Poll()
497 Вызывает UE_LOGF(LogMutable, Error, "Operation not found in IsReadCompleted.")
498 Вызывает check(false)
499 Возвращает true
```

<a id="sym-518425"></a>

## FUnrealMutableModelBulkReader::EndRead

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 503 · function

```
bool FUnrealMutableModelBulkReader::EndRead(UE::Mutable::Private::FModelReader::FOperationID OperationId)
```

AST с фрагментами · строки 503–559

```
505 Вызывает MUTABLE_CPUPROFILER_SCOPE(FUnrealMutableModelBulkStreamer::EndRead)
507 Объявляет — FScopeLock Lock(&CriticalSection);
509 Объявляет — bool bSuccess = true;
510 Объявляет — bool bFound = false;
511 Перебор — for (FObjectData& o : Objects)
513   Объявляет — FReadRequest* ReadRequest = o.CurrentReadRequests.Find(OperationId);
514   Если (ReadRequest)
516     Объявляет — bool bCompleted = false;
517     Объявляет — bool bResult = false;
519     Если (ReadRequest->FileReadRequest)
521       Записывает в bCompleted значение ReadRequest->FileReadRequest->WaitCompletion()
522       Записывает в bResult значение ReadRequest->FileReadRequest->GetReadResults() != nullptr
524     Иначе
524       Если (ReadRequest->BulkReadRequest)
526         Записывает в bCompleted значение ReadRequest->BulkReadRequest->WaitCompletion()
527         Записывает в bResult значение ReadRequest->BulkReadRequest->GetReadResults() != nullptr
529     Ветка препроцессора — #if WITH_EDITORONLY_DATA
530       Объявляет — else if (ReadRequest->DDCReadRequest)
532       Вызывает ReadRequest->DDCReadRequest->RequestOwner.Wait()
534       Записывает в bCompleted значение true
535       Записывает в bResult значение ReadRequest->DDCReadRequest->bSuccess
538     Если (!bCompleted)
540       Вызывает UE_LOGF(LogMutable, Error, "Operation failed to complete in EndRead.")
541       Вызывает check(false)
544     Записывает в bSuccess значение bCompleted && bResult
546     Вызывает o.CurrentReadRequests.Remove(OperationId)
547     Записывает в bFound значение true
548     Выходит из ближайшего цикла или switch — break;
552 Если (!bFound)
554   Вызывает UE_LOGF(LogMutable, Error, "Operation not found in EndRead.")
555   Вызывает check(false)
558 Возвращает bSuccess
```

<a id="sym-518426"></a>

## FUnrealMutableModelBulkWriterEditor::FUnrealMutableModelBulkWriterEditor

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 565 · function

```
FUnrealMutableModelBulkWriterEditor::FUnrealMutableModelBulkWriterEditor(FArchive * InMainDataArchive,FArchive * InStreamedDataArchive)
```

AST · строки 565–570

```
567 Записывает в MainDataArchive значение InMainDataArchive
568 Записывает в StreamedDataArchive значение InStreamedDataArchive
569 Записывает в CurrentWriteFile значение nullptr
```

<a id="sym-518427"></a>

## FUnrealMutableModelBulkWriterEditor::OpenWriteFile

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 573 · function

```
void FUnrealMutableModelBulkWriterEditor::OpenWriteFile(uint32 BlockKey,bool bIsStreamable)
```

AST · строки 573–585

```
575 Если (!bIsStreamable)
577   Вызывает check(MainDataArchive)
578   Записывает в CurrentWriteFile значение MainDataArchive
580 Иначе
582   Вызывает check(StreamedDataArchive)
583   Записывает в CurrentWriteFile значение StreamedDataArchive
```

<a id="sym-518428"></a>

## FUnrealMutableModelBulkWriterEditor::Write

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 588 · function

```
void FUnrealMutableModelBulkWriterEditor::Write(const void * pBuffer,uint64 size)
```

AST · строки 588–592

```
590 Вызывает check(CurrentWriteFile)
591 Вызывает CurrentWriteFile->Serialize(const_cast<void*>(pBuffer), size)
```

<a id="sym-518429"></a>

## FUnrealMutableModelBulkWriterEditor::CloseWriteFile

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 595 · function

```
void FUnrealMutableModelBulkWriterEditor::CloseWriteFile()
```

Выполняет присваивание CurrentWriteFile из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 595–598

```
597 Записывает в CurrentWriteFile значение nullptr
```

<a id="sym-518430"></a>

## FUnrealMutableModelBulkWriterCook::FUnrealMutableModelBulkWriterCook

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 603 · function

```
FUnrealMutableModelBulkWriterCook::FUnrealMutableModelBulkWriterCook(FArchive * InMainDataArchive,UE::Mutable::Private::FModelStreamableData * InStreamedData)
```

AST · строки 603–609

```
605 Записывает в MainDataArchive значение InMainDataArchive
606 Записывает в StreamedData значение InStreamedData
607 Записывает в CurrentKey значение 0
608 Записывает в CurrentIsStreamable значение false
```

<a id="sym-518431"></a>

## FUnrealMutableModelBulkWriterCook::OpenWriteFile

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 612 · function

```
void FUnrealMutableModelBulkWriterCook::OpenWriteFile(uint32 BlockKey,bool bIsStreamable)
```

AST · строки 612–616

```
614 Записывает в CurrentKey значение BlockKey
615 Записывает в CurrentIsStreamable значение bIsStreamable
```

<a id="sym-518432"></a>

## FUnrealMutableModelBulkWriterCook::Write

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 619 · function

```
void FUnrealMutableModelBulkWriterCook::Write(const void * pBuffer,uint64 size)
```

AST · строки 619–629

```
621 Если (!CurrentIsStreamable)
623   Вызывает MainDataArchive->Serialize(const_cast<void*>(pBuffer), size)
625 Иначе
627   Вызывает StreamedData->Set(CurrentKey, reinterpret_cast<const uint8*>(pBuffer), size)
```

<a id="sym-518433"></a>

## FUnrealMutableModelBulkWriterCook::CloseWriteFile

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 632 · function

```
void FUnrealMutableModelBulkWriterCook::CloseWriteFile()
```

AST · строки 632–634

```
633 Пустое тело функции.
```

<a id="sym-518434"></a>

## FDDCReadRequest::FDDCReadRequest

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealMutableModelDiskStreamer.cpp, строка 636 · function

```
FDDCReadRequest::FDDCReadRequest()
```

AST · строки 636–639

```
636 Инициализирует — : RequestOwner(UE::DerivedData::EPriority::High)
638 Пустое тело функции.
```

<a id="sym-518435"></a>

## UnrealToMutableImageConversion_Internal::ConvertFormatSourceToRaw

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 17 · function

```
ERawImageFormat::Type UnrealToMutableImageConversion_Internal::ConvertFormatSourceToRaw(const ETextureSourceFormat SourceFormat)
```

Возвращает результат FImageCoreUtils::ConvertToRawImageFormat с аргументами SourceFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–20

```
19 Возвращает FImageCoreUtils::ConvertToRawImageFormat(SourceFormat)
```

<a id="sym-518436"></a>

## UnrealToMutableImageConversion_Internal::ApplyCompositeTexture

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 22 · function

```
EUnrealToMutableConversionError UnrealToMutableImageConversion_Internal::ApplyCompositeTexture(FImage & Image,UTexture * CompositeTexture,const ECompositeTextureMode CompositeTextureMode,const float CompositePower)
```

AST · строки 22–115

```
28 Объявляет — const int32 SizeX = CompositeTexture->Source.GetSizeX();
29 Объявляет — const int32 SizeY = CompositeTexture->Source.GetSizeY();
30 Объявляет — const ETextureSourceFormat SourceFormat = CompositeTexture->Source.GetFormat();
32 Объявляет — const ERawImageFormat::Type RawFormat = ConvertFormatSourceToRaw(SourceFormat);
34 Если (RawFormat == ERawImageFormat::RGBA32F)
36   Возвращает EUnrealToMutableConversionError::CompositeUnsupportedFormat
39 Объявляет — FImage CompositeImage(SizeX, SizeY, 1, RawFormat, EGammaSpace::Linear);
41 Если (!CompositeTexture->Source.GetMipData(CompositeImage.RawData, 0))
43   Возвращает EUnrealToMutableConversionError::Unknown
48 Объявляет — const bool bHaveSimilarAspect = FMath::IsNearlyEqual( float(SizeX) / float(SizeY), float(Image.SizeX) / float(Image.SizeY), KINDA_SMALL_NUMBER);
53 Если (SizeX < Image.SizeX || SizeY < Image.SizeY || !bHaveSimilarAspect)
55   Возвращает EUnrealToMutableConversionError::CompositeImageDimensionMismatch
59 Объявляет — FImage TempImage;
60 Вызывает CompositeImage.ResizeTo( TempImage, Image.SizeX, Image.SizeY, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
63 Вызывает Exchange(CompositeImage, TempImage)
66 Объявляет — TArrayView64<FLinearColor> ImageView = Image.AsRGBA32F();
67 Объявляет — TArrayView64<FLinearColor> CompositeImageView = CompositeImage.AsRGBA32F();
69 Объявляет — const size_t OutChannelOffset = [CompositeTextureMode]() -> size_t { switch(CompositeTextureMode) { case CTM_NormalRoughnessToRed: return offsetof(FLinearColor, R); case CTM_NormalRoughnessToGreen: return offsetof(FLinearColor, G); case CTM_NormalRoughnessToBlue: return offsetof(FLinearColor, B); case CTM_NormalRoughnessToAlpha: return offsetof(FLinearColor, A); } check(false); return 0; }();
83 Объявляет — const int64 NumPixels = ImageView.Num();
84 Цикл — for (int64 I = 0; I < NumPixels; ++I)
86   Объявляет — const FVector Normal = FVector( CompositeImageView[I].R * 2.0f - 1.0f, CompositeImageView[I].G * 2.0f - 1.0f, CompositeImageView[I].B * 2.0f - 1.0f);
92   Объявляет — float* Value = reinterpret_cast<float*>( reinterpret_cast<uint8*>(&ImageView[I]) + OutChannelOffset);
97   Объявляет — float LengthN = FMath::Min( Normal.Size(), 1.0f );
98   Объявляет — float Variance = ( 1.0f - LengthN ) / LengthN;
99   Записывает в Variance значение FMath::Max( 0.0f, Variance - 0.00004f )
101   Обновляет Variance операцией *= с CompositePower
103   Объявляет — float Roughness = *Value;
105   Объявляет — float a = Roughness * Roughness;
106   Объявляет — float a2 = a * a;
107   Объявляет — float B = 2.0f * Variance * (a2 - 1.0f);
108   Записывает в a2 значение ( B - a2 ) / ( B - 1.0f )
109   Записывает в Roughness значение FMath::Pow( a2, 0.25f )
111   Записывает в *Value значение Roughness
114 Возвращает EUnrealToMutableConversionError::Success
```

<a id="sym-518437"></a>

## UnrealToMutableImageConversion_Internal::ApplyCompositeTexture::__anon8264f9610102

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 70 · function

```
size_t UnrealToMutableImageConversion_Internal::ApplyCompositeTexture::__anon8264f9610102()
```

Лямбда AST · строки 70–81

```
69 Захват лямбды — [CompositeTextureMode]
71 Выбор ветви — switch(CompositeTextureMode)
73   Ветка CTM_NormalRoughnessToRed
73     Возвращает offsetof(FLinearColor, R)
74   Ветка CTM_NormalRoughnessToGreen
74     Возвращает offsetof(FLinearColor, G)
75   Ветка CTM_NormalRoughnessToBlue
75     Возвращает offsetof(FLinearColor, B)
76   Ветка CTM_NormalRoughnessToAlpha
76     Возвращает offsetof(FLinearColor, A)
79 Вызывает check(false)
80 Возвращает 0
```

<a id="sym-518438"></a>

## UnrealToMutableImageConversion_Internal::FlipGreenChannelRGBA32F

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 117 · function

```
void UnrealToMutableImageConversion_Internal::FlipGreenChannelRGBA32F(FImageView & Image)
```

AST · строки 117–125

```
119 Объявляет — TArrayView64<FLinearColor> ImageDataView = Image.AsRGBA32F();
120 Вызывает ParallelFor(ImageDataView.Num(), [&ImageDataView](uint32 p) { ImageDataView[p].G = 1.0f - FMath::Clamp(ImageDataView[p].G, 0.0f, 1.0f); })
```

<a id="sym-518439"></a>

## UnrealToMutableImageConversion_Internal::FlipGreenChannelRGBA32F::__anon8264f9610202

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 122 · function

```
UnrealToMutableImageConversion_Internal::FlipGreenChannelRGBA32F::__anon8264f9610202(uint32 p)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&ImageDataView]
123 Записывает в ImageDataView[p].G значение 1.0f - FMath::Clamp(ImageDataView[p].G, 0.0f, 1.0f)
```

<a id="sym-518440"></a>

## UnrealToMutableImageConversion_Internal::FlipGreenChannelBGRA8

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 127 · function

```
void UnrealToMutableImageConversion_Internal::FlipGreenChannelBGRA8(FImageView & Image)
```

AST · строки 127–135

```
129 Объявляет — TArrayView64<FColor> ImageDataView = Image.AsBGRA8();
130 Вызывает ParallelFor(ImageDataView.Num(), [&ImageDataView](uint32 p) { ImageDataView[p].G = 255 - ImageDataView[p].G; })
```

<a id="sym-518441"></a>

## UnrealToMutableImageConversion_Internal::FlipGreenChannelBGRA8::__anon8264f9610302

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 132 · function

```
UnrealToMutableImageConversion_Internal::FlipGreenChannelBGRA8::__anon8264f9610302(uint32 p)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [&ImageDataView]
133 Записывает в ImageDataView[p].G значение 255 - ImageDataView[p].G
```

<a id="sym-518442"></a>

## UnrealToMutableImageConversion_Internal::Normalize

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 137 · function

```
void UnrealToMutableImageConversion_Internal::Normalize(FImageView & Image)
```

AST · строки 137–149

```
139 Объявляет — TArrayView64<FLinearColor> ImageView = Image.AsRGBA32F();
141 Перебор — for (FLinearColor& Color : ImageView)
143   Объявляет — FVector3f Normal = (FVector3f(Color.R, Color.G, Color.B) * 2.0f - 1.0f).GetUnsafeNormal();
145   Записывает в Color.R значение Normal.X * 0.5f + 0.5f
146   Записывает в Color.G значение Normal.Y * 0.5f + 0.5f
147   Записывает в Color.B значение Normal.Z * 0.5f + 0.5f
```

<a id="sym-518443"></a>

## UnrealToMutableImageConversion_Internal::BlurNormalForComposite

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 151 · function

```
void UnrealToMutableImageConversion_Internal::BlurNormalForComposite(FImageView & Image)
```

AST · строки 151–171

```
153 Объявляет — TArrayView64<FLinearColor> ImageView = Image.AsRGBA32F();
155 Объявляет — const int32 SizeX = Image.SizeX;
156 Объявляет — const int32 SizeY = Image.SizeY;
158 Цикл — for (int32 Y = 0; Y < SizeY - 1; ++Y)
160   Цикл — for (int32 X = 0; X < SizeX - 1; ++X)
162     Объявляет — const int64 Idx0 = Y * SizeX + X;
163     Объявляет — const int64 Idx1 = Y * SizeX + (X + 1);
164     Объявляет — const int64 Idx2 = (Y + 1) * SizeX + X;
165     Объявляет — const int64 Idx3 = (Y + 1) * SizeX + (X + 1);
168     Записывает в ImageView[Idx0] значение (ImageView[Idx0] + ImageView[Idx1] + ImageView[Idx2] + ImageView[Idx3]) * 0.25f
```

<a id="sym-518444"></a>

## FMutableSourceTextureData::FMutableSourceTextureData

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 176 · function

```
FMutableSourceTextureData::FMutableSourceTextureData(const UTexture2D & Texture)
```

AST · строки 176–185

```
178 Записывает в Source значение Texture.Source.CopyTornOff()
179 Записывает в bFlipGreenChannel значение Texture.bFlipGreenChannel
180 Записывает в bHasAlphaChannel значение Texture.AdjustMinAlpha != Texture.AdjustMaxAlpha && Texture.CompressionSettings != TC_Normalmap && !Texture.CompressionNoAlpha
183 Записывает в bCompressionForceAlpha значение Texture.CompressionForceAlpha
184 Записывает в bIsNormalComposite значение false
```

<a id="sym-518445"></a>

## FMutableSourceTextureData::GetSource

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 188 · function

```
FTextureSource & FMutableSourceTextureData::GetSource()
```

Границы Ctags · строки 188–191

```
190 Возвращает Source
```

<a id="sym-518446"></a>

## FMutableSourceTextureData::GetFlipGreenChannel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 194 · function

```
bool FMutableSourceTextureData::GetFlipGreenChannel() const
```

AST · строки 194–197

```
196 Возвращает bFlipGreenChannel
```

<a id="sym-518447"></a>

## FMutableSourceTextureData::HasAlphaChannel

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 200 · function

```
bool FMutableSourceTextureData::HasAlphaChannel() const
```

AST · строки 200–203

```
202 Возвращает bHasAlphaChannel
```

<a id="sym-518448"></a>

## FMutableSourceTextureData::GetCompressionForceAlpha

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 206 · function

```
bool FMutableSourceTextureData::GetCompressionForceAlpha() const
```

AST · строки 206–209

```
208 Возвращает bCompressionForceAlpha
```

<a id="sym-518449"></a>

## FMutableSourceTextureData::IsNormalComposite

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 212 · function

```
bool FMutableSourceTextureData::IsNormalComposite() const
```

AST · строки 212–215

```
214 Возвращает bIsNormalComposite
```

<a id="sym-518450"></a>

## ConvertTextureUnrealSourceToMutable

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 218 · function

```
EUnrealToMutableConversionError ConvertTextureUnrealSourceToMutable(UE::Mutable::Private::FImage * OutResult,FMutableSourceTextureData & Texture,uint8 MipmapsToSkip,bool bLoadMipTail)
```

AST · строки 218–408

```
220 Вызывает MUTABLE_CPUPROFILER_SCOPE(ConvertTextureUnrealSourceToMutable)
222 Объявляет — using namespace UnrealToMutableImageConversion_Internal;
224 Объявляет — FTextureSource& Source = Texture.GetSource();
227 Записывает в MipmapsToSkip значение FMath::Clamp(MipmapsToSkip, 0, Source.GetNumMips()-1)
229 Объявляет — const int32 TextureNumMips = Source.GetNumMips();
231 Объявляет — int32 TextureMipIndexBegin = MipmapsToSkip < TextureNumMips ? MipmapsToSkip : TextureNumMips - 1;
232 Вызывает check(TextureMipIndexBegin >= 0)
234 Объявляет — int32 NumMipsToLoad = bLoadMipTail ? TextureMipIndexBegin - TextureNumMips : 1;
235 Объявляет — int32 LastMipToLoad = bLoadMipTail ? TextureNumMips - 1 : TextureMipIndexBegin;
236 Объявляет — int32 TextureMipIndexEnd = LastMipToLoad + 1;
238 Объявляет — const int32 SizeX = FMath::Max(Source.GetSizeX() >> MipmapsToSkip, 1);
239 Объявляет — const int32 SizeY = FMath::Max(Source.GetSizeY() >> MipmapsToSkip, 1);
241 Объявляет — ETextureSourceFormat Format = Source.GetFormat();
243 Объявляет — ERawImageFormat::Type RawFormat = ConvertFormatSourceToRaw(Format);
245 Объявляет — int32 ImageNumMips = TextureMipIndexEnd - TextureMipIndexBegin;
246 Объявляет — FMipMapImage TempImageStorage0;
247 Объявляет — FMipMapImage TempImageStorage1;
249 Объявляет — FMipMapImage* TempImage0 = &TempImageStorage0;
250 Объявляет — FMipMapImage* TempImage1 = &TempImageStorage1;
253 Вызывает TempImage0->Init(SizeX, SizeY, ImageNumMips, RawFormat, EGammaSpace::Linear)
255 Цикл — for (int32 MipLevel = 0; MipLevel < ImageNumMips; ++MipLevel)
257   Объявляет — FImageView MipView = TempImage0->GetMipImage(MipLevel);
259   Объявляет — FImage OutMipImage(MipView.SizeX, MipView.SizeY, MipView.Format, MipView.GammaSpace);
260   Если (!Source.GetMipImage(OutMipImage, TextureMipIndexBegin + MipLevel))
262     Возвращает EUnrealToMutableConversionError::Unknown
265   Вызывает check(MipView.GetImageSizeBytes() == OutMipImage.GetImageSizeBytes())
266   Вызывает FMemory::Memcpy(MipView.RawData, OutMipImage.RawData.GetData(), MipView.GetImageSizeBytes())
269 Объявляет — bool bFlipGreenChannel = Texture.GetFlipGreenChannel();
272 Если (Texture.IsNormalComposite())
274   Вызывает MUTABLE_CPUPROFILER_SCOPE(FlipOrComposite)
276   Вызывает TempImage0->CopyTo(*TempImage1, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
277   Записывает в RawFormat значение ERawImageFormat::RGBA32F
279   Цикл — for (int32 MipLevel = 0; MipLevel < TempImage1->GetMipCount(); ++MipLevel)
281     Объявляет — FImageView MipView = TempImage1->GetMipImage(MipLevel);
283     Если (bFlipGreenChannel)
285       Вызывает FlipGreenChannelRGBA32F(MipView)
289     Вызывает Normalize(MipView)
290     Вызывает BlurNormalForComposite(MipView)
294   Записывает в bFlipGreenChannel значение false
297   Вызывает ::Swap(TempImage0, TempImage1)
300 Объявляет — const ERawImageFormat::Type MutableCompatibleFormat = Format == TSF_G8 ? ERawImageFormat::G8 : ERawImageFormat::BGRA8;
304 Если (MutableCompatibleFormat != RawFormat)
306   Вызывает MUTABLE_CPUPROFILER_SCOPE(ToCompatibleFormat)
307   Вызывает TempImage0->CopyTo(*TempImage1, MutableCompatibleFormat, EGammaSpace::Linear)
308   Вызывает ::Swap(TempImage0, TempImage1)
311 Цикл — for (int32 MipLevel = 0; MipLevel < TempImage0->GetMipCount(); ++MipLevel)
313   Объявляет — FImageView MipView = TempImage0->GetMipImage(MipLevel);
315   Если (bFlipGreenChannel)
317     Вызывает FlipGreenChannelBGRA8(MipView)
321 Выбор ветви — switch (MutableCompatibleFormat)
323   Ветка ERawImageFormat::G8
325     Вызывает MUTABLE_CPUPROFILER_SCOPE(NoConvert)
327     Вызывает OutResult->Init(SizeX, SizeY, ImageNumMips, UE::Mutable::Private::EImageFormat::L_UByte, UE::Mutable::Private::EInitializationType::NotInitialized)
329     Цикл — for (int32 MipLevel = 0; MipLevel < ImageNumMips; ++MipLevel)
331       Объявляет — TArrayView<uint8> MutableImageDataView = OutResult->DataStorage.GetLOD(MipLevel);
332       Объявляет — FImageView ImageCoreDataView = TempImage0->GetMipImage(MipLevel);
334       Вызывает check(MutableImageDataView.Num() == ImageCoreDataView.GetImageSizeBytes())
335       Вызывает FMemory::Memcpy(MutableImageDataView.GetData(), ImageCoreDataView.RawData, MutableImageDataView.Num())
337     Выходит из ближайшего цикла или switch — break;
340   Ветка ERawImageFormat::BGRA8
343     Объявляет — bool bHasAlphaChannel = Texture.HasAlphaChannel() && (Texture.GetCompressionForceAlpha() || FImageCore::DetectAlphaChannel(TempImage0->GetMipImage(0)));
349     Если (bHasAlphaChannel)
351       Вызывает MUTABLE_CPUPROFILER_SCOPE(ToRGBA)
352       Вызывает OutResult->Init(SizeX, SizeY, ImageNumMips, UE::Mutable::Private::EImageFormat::RGBA_UByte, UE::Mutable::Private::EInitializationType::NotInitialized)
354       Цикл — for (int32 MipLevel = 0; MipLevel < ImageNumMips; ++MipLevel)
356         Объявляет — FImageView MipImageView = TempImage0->GetMipImage(MipLevel);
357         Объявляет — uint8* DataDest = OutResult->GetLODData(MipLevel);
360         Объявляет — TArrayView64<FColor> ImageDataView = MipImageView.AsBGRA8();
361         Вызывает ParallelFor(TEXT("MutableToRGBA"), ImageDataView.Num(), 16*1024, [DataDest, &ImageDataView](uint32 P) { DataDest[4 * P + 0] = ImageDataView[P].R; DataDest[4 * P + 1] = ImageDataView[P].G; DataDest[4 * P + 2] = ImageDataView[P].B; DataDest[4 * P + 3] = ImageDataView[P].A; })
371     Иначе
373       Вызывает MUTABLE_CPUPROFILER_SCOPE(ToRGB)
375       Вызывает OutResult->Init(SizeX, SizeY, ImageNumMips, UE::Mutable::Private::EImageFormat::RGB_UByte, UE::Mutable::Private::EInitializationType::NotInitialized)
377       Цикл — for (int32 MipLevel = 0; MipLevel < ImageNumMips; ++MipLevel)
379         Объявляет — FImageView MipImageView = TempImage0->GetMipImage(MipLevel);
380         Объявляет — uint8* DataDest = OutResult->GetLODData(MipLevel);
383         Объявляет — TArrayView64<FColor> ImageDataView = MipImageView.AsBGRA8();
384         Вызывает ParallelFor(TEXT("MutableToRGB"), ImageDataView.Num(), 16*1024, [DataDest, &ImageDataView](uint32 P) { DataDest[3 * P + 0] = ImageDataView[P].R; DataDest[3 * P + 1] = ImageDataView[P].G; DataDest[3 * P + 2] = ImageDataView[P].B; })
398     Выходит из ближайшего цикла или switch — break;
401   Ветка default
403     Вызывает check(false)
404     Выходит из ближайшего цикла или switch — break;
407 Возвращает EUnrealToMutableConversionError::Success
```

<a id="sym-518451"></a>

## ConvertTextureUnrealSourceToMutable::__anon8264f9610402

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 363 · function

```
ConvertTextureUnrealSourceToMutable::__anon8264f9610402(uint32 P)
```

Лямбда AST · строки 363–368

```
362 Захват лямбды — [DataDest, &ImageDataView]
364 Записывает в DataDest[4 * P + 0] значение ImageDataView[P].R
365 Записывает в DataDest[4 * P + 1] значение ImageDataView[P].G
366 Записывает в DataDest[4 * P + 2] значение ImageDataView[P].B
367 Записывает в DataDest[4 * P + 3] значение ImageDataView[P].A
```

<a id="sym-518452"></a>

## ConvertTextureUnrealSourceToMutable::__anon8264f9610502

Plugins/Mutable/Source/CustomizableObject/Private/MuCO/UnrealToMutableTextureConversionUtils.cpp, строка 386 · function

```
ConvertTextureUnrealSourceToMutable::__anon8264f9610502(uint32 P)
```

Лямбда AST · строки 386–390

```
385 Захват лямбды — [DataDest, &ImageDataView]
387 Записывает в DataDest[3 * P + 0] значение ImageDataView[P].R
388 Записывает в DataDest[3 * P + 1] значение ImageDataView[P].G
389 Записывает в DataDest[3 * P + 2] значение ImageDataView[P].B
```

<a id="sym-518453"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMutable,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-518454"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE(FPostCompileDelegate)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostCompileDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-518455"></a>

## FFParameterOptionsTags::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 43 · prototype

```
FFParameterOptionsTags::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518456"></a>

## FParameterTags::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 54 · prototype

```
FParameterTags::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518457"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 127 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FCompileDelegate,const FCompileCallbackParams &,Params)
```

Явное объявление · строки 127–127

```
Объявляет одноадресный делегат. Аргументы объявления — (FCompileDelegate,const FCompileCallbackParams &,Params). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-518458"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 129 · prototype

```
DECLARE_DELEGATE_OneParam(FCompileNativeDelegate,const FCompileCallbackParams &)
```

Явное объявление · строки 129–129

```
Объявляет одноадресный делегат. Аргументы объявления — (FCompileNativeDelegate,const FCompileCallbackParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-518459"></a>

## UCustomizableObject::UCustomizableObject

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 180 · prototype

```
UCustomizableObject::UCustomizableObject()
```

[Разбор связанной реализации](symbols-0518.md#sym-517521)

<a id="sym-518460"></a>

## UCustomizableObject::GetComponentCount

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 276 · prototype

```
int32 UCustomizableObject::GetComponentCount() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517577)

Комментарий исходника

```
Get the number of components this Customizable Object has.
```

<a id="sym-518461"></a>

## UCustomizableObject::GetComponentName

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 282 · prototype

```
FName UCustomizableObject::GetComponentName(int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517593)

Комментарий исходника

```
Return the name of the component.
 @param ComponentIndex [0 - GetComponentCount). Index may not represent the same component between runs. To identify them use the name.
 @return NAME_None if the component does not exist.
```

<a id="sym-518462"></a>

## UCustomizableObject::GetParameterCount

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 286 · prototype

```
int32 UCustomizableObject::GetParameterCount() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517594)

Комментарий исходника

```
Get the number of parameters available in instances of this object.
```

<a id="sym-518463"></a>

## UCustomizableObject::ContainsParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 289 · prototype

```
bool UCustomizableObject::ContainsParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517602)

<a id="sym-518464"></a>

## UCustomizableObject::GetParameterTypeByName

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 293 · prototype

```
EMutableParameterType UCustomizableObject::GetParameterTypeByName(const FString & Name) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517596)

Комментарий исходника

```
Get the type of a parameter from its name.
```

<a id="sym-518465"></a>

## UCustomizableObject::GetParameterName

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 296 · prototype

```
const FString & UCustomizableObject::GetParameterName(int32 ParamIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517597)

<a id="sym-518466"></a>

## UCustomizableObject::GetEnumParameterNumValues

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 300 · prototype

```
int32 UCustomizableObject::GetEnumParameterNumValues(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517599)

Комментарий исходника

```
If the given parameter is enum int parameter, return how many possible values an enum parameter has. Otherwise, return 0.
```

<a id="sym-518467"></a>

## UCustomizableObject::GetEnumParameterValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 304 · prototype

```
const FString & UCustomizableObject::GetEnumParameterValue(const FString & ParameterName,int32 ValueIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517600)

Комментарий исходника

```
Gets the Name of the value at position ValueIndex in the list of available values for the int parameter.
```

<a id="sym-518468"></a>

## UCustomizableObject::ContainsEnumParameterValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 308 · prototype

```
bool UCustomizableObject::ContainsEnumParameterValue(const FString & ParameterName,const FString Value) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517601)

Комментарий исходника

```
Return true if the enum parameter contains this value a possible option.
```

<a id="sym-518469"></a>

## UCustomizableObject::GetComponentMeshReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 312 · prototype

```
USkeletalMesh * UCustomizableObject::GetComponentMeshReferenceSkeletalMesh(const FName & Name) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517566)

Комментарий исходника

```
DEPRECATED: Use GetSkeletalMeshComponentReferenceSkeletalMesh instead.
```

<a id="sym-518470"></a>

## UCustomizableObject::GetSkeletalMeshComponentReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 316 · prototype

```
USkeletalMesh * UCustomizableObject::GetSkeletalMeshComponentReferenceSkeletalMesh(const FName & ComponentName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517567)

Комментарий исходника

```
Given a Mesh Component name, return its reference Skeletal Mesh.
```

<a id="sym-518471"></a>

## UCustomizableObject::GetFloatParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 322 · prototype

```
float UCustomizableObject::GetFloatParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517612)

Комментарий исходника

```
Get the default value of a parameter of type Float.
@param ParameterName The name of the Float parameter to get the default value of.
@return The default value of the provided parameter name.
```

<a id="sym-518472"></a>

## UCustomizableObject::GetEnumParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 328 · prototype

```
int32 UCustomizableObject::GetEnumParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517613)

Комментарий исходника

```
Get the default value of a parameter of type Int. 
@param ParameterName The name of the Int parameter to get the default value of.
@return The default value of the provided parameter name.
```

<a id="sym-518473"></a>

## UCustomizableObject::GetBoolParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 334 · prototype

```
bool UCustomizableObject::GetBoolParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517614)

Комментарий исходника

```
Get the default value of a parameter of type Bool.
@param ParameterName The name of the Bool parameter to get the default value of.
@return The default value of the provided parameter name.
```

<a id="sym-518474"></a>

## UCustomizableObject::GetColorParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 340 · prototype

```
FLinearColor UCustomizableObject::GetColorParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517615)

Комментарий исходника

```
Get the default value of a parameter of type Color.
@param ParameterName The name of the Color parameter to get the default value of.
@return The default value of the provided parameter name.
```

<a id="sym-518475"></a>

## UCustomizableObject::GetVectorParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 346 · prototype

```
FVector4f UCustomizableObject::GetVectorParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517616)

Комментарий исходника

```
Get the default value of a parameter of type Vector.
@param ParameterName The name of the Vector parameter to get the default value of.
@return The default value of the provided parameter name.
```

<a id="sym-518476"></a>

## UCustomizableObject::GetTransformParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 352 · prototype

```
FTransform UCustomizableObject::GetTransformParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517617)

Комментарий исходника

```
Get the default value of a parameter of type Transform.
@param ParameterName The name of the Transform parameter to get the default value of.
@return The default value of the provided parameter name.
```

<a id="sym-518477"></a>

## UCustomizableObject::GetProjectorParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 358 · prototype

```
FCustomizableObjectProjector UCustomizableObject::GetProjectorParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517618)

Комментарий исходника

```
Get the default value of a projector with the provided name
@param ParameterName The name of the parameter to get the default value of.
@return A data structure containing all the default data for the targeted projector parameter.
```

<a id="sym-518478"></a>

## UCustomizableObject::GetTextureParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 363 · prototype

```
UTexture * UCustomizableObject::GetTextureParameterDefaultValue(const FString & InParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517619)

Комментарий исходника

```
Get the default value of a parameter of type Texture.
@param InParameterName The name of the Texture parameter to get the default value of.
```

<a id="sym-518479"></a>

## UCustomizableObject::GetSkeletalMeshParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 368 · prototype

```
USkeletalMesh * UCustomizableObject::GetSkeletalMeshParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517621)

Комментарий исходника

```
Get the default value of a parameter of type Skeletal Mesh.
@param ParameterName The name of the Mesh parameter to get the default value of.
```

<a id="sym-518480"></a>

## UCustomizableObject::GetMaterialParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 373 · prototype

```
UMaterialInterface * UCustomizableObject::GetMaterialParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517620)

Комментарий исходника

```
Get the default value of a parameter of type Material.
@param ParameterName The name of the Material parameter to get the default value of.
```

<a id="sym-518481"></a>

## UCustomizableObject::GetExternalTypeParameterDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 378 · prototype

```
FInstancedStruct UCustomizableObject::GetExternalTypeParameterDefaultValue(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517622)

Комментарий исходника

```
Get the default value of a parameter of type External Type.
@param ParameterName The name of the External Type parameter to get the default value of.
@return The default value of the provided parameter name.
```

<a id="sym-518482"></a>

## UCustomizableObject::IsParameterMultidimensional

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 384 · prototype

```
bool UCustomizableObject::IsParameterMultidimensional(const FString & InParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517623)

Комментарий исходника

```
Return true if the parameter at the index provided is multidimensional.
@param InParameterName The name of the parameter to check.
@return True if the parameter is multidimensional and false if it is not.
```

<a id="sym-518483"></a>

## UCustomizableObject::Compile

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 388 · prototype

```
void UCustomizableObject::Compile(const FCompileParams & Params)
```

[Разбор связанной реализации](symbols-0518.md#sym-517624)

Комментарий исходника

```
Compile the Customizable Object.
```

<a id="sym-518484"></a>

## UCustomizableObject::ConditionalAutoCompile

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 396 · prototype

```
bool UCustomizableObject::ConditionalAutoCompile()
```

[Разбор связанной реализации](symbols-0518.md#sym-517551)

Комментарий исходника

```
DEPRECATED. Use Compile instead.

Compile the object if Automatic Compilation is enabled and has not been already compiled.
Automatic compilation can be enabled/disabled in the Mutable's Plugin Settings.
@return true if compiled
```

<a id="sym-518485"></a>

## UCustomizableObject::PostLoad

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 400 · prototype

```
void UCustomizableObject::PostLoad()
```

[Разбор связанной реализации](symbols-0518.md#sym-517533)

Комментарий исходника

```
UObject interface
```

<a id="sym-518486"></a>

## UCustomizableObject::Serialize

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 401 · prototype

```
void UCustomizableObject::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0518.md#sym-517537)

<a id="sym-518487"></a>

## UCustomizableObject::GetAssetRegistryTags

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 404 · prototype

```
void UCustomizableObject::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517525)

<a id="sym-518488"></a>

## UCustomizableObject::GetDesc

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 405 · prototype

```
FString UCustomizableObject::GetDesc()
```

[Разбор связанной реализации](symbols-0518.md#sym-517557)

<a id="sym-518489"></a>

## UCustomizableObject::IsEditorOnly

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 406 · prototype

```
bool UCustomizableObject::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517522)

<a id="sym-518490"></a>

## UCustomizableObject::PreSave

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 407 · prototype

```
void UCustomizableObject::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0518.md#sym-517526)

<a id="sym-518491"></a>

## UCustomizableObject::PostSaveRoot

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 408 · prototype

```
void UCustomizableObject::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0518.md#sym-517528)

<a id="sym-518492"></a>

## UCustomizableObject::PostRename

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 409 · prototype

```
void UCustomizableObject::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517538)

<a id="sym-518493"></a>

## UCustomizableObject::BeginCacheForCookedPlatformData

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 410 · prototype

```
void UCustomizableObject::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0518.md#sym-517539)

<a id="sym-518494"></a>

## UCustomizableObject::IsCachedCookedPlatformDataLoaded

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 411 · prototype

```
bool UCustomizableObject::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0518.md#sym-517540)

<a id="sym-518495"></a>

## UCustomizableObject::GetStateCount

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 416 · prototype

```
int32 UCustomizableObject::GetStateCount() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517568)

Комментарий исходника

```
Return the number of object states that are defined in the CustomizableObject.
```

<a id="sym-518496"></a>

## UCustomizableObject::GetStateName

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 419 · prototype

```
FString UCustomizableObject::GetStateName(int32 StateIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517569)

<a id="sym-518497"></a>

## UCustomizableObject::GetStateParameterCount

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 423 · prototype

```
int32 UCustomizableObject::GetStateParameterCount(const FString & StateName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517571)

Комментарий исходника

```
Return the number of parameters that are editable at runtime for a specific state.
```

<a id="sym-518498"></a>

## UCustomizableObject::GetStateParameterName

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 427 · prototype

```
FString UCustomizableObject::GetStateParameterName(const FString & StateName,int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517572)

Комментарий исходника

```
Return the name of one of the state's runtime parameters, by its index (from 0 to GetStateParameterCount - 1).
```

<a id="sym-518499"></a>

## UCustomizableObject::GetParameterUIMetadata

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 431 · prototype

```
FMutableParamUIMetadata UCustomizableObject::GetParameterUIMetadata(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517606)

Комментарий исходника

```
Return the metadata associated to a parameter.
```

<a id="sym-518500"></a>

## UCustomizableObject::GetEnumParameterValueUIMetadata

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 435 · prototype

```
FMutableParamUIMetadata UCustomizableObject::GetEnumParameterValueUIMetadata(const FString & ParamName,const FString & OptionName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517607)

Комментарий исходника

```
Return the metadata associated to the given enum parameter value.
```

<a id="sym-518501"></a>

## UCustomizableObject::GetEnumParameterGroupType

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 439 · prototype

```
ECustomizableObjectGroupType UCustomizableObject::GetEnumParameterGroupType(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517608)

Комментарий исходника

```
Returns the group type of the given integer parameter
```

<a id="sym-518502"></a>

## UCustomizableObject::GetStateUIMetadata

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 443 · prototype

```
FMutableStateUIMetadata UCustomizableObject::GetStateUIMetadata(const FString & StateName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517609)

Комментарий исходника

```
Return the metadata associated to a state.
```

<a id="sym-518503"></a>

## UCustomizableObject::GetEnumParameterValueDataTable

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 448 · prototype

```
TArray<TSoftObjectPtr<UDataTable>> UCustomizableObject::GetEnumParameterValueDataTable(const FString & ParamName,const FString & Value)
```

[Разбор связанной реализации](symbols-0518.md#sym-517611)

Комментарий исходника

```
Return the DataTables used by the given parameter and its value (if any).
```

<a id="sym-518504"></a>

## UCustomizableObject::GetPostCompileDelegate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 478 · prototype

```
FPostCompileDelegate & UCustomizableObject::GetPostCompileDelegate()
```

[Разбор связанной реализации](symbols-0518.md#sym-517575)

<a id="sym-518505"></a>

## UCustomizableObject::CreateInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 483 · prototype

```
UCustomizableObjectInstance * UCustomizableObject::CreateInstance()
```

[Разбор связанной реализации](symbols-0518.md#sym-517576)

Комментарий исходника

```
Create a new instance of this object. The instance parameters will be initialized with the object default values.
```

<a id="sym-518506"></a>

## UCustomizableObject::IsCompiled

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 488 · prototype

```
bool UCustomizableObject::IsCompiled() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517563)

Комментарий исходника

```
Check if the CustomizableObject asset has been compiled. This will always be true in a packaged game, but it could be false in the editor.
 It may return false due to the Customizable Object still being loaded.
```

<a id="sym-518507"></a>

## UCustomizableObject::IsLoading

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 492 · prototype

```
bool UCustomizableObject::IsLoading() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517564)

Комментарий исходника

```
Return true if the Customizable Object is still being loaded. It may take a few frames to load the Customizable Object.
```

<a id="sym-518508"></a>

## UCustomizableObject::IsChildObject

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 497 · prototype

```
bool UCustomizableObject::IsChildObject() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517530)

Комментарий исходника

```
Return true if this Customizable Object has references to a parent Customizable Object. Only root Customizable Objects will return false.
```

<a id="sym-518509"></a>

## UCustomizableObject::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 500 · prototype

```
const UCustomizableObjectPrivate * UCustomizableObject::GetPrivate() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517561)

<a id="sym-518510"></a>

## UCustomizableObject::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject.h, строка 502 · prototype

```
UCustomizableObjectPrivate * UCustomizableObject::GetPrivate()
```

[Разбор связанной реализации](symbols-0518.md#sym-517562)

<a id="sym-518511"></a>

## UCustomizableObjectExtension::GetPinTypes

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectExtension.h, строка 84 · function

```
TArray<FCustomizableObjectPinType> UCustomizableObjectExtension::GetPinTypes() const
```

AST · строки 84–84

```
84 Возвращает TArray<FCustomizableObjectPinType>()
```

<a id="sym-518512"></a>

## UCustomizableObjectExtension::GetAdditionalObjectNodePins

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectExtension.h, строка 87 · function

```
TArray<FObjectNodeInputPin> UCustomizableObjectExtension::GetAdditionalObjectNodePins() const
```

AST · строки 87–87

```
87 Возвращает TArray<FObjectNodeInputPin>()
```

<a id="sym-518513"></a>

## UCustomizableObjectExtension::OnSkeletalMeshCreated

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectExtension.h, строка 100 · function

```
void UCustomizableObjectExtension::OnSkeletalMeshCreated(FName ComponentName,USkeletalMesh * SkeletalMesh) const
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-518514"></a>

## UCustomizableObjectExtension::OnCustomizableObjectInstanceUsageUpdated

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectExtension.h, строка 105 · function

```
void UCustomizableObjectExtension::OnCustomizableObjectInstanceUsageUpdated(UCustomizableObjectInstanceUsage & Usage,TArray<TObjectPtr<const UObject>> & ExtensionData) const
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-518515"></a>

## UCustomizableObjectExtension::OnCustomizableObjectInstanceUsageDiscarded

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectExtension.h, строка 110 · function

```
void UCustomizableObjectExtension::OnCustomizableObjectInstanceUsageDiscarded(UCustomizableObjectInstanceUsage & Usage) const
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-518516"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 129 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FBakeOperationCompletedDelegate,const FCustomizableObjectInstanceBakeOutput,BakeOperationOutput)
```

Явное объявление · строки 129–129

```
Объявляет одноадресный делегат. Аргументы объявления — (FBakeOperationCompletedDelegate,const FCustomizableObjectInstanceBakeOutput,BakeOperationOutput). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-518517"></a>

## FBakingConfiguration::FBakingConfiguration

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 142 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FBakingConfiguration::FBakingConfiguration()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-518518"></a>

## FBakingConfiguration::FBakingConfiguration

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 143 · prototype

```
FBakingConfiguration::FBakingConfiguration(const FBakingConfiguration &)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-518519"></a>

## FBakingConfiguration::FBakingConfiguration

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 144 · prototype

```
FBakingConfiguration::FBakingConfiguration(FBakingConfiguration &&)
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-518520"></a>

## FBakingConfiguration::operator =

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 145 · prototype

```
FBakingConfiguration & FBakingConfiguration::operator =(const FBakingConfiguration &)
```

Явное объявление · строки 145–145

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-518521"></a>

## FBakingConfiguration::operator =

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 146 · prototype

```
FBakingConfiguration & FBakingConfiguration::operator =(FBakingConfiguration &&)
```

Явное объявление · строки 146–146

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-518522"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 248 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FInstanceUpdateDelegate,const FUpdateContext &,Result)
```

Явное объявление · строки 248–248

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstanceUpdateDelegate,const FUpdateContext &,Result). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-518523"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 249 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FInstanceUpdateNativeDelegate,const FUpdateContext &)
```

Явное объявление · строки 249–249

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstanceUpdateNativeDelegate,const FUpdateContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-518524"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 261 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FObjectInstanceUpdatedDelegate,UCustomizableObjectInstance *,Instance)
```

Явное объявление · строки 261–261

```
Объявляет многоадресный делегат. Аргументы объявления — (FObjectInstanceUpdatedDelegate,UCustomizableObjectInstance *,Instance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-518525"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 262 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FObjectInstanceUpdatedNativeDelegate,UCustomizableObjectInstance *)
```

Явное объявление · строки 262–262

```
Объявляет многоадресный делегат. Аргументы объявления — (FObjectInstanceUpdatedNativeDelegate,UCustomizableObjectInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-518526"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 276 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPreSetSkeletalMeshDelegate,const FPreSetSkeletalMeshParams &,Params)
```

Явное объявление · строки 276–276

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreSetSkeletalMeshDelegate,const FPreSetSkeletalMeshParams &,Params). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-518527"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 277 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPreSetSkeletalMeshNativeDelegate,const FPreSetSkeletalMeshParams &)
```

Явное объявление · строки 277–277

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreSetSkeletalMeshNativeDelegate,const FPreSetSkeletalMeshParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-518528"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 279 · prototype

```
DECLARE_DELEGATE_OneParam(FProjectorStateChangedDelegate,FString)
```

Явное объявление · строки 279–279

```
Объявляет одноадресный делегат. Аргументы объявления — (FProjectorStateChangedDelegate,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-518529"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 281 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FEachComponentAnimInstanceClassDelegate,FName,SlotIndex,TSubclassOf<UAnimInstance>,AnimInstClass)
```

Явное объявление · строки 281–281

```
Объявляет одноадресный делегат. Аргументы объявления — (FEachComponentAnimInstanceClassDelegate,FName,SlotIndex,TSubclassOf<UAnimInstance>,AnimInstClass). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-518530"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 283 · prototype

```
DECLARE_DELEGATE_TwoParams(FEachComponentAnimInstanceClassNativeDelegate,FName,TSubclassOf<UAnimInstance>)
```

Явное объявление · строки 283–283

```
Объявляет одноадресный делегат. Аргументы объявления — (FEachComponentAnimInstanceClassNativeDelegate,FName,TSubclassOf<UAnimInstance>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-518531"></a>

## UCustomizableObjectInstance::UCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 295 · prototype

```
UCustomizableObjectInstance::UCustomizableObjectInstance()
```

[Разбор связанной реализации](symbols-0518.md#sym-517715)

<a id="sym-518532"></a>

## UCustomizableObjectInstance::CanEditChange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 314 · prototype

```
bool UCustomizableObjectInstance::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517723)

<a id="sym-518533"></a>

## UCustomizableObjectInstance::PostTransacted

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 315 · prototype

```
void UCustomizableObjectInstance::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0518.md#sym-517724)

<a id="sym-518534"></a>

## UCustomizableObjectInstance::Serialize

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 318 · prototype

```
void UCustomizableObjectInstance::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0518.md#sym-517729)

<a id="sym-518535"></a>

## UCustomizableObjectInstance::PostLoad

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 319 · prototype

```
void UCustomizableObjectInstance::PostLoad()
```

[Разбор связанной реализации](symbols-0518.md#sym-517730)

<a id="sym-518536"></a>

## UCustomizableObjectInstance::BeginDestroy

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 320 · prototype

```
void UCustomizableObjectInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-0518.md#sym-517727)

<a id="sym-518537"></a>

## UCustomizableObjectInstance::GetDesc

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 321 · prototype

```
FString UCustomizableObjectInstance::GetDesc()
```

[Разбор связанной реализации](symbols-0518.md#sym-517731)

<a id="sym-518538"></a>

## UCustomizableObjectInstance::IsEditorOnly

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 322 · prototype

```
bool UCustomizableObjectInstance::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517725)

<a id="sym-518539"></a>

## UCustomizableObjectInstance::PostInitProperties

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 323 · prototype

```
void UCustomizableObjectInstance::PostInitProperties()
```

[Разбор связанной реализации](symbols-0518.md#sym-517726)

<a id="sym-518540"></a>

## UCustomizableObjectInstance::SetObject

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 328 · prototype

```
void UCustomizableObjectInstance::SetObject(UCustomizableObject * InObject)
```

[Разбор связанной реализации](symbols-0518.md#sym-517736)

Комментарий исходника

```
Set the CustomizableObject this instance will be generated from. 
It is usually not necessary to call this since instances are already generated from a CustomizableObject.
```

<a id="sym-518541"></a>

## UCustomizableObjectInstance::GetCustomizableObject

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 332 · prototype

```
UCustomizableObject * UCustomizableObjectInstance::GetCustomizableObject() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517737)

Комментарий исходника

```
Get the CustomizableObject that this is an instance of.
```

<a id="sym-518542"></a>

## UCustomizableObjectInstance::GetBuildParameterRelevancy

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 336 · prototype

```
bool UCustomizableObjectInstance::GetBuildParameterRelevancy() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517738)

Комментарий исходника

```
Return true if the parameter relevancy will be updated when this instance is generated.
```

<a id="sym-518543"></a>

## UCustomizableObjectInstance::SetBuildParameterRelevancy

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 340 · prototype

```
void UCustomizableObjectInstance::SetBuildParameterRelevancy(bool Value)
```

[Разбор связанной реализации](symbols-0518.md#sym-517739)

Комментарий исходника

```
Set the flag that controls if parameter relevancy will be updated when this instance is generated.
```

<a id="sym-518544"></a>

## UCustomizableObjectInstance::GetCurrentState

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 344 · prototype

```
FString UCustomizableObjectInstance::GetCurrentState() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517742)

Комментарий исходника

```
Return the name of the current CustomizableObject state this is instance is set to.
```

<a id="sym-518545"></a>

## UCustomizableObjectInstance::SetCurrentState

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 348 · prototype

```
void UCustomizableObjectInstance::SetCurrentState(const FString & StateName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517743)

Комментарий исходника

```
Set the CustomizableObject state that this instance will be generated into.
```

<a id="sym-518546"></a>

## UCustomizableObjectInstance::GetComponentMeshSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 352 · prototype

```
USkeletalMesh * UCustomizableObjectInstance::GetComponentMeshSkeletalMesh(const FName & ComponentName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517884)

Комментарий исходника

```
DEPRECATED: Use GetSkeletalMeshComponentSkeletalMesh
```

<a id="sym-518547"></a>

## UCustomizableObjectInstance::GetSkeletalMeshComponentSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 356 · prototype

```
USkeletalMesh * UCustomizableObjectInstance::GetSkeletalMeshComponentSkeletalMesh(const FName & ComponentName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517885)

Комментарий исходника

```
Given a Mesh Component name, return its generated Skeletal Mesh.
```

<a id="sym-518548"></a>

## UCustomizableObjectInstance::GetSkeletalMeshComponentOverrideMaterials

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 359 · prototype

```
TArray<UMaterialInterface * > UCustomizableObjectInstance::GetSkeletalMeshComponentOverrideMaterials(const FName & ComponentName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517871)

<a id="sym-518549"></a>

## UCustomizableObjectInstance::HasAnySkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 363 · prototype

```
bool UCustomizableObjectInstance::HasAnySkeletalMesh() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517886)

Комментарий исходника

```
Return true if a skeletal mesh has been generated for any component of this instance.
```

<a id="sym-518550"></a>

## UCustomizableObjectInstance::HasAnyParameters

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 367 · prototype

```
bool UCustomizableObjectInstance::HasAnyParameters() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517887)

Комментарий исходника

```
Return true if the instance has any parameters.
```

<a id="sym-518551"></a>

## UCustomizableObjectInstance::SetRandomValues

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 371 · prototype

```
void UCustomizableObjectInstance::SetRandomValues()
```

[Разбор связанной реализации](symbols-0518.md#sym-517848)

Комментарий исходника

```
Set random values to the parameters.
```

<a id="sym-518552"></a>

## UCustomizableObjectInstance::SetRandomValuesFromStream

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 375 · prototype

```
void UCustomizableObjectInstance::SetRandomValuesFromStream(const FRandomStream & InStream)
```

[Разбор связанной реализации](symbols-0518.md#sym-517849)

Комментарий исходника

```
Set random values to the parameters using a stream.
```

<a id="sym-518553"></a>

## UCustomizableObjectInstance::SetDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 379 · prototype

```
void UCustomizableObjectInstance::SetDefaultValue(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517850)

Комментарий исходника

```
Sets a parameter to its default value
```

<a id="sym-518554"></a>

## UCustomizableObjectInstance::SetDefaultValues

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 383 · prototype

```
void UCustomizableObjectInstance::SetDefaultValues()
```

[Разбор связанной реализации](symbols-0518.md#sym-517851)

Комментарий исходника

```
Set all parameters to their default value.
```

<a id="sym-518555"></a>

## UCustomizableObjectInstance::GetMergedAssetUserData

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 388 · prototype

```
TSet<UAssetUserData * > UCustomizableObjectInstance::GetMergedAssetUserData(const FName & ComponentName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517898)

Комментарий исходника

```
Returns the AssetUserData that was gathered from all the constituent mesh parts during the last update. 
It requires that the CustomizableObject had the bEnableAssetUserDataMerge set to true during compilation.
```

<a id="sym-518556"></a>

## UCustomizableObjectInstance::UpdateSkeletalMeshAsync

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 392 · prototype

```
void UCustomizableObjectInstance::UpdateSkeletalMeshAsync(bool bIgnoreCloseDist=false,bool bForceHighPriority=false)
```

[Разбор связанной реализации](symbols-0518.md#sym-517762)

Комментарий исходника

```
Generate the instance with the current parameters and update all the components Skeletal Meshes asynchronously.
```

<a id="sym-518557"></a>

## UCustomizableObjectInstance::UpdateSkeletalMeshAsyncResult

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 397 · prototype

```
void UCustomizableObjectInstance::UpdateSkeletalMeshAsyncResult(FInstanceUpdateDelegate Callback,bool bIgnoreCloseDist=false,bool bForceHighPriority=false)
```

[Разбор связанной реализации](symbols-0518.md#sym-517763)

Комментарий исходника

```
Generate the instance with the current parameters and update all the components Skeletal Meshes asynchronously.
Callback will be called once the update finishes, even if it fails.
```

<a id="sym-518558"></a>

## UCustomizableObjectInstance::UpdateSkeletalMeshAsyncResult

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 399 · prototype

```
void UCustomizableObjectInstance::UpdateSkeletalMeshAsyncResult(FInstanceUpdateNativeDelegate Callback,bool bIgnoreCloseDist=false,bool bForceHighPriority=false)
```

[Разбор связанной реализации](symbols-0518.md#sym-517764)

<a id="sym-518559"></a>

## UCustomizableObjectInstance::Clone

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 403 · prototype

```
UCustomizableObjectInstance * UCustomizableObjectInstance::Clone()
```

[Разбор связанной реализации](symbols-0518.md#sym-517776)

Комментарий исходника

```
Clones the instance creating a new identical transient instance.
```

<a id="sym-518560"></a>

## UCustomizableObjectInstance::CloneStatic

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 407 · prototype

```
UCustomizableObjectInstance * UCustomizableObjectInstance::CloneStatic(UObject * Outer)
```

[Разбор связанной реализации](symbols-0518.md#sym-517777)

Комментарий исходника

```
Clones the instance creating a new identical static instance with the given Outer.
```

<a id="sym-518561"></a>

## UCustomizableObjectInstance::CopyParametersFromInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 411 · prototype

```
void UCustomizableObjectInstance::CopyParametersFromInstance(UCustomizableObjectInstance * Instance)
```

[Разбор связанной реализации](symbols-0518.md#sym-517778)

Комментарий исходника

```
Copy parameters from the given Instance.
```

<a id="sym-518562"></a>

## UCustomizableObjectInstance::DestroyLiveUpdateInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 414 · prototype

```
void UCustomizableObjectInstance::DestroyLiveUpdateInstance()
```

[Разбор связанной реализации](symbols-0518.md#sym-517728)

Комментарий исходника

```
Destroy the Mutable Core Live Update Instance attached to this (if exists).
```

<a id="sym-518563"></a>

## UCustomizableObjectInstance::IsParameterRelevant

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 418 · prototype

```
bool UCustomizableObjectInstance::IsParameterRelevant(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517747)

Комментарий исходника

```
Return true if the given parameter has any effect in the current object state, and considering the current values of the other parameters.
```

<a id="sym-518564"></a>

## UCustomizableObjectInstance::IsParameterDirty

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 422 · prototype

```
bool UCustomizableObjectInstance::IsParameterDirty(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517748)

Комментарий исходника

```
Return true if the parameter has changed but the Instance has not yet been updated.
```

<a id="sym-518565"></a>

## UCustomizableObjectInstance::GetProjectorValueRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 426 · prototype

```
int32 UCustomizableObjectInstance::GetProjectorValueRange(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517732)

Комментарий исходника

```
For multidimensional parameters, return the number of dimensions that the given projector parameter supports.
```

<a id="sym-518566"></a>

## UCustomizableObjectInstance::GetIntValueRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 430 · prototype

```
int32 UCustomizableObjectInstance::GetIntValueRange(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517733)

Комментарий исходника

```
For multidimensional parameters, return the number of dimensions that the given int parameter supports.
```

<a id="sym-518567"></a>

## UCustomizableObjectInstance::GetFloatValueRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 434 · prototype

```
int32 UCustomizableObjectInstance::GetFloatValueRange(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517734)

Комментарий исходника

```
For multidimensional parameters, return the number of dimensions that the given float parameter supports.
```

<a id="sym-518568"></a>

## UCustomizableObjectInstance::GetTextureValueRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 438 · prototype

```
int32 UCustomizableObjectInstance::GetTextureValueRange(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517735)

Комментарий исходника

```
For multidimensional parameters, return the number of dimensions that the given texture parameter supports.
```

<a id="sym-518569"></a>

## UCustomizableObjectInstance::GetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 442 · prototype

```
const FString & UCustomizableObjectInstance::GetIntParameterSelectedOption(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517792)

Комментарий исходника

```
DEPRECATED. Use GetEnumParameterSelectedOption instead.
```

<a id="sym-518570"></a>

## UCustomizableObjectInstance::GetEnumParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 446 · prototype

```
const FString & UCustomizableObjectInstance::GetEnumParameterSelectedOption(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517793)

Комментарий исходника

```
Return the name of the option currently set in the given parameter.
```

<a id="sym-518571"></a>

## UCustomizableObjectInstance::SetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 450 · prototype

```
void UCustomizableObjectInstance::SetIntParameterSelectedOption(const FString & ParamName,const FString & SelectedOptionName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517794)

Комментарий исходника

```
DEPRECATED. Use SetEnumParameterSelectedOption instead.
```

<a id="sym-518572"></a>

## UCustomizableObjectInstance::SetEnumParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 454 · prototype

```
void UCustomizableObjectInstance::SetEnumParameterSelectedOption(const FString & ParamName,const FString & SelectedOptionName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517795)

Комментарий исходника

```
Set the currently selected option value for the given parameter, by parameter name and option name.
```

<a id="sym-518573"></a>

## UCustomizableObjectInstance::GetFloatParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 458 · prototype

```
float UCustomizableObjectInstance::GetFloatParameterSelectedOption(const FString & FloatParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517796)

Комментарий исходника

```
Gets the value of a float parameter with name "FloatParamName".
```

<a id="sym-518574"></a>

## UCustomizableObjectInstance::SetFloatParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 462 · prototype

```
void UCustomizableObjectInstance::SetFloatParameterSelectedOption(const FString & FloatParamName,float FloatValue,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517797)

Комментарий исходника

```
Sets the float value "FloatValue" of a float parameter with index "FloatParamIndex".
```

<a id="sym-518575"></a>

## UCustomizableObjectInstance::GetTextureParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 466 · prototype

```
UTexture * UCustomizableObjectInstance::GetTextureParameterSelectedOption(const FString & TextureParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517798)

Комментарий исходника

```
Gets the value of a texture parameter with name "TextureParamName".
```

<a id="sym-518576"></a>

## UCustomizableObjectInstance::SetTextureParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 470 · prototype

```
void UCustomizableObjectInstance::SetTextureParameterSelectedOption(const FString & TextureParamName,UTexture * TextureValue,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517799)

Комментарий исходника

```
Sets the texture value "TextureValue" of a texture parameter with index "TextureParamIndex".
```

<a id="sym-518577"></a>

## UCustomizableObjectInstance::GetSkeletalMeshParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 474 · prototype

```
USkeletalMesh * UCustomizableObjectInstance::GetSkeletalMeshParameterSelectedOption(const FString & SkeletalMeshParamName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517800)

Комментарий исходника

```
Gets the value of a Skeletal Mesh parameter with name "SkeletalMeshParamName".
```

<a id="sym-518578"></a>

## UCustomizableObjectInstance::SetSkeletalMeshParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 478 · prototype

```
void UCustomizableObjectInstance::SetSkeletalMeshParameterSelectedOption(const FString & SkeletalMeshParamName,USkeletalMesh * SkeletalMeshValue,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517801)

Комментарий исходника

```
Sets the Skeletal Mesh value "SkeletalMeshValue" of a Skeletal Mesh parameter with index "SkeletalMeshParamName".
```

<a id="sym-518579"></a>

## UCustomizableObjectInstance::GetMaterialParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 482 · prototype

```
UMaterialInterface * UCustomizableObjectInstance::GetMaterialParameterSelectedOption(const FString & MaterialParamName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517802)

Комментарий исходника

```
Gets the value of a Material parameter with name "MaterialParamName".
```

<a id="sym-518580"></a>

## UCustomizableObjectInstance::SetMaterialParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 486 · prototype

```
void UCustomizableObjectInstance::SetMaterialParameterSelectedOption(const FString & MaterialParamName,UMaterialInterface * MaterialValue,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517803)

Комментарий исходника

```
Sets the Material value "MaterialParamName" of a Material parameter with index "MaterialParamName".
```

<a id="sym-518581"></a>

## UCustomizableObjectInstance::GetExternalTypeParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 490 · prototype

```
FInstancedStruct UCustomizableObjectInstance::GetExternalTypeParameterSelectedOption(const FString & ExternalTypeParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517804)

Комментарий исходника

```
Gets the value of an External Type parameter with name "ExternalTypeParamName".
```

<a id="sym-518582"></a>

## UCustomizableObjectInstance::SetExternalTypeParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 494 · prototype

```
void UCustomizableObjectInstance::SetExternalTypeParameterSelectedOption(const FString & ExternalTypeParamName,const FInstancedStruct & ExternalTypeValue,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517805)

Комментарий исходника

```
Sets the External Type value "ExternalTypeValue" of an External Type parameter with name "ExternalTypeParamName".
```

<a id="sym-518583"></a>

## UCustomizableObjectInstance::GetColorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 498 · prototype

```
FLinearColor UCustomizableObjectInstance::GetColorParameterSelectedOption(const FString & ColorParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517806)

Комментарий исходника

```
Gets the value of a color parameter with name "ColorParamName".
```

<a id="sym-518584"></a>

## UCustomizableObjectInstance::SetColorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 502 · prototype

```
void UCustomizableObjectInstance::SetColorParameterSelectedOption(const FString & ColorParamName,const FLinearColor & ColorValue)
```

[Разбор связанной реализации](symbols-0518.md#sym-517807)

Комментарий исходника

```
Sets the color value "ColorValue" of a color parameter with index "ColorParamIndex".
```

<a id="sym-518585"></a>

## UCustomizableObjectInstance::GetBoolParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 506 · prototype

```
bool UCustomizableObjectInstance::GetBoolParameterSelectedOption(const FString & BoolParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517808)

Комментарий исходника

```
Gets the bool value of a bool parameter with name "BoolParamName".
```

<a id="sym-518586"></a>

## UCustomizableObjectInstance::SetBoolParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 510 · prototype

```
void UCustomizableObjectInstance::SetBoolParameterSelectedOption(const FString & BoolParamName,bool BoolValue)
```

[Разбор связанной реализации](symbols-0518.md#sym-517809)

Комментарий исходника

```
Sets the bool value "BoolValue" of a bool parameter with name "BoolParamName".
```

<a id="sym-518587"></a>

## UCustomizableObjectInstance::GetVectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 514 · prototype

```
FVector4f UCustomizableObjectInstance::GetVectorParameterSelectedOption(const FString & VectorParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517810)

Комментарий исходника

```
Gets the Vector value of a Vector parameter with name "VectorParamName".
```

<a id="sym-518588"></a>

## UCustomizableObjectInstance::SetVectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 518 · prototype

```
void UCustomizableObjectInstance::SetVectorParameterSelectedOption(const FString & VectorParamName,const FVector4f & VectorValue)
```

[Разбор связанной реализации](symbols-0518.md#sym-517811)

Комментарий исходника

```
Sets the Vector value "VectorValue" of a Vector parameter with name "VectorParamName".
```

<a id="sym-518589"></a>

## UCustomizableObjectInstance::GetTransformParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 522 · prototype

```
FTransform UCustomizableObjectInstance::GetTransformParameterSelectedOption(const FString & TransformParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517812)

Комментарий исходника

```
Gets the value of a transform parameter with name "TransformParamName".
```

<a id="sym-518590"></a>

## UCustomizableObjectInstance::SetTransformParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 526 · prototype

```
void UCustomizableObjectInstance::SetTransformParameterSelectedOption(const FString & TransformParamName,const FTransform & TransformValue)
```

[Разбор связанной реализации](symbols-0518.md#sym-517813)

Комментарий исходника

```
Sets the transform value "TransformValue" of a transform parameter with name "TransformParamName".
```

<a id="sym-518591"></a>

## UCustomizableObjectInstance::SetProjectorValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 531 · prototype

```
void UCustomizableObjectInstance::SetProjectorValue(const FString & ProjectorParamName,const FVector & OutPos,const FVector & OutDirection,const FVector & OutUp,const FVector & OutScale,float OutAngle,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517814)

Комментарий исходника

```
Sets the projector values of a projector parameter with index "ProjectorParamIndex".
```

<a id="sym-518592"></a>

## UCustomizableObjectInstance::SetProjectorPosition

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 539 · prototype

```
void UCustomizableObjectInstance::SetProjectorPosition(const FString & ProjectorParamName,const FVector & Pos,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517815)

Комментарий исходника

```
Set only the projector position keeping the rest of values.
```

<a id="sym-518593"></a>

## UCustomizableObjectInstance::SetProjectorDirection

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 544 · prototype

```
void UCustomizableObjectInstance::SetProjectorDirection(const FString & ProjectorParamName,const FVector & Direction,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517816)

Комментарий исходника

```
Set only the projector direction vector keeping the rest of values.
```

<a id="sym-518594"></a>

## UCustomizableObjectInstance::SetProjectorUp

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 549 · prototype

```
void UCustomizableObjectInstance::SetProjectorUp(const FString & ProjectorParamName,const FVector & Up,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517817)

Комментарий исходника

```
Set only the projector up vector keeping the rest of values.
```

<a id="sym-518595"></a>

## UCustomizableObjectInstance::SetProjectorScale

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 554 · prototype

```
void UCustomizableObjectInstance::SetProjectorScale(const FString & ProjectorParamName,const FVector & Scale,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517818)

Комментарий исходника

```
Set only the projector scale keeping the rest of values.
```

<a id="sym-518596"></a>

## UCustomizableObjectInstance::SetProjectorAngle

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 559 · prototype

```
void UCustomizableObjectInstance::SetProjectorAngle(const FString & ProjectorParamName,float Angle,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517819)

Комментарий исходника

```
Set only the cylindrical projector angle keeping the rest of values.
```

<a id="sym-518597"></a>

## UCustomizableObjectInstance::SetProjectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 562 · prototype

```
void UCustomizableObjectInstance::SetProjectorParameterSelectedOption(const FString & ProjectorParamName,const FCustomizableObjectProjector & ProjectorValue,const int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517820)

<a id="sym-518598"></a>

## UCustomizableObjectInstance::GetProjectorValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 567 · prototype

```
void UCustomizableObjectInstance::GetProjectorValue(const FString & ProjectorParamName,FVector & OutPos,FVector & OutDirection,FVector & OutUp,FVector & OutScale,float & OutAngle,ECustomizableObjectProjectorType & OutType,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517821)

Комментарий исходника

```
Get the projector values of a projector parameter with index "ProjectorParamIndex".
```

<a id="sym-518599"></a>

## UCustomizableObjectInstance::GetProjectorValueF

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 573 · prototype

```
void UCustomizableObjectInstance::GetProjectorValueF(const FString & ProjectorParamName,FVector3f & Pos,FVector3f & Direction,FVector3f & Up,FVector3f & Scale,float & Angle,ECustomizableObjectProjectorType & Type,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517822)

<a id="sym-518600"></a>

## UCustomizableObjectInstance::GetProjectorPosition

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 581 · prototype

```
FVector UCustomizableObjectInstance::GetProjectorPosition(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517823)

Комментарий исходника

```
Get the current projector position for the parameter with the given name.
```

<a id="sym-518601"></a>

## UCustomizableObjectInstance::GetProjectorDirection

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 586 · prototype

```
FVector UCustomizableObjectInstance::GetProjectorDirection(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517824)

Комментарий исходника

```
Get the current projector direction vector for the parameter with the given name.
```

<a id="sym-518602"></a>

## UCustomizableObjectInstance::GetProjectorUp

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 591 · prototype

```
FVector UCustomizableObjectInstance::GetProjectorUp(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517825)

Комментарий исходника

```
Get the current projector up vector for the parameter with the given name.
```

<a id="sym-518603"></a>

## UCustomizableObjectInstance::GetProjectorScale

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 596 · prototype

```
FVector UCustomizableObjectInstance::GetProjectorScale(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517826)

Комментарий исходника

```
Get the current projector scale for the parameter with the given name.
```

<a id="sym-518604"></a>

## UCustomizableObjectInstance::GetProjectorAngle

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 601 · prototype

```
float UCustomizableObjectInstance::GetProjectorAngle(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517827)

Комментарий исходника

```
Get the current cylindrical projector angle for the parameter with the given name.
```

<a id="sym-518605"></a>

## UCustomizableObjectInstance::GetProjectorParameterType

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 606 · prototype

```
ECustomizableObjectProjectorType UCustomizableObjectInstance::GetProjectorParameterType(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517828)

Комментарий исходника

```
Get the current projector type for the parameter with the given name.
```

<a id="sym-518606"></a>

## UCustomizableObjectInstance::GetProjector

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 610 · prototype

```
FCustomizableObjectProjector UCustomizableObjectInstance::GetProjector(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517829)

Комментарий исходника

```
Get the current projector for the parameter with the given name.
```

<a id="sym-518607"></a>

## UCustomizableObjectInstance::GetProjectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 614 · prototype

```
FCustomizableObjectProjector UCustomizableObjectInstance::GetProjectorParameterSelectedOption(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517830)

Комментарий исходника

```
Get the current projector for the parameter with the given name.
```

<a id="sym-518608"></a>

## UCustomizableObjectInstance::ContainsIntParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 618 · prototype

```
bool UCustomizableObjectInstance::ContainsIntParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517831)

Комментарий исходника

```
DEPRECATED. Use ContainsEnumParameter instead.
```

<a id="sym-518609"></a>

## UCustomizableObjectInstance::ContainsEnumParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 622 · prototype

```
bool UCustomizableObjectInstance::ContainsEnumParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517832)

Комментарий исходника

```
Return true if the Int Parameter exists.
```

<a id="sym-518610"></a>

## UCustomizableObjectInstance::ContainsFloatParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 626 · prototype

```
bool UCustomizableObjectInstance::ContainsFloatParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517833)

Комментарий исходника

```
Return true if the Float Parameter exists.
```

<a id="sym-518611"></a>

## UCustomizableObjectInstance::ContainsTextureParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 630 · prototype

```
bool UCustomizableObjectInstance::ContainsTextureParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517834)

Комментарий исходника

```
Return true if the Texture Parameter exists.
```

<a id="sym-518612"></a>

## UCustomizableObjectInstance::ContainsSkeletalMeshParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 634 · prototype

```
bool UCustomizableObjectInstance::ContainsSkeletalMeshParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517835)

Комментарий исходника

```
Return true if the Skeletal Mesh Parameter exists.
```

<a id="sym-518613"></a>

## UCustomizableObjectInstance::ContainsMaterialParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 638 · prototype

```
bool UCustomizableObjectInstance::ContainsMaterialParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517836)

Комментарий исходника

```
Return true if the Material Parameter exists.
```

<a id="sym-518614"></a>

## UCustomizableObjectInstance::ContainsExternalTypeParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 642 · prototype

```
bool UCustomizableObjectInstance::ContainsExternalTypeParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517837)

Комментарий исходника

```
Return true if the External Type Parameter exists.
```

<a id="sym-518615"></a>

## UCustomizableObjectInstance::ContainsBoolParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 646 · prototype

```
bool UCustomizableObjectInstance::ContainsBoolParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517838)

Комментарий исходника

```
Return true if the Bool Parameter exists.
```

<a id="sym-518616"></a>

## UCustomizableObjectInstance::ContainsColorParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 650 · prototype

```
bool UCustomizableObjectInstance::ContainsColorParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517839)

Комментарий исходника

```
Return true if the Color Parameter exists.
```

<a id="sym-518617"></a>

## UCustomizableObjectInstance::ContainsVectorParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 654 · prototype

```
bool UCustomizableObjectInstance::ContainsVectorParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517840)

Комментарий исходника

```
Return true if the Vector Parameter exists.
```

<a id="sym-518618"></a>

## UCustomizableObjectInstance::ContainsProjectorParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 658 · prototype

```
bool UCustomizableObjectInstance::ContainsProjectorParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517841)

Комментарий исходника

```
Return true if the Projector Parameter exists.
```

<a id="sym-518619"></a>

## UCustomizableObjectInstance::ContainsTransformParameter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 662 · prototype

```
bool UCustomizableObjectInstance::ContainsTransformParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517842)

Комментарий исходника

```
Return true if the Transform Parameter exists.
```

<a id="sym-518620"></a>

## UCustomizableObjectInstance::AddValueToIntRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 667 · prototype

```
int32 UCustomizableObjectInstance::AddValueToIntRange(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517779)

Комментарий исходника

```
Increases the range of values of the integer with ParamName and returns the index of the new integer value, -1 otherwise.
The added value is initialized with the first integer option and is the last one of the range.
```

<a id="sym-518621"></a>

## UCustomizableObjectInstance::AddValueToFloatRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 672 · prototype

```
int32 UCustomizableObjectInstance::AddValueToFloatRange(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517780)

Комментарий исходника

```
Increases the range of values of the float with ParamName, returns the index of the new float value, -1 otherwise.
The added value is initialized with 0.5f and is the last one of the range.
```

<a id="sym-518622"></a>

## UCustomizableObjectInstance::AddValueToProjectorRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 677 · prototype

```
int32 UCustomizableObjectInstance::AddValueToProjectorRange(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517781)

Комментарий исходника

```
Increases the range of values of the projector with ParamName, returns the index of the new projector value, -1 otherwise.
The added value is initialized with the default projector as set up in the editor and is the last one of the range.
```

<a id="sym-518623"></a>

## UCustomizableObjectInstance::RemoveValueFromIntRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 682 · prototype

```
int32 UCustomizableObjectInstance::RemoveValueFromIntRange(const FString & ParamName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517782)

Комментарий исходника

```
Remove the FRangeIndex element of the integer range of values from the parameter ParamName. If RangeValue is -1 removes the last of the integer range of values.
Returns the index of the last valid integer, -1 if no values left.
```

<a id="sym-518624"></a>

## UCustomizableObjectInstance::RemoveValueFromFloatRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 687 · prototype

```
int32 UCustomizableObjectInstance::RemoveValueFromFloatRange(const FString & ParamName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517783)

Комментарий исходника

```
Remove the FRangeIndex element of the float range of values from the parameter ParamName. If RangeValue is -1 removes the last of the float range of values.
Returns the index of the last valid float, -1 if no values left.
```

<a id="sym-518625"></a>

## UCustomizableObjectInstance::RemoveValueFromProjectorRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 692 · prototype

```
int32 UCustomizableObjectInstance::RemoveValueFromProjectorRange(const FString & ParamName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517784)

Комментарий исходника

```
Remove the FRangeIndex element of the projector range of values from the parameter ParamName. If RangeValue is -1 removes the last of the projector range of values.
Returns the index of the last valid projector, -1 if no values left.
```

<a id="sym-518626"></a>

## UCustomizableObjectInstance::MultilayerProjectorNumLayers

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 702 · prototype

```
int32 UCustomizableObjectInstance::MultilayerProjectorNumLayers(const FName & ProjectorParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517785)

Комментарий исходника

```
See FMultilayerProjector::NumLayers.
```

<a id="sym-518627"></a>

## UCustomizableObjectInstance::MultilayerProjectorCreateLayer

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 706 · prototype

```
void UCustomizableObjectInstance::MultilayerProjectorCreateLayer(const FName & ProjectorParamName,int32 Index)
```

[Разбор связанной реализации](symbols-0518.md#sym-517786)

Комментарий исходника

```
See FMultilayerProjector::CreateLayer.
```

<a id="sym-518628"></a>

## UCustomizableObjectInstance::MultilayerProjectorRemoveLayerAt

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 710 · prototype

```
void UCustomizableObjectInstance::MultilayerProjectorRemoveLayerAt(const FName & ProjectorParamName,int32 Index)
```

[Разбор связанной реализации](symbols-0518.md#sym-517787)

Комментарий исходника

```
See FMultilayerProjector::RemoveLayerAt.
```

<a id="sym-518629"></a>

## UCustomizableObjectInstance::MultilayerProjectorGetLayer

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 714 · prototype

```
FMultilayerProjectorLayer UCustomizableObjectInstance::MultilayerProjectorGetLayer(const FName & ProjectorParamName,int32 Index) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517788)

Комментарий исходника

```
See FMultilayerProjector::GetLayer.
```

<a id="sym-518630"></a>

## UCustomizableObjectInstance::MultilayerProjectorUpdateLayer

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 718 · prototype

```
void UCustomizableObjectInstance::MultilayerProjectorUpdateLayer(const FName & ProjectorParamName,int32 Index,const FMultilayerProjectorLayer & Layer)
```

[Разбор связанной реализации](symbols-0518.md#sym-517789)

Комментарий исходника

```
See FMultilayerProjector::UpdateLayer.
```

<a id="sym-518631"></a>

## UCustomizableObjectInstance::GetComponentNames

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 725 · prototype

```
TArray<FName> UCustomizableObjectInstance::GetComponentNames() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517888)

Комментарий исходника

```
Return the list of names of components generated for this instance. 
This only has values when the instance has been completely generated.
```

<a id="sym-518632"></a>

## UCustomizableObjectInstance::GetAnimBP

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 731 · prototype

```
TSubclassOf<UAnimInstance> UCustomizableObjectInstance::GetAnimBP(FName ComponentName,const FName & Slot) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517889)

Комментарий исходника

```
Returns the animation BP for the parameter component and slot, gathered from all the meshes that compose this instance.
```

<a id="sym-518633"></a>

## UCustomizableObjectInstance::GetAnimationGameplayTags

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 735 · prototype

```
FGameplayTagContainer UCustomizableObjectInstance::GetAnimationGameplayTags() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517891)

Комментарий исходника

```
Return the list of tags for this instance.
```

<a id="sym-518634"></a>

## UCustomizableObjectInstance::ForEachComponentAnimInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 739 · prototype

```
void UCustomizableObjectInstance::ForEachComponentAnimInstance(FName ComponentName,FEachComponentAnimInstanceClassDelegate Delegate) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517893)

Комментарий исходника

```
Execute a delegate for each animation instance involved in this customizable object instance.
```

<a id="sym-518635"></a>

## UCustomizableObjectInstance::ForEachComponentAnimInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 741 · prototype

```
void UCustomizableObjectInstance::ForEachComponentAnimInstance(FName ComponentName,FEachComponentAnimInstanceClassNativeDelegate Delegate) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517894)

<a id="sym-518636"></a>

## UCustomizableObjectInstance::AnimInstanceNeedsFixup

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 744 · prototype

```
bool UCustomizableObjectInstance::AnimInstanceNeedsFixup(TSubclassOf<UAnimInstance> AnimInstance) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517895)

Комментарий исходника

```
Check if the given UAnimInstance class requires to be fixed up.
```

<a id="sym-518637"></a>

## UCustomizableObjectInstance::AnimInstanceFixup

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 747 · prototype

```
void UCustomizableObjectInstance::AnimInstanceFixup(UAnimInstance * AnimInstance) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517896)

Комментарий исходника

```
Fix the given UAnimInstance instance.
```

<a id="sym-518638"></a>

## UCustomizableObjectInstance::SaveDescriptor

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 750 · prototype

```
void UCustomizableObjectInstance::SaveDescriptor(FArchive & CustomizableObjectDescriptor,bool bUseCompactDescriptor)
```

[Разбор связанной реализации](symbols-0518.md#sym-517790)

Комментарий исходника

```
See FCustomizableObjectInstanceDescriptor::SaveDescriptor.
```

<a id="sym-518639"></a>

## UCustomizableObjectInstance::LoadDescriptor

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 753 · prototype

```
void UCustomizableObjectInstance::LoadDescriptor(FArchive & CustomizableObjectDescriptor)
```

[Разбор связанной реализации](symbols-0518.md#sym-517791)

Комментарий исходника

```
See FCustomizableObjectInstanceDescriptor::LoadDescriptor.
```

<a id="sym-518640"></a>

## UCustomizableObjectInstance::SetReplacePhysicsAssets

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 757 · prototype

```
void UCustomizableObjectInstance::SetReplacePhysicsAssets(bool bReplaceEnabled)
```

[Разбор связанной реализации](symbols-0518.md#sym-517881)

Комментарий исходника

```
Enable physics asset replacement so that generated skeletal meshes have the merged physics assets of their skeletal mesh parts and reference mesh.
```

<a id="sym-518641"></a>

## UCustomizableObjectInstance::SetKeepOwnershipOfGeneratedResources

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 761 · prototype

```
void UCustomizableObjectInstance::SetKeepOwnershipOfGeneratedResources(bool bEnabled)
```

[Разбор связанной реализации](symbols-0518.md#sym-517882)

Комментарий исходника

```
If true, Mutable will keep the ownership of the generated resources. This means that Mutable may decide to modify or reuse them for performance considerations.
```

<a id="sym-518642"></a>

## UCustomizableObjectInstance::Bake

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 769 · prototype

```
void UCustomizableObjectInstance::Bake(const FBakingConfiguration & InBakingConfiguration)
```

[Разбор связанной реализации](symbols-0518.md#sym-517883)

Комментарий исходника

```
Performs the baking of the instance resources in an async fashion. Bind yourself to the callback present in InBakingConfiguration to get notified in case it fails
@param InBakingConfiguration The configuration to be using for the baking operation
```

<a id="sym-518643"></a>

## UCustomizableObjectInstance::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstance.h, строка 772 · prototype

```
UCustomizableInstancePrivate * UCustomizableObjectInstance::GetPrivate() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517856)

<a id="sym-518644"></a>

## UCustomizableObjectInstanceUserData::GetAnimationGameplayTags

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceAssetUserData.h, строка 36 · prototype

```
const FGameplayTagContainer & UCustomizableObjectInstanceUserData::GetAnimationGameplayTags() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517904)

Комментарий исходника

```
Return the list of tags for this instance.
```

<a id="sym-518645"></a>

## UCustomizableObjectInstanceUserData::SetAnimationGameplayTags

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceAssetUserData.h, строка 40 · prototype

```
void UCustomizableObjectInstanceUserData::SetAnimationGameplayTags(const FGameplayTagContainer & InstanceTags)
```

[Разбор связанной реализации](symbols-0518.md#sym-517905)

Комментарий исходника

```
Sets the list of tags for this instance.
```

<a id="sym-518646"></a>

## UCustomizableObjectInstanceUserData::Merge

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceAssetUserData.h, строка 42 · prototype

```
bool UCustomizableObjectInstanceUserData::Merge(const TNotNull<UAssetUserData * > Other)
```

[Разбор связанной реализации](symbols-0518.md#sym-517906)

<a id="sym-518647"></a>

## FCustomizableObjectInstanceDescriptor::FCustomizableObjectInstanceDescriptor

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 46 · prototype

```
FCustomizableObjectInstanceDescriptor::FCustomizableObjectInstanceDescriptor()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-518648"></a>

## FCustomizableObjectInstanceDescriptor::FCustomizableObjectInstanceDescriptor

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 48 · prototype

```
UE_API FCustomizableObjectInstanceDescriptor::FCustomizableObjectInstanceDescriptor(UCustomizableObject & Object)
```

[Разбор связанной реализации](symbols-0518.md#sym-517910)

<a id="sym-518649"></a>

## FCustomizableObjectInstanceDescriptor::SaveDescriptor

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 56 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SaveDescriptor(FArchive & Ar,bool bUseCompactDescriptor)
```

[Разбор связанной реализации](symbols-0518.md#sym-517911)

Комментарий исходника

```
Serialize this object. 

Backwards compatibility is not guaranteed.
Multilayer Projectors not supported.

@param bUseCompactDescriptor If true it assumes the compiled objects are the same on both ends of the serialisation
```

<a id="sym-518650"></a>

## FCustomizableObjectInstanceDescriptor::LoadDescriptor

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 64 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::LoadDescriptor(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0518.md#sym-517915)

Комментарий исходника

```
Deserialize this object.

Backwards compatibility is not guaranteed.
Multilayer Projectors not supported
```

<a id="sym-518651"></a>

## FCustomizableObjectInstanceDescriptor::GetCustomizableObject

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 67 · prototype

```
UE_API UCustomizableObject * FCustomizableObjectInstanceDescriptor::GetCustomizableObject() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517919)

Комментарий исходника

```
Could return nullptr in some rare situations, so check first
```

<a id="sym-518652"></a>

## FCustomizableObjectInstanceDescriptor::SetCustomizableObject

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 69 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetCustomizableObject(UCustomizableObject * InCustomizableObject)
```

[Разбор связанной реализации](symbols-0518.md#sym-517920)

<a id="sym-518653"></a>

## FCustomizableObjectInstanceDescriptor::GetBuildParameterRelevancy

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 71 · prototype

```
UE_API bool FCustomizableObjectInstanceDescriptor::GetBuildParameterRelevancy() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517921)

<a id="sym-518654"></a>

## FCustomizableObjectInstanceDescriptor::SetBuildParameterRelevancy

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 73 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetBuildParameterRelevancy(bool Value)
```

[Разбор связанной реализации](symbols-0518.md#sym-517922)

<a id="sym-518655"></a>

## FCustomizableObjectInstanceDescriptor::ReloadParameters

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 76 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::ReloadParameters()
```

[Разбор связанной реализации](symbols-0518.md#sym-517926)

Комментарий исходника

```
Update all parameters to be up to date with the Mutable Core parameters.
```

<a id="sym-518656"></a>

## FCustomizableObjectInstanceDescriptor::HasAnyParameters

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 82 · prototype

```
UE_API bool FCustomizableObjectInstanceDescriptor::HasAnyParameters() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517939)

<a id="sym-518657"></a>

## FCustomizableObjectInstanceDescriptor::GetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 84 · prototype

```
UE_API const FString & FCustomizableObjectInstanceDescriptor::GetIntParameterSelectedOption(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517941)

<a id="sym-518658"></a>

## FCustomizableObjectInstanceDescriptor::SetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 86 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetIntParameterSelectedOption(int32 IntParamIndex,const FString & SelectedOption,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517942)

<a id="sym-518659"></a>

## FCustomizableObjectInstanceDescriptor::SetIntParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 88 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetIntParameterSelectedOption(const FString & ParamName,const FString & SelectedOptionName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517943)

<a id="sym-518660"></a>

## FCustomizableObjectInstanceDescriptor::GetFloatParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 90 · prototype

```
UE_API float FCustomizableObjectInstanceDescriptor::GetFloatParameterSelectedOption(const FString & FloatParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517944)

<a id="sym-518661"></a>

## FCustomizableObjectInstanceDescriptor::SetFloatParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 92 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetFloatParameterSelectedOption(const FString & FloatParamName,float FloatValue,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517945)

<a id="sym-518662"></a>

## FCustomizableObjectInstanceDescriptor::GetTextureParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 94 · prototype

```
UE_API UTexture * FCustomizableObjectInstanceDescriptor::GetTextureParameterSelectedOption(const FString & TextureParamName,int32 RangeIndex) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517946)

<a id="sym-518663"></a>

## FCustomizableObjectInstanceDescriptor::SetTextureParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 96 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetTextureParameterSelectedOption(const FString & TextureParamName,UTexture * TextureValue,int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0518.md#sym-517947)

<a id="sym-518664"></a>

## FCustomizableObjectInstanceDescriptor::GetSkeletalMeshParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 98 · prototype

```
UE_API USkeletalMesh * FCustomizableObjectInstanceDescriptor::GetSkeletalMeshParameterSelectedOption(const FString & SkeletalMeshParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517948)

<a id="sym-518665"></a>

## FCustomizableObjectInstanceDescriptor::SetSkeletalMeshParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 100 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetSkeletalMeshParameterSelectedOption(const FString & SkeletalMeshParamName,USkeletalMesh * SkeletalMeshValue,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517949)

<a id="sym-518666"></a>

## FCustomizableObjectInstanceDescriptor::GetMaterialParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 102 · prototype

```
UE_API UMaterialInterface * FCustomizableObjectInstanceDescriptor::GetMaterialParameterSelectedOption(const FString & MaterialMeshParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517950)

<a id="sym-518667"></a>

## FCustomizableObjectInstanceDescriptor::GetExternalTypeParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 104 · prototype

```
UE_API FInstancedStruct FCustomizableObjectInstanceDescriptor::GetExternalTypeParameterSelectedOption(const FString & ExternalTypeParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517952)

<a id="sym-518668"></a>

## FCustomizableObjectInstanceDescriptor::SetExternalTypeParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 106 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetExternalTypeParameterSelectedOption(const FString & ParamName,const FInstancedStruct & Value,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517953)

<a id="sym-518669"></a>

## FCustomizableObjectInstanceDescriptor::SetMaterialParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 108 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetMaterialParameterSelectedOption(const FString & MaterialParamName,UMaterialInterface * MaterialValue,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517951)

<a id="sym-518670"></a>

## FCustomizableObjectInstanceDescriptor::GetTransformParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 110 · prototype

```
UE_API FTransform FCustomizableObjectInstanceDescriptor::GetTransformParameterSelectedOption(const FString & TransformParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517956)

<a id="sym-518671"></a>

## FCustomizableObjectInstanceDescriptor::SetTransformParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 112 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetTransformParameterSelectedOption(const FString & TransformParamName,const FTransform & TransformValue)
```

[Разбор связанной реализации](symbols-0518.md#sym-517957)

<a id="sym-518672"></a>

## FCustomizableObjectInstanceDescriptor::GetBoolParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 114 · prototype

```
UE_API bool FCustomizableObjectInstanceDescriptor::GetBoolParameterSelectedOption(const FString & BoolParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517958)

<a id="sym-518673"></a>

## FCustomizableObjectInstanceDescriptor::SetBoolParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 116 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetBoolParameterSelectedOption(const FString & BoolParamName,bool BoolValue)
```

[Разбор связанной реализации](symbols-0518.md#sym-517959)

<a id="sym-518674"></a>

## FCustomizableObjectInstanceDescriptor::GetVectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 118 · prototype

```
UE_API FVector4f FCustomizableObjectInstanceDescriptor::GetVectorParameterSelectedOption(const FString & BoolParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517954)

<a id="sym-518675"></a>

## FCustomizableObjectInstanceDescriptor::SetVectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 120 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetVectorParameterSelectedOption(const FString & VectorParamName,const FVector4f & VectorValue)
```

[Разбор связанной реализации](symbols-0518.md#sym-517955)

<a id="sym-518676"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 122 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetProjectorValue(const FString & ProjectorParamName,const FVector & Pos,const FVector & Direction,const FVector & Up,const FVector & Scale,float Angle,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517961)

<a id="sym-518677"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 127 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetProjectorParameterSelectedOption(const FString & ProjectorParamName,const FCustomizableObjectProjector & ProjectorValue,const int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517960)

<a id="sym-518678"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorPosition

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 129 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetProjectorPosition(const FString & ProjectorParamName,const FVector & Pos,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517962)

<a id="sym-518679"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorDirection

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 131 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetProjectorDirection(const FString & ProjectorParamName,const FVector & Direction,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517963)

<a id="sym-518680"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorUp

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 133 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetProjectorUp(const FString & ProjectorParamName,const FVector & Up,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517964)

<a id="sym-518681"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorScale

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 135 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetProjectorScale(const FString & ProjectorParamName,const FVector & Scale,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517965)

<a id="sym-518682"></a>

## FCustomizableObjectInstanceDescriptor::SetProjectorAngle

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 137 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetProjectorAngle(const FString & ProjectorParamName,float Angle,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517966)

<a id="sym-518683"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 139 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::GetProjectorValue(const FString & ProjectorParamName,FVector & OutPos,FVector & OutDirection,FVector & OutUp,FVector & OutScale,float & OutAngle,ECustomizableObjectProjectorType & OutType,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517967)

<a id="sym-518684"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorValueF

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 144 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::GetProjectorValueF(const FString & ProjectorParamName,FVector3f & OutPos,FVector3f & OutDirection,FVector3f & OutUp,FVector3f & OutScale,float & OutAngle,ECustomizableObjectProjectorType & OutType,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517968)

<a id="sym-518685"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorPosition

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 149 · prototype

```
UE_API FVector FCustomizableObjectInstanceDescriptor::GetProjectorPosition(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517969)

<a id="sym-518686"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorDirection

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 151 · prototype

```
UE_API FVector FCustomizableObjectInstanceDescriptor::GetProjectorDirection(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517970)

<a id="sym-518687"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorUp

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 153 · prototype

```
UE_API FVector FCustomizableObjectInstanceDescriptor::GetProjectorUp(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517971)

<a id="sym-518688"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorScale

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 155 · prototype

```
UE_API FVector FCustomizableObjectInstanceDescriptor::GetProjectorScale(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517972)

<a id="sym-518689"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorAngle

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 157 · prototype

```
UE_API float FCustomizableObjectInstanceDescriptor::GetProjectorAngle(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517973)

<a id="sym-518690"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorParameterType

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 159 · prototype

```
UE_API ECustomizableObjectProjectorType FCustomizableObjectInstanceDescriptor::GetProjectorParameterType(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517974)

<a id="sym-518691"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorParameterSelectedOption

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 161 · prototype

```
UE_API FCustomizableObjectProjector FCustomizableObjectInstanceDescriptor::GetProjectorParameterSelectedOption(const FString & ParamName,int32 RangeIndex=-1) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517975)

<a id="sym-518692"></a>

## FCustomizableObjectInstanceDescriptor::FindTypedParameterIndex

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 163 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::FindTypedParameterIndex(const FString & ParamName,EMutableParameterType Type) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517976)

<a id="sym-518693"></a>

## FCustomizableObjectInstanceDescriptor::GetProjectorValueRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 165 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::GetProjectorValueRange(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517977)

<a id="sym-518694"></a>

## FCustomizableObjectInstanceDescriptor::GetIntValueRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 167 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::GetIntValueRange(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517978)

<a id="sym-518695"></a>

## FCustomizableObjectInstanceDescriptor::GetFloatValueRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 169 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::GetFloatValueRange(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517979)

<a id="sym-518696"></a>

## FCustomizableObjectInstanceDescriptor::GetTextureValueRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 171 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::GetTextureValueRange(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517980)

<a id="sym-518697"></a>

## FCustomizableObjectInstanceDescriptor::AddValueToIntRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 173 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::AddValueToIntRange(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517981)

<a id="sym-518698"></a>

## FCustomizableObjectInstanceDescriptor::AddValueToFloatRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 175 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::AddValueToFloatRange(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517982)

<a id="sym-518699"></a>

## FCustomizableObjectInstanceDescriptor::AddValueToTextureRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 177 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::AddValueToTextureRange(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517983)

<a id="sym-518700"></a>

## FCustomizableObjectInstanceDescriptor::AddValueToProjectorRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 179 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::AddValueToProjectorRange(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517984)

<a id="sym-518701"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromIntRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 181 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromIntRange(const FString & ParamName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517985)

<a id="sym-518702"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromFloatRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 183 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromFloatRange(const FString & ParamName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517986)

<a id="sym-518703"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromTextureRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 185 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromTextureRange(const FString & ParamName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517987)

<a id="sym-518704"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromTextureRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 187 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromTextureRange(const FString & ParamName,int32 RangeIndex)
```

[Разбор связанной реализации](symbols-0518.md#sym-517988)

<a id="sym-518705"></a>

## FCustomizableObjectInstanceDescriptor::RemoveValueFromProjectorRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 189 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::RemoveValueFromProjectorRange(const FString & ParamName,int32 RangeIndex=-1)
```

[Разбор связанной реализации](symbols-0518.md#sym-517989)

<a id="sym-518706"></a>

## FCustomizableObjectInstanceDescriptor::GetState

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 191 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::GetState() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517990)

<a id="sym-518707"></a>

## FCustomizableObjectInstanceDescriptor::GetCurrentState

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 193 · prototype

```
UE_API FString FCustomizableObjectInstanceDescriptor::GetCurrentState() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517991)

<a id="sym-518708"></a>

## FCustomizableObjectInstanceDescriptor::SetState

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 195 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetState(int32 InState)
```

[Разбор связанной реализации](symbols-0518.md#sym-517992)

<a id="sym-518709"></a>

## FCustomizableObjectInstanceDescriptor::SetCurrentState

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 197 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetCurrentState(const FString & StateName)
```

[Разбор связанной реализации](symbols-0518.md#sym-517993)

<a id="sym-518710"></a>

## FCustomizableObjectInstanceDescriptor::SetRandomValues

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 199 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetRandomValues()
```

[Разбор связанной реализации](symbols-0518.md#sym-517994)

<a id="sym-518711"></a>

## FCustomizableObjectInstanceDescriptor::SetRandomValuesFromStream

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 201 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetRandomValuesFromStream(const FRandomStream & InStream)
```

[Разбор связанной реализации](symbols-0518.md#sym-517995)

<a id="sym-518712"></a>

## FCustomizableObjectInstanceDescriptor::SetDefaultValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 203 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetDefaultValue(int32 ParamIndex)
```

[Разбор связанной реализации](symbols-0518.md#sym-517996)

<a id="sym-518713"></a>

## FCustomizableObjectInstanceDescriptor::SetDefaultValues

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 205 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::SetDefaultValues()
```

[Разбор связанной реализации](symbols-0518.md#sym-517997)

<a id="sym-518714"></a>

## FCustomizableObjectInstanceDescriptor::IsMultilayerProjector

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 207 · prototype

```
UE_API bool FCustomizableObjectInstanceDescriptor::IsMultilayerProjector(const FString & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517998)

<a id="sym-518715"></a>

## FCustomizableObjectInstanceDescriptor::NumProjectorLayers

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 209 · prototype

```
UE_API int32 FCustomizableObjectInstanceDescriptor::NumProjectorLayers(const FName & ParamName) const
```

[Разбор связанной реализации](symbols-0518.md#sym-517999)

<a id="sym-518716"></a>

## FCustomizableObjectInstanceDescriptor::CreateLayer

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 211 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::CreateLayer(const FName & ParamName,int32 Index)
```

[Разбор связанной реализации](symbols-0518.md#sym-518000)

<a id="sym-518717"></a>

## FCustomizableObjectInstanceDescriptor::RemoveLayerAt

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 213 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::RemoveLayerAt(const FName & ParamName,int32 Index)
```

[Разбор связанной реализации](symbols-0519.md#sym-518001)

<a id="sym-518718"></a>

## FCustomizableObjectInstanceDescriptor::GetLayer

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 215 · prototype

```
UE_API FMultilayerProjectorLayer FCustomizableObjectInstanceDescriptor::GetLayer(const FName & ParamName,int32 Index) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518002)

<a id="sym-518719"></a>

## FCustomizableObjectInstanceDescriptor::UpdateLayer

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 217 · prototype

```
UE_API void FCustomizableObjectInstanceDescriptor::UpdateLayer(const FName & ParamName,int32 Index,const FMultilayerProjectorLayer & Layer)
```

[Разбор связанной реализации](symbols-0519.md#sym-518003)

<a id="sym-518720"></a>

## FCustomizableObjectInstanceDescriptor::GetParameters

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 220 · prototype

```
UE_API TSharedPtr<UE::Mutable::Private::FParameters> FCustomizableObjectInstanceDescriptor::GetParameters() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517923)

Комментарий исходника

```
Return a Mutable Core object containing all parameters.
```

<a id="sym-518721"></a>

## FCustomizableObjectInstanceDescriptor::ToString

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceDescriptor.h, строка 222 · prototype

```
UE_API FString FCustomizableObjectInstanceDescriptor::ToString() const
```

[Разбор связанной реализации](symbols-0518.md#sym-517925)

<a id="sym-518722"></a>

## DECLARE_DELEGATE

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 15 · prototype

```
DECLARE_DELEGATE(FCustomizableObjectInstanceUsageUpdatedDelegate)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FCustomizableObjectInstanceUsageUpdatedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-518723"></a>

## UCustomizableObjectInstanceUsage::UCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 30 · prototype

```
UE_API UCustomizableObjectInstanceUsage::UCustomizableObjectInstanceUsage()
```

[Разбор связанной реализации](symbols-0519.md#sym-518005)

Комментарий исходника

```
Own interface
```

<a id="sym-518724"></a>

## UCustomizableObjectInstanceUsage::PostDuplicate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 32 · prototype

```
void UCustomizableObjectInstanceUsage::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0519.md#sym-518006)

<a id="sym-518725"></a>

## UCustomizableObjectInstanceUsage::PostLoad

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 33 · prototype

```
void UCustomizableObjectInstanceUsage::PostLoad()
```

[Разбор связанной реализации](symbols-0519.md#sym-518007)

<a id="sym-518726"></a>

## UCustomizableObjectInstanceUsage::BeginDestroy

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 34 · prototype

```
void UCustomizableObjectInstanceUsage::BeginDestroy()
```

[Разбор связанной реализации](symbols-0519.md#sym-518008)

<a id="sym-518727"></a>

## UCustomizableObjectInstanceUsage::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 37 · prototype

```
UE_API void UCustomizableObjectInstanceUsage::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0519.md#sym-518009)

<a id="sym-518728"></a>

## UCustomizableObjectInstanceUsage::SetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 41 · prototype

```
UE_API void UCustomizableObjectInstanceUsage::SetCustomizableObjectInstance(UCustomizableObjectInstance * CustomizableObjectInstance)
```

[Разбор связанной реализации](symbols-0519.md#sym-518010)

<a id="sym-518729"></a>

## UCustomizableObjectInstanceUsage::GetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 44 · prototype

```
UE_API UCustomizableObjectInstance * UCustomizableObjectInstanceUsage::GetCustomizableObjectInstance() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518011)

<a id="sym-518730"></a>

## UCustomizableObjectInstanceUsage::SetComponentName

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 47 · prototype

```
UE_API void UCustomizableObjectInstanceUsage::SetComponentName(const FName & Name)
```

[Разбор связанной реализации](symbols-0519.md#sym-518012)

<a id="sym-518731"></a>

## UCustomizableObjectInstanceUsage::GetComponentName

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 50 · prototype

```
UE_API FName UCustomizableObjectInstanceUsage::GetComponentName() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518013)

<a id="sym-518732"></a>

## UCustomizableObjectInstanceUsage::AttachTo

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 54 · prototype

```
UE_API void UCustomizableObjectInstanceUsage::AttachTo(USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0519.md#sym-518019)

Комментарий исходника

```
Attach this Customizable Object Instance Usage to a Skeletal Mesh Component to be customized.
```

<a id="sym-518733"></a>

## UCustomizableObjectInstanceUsage::GetAttachParent

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 58 · prototype

```
UE_API USkeletalMeshComponent * UCustomizableObjectInstanceUsage::GetAttachParent() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518020)

Комментарий исходника

```
Get the parent Skeletal Mesh Component this Customizable Object Instance Usage is attached to.
```

<a id="sym-518734"></a>

## UCustomizableObjectInstanceUsage::UpdateSkeletalMeshAsync

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 62 · prototype

```
UE_API void UCustomizableObjectInstanceUsage::UpdateSkeletalMeshAsync(bool bNeverSkipUpdate_DEPRECATED=false,bool bIgnoreCloseDist_DEPRECATED=false,bool bForceHighPriority=false)
```

[Разбор связанной реализации](symbols-0519.md#sym-518023)

Комментарий исходника

```
Update Skeletal Mesh asynchronously.
```

<a id="sym-518735"></a>

## UCustomizableObjectInstanceUsage::UpdateSkeletalMeshAsyncResult

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 66 · prototype

```
UE_API void UCustomizableObjectInstanceUsage::UpdateSkeletalMeshAsyncResult(FInstanceUpdateDelegate Callback,bool bIgnoreCloseDist=false,bool bForceHighPriority=false)
```

[Разбор связанной реализации](symbols-0519.md#sym-518024)

Комментарий исходника

```
Update Skeletal Mesh asynchronously. Callback will be called once the update finishes, even if it fails.
```

<a id="sym-518736"></a>

## UCustomizableObjectInstanceUsage::SetSkipSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 71 · prototype

```
UE_API void UCustomizableObjectInstanceUsage::SetSkipSetReferenceSkeletalMesh(bool bSkip)
```

[Разбор связанной реализации](symbols-0519.md#sym-518016)

Комментарий исходника

```
Set to true to avoid automatically replacing the Skeletal Mesh of the parent Skeletal Mesh Component by the Reference Skeletal Mesh.
If SkipSetSkeletalMeshOnAttach is true, it will not replace it.
```

<a id="sym-518737"></a>

## UCustomizableObjectInstanceUsage::GetSkipSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 74 · prototype

```
UE_API bool UCustomizableObjectInstanceUsage::GetSkipSetReferenceSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518017)

<a id="sym-518738"></a>

## UCustomizableObjectInstanceUsage::SetSkipSetSkeletalMeshOnAttach

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 78 · prototype

```
UE_API void UCustomizableObjectInstanceUsage::SetSkipSetSkeletalMeshOnAttach(bool bSkip)
```

[Разбор связанной реализации](symbols-0519.md#sym-518018)

Комментарий исходника

```
Set to true to avoid automatically replacing the Skeletal Mesh of the parent Skeletal Mesh Component with any mesh.
```

<a id="sym-518739"></a>

## UCustomizableObjectInstanceUsage::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 80 · prototype

```
UE_API UCustomizableObjectInstanceUsagePrivate * UCustomizableObjectInstanceUsage::GetPrivate()
```

[Разбор связанной реализации](symbols-0519.md#sym-518025)

<a id="sym-518740"></a>

## UCustomizableObjectInstanceUsage::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectInstanceUsage.h, строка 82 · prototype

```
UE_API const UCustomizableObjectInstanceUsagePrivate * UCustomizableObjectInstanceUsage::GetPrivate() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518026)

<a id="sym-518741"></a>

## FCustomizableObjectBoolParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 56 · prototype

```
FCustomizableObjectBoolParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518742"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 73 · function

```
uint32 GetTypeHash(const FCustomizableObjectBoolParameterValue & Key)
```

AST · строки 73–79

```
75 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
76 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ParameterValue))
78 Возвращает Hash
```

<a id="sym-518743"></a>

## FCustomizableObjectIntParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 85 · prototype

```
FCustomizableObjectIntParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518744"></a>

## FCustomizableObjectIntParameterValue::FCustomizableObjectIntParameterValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 103 · function

```
FCustomizableObjectIntParameterValue::FCustomizableObjectIntParameterValue()
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-518745"></a>

## FCustomizableObjectIntParameterValue::FCustomizableObjectIntParameterValue

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 107 · function

```
FCustomizableObjectIntParameterValue::FCustomizableObjectIntParameterValue(const FString & InParamName,const FString & InParameterValueName,const FGuid & InUid,const TArray<FString> & InParameterRangeValueNames)
```

AST · строки 107–111

```
108 Инициализирует — : ParameterName(InParamName), ParameterValueName(InParameterValueName), Id(InUid)
110 Записывает в ParameterRangeValueNames значение InParameterRangeValueNames
```

<a id="sym-518746"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 115 · function

```
uint32 GetTypeHash(const FCustomizableObjectIntParameterValue & Key)
```

AST · строки 115–126

```
117 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
118 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ParameterValueName))
120 Перебор — for (const FString& Value : Key.ParameterRangeValueNames)
122   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
125 Возвращает Hash
```

<a id="sym-518747"></a>

## FCustomizableObjectFloatParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 132 · prototype

```
FCustomizableObjectFloatParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518748"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 150 · function

```
uint32 GetTypeHash(const FCustomizableObjectFloatParameterValue & Key)
```

AST · строки 150–161

```
152 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
153 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ParameterValue))
155 Перебор — for (const float Value : Key.ParameterRangeValues)
157   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
160 Возвращает Hash
```

<a id="sym-518749"></a>

## FCustomizableObjectTextureParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 167 · prototype

```
FCustomizableObjectTextureParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518750"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 183 · function

```
uint32 GetTypeHash(const FCustomizableObjectTextureParameterValue & Key)
```

AST · строки 183–194

```
185 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
186 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ParameterValue))
188 Перебор — for (const TObjectPtr<UTexture>& Value : Key.ParameterRangeValues)
190   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value.GetPathName()))
193 Возвращает Hash
```

<a id="sym-518751"></a>

## FCustomizableObjectSkeletalMeshParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 200 · prototype

```
FCustomizableObjectSkeletalMeshParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518752"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 216 · function

```
uint32 GetTypeHash(const FCustomizableObjectSkeletalMeshParameterValue & Key)
```

AST · строки 216–227

```
218 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
219 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ParameterValue))
221 Перебор — for (const TObjectPtr<USkeletalMesh>& Value : Key.ParameterRangeValues)
223   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value.GetPathName()))
226 Возвращает Hash
```

<a id="sym-518753"></a>

## FCustomizableObjectMaterialParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 233 · prototype

```
FCustomizableObjectMaterialParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518754"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 249 · function

```
uint32 GetTypeHash(const FCustomizableObjectMaterialParameterValue & Key)
```

AST · строки 249–260

```
251 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
252 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ParameterValue))
254 Перебор — for (const TObjectPtr<UMaterialInterface>& Value : Key.ParameterRangeValues)
256   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value.GetPathName()))
259 Возвращает Hash
```

<a id="sym-518755"></a>

## FCustomizableObjectVectorParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 266 · prototype

```
FCustomizableObjectVectorParameterValue::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518756"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 281 · function

```
uint32 GetTypeHash(const FCustomizableObjectVectorParameterValue & Key)
```

AST · строки 281–287

```
283 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
284 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ParameterValue))
286 Возвращает Hash
```

<a id="sym-518757"></a>

## FCustomizableObjectTransformParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 293 · prototype

```
FCustomizableObjectTransformParameterValue::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518758"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 308 · function

```
uint32 GetTypeHash(const FCustomizableObjectTransformParameterValue & Key)
```

AST · строки 308–314

```
310 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
311 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ParameterValue))
313 Возвращает Hash
```

<a id="sym-518759"></a>

## FCustomizableObjectProjector::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 330 · prototype

```
FCustomizableObjectProjector::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518760"></a>

## FCustomizableObjectProjector::operator ==

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 351 · prototype

```
bool FCustomizableObjectProjector::operator ==(const FCustomizableObjectProjector & Other) const
```

Явное объявление · строки 351–351

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-518761"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 355 · function

```
uint32 GetTypeHash(const FCustomizableObjectProjector & Key)
```

AST · строки 355–365

```
357 Объявляет — uint32 Hash = GetTypeHash(Key.Position);
358 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Direction))
359 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Up))
360 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Scale))
361 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ProjectionType))
362 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Angle))
364 Возвращает Hash
```

<a id="sym-518762"></a>

## operator <<

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 368 · function

```
FArchive & operator <<(FArchive & Ar,FCustomizableObjectProjector & Data)
```

Границы Ctags · строки 368–377

```
370 Операция — Ar << Data.Position
371 Операция — Ar << Data.Direction
372 Операция — Ar << Data.Up
373 Операция — Ar << Data.Scale
374 Операция — Ar << Data.ProjectionType
375 Операция — Ar << Data.Angle
376 Возвращает Ar
```

<a id="sym-518763"></a>

## FCustomizableObjectProjectorParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 383 · prototype

```
FCustomizableObjectProjectorParameterValue::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518764"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 401 · function

```
uint32 GetTypeHash(const FCustomizableObjectProjectorParameterValue & Key)
```

AST · строки 401–412

```
403 Объявляет — uint32 Hash = GetTypeHash(Key.ParameterName);
404 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Value))
406 Перебор — for (const FCustomizableObjectProjector& Value : Key.RangeValues)
408   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value))
411 Возвращает Hash
```

<a id="sym-518765"></a>

## FCustomizableObjectExternalTypeParameterValue::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 418 · prototype

```
FCustomizableObjectExternalTypeParameterValue::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518766"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectParameterTypeDefinitions.h, строка 436 · prototype

```
uint32 GetTypeHash(const FCustomizableObjectExternalTypeParameterValue & Key)
```

[Разбор связанной реализации](symbols-0519.md#sym-518107)

<a id="sym-518767"></a>

## FMutableMeshContext::FMutableMeshContext

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSkeletalMesh.h, строка 30 · function

```
FMutableMeshContext::FMutableMeshContext(const TSharedRef<UE::Mutable::Private::FLiveInstance> & InLiveInstance)
```

AST · строки 30–31

```
31 Инициализирует — : LiveInstance(InLiveInstance)
31 Пустое тело функции.
```

<a id="sym-518768"></a>

## FMutableMeshContext::AddPendingRenderStateDirtyLODs

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSkeletalMesh.h, строка 53 · prototype

```
void FMutableMeshContext::AddPendingRenderStateDirtyLODs(uint32 LODMask)
```

[Разбор связанной реализации](symbols-0519.md#sym-518108)

<a id="sym-518769"></a>

## FMutableMeshContext::HasPendingRenderStateDirtyLODs

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSkeletalMesh.h, строка 54 · prototype

```
bool FMutableMeshContext::HasPendingRenderStateDirtyLODs() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518109)

<a id="sym-518770"></a>

## FMutableMeshContext::ClearPendingRenderStateDirtyLODs

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSkeletalMesh.h, строка 55 · prototype

```
void FMutableMeshContext::ClearPendingRenderStateDirtyLODs()
```

[Разбор связанной реализации](symbols-0519.md#sym-518110)

<a id="sym-518771"></a>

## UCustomizableObjectSkeletalMesh::InitMutableStreamingData

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSkeletalMesh.h, строка 72 · prototype

```
UE_API void UCustomizableObjectSkeletalMesh::InitMutableStreamingData(const TSharedRef<FUpdateContextPrivate> & InOperationData,int32 ComponentIndex,const int32 FirstLOD,const int32 LODCount)
```

[Разбор связанной реализации](symbols-0519.md#sym-518111)

<a id="sym-518772"></a>

## UCustomizableObjectSkeletalMesh::StreamIn

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSkeletalMesh.h, строка 75 · prototype

```
UE_API bool UCustomizableObjectSkeletalMesh::StreamIn(int32 NewMipCount,bool bHighPrio)
```

[Разбор связанной реализации](symbols-0519.md#sym-518112)

Комментарий исходника

```
~ Begin UStreamableRenderAsset Interface.
```

<a id="sym-518773"></a>

## FPendingReleaseMaterialsInfo::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 94 · prototype

```
FPendingReleaseMaterialsInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518774"></a>

## FCustomizableObjectExternalTexture::FCustomizableObjectExternalTexture

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 108 · prototype

```
FCustomizableObjectExternalTexture::FCustomizableObjectExternalTexture()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-518775"></a>

## UCustomizableObjectSystem::UCustomizableObjectSystem

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 124 · prototype

```
UCustomizableObjectSystem::UCustomizableObjectSystem()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-518776"></a>

## UCustomizableObjectSystem::InitSystem

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 125 · prototype

```
UE_API void UCustomizableObjectSystem::InitSystem()
```

[Разбор связанной реализации](symbols-0519.md#sym-518132)

<a id="sym-518777"></a>

## UCustomizableObjectSystem::GetInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 129 · prototype

```
UE_API UCustomizableObjectSystem * UCustomizableObjectSystem::GetInstance()
```

[Разбор связанной реализации](symbols-0519.md#sym-518124)

Комментарий исходника

```
Get the singleton object. It will be created if it doesn't exist yet.
```

<a id="sym-518778"></a>

## UCustomizableObjectSystem::GetInstanceChecked

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 132 · prototype

```
UE_API UCustomizableObjectSystem * UCustomizableObjectSystem::GetInstanceChecked()
```

[Разбор связанной реализации](symbols-0519.md#sym-518125)

<a id="sym-518779"></a>

## UCustomizableObjectSystem::IsUpdateResultValid

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 137 · prototype

```
UE_API bool UCustomizableObjectSystem::IsUpdateResultValid(const EUpdateResult UpdateResult)
```

[Разбор связанной реализации](symbols-0519.md#sym-518126)

Комментарий исходника

```
Determines if the result of the instance update is valid or not.
@return true if the result is successful or has warnings, false if the result is from the Error category
```

<a id="sym-518780"></a>

## UCustomizableObjectSystem::IsCreated

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 140 · prototype

```
UE_API bool UCustomizableObjectSystem::IsCreated()
```

[Разбор связанной реализации](symbols-0519.md#sym-518130)

Комментарий исходника

```
Return true if the singleton has been created. It is different than GetInstance in that GetInstance will create it if it doesn't exist.
```

<a id="sym-518781"></a>

## UCustomizableObjectSystem::IsActive

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 144 · prototype

```
UE_API bool UCustomizableObjectSystem::IsActive()
```

[Разбор связанной реализации](symbols-0519.md#sym-518131)

Комментарий исходника

```
Returns the current status of Mutable. Only when active is it possible to compile COs, generate instances, and stream textures.
@return True if Mutable is enabled.
```

<a id="sym-518782"></a>

## UCustomizableObjectSystem::BeginDestroy

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 147 · prototype

```
UE_API void UCustomizableObjectSystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-0519.md#sym-518133)

Комментарий исходника

```
Begin UObject interface.
```

<a id="sym-518783"></a>

## UCustomizableObjectSystem::GetDesc

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 148 · prototype

```
UE_API FString UCustomizableObjectSystem::GetDesc()
```

[Разбор связанной реализации](symbols-0519.md#sym-518135)

<a id="sym-518784"></a>

## UCustomizableObjectSystem::LockObject

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 155 · prototype

```
UE_API bool UCustomizableObjectSystem::LockObject(UCustomizableObject *)
```

[Разбор связанной реализации](symbols-0519.md#sym-518150)

Комментарий исходника

```
Lock a CustomizableObjects, preventing the generation or update of any of its instances
Will return true if successful, false if it fails to lock because an update is already underway
This is usually only used in the editor
```

<a id="sym-518785"></a>

## UCustomizableObjectSystem::UnlockObject

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 156 · prototype

```
UE_API void UCustomizableObjectSystem::UnlockObject(UCustomizableObject *)
```

[Разбор связанной реализации](symbols-0519.md#sym-518152)

<a id="sym-518786"></a>

## UCustomizableObjectSystem::CheckIfDiskOrMipUpdateOperationsPending

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 161 · prototype

```
UE_API bool UCustomizableObjectSystem::CheckIfDiskOrMipUpdateOperationsPending(const UCustomizableObject & Object) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518153)

Комментарий исходника

```
Checks if there are any outstanding disk or mip update operations in flight for the parameter Customizable Object that may
make it unsafe to compile at the moment.
@return true if there are operations in flight and it's not safe to compile
```

<a id="sym-518787"></a>

## UCustomizableObjectSystem::EditorSettingsChanged

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 164 · prototype

```
UE_API void UCustomizableObjectSystem::EditorSettingsChanged(const FEditorCompileSettings & InEditorSettings)
```

[Разбор связанной реализации](symbols-0519.md#sym-518154)

Комментарий исходника

```
Called whenever the Mutable Editor Settings change, copying the new value of the current needed settings to the Customizable Object System
```

<a id="sym-518788"></a>

## UCustomizableObjectSystem::IsAutoCompileEnabled

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 167 · prototype

```
UE_API bool UCustomizableObjectSystem::IsAutoCompileEnabled() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518155)

Комментарий исходника

```
If true, uncompiled Customizable Objects will be compiled whenever an instance update is required
```

<a id="sym-518789"></a>

## UCustomizableObjectSystem::IsAutoCompileCommandletEnabled

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 170 · prototype

```
UE_API bool UCustomizableObjectSystem::IsAutoCompileCommandletEnabled() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518156)

Комментарий исходника

```
Return true if inside commandlets uncompiled Customizable Objects will be compiled whenever an instance update is required.
```

<a id="sym-518790"></a>

## UCustomizableObjectSystem::SetAutoCompileCommandletEnabled

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 173 · prototype

```
UE_API void UCustomizableObjectSystem::SetAutoCompileCommandletEnabled(bool bValue)
```

[Разбор связанной реализации](symbols-0519.md#sym-518157)

Комментарий исходника

```
Set if inside commandlets uncompiled Customizable Objects will be compiled whenever an instance update is required.
```

<a id="sym-518791"></a>

## UCustomizableObjectSystem::IsAutoCompilationSync

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 176 · prototype

```
UE_API bool UCustomizableObjectSystem::IsAutoCompilationSync() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518158)

Комментарий исходника

```
If true, uncompiled Customizable Objects will be compiled synchronously
```

<a id="sym-518792"></a>

## UCustomizableObjectSystem::IsSupport16BitBoneIndexEnabled

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 180 · prototype

```
UE_API bool UCustomizableObjectSystem::IsSupport16BitBoneIndexEnabled() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518224)

<a id="sym-518793"></a>

## UCustomizableObjectSystem::IsProgressiveMipStreamingEnabled

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 182 · prototype

```
UE_API bool UCustomizableObjectSystem::IsProgressiveMipStreamingEnabled() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518225)

<a id="sym-518794"></a>

## UCustomizableObjectSystem::SetProgressiveMipStreamingEnabled

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 183 · prototype

```
UE_API void UCustomizableObjectSystem::SetProgressiveMipStreamingEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0519.md#sym-518226)

<a id="sym-518795"></a>

## UCustomizableObjectSystem::AddUncompiledCOWarning

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 187 · prototype

```
UE_API void UCustomizableObjectSystem::AddUncompiledCOWarning(const UCustomizableObject & InObject,FString const * OptionalLogInfo=nullptr)
```

[Разбор связанной реализации](symbols-0519.md#sym-518232)

Комментарий исходника

```
Show a warning on-screen and via a notification (if in Editor) and log an error when a CustomizableObject is
being used and it's not compiled.  Callers can add additional information to the error log.
```

<a id="sym-518796"></a>

## UCustomizableObjectSystem::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 190 · prototype

```
UE_API UCustomizableObjectSystemPrivate * UCustomizableObjectSystem::GetPrivate()
```

[Разбор связанной реализации](symbols-0519.md#sym-518128)

Комментарий исходника

```
Give access to the internal object data.
```

<a id="sym-518797"></a>

## UCustomizableObjectSystem::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 191 · prototype

```
UE_API const UCustomizableObjectSystemPrivate * UCustomizableObjectSystem::GetPrivate() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518129)

<a id="sym-518798"></a>

## UCustomizableObjectSystem::GetPluginVersion

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 195 · prototype

```
UE_API FString UCustomizableObjectSystem::GetPluginVersion() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518127)

Комментарий исходника

```
Find out the version of the plugin
```

<a id="sym-518799"></a>

## UCustomizableObjectSystem::GetNumInstances

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 199 · prototype

```
UE_API int32 UCustomizableObjectSystem::GetNumInstances() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518219)

Комментарий исходника

```
Get the number of instances built and alive.
```

<a id="sym-518800"></a>

## UCustomizableObjectSystem::GetNumPendingInstances

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 203 · prototype

```
UE_API int32 UCustomizableObjectSystem::GetNumPendingInstances() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518220)

Комментарий исходника

```
Get the number of instances waiting to be updated.
```

<a id="sym-518801"></a>

## UCustomizableObjectSystem::GetTotalInstances

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 207 · prototype

```
UE_API int32 UCustomizableObjectSystem::GetTotalInstances() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518221)

Комментарий исходника

```
Get the total number of instances including built and not built.
```

<a id="sym-518802"></a>

## UCustomizableObjectSystem::GetTextureMemoryUsed

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 211 · prototype

```
UE_API int64 UCustomizableObjectSystem::GetTextureMemoryUsed() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518222)

Комментарий исходника

```
Get the amount of GPU memory in use in bytes for textures generated by mutable.
```

<a id="sym-518803"></a>

## UCustomizableObjectSystem::GetAverageBuildTime

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 215 · prototype

```
UE_API int32 UCustomizableObjectSystem::GetAverageBuildTime() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518223)

Комментарий исходника

```
Return the average build/update time of an instance in ms.
```

<a id="sym-518804"></a>

## UCustomizableObjectSystem::IsUpdating

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 219 · prototype

```
UE_API bool UCustomizableObjectSystem::IsUpdating(const UCustomizableObjectInstance * Instance) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518206)

Комментарий исходника

```
Return true if the instance is being updated.
```

<a id="sym-518805"></a>

## UCustomizableObjectSystem::SetWorkingMemory

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 226 · prototype

```
UE_API void UCustomizableObjectSystem::SetWorkingMemory(int32 KiloBytes)
```

[Разбор связанной реализации](symbols-0519.md#sym-518236)

Комментарий исходника

```
Set Mutable's working memory limit (kilobytes). Mutable will flush internal caches to try to keep its memory consumption below the WorkingMemory (i.e., it is not a hard limit).
The working memory limit will especially reduce the memory required to perform Instance Updates and Texture Streaming.
Notice that Mutable does not track all its memory (e.g., UObjects memory is no tracked).
This value can also be set using "mutable.WorkingMemory" CVar.
```

<a id="sym-518806"></a>

## UCustomizableObjectSystem::GetWorkingMemory

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 230 · prototype

```
UE_API int32 UCustomizableObjectSystem::GetWorkingMemory() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518237)

Комментарий исходника

```
Get Mutable's working memory limit (kilobytes). See SetWorkingMemory(int32).
```

<a id="sym-518807"></a>

## UCustomizableObjectSystem::ShouldClearWorkingMemoryOnUpdateEnd

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 236 · prototype

```
UE_API bool UCustomizableObjectSystem::ShouldClearWorkingMemoryOnUpdateEnd()
```

[Разбор связанной реализации](symbols-0519.md#sym-518235)

Комментарий исходника

```
Get if mutable should clear its working memory between instance updates.
@return True if the clearing of memory will be performed, false otherwise.
```

<a id="sym-518808"></a>

## UCustomizableObjectSystem::SetGenerateInstancesWithinRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 241 · prototype

```
UE_API void UCustomizableObjectSystem::SetGenerateInstancesWithinRange(bool bActive)
```

[Разбор связанной реализации](symbols-0519.md#sym-518227)

Комментарий исходника

```
Instances within the generation range to the ViewCenters will be generated,
When an instance falls outside the generation range the generated resources (meshes, textured, etc) will be dereferenced, and meshes on the components cleared.
```

<a id="sym-518809"></a>

## UCustomizableObjectSystem::SetInstanceGenerationRange

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 245 · prototype

```
UE_API void UCustomizableObjectSystem::SetInstanceGenerationRange(float Distance)
```

[Разбор связанной реализации](symbols-0519.md#sym-518228)

Комментарий исходника

```
Instance generation range around view centers when mutable.GenerateInstancesWithinRange is true
```

<a id="sym-518810"></a>

## UCustomizableObjectSystem::AddViewCenter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 249 · prototype

```
UE_API void UCustomizableObjectSystem::AddViewCenter(const AActor * const InCentralActor)
```

[Разбор связанной реализации](symbols-0519.md#sym-518229)

Комментарий исходника

```
Add ViewCenters. Used to generate instances around when generating instances within a range.
```

<a id="sym-518811"></a>

## UCustomizableObjectSystem::RemoveViewCenter

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 253 · prototype

```
UE_API void UCustomizableObjectSystem::RemoveViewCenter(const AActor * const InCentralActor)
```

[Разбор связанной реализации](symbols-0519.md#sym-518230)

Комментарий исходника

```
Remove ViewCenters. Used to generate instances around when generating instances within a range.
```

<a id="sym-518812"></a>

## UCustomizableObjectSystem::ClearViewCenters

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 257 · prototype

```
UE_API void UCustomizableObjectSystem::ClearViewCenters()
```

[Разбор связанной реализации](symbols-0519.md#sym-518231)

Комментарий исходника

```
Clear ViewCenters. Used to generate instances around when generating instances within a range.
```

<a id="sym-518813"></a>

## UCustomizableObjectSystem::EnableBenchmark

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 269 · prototype

```
UE_API void UCustomizableObjectSystem::EnableBenchmark()
```

[Разбор связанной реализации](symbols-0519.md#sym-518233)

Комментарий исходника

```
Enables the collection of internal Mutable performance data. It has a performance cost.
```

<a id="sym-518814"></a>

## UCustomizableObjectSystem::EndBenchmark

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObjectSystem.h, строка 274 · prototype

```
UE_API void UCustomizableObjectSystem::EndBenchmark()
```

[Разбор связанной реализации](symbols-0519.md#sym-518234)

Комментарий исходника

```
Disables the reporting of mutable instance benchmarking data.
```

<a id="sym-518815"></a>

## FCompilationOptions_DEPRECATED::GENERATED_USTRUCT_BODY

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableObject_Deprecated.h, строка 13 · prototype

```
FCompilationOptions_DEPRECATED::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-518816"></a>

## DECLARE_DELEGATE

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 17 · prototype

```
DECLARE_DELEGATE(FCustomizableSkeletalComponentUpdatedDelegate)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FCustomizableSkeletalComponentUpdatedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-518817"></a>

## UCustomizableSkeletalComponent::UCustomizableSkeletalComponent

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 54 · prototype

```
UE_API UCustomizableSkeletalComponent::UCustomizableSkeletalComponent()
```

[Разбор связанной реализации](symbols-0519.md#sym-518255)

Комментарий исходника

```
Own interface
```

<a id="sym-518818"></a>

## UCustomizableSkeletalComponent::PostLoad

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 57 · prototype

```
UE_API void UCustomizableSkeletalComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0519.md#sym-518256)

<a id="sym-518819"></a>

## UCustomizableSkeletalComponent::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 58 · prototype

```
UE_API void UCustomizableSkeletalComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0519.md#sym-518257)

<a id="sym-518820"></a>

## UCustomizableSkeletalComponent::GetInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 62 · prototype

```
UE_API UCustomizableObjectInstanceUsage * UCustomizableSkeletalComponent::GetInstanceUsage()
```

[Разбор связанной реализации](symbols-0519.md#sym-518259)

<a id="sym-518821"></a>

## UCustomizableSkeletalComponent::SetComponentName

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 65 · prototype

```
UE_API void UCustomizableSkeletalComponent::SetComponentName(const FName & Name)
```

[Разбор связанной реализации](symbols-0519.md#sym-518260)

<a id="sym-518822"></a>

## UCustomizableSkeletalComponent::GetComponentName

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 68 · prototype

```
UE_API FName UCustomizableSkeletalComponent::GetComponentName() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518261)

<a id="sym-518823"></a>

## UCustomizableSkeletalComponent::GetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 71 · prototype

```
UE_API UCustomizableObjectInstance * UCustomizableSkeletalComponent::GetCustomizableObjectInstance() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518262)

<a id="sym-518824"></a>

## UCustomizableSkeletalComponent::SetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 74 · prototype

```
UE_API void UCustomizableSkeletalComponent::SetCustomizableObjectInstance(UCustomizableObjectInstance * Instance)
```

[Разбор связанной реализации](symbols-0519.md#sym-518263)

<a id="sym-518825"></a>

## UCustomizableSkeletalComponent::SetSkipSetReferenceSkeletalMesh

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 79 · prototype

```
UE_API void UCustomizableSkeletalComponent::SetSkipSetReferenceSkeletalMesh(bool bSkip)
```

[Разбор связанной реализации](symbols-0519.md#sym-518264)

Комментарий исходника

```
Set to true to avoid automatically replacing the Skeletal Mesh of the parent Skeletal Mesh Component by the Reference Skeletal Mesh.
If SkipSetSkeletalMeshOnAttach is true, it will not replace it.
```

<a id="sym-518826"></a>

## UCustomizableSkeletalComponent::SetSkipSetSkeletalMeshOnAttach

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 83 · prototype

```
UE_API void UCustomizableSkeletalComponent::SetSkipSetSkeletalMeshOnAttach(bool bSkip)
```

[Разбор связанной реализации](symbols-0519.md#sym-518265)

Комментарий исходника

```
Set to true to avoid automatically replacing the Skeletal Mesh of the parent Skeletal Mesh Component with any mesh.
```

<a id="sym-518827"></a>

## UCustomizableSkeletalComponent::UpdateSkeletalMeshAsync

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 87 · prototype

```
UE_API void UCustomizableSkeletalComponent::UpdateSkeletalMeshAsync(bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-0519.md#sym-518266)

Комментарий исходника

```
Update Skeletal Mesh asynchronously.
```

<a id="sym-518828"></a>

## UCustomizableSkeletalComponent::UpdateSkeletalMeshAsyncResult

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 91 · prototype

```
UE_API void UCustomizableSkeletalComponent::UpdateSkeletalMeshAsyncResult(FInstanceUpdateDelegate Callback,bool bIgnoreCloseDist=false,bool bForceHighPriority=false)
```

[Разбор связанной реализации](symbols-0519.md#sym-518267)

Комментарий исходника

```
Update Skeletal Mesh asynchronously. Callback will be called once the update finishes, even if it fails.
```

<a id="sym-518829"></a>

## UCustomizableSkeletalComponent::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 95 · prototype

```
UE_API UCustomizableSkeletalComponentPrivate * UCustomizableSkeletalComponent::GetPrivate()
```

[Разбор связанной реализации](symbols-0519.md#sym-518268)

<a id="sym-518830"></a>

## UCustomizableSkeletalComponent::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 97 · prototype

```
UE_API const UCustomizableSkeletalComponentPrivate * UCustomizableSkeletalComponent::GetPrivate() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518269)

<a id="sym-518831"></a>

## UCustomizableSkeletalComponent::OnAttachmentChanged

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalComponent.h, строка 100 · prototype

```
UE_API void UCustomizableSkeletalComponent::OnAttachmentChanged()
```

[Разбор связанной реализации](symbols-0519.md#sym-518270)

Комментарий исходника

```
USceneComponent interface
```

<a id="sym-518832"></a>

## ACustomizableSkeletalMeshActor::ACustomizableSkeletalMeshActor

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalMeshActor.h, строка 25 · prototype

```
UE_API ACustomizableSkeletalMeshActor::ACustomizableSkeletalMeshActor(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0519.md#sym-518272)

<a id="sym-518833"></a>

## ACustomizableSkeletalMeshActor::GetCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalMeshActor.h, строка 28 · prototype

```
UE_API UCustomizableObjectInstance * ACustomizableSkeletalMeshActor::GetCustomizableObjectInstance()
```

[Разбор связанной реализации](symbols-0519.md#sym-518271)

<a id="sym-518834"></a>

## ACustomizableSkeletalMeshActor::GetSkeletalMeshComponent

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalMeshActor.h, строка 31 · prototype

```
UE_API USkeletalMeshComponent * ACustomizableSkeletalMeshActor::GetSkeletalMeshComponent(const FName & ComponentName)
```

[Разбор связанной реализации](symbols-0519.md#sym-518273)

<a id="sym-518835"></a>

## ACustomizableSkeletalMeshActor::SetDebugMaterial

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalMeshActor.h, строка 35 · prototype

```
UE_API void ACustomizableSkeletalMeshActor::SetDebugMaterial(UMaterialInterface * InDebugMaterial)
```

[Разбор связанной реализации](symbols-0519.md#sym-518275)

<a id="sym-518836"></a>

## ACustomizableSkeletalMeshActor::EnableDebugMaterial

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalMeshActor.h, строка 39 · prototype

```
UE_API void ACustomizableSkeletalMeshActor::EnableDebugMaterial(bool bEnableDebugMaterial)
```

[Разбор связанной реализации](symbols-0519.md#sym-518276)

<a id="sym-518837"></a>

## ACustomizableSkeletalMeshActor::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalMeshActor.h, строка 41 · prototype

```
UE_API UCustomizableSkeletalMeshActorPrivate * ACustomizableSkeletalMeshActor::GetPrivate()
```

[Разбор связанной реализации](symbols-0519.md#sym-518277)

<a id="sym-518838"></a>

## ACustomizableSkeletalMeshActor::GetPrivate

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalMeshActor.h, строка 42 · prototype

```
UE_API const UCustomizableSkeletalMeshActorPrivate * ACustomizableSkeletalMeshActor::GetPrivate() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518278)

<a id="sym-518839"></a>

## ACustomizableSkeletalMeshActor::SwitchComponentsMaterials

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/CustomizableSkeletalMeshActor.h, строка 47 · prototype

```
UE_API void ACustomizableSkeletalMeshActor::SwitchComponentsMaterials(UCustomizableObjectInstance * Instance)
```

[Разбор связанной реализации](symbols-0519.md#sym-518279)

Комментарий исходника

```
DEPRECATED
```

<a id="sym-518840"></a>

## ICustomizableObjectModule::Get

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 41 · function

```
ICustomizableObjectModule & ICustomizableObjectModule::Get()
```

Границы Ctags · строки 41–44

```
43 Возвращает FModuleManager::LoadModuleChecked< ICustomizableObjectModule >( "CustomizableObject" )
```

<a id="sym-518841"></a>

## ICustomizableObjectModule::IsAvailable

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 51 · function

```
bool ICustomizableObjectModule::IsAvailable()
```

AST · строки 51–54

```
53 Возвращает FModuleManager::Get().IsModuleLoaded( "CustomizableObject" )
```

<a id="sym-518842"></a>

## ICustomizableObjectModule::GetNumBoneInfluences

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 57 · prototype

```
ECustomizableObjectNumBoneInfluences ICustomizableObjectModule::GetNumBoneInfluences() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518843"></a>

## ICustomizableObjectModule::GetPluginVersion

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 60 · prototype

```
FString ICustomizableObjectModule::GetPluginVersion() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518844"></a>

## ICustomizableObjectModule::RegisterExtension

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 67 · prototype

```
void ICustomizableObjectModule::RegisterExtension(const UCustomizableObjectExtension * Extension)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518845"></a>

## ICustomizableObjectModule::UnregisterExtension

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 68 · prototype

```
void ICustomizableObjectModule::UnregisterExtension(const UCustomizableObjectExtension * Extension)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518846"></a>

## ICustomizableObjectModule::GetRegisteredExtensions

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 69 · prototype

```
TArrayView<const UCustomizableObjectExtension * const> ICustomizableObjectModule::GetRegisteredExtensions() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518847"></a>

## ICustomizableObjectModule::GetExtendedPinTypes

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 78 · prototype

```
TArrayView<const FRegisteredCustomizableObjectPinType> ICustomizableObjectModule::GetExtendedPinTypes() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518848"></a>

## ICustomizableObjectModule::GetAdditionalObjectNodePins

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 79 · prototype

```
TArrayView<const FRegisteredObjectNodeInputPin> ICustomizableObjectModule::GetAdditionalObjectNodePins() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518849"></a>

## ICustomizableObjectModule::RegisterExternalOperation

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 87 · prototype

```
void ICustomizableObjectModule::RegisterExternalOperation(const UScriptStruct * Operation)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518850"></a>

## ICustomizableObjectModule::UnregisterExternalOperation

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 92 · prototype

```
void ICustomizableObjectModule::UnregisterExternalOperation(const UScriptStruct * Operation)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518851"></a>

## GetPlayerCustomizableObjectInstanceUsage

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 98 · prototype

```
UCustomizableObjectInstanceUsage * GetPlayerCustomizableObjectInstanceUsage(const int32 SlotID,const UWorld * CurrentWorld,const int32 PlayerIndex=0)
```

[Разбор связанной реализации](symbols-0519.md#sym-518103)

<a id="sym-518852"></a>

## PrintParticipatingPackagesDiff

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/ICustomizableObjectModule.h, строка 101 · prototype

```
void PrintParticipatingPackagesDiff(const TArray<FName> & OutOfDatePackages,const TArray<FName> & AddedPackages,const TArray<FName> & RemovedPackages,bool bReleaseVersion)
```

[Разбор связанной реализации](symbols-0519.md#sym-518106)

<a id="sym-518853"></a>

## FMultilayerProjectorLayer::Read

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/MultilayerProjector.h, строка 26 · prototype

```
void FMultilayerProjectorLayer::Read(const FCustomizableObjectInstanceDescriptor & Descriptor,const FString & ParamName,int32 Index)
```

[Разбор связанной реализации](symbols-0519.md#sym-518325)

Комментарий исходника

```
Read the Layer from the Instance Parameters.

@param Descriptor Instance Descriptor.
@param Index Index where to read the Layer in the Instance Parameters.
```

<a id="sym-518854"></a>

## FMultilayerProjectorLayer::Write

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/MultilayerProjector.h, строка 33 · prototype

```
void FMultilayerProjectorLayer::Write(FCustomizableObjectInstanceDescriptor & Descriptor,const FString & ParamName,int32 Index) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518326)

Комментарий исходника

```
Write to Layer to the Instance Parameters.

@param Descriptor Instance Descriptor.
@param Index Index where to write the Layer in the Instance Parameters.
```

<a id="sym-518855"></a>

## GetTypeHash

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/MultilayerProjector.h, строка 58 · prototype

```
uint32 GetTypeHash(const FMultilayerProjectorLayer & Key)
```

[Разбор связанной реализации](symbols-0519.md#sym-518327)

<a id="sym-518856"></a>

## IMutableClothingModule::UpdateClothSimulationLOD

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/Plugins/IMutableClothingModule.h, строка 32 · prototype

```
bool IMutableClothingModule::UpdateClothSimulationLOD(int32 InSimulationLODIndex,UClothingAssetCommon & InOutClothingAsset,TConstArrayView<TArrayView<FMeshToMeshVertData>> InOutAttachedLODsRenderData)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518857"></a>

## IMutableClothingModule::FixLODTransitionMappings

Plugins/Mutable/Source/CustomizableObject/Public/MuCO/Plugins/IMutableClothingModule.h, строка 46 · prototype

```
void IMutableClothingModule::FixLODTransitionMappings(int32 InSimulationLODIndex,UClothingAssetCommon & InOutClothingAsset)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518858"></a>

## GetCompilationOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompilationOptions.h, строка 12 · prototype

```
UE_API FCompilationOptions GetCompilationOptions(const UCustomizableObject & Object)
```

[Разбор связанной реализации](symbols-0519.md#sym-518948)

<a id="sym-518859"></a>

## FCompilationRequest::FCompilationRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 20 · prototype

```
UE_API FCompilationRequest::FCompilationRequest(UCustomizableObject & CustomizableObject)
```

[Разбор связанной реализации](symbols-0519.md#sym-518949)

<a id="sym-518860"></a>

## FCompilationRequest::GetCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 22 · prototype

```
UE_API UCustomizableObject * FCompilationRequest::GetCustomizableObject()
```

[Разбор связанной реализации](symbols-0519.md#sym-518950)

<a id="sym-518861"></a>

## FCompilationRequest::SetDerivedDataCachePolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 24 · prototype

```
UE_API void FCompilationRequest::SetDerivedDataCachePolicy(UE::DerivedData::ECachePolicy InCachePolicy)
```

[Разбор связанной реализации](symbols-0519.md#sym-518951)

<a id="sym-518862"></a>

## FCompilationRequest::GetDerivedDataCachePolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 25 · prototype

```
UE_API UE::DerivedData::ECachePolicy FCompilationRequest::GetDerivedDataCachePolicy() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518952)

<a id="sym-518863"></a>

## FCompilationRequest::BuildDerivedDataCacheKey

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 27 · prototype

```
UE_API void FCompilationRequest::BuildDerivedDataCacheKey()
```

[Разбор связанной реализации](symbols-0519.md#sym-518953)

<a id="sym-518864"></a>

## FCompilationRequest::GetDerivedDataCacheKey

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 28 · prototype

```
UE_API UE::DerivedData::FCacheKey FCompilationRequest::GetDerivedDataCacheKey() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518954)

<a id="sym-518865"></a>

## FCompilationRequest::SetCompilationState

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 30 · prototype

```
UE_API void FCompilationRequest::SetCompilationState(ECompilationStatePrivate InState,ECompilationResultPrivate InResult)
```

[Разбор связанной реализации](symbols-0519.md#sym-518955)

<a id="sym-518866"></a>

## FCompilationRequest::GetCompilationState

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 32 · prototype

```
UE_API ECompilationStatePrivate FCompilationRequest::GetCompilationState() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518956)

<a id="sym-518867"></a>

## FCompilationRequest::GetCompilationResult

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 33 · prototype

```
UE_API ECompilationResultPrivate FCompilationRequest::GetCompilationResult() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518957)

<a id="sym-518868"></a>

## FCompilationRequest::operator ==

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CompileRequest.h, строка 35 · prototype

```
UE_API bool FCompilationRequest::operator ==(const FCompilationRequest & Other) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518958)

<a id="sym-518869"></a>

## CustomizableObjectBenchmarkingUtils::GenerateDeterministicSetOfInstances

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectBenchmarkingUtils.h, строка 23 · prototype

```
bool CustomizableObjectBenchmarkingUtils::GenerateDeterministicSetOfInstances(UCustomizableObject & TargetCustomizableObject,const uint16 InstancesPerState,TSpscQueue<TStrongObjectPtr<UCustomizableObjectInstance>> & OutGeneratedInstances,uint32 & OutSuccesfullyGeneratedInstanceCount)
```

[Разбор связанной реализации](symbols-0520.md#sym-519143)

Комментарий исходника

```
Generates a set of instances. If the CO does not change the instances generated from one run to the other will be equal.
@param TargetCustomizableObject The customizable object used to generate the set of deterministic instances.
@param InstancesPerState The target amount of instances we want generated for each state of the CO. Ex: If the CO has 2 states and we define 4 here we will get a total of 2 * 4 instances as output.
@param OutGeneratedInstances Queue with the generated instances. Based on the amount of states and the value set in InstancesPerState
@param OutSuccesfullyGeneratedInstanceCount The total of instances generated successfully [0 , InstancesPerState * COStateCount]
@return
```

<a id="sym-518870"></a>

## CustomizableObjectBenchmarkingUtils::GetOptimizationLevelForBenchmarking

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectBenchmarkingUtils.h, строка 30 · prototype

```
int32 CustomizableObjectBenchmarkingUtils::GetOptimizationLevelForBenchmarking()
```

[Разбор связанной реализации](symbols-0520.md#sym-519144)

Комментарий исходника

```
Returns the optimization level to be used in benchmarking runs
@return Am integer value representing the optimization level that should be used for benchmarking runs
```

<a id="sym-518871"></a>

## ScheduleCOCompilationForBaking

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 17 · prototype

```
void ScheduleCOCompilationForBaking(UCustomizableObjectInstance & InTargetInstance,const FCompileNativeDelegate & InCustomizableObjectCompilationDelegate,const bool bPerformPartialCompilation=false)
```

[Разбор связанной реализации](symbols-0521.md#sym-520117)

Комментарий исходника

```
Schedules the async compilation of a given Customizable object and, if a Customizable Object Instance is provided, tries to compile only the data required
for that given COI. Use the delegate to know when the operation has completed.
@param InTargetInstance The Customizable Object Instance generated from the provided COI that we want to use to limit the scope of the CO compilation.
@param InCustomizableObjectCompilationDelegate Delegate invoked once the compilation has completed.
@param bPerformPartialCompilation Instead of compiling all the data from the InTargetInstance Co just compile the data required for the provided instance.
todo: UE-315780 Make this option true by default when the compilation warnings caused by it are resolved
```

<a id="sym-518872"></a>

## FResourceBakingData::FResourceBakingData

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 28 · function

```
FResourceBakingData::FResourceBakingData(const FString & InPrefix,const FString & inUserGivenName,const FString & InRawResourceName,const FString & InComponentName,const FString & InAssetPath,bool bInRemoveRestrictedChars)
```

AST · строки 28–37

```
28 Инициализирует — : Prefix(InPrefix), ResourceName(InRawResourceName), ComponentName(InComponentName), UserGivenName(inUserGivenName), AssetPath(InAssetPath), bReplaceRestrictedChars(bInRemoveRestrictedChars)
36 Вызывает check(!AssetPath.IsEmpty())
```

<a id="sym-518873"></a>

## FResourceBakingData::Validate

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 43 · prototype

```
bool FResourceBakingData::Validate() const
```

[Разбор связанной реализации](symbols-0521.md#sym-520100)

Комментарий исходника

```
Ensure that the data contained in this object is valid and well-formed
@return true If it is ok, false otherwise
```

<a id="sym-518874"></a>

## FResourceBakingData::GetResourceComposedName

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 49 · prototype

```
FString FResourceBakingData::GetResourceComposedName()
```

[Разбор связанной реализации](symbols-0521.md#sym-520098)

Комментарий исходника

```
Generate and get the Composed Resource Name to be used when duplicating (baking) the object represented by this data structure
@return The string composed like so : Prefix_ObjectName_ResourceName(_UniqueAssetSuffix)
```

<a id="sym-518875"></a>

## FResourceBakingData::GetResourceComposedFullPath

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 55 · prototype

```
FString FResourceBakingData::GetResourceComposedFullPath()
```

[Разбор связанной реализации](symbols-0521.md#sym-520099)

Комментарий исходника

```
Get the complete path to be used when duplicating the package to decide where and how the package is named
@return The AssetPath/ComposedResourceName
```

<a id="sym-518876"></a>

## FResourceBakingData::MakeComposedResourceNameUnique

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 63 · prototype

```
void FResourceBakingData::MakeComposedResourceNameUnique(const TArray<UObject * > & InCachedResources)
```

[Разбор связанной реализации](symbols-0521.md#sym-520102)

Комментарий исходника

```
Given the ComposedName looks for it in the provided array and updates this object data so the next time the ComposedName is generated is unique
@param InCachedResources Array of resources we want to make sure the new name does not collide with.
@note This does not check the actual path of the objects, just the name as this is intended to be used during the runtime of the bake to prevent collisions
within the same bake
```

<a id="sym-518877"></a>

## FResourceBakingData::ComputePackageSaveResolutionType

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 68 · prototype

```
void FResourceBakingData::ComputePackageSaveResolutionType()
```

[Разбор связанной реализации](symbols-0521.md#sym-520104)

Комментарий исходника

```
Check if the file with the AssetPath + Composed name already exists, and based on that determines the save type to be performed
```

<a id="sym-518878"></a>

## FResourceBakingData::GetPrefixSection

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 74 · prototype

```
FString FResourceBakingData::GetPrefixSection() const
```

[Разбор связанной реализации](symbols-0521.md#sym-520105)

Комментарий исходника

```
Get the section of the ComposedResourceName that represents the prefix.
@return The prefix string.
```

<a id="sym-518879"></a>

## FResourceBakingData::GetComponentNameSection

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 80 · prototype

```
FString FResourceBakingData::GetComponentNameSection() const
```

[Разбор связанной реализации](symbols-0521.md#sym-520106)

Комментарий исходника

```
Get the section of the ComposedResourceName that represents the Component Name
@return The Component name section.
```

<a id="sym-518880"></a>

## FResourceBakingData::GetUserGivenNameSection

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 86 · prototype

```
FString FResourceBakingData::GetUserGivenNameSection() const
```

[Разбор связанной реализации](symbols-0521.md#sym-520107)

Комментарий исходника

```
Get the section of the ComposedResourceName that represents the User provided name
@return The User given name section. It can be empty.
```

<a id="sym-518881"></a>

## FResourceBakingData::GetResourceNameSection

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 92 · prototype

```
FString FResourceBakingData::GetResourceNameSection() const
```

[Разбор связанной реализации](symbols-0521.md#sym-520108)

Комментарий исходника

```
Get the section of the ComposedResourceName that represents the actual Resource Name.
@return The Resource name section.
```

<a id="sym-518882"></a>

## FResourceBakingData::GetUniqueAssetNameSuffixSection

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 98 · prototype

```
FString FResourceBakingData::GetUniqueAssetNameSuffixSection() const
```

[Разбор связанной реализации](symbols-0521.md#sym-520109)

Комментарий исходника

```
*
Get the section of the ComposedResourceName that represents the uniqueness suffix added to make the name unique.
@return The suffix section.
```

<a id="sym-518883"></a>

## FResourceBakingData::GetObjectWithNameIndex

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 108 · prototype

```
int32 FResourceBakingData::GetObjectWithNameIndex(const FString & InName,const TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520101)

Комментарий исходника

```
Given a collection of UObjects return the index of the one that matches the name provided
@param InName The name of the object we are looking for
@param Objects The collection of objects we want to check for an element with the given name
@return The index of the element whose name matches the one provided or INDEX_NONE if the element could not be found
```

<a id="sym-518884"></a>

## FResourceBakingData::DoesPackageExist

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 114 · prototype

```
bool FResourceBakingData::DoesPackageExist(const FString & InPackageFullName,const FString & InAssetName) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520103)

Комментарий исходника

```
Get the package our data points to. This is based on the AssetPath and the ComposedResourceName
@return True if the asset is already at path
```

<a id="sym-518885"></a>

## FResourceBakingData::GetCachedComposedResourceName

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 122 · prototype

```
FString FResourceBakingData::GetCachedComposedResourceName() const
```

[Разбор связанной реализации](symbols-0521.md#sym-520097)

Комментарий исходника

```
Get the last generated Composed Resource Name.
@note As the ComposedResourceName changes over time as we update the parts that form it this method is only safe to call once the asset has been baked
as no more changes to the CachedComposedResourceName are to be expected
@return The last generated ComposedResourceName.
```

<a id="sym-518886"></a>

## ScheduleInstanceUpdateForBaking

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 198 · prototype

```
void ScheduleInstanceUpdateForBaking(UCustomizableObjectInstance & InInstance,FInstanceUpdateNativeDelegate & InInstanceUpdateDelegate)
```

[Разбор связанной реализации](symbols-0521.md#sym-520118)

Комментарий исходника

```
Schedules the async update of the target instance. It will clear previous update data.
This method will also take care of setting and later resetting the state of the Customizable Object System.
@param InInstance The instance we want to update so we can later bake it's resources.
@param InInstanceUpdateDelegate Delegate to be called after the instance gets updated.
```

<a id="sym-518887"></a>

## BakeCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 209 · prototype

```
bool BakeCustomizableObjectInstance(UCustomizableObjectInstance & InInstance,const FBakingConfiguration & Configuration,bool bIsUnattendedExecution,TMap<UPackage *,const FResourceBakingData> & OutSavedPackages)
```

[Разбор связанной реализации](symbols-0521.md#sym-520121)

Комментарий исходника

```
Serializes onto disk the resources used by the targeted Customizable Object Instance. The operation can be configured in the FInstanceBakingSettings settings object.
@param InInstance The mutable COI instance whose resources we want to bake onto disk
@param Configuration The baking configuration object with all the settings to be used for this baking operation.
@param bIsUnattendedExecution Determines if we want to run this method and show prompts for user interaction or if we want to automatically chose the more sensible option (without the need of user interaction)
@param OutSavedPackages A collection with the packages marked for save.
@return True if the baking operation could be completed without issues and false otherwise
```

<a id="sym-518888"></a>

## BakeCustomizableObjectInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectInstanceBakingUtils.h, строка 223 · prototype

```
bool BakeCustomizableObjectInstance(UCustomizableObjectInstance & InInstance,const FBakingConfiguration & Configuration,bool bIsUnattendedExecution)
```

[Разбор связанной реализации](symbols-0521.md#sym-520122)

Комментарий исходника

```
Serializes onto disk the resources used by the targeted Customizable Object Instance. The operation can be configured in the FInstanceBakingSettings settings object.
@param InInstance The mutable COI instance whose resources we want to bake onto disk
@param Configuration The baking configuration object with all the settings to be used for this baking operation.
@param bIsUnattendedExecution Determines if we want to run this method and show prompts for user interaction or if we want to automatically chose the more sensible option (without the need of user interaction)
@return True if the baking operation could be completed without issues and false otherwise
```

<a id="sym-518889"></a>

## UCustomizableObjectSkeletalMeshThumbnailRenderer::EvictThumbnailScene

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/CustomizableObjectSkeletalMeshThumbnailRenderer.h, строка 14 · function

```
void UCustomizableObjectSkeletalMeshThumbnailRenderer::EvictThumbnailScene(const UObject * Object)
```

Передаёт управление ThumbnailSceneCache.RemoveThumbnailScene с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает ThumbnailSceneCache.RemoveThumbnailScene(Object)
```

<a id="sym-518890"></a>

## ICustomizableObjectEditorModulePrivate::Get

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/ICustomizableObjectEditorModulePrivate.h, строка 15 · function

```
ICustomizableObjectEditorModulePrivate * ICustomizableObjectEditorModulePrivate::Get()
```

AST · строки 15–18

```
17 Возвращает FModuleManager::LoadModulePtr<ICustomizableObjectEditorModulePrivate>(MODULE_NAME_COE)
```

<a id="sym-518891"></a>

## ICustomizableObjectEditorModulePrivate::GetChecked

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/ICustomizableObjectEditorModulePrivate.h, строка 20 · function

```
ICustomizableObjectEditorModulePrivate & ICustomizableObjectEditorModulePrivate::GetChecked()
```

Границы Ctags · строки 20–23

```
22 Возвращает FModuleManager::LoadModuleChecked<ICustomizableObjectEditorModulePrivate>(MODULE_NAME_COE)
```

<a id="sym-518892"></a>

## ICustomizableObjectEditorModulePrivate::EnqueueCompileRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/ICustomizableObjectEditorModulePrivate.h, строка 25 · prototype

```
void ICustomizableObjectEditorModulePrivate::EnqueueCompileRequest(const TSharedRef<FCompilationRequest> & InCompilationRequest,bool bForceRequest=false)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518893"></a>

## ICustomizableObjectEditorModulePrivate::GetExternalPinTypeColors

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/ICustomizableObjectEditorModulePrivate.h, строка 27 · prototype

```
const TMap<FName,FLinearColor> & ICustomizableObjectEditorModulePrivate::GetExternalPinTypeColors() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518894"></a>

## ICustomizableObjectEditorModulePrivate::GetExternalPinFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/ICustomizableObjectEditorModulePrivate.h, строка 29 · prototype

```
const TMap<FName,FText> & ICustomizableObjectEditorModulePrivate::GetExternalPinFriendlyName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518895"></a>

## ICustomizableObjectEditorModulePrivate::GetExternalPinTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Internal/MuCOE/ICustomizableObjectEditorModulePrivate.h, строка 31 · prototype

```
const TMap<FName,TStrongObjectPtr<const UScriptStruct>> & ICustomizableObjectEditorModulePrivate::GetExternalPinTypes() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-518896"></a>

## UAssetDefinition_CustomizableObject::OpenAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 28 · function

```
EAssetCommandResult UAssetDefinition_CustomizableObject::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 28–39

```
30 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
32 Перебор — for (UCustomizableObject* Object : OpenArgs.LoadObjects<UCustomizableObject>())
34   Объявляет — const TSharedPtr<FCustomizableObjectEditor> Editor = MakeShared<FCustomizableObjectEditor>(*Object);
35   Вызывает Editor->InitCustomizableObjectEditor(Mode, OpenArgs.ToolkitHost)
38 Возвращает EAssetCommandResult::Handled
```

<a id="sym-518897"></a>

## UAssetDefinition_CustomizableObject::GetAssetCategories

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 41 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CustomizableObject::GetAssetCategories() const
```

AST · строки 41–48

```
43 Объявляет — static const auto Categories = { FAssetCategoryPath(NSLOCTEXT("AssetDefinition", "CustomizableObjectCategory", "Mutable")) };
47 Возвращает Categories
```

<a id="sym-518898"></a>

## UAssetDefinition_CustomizableObject::ActivateAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 51 · function

```
EAssetCommandResult UAssetDefinition_CustomizableObject::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 51–81

```
53 Объявляет — const EAssetActivationMethod ActivationType = ActivateArgs.ActivationMethod;
54 Объявляет — const TConstArrayView<FAssetData,int> AssetsToActivate = ActivateArgs.Assets;
56 Если ( ActivationType == EAssetActivationMethod::DoubleClicked || ActivationType == EAssetActivationMethod::Opened )
58   Если ( ActivateArgs.Assets.Num() == 1 )
60     Объявляет — const FAssetData* FirstAsset = AssetsToActivate.GetData();
61     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(UE::Mutable::Private::LoadObject(*FirstAsset))
63   Иначе
63     Если ( ActivateArgs.Assets.Num() > 1 )
66       Объявляет — TArray<UObject*> ObjectsToOpen;
67       Вызывает ObjectsToOpen.Reserve(AssetsToActivate.Num())
68       Перебор — for (const FAssetData& ToOpen : AssetsToActivate)
70         Вызывает ObjectsToOpen.Add(UE::Mutable::Private::LoadObject(ToOpen))
72       Вызывает ObjectsToOpen.Shrink()
74       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(ObjectsToOpen)
77   Возвращает EAssetCommandResult::Handled
80 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-518899"></a>

## UAssetDefinition_CustomizableObject::GetAssetOpenSupport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 83 · function

```
FAssetOpenSupport UAssetDefinition_CustomizableObject::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами EAssetOpenMethod::Edit,true,EToolkitMode::Standalone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–87

```
86 Возвращает FAssetOpenSupport(EAssetOpenMethod::Edit,true,EToolkitMode::Standalone)
```

<a id="sym-518900"></a>

## MenuExtension_CustomizableObject::ExecuteNewInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 92 · function

```
void MenuExtension_CustomizableObject::ExecuteNewInstance(const FToolMenuContext & InContext)
```

AST · строки 92–137

```
94 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
95 Вызывает check(Context)
97 Объявляет — const FString DefaultSuffix = TEXT("_Inst");
98 Объявляет — TArray<UObject*> ObjectsToSync;
100 Перебор — for (UCustomizableObject* Object : Context->LoadSelectedObjects<UCustomizableObject>())
103   Объявляет — FString Name;
104   Объявляет — FString PackageName;
107   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
108   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
111   Объявляет — UPackage* Pkg = CreatePackage(*PackageName);
112   Если (Pkg)
114     Объявляет — UCustomizableObjectInstance* Instance = NewObject<UCustomizableObjectInstance>(Pkg, FName(*Name), RF_Public|RF_Standalone);
116     Если (Instance)
119       Вызывает Pkg->MarkPackageDirty()
121       Вызывает Instance->SetObject(Object)
123       Вызывает FAssetRegistryModule::AssetCreated(Instance)
125       Вызывает ObjectsToSync.Add(Instance)
130 Если ( ObjectsToSync.Num() > 0 )
132   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
133   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets( ObjectsToSync, /*bAllowLockedBrowsers=*/true )
135   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ObjectsToSync[0])
```

<a id="sym-518901"></a>

## MenuExtension_CustomizableObject::ExecuteEdit

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 139 · function

```
void MenuExtension_CustomizableObject::ExecuteEdit(const FToolMenuContext & InContext)
```

AST · строки 139–148

```
141 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
142 Вызывает check(Context)
144 Перебор — for (UCustomizableObject* Object : Context->LoadSelectedObjects<UCustomizableObject>())
146   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
```

<a id="sym-518902"></a>

## MenuExtension_CustomizableObject::RecompileObjects

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 159 · function

```
void MenuExtension_CustomizableObject::RecompileObjects(const FToolMenuContext & InMenuContext,ERecompileCO RecompileType)
```

AST · строки 159–248

```
161 Если (!UCustomizableObjectSystem::GetInstance())
163   Завершает вызов без значения
166 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
167 Если (AssetRegistryModule.Get().IsLoadingAssets())
169   Завершает вызов без значения
172 Объявляет — TArray<TSharedRef<FCompilationRequest>> CompilationRequests;
175 Если (RecompileType == ERecompileCO::RCO_Selected || RecompileType == ERecompileCO::RCO_SelectedGatherReferences)
177   Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InMenuContext);
178   Вызывает check(Context)
180   Объявляет — TArray<UCustomizableObject*> Objects = Context->LoadSelectedObjects<UCustomizableObject>();
181   Вызывает CompilationRequests.Reserve(Objects.Num())
183   Перебор — for (UCustomizableObject* Object : Objects)
185     Если (Object)
187       Объявляет — TSharedRef<FCompilationRequest> NewRequest = MakeShared<FCompilationRequest>(*Object);
188       Записывает в NewRequest->bSilentCompilation значение true
190       Если (RecompileType == ERecompileCO::RCO_SelectedGatherReferences)
192         Записывает в NewRequest->Options.bGatherReferences значение true
195       Вызывает CompilationRequests.Add(NewRequest)
199 Иначе
201   Объявляет — FARFilter AssetRegistryFilter;
202   Вызывает AssetRegistryFilter.ClassPaths.Add(FTopLevelAssetPath(TEXT("/Script/CustomizableObject"), TEXT("CustomizableObject")))
204   Объявляет — FText Msg;
205   Выбор ветви — switch (RecompileType)
207     Ветка ERecompileCO::RCO_All
208       Записывает в Msg значение LOCTEXT("AssetTypeActions_CustomizableObject_RecompileAll_Dialog", "Are you sure you want to recompile all Customizable Objects in this project?\n\nThis action might take a long time and leave the editor unresponsive until it finishes.")
209       Выходит из ближайшего цикла или switch — break;
210     Ветка ERecompileCO::RCO_AllRootObjects
211       Записывает в Msg значение LOCTEXT("AssetTypeActions_CustomizableObject_RecompileAllRoot_Dialog", "Are you sure you want to recompile all Root Customizable Objects in this project?\n\nThis action might take a long time and leave the editor unresponsive until it finishes.")
212       Вызывает AssetRegistryFilter.TagsAndValues.Add(FName("IsRoot"), FString::FromInt(1))
213       Выходит из ближайшего цикла или switch — break;
214     Ветка ERecompileCO::RCO_InMemory
215       Записывает в Msg значение LOCTEXT("AssetTypeActions_CustomizableObject_RecompileObjectsInMemory_Dialog", "Do you want to recompile all Customizable Objects in memory?\n\nThis action will compile objects referenced by the current level and other loaded objects.")
216       Выходит из ближайшего цикла или switch — break;
217     Ветка default
217       Вызывает check(false)
218       Выходит из ближайшего цикла или switch — break;
221   Если (FMessageDialog::Open(EAppMsgType::OkCancel, Msg) == EAppReturnType::Ok)
223     Объявляет — TArray<FAssetData> OutAssets;
224     Вызывает AssetRegistryModule.Get().GetAssets(AssetRegistryFilter, OutAssets)
226     Перебор — for (const FAssetData& Asset : OutAssets)
228       Если (RecompileType == ERecompileCO::RCO_InMemory && !Asset.IsAssetLoaded())
230         Переходит к следующей итерации — continue;
233       Объявляет — UCustomizableObject* Object = Cast<UCustomizableObject>(UE::Mutable::Private::LoadObject(Asset));
234       Если (Object)
236         Объявляет — TSharedRef<FCompilationRequest> NewRequest = MakeShared<FCompilationRequest>(*Object);
237         Записывает в NewRequest->bSilentCompilation значение true
238         Вызывает CompilationRequests.Add(NewRequest)
244 Перебор — for (const TSharedRef<FCompilationRequest>& CompilationRequest : CompilationRequests)
246   Вызывает ICustomizableObjectEditorModulePrivate::GetChecked().EnqueueCompileRequest(CompilationRequest)
```

<a id="sym-518903"></a>

## MenuExtension_CustomizableObject::GenerateCompilationSubmenu

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 251 · function

```
void MenuExtension_CustomizableObject::GenerateCompilationSubmenu(UToolMenu * InMenu)
```

AST · строки 251–310

```
253 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("CompileCOMenu");
257 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileSelected", "Selected");
258 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileSelectedTooltip", "Recompile selected Customizable Object.");
259 Объявляет — const FSlateIcon Icon = FSlateIcon();
261 Объявляет — FToolUIAction UIAction;
262 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&RecompileObjects,ERecompileCO::RCO_Selected)
263 Вызывает Section.AddMenuEntry("CustomizableObject_ExecuteCompileSelected", Label, ToolTip, Icon, UIAction)
268 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileSelectedGatherReferences", "Selected and Gather references");
269 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileSelectedGatherReferencesTooltip", "Recompile selected Customizable Object and gather references.");
270 Объявляет — const FSlateIcon Icon = FSlateIcon();
272 Объявляет — FToolUIAction UIAction;
273 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&RecompileObjects,ERecompileCO::RCO_SelectedGatherReferences)
274 Вызывает Section.AddMenuEntry("CustomizableObject_ExecuteCompileSelectedGatherReferences", Label, ToolTip, Icon, UIAction)
280 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileAll", "All");
281 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileAllToolTip", "Recompile all Customizable Object assets in the project. Can take a really long time and freeze the editor while it is compiling..");
282 Объявляет — const FSlateIcon Icon = FSlateIcon();
284 Объявляет — FToolUIAction UIAction;
285 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&RecompileObjects,ERecompileCO::RCO_All)
286 Вызывает Section.AddMenuEntry("CustomizableObject_ExecuteCompileAll", Label, ToolTip, Icon, UIAction)
291 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileRootObjects", "All root objects");
292 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileRootObjectsTooltip", "Recompile all Root Customizable Objects in the project. Can take a long time and freeze the editor while it is compiling.");
293 Объявляет — const FSlateIcon Icon = FSlateIcon();
295 Объявляет — FToolUIAction UIAction;
296 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&RecompileObjects,ERecompileCO::RCO_AllRootObjects)
297 Вызывает Section.AddMenuEntry("CustomizableObject_ExecuteCompileRoot", Label, ToolTip, Icon, UIAction)
302 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileObjectsInMemory", "All loaded objects");
303 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileObjectsInMemoryTooltip", "Recompile all Customizable Objects in memory. This action will compile objects referenced by the current level, CO Editors, etc. Can take a long time and freeze the editor while it is compiling.");
304 Объявляет — const FSlateIcon Icon = FSlateIcon();
306 Объявляет — FToolUIAction UIAction;
307 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&RecompileObjects,ERecompileCO::RCO_InMemory)
308 Вызывает Section.AddMenuEntry("CustomizableObject_ExecuteCompileMem", Label, ToolTip, Icon, UIAction)
```

<a id="sym-518904"></a>

## MenuExtension_CustomizableObject::__anon057495420102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 315 · function

```
MenuExtension_CustomizableObject::__anon057495420102
```

Лямбда AST · строки 315–372

```
315 Захват лямбды — []
316 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCustomizableObject::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // Here add the actions you want to be able to perform // Edit { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_Edit", "Edit"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_EditTooltip", "Opens the selected object in the customizable object editor."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEdit); InSection.AddMenuEntry("CustomizableObject_ExecuteEdit", Label, ToolTip, Icon, UIAction); } // New instance { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_NewInstance", "Create New Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_NewInstanceTooltip", "Creates a new instance of this customizable object."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewInstance); InSection.AddMenuEntry("CustomizableObject_ExecuteNewInstance", Label, ToolTip, Icon, UIAction); } // Recompile submenu { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileObjects", "Recompile"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileAllObjectsTooltip", "Recompile Customizable Objects actions."); const FSlateIcon Icon = FSlateIcon(); InSection.AddSubMenu( "CustomizableObject_ExecuteCompile", Label, ToolTip, FNewToolMenuDelegate::CreateStatic(&GenerateCompilationSubmenu)); } })); }))
```

<a id="sym-518905"></a>

## MenuExtension_CustomizableObject::__anon057495420102::__anon057495420202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 317 · function

```
MenuExtension_CustomizableObject::__anon057495420102::__anon057495420202()
```

Лямбда AST · строки 317–371

```
316 Захват лямбды — []
318 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
319 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCustomizableObject::StaticClass());
321 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
322 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // Here add the actions you want to be able to perform // Edit { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_Edit", "Edit"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_EditTooltip", "Opens the selected object in the customizable object editor."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEdit); InSection.AddMenuEntry("CustomizableObject_ExecuteEdit", Label, ToolTip, Icon, UIAction); } // New instance { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_NewInstance", "Create New Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_NewInstanceTooltip", "Creates a new instance of this customizable object."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewInstance); InSection.AddMenuEntry("CustomizableObject_ExecuteNewInstance", Label, ToolTip, Icon, UIAction); } // Recompile submenu { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileObjects", "Recompile"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileAllObjectsTooltip", "Recompile Customizable Objects actions."); const FSlateIcon Icon = FSlateIcon(); InSection.AddSubMenu( "CustomizableObject_ExecuteCompile", Label, ToolTip, FNewToolMenuDelegate::CreateStatic(&GenerateCompilationSubmenu)); } }))
```

<a id="sym-518906"></a>

## MenuExtension_CustomizableObject::__anon057495420102::__anon057495420202::__anon057495420302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.cpp, строка 323 · function

```
MenuExtension_CustomizableObject::__anon057495420102::__anon057495420202::__anon057495420302(FToolMenuSection& InSection)
```

Лямбда AST · строки 323–370

```
322 Захват лямбды — []
328 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_Edit", "Edit");
330 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_EditTooltip", "Opens the selected object in the customizable object editor.");
333 Объявляет — const FSlateIcon Icon = FSlateIcon();
335 Объявляет — FToolUIAction UIAction;
336 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteEdit)
337 Вызывает InSection.AddMenuEntry("CustomizableObject_ExecuteEdit", Label, ToolTip, Icon, UIAction)
342 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_NewInstance", "Create New Instance");
344 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_NewInstanceTooltip", "Creates a new instance of this customizable object.");
347 Объявляет — const FSlateIcon Icon = FSlateIcon();
349 Объявляет — FToolUIAction UIAction;
350 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteNewInstance)
351 Вызывает InSection.AddMenuEntry("CustomizableObject_ExecuteNewInstance", Label, ToolTip, Icon, UIAction)
356 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileObjects", "Recompile");
358 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObject", "CustomizableObject_RecompileAllObjectsTooltip", "Recompile Customizable Objects actions.");
361 Объявляет — const FSlateIcon Icon = FSlateIcon();
363 Вызывает InSection.AddSubMenu( "CustomizableObject_ExecuteCompile", Label, ToolTip, FNewToolMenuDelegate::CreateStatic(&GenerateCompilationSubmenu))
```

<a id="sym-518907"></a>

## UAssetDefinition_CustomizableObject::GetAssetDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.h, строка 17 · function

```
FText UAssetDefinition_CustomizableObject::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CustomizableObject", "Customizable Object". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CustomizableObject", "Customizable Object")
```

<a id="sym-518908"></a>

## UAssetDefinition_CustomizableObject::GetAssetColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.h, строка 19 · function

```
FLinearColor UAssetDefinition_CustomizableObject::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(234, 255, 0))
```

<a id="sym-518909"></a>

## UAssetDefinition_CustomizableObject::GetAssetClass

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CustomizableObject::GetAssetClass() const
```

Возвращает результат UCustomizableObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UCustomizableObject::StaticClass()
```

<a id="sym-518910"></a>

## UAssetDefinition_CustomizableObject::PerformAssetDiff

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.h, строка 23 · function

```
EAssetCommandResult UAssetDefinition_CustomizableObject::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 23–23

```
23 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-518911"></a>

## UAssetDefinition_CustomizableObject::OpenAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_CustomizableObject::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518896)

<a id="sym-518912"></a>

## UAssetDefinition_CustomizableObject::GetAssetCategories

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.h, строка 28 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CustomizableObject::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518897)

<a id="sym-518913"></a>

## UAssetDefinition_CustomizableObject::ActivateAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_CustomizableObject::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518898)

<a id="sym-518914"></a>

## UAssetDefinition_CustomizableObject::GetAssetOpenSupport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObject.h, строка 32 · prototype

```
FAssetOpenSupport UAssetDefinition_CustomizableObject::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518899)

<a id="sym-518915"></a>

## UAssetDefinition_CustomizableObjectInstance::OpenAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.cpp, строка 18 · function

```
EAssetCommandResult UAssetDefinition_CustomizableObjectInstance::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 18–29

```
20 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
22 Перебор — for (UCustomizableObjectInstance* Object : OpenArgs.LoadObjects<UCustomizableObjectInstance>())
24   Объявляет — const TSharedPtr<FCustomizableObjectInstanceEditor> Editor = MakeShared<FCustomizableObjectInstanceEditor>();
25   Вызывает Editor->InitCustomizableObjectInstanceEditor(Mode, OpenArgs.ToolkitHost, Object)
28 Возвращает EAssetCommandResult::Handled
```

<a id="sym-518916"></a>

## UAssetDefinition_CustomizableObjectInstance::GetAssetCategories

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.cpp, строка 31 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CustomizableObjectInstance::GetAssetCategories() const
```

AST · строки 31–40

```
33 Объявляет — static const std::initializer_list<FAssetCategoryPath> Categories = { // Asset can be found inside the Mutable submenu NSLOCTEXT("AssetTypeActions", "Mutable", "Mutable") };
39 Возвращает Categories
```

<a id="sym-518917"></a>

## UAssetDefinition_CustomizableObjectInstance::ActivateAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.cpp, строка 42 · function

```
EAssetCommandResult UAssetDefinition_CustomizableObjectInstance::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 42–69

```
45 Если (ActivateArgs.ActivationMethod == EAssetActivationMethod::DoubleClicked || ActivateArgs.ActivationMethod == EAssetActivationMethod::Opened)
47   Если (ActivateArgs.Assets.Num() == 1)
49     Объявляет — const FAssetData* FirstAsset = ActivateArgs.Assets.GetData();
50     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(UE::Mutable::Private::LoadObject(*FirstAsset))
52   Иначе
52     Если (ActivateArgs.Assets.Num() > 1)
54       Объявляет — TArray<UObject*> ObjectsToOpen{};
55       Вызывает ObjectsToOpen.Reserve(ActivateArgs.Assets.Num())
56       Перебор — for (const FAssetData& ToOpen : ActivateArgs.Assets)
58         Вызывает ObjectsToOpen.Add(UE::Mutable::Private::LoadObject(ToOpen))
60       Вызывает ObjectsToOpen.Shrink()
62       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(ObjectsToOpen)
65   Возвращает EAssetCommandResult::Handled
68 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-518918"></a>

## UAssetDefinition_CustomizableObjectInstance::GetAssetOpenSupport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.cpp, строка 71 · function

```
FAssetOpenSupport UAssetDefinition_CustomizableObjectInstance::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами EAssetOpenMethod::Edit,true,EToolkitMode::Standalone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–75

```
74 Возвращает FAssetOpenSupport(EAssetOpenMethod::Edit,true,EToolkitMode::Standalone)
```

<a id="sym-518919"></a>

## MenuExtension_CustomizableObjectInstance::ExecuteEdit

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.cpp, строка 80 · function

```
void MenuExtension_CustomizableObjectInstance::ExecuteEdit(const FToolMenuContext & ToolMenuContext)
```

AST · строки 80–89

```
82 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(ToolMenuContext);
83 Вызывает check(Context)
85 Перебор — for (UCustomizableObjectInstance* Object : Context->LoadSelectedObjects<UCustomizableObjectInstance>())
87   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
```

<a id="sym-518920"></a>

## MenuExtension_CustomizableObjectInstance::__anonf8abe4770102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.cpp, строка 93 · function

```
MenuExtension_CustomizableObjectInstance::__anonf8abe4770102
```

Лямбда AST · строки 93–117

```
93 Захват лямбды — []
94 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCustomizableObjectInstance::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // Here add the actions you want to be able to perform when right clicking the object in the Editor // Edit { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObjectInstance","CustomizableObjectInstance_Edit","Edit"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObjectInstance", "CustomizableObjectInstance_EditTooltip", "Opens the selected instances in the static mesh editor."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEdit); InSection.AddMenuEntry("CustomizableObject_ExecuteEdit", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-518921"></a>

## MenuExtension_CustomizableObjectInstance::__anonf8abe4770102::__anonf8abe4770202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.cpp, строка 95 · function

```
MenuExtension_CustomizableObjectInstance::__anonf8abe4770102::__anonf8abe4770202()
```

Лямбда AST · строки 95–116

```
94 Захват лямбды — []
96 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
97 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UCustomizableObjectInstance::StaticClass());
99 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
100 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // Here add the actions you want to be able to perform when right clicking the object in the Editor // Edit { const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObjectInstance","CustomizableObjectInstance_Edit","Edit"); const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObjectInstance", "CustomizableObjectInstance_EditTooltip", "Opens the selected instances in the static mesh editor."); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteEdit); InSection.AddMenuEntry("CustomizableObject_ExecuteEdit", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-518922"></a>

## MenuExtension_CustomizableObjectInstance::__anonf8abe4770102::__anonf8abe4770202::__anonf8abe4770302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.cpp, строка 101 · function

```
MenuExtension_CustomizableObjectInstance::__anonf8abe4770102::__anonf8abe4770202::__anonf8abe4770302(FToolMenuSection& InSection)
```

Лямбда AST · строки 101–115

```
100 Захват лямбды — []
106 Объявляет — const TAttribute<FText> Label = NSLOCTEXT("UAssetDefinition_CustomizableObjectInstance","CustomizableObjectInstance_Edit","Edit");
107 Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("UAssetDefinition_CustomizableObjectInstance", "CustomizableObjectInstance_EditTooltip", "Opens the selected instances in the static mesh editor.");
108 Объявляет — const FSlateIcon Icon = FSlateIcon();
110 Объявляет — FToolUIAction UIAction;
111 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteEdit)
112 Вызывает InSection.AddMenuEntry("CustomizableObject_ExecuteEdit", Label, ToolTip, Icon, UIAction)
```

<a id="sym-518923"></a>

## UAssetDefinition_CustomizableObjectInstance::GetAssetDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.h, строка 18 · function

```
FText UAssetDefinition_CustomizableObjectInstance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CustomizableObjectInstance", "Customizable Object Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CustomizableObjectInstance", "Customizable Object Instance")
```

<a id="sym-518924"></a>

## UAssetDefinition_CustomizableObjectInstance::GetAssetColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.h, строка 20 · function

```
FLinearColor UAssetDefinition_CustomizableObjectInstance::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(255, 82, 49))
```

<a id="sym-518925"></a>

## UAssetDefinition_CustomizableObjectInstance::GetAssetClass

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.h, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CustomizableObjectInstance::GetAssetClass() const
```

Возвращает результат UCustomizableObjectInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UCustomizableObjectInstance::StaticClass()
```

<a id="sym-518926"></a>

## UAssetDefinition_CustomizableObjectInstance::PerformAssetDiff

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.h, строка 24 · function

```
EAssetCommandResult UAssetDefinition_CustomizableObjectInstance::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 24–24

```
24 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-518927"></a>

## UAssetDefinition_CustomizableObjectInstance::OpenAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.h, строка 27 · prototype

```
EAssetCommandResult UAssetDefinition_CustomizableObjectInstance::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518915)

<a id="sym-518928"></a>

## UAssetDefinition_CustomizableObjectInstance::GetAssetCategories

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.h, строка 29 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CustomizableObjectInstance::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518916)

<a id="sym-518929"></a>

## UAssetDefinition_CustomizableObjectInstance::ActivateAssets

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.h, строка 31 · prototype

```
EAssetCommandResult UAssetDefinition_CustomizableObjectInstance::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518917)

<a id="sym-518930"></a>

## UAssetDefinition_CustomizableObjectInstance::GetAssetOpenSupport

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/AssetDefinition_CustomizableObjectInstance.h, строка 33 · prototype

```
FAssetOpenSupport UAssetDefinition_CustomizableObjectInstance::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518918)

<a id="sym-518931"></a>

## FCompilationMessageCache::FCompilationMessageCache

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.cpp, строка 5 · function

```
FCompilationMessageCache::FCompilationMessageCache()
```

Передаёт управление ClearMessageCounters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает ClearMessageCounters()
```

<a id="sym-518932"></a>

## FCompilationMessageCache::AddMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.cpp, строка 10 · function

```
bool FCompilationMessageCache::AddMessage(const FText & InMessage,const TArray<const UObject * > & InContext,EMessageSeverity::Type MessageSeverity,const ELoggerSpamBin SpamBin)
```

AST · строки 10–53

```
13 Объявляет — const FLoggedMessage Cached = { InMessage, InContext, MessageSeverity };
14 Если (LoggedMessages.Contains(Cached))
16   Возвращает false
20 Если (SpamBin != ELoggerSpamBin::ShowAll)
22   Объявляет — uint32 currentNumOfBinMessages = ++SpamBinCounts[static_cast<uint8>(SpamBin)];
23   Если (currentNumOfBinMessages > MaxSpamMessages)
25     Операция — IgnoredCount++
26     Вызывает IgnoredMessages.Add(Cached)
27     Возвращает false
31 Вызывает LoggedMessages.Add(Cached)
33 Выбор ветви — switch (MessageSeverity)
35   Ветка EMessageSeverity::Error
36     Операция — ErrorCount++
37     Выходит из ближайшего цикла или switch — break;
38   Ветка EMessageSeverity::PerformanceWarning
39     Операция — PerformanceWarningCount++
40     Выходит из ближайшего цикла или switch — break;
41   Ветка EMessageSeverity::Warning
42     Операция — WarningCount++
43     Выходит из ближайшего цикла или switch — break;
44   Ветка EMessageSeverity::Info
46     Выходит из ближайшего цикла или switch — break;
47   Ветка default
48     Вызывает checkNoEntry()
49     Выходит из ближайшего цикла или switch — break;
52 Возвращает true
```

<a id="sym-518933"></a>

## FCompilationMessageCache::GetMessages

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.cpp, строка 56 · function

```
void FCompilationMessageCache::GetMessages(TArray<FText> & OutWarningMessages,TArray<FText> & OutErrorMessages) const
```

AST · строки 56–86

```
58 Если (LoggedMessages.IsEmpty())
60   Завершает вызов без значения
63 Перебор — for (const FLoggedMessage& Log : LoggedMessages)
65   Выбор ветви — switch (Log.Severity)
67     Ветка EMessageSeverity::Info
69       Выходит из ближайшего цикла или switch — break;
71     Ветка EMessageSeverity::Error
72       Вызывает OutErrorMessages.Add(Log.Message)
73       Выходит из ближайшего цикла или switch — break;
76     Ветка EMessageSeverity::PerformanceWarning
77     Ветка EMessageSeverity::Warning
78       Вызывает OutWarningMessages.Add(Log.Message)
79       Выходит из ближайшего цикла или switch — break;
81     Ветка default
83       Вызывает checkNoEntry()
```

<a id="sym-518934"></a>

## FCompilationMessageCache::ClearMessagesArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.cpp, строка 89 · function

```
void FCompilationMessageCache::ClearMessagesArray()
```

AST · строки 89–93

```
91 Вызывает LoggedMessages.Empty()
92 Вызывает IgnoredMessages.Empty()
```

<a id="sym-518935"></a>

## FCompilationMessageCache::ClearMessageCounters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.cpp, строка 96 · function

```
void FCompilationMessageCache::ClearMessageCounters()
```

AST · строки 96–104

```
98 Записывает в PerformanceWarningCount значение 0
99 Записывает в WarningCount значение 0
100 Записывает в ErrorCount значение 0
101 Записывает в IgnoredCount значение 0
102 Вызывает SpamBinCounts.Empty()
103 Вызывает SpamBinCounts.SetNumZeroed(static_cast<uint8>(ELoggerSpamBin::ShowAll), EAllowShrinking::No)
```

<a id="sym-518936"></a>

## FCompilationMessageCache::GetWarningCount

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.cpp, строка 106 · function

```
uint32 FCompilationMessageCache::GetWarningCount(bool bIncludePerformanceWarnings) const
```

AST · строки 106–114

```
108 Если (bIncludePerformanceWarnings)
110   Возвращает WarningCount + PerformanceWarningCount
113 Возвращает WarningCount
```

<a id="sym-518937"></a>

## FCompilationMessageCache::GetErrorCount

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.cpp, строка 116 · function

```
uint32 FCompilationMessageCache::GetErrorCount() const
```

AST · строки 116–119

```
118 Возвращает ErrorCount
```

<a id="sym-518938"></a>

## FCompilationMessageCache::GetIgnoredCount

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.cpp, строка 121 · function

```
uint32 FCompilationMessageCache::GetIgnoredCount() const
```

AST · строки 121–124

```
123 Возвращает IgnoredCount
```

<a id="sym-518939"></a>

## FCompilationMessageCache::FCompilationMessageCache

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.h, строка 16 · prototype

```
UE_API FCompilationMessageCache::FCompilationMessageCache()
```

[Разбор связанной реализации](symbols-0519.md#sym-518931)

<a id="sym-518940"></a>

## FCompilationMessageCache::AddMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.h, строка 25 · prototype

```
UE_API bool FCompilationMessageCache::AddMessage(const FText & InMessage,const TArray<const UObject * > & InContext,const EMessageSeverity::Type MessageSeverity=EMessageSeverity::Warning,const ELoggerSpamBin SpamBin=ELoggerSpamBin::ShowAll)
```

[Разбор связанной реализации](symbols-0519.md#sym-518932)

Комментарий исходника

```
Method designed to serve as a way to add a new message to the collection of messages the compiler has produced as
part of the compilation process.
@param InMessage The message's text.
@param InContext The UObject that is related with the InMessage provided.
@param MessageSeverity Severity of the message.
@return True if the message is new and had not been added before. If it returns false it means it has not been logged again.
```

<a id="sym-518941"></a>

## FCompilationMessageCache::GetMessages

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.h, строка 33 · prototype

```
UE_API void FCompilationMessageCache::GetMessages(TArray<FText> & OutWarningMessages,TArray<FText> & OutErrorMessages) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518933)

Комментарий исходника

```
Provides the caller with separated arrays with all the warning and error messages.
@param OutWarningMessages Array with messages that can be interpreted as Warnings.
@param OutErrorMessages Array with messages that can be interpreted as errors.
@note Performance warnings are considered warnings so they get returned
```

<a id="sym-518942"></a>

## FCompilationMessageCache::ClearMessagesArray

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.h, строка 39 · prototype

```
UE_API void FCompilationMessageCache::ClearMessagesArray()
```

[Разбор связанной реализации](symbols-0519.md#sym-518934)

Комментарий исходника

```
Clear the array of logs
```

<a id="sym-518943"></a>

## FCompilationMessageCache::ClearMessageCounters

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.h, строка 42 · prototype

```
UE_API void FCompilationMessageCache::ClearMessageCounters()
```

[Разбор связанной реализации](symbols-0519.md#sym-518935)

Комментарий исходника

```
Clear the counters that show how many errors and warnings the array contains
```

<a id="sym-518944"></a>

## FCompilationMessageCache::GetWarningCount

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.h, строка 49 · prototype

```
UE_API uint32 FCompilationMessageCache::GetWarningCount(bool bIncludePerformanceWarnings) const
```

[Разбор связанной реализации](symbols-0519.md#sym-518936)

Комментарий исходника

```
Provides with the amount of messages cached as warnings
@param bIncludePerformanceWarnings If true the count will include performance and non performance related warnings.
If false only standard warnings will be returned to the caller.
@return Amount of warning messages cached.
```

<a id="sym-518945"></a>

## FCompilationMessageCache::GetErrorCount

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.h, строка 54 · prototype

```
UE_API uint32 FCompilationMessageCache::GetErrorCount() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518937)

Комментарий исходника

```
Provides the caller with the amount of messages cached as errors
@return Amount of error messages cached.
```

<a id="sym-518946"></a>

## FCompilationMessageCache::GetIgnoredCount

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.h, строка 59 · prototype

```
UE_API uint32 FCompilationMessageCache::GetIgnoredCount() const
```

[Разбор связанной реализации](symbols-0519.md#sym-518938)

Комментарий исходника

```
Provides the caller with the amount of messages ignored because they were too similar even if not identical.
@return Amount of error messages ignored.
```

<a id="sym-518947"></a>

## FCompilationMessageCache::FLoggedMessage::operator ==

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationMessageCache.h, строка 70 · function

```
bool FCompilationMessageCache::FLoggedMessage::operator ==(const FLoggedMessage & o) const
```

AST · строки 70–73

```
72 Возвращает Message.EqualTo(o.Message) && Context == o.Context && Severity == o.Severity
```

<a id="sym-518948"></a>

## GetCompilationOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompilationOptions.cpp, строка 12 · function

```
FCompilationOptions GetCompilationOptions(const UCustomizableObject & Object)
```

AST · строки 12–30

```
14 Объявляет — const UCustomizableObjectPrivate* RootObjectPrivate = GraphTraversal::GetRootObject(&Object)->GetPrivate();
16 Объявляет — FCompilationOptions Options;
17 Записывает в Options.TextureCompression значение RootObjectPrivate->TextureCompression
18 Записывает в Options.OptimizationLevel значение RootObjectPrivate->OptimizationLevel
19 Записывает в Options.TargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
20 Записывает в Options.EmbeddedDataBytesLimit значение RootObjectPrivate->EmbeddedDataBytesLimit
21 Записывает в Options.CustomizableObjectNumBoneInfluences значение ICustomizableObjectModule::Get().GetNumBoneInfluences()
22 Записывает в Options.bRealTimeMorphTargetsEnabled значение RootObjectPrivate->IsRealTimeMorphTargetsEnabled()
23 Записывает в Options.b16BitBoneWeightsEnabled значение RootObjectPrivate->Is16BitBoneWeightsEnabled()
24 Записывает в Options.bSkinWeightProfilesEnabled значение RootObjectPrivate->IsAltSkinWeightProfilesEnabled()
25 Записывает в Options.bPhysicsAssetMergeEnabled значение RootObjectPrivate->IsPhysicsAssetMergeEnabled()
26 Записывает в Options.bAnimBpPhysicsManipulationEnabled значение RootObjectPrivate->IsEnabledAnimBpPhysicsAssetsManipulation()
27 Записывает в Options.bUseLegacyLayouts значение RootObjectPrivate->ShouldUseLegacyLayouts()
29 Возвращает Options
```

<a id="sym-518949"></a>

## FCompilationRequest::FCompilationRequest

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 14 · function

```
FCompilationRequest::FCompilationRequest(UCustomizableObject & InCustomizableObject)
```

AST · строки 14–19

```
16 Записывает в CustomizableObject значение &InCustomizableObject
17 Записывает в Options значение GetCompilationOptions(InCustomizableObject)
18 Записывает в DDCPolicy значение UE::DerivedData::ECachePolicy::None
```

<a id="sym-518950"></a>

## FCompilationRequest::GetCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 22 · function

```
UCustomizableObject * FCompilationRequest::GetCustomizableObject()
```

Возвращает результат CustomizableObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает CustomizableObject.Get()
```

<a id="sym-518951"></a>

## FCompilationRequest::SetDerivedDataCachePolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 28 · function

```
void FCompilationRequest::SetDerivedDataCachePolicy(UE::DerivedData::ECachePolicy InCachePolicy)
```

AST · строки 28–33

```
30 Записывает в DDCPolicy значение InCachePolicy
31 Записывает в Options.bQueryCompiledDatafromDDC значение EnumHasAnyFlags(InCachePolicy, UE::DerivedData::ECachePolicy::Query)
32 Записывает в Options.bStoreCompiledDataInDDC значение EnumHasAnyFlags(InCachePolicy, UE::DerivedData::ECachePolicy::Store)
```

<a id="sym-518952"></a>

## FCompilationRequest::GetDerivedDataCachePolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 36 · function

```
UE::DerivedData::ECachePolicy FCompilationRequest::GetDerivedDataCachePolicy() const
```

AST · строки 36–39

```
38 Возвращает DDCPolicy
```

<a id="sym-518953"></a>

## FCompilationRequest::BuildDerivedDataCacheKey

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 41 · function

```
void FCompilationRequest::BuildDerivedDataCacheKey()
```

AST · строки 41–47

```
43 Если (UCustomizableObject* Object = CustomizableObject.Get())
45   Записывает в DDCKey значение Object->GetPrivate()->GetDerivedDataCacheKeyForOptions(Options)
```

<a id="sym-518954"></a>

## FCompilationRequest::GetDerivedDataCacheKey

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 50 · function

```
UE::DerivedData::FCacheKey FCompilationRequest::GetDerivedDataCacheKey() const
```

AST · строки 50–53

```
52 Возвращает DDCKey
```

<a id="sym-518955"></a>

## FCompilationRequest::SetCompilationState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 56 · function

```
void FCompilationRequest::SetCompilationState(ECompilationStatePrivate InState,ECompilationResultPrivate InResult)
```

AST · строки 56–60

```
58 Записывает в State значение InState
59 Записывает в Result значение InResult
```

<a id="sym-518956"></a>

## FCompilationRequest::GetCompilationState

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 63 · function

```
ECompilationStatePrivate FCompilationRequest::GetCompilationState() const
```

AST · строки 63–66

```
65 Возвращает State
```

<a id="sym-518957"></a>

## FCompilationRequest::GetCompilationResult

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 69 · function

```
ECompilationResultPrivate FCompilationRequest::GetCompilationResult() const
```

AST · строки 69–72

```
71 Возвращает Result
```

<a id="sym-518958"></a>

## FCompilationRequest::operator ==

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CompileRequest.cpp, строка 75 · function

```
bool FCompilationRequest::operator ==(const FCompilationRequest & Other) const
```

AST · строки 75–78

```
77 Возвращает CustomizableObject == Other.CustomizableObject && Options.TargetPlatform == Other.Options.TargetPlatform
```

<a id="sym-518959"></a>

## FCustomizableInstanceDetails::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 58 · function

```
TSharedRef<IDetailCustomization> FCustomizableInstanceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCustomizableInstanceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает MakeShareable(new FCustomizableInstanceDetails)
```

<a id="sym-518960"></a>

## FCustomizableInstanceDetails::CustomizeDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 64 · function

```
void FCustomizableInstanceDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 64–284

```
66 Записывает в LayoutBuilder значение DetailBuilder
68 Объявляет — TSharedPtr<const IDetailsView> DetailsView = DetailBuilder->GetDetailsViewSharedPtr();
69 Вызывает check(DetailsView.IsValid())
70 Вызывает check(DetailsView->GetSelectedObjects().Num())
72 Записывает в CustomInstance значение Cast<UCustomizableObjectInstance>(DetailsView->GetSelectedObjects()[0].Get())
73 Вызывает check(CustomInstance.IsValid())
75 Объявляет — TSharedPtr<IToolkit> FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(CustomInstance.Get());
76 Объявляет — TSharedPtr<ICustomizableObjectInstanceEditor> EditorPtr;
79 Если (FoundAssetEditor.IsValid())
81   Если (TSharedPtr<FCustomizableObjectInstanceEditor> InstanceEditor = StaticCastSharedPtr<FCustomizableObjectInstanceEditor>(FoundAssetEditor))
83     Записывает в EditorPtr значение StaticCastSharedPtr<ICustomizableObjectInstanceEditor>(InstanceEditor)
87 Если (!FoundAssetEditor.IsValid())
89   Записывает в FoundAssetEditor значение FToolkitManager::Get().FindEditorForAsset(CustomInstance->GetCustomizableObject())
92   Если (FoundAssetEditor.IsValid())
94     Если (TSharedPtr<FCustomizableObjectEditor> ObjectEditor = StaticCastSharedPtr<FCustomizableObjectEditor>(FoundAssetEditor))
96       Записывает в EditorPtr значение StaticCastSharedPtr<ICustomizableObjectInstanceEditor>(ObjectEditor)
100 Вызывает check(EditorPtr.IsValid())
102 Записывает в WeakEditor значение EditorPtr.ToWeakPtr()
105 Вызывает CustomInstance->UpdatedNativeDelegate.AddSP(this, &FCustomizableInstanceDetails::InstanceUpdated)
106 Вызывает CustomInstance->GetPrivate()->OnInstanceTransactedDelegate.AddSP(this, &FCustomizableInstanceDetails::OnInstanceTransacted)
109 Объявляет — IDetailCategoryBuilder& ResourcesCategory = DetailBuilder->EditCategory("Generated Resources");
110 Объявляет — IDetailCategoryBuilder& VisibilitySettingsCategory = DetailBuilder->EditCategory("ParametersVisibility");
111 Объявляет — IDetailCategoryBuilder& ParametersCategory = DetailBuilder->EditCategory("Instance Parameters");
114 Объявляет — UCustomizableObject* CustomizableObject = CustomInstance->GetCustomizableObject();
115 Если (!CustomizableObject)
117   Операция — VisibilitySettingsCategory.AddCustomRow(LOCTEXT("CustomizableInstanceDetails_NoCOMessage", "Instance Parameters")) [ SNew(STextBlock).Text(LOCTEXT("Model not compiled", "Model not compiled")) ]
122   Завершает вызов без значения
125 Вызывает CustomizableObject->GetPostCompileDelegate().AddSP(this, &FCustomizableInstanceDetails::ObjectCompiled)
127 Объявляет — TArray<UObject*> Private;
128 Вызывает Private.Add(CustomInstance->GetPrivate())
130 Объявляет — FAddPropertyParams PrivatePropertyParams;
131 Вызывает PrivatePropertyParams.HideRootObjectNode(true)
133 Вызывает ResourcesCategory.InitiallyCollapsed(true)
134 Объявляет — IDetailPropertyRow* PrivateDataRow = ResourcesCategory.AddExternalObjects(Private, EPropertyLocation::Default, PrivatePropertyParams);
137 Операция — VisibilitySettingsCategory.AddCustomRow(LOCTEXT("CustomizableInstanceDetails_StateSelector", "State")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("StateSelector_Text","State")) .ToolTipText(LOCTEXT("StateSelector_Tooltip","Select a state.")) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ GenerateStateSelector() ]
151 Операция — VisibilitySettingsCategory.AddCustomRow( LOCTEXT("CustomizableInstanceDetails_RuntimeParm", "Only Runtime") ) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("Only Runtime")) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SCheckBox) .IsChecked(CustomInstance->GetPrivate()->bShowOnlyRuntimeParameters ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &FCustomizableInstanceDetails::OnShowOnlyRuntimeSelectionChanged) ]
166 Операция — VisibilitySettingsCategory.AddCustomRow( LOCTEXT("CustomizableInstanceDetails_RelevantParam", "Only Relevant") ) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("Only Relevant")) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SCheckBox) .IsChecked(CustomInstance->GetPrivate()->bShowOnlyRelevantParameters ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &FCustomizableInstanceDetails::OnShowOnlyRelevantSelectionChanged) ]
181 Операция — VisibilitySettingsCategory.AddCustomRow( LOCTEXT("CustomizableInstanceDetails_UISections", "UI Sections") ) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("UI Sections")) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SCheckBox) .IsChecked(CustomInstance->GetPrivate()->bShowUISections ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &FCustomizableInstanceDetails::OnUseUISectionsSelectionChanged) ]
197 Операция — VisibilitySettingsCategory.AddCustomRow( LOCTEXT("CustomizableInstanceDetails_UIThumbnails", "UI Thumbnails") ) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("UI Thumbnails")) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SCheckBox) .IsChecked(CustomInstance->GetPrivate()->bShowUIThumbnails ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &FCustomizableInstanceDetails::OnUseUIThumbnailsSelectionChanged) ]
213 Объявляет — TSharedPtr<ICustomizableObjectInstanceEditor> Editor = GetEditorChecked();
214 Если (UCustomizableObjectEditorProperties* EditorProperties = Editor->GetEditorProperties())
216   Объявляет — IDetailPropertyRow* FilterPropertyRow = VisibilitySettingsCategory.AddExternalObjectProperty({ EditorProperties }, GET_MEMBER_NAME_CHECKED(UCustomizableObjectEditorProperties, Filter));
217   Вызывает check(FilterPropertyRow)
218   Вызывает FilterPropertyRow->GetPropertyHandle()->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCustomizableInstanceDetails::Refresh))
220   Записывает в Filter значение EditorProperties->Filter.GameplayTagsFilter
221   Записывает в FilterType значение EditorProperties->Filter.GameplayTagsFilterType
227 Операция — ParametersCategory.AddCustomRow(LOCTEXT("CustomizableInstanceDetails_CopyPasteResetButtons", "Copy Paste Reset")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(2.0f) .Padding(0.0f, 5.0f, 0.0f, 5.0f) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Copy_Parameters", "Copy Parameters")) .OnClicked(this, &FCustomizableInstanceDetails::OnCopyAllParameters) .IsEnabled(CustomInstance->HasAnyParameters()) .ToolTipText(FText::FromString(FString("Copy the preview Instance parameters"))) ] + SHorizontalBox::Slot() .FillWidth(2.0f) .Padding(0.0f, 5.0f, 0.0f, 5.0f) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Paste_Parameters", "Paste Parameters")) .OnClicked(this, &FCustomizableInstanceDetails::OnPasteAllParameters) .IsEnabled(CustomInstance->HasAnyParameters()) .ToolTipText(FText::FromString(FString("Paste the preview Instance parameters"))) ] + SHorizontalBox::Slot() .FillWidth(2.0f) .Padding(0.0f, 5.0f, 0.0f, 5.0f) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Reset_Integer_Parameters", "Reset parameters")) .OnClicked(this, &FCustomizableInstanceDetails::OnResetAllParameters) .IsEnabled(CustomInstance->HasAnyParameters()) .ToolTipText(FText::FromString(FString("Clear the preview Instance parameters"))) ] ]
266 Если (bool bHiddenParamsRuntime = GenerateParametersView(ParametersCategory))
268   Объявляет — FText HiddenParamsRuntimeMessage = LOCTEXT("CustomizableInstanceDetails_HiddenParamsRuntime", "Parameters are hidden due to their Runtime type. \nUncheck the Only Runtime checkbox to see them.");
270   Операция — ParametersCategory.AddCustomRow(LOCTEXT("CustomizableInstanceDetails_HiddenParamsRuntimeRow", "Parameters are hidden")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(2.0f) .Padding(0.0f, 15.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(HiddenParamsRuntimeMessage) .ToolTipText(HiddenParamsRuntimeMessage) .AutoWrapText(true) ] ]
```

<a id="sym-518961"></a>

## FCustomizableInstanceDetails::Refresh

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 287 · function

```
void FCustomizableInstanceDetails::Refresh() const
```

AST · строки 287–293

```
289 Если (IDetailLayoutBuilder* Layout = LayoutBuilder.Pin().Get())
291   Вызывает Layout->ForceRefreshDetails()
```

<a id="sym-518962"></a>

## FCustomizableInstanceDetails::UpdateInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 296 · function

```
void FCustomizableInstanceDetails::UpdateInstance()
```

AST · строки 296–306

```
298 Если (CustomInstance->GetPrivate()->UpdateLogger)
301   Вызывает CustomInstance->GetPrivate()->UpdateLogger->ClearLogMessageList()
304 Вызывает CustomInstance->UpdateSkeletalMeshAsync(true, true)
305 Вызывает CustomInstance->PostEditChange()
```

<a id="sym-518963"></a>

## FCustomizableInstanceDetails::InstanceUpdated

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 309 · function

```
void FCustomizableInstanceDetails::InstanceUpdated(UCustomizableObjectInstance * Instance) const
```

AST · строки 309–316

```
312 Если (!bUpdatingSlider)
314   Вызывает Refresh()
```

<a id="sym-518964"></a>

## FCustomizableInstanceDetails::ObjectCompiled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 319 · function

```
void FCustomizableInstanceDetails::ObjectCompiled()
```

AST · строки 319–325

```
321 Если (!bUpdatingSlider)
323   Вызывает Refresh()
```

<a id="sym-518965"></a>

## FCustomizableInstanceDetails::GenerateStateSelector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 330 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateStateSelector()
```

AST · строки 330–368

```
332 Объявляет — UCustomizableObject* CustomizableObject = CustomInstance->GetCustomizableObject();
335 Объявляет — const int NumStates = CustomizableObject->GetStateCount();
336 Объявляет — const int CurrentState = CustomInstance->GetPrivate()->GetState();
337 Объявляет — TSharedPtr<FString> CurrentStateName = nullptr;
340 Если (NumStates == 0)
342   Вызывает StateNames.Add(MakeShareable(new FString("Default")))
343   Записывает в CurrentStateName значение StateNames.Last()
346 Цикл — for (int StateIndex = 0; StateIndex < NumStates; ++StateIndex)
348   Если (StateIndex == CurrentState)
350     Записывает в CurrentStateName значение MakeShareable(new FString(CustomizableObject->GetPrivate()->GetStateName(StateIndex)))
351     Вызывает StateNames.Add(CurrentStateName)
353   Иначе
355     Вызывает StateNames.Add(MakeShareable(new FString(CustomizableObject->GetPrivate()->GetStateName(StateIndex))))
359 Вызывает StateNames.Sort([](const TSharedPtr<FString>& LHS, const TSharedPtr<FString>& RHS) { return *LHS < *RHS; })
364 Возвращает SNew(STextComboBox) .OptionsSource(&StateNames) .InitiallySelectedItem((CustomInstance->GetPrivate()->GetState() != -1) ? CurrentStateName : StateNames[0]) .OnSelectionChanged(this, &FCustomizableInstanceDetails::OnStateComboBoxSelectionChanged)
```

<a id="sym-518966"></a>

## FCustomizableInstanceDetails::GenerateStateSelector::__anoneb4e199e0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 360 · function

```
FCustomizableInstanceDetails::GenerateStateSelector::__anoneb4e199e0102(const TSharedPtr<FString>& LHS, const TSharedPtr<FString>& RHS)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — []
361 Возвращает *LHS < *RHS
```

<a id="sym-518967"></a>

## FCustomizableInstanceDetails::OnStateComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 371 · function

```
void FCustomizableInstanceDetails::OnStateComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 371–383

```
373 Если (Selection.IsValid())
376   Объявляет — FScopedTransaction LocalTransaction(LOCTEXT("OnStateSelectionChanged", "Change State"));
377   Вызывает CustomInstance->Modify()
378   Вызывает CustomInstance->SetCurrentState(*Selection)
381   Вызывает UpdateInstance()
```

<a id="sym-518968"></a>

## FCustomizableInstanceDetails::OnShowOnlyRuntimeSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 386 · function

```
void FCustomizableInstanceDetails::OnShowOnlyRuntimeSelectionChanged(ECheckBoxState InCheckboxState)
```

AST · строки 386–390

```
388 Записывает в CustomInstance->GetPrivate()->bShowOnlyRuntimeParameters значение InCheckboxState == ECheckBoxState::Checked
389 Вызывает Refresh()
```

<a id="sym-518969"></a>

## FCustomizableInstanceDetails::OnShowOnlyRelevantSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 393 · function

```
void FCustomizableInstanceDetails::OnShowOnlyRelevantSelectionChanged(ECheckBoxState InCheckboxState)
```

AST · строки 393–397

```
395 Записывает в CustomInstance->GetPrivate()->bShowOnlyRelevantParameters значение InCheckboxState == ECheckBoxState::Checked
396 Вызывает Refresh()
```

<a id="sym-518970"></a>

## FCustomizableInstanceDetails::OnUseUISectionsSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 400 · function

```
void FCustomizableInstanceDetails::OnUseUISectionsSelectionChanged(ECheckBoxState InCheckboxState)
```

AST · строки 400–404

```
402 Записывает в CustomInstance->GetPrivate()->bShowUISections значение InCheckboxState == ECheckBoxState::Checked
403 Вызывает Refresh()
```

<a id="sym-518971"></a>

## FCustomizableInstanceDetails::OnUseUIThumbnailsSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 406 · function

```
void FCustomizableInstanceDetails::OnUseUIThumbnailsSelectionChanged(ECheckBoxState InCheckboxState)
```

AST · строки 406–410

```
408 Записывает в CustomInstance->GetPrivate()->bShowUIThumbnails значение InCheckboxState == ECheckBoxState::Checked
409 Вызывает Refresh()
```

<a id="sym-518972"></a>

## FParameterInfo::operator ==

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 421 · function

```
bool FParameterInfo::operator ==(const FParameterInfo & Other)
```

Результат определяет оператор == для левого операнда ParamName и правого операнда Other.ParamName.

AST · строки 421–424

```
423 Возвращает ParamName == Other.ParamName
```

<a id="sym-518973"></a>

## operator <

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 426 · function

```
bool operator <(const FParameterInfo & A,const FParameterInfo & B)
```

AST · строки 426–436

```
428 Если (A.ParamUIOrder != B.ParamUIOrder)
430   Возвращает A.ParamUIOrder < B.ParamUIOrder
432 Иначе
434   Возвращает A.ParamName < B.ParamName
```

<a id="sym-518974"></a>

## FCustomizableInstanceDetails::SortParametersAndUISections

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 442 · function

```
void FCustomizableInstanceDetails::SortParametersAndUISections(const UCustomizableObject & CustomizableObject,TArray<FParameterInfo> & ParametersToSort) const
```

AST · строки 442–506

```
445 Вызывает ParametersToSort.Sort([&CustomizableObject, DefaultSectionName = this->DefaultSectionName](const FParameterInfo& A,const FParameterInfo& B) { const FMutableParamUIMetadata AParamIMetadata = CustomizableObject.GetParameterUIMetadata(A.ParamName); const FMutableParamUIMetadata BParamIMetadata = CustomizableObject.GetParameterUIMetadata(B.ParamName); const FString AParameterSectionName = !AParamIMetadata.UISectionName.IsEmpty() ? AParamIMetadata.UISectionName : DefaultSectionName; const FString BParameterSectionName = !BParamIMetadata.UISectionName.IsEmpty() ? BParamIMetadata.UISectionName : DefaultSectionName; return AParameterSectionName < BParameterSectionName; })
459 Объявляет — TMap<FString, uint32> SectionParameterMap;
460 Перебор — for (const FParameterInfo& ParameterInfo : ParametersToSort)
462   Объявляет — FString ParamSectionName = CustomizableObject.GetParameterUIMetadata(ParameterInfo.ParamName).UISectionName;
465   Если (ParamSectionName.IsEmpty())
467     Записывает в ParamSectionName значение DefaultSectionName
470   Если (SectionParameterMap.Contains(ParamSectionName))
472     Операция — SectionParameterMap[ParamSectionName] ++
474   Иначе
476     Вызывает SectionParameterMap.Add(ParamSectionName, 1)
481 Объявляет — uint32 SectionStartIndex = 0;
482 Перебор — for (const TPair<FString, uint32>& SectionAndParamIndex : SectionParameterMap)
484   Объявляет — const uint32 SectionParametersCount = SectionAndParamIndex.Value;
487   Объявляет — TArray<FParameterInfo> SectionParameters;
488   Цикл — for (uint32 ParamIndex = SectionStartIndex; ParamIndex < SectionStartIndex + SectionParametersCount; ++ParamIndex)
490     Вызывает SectionParameters.Add(ParametersToSort[ParamIndex])
494   Вызывает SectionParameters.Sort()
497   Объявляет — int32 SectionParametersIndex = 0;
498   Цикл — for (uint32 ParamIndex = SectionStartIndex; ParamIndex < SectionStartIndex + SectionParametersCount; ++ParamIndex)
500     Записывает в ParametersToSort[ParamIndex] значение SectionParameters[SectionParametersIndex++]
504   Обновляет SectionStartIndex операцией += с SectionParametersCount
```

<a id="sym-518975"></a>

## FCustomizableInstanceDetails::SortParametersAndUISections::__anoneb4e199e0202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 446 · function

```
FCustomizableInstanceDetails::SortParametersAndUISections::__anoneb4e199e0202(const FParameterInfo& A,const FParameterInfo& B)
```

Лямбда AST · строки 446–454

```
445 Захват лямбды — [&CustomizableObject, DefaultSectionName = this->DefaultSectionName]
447 Объявляет — const FMutableParamUIMetadata AParamIMetadata = CustomizableObject.GetParameterUIMetadata(A.ParamName);
448 Объявляет — const FMutableParamUIMetadata BParamIMetadata = CustomizableObject.GetParameterUIMetadata(B.ParamName);
450 Объявляет — const FString AParameterSectionName = !AParamIMetadata.UISectionName.IsEmpty() ? AParamIMetadata.UISectionName : DefaultSectionName;
451 Объявляет — const FString BParameterSectionName = !BParamIMetadata.UISectionName.IsEmpty() ? BParamIMetadata.UISectionName : DefaultSectionName;
453 Возвращает AParameterSectionName < BParameterSectionName
```

<a id="sym-518976"></a>

## FCustomizableInstanceDetails::GenerateParametersView

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 509 · function

```
bool FCustomizableInstanceDetails::GenerateParametersView(IDetailCategoryBuilder & DetailsCategory)
```

AST · строки 509–641

```
511 Вызывает ParamChildren.Empty()
512 Вызывает ParamHasParent.Empty()
513 Вызывает GeneratedSections.Empty()
514 Вызывает DynamicBrushes.Empty()
516 Объявляет — TArray<FParameterInfo> ParametersTree;
517 Объявляет — UCustomizableObject* CustomizableObject = CustomInstance->GetCustomizableObject();
519 Если (!CustomizableObject)
521   Возвращает false
524 Объявляет — bool bParametersHiddenRuntime = false;
526 Если (CustomInstance->GetPrivate()->bShowOnlyRuntimeParameters)
528   Объявляет — const int32 NumStateParameters = CustomizableObject->GetStateParameterCount(CustomInstance->GetCurrentState());
530   Если (NumStateParameters < CustomizableObject->GetParameterCount())
532     Записывает в bParametersHiddenRuntime значение true
535   Цикл — for (int32 ParamIndexInState = 0; ParamIndexInState < NumStateParameters; ++ParamIndexInState)
537     Объявляет — FParameterInfo ParameterSortInfo;
538     Записывает в ParameterSortInfo.ParamIndexInObject значение CustomizableObject->GetPrivate()->GetStateParameterIndex(CustomInstance->GetPrivate()->GetState(), ParamIndexInState)
540     Если (CustomInstance->GetPrivate()->IsParameterRelevant(ParameterSortInfo.ParamIndexInObject) && IsVisible(ParameterSortInfo.ParamIndexInObject))
542       Записывает в ParameterSortInfo.ParamName значение CustomizableObject->GetParameterName(ParameterSortInfo.ParamIndexInObject)
543       Записывает в ParameterSortInfo.ParamUIOrder значение CustomizableObject->GetParameterUIMetadata(ParameterSortInfo.ParamName).UIOrder
544       Вызывает ParametersTree.Add(ParameterSortInfo)
548   Если (CustomInstance->GetPrivate()->bShowUISections)
551     Вызывает SortParametersAndUISections(*CustomizableObject, ParametersTree)
553   Иначе
556     Вызывает ParametersTree.Sort()
559   Цикл — for (int32 ParamIndex = 0; ParamIndex < ParametersTree.Num(); ++ParamIndex)
561     Объявляет — const FParameterInfo& ParamInfo = ParametersTree[ParamIndex];
563     Если (CustomInstance->GetPrivate()->bShowUISections)
565       Объявляет — IDetailGroup* CurrentSection = GenerateParameterSection(DetailsCategory, *CustomizableObject, ParamInfo.ParamName);
566       Вызывает check(CurrentSection)
568       Если (!IsMultidimensionalProjector(ParamInfo.ParamIndexInObject))
570         Вызывает GenerateWidgetRow(CurrentSection->AddWidgetRow(), *CustomizableObject, ParamInfo.ParamName, ParamInfo.ParamIndexInObject)
572       Иначе
574         Объявляет — IDetailGroup* ProjectorGroup = &CurrentSection->AddGroup(FName(*ParamInfo.ParamName), FText::GetEmpty());
577         Вызывает ParentsGroups.Add(ParamInfo.ParamName, ProjectorGroup)
578         Вызывает GenerateWidgetRow(ProjectorGroup->HeaderRow(), *CustomizableObject, ParamInfo.ParamName, ParamInfo.ParamIndexInObject)
581     Иначе
583       Если (!IsMultidimensionalProjector(ParamInfo.ParamIndexInObject))
585         Вызывает GenerateWidgetRow(DetailsCategory.AddCustomRow(FText::FromString(ParamInfo.ParamName)), *CustomizableObject, ParamInfo.ParamName, ParamInfo.ParamIndexInObject)
587       Иначе
589         Объявляет — IDetailGroup* ProjectorGroup = &DetailsCategory.AddGroup(FName(*ParamInfo.ParamName), FText::GetEmpty());
592         Вызывает ParentsGroups.Add(ParamInfo.ParamName, ProjectorGroup)
593         Вызывает GenerateWidgetRow(ProjectorGroup->HeaderRow(), *CustomizableObject, ParamInfo.ParamName, ParamInfo.ParamIndexInObject)
598 Иначе
600   Объявляет — const int32 NumObjectParameter = CustomizableObject->GetParameterCount();
603   Цикл — for (int32 ParamIndexInObject = 0; ParamIndexInObject < NumObjectParameter; ++ParamIndexInObject)
605     Объявляет — FParameterInfo ParameterSortInfo;
606     Записывает в ParameterSortInfo.ParamIndexInObject значение ParamIndexInObject
607     Если ((!CustomInstance->GetPrivate()->bShowOnlyRelevantParameters || CustomInstance->GetPrivate()->IsParameterRelevant(ParameterSortInfo.ParamIndexInObject)) && IsVisible(ParameterSortInfo.ParamIndexInObject))
609       Записывает в ParameterSortInfo.ParamName значение CustomizableObject->GetParameterName(ParameterSortInfo.ParamIndexInObject)
610       Записывает в ParameterSortInfo.ParamUIOrder значение CustomizableObject->GetParameterUIMetadata(ParameterSortInfo.ParamName).UIOrder
611       Вызывает ParametersTree.Add(ParameterSortInfo)
615   Если (CustomInstance->GetPrivate()->bShowUISections)
618     Вызывает SortParametersAndUISections(*CustomizableObject, ParametersTree)
620   Иначе
623     Вызывает ParametersTree.Sort()
626   Цикл — for (int32 ParamIndexInObject = 0; ParamIndexInObject < ParametersTree.Num(); ++ParamIndexInObject)
628     Вызывает FillChildrenMap(ParametersTree[ParamIndexInObject].ParamIndexInObject)
631   Цикл — for (int32 ParamIndexInObject = 0; ParamIndexInObject < ParametersTree.Num(); ++ParamIndexInObject)
633     Если (!ParamHasParent.Find(ParametersTree[ParamIndexInObject].ParamIndexInObject))
635       Вызывает RecursivelyAddParamAndChildren(*CustomizableObject, ParametersTree[ParamIndexInObject].ParamIndexInObject, "", DetailsCategory)
640 Возвращает bParametersHiddenRuntime
```

<a id="sym-518977"></a>

## FCustomizableInstanceDetails::RecursivelyAddParamAndChildren

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 644 · function

```
void FCustomizableInstanceDetails::RecursivelyAddParamAndChildren(const UCustomizableObject & CustomizableObject,const int32 ParamIndexInObject,const FString ParentName,IDetailCategoryBuilder & DetailsCategory)
```

AST · строки 644–709

```
646 Объявляет — const FString ParamName = CustomizableObject.GetParameterName(ParamIndexInObject);
647 Объявляет — TArray<int32> Children;
649 Вызывает ParamChildren.MultiFind(ParamName, Children, true)
651 Если (ParentName.IsEmpty())
653   Если (CustomInstance->GetPrivate()->bShowUISections)
655     Объявляет — IDetailGroup* CurrentSection = GenerateParameterSection(DetailsCategory, CustomizableObject, ParamName);
656     Вызывает check(CurrentSection)
658     Если (Children.Num() == 0 && !IsMultidimensionalProjector(ParamIndexInObject))
660       Вызывает GenerateWidgetRow(CurrentSection->AddWidgetRow(), CustomizableObject, ParamName, ParamIndexInObject)
662     Иначе
664       Объявляет — IDetailGroup* ParentGroup = &CurrentSection->AddGroup(FName(*ParamName), FText::GetEmpty());
667       Вызывает ParentsGroups.Add(ParamName, ParentGroup)
668       Вызывает GenerateWidgetRow(ParentGroup->HeaderRow(), CustomizableObject, ParamName, ParamIndexInObject)
671   Иначе
673     Если (Children.Num() == 0 && !IsMultidimensionalProjector(ParamIndexInObject))
675       Вызывает GenerateWidgetRow(DetailsCategory.AddCustomRow(FText::FromString(ParamName)), CustomizableObject, ParamName, ParamIndexInObject)
677     Иначе
679       Объявляет — IDetailGroup* ParentGroup = &DetailsCategory.AddGroup(FName(*ParamName), FText::GetEmpty());
682       Вызывает ParentsGroups.Add(ParamName, ParentGroup)
683       Вызывает GenerateWidgetRow(ParentGroup->HeaderRow(), CustomizableObject, ParamName, ParamIndexInObject)
687 Иначе
689   Объявляет — IDetailGroup* ParentGroup = *ParentsGroups.Find(ParentName);
691   Если (Children.Num() == 0 && !IsMultidimensionalProjector(ParamIndexInObject))
693     Вызывает GenerateWidgetRow(ParentGroup->AddWidgetRow(), CustomizableObject, ParamName, ParamIndexInObject)
695   Иначе
697     Объявляет — IDetailGroup* ChildGroup = &ParentGroup->AddGroup(FName(*ParamName), FText::GetEmpty());
700     Вызывает ParentsGroups.Add(ParamName, ChildGroup)
701     Вызывает GenerateWidgetRow(ParentGroup->HeaderRow(), CustomizableObject, ParamName, ParamIndexInObject)
705 Перебор — for (const int32 ChildIndexInObject : Children)
707   Вызывает RecursivelyAddParamAndChildren(CustomizableObject, ChildIndexInObject, ParamName, DetailsCategory)
```

<a id="sym-518978"></a>

## FCustomizableInstanceDetails::FillChildrenMap

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 712 · function

```
void FCustomizableInstanceDetails::FillChildrenMap(int32 ParamIndexInObject)
```

AST · строки 712–726

```
714 Объявляет — const UCustomizableObject* CustomizableObject = CustomInstance->GetCustomizableObject();
715 Объявляет — const FString& ParamName = CustomizableObject->GetParameterName(ParamIndexInObject);
716 Объявляет — FMutableParamUIMetadata UIMetadata = CustomizableObject->GetParameterUIMetadata(ParamName);
718 Если (const FString* ParentName = UIMetadata.ExtraInformation.Find(FString("__ParentParamName")))
720   Если (CustomizableObject->ContainsParameter(*ParentName))
722     Вызывает ParamChildren.Add(*ParentName, ParamIndexInObject)
723     Вызывает ParamHasParent.Add(ParamIndexInObject, true)
```

<a id="sym-518979"></a>

## FCustomizableInstanceDetails::IsVisible

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 729 · function

```
bool FCustomizableInstanceDetails::IsVisible(int32 ParamIndexInObject)
```

AST · строки 729–771

```
731 Объявляет — const UCustomizableObject* CustomizableObject = CustomInstance->GetCustomizableObject();
732 Объявляет — const FString& ParamName = CustomizableObject->GetParameterName(ParamIndexInObject);
733 Объявляет — FMutableParamUIMetadata UIMetadata = CustomizableObject->GetParameterUIMetadata(ParamName);
734 Объявляет — const FString* ParentName = UIMetadata.ExtraInformation.Find(FString("__ParentParamName"));
736 Объявляет — const bool bIsAProjectorParam = ParamName.EndsWith(NUM_LAYERS_PARAMETER_POSTFIX) || (ParamName.EndsWith(IMAGE_PARAMETER_POSTFIX) && CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParamIndexInObject)) || (ParamName.EndsWith(OPACITY_PARAMETER_POSTFIX) && CustomizableObject->GetPrivate()->IsParameterMultidimensional(ParamIndexInObject)) || (ParamName.EndsWith(POSE_PARAMETER_POSTFIX));
741 Если (bIsAProjectorParam)
743   Возвращает false
746 Если (ParentName)
748   Если (!CustomizableObject->ContainsParameter(*ParentName))
750     Возвращает true
753   Если (CustomInstance->GetPrivate()->bShowOnlyRelevantParameters)
755     Объявляет — const FString* Value = UIMetadata.ExtraInformation.Find(FString("__DisplayWhenParentValueEquals"));
757     Объявляет — bool bParentIsBoolParam = CustomizableObject->GetParameterTypeByName(*ParentName) == EMutableParameterType::Bool;
759     Объявляет — FString SelectedOption = bParentIsBoolParam ? (CustomInstance->GetBoolParameterSelectedOption(*ParentName) ? FString("1") : FString("0")) : CustomInstance->GetIntParameterSelectedOption(*ParentName);
763     Если (Value && CustomizableObject->GetPrivate()->FindParameter(*ParentName) != INDEX_NONE && SelectedOption != *Value)
765       Возвращает false
770 Возвращает true
```

<a id="sym-518980"></a>

## FCustomizableInstanceDetails::IsIntParameterFilteredOut

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 774 · function

```
bool FCustomizableInstanceDetails::IsIntParameterFilteredOut(const UCustomizableObject & CustomizableObject,const FString & ParamName,const FString & ParamOption) const
```

AST · строки 774–797

```
776 Если (Filter.IsEmpty())
778   Возвращает false
781 Объявляет — FMutableParamUIMetadata Metadata = CustomizableObject.GetEnumParameterValueUIMetadata(ParamName, ParamOption);
783 Выбор ветви — switch (FilterType)
785   Ветка EGameplayContainerMatchType::Any
787     Возвращает !Metadata.GameplayTags.HasAny(Filter)
789   Ветка EGameplayContainerMatchType::All
791     Возвращает !Metadata.GameplayTags.HasAll(Filter)
793   Ветка default
794     Вызывает unimplemented()
795     Возвращает false
```

<a id="sym-518981"></a>

## FCustomizableInstanceDetails::IsMultidimensionalProjector

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 801 · function

```
bool FCustomizableInstanceDetails::IsMultidimensionalProjector(int32 ParamIndexInObject)
```

AST · строки 801–806

```
803 Объявляет — const UCustomizableObject* CustomizableObject = CustomInstance->GetCustomizableObject();
805 Возвращает CustomizableObject->GetPrivate()->GetParameterType(ParamIndexInObject) == EMutableParameterType::Projector && CustomInstance->GetCustomizableObject()->GetPrivate()->IsParameterMultidimensional(ParamIndexInObject)
```

<a id="sym-518982"></a>

## FCustomizableInstanceDetails::GenerateParameterSection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 809 · function

```
IDetailGroup * FCustomizableInstanceDetails::GenerateParameterSection(IDetailCategoryBuilder & DetailsCategory,const UCustomizableObject & CustomizableObject,const FString & ParamName)
```

AST · строки 809–828

```
811 Объявляет — const FMutableParamUIMetadata UIMetadata = CustomizableObject.GetParameterUIMetadata(ParamName);
812 Объявляет — const FString SectionName = UIMetadata.UISectionName.IsEmpty() ? DefaultSectionName : UIMetadata.UISectionName;
813 Объявляет — IDetailGroup* CurrentSection = nullptr;
815 Если (GeneratedSections.Contains(SectionName))
817   Записывает в CurrentSection значение *GeneratedSections.Find(SectionName)
820 Если (!CurrentSection)
822   Записывает в CurrentSection значение &DetailsCategory.AddGroup(FName(SectionName), FText::FromString(SectionName))
824   Вызывает GeneratedSections.Add(SectionName, CurrentSection)
827 Возвращает CurrentSection
```

<a id="sym-518983"></a>

## FCustomizableInstanceDetails::GenerateWidgetRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 831 · function

```
void FCustomizableInstanceDetails::GenerateWidgetRow(FDetailWidgetRow & WidgetRow,const UCustomizableObject & CustomizableObject,const FString & ParamName,const int32 ParamIndexInObject)
```

AST · строки 831–852

```
833 Вызывает WidgetRow.NameContent() [ SNew(STextBlock) .Text(FText::FromString(ParamName)) ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(0.0f, 5.0f, 0.0f, 5.0f) [ GenerateParameterWidget(CustomizableObject, ParamName, ParamIndexInObject) ] ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableInstanceDetails::OnResetParameterButtonClicked, ParamIndexInObject))) .FilterString(FText::FromString(ParamName))
```

<a id="sym-518984"></a>

## FCustomizableInstanceDetails::GenerateParameterWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 855 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateParameterWidget(const UCustomizableObject & CustomizableObject,const FString & ParamName,const int32 ParamIndexInObject)
```

AST · строки 855–954

```
857 Выбор ветви — switch (CustomizableObject.GetPrivate()->GetParameterType(ParamIndexInObject))
859   Ветка EMutableParameterType::Bool
861     Возвращает GenerateBoolWidget(ParamName)
863   Ветка EMutableParameterType::Float
865     Возвращает GenerateFloatWidget(CustomizableObject, ParamName)
867   Ветка EMutableParameterType::Color
869     Возвращает GenerateColorWidget(ParamName)
871   Ветка EMutableParameterType::Texture
873     Объявляет — UTexture* Texture = CustomInstance->GetTextureParameterSelectedOption(ParamName);
874     Объявляет — const FString ObjectPath = Texture ? Texture->GetPathName() : TEXT("");
876     Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(UTexture2D::StaticClass()) .OnObjectChanged(this, &FCustomizableInstanceDetails::OnTextureParameterSelected, ParamName) .ObjectPath(ObjectPath)
881   Ветка EMutableParameterType::SkeletalMesh
883     Объявляет — USkeletalMesh* SkeletalMesh = CustomInstance->GetSkeletalMeshParameterSelectedOption(ParamName);
884     Объявляет — const FString ObjectPath = SkeletalMesh ? SkeletalMesh->GetPathName() : TEXT("");
886     Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(USkeletalMesh::StaticClass()) .OnObjectChanged(this, &FCustomizableInstanceDetails::OnSkeletalMeshParameterSelected, ParamName) .ObjectPath(ObjectPath)
891   Ветка EMutableParameterType::Material
893     Объявляет — UMaterialInterface* Material = CustomInstance->GetMaterialParameterSelectedOption(ParamName);
894     Объявляет — const FString ObjectPath = Material ? Material->GetPathName() : TEXT("");
896     Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(UMaterialInterface::StaticClass()) .OnObjectChanged(this, &FCustomizableInstanceDetails::OnMaterialParameterSelected, ParamName) .ObjectPath(ObjectPath)
901   Ветка EMutableParameterType::InstancedStruct
903     Объявляет — FInstancedStruct InstancedStruct = CustomInstance->GetExternalTypeParameterSelectedOption(ParamName);
905     Объявляет — const UScriptStruct* ScriptStruct = InstancedStruct.GetScriptStruct();
907     Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(ScriptStruct);
909     Вызывает ScriptStruct->CopyScriptStruct(StructOnScope->GetStructMemory(), InstancedStruct.GetMemory())
911     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
913     Объявляет — FDetailsViewArgs DetailViewArgs;
914     Записывает в DetailViewArgs.bAllowSearch значение false
915     Записывает в DetailViewArgs.bShowScrollBar значение true
916     Записывает в DetailViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
918     Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
919     Записывает в StructureDetailsViewArgs.bShowObjects значение false
921     Объявляет — TSharedRef<IStructureDetailsView> Detailsview = PropertyEditorModule.CreateStructureDetailView(DetailViewArgs, StructureDetailsViewArgs, StructOnScope);
922     Вызывает Detailsview->GetOnFinishedChangingPropertiesDelegate().AddSP(this, &FCustomizableInstanceDetails::OnExternalTypeParameterChanged, StructOnScope, ParamName, -1)
924     Возвращает Detailsview->GetWidget().ToSharedRef()
926   Ветка EMutableParameterType::Transform
928     Возвращает GenerateTransformWidget(ParamName)
930   Ветка EMutableParameterType::Projector
932     Объявляет — bool bIsParamMultidimensional = CustomInstance->GetCustomizableObject()->GetPrivate()->IsParameterMultidimensional(ParamIndexInObject);
934     Если (!bIsParamMultidimensional)
936       Возвращает GenerateSimpleProjector(ParamName)
938     Иначе
940       Возвращает GenerateMultidimensionalProjector(CustomizableObject, ParamName, ParamIndexInObject)
943   Ветка EMutableParameterType::Int
945     Возвращает GenerateIntWidget(CustomizableObject, ParamName, ParamIndexInObject)
947   Ветка EMutableParameterType::None
949     Возвращает SNew(STextBlock).Text(LOCTEXT("ParameterTypeNotSupported_Text", "Parameter Type not supported"))
953 Возвращает SNew(STextBlock)
```

<a id="sym-518985"></a>

## FCustomizableInstanceDetails::GenerateIntWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 959 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateIntWidget(const UCustomizableObject & CustomizableObject,const FString & ParamName,const int32 ParamIndexInObject)
```

AST · строки 959–1024

```
961 Объявляет — const bool bMultidimensional = CustomInstance->GetCustomizableObject()->GetPrivate()->IsParameterMultidimensional(ParamIndexInObject);
962 Если (bMultidimensional)
964   Возвращает SNew(STextBlock).Text(LOCTEXT("MultidimensionalINTParameter_Text", "Multidimensional INT Parameter not supported"))
967 Объявляет — const int32 NumValues = CustomizableObject.GetPrivate()->GetEnumParameterNumValues(ParamIndexInObject);
968 Если (!NumValues)
970   Возвращает SNew(STextBlock).Text(LOCTEXT("NoAvailableOptions", "No Available Options"))
973 Объявляет — TSharedPtr<TArray<TSharedPtr<FString>>>* FoundOptions = IntParameterOptions.Find(ParamIndexInObject);
974 Объявляет — TArray<TSharedPtr<FString>>& OptionNamesAttribute = FoundOptions && FoundOptions->IsValid() ? *FoundOptions->Get() : *(IntParameterOptions.Add(ParamIndexInObject, MakeShared<TArray<TSharedPtr<FString>>>()).Get());
978 Вызывает OptionNamesAttribute.Empty()
980 Объявляет — const FString SelectedOption = CustomInstance->GetIntParameterSelectedOption(ParamName, INDEX_NONE);
983 Объявляет — FString ToolTipText = FString("None");
984 Если (const UModelResources* ModelResources = CustomizableObject.GetPrivate()->GetModelResources())
986   Если (const FString* Identifier = ModelResources->GroupNodeMap.FindKey(FCustomizableObjectIdPair(ParamName, SelectedOption)))
988     Если (const FString* CustomizableObjectPath = ModelResources->CustomizableObjectPathMap.Find(*Identifier))
990       Записывает в ToolTipText значение *CustomizableObjectPath
995 Объявляет — TSharedPtr<FString> SelectedOptionString;
996 Цикл — for (int32 i = 0; i < NumValues; ++i)
998   Объявляет — const FString PossibleValue = CustomizableObject.GetPrivate()->GetIntParameterAvailableOption(ParamIndexInObject, i);
1000   Если (PossibleValue == SelectedOption)
1002     Записывает в SelectedOptionString значение TSharedPtr<FString>(new FString(PossibleValue))
1003     Вызывает OptionNamesAttribute.Add(SelectedOptionString)
1006   Иначе
1006     Если (!IsIntParameterFilteredOut(CustomizableObject, ParamName, PossibleValue))
1008       Вызывает OptionNamesAttribute.Add(TSharedPtr<FString>(new FString(PossibleValue)))
1012 Возвращает SNew(SSearchableComboBox) .ToolTipText(FText::FromString(ToolTipText)) .OptionsSource(&OptionNamesAttribute) .InitiallySelectedItem(SelectedOptionString) .Method(EPopupMethod::UseCurrentWindow) .OnSelectionChanged(this, &FCustomizableInstanceDetails::OnIntParameterComboBoxChanged, ParamName) .OnGenerateWidget(this, &FCustomizableInstanceDetails::OnGenerateWidgetIntParameter, ParamName) .Content() [ SNew(STextBlock) .Text(FText::FromString(*SelectedOption)) ]
```

<a id="sym-518986"></a>

## FCustomizableInstanceDetails::OnGenerateWidgetIntParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1027 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::OnGenerateWidgetIntParameter(TSharedPtr<FString> OptionName,const FString ParameterName)
```

AST · строки 1027–1099

```
1030 Объявляет — TSharedPtr<SHorizontalBox> IntWidgetBox = SNew(SHorizontalBox);
1032 Если (CustomInstance->GetPrivate()->bShowUIThumbnails)
1034   Объявляет — bool bUsesCustomThumbnail = false;
1037   Объявляет — FAssetData AssetData;
1038   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1041   Объявляет — const FMutableParamUIMetadata ParameterMetadata = CustomInstance->GetCustomizableObject()->GetEnumParameterValueUIMetadata(ParameterName, *OptionName);
1044   Если (!ParameterMetadata.UIThumbnail.IsNull())
1047     Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(ParameterMetadata.UIThumbnail.ToSoftObjectPath())
1049     Если (AssetData.IsValid())
1051       Если (UTexture2D* UIThumbnail = Cast<UTexture2D>(UE::Mutable::Private::LoadObject(AssetData)))
1054         Объявляет — TSharedRef<FDeferredCleanupSlateBrush> Brush = FDeferredCleanupSlateBrush::CreateBrush(UIThumbnail, FVector2D(68.f, 68.0f), /* Texture size (64) + padding (4) */ FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), ESlateBrushTileType::NoTile, ESlateBrushImageType::Linear);
1056         Вызывает DynamicBrushes.Add(Brush)
1058         Операция — IntWidgetBox->AddSlot().AutoWidth() [ SNew(SImage).Image(Brush->GetSlateBrush()) ]
1063         Записывает в bUsesCustomThumbnail значение true
1068   Если (!bUsesCustomThumbnail)
1071     Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(ParameterMetadata.EditorUIThumbnailObject.ToSoftObjectPath())
1074     Объявляет — TSharedPtr<FAssetThumbnail> Thumbnail = MakeShareable(new FAssetThumbnail(AssetData, 64, 64, UThumbnailManager::Get().GetSharedThumbnailPool()));
1075     Объявляет — FAssetThumbnailConfig ThumbnailConfig;
1077     Записывает в ThumbnailConfig.ColorStripOrientation значение EThumbnailColorStripOrientation::VerticalRightEdge
1078     Записывает в ThumbnailConfig.BorderPadding значение FMargin(2.0f)
1080     Операция — IntWidgetBox->AddSlot().AutoWidth() [ Thumbnail->MakeThumbnailWidget(ThumbnailConfig) ]
1085     Если (!AssetData.IsValid())
1087       Вызывает IntWidgetBox->GetSlot(0).SetFillWidth(2.0f)
1088       Вызывает IntWidgetBox->GetSlot(0).SetMaxSize(68.0f)
1093 Операция — IntWidgetBox->AddSlot().VAlign(EVerticalAlignment::VAlign_Center).Padding(10.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock).Text(FText::FromString(*OptionName.Get())) ]
1098 Возвращает IntWidgetBox.ToSharedRef()
```

<a id="sym-518987"></a>

## FCustomizableInstanceDetails::OnIntParameterComboBoxChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1102 · function

```
void FCustomizableInstanceDetails::OnIntParameterComboBoxChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,FString ParamName)
```

AST · строки 1102–1114

```
1104 Если (Selection.IsValid())
1107   Объявляет — FScopedTransaction LocalTransaction(FText::Format(LOCTEXT("OnIntParameterSet", "Set Int Parameter: {0}"), FText::FromString(ParamName)));
1108   Вызывает CustomInstance->Modify()
1109   Вызывает CustomInstance->SetIntParameterSelectedOption(ParamName, *Selection)
1112   Вызывает UpdateInstance()
```

<a id="sym-518988"></a>

## FCustomizableInstanceDetails::GenerateFloatWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1119 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateFloatWidget(const UCustomizableObject & CustomizableObject,const FString & ParamName)
```

AST · строки 1119–1166

```
1121 Объявляет — const FMutableParamUIMetadata& UIMetadata = CustomizableObject.GetParameterUIMetadata(ParamName);
1123 Если (const TSoftObjectPtr<UObject>* FloatDecoratorAsset = UIMetadata.ExtraAssets.Find(UIMetadataKeyWords::FloatDecoratorName))
1126   Если (UTexture2D* DecoratorTexture = Cast<UTexture2D>(UE::Mutable::Private::LoadObject(*FloatDecoratorAsset)))
1128     Объявляет — TSharedRef<FDeferredCleanupSlateBrush> Brush = FDeferredCleanupSlateBrush::CreateBrush(DecoratorTexture, FVector2D(DecoratorTexture->GetSizeX(), 1.0f), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), ESlateBrushTileType::NoTile, ESlateBrushImageType::Linear);
1129     Вызывает DynamicBrushes.Add(Brush)
1132     Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SBox) .Padding(0.0f, 8.0f) //Helps to shrinks the image from the borders [ SNew(SImage) .Image(Brush->GetSlateBrush()) ] ] + SOverlay::Slot() [ SNew(SSlider) .Value(this, &FCustomizableInstanceDetails::GetFloatParameterValue, ParamName, -1) .MinValue(UIMetadata.MinimumValue) .MaxValue(UIMetadata.MaximumValue) .OnValueChanged(this, &FCustomizableInstanceDetails::OnFloatParameterChanged, ParamName, -1) .OnMouseCaptureBegin(this, &FCustomizableInstanceDetails::OnFloatParameterSliderBegin, ParamName, -1) .OnMouseCaptureEnd(this, &FCustomizableInstanceDetails::OnFloatParameterSliderEnd, ParamName, -1) .Style(&FAppStyle::Get().GetWidgetStyle<FSliderStyle>("ColorPicker.Slider")) .IndentHandle(false) .SliderBarColor(FLinearColor::Transparent) ]
1159 Возвращает SNew(SSpinBox<float>) .Value(this, &FCustomizableInstanceDetails::GetFloatParameterValue, ParamName, -1) .MinValue(UIMetadata.MinimumValue) .MaxValue(UIMetadata.MaximumValue) .OnValueChanged(this, &FCustomizableInstanceDetails::OnFloatParameterChanged, ParamName, -1) .OnValueCommitted(this, &FCustomizableInstanceDetails::OnFloatParameterCommited, ParamName, -1) .OnBeginSliderMovement(this, &FCustomizableInstanceDetails::OnFloatParameterSliderBegin, ParamName, -1)
```

<a id="sym-518989"></a>

## FCustomizableInstanceDetails::GetFloatParameterValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1169 · function

```
float FCustomizableInstanceDetails::GetFloatParameterValue(FString ParamName,int32 RangeIndex) const
```

AST · строки 1169–1191

```
1171 Если (CustomInstance->GetCustomizableObject()->GetPrivate()->IsLocked())
1174   Возвращает -1.f
1177 Если (RangeIndex == INDEX_NONE)
1179   Возвращает CustomInstance->GetFloatParameterSelectedOption(ParamName, RangeIndex)
1181 Иначе
1184   Если (CustomInstance->GetFloatValueRange(ParamName) > RangeIndex)
1186     Возвращает CustomInstance->GetFloatParameterSelectedOption(ParamName, RangeIndex)
1190 Возвращает 0
```

<a id="sym-518990"></a>

## FCustomizableInstanceDetails::OnFloatParameterChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1194 · function

```
void FCustomizableInstanceDetails::OnFloatParameterChanged(float Value,FString ParamName,int32 RangeIndex)
```

AST · строки 1194–1203

```
1196 Объявляет — float OldValue = CustomInstance->GetFloatParameterSelectedOption(ParamName, RangeIndex);
1198 Если (OldValue != Value)
1200   Вызывает CustomInstance->SetFloatParameterSelectedOption(ParamName, Value, RangeIndex)
1201   Вызывает UpdateInstance()
```

<a id="sym-518991"></a>

## FCustomizableInstanceDetails::OnFloatParameterSliderBegin

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1206 · function

```
void FCustomizableInstanceDetails::OnFloatParameterSliderBegin(const FString ParamName,int32 RangeIndex)
```

AST · строки 1206–1210

```
1208 Записывает в bUpdatingSlider значение true
1209 Записывает в SliderStartValue значение CustomInstance->GetFloatParameterSelectedOption(ParamName, RangeIndex)
```

<a id="sym-518992"></a>

## FCustomizableInstanceDetails::OnFloatParameterSliderEnd

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1213 · function

```
void FCustomizableInstanceDetails::OnFloatParameterSliderEnd(const FString ParamName,int32 RangeIndex)
```

AST · строки 1213–1231

```
1215 Объявляет — float Value = CustomInstance->GetFloatParameterSelectedOption(ParamName, RangeIndex);
1217 Если (bUpdatingSlider)
1219   Вызывает CustomInstance->SetFloatParameterSelectedOption(ParamName, SliderStartValue, RangeIndex)
1223 Объявляет — FScopedTransaction LocalTransaction(FText::Format(LOCTEXT("OnFloatParameterCommited", "Set Float Parameter: {0}"), FText::FromString(ParamName)));
1224 Вызывает CustomInstance->Modify()
1225 Вызывает CustomInstance->SetFloatParameterSelectedOption(ParamName, Value, RangeIndex)
1228 Вызывает UpdateInstance()
1230 Записывает в bUpdatingSlider значение false
```

<a id="sym-518993"></a>

## FCustomizableInstanceDetails::OnFloatParameterCommited

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1234 · function

```
void FCustomizableInstanceDetails::OnFloatParameterCommited(float Value,ETextCommit::Type Type,const FString ParamName,int32 RangeIndex)
```

AST · строки 1234–1255

```
1236 Объявляет — float OldValue = CustomInstance->GetFloatParameterSelectedOption(ParamName, RangeIndex);
1238 Если (OldValue != Value)
1240   Если (bUpdatingSlider)
1242     Вызывает CustomInstance->SetFloatParameterSelectedOption(ParamName, SliderStartValue, RangeIndex)
1246   Объявляет — FScopedTransaction LocalTransaction(FText::Format(LOCTEXT("OnFloatParameterCommited", "Set Float Parameter: {0}"), FText::FromString(ParamName)));
1247   Вызывает CustomInstance->Modify()
1248   Вызывает CustomInstance->SetFloatParameterSelectedOption(ParamName, Value, RangeIndex)
1251   Вызывает UpdateInstance()
1254 Записывает в bUpdatingSlider значение false
```

<a id="sym-518994"></a>

## FCustomizableInstanceDetails::OnTextureParameterSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1259 · function

```
void FCustomizableInstanceDetails::OnTextureParameterSelected(const FAssetData & AssetData,const FString ParamName)
```

AST · строки 1259–1263

```
1261 Вызывает CustomInstance->SetTextureParameterSelectedOption(ParamName, Cast<UTexture2D>(AssetData.GetAsset()))
1262 Вызывает UpdateInstance()
```

<a id="sym-518995"></a>

## FCustomizableInstanceDetails::OnSkeletalMeshParameterSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1268 · function

```
void FCustomizableInstanceDetails::OnSkeletalMeshParameterSelected(const FAssetData & AssetData,const FString ParamName)
```

AST · строки 1268–1272

```
1270 Вызывает CustomInstance->SetSkeletalMeshParameterSelectedOption(ParamName, Cast<USkeletalMesh>(AssetData.GetAsset()))
1271 Вызывает UpdateInstance()
```

<a id="sym-518996"></a>

## FCustomizableInstanceDetails::OnMaterialParameterSelected

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1277 · function

```
void FCustomizableInstanceDetails::OnMaterialParameterSelected(const FAssetData & AssetData,const FString ParamName)
```

AST · строки 1277–1281

```
1279 Вызывает CustomInstance->SetMaterialParameterSelectedOption(ParamName, Cast<UMaterialInterface>(AssetData.GetAsset()))
1280 Вызывает UpdateInstance()
```

<a id="sym-518997"></a>

## FCustomizableInstanceDetails::GenerateColorWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1286 · function

```
TSharedRef<SWidget> FCustomizableInstanceDetails::GenerateColorWidget(const FString & ParamName)
```

AST · строки 1286–1295

```
1288 Возвращает SNew(SColorBlock) .Color(this, &FCustomizableInstanceDetails::GetColorParameterValue, ParamName) .ShowBackgroundForAlpha(false) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .UseSRGB(true) .OnMouseButtonDown(this, &FCustomizableInstanceDetails::OnColorBlockMouseButtonDown, ParamName) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f))
```

<a id="sym-518998"></a>

## FCustomizableInstanceDetails::GetColorParameterValue

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1298 · function

```
FLinearColor FCustomizableInstanceDetails::GetColorParameterValue(FString ParamName) const
```

Возвращает результат CustomInstance->GetVectorParameterSelectedOption с аргументами ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1298–1301

```
1300 Возвращает CustomInstance->GetVectorParameterSelectedOption(ParamName)
```

<a id="sym-518999"></a>

## FCustomizableInstanceDetails::OnColorBlockMouseButtonDown

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1304 · function

```
FReply FCustomizableInstanceDetails::OnColorBlockMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,FString ParamName)
```

AST · строки 1304–1322

```
1306 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
1308   Возвращает FReply::Unhandled()
1311 Объявляет — FLinearColor Col = GetColorParameterValue(ParamName);
1313 Объявляет — FColorPickerArgs args;
1314 Записывает в args.bIsModal значение true
1315 Записывает в args.bUseAlpha значение true
1316 Записывает в args.bOnlyRefreshOnMouseUp значение false
1317 Записывает в args.InitialColor значение Col
1318 Записывает в args.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FCustomizableInstanceDetails::OnSetColorFromColorPicker, ParamName)
1319 Вызывает OpenColorPicker(args)
1321 Возвращает FReply::Handled()
```

<a id="sym-519000"></a>

## FCustomizableInstanceDetails::OnSetColorFromColorPicker

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/CustomizableInstanceDetails.cpp, строка 1325 · function

```
void FCustomizableInstanceDetails::OnSetColorFromColorPicker(FLinearColor NewColor,FString PickerParamName)
```

AST · строки 1325–1334

```
1328 Объявляет — FScopedTransaction LocalTransaction(FText::Format(LOCTEXT("SetColorParameter", "Set Color Parameter: {0}"), FText::FromString(PickerParamName)));
1329 Вызывает CustomInstance->Modify()
1330 Вызывает CustomInstance->SetVectorParameterSelectedOption(PickerParamName, NewColor)
1333 Вызывает UpdateInstance()
```

