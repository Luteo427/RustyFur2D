# Записи 344001–345000

[По модулям](README.md) · [Предыдущий том](symbols-0344.md) · [Следующий том](symbols-0346.md)

<a id="sym-344001"></a>

## UE::UAF::UpdateGraph::__anon2ca5d7000202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 550 · function

```
UE::UAF::UpdateGraph::__anon2ca5d7000202(FUAFGraphInstanceComponent& InComponent)
```

Лямбда AST · строки 550–555

```
549 Захват лямбды — [&TraversalContext]
551 Вызывает RaiseTraitEvents(TraversalContext, InComponent, *TraversalContext.InputEventList)
553 Вызывает InComponent.PreUpdate(TraversalContext)
554 Возвращает true
```

<a id="sym-344002"></a>

## UE::UAF::UpdateGraph::__anon2ca5d7000302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 695 · function

```
UE::UAF::UpdateGraph::__anon2ca5d7000302(FUAFGraphInstanceComponent& InComponent)
```

Лямбда AST · строки 695–700

```
694 Захват лямбды — [&TraversalContext]
696 Вызывает RaiseTraitEvents(TraversalContext, InComponent, *TraversalContext.OutputEventList)
698 Вызывает InComponent.PostUpdate(TraversalContext)
699 Возвращает true
```

<a id="sym-344003"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.cpp, строка 25 · function

```
FApplyAdditivePerBoneTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FApplyAdditivePerBoneTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 25–64

```
30 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
31 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
33 Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
34 Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
36 Объявляет — const TObjectPtr<UUAFBlendMask> BlendMask = SharedData->GetBlendMask(Binding);
37 Если (!InstanceData->Base.IsValid())
39   Записывает в InstanceData->Base значение Context.AllocateNodeInstance(Binding, SharedData->Base)
41 Иначе
43   Записывает в InstanceData->bWasBaseRelevant значение true
46 Объявляет — const float AdditiveWeight = ContinuousBlendTrait.GetBlendWeight(Context, 1);
47 Если (FAnimWeight::IsRelevant(AdditiveWeight) && BlendMask)
49   Если (!InstanceData->Additive.IsValid())
52     Записывает в InstanceData->Additive значение Context.AllocateNodeInstance(Binding, SharedData->Additive)
54   Иначе
56     Записывает в InstanceData->bWasAdditiveRelevant значение true
59 Иначе
61   Записывает в InstanceData->bWasAdditiveRelevant значение false
62   Вызывает InstanceData->Additive.Reset()
```

<a id="sym-344004"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.cpp, строка 67 · function

```
void UE::UAF::FApplyAdditivePerBoneTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 67–99

```
69 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
70 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
72 Объявляет — const UUAFBlendMask* BlendMask = SharedData->GetBlendMask(Binding);
74 Если (InstanceData->Base.IsValid() && InstanceData->Additive.IsValid() && BlendMask)
76   Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
77   Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
79   Объявляет — const float AdditiveWeight = ContinuousBlendTrait.GetBlendWeight(Context, 1);
80   Объявляет — const bool bBlendInMeshSpace = SharedData->GetbMeshSpaceBlend(Binding);
82   Если (bBlendInMeshSpace)
84     Вызывает Context.AppendTask(FAnimNextConvertRotationsToMeshSpaceTask::Make(2))
87   Вызывает Context.AppendTask(FUAFApplyAdditiveKeyframeWithBlendMaskTask::Make(AdditiveWeight, BlendMask))
88   Вызывает Context.AppendTask(FAnimNextNormalizeKeyframeRotationsTask())
90   Если (bBlendInMeshSpace)
92     Вызывает Context.AppendTask(FAnimNextConvertRotationsToLocalSpaceTask::Make(1))
95 Иначе
```

<a id="sym-344005"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.cpp, строка 101 · function

```
void UE::UAF::FApplyAdditivePerBoneTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 101–123

```
104 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
105 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
107 Объявляет — const UUAFBlendMask* BlendMask = SharedData->GetBlendMask(Binding);
109 Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
110 Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
112 Объявляет — const float BaseWeight = ContinuousBlendTrait.GetBlendWeight(Context, 0);
113 Объявляет — const float AdditiveWeight = ContinuousBlendTrait.GetBlendWeight(Context, 1);
114 Если (InstanceData->Base.IsValid())
116   Вызывает TraversalQueue.Push(InstanceData->Base, TraitState.WithWeight(BaseWeight).AsNewlyRelevant(!InstanceData->bWasBaseRelevant))
119 Если (InstanceData->Additive.IsValid() && FAnimWeight::IsRelevant(AdditiveWeight) && BlendMask)
121   Вызывает TraversalQueue.Push(InstanceData->Additive, TraitState.WithWeight(AdditiveWeight).AsNewlyRelevant(!InstanceData->bWasAdditiveRelevant))
```

<a id="sym-344006"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.cpp, строка 126 · function

```
uint32 UE::UAF::FApplyAdditivePerBoneTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 126–129

```
128 Возвращает 2
```

<a id="sym-344007"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.cpp, строка 131 · function

```
void UE::UAF::FApplyAdditivePerBoneTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 131–138

```
133 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
136 Вызывает Children.Add(InstanceData->Base)
137 Вызывает Children.Add(InstanceData->Additive)
```

<a id="sym-344008"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.cpp, строка 140 · function

```
float UE::UAF::FApplyAdditivePerBoneTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

AST · строки 140–161

```
142 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
143 Объявляет — float Alpha = FMath::Clamp(SharedData->GetAlpha(Binding), 0.0f, 1.0f);
144 Если (SharedData->GetBlendMask(Binding) == nullptr)
146   Записывает в Alpha значение 0.0f
149 Если (ChildIndex == 0)
151   Возвращает 1.0f - Alpha
154 Если (ChildIndex == 1)
156   Возвращает Alpha
160 Возвращает -1.0f
```

<a id="sym-344009"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.cpp, строка 163 · function

```
void UE::UAF::FApplyAdditivePerBoneTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 163–174

```
165 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
167 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
168 Объявляет — TObjectPtr<UUAFBlendMask> BlendMask = SharedData->GetBlendMask(Binding);
170 Если (BlendMask)
172   Вызывает Collector.AddReferencedObject(BlendMask)
```

<a id="sym-344010"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.h, строка 38 · prototype

```
void UE::UAF::FApplyAdditivePerBoneTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344004)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344011"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.h, строка 41 · prototype

```
void UE::UAF::FApplyAdditivePerBoneTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344012"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.h, строка 44 · prototype

```
void UE::UAF::FApplyAdditivePerBoneTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344005)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-344013"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.h, строка 47 · prototype

```
uint32 UE::UAF::FApplyAdditivePerBoneTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344006)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344014"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.h, строка 48 · prototype

```
void UE::UAF::FApplyAdditivePerBoneTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344007)

<a id="sym-344015"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.h, строка 51 · prototype

```
float UE::UAF::FApplyAdditivePerBoneTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344008)

Комментарий исходника

```
IContinuousBlend impl
```

<a id="sym-344016"></a>

## UE::UAF::FApplyAdditivePerBoneTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditivePerBoneTrait.h, строка 54 · prototype

```
void UE::UAF::FApplyAdditivePerBoneTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344009)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-344017"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.cpp, строка 23 · function

```
FApplyAdditiveTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FApplyAdditiveTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 23–34

```
28 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
30 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
32 Вызывает check(!Base.IsValid())
33 Записывает в Base значение Context.AllocateNodeInstance(Binding, SharedData->Base)
```

<a id="sym-344018"></a>

## UE::UAF::FApplyAdditiveTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.cpp, строка 36 · function

```
void UE::UAF::FApplyAdditiveTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 36–69

```
38 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
39 Вызывает check(SharedData)
41 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
42 Вызывает check(InstanceData)
44 Если (InstanceData->Additive.IsValid())
46   Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
47   Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
49   Объявляет — const float Alpha = ContinuousBlendTrait.GetBlendWeight(Context, 1);
53   Объявляет — TTraitBinding<IAlphaInputArgs> AlphaInputArgsTrait;
54   Если (Binding.GetStackInterface(AlphaInputArgsTrait) && AlphaInputArgsTrait.GetAlphaInputType(Context) == EAnimAlphaInputType::Curve)
57     Объявляет — static constexpr int32 AlphaSourceInputKeyframeIndex = 0;
58     Вызывает Context.AppendTask(FAnimNextApplyAdditiveKeyframeTask::Make(AlphaInputArgsTrait.GetAlphaCurveName(Context), AlphaSourceInputKeyframeIndex, AlphaInputArgsTrait.GetInputScaleBiasClampCallback(Context)))
60   Иначе
62     Вызывает Context.AppendTask(FAnimNextApplyAdditiveKeyframeTask::Make(Alpha))
65 Иначе
```

<a id="sym-344019"></a>

## UE::UAF::FApplyAdditiveTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.cpp, строка 71 · function

```
void UE::UAF::FApplyAdditiveTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 71–101

```
73 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
74 Вызывает check(SharedData)
76 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
77 Вызывает check(InstanceData)
79 Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
80 Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
82 Объявляет — const float Alpha = ContinuousBlendTrait.GetBlendWeight(Context, 1);
83 Если (FAnimWeight::IsRelevant(Alpha))
85   Если (!InstanceData->Additive.IsValid())
88     Записывает в InstanceData->Additive значение Context.AllocateNodeInstance(Binding, SharedData->Additive)
90   Иначе
92     Записывает в InstanceData->bWasAdditiveRelevant значение true
95 Иначе
98   Вызывает InstanceData->Additive.Reset()
99   Записывает в InstanceData->bWasAdditiveRelevant значение false
```

<a id="sym-344020"></a>

## UE::UAF::FApplyAdditiveTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.cpp, строка 103 · function

```
void UE::UAF::FApplyAdditiveTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 103–119

```
105 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
106 Вызывает check(InstanceData)
109 Вызывает TraversalQueue.Push(InstanceData->Base, TraitState)
111 Если (InstanceData->Additive.IsValid())
113   Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
114   Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
116   Объявляет — const float Alpha = ContinuousBlendTrait.GetBlendWeight(Context, 1);
117   Вызывает TraversalQueue.Push(InstanceData->Additive, TraitState.WithWeight(Alpha).AsNewlyRelevant(!InstanceData->bWasAdditiveRelevant))
```

<a id="sym-344021"></a>

## UE::UAF::FApplyAdditiveTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.cpp, строка 121 · function

```
uint32 UE::UAF::FApplyAdditiveTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 121–124

```
123 Возвращает 2
```

<a id="sym-344022"></a>

## UE::UAF::FApplyAdditiveTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.cpp, строка 126 · function

```
void UE::UAF::FApplyAdditiveTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 126–132

```
128 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
130 Вызывает Children.Add(InstanceData->Base)
131 Вызывает Children.Add(InstanceData->Additive)
```

<a id="sym-344023"></a>

## UE::UAF::FApplyAdditiveTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.cpp, строка 134 · function

```
float UE::UAF::FApplyAdditiveTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

AST · строки 134–168

```
136 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
137 Вызывает check(SharedData)
139 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
140 Вызывает check(InstanceData)
142 Объявляет — float Alpha = 1.0f;
143 Объявляет — TTraitBinding<IAlphaInputArgs> AlphaInputArgsTrait;
144 Если (Binding.GetStackInterface(AlphaInputArgsTrait))
146   Записывает в Alpha значение AlphaInputArgsTrait.GetCurrentAlphaValue(Context)
148 Иначе
151   Записывает в Alpha значение SharedData->GetAlpha(Binding)
154 Если (ChildIndex == 0)
157   Возвращает 1.0f
159 Иначе
159   Если (ChildIndex == 1)
161     Возвращает Alpha
163   Иначе
166     Возвращает -1.0f
```

<a id="sym-344024"></a>

## UE::UAF::FApplyAdditiveTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.h, строка 39 · prototype

```
void UE::UAF::FApplyAdditiveTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344025"></a>

## UE::UAF::FApplyAdditiveTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.h, строка 43 · prototype

```
void UE::UAF::FApplyAdditiveTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344018)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344026"></a>

## UE::UAF::FApplyAdditiveTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.h, строка 46 · prototype

```
void UE::UAF::FApplyAdditiveTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344019)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344027"></a>

## UE::UAF::FApplyAdditiveTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.h, строка 49 · prototype

```
void UE::UAF::FApplyAdditiveTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344020)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-344028"></a>

## UE::UAF::FApplyAdditiveTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.h, строка 52 · prototype

```
uint32 UE::UAF::FApplyAdditiveTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344021)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344029"></a>

## UE::UAF::FApplyAdditiveTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.h, строка 53 · prototype

```
void UE::UAF::FApplyAdditiveTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344022)

<a id="sym-344030"></a>

## UE::UAF::FApplyAdditiveTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyAdditiveTrait.h, строка 56 · prototype

```
float UE::UAF::FApplyAdditiveTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344023)

Комментарий исходника

```
IContinuousBlend impl
```

<a id="sym-344031"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.cpp, строка 16 · function

```
FApplyNamedSetTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FApplyNamedSetTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 16–30

```
21 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
23 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
24 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
26 Если (!InstanceData->Input.IsValid())
28   Записывает в InstanceData->Input значение Context.AllocateNodeInstance(Binding, SharedData->Input)
```

<a id="sym-344032"></a>

## UE::UAF::FApplyNamedSetTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.cpp, строка 32 · function

```
void UE::UAF::FApplyNamedSetTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 32–40

```
34 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
35 Объявляет — const FName SetName = SharedData->GetSetName(Binding);
37 Вызывает Context.AppendTask(FPushNamedSetTask::Make(SetName))
39 Вызывает IEvaluate::PreEvaluate(Context, Binding)
```

<a id="sym-344033"></a>

## UE::UAF::FApplyNamedSetTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.cpp, строка 42 · function

```
void UE::UAF::FApplyNamedSetTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 42–50

```
44 Вызывает IEvaluate::PostEvaluate(Context, Binding)
46 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
47 Объявляет — const FName SetName = SharedData->GetSetName(Binding);
49 Вызывает Context.AppendTask(FPopNamedSetTask::Make(SetName))
```

<a id="sym-344034"></a>

## UE::UAF::FApplyNamedSetTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.cpp, строка 52 · function

```
uint32 UE::UAF::FApplyNamedSetTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 52–55

```
54 Возвращает 1
```

<a id="sym-344035"></a>

## UE::UAF::FApplyNamedSetTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.cpp, строка 57 · function

```
void UE::UAF::FApplyNamedSetTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 57–63

```
59 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
62 Вызывает Children.Add(InstanceData->Input)
```

<a id="sym-344036"></a>

## UE::UAF::FApplyNamedSetTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.h, строка 31 · prototype

```
void UE::UAF::FApplyNamedSetTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344037"></a>

## UE::UAF::FApplyNamedSetTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.h, строка 35 · prototype

```
void UE::UAF::FApplyNamedSetTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344032)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344038"></a>

## UE::UAF::FApplyNamedSetTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.h, строка 36 · prototype

```
void UE::UAF::FApplyNamedSetTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344033)

<a id="sym-344039"></a>

## UE::UAF::FApplyNamedSetTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.h, строка 39 · prototype

```
uint32 UE::UAF::FApplyNamedSetTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344034)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344040"></a>

## UE::UAF::FApplyNamedSetTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ApplyNamedSetTrait.h, строка 40 · prototype

```
void UE::UAF::FApplyNamedSetTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344035)

<a id="sym-344041"></a>

## UE::UAF::AlphaInput::ComputeAlphaValueForFloat

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 16 · function

```
float UE::UAF::AlphaInput::ComputeAlphaValueForFloat(FInputScaleBiasClamp & InAlphaScaleBiasClamp,const FInputScaleBias & InAlphaScaleBias,const float InBaseAlpha,const float InDeltaTime)
```

AST · строки 16–23

```
21 Объявляет — float Result = InAlphaScaleBias.ApplyTo(InAlphaScaleBiasClamp.ApplyTo(InBaseAlpha, InDeltaTime));
22 Возвращает FMath::Clamp(Result, 0.0f, 1.0f)
```

<a id="sym-344042"></a>

## UE::UAF::AlphaInput::ComputeAlphaValueForBool

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 25 · function

```
float UE::UAF::AlphaInput::ComputeAlphaValueForBool(FInputAlphaBoolBlend & InAlphaBoolBlend,const bool bInAlphaBoolEnabled,const float InDeltaTime)
```

AST · строки 25–31

```
29 Объявляет — float Result = InAlphaBoolBlend.ApplyTo(bInAlphaBoolEnabled, InDeltaTime);
30 Возвращает FMath::Clamp(Result, 0.0f, 1.0f)
```

<a id="sym-344043"></a>

## UE::UAF::AlphaInput::ComputeAlphaValueForType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 33 · function

```
float UE::UAF::AlphaInput::ComputeAlphaValueForType(const EAnimAlphaInputType InAlphaInputType,FInputScaleBiasClamp & InAlphaScaleBiasClamp,const FInputScaleBias & InAlphaScaleBias,const float InBaseAlpha,FInputAlphaBoolBlend & InAlphaBoolBlend,const bool bInAlphaBoolEnabled,const float InDeltaTime)
```

AST с фрагментами · строки 33–63

```
41 Объявляет — float Result = 0.f;
43 Выбор ветви — switch (InAlphaInputType)
45   Ветка EAnimAlphaInputType::Float
47     Записывает в Result значение AlphaInput::ComputeAlphaValueForFloat(IN OUT InAlphaScaleBiasClamp, InAlphaScaleBias, InBaseAlpha, InDeltaTime)
48     Выходит из ближайшего цикла или switch — break;
50   Ветка EAnimAlphaInputType::Bool
52     Записывает в Result значение AlphaInput::ComputeAlphaValueForBool(IN OUT InAlphaBoolBlend, bInAlphaBoolEnabled, InDeltaTime)
53     Выходит из ближайшего цикла или switch — break;
55   Ветка EAnimAlphaInputType::Curve
57     Записывает в Result значение 1.0
58     Выходит из ближайшего цикла или switch — break;
60 Операция — ;
62 Возвращает Result
```

<a id="sym-344044"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 78 · function

```
FAlphaInputArgCoreTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FAlphaInputArgCoreTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 78–88

```
83 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
85 Записывает в ComputedAlphaValue значение SharedData->GetAlpha(Binding)
86 Записывает в AlphaBoolBlend значение SharedData->GetAlphaBoolBlend(Binding)
87 Записывает в AlphaScaleBiasClamp значение SharedData->AlphaScaleBiasClamp
```

<a id="sym-344045"></a>

## UE::UAF::FAlphaInputArgCoreTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 90 · function

```
void UE::UAF::FAlphaInputArgCoreTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST с фрагментами · строки 90–107

```
92 Вызывает IUpdate::OnBecomeRelevant(Context, Binding, TraitState)
94 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
95 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
97 Записывает в InstanceData->ComputedAlphaValue значение AlphaInput::ComputeAlphaValueForType(SharedData->GetAlphaInputType(Binding) , IN OUT InstanceData->AlphaScaleBiasClamp , SharedData->AlphaScaleBias , SharedData->GetAlpha(Binding) , IN OUT InstanceData->AlphaBoolBlend , SharedData->GetbAlphaBoolEnabled(Binding) , TraitState.GetDeltaTime())
105 Вызывает InstanceData->AlphaBoolBlend.Reinitialize()
106 Вызывает InstanceData->AlphaScaleBiasClamp.Reinitialize()
```

<a id="sym-344046"></a>

## UE::UAF::FAlphaInputArgCoreTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 109 · function

```
void UE::UAF::FAlphaInputArgCoreTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST с фрагментами · строки 109–125

```
111 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
112 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
115 Записывает в InstanceData->DeltaTime значение TraitState.GetDeltaTime()
116 Записывает в InstanceData->ComputedAlphaValue значение AlphaInput::ComputeAlphaValueForType(SharedData->GetAlphaInputType(Binding) , IN OUT InstanceData->AlphaScaleBiasClamp , SharedData->AlphaScaleBias , SharedData->GetAlpha(Binding) , IN OUT InstanceData->AlphaBoolBlend , SharedData->GetbAlphaBoolEnabled(Binding) , TraitState.GetDeltaTime())
124 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
```

<a id="sym-344047"></a>

## UE::UAF::FAlphaInputArgCoreTrait::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 127 · function

```
FAlphaInputTraitArgs UE::UAF::FAlphaInputArgCoreTrait::Get(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 127–142

```
129 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
130 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
132 Объявляет — FAlphaInputTraitArgs Result = FAlphaInputTraitArgs();
133 Записывает в Result.Alpha значение SharedData->GetAlpha(Binding)
134 Записывает в Result.AlphaScaleBias значение SharedData->AlphaScaleBias
135 Записывает в Result.AlphaScaleBiasClamp значение InstanceData->AlphaScaleBiasClamp
136 Записывает в Result.bAlphaBoolEnabled значение SharedData->GetbAlphaBoolEnabled(Binding)
137 Записывает в Result.AlphaBoolBlend значение InstanceData->AlphaBoolBlend
138 Записывает в Result.AlphaCurveName значение SharedData->GetAlphaCurveName(Binding)
139 Записывает в Result.AlphaInputType значение SharedData->GetAlphaInputType(Binding)
141 Возвращает Result
```

<a id="sym-344048"></a>

## UE::UAF::FAlphaInputArgCoreTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 144 · function

```
EAnimAlphaInputType UE::UAF::FAlphaInputArgCoreTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 144–149

```
146 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
148 Возвращает SharedData->GetAlphaInputType(Binding)
```

<a id="sym-344049"></a>

## UE::UAF::FAlphaInputArgCoreTrait::GetAlphaCurveName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 151 · function

```
FName UE::UAF::FAlphaInputArgCoreTrait::GetAlphaCurveName(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 151–156

```
153 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
155 Возвращает SharedData->GetAlphaCurveName(Binding)
```

<a id="sym-344050"></a>

## UE::UAF::FAlphaInputArgCoreTrait::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 158 · function

```
float UE::UAF::FAlphaInputArgCoreTrait::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 158–163

```
160 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
162 Возвращает InstanceData->ComputedAlphaValue
```

<a id="sym-344051"></a>

## UE::UAF::FAlphaInputArgCoreTrait::GetInputScaleBiasClampCallback

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 165 · function

```
TFunction<float (float)> UE::UAF::FAlphaInputArgCoreTrait::GetInputScaleBiasClampCallback(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 165–175

```
167 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
169 Объявляет — auto InputBiasClampCallback = [DeltaTime = InstanceData->DeltaTime, InputScaleBiasClamp = &InstanceData->AlphaScaleBiasClamp](float Alpha) -> float { return InputScaleBiasClamp->ApplyTo(Alpha, DeltaTime); };
174 Возвращает InputBiasClampCallback
```

<a id="sym-344052"></a>

## UE::UAF::FAlphaInputArgCoreTrait::GetInputScaleBiasClampCallback::__anon9c610bbc0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.cpp, строка 170 · function

```
float UE::UAF::FAlphaInputArgCoreTrait::GetInputScaleBiasClampCallback::__anon9c610bbc0102(float Alpha)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [DeltaTime = InstanceData->DeltaTime, InputScaleBiasClamp = &InstanceData->AlphaScaleBiasClamp]
171 Возвращает InputScaleBiasClamp->ApplyTo(Alpha, DeltaTime)
```

<a id="sym-344053"></a>

## UE::UAF::AlphaInput::ComputeAlphaValueForFloat

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 15 · prototype

```
float UE::UAF::AlphaInput::ComputeAlphaValueForFloat(FInputScaleBiasClamp & InAlphaScaleBiasClamp,const FInputScaleBias & InAlphaScaleBias,const float InBaseAlpha,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0345.md#sym-344041)

<a id="sym-344054"></a>

## UE::UAF::AlphaInput::ComputeAlphaValueForBool

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 20 · prototype

```
float UE::UAF::AlphaInput::ComputeAlphaValueForBool(FInputAlphaBoolBlend & InAlphaBoolBlend,const bool bInAlphaBoolEnabled,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0345.md#sym-344042)

<a id="sym-344055"></a>

## UE::UAF::AlphaInput::ComputeAlphaValueForType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 24 · prototype

```
float UE::UAF::AlphaInput::ComputeAlphaValueForType(const EAnimAlphaInputType InAlphaInputType,FInputScaleBiasClamp & InAlphaScaleBiasClamp,const FInputScaleBias & InAlphaScaleBias,const float InBaseAlpha,FInputAlphaBoolBlend & InAlphaBoolBlend,const bool bInAlphaBoolEnabled,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0345.md#sym-344043)

<a id="sym-344056"></a>

## UE::UAF::FAlphaInputArgCoreTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 59 · prototype

```
void UE::UAF::FAlphaInputArgCoreTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344057"></a>

## UE::UAF::FAlphaInputArgCoreTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 63 · prototype

```
void UE::UAF::FAlphaInputArgCoreTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344045)

Комментарий исходника

```
IUpdate
```

<a id="sym-344058"></a>

## UE::UAF::FAlphaInputArgCoreTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 64 · prototype

```
void UE::UAF::FAlphaInputArgCoreTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344046)

<a id="sym-344059"></a>

## UE::UAF::FAlphaInputArgCoreTrait::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 67 · prototype

```
FAlphaInputTraitArgs UE::UAF::FAlphaInputArgCoreTrait::Get(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344047)

Комментарий исходника

```
IAlphaInputArgs
```

<a id="sym-344060"></a>

## UE::UAF::FAlphaInputArgCoreTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 68 · prototype

```
EAnimAlphaInputType UE::UAF::FAlphaInputArgCoreTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344048)

<a id="sym-344061"></a>

## UE::UAF::FAlphaInputArgCoreTrait::GetAlphaCurveName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 69 · prototype

```
FName UE::UAF::FAlphaInputArgCoreTrait::GetAlphaCurveName(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344049)

<a id="sym-344062"></a>

## UE::UAF::FAlphaInputArgCoreTrait::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 70 · prototype

```
float UE::UAF::FAlphaInputArgCoreTrait::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344050)

<a id="sym-344063"></a>

## UE::UAF::FAlphaInputArgCoreTrait::GetInputScaleBiasClampCallback

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/AlphaInputArgCoreTrait.h, строка 71 · prototype

```
TFunction<float (float)> UE::UAF::FAlphaInputArgCoreTrait::GetInputScaleBiasClampCallback(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344051)

<a id="sym-344064"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.cpp, строка 26 · function

```
FBoolAlphaInputArgTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FBoolAlphaInputArgTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 26–34

```
31 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
33 Записывает в AlphaBoolBlend значение SharedData->GetAlphaBoolBlend(Binding)
```

<a id="sym-344065"></a>

## UE::UAF::FBoolAlphaInputArgTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.cpp, строка 36 · function

```
void UE::UAF::FBoolAlphaInputArgTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST с фрагментами · строки 36–46

```
38 Вызывает IUpdate::OnBecomeRelevant(Context, Binding, TraitState)
40 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
41 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
43 Записывает в InstanceData->ComputedAlphaValue значение AlphaInput::ComputeAlphaValueForBool(IN OUT InstanceData->AlphaBoolBlend, SharedData->GetbAlphaBoolEnabled(Binding), TraitState.GetDeltaTime())
45 Вызывает InstanceData->AlphaBoolBlend.Reinitialize()
```

<a id="sym-344066"></a>

## UE::UAF::FBoolAlphaInputArgTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.cpp, строка 48 · function

```
void UE::UAF::FBoolAlphaInputArgTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST с фрагментами · строки 48–56

```
50 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
51 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
53 Записывает в InstanceData->ComputedAlphaValue значение AlphaInput::ComputeAlphaValueForBool(IN OUT InstanceData->AlphaBoolBlend, SharedData->GetbAlphaBoolEnabled(Binding), TraitState.GetDeltaTime())
55 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
```

<a id="sym-344067"></a>

## UE::UAF::FBoolAlphaInputArgTrait::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.cpp, строка 58 · function

```
FAlphaInputTraitArgs UE::UAF::FBoolAlphaInputArgTrait::Get(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 58–73

```
60 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
61 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
63 Объявляет — FAlphaInputTraitArgs Result = FAlphaInputTraitArgs();
67 Записывает в Result.bAlphaBoolEnabled значение SharedData->GetbAlphaBoolEnabled(Binding)
68 Записывает в Result.AlphaBoolBlend значение InstanceData->AlphaBoolBlend
70 Записывает в Result.AlphaInputType значение EAnimAlphaInputType::Bool
72 Возвращает Result
```

<a id="sym-344068"></a>

## UE::UAF::FBoolAlphaInputArgTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.cpp, строка 75 · function

```
EAnimAlphaInputType UE::UAF::FBoolAlphaInputArgTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 75–78

```
77 Возвращает EAnimAlphaInputType::Bool
```

<a id="sym-344069"></a>

## UE::UAF::FBoolAlphaInputArgTrait::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.cpp, строка 80 · function

```
float UE::UAF::FBoolAlphaInputArgTrait::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 80–85

```
82 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
84 Возвращает InstanceData->ComputedAlphaValue
```

<a id="sym-344070"></a>

## UE::UAF::FBoolAlphaInputArgTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.h, строка 52 · prototype

```
void UE::UAF::FBoolAlphaInputArgTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344071"></a>

## UE::UAF::FBoolAlphaInputArgTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.h, строка 56 · prototype

```
void UE::UAF::FBoolAlphaInputArgTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344065)

Комментарий исходника

```
IUpdate
```

<a id="sym-344072"></a>

## UE::UAF::FBoolAlphaInputArgTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.h, строка 57 · prototype

```
void UE::UAF::FBoolAlphaInputArgTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344066)

<a id="sym-344073"></a>

## UE::UAF::FBoolAlphaInputArgTrait::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.h, строка 60 · prototype

```
FAlphaInputTraitArgs UE::UAF::FBoolAlphaInputArgTrait::Get(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344067)

Комментарий исходника

```
IAlphaInputArgs
```

<a id="sym-344074"></a>

## UE::UAF::FBoolAlphaInputArgTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.h, строка 61 · prototype

```
EAnimAlphaInputType UE::UAF::FBoolAlphaInputArgTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344068)

<a id="sym-344075"></a>

## UE::UAF::FBoolAlphaInputArgTrait::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/BoolAlphaInputArgTrait.h, строка 62 · prototype

```
float UE::UAF::FBoolAlphaInputArgTrait::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344069)

<a id="sym-344076"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.cpp, строка 26 · function

```
FCurveAlphaInputArgTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FCurveAlphaInputArgTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 26–34

```
31 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
33 Записывает в AlphaScaleBiasClamp значение SharedData->AlphaScaleBiasClamp
```

<a id="sym-344077"></a>

## UE::UAF::FCurveAlphaInputArgTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.cpp, строка 36 · function

```
void UE::UAF::FCurveAlphaInputArgTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 36–43

```
38 Вызывает IUpdate::OnBecomeRelevant(Context, Binding, TraitState)
40 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
42 Вызывает InstanceData->AlphaScaleBiasClamp.Reinitialize()
```

<a id="sym-344078"></a>

## UE::UAF::FCurveAlphaInputArgTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.cpp, строка 45 · function

```
void UE::UAF::FCurveAlphaInputArgTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 45–52

```
47 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
49 Записывает в InstanceData->DeltaTime значение TraitState.GetDeltaTime()
51 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
```

<a id="sym-344079"></a>

## UE::UAF::FCurveAlphaInputArgTrait::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.cpp, строка 54 · function

```
FAlphaInputTraitArgs UE::UAF::FCurveAlphaInputArgTrait::Get(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 54–69

```
56 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
57 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
59 Объявляет — FAlphaInputTraitArgs Result = FAlphaInputTraitArgs();
62 Записывает в Result.AlphaScaleBiasClamp значение InstanceData->AlphaScaleBiasClamp
65 Записывает в Result.AlphaCurveName значение SharedData->GetAlphaCurveName(Binding)
66 Записывает в Result.AlphaInputType значение EAnimAlphaInputType::Curve
68 Возвращает Result
```

<a id="sym-344080"></a>

## UE::UAF::FCurveAlphaInputArgTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.cpp, строка 71 · function

```
EAnimAlphaInputType UE::UAF::FCurveAlphaInputArgTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 71–74

```
73 Возвращает EAnimAlphaInputType::Curve
```

<a id="sym-344081"></a>

## UE::UAF::FCurveAlphaInputArgTrait::GetAlphaCurveName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.cpp, строка 76 · function

```
FName UE::UAF::FCurveAlphaInputArgTrait::GetAlphaCurveName(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 76–81

```
78 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
80 Возвращает SharedData->GetAlphaCurveName(Binding)
```

<a id="sym-344082"></a>

## UE::UAF::FCurveAlphaInputArgTrait::GetInputScaleBiasClampCallback

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.cpp, строка 83 · function

```
TFunction<float (float)> UE::UAF::FCurveAlphaInputArgTrait::GetInputScaleBiasClampCallback(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 83–93

```
85 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
87 Объявляет — auto InputBiasClampCallback = [DeltaTime = InstanceData->DeltaTime, InputScaleBiasClamp = &InstanceData->AlphaScaleBiasClamp](float Alpha) -> float { return InputScaleBiasClamp->ApplyTo(Alpha, DeltaTime); };
92 Возвращает InputBiasClampCallback
```

<a id="sym-344083"></a>

## UE::UAF::FCurveAlphaInputArgTrait::GetInputScaleBiasClampCallback::__anon673227180102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.cpp, строка 88 · function

```
float UE::UAF::FCurveAlphaInputArgTrait::GetInputScaleBiasClampCallback::__anon673227180102(float Alpha)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [DeltaTime = InstanceData->DeltaTime, InputScaleBiasClamp = &InstanceData->AlphaScaleBiasClamp]
89 Возвращает InputScaleBiasClamp->ApplyTo(Alpha, DeltaTime)
```

<a id="sym-344084"></a>

## UE::UAF::FCurveAlphaInputArgTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.h, строка 53 · prototype

```
void UE::UAF::FCurveAlphaInputArgTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344085"></a>

## UE::UAF::FCurveAlphaInputArgTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.h, строка 57 · prototype

```
void UE::UAF::FCurveAlphaInputArgTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344077)

Комментарий исходника

```
IUpdate
```

<a id="sym-344086"></a>

## UE::UAF::FCurveAlphaInputArgTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.h, строка 58 · prototype

```
void UE::UAF::FCurveAlphaInputArgTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344078)

<a id="sym-344087"></a>

## UE::UAF::FCurveAlphaInputArgTrait::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.h, строка 61 · prototype

```
FAlphaInputTraitArgs UE::UAF::FCurveAlphaInputArgTrait::Get(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344079)

Комментарий исходника

```
IAlphaInputArgs
```

<a id="sym-344088"></a>

## UE::UAF::FCurveAlphaInputArgTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.h, строка 62 · prototype

```
EAnimAlphaInputType UE::UAF::FCurveAlphaInputArgTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344080)

<a id="sym-344089"></a>

## UE::UAF::FCurveAlphaInputArgTrait::GetAlphaCurveName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.h, строка 63 · prototype

```
FName UE::UAF::FCurveAlphaInputArgTrait::GetAlphaCurveName(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344081)

<a id="sym-344090"></a>

## UE::UAF::FCurveAlphaInputArgTrait::GetInputScaleBiasClampCallback

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/CurveAlphaInputArgTrait.h, строка 64 · prototype

```
TFunction<float (float)> UE::UAF::FCurveAlphaInputArgTrait::GetInputScaleBiasClampCallback(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344082)

<a id="sym-344091"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.cpp, строка 26 · function

```
FFloatAlphaInputArgTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FFloatAlphaInputArgTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 26–35

```
31 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
33 Записывает в ComputedAlphaValue значение SharedData->GetAlpha(Binding)
34 Записывает в AlphaScaleBiasClamp значение SharedData->AlphaScaleBiasClamp
```

<a id="sym-344092"></a>

## UE::UAF::FFloatAlphaInputArgTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.cpp, строка 37 · function

```
void UE::UAF::FFloatAlphaInputArgTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST с фрагментами · строки 37–47

```
39 Вызывает IUpdate::OnBecomeRelevant(Context, Binding, TraitState)
41 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
42 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
44 Записывает в InstanceData->ComputedAlphaValue значение AlphaInput::ComputeAlphaValueForFloat(IN OUT InstanceData->AlphaScaleBiasClamp, SharedData->AlphaScaleBias, SharedData->GetAlpha(Binding), TraitState.GetDeltaTime())
46 Вызывает InstanceData->AlphaScaleBiasClamp.Reinitialize()
```

<a id="sym-344093"></a>

## UE::UAF::FFloatAlphaInputArgTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.cpp, строка 49 · function

```
void UE::UAF::FFloatAlphaInputArgTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST с фрагментами · строки 49–57

```
51 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
52 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
54 Записывает в InstanceData->ComputedAlphaValue значение AlphaInput::ComputeAlphaValueForFloat(IN OUT InstanceData->AlphaScaleBiasClamp, SharedData->AlphaScaleBias, SharedData->GetAlpha(Binding), TraitState.GetDeltaTime())
56 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
```

<a id="sym-344094"></a>

## UE::UAF::FFloatAlphaInputArgTrait::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.cpp, строка 59 · function

```
FAlphaInputTraitArgs UE::UAF::FFloatAlphaInputArgTrait::Get(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 59–74

```
61 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
62 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
64 Объявляет — FAlphaInputTraitArgs Result = FAlphaInputTraitArgs();
65 Записывает в Result.Alpha значение SharedData->GetAlpha(Binding)
66 Записывает в Result.AlphaScaleBias значение SharedData->AlphaScaleBias
67 Записывает в Result.AlphaScaleBiasClamp значение InstanceData->AlphaScaleBiasClamp
71 Записывает в Result.AlphaInputType значение EAnimAlphaInputType::Float
73 Возвращает Result
```

<a id="sym-344095"></a>

## UE::UAF::FFloatAlphaInputArgTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.cpp, строка 76 · function

```
EAnimAlphaInputType UE::UAF::FFloatAlphaInputArgTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 76–79

```
78 Возвращает EAnimAlphaInputType::Float
```

<a id="sym-344096"></a>

## UE::UAF::FFloatAlphaInputArgTrait::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.cpp, строка 81 · function

```
float UE::UAF::FFloatAlphaInputArgTrait::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 81–86

```
83 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
85 Возвращает InstanceData->ComputedAlphaValue
```

<a id="sym-344097"></a>

## UE::UAF::FFloatAlphaInputArgTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.h, строка 55 · prototype

```
void UE::UAF::FFloatAlphaInputArgTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344098"></a>

## UE::UAF::FFloatAlphaInputArgTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.h, строка 59 · prototype

```
void UE::UAF::FFloatAlphaInputArgTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344092)

Комментарий исходника

```
IUpdate
```

<a id="sym-344099"></a>

## UE::UAF::FFloatAlphaInputArgTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.h, строка 60 · prototype

```
void UE::UAF::FFloatAlphaInputArgTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344093)

<a id="sym-344100"></a>

## UE::UAF::FFloatAlphaInputArgTrait::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.h, строка 63 · prototype

```
FAlphaInputTraitArgs UE::UAF::FFloatAlphaInputArgTrait::Get(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344094)

Комментарий исходника

```
IAlphaInputArgs
```

<a id="sym-344101"></a>

## UE::UAF::FFloatAlphaInputArgTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.h, строка 64 · prototype

```
EAnimAlphaInputType UE::UAF::FFloatAlphaInputArgTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344095)

<a id="sym-344102"></a>

## UE::UAF::FFloatAlphaInputArgTrait::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/FloatAlphaInputArgTrait.h, строка 65 · prototype

```
float UE::UAF::FFloatAlphaInputArgTrait::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344096)

<a id="sym-344103"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/SimpleFloatAlphaInputArgTrait.cpp, строка 25 · function

```
FSimpleFloatAlphaInputArgTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FSimpleFloatAlphaInputArgTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 25–42

```
30 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
32 Объявляет — FAlphaInputTraitArgs Result = FAlphaInputTraitArgs();
33 Записывает в Result.Alpha значение SharedData->GetAlpha(Binding)
39 Записывает в Result.AlphaInputType значение EAnimAlphaInputType::Float
41 Возвращает Result
```

<a id="sym-344104"></a>

## UE::UAF::FSimpleFloatAlphaInputArgTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/SimpleFloatAlphaInputArgTrait.cpp, строка 44 · function

```
EAnimAlphaInputType UE::UAF::FSimpleFloatAlphaInputArgTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 44–47

```
46 Возвращает EAnimAlphaInputType::Float
```

<a id="sym-344105"></a>

## UE::UAF::FSimpleFloatAlphaInputArgTrait::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/SimpleFloatAlphaInputArgTrait.cpp, строка 49 · function

```
float UE::UAF::FSimpleFloatAlphaInputArgTrait::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 49–53

```
51 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
52 Возвращает SharedData->GetAlpha(Binding)
```

<a id="sym-344106"></a>

## UE::UAF::FSimpleFloatAlphaInputArgTrait::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/SimpleFloatAlphaInputArgTrait.h, строка 48 · prototype

```
FAlphaInputTraitArgs UE::UAF::FSimpleFloatAlphaInputArgTrait::Get(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

Комментарий исходника

```
IAlphaInputArgs
```

<a id="sym-344107"></a>

## UE::UAF::FSimpleFloatAlphaInputArgTrait::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/SimpleFloatAlphaInputArgTrait.h, строка 49 · prototype

```
EAnimAlphaInputType UE::UAF::FSimpleFloatAlphaInputArgTrait::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344104)

<a id="sym-344108"></a>

## UE::UAF::FSimpleFloatAlphaInputArgTrait::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Args/SimpleFloatAlphaInputArgTrait.h, строка 50 · prototype

```
float UE::UAF::FSimpleFloatAlphaInputArgTrait::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344105)

<a id="sym-344109"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 22 · prototype

```
FBlendByBoolTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FBlendByBoolTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

[Одноимённые определения макроса](macros.md#macro-577)

<a id="sym-344110"></a>

## UE::UAF::FBlendByBoolTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 28 · function

```
void UE::UAF::FBlendByBoolTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 28–56

```
30 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
31 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
33 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
34 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
37 Если (InstanceData->PreviousChildIndex != INDEX_NONE)
39   Если (InstanceData->PreviousChildIndex == TRUE_CHILD_INDEX)
41     Записывает в InstanceData->bWasTrueChildRelevant значение true
43   Иначе
45     Записывает в InstanceData->bWasFalseChildRelevant значение true
49 Объявляет — const int32 DestinationChildIndex = DiscreteBlendTrait.GetBlendDestinationChildIndex(Context);
50 Если (InstanceData->PreviousChildIndex != DestinationChildIndex)
52   Вызывает DiscreteBlendTrait.OnBlendTransition(Context, InstanceData->PreviousChildIndex, DestinationChildIndex)
54   Записывает в InstanceData->PreviousChildIndex значение DestinationChildIndex
```

<a id="sym-344111"></a>

## UE::UAF::FBlendByBoolTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 58 · function

```
void UE::UAF::FBlendByBoolTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 58–90

```
60 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
61 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
64 Объявляет — const int32 DestinationChildIndex = InstanceData->PreviousChildIndex;
66 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
67 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
69 Объявляет — const float BlendWeightTrue = DiscreteBlendTrait.GetBlendWeight(Context, TRUE_CHILD_INDEX);
70 Если (InstanceData->TrueChild.IsValid() && (SharedData->bAlwaysUpdateTrueChild || FAnimWeight::IsRelevant(BlendWeightTrue)))
72   Объявляет — FTraitUpdateState TraitStateTrue = TraitState .WithWeight(BlendWeightTrue) .AsBlendingOut(DestinationChildIndex != TRUE_CHILD_INDEX) .AsNewlyRelevant(!InstanceData->bWasTrueChildRelevant);
77   Вызывает TraversalQueue.Push(InstanceData->TrueChild, TraitStateTrue)
80 Объявляет — const float BlendWeightFalse = 1.0f - BlendWeightTrue;
81 Если (InstanceData->FalseChild.IsValid() && FAnimWeight::IsRelevant(BlendWeightFalse))
83   Объявляет — FTraitUpdateState TraitStateFalse = TraitState .WithWeight(BlendWeightFalse) .AsBlendingOut(DestinationChildIndex != FALSE_CHILD_INDEX) .AsNewlyRelevant(!InstanceData->bWasFalseChildRelevant);
88   Вызывает TraversalQueue.Push(InstanceData->FalseChild, TraitStateFalse)
```

<a id="sym-344112"></a>

## UE::UAF::FBlendByBoolTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 92 · function

```
uint32 UE::UAF::FBlendByBoolTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 92–95

```
94 Возвращает 2
```

<a id="sym-344113"></a>

## UE::UAF::FBlendByBoolTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 97 · function

```
void UE::UAF::FBlendByBoolTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 97–104

```
99 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
102 Вызывает Children.Add(InstanceData->TrueChild)
103 Вызывает Children.Add(InstanceData->FalseChild)
```

<a id="sym-344114"></a>

## UE::UAF::FBlendByBoolTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 106 · function

```
float UE::UAF::FBlendByBoolTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 106–126

```
108 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
109 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
111 Объявляет — const float DestinationChildIndex = DiscreteBlendTrait.GetBlendDestinationChildIndex(Context);
113 Если (ChildIndex == TRUE_CHILD_INDEX)
115   Возвращает (DestinationChildIndex == TRUE_CHILD_INDEX) ? 1.0f : 0.0f
117 Иначе
117   Если (ChildIndex == FALSE_CHILD_INDEX)
119     Возвращает (DestinationChildIndex == FALSE_CHILD_INDEX) ? 1.0f : 0.0f
121   Иначе
124     Возвращает -1.0f
```

<a id="sym-344115"></a>

## UE::UAF::FBlendByBoolTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 128 · function

```
int32 UE::UAF::FBlendByBoolTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

AST · строки 128–134

```
130 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
132 Объявляет — const bool bCondition = SharedData->GetbCondition(Binding);
133 Возвращает bCondition ? TRUE_CHILD_INDEX : FALSE_CHILD_INDEX
```

<a id="sym-344116"></a>

## UE::UAF::FBlendByBoolTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 136 · function

```
void UE::UAF::FBlendByBoolTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

AST · строки 136–146

```
138 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
139 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
142 Вызывает DiscreteBlendTrait.OnBlendInitiated(Context, NewChildIndex)
145 Вызывает DiscreteBlendTrait.OnBlendTerminated(Context, OldChildIndex)
```

<a id="sym-344117"></a>

## UE::UAF::FBlendByBoolTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 148 · function

```
void UE::UAF::FBlendByBoolTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 148–163

```
150 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
151 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
154 Если (!InstanceData->TrueChild.IsValid() && (ChildIndex == TRUE_CHILD_INDEX || SharedData->bAlwaysUpdateTrueChild))
156   Записывает в InstanceData->TrueChild значение Context.AllocateNodeInstance(Binding, SharedData->TrueChild)
159 Если (!InstanceData->FalseChild.IsValid() && (ChildIndex == FALSE_CHILD_INDEX))
161   Записывает в InstanceData->FalseChild значение Context.AllocateNodeInstance(Binding, SharedData->FalseChild)
```

<a id="sym-344118"></a>

## UE::UAF::FBlendByBoolTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendByBool.cpp, строка 165 · function

```
void UE::UAF::FBlendByBoolTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 165–184

```
167 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
168 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
171 Если (ChildIndex == TRUE_CHILD_INDEX)
173   Если (!SharedData->bAlwaysUpdateTrueChild)
175     Вызывает InstanceData->TrueChild.Reset()
176     Записывает в InstanceData->bWasTrueChildRelevant значение false
179 Иначе
179   Если (ChildIndex == FALSE_CHILD_INDEX)
181     Вызывает InstanceData->FalseChild.Reset()
182     Записывает в InstanceData->bWasFalseChildRelevant значение false
```

<a id="sym-344119"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendInertializer.cpp, строка 15 · function

```
FBlendInertializerCoreTrait UE::UAF::AUTO_REGISTER_ANIM_TRAIT(FBlendInertializerTrait)
```

Границы Ctags · строки 15–56

```
41 Вызывает IDiscreteBlend::OnBlendTransition(Context, Binding, OldChildIndex, NewChildIndex)
43 Объявляет — TTraitBinding<IInertializerBlend> InertializerBlendTrait;
44 Вызывает Binding.GetStackInterface(InertializerBlendTrait)
46 Объявляет — const float BlendTime = InertializerBlendTrait.GetBlendTime(Context, NewChildIndex);
47 Если (BlendTime <= 0.0f)
49   Завершает вызов без значения
53 Объявляет — TSharedPtr<FAnimNextInertializationRequestEvent> Event = MakeTraitEvent<FAnimNextInertializationRequestEvent>();
54 Записывает в Event->Request.BlendTime значение BlendTime
55 Вызывает Context.RaiseOutputTraitEvent(Event)
```

<a id="sym-344120"></a>

## UE::UAF::FBlendInertializerCoreTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendInertializer.cpp, строка 58 · function

```
float UE::UAF::FBlendInertializerCoreTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 58–72

```
60 Объявляет — TTraitBinding<IInertializerBlend> InertializerBlendTrait;
61 Вызывает Binding.GetStackInterface(InertializerBlendTrait)
63 Объявляет — const float BlendTime = InertializerBlendTrait.GetBlendTime(Context, ChildIndex);
64 Если (BlendTime > 0.0f)
67   Возвращает 0.0f
71 Возвращает ISmoothBlend::GetBlendTime(Context, Binding, ChildIndex)
```

<a id="sym-344121"></a>

## UE::UAF::FBlendInertializerTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendInertializer.cpp, строка 74 · function

```
float UE::UAF::FBlendInertializerTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<IInertializerBlend> & Binding,int32 ChildIndex) const
```

AST · строки 74–78

```
76 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
77 Возвращает SharedData->BlendTime
```

<a id="sym-344122"></a>

## UE::UAF::FBlendInertializerCoreTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendInertializer.h, строка 55 · prototype

```
void UE::UAF::FBlendInertializerCoreTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

Комментарий исходника

```
IDiscreteBlend impl
```

<a id="sym-344123"></a>

## UE::UAF::FBlendInertializerCoreTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendInertializer.h, строка 58 · prototype

```
float UE::UAF::FBlendInertializerCoreTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344120)

Комментарий исходника

```
ISmoothBlend impl
```

<a id="sym-344124"></a>

## UE::UAF::FBlendInertializerCoreTrait::IsHidden

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendInertializer.h, строка 61 · function

```
bool UE::UAF::FBlendInertializerCoreTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-344125"></a>

## UE::UAF::FBlendInertializerTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendInertializer.h, строка 81 · prototype

```
float UE::UAF::FBlendInertializerTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<IInertializerBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344121)

Комментарий исходника

```
IInertializerBlend impl
```

<a id="sym-344126"></a>

## UE::UAF::FBlendInertializerTrait::IsHidden

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendInertializer.h, строка 84 · function

```
bool UE::UAF::FBlendInertializerTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-344127"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.cpp, строка 28 · function

```
FBlendLayerTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FBlendLayerTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 28–67

```
33 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
34 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
36 Объявляет — const UUAFBlendMask* BlendMask = SharedData->GetBlendMask(Binding);
38 Если (InstanceData->ChildBase.IsValid() && InstanceData->ChildBlend.IsValid() && BlendMask)
42   Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
43   Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
45   Объявляет — const USkeleton* Skeleton = BlendMask->GetSkeleton();
47   Объявляет — const float BlendWeight = ContinuousBlendTrait.GetBlendWeight(Context, 1);
48   Объявляет — const bool bBlendInMeshSpace = SharedData->GetbBlendInMeshSpace(Binding);
50   Если (bBlendInMeshSpace)
52     Вызывает Context.AppendTask(FAnimNextConvertRotationsToMeshSpaceTask::Make(2))
55   Вызывает Context.AppendTask(FAnimNextBlendKeyframePerBoneWithScaleTask::Make(BlendMask, BlendWeight))
56   Вызывает Context.AppendTask(FAnimNextNormalizeKeyframeRotationsTask())
58   Если (bBlendInMeshSpace)
60     Вызывает Context.AppendTask(FAnimNextConvertRotationsToLocalSpaceTask::Make(1))
63 Иначе
```

<a id="sym-344128"></a>

## UE::UAF::FBlendLayerTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.cpp, строка 69 · function

```
void UE::UAF::FBlendLayerTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 69–105

```
71 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
72 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
74 Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
75 Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
77 Объявляет — const UUAFBlendMask* BlendMask = SharedData->GetBlendMask(Binding);
79 Если (!InstanceData->ChildBase.IsValid())
81   Записывает в InstanceData->ChildBase значение Context.AllocateNodeInstance(Binding, SharedData->ChildBase)
83 Иначе
85   Записывает в InstanceData->bWasChildBaseRelevant значение true
88 Объявляет — const float ChildWeight = ContinuousBlendTrait.GetBlendWeight(Context, 1);
89 Если ((FAnimWeight::IsRelevant(ChildWeight) || SharedData->GetbAlwaysUpdateChildBlend(Binding)) && BlendMask)
91   Если (!InstanceData->ChildBlend.IsValid())
94     Записывает в InstanceData->ChildBlend значение Context.AllocateNodeInstance(Binding, SharedData->ChildBlend)
96   Иначе
98     Записывает в InstanceData->bWasChildBlendRelevant значение true
101 Иначе
103   Вызывает InstanceData->ChildBlend.Reset()
```

<a id="sym-344129"></a>

## UE::UAF::FBlendLayerTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.cpp, строка 107 · function

```
void UE::UAF::FBlendLayerTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 107–125

```
109 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
110 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
112 Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
113 Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
115 Объявляет — const float BlendWeightBlend = ContinuousBlendTrait.GetBlendWeight(Context, 1);
116 Если (InstanceData->ChildBase.IsValid())
118   Вызывает TraversalQueue.Push(InstanceData->ChildBase, TraitState.WithWeight(1.0f).AsNewlyRelevant(!InstanceData->bWasChildBaseRelevant))
121 Если (InstanceData->ChildBlend.IsValid() && SharedData->GetBlendMask(Binding))
123   Вызывает TraversalQueue.Push(InstanceData->ChildBlend, TraitState.WithWeight(BlendWeightBlend).AsNewlyRelevant(!InstanceData->bWasChildBlendRelevant))
```

<a id="sym-344130"></a>

## UE::UAF::FBlendLayerTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.cpp, строка 127 · function

```
uint32 UE::UAF::FBlendLayerTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 127–130

```
129 Возвращает 2
```

<a id="sym-344131"></a>

## UE::UAF::FBlendLayerTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.cpp, строка 132 · function

```
void UE::UAF::FBlendLayerTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 132–140

```
134 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
135 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
138 Вызывает Children.Add(InstanceData->ChildBase)
139 Вызывает Children.Add(InstanceData->ChildBlend)
```

<a id="sym-344132"></a>

## UE::UAF::FBlendLayerTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.cpp, строка 142 · function

```
float UE::UAF::FBlendLayerTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

AST · строки 142–166

```
144 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
146 Объявляет — const float BlendWeight = SharedData->GetBlendWeight(Binding);
147 Объявляет — float ClampedWeight = FMath::Clamp(BlendWeight, 0.0f, 1.0f);
148 Если (!SharedData->GetBlendMask(Binding))
150   Записывает в ClampedWeight значение 0.0f
153 Если (ChildIndex == 0)
155   Возвращает 1.0f - ClampedWeight
157 Иначе
157   Если (ChildIndex == 1)
159     Возвращает ClampedWeight
161   Иначе
164     Возвращает -1.0f
```

<a id="sym-344133"></a>

## UE::UAF::FBlendLayerTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.h, строка 40 · prototype

```
void UE::UAF::FBlendLayerTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344134"></a>

## UE::UAF::FBlendLayerTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.h, строка 43 · prototype

```
void UE::UAF::FBlendLayerTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344128)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344135"></a>

## UE::UAF::FBlendLayerTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.h, строка 46 · prototype

```
void UE::UAF::FBlendLayerTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344129)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-344136"></a>

## UE::UAF::FBlendLayerTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.h, строка 49 · prototype

```
uint32 UE::UAF::FBlendLayerTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344130)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344137"></a>

## UE::UAF::FBlendLayerTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.h, строка 50 · prototype

```
void UE::UAF::FBlendLayerTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344131)

<a id="sym-344138"></a>

## UE::UAF::FBlendLayerTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendLayer.h, строка 53 · prototype

```
float UE::UAF::FBlendLayerTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344132)

Комментарий исходника

```
IContinuousBlend impl
```

<a id="sym-344139"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmoother.cpp, строка 16 · function

```
FBlendSmootherCoreTrait UE::UAF::AUTO_REGISTER_ANIM_TRAIT(FBlendSmootherTrait)
```

Границы Ctags · строки 16–94

```
41 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
45 Объявляет — int32 NumBlending = 0;
46 Перебор — for (const FBlendData& ChildBlendData : InstanceData->PerChildBlendData)
48   Обновляет NumBlending операцией += с ChildBlendData.bIsBlending ? 1 : 0
51 Если (NumBlending < 2)
53   Завершает вызов без значения
62 Объявляет — int32 ChildIndex = InstanceData->PerChildBlendData.Num() - 1;
63 Цикл — for (; ChildIndex >= 0; --ChildIndex)
65   Объявляет — const FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
66   Если (!ChildBlendData.bIsBlending)
68     Переходит к следующей итерации — continue;
72   Вызывает Context.AppendTask(FAnimNextBlendOverwriteKeyframeWithScaleTask::Make(ChildBlendData.Weight))
75   Выходит из ближайшего цикла или switch — break;
79 Операция — ChildIndex--
80 Цикл — for (; ChildIndex >= 0; --ChildIndex)
82   Объявляет — const FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
83   Если (!ChildBlendData.bIsBlending)
85     Переходит к следующей итерации — continue;
89   Вызывает Context.AppendTask(FAnimNextBlendAddKeyframeWithScaleTask::Make(ChildBlendData.Weight))
93 Вызывает Context.AppendTask(FAnimNextNormalizeKeyframeRotationsTask())
```

<a id="sym-344140"></a>

## UE::UAF::FBlendSmootherCoreTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmoother.cpp, строка 96 · function

```
void UE::UAF::FBlendSmootherCoreTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 96–172

```
98 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
99 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
102 Если (InstanceData->PerChildBlendData.IsEmpty())
104   Вызывает InitializeInstanceData(Context, Binding, SharedData, InstanceData)
108 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
110 Объявляет — const float DeltaTime = TraitState.GetDeltaTime();
113 Объявляет — float SumWeight = 0.0f;
114 Объявляет — uint32 NumBlending = 0;
116 Перебор — for (FBlendData& ChildBlendData : InstanceData->PerChildBlendData)
118   Если (!ChildBlendData.bIsBlending)
120     Переходит к следующей итерации — continue;
123   Вызывает ChildBlendData.Blend.Update(DeltaTime)
125   Объявляет — const float NewBlendWeight = ChildBlendData.Blend.GetBlendedValue();
127   Записывает в ChildBlendData.Weight значение NewBlendWeight
128   Обновляет SumWeight операцией += с NewBlendWeight
129   Операция — NumBlending++
132 Если (NumBlending <= 1)
134   Завершает вызов без значения
138 Если (SumWeight > ZERO_ANIMWEIGHT_THRESH && FMath::Abs(SumWeight - 1.0f) > ZERO_ANIMWEIGHT_THRESH)
141   Объявляет — const float ReciprocalSum = 1.0f / SumWeight;
143   Перебор — for (FBlendData& ChildBlendData : InstanceData->PerChildBlendData)
145     Обновляет ChildBlendData.Weight операцией *= с ReciprocalSum
150 Если (DeltaTime == 0.f)
152   Завершает вызов без значения
155 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
156 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
159 Объявляет — const int32 NumChildren = InstanceData->PerChildBlendData.Num();
160 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
162   Объявляет — FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
164   Если (ChildBlendData.bIsBlending && ChildBlendData.Weight <= 0.0f)
167     Вызывает DiscreteBlendTrait.OnBlendTerminated(Context, ChildIndex)
169     Записывает в ChildBlendData.bIsBlending значение false
```

<a id="sym-344141"></a>

## UE::UAF::FBlendSmootherCoreTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmoother.cpp, строка 174 · function

```
float UE::UAF::FBlendSmootherCoreTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 174–178

```
176 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
177 Возвращает InstanceData->PerChildBlendData.IsValidIndex(ChildIndex) ? InstanceData->PerChildBlendData[ChildIndex].Weight : -1.0f
```

<a id="sym-344142"></a>

## UE::UAF::FBlendSmootherCoreTrait::GetBlendState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmoother.cpp, строка 180 · function

```
const FAlphaBlend * UE::UAF::FBlendSmootherCoreTrait::GetBlendState(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 180–184

```
182 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
183 Возвращает InstanceData->PerChildBlendData.IsValidIndex(ChildIndex) ? &InstanceData->PerChildBlendData[ChildIndex].Blend : nullptr
```

<a id="sym-344143"></a>

## UE::UAF::FBlendSmootherCoreTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmoother.cpp, строка 186 · function

```
void UE::UAF::FBlendSmootherCoreTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

AST · строки 186–248

```
188 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
189 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
191 Объявляет — TTraitBinding<ISmoothBlend> SmoothBlendTrait;
192 Вызывает Binding.GetStackInterface(SmoothBlendTrait)
194 Объявляет — const int32 NumChildren = InstanceData->PerChildBlendData.Num();
195 Если (NewChildIndex >= NumChildren)
198   Вызывает check(NewChildIndex == NumChildren)
200   Объявляет — const EAlphaBlendOption BlendType = SmoothBlendTrait.GetBlendType(Context, NewChildIndex);
201   Объявляет — UCurveFloat* CustomBlendCurve = SmoothBlendTrait.GetCustomBlendCurve(Context, NewChildIndex);
203   Объявляет — FBlendData& ChildBlendData = InstanceData->PerChildBlendData.AddDefaulted_GetRef();
205   Вызывает ChildBlendData.Blend.SetBlendOption(BlendType)
206   Вызывает ChildBlendData.Blend.SetCustomCurve(CustomBlendCurve)
212 Объявляет — const float NewChildCurrentWeight = InstanceData->PerChildBlendData[NewChildIndex].Weight;
213 Объявляет — const float NewChildDesiredWeight = 1.0f;
214 Объявляет — const float WeightDifference = FMath::Clamp(FMath::Abs(NewChildDesiredWeight - NewChildCurrentWeight), 0.0f, 1.0f);
216 Объявляет — const float BlendTime = SmoothBlendTrait.GetBlendTime(Context, NewChildIndex);
217 Объявляет — const float RemainingBlendTime = OldChildIndex != INDEX_NONE ? (BlendTime * WeightDifference) : 0.0f;
219 Если (OldChildIndex != INDEX_NONE)
222   Объявляет — FBlendData& OldChildBlendData = InstanceData->PerChildBlendData[OldChildIndex];
223   Вызывает OldChildBlendData.Blend.SetValueRange(OldChildBlendData.Weight, 0.0f)
224   Вызывает check(OldChildBlendData.bIsBlending)
229 Объявляет — FBlendData& NewChildBlendData = InstanceData->PerChildBlendData[NewChildIndex];
230 Вызывает NewChildBlendData.Blend.SetValueRange(NewChildBlendData.Weight, 1.0f)
231 Вызывает NewChildBlendData.Blend.ResetAlpha()
232 Записывает в NewChildBlendData.bIsBlending значение true
236 Перебор — for (FBlendData& ChildBlendData : InstanceData->PerChildBlendData)
238   Вызывает ChildBlendData.Blend.SetBlendTime(RemainingBlendTime)
244 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
245 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
247 Вызывает DiscreteBlendTrait.OnBlendInitiated(Context, NewChildIndex)
```

<a id="sym-344144"></a>

## UE::UAF::FBlendSmootherCoreTrait::InitializeInstanceData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmoother.cpp, строка 250 · function

```
void UE::UAF::FBlendSmootherCoreTrait::InitializeInstanceData(FExecutionContext & Context,const FTraitBinding & Binding,const FSharedData * SharedData,FInstanceData * InstanceData)
```

AST · строки 250–270

```
252 Вызывает check(InstanceData->PerChildBlendData.IsEmpty())
254 Объявляет — TTraitBinding<ISmoothBlend> SmoothBlendTrait;
255 Вызывает Binding.GetStackInterface(SmoothBlendTrait)
257 Объявляет — const uint32 NumChildren = IHierarchy::GetNumStackChildren(Context, Binding);
259 Вызывает InstanceData->PerChildBlendData.SetNum(NumChildren)
261 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
263   Объявляет — const EAlphaBlendOption BlendType = SmoothBlendTrait.GetBlendType(Context, ChildIndex);
264   Объявляет — UCurveFloat* CustomBlendCurve = SmoothBlendTrait.GetCustomBlendCurve(Context, ChildIndex);
266   Объявляет — FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
267   Вызывает ChildBlendData.Blend.SetBlendOption(BlendType)
268   Вызывает ChildBlendData.Blend.SetCustomCurve(CustomBlendCurve)
```

<a id="sym-344145"></a>

## UE::UAF::FBlendSmootherTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmoother.cpp, строка 272 · function

```
float UE::UAF::FBlendSmootherTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 272–291

```
274 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
276 Если (SharedData->BlendTimes.IsValidIndex(ChildIndex))
278   Возвращает SharedData->BlendTimes[ChildIndex]
280 Иначе
280   Если (!SharedData->BlendTimes.IsEmpty())
284     Возвращает SharedData->BlendTimes.Last()
286   Иначе
289     Возвращает ISmoothBlend::GetBlendTime(Context, Binding, ChildIndex)
```

<a id="sym-344146"></a>

## UE::UAF::FBlendSmootherTrait::GetBlendType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmoother.cpp, строка 293 · function

```
EAlphaBlendOption UE::UAF::FBlendSmootherTrait::GetBlendType(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 293–297

```
295 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
296 Возвращает SharedData->BlendType
```

<a id="sym-344147"></a>

## UE::UAF::FBlendSmootherTrait::GetCustomBlendCurve

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmoother.cpp, строка 299 · function

```
UCurveFloat * UE::UAF::FBlendSmootherTrait::GetCustomBlendCurve(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 299–303

```
301 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
302 Возвращает SharedData->CustomBlendCurve
```

<a id="sym-344148"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.cpp, строка 19 · function

```
FBlendSmootherPerBoneCoreTrait UE::UAF::AUTO_REGISTER_ANIM_TRAIT(FBlendSmootherPerBoneTrait)
```

Границы Ctags · строки 19–127

```
46 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
48 Объявляет — int32 NumBlending = 0;
50 Перебор — for (const FBlendData& ChildBlendData : InstanceData->PerChildBlendData)
52   Обновляет NumBlending операцией += с ChildBlendData.bIsBlending ? 1 : 0
55 Если (NumBlending < 2)
57   Завершает вызов без значения
60 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
61 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
69 Объявляет — int32 ChildIndex = InstanceData->PerChildBlendData.Num() - 1;
70 Цикл — for (; ChildIndex >= 0; --ChildIndex)
72   Объявляет — const FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
73   Если (!ChildBlendData.bIsBlending)
75     Переходит к следующей итерации — continue;
78   Объявляет — const float ChildWeight = DiscreteBlendTrait.GetBlendWeight(Context, ChildIndex);
81   Если (InstanceData->BlendProfileSkeleton)
83     Объявляет — const FBlendSampleData& SampleData = InstanceData->PerBoneSampleData[ChildIndex];
84     Вызывает Context.AppendTask(FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::Make(InstanceData->BlendProfileSkeleton, SampleData, 1.0f))
86   Иначе
88     Вызывает Context.AppendTask(FAnimNextBlendOverwriteKeyframeWithScaleTask::Make(ChildWeight))
92   Выходит из ближайшего цикла или switch — break;
96 Операция — ChildIndex--
97 Цикл — for (; ChildIndex >= 0; --ChildIndex)
99   Объявляет — const FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
100   Если (!ChildBlendData.bIsBlending)
102     Переходит к следующей итерации — continue;
105   Объявляет — const float ChildWeight = DiscreteBlendTrait.GetBlendWeight(Context, ChildIndex);
108   Если (InstanceData->BlendProfileSkeleton)
110     Объявляет — const FBlendSampleData& PoseSampleDataA = InstanceData->PerBoneSampleData[ChildIndex];
111     Объявляет — const FBlendSampleData& PoseSampleDataB = InstanceData->PerBoneSampleData[ChildIndex + 1];
113     Вызывает Context.AppendTask(FAnimNextBlendAddKeyframePerBoneWithScaleTask::Make( InstanceData->BlendProfileSkeleton, PoseSampleDataA, PoseSampleDataB, 1.0f))
119   Иначе
121     Вызывает Context.AppendTask(FAnimNextBlendAddKeyframeWithScaleTask::Make(ChildWeight))
126 Вызывает Context.AppendTask(FAnimNextNormalizeKeyframeRotationsTask())
```

<a id="sym-344149"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.cpp, строка 129 · function

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 129–213

```
131 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
132 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
134 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
135 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
138 Объявляет — const int32 NumChildren = InstanceData->PerChildBlendData.Num();
139 Вызывает check(InstanceData->ChildOrdering.Num() == NumChildren)
140 Вызывает check(InstanceData->PerBoneSampleData.Num() == NumChildren)
142 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
144   Записывает в InstanceData->PerChildBlendData[ChildIndex].OldWeight значение DiscreteBlendTrait.GetBlendWeight(Context, ChildIndex)
149 Если (InstanceData->PerChildBlendData.IsEmpty())
151   Вызывает InitializeInstanceData(Context, Binding, SharedData, InstanceData)
156 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
158 Объявляет — const int32 NumChildren = InstanceData->PerChildBlendData.Num();
159 Цикл — for (int32 ChildOrderIndex = 0; ChildOrderIndex < NumChildren; ++ChildOrderIndex)
161   Объявляет — const int32 ChildIndex = InstanceData->ChildOrdering[ChildOrderIndex];
162   Объявляет — const float ChildWeight = DiscreteBlendTrait.GetBlendWeight(Context, ChildIndex);
164   Объявляет — FBlendSampleData& ChildSampleData = InstanceData->PerBoneSampleData[ChildIndex];
165   Объявляет — const FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
167   Если (ChildBlendData.BlendProfile && ChildOrderIndex != 0)
169     Объявляет — const UUAFBlendProfile::FSkeletonBoneWeightArray& BoneProfileWeights = ChildBlendData.BlendProfile->GetSkeletonBoneWeights();
171     Если (ChildBlendData.BlendProfile->GetType() == EUAFBlendProfileType::WeightFactor)
173       Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < ChildSampleData.PerBoneBlendData.Num(); ++PerBoneIndex)
175         Объявляет — const float ProfileValue = BoneProfileWeights[PerBoneIndex];
176         Объявляет — const float Weight = (ProfileValue > ZERO_ANIMWEIGHT_THRESH) ? ChildWeight / ProfileValue : 1.0f;
177         Записывает в ChildSampleData.PerBoneBlendData[PerBoneIndex] значение FMath::Max(Weight, ZERO_ANIMWEIGHT_THRESH)
180     Иначе
182       Объявляет — const FAlphaBlend* BlendState = DiscreteBlendTrait.GetBlendState(Context, ChildIndex);
184       Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < ChildSampleData.PerBoneBlendData.Num(); ++PerBoneIndex)
186         Объявляет — const float ProfileValue = BoneProfileWeights[PerBoneIndex];
188         Записывает в ChildSampleData.PerBoneBlendData[PerBoneIndex] значение UBlendProfile::CalculateBoneWeight( ProfileValue, EBlendProfileMode::TimeFactor, *BlendState, ChildBlendData.OldWeight, ChildWeight, false)
198   Иначе
198     Если (InstanceData->BlendProfileSkeleton)
200       Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < ChildSampleData.PerBoneBlendData.Num(); ++PerBoneIndex)
202         Записывает в ChildSampleData.PerBoneBlendData[PerBoneIndex] значение ChildWeight
205     Иначе
212 Вызывает NormalizeChildPerBoneWeights(InstanceData)
```

<a id="sym-344150"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.cpp, строка 215 · function

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

AST · строки 215–277

```
219 Вызывает IDiscreteBlend::OnBlendTransition(Context, Binding, OldChildIndex, NewChildIndex)
221 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
222 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
224 Объявляет — TTraitBinding<ISmoothBlendPerBone> SmoothBlendPerBoneTrait;
225 Вызывает Binding.GetStackInterface(SmoothBlendPerBoneTrait)
227 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
228 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
230 Объявляет — const int32 NumChildren = InstanceData->PerChildBlendData.Num();
231 Если (NewChildIndex >= NumChildren)
234   Вызывает check(NewChildIndex == NumChildren)
236   Объявляет — FBlendData& ChildBlendData = InstanceData->PerChildBlendData.AddDefaulted_GetRef();
237   Объявляет — FBlendSampleData& NewSampleData = InstanceData->PerBoneSampleData.AddDefaulted_GetRef();
238   Если (InstanceData->BlendProfileSkeleton)
240     Вызывает NewSampleData.PerBoneBlendData.SetNumUninitialized(InstanceData->BlendProfileSkeleton->GetReferenceSkeleton().GetNum())
244 Вызывает InstanceData->ChildOrdering.RemoveSwap(NewChildIndex)
245 Вызывает InstanceData->ChildOrdering.Add(NewChildIndex)
249 Объявляет — FBlendData& ChildBlendData = InstanceData->PerChildBlendData[NewChildIndex];
250 Объявляет — FBlendSampleData& ChildSampleData = InstanceData->PerBoneSampleData[NewChildIndex];
252 Объявляет — const UUAFBlendProfile* BlendProfile = SmoothBlendPerBoneTrait.GetBlendProfile(Context, NewChildIndex);
253 Если (BlendProfile)
255   Если (!InstanceData->BlendProfileSkeleton)
257     Вызывает SetBlendProfileSkeleton(BlendProfile->GetSkeleton(), SharedData, InstanceData)
259   Иначе
259     Если (BlendProfile->GetSkeleton() == InstanceData->BlendProfileSkeleton)
261       Записывает в ChildBlendData.BlendProfile значение BlendProfile
265 Если (InstanceData->BlendProfileSkeleton)
267   Объявляет — const int32 BoneCount = InstanceData->BlendProfileSkeleton->GetReferenceSkeleton().GetNum();
268   Цикл — for (int32 Index = 0; Index < BoneCount; ++Index)
270     Записывает в ChildSampleData.PerBoneBlendData[Index] значение 1.0f
274 Записывает в ChildBlendData.OldWeight значение DiscreteBlendTrait.GetBlendWeight(Context, NewChildIndex)
275 Записывает в ChildBlendData.bIsBlending значение true
```

<a id="sym-344151"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.cpp, строка 279 · function

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 279–294

```
281 Вызывает IDiscreteBlend::OnBlendTerminated(Context, Binding, ChildIndex)
283 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
285 Объявляет — FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
286 Записывает в ChildBlendData.bIsBlending значение false
287 Записывает в ChildBlendData.BlendProfile значение nullptr
289 Объявляет — FBlendSampleData& SampleData = InstanceData->PerBoneSampleData[ChildIndex];
290 Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < SampleData.PerBoneBlendData.Num(); ++PerBoneIndex)
292   Записывает в SampleData.PerBoneBlendData[PerBoneIndex] значение 0.0f
```

<a id="sym-344152"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::InitializeInstanceData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.cpp, строка 296 · function

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::InitializeInstanceData(FExecutionContext & Context,const FTraitBinding & Binding,const FSharedData * SharedData,FInstanceData * InstanceData)
```

AST · строки 296–351

```
298 Вызывает check(InstanceData->PerBoneSampleData.IsEmpty())
299 Вызывает check(InstanceData->PerChildBlendData.IsEmpty())
301 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
302 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
304 Объявляет — TTraitBinding<ISmoothBlendPerBone> SmoothBlendPerBoneTrait;
305 Вызывает Binding.GetStackInterface(SmoothBlendPerBoneTrait)
307 Объявляет — const uint32 NumChildren = IHierarchy::GetNumStackChildren(Context, Binding);
309 Вызывает InstanceData->PerBoneSampleData.SetNum(NumChildren)
310 Вызывает InstanceData->PerChildBlendData.SetNum(NumChildren)
312 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
314   Вызывает InstanceData->ChildOrdering.Add(ChildIndex)
316   Объявляет — const UUAFBlendProfile* BlendProfile = SmoothBlendPerBoneTrait.GetBlendProfile(Context, ChildIndex);
318   Если (BlendProfile)
320     Если (InstanceData->BlendProfileSkeleton)
322       Если (BlendProfile->GetSkeleton() != InstanceData->BlendProfileSkeleton)
324         Вызывает UE_LOGF(LogAnimation, Warning, "BlendSmootherPerBoneCoreTrait: Contains blend profiles using differing skeletons")
327     Иначе
329       Вызывает SetBlendProfileSkeleton(BlendProfile->GetSkeleton(), SharedData, InstanceData)
334 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
336   Объявляет — FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
337   Записывает в ChildBlendData.OldWeight значение DiscreteBlendTrait.GetBlendWeight(Context, ChildIndex)
339   Объявляет — const UUAFBlendProfile* BlendProfile = SmoothBlendPerBoneTrait.GetBlendProfile(Context, ChildIndex);
340   Если (BlendProfile && BlendProfile->GetSkeleton() == InstanceData->BlendProfileSkeleton)
342     Записывает в ChildBlendData.BlendProfile значение BlendProfile
345   Если (InstanceData->BlendProfileSkeleton)
347     Объявляет — FBlendSampleData& SampleData = InstanceData->PerBoneSampleData[ChildIndex];
348     Вызывает SampleData.PerBoneBlendData.Init(1.0f, InstanceData->BlendProfileSkeleton->GetReferenceSkeleton().GetNum())
```

<a id="sym-344153"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::SetBlendProfileSkeleton

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.cpp, строка 353 · function

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::SetBlendProfileSkeleton(const USkeleton * Skeleton,const FSharedData * SharedData,FInstanceData * InstanceData)
```

AST · строки 353–371

```
355 Если (!ensure(Skeleton))
357   Завершает вызов без значения
360 Записывает в InstanceData->BlendProfileSkeleton значение Skeleton
362 Объявляет — const int32 NumChildren = InstanceData->PerBoneSampleData.Num();
363 Объявляет — const int32 NumBones = Skeleton->GetReferenceSkeleton().GetNum();
365 Вызывает InstanceData->PerBoneTotals.SetNumZeroed(NumBones)
367 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
369   Вызывает InstanceData->PerBoneSampleData[ChildIndex].PerBoneBlendData.Init(1.0f, NumBones)
```

<a id="sym-344154"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::NormalizeChildPerBoneWeights

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.cpp, строка 373 · function

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::NormalizeChildPerBoneWeights(TNonNullPtr<FInstanceData> InstanceData)
```

AST · строки 373–427

```
375 Если (!InstanceData->BlendProfileSkeleton)
377   Завершает вызов без значения
380 Объявляет — const int32 NumChildren = InstanceData->PerChildBlendData.Num();
381 Вызывает check(InstanceData->ChildOrdering.Num() == NumChildren)
382 Вызывает check(InstanceData->PerBoneSampleData.Num() == NumChildren)
384 Если (NumChildren < 2)
386   Завершает вызов без значения
389 Объявляет — const int32 NumBones = InstanceData->PerBoneTotals.Num();
391 Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < NumBones; ++PerBoneIndex)
393   Записывает в InstanceData->PerBoneTotals[PerBoneIndex] значение 0.0f
396 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
398   Объявляет — const FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
399   Если (!ChildBlendData.bIsBlending)
401     Переходит к следующей итерации — continue;
404   Объявляет — const FBlendSampleData& ChildSampleData = InstanceData->PerBoneSampleData[ChildIndex];
406   Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < NumBones; ++PerBoneIndex)
408     Обновляет InstanceData->PerBoneTotals[PerBoneIndex] операцией += с ChildSampleData.PerBoneBlendData[PerBoneIndex]
412 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
414   Объявляет — const FBlendData& ChildBlendData = InstanceData->PerChildBlendData[ChildIndex];
415   Если (!ChildBlendData.bIsBlending)
417     Переходит к следующей итерации — continue;
420   Объявляет — FBlendSampleData& ChildSampleData = InstanceData->PerBoneSampleData[ChildIndex];
422   Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < NumBones; ++PerBoneIndex)
424     Обновляет ChildSampleData.PerBoneBlendData[PerBoneIndex] операцией /= с InstanceData->PerBoneTotals[PerBoneIndex]
```

<a id="sym-344155"></a>

## UE::UAF::FBlendSmootherPerBoneTrait::GetBlendProfile

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.cpp, строка 429 · function

```
const UUAFBlendProfile * UE::UAF::FBlendSmootherPerBoneTrait::GetBlendProfile(FExecutionContext & Context,const TTraitBinding<ISmoothBlendPerBone> & Binding,int32 ChildIndex) const
```

AST · строки 429–445

```
431 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
433 Если (SharedData->BlendProfiles.IsValidIndex(ChildIndex))
435   Возвращает SharedData->BlendProfiles[ChildIndex]
437 Иначе
437   Если (!SharedData->BlendProfiles.IsEmpty())
439     Возвращает SharedData->BlendProfiles.Last()
441   Иначе
443     Возвращает ISmoothBlendPerBone::GetBlendProfile(Context, Binding, ChildIndex)
```

<a id="sym-344156"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.h, строка 75 · prototype

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344157"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.h, строка 78 · prototype

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344149)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344158"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.h, строка 81 · prototype

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344150)

Комментарий исходника

```
IDiscreteBlend impl
```

<a id="sym-344159"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.h, строка 82 · prototype

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344151)

<a id="sym-344160"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::IsHidden

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.h, строка 85 · function

```
bool UE::UAF::FBlendSmootherPerBoneCoreTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-344161"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::InitializeInstanceData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.h, строка 90 · prototype

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::InitializeInstanceData(FExecutionContext & Context,const FTraitBinding & Binding,const FSharedData * SharedData,FInstanceData * InstanceData)
```

[Разбор связанной реализации](symbols-0345.md#sym-344152)

Комментарий исходника

```
Internal impl
```

<a id="sym-344162"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::SetBlendProfileSkeleton

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.h, строка 91 · prototype

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::SetBlendProfileSkeleton(const USkeleton * Skeleton,const FSharedData * SharedData,FInstanceData * InstanceData)
```

[Разбор связанной реализации](symbols-0345.md#sym-344153)

<a id="sym-344163"></a>

## UE::UAF::FBlendSmootherPerBoneCoreTrait::NormalizeChildPerBoneWeights

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.h, строка 92 · prototype

```
void UE::UAF::FBlendSmootherPerBoneCoreTrait::NormalizeChildPerBoneWeights(TNonNullPtr<FInstanceData> InstanceData)
```

[Разбор связанной реализации](symbols-0345.md#sym-344154)

<a id="sym-344164"></a>

## UE::UAF::FBlendSmootherPerBoneTrait::GetBlendProfile

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSmootherPerBone.h, строка 102 · prototype

```
const UUAFBlendProfile * UE::UAF::FBlendSmootherPerBoneTrait::GetBlendProfile(FExecutionContext & Context,const TTraitBinding<ISmoothBlendPerBone> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344155)

Комментарий исходника

```
ISmoothBlendPerBone
```

<a id="sym-344165"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 31 · function

```
FBlendSpacePlayerTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FBlendSpacePlayerTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 31–76

```
36 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
38 Если (InstanceData->NumChildren >= 3)
40   Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
41   Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
43   Объявляет — int32 ChildIndex = InstanceData->NumChildren - 1;
44   Объявляет — float ChildBlendWeight = ContinuousBlendTrait.GetBlendWeight(Context, ChildIndex);
47   Вызывает Context.AppendTask(FAnimNextBlendOverwriteKeyframeWithScaleTask::Make(ChildBlendWeight))
50   Операция — ChildIndex--
51   Цикл — for (; ChildIndex >= 0; --ChildIndex)
53     Записывает в ChildBlendWeight значение ContinuousBlendTrait.GetBlendWeight(Context, ChildIndex)
56     Вызывает Context.AppendTask(FAnimNextBlendAddKeyframeWithScaleTask::Make(ChildBlendWeight))
60   Вызывает Context.AppendTask(FAnimNextNormalizeKeyframeRotationsTask())
62 Иначе
62   Если (InstanceData->NumChildren == 2)
66     Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
67     Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
69     Объявляет — const float BlendWeight = ContinuousBlendTrait.GetBlendWeight(Context, 1);
70     Вызывает Context.AppendTask(FAnimNextBlendTwoKeyframesTask::Make(BlendWeight))
72   Иначе
```

<a id="sym-344166"></a>

## UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 78 · function

```
void UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 78–159

```
80 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
81 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
84 Записывает в InstanceData->BlendSpace значение SharedData->GetBlendSpace(Binding)
85 Если (InstanceData->BlendSpace)
87   Вызывает InstanceData->BlendSpace->InitializeFilter(&InstanceData->BlendFilter)
89   Объявляет — FVector BlendParameters(SharedData->GetXAxisSamplePoint(Binding), SharedData->GetYAxisSamplePoint(Binding), 0.0f);
92   Если (InstanceData->BlendSpace->GetSamplesFromBlendInput(BlendParameters, InstanceData->BlendSamplesData, InstanceData->CachedTriangulationIndex, true))
95     Вызывает InstanceData->BlendSpace->ResetBlendSamples(InstanceData->BlendSamplesData, 0.0f, true, true)
99   Объявляет — const TArray<FBlendSample>& BlendSamples = InstanceData->BlendSpace->GetBlendSamples();
100   Если (InstanceData->SampleGraphs.Num() != BlendSamples.Num())
102     Вызывает InstanceData->SampleGraphs.SetNum(BlendSamples.Num(), EAllowShrinking::No)
103     Цикл — for (int32 CurSampleIndex = 0; CurSampleIndex < BlendSamples.Num(); CurSampleIndex++)
105       Объявляет — const UAnimSequence* CurSequence = BlendSamples[CurSampleIndex].Animation;
106       Объявляет — const EAnimAssetLoopMode LoopMode = SharedData->GetLoopMode(Binding);
107       Объявляет — const float StartPosition = SharedData->GetStartPosition(Binding);
109       Объявляет — FUAFGraphFactoryAsset_Animation Asset(CurSequence);
111       Объявляет — FAnimNextFactoryParams FactoryParams = FAnimGraphFactory::GetDefaultParamsForAsset(Asset);
112       Вызывает FactoryParams.AddInitializeTask([SharedData, InstanceData, CurSequence, CurSampleIndex, StartPosition, LoopMode](const FInstanceTaskContext& InContext) { InContext.AccessVariablesStruct<FSequencePlayerData>([SharedData, InstanceData, CurSequence, CurSampleIndex, StartPosition, LoopMode](FSequencePlayerData& InSequencePlayerData) { InSequencePlayerData.AnimSequence = CurSequence; // Assume start position is normalized. const TArray<FBlendSample>& BlendSamples = InstanceData->BlendSpace->GetBlendSamples(); InSequencePlayerData.StartPosition = StartPosition * BlendSamples[CurSampleIndex].GetSamplePlayLength(); // Blendspace has authority over loopness, since non-looping and looping assets can't sync together. InSequencePlayerData.LoopMode = [&InstanceData, LoopMode]() { switch (LoopMode) { case EAnimAssetLoopMode::Auto: return InstanceData->BlendSpace->bLoop ? EAnimAssetLoopMode::ForceLoop : EAnimAssetLoopMode::ForceNonLoop; case EAnimAssetLoopMode::ForceLoop: case EAnimAssetLoopMode::ForceNonLoop: default: return LoopMode; } }(); }); })
137       Объявляет — const UUAFAnimGraph* AnimationGraph = IGraphFactory::GetOrBuildGraph(Context, Binding, Asset, FactoryParams);
138       Если (AnimationGraph != nullptr)
140         Объявляет — FSampleGraphState& TargetGraphState = InstanceData->SampleGraphs[CurSampleIndex];
142         Объявляет — const FName EntryPoint = NAME_None;
143         Объявляет — FAnimNextGraphInstance& Owner = Binding.GetTraitPtr().GetNodeInstance()->GetOwner();
144         Записывает в TargetGraphState.Instance значение AnimationGraph->AllocateInstance( { .SystemReference = Owner.GetModuleInstance()->GetReference(), .ParentGraphInstance = Owner.AsShared(), .EntryPoint = EntryPoint, }, MoveTemp(FactoryParams))
151         Если (TargetGraphState.Instance.IsValid())
153           Записывает в TargetGraphState.ChildPtr значение TargetGraphState.Instance->GetGraphRootPtr()
```

<a id="sym-344167"></a>

## UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant::__anon5a0027010102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 113 · function

```
UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant::__anon5a0027010102(const FInstanceTaskContext& InContext)
```

Лямбда AST · строки 113–135

```
112 Захват лямбды — [SharedData, InstanceData, CurSequence, CurSampleIndex, StartPosition, LoopMode]
114 Вызывает InContext.AccessVariablesStruct<FSequencePlayerData>([SharedData, InstanceData, CurSequence, CurSampleIndex, StartPosition, LoopMode](FSequencePlayerData& InSequencePlayerData) { InSequencePlayerData.AnimSequence = CurSequence; // Assume start position is normalized. const TArray<FBlendSample>& BlendSamples = InstanceData->BlendSpace->GetBlendSamples(); InSequencePlayerData.StartPosition = StartPosition * BlendSamples[CurSampleIndex].GetSamplePlayLength(); // Blendspace has authority over loopness, since non-looping and looping assets can't sync together. InSequencePlayerData.LoopMode = [&InstanceData, LoopMode]() { switch (LoopMode) { case EAnimAssetLoopMode::Auto: return InstanceData->BlendSpace->bLoop ? EAnimAssetLoopMode::ForceLoop : EAnimAssetLoopMode::ForceNonLoop; case EAnimAssetLoopMode::ForceLoop: case EAnimAssetLoopMode::ForceNonLoop: default: return LoopMode; } }(); })
```

<a id="sym-344168"></a>

## UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant::__anon5a0027010102::__anon5a0027010202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 115 · function

```
UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant::__anon5a0027010102::__anon5a0027010202(FSequencePlayerData& InSequencePlayerData)
```

Лямбда AST · строки 115–134

```
114 Захват лямбды — [SharedData, InstanceData, CurSequence, CurSampleIndex, StartPosition, LoopMode]
116 Записывает в InSequencePlayerData.AnimSequence значение CurSequence
119 Объявляет — const TArray<FBlendSample>& BlendSamples = InstanceData->BlendSpace->GetBlendSamples();
120 Записывает в InSequencePlayerData.StartPosition значение StartPosition * BlendSamples[CurSampleIndex].GetSamplePlayLength()
122 Записывает в InSequencePlayerData.LoopMode значение [&InstanceData, LoopMode]() { switch (LoopMode) { case EAnimAssetLoopMode::Auto: return InstanceData->BlendSpace->bLoop ? EAnimAssetLoopMode::ForceLoop : EAnimAssetLoopMode::ForceNonLoop; case EAnimAssetLoopMode::ForceLoop: case EAnimAssetLoopMode::ForceNonLoop: default: return LoopMode; } }()
```

<a id="sym-344169"></a>

## UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant::__anon5a0027010102::__anon5a0027010202::__anon5a0027010302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 123 · function

```
UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant::__anon5a0027010102::__anon5a0027010202::__anon5a0027010302()
```

Лямбда AST · строки 123–133

```
122 Захват лямбды — [&InstanceData, LoopMode]
124 Выбор ветви — switch (LoopMode)
126   Ветка EAnimAssetLoopMode::Auto
127     Возвращает InstanceData->BlendSpace->bLoop ? EAnimAssetLoopMode::ForceLoop : EAnimAssetLoopMode::ForceNonLoop
128   Ветка EAnimAssetLoopMode::ForceLoop
129   Ветка EAnimAssetLoopMode::ForceNonLoop
130   Ветка default
131     Возвращает LoopMode
```

<a id="sym-344170"></a>

## UE::UAF::FBlendSpacePlayerTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 161 · function

```
uint32 UE::UAF::FBlendSpacePlayerTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 161–166

```
163 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
164 Возвращает InstanceData->NumChildren
```

<a id="sym-344171"></a>

## UE::UAF::FBlendSpacePlayerTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 168 · function

```
void UE::UAF::FBlendSpacePlayerTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 168–182

```
170 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
171 Если (InstanceData->NumChildren > 0)
173   Перебор — for (const FSampleGraphState& SampleState : InstanceData->SampleGraphs)
175     Если (SampleState.bSampledThisFrame)
177       Вызывает Children.Add(SampleState.ChildPtr)
181 Вызывает check(Children.Num() == InstanceData->NumChildren)
```

<a id="sym-344172"></a>

## UE::UAF::FBlendSpacePlayerTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 184 · function

```
void UE::UAF::FBlendSpacePlayerTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 184–213

```
186 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
188 Если (InstanceData->NumChildren == 0)
190   Завершает вызов без значения
193 Перебор — for (const FSampleGraphState& SampleState : InstanceData->SampleGraphs)
195   Если (SampleState.bSampledThisFrame)
197     Объявляет — const bool bGraphHasNeverUpdated = SampleState.Instance.IsValid() && !SampleState.Instance->HasUpdated();
198     Объявляет — const bool bNewlyRelevant = (SampleState.bSampledThisFrame && !SampleState.bSampledLastFrame) || bGraphHasNeverUpdated;
200     Объявляет — const FTraitUpdateState SampleTraitState = TraitState .WithDeltaTime(SampleState.DeltaTime) .WithWeight(SampleState.Weight) .AsNewlyRelevant(bNewlyRelevant);
205     Вызывает TraversalQueue.Push(SampleState.ChildPtr, SampleTraitState)
207     Если (SampleState.Instance.IsValid())
209       Вызывает SampleState.Instance->MarkAsUpdated()
```

<a id="sym-344173"></a>

## UE::UAF::FBlendSpacePlayerTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 215 · function

```
float UE::UAF::FBlendSpacePlayerTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

AST · строки 215–234

```
217 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
218 Если (ChildIndex < InstanceData->NumChildren)
220   Объявляет — int CurChildIndex = 0;
221   Перебор — for (const FSampleGraphState& SampleState : InstanceData->SampleGraphs)
223     Если (SampleState.bSampledThisFrame)
225       Если (ChildIndex == CurChildIndex)
227         Возвращает SampleState.Weight
229       Операция — CurChildIndex++
233 Возвращает -1.0f
```

<a id="sym-344174"></a>

## UE::UAF::FBlendSpacePlayerTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 236 · function

```
void UE::UAF::FBlendSpacePlayerTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 236–286

```
238 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
240 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
241 Вызывает check(SharedData)
243 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
244 Вызывает check(InstanceData)
246 Объявляет — const float DeltaTime = TraitState.GetDeltaTime();
249 Объявляет — FVector BlendParameters(SharedData->GetXAxisSamplePoint(Binding), SharedData->GetYAxisSamplePoint(Binding), 0.0f);
250 Перебор — for (FSampleGraphState& SampleState : InstanceData->SampleGraphs)
252   Записывает в SampleState.bSampledLastFrame значение SampleState.bSampledThisFrame
253   Записывает в SampleState.bSampledThisFrame значение false
256 Записывает в InstanceData->NumChildren значение 0
258 Если (const UBlendSpace* BlendSpacePtr = InstanceData->BlendSpace.Get())
260   Если (BlendSpacePtr != nullptr && BlendSpacePtr->GetSkeleton() != nullptr)
262     Объявляет — const FVector FilteredBlendParams = BlendSpacePtr->FilterInput(&InstanceData->BlendFilter, BlendParameters, DeltaTime);
263     Если (BlendSpacePtr->UpdateBlendSamples(FilteredBlendParams, DeltaTime, InstanceData->BlendSamplesData, InstanceData->CachedTriangulationIndex))
265       Объявляет — const float BlendSpacePlayRate = SharedData->GetPlayRate(Binding);
266       Объявляет — const float AxisScaleFactor = BlendSpacePtr->ComputeAxisScaleFactor(BlendParameters, FilteredBlendParams);
268       Объявляет — const float BlendSpaceDeltaTime = DeltaTime * BlendSpacePlayRate * AxisScaleFactor;
271       Перебор — for (const FBlendSampleData& CurSample : InstanceData->BlendSamplesData)
273         Если (CurSample.SampleDataIndex < InstanceData->SampleGraphs.Num())
275           Объявляет — FSampleGraphState& SampleState = InstanceData->SampleGraphs[CurSample.SampleDataIndex];
276           Записывает в SampleState.Weight значение CurSample.TotalWeight
277           Записывает в SampleState.DeltaTime значение BlendSpaceDeltaTime * CurSample.SamplePlayRate
278           Записывает в SampleState.bSampledThisFrame значение true
280           Операция — InstanceData->NumChildren++
```

<a id="sym-344175"></a>

## UE::UAF::FBlendSpacePlayerTrait::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 288 · function

```
bool UE::UAF::FBlendSpacePlayerTrait::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

AST · строки 288–318

```
290 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
292 Если (InstanceData->NumChildren > 0)
294   Объявляет — int32 HighestWeightIndex = 0;
295   Объявляет — float HighestWeight = 0.0f;
297   Перебор — for (const FBlendSampleData& CurSample : InstanceData->BlendSamplesData)
299     Если (CurSample.SampleDataIndex < InstanceData->SampleGraphs.Num() && CurSample.TotalWeight > HighestWeight)
301       Записывает в HighestWeight значение CurSample.TotalWeight
302       Записывает в HighestWeightIndex значение CurSample.SampleDataIndex
305   Если (HighestWeightIndex < InstanceData->SampleGraphs.Num())
307     Объявляет — const FSampleGraphState& SampleState = InstanceData->SampleGraphs[HighestWeightIndex];
308     Объявляет — FTraitStackBinding ChildTraitStack;
309     Вызывает ensure(Context.GetStack(SampleState.ChildPtr, ChildTraitStack))
310     Объявляет — UE::UAF::TTraitBinding<UE::UAF::ITimeline> Timeline;
311     Если (ChildTraitStack.GetInterface<UE::UAF::ITimeline>(Timeline))
313       Возвращает Timeline.GetState(Context, OutTimelineState)
317 Возвращает false
```

<a id="sym-344176"></a>

## UE::UAF::FBlendSpacePlayerTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.cpp, строка 320 · function

```
void UE::UAF::FBlendSpacePlayerTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 320–335

```
322 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
324 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
326 Вызывает Collector.AddReferencedObject(InstanceData->BlendSpace)
328 Перебор — for (FBlendSpacePlayerTrait::FSampleGraphState& GraphState : InstanceData->SampleGraphs)
330   Если (FAnimNextGraphInstance* ImplPtr = GraphState.Instance.Get())
332     Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), ImplPtr)
```

<a id="sym-344177"></a>

## UE::UAF::FBlendSpacePlayerTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.h, строка 72 · prototype

```
void UE::UAF::FBlendSpacePlayerTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344178"></a>

## UE::UAF::FBlendSpacePlayerTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.h, строка 75 · prototype

```
uint32 UE::UAF::FBlendSpacePlayerTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344170)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344179"></a>

## UE::UAF::FBlendSpacePlayerTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.h, строка 76 · prototype

```
void UE::UAF::FBlendSpacePlayerTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344171)

<a id="sym-344180"></a>

## UE::UAF::FBlendSpacePlayerTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.h, строка 79 · prototype

```
float UE::UAF::FBlendSpacePlayerTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344173)

Комментарий исходника

```
IContinuousBlend impl
```

<a id="sym-344181"></a>

## UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.h, строка 82 · prototype

```
void UE::UAF::FBlendSpacePlayerTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344166)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344182"></a>

## UE::UAF::FBlendSpacePlayerTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.h, строка 83 · prototype

```
void UE::UAF::FBlendSpacePlayerTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344174)

<a id="sym-344183"></a>

## UE::UAF::FBlendSpacePlayerTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.h, строка 86 · prototype

```
void UE::UAF::FBlendSpacePlayerTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344172)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-344184"></a>

## UE::UAF::FBlendSpacePlayerTrait::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.h, строка 89 · prototype

```
bool UE::UAF::FBlendSpacePlayerTrait::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344175)

Комментарий исходника

```
ITimeline impl
```

<a id="sym-344185"></a>

## UE::UAF::FBlendSpacePlayerTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendSpacePlayer.h, строка 92 · prototype

```
void UE::UAF::FBlendSpacePlayerTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344176)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-344186"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 23 · function

```
FBlendStackCoreTrait UE::UAF::AUTO_REGISTER_ANIM_TRAIT(FBlendStackTrait)
```

Границы Ctags · строки 23–69

```
65 Записывает в Request значение MoveTemp(GraphRequest)
66 Записывает в Lifetime значение 0.0f
67 Записывает в State значение FBlendStackCoreTrait::EGraphState::Active
68 Записывает в bNewlyCreated значение true
```

<a id="sym-344187"></a>

## UE::UAF::FBlendStackCoreTrait::FGraphState::Terminate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 71 · function

```
void UE::UAF::FBlendStackCoreTrait::FGraphState::Terminate()
```

Границы Ctags · строки 71–78

```
73 Вызывает Instance.Reset()
74 Вызывает ChildPtr.Reset()
75 Записывает в Lifetime значение 0.0f
76 Записывает в bNewlyCreated значение false
77 Записывает в State значение FBlendStackCoreTrait::EGraphState::Inactive
```

<a id="sym-344188"></a>

## UE::UAF::FBlendStackCoreTrait::FindFreeGraphIndexOrAdd

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 80 · function

```
int32 UE::UAF::FBlendStackCoreTrait::FindFreeGraphIndexOrAdd(FInstanceData & InstanceData)
```

AST · строки 80–95

```
83 Объявляет — const int32 NumGraphs = InstanceData.ChildGraphs.Num();
84 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumGraphs; ++ChildIndex)
86   Если (InstanceData.ChildGraphs[ChildIndex].State == FBlendStackCoreTrait::EGraphState::Inactive)
89     Возвращает ChildIndex
94 Возвращает InstanceData.ChildGraphs.AddDefaulted()
```

<a id="sym-344189"></a>

## UE::UAF::FBlendStackCoreTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 97 · function

```
void UE::UAF::FBlendStackCoreTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 97–107

```
99 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
101 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
102 Перебор — for (FGraphState& ChildGraph : InstanceData->ChildGraphs)
105   Обновляет ChildGraph.Lifetime операцией += с TraitState.GetDeltaTime()
```

<a id="sym-344190"></a>

## UE::UAF::FBlendStackCoreTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 109 · function

```
uint32 UE::UAF::FBlendStackCoreTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 109–113

```
111 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
112 Возвращает InstanceData->ChildGraphs.Num()
```

<a id="sym-344191"></a>

## UE::UAF::FBlendStackCoreTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 115 · function

```
void UE::UAF::FBlendStackCoreTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 115–124

```
117 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
119 Перебор — for (const FBlendStackTrait::FGraphState& ChildGraph : InstanceData->ChildGraphs)
122   Вызывает Children.Add(ChildGraph.GetChildPtr())
```

<a id="sym-344192"></a>

## UE::UAF::FBlendStackCoreTrait::GetStackForwardingChild

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 126 · function

```
FWeakTraitPtr UE::UAF::FBlendStackCoreTrait::GetStackForwardingChild(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 126–137

```
128 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
130 Объявляет — const int32 CurrentlyActiveGraphIndex = InstanceData->CurrentlyActiveGraphIndex;
131 Если (CurrentlyActiveGraphIndex != INDEX_NONE)
133   Возвращает InstanceData->ChildGraphs[CurrentlyActiveGraphIndex].GetChildPtr()
136 Возвращает FWeakTraitPtr()
```

<a id="sym-344193"></a>

## UE::UAF::FBlendStackCoreTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 139 · function

```
void UE::UAF::FBlendStackCoreTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 139–167

```
141 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
142 Объявляет — const int32 NumGraphs = InstanceData->ChildGraphs.Num();
144 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
145 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
147 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumGraphs; ++ChildIndex)
149   Объявляет — FGraphState& Graph = InstanceData->ChildGraphs[ChildIndex];
150   Объявляет — const float BlendWeight = DiscreteBlendTrait.GetBlendWeight(Context, ChildIndex);
151   Объявляет — const bool bGraphHasNeverUpdated = Graph.Instance.IsValid() && !Graph.Instance->HasUpdated();
154   Объявляет — FTraitUpdateState ChildGraphTraitState = TraitState .WithWeight(BlendWeight) .AsBlendingOut(ChildIndex != InstanceData->CurrentlyActiveGraphIndex) .AsNewlyRelevant(Graph.bNewlyCreated || bGraphHasNeverUpdated);
158   Записывает в Graph.bNewlyCreated значение false
160   Если (Graph.Instance.IsValid())
162     Вызывает Graph.Instance->MarkAsUpdated()
165   Вызывает TraversalQueue.Push(InstanceData->ChildGraphs[ChildIndex].GetChildPtr(), ChildGraphTraitState)
```

<a id="sym-344194"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 169 · function

```
float UE::UAF::FBlendStackCoreTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 169–186

```
171 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
173 Если (ChildIndex == InstanceData->CurrentlyActiveGraphIndex)
175   Возвращает 1.0f
177 Иначе
177   Если (InstanceData->ChildGraphs.IsValidIndex(ChildIndex))
179     Возвращает 0.0f
181   Иначе
184     Возвращает -1.0f
```

<a id="sym-344195"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 188 · function

```
int32 UE::UAF::FBlendStackCoreTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

AST · строки 188–192

```
190 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
191 Возвращает InstanceData->CurrentlyActiveGraphIndex
```

<a id="sym-344196"></a>

## UE::UAF::FBlendStackCoreTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 194 · function

```
void UE::UAF::FBlendStackCoreTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

AST · строки 194–204

```
196 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
197 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
200 Вызывает DiscreteBlendTrait.OnBlendInitiated(Context, NewChildIndex)
203 Вызывает DiscreteBlendTrait.OnBlendTerminated(Context, OldChildIndex)
```

<a id="sym-344197"></a>

## UE::UAF::FBlendStackCoreTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 206 · function

```
void UE::UAF::FBlendStackCoreTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 206–237

```
208 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
209 Если (InstanceData->ChildGraphs.IsValidIndex(ChildIndex))
211   Объявляет — FGraphState& Graph = InstanceData->ChildGraphs[ChildIndex];
213   Выбор ветви — switch(Graph.Request.Type)
215     Ветка EGraphRequestType::Owned
217       Объявляет — FAnimNextGraphInstance& Owner = Binding.GetTraitPtr().GetNodeInstance()->GetOwner();
218       Записывает в Graph.Instance значение Graph.Request.AnimationGraph->AllocateInstance( { .SystemReference = Owner.GetModuleInstance()->GetReference(), .ParentGraphInstance = Owner.AsShared(), }, MoveTemp(Graph.Request.FactoryParams))
224       Если (Graph.Request.FactoryObject)
226         Вызывает Graph.Instance->SetDebugName(Graph.Request.FactoryObject->GetFName())
228       Выходит из ближайшего цикла или switch — break;
230     Ветка EGraphRequestType::Child
232       Вызывает Graph.SetChildPtr(Graph.Request.ChildPtr)
233       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-344198"></a>

## UE::UAF::FBlendStackCoreTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 239 · function

```
void UE::UAF::FBlendStackCoreTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 239–253

```
241 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
242 Если (InstanceData->ChildGraphs.IsValidIndex(ChildIndex))
246   Вызывает check(InstanceData->CurrentlyActiveGraphIndex != ChildIndex)
248   Объявляет — FGraphState& Graph = InstanceData->ChildGraphs[ChildIndex];
251   Вызывает Graph.Terminate()
```

<a id="sym-344199"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 255 · function

```
float UE::UAF::FBlendStackCoreTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<IInertializerBlend> & Binding,int32 ChildIndex) const
```

AST · строки 255–276

```
257 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
258 Если (InstanceData->ChildGraphs.IsValidIndex(ChildIndex))
260   Объявляет — const FGraphState& Graph = InstanceData->ChildGraphs[ChildIndex];
261   Если (Graph.Request.BlendMode == EBlendMode::Inertialization)
263     Возвращает Graph.Request.BlendArgs.BlendTime
265   Иначе
268     Возвращает 0.0f
271 Иначе
274   Возвращает 0.0f
```

<a id="sym-344200"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 278 · function

```
float UE::UAF::FBlendStackCoreTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 278–299

```
280 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
281 Если (InstanceData->ChildGraphs.IsValidIndex(ChildIndex))
283   Объявляет — const FGraphState& Graph = InstanceData->ChildGraphs[ChildIndex];
284   Если (Graph.Request.BlendMode == EBlendMode::Standard)
286     Возвращает Graph.Request.BlendArgs.BlendTime
288   Иначе
291     Возвращает 0.0f
294 Иначе
297   Возвращает 0.0f
```

<a id="sym-344201"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 301 · function

```
EAlphaBlendOption UE::UAF::FBlendStackCoreTrait::GetBlendType(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 301–314

```
303 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
304 Если (InstanceData->ChildGraphs.IsValidIndex(ChildIndex))
306   Объявляет — const FGraphState& Graph = InstanceData->ChildGraphs[ChildIndex];
307   Возвращает Graph.Request.BlendArgs.BlendOption
309 Иначе
312   Возвращает EAlphaBlendOption::Linear
```

<a id="sym-344202"></a>

## UE::UAF::FBlendStackCoreTrait::GetCustomBlendCurve

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 316 · function

```
UCurveFloat * UE::UAF::FBlendStackCoreTrait::GetCustomBlendCurve(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 316–329

```
318 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
319 Если (InstanceData->ChildGraphs.IsValidIndex(ChildIndex))
321   Объявляет — const FGraphState& Graph = InstanceData->ChildGraphs[ChildIndex];
322   Возвращает Graph.Request.BlendArgs.CustomCurve
324 Иначе
327   Возвращает nullptr
```

<a id="sym-344203"></a>

## UE::UAF::FBlendStackCoreTrait::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 331 · function

```
bool UE::UAF::FBlendStackCoreTrait::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

AST · строки 331–356

```
333 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
334 Объявляет — const int32 CurrentlyActiveGraphIndex = InstanceData->CurrentlyActiveGraphIndex;
335 Если (CurrentlyActiveGraphIndex != INDEX_NONE)
337   Объявляет — const FBlendStackCoreTrait::FGraphState& ActiveGraph = InstanceData->ChildGraphs[CurrentlyActiveGraphIndex];
339   Объявляет — FTraitStackBinding ChildTraitStack;
340   Вызывает ensure(Context.GetStack(ActiveGraph.GetChildPtr(), ChildTraitStack))
342   Объявляет — TTraitBinding<ITimeline> Timeline;
343   Объявляет — FTraitStackBinding StackBinding;
344   Если (IHierarchy::GetForwardedStackInterface<ITimeline>(Context, ChildTraitStack, StackBinding, Timeline))
346     Возвращает Timeline.GetState(Context, OutTimelineState)
348   Иначе
350     Записывает в OutTimelineState значение FTimelineState(ActiveGraph.Lifetime, std::numeric_limits<float>::infinity(), 1.0f, false)
351     Возвращает true
355 Возвращает false
```

<a id="sym-344204"></a>

## UE::UAF::FBlendStackCoreTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 358 · function

```
void UE::UAF::FBlendStackCoreTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 358–374

```
360 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
362 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
364 Перебор — for (FBlendStackCoreTrait::FGraphState& Graph : InstanceData->ChildGraphs)
366   Вызывает Collector.AddReferencedObject(Graph.Request.AnimationGraph)
369   Если (FAnimNextGraphInstance* ImplPtr = Graph.Instance.Get())
371     Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), ImplPtr)
```

<a id="sym-344205"></a>

## UE::UAF::FBlendStackCoreTrait::PushGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 376 · function

```
int32 UE::UAF::FBlendStackCoreTrait::PushGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,IBlendStack::FGraphRequest && GraphRequest) const
```

AST · строки 376–415

```
381 Выбор ветви — switch(GraphRequest.Type)
383   Ветка EGraphRequestType::Owned
385     Если (GraphRequest.AnimationGraph == nullptr)
387       Возвращает INDEX_NONE
389     Выходит из ближайшего цикла или switch — break;
391   Ветка EGraphRequestType::Child
393     Если (!GraphRequest.ChildPtr.IsValid())
395       Возвращает INDEX_NONE
397     Выходит из ближайшего цикла или switch — break;
401 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
403 Объявляет — const int32 OldChildIndex = InstanceData->CurrentlyActiveGraphIndex;
404 Объявляет — const int32 NewChildIndex = FBlendStackCoreTrait::FindFreeGraphIndexOrAdd(*InstanceData);
405 Объявляет — FBlendStackCoreTrait::FGraphState& Graph = InstanceData->ChildGraphs[NewChildIndex];
406 Вызывает Graph.Initialize(MoveTemp(GraphRequest))
408 Записывает в InstanceData->CurrentlyActiveGraphIndex значение NewChildIndex
410 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
411 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
412 Вызывает DiscreteBlendTrait.OnBlendTransition(Context, OldChildIndex, NewChildIndex)
414 Возвращает NewChildIndex
```

<a id="sym-344206"></a>

## UE::UAF::FBlendStackCoreTrait::GetActiveGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 417 · function

```
int32 UE::UAF::FBlendStackCoreTrait::GetActiveGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,IBlendStack::FGraphRequestPtr & OutGraphRequest) const
```

AST · строки 417–429

```
419 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
420 Объявляет — const int32 CurrentlyActiveGraphIndex = InstanceData->CurrentlyActiveGraphIndex;
421 Если (CurrentlyActiveGraphIndex != INDEX_NONE)
423   Объявляет — FGraphState& GraphState = InstanceData->ChildGraphs[CurrentlyActiveGraphIndex];
424   Записывает в OutGraphRequest значение &GraphState.Request
425   Возвращает CurrentlyActiveGraphIndex
428 Возвращает INDEX_NONE
```

<a id="sym-344207"></a>

## UE::UAF::FBlendStackCoreTrait::GetActiveGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 431 · function

```
int32 UE::UAF::FBlendStackCoreTrait::GetActiveGraphInstance(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,FAnimNextGraphInstance * & OutGraphInstance) const
```

AST · строки 431–444

```
434 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
435 Объявляет — const int32 CurrentlyActiveGraphIndex = InstanceData->CurrentlyActiveGraphIndex;
436 Если (CurrentlyActiveGraphIndex != INDEX_NONE)
438   Объявляет — FGraphState& GraphState = InstanceData->ChildGraphs[CurrentlyActiveGraphIndex];
439   Записывает в OutGraphInstance значение GraphState.Instance.Get()
440   Возвращает CurrentlyActiveGraphIndex
442 Записывает в OutGraphInstance значение nullptr
443 Возвращает INDEX_NONE
```

<a id="sym-344208"></a>

## UE::UAF::FBlendStackCoreTrait::GetGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 446 · function

```
IBlendStack::FGraphRequestPtr UE::UAF::FBlendStackCoreTrait::GetGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,int32 InChildIndex) const
```

AST · строки 446–455

```
448 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
449 Если (!InstanceData->ChildGraphs.IsValidIndex(InChildIndex))
451   Возвращает nullptr
454 Возвращает &InstanceData->ChildGraphs[InChildIndex].Request
```

<a id="sym-344209"></a>

## UE::UAF::FBlendStackCoreTrait::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 457 · function

```
FAnimNextGraphInstance * UE::UAF::FBlendStackCoreTrait::GetGraphInstance(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,int32 InChildIndex) const
```

AST · строки 457–466

```
459 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
460 Если (!InstanceData->ChildGraphs.IsValidIndex(InChildIndex))
462   Возвращает nullptr
465 Возвращает InstanceData->ChildGraphs[InChildIndex].Instance.Get()
```

<a id="sym-344210"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendProfile

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 468 · function

```
const UUAFBlendProfile * UE::UAF::FBlendStackCoreTrait::GetBlendProfile(FExecutionContext & Context,const TTraitBinding<ISmoothBlendPerBone> & Binding,int32 ChildIndex) const
```

AST · строки 468–481

```
470 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
471 Если (InstanceData->ChildGraphs.IsValidIndex(ChildIndex))
473   Объявляет — const FGraphState& Graph = InstanceData->ChildGraphs[ChildIndex];
474   Возвращает Graph.Request.BlendProfile
476 Иначе
479   Возвращает nullptr
```

<a id="sym-344211"></a>

## UE::UAF::FBlendStackTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 483 · function

```
void UE::UAF::FBlendStackTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 483–515

```
485 Вызывает FBlendStackCoreTrait::PreUpdate(Context, Binding, TraitState)
487 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
488 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
490 Объявляет — const UObject* DesiredObject = SharedData->GetObject(Binding);
491 Если (DesiredObject != nullptr)
493   Объявляет — FAnimNextFactoryParams FactoryParams;
494   Объявляет — const UUAFAnimGraph* AnimationGraph = IGraphFactory::GetOrBuildGraph(Context, Binding, DesiredObject, FactoryParams);
495   Если (AnimationGraph != nullptr)
497     Объявляет — const int32 CurrentlyActiveGraphIndex = InstanceData->CurrentlyActiveGraphIndex;
498     Объявляет — const bool bForceBlend = SharedData->GetbForceBlend(Binding);
499     Объявляет — const bool bIsEmpty = CurrentlyActiveGraphIndex == INDEX_NONE;
500     Если (bForceBlend || bIsEmpty || (DesiredObject != InstanceData->ChildGraphs[CurrentlyActiveGraphIndex].Request.FactoryObject))
502       Объявляет — TTraitBinding<IBlendStack> BlendStackTrait;
503       Вызывает Binding.GetStackInterface(BlendStackTrait)
505       Объявляет — IBlendStack::FGraphRequest GraphRequest;
506       Записывает в GraphRequest.FactoryObject значение DesiredObject
507       Записывает в GraphRequest.AnimationGraph значение AnimationGraph
508       Записывает в GraphRequest.BlendArgs.BlendTime значение SharedData->GetBlendTime(Binding)
509       Записывает в GraphRequest.FactoryParams значение MoveTemp(FactoryParams)
511       Вызывает BlendStackTrait.PushGraph(Context, MoveTemp(GraphRequest))
```

<a id="sym-344212"></a>

## UE::UAF::FBlendStackRequesterTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 517 · function

```
void UE::UAF::FBlendStackRequesterTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 517–548

```
519 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
521 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
523 Объявляет — const UObject* DesiredObject = SharedData->GetObject(Binding);
524 Если (DesiredObject != nullptr)
526   Объявляет — FAnimNextFactoryParams FactoryParams;
527   Объявляет — const UUAFAnimGraph* AnimationGraph = IGraphFactory::GetOrBuildGraph(Context, Binding, DesiredObject, FactoryParams);
528   Если (AnimationGraph != nullptr)
530     Объявляет — TTraitBinding<IBlendStack> BlendStackTrait;
531     Вызывает Binding.GetStackInterface(BlendStackTrait)
533     Объявляет — IBlendStack::FGraphRequestPtr ActiveGraphRequest;
534     Вызывает BlendStackTrait.GetActiveGraph(Context, ActiveGraphRequest)
535     Объявляет — const bool bForceBlend = SharedData->GetbForceBlend(Binding);
536     Если (bForceBlend || !ActiveGraphRequest || (DesiredObject != ActiveGraphRequest->FactoryObject))
538       Объявляет — IBlendStack::FGraphRequest GraphRequest;
539       Записывает в GraphRequest.FactoryObject значение DesiredObject
540       Записывает в GraphRequest.AnimationGraph значение AnimationGraph
541       Записывает в GraphRequest.BlendArgs.BlendTime значение SharedData->GetBlendTime(Binding)
542       Записывает в GraphRequest.FactoryParams значение MoveTemp(FactoryParams)
544       Вызывает BlendStackTrait.PushGraph(Context, MoveTemp(GraphRequest))
```

<a id="sym-344213"></a>

## UE::UAF::FBlendStackRequesterTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendStackTrait.cpp, строка 550 · function

```
void UE::UAF::FBlendStackRequesterTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 550–558

```
552 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
554 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
556 Объявляет — TObjectPtr<const UObject> Object = SharedData->GetObject(Binding);
557 Вызывает Collector.AddReferencedObject(Object)
```

<a id="sym-344214"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.cpp, строка 21 · function

```
FBlendTwoWayTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FBlendTwoWayTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 21–42

```
26 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
28 Если (InstanceData->ChildA.IsValid() && InstanceData->ChildB.IsValid())
32   Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
33   Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
35   Объявляет — const float BlendWeight = ContinuousBlendTrait.GetBlendWeight(Context, 1);
36   Вызывает Context.AppendTask(FAnimNextBlendTwoKeyframesTask::Make(BlendWeight))
38 Иначе
```

<a id="sym-344215"></a>

## UE::UAF::FBlendTwoWayTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.cpp, строка 44 · function

```
void UE::UAF::FBlendTwoWayTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 44–106

```
46 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
47 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
49 Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
50 Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
52 Объявляет — const bool bAlwaysUpdateChildren = SharedData->GetbAlwaysUpdateChildren(Binding);
53 Объявляет — const bool bResetChildOnActivation = SharedData->GetbResetChildOnActivation(Binding);
55 Объявляет — const float BlendWeightB = ContinuousBlendTrait.GetBlendWeight(Context, 1);
57 Объявляет — const bool bIsChildARelevant = !FAnimWeight::IsFullWeight(BlendWeightB);
58 Объявляет — const bool bIsChildBRelevant = FAnimWeight::IsRelevant(BlendWeightB);
60 Объявляет — const bool bIsChildANeeded = bAlwaysUpdateChildren || bIsChildARelevant;
61 Объявляет — const bool bIsChildBNeeded = bAlwaysUpdateChildren || bIsChildBRelevant;
63 Записывает в InstanceData->bIsChildANewlyRelevant значение false
64 Записывает в InstanceData->bIsChildBNewlyRelevant значение false
66 Если (bIsChildANeeded)
68   Если (!InstanceData->ChildA.IsValid())
71     Записывает в InstanceData->ChildA значение Context.AllocateNodeInstance(Binding, SharedData->ChildA)
72     Записывает в InstanceData->bIsChildANewlyRelevant значение true
74   Иначе
74     Если (bResetChildOnActivation && bIsChildARelevant && !InstanceData->bWasChildARelevant)
76       Записывает в InstanceData->bIsChildANewlyRelevant значение true
79 Иначе
82   Вызывает InstanceData->ChildA.Reset()
85 Если (bIsChildBNeeded)
87   Если (!InstanceData->ChildB.IsValid())
90     Записывает в InstanceData->ChildB значение Context.AllocateNodeInstance(Binding, SharedData->ChildB)
91     Записывает в InstanceData->bIsChildBNewlyRelevant значение true
93   Иначе
93     Если (bResetChildOnActivation && bIsChildBRelevant && !InstanceData->bWasChildBRelevant)
95       Записывает в InstanceData->bIsChildBNewlyRelevant значение true
98 Иначе
101   Вызывает InstanceData->ChildB.Reset()
104 Записывает в InstanceData->bWasChildARelevant значение bIsChildARelevant
105 Записывает в InstanceData->bWasChildBRelevant значение bIsChildBRelevant
```

<a id="sym-344216"></a>

## UE::UAF::FBlendTwoWayTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.cpp, строка 108 · function

```
void UE::UAF::FBlendTwoWayTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 108–126

```
110 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
112 Объявляет — TTraitBinding<IContinuousBlend> ContinuousBlendTrait;
113 Вызывает Binding.GetStackInterface(ContinuousBlendTrait)
115 Объявляет — const float BlendWeightB = ContinuousBlendTrait.GetBlendWeight(Context, 1);
116 Если (InstanceData->ChildA.IsValid())
118   Объявляет — const float BlendWeightA = 1.0f - BlendWeightB;
119   Вызывает TraversalQueue.Push(InstanceData->ChildA, TraitState.WithWeight(BlendWeightA).AsNewlyRelevant(InstanceData->bIsChildANewlyRelevant))
122 Если (InstanceData->ChildB.IsValid())
124   Вызывает TraversalQueue.Push(InstanceData->ChildB, TraitState.WithWeight(BlendWeightB).AsNewlyRelevant(InstanceData->bIsChildBNewlyRelevant))
```

<a id="sym-344217"></a>

## UE::UAF::FBlendTwoWayTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.cpp, строка 128 · function

```
uint32 UE::UAF::FBlendTwoWayTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 128–131

```
130 Возвращает 2
```

<a id="sym-344218"></a>

## UE::UAF::FBlendTwoWayTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.cpp, строка 133 · function

```
void UE::UAF::FBlendTwoWayTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 133–140

```
135 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
138 Вызывает Children.Add(InstanceData->ChildA)
139 Вызывает Children.Add(InstanceData->ChildB)
```

<a id="sym-344219"></a>

## UE::UAF::FBlendTwoWayTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.cpp, строка 142 · function

```
float UE::UAF::FBlendTwoWayTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

AST · строки 142–162

```
144 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
146 Объявляет — const float BlendWeight = SharedData->GetBlendWeight(Binding);
147 Объявляет — const float ClampedWeight = FMath::Clamp(BlendWeight, 0.0f, 1.0f);
149 Если (ChildIndex == 0)
151   Возвращает 1.0f - ClampedWeight
153 Иначе
153   Если (ChildIndex == 1)
155     Возвращает ClampedWeight
157   Иначе
160     Возвращает -1.0f
```

<a id="sym-344220"></a>

## UE::UAF::FBlendTwoWayTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.h, строка 40 · prototype

```
void UE::UAF::FBlendTwoWayTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344221"></a>

## UE::UAF::FBlendTwoWayTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.h, строка 43 · prototype

```
void UE::UAF::FBlendTwoWayTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344215)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344222"></a>

## UE::UAF::FBlendTwoWayTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.h, строка 46 · prototype

```
void UE::UAF::FBlendTwoWayTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344216)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-344223"></a>

## UE::UAF::FBlendTwoWayTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.h, строка 49 · prototype

```
uint32 UE::UAF::FBlendTwoWayTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344217)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344224"></a>

## UE::UAF::FBlendTwoWayTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.h, строка 50 · prototype

```
void UE::UAF::FBlendTwoWayTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344218)

<a id="sym-344225"></a>

## UE::UAF::FBlendTwoWayTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/BlendTwoWay.h, строка 53 · prototype

```
float UE::UAF::FBlendTwoWayTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344219)

Комментарий исходника

```
IContinuousBlend impl
```

<a id="sym-344226"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/CallFunction.cpp, строка 16 · prototype

```
DEFINE_STAT(STAT_AnimNext_CallFunction)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-344227"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/CallFunction.cpp, строка 26 · function

```
FCallFunctionTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FCallFunctionTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 26–34

```
32 Вызывает CallFunctionForMatchingSite(Binding, TraitState, EAnimNextCallFunctionCallSite::BecomeRelevant)
33 Вызывает IUpdate::OnBecomeRelevant(Context, Binding, TraitState)
```

<a id="sym-344228"></a>

## UE::UAF::FCallFunctionTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/CallFunction.cpp, строка 36 · function

```
void UE::UAF::FCallFunctionTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 36–40

```
38 Вызывает CallFunctionForMatchingSite(Binding, TraitState, EAnimNextCallFunctionCallSite::PreUpdate)
39 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
```

<a id="sym-344229"></a>

## UE::UAF::FCallFunctionTrait::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/CallFunction.cpp, строка 42 · function

```
void UE::UAF::FCallFunctionTrait::PostUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 42–46

```
44 Вызывает IUpdate::PostUpdate(Context, Binding, TraitState)
45 Вызывает CallFunctionForMatchingSite(Binding, TraitState, EAnimNextCallFunctionCallSite::PostUpdate)
```

<a id="sym-344230"></a>

## UE::UAF::FCallFunctionTrait::CallFunctionForMatchingSite

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/CallFunction.cpp, строка 48 · function

```
void UE::UAF::FCallFunctionTrait::CallFunctionForMatchingSite(const TTraitBinding<IUpdate> & InBinding,const FTraitUpdateState & InTraitState,EAnimNextCallFunctionCallSite InCallSite) const
```

AST · строки 48–70

```
50 Объявляет — const FSharedData& SharedData = *InBinding.GetSharedData<FSharedData>();
51 Если (SharedData.CallSite != InCallSite || SharedData.FunctionEvent.IsNone())
53   Завершает вызов без значения
56 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_CallFunction)
58 Объявляет — FNodeInstance* ParentNodeInstance = InBinding.GetTraitPtr().GetNodeInstance();
59 Объявляет — FAnimNextGraphInstance& GraphInstance = ParentNodeInstance->GetOwner();
60 Объявляет — FUAFRigVMComponent* RigVMComponent = GraphInstance.TryGetComponent<FUAFRigVMComponent>();
61 Если (RigVMComponent == nullptr)
63   Завершает вызов без значения
66 Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = RigVMComponent->GetExtendedExecuteContext();
67 Объявляет — FAnimNextExecuteContext& AnimNextContext = ExtendedExecuteContext.GetPublicDataSafe<FAnimNextExecuteContext>();
68 Объявляет — FAnimNextGraphContextData ContextData(GraphInstance, SharedData.FunctionEvent, AnimNextContext.GetDeltaTime<float>());
69 Вызывает RigVMComponent->CallEventByName(ContextData)
```

<a id="sym-344231"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/CopyBonesComponentSpace.cpp, строка 17 · function

```
FCopyBonesComponentSpaceTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FCopyBonesComponentSpaceTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 17–27

```
22 Вызывает IEvaluate::PostEvaluate(Context, Binding)
24 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
26 Вызывает Context.AppendTask(FAnimNextCopyBonesComponentSpaceTask::Make(SharedData->BoneMapping))
```

<a id="sym-344232"></a>

## UE::UAF::FCopyBonesComponentSpaceTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/CopyBonesComponentSpace.h, строка 40 · prototype

```
void UE::UAF::FCopyBonesComponentSpaceTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344233"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InertializationDeadBlend.cpp, строка 28 · function

```
FInertializationDeadBlendTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FInertializationDeadBlendTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 28–52

```
34 Если (!Event.IsHandled())
36   Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
40   Если (!InstanceData->bRequestPending || Event.Request.BlendTime < InstanceData->PendingRequest.BlendTime)
43     Записывает в InstanceData->bRequestPending значение true
44     Записывает в InstanceData->PendingRequest значение Event.Request
48   Вызывает Event.MarkHandled()
51 Возвращает ETraitStackPropagation::Continue
```

<a id="sym-344234"></a>

## UE::UAF::FInertializationDeadBlendTrait::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InertializationDeadBlend.cpp, строка 54 · function

```
void UE::UAF::FInertializationDeadBlendTrait::PostUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 54–62

```
56 Вызывает IUpdate::PostUpdate(Context, Binding, TraitState)
58 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
61 Обновляет InstanceData->EvaluateDeltaTime операцией += с TraitState.GetDeltaTime()
```

<a id="sym-344235"></a>

## UE::UAF::FInertializationDeadBlendTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InertializationDeadBlend.cpp, строка 64 · function

```
void UE::UAF::FInertializationDeadBlendTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 64–187

```
66 Вызывает IEvaluate::PostEvaluate(Context, Binding)
68 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
69 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
71 Если (InstanceData->bRequestPending)
73   Если (InstanceData->CurrPose.IsEmpty() && InstanceData->PrevPose.IsEmpty())
79     Записывает в InstanceData->bRequestPending значение false
80     Записывает в InstanceData->PendingRequest значение UE::UAF::FInertializationRequest()
82   Иначе
82     Если (InstanceData->PrevPose.IsEmpty())
88       Вызывает check(!InstanceData->CurrPose.IsEmpty())
90       Объявляет — UE::UAF::FDeadBlendTransitionTaskParameters Parameters;
91       Записывает в Parameters.ExtrapolationHalfLife значение SharedData->ExtrapolationHalfLife
92       Записывает в Parameters.ExtrapolationHalfLifeMin значение SharedData->ExtrapolationHalfLifeMin
93       Записывает в Parameters.ExtrapolationHalfLifeMax значение SharedData->ExtrapolationHalfLifeMax
94       Записывает в Parameters.MaximumTranslationVelocity значение SharedData->MaximumTranslationVelocity
95       Записывает в Parameters.MaximumRotationVelocity значение FMath::DegreesToRadians(SharedData->MaximumRotationVelocity)
96       Записывает в Parameters.MaximumScaleVelocity значение SharedData->MaximumScaleVelocity
98       Вызывает Context.AppendTask(FAnimNextDeadBlendingTransitionTask::Make( &InstanceData->State, &InstanceData->CurrPose, Parameters))
103       Записывает в InstanceData->bRequestActive значение true
104       Записывает в InstanceData->ActiveRequest значение InstanceData->PendingRequest
105       Записывает в InstanceData->bRequestPending значение false
106       Записывает в InstanceData->PendingRequest значение UE::UAF::FInertializationRequest()
107       Записывает в InstanceData->TimeSinceTransition значение 0.0f
109     Иначе
113       Вызывает check(!InstanceData->CurrPose.IsEmpty())
114       Вызывает check(!InstanceData->PrevPose.IsEmpty())
116       Объявляет — UE::UAF::FDeadBlendTransitionTaskParameters Parameters;
117       Записывает в Parameters.ExtrapolationHalfLife значение SharedData->ExtrapolationHalfLife
118       Записывает в Parameters.ExtrapolationHalfLifeMin значение SharedData->ExtrapolationHalfLifeMin
119       Записывает в Parameters.ExtrapolationHalfLifeMax значение SharedData->ExtrapolationHalfLifeMax
120       Записывает в Parameters.MaximumTranslationVelocity значение SharedData->MaximumTranslationVelocity
121       Записывает в Parameters.MaximumRotationVelocity значение FMath::DegreesToRadians(SharedData->MaximumRotationVelocity)
122       Записывает в Parameters.MaximumScaleVelocity значение SharedData->MaximumScaleVelocity
124       Вызывает Context.AppendTask(FAnimNextDeadBlendingTransitionTask::Make( &InstanceData->State, &InstanceData->CurrPose, &InstanceData->PrevPose, InstanceData->PoseDeltaTime, Parameters))
131       Записывает в InstanceData->bRequestActive значение true
132       Записывает в InstanceData->ActiveRequest значение InstanceData->PendingRequest
133       Записывает в InstanceData->bRequestPending значение false
134       Записывает в InstanceData->PendingRequest значение UE::UAF::FInertializationRequest()
135       Записывает в InstanceData->TimeSinceTransition значение 0.0f
140 Если (InstanceData->bRequestActive)
150   Обновляет InstanceData->TimeSinceTransition операцией += с InstanceData->EvaluateDeltaTime
152   Если (InstanceData->TimeSinceTransition > InstanceData->ActiveRequest.BlendTime)
156     Записывает в InstanceData->bRequestActive значение false
157     Записывает в InstanceData->ActiveRequest значение UE::UAF::FInertializationRequest()
158     Записывает в InstanceData->TimeSinceTransition значение 0.0f
159     Вызывает InstanceData->State.Empty()
161   Иначе
165     Вызывает Context.AppendTask(FAnimNextDeadBlendingApplyTask::Make( &InstanceData->State, InstanceData->ActiveRequest.BlendTime, InstanceData->TimeSinceTransition, SharedData->DefaultBlendMode, SharedData->DefaultCustomBlendCurve))
175 Если (InstanceData->EvaluateDeltaTime > UE_SMALL_NUMBER)
179   Записывает в InstanceData->PoseDeltaTime значение InstanceData->EvaluateDeltaTime
180   Записывает в InstanceData->EvaluateDeltaTime значение 0.0f
184   Вызывает Context.AppendTask(FAnimNextSwapTransformsTask::Make(&InstanceData->PrevPose, &InstanceData->CurrPose))
185   Вызывает Context.AppendTask(FAnimNextStoreKeyframeTransformsTask::Make(&InstanceData->CurrPose))
```

<a id="sym-344236"></a>

## UE::UAF::FInertializationDeadBlendTrait::OnInertializationRequestEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InertializationDeadBlend.h, строка 133 · prototype

```
ETraitStackPropagation UE::UAF::FInertializationDeadBlendTrait::OnInertializationRequestEvent(const FExecutionContext & Context,FTraitBinding & Binding,FAnimNextInertializationRequestEvent & Event) const
```

Комментарий исходника

```
InertializationRequestTrait handler
```

<a id="sym-344237"></a>

## UE::UAF::FInertializationDeadBlendTrait::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InertializationDeadBlend.h, строка 136 · prototype

```
void UE::UAF::FInertializationDeadBlendTrait::PostUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344234)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344238"></a>

## UE::UAF::FInertializationDeadBlendTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InertializationDeadBlend.h, строка 139 · prototype

```
void UE::UAF::FInertializationDeadBlendTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344235)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344239"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 24 · function

```
FUAFInlineSubGraphTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FUAFInlineSubGraphTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 24–35

```
29 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
31 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
34 Записывает в ReferencePoseChildPtr значение Context.AllocateNodeInstance(Binding, SharedData->ReferencePoseChild)
```

<a id="sym-344240"></a>

## UE::UAF::FUAFInlineSubGraphTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 37 · function

```
void UE::UAF::FUAFInlineSubGraphTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 37–44

```
39 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
40 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
43 Записывает в InstanceData->ResolvedInputs значение SharedData->GetInputs(Binding)
```

<a id="sym-344241"></a>

## UE::UAF::FUAFInlineSubGraphTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 46 · function

```
void UE::UAF::FUAFInlineSubGraphTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 46–95

```
48 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
49 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
51 Объявляет — const bool bHasActiveSubGraph = (InstanceData->CurrentlyActiveSubGraphIndex != INDEX_NONE) && ensure(InstanceData->SubGraphSlots.IsValidIndex(InstanceData->CurrentlyActiveSubGraphIndex));
53 Объявляет — TObjectPtr<const UUAFAnimGraph> CurrentActiveAnimationGraph;
54 Если (bHasActiveSubGraph)
56   Объявляет — FSubGraphSlot& ActiveSlot = InstanceData->SubGraphSlots[InstanceData->CurrentlyActiveSubGraphIndex];
57   Записывает в CurrentActiveAnimationGraph значение ActiveSlot.AnimationGraph
58   Записывает в ActiveSlot.bWasRelevant значение true
61 Объявляет — const TObjectPtr<const UUAFAnimGraph> DesiredAnimationGraph = SharedData->GetGraph(Binding);
66 Если (!bHasActiveSubGraph || CurrentActiveAnimationGraph != DesiredAnimationGraph)
68   Объявляет — int32 FreeSlotIndex = INDEX_NONE;
69   Объявляет — const int32 NumSlots = InstanceData->SubGraphSlots.Num();
70   Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSlots; ++SlotIndex)
72     Если (InstanceData->SubGraphSlots[SlotIndex].State == ESlotState::Inactive)
74       Записывает в FreeSlotIndex значение SlotIndex
75       Выходит из ближайшего цикла или switch — break;
79   Если (FreeSlotIndex == INDEX_NONE)
81     Записывает в FreeSlotIndex значение InstanceData->SubGraphSlots.AddDefaulted()
84   Объявляет — FSubGraphSlot& NewSlot = InstanceData->SubGraphSlots[FreeSlotIndex];
85   Записывает в NewSlot.AnimationGraph значение DesiredAnimationGraph
86   Записывает в NewSlot.State значение DesiredAnimationGraph ? ESlotState::ActiveWithGraph : ESlotState::ActiveWithReferencePose
88   Объявляет — const int32 OldChildIndex = InstanceData->CurrentlyActiveSubGraphIndex;
89   Записывает в InstanceData->CurrentlyActiveSubGraphIndex значение FreeSlotIndex
91   Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
92   Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
93   Вызывает DiscreteBlendTrait.OnBlendTransition(Context, OldChildIndex, FreeSlotIndex)
```

<a id="sym-344242"></a>

## UE::UAF::FUAFInlineSubGraphTrait::PushInputsToInnerGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 97 · function

```
void UE::UAF::FUAFInlineSubGraphTrait::PushInputsToInnerGraph(const FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,const FSubGraphSlot & InSlot) const
```

AST · строки 97–121

```
99 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
101 Объявляет — const TArray<FUAFInlineSubGraphInputBinding>& Inputs = InstanceData->ResolvedInputs;
104 Объявляет — const int32 NumInputs = FMath::Min(Inputs.Num(), InSlot.InputChildPtrs.Num());
105 Цикл — for (int32 InputIndex = 0; InputIndex < NumInputs; ++InputIndex)
107   Объявляет — const FTraitPtr& ChildPtr = InSlot.InputChildPtrs[InputIndex];
108   Объявляет — const FAnimNextVariableReference& InnerVar = Inputs[InputIndex].Variable;
110   Если (!ChildPtr.IsValid() || InnerVar.IsNone() || !InSlot.GraphInstance.IsValid())
112     Переходит к следующей итерации — continue;
116   Вызывает InSlot.GraphInstance->AccessVariable<FUAFValueBundle>(InnerVar, [&ChildPtr](FUAFValueBundle& InBundle) { InBundle.SetAs<FVirtualValueBundle_InlineGraph>(ChildPtr); })
```

<a id="sym-344243"></a>

## UE::UAF::FUAFInlineSubGraphTrait::PushInputsToInnerGraph::__anon846deebe0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 117 · function

```
UE::UAF::FUAFInlineSubGraphTrait::PushInputsToInnerGraph::__anon846deebe0102(FUAFValueBundle& InBundle)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [&ChildPtr]
118 Вызывает InBundle.SetAs<FVirtualValueBundle_InlineGraph>(ChildPtr)
```

<a id="sym-344244"></a>

## UE::UAF::FUAFInlineSubGraphTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 123 · function

```
void UE::UAF::FUAFInlineSubGraphTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 123–168

```
125 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
128 Объявляет — const int32 NumSubGraphs = InstanceData->SubGraphSlots.Num();
129 Если (NumSubGraphs > 0)
131   Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
132   Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
134   Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSubGraphs; ++SlotIndex)
136     Объявляет — const FSubGraphSlot& Slot = InstanceData->SubGraphSlots[SlotIndex];
137     Если (Slot.State == ESlotState::ActiveWithGraph)
139       Если (Slot.AnimationGraph == nullptr || !Slot.GraphInstance.IsValid())
141         Переходит к следующей итерации — continue;
144       Объявляет — const float BlendWeight = DiscreteBlendTrait.GetBlendWeight(Context, SlotIndex);
145       Объявляет — const bool bGraphHasNeverUpdated = !Slot.GraphInstance->HasUpdated();
147       Объявляет — FTraitUpdateState SlotTraitState = TraitState .WithWeight(BlendWeight) .AsBlendingOut(SlotIndex != InstanceData->CurrentlyActiveSubGraphIndex) .AsNewlyRelevant(!Slot.bWasRelevant || bGraphHasNeverUpdated);
152       Вызывает Slot.GraphInstance->MarkAsUpdated()
153       Вызывает TraversalQueue.Push(Slot.GraphInstance->GetGraphRootPtr().IsValid() ? Slot.GraphInstance->GetGraphRootPtr() : InstanceData->ReferencePoseChildPtr, SlotTraitState)
155     Иначе
155       Если (Slot.State == ESlotState::ActiveWithReferencePose)
157         Объявляет — const float BlendWeight = DiscreteBlendTrait.GetBlendWeight(Context, SlotIndex);
159         Объявляет — FTraitUpdateState SlotTraitState = TraitState .WithWeight(BlendWeight) .AsBlendingOut(SlotIndex != InstanceData->CurrentlyActiveSubGraphIndex) .AsNewlyRelevant(!Slot.bWasRelevant);
164         Вызывает TraversalQueue.Push(InstanceData->ReferencePoseChildPtr, SlotTraitState)
```

<a id="sym-344245"></a>

## UE::UAF::FUAFInlineSubGraphTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 170 · function

```
uint32 UE::UAF::FUAFInlineSubGraphTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 170–185

```
172 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
174 Объявляет — uint32 NumChildren = 0;
176 Перебор — for (const FSubGraphSlot& Slot : InstanceData->SubGraphSlots)
178   Если (Slot.State != ESlotState::Inactive)
180     Операция — ++NumChildren
184 Возвращает NumChildren
```

<a id="sym-344246"></a>

## UE::UAF::FUAFInlineSubGraphTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 187 · function

```
void UE::UAF::FUAFInlineSubGraphTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 187–202

```
189 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
191 Перебор — for (const FSubGraphSlot& Slot : InstanceData->SubGraphSlots)
193   Если (Slot.State == ESlotState::ActiveWithReferencePose)
195     Вызывает Children.Add(InstanceData->ReferencePoseChildPtr)
197   Иначе
197     Если (Slot.State == ESlotState::ActiveWithGraph)
199       Вызывает Children.Add((Slot.GraphInstance.IsValid() && Slot.GraphInstance->GetGraphRootPtr().IsValid()) ? Slot.GraphInstance->GetGraphRootPtr() : InstanceData->ReferencePoseChildPtr)
```

<a id="sym-344247"></a>

## UE::UAF::FUAFInlineSubGraphTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 204 · function

```
float UE::UAF::FUAFInlineSubGraphTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 204–218

```
206 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
208 Если (ChildIndex == InstanceData->CurrentlyActiveSubGraphIndex)
210   Возвращает 1.0f
212 Иначе
212   Если (InstanceData->SubGraphSlots.IsValidIndex(ChildIndex))
214     Возвращает 0.0f
217 Возвращает -1.0f
```

<a id="sym-344248"></a>

## UE::UAF::FUAFInlineSubGraphTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 220 · function

```
int32 UE::UAF::FUAFInlineSubGraphTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

AST · строки 220–224

```
222 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
223 Возвращает InstanceData->CurrentlyActiveSubGraphIndex
```

<a id="sym-344249"></a>

## UE::UAF::FUAFInlineSubGraphTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 226 · function

```
void UE::UAF::FUAFInlineSubGraphTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

AST · строки 226–234

```
228 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
229 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
232 Вызывает DiscreteBlendTrait.OnBlendInitiated(Context, NewChildIndex)
233 Вызывает DiscreteBlendTrait.OnBlendTerminated(Context, OldChildIndex)
```

<a id="sym-344250"></a>

## UE::UAF::FUAFInlineSubGraphTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 236 · function

```
void UE::UAF::FUAFInlineSubGraphTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 236–265

```
238 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
240 Если (InstanceData->SubGraphSlots.IsValidIndex(ChildIndex))
242   Объявляет — FSubGraphSlot& Slot = InstanceData->SubGraphSlots[ChildIndex];
243   Если (Slot.State == ESlotState::ActiveWithGraph)
245     Объявляет — const TArray<FUAFInlineSubGraphInputBinding>& Inputs = InstanceData->ResolvedInputs;
249     Вызывает Slot.InputChildPtrs.SetNum(Inputs.Num())
250     Цикл — for (int32 i = 0; i < Inputs.Num(); ++i)
252       Записывает в Slot.InputChildPtrs[i] значение Context.AllocateNodeInstance(Binding, Inputs[i].Input)
255     Объявляет — FAnimNextGraphInstance& Owner = Binding.GetTraitPtr().GetNodeInstance()->GetOwner();
256     Записывает в Slot.GraphInstance значение Slot.AnimationGraph->AllocateInstance( { .SystemReference = Owner.GetModuleInstanceReference(), .ParentGraphInstance = Owner.AsShared(), })
262     Вызывает PushInputsToInnerGraph(Context, Binding, Slot)
```

<a id="sym-344251"></a>

## UE::UAF::FUAFInlineSubGraphTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 267 · function

```
void UE::UAF::FUAFInlineSubGraphTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 267–282

```
269 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
271 Если (InstanceData->SubGraphSlots.IsValidIndex(ChildIndex))
273   Объявляет — FSubGraphSlot& Slot = InstanceData->SubGraphSlots[ChildIndex];
274   Если (Slot.State == ESlotState::ActiveWithGraph)
276     Вызывает Slot.GraphInstance.Reset()
278   Вызывает Slot.InputChildPtrs.Reset()
279   Записывает в Slot.State значение ESlotState::Inactive
280   Записывает в Slot.bWasRelevant значение false
```

<a id="sym-344252"></a>

## UE::UAF::FUAFInlineSubGraphTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.cpp, строка 284 · function

```
void UE::UAF::FUAFInlineSubGraphTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 284–298

```
286 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
288 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
290 Перебор — for (FSubGraphSlot& Slot : InstanceData->SubGraphSlots)
292   Вызывает Collector.AddReferencedObject(Slot.AnimationGraph)
293   Если (FAnimNextGraphInstance* ImplPtr = Slot.GraphInstance.Get())
295     Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), ImplPtr)
```

<a id="sym-344253"></a>

## UE::UAF::FUAFInlineSubGraphTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 69 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344254"></a>

## UE::UAF::FUAFInlineSubGraphTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 87 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344240)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344255"></a>

## UE::UAF::FUAFInlineSubGraphTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 88 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344241)

<a id="sym-344256"></a>

## UE::UAF::FUAFInlineSubGraphTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 91 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344244)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-344257"></a>

## UE::UAF::FUAFInlineSubGraphTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 94 · prototype

```
uint32 UE::UAF::FUAFInlineSubGraphTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344245)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344258"></a>

## UE::UAF::FUAFInlineSubGraphTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 95 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344246)

<a id="sym-344259"></a>

## UE::UAF::FUAFInlineSubGraphTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 98 · prototype

```
float UE::UAF::FUAFInlineSubGraphTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344247)

Комментарий исходника

```
IDiscreteBlend impl
```

<a id="sym-344260"></a>

## UE::UAF::FUAFInlineSubGraphTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 99 · prototype

```
int32 UE::UAF::FUAFInlineSubGraphTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344248)

<a id="sym-344261"></a>

## UE::UAF::FUAFInlineSubGraphTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 100 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344249)

<a id="sym-344262"></a>

## UE::UAF::FUAFInlineSubGraphTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 101 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344250)

<a id="sym-344263"></a>

## UE::UAF::FUAFInlineSubGraphTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 102 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344251)

<a id="sym-344264"></a>

## UE::UAF::FUAFInlineSubGraphTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 105 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344252)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-344265"></a>

## UE::UAF::FUAFInlineSubGraphTrait::PushInputsToInnerGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InlineSubGraph.h, строка 110 · prototype

```
void UE::UAF::FUAFInlineSubGraphTrait::PushInputsToInnerGraph(const FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,const FSubGraphSlot & InSlot) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344242)

Комментарий исходника

```
For each entry in ResolvedInputs, wraps the slot's corresponding FTraitPtr as a
FVirtualValueBundle_InlineGraph and writes it into the inner graph instance via AccessVariable.
```

<a id="sym-344266"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputPoseTrait.cpp, строка 18 · function

```
FInputPoseTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FInputPoseTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 18–30

```
23 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
24 Объявляет — const FAnimNextGraphLODPose& InputPose = SharedData->GetInput(Binding);
26 Если (InputPose.LODPose.IsValid())
28   Вызывает Context.AppendTask(FAnimNextPushPoseTask::Make(&InputPose))
```

<a id="sym-344267"></a>

## UE::UAF::FInputPoseTrait::GetUpgradeInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputPoseTrait.cpp, строка 32 · function

```
FRigVMStructUpgradeInfo UE::UAF::FInputPoseTrait::GetUpgradeInfo() const
```

AST · строки 32–35

```
34 Возвращает FRigVMStructUpgradeInfo(FAnimNextInputPoseTraitSharedData(), FUAFInputValueTraitSharedData())
```

<a id="sym-344268"></a>

## UE::UAF::FInputPoseTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputPoseTrait.h, строка 38 · prototype

```
void UE::UAF::FInputPoseTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344269"></a>

## UE::UAF::FInputPoseTrait::GetUpgradeInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputPoseTrait.h, строка 41 · prototype

```
FRigVMStructUpgradeInfo UE::UAF::FInputPoseTrait::GetUpgradeInfo() const
```

[Разбор связанной реализации](symbols-0345.md#sym-344267)

Комментарий исходника

```
FTrait interface
```

<a id="sym-344270"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 26 · function

```
FInputValueTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FInputValueTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR) const
```

Границы Ctags · строки 26–37

```
31 Объявляет — const FSharedData* SharedData = InBinding.GetSharedData<FSharedData>();
32 Объявляет — FInstanceData* InstanceData = InBinding.GetInstanceData<FInstanceData>();
33 Записывает в InstanceData->VariableReference значение SharedData->GetInput(InBinding)
34 Записывает в InstanceData->GraphInstance значение &InBinding.GetTraitPtr().GetNodeInstance()->GetOwner()
35 Вызывает check(InstanceData->GraphInstance)
36 Возвращает InstanceData
```

<a id="sym-344271"></a>

## UE::UAF::FInputValueTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 39 · function

```
void UE::UAF::FInputValueTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 39–42

```
41 Операция — (void)UpdateInstanceData(Binding)
```

<a id="sym-344272"></a>

## UE::UAF::FInputValueTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 44 · function

```
void UE::UAF::FInputValueTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 44–57

```
46 Объявляет — const FInstanceData* InstanceData = UpdateInstanceData(Binding);
47 Вызывает InstanceData->GraphInstance->AccessVariable<FUAFValueBundle>(InstanceData->VariableReference, [&Context, &Binding, &TraitState](FUAFValueBundle& InValueBundle) { if (const IVirtualValueBundle* Impl = InValueBundle.GetImpl()) { if (const FWeakAnimGraphReference* GraphReference = Impl->GetAnimGraphReference()) { (void)GraphReference->GetOrAllocate(Context, Binding); } } })
```

<a id="sym-344273"></a>

## UE::UAF::FInputValueTrait::PreUpdate::__anond707e3f40102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 48 · function

```
UE::UAF::FInputValueTrait::PreUpdate::__anond707e3f40102(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 48–56

```
47 Захват лямбды — [&Context, &Binding, &TraitState]
49 Если (const IVirtualValueBundle* Impl = InValueBundle.GetImpl())
51   Если (const FWeakAnimGraphReference* GraphReference = Impl->GetAnimGraphReference())
53     Операция — (void)GraphReference->GetOrAllocate(Context, Binding)
```

<a id="sym-344274"></a>

## UE::UAF::FInputValueTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 59 · function

```
void UE::UAF::FInputValueTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 59–87

```
61 Объявляет — bool bEvaluated = false;
62 Объявляет — const FInstanceData* InstanceData = UpdateInstanceData(Binding);
63 Вызывает InstanceData->GraphInstance->AccessVariable<FUAFValueBundle>(InstanceData->VariableReference, [&bEvaluated, &Context, &Binding](FUAFValueBundle& InValueBundle) { if (const IVirtualValueBundle* Impl = InValueBundle.GetImpl()) { // If this value bundle represents a concrete value, then we need to use it, otherwise assume it is virtual and any task generation is // handled by the PreEvaluate call above if (const FAnimNextGraphLODPose* LODPose = Impl->GetLODPose()) { // TODO: Implement with new attribute runtime if (LODPose->LODPose.IsValid()) { Context.AppendTask(FAnimNextPushPoseTask::Make(LODPose)); } } bEvaluated = true; } })
83 Если (!bEvaluated)
85   Вызывает Context.AppendTask(FAnimNextPushReferenceKeyframeTask::MakeFromSkeleton())
```

<a id="sym-344275"></a>

## UE::UAF::FInputValueTrait::PreEvaluate::__anond707e3f40202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 64 · function

```
UE::UAF::FInputValueTrait::PreEvaluate::__anond707e3f40202(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 64–81

```
63 Захват лямбды — [&bEvaluated, &Context, &Binding]
65 Если (const IVirtualValueBundle* Impl = InValueBundle.GetImpl())
69   Если (const FAnimNextGraphLODPose* LODPose = Impl->GetLODPose())
72     Если (LODPose->LODPose.IsValid())
74       Вызывает Context.AppendTask(FAnimNextPushPoseTask::Make(LODPose))
78   Записывает в bEvaluated значение true
```

<a id="sym-344276"></a>

## UE::UAF::FInputValueTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 89 · function

```
void UE::UAF::FInputValueTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 89–116

```
91 Объявляет — const FInstanceData* InstanceData = UpdateInstanceData(Binding);
92 Вызывает InstanceData->GraphInstance->AccessVariable<FUAFValueBundle>(InstanceData->VariableReference, [&Context, &Binding, &TraitState, &TraversalQueue](FUAFValueBundle& InValueBundle) { if (const IVirtualValueBundle* Impl = InValueBundle.GetImpl()) { if (const FWeakAnimGraphReference* GraphReference = Impl->GetAnimGraphReference()) { TSharedPtr<FAnimNextGraphInstance> GraphInstance = GraphReference->GetOrAllocate(Context, Binding); if (GraphInstance.IsValid() && GraphInstance->GetGraphRootPtr().IsValid()) { // External graph instances need to avoid re-initializing based around host relevancy // Effectively they are in charge of their initial relevancy TraversalQueue.Push(GraphInstance->GetGraphRootPtr(), TraitState.AsNewlyRelevant(!GraphInstance->HasUpdated())); GraphInstance->MarkAsUpdated(); } } else if (const FTraitPtr* TraitPtr = Impl->GetInlineGraph()) { if (TraitPtr->IsValid()) { TraversalQueue.Push(*TraitPtr, TraitState); } } } })
```

<a id="sym-344277"></a>

## UE::UAF::FInputValueTrait::QueueChildrenForTraversal::__anond707e3f40302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 93 · function

```
UE::UAF::FInputValueTrait::QueueChildrenForTraversal::__anond707e3f40302(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 93–115

```
92 Захват лямбды — [&Context, &Binding, &TraitState, &TraversalQueue]
94 Если (const IVirtualValueBundle* Impl = InValueBundle.GetImpl())
96   Если (const FWeakAnimGraphReference* GraphReference = Impl->GetAnimGraphReference())
98     Объявляет — TSharedPtr<FAnimNextGraphInstance> GraphInstance = GraphReference->GetOrAllocate(Context, Binding);
99     Если (GraphInstance.IsValid() && GraphInstance->GetGraphRootPtr().IsValid())
103       Вызывает TraversalQueue.Push(GraphInstance->GetGraphRootPtr(), TraitState.AsNewlyRelevant(!GraphInstance->HasUpdated()))
104       Вызывает GraphInstance->MarkAsUpdated()
107   Иначе
107     Если (const FTraitPtr* TraitPtr = Impl->GetInlineGraph())
109       Если (TraitPtr->IsValid())
111         Вызывает TraversalQueue.Push(*TraitPtr, TraitState)
```

<a id="sym-344278"></a>

## UE::UAF::FInputValueTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 118 · function

```
uint32 UE::UAF::FInputValueTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 118–145

```
120 Объявляет — uint32 NumChildren = 0;
121 Объявляет — const FInstanceData* InstanceData = UpdateInstanceData(Binding);
122 Вызывает InstanceData->GraphInstance->AccessVariable<FUAFValueBundle>(InstanceData->VariableReference, [&Context, &Binding, &NumChildren](FUAFValueBundle& InValueBundle) { if (const IVirtualValueBundle* Impl = InValueBundle.GetImpl()) { if (const FWeakAnimGraphReference* GraphReference = Impl->GetAnimGraphReference()) { TSharedPtr<FAnimNextGraphInstance> GraphInstance = GraphReference->GetOrAllocate(Context, Binding); if (GraphInstance.IsValid() && GraphInstance->GetGraphRootPtr().IsValid()) { NumChildren = 1; } } else if (const FTraitPtr* TraitPtr = Impl->GetInlineGraph()) { if (TraitPtr->IsValid()) { NumChildren = 1; } } } })
144 Возвращает NumChildren
```

<a id="sym-344279"></a>

## UE::UAF::FInputValueTrait::GetNumChildren::__anond707e3f40402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 123 · function

```
UE::UAF::FInputValueTrait::GetNumChildren::__anond707e3f40402(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 123–142

```
122 Захват лямбды — [&Context, &Binding, &NumChildren]
124 Если (const IVirtualValueBundle* Impl = InValueBundle.GetImpl())
126   Если (const FWeakAnimGraphReference* GraphReference = Impl->GetAnimGraphReference())
128     Объявляет — TSharedPtr<FAnimNextGraphInstance> GraphInstance = GraphReference->GetOrAllocate(Context, Binding);
129     Если (GraphInstance.IsValid() && GraphInstance->GetGraphRootPtr().IsValid())
131       Записывает в NumChildren значение 1
134   Иначе
134     Если (const FTraitPtr* TraitPtr = Impl->GetInlineGraph())
136       Если (TraitPtr->IsValid())
138         Записывает в NumChildren значение 1
```

<a id="sym-344280"></a>

## UE::UAF::FInputValueTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 147 · function

```
void UE::UAF::FInputValueTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 147–171

```
149 Объявляет — const FInstanceData* InstanceData = UpdateInstanceData(Binding);
150 Вызывает InstanceData->GraphInstance->AccessVariable<FUAFValueBundle>(InstanceData->VariableReference, [&Context, &Binding, &Children](FUAFValueBundle& InValueBundle) { if (const IVirtualValueBundle* Impl = InValueBundle.GetImpl()) { if (const FWeakAnimGraphReference* GraphReference = Impl->GetAnimGraphReference()) { TSharedPtr<FAnimNextGraphInstance> GraphInstance = GraphReference->GetOrAllocate(Context, Binding); if (GraphInstance.IsValid() && GraphInstance->GetGraphRootPtr().IsValid()) { Children.Add(GraphInstance->GetGraphRootPtr()); } } else if (const FTraitPtr* TraitPtr = Impl->GetInlineGraph()) { if (TraitPtr->IsValid()) { Children.Add(*TraitPtr); } } } })
```

<a id="sym-344281"></a>

## UE::UAF::FInputValueTrait::GetChildren::__anond707e3f40502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/InputValueTrait.cpp, строка 151 · function

```
UE::UAF::FInputValueTrait::GetChildren::__anond707e3f40502(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 151–170

```
150 Захват лямбды — [&Context, &Binding, &Children]
152 Если (const IVirtualValueBundle* Impl = InValueBundle.GetImpl())
154   Если (const FWeakAnimGraphReference* GraphReference = Impl->GetAnimGraphReference())
156     Объявляет — TSharedPtr<FAnimNextGraphInstance> GraphInstance = GraphReference->GetOrAllocate(Context, Binding);
157     Если (GraphInstance.IsValid() && GraphInstance->GetGraphRootPtr().IsValid())
159       Вызывает Children.Add(GraphInstance->GetGraphRootPtr())
162   Иначе
162     Если (const FTraitPtr* TraitPtr = Impl->GetInlineGraph())
164       Если (TraitPtr->IsValid())
166         Вызывает Children.Add(*TraitPtr)
```

<a id="sym-344282"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/MakeDynamicAdditiveTrait.cpp, строка 16 · function

```
FMakeDynamicAdditiveTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FMakeDynamicAdditiveTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 16–35

```
21 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
23 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
24 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
26 Если (!InstanceData->Base.IsValid())
28   Записывает в InstanceData->Base значение Context.AllocateNodeInstance(Binding, SharedData->Base)
31 Если (!InstanceData->Additive.IsValid())
33   Записывает в InstanceData->Additive значение Context.AllocateNodeInstance(Binding, SharedData->Additive)
```

<a id="sym-344283"></a>

## UE::UAF::FMakeDynamicAdditiveTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/MakeDynamicAdditiveTrait.cpp, строка 37 · function

```
void UE::UAF::FMakeDynamicAdditiveTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 37–52

```
39 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
40 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
42 Если (InstanceData->Additive.IsValid() && InstanceData->Base.IsValid())
44   Объявляет — const bool bMeshSpaceAdditive = SharedData->GetbMeshSpaceAdditive(Binding);
45   Если (bMeshSpaceAdditive)
47     Вызывает Context.AppendTask(FAnimNextConvertRotationsToMeshSpaceTask::Make(2))
50   Вызывает Context.AppendTask(FUAFMakeDynamicAdditiveTask::Make(bMeshSpaceAdditive ? AAT_RotationOffsetMeshSpace : AAT_LocalSpaceBase))
```

<a id="sym-344284"></a>

## UE::UAF::FMakeDynamicAdditiveTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/MakeDynamicAdditiveTrait.cpp, строка 54 · function

```
uint32 UE::UAF::FMakeDynamicAdditiveTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 54–57

```
56 Возвращает 2
```

<a id="sym-344285"></a>

## UE::UAF::FMakeDynamicAdditiveTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/MakeDynamicAdditiveTrait.cpp, строка 59 · function

```
void UE::UAF::FMakeDynamicAdditiveTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 59–66

```
61 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
64 Вызывает Children.Add(InstanceData->Base)
65 Вызывает Children.Add(InstanceData->Additive)
```

<a id="sym-344286"></a>

## UE::UAF::FMakeDynamicAdditiveTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/MakeDynamicAdditiveTrait.h, строка 32 · prototype

```
void UE::UAF::FMakeDynamicAdditiveTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344287"></a>

## UE::UAF::FMakeDynamicAdditiveTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/MakeDynamicAdditiveTrait.h, строка 36 · prototype

```
void UE::UAF::FMakeDynamicAdditiveTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344283)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344288"></a>

## UE::UAF::FMakeDynamicAdditiveTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/MakeDynamicAdditiveTrait.h, строка 39 · prototype

```
uint32 UE::UAF::FMakeDynamicAdditiveTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344284)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344289"></a>

## UE::UAF::FMakeDynamicAdditiveTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/MakeDynamicAdditiveTrait.h, строка 40 · prototype

```
void UE::UAF::FMakeDynamicAdditiveTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344285)

<a id="sym-344290"></a>

## UE::UAF::FModifyCurveTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ModifyCurveTrait.cpp, строка 21 · function

```
void UE::UAF::FModifyCurveTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Границы Ctags · строки 21–40

```
23 Вызывает IEvaluate::PostEvaluate(Context, Binding)
25 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
26 Вызывает check(SharedData)
28 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
29 Вызывает check(InstanceData)
31 Объявляет — float Alpha = SharedData->GetAlpha(Binding);
32 Объявляет — EAnimNext_ModifyCurveApplyMode ApplyMode = SharedData->GetApplyMode(Binding);
33 Объявляет — TConstArrayView<FModifyCurveParameters> CurveParameters = SharedData->GetModifyCurveParameters(Binding);
33 Операция — ;
35 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
36   Записывает в InstanceData->HostObject значение Context.GetHostObject()
39 Вызывает Context.AppendTask(FModifyCurveTask::Make(Alpha, ApplyMode, CurveParameters))
```

<a id="sym-344291"></a>

## FModifyCurveTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ModifyCurveTrait.cpp, строка 42 · function

```
FModifyCurveTask FModifyCurveTask::Make(float Alpha,EAnimNext_ModifyCurveApplyMode ApplyMode,TConstArrayView<FModifyCurveParameters> CurveParameters)
```

AST · строки 42–49

```
44 Объявляет — FModifyCurveTask Task;
45 Записывает в Task.Alpha значение Alpha
46 Записывает в Task.ApplyMode значение ApplyMode
47 Записывает в Task.ModifyCurveParameters значение CurveParameters
48 Возвращает Task
```

<a id="sym-344292"></a>

## FModifyCurveTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ModifyCurveTrait.cpp, строка 51 · function

```
void FModifyCurveTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 51–102

```
53 Объявляет — using namespace UE::UAF;
55 Если (VM.GetActiveNamedSet())
57   Если (const TUniquePtr<FValueBundle>* Collection = VM.PeekValue<TUniquePtr<FValueBundle>>(ATTRIBUTE_STACK_NAME, 0))
59     Объявляет — FAttributeNamedSetPtr NamedSet = (*Collection)->GetNamedSet();
60     Если (FAttributeTypedSetPtr FloatTypedSet = NamedSet->FindTypedSet<FFloatAnimationAttribute>())
62       Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FFloatAnimationAttribute>();
64       Если (TUnboundValueMap<FFloatAnimationAttribute>* FloatMap = (*Collection)->GetUnboundValueMaps().Find<FFloatAnimationAttribute>())
66         Перебор — for (const FModifyCurveParameters& CurveParameters : ModifyCurveParameters)
68           Если (FFloatAnimationAttribute* Float = FloatMap->Find(CurveParameters.CurveName))
70             Объявляет — const float CurrentValue = (*Float).Value;
71             Объявляет — const float UpdatedValue = ProcessCurveOperation(CurrentValue, CurveParameters.CurveValue, Alpha, ApplyMode);
72             Записывает в (*Float).Value значение UpdatedValue
77       Если (TBoundValueMap<FFloatAnimationAttribute>* FloatMap = (*Collection)->GetBoundValueMaps().Find<FFloatAnimationAttribute>(MappingKey))
79         Перебор — for (const FModifyCurveParameters& CurveParameters : ModifyCurveParameters)
81           Если (const FAttributeSetIndex RootMotionAttributeIndex = FloatTypedSet->FindIndex(CurveParameters.CurveName))
83             Объявляет — const float CurrentValue = (*FloatMap)[RootMotionAttributeIndex].Value;
84             Объявляет — const float UpdatedValue = ProcessCurveOperation(CurrentValue, CurveParameters.CurveValue, Alpha, ApplyMode);
85             Записывает в (*FloatMap)[RootMotionAttributeIndex].Value значение UpdatedValue
93 Если (const TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0))
95   Перебор — for (const FModifyCurveParameters& CurveParameters : ModifyCurveParameters)
97     Объявляет — float CurrentValue = Keyframe->Get()->Curves.Get(CurveParameters.CurveName);
98     Объявляет — float UpdatedValue = ProcessCurveOperation(CurrentValue, CurveParameters.CurveValue, Alpha, ApplyMode);
99     Вызывает Keyframe->Get()->Curves.Set(CurveParameters.CurveName, UpdatedValue)
```

<a id="sym-344293"></a>

## FModifyCurveTask::ProcessCurveOperation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ModifyCurveTrait.cpp, строка 104 · function

```
float FModifyCurveTask::ProcessCurveOperation(float CurrentValue,float NewValue,float Alpha,EAnimNext_ModifyCurveApplyMode ApplyMode)
```

AST · строки 104–124

```
106 Объявляет — float UseNewValue = CurrentValue;
109 Если (ApplyMode == EAnimNext_ModifyCurveApplyMode::Add)
111   Записывает в UseNewValue значение CurrentValue + NewValue
113 Иначе
113   Если (ApplyMode == EAnimNext_ModifyCurveApplyMode::Scale)
115     Записывает в UseNewValue значение CurrentValue * NewValue
117   Иначе
117     Если (ApplyMode == EAnimNext_ModifyCurveApplyMode::Blend)
119       Записывает в UseNewValue значение NewValue
122 Объявляет — const float UseAlpha = FMath::Clamp(Alpha, 0.f, 1.f);
123 Возвращает FMath::Lerp(CurrentValue, UseNewValue, UseAlpha)
```

<a id="sym-344294"></a>

## UE::UAF::FModifyCurveTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ModifyCurveTrait.h, строка 89 · prototype

```
void UE::UAF::FModifyCurveTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344290)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344295"></a>

## FModifyCurveTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ModifyCurveTrait.h, строка 98 · prototype

```
FModifyCurveTask::DECLARE_ANIM_EVALUATION_TASK(FModifyCurveTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344296"></a>

## FModifyCurveTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ModifyCurveTrait.h, строка 103 · prototype

```
void FModifyCurveTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344292)

Комментарий исходника

```
Task entry point
```

<a id="sym-344297"></a>

## FModifyCurveTask::ProcessCurveOperation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ModifyCurveTrait.h, строка 106 · prototype

```
float FModifyCurveTask::ProcessCurveOperation(float CurrentValue,float NewValue,float Alpha,EAnimNext_ModifyCurveApplyMode ApplyMode)
```

[Разбор связанной реализации](symbols-0345.md#sym-344293)

<a id="sym-344298"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/NotifyDispatcher.cpp, строка 26 · function

```
FNotifyDispatcherTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FNotifyDispatcherTrait,TRAIT_INTERFACE_ENUMERATOR,TRAIT_REQUIRED_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 26–79

```
32 Объявляет — TTraitBinding<ITimeline> TimelineTrait;
33 Вызывает ensure(Binding.GetStackInterfaceSuper(TimelineTrait))
35 Объявляет — TTraitBinding<ITimelinePlayer> TimelinePlayerTrait;
36 Вызывает ensure(Binding.GetStackInterfaceSuper(TimelinePlayerTrait))
39 Объявляет — FTimelineState PreAdvanceState;
40 Объявляет — const bool bHasState = TimelineTrait.GetState(Context, PreAdvanceState);
42 Вызывает TimelinePlayerTrait.AdvanceBy(Context, DeltaTime, bDispatchEvents)
44 Если (!bDispatchEvents || !bHasState)
46   Завершает вызов без значения
49 Если (!FNotifyFilterTrait::AreNotifiesEnabledInScope(Context))
51   Завершает вызов без значения
54 Объявляет — FTimelineDelta Delta;
55 Если (ensure(TimelineTrait.GetDelta(Context, Delta)))
57   Объявляет — TTraitBinding<INotifySource> NotifySourceTrait;
58   Вызывает ensure(Binding.GetStackInterfaceSuper(NotifySourceTrait))
61   Объявляет — TArray<FAnimNotifyEventReference> Notifies;
62   Вызывает NotifySourceTrait.GetNotifies(Context, PreAdvanceState.GetPosition(), Delta.GetDeltaTime(), PreAdvanceState.IsLooping(), Notifies)
65   Если (Notifies.Num() > 0)
68     Если (FAnimNextModuleInstance* ModuleInstance = Context.GetRootGraphInstance().GetModuleInstance())
70       Операция — (void)ModuleInstance->GetOrAddComponent<FUAFNotifyDispatcherComponent>()
73     Объявляет — auto NotifyDispatchEvent = MakeTraitEvent<FNotifyDispatchEvent>();
74     Записывает в NotifyDispatchEvent->Notifies значение MoveTemp(Notifies)
75     Записывает в NotifyDispatchEvent->Weight значение 1.0f
76     Вызывает Context.RaiseOutputTraitEvent(NotifyDispatchEvent)
```

<a id="sym-344299"></a>

## UE::UAF::FNotifyDispatcherTrait::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/NotifyDispatcher.h, строка 29 · prototype

```
void UE::UAF::FNotifyDispatcherTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<ITimelinePlayer> & Binding,float DeltaTime,bool bDispatchEvents) const
```

Комментарий исходника

```
ITimelinePlayer impl
```

<a id="sym-344300"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/NotifyFilterTrait.cpp, строка 10 · prototype

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT(FNotifyFilterTrait)
```

[Одноимённые определения макроса](macros.md#macro-36)

<a id="sym-344301"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/NotifyFilterTrait.cpp, строка 19 · function

```
UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FNotifyFilterTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 19–25

```
24 Возвращает !IScopedTagInterface::IsTagInScope(Context, DisableNotifiesTag)
```

<a id="sym-344302"></a>

## UE::UAF::FNotifyFilterTrait::AreNotifiesEnabledInScope

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/NotifyFilterTrait.h, строка 37 · prototype

```
bool UE::UAF::FNotifyFilterTrait::AreNotifiesEnabledInScope(const FExecutionContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-344303"></a>

## UE::UAF::FNotifyFilterTrait::GetTag

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/NotifyFilterTrait.h, строка 40 · function

```
FName UE::UAF::FNotifyFilterTrait::GetTag(const FExecutionContext & Context,const TTraitBinding<IScopedTagInterface> & Binding) const
```

AST · строки 40–43

```
42 Возвращает DisableNotifiesTag
```

<a id="sym-344304"></a>

## UE::UAF::FNotifyFilterTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/NotifyFilterTrait.h, строка 46 · function

```
void UE::UAF::FNotifyFilterTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 46–55

```
48 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
49 Если (SharedData->GetbShouldDisableNotifies(Binding))
51   Вызывает Context.PushScopedInterface<IScopedTagInterface>(Binding)
54 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
```

<a id="sym-344305"></a>

## UE::UAF::FNotifyFilterTrait::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/NotifyFilterTrait.h, строка 57 · function

```
void UE::UAF::FNotifyFilterTrait::PostUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 57–66

```
59 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
60 Если (SharedData->GetbShouldDisableNotifies(Binding))
62   Вызывает ensure(Context.PopScopedInterface<IScopedTagInterface>(Binding))
65 Вызывает IUpdate::PostUpdate(Context, Binding, TraitState)
```

<a id="sym-344306"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Passthrough.cpp, строка 15 · function

```
FPassthroughTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FPassthroughTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 15–29

```
20 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
22 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
23 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
25 Если (!InstanceData->Input.IsValid())
27   Записывает в InstanceData->Input значение Context.AllocateNodeInstance(Binding, SharedData->Input)
```

<a id="sym-344307"></a>

## UE::UAF::FPassthroughTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Passthrough.cpp, строка 31 · function

```
uint32 UE::UAF::FPassthroughTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 31–34

```
33 Возвращает 1
```

<a id="sym-344308"></a>

## UE::UAF::FPassthroughTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Passthrough.cpp, строка 36 · function

```
void UE::UAF::FPassthroughTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 36–42

```
38 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
41 Вызывает Children.Add(InstanceData->Input)
```

<a id="sym-344309"></a>

## UE::UAF::FPassthroughTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Passthrough.h, строка 29 · prototype

```
void UE::UAF::FPassthroughTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344310"></a>

## UE::UAF::FPassthroughTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Passthrough.h, строка 33 · prototype

```
uint32 UE::UAF::FPassthroughTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344307)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344311"></a>

## UE::UAF::FPassthroughTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/Passthrough.h, строка 34 · prototype

```
void UE::UAF::FPassthroughTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344308)

<a id="sym-344312"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/PassthroughBlendTrait.cpp, строка 22 · function

```
FPassthroughBlendTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FPassthroughBlendTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 22–33

```
28 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
30 Записывает в ComputedAlphaValue значение SharedData->GetAlpha(Binding)
31 Записывает в AlphaBoolBlend значение SharedData->GetAlphaBoolBlend(Binding)
32 Записывает в AlphaScaleBiasClamp значение SharedData->AlphaScaleBiasClamp
```

<a id="sym-344313"></a>

## UE::UAF::FPassthroughBlendTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/PassthroughBlendTrait.cpp, строка 35 · function

```
void UE::UAF::FPassthroughBlendTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 35–46

```
37 Вызывает IUpdate::OnBecomeRelevant(Context, Binding, TraitState)
39 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
40 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
42 Записывает в InstanceData->ComputedAlphaValue значение ComputeAlphaValue(SharedData->GetAlphaInputType(Binding), SharedData, InstanceData, Binding, TraitState.GetDeltaTime())
44 Вызывает InstanceData->AlphaBoolBlend.Reinitialize()
45 Вызывает InstanceData->AlphaScaleBiasClamp.Reinitialize()
```

<a id="sym-344314"></a>

## UE::UAF::FPassthroughBlendTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/PassthroughBlendTrait.cpp, строка 48 · function

```
void UE::UAF::FPassthroughBlendTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 48–59

```
50 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
52 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
53 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
55 Объявляет — const float DeltaTime = TraitState.GetDeltaTime();
56 Записывает в InstanceData->DeltaTime значение DeltaTime
58 Записывает в InstanceData->ComputedAlphaValue значение ComputeAlphaValue(SharedData->GetAlphaInputType(Binding), SharedData, InstanceData, Binding, DeltaTime)
```

<a id="sym-344315"></a>

## UE::UAF::FPassthroughBlendTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/PassthroughBlendTrait.cpp, строка 62 · function

```
void UE::UAF::FPassthroughBlendTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 62–108

```
64 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
65 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
67 Объявляет — const EAnimAlphaInputType AlphaInputType = SharedData->GetAlphaInputType(Binding);
68 Если (AlphaInputType == EAnimAlphaInputType::Curve)
71   Вызывает Context.AppendTask(FAnimNextDuplicateTopKeyframeTask::Make())
74   Вызывает IEvaluate::PostEvaluate(Context, Binding)
77   Объявляет — const float DeltaTime = InstanceData->DeltaTime;
78   Объявляет — const FName AlphaCurveName = SharedData->GetAlphaCurveName(Binding);
79   Объявляет — FInputScaleBiasClamp* InputScaleBiasClamp = &InstanceData->AlphaScaleBiasClamp;
80   Объявляет — static constexpr int32 AlphaSourceInputKeyframeIndex = 0;
81   Вызывает Context.AppendTask(FAnimNextBlendTwoKeyframesTask::Make(AlphaCurveName, AlphaSourceInputKeyframeIndex, [DeltaTime, InputScaleBiasClamp](float Alpha) -> float { return InputScaleBiasClamp->ApplyTo(Alpha, DeltaTime); }))
86 Иначе
88   Объявляет — const float BlendWeight = InstanceData->ComputedAlphaValue;
89   Если (FAnimWeight::IsFullWeight(BlendWeight))
91     Вызывает IEvaluate::PostEvaluate(Context, Binding)
93   Иначе
93     Если (FAnimWeight::IsRelevant(BlendWeight))
96       Вызывает Context.AppendTask(FAnimNextDuplicateTopKeyframeTask::Make())
98       Вызывает IEvaluate::PostEvaluate(Context, Binding)
101       Вызывает Context.AppendTask(FAnimNextBlendTwoKeyframesTask::Make(BlendWeight))
```

<a id="sym-344316"></a>

## UE::UAF::FPassthroughBlendTrait::PostEvaluate::__anon29598f840102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/PassthroughBlendTrait.cpp, строка 82 · function

```
float UE::UAF::FPassthroughBlendTrait::PostEvaluate::__anon29598f840102(float Alpha)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [DeltaTime, InputScaleBiasClamp]
83 Возвращает InputScaleBiasClamp->ApplyTo(Alpha, DeltaTime)
```

<a id="sym-344317"></a>

## UE::UAF::FPassthroughBlendTrait::ComputeAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/PassthroughBlendTrait.cpp, строка 110 · function

```
float UE::UAF::FPassthroughBlendTrait::ComputeAlphaValue(const EAnimAlphaInputType AlphaInputType,const FPassthroughBlendTraitSharedData * SharedData,FInstanceData * InstanceData,const TTraitBinding<IUpdate> & Binding,float DeltaTime)
```

AST · строки 110–136

```
113 Объявляет — float CurrentAlpha = 0.f;
115 Выбор ветви — switch (AlphaInputType)
117   Ветка EAnimAlphaInputType::Float
119     Записывает в CurrentAlpha значение SharedData->AlphaScaleBias.ApplyTo(InstanceData->AlphaScaleBiasClamp.ApplyTo(SharedData->GetAlpha(Binding), DeltaTime))
120     Выходит из ближайшего цикла или switch — break;
122   Ветка EAnimAlphaInputType::Bool
124     Записывает в CurrentAlpha значение InstanceData->AlphaBoolBlend.ApplyTo(SharedData->GetbAlphaBoolEnabled(Binding), DeltaTime)
125     Выходит из ближайшего цикла или switch — break;
127   Ветка EAnimAlphaInputType::Curve
129     Записывает в CurrentAlpha значение 1.0
130     Выходит из ближайшего цикла или switch — break;
132 Операция — ;
134 Объявляет — const float ClampedAlpha = FMath::Clamp(CurrentAlpha, 0.0f, 1.0f);
135 Возвращает ClampedAlpha
```

<a id="sym-344318"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ReferencePoseTrait.cpp, строка 18 · function

```
FReferencePoseTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FReferencePoseTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 18–29

```
23 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
25 Объявляет — FAnimNextPushReferenceKeyframeTask Task;
26 Записывает в Task.bIsAdditive значение SharedData->ReferencePoseType == EAnimNextReferencePoseType::AdditiveIdentity
28 Вызывает Context.AppendTask(Task)
```

<a id="sym-344319"></a>

## UE::UAF::FReferencePoseTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/ReferencePoseTrait.h, строка 49 · prototype

```
void UE::UAF::FReferencePoseTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344320"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 24 · function

```
FSequencePlayerTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FSequencePlayerTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 24–40

```
29 Выбор ветви — switch (InLoopMode)
31   Ветка EAnimAssetLoopMode::Auto
32     Возвращает InAnimSequence ? InAnimSequence->bLoop : false
33   Ветка EAnimAssetLoopMode::ForceLoop
34     Возвращает true
35   Ветка EAnimAssetLoopMode::ForceNonLoop
36     Возвращает false
37   Ветка default
38     Возвращает false
```

<a id="sym-344321"></a>

## UE::UAF::FSequencePlayerTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 42 · function

```
void UE::UAF::FSequencePlayerTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 42–58

```
44 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
46 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
47 Объявляет — const bool bInterpolate = true;
49 Объявляет — FAnimNextAnimSequenceKeyframeTask Task;
50 Записывает в Task.AnimSequence значение InstanceData->AnimSequence
51 Записывает в Task.SampleTime значение InstanceData->InternalTimeAccumulator
52 Записывает в Task.bInterpolate значение bInterpolate
53 Записывает в Task.DeltaTimeRecord значение InstanceData->DeltaTimeRecord
54 Записывает в Task.bLooping значение IsSequenceLoopingHelper(InstanceData->AnimSequence, SharedData->GetLoopMode(Binding))
55 Записывает в Task.bExtractTrajectory значение true
57 Вызывает Context.AppendTask(Task)
```

<a id="sym-344322"></a>

## UE::UAF::FSequencePlayerTrait::GetOnExtractRootMotionAttribute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 60 · function

```
FOnExtractRootMotionAttribute UE::UAF::FSequencePlayerTrait::GetOnExtractRootMotionAttribute(FExecutionContext & Context,const TTraitBinding<IAttributeProvider> & Binding) const
```

AST · строки 60–93

```
62 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
64 Если (InstanceData->AnimSequence)
66   Объявляет — TTraitBinding<ITimeline> TimelineTrait;
67   Вызывает Binding.GetStackInterface(TimelineTrait)
69   Объявляет — FTimelineState State;
70   Вызывает ensure(TimelineTrait.GetState(Context, State))
72   Объявляет — const float PlayRate = State.GetPlayRate();
73   Объявляет — const bool bIsLooping = State.IsLooping();
75   Объявляет — auto ExtractRootMotionAttribute = [AnimSequence = InstanceData->AnimSequence, PlayRate, bIsLooping](float StartTime, float DeltaTime, bool bAllowLooping) { // We do not check for lifetimes, assume the sequence is alive during pose list execution. check(AnimSequence->IsValidLowLevel()); // Make sure we don't extract outside our valid range StartTime = FMath::Clamp(StartTime, 0.0f, AnimSequence->GetPlayLength()); // Account for play rate DeltaTime *= PlayRate; return AnimSequence->ExtractRootMotion(FAnimExtractContext(static_cast<double>(StartTime), true, FDeltaTimeRecord(DeltaTime), bAllowLooping && bIsLooping)); };
89   Возвращает FOnExtractRootMotionAttribute::CreateLambda(ExtractRootMotionAttribute)
92 Возвращает FOnExtractRootMotionAttribute()
```

<a id="sym-344323"></a>

## UE::UAF::FSequencePlayerTrait::GetOnExtractRootMotionAttribute::__anonf5e5eb690102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 76 · function

```
UE::UAF::FSequencePlayerTrait::GetOnExtractRootMotionAttribute::__anonf5e5eb690102(float StartTime, float DeltaTime, bool bAllowLooping)
```

Лямбда AST · строки 76–87

```
75 Захват лямбды — [AnimSequence = InstanceData->AnimSequence, PlayRate, bIsLooping]
78 Вызывает check(AnimSequence->IsValidLowLevel())
81 Записывает в StartTime значение FMath::Clamp(StartTime, 0.0f, AnimSequence->GetPlayLength())
84 Обновляет DeltaTime операцией *= с PlayRate
86 Возвращает AnimSequence->ExtractRootMotion(FAnimExtractContext(static_cast<double>(StartTime), true, FDeltaTimeRecord(DeltaTime), bAllowLooping && bIsLooping))
```

<a id="sym-344324"></a>

## UE::UAF::FSequencePlayerTrait::GetSyncMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 95 · function

```
void UE::UAF::FSequencePlayerTrait::GetSyncMarkers(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineSyncMarkerArray & OutSyncMarkers) const
```

AST · строки 95–107

```
97 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
98 Если (const UAnimSequence* AnimSeq = InstanceData->AnimSequence.Get())
100   Вызывает OutSyncMarkers.Reserve(AnimSeq->AuthoredSyncMarkers.Num())
102   Перебор — for (const FAnimSyncMarker& SyncMarker : AnimSeq->AuthoredSyncMarkers)
104     Вызывает OutSyncMarkers.Add(FTimelineSyncMarker(SyncMarker.MarkerName, SyncMarker.Time))
```

<a id="sym-344325"></a>

## UE::UAF::FSequencePlayerTrait::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 109 · function

```
bool UE::UAF::FSequencePlayerTrait::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

AST · строки 109–125

```
111 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
112 Если (const UAnimSequence* AnimSeq = InstanceData->AnimSequence.Get())
114   Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
116   Записывает в OutTimelineState значение FTimelineState( InstanceData->InternalTimeAccumulator, AnimSeq->GetPlayLength(), SharedData->GetPlayRate(Binding) * AnimSeq->RateScale, IsSequenceLoopingHelper(AnimSeq, SharedData->GetLoopMode(Binding))).WithDebugName(AnimSeq->GetFName())
121   Возвращает true
124 Возвращает false
```

<a id="sym-344326"></a>

## UE::UAF::FSequencePlayerTrait::GetDelta

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 127 · function

```
bool UE::UAF::FSequencePlayerTrait::GetDelta(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineDelta & OutTimelineDelta) const
```

AST · строки 127–139

```
129 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
130 Если (const UAnimSequence* AnimSeq = InstanceData->AnimSequence.Get())
132   Записывает в OutTimelineDelta значение FTimelineDelta( InstanceData->DeltaTimeRecord.Delta, InstanceData->LastAdvanceType)
135   Возвращает true
138 Возвращает false
```

<a id="sym-344327"></a>

## UE::UAF::FSequencePlayerTrait::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 141 · function

```
void UE::UAF::FSequencePlayerTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<ITimelinePlayer> & Binding,float DeltaTime,bool bDispatchEvents) const
```

AST · строки 141–165

```
143 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
146 Если (const UAnimSequence* AnimSeq = InstanceData->AnimSequence.Get())
148   Объявляет — TTraitBinding<ITimeline> TimelineTrait;
149   Вызывает Binding.GetStackInterface(TimelineTrait)
151   Объявляет — FTimelineState State;
152   Вызывает ensure(TimelineTrait.GetState(Context, State))
154   Объявляет — const float PlayRate = State.GetPlayRate();
155   Объявляет — const bool bIsLooping = State.IsLooping();
156   Объявляет — const float SequenceLength = State.GetDuration();
158   Объявляет — const float PreviousTime = InstanceData->InternalTimeAccumulator;
159   Объявляет — const float MoveDelta = DeltaTime * PlayRate;
161   Вызывает InstanceData->DeltaTimeRecord.Set(PreviousTime, MoveDelta)
163   Записывает в InstanceData->LastAdvanceType значение FAnimationRuntime::AdvanceTime(bIsLooping, MoveDelta, InstanceData->InternalTimeAccumulator, SequenceLength)
```

<a id="sym-344328"></a>

## UE::UAF::FSequencePlayerTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 167 · function

```
void UE::UAF::FSequencePlayerTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 167–184

```
169 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
170 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
173 Записывает в InstanceData->AnimSequence значение SharedData->GetAnimSequence(Binding)
175 Объявляет — float InternalTimeAccumulator = 0.0f;
176 Если (const UAnimSequence* AnimSeq = InstanceData->AnimSequence.Get())
178   Объявляет — const float StartPosition = SharedData->GetStartPosition(Binding);
179   Объявляет — const float SequenceLength = AnimSeq->GetPlayLength();
180   Записывает в InternalTimeAccumulator значение FMath::Clamp(StartPosition, 0.0f, SequenceLength)
183 Записывает в InstanceData->InternalTimeAccumulator значение InternalTimeAccumulator
```

<a id="sym-344329"></a>

## UE::UAF::FSequencePlayerTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 186 · function

```
void UE::UAF::FSequencePlayerTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 186–193

```
189 Объявляет — TTraitBinding<ITimelinePlayer> TimelinePlayerTrait;
190 Вызывает Binding.GetStackInterface(TimelinePlayerTrait)
192 Вызывает TimelinePlayerTrait.AdvanceBy(Context, TraitState.GetDeltaTime(), true)
```

<a id="sym-344330"></a>

## UE::UAF::FSequencePlayerTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 195 · function

```
void UE::UAF::FSequencePlayerTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 195–202

```
197 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
199 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
201 Вызывает Collector.AddReferencedObject(InstanceData->AnimSequence)
```

<a id="sym-344331"></a>

## UE::UAF::FSequencePlayerTrait::GetNotifies

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.cpp, строка 204 · function

```
void UE::UAF::FSequencePlayerTrait::GetNotifies(FExecutionContext & Context,const TTraitBinding<INotifySource> & Binding,float StartPosition,float Duration,bool bLooping,TArray<FAnimNotifyEventReference> & OutNotifies) const
```

AST · строки 204–216

```
206 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
207 Если (const UAnimSequence* AnimSeq = InstanceData->AnimSequence.Get())
209   Объявляет — FAnimTickRecord TickRecord;
210   Записывает в TickRecord.TimeAccumulator значение &StartPosition
211   Записывает в TickRecord.bLooping значение bLooping
212   Объявляет — FAnimNotifyContext NotifyContext(TickRecord);
213   Вызывает AnimSeq->GetAnimNotifies(StartPosition, Duration, NotifyContext)
214   Записывает в OutNotifies значение MoveTemp(NotifyContext.ActiveNotifies)
```

<a id="sym-344332"></a>

## UE::UAF::FSequencePlayerTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 46 · prototype

```
void UE::UAF::FSequencePlayerTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344321)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-344333"></a>

## UE::UAF::FSequencePlayerTrait::GetOnExtractRootMotionAttribute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 49 · prototype

```
FOnExtractRootMotionAttribute UE::UAF::FSequencePlayerTrait::GetOnExtractRootMotionAttribute(FExecutionContext & Context,const TTraitBinding<IAttributeProvider> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344322)

Комментарий исходника

```
IAttributeProvider impl
```

<a id="sym-344334"></a>

## UE::UAF::FSequencePlayerTrait::GetSyncMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 52 · prototype

```
void UE::UAF::FSequencePlayerTrait::GetSyncMarkers(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineSyncMarkerArray & OutSyncMarkers) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344324)

Комментарий исходника

```
ITimeline impl
```

<a id="sym-344335"></a>

## UE::UAF::FSequencePlayerTrait::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 53 · prototype

```
bool UE::UAF::FSequencePlayerTrait::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344325)

<a id="sym-344336"></a>

## UE::UAF::FSequencePlayerTrait::GetDelta

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 54 · prototype

```
bool UE::UAF::FSequencePlayerTrait::GetDelta(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineDelta & OutTimelineDelta) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344326)

<a id="sym-344337"></a>

## UE::UAF::FSequencePlayerTrait::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 57 · prototype

```
void UE::UAF::FSequencePlayerTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<ITimelinePlayer> & Binding,float DeltaTime,bool bDispatchEvents) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344327)

Комментарий исходника

```
ITimelinePlayer impl
```

<a id="sym-344338"></a>

## UE::UAF::FSequencePlayerTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 60 · prototype

```
void UE::UAF::FSequencePlayerTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344328)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344339"></a>

## UE::UAF::FSequencePlayerTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 61 · prototype

```
void UE::UAF::FSequencePlayerTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344329)

<a id="sym-344340"></a>

## UE::UAF::FSequencePlayerTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 64 · prototype

```
void UE::UAF::FSequencePlayerTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344330)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-344341"></a>

## UE::UAF::FSequencePlayerTrait::GetNotifies

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SequencePlayer.h, строка 67 · prototype

```
void UE::UAF::FSequencePlayerTrait::GetNotifies(FExecutionContext & Context,const TTraitBinding<INotifySource> & Binding,float StartPosition,float Duration,bool bLooping,TArray<FAnimNotifyEventReference> & OutNotifies) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344331)

Комментарий исходника

```
INotifySource impl
```

<a id="sym-344342"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 22 · function

```
FSubGraphHostTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FSubGraphHostTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 22–31

```
27 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
29 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
30 Записывает в ReferencePoseChildPtr значение Context.AllocateNodeInstance(Binding, SharedData->ReferencePoseChild)
```

<a id="sym-344343"></a>

## UE::UAF::FSubGraphHostTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 33 · function

```
uint32 UE::UAF::FSubGraphHostTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 33–37

```
35 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
36 Возвращает InstanceData->SubGraphSlots.Num()
```

<a id="sym-344344"></a>

## UE::UAF::FSubGraphHostTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 39 · function

```
void UE::UAF::FSubGraphHostTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 39–55

```
41 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
43 Перебор — for (const FSubGraphSlot& SubGraphEntry : InstanceData->SubGraphSlots)
45   Если (SubGraphEntry.State == ESlotState::ActiveWithReferencePose)
47     Вызывает Children.Add(InstanceData->ReferencePoseChildPtr)
49   Иначе
52     Вызывает Children.Add(SubGraphEntry.GraphInstance.IsValid() ? SubGraphEntry.GraphInstance->GetGraphRootPtr() : FTraitPtr())
```

<a id="sym-344345"></a>

## UE::UAF::FSubGraphHostTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 57 · function

```
void UE::UAF::FSubGraphHostTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 57–127

```
59 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
60 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
62 Объявляет — const bool bHasActiveSubGraph = InstanceData->CurrentlyActiveSubGraphIndex != INDEX_NONE;
64 Объявляет — TObjectPtr<const UUAFAnimGraph> CurrentActiveAnimationGraph;
65 Объявляет — FName CurrentActiveEntryPoint = NAME_None;
66 Если (bHasActiveSubGraph)
68   Объявляет — FSubGraphSlot& SubGraphSlot = InstanceData->SubGraphSlots[InstanceData->CurrentlyActiveSubGraphIndex];
69   Записывает в CurrentActiveAnimationGraph значение SubGraphSlot.AnimationGraph
70   Записывает в CurrentActiveEntryPoint значение SubGraphSlot.EntryPoint
72   Записывает в SubGraphSlot.bWasRelevant значение true
75 Объявляет — const TObjectPtr<const UUAFAnimGraph> DesiredAnimationGraph = SharedData->GetAnimationGraph(Binding);
76 Объявляет — const FName EntryPoint = SharedData->GetEntryPoint(Binding);
79 Объявляет — const FAnimNextGraphInstance* OwnerGraphInstance = &Binding.GetTraitPtr().GetNodeInstance()->GetOwner();
80 Цикл с условием — while (OwnerGraphInstance != nullptr)
82   Если (OwnerGraphInstance->UsesAnimationGraph(DesiredAnimationGraph) && OwnerGraphInstance->UsesEntryPoint(EntryPoint))
84     Завершает вызов без значения
87   Записывает в OwnerGraphInstance значение OwnerGraphInstance->GetParentGraphInstance()
90 Если (!bHasActiveSubGraph || CurrentActiveAnimationGraph != DesiredAnimationGraph || CurrentActiveEntryPoint != EntryPoint)
93   Объявляет — int32 FreeSlotIndex = INDEX_NONE;
95   Объявляет — const int32 NumSubGraphSlots = InstanceData->SubGraphSlots.Num();
96   Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSubGraphSlots; ++SlotIndex)
98     Если (InstanceData->SubGraphSlots[SlotIndex].State == ESlotState::Inactive)
101       Записывает в FreeSlotIndex значение SlotIndex
102       Выходит из ближайшего цикла или switch — break;
106   Если (FreeSlotIndex == INDEX_NONE)
109     Записывает в FreeSlotIndex значение InstanceData->SubGraphSlots.AddDefaulted()
112   Объявляет — FSubGraphSlot& SubGraphSlot = InstanceData->SubGraphSlots[FreeSlotIndex];
113   Записывает в SubGraphSlot.AnimationGraph значение DesiredAnimationGraph
114   Записывает в SubGraphSlot.State значение DesiredAnimationGraph ? ESlotState::ActiveWithGraph : ESlotState::ActiveWithReferencePose
115   Записывает в SubGraphSlot.EntryPoint значение EntryPoint
117   Объявляет — const int32 OldChildIndex = InstanceData->CurrentlyActiveSubGraphIndex;
118   Объявляет — const int32 NewChildIndex = FreeSlotIndex;
120   Записывает в InstanceData->CurrentlyActiveSubGraphIndex значение FreeSlotIndex
122   Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
123   Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
125   Вызывает DiscreteBlendTrait.OnBlendTransition(Context, OldChildIndex, NewChildIndex)
```

<a id="sym-344346"></a>

## UE::UAF::FSubGraphHostTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 129 · function

```
void UE::UAF::FSubGraphHostTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 129–165

```
131 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
133 Объявляет — const int32 NumSubGraphs = InstanceData->SubGraphSlots.Num();
134 Если (NumSubGraphs == 0)
136   Завершает вызов без значения
139 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
140 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
142 Цикл — for (int32 SubGraphIndex = 0; SubGraphIndex < NumSubGraphs; ++SubGraphIndex)
144   Объявляет — const FSubGraphSlot& SubGraphSlot = InstanceData->SubGraphSlots[SubGraphIndex];
145   Если (SubGraphSlot.AnimationGraph == nullptr || !SubGraphSlot.GraphInstance.IsValid())
147     Переходит к следующей итерации — continue;
150   Объявляет — const float BlendWeight = DiscreteBlendTrait.GetBlendWeight(Context, SubGraphIndex);
151   Объявляет — const bool bGraphHasNeverUpdated = SubGraphSlot.GraphInstance.IsValid() && !SubGraphSlot.GraphInstance->HasUpdated();
153   Объявляет — FTraitUpdateState SubGraphTraitState = TraitState .WithWeight(BlendWeight) .AsBlendingOut(SubGraphIndex != InstanceData->CurrentlyActiveSubGraphIndex) .AsNewlyRelevant(!SubGraphSlot.bWasRelevant || bGraphHasNeverUpdated);
158   Если (SubGraphSlot.GraphInstance.IsValid())
160     Вызывает SubGraphSlot.GraphInstance->MarkAsUpdated()
163   Вызывает TraversalQueue.Push(SubGraphSlot.GraphInstance->GetGraphRootPtr(), SubGraphTraitState)
```

<a id="sym-344347"></a>

## UE::UAF::FSubGraphHostTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 167 · function

```
float UE::UAF::FSubGraphHostTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 167–184

```
169 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
171 Если (ChildIndex == InstanceData->CurrentlyActiveSubGraphIndex)
173   Возвращает 1.0f
175 Иначе
175   Если (InstanceData->SubGraphSlots.IsValidIndex(ChildIndex))
177     Возвращает 0.0f
179   Иначе
182     Возвращает -1.0f
```

<a id="sym-344348"></a>

## UE::UAF::FSubGraphHostTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 186 · function

```
int32 UE::UAF::FSubGraphHostTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

AST · строки 186–191

```
188 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
190 Возвращает InstanceData->CurrentlyActiveSubGraphIndex
```

<a id="sym-344349"></a>

## UE::UAF::FSubGraphHostTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 193 · function

```
void UE::UAF::FSubGraphHostTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

AST · строки 193–203

```
195 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
196 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
199 Вызывает DiscreteBlendTrait.OnBlendInitiated(Context, NewChildIndex)
202 Вызывает DiscreteBlendTrait.OnBlendTerminated(Context, OldChildIndex)
```

<a id="sym-344350"></a>

## UE::UAF::FSubGraphHostTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 205 · function

```
void UE::UAF::FSubGraphHostTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 205–225

```
207 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
209 Если (InstanceData->SubGraphSlots.IsValidIndex(ChildIndex))
212   Объявляет — FSubGraphSlot& SubGraphEntry = InstanceData->SubGraphSlots[ChildIndex];
214   Если (SubGraphEntry.State == ESlotState::ActiveWithGraph)
216     Объявляет — FAnimNextGraphInstance& Owner = Binding.GetTraitPtr().GetNodeInstance()->GetOwner();
217     Записывает в SubGraphEntry.GraphInstance значение SubGraphEntry.AnimationGraph->AllocateInstance( { .SystemReference = Owner.GetModuleInstance()->GetReference(), .ParentGraphInstance = Owner.AsShared(), .EntryPoint = SubGraphEntry.EntryPoint })
```

<a id="sym-344351"></a>

## UE::UAF::FSubGraphHostTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 227 · function

```
void UE::UAF::FSubGraphHostTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 227–244

```
229 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
231 Если (InstanceData->SubGraphSlots.IsValidIndex(ChildIndex))
234   Объявляет — FSubGraphSlot& SubGraphEntry = InstanceData->SubGraphSlots[ChildIndex];
236   Если (SubGraphEntry.State == ESlotState::ActiveWithGraph)
238     Вызывает SubGraphEntry.GraphInstance.Reset()
241   Записывает в SubGraphEntry.State значение ESlotState::Inactive
242   Записывает в SubGraphEntry.bWasRelevant значение false
```

<a id="sym-344352"></a>

## UE::UAF::FSubGraphHostTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.cpp, строка 246 · function

```
void UE::UAF::FSubGraphHostTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 246–260

```
248 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
250 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
252 Перебор — for (FSubGraphSlot& SubGraphEntry : InstanceData->SubGraphSlots)
254   Вызывает Collector.AddReferencedObject(SubGraphEntry.AnimationGraph)
255   Если (FAnimNextGraphInstance* ImplPtr = SubGraphEntry.GraphInstance.Get())
257     Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), ImplPtr)
```

<a id="sym-344353"></a>

## UE::UAF::FSubGraphHostTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 56 · prototype

```
void UE::UAF::FSubGraphHostTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344354"></a>

## UE::UAF::FSubGraphHostTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 70 · prototype

```
void UE::UAF::FSubGraphHostTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344345)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344355"></a>

## UE::UAF::FSubGraphHostTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 73 · prototype

```
void UE::UAF::FSubGraphHostTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344346)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-344356"></a>

## UE::UAF::FSubGraphHostTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 76 · prototype

```
uint32 UE::UAF::FSubGraphHostTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344343)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-344357"></a>

## UE::UAF::FSubGraphHostTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 77 · prototype

```
void UE::UAF::FSubGraphHostTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344344)

<a id="sym-344358"></a>

## UE::UAF::FSubGraphHostTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 80 · prototype

```
float UE::UAF::FSubGraphHostTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344347)

Комментарий исходника

```
IDiscreteBlend impl
```

<a id="sym-344359"></a>

## UE::UAF::FSubGraphHostTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 81 · prototype

```
int32 UE::UAF::FSubGraphHostTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344348)

<a id="sym-344360"></a>

## UE::UAF::FSubGraphHostTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 82 · prototype

```
void UE::UAF::FSubGraphHostTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344349)

<a id="sym-344361"></a>

## UE::UAF::FSubGraphHostTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 83 · prototype

```
void UE::UAF::FSubGraphHostTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344350)

<a id="sym-344362"></a>

## UE::UAF::FSubGraphHostTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 84 · prototype

```
void UE::UAF::FSubGraphHostTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344351)

<a id="sym-344363"></a>

## UE::UAF::FSubGraphHostTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SubGraphHost.h, строка 87 · prototype

```
void UE::UAF::FSubGraphHostTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344352)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-344364"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.cpp, строка 22 · function

```
FSynchronizeUsingGroupsTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FSynchronizeUsingGroupsTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 22–34

```
27 Записывает в SyncGroupComponent значение &Context.GetOrAddComponent<FSyncGroupGraphInstanceComponent>()
31 Объявляет — FTraitBinding BaseTrait;
32 Вызывает ensure(Binding.GetStackBaseTrait(BaseTrait))
33 Записывает в bHasTimelinePlayer значение BaseTrait.HasInterface<ITimelinePlayer>()
```

<a id="sym-344365"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::FInstanceData::Destruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.cpp, строка 36 · function

```
void UE::UAF::FSynchronizeUsingGroupsTrait::FInstanceData::Destruct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Границы Ctags · строки 36–42

```
38 Если (!UniqueGroupName.IsNone())
40   Вызывает SyncGroupComponent->ReleaseUniqueGroupName(UniqueGroupName)
```

<a id="sym-344366"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.cpp, строка 44 · function

```
void UE::UAF::FSynchronizeUsingGroupsTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 44–51

```
46 Вызывает IUpdate::OnBecomeRelevant(Context, Binding, TraitState)
48 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
50 Записывает в InstanceData->bHasReachedFullWeight значение false
```

<a id="sym-344367"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.cpp, строка 53 · function

```
void UE::UAF::FSynchronizeUsingGroupsTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 53–87

```
55 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
57 Если (!InstanceData->bHasTimelinePlayer)
60   Вызывает UAF_TRAIT_LOG(Warning, TEXT("FSynchronizeUsingGroupsTrait::PreUpdate: Could not synchronize - No valid timeline player beneath us on the trait stack."))
61   Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
62   Завершает вызов без значения
65 Объявляет — TTraitBinding<IGroupSynchronization> GroupSyncTrait;
66 Вызывает Binding.GetStackInterface(GroupSyncTrait)
68 Объявляет — const FSyncGroupParameters GroupParameters = GroupSyncTrait.GetGroupParameters(Context);
69 Объявляет — const bool bHasGroupName = !GroupParameters.GroupName.IsNone();
73 Записывает в InstanceData->bFreezeTimeline значение bHasGroupName
74 Обновляет InstanceData->bHasReachedFullWeight операцией |= с FAnimWeight::IsFullWeight(TraitState.GetTotalWeight())
77 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
79 Если (!bHasGroupName)
82   Завершает вызов без значения
86 Вызывает InstanceData->SyncGroupComponent->RegisterWithGroup(GroupParameters, Binding.GetTraitPtr(), TraitState)
```

<a id="sym-344368"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::GetGroupParameters

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.cpp, строка 89 · function

```
FSyncGroupParameters UE::UAF::FSynchronizeUsingGroupsTrait::GetGroupParameters(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding) const
```

AST · строки 89–133

```
91 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
92 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
94 Объявляет — FName GroupName;
95 Объявляет — EAnimGroupSynchronizationRole GroupRole = SharedData->GetGroupRole(Binding);
96 Объявляет — EAnimGroupSynchronizationMode SyncMode = SharedData->GetSyncMode(Binding);
98 Выбор ветви — switch (SyncMode)
100   Ветка EAnimGroupSynchronizationMode::NoSynchronization
101     Записывает в GroupName значение NAME_None
102     Выходит из ближайшего цикла или switch — break;
103   Ветка EAnimGroupSynchronizationMode::SynchronizeUsingGroupName
104     Записывает в GroupName значение SharedData->GetGroupName(Binding)
105     Выходит из ближайшего цикла или switch — break;
106   Ветка EAnimGroupSynchronizationMode::SynchronizeUsingUniqueGroupName
107     Если (InstanceData->UniqueGroupName.IsNone())
109       Записывает в InstanceData->UniqueGroupName значение InstanceData->SyncGroupComponent->CreateUniqueGroupName()
112     Записывает в GroupName значение InstanceData->UniqueGroupName
113     Выходит из ближайшего цикла или switch — break;
118 Если (GroupRole == EAnimGroupSynchronizationRole::TransitionLeader || GroupRole == EAnimGroupSynchronizationRole::TransitionFollower)
120   Если (InstanceData->bHasReachedFullWeight)
122     Записывает в GroupName значение NAME_None
126 Объявляет — FSyncGroupParameters Parameters;
127 Записывает в Parameters.GroupName значение GroupName
128 Записывает в Parameters.GroupRole значение GroupRole
129 Записывает в Parameters.SyncMode значение SyncMode
130 Записывает в Parameters.bMatchSyncPoint значение SharedData->GetbMatchSyncPoint(Binding)
132 Возвращает Parameters
```

<a id="sym-344369"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.cpp, строка 135 · function

```
void UE::UAF::FSynchronizeUsingGroupsTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding,float DeltaTime,bool bDispatchEvents) const
```

AST · строки 135–153

```
137 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
139 Если (!InstanceData->bHasTimelinePlayer)
141   Завершает вызов без значения
145 Записывает в InstanceData->bFreezeTimeline значение false
147 Объявляет — TTraitBinding<ITimelinePlayer> TimelinePlayerTrait;
148 Вызывает Binding.GetStackInterface(TimelinePlayerTrait)
150 Вызывает TimelinePlayerTrait.AdvanceBy(Context, DeltaTime, bDispatchEvents)
152 Записывает в InstanceData->bFreezeTimeline значение true
```

<a id="sym-344370"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.cpp, строка 155 · function

```
void UE::UAF::FSynchronizeUsingGroupsTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<ITimelinePlayer> & Binding,float DeltaTime,bool bDispatchEvents) const
```

AST · строки 155–164

```
157 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
158 Если (InstanceData->bFreezeTimeline)
160   Завершает вызов без значения
163 Вызывает ITimelinePlayer::AdvanceBy(Context, Binding, DeltaTime, bDispatchEvents)
```

<a id="sym-344371"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::GetFactoryParams

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.cpp, строка 166 · function

```
void UE::UAF::FSynchronizeUsingGroupsTrait::GetFactoryParams(FExecutionContext & Context,const TTraitBinding<IGraphFactory> & Binding,FGraphAssetHandleConstView InAssetData,FAnimNextFactoryParams & InOutParams) const
```

AST · строки 166–185

```
168 Вызывает IGraphFactory::GetFactoryParams(Context, Binding, InAssetData, InOutParams)
170 Объявляет — TTraitBinding<IGroupSynchronization> GroupSyncTrait;
171 Вызывает Binding.GetStackInterface(GroupSyncTrait)
173 Объявляет — const FSyncGroupParameters GroupParameters = GroupSyncTrait.GetGroupParameters(Context);
176 Если (GroupParameters.SyncMode != EAnimGroupSynchronizationMode::NoSynchronization)
178   Объявляет — FSynchronizeUsingGroupsData SynchronizeUsingGroups;
179   Записывает в SynchronizeUsingGroups.GroupName значение GroupParameters.GroupName
180   Записывает в SynchronizeUsingGroups.GroupRole значение GroupParameters.GroupRole
181   Записывает в SynchronizeUsingGroups.SyncMode значение GroupParameters.SyncMode
182   Записывает в SynchronizeUsingGroups.bMatchSyncPoint значение GroupParameters.bMatchSyncPoint
183   Вызывает InOutParams.AddTrait(ETraitVariableMapping::All, 0, SynchronizeUsingGroups)
```

<a id="sym-344372"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.h, строка 30 · prototype

```
void UE::UAF::FSynchronizeUsingGroupsTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-344373"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::FInstanceData::Destruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.h, строка 31 · prototype

```
void UE::UAF::FSynchronizeUsingGroupsTrait::FInstanceData::Destruct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0345.md#sym-344365)

<a id="sym-344374"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::MultipleInstanceSupport

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.h, строка 46 · function

```
bool UE::UAF::FSynchronizeUsingGroupsTrait::MultipleInstanceSupport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-344375"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.h, строка 50 · prototype

```
void UE::UAF::FSynchronizeUsingGroupsTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344366)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-344376"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.h, строка 51 · prototype

```
void UE::UAF::FSynchronizeUsingGroupsTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344367)

<a id="sym-344377"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::GetGroupParameters

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.h, строка 54 · prototype

```
FSyncGroupParameters UE::UAF::FSynchronizeUsingGroupsTrait::GetGroupParameters(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344368)

Комментарий исходника

```
IGroupSynchronization impl
```

<a id="sym-344378"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.h, строка 55 · prototype

```
void UE::UAF::FSynchronizeUsingGroupsTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding,float DeltaTime,bool bDispatchEvents) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344369)

<a id="sym-344379"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.h, строка 58 · prototype

```
void UE::UAF::FSynchronizeUsingGroupsTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<ITimelinePlayer> & Binding,float DeltaTime,bool bDispatchEvents) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344370)

Комментарий исходника

```
ITimelinePlayer impl
```

<a id="sym-344380"></a>

## UE::UAF::FSynchronizeUsingGroupsTrait::GetFactoryParams

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Traits/SynchronizeUsingGroups.h, строка 61 · prototype

```
void UE::UAF::FSynchronizeUsingGroupsTrait::GetFactoryParams(FExecutionContext & Context,const TTraitBinding<IGraphFactory> & Binding,FGraphAssetHandleConstView AssetHandle,FAnimNextFactoryParams & InOutParams) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344371)

Комментарий исходника

```
IGraphFactory impl
```

<a id="sym-344381"></a>

## FUAFGraphFactoryAsset_Graph::FUAFGraphFactoryAsset_Graph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 19 · prototype

```
FUAFGraphFactoryAsset_Graph::FUAFGraphFactoryAsset_Graph()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344382"></a>

## FUAFGraphFactoryAsset_Graph::FUAFGraphFactoryAsset_Graph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 20 · function

```
FUAFGraphFactoryAsset_Graph::FUAFGraphFactoryAsset_Graph(const UUAFAnimGraph * Graph)
```

AST · строки 20–20

```
20 Инициализирует — : AnimationGraph(Graph)
20 Пустое тело функции.
```

<a id="sym-344383"></a>

## FUAFGraphFactoryAsset_Graph::Validate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 22 · function

```
bool FUAFGraphFactoryAsset_Graph::Validate() const
```

Результат определяет оператор != для левого операнда AnimationGraph и правого операнда nullptr.

AST · строки 22–22

```
22 Возвращает AnimationGraph != nullptr
```

<a id="sym-344384"></a>

## FUAFGraphFactoryAsset_Graph::GetObjectReferences

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 24 · function

```
void FUAFGraphFactoryAsset_Graph::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

Передаёт управление OutReferencedObjects.Add с аргументами AnimationGraph. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает OutReferencedObjects.Add(AnimationGraph)
```

<a id="sym-344385"></a>

## FUAFGraphFactoryAsset_Animation::FUAFGraphFactoryAsset_Animation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 42 · function

```
FUAFGraphFactoryAsset_Animation::FUAFGraphFactoryAsset_Animation(const UAnimSequence * AnimSequence)
```

Выполняет присваивание AnimationSequence из AnimSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в AnimationSequence значение AnimSequence
```

<a id="sym-344386"></a>

## FUAFGraphFactoryAsset_Animation::FUAFGraphFactoryAsset_Animation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 43 · prototype

```
FUAFGraphFactoryAsset_Animation::FUAFGraphFactoryAsset_Animation()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344387"></a>

## FUAFGraphFactoryAsset_Animation::Validate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 45 · function

```
bool FUAFGraphFactoryAsset_Animation::Validate() const
```

Результат определяет оператор != для левого операнда AnimationSequence и правого операнда nullptr.

AST · строки 45–45

```
45 Возвращает AnimationSequence != nullptr
```

<a id="sym-344388"></a>

## FUAFGraphFactoryAsset_Animation::GetObjectReferences

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 47 · function

```
void FUAFGraphFactoryAsset_Animation::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

Передаёт управление OutReferencedObjects.Add с аргументами AnimationSequence. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает OutReferencedObjects.Add(AnimationSequence)
```

<a id="sym-344389"></a>

## FUAFGraphFactoryAsset_Animation::CalculateStartTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 49 · function

```
float FUAFGraphFactoryAsset_Animation::CalculateStartTime() const
```

AST · строки 49–77

```
51 Объявляет — float StartTime = 0.0f;
52 Объявляет — float Duration = AnimationSequence != nullptr ? AnimationSequence->GetPlayLength() : 0.0f;
53 Объявляет — bool IsLooping = LoopMode == UE::UAF::EAnimAssetLoopMode::ForceLoop || (LoopMode == UE::UAF::EAnimAssetLoopMode::Auto && AnimationSequence != nullptr && AnimationSequence->bLoop);
54 Выбор ветви — switch (StartTimeType)
56   Ветка EAnimationStartTimeType::TimeInSeconds
57     Записывает в StartTime значение StartTimeSeconds
58     Выходит из ближайшего цикла или switch — break;
60   Ветка EAnimationStartTimeType::TimePercent
61     Записывает в StartTime значение Duration > UE_SMALL_NUMBER ? StartTimePercent * Duration * 0.01f : 0.0f
62     Выходит из ближайшего цикла или switch — break;
64   Ветка default
65     Вызывает checkNoEntry()
69 Если (IsLooping)
71   Возвращает FMath::Max(StartTime, 0.0f)
73 Иначе
75   Возвращает FMath::Clamp(StartTime, 0.0f, Duration)
```

<a id="sym-344390"></a>

## FUAFGraphFactoryAsset_BlendSpace::FUAFGraphFactoryAsset_BlendSpace

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 103 · function

```
FUAFGraphFactoryAsset_BlendSpace::FUAFGraphFactoryAsset_BlendSpace(const UBlendSpace * BlendSpace)
```

AST · строки 103–103

```
103 Инициализирует — : BlendSpace(BlendSpace)
103 Пустое тело функции.
```

<a id="sym-344391"></a>

## FUAFGraphFactoryAsset_BlendSpace::FUAFGraphFactoryAsset_BlendSpace

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 104 · prototype

```
FUAFGraphFactoryAsset_BlendSpace::FUAFGraphFactoryAsset_BlendSpace()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344392"></a>

## FUAFGraphFactoryAsset_BlendSpace::Validate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 106 · function

```
bool FUAFGraphFactoryAsset_BlendSpace::Validate() const
```

Результат определяет оператор != для левого операнда BlendSpace и правого операнда nullptr.

AST · строки 106–106

```
106 Возвращает BlendSpace != nullptr
```

<a id="sym-344393"></a>

## FUAFGraphFactoryAsset_BlendSpace::GetObjectReferences

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Asset/UAFAnimGraphAssetData.h, строка 108 · function

```
void FUAFGraphFactoryAsset_BlendSpace::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

Передаёт управление OutReferencedObjects.Add с аргументами BlendSpace. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает OutReferencedObjects.Add(BlendSpace)
```

<a id="sym-344394"></a>

## UE::UAF::FEvaluationProgram::FEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 29 · prototype

```
UE::UAF::FEvaluationProgram::FEvaluationProgram()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344395"></a>

## UE::UAF::FEvaluationProgram::FEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 32 · prototype

```
UE::UAF::FEvaluationProgram::FEvaluationProgram(FEvaluationProgram &&)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344396"></a>

## UE::UAF::FEvaluationProgram::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 33 · prototype

```
FEvaluationProgram & UE::UAF::FEvaluationProgram::operator =(FEvaluationProgram &&)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-344397"></a>

## UE::UAF::FEvaluationProgram::IsEmpty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 36 · prototype

```
UE_API bool UE::UAF::FEvaluationProgram::IsEmpty() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343193)

Комментарий исходника

```
Returns whether or not this program is empty
```

<a id="sym-344398"></a>

## UE::UAF::FEvaluationProgram::AppendTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 42 · prototype

```
void UE::UAF::FEvaluationProgram::AppendTask(TaskType && Task)
```

[Разбор связанной реализации](symbols-0345.md#sym-344404)

Комментарий исходника

```
Appends a new task into the program, tasks mutate state in the order they have been appended in
This means that child nodes need to evaluate first, tasks will usually be appended in IEvaluate::PostEvaluate
Tasks are moved into their final memory location, caller can allocate the task anywhere, it is no longer needed after this operation
```

<a id="sym-344399"></a>

## UE::UAF::FEvaluationProgram::AppendTaskPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 46 · prototype

```
void UE::UAF::FEvaluationProgram::AppendTaskPtr(const TSharedPtr<TaskType> & TaskPtr)
```

[Разбор связанной реализации](symbols-0345.md#sym-344405)

Комментарий исходника

```
Same as above, but uses TaskType copy constructor to move the task into the program.
```

<a id="sym-344400"></a>

## UE::UAF::FEvaluationProgram::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 49 · prototype

```
UE_API void UE::UAF::FEvaluationProgram::Execute(FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343194)

Комментарий исходника

```
Executes the current program on the provided virtual machine
```

<a id="sym-344401"></a>

## UE::UAF::FEvaluationProgram::ToString

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 52 · prototype

```
UE_API FString UE::UAF::FEvaluationProgram::ToString() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343195)

Комментарий исходника

```
Returns the program as a string suitable for debug purposes
```

<a id="sym-344402"></a>

## UE::UAF::FEvaluationProgram::FEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 57 · prototype

```
UE::UAF::FEvaluationProgram::FEvaluationProgram(const FEvaluationProgram &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-344403"></a>

## UE::UAF::FEvaluationProgram::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 58 · prototype

```
FEvaluationProgram & UE::UAF::FEvaluationProgram::operator =(const FEvaluationProgram &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-344404"></a>

## UE::UAF::FEvaluationProgram::AppendTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 68 · function

```
void UE::UAF::FEvaluationProgram::AppendTask(TaskType && Task)
```

AST · строки 68–75

```
70 Операция — static_assert(std::is_base_of<FAnimNextEvaluationTask, TaskType>::value, "Task type must derive from FAnimNextEvaluationTask");
73 Объявляет — TSharedPtr<FAnimNextEvaluationTask> TaskCopy = MakeShared<TaskType>(MoveTemp(Task));
74 Вызывает Tasks.Add(MoveTemp(TaskCopy))
```

<a id="sym-344405"></a>

## UE::UAF::FEvaluationProgram::AppendTaskPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationProgram.h, строка 78 · function

```
void UE::UAF::FEvaluationProgram::AppendTaskPtr(const TSharedPtr<TaskType> & TaskPtr)
```

AST · строки 78–83

```
80 Операция — static_assert(std::is_base_of<FAnimNextEvaluationTask, TaskType>::value, "Task type must derive from FAnimNextEvaluationTask");
82 Вызывает Tasks.Add(TaskPtr)
```

<a id="sym-344406"></a>

## FAnimNextEvaluationTask::~FAnimNextEvaluationTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTask.h, строка 32 · function

```
FAnimNextEvaluationTask::~FAnimNextEvaluationTask()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-344407"></a>

## FAnimNextEvaluationTask::GetStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTask.h, строка 35 · function

```
const UScriptStruct * FAnimNextEvaluationTask::GetStruct() const
```

Возвращает результат FAnimNextEvaluationTask::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FAnimNextEvaluationTask::StaticStruct()
```

<a id="sym-344408"></a>

## FAnimNextEvaluationTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTask.h, строка 38 · function

```
void FAnimNextEvaluationTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 38–38

```
38 Вызывает LowLevelFatalError(TEXT("Pure virtual not implemented (FAnimNextEvaluationTask::Execute)"))
```

<a id="sym-344409"></a>

## UE::UAF::FEvaluationTaskContext::FEvaluationTaskContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTaskContext.h, строка 24 · prototype

```
UE_API UE::UAF::FEvaluationTaskContext::FEvaluationTaskContext()
```

[Разбор связанной реализации](symbols-0344.md#sym-343196)

<a id="sym-344410"></a>

## UE::UAF::FEvaluationTaskContext::FEvaluationTaskContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTaskContext.h, строка 25 · prototype

```
UE_API UE::UAF::FEvaluationTaskContext::FEvaluationTaskContext(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName)
```

[Разбор связанной реализации](symbols-0344.md#sym-343197)

<a id="sym-344411"></a>

## UE::UAF::FEvaluationTaskContext::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTaskContext.h, строка 28 · prototype

```
UE_API bool UE::UAF::FEvaluationTaskContext::IsValid() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343204)

Комментарий исходника

```
Returns whether or not this context is valid
```

<a id="sym-344412"></a>

## UE::UAF::FEvaluationTaskContext::GetSetBinding

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTaskContext.h, строка 31 · prototype

```
UE_API const UAbstractSkeletonSetBinding * UE::UAF::FEvaluationTaskContext::GetSetBinding() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343198)

Комментарий исходника

```
Returns the abstract skeleton set binding asset we are evaluating with (or nullptr if we aren't valid)
```

<a id="sym-344413"></a>

## UE::UAF::FEvaluationTaskContext::GetSkeleton

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTaskContext.h, строка 34 · prototype

```
UE_API const USkeleton * UE::UAF::FEvaluationTaskContext::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343199)

Комментарий исходника

```
Returns the concrete skeleton we are evaluating with (or nullptr if we aren't valid)
```

<a id="sym-344414"></a>

## UE::UAF::FEvaluationTaskContext::GetSkeletalMesh

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTaskContext.h, строка 37 · prototype

```
UE_API const USkeletalMesh * UE::UAF::FEvaluationTaskContext::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343200)

Комментарий исходника

```
Returns the skeletal mesh we are evaluating with, may be nullptr)
```

<a id="sym-344415"></a>

## UE::UAF::FEvaluationTaskContext::GetNamedSet

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTaskContext.h, строка 40 · prototype

```
UE_API const FAttributeNamedSetPtr & UE::UAF::FEvaluationTaskContext::GetNamedSet() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343201)

Комментарий исходника

```
Returns the named set we are currently evaluating with (or nullptr if we aren't valid)
```

<a id="sym-344416"></a>

## UE::UAF::FEvaluationTaskContext::SetNamedSet

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTaskContext.h, строка 44 · prototype

```
UE_API bool UE::UAF::FEvaluationTaskContext::SetNamedSet(FName SetName)
```

[Разбор связанной реализации](symbols-0344.md#sym-343202)

Комментарий исходника

```
Sets the named set
Returns true if we succeeded and the set exists in the current binding, false otherwise
```

<a id="sym-344417"></a>

## UE::UAF::FEvaluationTaskContext::GetDefaultAttributeValues

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationTaskContext.h, строка 47 · prototype

```
UE_API const FValueBundlePtr & UE::UAF::FEvaluationTaskContext::GetDefaultAttributeValues() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343203)

Комментарий исходника

```
Returns the default attribute values for the current named set (or nullptr if we aren't valid)
```

<a id="sym-344418"></a>

## UE::UAF::GetTypeID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 37 · function

```
uint32 UE::UAF::GetTypeID()
```

AST · строки 37–42

```
39 Операция — static_assert(sizeof(Type) != sizeof(Type), "Not implemented! See ANIM_NEXT_ENABLE_EVALUATION_STACK_USAGE for details and register your type");
41 Возвращает 0
```

<a id="sym-344419"></a>

## UE::UAF::DestructType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 46 · function

```
void UE::UAF::DestructType(void * Ptr)
```

AST · строки 46–49

```
48 Вызывает reinterpret_cast<Type*>(Ptr)->~Type()
```

<a id="sym-344420"></a>

## UE::UAF::GetTypeDestructor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 52 · function

```
TFunction<void (void *)> UE::UAF::GetTypeDestructor()
```

AST · строки 52–62

```
54 Если (std::is_trivially_destructible_v<Type>)
56   Возвращает TFunction<void(void*)>()
58 Иначе
60   Возвращает TFunction<void(void*)>(&DestructType<Type>)
```

<a id="sym-344421"></a>

## UE::UAF::FEvaluationVMStackName::FEvaluationVMStackName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 72 · function

```
UE::UAF::FEvaluationVMStackName::FEvaluationVMStackName(const FName & InName)
```

AST · строки 72–75

```
73 Инициализирует — : Name(InName) , NameHash(GetTypeHash(InName))
75 Пустое тело функции.
```

<a id="sym-344422"></a>

## UE::UAF::FEvaluationVMStackEntry::GetValuePtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 105 · function

```
void * UE::UAF::FEvaluationVMStackEntry::GetValuePtr()
```

AST · строки 105–105

```
105 Возвращает reinterpret_cast<uint8*>(this) + sizeof(FEvaluationVMStackEntry)
```

<a id="sym-344423"></a>

## UE::UAF::FEvaluationVMStackEntry::GetValuePtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 106 · function

```
const void * UE::UAF::FEvaluationVMStackEntry::GetValuePtr() const
```

AST · строки 106–106

```
106 Возвращает reinterpret_cast<const uint8*>(this) + sizeof(FEvaluationVMStackEntry)
```

<a id="sym-344424"></a>

## UE::UAF::FEvaluationVMStack::FEvaluationVMStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 132 · prototype

```
UE::UAF::FEvaluationVMStack::FEvaluationVMStack()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344425"></a>

## UE::UAF::FEvaluationVMStack::FEvaluationVMStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 135 · prototype

```
UE::UAF::FEvaluationVMStack::FEvaluationVMStack(const FEvaluationVMStack &)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-344426"></a>

## UE::UAF::FEvaluationVMStack::FEvaluationVMStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 136 · prototype

```
UE::UAF::FEvaluationVMStack::FEvaluationVMStack(FEvaluationVMStack &&)
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344427"></a>

## UE::UAF::FEvaluationVMStack::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 137 · prototype

```
FEvaluationVMStack & UE::UAF::FEvaluationVMStack::operator =(const FEvaluationVMStack &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-344428"></a>

## UE::UAF::FEvaluationVMStack::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 138 · prototype

```
FEvaluationVMStack & UE::UAF::FEvaluationVMStack::operator =(FEvaluationVMStack &&)
```

Явное объявление · строки 138–138

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-344429"></a>

## UE::UAF::FEvaluationVMStack::~FEvaluationVMStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 141 · prototype

```
UE_API UE::UAF::FEvaluationVMStack::~FEvaluationVMStack()
```

[Разбор связанной реализации](symbols-0344.md#sym-343205)

Комментарий исходника

```
The destructor will free remaining entries
```

<a id="sym-344430"></a>

## UE::UAF::FEvaluationVM::FEvaluationVM

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 154 · prototype

```
UE_API UE::UAF::FEvaluationVM::FEvaluationVM(EEvaluationFlags InEvaluationFlags,const FReferencePose & InReferencePose,int32 InCurrentLOD)
```

Реализация для этой записи пока не установлена.

<a id="sym-344431"></a>

## UE::UAF::FEvaluationVM::FEvaluationVM

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 155 · prototype

```
UE_API UE::UAF::FEvaluationVM::FEvaluationVM(EEvaluationFlags EvaluationFlags,TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName,int32 CurrentLOD)
```

[Разбор связанной реализации](symbols-0344.md#sym-343207)

<a id="sym-344432"></a>

## UE::UAF::FEvaluationVM::FEvaluationVM

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 158 · prototype

```
UE_API UE::UAF::FEvaluationVM::FEvaluationVM(EEvaluationFlags InEvaluationFlags,const FReferencePose & IReferencePose,const UAbstractSkeletonSetBinding * SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName,int32 InCurrentLOD)
```

[Разбор связанной реализации](symbols-0344.md#sym-343208)

Комментарий исходника

```
REMOVE ME: Exclusively for testing that before/after yields the same results
```

<a id="sym-344433"></a>

## UE::UAF::FEvaluationVM::FEvaluationVM

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 161 · prototype

```
UE::UAF::FEvaluationVM::FEvaluationVM(FEvaluationVM &&)
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344434"></a>

## UE::UAF::FEvaluationVM::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 162 · prototype

```
FEvaluationVM & UE::UAF::FEvaluationVM::operator =(FEvaluationVM &&)
```

Явное объявление · строки 162–162

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-344435"></a>

## UE::UAF::FEvaluationVM::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 165 · prototype

```
UE_API bool UE::UAF::FEvaluationVM::IsValid() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343209)

Комментарий исходника

```
Returns true if we are fully initialized
```

<a id="sym-344436"></a>

## UE::UAF::FEvaluationVM::GetFlags

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 168 · function

```
EEvaluationFlags UE::UAF::FEvaluationVM::GetFlags() const
```

AST · строки 168–168

```
168 Возвращает EvaluationFlags
```

<a id="sym-344437"></a>

## UE::UAF::FEvaluationVM::PushValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 172 · prototype

```
void UE::UAF::FEvaluationVM::PushValue(const FEvaluationVMStackName & StackName,ValueType && Value)
```

[Разбор связанной реализации](symbols-0345.md#sym-344457)

Комментарий исходника

```
Pushes and moves the specified value on its evaluation stack
```

<a id="sym-344438"></a>

## UE::UAF::FEvaluationVM::PopValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 177 · prototype

```
bool UE::UAF::FEvaluationVM::PopValue(const FEvaluationVMStackName & StackName,ValueType & OutValue)
```

[Разбор связанной реализации](symbols-0345.md#sym-344458)

Комментарий исходника

```
Pops the top value from the evaluation stack
Returns true if the stack was not empty and a value is returned, false otherwise
```

<a id="sym-344439"></a>

## UE::UAF::FEvaluationVM::PeekValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 183 · prototype

```
const ValueType * UE::UAF::FEvaluationVM::PeekValue(const FEvaluationVMStackName & StackName,uint32 Offset) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344459)

Комментарий исходника

```
Returns an immutable pointer to a value at some offset from the top of the evaluation stack
An offset of 0 means the top of the stack
Returns valid pointer if an entry exists, nullptr otherwise
```

<a id="sym-344440"></a>

## UE::UAF::FEvaluationVM::PeekValueMutable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 189 · prototype

```
ValueType * UE::UAF::FEvaluationVM::PeekValueMutable(const FEvaluationVMStackName & StackName,uint32 Offset)
```

[Разбор связанной реализации](symbols-0345.md#sym-344460)

Комментарий исходника

```
Returns a mutable pointer to a value at some offset from the top of the evaluation stack
An offset of 0 means the top of the stack
Returns valid pointer if an entry exists, nullptr otherwise
```

<a id="sym-344441"></a>

## UE::UAF::FEvaluationVM::Shrink

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 192 · prototype

```
UE_API void UE::UAF::FEvaluationVM::Shrink()
```

[Разбор связанной реализации](symbols-0344.md#sym-343210)

Комментарий исходника

```
Trims internal containers to only use as much memory as required to avoid slack
```

<a id="sym-344442"></a>

## UE::UAF::FEvaluationVM::MakeReferenceKeyframe

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 195 · prototype

```
UE_API FKeyframeState UE::UAF::FEvaluationVM::MakeReferenceKeyframe(bool bAdditiveKeyframe) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343211)

Комментарий исходника

```
Returns a reference keyframe (bind pose or additive identity)
```

<a id="sym-344443"></a>

## UE::UAF::FEvaluationVM::MakeUninitializedKeyframe

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 198 · prototype

```
UE_API FKeyframeState UE::UAF::FEvaluationVM::MakeUninitializedKeyframe(bool bAdditiveKeyframe) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343212)

Комментарий исходника

```
Returns an uninitialized keyframe with memory pre-allocated
```

<a id="sym-344444"></a>

## UE::UAF::FEvaluationVM::GetActiveEvaluationContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 201 · prototype

```
UE_API const FEvaluationTaskContext & UE::UAF::FEvaluationVM::GetActiveEvaluationContext() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343213)

Комментарий исходника

```
Returns the evaluation context that controls what state we produce
```

<a id="sym-344445"></a>

## UE::UAF::FEvaluationVM::GetActiveNamedSet

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 204 · prototype

```
UE_API const FAttributeNamedSetPtr & UE::UAF::FEvaluationVM::GetActiveNamedSet() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343214)

Комментарий исходника

```
Returns the named set we are currently evaluating with
```

<a id="sym-344446"></a>

## UE::UAF::FEvaluationVM::PushEvaluationContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 208 · prototype

```
UE_API bool UE::UAF::FEvaluationVM::PushEvaluationContext(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName)
```

[Разбор связанной реализации](symbols-0344.md#sym-343215)

Комментарий исходника

```
Pushes a new binding and named set to evaluate with
Returns true if we succeeded and the set exists in the specified binding, false otherwise
```

<a id="sym-344447"></a>

## UE::UAF::FEvaluationVM::PushEvaluationContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 212 · prototype

```
UE_API bool UE::UAF::FEvaluationVM::PushEvaluationContext(FName SetName)
```

[Разбор связанной реализации](symbols-0344.md#sym-343216)

Комментарий исходника

```
Pushes a new named set to evaluate with
Returns true if we succeeded and the set exists in the currently active binding, false otherwise
```

<a id="sym-344448"></a>

## UE::UAF::FEvaluationVM::PopEvaluationContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 216 · prototype

```
UE_API bool UE::UAF::FEvaluationVM::PopEvaluationContext()
```

[Разбор связанной реализации](symbols-0344.md#sym-343217)

Комментарий исходника

```
Pops the current active named set
Returns whether or not we succeeded (we need to retain at least one named set)
```

<a id="sym-344449"></a>

## UE::UAF::FEvaluationVM::GetCurrentLOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 219 · function

```
int32 UE::UAF::FEvaluationVM::GetCurrentLOD() const
```

AST · строки 219–219

```
219 Возвращает CurrentLOD
```

<a id="sym-344450"></a>

## UE::UAF::FEvaluationVM::GetTransformerMap

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 222 · prototype

```
UE_API const FValueTransformerMapPtr & UE::UAF::FEvaluationVM::GetTransformerMap() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343218)

Комментарий исходника

```
Returns the value transformer map
```

<a id="sym-344451"></a>

## UE::UAF::FEvaluationVM::FEvaluationVM

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 226 · prototype

```
UE::UAF::FEvaluationVM::FEvaluationVM(const FEvaluationVM &)
```

Явное объявление · строки 226–226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-344452"></a>

## UE::UAF::FEvaluationVM::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 227 · prototype

```
FEvaluationVM & UE::UAF::FEvaluationVM::operator =(const FEvaluationVM &)
```

Явное объявление · строки 227–227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-344453"></a>

## UE::UAF::FEvaluationVM::GetOrCreateStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 230 · prototype

```
UE_API FEvaluationVMStack & UE::UAF::FEvaluationVM::GetOrCreateStack(const FEvaluationVMStackName & StackName,uint32 TypeID)
```

[Разбор связанной реализации](symbols-0344.md#sym-343219)

Комментарий исходника

```
Retrieves and optionally creates the stack (if not found) by the specified name
```

<a id="sym-344454"></a>

## UE::UAF::FEvaluationVM::FindStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 233 · prototype

```
UE_API FEvaluationVMStack * UE::UAF::FEvaluationVM::FindStack(const FEvaluationVMStackName & StackName,uint32 TypeID)
```

[Разбор связанной реализации](symbols-0344.md#sym-343220)

Комментарий исходника

```
Returns the specified stack if found, nullptr otherwise
```

<a id="sym-344455"></a>

## UE::UAF::FEvaluationVM::FindStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 234 · prototype

```
UE_API const FEvaluationVMStack * UE::UAF::FEvaluationVM::FindStack(const FEvaluationVMStackName & StackName,uint32 TypeID) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343221)

<a id="sym-344456"></a>

## UE::UAF::FEvaluationVM::PeekValueImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 236 · prototype

```
UE_API const void * UE::UAF::FEvaluationVM::PeekValueImpl(const FEvaluationVMStackName & StackName,uint32 TypeID,uint32 Offset) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343222)

<a id="sym-344457"></a>

## UE::UAF::FEvaluationVM::PushValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 267 · function

```
void UE::UAF::FEvaluationVM::PushValue(const FEvaluationVMStackName & StackName,ValueType && Value)
```

AST · строки 267–294

```
269 Операция — static_assert(alignof(ValueType) <= alignof(FEvaluationVMStackEntry), "Expected an alignment smaller or equal to 16");
271 Объявляет — const uint32 TypeID = GetTypeID<ValueType>();
272 Объявляет — FEvaluationVMStack& Stack = GetOrCreateStack(StackName, TypeID);
274 Если (!ensureMsgf(Stack.TypeID == TypeID, TEXT("Type mismatch! This evaluation stack is being queried with a different type than it was created with")))
276   Завершает вызов без значения
279 Объявляет — const uint32 EntrySize = sizeof(FEvaluationVMStackEntry) + sizeof(Value);
280 Объявляет — FEvaluationVMStackEntry* EntryPtr = reinterpret_cast<FEvaluationVMStackEntry*>(FMemory::Malloc(EntrySize, alignof(FEvaluationVMStackEntry)));
281 Записывает в EntryPtr->Size значение EntrySize
282 Записывает в EntryPtr->Prev значение Stack.Top
283 Записывает в EntryPtr->Flags значение 0
285 Объявляет — ValueType* ValuePtr = reinterpret_cast<ValueType*>(EntryPtr->GetValuePtr());
286 Операция — new(ValuePtr) ValueType(MoveTemp(Value))
288 Если (Stack.Top == nullptr)
290   Записывает в Stack.TypeDestructor значение GetTypeDestructor<ValueType>()
293 Записывает в Stack.Top значение EntryPtr
```

<a id="sym-344458"></a>

## UE::UAF::FEvaluationVM::PopValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 297 · function

```
bool UE::UAF::FEvaluationVM::PopValue(const FEvaluationVMStackName & StackName,ValueType & OutValue)
```

AST · строки 297–322

```
299 Объявляет — FEvaluationVMStack* Stack = FindStack(StackName, GetTypeID<ValueType>());
300 Если (Stack == nullptr)
303   Возвращает false
306 Объявляет — FEvaluationVMStackEntry* EntryPtr = Stack->Top;
307 Если (EntryPtr == nullptr)
310   Возвращает false
313 Записывает в Stack->Top значение EntryPtr->Prev
315 Объявляет — ValueType* ValuePtr = reinterpret_cast<ValueType*>(EntryPtr->GetValuePtr());
316 Записывает в OutValue значение MoveTemp(*ValuePtr)
318 Вызывает ValuePtr->~ValueType()
319 Вызывает FMemory::Free(EntryPtr)
321 Возвращает true
```

<a id="sym-344459"></a>

## UE::UAF::FEvaluationVM::PeekValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 325 · function

```
const ValueType * UE::UAF::FEvaluationVM::PeekValue(const FEvaluationVMStackName & StackName,uint32 Offset) const
```

AST · строки 325–328

```
327 Возвращает reinterpret_cast<const ValueType*>(PeekValueImpl(StackName, GetTypeID<ValueType>(), Offset))
```

<a id="sym-344460"></a>

## UE::UAF::FEvaluationVM::PeekValueMutable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 331 · function

```
ValueType * UE::UAF::FEvaluationVM::PeekValueMutable(const FEvaluationVMStackName & StackName,uint32 Offset)
```

AST · строки 331–335

```
334 Возвращает const_cast<ValueType*>(reinterpret_cast<const ValueType*>(PeekValueImpl(StackName, GetTypeID<ValueType>(), Offset)))
```

<a id="sym-344461"></a>

## UE::UAF::ANIM_NEXT_ENABLE_EVALUATION_STACK_USAGE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/EvaluationVM.h, строка 342 · prototype

```
UE::UAF::ANIM_NEXT_ENABLE_EVALUATION_STACK_USAGE(TUniquePtr<FKeyframeState>) const
```

[Одноимённые определения макроса](macros.md#macro-24)

<a id="sym-344462"></a>

## UE::UAF::FKeyframeState::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/KeyframeState.h, строка 35 · function

```
bool UE::UAF::FKeyframeState::IsValid() const
```

Возвращает результат Pose.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Pose.IsValid()
```

<a id="sym-344463"></a>

## UE::UAF::FKeyframeState::IsAdditive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/KeyframeState.h, строка 36 · function

```
bool UE::UAF::FKeyframeState::IsAdditive() const
```

Возвращает результат Pose.IsAdditive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Pose.IsAdditive()
```

<a id="sym-344464"></a>

## UE::UAF::FKeyframeState::CopyFrom

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/KeyframeState.h, строка 39 · prototype

```
UE_API void UE::UAF::FKeyframeState::CopyFrom(const FAnimNextGraphLODPose & Source)
```

[Разбор связанной реализации](symbols-0344.md#sym-343224)

Комментарий исходника

```
Copy from a graph pose, transparently handling cross-skeleton remapping.
```

<a id="sym-344465"></a>

## FSerializableEvaluationProgram::FSerializableEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/SerializableEvaluationProgram.h, строка 20 · function

```
FSerializableEvaluationProgram::FSerializableEvaluationProgram()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-344466"></a>

## FSerializableEvaluationProgram::FSerializableEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/SerializableEvaluationProgram.h, строка 24 · prototype

```
FSerializableEvaluationProgram::FSerializableEvaluationProgram(const UE::UAF::FEvaluationProgram & Other)
```

[Разбор связанной реализации](symbols-0344.md#sym-343225)

<a id="sym-344467"></a>

## FAnimNextApplyAdditiveKeyframeTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframe.h, строка 32 · prototype

```
FAnimNextApplyAdditiveKeyframeTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextApplyAdditiveKeyframeTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344468"></a>

## FAnimNextApplyAdditiveKeyframeTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframe.h, строка 35 · prototype

```
UE_API FAnimNextApplyAdditiveKeyframeTask FAnimNextApplyAdditiveKeyframeTask::Make(const FName & AlphaSourceCurveName,const int8 AlphaCurveInputIndex,TFunction<float (float)> InputScaleBiasClampFn)
```

[Разбор связанной реализации](symbols-0344.md#sym-343227)

<a id="sym-344469"></a>

## FAnimNextApplyAdditiveKeyframeTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframe.h, строка 38 · prototype

```
UE_API void FAnimNextApplyAdditiveKeyframeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343228)

Комментарий исходника

```
Task entry point
```

<a id="sym-344470"></a>

## FAnimNextApplyAdditiveKeyframeTask::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframe.h, строка 42 · prototype

```
UE_API float FAnimNextApplyAdditiveKeyframeTask::GetInterpolationAlpha(const UE::UAF::FKeyframeState * KeyframeA,const UE::UAF::FKeyframeState * KeyframeB) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343229)

Комментарий исходника

```
@TODO: Move this into shared method
Compute the current alpha value for curves or return the interpolation alpha otherwise
```

<a id="sym-344471"></a>

## FAnimNextApplyAdditiveKeyframeTask::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframe.h, строка 43 · prototype

```
UE_API float FAnimNextApplyAdditiveKeyframeTask::GetInterpolationAlpha(const UE::UAF::FValueBundle & CollectionA,const UE::UAF::FValueBundle & CollectionB) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343230)

<a id="sym-344472"></a>

## FUAFApplyAdditiveKeyframePerBoneTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.h, строка 30 · prototype

```
FUAFApplyAdditiveKeyframePerBoneTask::DECLARE_ANIM_EVALUATION_TASK(FUAFApplyAdditiveKeyframePerBoneTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344473"></a>

## FUAFApplyAdditiveKeyframePerBoneTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.h, строка 33 · prototype

```
UE_API FUAFApplyAdditiveKeyframePerBoneTask FUAFApplyAdditiveKeyframePerBoneTask::Make(const FName & AlphaSourceCurveName,const int8 AlphaCurveInputIndex,TFunction<float (float)> InputScaleBiasClampFn,const FBlendSampleData & BlendData,bool bPerBoneDataUsesSkeletonIndex)
```

[Разбор связанной реализации](symbols-0344.md#sym-343232)

<a id="sym-344474"></a>

## FUAFApplyAdditiveKeyframePerBoneTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.h, строка 35 · prototype

```
UE_API void FUAFApplyAdditiveKeyframePerBoneTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343233)

<a id="sym-344475"></a>

## FUAFApplyAdditiveKeyframeWithBlendMaskTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.h, строка 57 · prototype

```
FUAFApplyAdditiveKeyframeWithBlendMaskTask::DECLARE_ANIM_EVALUATION_TASK(FUAFApplyAdditiveKeyframeWithBlendMaskTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344476"></a>

## FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.h, строка 61 · prototype

```
UE_API void FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343235)

<a id="sym-344477"></a>

## UE::UAF::FPushNamedSetTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyNamedSetTask.h, строка 24 · prototype

```
UE::UAF::FPushNamedSetTask::DECLARE_ANIM_EVALUATION_TASK(FPushNamedSetTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344478"></a>

## UE::UAF::FPushNamedSetTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyNamedSetTask.h, строка 29 · prototype

```
UE_API void UE::UAF::FPushNamedSetTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343240)

Комментарий исходника

```
Task entry point
```

<a id="sym-344479"></a>

## UE::UAF::FPopNamedSetTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyNamedSetTask.h, строка 46 · prototype

```
UE::UAF::FPopNamedSetTask::DECLARE_ANIM_EVALUATION_TASK(FPopNamedSetTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344480"></a>

## UE::UAF::FPopNamedSetTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ApplyNamedSetTask.h, строка 51 · prototype

```
UE_API void UE::UAF::FPopNamedSetTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343242)

Комментарий исходника

```
Task entry point
```

<a id="sym-344481"></a>

## FAnimNextBlendTwoKeyframesTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframes.h, строка 45 · prototype

```
FAnimNextBlendTwoKeyframesTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextBlendTwoKeyframesTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344482"></a>

## FAnimNextBlendTwoKeyframesTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframes.h, строка 48 · prototype

```
UE_API FAnimNextBlendTwoKeyframesTask FAnimNextBlendTwoKeyframesTask::Make(const FName & AlphaSourceCurveName,const int8 AlphaCurveInputIndex,TFunction<float (float)> InputScaleBiasClampFn)
```

[Разбор связанной реализации](symbols-0344.md#sym-343244)

<a id="sym-344483"></a>

## FAnimNextBlendTwoKeyframesTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframes.h, строка 52 · prototype

```
UE_API void FAnimNextBlendTwoKeyframesTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343245)

Комментарий исходника

```
Task entry point
```

<a id="sym-344484"></a>

## FAnimNextBlendTwoKeyframesTask::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframes.h, строка 55 · prototype

```
UE_API float FAnimNextBlendTwoKeyframesTask::GetInterpolationAlpha(const UE::UAF::FKeyframeState * KeyframeA,const UE::UAF::FKeyframeState * KeyframeB) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343246)

Комментарий исходника

```
Compute the current alpha value for curves or return the interpolation alpha otherwise
```

<a id="sym-344485"></a>

## FAnimNextBlendTwoKeyframesTask::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframes.h, строка 56 · prototype

```
UE_API float FAnimNextBlendTwoKeyframesTask::GetInterpolationAlpha(const UE::UAF::FValueBundle & CollectionA,const UE::UAF::FValueBundle & CollectionB) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343247)

<a id="sym-344486"></a>

## FAnimNextBlendOverwriteKeyframeWithScaleTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframes.h, строка 84 · prototype

```
FAnimNextBlendOverwriteKeyframeWithScaleTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextBlendOverwriteKeyframeWithScaleTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344487"></a>

## FAnimNextBlendOverwriteKeyframeWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframes.h, строка 89 · prototype

```
UE_API void FAnimNextBlendOverwriteKeyframeWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343249)

Комментарий исходника

```
Task entry point
```

<a id="sym-344488"></a>

## FAnimNextBlendAddKeyframeWithScaleTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframes.h, строка 111 · prototype

```
FAnimNextBlendAddKeyframeWithScaleTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextBlendAddKeyframeWithScaleTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344489"></a>

## FAnimNextBlendAddKeyframeWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframes.h, строка 116 · prototype

```
UE_API void FAnimNextBlendAddKeyframeWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343251)

Комментарий исходника

```
Task entry point
```

<a id="sym-344490"></a>

## FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframesPerBone.h, строка 39 · prototype

```
FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344491"></a>

## FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframesPerBone.h, строка 44 · prototype

```
UE_API void FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343256)

Комментарий исходника

```
Task entry point
```

<a id="sym-344492"></a>

## FAnimNextBlendAddKeyframePerBoneWithScaleTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframesPerBone.h, строка 74 · prototype

```
FAnimNextBlendAddKeyframePerBoneWithScaleTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextBlendAddKeyframePerBoneWithScaleTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344493"></a>

## FAnimNextBlendAddKeyframePerBoneWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframesPerBone.h, строка 79 · prototype

```
UE_API void FAnimNextBlendAddKeyframePerBoneWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343258)

Комментарий исходника

```
Task entry point
```

<a id="sym-344494"></a>

## FAnimNextBlendKeyframePerBoneWithScaleTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframesPerBone.h, строка 101 · prototype

```
FAnimNextBlendKeyframePerBoneWithScaleTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextBlendKeyframePerBoneWithScaleTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344495"></a>

## FAnimNextBlendKeyframePerBoneWithScaleTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframesPerBone.h, строка 106 · prototype

```
UE_API FAnimNextBlendKeyframePerBoneWithScaleTask FAnimNextBlendKeyframePerBoneWithScaleTask::Make(const USkeleton * Skeleton,const UUAFBlendMask::FSkeletonBoneWeightArray * InBoneWeights,const UUAFBlendMask::FSkeletonCurveWeightArray * InCurveWeights,const UUAFBlendMask::FSkeletonAttributeWeightArray * InAttributeWeights,float ScaleFactor)
```

[Разбор связанной реализации](symbols-0344.md#sym-343260)

Комментарий исходника

```
Curve Weights and Attribute Weights can be provided as empty views
```

<a id="sym-344496"></a>

## FAnimNextBlendKeyframePerBoneWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/BlendKeyframesPerBone.h, строка 114 · prototype

```
UE_API void FAnimNextBlendKeyframePerBoneWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343261)

Комментарий исходника

```
Task entry point
```

<a id="sym-344497"></a>

## FAnimNextConvertRotationsToLocalSpaceTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ConvertRotationsToLocalSpace.h, строка 17 · prototype

```
FAnimNextConvertRotationsToLocalSpaceTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextConvertRotationsToLocalSpaceTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344498"></a>

## FAnimNextConvertRotationsToLocalSpaceTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ConvertRotationsToLocalSpace.h, строка 21 · prototype

```
UE_API void FAnimNextConvertRotationsToLocalSpaceTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343266)

<a id="sym-344499"></a>

## FAnimNextConvertRotationsToMeshSpaceTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ConvertRotationsToMeshSpace.h, строка 17 · prototype

```
FAnimNextConvertRotationsToMeshSpaceTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextConvertRotationsToMeshSpaceTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344500"></a>

## FAnimNextConvertRotationsToMeshSpaceTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ConvertRotationsToMeshSpace.h, строка 21 · prototype

```
UE_API void FAnimNextConvertRotationsToMeshSpaceTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343268)

<a id="sym-344501"></a>

## FAnimNextDeadBlendingTransitionTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DeadBlending.h, строка 50 · prototype

```
FAnimNextDeadBlendingTransitionTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextDeadBlendingTransitionTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344502"></a>

## FAnimNextDeadBlendingTransitionTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DeadBlending.h, строка 61 · prototype

```
UE_API FAnimNextDeadBlendingTransitionTask FAnimNextDeadBlendingTransitionTask::Make(UE::UAF::FDeadBlendingState * State,const UE::UAF::FTransformArraySoAHeap * CurrPose,const UE::UAF::FDeadBlendTransitionTaskParameters & Parameters)
```

[Разбор связанной реализации](symbols-0344.md#sym-343290)

Комментарий исходника

```
Make a DeadBlendingTransitionTask using only a single previous poses
```

<a id="sym-344503"></a>

## FAnimNextDeadBlendingTransitionTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DeadBlending.h, строка 67 · prototype

```
UE_API void FAnimNextDeadBlendingTransitionTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343291)

Комментарий исходника

```
Task entry point
```

<a id="sym-344504"></a>

## FAnimNextDeadBlendingApplyTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DeadBlending.h, строка 96 · prototype

```
FAnimNextDeadBlendingApplyTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextDeadBlendingApplyTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344505"></a>

## FAnimNextDeadBlendingApplyTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DeadBlending.h, строка 107 · prototype

```
UE_API void FAnimNextDeadBlendingApplyTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343293)

Комментарий исходника

```
Task entry point
```

<a id="sym-344506"></a>

## UE::UAF::FDecompressionTools::ShouldUseRawData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 29 · prototype

```
UE_API bool UE::UAF::FDecompressionTools::ShouldUseRawData(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext)
```

[Разбор связанной реализации](symbols-0344.md#sym-343297)

Комментарий исходника

```
Returns whether decompression should use raw data or not
```

<a id="sym-344507"></a>

## UE::UAF::FDecompressionTools::GetAnimationPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 33 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetAnimationPose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData,bool bForceUseRawData=false)
```

[Разбор связанной реализации](symbols-0344.md#sym-343303)

Комментарий исходника

```
Extracted from UAnimSequence
Extracts Animation Data from the provided AnimSequence, using AnimExtractContext extraction parameters
```

<a id="sym-344508"></a>

## UE::UAF::FDecompressionTools::GetAnimationPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 34 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetAnimationPose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,const FEvaluationTaskContext & VMContext,FValueBundle & OutCollection,bool bForceUseRawData=false)
```

[Разбор связанной реализации](symbols-0344.md#sym-343305)

<a id="sym-344509"></a>

## UE::UAF::FDecompressionTools::GetAnimationPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 41 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetAnimationPose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData,bool bForceUseRawData,bool bSuppressForceRootLock)
```

[Разбор связанной реализации](symbols-0344.md#sym-343304)

Комментарий исходника

```
Extracts a pose, optionally leaving the root bone animated even when the anim sequence has
Force Root Lock enabled. Pass true for bSuppressForceRootLock only when the caller takes over
root bone handling and pins the root itself.
```

<a id="sym-344510"></a>

## UE::UAF::FDecompressionTools::GetBonePose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 52 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetBonePose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData,bool bForceUseRawData=false)
```

[Разбор связанной реализации](symbols-0344.md#sym-343306)

Комментарий исходника

```
Get Bone Transform of the Time given, relative to Parent for all RequiredBones
This returns different transform based on additive or not. Or what kind of additive.
```

<a id="sym-344511"></a>

## UE::UAF::FDecompressionTools::GetBonePose_Additive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 54 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetBonePose_Additive(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-0344.md#sym-343308)

<a id="sym-344512"></a>

## UE::UAF::FDecompressionTools::GetBonePose_AdditiveMeshRotationOnly

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 55 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetBonePose_AdditiveMeshRotationOnly(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-0344.md#sym-343309)

<a id="sym-344513"></a>

## UE::UAF::FDecompressionTools::GetAnimationCurves

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 57 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetAnimationCurves(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FBlendedCurve & OutCurves,bool bForceUseRawData=false)
```

[Разбор связанной реализации](symbols-0344.md#sym-343310)

<a id="sym-344514"></a>

## UE::UAF::FDecompressionTools::GetAnimationCurves

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 58 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetAnimationCurves(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,const FEvaluationTaskContext & VMContext,FValueBundle & OutCollection,bool bForceUseRawData=false)
```

[Разбор связанной реализации](symbols-0344.md#sym-343311)

<a id="sym-344515"></a>

## UE::UAF::FDecompressionTools::GetAnimationAttributes

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 60 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetAnimationAttributes(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,const FReferencePose & RefPose,UE::Anim::FStackAttributeContainer & OutAttributes,bool bForceUseRawData=false)
```

[Разбор связанной реализации](symbols-0344.md#sym-343312)

<a id="sym-344516"></a>

## UE::UAF::FDecompressionTools::GetAnimationAttributes

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 61 · prototype

```
UE_API void UE::UAF::FDecompressionTools::GetAnimationAttributes(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,const FEvaluationTaskContext & VMContext,FValueBundle & OutCollection,bool bForceUseRawData=false)
```

[Разбор связанной реализации](symbols-0344.md#sym-343313)

<a id="sym-344517"></a>

## UE::UAF::FDecompressionTools::DecompressPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 64 · prototype

```
UE_API void UE::UAF::FDecompressionTools::DecompressPose(FLODPose & OutAnimationPoseData,const FCompressedAnimSequence & CompressedData,const FAnimExtractContext & ExtractionContext,FAnimSequenceDecompressionContext & DecompressionContext,const TArray<FTransform> & RetargetTransforms,const FRootMotionReset & RootMotionReset)
```

[Разбор связанной реализации](symbols-0344.md#sym-343317)

Комментарий исходника

```
Decompress and retarget animation data using provided RetargetTransforms
```

<a id="sym-344518"></a>

## UE::UAF::FDecompressionTools::DecompressPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 72 · prototype

```
UE_API void UE::UAF::FDecompressionTools::DecompressPose(FLODPose & OutAnimationPoseData,const FCompressedAnimSequence & CompressedData,const FAnimExtractContext & ExtractionContext,FAnimSequenceDecompressionContext & DecompressionContext,FName RetargetSource,const FRootMotionReset & RootMotionReset)
```

[Разбор связанной реализации](symbols-0344.md#sym-343316)

Комментарий исходника

```
Decompress and retarget animation data
```

<a id="sym-344519"></a>

## UE::UAF::FDecompressionTools::GetBonePose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/DecompressionTools.h, строка 81 · prototype

```
void UE::UAF::FDecompressionTools::GetBonePose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData,bool bForceUseRawData,bool bSuppressForceRootLock)
```

[Разбор связанной реализации](symbols-0344.md#sym-343307)

<a id="sym-344520"></a>

## FAnimNextExecuteProgramTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ExecuteProgram.h, строка 28 · prototype

```
FAnimNextExecuteProgramTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextExecuteProgramTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344521"></a>

## FAnimNextExecuteProgramTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/ExecuteProgram.h, строка 33 · prototype

```
UE_API void FAnimNextExecuteProgramTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343319)

Комментарий исходника

```
Task entry point
```

<a id="sym-344522"></a>

## FUAFMakeDynamicAdditiveTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/MakeDynamicAdditive.h, строка 22 · prototype

```
FUAFMakeDynamicAdditiveTask::DECLARE_ANIM_EVALUATION_TASK(FUAFMakeDynamicAdditiveTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344523"></a>

## FUAFMakeDynamicAdditiveTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/MakeDynamicAdditive.h, строка 25 · prototype

```
UE_API void FUAFMakeDynamicAdditiveTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343321)

<a id="sym-344524"></a>

## FAnimNextNormalizeKeyframeRotationsTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/NormalizeRotations.h, строка 23 · prototype

```
FAnimNextNormalizeKeyframeRotationsTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextNormalizeKeyframeRotationsTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344525"></a>

## FAnimNextAnimSequenceKeyframeTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushAnimSequenceKeyframe.h, строка 25 · prototype

```
FAnimNextAnimSequenceKeyframeTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextAnimSequenceKeyframeTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344526"></a>

## FAnimNextAnimSequenceKeyframeTask::MakeFromKeyframeIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushAnimSequenceKeyframe.h, строка 28 · prototype

```
UE_API FAnimNextAnimSequenceKeyframeTask FAnimNextAnimSequenceKeyframeTask::MakeFromKeyframeIndex(TWeakObjectPtr<const UAnimSequence> AnimSequence,uint32 KeyframeIndex)
```

[Разбор связанной реализации](symbols-0344.md#sym-343325)

<a id="sym-344527"></a>

## FAnimNextAnimSequenceKeyframeTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushAnimSequenceKeyframe.h, строка 31 · prototype

```
UE_API void FAnimNextAnimSequenceKeyframeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343326)

Комментарий исходника

```
Task entry point
```

<a id="sym-344528"></a>

## FAnimNextPushPoseTask::FAnimNextPushPoseTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushPose.h, строка 23 · prototype

```
FAnimNextPushPoseTask FAnimNextPushPoseTask::FAnimNextPushPoseTask()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344529"></a>

## FAnimNextPushPoseTask::FAnimNextPushPoseTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushPose.h, строка 24 · prototype

```
UE_API FAnimNextPushPoseTask::FAnimNextPushPoseTask(const FAnimNextGraphLODPose * InGraphPose)
```

[Разбор связанной реализации](symbols-0344.md#sym-343328)

<a id="sym-344530"></a>

## FAnimNextPushPoseTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushPose.h, строка 26 · prototype

```
UE_API FAnimNextPushPoseTask FAnimNextPushPoseTask::Make(const FAnimNextGraphLODPose * InGraphPose)
```

[Разбор связанной реализации](symbols-0344.md#sym-343329)

<a id="sym-344531"></a>

## FAnimNextPushPoseTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushPose.h, строка 28 · prototype

```
UE_API void FAnimNextPushPoseTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343331)

<a id="sym-344532"></a>

## FAnimNextPushPoseTask::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushPose.h, строка 30 · prototype

```
UE_API FAnimNextPushPoseTask & FAnimNextPushPoseTask::operator =(const FAnimNextPushPoseTask & Other)
```

[Разбор связанной реализации](symbols-0344.md#sym-343330)

<a id="sym-344533"></a>

## FAnimNextPushReferenceKeyframeTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushReferenceKeyframe.h, строка 24 · prototype

```
FAnimNextPushReferenceKeyframeTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextPushReferenceKeyframeTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344534"></a>

## FAnimNextPushReferenceKeyframeTask::MakeFromAdditiveIdentity

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushReferenceKeyframe.h, строка 27 · prototype

```
UE_API FAnimNextPushReferenceKeyframeTask FAnimNextPushReferenceKeyframeTask::MakeFromAdditiveIdentity()
```

[Разбор связанной реализации](symbols-0344.md#sym-343333)

<a id="sym-344535"></a>

## FAnimNextPushReferenceKeyframeTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/PushReferenceKeyframe.h, строка 30 · prototype

```
UE_API void FAnimNextPushReferenceKeyframeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343334)

Комментарий исходника

```
Task entry point
```

<a id="sym-344536"></a>

## FAnimNextSwapTransformsTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/StoreKeyframe.h, строка 21 · prototype

```
FAnimNextSwapTransformsTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextSwapTransformsTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344537"></a>

## FAnimNextSwapTransformsTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/StoreKeyframe.h, строка 26 · prototype

```
UE_API void FAnimNextSwapTransformsTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343336)

Комментарий исходника

```
Task entry point
```

<a id="sym-344538"></a>

## FAnimNextStoreKeyframeTransformsTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/StoreKeyframe.h, строка 40 · prototype

```
FAnimNextStoreKeyframeTransformsTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextStoreKeyframeTransformsTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344539"></a>

## FAnimNextStoreKeyframeTransformsTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/StoreKeyframe.h, строка 45 · prototype

```
UE_API void FAnimNextStoreKeyframeTransformsTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343338)

Комментарий исходника

```
Task entry point
```

<a id="sym-344540"></a>

## FAnimNextDuplicateTopKeyframeTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/StoreKeyframe.h, строка 58 · prototype

```
FAnimNextDuplicateTopKeyframeTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextDuplicateTopKeyframeTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-344541"></a>

## FAnimNextDuplicateTopKeyframeTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/EvaluationVM/Tasks/StoreKeyframe.h, строка 63 · prototype

```
UE_API void FAnimNextDuplicateTopKeyframeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343340)

Комментарий исходника

```
Task entry point
```

<a id="sym-344542"></a>

## UE::UAF::FAnimGraphFactory::GetOrBuildGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 35 · prototype

```
const UUAFAnimGraph * UE::UAF::FAnimGraphFactory::GetOrBuildGraph(UE::UAF::FGraphAssetHandleConstView InAsset,const FAnimNextFactoryParams & Params=FAnimNextFactoryParams ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343345)

Комментарий исходника

```
warning: duplicate functionality with IGraphFactory
```

<a id="sym-344543"></a>

## UE::UAF::FAnimGraphFactory::BuildGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 38 · prototype

```
const UUAFAnimGraph * UE::UAF::FAnimGraphFactory::BuildGraph(const IAnimGraphBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0344.md#sym-343346)

Комментарий исходника

```
Make a graph from the specified recipe
```

<a id="sym-344544"></a>

## UE::UAF::FAnimGraphFactory::GetDefaultGraphHost

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 41 · prototype

```
const UUAFAnimGraph * UE::UAF::FAnimGraphFactory::GetDefaultGraphHost()
```

[Разбор связанной реализации](symbols-0344.md#sym-343344)

Комментарий исходника

```
Make the default graph for running a UUAFAnimGraph asset (allowing graphs to blend between each other)
```

<a id="sym-344545"></a>

## UE::UAF::FAnimGraphFactory::GetDefaultParamsForAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 43 · prototype

```
FAnimNextFactoryParams UE::UAF::FAnimGraphFactory::GetDefaultParamsForAsset(FGraphAssetHandleConstView Asset)
```

[Разбор связанной реализации](symbols-0344.md#sym-343349)

<a id="sym-344546"></a>

## UE::UAF::FAnimGraphFactory::InitializeDefaultParamsForAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 46 · prototype

```
void UE::UAF::FAnimGraphFactory::InitializeDefaultParamsForAsset(FGraphAssetHandleConstView Asset,FAnimNextFactoryParams & InOutParams)
```

[Разбор связанной реализации](symbols-0344.md#sym-343350)

Комментарий исходника

```
Applies default initializer to the params (usually injecting the object pointer)
```

<a id="sym-344547"></a>

## UE::UAF::FAnimGraphFactory::RegisterAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 52 · function

```
void UE::UAF::FAnimGraphFactory::RegisterAsset(FAnimNextFactoryParams && InParams,TParamsInitializer<TAssetData> && InInitializer=nullptr)
```

AST · строки 52–71

```
54 Операция — static_assert(std::is_base_of_v<FUAFGraphFactoryAsset, TAssetData> == true);
56 Если (InInitializer != nullptr)
58   Вызывает RegisterAsset(TAssetData::StaticStruct(), MoveTemp(InParams), [InInitializer](const TConstStructView<FUAFGraphFactoryAsset>& AssetData, FAnimNextFactoryParams& OutParams) { if (InInitializer.IsSet()) { InInitializer(*AssetData.GetPtr<TAssetData>(), OutParams); } })
66 Иначе
68   Вызывает RegisterAsset(TAssetData::StaticStruct(), MoveTemp(InParams), nullptr)
```

<a id="sym-344548"></a>

## UE::UAF::FAnimGraphFactory::RegisterAsset::__anon334e367c0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 59 · function

```
UE::UAF::FAnimGraphFactory::RegisterAsset::__anon334e367c0102(const TConstStructView<FUAFGraphFactoryAsset>& AssetData, FAnimNextFactoryParams& OutParams)
```

Лямбда AST · строки 59–64

```
58 Захват лямбды — [InInitializer]
60 Если (InInitializer.IsSet())
62   Вызывает InInitializer(*AssetData.GetPtr<TAssetData>(), OutParams)
```

<a id="sym-344549"></a>

## UE::UAF::FAnimGraphFactory::GetSupportedAssetDataTypes

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 73 · function

```
TConstArrayView<TSoftObjectPtr<UScriptStruct>> UE::UAF::FAnimGraphFactory::GetSupportedAssetDataTypes()
```

AST · строки 73–73

```
73 Возвращает AllFactoryStructs
```

<a id="sym-344550"></a>

## UE::UAF::FAnimGraphFactory::Init

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 77 · prototype

```
void UE::UAF::FAnimGraphFactory::Init()
```

[Разбор связанной реализации](symbols-0344.md#sym-343352)

Комментарий исходника

```
Called on module init
```

<a id="sym-344551"></a>

## UE::UAF::FAnimGraphFactory::Destroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 80 · prototype

```
void UE::UAF::FAnimGraphFactory::Destroy()
```

[Разбор связанной реализации](symbols-0344.md#sym-343353)

Комментарий исходника

```
Called on module shutdown to unload everything
```

<a id="sym-344552"></a>

## UE::UAF::FAnimGraphFactory::OnPreExit

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 83 · prototype

```
void UE::UAF::FAnimGraphFactory::OnPreExit()
```

[Разбор связанной реализации](symbols-0344.md#sym-343354)

Комментарий исходника

```
Called before engine shutdown to clear internal state while UObjects are still valid
```

<a id="sym-344553"></a>

## UE::UAF::FAnimGraphFactory::RegisterAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 89 · prototype

```
void UE::UAF::FAnimGraphFactory::RegisterAsset(const TSubScriptStructOf<FUAFGraphFactoryAsset> & AssetStructType,FAnimNextFactoryParams && InParams,FParamsInitializer && InInitializer)
```

[Разбор связанной реализации](symbols-0344.md#sym-343351)

Комментарий исходника

```
Register default params used to build & initialize a graph according to the supplied asset class
```

<a id="sym-344554"></a>

## UE::UAF::FAnimGraphFactory::FindGraphParamsForAssetData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimGraphFactory.h, строка 91 · prototype

```
const TPair<FAnimNextFactoryParams,FParamsInitializer> * UE::UAF::FAnimGraphFactory::FindGraphParamsForAssetData(FGraphAssetHandleConstView AssetData)
```

Реализация для этой записи пока не установлена.

<a id="sym-344555"></a>

## UE::UAF::IAnimGraphBuilder::~IAnimGraphBuilder

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextAnimGraphBuilder.h, строка 32 · prototype

```
UE::UAF::IAnimGraphBuilder::~IAnimGraphBuilder()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344556"></a>

## UE::UAF::IAnimGraphBuilder::Build

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextAnimGraphBuilder.h, строка 40 · function

```
bool UE::UAF::IAnimGraphBuilder::Build(FAnimGraphBuilderContext & InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-344557"></a>

## UE::UAF::IAnimGraphBuilder::GetKey

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextAnimGraphBuilder.h, строка 43 · prototype

```
uint64 UE::UAF::IAnimGraphBuilder::GetKey() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343342)

Комментарий исходника

```
Get a uniquely-identifying key that we use to avoid rebuilding graphs
```

<a id="sym-344558"></a>

## FAnimNextAnimGraphBuilder::InvalidateKey

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextAnimGraphBuilder.h, строка 59 · function

```
void FAnimNextAnimGraphBuilder::InvalidateKey()
```

Выполняет присваивание CachedKey из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в CachedKey значение 0
```

<a id="sym-344559"></a>

## FAnimNextAnimGraphBuilder::RecalculateKey

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextAnimGraphBuilder.h, строка 65 · function

```
uint64 FAnimNextAnimGraphBuilder::RecalculateKey() const
```

AST · строки 65–65

```
65 Возвращает 0
```

<a id="sym-344560"></a>

## FAnimNextAnimGraphBuilder::GetKey

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextAnimGraphBuilder.h, строка 68 · prototype

```
uint64 FAnimNextAnimGraphBuilder::GetKey() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343355)

Комментарий исходника

```
IAnimGraphBuilder interface
```

<a id="sym-344561"></a>

## FAnimNextFactoryParams::FAnimNextFactoryParams

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 38 · prototype

```
FAnimNextFactoryParams::FAnimNextFactoryParams()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344562"></a>

## FAnimNextFactoryParams::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 41 · function

```
bool FAnimNextFactoryParams::IsValid() const
```

Возвращает результат Builder.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Builder.IsValid()
```

<a id="sym-344563"></a>

## FAnimNextFactoryParams::AddTraitStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 50 · function

```
void FAnimNextFactoryParams::AddTraitStruct(UE::UAF::ETraitVariableMapping InMapping,int32 InStackIndex)
```

AST · строки 50–55

```
52 Объявляет — TInstancedStruct<FAnimNextTraitSharedData> InstancedStruct;
53 Вызывает InstancedStruct.InitializeAsScriptStruct(TBaseStructure<StructType>::Get())
54 Вызывает Builder.AddTraitInstancedStruct(InStackIndex, InMapping, MoveTemp(InstancedStruct))
```

<a id="sym-344564"></a>

## FAnimNextFactoryParams::AccessTraitStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 59 · function

```
bool FAnimNextFactoryParams::AccessTraitStruct(int32 InStackIndex,TFunctionRef<void (StructType &)> InFunction)
```

AST · строки 59–75

```
61 Если (!Builder.Stacks.IsValidIndex(InStackIndex))
63   Возвращает false
66 Перебор — for (FAnimNextSimpleAnimGraphBuilderTraitDesc& StructData : Builder.Stacks[InStackIndex].TraitDescs)
68   Если (StructData.TraitData.GetScriptStruct() == TBaseStructure<StructType>::Get())
70     Вызывает InFunction(StructData.TraitData.GetMutable<StructType>())
71     Возвращает true
74 Возвращает false
```

<a id="sym-344565"></a>

## FAnimNextFactoryParams::AddPublicVariablesStructByType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 77 · function

```
void FAnimNextFactoryParams::AddPublicVariablesStructByType(const TObjectPtr<const UScriptStruct> & InStruct)
```

Передаёт управление Builder.AddVariableStruct с аргументами InStruct. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Builder.AddVariableStruct(InStruct)
```

<a id="sym-344566"></a>

## FAnimNextFactoryParams::AddPublicVariablesRigVMAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 84 · function

```
void FAnimNextFactoryParams::AddPublicVariablesRigVMAsset(const TScriptInterface<const IRigVMRuntimeAssetInterface> & RigVMAsset)
```

Передаёт управление Builder.AddVariablesRigVMAsset с аргументами RigVMAsset. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Builder.AddVariablesRigVMAsset(RigVMAsset)
```

<a id="sym-344567"></a>

## FAnimNextFactoryParams::AddPublicVariablesAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 91 · function

```
void FAnimNextFactoryParams::AddPublicVariablesAsset(const TObjectPtr<const UUAFRigVMAsset> & UAFAsset)
```

Передаёт управление Builder.AddVariablesAsset с аргументами UAFAsset. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Builder.AddVariablesAsset(UAFAsset)
```

<a id="sym-344568"></a>

## FAnimNextFactoryParams::AddTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 100 · function

```
void FAnimNextFactoryParams::AddTrait(UE::UAF::ETraitVariableMapping InMapping,int32 InStackIndex,const StructType & InValue)
```

Передаёт управление Builder.AddTraitStructView с аргументами InStackIndex, InMapping, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Builder.AddTraitStructView(InStackIndex, InMapping, InValue)
```

<a id="sym-344569"></a>

## FAnimNextFactoryParams::AddLink

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 106 · function

```
void FAnimNextFactoryParams::AddLink(int32 InOutputStackIndex,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputChildName)
```

Передаёт управление Builder.AddLink с аргументами InOutputStackIndex, InInputStackIndex, InInputTraitIndex, InInputChildName. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает Builder.AddLink(InOutputStackIndex, InInputStackIndex, InInputTraitIndex, InInputChildName)
```

<a id="sym-344570"></a>

## FAnimNextFactoryParams::AddVariableStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 113 · function

```
void FAnimNextFactoryParams::AddVariableStruct()
```

AST · строки 113–116

```
115 Вызывает Builder.AddVariableStruct(TBaseStructure<StructType>::Get())
```

<a id="sym-344571"></a>

## FAnimNextFactoryParams::AddVariableMapping

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 119 · function

```
FAnimNextFactoryParams & FAnimNextFactoryParams::AddVariableMapping(FAnimNextVariableReference InVariable,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputPropertyName)
```

Границы Ctags · строки 119–123

```
121 Вызывает Builder.AddVariableMapping(InVariable, InInputStackIndex, InInputTraitIndex, InInputPropertyName)
122 Возвращает *this
```

<a id="sym-344572"></a>

## FAnimNextFactoryParams::AddVariableMappingToAll

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 126 · function

```
FAnimNextFactoryParams & FAnimNextFactoryParams::AddVariableMappingToAll(FAnimNextVariableReference InVariable,FName InInputPropertyName)
```

Границы Ctags · строки 126–130

```
128 Вызывает Builder.AddVariableMappingToAll(InVariable, InInputPropertyName)
129 Возвращает *this
```

<a id="sym-344573"></a>

## FAnimNextFactoryParams::AddComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 134 · function

```
void FAnimNextFactoryParams::AddComponent()
```

AST · строки 134–138

```
136 Операция — static_assert(std::is_base_of_v<FUAFAssetInstanceComponent, ComponentType>, "Components must derive from FUAFAssetInstanceComponent");
137 Вызывает Builder.AddComponentStruct(TBaseStructure<ComponentType>::Get())
```

<a id="sym-344574"></a>

## FAnimNextFactoryParams::GetBuilder

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 141 · function

```
const UE::UAF::IAnimGraphBuilder & FAnimNextFactoryParams::GetBuilder() const
```

Границы Ctags · строки 141–144

```
143 Возвращает Builder
```

<a id="sym-344575"></a>

## FAnimNextFactoryParams::AddInitializeTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 147 · function

```
FAnimNextFactoryParams & FAnimNextFactoryParams::AddInitializeTask(UE::UAF::FInstanceTask && InTask)
```

Границы Ctags · строки 147–151

```
149 Вызывает InitializeTasks.Add(MoveTemp(InTask))
150 Возвращает *this
```

<a id="sym-344576"></a>

## FAnimNextFactoryParams::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 154 · prototype

```
void FAnimNextFactoryParams::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343358)

Комментарий исходника

```
Clear these parameters back to empty
```

<a id="sym-344577"></a>

## FAnimNextFactoryParams::InitializeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextFactoryParams.h, строка 164 · prototype

```
void FAnimNextFactoryParams::InitializeInstance(FUAFAssetInstance & InInstance) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343356)

Комментарий исходника

```
Apply these params to the supplied instance.
```

<a id="sym-344578"></a>

## FAnimNextSimpleAnimGraphBuilder::AddTraitStructView

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 124 · prototype

```
UE_API void FAnimNextSimpleAnimGraphBuilder::AddTraitStructView(int32 InStackIndex,UE::UAF::ETraitVariableMapping InMapping,TConstStructView<FAnimNextTraitSharedData> InStruct)
```

[Разбор связанной реализации](symbols-0344.md#sym-343369)

Комментарий исходника

```
Push a trait struct onto the supplied stack. Traits are ordered from bottom to top, stack-wise.
Struct must be a sub-struct of FAnimNextTraitSharedData
```

<a id="sym-344579"></a>

## FAnimNextSimpleAnimGraphBuilder::AddTraitInstancedStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 125 · prototype

```
UE_API void FAnimNextSimpleAnimGraphBuilder::AddTraitInstancedStruct(int32 InStackIndex,UE::UAF::ETraitVariableMapping InMapping,TInstancedStruct<FAnimNextTraitSharedData> && InStruct)
```

[Разбор связанной реализации](symbols-0344.md#sym-343371)

<a id="sym-344580"></a>

## FAnimNextSimpleAnimGraphBuilder::AddLink

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 128 · prototype

```
UE_API void FAnimNextSimpleAnimGraphBuilder::AddLink(int32 InOutputStackIndex,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputChildName)
```

[Разбор связанной реализации](symbols-0344.md#sym-343373)

Комментарий исходника

```
Add a link between the output of the specified stack and the input stack's child
```

<a id="sym-344581"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariableMapping

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 131 · prototype

```
UE_API void FAnimNextSimpleAnimGraphBuilder::AddVariableMapping(FAnimNextVariableReference InVariable,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputPropertyName)
```

[Разбор связанной реализации](symbols-0344.md#sym-343374)

Комментарий исходника

```
Add a variable mapping between a public variable and a trait's latent property
```

<a id="sym-344582"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariableMappingToAll

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 134 · prototype

```
UE_API void FAnimNextSimpleAnimGraphBuilder::AddVariableMappingToAll(FAnimNextVariableReference InVariable,FName InInputPropertyName)
```

[Разбор связанной реализации](symbols-0344.md#sym-343375)

Комментарий исходника

```
Add a variable mapping between a public variable and all trait latent properties of the specified name
```

<a id="sym-344583"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariableStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 137 · prototype

```
UE_API void FAnimNextSimpleAnimGraphBuilder::AddVariableStruct(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0344.md#sym-343376)

Комментарий исходника

```
Add a variable struct
```

<a id="sym-344584"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariablesRigVMAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 139 · prototype

```
UE_API void FAnimNextSimpleAnimGraphBuilder::AddVariablesRigVMAsset(const TScriptInterface<const IRigVMRuntimeAssetInterface> & RigVMAssetInterface)
```

[Разбор связанной реализации](symbols-0344.md#sym-343377)

<a id="sym-344585"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariablesAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 140 · prototype

```
UE_API void FAnimNextSimpleAnimGraphBuilder::AddVariablesAsset(const TObjectPtr<const UUAFRigVMAsset> & UAFAsset)
```

[Разбор связанной реализации](symbols-0344.md#sym-343378)

<a id="sym-344586"></a>

## FAnimNextSimpleAnimGraphBuilder::AddComponentStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 143 · prototype

```
UE_API void FAnimNextSimpleAnimGraphBuilder::AddComponentStruct(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0344.md#sym-343379)

Комментарий исходника

```
Add a component struct to this builder
```

<a id="sym-344587"></a>

## FAnimNextSimpleAnimGraphBuilder::GetNumStacks

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 146 · function

```
int32 FAnimNextSimpleAnimGraphBuilder::GetNumStacks() const
```

Возвращает результат Stacks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает Stacks.Num()
```

<a id="sym-344588"></a>

## FAnimNextSimpleAnimGraphBuilder::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 152 · function

```
bool FAnimNextSimpleAnimGraphBuilder::IsValid() const
```

AST · строки 152–155

```
154 Возвращает Stacks.Num() > 0
```

<a id="sym-344589"></a>

## FAnimNextSimpleAnimGraphBuilder::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 158 · function

```
void FAnimNextSimpleAnimGraphBuilder::Reset()
```

AST · строки 158–165

```
160 Вызывает Stacks.Empty()
161 Вызывает VariableStructs.Empty()
162 Вызывает ComponentStructs.Empty()
163 Вызывает ReferencedVariableRigVMAssets.Empty()
164 Вызывает ReferencedVariableAssets.Empty()
```

<a id="sym-344590"></a>

## FAnimNextSimpleAnimGraphBuilder::Validate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 176 · prototype

```
bool FAnimNextSimpleAnimGraphBuilder::Validate() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343366)

Комментарий исходника

```
Internal helpers
```

<a id="sym-344591"></a>

## FAnimNextSimpleAnimGraphBuilder::ValidateTraitStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 177 · prototype

```
bool FAnimNextSimpleAnimGraphBuilder::ValidateTraitStruct(int32 InStackIndex,int32 InTraitIndex,TConstStructView<FAnimNextTraitSharedData> InStruct) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343363)

<a id="sym-344592"></a>

## FAnimNextSimpleAnimGraphBuilder::ValidateLink

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 178 · prototype

```
bool FAnimNextSimpleAnimGraphBuilder::ValidateLink(int32 InOutputStackIndex,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputChildName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343364)

<a id="sym-344593"></a>

## FAnimNextSimpleAnimGraphBuilder::ValidateVariableMapping

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 179 · prototype

```
bool FAnimNextSimpleAnimGraphBuilder::ValidateVariableMapping(FAnimNextVariableReference InVariable,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputPropertyName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343365)

<a id="sym-344594"></a>

## FAnimNextSimpleAnimGraphBuilder::AutoMapTraitHelper

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 180 · prototype

```
void FAnimNextSimpleAnimGraphBuilder::AutoMapTraitHelper(int32 InStackIndex,const UScriptStruct * TraitStruct)
```

[Разбор связанной реализации](symbols-0344.md#sym-343367)

<a id="sym-344595"></a>

## FAnimNextSimpleAnimGraphBuilder::Build

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 183 · prototype

```
UE_API bool FAnimNextSimpleAnimGraphBuilder::Build(UE::UAF::FAnimGraphBuilderContext & InContext) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343359)

Комментарий исходника

```
FAnimNextAnimGraphBuilder interface
```

<a id="sym-344596"></a>

## FAnimNextSimpleAnimGraphBuilder::RecalculateKey

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Factory/AnimNextSimpleAnimGraphBuilder.h, строка 184 · prototype

```
UE_API uint64 FAnimNextSimpleAnimGraphBuilder::RecalculateKey() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343381)

<a id="sym-344597"></a>

## UE::UAF::FAnimGraphReference::FAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 34 · prototype

```
UE::UAF::FAnimGraphReference::FAnimGraphReference()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344598"></a>

## UE::UAF::FAnimGraphReference::FAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 42 · prototype

```
UE_API UE::UAF::FAnimGraphReference::FAnimGraphReference(TNonNullPtr<const UUAFAnimGraph> InAnimGraph,const FUAFWeakSystemReference & InSystemReference,FAnimNextFactoryParams && InFactoryParams=FAnimNextFactoryParams ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343394)

Комментарий исходника

```
Construct an owning handle to a graph instance.
Constructs a FAnimNextGraphInstance for use by worker threads and minimally pre-allocates it
Can be called on any thread
@param    InAnimGraph        The graph asset to create this instance from
@param    InSystemReference  The system that the graph will be used with. Graphs can only be used within a single system
@param    InFactoryParams    The factory params to construct the instance with
```

<a id="sym-344599"></a>

## UE::UAF::FAnimGraphReference::ToWeakRef

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 45 · prototype

```
UE_API FWeakAnimGraphReference UE::UAF::FAnimGraphReference::ToWeakRef() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343395)

Комментарий исходника

```
Make a weak reference from this owning reference
```

<a id="sym-344600"></a>

## UE::UAF::FAnimGraphReference::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 49 · prototype

```
UE_API void UE::UAF::FAnimGraphReference::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343396)

Комментарий исходника

```
Reset this handle to invalid - gives up ownership
Can be called on any thread
```

<a id="sym-344601"></a>

## UE::UAF::FAnimGraphReference::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 53 · prototype

```
UE_API bool UE::UAF::FAnimGraphReference::IsValid() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343397)

Комментарий исходника

```
Check if this handle is valid
Can be called on any thread.
```

<a id="sym-344602"></a>

## UE::UAF::FAnimGraphReference::GetAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 57 · prototype

```
UE_API const UUAFAnimGraph * UE::UAF::FAnimGraphReference::GetAnimGraph() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343398)

Комментарий исходника

```
Get the anim graph that this handle references
Can be called on any thread.
```

<a id="sym-344603"></a>

## UE::UAF::FAnimGraphReference::QueueTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 62 · prototype

```
UE_API void UE::UAF::FAnimGraphReference::QueueTask(FUniqueAnimGraphTask && InTaskFunction) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343400)

Комментарий исходника

```
Queue task to execute on the instance
Can be called on any thread.
@param	InTaskFunction		The function to run
```

<a id="sym-344604"></a>

## UE::UAF::FAnimGraphReference::SetDebugName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 65 · prototype

```
UE_API void UE::UAF::FAnimGraphReference::SetDebugName(FName InName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343402)

Комментарий исходника

```
Sets the debug name for the instance, used for tracing etc.
```

<a id="sym-344605"></a>

## UE::UAF::FAnimGraphReference::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 68 · prototype

```
UE_API void UE::UAF::FAnimGraphReference::AddReferencedObjects(FReferenceCollector & InCollector) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343403)

Комментарий исходника

```
GC support
```

<a id="sym-344606"></a>

## UE::UAF::FAnimGraphReference::GetOrAllocate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphReference.h, строка 75 · prototype

```
UE_API TSharedPtr<FAnimNextGraphInstance> UE::UAF::FAnimGraphReference::GetOrAllocate(FExecutionContext & InContext,const FTraitBinding & InBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343399)

Комментарий исходника

```
Gets or allocate & binds the graph instance
Fully allocates the graph if it is only preallocated
Can be called on any thread.
@param    InBinding    The current binding (this must be called during a graph execution)
```

<a id="sym-344607"></a>

## UE::UAF::FAnimGraphTaskContext::GetAnimGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphTaskContext.h, строка 26 · prototype

```
UE_API FAnimNextGraphInstance & UE::UAF::FAnimGraphTaskContext::GetAnimGraphInstance() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343404)

Комментарий исходника

```
Get the graph instance
```

<a id="sym-344608"></a>

## UE::UAF::FAnimGraphTaskContext::FAnimGraphTaskContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimGraphTaskContext.h, строка 33 · prototype

```
UE_API UE::UAF::FAnimGraphTaskContext::FAnimGraphTaskContext(FAnimNextGraphInstance & InGraphInstance)
```

[Разбор связанной реализации](symbols-0344.md#sym-343405)

<a id="sym-344609"></a>

## FAnimNextGraphInjectionData::HasValidEvaluationModifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimGraph.h, строка 55 · function

```
bool FAnimNextGraphInjectionData::HasValidEvaluationModifier() const
```

Возвращает результат EvaluationModifier.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает EvaluationModifier.IsValid()
```

<a id="sym-344610"></a>

## FAnimNextAnimGraph::FAnimNextAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimGraph.h, строка 79 · prototype

```
FAnimNextAnimGraph::FAnimNextAnimGraph()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344611"></a>

## FAnimNextAnimGraph::IsEqualForInjectionSiteChange

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimGraph.h, строка 87 · prototype

```
UE_API bool FAnimNextAnimGraph::IsEqualForInjectionSiteChange(const FAnimNextAnimGraph & InOther) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343406)

Комментарий исходника

```
Check if this graph is 'equal' when applied to an injection site (i.e. whether a change should trigger a re-injection)
```

<a id="sym-344612"></a>

## UUAFAnimGraph::UUAFAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 93 · prototype

```
UE_API UUAFAnimGraph::UUAFAnimGraph(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0344.md#sym-343409)

<a id="sym-344613"></a>

## UUAFAnimGraph::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 96 · prototype

```
UE_API void UUAFAnimGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0344.md#sym-343413)

Комментарий исходника

```
UObject interface
```

<a id="sym-344614"></a>

## UUAFAnimGraph::BeginDestroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 98 · prototype

```
UE_API void UUAFAnimGraph::BeginDestroy()
```

[Разбор связанной реализации](symbols-0344.md#sym-343412)

<a id="sym-344615"></a>

## UUAFAnimGraph::GetPreloadDependencies

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 101 · prototype

```
UE_API void UUAFAnimGraph::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0344.md#sym-343414)

<a id="sym-344616"></a>

## UUAFAnimGraph::PreAllocateInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 108 · prototype

```
UE_API TSharedPtr<FAnimNextGraphInstance> UUAFAnimGraph::PreAllocateInstance(const UE::UAF::FGraphAllocationParams & InParams=UE::UAF::FGraphAllocationParams (),FAnimNextFactoryParams && InFactoryParams=FAnimNextFactoryParams ()) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343410)

Комментарий исходника

```
Pre-allocates an instance of the graph
@param	InParams		Parameters to pre-allocate the graph with
@param	InFactoryParams	Factory parameters to apply to the graph when allocated
@return the pre-allocated instance.
```

<a id="sym-344617"></a>

## UUAFAnimGraph::AllocateInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 114 · prototype

```
UE_API TSharedPtr<FAnimNextGraphInstance> UUAFAnimGraph::AllocateInstance(const UE::UAF::FGraphAllocationParams & InParams=UE::UAF::FGraphAllocationParams (),FAnimNextFactoryParams && InFactoryParams=FAnimNextFactoryParams ()) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343411)

Комментарий исходника

```
Allocates an instance of the graph according to the supplied parameters
@param	InParams		Parameters to allocate the graph with
@param	InFactoryParams	Factory parameters to apply to the graph when allocated
@return the allocated instance. This can be invalid if the entry point was not found or the graph's root trait is invalid.
```

<a id="sym-344618"></a>

## UUAFAnimGraph::LoadFromArchiveBuffer

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 118 · prototype

```
UE_API bool UUAFAnimGraph::LoadFromArchiveBuffer(const TArray<uint8> & SharedDataArchiveBuffer)
```

[Разбор связанной реализации](symbols-0344.md#sym-343415)

Комментарий исходника

```
Loads the graph data from the provided archive buffer and returns true on success, false otherwise
```

<a id="sym-344619"></a>

## UUAFAnimGraph::OnPreForceDeleteObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 121 · prototype

```
void UUAFAnimGraph::OnPreForceDeleteObjects(const TArray<UObject * > & ObjectsToDelete)
```

[Разбор связанной реализации](symbols-0344.md#sym-343416)

<a id="sym-344620"></a>

## UUAFAnimGraph::FreezeGraphInstances

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 127 · prototype

```
UE_API void UUAFAnimGraph::FreezeGraphInstances()
```

[Разбор связанной реализации](symbols-0344.md#sym-343417)

Комментарий исходника

```
During graph compilation, if we have existing graph instances, we freeze them by releasing their memory before thawing them
Freezing is a partial release of resources that retains the necessary information to re-create things safely
```

<a id="sym-344621"></a>

## UUAFAnimGraph::ThawGraphInstances

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextAnimationGraph.h, строка 130 · prototype

```
UE_API void UUAFAnimGraph::ThawGraphInstances()
```

[Разбор связанной реализации](symbols-0344.md#sym-343418)

Комментарий исходника

```
During graph compilation, once compilation is done we thaw existing graph instances to reallocate their memory
```

<a id="sym-344622"></a>

## FAnimNextGraphInstance::FAnimNextGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 68 · prototype

```
UE_API FAnimNextGraphInstance::FAnimNextGraphInstance()
```

[Разбор связанной реализации](symbols-0344.md#sym-343420)

Комментарий исходника

```
Creates an empty graph instance that doesn't reference anything
```

<a id="sym-344623"></a>

## FAnimNextGraphInstance::FAnimNextGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 71 · prototype

```
FAnimNextGraphInstance::FAnimNextGraphInstance(const FAnimNextGraphInstance &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-344624"></a>

## FAnimNextGraphInstance::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 72 · prototype

```
FAnimNextGraphInstance & FAnimNextGraphInstance::operator =(const FAnimNextGraphInstance &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-344625"></a>

## FAnimNextGraphInstance::~FAnimNextGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 75 · prototype

```
UE_API FAnimNextGraphInstance::~FAnimNextGraphInstance()
```

[Разбор связанной реализации](symbols-0344.md#sym-343421)

Комментарий исходника

```
If the graph instance is allocated, we release it during destruction
```

<a id="sym-344626"></a>

## FAnimNextGraphInstance::Release

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 78 · prototype

```
UE_API void FAnimNextGraphInstance::Release()
```

[Разбор связанной реализации](symbols-0344.md#sym-343422)

Комментарий исходника

```
Releases the graph instance and frees all corresponding memory
```

<a id="sym-344627"></a>

## FAnimNextGraphInstance::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 81 · prototype

```
UE_API bool FAnimNextGraphInstance::IsValid() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343423)

Комментарий исходника

```
Returns true if we have a live graph instance, false otherwise
```

<a id="sym-344628"></a>

## FAnimNextGraphInstance::GetAnimationGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 84 · prototype

```
UE_API const UUAFAnimGraph * FAnimNextGraphInstance::GetAnimationGraph() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343424)

Комментарий исходника

```
Returns the animation graph used by this instance or nullptr if the instance is invalid
```

<a id="sym-344629"></a>

## FAnimNextGraphInstance::GetEntryPoint

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 87 · prototype

```
UE_API FName FAnimNextGraphInstance::GetEntryPoint() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343425)

Комментарий исходника

```
Returns the entry point in Graph that this instance corresponds to
```

<a id="sym-344630"></a>

## FAnimNextGraphInstance::GetGraphRootPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 90 · prototype

```
UE_API UE::UAF::FWeakTraitPtr FAnimNextGraphInstance::GetGraphRootPtr() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343426)

Комментарий исходника

```
Returns a weak handle to the root trait instance
```

<a id="sym-344631"></a>

## FAnimNextGraphInstance::GetModuleInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 93 · prototype

```
UE_API FAnimNextModuleInstance * FAnimNextGraphInstance::GetModuleInstance() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343427)

Комментарий исходника

```
Returns the module instance that owns us or nullptr if we are invalid
```

<a id="sym-344632"></a>

## FAnimNextGraphInstance::GetModuleInstanceReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 96 · prototype

```
UE_API FUAFWeakSystemReference FAnimNextGraphInstance::GetModuleInstanceReference() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343428)

Комментарий исходника

```
Returns the system instance that owns us as a weak reference. Can be invalid if we are not owned by a system.
```

<a id="sym-344633"></a>

## FAnimNextGraphInstance::GetParentGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 99 · prototype

```
UE_API FAnimNextGraphInstance * FAnimNextGraphInstance::GetParentGraphInstance() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343429)

Комментарий исходника

```
Returns the parent graph instance that owns us or nullptr for the root graph instance or if we are invalid
```

<a id="sym-344634"></a>

## FAnimNextGraphInstance::GetRootGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 102 · prototype

```
UE_API FAnimNextGraphInstance * FAnimNextGraphInstance::GetRootGraphInstance() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343430)

Комментарий исходника

```
Returns the root graph instance that owns us and the components or nullptr if we are invalid
```

<a id="sym-344635"></a>

## FAnimNextGraphInstance::UsesAnimationGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 105 · prototype

```
UE_API bool FAnimNextGraphInstance::UsesAnimationGraph(const UUAFAnimGraph * InAnimationGraph) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343431)

Комментарий исходника

```
Check to see if this instance data matches the provided animation graph
```

<a id="sym-344636"></a>

## FAnimNextGraphInstance::UsesEntryPoint

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 108 · prototype

```
UE_API bool FAnimNextGraphInstance::UsesEntryPoint(FName InEntryPoint) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343432)

Комментарий исходника

```
Check to see if this instance data matches the provided graph entry point
```

<a id="sym-344637"></a>

## FAnimNextGraphInstance::IsRoot

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 111 · prototype

```
UE_API bool FAnimNextGraphInstance::IsRoot() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343433)

Комментарий исходника

```
Returns whether or not this graph instance is the root graph instance or false otherwise
```

<a id="sym-344638"></a>

## FAnimNextGraphInstance::HasUpdated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 114 · prototype

```
UE_API bool FAnimNextGraphInstance::HasUpdated() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343434)

Комментарий исходника

```
Returns whether or not this graph instance has updated at least once
```

<a id="sym-344639"></a>

## FAnimNextGraphInstance::MarkAsUpdated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 117 · prototype

```
UE_API void FAnimNextGraphInstance::MarkAsUpdated()
```

[Разбор связанной реализации](symbols-0344.md#sym-343435)

Комментарий исходника

```
Called each time the graph updates to mark the instance as updated
```

<a id="sym-344640"></a>

## FAnimNextGraphInstance::ExecuteLatentPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 122 · prototype

```
UE_API void FAnimNextGraphInstance::ExecuteLatentPins(const TConstArrayView<UE::UAF::FLatentPropertyHandle> & LatentHandles,void * DestinationBasePtr,float DeltaTime,bool bIsFrozen,bool bJustBecameRelevant)
```

[Разбор связанной реализации](symbols-0344.md#sym-343436)

Комментарий исходника

```
Executes a list of latent RigVM pins and writes the result into the destination pointer (latent handle offsets are using the destination as base)
When frozen, latent handles that can freeze are skipped, all others will execute
```

<a id="sym-344641"></a>

## FAnimNextGraphInstance::CopyVariablesToLatentPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 126 · prototype

```
void FAnimNextGraphInstance::CopyVariablesToLatentPins(const TConstArrayView<UE::UAF::FLatentPropertyHandle> & LatentHandles,void * DestinationBasePtr,bool bIsFrozen,bool bJustBecameRelevant)
```

[Разбор связанной реализации](symbols-0344.md#sym-343437)

Комментарий исходника

```
When a group of latent pins do not require RigVM to operate, this copies the values directly from variables rather than calling ExecuteLatentPins.
When frozen, latent handles that can freeze are skipped, all others will execute
```

<a id="sym-344642"></a>

## FAnimNextGraphInstance::AllocateVariablesInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 129 · prototype

```
void FAnimNextGraphInstance::AllocateVariablesInternal(const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides,TWeakPtr<FAnimNextGraphInstance> InParentGraphInstance)
```

[Разбор связанной реализации](symbols-0344.md#sym-343439)

Комментарий исходника

```
Performs allocation of internal variable data structures
```

<a id="sym-344643"></a>

## FAnimNextGraphInstance::AllocateGraphInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 132 · prototype

```
void FAnimNextGraphInstance::AllocateGraphInternal()
```

[Разбор связанной реализации](symbols-0344.md#sym-343441)

Комментарий исходника

```
Performs allocation of graph root ptr
```

<a id="sym-344644"></a>

## FAnimNextGraphInstance::Freeze

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 137 · prototype

```
UE_API void FAnimNextGraphInstance::Freeze()
```

[Разбор связанной реализации](symbols-0344.md#sym-343442)

Комментарий исходника

```
During graph compilation, if we have existing graph instances, we freeze them by releasing their memory before thawing them
Freezing is a partial release of resources that retains the necessary information to re-create things safely
```

<a id="sym-344645"></a>

## FAnimNextGraphInstance::Thaw

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 140 · prototype

```
UE_API void FAnimNextGraphInstance::Thaw()
```

[Разбор связанной реализации](symbols-0344.md#sym-343443)

Комментарий исходника

```
During graph compilation, once compilation is done we thaw existing graph instances to reallocate their memory
```

<a id="sym-344646"></a>

## FAnimNextGraphInstance::RegisterWithGC

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 145 · prototype

```
void FAnimNextGraphInstance::RegisterWithGC(const UE::UAF::FWeakTraitPtr & InTraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343444)

Комментарий исходника

```
Registers the provided trait with the GC system
Once registered, IGarbageCollection::AddReferencedObjects will be called on it during GC
```

<a id="sym-344647"></a>

## FAnimNextGraphInstance::UnregisterWithGC

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 148 · prototype

```
void FAnimNextGraphInstance::UnregisterWithGC(const UE::UAF::FWeakTraitPtr & InTraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343445)

Комментарий исходника

```
Unregisters the provided trait from the GC system
```

<a id="sym-344648"></a>

## FAnimNextGraphInstance::RunOrQueueTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 151 · prototype

```
void FAnimNextGraphInstance::RunOrQueueTask(UE::UAF::FUniqueAnimGraphTask && InTaskFunction)
```

[Разбор связанной реализации](symbols-0344.md#sym-343447)

Комментарий исходника

```
Runs a task or queues it until AllocateVariablesInternal
```

<a id="sym-344649"></a>

## FAnimNextGraphInstance::FGCHandler::FGCHandler

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 157 · function

```
FAnimNextGraphInstance::FGCHandler::FGCHandler(FAnimNextGraphInstance & InOwner)
```

AST · строки 157–159

```
158 Инициализирует — : Owner(InOwner)
159 Пустое тело функции.
```

<a id="sym-344650"></a>

## FAnimNextGraphInstance::FGCHandler::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 162 · prototype

```
void FAnimNextGraphInstance::FGCHandler::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0344.md#sym-343448)

Комментарий исходника

```
FGCObject implementation
```

<a id="sym-344651"></a>

## FAnimNextGraphInstance::FGCHandler::GetReferencerName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/AnimNextGraphInstance.h, строка 163 · prototype

```
FString FAnimNextGraphInstance::FGCHandler::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343449)

<a id="sym-344652"></a>

## UE::UAF::TraceGraphInstances

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFAnimGraphTrace.h, строка 15 · prototype

```
void UE::UAF::TraceGraphInstances(const FAnimNextGraphInstance & RootGraph)
```

[Разбор связанной реализации](symbols-0344.md#sym-343535)

<a id="sym-344653"></a>

## UE::UAF::TraceEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFAnimGraphTrace.h, строка 16 · prototype

```
void UE::UAF::TraceEvaluationProgram(const FEvaluationProgram & Program,const FAnimNextGraphInstance & RootGraph)
```

[Разбор связанной реализации](symbols-0344.md#sym-343536)

<a id="sym-344654"></a>

## UE::UAF::TraceEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFAnimGraphTrace.h, строка 17 · prototype

```
void UE::UAF::TraceEvaluationProgram(const FEvaluationProgram & Program,const FUAFAssetInstance & AssetInstance,const UObject * OuterObject)
```

[Разбор связанной реализации](symbols-0344.md#sym-343537)

<a id="sym-344655"></a>

## FUAFGraphInstanceComponent::FUAFGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFGraphInstanceComponent.h, строка 33 · prototype

```
FUAFGraphInstanceComponent::FUAFGraphInstanceComponent()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344656"></a>

## FUAFGraphInstanceComponent::~FUAFGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFGraphInstanceComponent.h, строка 35 · prototype

```
FUAFGraphInstanceComponent::~FUAFGraphInstanceComponent()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344657"></a>

## FUAFGraphInstanceComponent::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFGraphInstanceComponent.h, строка 38 · prototype

```
UE_API FAnimNextGraphInstance & FUAFGraphInstanceComponent::GetGraphInstance()
```

[Разбор связанной реализации](symbols-0344.md#sym-343538)

Комментарий исходника

```
Returns the owning graph instance this component lives on
```

<a id="sym-344658"></a>

## FUAFGraphInstanceComponent::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFGraphInstanceComponent.h, строка 41 · prototype

```
UE_API const FAnimNextGraphInstance & FUAFGraphInstanceComponent::GetGraphInstance() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343539)

Комментарий исходника

```
Returns the owning graph instance this component lives on
```

<a id="sym-344659"></a>

## FUAFGraphInstanceComponent::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFGraphInstanceComponent.h, строка 46 · function

```
void FUAFGraphInstanceComponent::PreUpdate(UE::UAF::FExecutionContext & Context)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-344660"></a>

## FUAFGraphInstanceComponent::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFGraphInstanceComponent.h, строка 50 · function

```
void FUAFGraphInstanceComponent::PostUpdate(UE::UAF::FExecutionContext & Context)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-344661"></a>

## FUAFGraphInstanceComponent::OnTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/UAFGraphInstanceComponent.h, строка 53 · function

```
void FUAFGraphInstanceComponent::OnTraitEvent(UE::UAF::FExecutionContext & Context,FAnimNextTraitEvent & Event)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-344662"></a>

## UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 33 · prototype

```
UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344663"></a>

## UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 37 · prototype

```
UE_API UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference(const FAnimGraphReference & InAnimGraphReference)
```

[Разбор связанной реализации](symbols-0344.md#sym-343544)

Комментарий исходника

```
Construct a non-owning reference to a graph instance.
Can be called on any thread
```

<a id="sym-344664"></a>

## UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 41 · prototype

```
UE_API UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference(const TSharedPtr<FAnimNextGraphInstance> & InAnimGraphInstance)
```

[Разбор связанной реализации](symbols-0344.md#sym-343545)

Комментарий исходника

```
Construct a non-owning reference to a graph instance.
Can be called on any thread
```

<a id="sym-344665"></a>

## UE::UAF::FWeakAnimGraphReference::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 45 · prototype

```
UE_API void UE::UAF::FWeakAnimGraphReference::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343546)

Комментарий исходника

```
Reset this handle to invalid - gives up ownership
Can be called on any thread
```

<a id="sym-344666"></a>

## UE::UAF::FWeakAnimGraphReference::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 49 · prototype

```
UE_API bool UE::UAF::FWeakAnimGraphReference::IsValid() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343547)

Комментарий исходника

```
Check if this handle is valid
Can be called on any thread.
```

<a id="sym-344667"></a>

## UE::UAF::FWeakAnimGraphReference::GetAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 53 · prototype

```
UE_API const UUAFAnimGraph * UE::UAF::FWeakAnimGraphReference::GetAnimGraph() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343548)

Комментарий исходника

```
Get the anim graph that this handle references
Can be called on any thread.
```

<a id="sym-344668"></a>

## UE::UAF::FWeakAnimGraphReference::QueueTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 58 · prototype

```
UE_API void UE::UAF::FWeakAnimGraphReference::QueueTask(FUniqueAnimGraphTask && InTaskFunction) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343550)

Комментарий исходника

```
Queue task to execute on the instance
Can be called on any thread.
@param	InTaskFunction		The function to run
```

<a id="sym-344669"></a>

## UE::UAF::FWeakAnimGraphReference::SetDebugName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 61 · prototype

```
UE_API void UE::UAF::FWeakAnimGraphReference::SetDebugName(FName InName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343552)

Комментарий исходника

```
Sets the debug name for the instance, used for tracing etc.
```

<a id="sym-344670"></a>

## UE::UAF::FWeakAnimGraphReference::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 64 · prototype

```
UE_API void UE::UAF::FWeakAnimGraphReference::AddReferencedObjects(FReferenceCollector & InCollector) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343553)

Комментарий исходника

```
GC support
```

<a id="sym-344671"></a>

## UE::UAF::FWeakAnimGraphReference::GetOrAllocate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Graph/WeakAnimGraphReference.h, строка 74 · prototype

```
UE_API TSharedPtr<FAnimNextGraphInstance> UE::UAF::FWeakAnimGraphReference::GetOrAllocate(const FExecutionContext & InContext,const FTraitBinding & InBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343549)

Комментарий исходника

```
Gets or allocate & binds the graph instance
Fully allocates the graph if it is only preallocated
Can be called on any thread.
@param    InBinding    The current binding (this must be called during a graph execution)
```

<a id="sym-344672"></a>

## UE::UAF::IEvaluationModifier::~IEvaluationModifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/IEvaluationModifier.h, строка 15 · prototype

```
UE::UAF::IEvaluationModifier::~IEvaluationModifier()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344673"></a>

## UE::UAF::IEvaluationModifier::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/IEvaluationModifier.h, строка 18 · prototype

```
void UE::UAF::IEvaluationModifier::PreEvaluate(FEvaluateTraversalContext & Context) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-344674"></a>

## UE::UAF::IEvaluationModifier::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/IEvaluationModifier.h, строка 21 · prototype

```
void UE::UAF::IEvaluationModifier::PostEvaluate(FEvaluateTraversalContext & Context) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-344675"></a>

## UUAFInjectionLibrary::IsSlotActive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionLibrary.h, строка 19 · prototype

```
bool UUAFInjectionLibrary::IsSlotActive(const UUAFComponent * UAFComponent,FName SlotNodeName)
```

[Разбор связанной реализации](symbols-0344.md#sym-343614)

Комментарий исходника

```
Return true if the running UAF System has an active montage in the given slot. A UAnimMontage that is playing in the slot and blending out is not determined to be "active".
```

<a id="sym-344676"></a>

## UE::UAF::FInjectionRequest::GetArgs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 196 · prototype

```
const FInjectionRequestArgs & UE::UAF::FInjectionRequest::GetArgs() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343618)

Комментарий исходника

```
Returns the arguments this request is using
```

<a id="sym-344677"></a>

## UE::UAF::FInjectionRequest::GetLifetimeEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 199 · prototype

```
const FInjectionLifetimeEvents & UE::UAF::FInjectionRequest::GetLifetimeEvents() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343620)

Комментарий исходника

```
Returns the lifetime delegates this request is using
```

<a id="sym-344678"></a>

## UE::UAF::FInjectionRequest::GetStatus

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 202 · prototype

```
EInjectionStatus UE::UAF::FInjectionRequest::GetStatus() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343622)

Комментарий исходника

```
Returns the request status
```

<a id="sym-344679"></a>

## UE::UAF::FInjectionRequest::GetTimelineState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 205 · prototype

```
const FTimelineState & UE::UAF::FInjectionRequest::GetTimelineState() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343623)

Комментарий исходника

```
Returns the current timeline state (make sure to enable FInjectionRequestArgs::bTrackTimelineProgress to use this)
```

<a id="sym-344680"></a>

## UE::UAF::FInjectionRequest::HasExpired

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 208 · prototype

```
bool UE::UAF::FInjectionRequest::HasExpired() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343624)

Комментарий исходника

```
Returns whether or not this request has expired
```

<a id="sym-344681"></a>

## UE::UAF::FInjectionRequest::HasCompleted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 211 · prototype

```
bool UE::UAF::FInjectionRequest::HasCompleted() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343625)

Комментарий исходника

```
Returns whether or not this request has completed (might have been interrupted)
```

<a id="sym-344682"></a>

## UE::UAF::FInjectionRequest::IsPlaying

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 214 · prototype

```
bool UE::UAF::FInjectionRequest::IsPlaying() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343626)

Комментарий исходника

```
Returns whether or not this request is playing (might be blending out or interrupted)
```

<a id="sym-344683"></a>

## UE::UAF::FInjectionRequest::IsBlendingOut

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 217 · prototype

```
bool UE::UAF::FInjectionRequest::IsBlendingOut() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343627)

Комментарий исходника

```
Returns whether or not this request is blending out
```

<a id="sym-344684"></a>

## UE::UAF::FInjectionRequest::WasInterrupted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 220 · prototype

```
bool UE::UAF::FInjectionRequest::WasInterrupted() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343628)

Комментарий исходника

```
Returns whether or not this request was interrupted (by Stop or by another request)
```

<a id="sym-344685"></a>

## UE::UAF::FInjectionRequest::ExternalAddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 222 · prototype

```
void UE::UAF::FInjectionRequest::ExternalAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0344.md#sym-343631)

<a id="sym-344686"></a>

## UE::UAF::FInjectionRequest::SetVariable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 228 · function

```
void UE::UAF::FInjectionRequest::SetVariable(const FAnimNextVariableReference & InVariable,const ValueType & InValue)
```

AST · строки 228–234

```
230 Вызывает QueueTask([InVariable, InValue](const FInstanceTaskContext& InContext) { InContext.SetVariable(InVariable, InValue); })
```

<a id="sym-344687"></a>

## UE::UAF::FInjectionRequest::SetVariable::__anonfdea4d240102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 231 · function

```
UE::UAF::FInjectionRequest::SetVariable::__anonfdea4d240102(const FInstanceTaskContext& InContext)
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [InVariable, InValue]
232 Вызывает InContext.SetVariable(InVariable, InValue)
```

<a id="sym-344688"></a>

## UE::UAF::FInjectionRequest::AccessVariable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 240 · function

```
void UE::UAF::FInjectionRequest::AccessVariable(const FAnimNextVariableReference & InVariable,TUniqueFunction<void (ValueType &)> InFunction)
```

AST · строки 240–246

```
242 Вызывает QueueTask([InVariable, Function = MoveTemp(InFunction)](const FInstanceTaskContext& InContext) { InContext.AccessVariable(InVariable, Function); })
```

<a id="sym-344689"></a>

## UE::UAF::FInjectionRequest::AccessVariable::__anonfdea4d240202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 243 · function

```
UE::UAF::FInjectionRequest::AccessVariable::__anonfdea4d240202(const FInstanceTaskContext& InContext)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [InVariable, Function = MoveTemp(InFunction)]
244 Вызывает InContext.AccessVariable(InVariable, Function)
```

<a id="sym-344690"></a>

## UE::UAF::FInjectionRequest::AccessVariablesStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 251 · function

```
void UE::UAF::FInjectionRequest::AccessVariablesStruct(TUniqueFunction<void (StructType &)> InFunction) const
```

AST · строки 251–257

```
253 Вызывает QueueTask([Function = MoveTemp(InFunction)](const FInstanceTaskContext& InContext) { InContext.AccessVariablesStruct(Function); })
```

<a id="sym-344691"></a>

## UE::UAF::FInjectionRequest::AccessVariablesStruct::__anonfdea4d240302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 254 · function

```
UE::UAF::FInjectionRequest::AccessVariablesStruct::__anonfdea4d240302(const FInstanceTaskContext& InContext)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [Function = MoveTemp(InFunction)]
255 Вызывает InContext.AccessVariablesStruct(Function)
```

<a id="sym-344692"></a>

## UE::UAF::FInjectionRequest::QueueTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 260 · prototype

```
void UE::UAF::FInjectionRequest::QueueTask(FUniqueInstanceTask && InTask)
```

[Разбор связанной реализации](symbols-0344.md#sym-343633)

Комментарий исходника

```
Queues a task to run on the injected instance prior to execution. Use this to set variables etc.
```

<a id="sym-344693"></a>

## UE::UAF::FInjectionRequest::Inject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 264 · prototype

```
bool UE::UAF::FInjectionRequest::Inject(FInjectionRequestArgs && InRequestArgs,FInjectionLifetimeEvents && InLifetimeEvents,UObject * InHost,FUAFWeakSystemReference InReference)
```

[Разбор связанной реализации](symbols-0344.md#sym-343615)

Комментарий исходника

```
Sends this request to the specified host and it will attempt to play with the requested arguments
```

<a id="sym-344694"></a>

## UE::UAF::FInjectionRequest::Uninject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 267 · prototype

```
void UE::UAF::FInjectionRequest::Uninject()
```

[Разбор связанной реализации](symbols-0344.md#sym-343616)

Комментарий исходника

```
Interrupts this request and request that we transition to the source input on the playing injection site
```

<a id="sym-344695"></a>

## UE::UAF::FInjectionRequest::GetMutableArgs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 270 · prototype

```
FInjectionRequestArgs & UE::UAF::FInjectionRequest::GetMutableArgs()
```

[Разбор связанной реализации](symbols-0344.md#sym-343619)

Комментарий исходника

```
Returns the arguments this request is using
```

<a id="sym-344696"></a>

## UE::UAF::FInjectionRequest::GetMutableLifetimeEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 273 · prototype

```
FInjectionLifetimeEvents & UE::UAF::FInjectionRequest::GetMutableLifetimeEvents()
```

[Разбор связанной реализации](symbols-0344.md#sym-343621)

Комментарий исходника

```
Returns the lifetime delegates this request is using
```

<a id="sym-344697"></a>

## UE::UAF::FInjectionRequest::OnStatusUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 275 · prototype

```
void UE::UAF::FInjectionRequest::OnStatusUpdate(EInjectionStatus NewStatus)
```

[Разбор связанной реализации](symbols-0344.md#sym-343629)

<a id="sym-344698"></a>

## UE::UAF::FInjectionRequest::OnTimelineUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 277 · prototype

```
void UE::UAF::FInjectionRequest::OnTimelineUpdate(const FTimelineState & NewTimelineState)
```

[Разбор связанной реализации](symbols-0344.md#sym-343630)

<a id="sym-344699"></a>

## UE::UAF::FInjectionRequest::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 280 · prototype

```
void UE::UAF::FInjectionRequest::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0344.md#sym-343632)

Комментарий исходника

```
GC API
```

<a id="sym-344700"></a>

## UE::UAF::FInjectionRequest::ValidateArgs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 283 · prototype

```
bool UE::UAF::FInjectionRequest::ValidateArgs(const FInjectionRequestArgs & InRequestArgs)
```

[Разбор связанной реализации](symbols-0344.md#sym-343617)

Комментарий исходника

```
Validate this set of args is set up correctly for injection
```

<a id="sym-344701"></a>

## UE::UAF::FInjectionRequest::FlushTasks

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 286 · prototype

```
void UE::UAF::FInjectionRequest::FlushTasks(const FInstanceTaskContext & InContext)
```

[Разбор связанной реализации](symbols-0344.md#sym-343634)

Комментарий исходника

```
Flush any pending tasks, with the initialize task on the request args getting run once first
```

<a id="sym-344702"></a>

## UE::UAF::MakeInjectionRequest

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionRequest.h, строка 325 · function

```
FInjectionRequestPtr UE::UAF::MakeInjectionRequest()
```

AST · строки 325–328

```
327 Возвращает MakeShared<FInjectionRequest>()
```

<a id="sym-344703"></a>

## FAnimNextInjectionSite::FAnimNextInjectionSite

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionSite.h, строка 19 · function

```
FAnimNextInjectionSite::FAnimNextInjectionSite()
```

AST · строки 19–22

```
20 Инициализирует — : bUseModuleFallback(true)
21 Пустое тело функции.
```

<a id="sym-344704"></a>

## FAnimNextInjectionSite::FAnimNextInjectionSite

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionSite.h, строка 24 · function

```
FAnimNextInjectionSite::FAnimNextInjectionSite(const FAnimNextVariableReference & InDesiredSite)
```

AST · строки 24–28

```
25 Инициализирует — : DesiredSite(InDesiredSite) , bUseModuleFallback(!InDesiredSite.IsNone())
27 Пустое тело функции.
```

<a id="sym-344705"></a>

## FAnimNextInjectionSite::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionSite.h, строка 45 · prototype

```
bool FAnimNextInjectionSite::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0344.md#sym-343635)

<a id="sym-344706"></a>

## FAnimNextInjectionSite::PostSerialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionSite.h, строка 46 · prototype

```
void FAnimNextInjectionSite::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0344.md#sym-343636)

<a id="sym-344707"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionStatus.h, строка 45 · prototype

```
ENUM_CLASS_FLAGS(EAnimNextInjectionStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-344708"></a>

## UE::UAF::FInjectionUtils::PlayAnim

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionUtils.h, строка 45 · prototype

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::PlayAnim(UUAFComponent * InComponent,const FInjectionSite & InSite,UAnimSequence * InAnimSequence,FPlayAnimArgs && InArgs=FPlayAnimArgs (),const FInjectionBlendSettings & InBlendInSettings=FInjectionBlendSettings (),const FInjectionBlendSettings & InBlendOutSettings=FInjectionBlendSettings (),FInjectionLifetimeEvents && InLifetimeEvents=FInjectionLifetimeEvents ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343653)

Комментарий исходника

```
Injects an animation sequence into a running AnimNext module
@param InComponent          The UAnimNextComponent that hosts the module being played on
@param InHost               The object that hosts the module (e.g. UAnimNextComponent) being played on
@param InSystemReference    The system reference being injected into
@param InSite               The injection site to 'play' the animation sequence on
@param InAnimSequence       The animation sequence to play
@param InArgs               Optional args to use
@param InBlendInSettings    The blend in settings
@param InBlendOutSettings   The blend in settings
@param InLifetimeEvents     Delegates called for various request lifetime events
@return the new injection request for tracking, or an invalid request if injection failed. This can be discarded for fire-and-forget style behavior.
```

<a id="sym-344709"></a>

## UE::UAF::FInjectionUtils::PlayAnimHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionUtils.h, строка 55 · prototype

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::PlayAnimHandle(UObject * InHost,FUAFWeakSystemReference InSystemReference,const FInjectionSite & InSite,UAnimSequence * InAnimSequence,FPlayAnimArgs && InArgs=FPlayAnimArgs (),const FInjectionBlendSettings & InBlendInSettings=FInjectionBlendSettings (),const FInjectionBlendSettings & InBlendOutSettings=FInjectionBlendSettings (),FInjectionLifetimeEvents && InLifetimeEvents=FInjectionLifetimeEvents ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343654)

Комментарий исходника

```
@see PlayAnim
```

<a id="sym-344710"></a>

## UE::UAF::FInjectionUtils::InjectAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionUtils.h, строка 76 · prototype

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::InjectAsset(UUAFComponent * InComponent,const FInjectionSite & InSite,UObject * InAsset,FAnimNextFactoryParams && InFactoryParams=FAnimNextFactoryParams (),const FInjectionBlendSettings & InBlendInSettings=FInjectionBlendSettings (),const FInjectionBlendSettings & InBlendOutSettings=FInjectionBlendSettings (),FInjectionLifetimeEvents && InLifetimeEvents=FInjectionLifetimeEvents ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343657)

Комментарий исходника

```
Injects an asset into a running AnimNext module
@param InComponent          The UAnimNextComponent that hosts the module being played on
@param InHost               The object that hosts the module (e.g. UAnimNextComponent) being played on
@param InSystemReference    The system reference being injected into
@param InSite               The injection site to 'play' the asset on
@param InAsset              The asset to 'play'
@param InFactoryParams      The params used to manufacture a graph to run the injected object
@param InBlendInSettings    The blend in settings
@param InBlendOutSettings   The blend in settings
@param InLifetimeEvents     Delegates called for various request lifetime events
@return the new injection request for tracking, or an invalid request if injection failed. This can be discarded for fire-and-forget style behavior.
```

<a id="sym-344711"></a>

## UE::UAF::FInjectionUtils::InjectAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionUtils.h, строка 86 · prototype

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::InjectAsset(UObject * InHost,FUAFWeakSystemReference InSystemReference,const FInjectionSite & InSite,UObject * InAsset,FAnimNextFactoryParams && InFactoryParams=FAnimNextFactoryParams (),const FInjectionBlendSettings & InBlendInSettings=FInjectionBlendSettings (),const FInjectionBlendSettings & InBlendOutSettings=FInjectionBlendSettings (),FInjectionLifetimeEvents && InLifetimeEvents=FInjectionLifetimeEvents ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343658)

Комментарий исходника

```
@see InjectAsset
```

<a id="sym-344712"></a>

## UE::UAF::FInjectionUtils::InjectEvaluationModifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionUtils.h, строка 104 · prototype

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::InjectEvaluationModifier(UUAFComponent * InComponent,const TSharedRef<IEvaluationModifier> & InEvaluationModifier,const FInjectionSite & InSite=FInjectionSite ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343659)

Комментарий исходника

```
Inject an evaluation modifier into a running AnimNext module to control animation evaluation at a low level.
Does not require that injection sites are publicly visible.
@param InComponent          The UAnimNextComponent that hosts the module being injected into
@param InHost               The object that hosts the module (e.g. UAnimNextComponent) being injected into
@param InSystemReference    The system reference being injected into
@param InEvaluationModifier The evaluation modifier to inject
@param InSite               The injection site to use. If this is NAME_None, then the first site will be used.
@return the new injection request for tracking, or an invalid request if injection failed. This can be discarded for fire-and-forget style behavior.
```

<a id="sym-344713"></a>

## UE::UAF::FInjectionUtils::InjectEvaluationModifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionUtils.h, строка 110 · prototype

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::InjectEvaluationModifier(UObject * InHost,FUAFWeakSystemReference InSystemReference,const TSharedRef<IEvaluationModifier> & InEvaluationModifier,const FInjectionSite & InSite=FInjectionSite ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343660)

Комментарий исходника

```
@see InjectEvaluationModifier
```

<a id="sym-344714"></a>

## UE::UAF::FInjectionUtils::Inject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionUtils.h, строка 123 · prototype

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::Inject(UUAFComponent * InComponent,FInjectionRequestArgs && InArgs,FInjectionLifetimeEvents && InLifetimeEvents=FInjectionLifetimeEvents ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343650)

Комментарий исходника

```
Inject into a running AnimNext module (raw custom args)
@param InComponent          The UAnimNextComponent that hosts the module being injected into
@param InHost               The object that hosts the module (e.g. UAnimNextComponent) being injected into
@param InSystemReference    The system reference being injected into
@param InArgs               Arguments to the injection request
@param InLifetimeEvents     Delegates called for various request lifetime events
@return the new injection request for tracking, or an invalid request if injection failed. This can be discarded for fire-and-forget style behavior.
```

<a id="sym-344715"></a>

## UE::UAF::FInjectionUtils::Inject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionUtils.h, строка 129 · prototype

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::Inject(UObject * InHost,FUAFWeakSystemReference InSystemReference,FInjectionRequestArgs && InArgs,FInjectionLifetimeEvents && InLifetimeEvents=FInjectionLifetimeEvents ())
```

[Разбор связанной реализации](symbols-0344.md#sym-343651)

Комментарий исходника

```
@see Inject
```

<a id="sym-344716"></a>

## UE::UAF::FInjectionUtils::Uninject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Injection/InjectionUtils.h, строка 137 · prototype

```
void UE::UAF::FInjectionUtils::Uninject(FInjectionRequestPtr InInjectionRequest)
```

[Разбор связанной реализации](symbols-0344.md#sym-343652)

Комментарий исходника

```
Uninject a previously injected request
@param InInjectionRequest   The injection request to uninject
```

<a id="sym-344717"></a>

## FUAFSimplePrePhysicsGraphComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Native/UAFSimplePrePhysicsGraphComponent.h, строка 22 · prototype

```
FUAFSimplePrePhysicsGraphComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT()
```

[Одноимённые определения макроса](macros.md#macro-381)

<a id="sym-344718"></a>

## FUAFSimplePrePhysicsGraphComponent::CallEventByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Native/UAFSimplePrePhysicsGraphComponent.h, строка 28 · prototype

```
UE_API void FUAFSimplePrePhysicsGraphComponent::CallEventByName(TConstStructView<FUAFScriptContextData> InContextData)
```

[Разбор связанной реализации](symbols-0344.md#sym-343689)

Комментарий исходника

```
FUAFScriptComponent interface
```

<a id="sym-344719"></a>

## FUAFSimplePrePhysicsGraphComponent::GetScriptEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Native/UAFSimplePrePhysicsGraphComponent.h, строка 29 · prototype

```
UE_API TConstArrayView<UE::UAF::FScriptEventInfo> FUAFSimplePrePhysicsGraphComponent::GetScriptEvents()
```

[Разбор связанной реализации](symbols-0344.md#sym-343687)

<a id="sym-344720"></a>

## FUAFSimplePrePhysicsGraphComponent::OnBindToInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Native/UAFSimplePrePhysicsGraphComponent.h, строка 32 · prototype

```
UE_API void FUAFSimplePrePhysicsGraphComponent::OnBindToInstance()
```

[Разбор связанной реализации](symbols-0344.md#sym-343690)

Комментарий исходника

```
FUAFAssetInstanceComponent interface
```

<a id="sym-344721"></a>

## FAnimNextEntryPointHandle::FAnimNextEntryPointHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/EntryPointHandle.h, строка 27 · function

```
FAnimNextEntryPointHandle::FAnimNextEntryPointHandle()
```

AST · строки 27–29

```
28 Инициализирует — : PackedTraitIndexAndNodeHandle(UE::UAF::FNodeHandle::INVALID_NODE_HANDLE_RAW_VALUE)
29 Пустое тело функции.
```

<a id="sym-344722"></a>

## FAnimNextEntryPointHandle::FAnimNextEntryPointHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/EntryPointHandle.h, строка 32 · function

```
FAnimNextEntryPointHandle::FAnimNextEntryPointHandle(UE::UAF::FNodeHandle NodeHandle)
```

AST · строки 32–36

```
33 Инициализирует — : PackedTraitIndexAndNodeHandle(NodeHandle.GetPackedValue() & NODE_HANDLE_MASK)
35 Вызывает check(!NodeHandle.IsValid() || NodeHandle.IsNodeID())
```

<a id="sym-344723"></a>

## FAnimNextEntryPointHandle::FAnimNextEntryPointHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/EntryPointHandle.h, строка 39 · function

```
FAnimNextEntryPointHandle::FAnimNextEntryPointHandle(UE::UAF::FNodeHandle NodeHandle,uint32 TraitIndex)
```

AST · строки 39–44

```
40 Инициализирует — : PackedTraitIndexAndNodeHandle((NodeHandle.GetPackedValue() & NODE_HANDLE_MASK) | (TraitIndex << 24))
42 Вызывает check(!NodeHandle.IsValid() || NodeHandle.IsNodeID())
43 Вызывает check(TraitIndex <= MAX_uint8)
```

<a id="sym-344724"></a>

## FAnimNextEntryPointHandle::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/EntryPointHandle.h, строка 47 · function

```
bool FAnimNextEntryPointHandle::IsValid() const
```

AST · строки 47–47

```
47 Возвращает GetNodeHandle().IsValid()
```

<a id="sym-344725"></a>

## FAnimNextEntryPointHandle::GetTraitIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/EntryPointHandle.h, строка 50 · function

```
uint32 FAnimNextEntryPointHandle::GetTraitIndex() const
```

AST · строки 50–50

```
50 Возвращает PackedTraitIndexAndNodeHandle >> TRAIT_INDEX_SHIFT
```

<a id="sym-344726"></a>

## FAnimNextEntryPointHandle::GetNodeHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/EntryPointHandle.h, строка 53 · function

```
UE::UAF::FNodeHandle FAnimNextEntryPointHandle::GetNodeHandle() const
```

Возвращает результат UE::UAF::FNodeHandle::FromPackedValue с аргументами PackedTraitIndexAndNodeHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает UE::UAF::FNodeHandle::FromPackedValue(PackedTraitIndexAndNodeHandle)
```

<a id="sym-344727"></a>

## UE::UAF::FExecutionContext::FExecutionContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 53 · prototype

```
UE_API UE::UAF::FExecutionContext::FExecutionContext()
```

[Разбор связанной реализации](symbols-0344.md#sym-343741)

Комментарий исходника

```
Creates an unbound execution context
```

<a id="sym-344728"></a>

## UE::UAF::FExecutionContext::FExecutionContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 56 · prototype

```
UE_API UE::UAF::FExecutionContext::FExecutionContext(FAnimNextGraphInstance & InGraphInstance)
```

[Разбор связанной реализации](symbols-0344.md#sym-343742)

Комментарий исходника

```
Creates an execution context and binds it to the specified graph instance
```

<a id="sym-344729"></a>

## UE::UAF::FExecutionContext::~FExecutionContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 59 · prototype

```
UE::UAF::FExecutionContext::~FExecutionContext()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344730"></a>

## UE::UAF::FExecutionContext::GetHostObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 62 · prototype

```
UE_API const class UObject * UE::UAF::FExecutionContext::GetHostObject() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343763)

Комментарий исходника

```
Owner object our module instance belongs to. Usually the Anim Next Component. This access is NOT thread-safe.
```

<a id="sym-344731"></a>

## UE::UAF::FExecutionContext::GetHostTransform

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 67 · prototype

```
UE_API const FTransform UE::UAF::FExecutionContext::GetHostTransform() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343766)

Комментарий исходника

```
The world transform of our host. Usually the actor containing our Anim Next Component
@TODO: Not thread-safe and should be replaced ASAP by a subsystem so we can use this in scene graph/mass. Doesn't work for non-actors.
```

<a id="sym-344732"></a>

## UE::UAF::FExecutionContext::BindTo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 75 · prototype

```
UE_API void UE::UAF::FExecutionContext::BindTo(FAnimNextGraphInstance & InGraphInstance)
```

[Разбор связанной реализации](symbols-0344.md#sym-343743)

Комментарий исходника

```
Binds the execution context to the specified graph instance if it differs from the currently bound instance
```

<a id="sym-344733"></a>

## UE::UAF::FExecutionContext::BindTo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 78 · prototype

```
UE_API void UE::UAF::FExecutionContext::BindTo(const FWeakTraitPtr & TraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343744)

Комментарий исходника

```
Binds the execution context to the graph instance that owns the specified trait if it differs from the currently bound instance
```

<a id="sym-344734"></a>

## UE::UAF::FExecutionContext::IsBound

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 81 · prototype

```
UE_API bool UE::UAF::FExecutionContext::IsBound() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343745)

Комментарий исходника

```
Returns whether or not this execution context is bound to a graph instance
```

<a id="sym-344735"></a>

## UE::UAF::FExecutionContext::IsBoundTo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 85 · prototype

```
UE_API bool UE::UAF::FExecutionContext::IsBoundTo(const FAnimNextGraphInstance & InGraphInstance) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343746)

Комментарий исходника

```
Returns whether or not this execution context is bound to the specified graph instance
Returns true if the root graphs match
```

<a id="sym-344736"></a>

## UE::UAF::FExecutionContext::GetStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 92 · prototype

```
UE_API bool UE::UAF::FExecutionContext::GetStack(const FWeakTraitPtr & TraitPtr,FTraitStackBinding & OutStackBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343750)

Комментарий исходника

```
Returns a trait stack binding to the stack that contains the specified trait pointer.
Returns false if we failed to do so.
```

<a id="sym-344737"></a>

## UE::UAF::FExecutionContext::PushScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 104 · prototype

```
void UE::UAF::FExecutionContext::PushScopedInterface(const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0345.md#sym-344769)

Комментарий исходника

```
Pushed a scoped interface with the specified interface owned by the specified trait
Scoped interfaces automatically pop when the owned trait finishes its update
```

<a id="sym-344738"></a>

## UE::UAF::FExecutionContext::PushOptionalScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 110 · prototype

```
void UE::UAF::FExecutionContext::PushOptionalScopedInterface(bool bCondition,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0345.md#sym-344770)

Комментарий исходника

```
Pushed an optional scoped interface with the specified interface owned by the specified trait
The scoped interface is only pushed if the condition is true
Scoped interfaces automatically pop when the owned trait finishes its update
```

<a id="sym-344739"></a>

## UE::UAF::FExecutionContext::PopScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 117 · prototype

```
bool UE::UAF::FExecutionContext::PopScopedInterface(const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0345.md#sym-344771)

Комментарий исходника

```
Pops a scoped interface owned by the specified trait
An interface can only be popped if it lives at the top of the stack
Returns false if we failed to pop the specified interface
Failure can occur if the scoped interface is missing or not present on top of the stack
```

<a id="sym-344740"></a>

## UE::UAF::FExecutionContext::PopStackScopedInterfaces

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 122 · prototype

```
bool UE::UAF::FExecutionContext::PopStackScopedInterfaces(const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0345.md#sym-344772)

Комментарий исходника

```
Pops all scoped interfaces owned by the trait stack that contains the specified trait
An interface can only be popped if it lives at the top of the stack
Returns true if any scoped interfaces were popped, false otherwise
```

<a id="sym-344741"></a>

## UE::UAF::FExecutionContext::PopStackScopedInterfaces

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 127 · prototype

```
UE_API bool UE::UAF::FExecutionContext::PopStackScopedInterfaces(const FTraitStackBinding & StackBinding)
```

[Разбор связанной реализации](symbols-0344.md#sym-343753)

Комментарий исходника

```
Pops all scoped interfaces owned by the specified trait stack
An interface can only be popped if it lives at the top of the stack
Returns true if any scoped interfaces were popped, false otherwise
```

<a id="sym-344742"></a>

## UE::UAF::FExecutionContext::GetScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 132 · prototype

```
bool UE::UAF::FExecutionContext::GetScopedInterface(TTraitBinding<ScopedTraitInterface> & OutBinding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344773)

Комментарий исходника

```
Queries the scoped interface stack starting at the top for a trait that implements the specified interface.
If no such trait exists, false is returned.
```

<a id="sym-344743"></a>

## UE::UAF::FExecutionContext::ForEachScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 138 · prototype

```
void UE::UAF::FExecutionContext::ForEachScopedInterface(TFunctionRef<bool (TTraitBinding<ScopedTraitInterface> & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344774)

Комментарий исходника

```
Queries the scoped interface stack starting at the top for a trait that implements the specified interface.
When found, the provided callback will be called with the scoped interface binding.
Iteration will continue as long as the callback returns true.
```

<a id="sym-344744"></a>

## UE::UAF::FExecutionContext::HasScopedInterfaces

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 141 · function

```
bool UE::UAF::FExecutionContext::HasScopedInterfaces() const
```

Результат определяет оператор != для левого операнда ScopedInterfaceStackHead и правого операнда nullptr.

AST · строки 141–141

```
141 Возвращает ScopedInterfaceStackHead != nullptr
```

<a id="sym-344745"></a>

## UE::UAF::FExecutionContext::AllocateNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 150 · prototype

```
UE_API FTraitPtr UE::UAF::FExecutionContext::AllocateNodeInstance(FAnimNextGraphInstance & GraphInstance,FAnimNextTraitHandle ChildTraitHandle) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343747)

Комментарий исходника

```
Allocates a new node instance from a trait handle using the specified graph instance
If the desired trait lives in the current parent, a weak handle to it will be returned
```

<a id="sym-344746"></a>

## UE::UAF::FExecutionContext::AllocateNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 154 · prototype

```
FTraitPtr UE::UAF::FExecutionContext::AllocateNodeInstance(const FTraitBinding & ParentBinding,FAnimNextTraitHandle ChildTraitHandle) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344776)

Комментарий исходника

```
Allocates a new node instance from a trait handle
If the desired trait lives in the current parent, a weak handle to it will be returned
```

<a id="sym-344747"></a>

## UE::UAF::FExecutionContext::AllocateNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 158 · prototype

```
UE_API FTraitPtr UE::UAF::FExecutionContext::AllocateNodeInstance(const FWeakTraitPtr & ParentBinding,FAnimNextTraitHandle ChildTraitHandle) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343748)

Комментарий исходника

```
Allocates a new node instance from a trait handle
If the desired trait lives in the current parent, a weak handle to it will be returned
```

<a id="sym-344748"></a>

## UE::UAF::FExecutionContext::ReleaseNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 162 · prototype

```
UE_API void UE::UAF::FExecutionContext::ReleaseNodeInstance(FTraitPtr & NodePtr) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343749)

Комментарий исходника

```
Decrements the reference count of the provided node pointer and releases it if
there are no more references remaining, reseting the pointer in the process
```

<a id="sym-344749"></a>

## UE::UAF::FExecutionContext::GetOrAddComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 173 · prototype

```
ComponentType & UE::UAF::FExecutionContext::GetOrAddComponent() const
```

[Разбор связанной реализации](symbols-0345.md#sym-344777)

Комментарий исходника

```
Returns a typed graph instance component, creating it lazily the first time it is queried
```

<a id="sym-344750"></a>

## UE::UAF::FExecutionContext::TryGetComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 177 · prototype

```
ComponentType * UE::UAF::FExecutionContext::TryGetComponent() const
```

[Разбор связанной реализации](symbols-0345.md#sym-344778)

Комментарий исходника

```
Returns a typed graph instance component pointer if found or nullptr otherwise
```

<a id="sym-344751"></a>

## UE::UAF::FExecutionContext::ForEachComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 180 · prototype

```
UE_API void UE::UAF::FExecutionContext::ForEachComponent(TFunctionRef<bool (FUAFGraphInstanceComponent &)> InFunction) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343756)

Комментарий исходника

```
Iterates each of the graph instance components
```

<a id="sym-344752"></a>

## UE::UAF::FExecutionContext::RaiseInputTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 190 · prototype

```
UE_API void UE::UAF::FExecutionContext::RaiseInputTraitEvent(FAnimNextTraitEventPtr Event)
```

[Разбор связанной реализации](symbols-0344.md#sym-343757)

Комментарий исходника

```
Raises an input trait event
Behavior is traversal dependent, see the derived type for your current traversal (e.g. IUpdate)
Default behavior asserts
```

<a id="sym-344753"></a>

## UE::UAF::FExecutionContext::RaiseOutputTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 195 · prototype

```
UE_API void UE::UAF::FExecutionContext::RaiseOutputTraitEvent(FAnimNextTraitEventPtr Event)
```

[Разбор связанной реализации](symbols-0344.md#sym-343758)

Комментарий исходника

```
Raises an output trait event
Behavior is traversal dependent, see the derived type for your current traversal (e.g. IUpdate)
Default behavior asserts
```

<a id="sym-344754"></a>

## UE::UAF::FExecutionContext::GetRootGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 203 · function

```
FAnimNextGraphInstance & UE::UAF::FExecutionContext::GetRootGraphInstance() const
```

Границы Ctags · строки 203–203

```
203 Возвращает *RootGraphInstance
```

<a id="sym-344755"></a>

## UE::UAF::FExecutionContext::GetBindingObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 206 · prototype

```
UE_API TWeakObjectPtr<const USkeletalMeshComponent> UE::UAF::FExecutionContext::GetBindingObject() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343764)

Комментарий исходника

```
Returns the skeletal mesh component associated to the graph execution, if any
```

<a id="sym-344756"></a>

## UE::UAF::FExecutionContext::GetMemStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 209 · function

```
FMemStack & UE::UAF::FExecutionContext::GetMemStack() const
```

Границы Ctags · строки 209–209

```
209 Возвращает MemStack
```

<a id="sym-344757"></a>

## UE::UAF::FExecutionContext::GetDebugDrawInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 213 · prototype

```
UE_API FRigVMDrawInterface * UE::UAF::FExecutionContext::GetDebugDrawInterface() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343765)

Комментарий исходника

```
Get the debug draw interface
```

<a id="sym-344758"></a>

## UE::UAF::FExecutionContext::Log

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 216 · prototype

```
UE_API void UE::UAF::FExecutionContext::Log(ELogVerbosity::Type Verbosity,const FString & Message,const FString & TraitName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343767)

<a id="sym-344759"></a>

## UE::UAF::FExecutionContext::FExecutionContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 220 · prototype

```
UE::UAF::FExecutionContext::FExecutionContext(const FExecutionContext &)
```

Явное объявление · строки 220–220

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-344760"></a>

## UE::UAF::FExecutionContext::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 221 · prototype

```
FExecutionContext & UE::UAF::FExecutionContext::operator =(const FExecutionContext &)
```

Явное объявление · строки 221–221

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-344761"></a>

## UE::UAF::FExecutionContext::PushScopedInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 223 · prototype

```
UE_API void UE::UAF::FExecutionContext::PushScopedInterfaceImpl(FTraitInterfaceUID InterfaceUID,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0344.md#sym-343751)

<a id="sym-344762"></a>

## UE::UAF::FExecutionContext::PopScopedInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 224 · prototype

```
UE_API bool UE::UAF::FExecutionContext::PopScopedInterfaceImpl(FTraitInterfaceUID InterfaceUID,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0344.md#sym-343752)

<a id="sym-344763"></a>

## UE::UAF::FExecutionContext::GetScopedInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 225 · prototype

```
UE_API bool UE::UAF::FExecutionContext::GetScopedInterfaceImpl(FTraitInterfaceUID InterfaceUID,FTraitBinding & OutBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343754)

<a id="sym-344764"></a>

## UE::UAF::FExecutionContext::ForEachScopedInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 226 · prototype

```
UE_API void UE::UAF::FExecutionContext::ForEachScopedInterfaceImpl(FTraitInterfaceUID InterfaceUID,TFunctionRef<bool (FTraitBinding & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343755)

<a id="sym-344765"></a>

## UE::UAF::FExecutionContext::GetNodeDescription

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 228 · prototype

```
UE_API const FNodeDescription & UE::UAF::FExecutionContext::GetNodeDescription(const FAnimNextGraphInstance & GraphInstance,FNodeHandle NodeHandle) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343759)

<a id="sym-344766"></a>

## UE::UAF::FExecutionContext::GetNodeDescription

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 229 · prototype

```
UE_API const FNodeDescription & UE::UAF::FExecutionContext::GetNodeDescription(const FNodeInstance & NodeInstance) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343760)

<a id="sym-344767"></a>

## UE::UAF::FExecutionContext::GetNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 230 · prototype

```
UE_API const FNodeTemplate * UE::UAF::FExecutionContext::GetNodeTemplate(const FNodeDescription & NodeDesc) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343761)

<a id="sym-344768"></a>

## UE::UAF::FExecutionContext::GetTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 231 · prototype

```
UE_API const FTrait * UE::UAF::FExecutionContext::GetTrait(const FTraitTemplate & TraitDesc) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343762)

<a id="sym-344769"></a>

## UE::UAF::FExecutionContext::PushScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 262 · function

```
void UE::UAF::FExecutionContext::PushScopedInterface(const FTraitBinding & Binding)
```

AST · строки 262–268

```
264 Операция — static_assert(std::is_base_of<IScopedTraitInterface, ScopedTraitInterface>::value, "ScopedTraitInterface type must derive from ITraitInterface");
266 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = ScopedTraitInterface::InterfaceUID;
267 Вызывает PushScopedInterfaceImpl(InterfaceUID, Binding)
```

<a id="sym-344770"></a>

## UE::UAF::FExecutionContext::PushOptionalScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 271 · function

```
void UE::UAF::FExecutionContext::PushOptionalScopedInterface(bool bCondition,const FTraitBinding & Binding)
```

AST · строки 271–281

```
273 Операция — static_assert(std::is_base_of<IScopedTraitInterface, ScopedTraitInterface>::value, "ScopedTraitInterface type must derive from ITraitInterface");
275 Если (!bCondition)
277   Завершает вызов без значения
280 Вызывает PushScopedInterface<ScopedTraitInterface>(Binding)
```

<a id="sym-344771"></a>

## UE::UAF::FExecutionContext::PopScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 284 · function

```
bool UE::UAF::FExecutionContext::PopScopedInterface(const FTraitBinding & Binding)
```

AST · строки 284–290

```
286 Операция — static_assert(std::is_base_of<IScopedTraitInterface, ScopedTraitInterface>::value, "ScopedTraitInterface type must derive from ITraitInterface");
288 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = ScopedTraitInterface::InterfaceUID;
289 Возвращает PopScopedInterfaceImpl(InterfaceUID, Binding)
```

<a id="sym-344772"></a>

## UE::UAF::FExecutionContext::PopStackScopedInterfaces

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 292 · function

```
bool UE::UAF::FExecutionContext::PopStackScopedInterfaces(const FTraitBinding & Binding)
```

AST · строки 292–300

```
294 Если (!Binding.IsValid())
296   Возвращает false
299 Возвращает PopStackScopedInterfaces(*Binding.GetStack())
```

<a id="sym-344773"></a>

## UE::UAF::FExecutionContext::GetScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 303 · function

```
bool UE::UAF::FExecutionContext::GetScopedInterface(TTraitBinding<ScopedTraitInterface> & OutBinding) const
```

AST · строки 303–309

```
305 Операция — static_assert(std::is_base_of<IScopedTraitInterface, ScopedTraitInterface>::value, "ScopedTraitInterface type must derive from IScopedTraitInterface");
307 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = ScopedTraitInterface::InterfaceUID;
308 Возвращает GetScopedInterfaceImpl(InterfaceUID, OutBinding)
```

<a id="sym-344774"></a>

## UE::UAF::FExecutionContext::ForEachScopedInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 312 · function

```
void UE::UAF::FExecutionContext::ForEachScopedInterface(TFunctionRef<bool (TTraitBinding<ScopedTraitInterface> & Binding)> InFunction) const
```

AST · строки 312–324

```
314 Операция — static_assert(std::is_base_of<IScopedTraitInterface, ScopedTraitInterface>::value, "ScopedTraitInterface type must derive from IScopedTraitInterface");
316 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = ScopedTraitInterface::InterfaceUID;
318 Вызывает ForEachScopedInterfaceImpl(InterfaceUID, [&InFunction](FTraitBinding& Binding) { // This cast is safe because we already queried the interface into the binding return InFunction(static_cast<TTraitBinding<ScopedTraitInterface>&>(Binding)); })
```

<a id="sym-344775"></a>

## UE::UAF::FExecutionContext::ForEachScopedInterface::__anonfad583bb0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 320 · function

```
UE::UAF::FExecutionContext::ForEachScopedInterface::__anonfad583bb0102(FTraitBinding& Binding)
```

Лямбда AST · строки 320–323

```
319 Захват лямбды — [&InFunction]
322 Возвращает InFunction(static_cast<TTraitBinding<ScopedTraitInterface>&>(Binding))
```

<a id="sym-344776"></a>

## UE::UAF::FExecutionContext::AllocateNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 326 · function

```
FTraitPtr UE::UAF::FExecutionContext::AllocateNodeInstance(const FTraitBinding & ParentBinding,FAnimNextTraitHandle ChildTraitHandle) const
```

AST · строки 326–329

```
328 Возвращает AllocateNodeInstance(ParentBinding.GetTraitPtr(), ChildTraitHandle)
```

<a id="sym-344777"></a>

## UE::UAF::FExecutionContext::GetOrAddComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 332 · function

```
ComponentType & UE::UAF::FExecutionContext::GetOrAddComponent() const
```

Границы Ctags · строки 332–337

```
334 Операция — static_assert(std::is_base_of<FUAFGraphInstanceComponent, ComponentType>::value, "ComponentType type must derive from FGraphInstanceComponent");
336 Возвращает RootGraphInstance->GetOrAddComponent<ComponentType>()
```

<a id="sym-344778"></a>

## UE::UAF::FExecutionContext::TryGetComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ExecutionContext.h, строка 340 · function

```
ComponentType * UE::UAF::FExecutionContext::TryGetComponent() const
```

AST · строки 340–345

```
342 Операция — static_assert(std::is_base_of<FUAFGraphInstanceComponent, ComponentType>::value, "ComponentType type must derive from FGraphInstanceComponent");
344 Возвращает RootGraphInstance->TryGetComponent<ComponentType>()
```

<a id="sym-344779"></a>

## UE::UAF::ITraitInterface::~ITraitInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ITraitInterface.h, строка 40 · function

```
UE::UAF::ITraitInterface::~ITraitInterface()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-344780"></a>

## UE::UAF::ITraitInterface::GetInterfaceUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ITraitInterface.h, строка 48 · function

```
FTraitInterfaceUID UE::UAF::ITraitInterface::GetInterfaceUID() const
```

AST · строки 48–48

```
48 Возвращает InterfaceUID
```

<a id="sym-344781"></a>

## UE::UAF::ITraitInterface::IsInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ITraitInterface.h, строка 52 · function

```
bool UE::UAF::ITraitInterface::IsInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-344782"></a>

## UE::UAF::ITraitInterface::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ITraitInterface.h, строка 55 · function

```
const FText & UE::UAF::ITraitInterface::GetDisplayName() const
```

Границы Ctags · строки 55–55

```
55 Вызывает ensure(false)
55 Возвращает FText::GetEmpty()
```

<a id="sym-344783"></a>

## UE::UAF::ITraitInterface::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ITraitInterface.h, строка 57 · function

```
const FText & UE::UAF::ITraitInterface::GetDisplayShortName() const
```

Границы Ctags · строки 57–57

```
57 Вызывает ensure(false)
57 Возвращает FText::GetEmpty()
```

<a id="sym-344784"></a>

## UE::UAF::FTraitInterfaceStaticInitHook::FTraitInterfaceStaticInitHook

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ITraitInterface.h, строка 86 · prototype

```
UE_API UE::UAF::FTraitInterfaceStaticInitHook::FTraitInterfaceStaticInitHook(const TSharedPtr<UE::UAF::ITraitInterface> & InTraitInterface)
```

Реализация для этой записи пока не установлена.

<a id="sym-344785"></a>

## UE::UAF::FTraitInterfaceStaticInitHook::~FTraitInterfaceStaticInitHook

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/ITraitInterface.h, строка 87 · prototype

```
UE_API UE::UAF::FTraitInterfaceStaticInitHook::~FTraitInterfaceStaticInitHook()
```

[Разбор связанной реализации](symbols-0344.md#sym-343814)

<a id="sym-344786"></a>

## UE::UAF::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 38 · function

```
FArchive & UE::UAF::operator <<(FArchive & Ar,FLatentPropertyMetadata & Metadata)
```

Границы Ctags · строки 38–46

```
40 Операция — Ar << Metadata.Name
41 Операция — Ar << Metadata.RigVMIndex
42 Операция — Ar << Metadata.bCanFreeze
43 Операция — Ar << Metadata.bUsesVariableCopy
44 Операция — Ar << Metadata.bOnBecomeRelevant
45 Возвращает Ar
```

<a id="sym-344787"></a>

## UE::UAF::FLatentPropertyHandle::FLatentPropertyHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 91 · prototype

```
UE::UAF::FLatentPropertyHandle::FLatentPropertyHandle()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344788"></a>

## UE::UAF::FLatentPropertyHandle::IsIndexValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 94 · function

```
bool UE::UAF::FLatentPropertyHandle::IsIndexValid() const
```

AST · строки 94–94

```
94 Возвращает (PackedIndexCanFreezeValue & HANDLE_INDEX_MASK) != INVALID_HANDLE_VALUE
```

<a id="sym-344789"></a>

## UE::UAF::FLatentPropertyHandle::IsOffsetValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 97 · function

```
bool UE::UAF::FLatentPropertyHandle::IsOffsetValid() const
```

Результат определяет оператор != для левого операнда OffsetValue и правого операнда INVALID_OFFSET_VALUE.

AST · строки 97–97

```
97 Возвращает OffsetValue != INVALID_OFFSET_VALUE
```

<a id="sym-344790"></a>

## UE::UAF::FLatentPropertyHandle::GetLatentPropertyIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 100 · function

```
int32 UE::UAF::FLatentPropertyHandle::GetLatentPropertyIndex() const
```

AST · строки 100–100

```
100 Возвращает IsIndexValid() ? (PackedIndexCanFreezeValue & HANDLE_INDEX_MASK) : INDEX_NONE
```

<a id="sym-344791"></a>

## UE::UAF::FLatentPropertyHandle::GetLatentPropertyOffset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 104 · function

```
uint32 UE::UAF::FLatentPropertyHandle::GetLatentPropertyOffset() const
```

AST · строки 104–104

```
104 Возвращает OffsetValue
```

<a id="sym-344792"></a>

## UE::UAF::FLatentPropertyHandle::CanFreeze

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 108 · function

```
bool UE::UAF::FLatentPropertyHandle::CanFreeze() const
```

AST · строки 108–108

```
108 Возвращает IsIndexValid() ? !!(PackedIndexCanFreezeValue & HANDLE_CAN_FREEZE_MASK) : false
```

<a id="sym-344793"></a>

## UE::UAF::FLatentPropertyHandle::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 111 · function

```
bool UE::UAF::FLatentPropertyHandle::OnBecomeRelevant() const
```

AST · строки 111–111

```
111 Возвращает IsIndexValid() ? !!(PackedIndexCanFreezeValue & HANDLE_ON_BECOME_RELEVANT_MASK) : false
```

<a id="sym-344794"></a>

## UE::UAF::FLatentPropertyHandle::FLatentPropertyHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 115 · function

```
UE::UAF::FLatentPropertyHandle::FLatentPropertyHandle(uint16 InRigRMIndex,uint32 InPropertyOffset,bool bInCanFreeze,bool bInOnBecomeRelevant)
```

AST · строки 115–121

```
116 Инициализирует — : PackedIndexCanFreezeValue((InRigRMIndex & HANDLE_INDEX_MASK) | (uint16(bInCanFreeze) << HANDLE_CAN_FREEZE_SHIFT_OFFSET) | (uint16(bInOnBecomeRelevant) << HANDLE_ON_BECOME_RELEVANT_SHIFT_OFFSET)) , OffsetValue(uint16(InPropertyOffset))
119 Вызывает check(InRigRMIndex <= INVALID_HANDLE_VALUE || InRigRMIndex == MAX_uint16)
120 Вызывает check(InPropertyOffset <= MAX_uint16)
```

<a id="sym-344795"></a>

## UE::UAF::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/LatentPropertyHandle.h, строка 153 · function

```
FArchive & UE::UAF::operator <<(FArchive & Ar,FLatentPropertyHandle & Handle)
```

Границы Ctags · строки 153–158

```
155 Операция — Ar << Handle.PackedIndexCanFreezeValue
156 Операция — Ar << Handle.OffsetValue
157 Возвращает Ar
```

<a id="sym-344796"></a>

## UE::UAF::FNodeDescription::FNodeDescription

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeDescription.h, строка 34 · function

```
UE::UAF::FNodeDescription::FNodeDescription(FNodeID InNodeID,FNodeTemplateRegistryHandle InTemplateHandle)
```

AST · строки 34–39

```
35 Инициализирует — : NodeID(InNodeID) , TemplateHandle(InTemplateHandle) , NodeInstanceDataSize(0) , Padding0(0)
39 Пустое тело функции.
```

<a id="sym-344797"></a>

## UE::UAF::FNodeDescription::GetUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeDescription.h, строка 42 · function

```
FNodeID UE::UAF::FNodeDescription::GetUID() const
```

AST · строки 42–42

```
42 Возвращает NodeID
```

<a id="sym-344798"></a>

## UE::UAF::FNodeDescription::GetTemplateHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeDescription.h, строка 45 · function

```
FNodeTemplateRegistryHandle UE::UAF::FNodeDescription::GetTemplateHandle() const
```

AST · строки 45–45

```
45 Возвращает TemplateHandle
```

<a id="sym-344799"></a>

## UE::UAF::FNodeDescription::GetNodeInstanceDataSize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeDescription.h, строка 48 · function

```
uint32 UE::UAF::FNodeDescription::GetNodeInstanceDataSize() const
```

AST · строки 48–48

```
48 Возвращает NodeInstanceDataSize
```

<a id="sym-344800"></a>

## UE::UAF::FNodeDescription::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeDescription.h, строка 51 · prototype

```
void UE::UAF::FNodeDescription::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0344.md#sym-343768)

Комментарий исходника

```
Serializes this node description instance and the shared data of each trait that follows
```

<a id="sym-344801"></a>

## UE::UAF::FNodeHandle::FNodeHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 29 · function

```
UE::UAF::FNodeHandle::FNodeHandle()
```

AST · строки 29–31

```
30 Инициализирует — : PackedSharedOffsetOrID(INVALID_NODE_HANDLE_RAW_VALUE)
31 Пустое тело функции.
```

<a id="sym-344802"></a>

## UE::UAF::FNodeHandle::FromSharedOffset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 34 · function

```
FNodeHandle UE::UAF::FNodeHandle::FromSharedOffset(uint32 SharedOffset)
```

AST · строки 34–42

```
36 Если (SharedOffset > NODE_HANDLE_MASK)
38   Возвращает FNodeHandle()
41 Возвращает FNodeHandle(SharedOffset)
```

<a id="sym-344803"></a>

## UE::UAF::FNodeHandle::FromNodeID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 45 · function

```
FNodeHandle UE::UAF::FNodeHandle::FromNodeID(FNodeID NodeID)
```

AST · строки 45–53

```
47 Если (!NodeID.IsValid())
49   Возвращает FNodeHandle()
52 Возвращает FNodeHandle((NodeID.GetRawValue() << NODE_ID_SHIFT) | NODE_ID_MARKER_BIT_MASK)
```

<a id="sym-344804"></a>

## UE::UAF::FNodeHandle::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 56 · function

```
bool UE::UAF::FNodeHandle::IsValid() const
```

AST · строки 56–56

```
56 Возвращает (PackedSharedOffsetOrID & NODE_HANDLE_MASK) != INVALID_NODE_HANDLE_RAW_VALUE
```

<a id="sym-344805"></a>

## UE::UAF::FNodeHandle::IsSharedOffset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 59 · function

```
bool UE::UAF::FNodeHandle::IsSharedOffset() const
```

AST · строки 59–59

```
59 Возвращает IsValid() && (PackedSharedOffsetOrID & NODE_ID_MARKER_BIT_MASK) == 0
```

<a id="sym-344806"></a>

## UE::UAF::FNodeHandle::IsNodeID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 62 · function

```
bool UE::UAF::FNodeHandle::IsNodeID() const
```

AST · строки 62–62

```
62 Возвращает IsValid() && (PackedSharedOffsetOrID & NODE_ID_MARKER_BIT_MASK) != 0
```

<a id="sym-344807"></a>

## UE::UAF::FNodeHandle::GetSharedOffset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 65 · function

```
uint32 UE::UAF::FNodeHandle::GetSharedOffset() const
```

AST · строки 65–65

```
65 Вызывает check(IsSharedOffset())
65 Возвращает PackedSharedOffsetOrID & NODE_HANDLE_MASK
```

<a id="sym-344808"></a>

## UE::UAF::FNodeHandle::GetNodeID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 68 · function

```
FNodeID UE::UAF::FNodeHandle::GetNodeID() const
```

AST · строки 68–68

```
68 Вызывает check(IsNodeID())
68 Возвращает FNodeID::FromRawValue((PackedSharedOffsetOrID & NODE_HANDLE_MASK) >> NODE_ID_SHIFT)
```

<a id="sym-344809"></a>

## UE::UAF::FNodeHandle::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 71 · function

```
bool UE::UAF::FNodeHandle::operator ==(FNodeHandle RHS) const
```

AST · строки 71–71

```
71 Возвращает (PackedSharedOffsetOrID & NODE_HANDLE_MASK) == (RHS.PackedSharedOffsetOrID & NODE_HANDLE_MASK)
```

<a id="sym-344810"></a>

## UE::UAF::FNodeHandle::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 72 · function

```
bool UE::UAF::FNodeHandle::operator !=(FNodeHandle RHS) const
```

AST · строки 72–72

```
72 Возвращает (PackedSharedOffsetOrID & NODE_HANDLE_MASK) != (RHS.PackedSharedOffsetOrID & NODE_HANDLE_MASK)
```

<a id="sym-344811"></a>

## UE::UAF::FNodeHandle::FNodeHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 75 · function

```
UE::UAF::FNodeHandle::FNodeHandle(uint32 PackedValue)
```

AST · строки 75–77

```
76 Инициализирует — : PackedSharedOffsetOrID(PackedValue)
77 Пустое тело функции.
```

<a id="sym-344812"></a>

## UE::UAF::FNodeHandle::GetPackedValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 80 · function

```
uint32 UE::UAF::FNodeHandle::GetPackedValue() const
```

AST · строки 80–80

```
80 Возвращает PackedSharedOffsetOrID
```

<a id="sym-344813"></a>

## UE::UAF::FNodeHandle::FromPackedValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeHandle.h, строка 83 · function

```
FNodeHandle UE::UAF::FNodeHandle::FromPackedValue(uint32 PackedValue)
```

Возвращает результат FNodeHandle с аргументами PackedValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает FNodeHandle(PackedValue)
```

<a id="sym-344814"></a>

## UE::UAF::FNodeID::FNodeID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 26 · function

```
UE::UAF::FNodeID::FNodeID()
```

AST · строки 26–26

```
26 Инициализирует — : ID(INVALID_NODE_ID)
26 Пустое тело функции.
```

<a id="sym-344815"></a>

## UE::UAF::FNodeID::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 29 · function

```
bool UE::UAF::FNodeID::IsValid() const
```

Результат определяет оператор != для левого операнда ID и правого операнда INVALID_NODE_ID.

AST · строки 29–29

```
29 Возвращает ID != INVALID_NODE_ID
```

<a id="sym-344816"></a>

## UE::UAF::FNodeID::GetNodeIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 33 · function

```
uint32 UE::UAF::FNodeID::GetNodeIndex() const
```

AST · строки 33–33

```
33 Возвращает static_cast<uint32>(ID) - 1
```

<a id="sym-344817"></a>

## UE::UAF::FNodeID::GetFirstID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 36 · function

```
FNodeID UE::UAF::FNodeID::GetFirstID()
```

Возвращает результат FNodeID с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FNodeID(1)
```

<a id="sym-344818"></a>

## UE::UAF::FNodeID::GetNextID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 42 · function

```
FNodeID UE::UAF::FNodeID::GetNextID() const
```

AST · строки 42–42

```
42 Возвращает IsValid() ? FNodeID(ID + 1) : FNodeID()
```

<a id="sym-344819"></a>

## UE::UAF::FNodeID::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 45 · function

```
bool UE::UAF::FNodeID::operator ==(const FNodeID RHS) const
```

Результат определяет оператор == для левого операнда ID и правого операнда RHS.ID.

AST · строки 45–45

```
45 Возвращает ID == RHS.ID
```

<a id="sym-344820"></a>

## UE::UAF::FNodeID::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 46 · function

```
bool UE::UAF::FNodeID::operator !=(const FNodeID RHS) const
```

Результат определяет оператор != для левого операнда ID и правого операнда RHS.ID.

AST · строки 46–46

```
46 Возвращает ID != RHS.ID
```

<a id="sym-344821"></a>

## UE::UAF::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 49 · function

```
FArchive & UE::UAF::operator <<(FArchive & Ar,FNodeID & Value)
```

Границы Ctags · строки 49–53

```
51 Операция — Ar << Value.ID
52 Возвращает Ar
```

<a id="sym-344822"></a>

## UE::UAF::FNodeID::FNodeID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 57 · function

```
UE::UAF::FNodeID::FNodeID(uint16 InID)
```

AST · строки 57–57

```
57 Инициализирует — : ID(InID)
57 Пустое тело функции.
```

<a id="sym-344823"></a>

## UE::UAF::FNodeID::GetRawValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 60 · function

```
uint32 UE::UAF::FNodeID::GetRawValue() const
```

AST · строки 60–60

```
60 Возвращает ID
```

<a id="sym-344824"></a>

## UE::UAF::FNodeID::FromRawValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeID.h, строка 63 · function

```
FNodeID UE::UAF::FNodeID::FromRawValue(uint32 InID)
```

AST · строки 63–63

```
63 Возвращает FNodeID(static_cast<uint16>(InID))
```

<a id="sym-344825"></a>

## UE::UAF::FNodeInstance::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 28 · function

```
bool UE::UAF::FNodeInstance::IsValid() const
```

Возвращает результат NodeHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NodeHandle.IsValid()
```

<a id="sym-344826"></a>

## UE::UAF::FNodeInstance::IsOwnedBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 31 · function

```
bool UE::UAF::FNodeInstance::IsOwnedBy(const FAnimNextGraphInstance & GraphInstance) const
```

AST · строки 31–31

```
31 Возвращает &Owner == &GraphInstance
```

<a id="sym-344827"></a>

## UE::UAF::FNodeInstance::GetOwner

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 34 · function

```
FAnimNextGraphInstance & UE::UAF::FNodeInstance::GetOwner() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Owner
```

<a id="sym-344828"></a>

## UE::UAF::FNodeInstance::GetNodeHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 37 · function

```
FNodeHandle UE::UAF::FNodeInstance::GetNodeHandle() const
```

AST · строки 37–37

```
37 Возвращает NodeHandle
```

<a id="sym-344829"></a>

## UE::UAF::FNodeInstance::GetReferenceCount

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 40 · function

```
uint32 UE::UAF::FNodeInstance::GetReferenceCount() const
```

AST · строки 40–40

```
40 Возвращает ReferenceCount
```

<a id="sym-344830"></a>

## UE::UAF::FNodeInstance::FNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 43 · function

```
UE::UAF::FNodeInstance::FNodeInstance(FAnimNextGraphInstance & InOwner,FNodeHandle InNodeHandle)
```

AST · строки 43–43

```
43 Инициализирует — : Owner(InOwner), ReferenceCount(0), NodeHandle(InNodeHandle)
43 Пустое тело функции.
```

<a id="sym-344831"></a>

## UE::UAF::FNodeInstance::~FNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 44 · function

```
UE::UAF::FNodeInstance::~FNodeInstance()
```

Передаёт управление check с аргументами ReferenceCount == 0. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает check(ReferenceCount == 0)
```

<a id="sym-344832"></a>

## UE::UAF::FNodeInstance::FNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 47 · prototype

```
UE::UAF::FNodeInstance::FNodeInstance(const FNodeInstance &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-344833"></a>

## UE::UAF::FNodeInstance::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 48 · prototype

```
FNodeInstance & UE::UAF::FNodeInstance::operator =(const FNodeInstance &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-344834"></a>

## UE::UAF::FNodeInstance::AddReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 51 · function

```
void UE::UAF::FNodeInstance::AddReference()
```

AST · строки 51–51

```
51 Операция — ReferenceCount++
```

<a id="sym-344835"></a>

## UE::UAF::FNodeInstance::RemoveReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeInstance.h, строка 54 · function

```
bool UE::UAF::FNodeInstance::RemoveReference()
```

AST · строки 54–54

```
54 Вызывает check(ReferenceCount > 0)
54 Возвращает ReferenceCount-- != 1
```

<a id="sym-344836"></a>

## UE::UAF::FNodeTemplate::GetUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 36 · function

```
uint32 UE::UAF::FNodeTemplate::GetUID() const
```

AST · строки 36–36

```
36 Возвращает UID
```

<a id="sym-344837"></a>

## UE::UAF::FNodeTemplate::GetNodeTemplateSize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 39 · function

```
uint32 UE::UAF::FNodeTemplate::GetNodeTemplateSize() const
```

AST · строки 39–39

```
39 Возвращает sizeof(FNodeTemplate) + (NumTraits * sizeof(FTraitTemplate))
```

<a id="sym-344838"></a>

## UE::UAF::FNodeTemplate::GetNodeSharedDataSize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 42 · function

```
uint32 UE::UAF::FNodeTemplate::GetNodeSharedDataSize() const
```

AST · строки 42–42

```
42 Возвращает NodeSharedDataSize
```

<a id="sym-344839"></a>

## UE::UAF::FNodeTemplate::GetNodeInstanceDataSize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 45 · function

```
uint32 UE::UAF::FNodeTemplate::GetNodeInstanceDataSize() const
```

AST · строки 45–45

```
45 Возвращает NodeInstanceDataSize
```

<a id="sym-344840"></a>

## UE::UAF::FNodeTemplate::GetNumTraits

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 48 · function

```
uint32 UE::UAF::FNodeTemplate::GetNumTraits() const
```

AST · строки 48–48

```
48 Возвращает NumTraits
```

<a id="sym-344841"></a>

## UE::UAF::FNodeTemplate::GetMinAlignment

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 51 · function

```
uint32 UE::UAF::FNodeTemplate::GetMinAlignment() const
```

AST · строки 51–51

```
51 Возвращает MinAlignment
```

<a id="sym-344842"></a>

## UE::UAF::FNodeTemplate::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 54 · function

```
bool UE::UAF::FNodeTemplate::IsValid() const
```

AST · строки 54–54

```
54 Возвращает NodeSharedDataSize != 0 && NodeInstanceDataSize != 0
```

<a id="sym-344843"></a>

## UE::UAF::FNodeTemplate::GetTraits

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 57 · function

```
FTraitTemplate * UE::UAF::FNodeTemplate::GetTraits()
```

AST · строки 57–57

```
57 Возвращает reinterpret_cast<FTraitTemplate*>(reinterpret_cast<uint8*>(this) + sizeof(FNodeTemplate))
```

<a id="sym-344844"></a>

## UE::UAF::FNodeTemplate::GetTraits

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 60 · function

```
const FTraitTemplate * UE::UAF::FNodeTemplate::GetTraits() const
```

AST · строки 60–60

```
60 Возвращает reinterpret_cast<const FTraitTemplate*>(reinterpret_cast<const uint8*>(this) + sizeof(FNodeTemplate))
```

<a id="sym-344845"></a>

## UE::UAF::FNodeTemplate::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 63 · prototype

```
void UE::UAF::FNodeTemplate::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0344.md#sym-343770)

Комментарий исходника

```
Serializes this node template instance and each trait template that follows
```

<a id="sym-344846"></a>

## UE::UAF::FNodeTemplate::FNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 68 · function

```
UE::UAF::FNodeTemplate::FNodeTemplate(uint32 InUID,uint32 InNumTraits)
```

AST · строки 68–73

```
69 Инициализирует — : UID(InUID) , NodeSharedDataSize(0) , NodeInstanceDataSize(0) , NumTraits(static_cast<uint8>(InNumTraits))
73 Пустое тело функции.
```

<a id="sym-344847"></a>

## UE::UAF::FNodeTemplate::Finalize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplate.h, строка 77 · prototype

```
void UE::UAF::FNodeTemplate::Finalize()
```

[Разбор связанной реализации](symbols-0344.md#sym-343771)

Комментарий исходника

```
This function performs the necessary fix-ups once all trait templates have been populated
Call this function whenever a new node template has been constructed before using it
```

<a id="sym-344848"></a>

## UE::UAF::FNodeTemplateRegistryHandle::FNodeTemplateRegistryHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplateRegistryHandle.h, строка 18 · prototype

```
UE::UAF::FNodeTemplateRegistryHandle::FNodeTemplateRegistryHandle()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344849"></a>

## UE::UAF::FNodeTemplateRegistryHandle::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplateRegistryHandle.h, строка 21 · function

```
bool UE::UAF::FNodeTemplateRegistryHandle::IsValid() const
```

Результат определяет оператор != для левого операнда TemplateOffset и правого операнда 0.

AST · строки 21–21

```
21 Возвращает TemplateOffset != 0
```

<a id="sym-344850"></a>

## UE::UAF::FNodeTemplateRegistryHandle::GetTemplateOffset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplateRegistryHandle.h, строка 24 · function

```
int32 UE::UAF::FNodeTemplateRegistryHandle::GetTemplateOffset() const
```

AST · строки 24–24

```
24 Возвращает IsValid() ? (TemplateOffset - 1) : INDEX_NONE
```

<a id="sym-344851"></a>

## UE::UAF::FNodeTemplateRegistryHandle::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplateRegistryHandle.h, строка 27 · function

```
bool UE::UAF::FNodeTemplateRegistryHandle::operator ==(FNodeTemplateRegistryHandle RHS) const
```

Результат определяет оператор == для левого операнда TemplateOffset и правого операнда RHS.TemplateOffset.

AST · строки 27–27

```
27 Возвращает TemplateOffset == RHS.TemplateOffset
```

<a id="sym-344852"></a>

## UE::UAF::FNodeTemplateRegistryHandle::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplateRegistryHandle.h, строка 28 · function

```
bool UE::UAF::FNodeTemplateRegistryHandle::operator !=(FNodeTemplateRegistryHandle RHS) const
```

Результат определяет оператор != для левого операнда TemplateOffset и правого операнда RHS.TemplateOffset.

AST · строки 28–28

```
28 Возвращает TemplateOffset != RHS.TemplateOffset
```

<a id="sym-344853"></a>

## UE::UAF::FNodeTemplateRegistryHandle::FNodeTemplateRegistryHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplateRegistryHandle.h, строка 31 · function

```
UE::UAF::FNodeTemplateRegistryHandle::FNodeTemplateRegistryHandle(int16 TemplateOffset_)
```

AST · строки 31–33

```
32 Инициализирует — : TemplateOffset(TemplateOffset_)
33 Пустое тело функции.
```

<a id="sym-344854"></a>

## UE::UAF::FNodeTemplateRegistryHandle::MakeHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/NodeTemplateRegistryHandle.h, строка 36 · function

```
FNodeTemplateRegistryHandle UE::UAF::FNodeTemplateRegistryHandle::MakeHandle(int32 TemplateOffset_)
```

AST · строки 36–40

```
38 Вызывает check(TemplateOffset_ >= 0 && TemplateOffset_ < ((1 << 16) - 2))
39 Возвращает FNodeTemplateRegistryHandle(TemplateOffset_ + 1)
```

<a id="sym-344855"></a>

## UE::UAF::FTrait::~FTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 367 · function

```
UE::UAF::FTrait::~FTrait()
```

AST · строки 367–367

```
367 Пустое тело функции.
```

<a id="sym-344856"></a>

## UE::UAF::FTrait::GetTraitUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 380 · function

```
FTraitUID UE::UAF::FTrait::GetTraitUID() const
```

AST · строки 380–380

```
380 Возвращает TraitUID
```

<a id="sym-344857"></a>

## UE::UAF::FTrait::GetTraitName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 383 · function

```
FString UE::UAF::FTrait::GetTraitName() const
```

Возвращает результат TEXT с аргументами "FTrait". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает TEXT("FTrait")
```

<a id="sym-344858"></a>

## UE::UAF::FTrait::GetTraitMemoryDescription

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 386 · prototype

```
FTraitMemoryLayout UE::UAF::FTrait::GetTraitMemoryDescription() const
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-344859"></a>

## UE::UAF::FTrait::GetTraitSharedDataStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 389 · function

```
UScriptStruct * UE::UAF::FTrait::GetTraitSharedDataStruct() const
```

Возвращает результат FSharedData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает FSharedData::StaticStruct()
```

<a id="sym-344860"></a>

## UE::UAF::FTrait::ConstructTraitInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 393 · prototype

```
void UE::UAF::FTrait::ConstructTraitInstance(const FExecutionContext & Context,const FTraitBinding & Binding) const
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-344861"></a>

## UE::UAF::FTrait::DestructTraitInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 394 · prototype

```
void UE::UAF::FTrait::DestructTraitInstance(const FExecutionContext & Context,const FTraitBinding & Binding) const
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-344862"></a>

## UE::UAF::FTrait::GetTraitMode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 397 · prototype

```
ETraitMode UE::UAF::FTrait::GetTraitMode() const
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-344863"></a>

## UE::UAF::FTrait::GetTraitInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 401 · function

```
const ITraitInterface * UE::UAF::FTrait::GetTraitInterface(FTraitInterfaceUID InterfaceUID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 401–423

```
422 Возвращает nullptr
```

<a id="sym-344864"></a>

## UE::UAF::FTrait::GetTraitInterfaces

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 426 · function

```
TConstArrayView<FTraitInterfaceUID> UE::UAF::FTrait::GetTraitInterfaces() const
```

AST · строки 426–426

```
426 Возвращает TConstArrayView<FTraitInterfaceUID>()
```

<a id="sym-344865"></a>

## UE::UAF::FTrait::GetTraitRequiredInterfaces

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 429 · function

```
TConstArrayView<FTraitInterfaceUID> UE::UAF::FTrait::GetTraitRequiredInterfaces() const
```

AST · строки 429–429

```
429 Возвращает TConstArrayView<FTraitInterfaceUID>()
```

<a id="sym-344866"></a>

## UE::UAF::FTrait::OnTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 432 · function

```
ETraitStackPropagation UE::UAF::FTrait::OnTraitEvent(FExecutionContext & Context,FTraitBinding & Binding,FAnimNextTraitEvent & Event) const
```

AST · строки 432–432

```
432 Возвращает ETraitStackPropagation::Continue
```

<a id="sym-344867"></a>

## UE::UAF::FTrait::GetTraitEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 435 · function

```
TConstArrayView<FTraitEventUID> UE::UAF::FTrait::GetTraitEvents() const
```

AST · строки 435–435

```
435 Возвращает TConstArrayView<FTraitEventUID>()
```

<a id="sym-344868"></a>

## UE::UAF::FTrait::GetNumLatentTraitProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 438 · function

```
uint32 UE::UAF::FTrait::GetNumLatentTraitProperties() const
```

AST · строки 438–438

```
438 Возвращает 0
```

<a id="sym-344869"></a>

## UE::UAF::FTrait::GetLatentPropertyMemoryLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 441 · function

```
FTraitLatentPropertyMemoryLayout UE::UAF::FTrait::GetLatentPropertyMemoryLayout(const FAnimNextTraitSharedData & SharedData,FName PropertyName,uint32 PropertyIndex) const
```

Возвращает результат FTraitLatentPropertyMemoryLayout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–441

```
441 Возвращает FTraitLatentPropertyMemoryLayout()
```

<a id="sym-344870"></a>

## UE::UAF::FTrait::SerializeTraitSharedData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 444 · prototype

```
UE_API void UE::UAF::FTrait::SerializeTraitSharedData(FArchive & Ar,FAnimNextTraitSharedData & SharedData) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343788)

Комментарий исходника

```
Called to serialize trait shared data
```

<a id="sym-344871"></a>

## UE::UAF::FTrait::SaveTraitSharedData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 451 · prototype

```
UE_API void UE::UAF::FTrait::SaveTraitSharedData(const TFunction<FString (FName PropertyName)> & GetTraitProperty,FAnimNextTraitSharedData & OutSharedData) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343792)

Комментарий исходника

```
Takes the editor properties as authored in the graph and converts them into an instance of the FAnimNextTraitSharedData
derived type using UE reflection.
Traits can override this function to control how editor only properties are coerced into the runtime shared data
instance.
```

<a id="sym-344872"></a>

## UE::UAF::FTrait::GetLatentPropertyHandles

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 455 · prototype

```
UE_API uint32 UE::UAF::FTrait::GetLatentPropertyHandles(const FAnimNextTraitSharedData * InSharedData,TArray<FLatentPropertyMetadata> & OutLatentPropertyHandles,bool bFilterEditorOnly,const TFunction<uint16 (FName PropertyName)> & GetTraitLatentPropertyIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343793)

Комментарий исходника

```
Takes the trait shared data and the editor properties as authored in the graph and generates the latent property metadata using UE reflection.
Returns the number of latent property metadatas added to OutLatentPropertyHandles
```

<a id="sym-344873"></a>

## UE::UAF::FTrait::IsHidden

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 462 · function

```
bool UE::UAF::FTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 462–462

```
462 Возвращает false
```

<a id="sym-344874"></a>

## UE::UAF::FTrait::MultipleInstanceSupport

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 465 · function

```
bool UE::UAF::FTrait::MultipleInstanceSupport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 465–465

```
465 Возвращает false
```

<a id="sym-344875"></a>

## UE::UAF::FTrait::GetProgrammaticPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 468 · function

```
void UE::UAF::FTrait::GetProgrammaticPins(FAnimNextTraitSharedData * InSharedData,URigVMController * InController,int32 InParentPinIndex,const URigVMPin * InTraitPin,const FString & InDefaultValue,struct FRigVMPinInfoArray & OutPinArray) const
```

AST · строки 468–468

```
468 Пустое тело функции.
```

<a id="sym-344876"></a>

## UE::UAF::FTrait::GetVariableMappedLatentPropertyHandles

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 473 · prototype

```
uint32 UE::UAF::FTrait::GetVariableMappedLatentPropertyHandles(const FAnimNextTraitSharedData * InSharedData,TArray<FLatentPropertyMetadata> & OutLatentPropertyHandles,bool bFilterEditorOnly,const TFunction<uint16 (FName PropertyName)> & GetTraitLatentPropertyIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343794)

Комментарий исходника

```
Takes the trait shared data and the editor properties as authored in the graph and generates the latent property metadata using UE reflection.
Returns the number of latent property metadatas added to OutLatentPropertyHandles
```

<a id="sym-344877"></a>

## UE::UAF::FTrait::IsPropertyLatent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 480 · function

```
bool UE::UAF::FTrait::IsPropertyLatent(const FAnimNextTraitSharedData & InSharedData,FName PropertyName) const
```

AST · строки 480–480

```
480 Возвращает GetLatentPropertyIndex(InSharedData, PropertyName) != INDEX_NONE
```

<a id="sym-344878"></a>

## UE::UAF::FTrait::GetLatentPropertyIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 485 · function

```
int32 UE::UAF::FTrait::GetLatentPropertyIndex(const FAnimNextTraitSharedData & InSharedData,FName PropertyName) const
```

AST · строки 485–485

```
485 Возвращает INDEX_NONE
```

<a id="sym-344879"></a>

## UE::UAF::FTrait::GetUpgradeInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 488 · prototype

```
UE_API FRigVMStructUpgradeInfo UE::UAF::FTrait::GetUpgradeInfo() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343795)

Комментарий исходника

```
Get any upgrade info needed (e.g. to resolve deprecation)
```

<a id="sym-344880"></a>

## UE::UAF::FTrait::GetLatentPropertyMemoryLayoutImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 492 · prototype

```
UE_API FTraitLatentPropertyMemoryLayout UE::UAF::FTrait::GetLatentPropertyMemoryLayoutImpl(const FAnimNextTraitSharedData & SharedData,FName PropertyName,uint32 PropertyIndex,TArray<FTraitLatentPropertyMemoryLayout> & LatentPropertyMemoryLayouts) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343789)

Комментарий исходника

```
Implements GetLatentPropertyMemoryLayout() by allowing a map to be provided for caching purposes to speed up repeated queries
```

<a id="sym-344881"></a>

## UE::UAF::FTrait::BuildTraitInterfaceList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 499 · prototype

```
UE_API TArray<FTraitInterfaceUID> UE::UAF::FTrait::BuildTraitInterfaceList(const TConstArrayView<FTraitInterfaceUID> & SuperInterfaces,std::initializer_list<FTraitInterfaceUID> InterfaceList)
```

[Разбор связанной реализации](symbols-0344.md#sym-343790)

Комментарий исходника

```
Builds a list of interfaces with the provided super interfaces and current interfaces as an initializer list
```

<a id="sym-344882"></a>

## UE::UAF::FTrait::BuildTraitEventList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 504 · prototype

```
UE_API TArray<FTraitEventUID> UE::UAF::FTrait::BuildTraitEventList(const TConstArrayView<FTraitEventUID> & SuperEvents,std::initializer_list<FTraitEventUID> EventList)
```

[Разбор связанной реализации](symbols-0344.md#sym-343791)

Комментарий исходника

```
Builds a list of events with the provided super events and current events as an initializer list
```

<a id="sym-344883"></a>

## UE::UAF::FBaseTrait::DECLARE_ABSTRACT_ANIM_TRAIT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 512 · function

```
UE::UAF::FBaseTrait::DECLARE_ABSTRACT_ANIM_TRAIT(FBaseTrait,FTrait)
```

Границы Ctags · строки 512–514

```
514 Возвращает ETraitMode::Base
```

<a id="sym-344884"></a>

## UE::UAF::FAdditiveTrait::DECLARE_ABSTRACT_ANIM_TRAIT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 520 · function

```
UE::UAF::FAdditiveTrait::DECLARE_ABSTRACT_ANIM_TRAIT(FAdditiveTrait,FTrait)
```

Границы Ctags · строки 520–522

```
522 Возвращает ETraitMode::Additive
```

<a id="sym-344885"></a>

## UE::UAF::FAdditiveTrait::MultipleInstanceSupport

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 525 · function

```
bool UE::UAF::FAdditiveTrait::MultipleInstanceSupport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 525–525

```
525 Возвращает true
```

<a id="sym-344886"></a>

## UE::UAF::FTraitStaticInitHook::FTraitStaticInitHook

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 537 · prototype

```
UE_API UE::UAF::FTraitStaticInitHook::FTraitStaticInitHook(TraitConstructorFunc InTraitConstructor)
```

[Разбор связанной реализации](symbols-0344.md#sym-343796)

<a id="sym-344887"></a>

## UE::UAF::FTraitStaticInitHook::~FTraitStaticInitHook

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/Trait.h, строка 538 · prototype

```
UE_API UE::UAF::FTraitStaticInitHook::~FTraitStaticInitHook()
```

[Разбор связанной реализации](symbols-0344.md#sym-343797)

<a id="sym-344888"></a>

## UE::UAF::FTraitBinding::FTraitBinding

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 40 · prototype

```
UE::UAF::FTraitBinding::FTraitBinding()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344889"></a>

## UE::UAF::FTraitBinding::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 43 · function

```
bool UE::UAF::FTraitBinding::IsValid() const
```

Результат определяет оператор != для левого операнда TraitImpl и правого операнда nullptr.

AST · строки 43–43

```
43 Возвращает TraitImpl != nullptr
```

<a id="sym-344890"></a>

## UE::UAF::FTraitBinding::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 46 · function

```
void UE::UAF::FTraitBinding::Reset()
```

AST · строки 46–49

```
48 Операция — new (this) FTraitBinding()
```

<a id="sym-344891"></a>

## UE::UAF::FTraitBinding::GetSharedData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 54 · function

```
const SharedDataType * UE::UAF::FTraitBinding::GetSharedData() const
```

AST · строки 54–69

```
56 Операция — static_assert(std::is_base_of<FAnimNextTraitSharedData, SharedDataType>::value, "Trait shared data must derive from FAnimNextTraitSharedData");
58 Если (!IsValid())
60   Возвращает nullptr
63 Объявляет — const FTraitTemplate* TraitDescs = Stack->NodeTemplate->GetTraits();
64 Объявляет — const FTraitTemplate* TraitTemplate = TraitDescs + TraitIndex;
66 Объявляет — const SharedDataType* SharedData = static_cast<const SharedDataType*>(TraitTemplate->GetTraitDescription(*Stack->NodeDescription));
67 Вызывает check(IsAligned(SharedData, alignof(SharedDataType)))
68 Возвращает SharedData
```

<a id="sym-344892"></a>

## UE::UAF::FTraitBinding::GetInstanceData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 74 · function

```
InstanceDataType * UE::UAF::FTraitBinding::GetInstanceData() const
```

AST · строки 74–87

```
76 Операция — static_assert(std::is_base_of<FTraitInstanceData, InstanceDataType>::value, "Trait instance data must derive from FTraitInstanceData");
78 Если (!IsValid())
80   Возвращает nullptr
83 Объявляет — const FTraitTemplate* TraitDescs = Stack->NodeTemplate->GetTraits();
84 Объявляет — const FTraitTemplate* TraitTemplate = TraitDescs + TraitIndex;
86 Возвращает static_cast<InstanceDataType*>(TraitTemplate->GetTraitInstance(*Stack->NodeInstance))
```

<a id="sym-344893"></a>

## UE::UAF::FTraitBinding::GetLatentPropertyHandles

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 93 · function

```
const FLatentPropertyHandle * UE::UAF::FTraitBinding::GetLatentPropertyHandles() const
```

AST · строки 93–109

```
95 Если (!IsValid())
97   Возвращает nullptr
100 Объявляет — const FTraitTemplate* TraitDescs = Stack->NodeTemplate->GetTraits();
101 Объявляет — const FTraitTemplate* TraitTemplate = TraitDescs + TraitIndex;
103 Если (!TraitTemplate->HasLatentProperties())
105   Возвращает nullptr
108 Возвращает TraitTemplate->GetTraitLatentPropertyHandles(*Stack->NodeDescription)
```

<a id="sym-344894"></a>

## UE::UAF::FTraitBinding::GetLatentProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 113 · function

```
const PropertyType * UE::UAF::FTraitBinding::GetLatentProperty(FLatentPropertyHandle Handle) const
```

AST · строки 113–127

```
115 Если (!IsValid())
117   Возвращает nullptr
120 Если (!Handle.IsOffsetValid())
122   Возвращает nullptr
125 Объявляет — const uint8* NodeInstance = (const uint8*)Stack->NodeInstance;
126 Возвращает (const PropertyType*)(NodeInstance + Handle.GetLatentPropertyOffset())
```

<a id="sym-344895"></a>

## UE::UAF::FTraitBinding::GetStackInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 132 · function

```
bool UE::UAF::FTraitBinding::GetStackInterface(TTraitBinding<TraitInterface> & OutBinding) const
```

AST · строки 132–135

```
134 Возвращает IsValid() && Stack->GetInterface<TraitInterface>(OutBinding)
```

<a id="sym-344896"></a>

## UE::UAF::FTraitBinding::GetStackInterfaceSuper

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 140 · function

```
bool UE::UAF::FTraitBinding::GetStackInterfaceSuper(TTraitBinding<TraitInterface> & OutSuperBinding) const
```

AST · строки 140–143

```
142 Возвращает IsValid() && Stack->GetInterfaceSuper<TraitInterface>(*this, OutSuperBinding)
```

<a id="sym-344897"></a>

## UE::UAF::FTraitBinding::AsInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 148 · function

```
bool UE::UAF::FTraitBinding::AsInterface(TTraitBinding<TraitInterface> & OutBinding) const
```

AST · строки 148–154

```
150 Операция — static_assert(std::is_base_of<ITraitInterface, TraitInterface>::value, "TraitInterface type must derive from ITraitInterface");
152 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = TraitInterface::InterfaceUID;
153 Возвращает AsInterfaceImpl(InterfaceUID, OutBinding)
```

<a id="sym-344898"></a>

## UE::UAF::FTraitBinding::HasInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 159 · function

```
bool UE::UAF::FTraitBinding::HasInterface() const
```

AST · строки 159–165

```
161 Операция — static_assert(std::is_base_of<ITraitInterface, TraitInterface>::value, "TraitInterface type must derive from ITraitInterface");
163 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = TraitInterface::InterfaceUID;
164 Возвращает HasInterfaceImpl(InterfaceUID)
```

<a id="sym-344899"></a>

## UE::UAF::FTraitBinding::HasStackInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 170 · function

```
bool UE::UAF::FTraitBinding::HasStackInterface() const
```

AST · строки 170–173

```
172 Возвращает IsValid() && Stack->HasInterface<TraitInterface>()
```

<a id="sym-344900"></a>

## UE::UAF::FTraitBinding::HasStackInterfaceSuper

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 178 · function

```
bool UE::UAF::FTraitBinding::HasStackInterfaceSuper() const
```

AST · строки 178–181

```
180 Возвращает IsValid() && Stack->HasInterfaceSuper<TraitInterface>(*this)
```

<a id="sym-344901"></a>

## UE::UAF::FTraitBinding::GetStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 184 · function

```
const FTraitStackBinding * UE::UAF::FTraitBinding::GetStack() const
```

AST · строки 184–184

```
184 Возвращает Stack
```

<a id="sym-344902"></a>

## UE::UAF::FTraitBinding::GetStackBaseTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 188 · function

```
bool UE::UAF::FTraitBinding::GetStackBaseTrait(FTraitBinding & OutBinding) const
```

AST · строки 188–191

```
190 Возвращает IsValid() && Stack->GetBaseTrait(OutBinding)
```

<a id="sym-344903"></a>

## UE::UAF::FTraitBinding::GetTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 194 · function

```
FWeakTraitPtr UE::UAF::FTraitBinding::GetTraitPtr() const
```

Возвращает результат FWeakTraitPtr с аргументами Stack != nullptr ? Stack->NodeInstance : nullptr, TraitIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает FWeakTraitPtr(Stack != nullptr ? Stack->NodeInstance : nullptr, TraitIndex)
```

<a id="sym-344904"></a>

## UE::UAF::FTraitBinding::GetTraitIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 197 · function

```
uint32 UE::UAF::FTraitBinding::GetTraitIndex() const
```

AST · строки 197–197

```
197 Возвращает Stack != nullptr ? (TraitIndex - Stack->BaseTraitIndex) : 0
```

<a id="sym-344905"></a>

## UE::UAF::FTraitBinding::GetTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 200 · function

```
const FTrait * UE::UAF::FTraitBinding::GetTrait() const
```

AST · строки 200–200

```
200 Возвращает TraitImpl
```

<a id="sym-344906"></a>

## UE::UAF::FTraitBinding::GetInterfaceUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 203 · prototype

```
UE_API FTraitInterfaceUID UE::UAF::FTraitBinding::GetInterfaceUID() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343798)

Комментарий исходника

```
Returns the trait interface UID when bound, an invalid UID otherwise.
```

<a id="sym-344907"></a>

## UE::UAF::FTraitBinding::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 206 · function

```
bool UE::UAF::FTraitBinding::operator ==(const FTraitBinding & RHS) const
```

AST · строки 206–206

```
206 Возвращает Stack == RHS.Stack && TraitIndex == RHS.TraitIndex && InterfaceThisOffset == RHS.InterfaceThisOffset
```

<a id="sym-344908"></a>

## UE::UAF::FTraitBinding::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 207 · function

```
bool UE::UAF::FTraitBinding::operator !=(const FTraitBinding & RHS) const
```

AST · строки 207–207

```
207 Возвращает !operator==(RHS)
```

<a id="sym-344909"></a>

## UE::UAF::FTraitBinding::FTraitBinding

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 210 · function

```
UE::UAF::FTraitBinding::FTraitBinding(const FTraitStackBinding * InStack,const FTrait * InTraitImpl,uint32 InTraitIndex,int32 InInterfaceThisOffset=-1)
```

AST · строки 210–216

```
211 Инициализирует — : Stack(InStack) , TraitImpl(InTraitImpl) , TraitIndex(InTraitIndex) , InterfaceThisOffset(InInterfaceThisOffset)
215 Пустое тело функции.
```

<a id="sym-344910"></a>

## UE::UAF::FTraitBinding::GetInterfaceTyped

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 220 · function

```
const TraitInterfaceType * UE::UAF::FTraitBinding::GetInterfaceTyped() const
```

AST · строки 220–225

```
222 Операция — static_assert(std::is_base_of<ITraitInterface, TraitInterfaceType>::value, "Trait interface data must derive from ITraitInterface");
223 Вызывает check(InterfaceThisOffset != -1)
224 Возвращает reinterpret_cast<const TraitInterfaceType*>(reinterpret_cast<const uint8*>(TraitImpl) + InterfaceThisOffset)
```

<a id="sym-344911"></a>

## UE::UAF::FTraitBinding::AsInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 227 · function

```
bool UE::UAF::FTraitBinding::AsInterfaceImpl(FTraitInterfaceUID InterfaceUID,FTraitBinding & OutBinding) const
```

AST · строки 227–243

```
229 Если (!IsValid())
231   Возвращает false
234 Если (const ITraitInterface* NewInterface = TraitImpl->GetTraitInterface(InterfaceUID))
236   Объявляет — const int32 NewInterfaceThisOffset = reinterpret_cast<const uint8*>(NewInterface) - reinterpret_cast<const uint8*>(TraitImpl);
238   Записывает в OutBinding значение FTraitBinding(Stack, TraitImpl, TraitIndex, NewInterfaceThisOffset)
239   Возвращает true
242 Возвращает false
```

<a id="sym-344912"></a>

## UE::UAF::FTraitBinding::HasInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitBinding.h, строка 245 · function

```
bool UE::UAF::FTraitBinding::HasInterfaceImpl(FTraitInterfaceUID InterfaceUID) const
```

AST · строки 245–253

```
247 Если (!IsValid())
249   Возвращает false
252 Возвращает TraitImpl->GetTraitInterface(InterfaceUID) != nullptr
```

<a id="sym-344913"></a>

## UE::UAF::RaiseTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitEventRaising.h, строка 18 · prototype

```
void UE::UAF::RaiseTraitEvent(FExecutionContext & Context,const FTraitStackBinding & StackBinding,FAnimNextTraitEvent & Event)
```

[Разбор связанной реализации](symbols-0344.md#sym-343799)

Комментарий исходника

```
Raises a trait event on the specified trait stack
This calls OnTraitEvent on each trait of the stack following propagation rules
```

<a id="sym-344914"></a>

## UE::UAF::RaiseTraitEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitEventRaising.h, строка 22 · prototype

```
void UE::UAF::RaiseTraitEvents(FExecutionContext & Context,const FTraitStackBinding & StackBinding,const FTraitEventList & EventList)
```

[Разбор связанной реализации](symbols-0344.md#sym-343800)

Комментарий исходника

```
Raises every trait event from the input list on the specified trait stack
This calls OnTraitEvent on each trait of the stack following propagation rules
```

<a id="sym-344915"></a>

## UE::UAF::RaiseTraitEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitEventRaising.h, строка 25 · prototype

```
void UE::UAF::RaiseTraitEvents(FExecutionContext & Context,FUAFGraphInstanceComponent & Component,const FTraitEventList & EventList)
```

[Разбор связанной реализации](symbols-0344.md#sym-343801)

Комментарий исходника

```
Raises every trait event from the input list on the specified component
```

<a id="sym-344916"></a>

## FAnimNextTraitHandle::FAnimNextTraitHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitHandle.h, строка 27 · function

```
FAnimNextTraitHandle::FAnimNextTraitHandle()
```

AST · строки 27–29

```
28 Инициализирует — : PackedTraitIndexAndNodeHandle(UE::UAF::FNodeHandle::INVALID_NODE_HANDLE_RAW_VALUE)
29 Пустое тело функции.
```

<a id="sym-344917"></a>

## FAnimNextTraitHandle::FAnimNextTraitHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitHandle.h, строка 32 · function

```
FAnimNextTraitHandle::FAnimNextTraitHandle(UE::UAF::FNodeHandle NodeHandle)
```

AST · строки 32–34

```
33 Инициализирует — : PackedTraitIndexAndNodeHandle(NodeHandle.GetPackedValue() & NODE_HANDLE_MASK)
34 Пустое тело функции.
```

<a id="sym-344918"></a>

## FAnimNextTraitHandle::FAnimNextTraitHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitHandle.h, строка 37 · function

```
FAnimNextTraitHandle::FAnimNextTraitHandle(UE::UAF::FNodeHandle NodeHandle,uint32 TraitIndex)
```

AST · строки 37–41

```
38 Инициализирует — : PackedTraitIndexAndNodeHandle((NodeHandle.GetPackedValue() & NODE_HANDLE_MASK) | (TraitIndex << 24))
40 Вызывает check(TraitIndex <= MAX_uint8)
```

<a id="sym-344919"></a>

## FAnimNextTraitHandle::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitHandle.h, строка 44 · function

```
bool FAnimNextTraitHandle::IsValid() const
```

AST · строки 44–44

```
44 Возвращает GetNodeHandle().IsValid()
```

<a id="sym-344920"></a>

## FAnimNextTraitHandle::GetTraitIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitHandle.h, строка 47 · function

```
uint32 FAnimNextTraitHandle::GetTraitIndex() const
```

AST · строки 47–47

```
47 Возвращает PackedTraitIndexAndNodeHandle >> TRAIT_INDEX_SHIFT
```

<a id="sym-344921"></a>

## FAnimNextTraitHandle::GetNodeHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitHandle.h, строка 50 · function

```
UE::UAF::FNodeHandle FAnimNextTraitHandle::GetNodeHandle() const
```

Возвращает результат UE::UAF::FNodeHandle::FromPackedValue с аргументами PackedTraitIndexAndNodeHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает UE::UAF::FNodeHandle::FromPackedValue(PackedTraitIndexAndNodeHandle)
```

<a id="sym-344922"></a>

## FAnimNextTraitHandle::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitHandle.h, строка 52 · prototype

```
bool FAnimNextTraitHandle::Serialize(class FArchive & Ar)
```

[Разбор связанной реализации](symbols-0344.md#sym-343802)

<a id="sym-344923"></a>

## UE::UAF::FTraitInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInstanceData.h, строка 28 · function

```
void UE::UAF::FTraitInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-344924"></a>

## UE::UAF::FTraitInstanceData::Destruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInstanceData.h, строка 37 · function

```
void UE::UAF::FTraitInstanceData::Destruct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-344925"></a>

## UE::UAF::FTraitInterfaceUID::FTraitInterfaceUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 23 · function

```
UE::UAF::FTraitInterfaceUID::FTraitInterfaceUID()
```

Границы Ctags · строки 23–28

```
28 Пустое тело функции.
```

<a id="sym-344926"></a>

## UE::UAF::FTraitInterfaceUID::FTraitInterfaceUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 31 · function

```
UE::UAF::FTraitInterfaceUID::FTraitInterfaceUID(FTraitInterfaceUIDRaw InUID)
```

Границы Ctags · строки 31–37

```
36 Пустое тело функции.
```

<a id="sym-344927"></a>

## UE::UAF::FTraitInterfaceUID::MakeUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 41 · function

```
UE_CONSTEVAL FTraitInterfaceUID UE::UAF::FTraitInterfaceUID::MakeUID(const CharType (& InInterfaceName)[Len])
```

AST · строки 41–44

```
43 Возвращает FTraitInterfaceUID(UE::HashStringFNV1a<FTraitInterfaceUIDRaw>(MakeStringView(InInterfaceName, Len - 1)), InInterfaceName)
```

<a id="sym-344928"></a>

## UE::UAF::FTraitInterfaceUID::GetInterfaceName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 48 · function

```
const TCHAR * UE::UAF::FTraitInterfaceUID::GetInterfaceName() const
```

AST · строки 48–48

```
48 Возвращает InterfaceName
```

<a id="sym-344929"></a>

## UE::UAF::FTraitInterfaceUID::GetUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 52 · function

```
FTraitInterfaceUIDRaw UE::UAF::FTraitInterfaceUID::GetUID() const
```

AST · строки 52–52

```
52 Возвращает UID
```

<a id="sym-344930"></a>

## UE::UAF::FTraitInterfaceUID::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 55 · function

```
bool UE::UAF::FTraitInterfaceUID::IsValid() const
```

Результат определяет оператор != для левого операнда UID и правого операнда INVALID_UID.

AST · строки 55–55

```
55 Возвращает UID != INVALID_UID
```

<a id="sym-344931"></a>

## UE::UAF::FTraitInterfaceUID::FTraitInterfaceUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 61 · function

```
UE::UAF::FTraitInterfaceUID::FTraitInterfaceUID(FTraitInterfaceUIDRaw InUID,const TCHAR * InInterfaceName)
```

AST · строки 61–67

```
62 Инициализирует — : UID(InUID) #if !UE_BUILD_SHIPPING || WITH_EDITOR , InterfaceName(InInterfaceName)
66 Пустое тело функции.
```

<a id="sym-344932"></a>

## UE::UAF::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 77 · function

```
bool UE::UAF::operator ==(FTraitInterfaceUID LHS,FTraitInterfaceUID RHS)
```

AST · строки 77–77

```
77 Возвращает LHS.GetUID() == RHS.GetUID()
```

<a id="sym-344933"></a>

## UE::UAF::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 78 · function

```
bool UE::UAF::operator !=(FTraitInterfaceUID LHS,FTraitInterfaceUID RHS)
```

AST · строки 78–78

```
78 Возвращает LHS.GetUID() != RHS.GetUID()
```

<a id="sym-344934"></a>

## UE::UAF::operator <

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitInterfaceUID.h, строка 81 · function

```
bool UE::UAF::operator <(FTraitInterfaceUID LHS,FTraitInterfaceUID RHS)
```

AST · строки 81–81

```
81 Возвращает LHS.GetUID() < RHS.GetUID()
```

<a id="sym-344935"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 30 · prototype

```
UE::UAF::FTraitPtr::FTraitPtr()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344936"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 33 · prototype

```
UE_API UE::UAF::FTraitPtr::FTraitPtr(FNodeInstance * InNodeInstance,uint32 InTraitIndex)
```

[Разбор связанной реализации](symbols-0344.md#sym-343815)

Комментарий исходника

```
Constructs a pointer handle to the provided instance
```

<a id="sym-344937"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 35 · prototype

```
UE_API UE::UAF::FTraitPtr::FTraitPtr(const FTraitPtr & TraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343816)

<a id="sym-344938"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 36 · prototype

```
UE_API UE::UAF::FTraitPtr::FTraitPtr(const FWeakTraitPtr & TraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343817)

<a id="sym-344939"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 37 · prototype

```
UE_API UE::UAF::FTraitPtr::FTraitPtr(FTraitPtr && TraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343818)

<a id="sym-344940"></a>

## UE::UAF::FTraitPtr::~FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 38 · prototype

```
UE_API UE::UAF::FTraitPtr::~FTraitPtr()
```

[Разбор связанной реализации](symbols-0344.md#sym-343820)

<a id="sym-344941"></a>

## UE::UAF::FTraitPtr::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 40 · prototype

```
UE_API FTraitPtr & UE::UAF::FTraitPtr::operator =(const FWeakTraitPtr & TraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343822)

<a id="sym-344942"></a>

## UE::UAF::FTraitPtr::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 41 · prototype

```
UE_API FTraitPtr & UE::UAF::FTraitPtr::operator =(const FTraitPtr & TraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343821)

<a id="sym-344943"></a>

## UE::UAF::FTraitPtr::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 42 · prototype

```
UE_API FTraitPtr & UE::UAF::FTraitPtr::operator =(FTraitPtr && TraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343823)

<a id="sym-344944"></a>

## UE::UAF::FTraitPtr::GetNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 45 · function

```
FNodeInstance * UE::UAF::FTraitPtr::GetNodeInstance() const
```

AST · строки 45–45

```
45 Возвращает reinterpret_cast<FNodeInstance*>(PackedPointerAndFlags & ~FLAGS_MASK)
```

<a id="sym-344945"></a>

## UE::UAF::FTraitPtr::GetTraitIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 48 · function

```
uint32 UE::UAF::FTraitPtr::GetTraitIndex() const
```

AST · строки 48–48

```
48 Возвращает TraitIndex
```

<a id="sym-344946"></a>

## UE::UAF::FTraitPtr::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 51 · function

```
bool UE::UAF::FTraitPtr::IsValid() const
```

Результат определяет оператор != для левого операнда PackedPointerAndFlags и правого операнда 0.

AST · строки 51–51

```
51 Возвращает PackedPointerAndFlags != 0
```

<a id="sym-344947"></a>

## UE::UAF::FTraitPtr::IsWeak

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 54 · function

```
bool UE::UAF::FTraitPtr::IsWeak() const
```

AST · строки 54–54

```
54 Возвращает (PackedPointerAndFlags & IS_WEAK_BIT) != 0
```

<a id="sym-344948"></a>

## UE::UAF::FTraitPtr::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 57 · prototype

```
UE_API void UE::UAF::FTraitPtr::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343824)

Комментарий исходника

```
Clears the handle and renders it invalid
```

<a id="sym-344949"></a>

## UE::UAF::FTraitPtr::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 60 · function

```
bool UE::UAF::FTraitPtr::operator ==(const FTraitPtr & RHS) const
```

AST · строки 60–60

```
60 Возвращает GetNodeInstance() == RHS.GetNodeInstance() && TraitIndex == RHS.TraitIndex
```

<a id="sym-344950"></a>

## UE::UAF::FTraitPtr::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 61 · function

```
bool UE::UAF::FTraitPtr::operator !=(const FTraitPtr & RHS) const
```

AST · строки 61–61

```
61 Возвращает GetNodeInstance() != RHS.GetNodeInstance() || TraitIndex != RHS.TraitIndex
```

<a id="sym-344951"></a>

## UE::UAF::FTraitPtr::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 62 · prototype

```
bool UE::UAF::FTraitPtr::operator ==(const FWeakTraitPtr & RHS) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344965)

<a id="sym-344952"></a>

## UE::UAF::FTraitPtr::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 63 · prototype

```
bool UE::UAF::FTraitPtr::operator !=(const FWeakTraitPtr & RHS) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344966)

<a id="sym-344953"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 77 · prototype

```
UE_API UE::UAF::FTraitPtr::FTraitPtr(FNodeInstance * InNodeInstance,EFlags InFlags,uint32 InTraitIndex)
```

[Разбор связанной реализации](symbols-0344.md#sym-343819)

Комментарий исходника

```
Constructs a pointer handle to the provided instance
```

<a id="sym-344954"></a>

## UE::UAF::FWeakTraitPtr::FWeakTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 99 · prototype

```
UE::UAF::FWeakTraitPtr::FWeakTraitPtr()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344955"></a>

## UE::UAF::FWeakTraitPtr::FWeakTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 102 · function

```
UE::UAF::FWeakTraitPtr::FWeakTraitPtr(const FTraitPtr & TraitPtr)
```

AST · строки 102–105

```
103 Инициализирует — : NodeInstance(TraitPtr.GetNodeInstance()) , TraitIndex(TraitPtr.TraitIndex)
105 Пустое тело функции.
```

<a id="sym-344956"></a>

## UE::UAF::FWeakTraitPtr::FWeakTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 108 · prototype

```
UE_API UE::UAF::FWeakTraitPtr::FWeakTraitPtr(FNodeInstance * InNodeInstance,uint32 InTraitIndex)
```

[Разбор связанной реализации](symbols-0344.md#sym-343825)

Комментарий исходника

```
Constructs a weak pointer handle to the provided instance
```

<a id="sym-344957"></a>

## UE::UAF::FWeakTraitPtr::GetNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 111 · function

```
FNodeInstance * UE::UAF::FWeakTraitPtr::GetNodeInstance() const
```

AST · строки 111–111

```
111 Возвращает NodeInstance
```

<a id="sym-344958"></a>

## UE::UAF::FWeakTraitPtr::GetTraitIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 114 · function

```
uint32 UE::UAF::FWeakTraitPtr::GetTraitIndex() const
```

AST · строки 114–114

```
114 Возвращает TraitIndex
```

<a id="sym-344959"></a>

## UE::UAF::FWeakTraitPtr::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 117 · function

```
bool UE::UAF::FWeakTraitPtr::IsValid() const
```

Результат определяет оператор != для левого операнда NodeInstance и правого операнда nullptr.

AST · строки 117–117

```
117 Возвращает NodeInstance != nullptr
```

<a id="sym-344960"></a>

## UE::UAF::FWeakTraitPtr::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 120 · prototype

```
UE_API void UE::UAF::FWeakTraitPtr::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343826)

Комментарий исходника

```
Clears the handle and renders it invalid
```

<a id="sym-344961"></a>

## UE::UAF::FWeakTraitPtr::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 123 · function

```
bool UE::UAF::FWeakTraitPtr::operator ==(const FWeakTraitPtr & RHS) const
```

AST · строки 123–123

```
123 Возвращает NodeInstance == RHS.NodeInstance && TraitIndex == RHS.TraitIndex
```

<a id="sym-344962"></a>

## UE::UAF::FWeakTraitPtr::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 124 · function

```
bool UE::UAF::FWeakTraitPtr::operator !=(const FWeakTraitPtr & RHS) const
```

AST · строки 124–124

```
124 Возвращает NodeInstance != RHS.NodeInstance || TraitIndex != RHS.TraitIndex
```

<a id="sym-344963"></a>

## UE::UAF::FWeakTraitPtr::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 125 · function

```
bool UE::UAF::FWeakTraitPtr::operator ==(const FTraitPtr & RHS) const
```

AST · строки 125–125

```
125 Возвращает NodeInstance == RHS.GetNodeInstance() && TraitIndex == RHS.GetTraitIndex()
```

<a id="sym-344964"></a>

## UE::UAF::FWeakTraitPtr::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 126 · function

```
bool UE::UAF::FWeakTraitPtr::operator !=(const FTraitPtr & RHS) const
```

AST · строки 126–126

```
126 Возвращает NodeInstance != RHS.GetNodeInstance() || TraitIndex != RHS.GetTraitIndex()
```

<a id="sym-344965"></a>

## UE::UAF::FTraitPtr::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 135 · function

```
bool UE::UAF::FTraitPtr::operator ==(const FWeakTraitPtr & RHS) const
```

AST · строки 135–135

```
135 Возвращает GetNodeInstance() == RHS.GetNodeInstance() && TraitIndex == RHS.GetTraitIndex()
```

<a id="sym-344966"></a>

## UE::UAF::FTraitPtr::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitPtr.h, строка 136 · function

```
bool UE::UAF::FTraitPtr::operator !=(const FWeakTraitPtr & RHS) const
```

AST · строки 136–136

```
136 Возвращает GetNodeInstance() != RHS.GetNodeInstance() || TraitIndex != RHS.GetTraitIndex()
```

<a id="sym-344967"></a>

## UE::UAF::FTraitRegistryHandle::FTraitRegistryHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 18 · prototype

```
UE::UAF::FTraitRegistryHandle::FTraitRegistryHandle()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344968"></a>

## UE::UAF::FTraitRegistryHandle::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 21 · function

```
bool UE::UAF::FTraitRegistryHandle::IsValid() const
```

Результат определяет оператор != для левого операнда HandleValue и правого операнда 0.

AST · строки 21–21

```
21 Возвращает HandleValue != 0
```

<a id="sym-344969"></a>

## UE::UAF::FTraitRegistryHandle::IsStatic

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 24 · function

```
bool UE::UAF::FTraitRegistryHandle::IsStatic() const
```

AST · строки 24–24

```
24 Возвращает IsValid() && HandleValue > 0
```

<a id="sym-344970"></a>

## UE::UAF::FTraitRegistryHandle::IsDynamic

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 27 · function

```
bool UE::UAF::FTraitRegistryHandle::IsDynamic() const
```

AST · строки 27–27

```
27 Возвращает IsValid() && HandleValue < 0
```

<a id="sym-344971"></a>

## UE::UAF::FTraitRegistryHandle::GetStaticOffset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 30 · function

```
int32 UE::UAF::FTraitRegistryHandle::GetStaticOffset() const
```

AST · строки 30–30

```
30 Возвращает IsStatic() ? (HandleValue - 1) : INDEX_NONE
```

<a id="sym-344972"></a>

## UE::UAF::FTraitRegistryHandle::GetDynamicIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 33 · function

```
int32 UE::UAF::FTraitRegistryHandle::GetDynamicIndex() const
```

AST · строки 33–33

```
33 Возвращает IsDynamic() ? (-HandleValue - 1) : INDEX_NONE
```

<a id="sym-344973"></a>

## UE::UAF::FTraitRegistryHandle::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 36 · function

```
bool UE::UAF::FTraitRegistryHandle::operator ==(FTraitRegistryHandle RHS) const
```

Результат определяет оператор == для левого операнда HandleValue и правого операнда RHS.HandleValue.

AST · строки 36–36

```
36 Возвращает HandleValue == RHS.HandleValue
```

<a id="sym-344974"></a>

## UE::UAF::FTraitRegistryHandle::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 37 · function

```
bool UE::UAF::FTraitRegistryHandle::operator !=(FTraitRegistryHandle RHS) const
```

Результат определяет оператор != для левого операнда HandleValue и правого операнда RHS.HandleValue.

AST · строки 37–37

```
37 Возвращает HandleValue != RHS.HandleValue
```

<a id="sym-344975"></a>

## UE::UAF::FTraitRegistryHandle::FTraitRegistryHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 40 · function

```
UE::UAF::FTraitRegistryHandle::FTraitRegistryHandle(int16 HandleValue_)
```

AST · строки 40–42

```
41 Инициализирует — : HandleValue(HandleValue_)
42 Пустое тело функции.
```

<a id="sym-344976"></a>

## UE::UAF::FTraitRegistryHandle::MakeStatic

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 45 · function

```
FTraitRegistryHandle UE::UAF::FTraitRegistryHandle::MakeStatic(int32 TraitOffset)
```

AST · строки 45–49

```
47 Вызывает check(TraitOffset >= 0 && TraitOffset < (1 << 15))
48 Возвращает FTraitRegistryHandle(TraitOffset + 1)
```

<a id="sym-344977"></a>

## UE::UAF::FTraitRegistryHandle::MakeDynamic

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitRegistryHandle.h, строка 52 · function

```
FTraitRegistryHandle UE::UAF::FTraitRegistryHandle::MakeDynamic(int32 TraitIndex)
```

AST · строки 52–57

```
55 Вызывает check(TraitIndex >= 0 && TraitIndex < (1 << 15))
56 Возвращает FTraitRegistryHandle(-TraitIndex - 1)
```

<a id="sym-344978"></a>

## FAnimNextTraitSharedData::ConstructLatentProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitSharedData.h, строка 138 · function

```
void FAnimNextTraitSharedData::ConstructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-344979"></a>

## FAnimNextTraitSharedData::DestructLatentProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitSharedData.h, строка 143 · function

```
void FAnimNextTraitSharedData::DestructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-344980"></a>

## FAnimNextTraitSharedData::GetLatentPropertyIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitSharedData.h, строка 153 · function

```
int32 FAnimNextTraitSharedData::GetLatentPropertyIndex(const size_t LatentPropertyOffset)
```

AST · строки 153–153

```
153 Возвращает 0
```

<a id="sym-344981"></a>

## UE::UAF::FTraitStackBinding::FTraitStackBinding

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 34 · prototype

```
UE::UAF::FTraitStackBinding::FTraitStackBinding()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-344982"></a>

## UE::UAF::FTraitStackBinding::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 37 · function

```
bool UE::UAF::FTraitStackBinding::IsValid() const
```

Результат определяет оператор != для левого операнда Context и правого операнда nullptr.

AST · строки 37–37

```
37 Возвращает Context != nullptr
```

<a id="sym-344983"></a>

## UE::UAF::FTraitStackBinding::SnapshotLatentProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 48 · prototype

```
UE_API void UE::UAF::FTraitStackBinding::SnapshotLatentProperties(float DeltaTime,bool bIsFrozen,bool bIsFirstUpdate)
```

[Разбор связанной реализации](symbols-0344.md#sym-343868)

Комментарий исходника

```
Takes a snapshot of all latent properties on this trait stack.
Delta time supplied so that RigVM execution can access it
Properties can be marked as always updating or as supporting freezing (e.g. when a branch of the graph blends out).
A freezable property does not update when a snapshot is taken of a frozen stack.
```

<a id="sym-344984"></a>

## UE::UAF::FTraitStackBinding::GetBaseTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 51 · function

```
FWeakTraitPtr UE::UAF::FTraitStackBinding::GetBaseTraitPtr() const
```

Возвращает результат FWeakTraitPtr с аргументами NodeInstance, BaseTraitIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает FWeakTraitPtr(NodeInstance, BaseTraitIndex)
```

<a id="sym-344985"></a>

## UE::UAF::FTraitStackBinding::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 54 · prototype

```
UE_API void UE::UAF::FTraitStackBinding::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343856)

Комментарий исходника

```
Resets the stack binding to an invalid state.
```

<a id="sym-344986"></a>

## UE::UAF::FTraitStackBinding::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 57 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::operator ==(const FTraitStackBinding & Other) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343857)

Комментарий исходника

```
Equality testing
```

<a id="sym-344987"></a>

## UE::UAF::FTraitStackBinding::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 58 · function

```
bool UE::UAF::FTraitStackBinding::operator !=(const FTraitStackBinding & Other) const
```

AST · строки 58–58

```
58 Возвращает !operator==(Other)
```

<a id="sym-344988"></a>

## UE::UAF::FTraitStackBinding::GetTopTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 67 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::GetTopTrait(FTraitBinding & OutBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343858)

Комментарий исходника

```
Returns a trait binding to the top of the stack.
Returns true on success, false otherwise.
```

<a id="sym-344989"></a>

## UE::UAF::FTraitStackBinding::GetParentTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 71 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::GetParentTrait(const FTraitBinding & ChildBinding,FTraitBinding & OutParentBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343859)

Комментарий исходника

```
Returns a trait binding to the trait below the specified one (its parent).
Returns true on success, false otherwise.
```

<a id="sym-344990"></a>

## UE::UAF::FTraitStackBinding::GetBaseTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 75 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::GetBaseTrait(FTraitBinding & OutBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343860)

Комментарий исходника

```
Returns a trait binding to the base of the stack.
Returns true on success, false otherwise.
```

<a id="sym-344991"></a>

## UE::UAF::FTraitStackBinding::GetChildTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 79 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::GetChildTrait(const FTraitBinding & ParentBinding,FTraitBinding & OutChildBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343861)

Комментарий исходника

```
Returns a trait binding to the trait above the specified one (its child).
Returns true on success, false otherwise.
```

<a id="sym-344992"></a>

## UE::UAF::FTraitStackBinding::GetTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 83 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::GetTrait(uint32 TraitIndex,FTraitBinding & OutBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343862)

Комментарий исходника

```
Returns a trait binding to the trait at the specified index (relative to the start of the stack).
Returns true on success, false otherwise.
```

<a id="sym-344993"></a>

## UE::UAF::FTraitStackBinding::GetNumTraits

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 86 · prototype

```
UE_API uint32 UE::UAF::FTraitStackBinding::GetNumTraits() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343863)

Комментарий исходника

```
Returns the number of traits on this stack.
```

<a id="sym-344994"></a>

## UE::UAF::FTraitStackBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 97 · prototype

```
bool UE::UAF::FTraitStackBinding::GetInterface(TTraitBinding<TraitInterface> & OutBinding) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345003)

Комментарий исходника

```
Queries the trait stack for a trait that implements the specified interface.
The search begins at the top of the stack.
Returns true on success, false otherwise.
```

<a id="sym-344995"></a>

## UE::UAF::FTraitStackBinding::GetInterfaceSuper

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 102 · prototype

```
bool UE::UAF::FTraitStackBinding::GetInterfaceSuper(const FTraitBinding & Binding,TTraitBinding<TraitInterface> & OutSuperBinding) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345004)

Комментарий исходника

```
Queries the trait stack for a trait lower on the stack that implements the specified interface.
Returns true on success, false otherwise.
```

<a id="sym-344996"></a>

## UE::UAF::FTraitStackBinding::HasInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 108 · prototype

```
bool UE::UAF::FTraitStackBinding::HasInterface() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345005)

Комментарий исходника

```
Queries the trait stack for the presence of a trait that implements the specified interface.
The search begins at the top of the stack.
Returns true on success, false otherwise.
```

<a id="sym-344997"></a>

## UE::UAF::FTraitStackBinding::HasInterfaceSuper

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 113 · prototype

```
bool UE::UAF::FTraitStackBinding::HasInterfaceSuper(const FTraitBinding & Binding) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345006)

Комментарий исходника

```
Queries the trait stack for the presence of a trait lower on the stack that implements the specified interface.
Returns true on success, false otherwise.
```

<a id="sym-344998"></a>

## UE::UAF::FTraitStackBinding::FTraitStackBinding

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 118 · prototype

```
UE_API UE::UAF::FTraitStackBinding::FTraitStackBinding(const FExecutionContext & InContext,const FWeakTraitPtr & TraitPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343855)

Комментарий исходника

```
Creates a trait stack binding with the stack that owns the specified trait pointer.
```

<a id="sym-344999"></a>

## UE::UAF::FTraitStackBinding::GetInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 120 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::GetInterfaceImpl(FTraitInterfaceUID InterfaceUID,FTraitBinding & OutBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343864)

<a id="sym-345000"></a>

## UE::UAF::FTraitStackBinding::GetInterfaceSuperImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 121 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::GetInterfaceSuperImpl(FTraitInterfaceUID InterfaceUID,const FTraitBinding & Binding,FTraitBinding & OutSuperBinding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343865)

