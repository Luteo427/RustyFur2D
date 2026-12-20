# Записи 1165001–1166000

[По модулям](README.md) · [Предыдущий том](symbols-1165.md) · [Следующий том](symbols-1167.md)

<a id="sym-1165001"></a>

## USequencePlayerLibrary::GetLoopAnimation

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 181 · function

```
bool USequencePlayerLibrary::GetLoopAnimation(const FSequencePlayerReference & SequencePlayer)
```

AST · строки 181–192

```
183 Объявляет — bool bLoopAnimation = false;
184 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("GetLoopAnimation"), [&bLoopAnimation](FAnimNode_SequencePlayer& InSequencePlayer) { bLoopAnimation = InSequencePlayer.IsLooping(); })
191 Возвращает bLoopAnimation
```

<a id="sym-1165002"></a>

## USequencePlayerLibrary::GetLoopAnimation::__anon6a0bfdf80b02

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 187 · function

```
USequencePlayerLibrary::GetLoopAnimation::__anon6a0bfdf80b02(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [&bLoopAnimation]
188 Записывает в bLoopAnimation значение InSequencePlayer.IsLooping()
```

<a id="sym-1165003"></a>

## USequencePlayerLibrary::ComputePlayRateFromDuration

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 194 · function

```
float USequencePlayerLibrary::ComputePlayRateFromDuration(const FSequencePlayerReference & SequencePlayer,float Duration)
```

AST · строки 194–210

```
196 Объявляет — float PlayRate = 1.f;
197 Если (Duration > 0.f)
199   Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("GetPlayRate"), [&PlayRate, Duration](const FAnimNode_SequencePlayer& InSequencePlayer) { if (const UAnimSequenceBase* Sequence = InSequencePlayer.GetSequence()) { PlayRate = Sequence->GetPlayLength() / Duration; } })
209 Возвращает PlayRate
```

<a id="sym-1165004"></a>

## USequencePlayerLibrary::ComputePlayRateFromDuration::__anon6a0bfdf80c02

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 202 · function

```
USequencePlayerLibrary::ComputePlayRateFromDuration::__anon6a0bfdf80c02(const FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — [&PlayRate, Duration]
203 Если (const UAnimSequenceBase* Sequence = InSequencePlayer.GetSequence())
205   Записывает в PlayRate значение Sequence->GetPlayLength() / Duration
```

<a id="sym-1165005"></a>

## USequencerAnimationSupport::USequencerAnimationSupport

Source/Runtime/AnimGraphRuntime/Private/SequencerAnimationSupport.cpp, строка 7 · function

```
USequencerAnimationSupport::USequencerAnimationSupport(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1165006"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AnimGraphRuntime/Private/SkeletalControlLibrary.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSkeletalControlLibrary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1165007"></a>

## USkeletalControlLibrary::ConvertToSkeletalControl

Source/Runtime/AnimGraphRuntime/Private/SkeletalControlLibrary.cpp, строка 11 · function

```
FSkeletalControlReference USkeletalControlLibrary::ConvertToSkeletalControl(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 11–14

```
13 Возвращает FAnimNodeReference::ConvertToType<FSkeletalControlReference>(Node, Result)
```

<a id="sym-1165008"></a>

## USkeletalControlLibrary::SetAlpha

Source/Runtime/AnimGraphRuntime/Private/SkeletalControlLibrary.cpp, строка 16 · function

```
FSkeletalControlReference USkeletalControlLibrary::SetAlpha(const FSkeletalControlReference & SkeletalControl,float Alpha)
```

AST · строки 16–26

```
18 Вызывает SkeletalControl.CallAnimNodeFunction<FAnimNode_SkeletalControlBase>( TEXT("SetAlpha"), [Alpha](FAnimNode_SkeletalControlBase& InSkeletalControl) { InSkeletalControl.SetAlpha(Alpha); })
25 Возвращает SkeletalControl
```

<a id="sym-1165009"></a>

## USkeletalControlLibrary::SetAlpha::__anon9f2e48880102

Source/Runtime/AnimGraphRuntime/Private/SkeletalControlLibrary.cpp, строка 21 · function

```
USkeletalControlLibrary::SetAlpha::__anon9f2e48880102(FAnimNode_SkeletalControlBase& InSkeletalControl)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [Alpha]
22 Вызывает InSkeletalControl.SetAlpha(Alpha)
```

<a id="sym-1165010"></a>

## USkeletalControlLibrary::GetAlpha

Source/Runtime/AnimGraphRuntime/Private/SkeletalControlLibrary.cpp, строка 28 · function

```
float USkeletalControlLibrary::GetAlpha(const FSkeletalControlReference & SkeletalControl)
```

AST · строки 28–40

```
30 Объявляет — float Alpha = 0.0f;
32 Вызывает SkeletalControl.CallAnimNodeFunction<FAnimNode_SkeletalControlBase>( TEXT("GetAlpha"), [&Alpha](FAnimNode_SkeletalControlBase& InSkeletalControl) { Alpha = InSkeletalControl.GetAlpha(); })
39 Возвращает Alpha
```

<a id="sym-1165011"></a>

## USkeletalControlLibrary::GetAlpha::__anon9f2e48880202

Source/Runtime/AnimGraphRuntime/Private/SkeletalControlLibrary.cpp, строка 35 · function

```
USkeletalControlLibrary::GetAlpha::__anon9f2e48880202(FAnimNode_SkeletalControlBase& InSkeletalControl)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [&Alpha]
36 Записывает в Alpha значение InSkeletalControl.GetAlpha()
```

<a id="sym-1165012"></a>

## FAnimCustomInstanceHelper::BindToSkeletalMeshComponent

Source/Runtime/AnimGraphRuntime/Public/AnimCustomInstanceHelper.h, строка 44 · function

```
InstanceClassType * FAnimCustomInstanceHelper::BindToSkeletalMeshComponent(USkeletalMeshComponent * InSkeletalMeshComponent,bool & bOutWasCreated)
```

AST · строки 44–187

```
46 Записывает в bOutWasCreated значение false
49 Записывает в InSkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
50 Ветка препроцессора — #if WITH_EDITOR
51   Вызывает InSkeletalMeshComponent->SetUpdateAnimationInEditor(true)
52   Вызывает InSkeletalMeshComponent->SetUpdateClothInEditor(true)
54 Объявляет — TArray<USceneComponent*> ChildComponents;
55 Вызывает InSkeletalMeshComponent->GetChildrenComponents(true, ChildComponents)
56 Перебор — for (USceneComponent* ChildComponent : ChildComponents)
58   Объявляет — USkeletalMeshComponent* ChildSkelMeshComp = Cast<USkeletalMeshComponent>(ChildComponent);
59   Если (ChildSkelMeshComp)
61     Записывает в ChildSkelMeshComp->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
62     Ветка препроцессора — #if WITH_EDITOR
63       Вызывает ChildSkelMeshComp->SetUpdateAnimationInEditor(true)
64       Вызывает ChildSkelMeshComp->SetUpdateClothInEditor(true)
71 Объявляет — const bool bShouldCreateCustomInstance = ShouldCreateCustomInstancePlayer(InSkeletalMeshComponent);
72 Объявляет — UAnimInstance* CurrentAnimInstance = InSkeletalMeshComponent->AnimScriptInstance;
74 Объявляет — ISequencerAnimationSupport* CurrentSequencerInterface = Cast<ISequencerAnimationSupport>(CurrentAnimInstance);
75 Объявляет — const bool bCurrentlySequencerInterface = CurrentSequencerInterface != nullptr;
76 Объявляет — const bool bCreateSequencerInterface = InstanceClassType::StaticClass()->ImplementsInterface(USequencerAnimationSupport::StaticClass());
77 Объявляет — bool bSupportDifferentSourceAnimInstance = false;
79 Если (bCreateSequencerInterface)
81   Объявляет — InstanceClassType* DefaultObject = InstanceClassType::StaticClass()->template GetDefaultObject<InstanceClassType>();
82   Объявляет — ISequencerAnimationSupport* SequencerSupporter = Cast<ISequencerAnimationSupport>(DefaultObject);
83   Записывает в bSupportDifferentSourceAnimInstance значение SequencerSupporter && SequencerSupporter->DoesSupportDifferentSourceAnimInstance()
87 Если (bShouldCreateCustomInstance && !bCurrentlySequencerInterface)
91   Если (InSkeletalMeshComponent->GetAnimationMode() != EAnimationMode::AnimationCustomMode)
93     Вызывает InSkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationCustomMode)
96   Если (Cast<InstanceClassType>(InSkeletalMeshComponent->AnimScriptInstance) == nullptr || !InSkeletalMeshComponent->AnimScriptInstance->GetClass()->IsChildOf(InstanceClassType::StaticClass()))
99     Объявляет — InstanceClassType* SequencerInstance = NewObject<InstanceClassType>(InSkeletalMeshComponent, InstanceClassType::StaticClass());
100     Записывает в InSkeletalMeshComponent->AnimScriptInstance значение SequencerInstance
101     Вызывает InSkeletalMeshComponent->AnimScriptInstance->InitializeAnimation()
102     Записывает в bOutWasCreated значение true
103     Возвращает SequencerInstance
106   Иначе
106     Если (InSkeletalMeshComponent->AnimScriptInstance->GetClass()->IsChildOf(InstanceClassType::StaticClass()))
108       Возвращает Cast<InstanceClassType>(InSkeletalMeshComponent->AnimScriptInstance)
111 Иначе
114   Если (CurrentAnimInstance->GetClass()->IsChildOf(InstanceClassType::StaticClass()))
116     Возвращает Cast<InstanceClassType>(InSkeletalMeshComponent->AnimScriptInstance)
119   Иначе
119     Если (bCurrentlySequencerInterface)
122       Объявляет — UAnimInstance* CurSourceInstance = CurrentSequencerInterface->GetSourceAnimInstance();
124       Если (CurSourceInstance == nullptr)
127         Если (CurrentSequencerInterface->DoesSupportDifferentSourceAnimInstance())
130           Объявляет — InstanceClassType* NewSequencerInstance = NewObject<InstanceClassType>(InSkeletalMeshComponent, InstanceClassType::StaticClass());
132           Вызывает NewSequencerInstance->InitializeAnimation()
133           Вызывает CurrentSequencerInterface->SetSourceAnimInstance(NewSequencerInstance)
134           Записывает в bOutWasCreated значение true
135           Возвращает NewSequencerInstance
137         Иначе
139           Вызывает UE_LOGF(LogAnimation, Warning, "Currently Sequencer doesn't support Source Instance. They're not compatible to work together.")
143       Иначе
143         Если (CurSourceInstance->GetClass()->IsChildOf(InstanceClassType::StaticClass()))
147           Возвращает Cast<InstanceClassType>(CurSourceInstance)
151         Иначе
151           Если (bCreateSequencerInterface && bSupportDifferentSourceAnimInstance && !CurrentSequencerInterface->DoesSupportDifferentSourceAnimInstance())
153             Объявляет — InstanceClassType* NewInstance = NewObject<InstanceClassType>(InSkeletalMeshComponent, InstanceClassType::StaticClass());
154             Объявляет — ISequencerAnimationSupport* NewSequencerInterface = Cast<ISequencerAnimationSupport>(NewInstance);
155             Вызывает check(NewSequencerInterface)
156             Если (NewSequencerInterface->DoesSupportDifferentSourceAnimInstance())
158               Записывает в InSkeletalMeshComponent->AnimScriptInstance значение NewInstance
159               Вызывает ensureAlways(NewInstance != CurSourceInstance)
160               Вызывает NewSequencerInterface->SetSourceAnimInstance(CurSourceInstance)
162               Вызывает InSkeletalMeshComponent->AnimScriptInstance->InitializeAnimation()
163               Записывает в bOutWasCreated значение true
164               Возвращает Cast<InstanceClassType>(InSkeletalMeshComponent->AnimScriptInstance)
169     Иначе
169       Если (bCreateSequencerInterface && bSupportDifferentSourceAnimInstance)
171         Объявляет — InstanceClassType* NewInstance = NewObject<InstanceClassType>(InSkeletalMeshComponent, InstanceClassType::StaticClass());
172         Объявляет — ISequencerAnimationSupport* NewSequencerInterface = Cast<ISequencerAnimationSupport>(NewInstance);
173         Вызывает check(NewSequencerInterface)
174         Если (NewSequencerInterface->DoesSupportDifferentSourceAnimInstance())
176           Записывает в InSkeletalMeshComponent->AnimScriptInstance значение NewInstance
177           Вызывает NewSequencerInterface->SetSourceAnimInstance(CurrentAnimInstance)
179           Вызывает InSkeletalMeshComponent->AnimScriptInstance->InitializeAnimation()
180           Записывает в bOutWasCreated значение true
181           Возвращает Cast<InstanceClassType>(InSkeletalMeshComponent->AnimScriptInstance)
186 Возвращает nullptr
```

<a id="sym-1165013"></a>

## FAnimCustomInstanceHelper::UnbindFromSkeletalMeshComponent

Source/Runtime/AnimGraphRuntime/Public/AnimCustomInstanceHelper.h, строка 191 · function

```
void FAnimCustomInstanceHelper::UnbindFromSkeletalMeshComponent(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 191–287

```
193 Ветка препроцессора — #if WITH_EDITOR
194   Вызывает InSkeletalMeshComponent->SetUpdateAnimationInEditor(false)
195   Вызывает InSkeletalMeshComponent->SetUpdateClothInEditor(false)
198 Если (InSkeletalMeshComponent->GetAnimationMode() == EAnimationMode::Type::AnimationCustomMode)
200   Объявляет — UAnimInstance* AnimInstance = InSkeletalMeshComponent->GetAnimInstance();
202   Объявляет — InstanceClassType* SequencerInstance = Cast<InstanceClassType>(AnimInstance);
203   Если (SequencerInstance)
205     Объявляет — bool bClearAnimScriptInstance = true;
207     Если (ISequencerAnimationSupport* SequencerInterface = Cast<ISequencerAnimationSupport>(AnimInstance))
209       Если (SequencerInterface->DoesSupportDifferentSourceAnimInstance())
211         Объявляет — UAnimInstance* SourceAnimInstance = SequencerInterface->GetSourceAnimInstance();
213         Если (SourceAnimInstance)
216           Вызывает SequencerInterface->SetSourceAnimInstance(nullptr)
217           Записывает в InSkeletalMeshComponent->AnimScriptInstance значение SourceAnimInstance
218           Записывает в bClearAnimScriptInstance значение false
223     Если (bClearAnimScriptInstance)
225       Вызывает InSkeletalMeshComponent->ClearAnimScriptInstance()
228   Иначе
230     Объявляет — ISequencerAnimationSupport* SequencerInterface = Cast<ISequencerAnimationSupport>(AnimInstance);
231     Если (SequencerInterface && SequencerInterface->DoesSupportDifferentSourceAnimInstance())
233       Объявляет — UAnimInstance* SourceInstance = SequencerInterface->GetSourceAnimInstance();
234       Записывает в SequencerInstance значение Cast<InstanceClassType>(SourceInstance)
236       Если (SequencerInstance)
238         Вызывает SequencerInterface->SetSourceAnimInstance(nullptr)
241       Иначе
241         Если (SourceInstance)
243           Вызывает SequencerInterface->SetSourceAnimInstance(nullptr)
244           Записывает в InSkeletalMeshComponent->AnimScriptInstance значение SourceInstance
249 Иначе
249   Если (InSkeletalMeshComponent->GetAnimationMode() == EAnimationMode::Type::AnimationBlueprint)
251     Объявляет — UAnimInstance* AnimInstance = InSkeletalMeshComponent->GetAnimInstance();
252     Объявляет — ISequencerAnimationSupport* SequencerInterface = Cast<ISequencerAnimationSupport>(AnimInstance);
253     Если (SequencerInterface && SequencerInterface->DoesSupportDifferentSourceAnimInstance())
255       Объявляет — UAnimInstance* SourceInstance = SequencerInterface->GetSourceAnimInstance();
256       Если (SourceInstance)
258         Вызывает SequencerInterface->SetSourceAnimInstance(nullptr)
259         Записывает в InSkeletalMeshComponent->AnimScriptInstance значение SourceInstance
260         Записывает в AnimInstance значение SourceInstance
264     Если (AnimInstance)
266       Объявляет — const TArray<UAnimInstance*>& LinkedInstances = const_cast<const USkeletalMeshComponent*>(InSkeletalMeshComponent)->GetLinkedAnimInstances();
267       Перебор — for (UAnimInstance* LinkedInstance : LinkedInstances)
270         Вызывает LinkedInstance->UpdateAnimation(0.0f, false, UAnimInstance::EUpdateAnimationFlag::ForceParallelUpdate)
273       Вызывает AnimInstance->UpdateAnimation(0.0f, false)
277     Вызывает InSkeletalMeshComponent->RefreshBoneTransforms()
278     Вызывает InSkeletalMeshComponent->RefreshFollowerComponents()
279     Вызывает InSkeletalMeshComponent->UpdateComponentToWorld()
283 Если (InSkeletalMeshComponent->GetWorld() != nullptr && InSkeletalMeshComponent->GetWorld()->IsGameWorld() == false)
285   Вызывает InSkeletalMeshComponent->ClearMotionVector()
```

<a id="sym-1165014"></a>

## FAnimCustomInstanceHelper::ShouldCreateCustomInstancePlayer

Source/Runtime/AnimGraphRuntime/Public/AnimCustomInstanceHelper.h, строка 291 · prototype

```
bool FAnimCustomInstanceHelper::ShouldCreateCustomInstancePlayer(const USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164118)

Комментарий исходника

```
Helper function for BindToSkeletalMeshComponent
```

<a id="sym-1165015"></a>

## UAnimExecutionContextLibrary::Prototype_ThreadSafeAnimNodeCall

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 23 · function

```
void UAnimExecutionContextLibrary::Prototype_ThreadSafeAnimNodeCall(const FAnimExecutionContext & Context,const FAnimNodeReference & Node)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1165016"></a>

## UAnimExecutionContextLibrary::Prototype_ThreadSafeAnimUpdateCall

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 27 · function

```
void UAnimExecutionContextLibrary::Prototype_ThreadSafeAnimUpdateCall(const FAnimUpdateContext & Context,const FAnimNodeReference & Node)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1165017"></a>

## UAnimExecutionContextLibrary::GetAnimInstance

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 32 · prototype

```
UAnimInstance * UAnimExecutionContextLibrary::GetAnimInstance(const FAnimExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164119)

Комментарий исходника

```
Get the anim instance that hosts this context
```

<a id="sym-1165018"></a>

## UAnimExecutionContextLibrary::GetAnimNodeReference

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 36 · prototype

```
FAnimNodeReference UAnimExecutionContextLibrary::GetAnimNodeReference(UAnimInstance * Instance,int32 Index)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164120)

Комментарий исходника

```
Internal compiler use only - Get a reference to an anim node by index
```

<a id="sym-1165019"></a>

## UAnimExecutionContextLibrary::ConvertToInitializationContext

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 40 · prototype

```
FAnimInitializationContext UAnimExecutionContextLibrary::ConvertToInitializationContext(const FAnimExecutionContext & Context,EAnimExecutionContextConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164121)

Комментарий исходника

```
Convert to an initialization context
```

<a id="sym-1165020"></a>

## UAnimExecutionContextLibrary::ConvertToUpdateContext

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 44 · prototype

```
FAnimUpdateContext UAnimExecutionContextLibrary::ConvertToUpdateContext(const FAnimExecutionContext & Context,EAnimExecutionContextConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164122)

Комментарий исходника

```
Convert to an update context
```

<a id="sym-1165021"></a>

## UAnimExecutionContextLibrary::GetDeltaTime

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 48 · prototype

```
float UAnimExecutionContextLibrary::GetDeltaTime(const FAnimUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164123)

Комментарий исходника

```
Get the current delta time in seconds
```

<a id="sym-1165022"></a>

## UAnimExecutionContextLibrary::GetCurrentWeight

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 52 · prototype

```
float UAnimExecutionContextLibrary::GetCurrentWeight(const FAnimUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164124)

Комментарий исходника

```
Get the current weight of this branch of the graph
```

<a id="sym-1165023"></a>

## UAnimExecutionContextLibrary::IsActive

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 56 · prototype

```
bool UAnimExecutionContextLibrary::IsActive(const FAnimExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164125)

Комментарий исходника

```
Get whether this branch of the graph is active (i.e. NOT blending out).
```

<a id="sym-1165024"></a>

## UAnimExecutionContextLibrary::ConvertToPoseContext

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 60 · prototype

```
FAnimPoseContext UAnimExecutionContextLibrary::ConvertToPoseContext(const FAnimExecutionContext & Context,EAnimExecutionContextConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164126)

Комментарий исходника

```
Convert to a pose context
```

<a id="sym-1165025"></a>

## UAnimExecutionContextLibrary::ConvertToComponentSpacePoseContext

Source/Runtime/AnimGraphRuntime/Public/AnimExecutionContextLibrary.h, строка 64 · prototype

```
FAnimComponentSpacePoseContext UAnimExecutionContextLibrary::ConvertToComponentSpacePoseContext(const FAnimExecutionContext & Context,EAnimExecutionContextConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164127)

Комментарий исходника

```
Convert to a component space pose context
```

<a id="sym-1165026"></a>

## FAnimGraphRuntimeTrace::OutputBlendSpacePlayer

Source/Runtime/AnimGraphRuntime/Public/AnimGraphRuntimeTrace.h, строка 19 · prototype

```
void FAnimGraphRuntimeTrace::OutputBlendSpacePlayer(const FAnimationBaseContext & InContext,const FAnimNode_BlendSpacePlayerBase & InNode)
```

Комментарий исходника

```
Helper function to output debug info for blendspace player nodes
```

<a id="sym-1165027"></a>

## FAnimGraphRuntimeTrace::OutputBlendSpace

Source/Runtime/AnimGraphRuntime/Public/AnimGraphRuntimeTrace.h, строка 22 · prototype

```
void FAnimGraphRuntimeTrace::OutputBlendSpace(const FAnimationBaseContext & InContext,const FAnimNode_BlendSpaceGraphBase & InNode)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164135)

Комментарий исходника

```
Helper function to output debug info for blendspace nodes
```

<a id="sym-1165028"></a>

## FAnimGraphRuntimeTrace::OutputBlendSpacePlayerValues

Source/Runtime/AnimGraphRuntime/Public/AnimGraphRuntimeTrace.h, строка 30 · prototype

```
void FAnimGraphRuntimeTrace::OutputBlendSpacePlayerValues(const FAnimationBaseContext & InContext,int32 InNodeId,const UBlendSpace * InBlendSpace,FVector InPosition,FVector InFilteredPosition)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164134)

Комментарий исходника

```
Helper function to output blend space player debug info from a custom node that does not
inherit from FAnimNode_BlendSpacePlayerBase or FAnimNode_BlendSpaceGraphBase.
Uses a caller-supplied node ID so it works correctly when called from Evaluate_AnyThread
where the context's current node ID may not be set.
```

<a id="sym-1165029"></a>

## FAnimNode_AimOffsetLookAt::FAnimNode_AimOffsetLookAt

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 75 · prototype

```
FAnimNode_AimOffsetLookAt::FAnimNode_AimOffsetLookAt()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164144)

<a id="sym-1165030"></a>

## FAnimNode_AimOffsetLookAt::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 78 · prototype

```
void FAnimNode_AimOffsetLookAt::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164137)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165031"></a>

## FAnimNode_AimOffsetLookAt::NeedsOnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 79 · function

```
bool FAnimNode_AimOffsetLookAt::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-1165032"></a>

## FAnimNode_AimOffsetLookAt::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 80 · prototype

```
void FAnimNode_AimOffsetLookAt::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164136)

<a id="sym-1165033"></a>

## FAnimNode_AimOffsetLookAt::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 81 · prototype

```
void FAnimNode_AimOffsetLookAt::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164139)

<a id="sym-1165034"></a>

## FAnimNode_AimOffsetLookAt::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 82 · prototype

```
void FAnimNode_AimOffsetLookAt::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164138)

<a id="sym-1165035"></a>

## FAnimNode_AimOffsetLookAt::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 83 · prototype

```
void FAnimNode_AimOffsetLookAt::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164140)

<a id="sym-1165036"></a>

## FAnimNode_AimOffsetLookAt::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 84 · prototype

```
void FAnimNode_AimOffsetLookAt::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164142)

<a id="sym-1165037"></a>

## FAnimNode_AimOffsetLookAt::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 85 · function

```
int32 FAnimNode_AimOffsetLookAt::GetLODThreshold() const
```

AST · строки 85–85

```
85 Возвращает LODThreshold
```

<a id="sym-1165038"></a>

## FAnimNode_AimOffsetLookAt::GetPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 89 · prototype

```
FVector FAnimNode_AimOffsetLookAt::GetPosition() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164143)

Комментарий исходника

```
FAnimNode_BlendSpacePlayer interface
```

<a id="sym-1165039"></a>

## FAnimNode_AimOffsetLookAt::UpdateFromLookAtTarget

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_AimOffsetLookAt.h, строка 91 · prototype

```
void FAnimNode_AimOffsetLookAt::UpdateFromLookAtTarget(FPoseContext & LocalPoseContext)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164141)

<a id="sym-1165040"></a>

## FAnimNode_ApplyAdditive::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ApplyAdditive.h, строка 14 · prototype

```
FAnimNode_ApplyAdditive::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165041"></a>

## FAnimNode_ApplyAdditive::FAnimNode_ApplyAdditive

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ApplyAdditive.h, строка 55 · prototype

```
FAnimNode_ApplyAdditive::FAnimNode_ApplyAdditive()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164149)

<a id="sym-1165042"></a>

## FAnimNode_ApplyAdditive::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ApplyAdditive.h, строка 58 · prototype

```
void FAnimNode_ApplyAdditive::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164145)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165043"></a>

## FAnimNode_ApplyAdditive::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ApplyAdditive.h, строка 59 · prototype

```
void FAnimNode_ApplyAdditive::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164146)

<a id="sym-1165044"></a>

## FAnimNode_ApplyAdditive::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ApplyAdditive.h, строка 60 · prototype

```
void FAnimNode_ApplyAdditive::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164147)

<a id="sym-1165045"></a>

## FAnimNode_ApplyAdditive::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ApplyAdditive.h, строка 61 · prototype

```
void FAnimNode_ApplyAdditive::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164148)

<a id="sym-1165046"></a>

## FAnimNode_ApplyAdditive::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ApplyAdditive.h, строка 62 · prototype

```
void FAnimNode_ApplyAdditive::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164150)

<a id="sym-1165047"></a>

## FAnimNode_ApplyAdditive::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ApplyAdditive.h, строка 63 · function

```
int32 FAnimNode_ApplyAdditive::GetLODThreshold() const
```

AST · строки 63–63

```
63 Возвращает LODThreshold
```

<a id="sym-1165048"></a>

## FBlendBoneByChannelEntry::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendBoneByChannel.h, строка 15 · prototype

```
FBlendBoneByChannelEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165049"></a>

## FBlendBoneByChannelEntry::FBlendBoneByChannelEntry

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendBoneByChannel.h, строка 37 · function

```
FBlendBoneByChannelEntry::FBlendBoneByChannelEntry()
```

AST · строки 37–42

```
38 Инициализирует — : bBlendTranslation(true) , bBlendRotation(true) , bBlendScale(true)
41 Пустое тело функции.
```

<a id="sym-1165050"></a>

## FAnimNode_BlendBoneByChannel::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendBoneByChannel.h, строка 48 · prototype

```
FAnimNode_BlendBoneByChannel::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165051"></a>

## FAnimNode_BlendBoneByChannel::FAnimNode_BlendBoneByChannel

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendBoneByChannel.h, строка 85 · function

```
FAnimNode_BlendBoneByChannel::FAnimNode_BlendBoneByChannel()
```

AST · строки 85–91

```
86 Инициализирует — : Alpha(0.0f) , InternalBlendAlpha(0.0f) , TransformsSpace(EBoneControlSpace::BCS_BoneSpace) , bBIsRelevant(false)
90 Пустое тело функции.
```

<a id="sym-1165052"></a>

## FAnimNode_BlendBoneByChannel::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendBoneByChannel.h, строка 94 · prototype

```
void FAnimNode_BlendBoneByChannel::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164151)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165053"></a>

## FAnimNode_BlendBoneByChannel::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendBoneByChannel.h, строка 95 · prototype

```
void FAnimNode_BlendBoneByChannel::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164152)

<a id="sym-1165054"></a>

## FAnimNode_BlendBoneByChannel::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendBoneByChannel.h, строка 96 · prototype

```
void FAnimNode_BlendBoneByChannel::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164153)

<a id="sym-1165055"></a>

## FAnimNode_BlendBoneByChannel::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendBoneByChannel.h, строка 97 · prototype

```
void FAnimNode_BlendBoneByChannel::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164154)

<a id="sym-1165056"></a>

## FAnimNode_BlendBoneByChannel::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendBoneByChannel.h, строка 98 · prototype

```
void FAnimNode_BlendBoneByChannel::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164155)

<a id="sym-1165057"></a>

## FAnimNode_BlendListBase::FAnimNode_BlendListBase

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 97 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimNode_BlendListBase::FAnimNode_BlendListBase()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165058"></a>

## FAnimNode_BlendListBase::~FAnimNode_BlendListBase

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 98 · prototype

```
FAnimNode_BlendListBase::~FAnimNode_BlendListBase()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165059"></a>

## FAnimNode_BlendListBase::FAnimNode_BlendListBase

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 99 · prototype

```
FAnimNode_BlendListBase::FAnimNode_BlendListBase(const FAnimNode_BlendListBase &)
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165060"></a>

## FAnimNode_BlendListBase::FAnimNode_BlendListBase

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 100 · prototype

```
FAnimNode_BlendListBase::FAnimNode_BlendListBase(FAnimNode_BlendListBase &&)
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165061"></a>

## FAnimNode_BlendListBase::operator =

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 101 · prototype

```
FAnimNode_BlendListBase & FAnimNode_BlendListBase::operator =(const FAnimNode_BlendListBase &)
```

Явное объявление · строки 101–101

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1165062"></a>

## FAnimNode_BlendListBase::operator =

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 102 · prototype

```
FAnimNode_BlendListBase & FAnimNode_BlendListBase::operator =(FAnimNode_BlendListBase &&)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1165063"></a>

## FAnimNode_BlendListBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 107 · prototype

```
void FAnimNode_BlendListBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164156)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165064"></a>

## FAnimNode_BlendListBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 108 · prototype

```
void FAnimNode_BlendListBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164160)

<a id="sym-1165065"></a>

## FAnimNode_BlendListBase::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 109 · prototype

```
void FAnimNode_BlendListBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164161)

<a id="sym-1165066"></a>

## FAnimNode_BlendListBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 110 · prototype

```
void FAnimNode_BlendListBase::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164162)

<a id="sym-1165067"></a>

## FAnimNode_BlendListBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 111 · prototype

```
void FAnimNode_BlendListBase::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164163)

<a id="sym-1165068"></a>

## FAnimNode_BlendListBase::AddPose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 115 · function

```
void FAnimNode_BlendListBase::AddPose()
```

AST · строки 115–119

```
117 Вызывает BlendTime.Add(0.1f)
118 Вызывает BlendPose.AddDefaulted()
```

<a id="sym-1165069"></a>

## FAnimNode_BlendListBase::RemovePose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 121 · function

```
void FAnimNode_BlendListBase::RemovePose(int32 PoseIndex)
```

AST · строки 121–125

```
123 Вызывает BlendTime.RemoveAt(PoseIndex)
124 Вызывает BlendPose.RemoveAt(PoseIndex)
```

<a id="sym-1165070"></a>

## FAnimNode_BlendListBase::GetBlendTimes

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 130 · prototype

```
const TArray<float> & FAnimNode_BlendListBase::GetBlendTimes() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164164)

Комментарий исходника

```
Get the array of blend times to apply to our input poses
```

<a id="sym-1165071"></a>

## FAnimNode_BlendListBase::GetTransitionType

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 133 · prototype

```
EBlendListTransitionType FAnimNode_BlendListBase::GetTransitionType() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164165)

Комментарий исходника

```
Get the type of transition that this blend list will make
```

<a id="sym-1165072"></a>

## FAnimNode_BlendListBase::GetBlendType

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 136 · prototype

```
EAlphaBlendOption FAnimNode_BlendListBase::GetBlendType() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164166)

Комментарий исходника

```
Get the blend type we will use when blending
```

<a id="sym-1165073"></a>

## FAnimNode_BlendListBase::GetChildUpdateMode

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 139 · prototype

```
EBlendListChildUpdateMode FAnimNode_BlendListBase::GetChildUpdateMode() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164167)

Комментарий исходника

```
Get the child update mode.
```

<a id="sym-1165074"></a>

## FAnimNode_BlendListBase::GetCustomBlendCurve

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 142 · prototype

```
UCurveFloat * FAnimNode_BlendListBase::GetCustomBlendCurve() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164168)

Комментарий исходника

```
Get the custom blend curve to apply when blending, if any
```

<a id="sym-1165075"></a>

## FAnimNode_BlendListBase::GetBlendProfile

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 146 · prototype

```
UBlendProfile * FAnimNode_BlendListBase::GetBlendProfile() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164169)

Комментарий исходника

```
Get the blend profile to use when blending, if any
Note that its possible for the blend profile to change based on the active child
```

<a id="sym-1165076"></a>

## FAnimNode_BlendListBase::GetActiveChildIndex

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 149 · function

```
int32 FAnimNode_BlendListBase::GetActiveChildIndex()
```

AST · строки 149–149

```
149 Возвращает 0
```

<a id="sym-1165077"></a>

## FAnimNode_BlendListBase::GetNodeName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 150 · function

```
FString FAnimNode_BlendListBase::GetNodeName(FNodeDebugData & DebugData)
```

Возвращает результат DebugData.GetNodeName с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает DebugData.GetNodeName(this)
```

<a id="sym-1165078"></a>

## FAnimNode_BlendListBase::Initialize

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 152 · prototype

```
void FAnimNode_BlendListBase::Initialize()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164157)

<a id="sym-1165079"></a>

## FAnimNode_BlendListBase::InitializePerBoneData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 153 · prototype

```
void FAnimNode_BlendListBase::InitializePerBoneData()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164159)

<a id="sym-1165080"></a>

## FAnimNode_BlendListBase::SetCurrentBlendProfile

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListBase.h, строка 154 · prototype

```
void FAnimNode_BlendListBase::SetCurrentBlendProfile(UBlendProfile * NewBlendProfile)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164158)

<a id="sym-1165081"></a>

## FAnimNode_BlendListByBool::FAnimNode_BlendListByBool

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByBool.h, строка 35 · prototype

```
FAnimNode_BlendListByBool::FAnimNode_BlendListByBool()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165082"></a>

## FAnimNode_BlendListByBool::GetActiveValue

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByBool.h, строка 38 · prototype

```
bool FAnimNode_BlendListByBool::GetActiveValue() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164171)

Комментарий исходника

```
Get which input should be connected to the output
```

<a id="sym-1165083"></a>

## FAnimNode_BlendListByBool::GetUseSeperateBlendProfiles

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByBool.h, строка 40 · prototype

```
bool FAnimNode_BlendListByBool::GetUseSeperateBlendProfiles() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164172)

<a id="sym-1165084"></a>

## FAnimNode_BlendListByBool::GetBlendProfileForFalse

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByBool.h, строка 42 · prototype

```
UBlendProfile * FAnimNode_BlendListByBool::GetBlendProfileForFalse() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164173)

<a id="sym-1165085"></a>

## FAnimNode_BlendListByBool::GetActiveChildIndex

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByBool.h, строка 45 · prototype

```
int32 FAnimNode_BlendListByBool::GetActiveChildIndex()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164170)

<a id="sym-1165086"></a>

## FAnimNode_BlendListByBool::GetNodeName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByBool.h, строка 46 · function

```
FString FAnimNode_BlendListByBool::GetNodeName(FNodeDebugData & DebugData)
```

Возвращает результат DebugData.GetNodeName с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает DebugData.GetNodeName(this)
```

<a id="sym-1165087"></a>

## FAnimNode_BlendListByBool::GetBlendProfile

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByBool.h, строка 48 · prototype

```
UBlendProfile * FAnimNode_BlendListByBool::GetBlendProfile() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164174)

<a id="sym-1165088"></a>

## FAnimNode_BlendListByEnum::FAnimNode_BlendListByEnum

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByEnum.h, строка 28 · prototype

```
FAnimNode_BlendListByEnum::FAnimNode_BlendListByEnum()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165089"></a>

## FAnimNode_BlendListByEnum::SetEnumToPoseIndex

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByEnum.h, строка 32 · prototype

```
void FAnimNode_BlendListByEnum::SetEnumToPoseIndex(const TArray<int32> & InEnumToPoseIndex)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164176)

Комментарий исходника

```
Set the mapping from enum value to BlendPose index. Called during compilation.
```

<a id="sym-1165090"></a>

## FAnimNode_BlendListByEnum::GetEnumToPoseIndex

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByEnum.h, строка 36 · prototype

```
const TArray<int32> & FAnimNode_BlendListByEnum::GetEnumToPoseIndex() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164177)

Комментарий исходника

```
Get the mapping from enum value to BlendPose index; there will be one entry per entry in the enum; entries out of range always map to pose index 0
```

<a id="sym-1165091"></a>

## FAnimNode_BlendListByEnum::GetActiveEnumValue

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByEnum.h, строка 39 · prototype

```
uint8 FAnimNode_BlendListByEnum::GetActiveEnumValue() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164178)

Комментарий исходника

```
Get the currently selected pose (as an enum value)
```

<a id="sym-1165092"></a>

## FAnimNode_BlendListByEnum::GetActiveChildIndex

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByEnum.h, строка 42 · prototype

```
int32 FAnimNode_BlendListByEnum::GetActiveChildIndex()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164175)

<a id="sym-1165093"></a>

## FAnimNode_BlendListByEnum::GetNodeName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByEnum.h, строка 43 · function

```
FString FAnimNode_BlendListByEnum::GetNodeName(FNodeDebugData & DebugData)
```

Возвращает результат DebugData.GetNodeName с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает DebugData.GetNodeName(this)
```

<a id="sym-1165094"></a>

## FAnimNode_BlendListByInt::FAnimNode_BlendListByInt

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByInt.h, строка 22 · prototype

```
FAnimNode_BlendListByInt::FAnimNode_BlendListByInt()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165095"></a>

## FAnimNode_BlendListByInt::GetActiveChildIndex

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByInt.h, строка 25 · prototype

```
int32 FAnimNode_BlendListByInt::GetActiveChildIndex()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164179)

Комментарий исходника

```
Get the currently active child index
```

<a id="sym-1165096"></a>

## FAnimNode_BlendListByInt::GetNodeName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendListByInt.h, строка 28 · function

```
FString FAnimNode_BlendListByInt::GetNodeName(FNodeDebugData & DebugData)
```

Возвращает результат DebugData.GetNodeName с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает DebugData.GetNodeName(this)
```

<a id="sym-1165097"></a>

## FAnimNode_BlendSpaceEvaluator::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceEvaluator.h, строка 18 · prototype

```
FAnimNode_BlendSpaceEvaluator::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165098"></a>

## FAnimNode_BlendSpaceEvaluator::FAnimNode_BlendSpaceEvaluator

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceEvaluator.h, строка 40 · prototype

```
FAnimNode_BlendSpaceEvaluator::FAnimNode_BlendSpaceEvaluator()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164180)

<a id="sym-1165099"></a>

## FAnimNode_BlendSpaceEvaluator::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceEvaluator.h, строка 43 · prototype

```
void FAnimNode_BlendSpaceEvaluator::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164181)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165100"></a>

## FAnimNode_BlendSpaceEvaluator::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceEvaluator.h, строка 44 · prototype

```
void FAnimNode_BlendSpaceEvaluator::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164182)

<a id="sym-1165101"></a>

## FAnimNode_BlendSpaceEvaluator::GetPlayRate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceEvaluator.h, строка 48 · prototype

```
float FAnimNode_BlendSpaceEvaluator::GetPlayRate() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164183)

Комментарий исходника

```
FAnimNode_BlendSpacePlayer interface
```

<a id="sym-1165102"></a>

## FAnimNode_BlendSpaceEvaluator::ShouldTeleportToTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceEvaluator.h, строка 49 · function

```
bool FAnimNode_BlendSpaceEvaluator::ShouldTeleportToTime() const
```

AST · строки 49–49

```
49 Возвращает bTeleportToNormalizedTime
```

<a id="sym-1165103"></a>

## FAnimNode_BlendSpaceEvaluator::IsEvaluator

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceEvaluator.h, строка 50 · function

```
bool FAnimNode_BlendSpaceEvaluator::IsEvaluator() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1165104"></a>

## FAnimNode_BlendSpaceGraph::GetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraph.h, строка 16 · function

```
FName FAnimNode_BlendSpaceGraph::GetGroupName() const
```

AST · строки 16–16

```
16 Возвращает GroupName
```

<a id="sym-1165105"></a>

## FAnimNode_BlendSpaceGraphBase::GetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 22 · function

```
const UBlendSpace * FAnimNode_BlendSpaceGraphBase::GetBlendSpace() const
```

AST · строки 22–22

```
22 Возвращает BlendSpace
```

<a id="sym-1165106"></a>

## FAnimNode_BlendSpaceGraphBase::GetPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 25 · function

```
FVector FAnimNode_BlendSpaceGraphBase::GetPosition() const
```

Возвращает результат FVector с аргументами X, Y, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FVector(X, Y, 0)
```

<a id="sym-1165107"></a>

## FAnimNode_BlendSpaceGraphBase::GetFilteredPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 28 · function

```
FVector FAnimNode_BlendSpaceGraphBase::GetFilteredPosition() const
```

Возвращает результат BlendFilter.GetFilterLastOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает BlendFilter.GetFilterLastOutput()
```

<a id="sym-1165108"></a>

## FAnimNode_BlendSpaceGraphBase::SetPreviewPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 32 · prototype

```
void FAnimNode_BlendSpaceGraphBase::SetPreviewPosition(FVector InVector)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164190)

Комментарий исходника

```
Set the node to preview a supplied sample value
```

<a id="sym-1165109"></a>

## FAnimNode_BlendSpaceGraphBase::SnapToPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 36 · prototype

```
void FAnimNode_BlendSpaceGraphBase::SnapToPosition(const FVector & NewPosition)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164191)

Комментарий исходника

```
Forces the Position to the specified value
```

<a id="sym-1165110"></a>

## FAnimNode_BlendSpaceGraphBase::UpdateInternal

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 86 · prototype

```
void FAnimNode_BlendSpaceGraphBase::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164186)

Комментарий исходника

```
Internal update handler, skipping evaluation of exposed inputs
```

<a id="sym-1165111"></a>

## FAnimNode_BlendSpaceGraphBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 90 · prototype

```
void FAnimNode_BlendSpaceGraphBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164184)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165112"></a>

## FAnimNode_BlendSpaceGraphBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 91 · prototype

```
void FAnimNode_BlendSpaceGraphBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164185)

<a id="sym-1165113"></a>

## FAnimNode_BlendSpaceGraphBase::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 92 · prototype

```
void FAnimNode_BlendSpaceGraphBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164187)

<a id="sym-1165114"></a>

## FAnimNode_BlendSpaceGraphBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 93 · prototype

```
void FAnimNode_BlendSpaceGraphBase::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164188)

<a id="sym-1165115"></a>

## FAnimNode_BlendSpaceGraphBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpaceGraphBase.h, строка 94 · prototype

```
void FAnimNode_BlendSpaceGraphBase::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164189)

<a id="sym-1165116"></a>

## FAnimNode_BlendSpacePlayerBase::GetCurrentAssetTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 35 · prototype

```
float FAnimNode_BlendSpacePlayerBase::GetCurrentAssetTime() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164192)

Комментарий исходника

```
FAnimNode_AssetPlayerBase interface
```

<a id="sym-1165117"></a>

## FAnimNode_BlendSpacePlayerBase::GetCurrentAssetTimePlayRateAdjusted

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 36 · prototype

```
float FAnimNode_BlendSpacePlayerBase::GetCurrentAssetTimePlayRateAdjusted() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164193)

<a id="sym-1165118"></a>

## FAnimNode_BlendSpacePlayerBase::GetCurrentAssetLength

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 37 · prototype

```
float FAnimNode_BlendSpacePlayerBase::GetCurrentAssetLength() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164194)

<a id="sym-1165119"></a>

## FAnimNode_BlendSpacePlayerBase::GetAnimAsset

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 38 · prototype

```
UAnimationAsset * FAnimNode_BlendSpacePlayerBase::GetAnimAsset() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164203)

<a id="sym-1165120"></a>

## FAnimNode_BlendSpacePlayerBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 42 · prototype

```
void FAnimNode_BlendSpacePlayerBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164195)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165121"></a>

## FAnimNode_BlendSpacePlayerBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 43 · prototype

```
void FAnimNode_BlendSpacePlayerBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164196)

<a id="sym-1165122"></a>

## FAnimNode_BlendSpacePlayerBase::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 44 · prototype

```
void FAnimNode_BlendSpacePlayerBase::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164197)

<a id="sym-1165123"></a>

## FAnimNode_BlendSpacePlayerBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 45 · prototype

```
void FAnimNode_BlendSpacePlayerBase::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164199)

<a id="sym-1165124"></a>

## FAnimNode_BlendSpacePlayerBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 46 · prototype

```
void FAnimNode_BlendSpacePlayerBase::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164200)

<a id="sym-1165125"></a>

## FAnimNode_BlendSpacePlayerBase::GetTimeFromEnd

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 50 · prototype

```
float FAnimNode_BlendSpacePlayerBase::GetTimeFromEnd(float CurrentTime) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164201)

Комментарий исходника

```
Get the amount of time from the end
```

<a id="sym-1165126"></a>

## FAnimNode_BlendSpacePlayerBase::GetFilteredPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 53 · function

```
FVector FAnimNode_BlendSpacePlayerBase::GetFilteredPosition() const
```

Возвращает результат BlendFilter.GetFilterLastOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает BlendFilter.GetFilterLastOutput()
```

<a id="sym-1165127"></a>

## FAnimNode_BlendSpacePlayerBase::SnapToPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 56 · prototype

```
void FAnimNode_BlendSpacePlayerBase::SnapToPosition(const FVector & NewPosition)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164202)

Комментарий исходника

```
Forces the Position to the specified value
```

<a id="sym-1165128"></a>

## FAnimNode_BlendSpacePlayerBase::GetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 61 · prototype

```
UBlendSpace * FAnimNode_BlendSpacePlayerBase::GetBlendSpace() const
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165129"></a>

## FAnimNode_BlendSpacePlayerBase::GetPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 64 · prototype

```
FVector FAnimNode_BlendSpacePlayerBase::GetPosition() const
```

Явное объявление · строки 64–64

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165130"></a>

## FAnimNode_BlendSpacePlayerBase::GetStartPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 67 · prototype

```
float FAnimNode_BlendSpacePlayerBase::GetStartPosition() const
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165131"></a>

## FAnimNode_BlendSpacePlayerBase::GetPlayRate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 70 · prototype

```
float FAnimNode_BlendSpacePlayerBase::GetPlayRate() const
```

Явное объявление · строки 70–70

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165132"></a>

## FAnimNode_BlendSpacePlayerBase::ShouldResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 73 · prototype

```
bool FAnimNode_BlendSpacePlayerBase::ShouldResetPlayTimeWhenBlendSpaceChanges() const
```

Явное объявление · строки 73–73

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165133"></a>

## FAnimNode_BlendSpacePlayerBase::SetResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 76 · prototype

```
bool FAnimNode_BlendSpacePlayerBase::SetResetPlayTimeWhenBlendSpaceChanges(bool bReset)
```

Явное объявление · строки 76–76

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165134"></a>

## FAnimNode_BlendSpacePlayerBase::ShouldTeleportToTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 79 · function

```
bool FAnimNode_BlendSpacePlayerBase::ShouldTeleportToTime() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-1165135"></a>

## FAnimNode_BlendSpacePlayerBase::IsEvaluator

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 82 · function

```
bool FAnimNode_BlendSpacePlayerBase::IsEvaluator() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-1165136"></a>

## FAnimNode_BlendSpacePlayerBase::SetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 85 · prototype

```
bool FAnimNode_BlendSpacePlayerBase::SetBlendSpace(UBlendSpace * InBlendSpace)
```

Явное объявление · строки 85–85

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165137"></a>

## FAnimNode_BlendSpacePlayerBase::SetPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 88 · prototype

```
bool FAnimNode_BlendSpacePlayerBase::SetPosition(FVector InPosition)
```

Явное объявление · строки 88–88

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165138"></a>

## FAnimNode_BlendSpacePlayerBase::SetPlayRate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 91 · prototype

```
bool FAnimNode_BlendSpacePlayerBase::SetPlayRate(float InPlayRate)
```

Явное объявление · строки 91–91

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165139"></a>

## FAnimNode_BlendSpacePlayerBase::SetLoop

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 94 · prototype

```
bool FAnimNode_BlendSpacePlayerBase::SetLoop(bool bInLoop)
```

Явное объявление · строки 94–94

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1165140"></a>

## FAnimNode_BlendSpacePlayerBase::UpdateInternal

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 97 · prototype

```
void FAnimNode_BlendSpacePlayerBase::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164198)

<a id="sym-1165141"></a>

## FAnimNode_BlendSpacePlayerBase::Reinitialize

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 100 · prototype

```
void FAnimNode_BlendSpacePlayerBase::Reinitialize(bool bResetTime=true)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164205)

<a id="sym-1165142"></a>

## FAnimNode_BlendSpacePlayerBase::GetHighestWeightedSample

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 102 · prototype

```
const FBlendSampleData * FAnimNode_BlendSpacePlayerBase::GetHighestWeightedSample() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164204)

<a id="sym-1165143"></a>

## FAnimNode_BlendSpacePlayer::GetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 186 · prototype

```
FName FAnimNode_BlendSpacePlayer::GetGroupName() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164206)

Комментарий исходника

```
FAnimNode_AssetPlayerBase interface
```

<a id="sym-1165144"></a>

## FAnimNode_BlendSpacePlayer::GetGroupRole

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 187 · prototype

```
EAnimGroupRole::Type FAnimNode_BlendSpacePlayer::GetGroupRole() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164207)

<a id="sym-1165145"></a>

## FAnimNode_BlendSpacePlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 188 · prototype

```
bool FAnimNode_BlendSpacePlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164208)

<a id="sym-1165146"></a>

## FAnimNode_BlendSpacePlayer::GetGroupMethod

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 189 · prototype

```
EAnimSyncMethod FAnimNode_BlendSpacePlayer::GetGroupMethod() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164209)

<a id="sym-1165147"></a>

## FAnimNode_BlendSpacePlayer::GetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 190 · prototype

```
bool FAnimNode_BlendSpacePlayer::GetIgnoreForRelevancyTest() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164210)

<a id="sym-1165148"></a>

## FAnimNode_BlendSpacePlayer::IsLooping

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 191 · prototype

```
bool FAnimNode_BlendSpacePlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164222)

<a id="sym-1165149"></a>

## FAnimNode_BlendSpacePlayer::SetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 192 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetGroupName(FName InGroupName)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164211)

<a id="sym-1165150"></a>

## FAnimNode_BlendSpacePlayer::SetGroupRole

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 193 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetGroupRole(EAnimGroupRole::Type InRole)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164212)

<a id="sym-1165151"></a>

## FAnimNode_BlendSpacePlayer::SetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 194 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetOverridePositionWhenJoiningSyncGroupAsLeader(bool InOverridePositionWhenJoiningSyncGroupAsLeader)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164213)

<a id="sym-1165152"></a>

## FAnimNode_BlendSpacePlayer::SetGroupMethod

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 195 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetGroupMethod(EAnimSyncMethod InMethod)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164214)

<a id="sym-1165153"></a>

## FAnimNode_BlendSpacePlayer::SetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 196 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164215)

<a id="sym-1165154"></a>

## FAnimNode_BlendSpacePlayer::GetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 200 · prototype

```
UBlendSpace * FAnimNode_BlendSpacePlayer::GetBlendSpace() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164226)

Комментарий исходника

```
FAnimNode_BlendSpacePlayerBase interface
```

<a id="sym-1165155"></a>

## FAnimNode_BlendSpacePlayer::GetPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 201 · prototype

```
FVector FAnimNode_BlendSpacePlayer::GetPosition() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164218)

<a id="sym-1165156"></a>

## FAnimNode_BlendSpacePlayer::GetStartPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 202 · prototype

```
float FAnimNode_BlendSpacePlayer::GetStartPosition() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164225)

<a id="sym-1165157"></a>

## FAnimNode_BlendSpacePlayer::GetPlayRate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 203 · prototype

```
float FAnimNode_BlendSpacePlayer::GetPlayRate() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164220)

<a id="sym-1165158"></a>

## FAnimNode_BlendSpacePlayer::ShouldResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 204 · prototype

```
bool FAnimNode_BlendSpacePlayer::ShouldResetPlayTimeWhenBlendSpaceChanges() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164224)

<a id="sym-1165159"></a>

## FAnimNode_BlendSpacePlayer::SetResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 205 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetResetPlayTimeWhenBlendSpaceChanges(bool bReset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164216)

<a id="sym-1165160"></a>

## FAnimNode_BlendSpacePlayer::SetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 206 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetBlendSpace(UBlendSpace * InBlendSpace)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164217)

<a id="sym-1165161"></a>

## FAnimNode_BlendSpacePlayer::SetPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 207 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetPosition(FVector InPosition)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164219)

<a id="sym-1165162"></a>

## FAnimNode_BlendSpacePlayer::SetPlayRate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 208 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetPlayRate(float InPlayRate)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164221)

<a id="sym-1165163"></a>

## FAnimNode_BlendSpacePlayer::SetLoop

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 209 · prototype

```
bool FAnimNode_BlendSpacePlayer::SetLoop(bool bInLoop)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164223)

<a id="sym-1165164"></a>

## FAnimNode_BlendSpacePlayer_Standalone::GetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 277 · function

```
FName FAnimNode_BlendSpacePlayer_Standalone::GetGroupName() const
```

AST · строки 277–277

```
277 Возвращает GroupName
```

<a id="sym-1165165"></a>

## FAnimNode_BlendSpacePlayer_Standalone::GetGroupRole

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 278 · function

```
EAnimGroupRole::Type FAnimNode_BlendSpacePlayer_Standalone::GetGroupRole() const
```

AST · строки 278–278

```
278 Возвращает GroupRole
```

<a id="sym-1165166"></a>

## FAnimNode_BlendSpacePlayer_Standalone::GetGroupMethod

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 279 · function

```
EAnimSyncMethod FAnimNode_BlendSpacePlayer_Standalone::GetGroupMethod() const
```

AST · строки 279–279

```
279 Возвращает Method
```

<a id="sym-1165167"></a>

## FAnimNode_BlendSpacePlayer_Standalone::GetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 280 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::GetOverridePositionWhenJoiningSyncGroupAsLeader() const
```

AST · строки 280–280

```
280 Возвращает bOverridePositionWhenJoiningSyncGroupAsLeader
```

<a id="sym-1165168"></a>

## FAnimNode_BlendSpacePlayer_Standalone::GetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 281 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::GetIgnoreForRelevancyTest() const
```

AST · строки 281–281

```
281 Возвращает bIgnoreForRelevancyTest
```

<a id="sym-1165169"></a>

## FAnimNode_BlendSpacePlayer_Standalone::IsLooping

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 282 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::IsLooping() const
```

AST · строки 282–282

```
282 Возвращает bLoop
```

<a id="sym-1165170"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 283 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetGroupName(FName InGroupName)
```

AST · строки 283–283

```
283 Записывает в GroupName значение InGroupName
283 Возвращает true
```

<a id="sym-1165171"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetGroupRole

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 284 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetGroupRole(EAnimGroupRole::Type InRole)
```

AST · строки 284–284

```
284 Записывает в GroupRole значение InRole
284 Возвращает true
```

<a id="sym-1165172"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetGroupMethod

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 285 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetGroupMethod(EAnimSyncMethod InMethod)
```

AST · строки 285–285

```
285 Записывает в Method значение InMethod
285 Возвращает true
```

<a id="sym-1165173"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 286 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetOverridePositionWhenJoiningSyncGroupAsLeader(bool InOverridePositionWhenJoiningSyncGroupAsLeader)
```

AST · строки 286–286

```
286 Записывает в bOverridePositionWhenJoiningSyncGroupAsLeader значение InOverridePositionWhenJoiningSyncGroupAsLeader
286 Возвращает true
```

<a id="sym-1165174"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 287 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

AST · строки 287–287

```
287 Записывает в bIgnoreForRelevancyTest значение bInIgnoreForRelevancyTest
287 Возвращает true
```

<a id="sym-1165175"></a>

## FAnimNode_BlendSpacePlayer_Standalone::GetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 291 · function

```
UBlendSpace * FAnimNode_BlendSpacePlayer_Standalone::GetBlendSpace() const
```

AST · строки 291–291

```
291 Возвращает BlendSpace
```

<a id="sym-1165176"></a>

## FAnimNode_BlendSpacePlayer_Standalone::GetPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 292 · function

```
FVector FAnimNode_BlendSpacePlayer_Standalone::GetPosition() const
```

Возвращает результат FVector с аргументами X, Y, 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает FVector(X, Y, 0.0)
```

<a id="sym-1165177"></a>

## FAnimNode_BlendSpacePlayer_Standalone::GetStartPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 293 · function

```
float FAnimNode_BlendSpacePlayer_Standalone::GetStartPosition() const
```

AST · строки 293–293

```
293 Возвращает StartPosition
```

<a id="sym-1165178"></a>

## FAnimNode_BlendSpacePlayer_Standalone::GetPlayRate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 294 · function

```
float FAnimNode_BlendSpacePlayer_Standalone::GetPlayRate() const
```

AST · строки 294–294

```
294 Возвращает PlayRate
```

<a id="sym-1165179"></a>

## FAnimNode_BlendSpacePlayer_Standalone::ShouldResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 295 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::ShouldResetPlayTimeWhenBlendSpaceChanges() const
```

AST · строки 295–295

```
295 Возвращает bResetPlayTimeWhenBlendSpaceChanges
```

<a id="sym-1165180"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 296 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetResetPlayTimeWhenBlendSpaceChanges(bool bReset)
```

AST · строки 296–296

```
296 Записывает в bResetPlayTimeWhenBlendSpaceChanges значение bReset
296 Возвращает true
```

<a id="sym-1165181"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 297 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetBlendSpace(UBlendSpace * InBlendSpace)
```

AST · строки 297–297

```
297 Записывает в BlendSpace значение InBlendSpace
297 Возвращает true
```

<a id="sym-1165182"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 298 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetPosition(FVector InPosition)
```

AST · строки 298–298

```
298 Записывает в X значение static_cast<float>(InPosition[0])
298 Записывает в Y значение static_cast<float>(InPosition[1])
298 Возвращает true
```

<a id="sym-1165183"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetPlayRate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 299 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetPlayRate(float InPlayRate)
```

AST · строки 299–299

```
299 Записывает в PlayRate значение InPlayRate
299 Возвращает true
```

<a id="sym-1165184"></a>

## FAnimNode_BlendSpacePlayer_Standalone::SetLoop

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_BlendSpacePlayer.h, строка 300 · function

```
bool FAnimNode_BlendSpacePlayer_Standalone::SetLoop(bool bInLoop)
```

AST · строки 300–300

```
300 Записывает в bLoop значение bInLoop
300 Возвращает true
```

<a id="sym-1165185"></a>

## FAnimNode_CallFunction::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CallFunction.h, строка 80 · prototype

```
void FAnimNode_CallFunction::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164227)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165186"></a>

## FAnimNode_CallFunction::NeedsOnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CallFunction.h, строка 81 · function

```
bool FAnimNode_CallFunction::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-1165187"></a>

## FAnimNode_CallFunction::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CallFunction.h, строка 82 · prototype

```
void FAnimNode_CallFunction::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164228)

<a id="sym-1165188"></a>

## FAnimNode_CallFunction::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CallFunction.h, строка 83 · prototype

```
void FAnimNode_CallFunction::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164230)

<a id="sym-1165189"></a>

## FAnimNode_CallFunction::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CallFunction.h, строка 84 · prototype

```
void FAnimNode_CallFunction::Evaluate_AnyThread(FPoseContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164231)

<a id="sym-1165190"></a>

## FAnimNode_CallFunction::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CallFunction.h, строка 85 · prototype

```
void FAnimNode_CallFunction::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164232)

<a id="sym-1165191"></a>

## FAnimNode_CallFunction::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CallFunction.h, строка 86 · prototype

```
void FAnimNode_CallFunction::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164233)

<a id="sym-1165192"></a>

## FAnimNode_CallFunction::CallFunctionFromCallSite

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CallFunction.h, строка 90 · prototype

```
void FAnimNode_CallFunction::CallFunctionFromCallSite(EAnimFunctionCallSite InCallSite,const FAnimationBaseContext & InContext) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164229)

Комментарий исходника

```
Calls the function we hold if the callsite matches the one we have set
```

<a id="sym-1165193"></a>

## FAnimNode_CallFunction::GetFunction

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CallFunction.h, строка 93 · prototype

```
const FAnimNodeFunctionRef & FAnimNode_CallFunction::GetFunction() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164234)

Комментарий исходника

```
Get the function held on this node
```

<a id="sym-1165194"></a>

## FAnimNode_CopyPoseFromMesh::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 20 · prototype

```
FAnimNode_CopyPoseFromMesh::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165195"></a>

## FAnimNode_CopyPoseFromMesh::FAnimNode_CopyPoseFromMesh

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 46 · prototype

```
FAnimNode_CopyPoseFromMesh::FAnimNode_CopyPoseFromMesh()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164235)

<a id="sym-1165196"></a>

## FAnimNode_CopyPoseFromMesh::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 49 · prototype

```
void FAnimNode_CopyPoseFromMesh::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164236)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165197"></a>

## FAnimNode_CopyPoseFromMesh::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 50 · prototype

```
void FAnimNode_CopyPoseFromMesh::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164237)

<a id="sym-1165198"></a>

## FAnimNode_CopyPoseFromMesh::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 51 · prototype

```
void FAnimNode_CopyPoseFromMesh::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164241)

<a id="sym-1165199"></a>

## FAnimNode_CopyPoseFromMesh::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 52 · prototype

```
void FAnimNode_CopyPoseFromMesh::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164242)

<a id="sym-1165200"></a>

## FAnimNode_CopyPoseFromMesh::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 53 · prototype

```
void FAnimNode_CopyPoseFromMesh::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164243)

<a id="sym-1165201"></a>

## FAnimNode_CopyPoseFromMesh::HasPreUpdate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 54 · function

```
bool FAnimNode_CopyPoseFromMesh::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1165202"></a>

## FAnimNode_CopyPoseFromMesh::PreUpdate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 55 · prototype

```
void FAnimNode_CopyPoseFromMesh::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164240)

<a id="sym-1165203"></a>

## FAnimNode_CopyPoseFromMesh::ReinitializeMeshComponent

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 83 · prototype

```
void FAnimNode_CopyPoseFromMesh::ReinitializeMeshComponent(USkeletalMeshComponent * NewSkeletalMeshComponent,USkeletalMeshComponent * TargetMeshComponent)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164244)

Комментарий исходника

```
reinitialize mesh component
```

<a id="sym-1165204"></a>

## FAnimNode_CopyPoseFromMesh::RefreshMeshComponent

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CopyPoseFromMesh.h, строка 84 · prototype

```
void FAnimNode_CopyPoseFromMesh::RefreshMeshComponent(USkeletalMeshComponent * TargetMeshComponent)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164238)

<a id="sym-1165205"></a>

## FAnimNode_CurveSource::FAnimNode_CurveSource

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CurveSource.h, строка 41 · prototype

```
FAnimNode_CurveSource::FAnimNode_CurveSource()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164246)

<a id="sym-1165206"></a>

## FAnimNode_CurveSource::HasPreUpdate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CurveSource.h, строка 44 · function

```
bool FAnimNode_CurveSource::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1165207"></a>

## FAnimNode_CurveSource::PreUpdate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CurveSource.h, строка 45 · prototype

```
void FAnimNode_CurveSource::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164247)

<a id="sym-1165208"></a>

## FAnimNode_CurveSource::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CurveSource.h, строка 46 · prototype

```
void FAnimNode_CurveSource::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164249)

<a id="sym-1165209"></a>

## FAnimNode_CurveSource::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CurveSource.h, строка 47 · prototype

```
void FAnimNode_CurveSource::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164252)

<a id="sym-1165210"></a>

## FAnimNode_CurveSource::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CurveSource.h, строка 48 · prototype

```
void FAnimNode_CurveSource::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164253)

<a id="sym-1165211"></a>

## FAnimNode_CurveSource::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CurveSource.h, строка 49 · prototype

```
void FAnimNode_CurveSource::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164254)

<a id="sym-1165212"></a>

## FAnimNode_CurveSource::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_CurveSource.h, строка 50 · prototype

```
void FAnimNode_CurveSource::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164255)

<a id="sym-1165213"></a>

## FAnimNode_LayeredBoneBlend::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 23 · prototype

```
FAnimNode_LayeredBoneBlend::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165214"></a>

## FAnimNode_LayeredBoneBlend::FAnimNode_LayeredBoneBlend

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 118 · function

```
FAnimNode_LayeredBoneBlend::FAnimNode_LayeredBoneBlend()
```

AST · строки 118–129

```
119 Инициализирует — : BlendMode(ELayeredBoneBlendMode::BranchFilter) , RequiredBonesSerialNumber(0) , LODThreshold(INDEX_NONE) , bMeshSpaceRotationBlend(false) , bRootSpaceRotationBlend(false) , bMeshSpaceScaleBlend(false) , CurveBlendOption(ECurveBlendOption::Override) , bBlendRootMotionBasedOnRootBone(true) , bHasRelevantPoses(false)
128 Пустое тело функции.
```

<a id="sym-1165215"></a>

## FAnimNode_LayeredBoneBlend::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 132 · prototype

```
void FAnimNode_LayeredBoneBlend::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164256)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165216"></a>

## FAnimNode_LayeredBoneBlend::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 133 · prototype

```
void FAnimNode_LayeredBoneBlend::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164262)

<a id="sym-1165217"></a>

## FAnimNode_LayeredBoneBlend::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 134 · prototype

```
void FAnimNode_LayeredBoneBlend::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164263)

<a id="sym-1165218"></a>

## FAnimNode_LayeredBoneBlend::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 135 · prototype

```
void FAnimNode_LayeredBoneBlend::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164264)

<a id="sym-1165219"></a>

## FAnimNode_LayeredBoneBlend::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 136 · prototype

```
void FAnimNode_LayeredBoneBlend::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164267)

<a id="sym-1165220"></a>

## FAnimNode_LayeredBoneBlend::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 137 · function

```
int32 FAnimNode_LayeredBoneBlend::GetLODThreshold() const
```

AST · строки 137–137

```
137 Возвращает LODThreshold
```

<a id="sym-1165221"></a>

## FAnimNode_LayeredBoneBlend::AddPose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 140 · function

```
void FAnimNode_LayeredBoneBlend::AddPose()
```

AST · строки 140–145

```
142 Вызывает BlendWeights.Add(1.f)
143 Вызывает BlendPoses.AddDefaulted()
144 Вызывает SyncBlendMasksAndLayers()
```

<a id="sym-1165222"></a>

## FAnimNode_LayeredBoneBlend::RemovePose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 147 · function

```
void FAnimNode_LayeredBoneBlend::RemovePose(int32 PoseIndex)
```

AST · строки 147–163

```
149 Вызывает BlendWeights.RemoveAt(PoseIndex)
150 Вызывает BlendPoses.RemoveAt(PoseIndex)
152 Если (BlendMasks.IsValidIndex(PoseIndex))
154   Вызывает BlendMasks.RemoveAt(PoseIndex)
157 Если (LayerSetup.IsValidIndex(PoseIndex))
159   Вызывает LayerSetup.RemoveAt(PoseIndex)
162 Вызывает SyncBlendMasksAndLayers()
```

<a id="sym-1165223"></a>

## FAnimNode_LayeredBoneBlend::SetBlendMask

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 166 · prototype

```
void FAnimNode_LayeredBoneBlend::SetBlendMask(int32 InPoseIndex,UBlendProfile * InBlendMask)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164268)

Комментарий исходника

```
Set the blend mask for the specified input pose
```

<a id="sym-1165224"></a>

## FAnimNode_LayeredBoneBlend::InvalidatePerBoneBlendWeights

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 169 · function

```
void FAnimNode_LayeredBoneBlend::InvalidatePerBoneBlendWeights()
```

AST · строки 169–169

```
169 Записывает в RequiredBonesSerialNumber значение 0
169 Записывает в SkeletonGuid значение FGuid()
169 Записывает в VirtualBoneGuid значение FGuid()
```

<a id="sym-1165225"></a>

## FAnimNode_LayeredBoneBlend::InvalidateCachedBoneData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 172 · function

```
void FAnimNode_LayeredBoneBlend::InvalidateCachedBoneData()
```

Выполняет присваивание RequiredBonesSerialNumber из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в RequiredBonesSerialNumber значение 0
```

<a id="sym-1165226"></a>

## FAnimNode_LayeredBoneBlend::AddFirstPose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 177 · function

```
void FAnimNode_LayeredBoneBlend::AddFirstPose()
```

AST · строки 177–184

```
179 Вызывает check(BlendWeights.IsEmpty())
180 Вызывает BlendWeights.Add(1.f)
181 Вызывает BlendPoses.AddDefaulted()
182 Вызывает check(BlendMode == ELayeredBoneBlendMode::BranchFilter)
183 Вызывает LayerSetup.AddDefaulted()
```

<a id="sym-1165227"></a>

## FAnimNode_LayeredBoneBlend::SyncBlendMasksAndLayers

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 187 · prototype

```
void FAnimNode_LayeredBoneBlend::SyncBlendMasksAndLayers()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164257)

Комментарий исходника

```
Synchronize the number of BlendMasks or Layers with the number of BlendPoses.
```

<a id="sym-1165228"></a>

## FAnimNode_LayeredBoneBlend::RebuildPerBoneBlendWeights

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 190 · prototype

```
void FAnimNode_LayeredBoneBlend::RebuildPerBoneBlendWeights(const USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164258)

Комментарий исходника

```
Rebuild cache per bone blend weights from the skeleton
```

<a id="sym-1165229"></a>

## FAnimNode_LayeredBoneBlend::ArePerBoneBlendWeightsValid

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 193 · prototype

```
bool FAnimNode_LayeredBoneBlend::ArePerBoneBlendWeightsValid(const USkeleton * InSkeleton) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164259)

Комментарий исходника

```
Check whether per-bone blend weights are valid according to the skeleton (GUID check)
```

<a id="sym-1165230"></a>

## FAnimNode_LayeredBoneBlend::UpdateCachedBoneData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_LayeredBoneBlend.h, строка 196 · prototype

```
void FAnimNode_LayeredBoneBlend::UpdateCachedBoneData(const FBoneContainer & RequiredBones,const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164260)

Комментарий исходника

```
Update cached data if required
```

<a id="sym-1165231"></a>

## FAnimNode_MakeDynamicAdditive::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MakeDynamicAdditive.h, строка 13 · prototype

```
FAnimNode_MakeDynamicAdditive::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165232"></a>

## FAnimNode_MakeDynamicAdditive::FAnimNode_MakeDynamicAdditive

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MakeDynamicAdditive.h, строка 28 · prototype

```
FAnimNode_MakeDynamicAdditive::FAnimNode_MakeDynamicAdditive()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164269)

<a id="sym-1165233"></a>

## FAnimNode_MakeDynamicAdditive::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MakeDynamicAdditive.h, строка 31 · prototype

```
void FAnimNode_MakeDynamicAdditive::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164270)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165234"></a>

## FAnimNode_MakeDynamicAdditive::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MakeDynamicAdditive.h, строка 32 · prototype

```
void FAnimNode_MakeDynamicAdditive::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164271)

<a id="sym-1165235"></a>

## FAnimNode_MakeDynamicAdditive::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MakeDynamicAdditive.h, строка 33 · prototype

```
void FAnimNode_MakeDynamicAdditive::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164272)

<a id="sym-1165236"></a>

## FAnimNode_MakeDynamicAdditive::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MakeDynamicAdditive.h, строка 34 · prototype

```
void FAnimNode_MakeDynamicAdditive::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164273)

<a id="sym-1165237"></a>

## FAnimNode_MakeDynamicAdditive::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MakeDynamicAdditive.h, строка 35 · prototype

```
void FAnimNode_MakeDynamicAdditive::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164274)

<a id="sym-1165238"></a>

## FAnimNode_MirrorBase::FAnimNode_MirrorBase

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 26 · prototype

```
FAnimNode_MirrorBase::FAnimNode_MirrorBase()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164275)

<a id="sym-1165239"></a>

## FAnimNode_MirrorBase::FAnimNode_MirrorBase

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 27 · prototype

```
FAnimNode_MirrorBase::FAnimNode_MirrorBase(const FAnimNode_MirrorBase &)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164276)

<a id="sym-1165240"></a>

## FAnimNode_MirrorBase::~FAnimNode_MirrorBase

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 28 · prototype

```
FAnimNode_MirrorBase::~FAnimNode_MirrorBase()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164277)

<a id="sym-1165241"></a>

## FAnimNode_MirrorBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 30 · prototype

```
void FAnimNode_MirrorBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164295)

<a id="sym-1165242"></a>

## FAnimNode_MirrorBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 31 · prototype

```
void FAnimNode_MirrorBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164296)

<a id="sym-1165243"></a>

## FAnimNode_MirrorBase::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 32 · prototype

```
void FAnimNode_MirrorBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164299)

<a id="sym-1165244"></a>

## FAnimNode_MirrorBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 33 · prototype

```
void FAnimNode_MirrorBase::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164300)

<a id="sym-1165245"></a>

## FAnimNode_MirrorBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 34 · prototype

```
void FAnimNode_MirrorBase::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164301)

<a id="sym-1165246"></a>

## FAnimNode_MirrorBase::GetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 37 · prototype

```
UMirrorDataTable * FAnimNode_MirrorBase::GetMirrorDataTable() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164278)

Комментарий исходника

```
Get the MirrorDataTable
```

<a id="sym-1165247"></a>

## FAnimNode_MirrorBase::SetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 39 · prototype

```
bool FAnimNode_MirrorBase::SetMirrorDataTable(UMirrorDataTable * MirrorTable)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164279)

<a id="sym-1165248"></a>

## FAnimNode_MirrorBase::GetBlendType

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 42 · prototype

```
EMirrorBlendType FAnimNode_MirrorBase::GetBlendType() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164280)

Комментарий исходника

```
Get mirror blend type. Default to inertialization for backwards compatibility.
```

<a id="sym-1165249"></a>

## FAnimNode_MirrorBase::GetMirror

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 45 · prototype

```
bool FAnimNode_MirrorBase::GetMirror() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164281)

Комментарий исходника

```
Get Mirror State
```

<a id="sym-1165250"></a>

## FAnimNode_MirrorBase::GetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 47 · prototype

```
float FAnimNode_MirrorBase::GetBlendTimeOnMirrorStateChange() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164282)

Комментарий исходника

```
How long to blend using inertialization when switching  mirrored state
```

<a id="sym-1165251"></a>

## FAnimNode_MirrorBase::GetBoneMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 50 · prototype

```
bool FAnimNode_MirrorBase::GetBoneMirroring() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164283)

Комментарий исходника

```
Should bones mirror
```

<a id="sym-1165252"></a>

## FAnimNode_MirrorBase::GetCurveMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 53 · prototype

```
bool FAnimNode_MirrorBase::GetCurveMirroring() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164284)

Комментарий исходника

```
Should the curves mirror
```

<a id="sym-1165253"></a>

## FAnimNode_MirrorBase::GetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 56 · prototype

```
bool FAnimNode_MirrorBase::GetAttributeMirroring() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164285)

Комментарий исходника

```
Should attributes mirror (based on the bone mirroring data in the mirror data table)
```

<a id="sym-1165254"></a>

## FAnimNode_MirrorBase::GetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 59 · prototype

```
bool FAnimNode_MirrorBase::GetResetChildOnMirrorStateChange() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164286)

Комментарий исходника

```
Whether to reset (reinitialize) the child (source) pose when the mirror state changes
```

<a id="sym-1165255"></a>

## FAnimNode_MirrorBase::SetMirror

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 62 · prototype

```
bool FAnimNode_MirrorBase::SetMirror(bool bInMirror)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164287)

Комментарий исходника

```
Set Mirror State
```

<a id="sym-1165256"></a>

## FAnimNode_MirrorBase::SetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 66 · prototype

```
bool FAnimNode_MirrorBase::SetBlendTimeOnMirrorStateChange(float InBlendTime)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164288)

Комментарий исходника

```
Set how long to blend using inertialization when switching  mirrored state
@return true if the value was set (it is dynamic), or false if it could not (it is not dynamic or pin exposed)
```

<a id="sym-1165257"></a>

## FAnimNode_MirrorBase::SetBoneMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 70 · prototype

```
bool FAnimNode_MirrorBase::SetBoneMirroring(bool bInBoneMirroring)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164289)

Комментарий исходника

```
Set if bones mirror
@return true if the value was set (it is dynamic), or false if it could not (it is not dynamic or pin exposed)
```

<a id="sym-1165258"></a>

## FAnimNode_MirrorBase::SetCurveMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 74 · prototype

```
bool FAnimNode_MirrorBase::SetCurveMirroring(bool bInCurveMirroring)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164290)

Комментарий исходника

```
Set if curves mirror
@return true if the value was set (it is dynamic), or false if it could not (it is not dynamic or pin exposed)
```

<a id="sym-1165259"></a>

## FAnimNode_MirrorBase::SetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 78 · prototype

```
bool FAnimNode_MirrorBase::SetAttributeMirroring(bool bInAttributeMirroring)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164291)

Комментарий исходника

```
Set if attributes mirror
@return true if the value was set (it is dynamic), or false if it could not (it is not dynamic or pin exposed)
```

<a id="sym-1165260"></a>

## FAnimNode_MirrorBase::SetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 82 · prototype

```
bool FAnimNode_MirrorBase::SetResetChildOnMirrorStateChange(bool bInResetChildOnMirrorStateChange)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164292)

Комментарий исходника

```
Set whether to reset (reinitialize) the child (source) pose when the mirror state changes
@return true if the value was set (it is dynamic), or false if it could not (it is not dynamic or pin exposed)
```

<a id="sym-1165261"></a>

## FAnimNode_MirrorBase::SetSourceLinkNode

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 85 · prototype

```
void FAnimNode_MirrorBase::SetSourceLinkNode(FAnimNode_Base * NewLinkNode)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164293)

Комментарий исходника

```
This only used by custom handlers, and it is advanced feature.
```

<a id="sym-1165262"></a>

## FAnimNode_MirrorBase::GetSourceLinkNode

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 88 · prototype

```
FAnimNode_Base * FAnimNode_MirrorBase::GetSourceLinkNode()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164294)

Комментарий исходника

```
This only used by custom handlers, and it is advanced feature.
```

<a id="sym-1165263"></a>

## FAnimNode_MirrorBase::MirrorPoseInPlace

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 99 · prototype

```
void FAnimNode_MirrorBase::MirrorPoseInPlace(FPoseContext & InPose)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164297)

<a id="sym-1165264"></a>

## FAnimNode_MirrorBase::FillCompactPoseAndComponentRefRotations

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 100 · prototype

```
void FAnimNode_MirrorBase::FillCompactPoseAndComponentRefRotations(const FBoneContainer & BoneContainer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164298)

<a id="sym-1165265"></a>

## FAnimNode_Mirror::FAnimNode_Mirror

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 117 · prototype

```
FAnimNode_Mirror::FAnimNode_Mirror()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164302)

<a id="sym-1165266"></a>

## FAnimNode_Mirror::~FAnimNode_Mirror

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 118 · prototype

```
FAnimNode_Mirror::~FAnimNode_Mirror()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164303)

<a id="sym-1165267"></a>

## FAnimNode_Mirror::GetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 120 · prototype

```
UMirrorDataTable * FAnimNode_Mirror::GetMirrorDataTable() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164304)

<a id="sym-1165268"></a>

## FAnimNode_Mirror::SetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 121 · prototype

```
bool FAnimNode_Mirror::SetMirrorDataTable(UMirrorDataTable * MirrorTable)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164305)

<a id="sym-1165269"></a>

## FAnimNode_Mirror::GetBlendType

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 123 · prototype

```
EMirrorBlendType FAnimNode_Mirror::GetBlendType() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164306)

<a id="sym-1165270"></a>

## FAnimNode_Mirror::GetMirror

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 124 · prototype

```
bool FAnimNode_Mirror::GetMirror() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164307)

<a id="sym-1165271"></a>

## FAnimNode_Mirror::GetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 125 · prototype

```
float FAnimNode_Mirror::GetBlendTimeOnMirrorStateChange() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164308)

<a id="sym-1165272"></a>

## FAnimNode_Mirror::GetBoneMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 126 · prototype

```
bool FAnimNode_Mirror::GetBoneMirroring() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164309)

<a id="sym-1165273"></a>

## FAnimNode_Mirror::GetCurveMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 127 · prototype

```
bool FAnimNode_Mirror::GetCurveMirroring() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164310)

<a id="sym-1165274"></a>

## FAnimNode_Mirror::GetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 128 · prototype

```
bool FAnimNode_Mirror::GetAttributeMirroring() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164311)

<a id="sym-1165275"></a>

## FAnimNode_Mirror::GetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 129 · prototype

```
bool FAnimNode_Mirror::GetResetChildOnMirrorStateChange() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164312)

<a id="sym-1165276"></a>

## FAnimNode_Mirror::SetMirror

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 131 · prototype

```
bool FAnimNode_Mirror::SetMirror(bool bInMirror)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164313)

<a id="sym-1165277"></a>

## FAnimNode_Mirror::SetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 132 · prototype

```
bool FAnimNode_Mirror::SetBlendTimeOnMirrorStateChange(float InBlendTime)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164314)

<a id="sym-1165278"></a>

## FAnimNode_Mirror::SetBoneMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 133 · prototype

```
bool FAnimNode_Mirror::SetBoneMirroring(bool bInBoneMirroring)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164315)

<a id="sym-1165279"></a>

## FAnimNode_Mirror::SetCurveMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 134 · prototype

```
bool FAnimNode_Mirror::SetCurveMirroring(bool bInCurveMirroring)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164316)

<a id="sym-1165280"></a>

## FAnimNode_Mirror::SetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 135 · prototype

```
bool FAnimNode_Mirror::SetAttributeMirroring(bool bInAttributeMirroring)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164317)

<a id="sym-1165281"></a>

## FAnimNode_Mirror::SetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 136 · prototype

```
bool FAnimNode_Mirror::SetResetChildOnMirrorStateChange(bool bInResetChildOnMirrorStateChange)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164318)

<a id="sym-1165282"></a>

## FAnimNode_Mirror_Standalone::FAnimNode_Mirror_Standalone

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 178 · prototype

```
FAnimNode_Mirror_Standalone::FAnimNode_Mirror_Standalone()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164319)

<a id="sym-1165283"></a>

## FAnimNode_Mirror_Standalone::FAnimNode_Mirror_Standalone

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 179 · prototype

```
FAnimNode_Mirror_Standalone::FAnimNode_Mirror_Standalone(const FAnimNode_Mirror_Standalone &)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164320)

<a id="sym-1165284"></a>

## FAnimNode_Mirror_Standalone::~FAnimNode_Mirror_Standalone

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 180 · prototype

```
FAnimNode_Mirror_Standalone::~FAnimNode_Mirror_Standalone()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164321)

<a id="sym-1165285"></a>

## FAnimNode_Mirror_Standalone::GetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 182 · prototype

```
UMirrorDataTable * FAnimNode_Mirror_Standalone::GetMirrorDataTable() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164322)

<a id="sym-1165286"></a>

## FAnimNode_Mirror_Standalone::SetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 183 · prototype

```
bool FAnimNode_Mirror_Standalone::SetMirrorDataTable(UMirrorDataTable * MirrorTable)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164323)

<a id="sym-1165287"></a>

## FAnimNode_Mirror_Standalone::GetBlendType

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 185 · prototype

```
EMirrorBlendType FAnimNode_Mirror_Standalone::GetBlendType() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164324)

<a id="sym-1165288"></a>

## FAnimNode_Mirror_Standalone::GetMirror

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 186 · prototype

```
bool FAnimNode_Mirror_Standalone::GetMirror() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164325)

<a id="sym-1165289"></a>

## FAnimNode_Mirror_Standalone::GetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 187 · prototype

```
float FAnimNode_Mirror_Standalone::GetBlendTimeOnMirrorStateChange() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164326)

<a id="sym-1165290"></a>

## FAnimNode_Mirror_Standalone::GetBoneMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 188 · prototype

```
bool FAnimNode_Mirror_Standalone::GetBoneMirroring() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164327)

<a id="sym-1165291"></a>

## FAnimNode_Mirror_Standalone::GetCurveMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 189 · prototype

```
bool FAnimNode_Mirror_Standalone::GetCurveMirroring() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164328)

<a id="sym-1165292"></a>

## FAnimNode_Mirror_Standalone::GetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 190 · prototype

```
bool FAnimNode_Mirror_Standalone::GetAttributeMirroring() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164329)

<a id="sym-1165293"></a>

## FAnimNode_Mirror_Standalone::GetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 191 · prototype

```
bool FAnimNode_Mirror_Standalone::GetResetChildOnMirrorStateChange() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164330)

<a id="sym-1165294"></a>

## FAnimNode_Mirror_Standalone::SetMirror

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 193 · prototype

```
bool FAnimNode_Mirror_Standalone::SetMirror(bool bInMirror)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164331)

<a id="sym-1165295"></a>

## FAnimNode_Mirror_Standalone::SetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 194 · prototype

```
bool FAnimNode_Mirror_Standalone::SetBlendTimeOnMirrorStateChange(float InBlendTime)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164332)

<a id="sym-1165296"></a>

## FAnimNode_Mirror_Standalone::SetBoneMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 195 · prototype

```
bool FAnimNode_Mirror_Standalone::SetBoneMirroring(bool bInBoneMirroring)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164333)

<a id="sym-1165297"></a>

## FAnimNode_Mirror_Standalone::SetCurveMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 196 · prototype

```
bool FAnimNode_Mirror_Standalone::SetCurveMirroring(bool bInCurveMirroring)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164334)

<a id="sym-1165298"></a>

## FAnimNode_Mirror_Standalone::SetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 197 · prototype

```
bool FAnimNode_Mirror_Standalone::SetAttributeMirroring(bool bInAttributeMirroring)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164335)

<a id="sym-1165299"></a>

## FAnimNode_Mirror_Standalone::SetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Mirror.h, строка 198 · prototype

```
bool FAnimNode_Mirror_Standalone::SetResetChildOnMirrorStateChange(bool bInResetChildOnMirrorStateChange)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164336)

<a id="sym-1165300"></a>

## FAnimNode_ModifyCurve::FAnimNode_ModifyCurve

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 55 · prototype

```
FAnimNode_ModifyCurve::FAnimNode_ModifyCurve()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164337)

<a id="sym-1165301"></a>

## FAnimNode_ModifyCurve::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 58 · prototype

```
void FAnimNode_ModifyCurve::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164338)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165302"></a>

## FAnimNode_ModifyCurve::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 59 · prototype

```
void FAnimNode_ModifyCurve::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164339)

<a id="sym-1165303"></a>

## FAnimNode_ModifyCurve::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 60 · prototype

```
void FAnimNode_ModifyCurve::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164340)

<a id="sym-1165304"></a>

## FAnimNode_ModifyCurve::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 62 · prototype

```
void FAnimNode_ModifyCurve::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164346)

<a id="sym-1165305"></a>

## FAnimNode_ModifyCurve::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 63 · prototype

```
void FAnimNode_ModifyCurve::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164347)

<a id="sym-1165306"></a>

## FAnimNode_ModifyCurve::AddCurve

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 68 · prototype

```
void FAnimNode_ModifyCurve::AddCurve(const FName & InName,float InValue)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164348)

Комментарий исходника

```
Add new curve being modified
```

<a id="sym-1165307"></a>

## FAnimNode_ModifyCurve::RemoveCurve

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 70 · prototype

```
void FAnimNode_ModifyCurve::RemoveCurve(int32 PoseIndex)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164349)

Комментарий исходника

```
Remove a curve from being modified
```

<a id="sym-1165308"></a>

## FAnimNode_ModifyCurve::ProcessCurveOperation

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 74 · prototype

```
float FAnimNode_ModifyCurve::ProcessCurveOperation(float CurrentValue,float NewValue) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164344)

<a id="sym-1165309"></a>

## FAnimNode_ModifyCurve::ProcessCurveWMAOperation

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_ModifyCurve.h, строка 75 · prototype

```
float FAnimNode_ModifyCurve::ProcessCurveWMAOperation(float CurrentValue,float LastValue) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164345)

<a id="sym-1165310"></a>

## FAnimNode_MultiWayBlend::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 13 · prototype

```
FAnimNode_MultiWayBlend::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165311"></a>

## FAnimNode_MultiWayBlend::FAnimNode_MultiWayBlend

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 37 · function

```
FAnimNode_MultiWayBlend::FAnimNode_MultiWayBlend()
```

AST · строки 37–41

```
38 Инициализирует — : bAdditiveNode(false) , bNormalizeAlpha(true)
40 Пустое тело функции.
```

<a id="sym-1165312"></a>

## FAnimNode_MultiWayBlend::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 44 · prototype

```
void FAnimNode_MultiWayBlend::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164350)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165313"></a>

## FAnimNode_MultiWayBlend::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 45 · prototype

```
void FAnimNode_MultiWayBlend::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164351)

<a id="sym-1165314"></a>

## FAnimNode_MultiWayBlend::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 46 · prototype

```
void FAnimNode_MultiWayBlend::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164353)

<a id="sym-1165315"></a>

## FAnimNode_MultiWayBlend::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 47 · prototype

```
void FAnimNode_MultiWayBlend::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164354)

<a id="sym-1165316"></a>

## FAnimNode_MultiWayBlend::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 48 · prototype

```
void FAnimNode_MultiWayBlend::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164355)

<a id="sym-1165317"></a>

## FAnimNode_MultiWayBlend::AddPose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 51 · function

```
int32 FAnimNode_MultiWayBlend::AddPose()
```

AST · строки 51–58

```
53 Вызывает Poses.AddDefaulted()
54 Вызывает DesiredAlphas.AddZeroed()
55 Вызывает UpdateCachedAlphas()
57 Возвращает Poses.Num()
```

<a id="sym-1165318"></a>

## FAnimNode_MultiWayBlend::RemovePose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 60 · function

```
void FAnimNode_MultiWayBlend::RemovePose(int32 PoseIndex)
```

AST · строки 60–65

```
62 Вызывает Poses.RemoveAt(PoseIndex)
63 Вызывает CachedAlphas.RemoveAt(PoseIndex)
64 Вызывает DesiredAlphas.RemoveAt(PoseIndex)
```

<a id="sym-1165319"></a>

## FAnimNode_MultiWayBlend::ResetPoses

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 67 · function

```
void FAnimNode_MultiWayBlend::ResetPoses()
```

AST · строки 67–72

```
69 Вызывает Poses.Reset()
70 Вызывает CachedAlphas.Reset()
71 Вызывает DesiredAlphas.Reset()
```

<a id="sym-1165320"></a>

## FAnimNode_MultiWayBlend::GetTotalAlpha

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 74 · function

```
float FAnimNode_MultiWayBlend::GetTotalAlpha() const
```

AST · строки 74–84

```
76 Объявляет — float TotalAlpha = 0.f;
78 Перебор — for (float Alpha : DesiredAlphas)
80   Обновляет TotalAlpha операцией += с Alpha
83 Возвращает TotalAlpha
```

<a id="sym-1165321"></a>

## FAnimNode_MultiWayBlend::UpdateCachedAlphas

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_MultiWayBlend.h, строка 88 · prototype

```
void FAnimNode_MultiWayBlend::UpdateCachedAlphas()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164352)

Комментарий исходника

```
process new weights and then return out
```

<a id="sym-1165322"></a>

## FAnimNode_PoseBlendNode::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseBlendNode.h, строка 18 · prototype

```
FAnimNode_PoseBlendNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165323"></a>

## FAnimNode_PoseBlendNode::FAnimNode_PoseBlendNode

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseBlendNode.h, строка 39 · prototype

```
FAnimNode_PoseBlendNode::FAnimNode_PoseBlendNode()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164356)

<a id="sym-1165324"></a>

## FAnimNode_PoseBlendNode::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseBlendNode.h, строка 42 · prototype

```
void FAnimNode_PoseBlendNode::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164357)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165325"></a>

## FAnimNode_PoseBlendNode::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseBlendNode.h, строка 43 · prototype

```
void FAnimNode_PoseBlendNode::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164358)

<a id="sym-1165326"></a>

## FAnimNode_PoseBlendNode::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseBlendNode.h, строка 44 · prototype

```
void FAnimNode_PoseBlendNode::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164359)

<a id="sym-1165327"></a>

## FAnimNode_PoseBlendNode::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseBlendNode.h, строка 45 · prototype

```
void FAnimNode_PoseBlendNode::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164360)

<a id="sym-1165328"></a>

## FAnimNode_PoseBlendNode::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseBlendNode.h, строка 46 · prototype

```
void FAnimNode_PoseBlendNode::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164362)

<a id="sym-1165329"></a>

## FAnimNode_PoseBlendNode::RebuildPoseList

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseBlendNode.h, строка 50 · prototype

```
void FAnimNode_PoseBlendNode::RebuildPoseList(const FBoneContainer & InBoneContainer,const UPoseAsset * InPoseAsset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164363)

Комментарий исходника

```
FAnimNode_PoseHandler interface
```

<a id="sym-1165330"></a>

## FAnimNode_PoseByName::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseByName.h, строка 16 · prototype

```
FAnimNode_PoseByName::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165331"></a>

## FAnimNode_PoseByName::FAnimNode_PoseByName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseByName.h, строка 29 · function

```
FAnimNode_PoseByName::FAnimNode_PoseByName()
```

AST · строки 29–33

```
30 Инициализирует — : PoseWeight(1.f) , CurrentPoseName(NAME_None)
32 Пустое тело функции.
```

<a id="sym-1165332"></a>

## FAnimNode_PoseByName::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseByName.h, строка 36 · prototype

```
void FAnimNode_PoseByName::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164364)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165333"></a>

## FAnimNode_PoseByName::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseByName.h, строка 37 · prototype

```
void FAnimNode_PoseByName::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164366)

<a id="sym-1165334"></a>

## FAnimNode_PoseByName::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseByName.h, строка 38 · prototype

```
void FAnimNode_PoseByName::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164367)

<a id="sym-1165335"></a>

## FAnimNode_PoseByName::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseByName.h, строка 39 · prototype

```
void FAnimNode_PoseByName::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164368)

<a id="sym-1165336"></a>

## FAnimNode_PoseByName::RebuildPoseList

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseByName.h, строка 42 · prototype

```
void FAnimNode_PoseByName::RebuildPoseList(const FBoneContainer & InBoneContainer,const UPoseAsset * InPoseAsset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164365)

<a id="sym-1165337"></a>

## FPoseDriverTransform::FPoseDriverTransform

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 58 · function

```
FPoseDriverTransform::FPoseDriverTransform()
```

AST · строки 58–61

```
59 Инициализирует — : TargetTranslation(FVector::ZeroVector) , TargetRotation(FRotator::ZeroRotator)
61 Пустое тело функции.
```

<a id="sym-1165338"></a>

## FPoseDriverTarget::FPoseDriverTarget

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 115 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPoseDriverTarget::FPoseDriverTarget(const FPoseDriverTarget &)
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165339"></a>

## FPoseDriverTarget::operator =

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 116 · prototype

```
FPoseDriverTarget & FPoseDriverTarget::operator =(const FPoseDriverTarget &)
```

Явное объявление · строки 116–116

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1165340"></a>

## FPoseDriverTarget::FPoseDriverTarget

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 119 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPoseDriverTarget::FPoseDriverTarget()
```

AST · строки 119–128

```
120 Инициализирует — : TargetRotation(ForceInitToZero) , TargetScale(1.f) , DistanceMethod(ERBFDistanceMethod::DefaultMethod) , FunctionType(ERBFFunctionType::DefaultFunction) , bApplyCustomCurve(false) , DrivenName(NAME_None) , PoseCurveIndex(INDEX_NONE) , bIsHidden(false)
128 Пустое тело функции.
```

<a id="sym-1165341"></a>

## FAnimNode_PoseDriver::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 230 · prototype

```
void FAnimNode_PoseDriver::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164370)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165342"></a>

## FAnimNode_PoseDriver::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 231 · prototype

```
void FAnimNode_PoseDriver::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164372)

<a id="sym-1165343"></a>

## FAnimNode_PoseDriver::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 232 · prototype

```
void FAnimNode_PoseDriver::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164373)

<a id="sym-1165344"></a>

## FAnimNode_PoseDriver::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 233 · prototype

```
void FAnimNode_PoseDriver::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164378)

<a id="sym-1165345"></a>

## FAnimNode_PoseDriver::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 234 · prototype

```
void FAnimNode_PoseDriver::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164374)

<a id="sym-1165346"></a>

## FAnimNode_PoseDriver::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 235 · function

```
int32 FAnimNode_PoseDriver::GetLODThreshold() const
```

AST · строки 235–235

```
235 Возвращает LODThreshold
```

<a id="sym-1165347"></a>

## FAnimNode_PoseDriver::FAnimNode_PoseDriver

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 238 · prototype

```
FAnimNode_PoseDriver::FAnimNode_PoseDriver()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164369)

<a id="sym-1165348"></a>

## FAnimNode_PoseDriver::GetRadiusForTarget

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 241 · prototype

```
float FAnimNode_PoseDriver::GetRadiusForTarget(const FRBFTarget & Target) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164375)

Комментарий исходника

```
Returns the radius for a given target
```

<a id="sym-1165349"></a>

## FAnimNode_PoseDriver::IsBoneDriven

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 244 · prototype

```
bool FAnimNode_PoseDriver::IsBoneDriven(FName BoneName) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164376)

Комментарий исходника

```
Util for seeing if BoneName is in the list of driven bones (and bFilterDrivenBones is true)
```

<a id="sym-1165350"></a>

## FAnimNode_PoseDriver::GetRBFTargets

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 247 · prototype

```
void FAnimNode_PoseDriver::GetRBFTargets(TArray<FRBFTarget> & OutTargets,const FBoneContainer * BoneContainer) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164377)

Комментарий исходника

```
Return array of FRBFTarget structs, derived from PoseTargets array and DriveSource setting
```

<a id="sym-1165351"></a>

## FAnimNode_PoseDriver::RebuildPoseList

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseDriver.h, строка 250 · prototype

```
void FAnimNode_PoseDriver::RebuildPoseList(const FBoneContainer & InBoneContainer,const UPoseAsset * InPoseAsset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164371)

Комментарий исходника

```
Rebuild Pose List
```

<a id="sym-1165352"></a>

## FAnimNode_PoseHandler::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 18 · prototype

```
FAnimNode_PoseHandler::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165353"></a>

## FAnimNode_PoseHandler::FAnimNode_PoseHandler

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 25 · function

```
FAnimNode_PoseHandler::FAnimNode_PoseHandler()
```

AST · строки 25–28

```
26 Инициализирует — :PoseAsset(nullptr)
27 Пустое тело функции.
```

<a id="sym-1165354"></a>

## FAnimNode_PoseHandler::GetCurrentAssetTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 31 · function

```
float FAnimNode_PoseHandler::GetCurrentAssetTime() const
```

AST · строки 31–31

```
31 Возвращает 0.f
```

<a id="sym-1165355"></a>

## FAnimNode_PoseHandler::GetCurrentAssetLength

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 32 · function

```
float FAnimNode_PoseHandler::GetCurrentAssetLength() const
```

AST · строки 32–32

```
32 Возвращает 0.f
```

<a id="sym-1165356"></a>

## FAnimNode_PoseHandler::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 36 · prototype

```
void FAnimNode_PoseHandler::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164380)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165357"></a>

## FAnimNode_PoseHandler::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 37 · prototype

```
void FAnimNode_PoseHandler::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164382)

<a id="sym-1165358"></a>

## FAnimNode_PoseHandler::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 38 · prototype

```
void FAnimNode_PoseHandler::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164384)

<a id="sym-1165359"></a>

## FAnimNode_PoseHandler::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 39 · prototype

```
void FAnimNode_PoseHandler::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164386)

<a id="sym-1165360"></a>

## FAnimNode_PoseHandler::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 43 · function

```
float FAnimNode_PoseHandler::GetAccumulatedTime() const
```

AST · строки 43–43

```
43 Возвращает 0.f
```

<a id="sym-1165361"></a>

## FAnimNode_PoseHandler::SetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 44 · function

```
void FAnimNode_PoseHandler::SetAccumulatedTime(float NewTime)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1165362"></a>

## FAnimNode_PoseHandler::GetAnimAsset

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 45 · function

```
UAnimationAsset * FAnimNode_PoseHandler::GetAnimAsset() const
```

AST · строки 45–45

```
45 Возвращает PoseAsset
```

<a id="sym-1165363"></a>

## FAnimNode_PoseHandler::SetPoseAsset

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 50 · prototype

```
void FAnimNode_PoseHandler::SetPoseAsset(UPoseAsset * InPoseAsset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164385)

Комментарий исходника

```
Set the pose asset to use for this node
```

<a id="sym-1165364"></a>

## FAnimNode_PoseHandler::OnPoseAssetChange

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 55 · function

```
void FAnimNode_PoseHandler::OnPoseAssetChange()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1165365"></a>

## FAnimNode_PoseHandler::RebuildPoseList

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 64 · prototype

```
void FAnimNode_PoseHandler::RebuildPoseList(const FBoneContainer & InBoneContainer,const UPoseAsset * InPoseAsset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164383)

Комментарий исходника

```
Rebuild pose list
```

<a id="sym-1165366"></a>

## FAnimNode_PoseHandler::CacheBoneBlendWeights

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 67 · prototype

```
void FAnimNode_PoseHandler::CacheBoneBlendWeights(FAnimInstanceProxy * InstanceProxy)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164381)

Комментарий исходника

```
Cache bone blend weights - called when pose asset changes
```

<a id="sym-1165367"></a>

## FAnimNode_PoseHandler::UpdatePoseAssetProperty

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseHandler.h, строка 70 · prototype

```
void FAnimNode_PoseHandler::UpdatePoseAssetProperty(struct FAnimInstanceProxy * InstanceProxy)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164387)

<a id="sym-1165368"></a>

## FAnimNode_PoseSnapshot::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseSnapshot.h, строка 34 · prototype

```
FAnimNode_PoseSnapshot::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165369"></a>

## FAnimNode_PoseSnapshot::HasPreUpdate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseSnapshot.h, строка 41 · function

```
bool FAnimNode_PoseSnapshot::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1165370"></a>

## FAnimNode_PoseSnapshot::PreUpdate

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseSnapshot.h, строка 42 · prototype

```
void FAnimNode_PoseSnapshot::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164389)

<a id="sym-1165371"></a>

## FAnimNode_PoseSnapshot::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseSnapshot.h, строка 43 · prototype

```
void FAnimNode_PoseSnapshot::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164390)

<a id="sym-1165372"></a>

## FAnimNode_PoseSnapshot::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseSnapshot.h, строка 44 · prototype

```
void FAnimNode_PoseSnapshot::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164391)

<a id="sym-1165373"></a>

## FAnimNode_PoseSnapshot::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseSnapshot.h, строка 45 · prototype

```
void FAnimNode_PoseSnapshot::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164393)

<a id="sym-1165374"></a>

## FAnimNode_PoseSnapshot::ApplyPose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseSnapshot.h, строка 75 · prototype

```
void FAnimNode_PoseSnapshot::ApplyPose(const FPoseSnapshot & PoseSnapshot,FCompactPose & OutPose)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164392)

Комментарий исходника

```
Evaluation helper function - apply a snapshot pose to a pose
```

<a id="sym-1165375"></a>

## FAnimNode_PoseSnapshot::CacheBoneMapping

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_PoseSnapshot.h, строка 78 · prototype

```
void FAnimNode_PoseSnapshot::CacheBoneMapping(FName SourceMeshName,FName TargetMeshName,const TArray<FName> & InSourceBoneNames,const TArray<FName> & InTargetBoneNames)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164394)

Комментарий исходника

```
Evaluation helper function - cache the bone mapping between two skeletal meshes
```

<a id="sym-1165376"></a>

## FRandomPlayerSequenceEntry::FRandomPlayerSequenceEntry

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 28 · function

```
FRandomPlayerSequenceEntry::FRandomPlayerSequenceEntry()
```

AST · строки 28–36

```
29 Инициализирует — : Sequence(nullptr) , ChanceToPlay(1.0f) , MinLoopCount(0) , MaxLoopCount(0) , MinPlayRate(1.0f) , MaxPlayRate(1.0f)
35 Пустое тело функции.
```

<a id="sym-1165377"></a>

## FAnimNode_RandomPlayer::FAnimNode_RandomPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 100 · prototype

```
FAnimNode_RandomPlayer::FAnimNode_RandomPlayer()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164395)

<a id="sym-1165378"></a>

## FAnimNode_RandomPlayer::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 108 · prototype

```
void FAnimNode_RandomPlayer::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164396)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165379"></a>

## FAnimNode_RandomPlayer::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 109 · prototype

```
void FAnimNode_RandomPlayer::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164397)

<a id="sym-1165380"></a>

## FAnimNode_RandomPlayer::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 110 · prototype

```
void FAnimNode_RandomPlayer::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164398)

<a id="sym-1165381"></a>

## FAnimNode_RandomPlayer::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 111 · prototype

```
void FAnimNode_RandomPlayer::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164399)

<a id="sym-1165382"></a>

## FAnimNode_RandomPlayer::GetAnimAsset

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 115 · prototype

```
UAnimationAsset * FAnimNode_RandomPlayer::GetAnimAsset() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164400)

Комментарий исходника

```
FAnimNode_RelevantAssetPlayerBase
```

<a id="sym-1165383"></a>

## FAnimNode_RandomPlayer::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 116 · prototype

```
float FAnimNode_RandomPlayer::GetAccumulatedTime() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164401)

<a id="sym-1165384"></a>

## FAnimNode_RandomPlayer::GetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 117 · prototype

```
bool FAnimNode_RandomPlayer::GetIgnoreForRelevancyTest() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164402)

<a id="sym-1165385"></a>

## FAnimNode_RandomPlayer::SetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 118 · prototype

```
bool FAnimNode_RandomPlayer::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164403)

<a id="sym-1165386"></a>

## FAnimNode_RandomPlayer::GetCachedBlendWeight

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 119 · prototype

```
float FAnimNode_RandomPlayer::GetCachedBlendWeight() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164404)

<a id="sym-1165387"></a>

## FAnimNode_RandomPlayer::ClearCachedBlendWeight

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 120 · prototype

```
void FAnimNode_RandomPlayer::ClearCachedBlendWeight()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164405)

<a id="sym-1165388"></a>

## FAnimNode_RandomPlayer::GetDeltaTimeRecord

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 121 · prototype

```
const FDeltaTimeRecord * FAnimNode_RandomPlayer::GetDeltaTimeRecord() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164406)

<a id="sym-1165389"></a>

## FAnimNode_RandomPlayer::GetNextValidEntryIndex

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 127 · prototype

```
int32 FAnimNode_RandomPlayer::GetNextValidEntryIndex()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164407)

Комментарий исходника

```
Return the index of the next FRandomPlayerSequenceEntry to play, from the list
of valid playable entries (ValidEntries).
```

<a id="sym-1165390"></a>

## FAnimNode_RandomPlayer::GetPlayData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 131 · prototype

```
FRandomAnimPlayData & FAnimNode_RandomPlayer::GetPlayData(ERandomDataIndexType Type)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164408)

Комментарий исходника

```
Return the play data for either the currently playing animation or the next
animation to blend into.
```

<a id="sym-1165391"></a>

## FAnimNode_RandomPlayer::GetPlayData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 132 · prototype

```
const FRandomAnimPlayData & FAnimNode_RandomPlayer::GetPlayData(ERandomDataIndexType Type) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164409)

<a id="sym-1165392"></a>

## FAnimNode_RandomPlayer::InitPlayData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 136 · prototype

```
void FAnimNode_RandomPlayer::InitPlayData(FRandomAnimPlayData & Data,int32 InValidEntryIndex,float InBlendWeight)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164410)

Комментарий исходника

```
Initialize the play data with the given index into the ValidEntries array and
a specific blend weight. All other member data will be reset to their default values.
```

<a id="sym-1165393"></a>

## FAnimNode_RandomPlayer::AdvanceToNextSequence

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 140 · prototype

```
void FAnimNode_RandomPlayer::AdvanceToNextSequence()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164411)

Комментарий исходника

```
Advance to the next playable sequence. This is only called once a sequence is fully
blended or there's a hard switch to the same playable entry.
```

<a id="sym-1165394"></a>

## FAnimNode_RandomPlayer::BuildShuffleList

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RandomPlayer.h, строка 146 · prototype

```
void FAnimNode_RandomPlayer::BuildShuffleList(int32 LastEntry)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164412)

Комментарий исходника

```
Build a new ShuffleList array, which is a shuffled index list of all the valid
playable entries in ValidEntries. The LastEntry can be set to a valid entry index to
ensure that the top/last item in the shuffle list will be a different value from it;
pass in INDEX_NONE to disable the check.
```

<a id="sym-1165395"></a>

## FAnimNode_RefPose::FAnimNode_RefPose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RefPose.h, строка 30 · prototype

```
FAnimNode_RefPose::FAnimNode_RefPose()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165396"></a>

## FAnimNode_RefPose::SetRefPoseType

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RefPose.h, строка 34 · function

```
void FAnimNode_RefPose::SetRefPoseType(ERefPoseType InType)
```

Выполняет присваивание RefPoseType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в RefPoseType значение InType
```

<a id="sym-1165397"></a>

## FAnimNode_RefPose::GetRefPoseType

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RefPose.h, строка 38 · prototype

```
ERefPoseType FAnimNode_RefPose::GetRefPoseType() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164415)

Комментарий исходника

```
Get the type of this ref pose
```

<a id="sym-1165398"></a>

## FAnimNode_RefPose::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RefPose.h, строка 40 · prototype

```
void FAnimNode_RefPose::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164414)

<a id="sym-1165399"></a>

## FAnimNode_RefPose::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RefPose.h, строка 41 · prototype

```
void FAnimNode_RefPose::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164417)

<a id="sym-1165400"></a>

## FAnimNode_MeshSpaceRefPose::FAnimNode_MeshSpaceRefPose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RefPose.h, строка 49 · prototype

```
FAnimNode_MeshSpaceRefPose::FAnimNode_MeshSpaceRefPose()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165401"></a>

## FAnimNode_MeshSpaceRefPose::EvaluateComponentSpace_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RefPose.h, строка 51 · prototype

```
void FAnimNode_MeshSpaceRefPose::EvaluateComponentSpace_AnyThread(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164416)

<a id="sym-1165402"></a>

## FAnimNode_RemoveCurve::FAnimNode_RemoveCurve

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RemoveCurve.h, строка 69 · prototype

```
FAnimNode_RemoveCurve::FAnimNode_RemoveCurve()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164418)

<a id="sym-1165403"></a>

## FAnimNode_RemoveCurve::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RemoveCurve.h, строка 72 · prototype

```
void FAnimNode_RemoveCurve::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164419)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165404"></a>

## FAnimNode_RemoveCurve::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RemoveCurve.h, строка 73 · prototype

```
void FAnimNode_RemoveCurve::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164420)

<a id="sym-1165405"></a>

## FAnimNode_RemoveCurve::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RemoveCurve.h, строка 74 · prototype

```
void FAnimNode_RemoveCurve::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164422)

<a id="sym-1165406"></a>

## FAnimNode_RemoveCurve::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RemoveCurve.h, строка 76 · prototype

```
void FAnimNode_RemoveCurve::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164421)

<a id="sym-1165407"></a>

## FAnimNode_RemoveCurve::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RemoveCurve.h, строка 77 · prototype

```
void FAnimNode_RemoveCurve::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164426)

<a id="sym-1165408"></a>

## FAnimNode_RotateRootBone::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotateRootBone.h, строка 15 · prototype

```
FAnimNode_RotateRootBone::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165409"></a>

## FAnimNode_RotateRootBone::FAnimNode_RotateRootBone

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotateRootBone.h, строка 44 · prototype

```
FAnimNode_RotateRootBone::FAnimNode_RotateRootBone()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164433)

<a id="sym-1165410"></a>

## FAnimNode_RotateRootBone::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotateRootBone.h, строка 47 · prototype

```
void FAnimNode_RotateRootBone::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164428)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165411"></a>

## FAnimNode_RotateRootBone::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotateRootBone.h, строка 48 · prototype

```
void FAnimNode_RotateRootBone::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164429)

<a id="sym-1165412"></a>

## FAnimNode_RotateRootBone::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotateRootBone.h, строка 49 · prototype

```
void FAnimNode_RotateRootBone::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164430)

<a id="sym-1165413"></a>

## FAnimNode_RotateRootBone::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotateRootBone.h, строка 50 · prototype

```
void FAnimNode_RotateRootBone::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164431)

<a id="sym-1165414"></a>

## FAnimNode_RotateRootBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotateRootBone.h, строка 51 · prototype

```
void FAnimNode_RotateRootBone::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164432)

<a id="sym-1165415"></a>

## FAnimNode_RotationOffsetBlendSpace::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpace.h, строка 16 · prototype

```
FAnimNode_RotationOffsetBlendSpace::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165416"></a>

## FAnimNode_RotationOffsetBlendSpace::FAnimNode_RotationOffsetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpace.h, строка 61 · prototype

```
FAnimNode_RotationOffsetBlendSpace::FAnimNode_RotationOffsetBlendSpace()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164434)

<a id="sym-1165417"></a>

## FAnimNode_RotationOffsetBlendSpace::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpace.h, строка 64 · prototype

```
void FAnimNode_RotationOffsetBlendSpace::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164435)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165418"></a>

## FAnimNode_RotationOffsetBlendSpace::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpace.h, строка 65 · prototype

```
void FAnimNode_RotationOffsetBlendSpace::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164436)

<a id="sym-1165419"></a>

## FAnimNode_RotationOffsetBlendSpace::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpace.h, строка 66 · prototype

```
void FAnimNode_RotationOffsetBlendSpace::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164437)

<a id="sym-1165420"></a>

## FAnimNode_RotationOffsetBlendSpace::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpace.h, строка 67 · prototype

```
void FAnimNode_RotationOffsetBlendSpace::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164438)

<a id="sym-1165421"></a>

## FAnimNode_RotationOffsetBlendSpace::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpace.h, строка 68 · prototype

```
void FAnimNode_RotationOffsetBlendSpace::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164439)

<a id="sym-1165422"></a>

## FAnimNode_RotationOffsetBlendSpace::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpace.h, строка 69 · function

```
int32 FAnimNode_RotationOffsetBlendSpace::GetLODThreshold() const
```

AST · строки 69–69

```
69 Возвращает LODThreshold
```

<a id="sym-1165423"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::GetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.h, строка 21 · function

```
FName FAnimNode_RotationOffsetBlendSpaceGraph::GetGroupName() const
```

AST · строки 21–21

```
21 Возвращает GroupName
```

<a id="sym-1165424"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.h, строка 68 · prototype

```
void FAnimNode_RotationOffsetBlendSpaceGraph::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164440)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165425"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.h, строка 69 · prototype

```
void FAnimNode_RotationOffsetBlendSpaceGraph::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164441)

<a id="sym-1165426"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.h, строка 70 · prototype

```
void FAnimNode_RotationOffsetBlendSpaceGraph::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164442)

<a id="sym-1165427"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.h, строка 71 · prototype

```
void FAnimNode_RotationOffsetBlendSpaceGraph::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164443)

<a id="sym-1165428"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.h, строка 72 · prototype

```
void FAnimNode_RotationOffsetBlendSpaceGraph::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164444)

<a id="sym-1165429"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.h, строка 73 · function

```
int32 FAnimNode_RotationOffsetBlendSpaceGraph::GetLODThreshold() const
```

AST · строки 73–73

```
73 Возвращает LODThreshold
```

<a id="sym-1165430"></a>

## FAnimNode_SequenceEvaluatorBase::GetCurrentAssetTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 38 · prototype

```
float FAnimNode_SequenceEvaluatorBase::GetCurrentAssetTime() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164445)

Комментарий исходника

```
FAnimNode_AssetPlayerBase interface
```

<a id="sym-1165431"></a>

## FAnimNode_SequenceEvaluatorBase::GetCurrentAssetLength

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 39 · prototype

```
float FAnimNode_SequenceEvaluatorBase::GetCurrentAssetLength() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164446)

<a id="sym-1165432"></a>

## FAnimNode_SequenceEvaluatorBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 43 · prototype

```
void FAnimNode_SequenceEvaluatorBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164447)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165433"></a>

## FAnimNode_SequenceEvaluatorBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 44 · prototype

```
void FAnimNode_SequenceEvaluatorBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164448)

<a id="sym-1165434"></a>

## FAnimNode_SequenceEvaluatorBase::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 45 · prototype

```
void FAnimNode_SequenceEvaluatorBase::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164449)

<a id="sym-1165435"></a>

## FAnimNode_SequenceEvaluatorBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 46 · prototype

```
void FAnimNode_SequenceEvaluatorBase::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164451)

<a id="sym-1165436"></a>

## FAnimNode_SequenceEvaluatorBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 47 · prototype

```
void FAnimNode_SequenceEvaluatorBase::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164452)

<a id="sym-1165437"></a>

## FAnimNode_SequenceEvaluatorBase::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 51 · function

```
float FAnimNode_SequenceEvaluatorBase::GetAccumulatedTime() const
```

Возвращает результат GetExplicitTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает GetExplicitTime()
```

<a id="sym-1165438"></a>

## FAnimNode_SequenceEvaluatorBase::SetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 52 · function

```
void FAnimNode_SequenceEvaluatorBase::SetAccumulatedTime(float NewTime)
```

Передаёт управление SetExplicitTime с аргументами NewTime. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает SetExplicitTime(NewTime)
```

<a id="sym-1165439"></a>

## FAnimNode_SequenceEvaluatorBase::GetAnimAsset

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 53 · function

```
UAnimationAsset * FAnimNode_SequenceEvaluatorBase::GetAnimAsset() const
```

Возвращает результат GetSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает GetSequence()
```

<a id="sym-1165440"></a>

## FAnimNode_SequenceEvaluatorBase::SetExplicitPreviousTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 56 · function

```
void FAnimNode_SequenceEvaluatorBase::SetExplicitPreviousTime(float PreviousTime)
```

Выполняет присваивание InternalTimeAccumulator из PreviousTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в InternalTimeAccumulator значение PreviousTime
```

<a id="sym-1165441"></a>

## FAnimNode_SequenceEvaluatorBase::GetEffectiveDeltaTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 59 · prototype

```
float FAnimNode_SequenceEvaluatorBase::GetEffectiveDeltaTime(float ExplicitTime,float PrevExplicitTime) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164453)

Комментарий исходника

```
Get the effective delta time between the previous and current frame internal time
```

<a id="sym-1165442"></a>

## FAnimNode_SequenceEvaluatorBase::SetSequence

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 62 · function

```
bool FAnimNode_SequenceEvaluatorBase::SetSequence(UAnimSequenceBase * InSequence)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-1165443"></a>

## FAnimNode_SequenceEvaluatorBase::SetExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 65 · function

```
bool FAnimNode_SequenceEvaluatorBase::SetExplicitTime(float InTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-1165444"></a>

## FAnimNode_SequenceEvaluatorBase::SetTeleportToExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 68 · function

```
void FAnimNode_SequenceEvaluatorBase::SetTeleportToExplicitTime(bool bInTeleport)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1165445"></a>

## FAnimNode_SequenceEvaluatorBase::SetReinitializationBehavior

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 71 · function

```
void FAnimNode_SequenceEvaluatorBase::SetReinitializationBehavior(TEnumAsByte<ESequenceEvalReinit::Type> InBehavior)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1165446"></a>

## FAnimNode_SequenceEvaluatorBase::GetSequence

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 74 · function

```
UAnimSequenceBase * FAnimNode_SequenceEvaluatorBase::GetSequence() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 74–74

```
74 Возвращает nullptr
```

<a id="sym-1165447"></a>

## FAnimNode_SequenceEvaluatorBase::GetExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 77 · function

```
float FAnimNode_SequenceEvaluatorBase::GetExplicitTime() const
```

AST · строки 77–77

```
77 Возвращает 0.0f
```

<a id="sym-1165448"></a>

## FAnimNode_SequenceEvaluatorBase::SetShouldLoop

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 80 · function

```
bool FAnimNode_SequenceEvaluatorBase::SetShouldLoop(bool bInShouldLoop)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-1165449"></a>

## FAnimNode_SequenceEvaluatorBase::GetTeleportToExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 85 · function

```
bool FAnimNode_SequenceEvaluatorBase::GetTeleportToExplicitTime() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-1165450"></a>

## FAnimNode_SequenceEvaluatorBase::GetReinitializationBehavior

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 88 · function

```
TEnumAsByte<ESequenceEvalReinit::Type> FAnimNode_SequenceEvaluatorBase::GetReinitializationBehavior() const
```

AST · строки 88–88

```
88 Возвращает ESequenceEvalReinit::ExplicitTime
```

<a id="sym-1165451"></a>

## FAnimNode_SequenceEvaluatorBase::GetStartPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 91 · function

```
float FAnimNode_SequenceEvaluatorBase::GetStartPosition() const
```

AST · строки 91–91

```
91 Возвращает 0.0f
```

<a id="sym-1165452"></a>

## FAnimNode_SequenceEvaluatorBase::PostExposedInputsUpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 94 · prototype

```
void FAnimNode_SequenceEvaluatorBase::PostExposedInputsUpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164450)

Комментарий исходника

```
Called after executing the input pins, split for subclass convenience.
```

<a id="sym-1165453"></a>

## FAnimNode_SequenceEvaluator::SetSequence

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 161 · prototype

```
bool FAnimNode_SequenceEvaluator::SetSequence(UAnimSequenceBase * InSequence)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164454)

Комментарий исходника

```
FAnimNode_SequenceEvaluatorBase interface
```

<a id="sym-1165454"></a>

## FAnimNode_SequenceEvaluator::GetSequence

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 162 · prototype

```
UAnimSequenceBase * FAnimNode_SequenceEvaluator::GetSequence() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164455)

<a id="sym-1165455"></a>

## FAnimNode_SequenceEvaluator::GetExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 163 · prototype

```
float FAnimNode_SequenceEvaluator::GetExplicitTime() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164460)

<a id="sym-1165456"></a>

## FAnimNode_SequenceEvaluator::SetExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 164 · prototype

```
bool FAnimNode_SequenceEvaluator::SetExplicitTime(float InTime)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164461)

<a id="sym-1165457"></a>

## FAnimNode_SequenceEvaluator::SetShouldLoop

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 165 · prototype

```
bool FAnimNode_SequenceEvaluator::SetShouldLoop(bool bInShouldLoop)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164462)

<a id="sym-1165458"></a>

## FAnimNode_SequenceEvaluator::GetTeleportToExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 166 · prototype

```
bool FAnimNode_SequenceEvaluator::GetTeleportToExplicitTime() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164464)

<a id="sym-1165459"></a>

## FAnimNode_SequenceEvaluator::GetReinitializationBehavior

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 167 · prototype

```
TEnumAsByte<ESequenceEvalReinit::Type> FAnimNode_SequenceEvaluator::GetReinitializationBehavior() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164465)

<a id="sym-1165460"></a>

## FAnimNode_SequenceEvaluator::GetStartPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 168 · prototype

```
float FAnimNode_SequenceEvaluator::GetStartPosition() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164466)

<a id="sym-1165461"></a>

## FAnimNode_SequenceEvaluator::GetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 171 · prototype

```
FName FAnimNode_SequenceEvaluator::GetGroupName() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164467)

Комментарий исходника

```
FAnimNode_AssetPlayerBase interface
```

<a id="sym-1165462"></a>

## FAnimNode_SequenceEvaluator::GetGroupRole

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 172 · prototype

```
EAnimGroupRole::Type FAnimNode_SequenceEvaluator::GetGroupRole() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164468)

<a id="sym-1165463"></a>

## FAnimNode_SequenceEvaluator::GetGroupMethod

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 173 · prototype

```
EAnimSyncMethod FAnimNode_SequenceEvaluator::GetGroupMethod() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164469)

<a id="sym-1165464"></a>

## FAnimNode_SequenceEvaluator::GetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 174 · prototype

```
bool FAnimNode_SequenceEvaluator::GetIgnoreForRelevancyTest() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164470)

<a id="sym-1165465"></a>

## FAnimNode_SequenceEvaluator::IsLooping

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 175 · prototype

```
bool FAnimNode_SequenceEvaluator::IsLooping() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164463)

<a id="sym-1165466"></a>

## FAnimNode_SequenceEvaluator::SetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 176 · prototype

```
bool FAnimNode_SequenceEvaluator::SetGroupName(FName InGroupName)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164471)

<a id="sym-1165467"></a>

## FAnimNode_SequenceEvaluator::SetGroupRole

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 177 · prototype

```
bool FAnimNode_SequenceEvaluator::SetGroupRole(EAnimGroupRole::Type InRole)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164472)

<a id="sym-1165468"></a>

## FAnimNode_SequenceEvaluator::SetGroupMethod

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 178 · prototype

```
bool FAnimNode_SequenceEvaluator::SetGroupMethod(EAnimSyncMethod InMethod)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164473)

<a id="sym-1165469"></a>

## FAnimNode_SequenceEvaluator::SetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 179 · prototype

```
bool FAnimNode_SequenceEvaluator::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164474)

<a id="sym-1165470"></a>

## FAnimNode_SequenceEvaluator::ShouldUseExplicitFrame

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 181 · prototype

```
bool FAnimNode_SequenceEvaluator::ShouldUseExplicitFrame() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164457)

<a id="sym-1165471"></a>

## FAnimNode_SequenceEvaluator::SetShouldUseExplicitFrame

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 182 · prototype

```
bool FAnimNode_SequenceEvaluator::SetShouldUseExplicitFrame(bool bFlag)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164456)

<a id="sym-1165472"></a>

## FAnimNode_SequenceEvaluator::SetExplicitFrame

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 183 · prototype

```
bool FAnimNode_SequenceEvaluator::SetExplicitFrame(int32 InFrame)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164459)

<a id="sym-1165473"></a>

## FAnimNode_SequenceEvaluator::GetExplicitFrame

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 184 · prototype

```
int32 FAnimNode_SequenceEvaluator::GetExplicitFrame() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164458)

<a id="sym-1165474"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetSequence

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 244 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::SetSequence(UAnimSequenceBase * InSequence)
```

AST · строки 244–244

```
244 Записывает в Sequence значение InSequence
244 Возвращает true
```

<a id="sym-1165475"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 245 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::SetExplicitTime(float InTime)
```

AST · строки 245–245

```
245 Записывает в ExplicitTime значение InTime
245 Возвращает true
```

<a id="sym-1165476"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetTeleportToExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 246 · function

```
void FAnimNode_SequenceEvaluator_Standalone::SetTeleportToExplicitTime(bool bInTeleport)
```

Выполняет присваивание bTeleportToExplicitTime из bInTeleport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–246

```
246 Записывает в bTeleportToExplicitTime значение bInTeleport
```

<a id="sym-1165477"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetReinitializationBehavior

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 247 · function

```
void FAnimNode_SequenceEvaluator_Standalone::SetReinitializationBehavior(TEnumAsByte<ESequenceEvalReinit::Type> InBehavior)
```

Выполняет присваивание ReinitializationBehavior из InBehavior. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–247

```
247 Записывает в ReinitializationBehavior значение InBehavior
```

<a id="sym-1165478"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetSequence

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 248 · function

```
UAnimSequenceBase * FAnimNode_SequenceEvaluator_Standalone::GetSequence() const
```

AST · строки 248–248

```
248 Возвращает Sequence
```

<a id="sym-1165479"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 249 · function

```
float FAnimNode_SequenceEvaluator_Standalone::GetExplicitTime() const
```

AST · строки 249–261

```
251 Если (ShouldUseExplicitFrame())
253   Если (const UAnimSequenceBase* SequenceBase = GetSequence())
255     Возвращает SequenceBase->GetSamplingFrameRate().AsSeconds(ExplicitFrame)
258   Возвращает 0.f
260 Возвращает ExplicitTime
```

<a id="sym-1165480"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetTeleportToExplicitTime

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 262 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::GetTeleportToExplicitTime() const
```

AST · строки 262–262

```
262 Возвращает bTeleportToExplicitTime
```

<a id="sym-1165481"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetReinitializationBehavior

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 263 · function

```
TEnumAsByte<ESequenceEvalReinit::Type> FAnimNode_SequenceEvaluator_Standalone::GetReinitializationBehavior() const
```

AST · строки 263–263

```
263 Возвращает ReinitializationBehavior
```

<a id="sym-1165482"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetStartPosition

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 264 · function

```
float FAnimNode_SequenceEvaluator_Standalone::GetStartPosition() const
```

AST · строки 264–264

```
264 Возвращает StartPosition
```

<a id="sym-1165483"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 267 · function

```
FName FAnimNode_SequenceEvaluator_Standalone::GetGroupName() const
```

AST · строки 267–267

```
267 Возвращает GroupName
```

<a id="sym-1165484"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetGroupRole

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 268 · function

```
EAnimGroupRole::Type FAnimNode_SequenceEvaluator_Standalone::GetGroupRole() const
```

AST · строки 268–268

```
268 Возвращает GroupRole
```

<a id="sym-1165485"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetGroupMethod

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 269 · function

```
EAnimSyncMethod FAnimNode_SequenceEvaluator_Standalone::GetGroupMethod() const
```

AST · строки 269–269

```
269 Возвращает Method
```

<a id="sym-1165486"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 270 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::GetIgnoreForRelevancyTest() const
```

AST · строки 270–270

```
270 Возвращает bIgnoreForRelevancyTest
```

<a id="sym-1165487"></a>

## FAnimNode_SequenceEvaluator_Standalone::IsLooping

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 271 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::IsLooping() const
```

AST · строки 271–271

```
271 Возвращает bShouldLoop
```

<a id="sym-1165488"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 272 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::SetGroupName(FName InGroupName)
```

AST · строки 272–272

```
272 Записывает в GroupName значение InGroupName
272 Возвращает true
```

<a id="sym-1165489"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetGroupRole

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 273 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::SetGroupRole(EAnimGroupRole::Type InRole)
```

AST · строки 273–273

```
273 Записывает в GroupRole значение InRole
273 Возвращает true
```

<a id="sym-1165490"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetGroupMethod

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 274 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::SetGroupMethod(EAnimSyncMethod InMethod)
```

AST · строки 274–274

```
274 Записывает в Method значение InMethod
274 Возвращает true
```

<a id="sym-1165491"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 275 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

AST · строки 275–275

```
275 Записывает в bIgnoreForRelevancyTest значение bInIgnoreForRelevancyTest
275 Возвращает true
```

<a id="sym-1165492"></a>

## FAnimNode_SequenceEvaluator_Standalone::ShouldUseExplicitFrame

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 277 · function

```
bool FAnimNode_SequenceEvaluator_Standalone::ShouldUseExplicitFrame() const
```

AST · строки 277–277

```
277 Возвращает bUseExplicitFrame
```

<a id="sym-1165493"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetShouldUseExplicitFrame

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 278 · function

```
void FAnimNode_SequenceEvaluator_Standalone::SetShouldUseExplicitFrame(bool bFlag)
```

Выполняет присваивание bUseExplicitFrame из bFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–278

```
278 Записывает в bUseExplicitFrame значение bFlag
```

<a id="sym-1165494"></a>

## FAnimNode_SequenceEvaluator_Standalone::SetExplicitFrame

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 279 · function

```
void FAnimNode_SequenceEvaluator_Standalone::SetExplicitFrame(int32 InFrame)
```

Выполняет присваивание ExplicitFrame из InFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–279

```
279 Записывает в ExplicitFrame значение InFrame
```

<a id="sym-1165495"></a>

## FAnimNode_SequenceEvaluator_Standalone::GetExplicitFrame

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_SequenceEvaluator.h, строка 280 · function

```
int32 FAnimNode_SequenceEvaluator_Standalone::GetExplicitFrame() const
```

AST · строки 280–280

```
280 Возвращает ExplicitFrame
```

<a id="sym-1165496"></a>

## FAnimNode_Slot::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Slot.h, строка 17 · prototype

```
FAnimNode_Slot::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165497"></a>

## FAnimNode_Slot::PostEvaluateSourcePose

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Slot.h, строка 32 · function

```
void FAnimNode_Slot::PostEvaluateSourcePose(FPoseContext & SourceContext)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1165498"></a>

## FAnimNode_Slot::FAnimNode_Slot

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Slot.h, строка 38 · prototype

```
FAnimNode_Slot::FAnimNode_Slot()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164480)

<a id="sym-1165499"></a>

## FAnimNode_Slot::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Slot.h, строка 41 · prototype

```
void FAnimNode_Slot::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164475)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165500"></a>

## FAnimNode_Slot::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Slot.h, строка 42 · prototype

```
void FAnimNode_Slot::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164476)

<a id="sym-1165501"></a>

## FAnimNode_Slot::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Slot.h, строка 43 · prototype

```
void FAnimNode_Slot::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164477)

<a id="sym-1165502"></a>

## FAnimNode_Slot::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Slot.h, строка 44 · prototype

```
void FAnimNode_Slot::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164478)

<a id="sym-1165503"></a>

## FAnimNode_Slot::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Slot.h, строка 45 · prototype

```
void FAnimNode_Slot::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164479)

<a id="sym-1165504"></a>

## FAnimNode_Sync::GetGroupName

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Sync.h, строка 19 · function

```
FName FAnimNode_Sync::GetGroupName() const
```

AST · строки 19–19

```
19 Возвращает GroupName
```

<a id="sym-1165505"></a>

## FAnimNode_Sync::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Sync.h, строка 35 · prototype

```
void FAnimNode_Sync::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164481)

Комментарий исходника

```
FAnimNode_Base
```

<a id="sym-1165506"></a>

## FAnimNode_Sync::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Sync.h, строка 36 · prototype

```
void FAnimNode_Sync::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164482)

<a id="sym-1165507"></a>

## FAnimNode_Sync::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Sync.h, строка 37 · prototype

```
void FAnimNode_Sync::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164483)

<a id="sym-1165508"></a>

## FAnimNode_Sync::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Sync.h, строка 38 · prototype

```
void FAnimNode_Sync::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164484)

<a id="sym-1165509"></a>

## FAnimNode_Sync::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_Sync.h, строка 39 · prototype

```
void FAnimNode_Sync::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164485)

<a id="sym-1165510"></a>

## FAnimNode_TwoWayBlend::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_TwoWayBlend.h, строка 15 · prototype

```
FAnimNode_TwoWayBlend::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165511"></a>

## FAnimNode_TwoWayBlend::FAnimNode_TwoWayBlend

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_TwoWayBlend.h, строка 69 · function

```
FAnimNode_TwoWayBlend::FAnimNode_TwoWayBlend()
```

AST · строки 69–80

```
70 Инициализирует — : AlphaInputType(EAnimAlphaInputType::Float) , bAlphaBoolEnabled(true) , bAIsRelevant(false) , bBIsRelevant(false) , bResetChildOnActivation(false) , bAlwaysUpdateChildren(false) , Alpha(0.0f) , AlphaCurveName(NAME_None) , InternalBlendAlpha(0.0f)
79 Пустое тело функции.
```

<a id="sym-1165512"></a>

## FAnimNode_TwoWayBlend::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_TwoWayBlend.h, строка 83 · prototype

```
void FAnimNode_TwoWayBlend::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164486)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165513"></a>

## FAnimNode_TwoWayBlend::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_TwoWayBlend.h, строка 84 · prototype

```
void FAnimNode_TwoWayBlend::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164487)

<a id="sym-1165514"></a>

## FAnimNode_TwoWayBlend::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_TwoWayBlend.h, строка 85 · prototype

```
void FAnimNode_TwoWayBlend::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164488)

<a id="sym-1165515"></a>

## FAnimNode_TwoWayBlend::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_TwoWayBlend.h, строка 86 · prototype

```
void FAnimNode_TwoWayBlend::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164489)

<a id="sym-1165516"></a>

## FAnimNode_TwoWayBlend::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/AnimNodes/AnimNode_TwoWayBlend.h, строка 87 · prototype

```
void FAnimNode_TwoWayBlend::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164490)

<a id="sym-1165517"></a>

## UAnimNotify_PlayMontageNotify::BranchingPointNotify

Source/Runtime/AnimGraphRuntime/Public/AnimNotifies/AnimNotify_PlayMontageNotify.h, строка 19 · prototype

```
void UAnimNotify_PlayMontageNotify::BranchingPointNotify(FBranchingPointNotifyPayload & BranchingPointPayload)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164492)

<a id="sym-1165518"></a>

## UAnimNotify_PlayMontageNotify::GetNotifyName_Implementation

Source/Runtime/AnimGraphRuntime/Public/AnimNotifies/AnimNotify_PlayMontageNotify.h, строка 21 · prototype

```
FString UAnimNotify_PlayMontageNotify::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164493)

<a id="sym-1165519"></a>

## UAnimNotify_PlayMontageNotify::CanBePlaced

Source/Runtime/AnimGraphRuntime/Public/AnimNotifies/AnimNotify_PlayMontageNotify.h, строка 24 · prototype

```
bool UAnimNotify_PlayMontageNotify::CanBePlaced(UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164494)

<a id="sym-1165520"></a>

## UAnimNotify_PlayMontageNotifyWindow::BranchingPointNotifyBegin

Source/Runtime/AnimGraphRuntime/Public/AnimNotifies/AnimNotify_PlayMontageNotify.h, строка 44 · prototype

```
void UAnimNotify_PlayMontageNotifyWindow::BranchingPointNotifyBegin(FBranchingPointNotifyPayload & BranchingPointPayload)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164496)

<a id="sym-1165521"></a>

## UAnimNotify_PlayMontageNotifyWindow::BranchingPointNotifyEnd

Source/Runtime/AnimGraphRuntime/Public/AnimNotifies/AnimNotify_PlayMontageNotify.h, строка 45 · prototype

```
void UAnimNotify_PlayMontageNotifyWindow::BranchingPointNotifyEnd(FBranchingPointNotifyPayload & BranchingPointPayload)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164497)

<a id="sym-1165522"></a>

## UAnimNotify_PlayMontageNotifyWindow::GetNotifyName_Implementation

Source/Runtime/AnimGraphRuntime/Public/AnimNotifies/AnimNotify_PlayMontageNotify.h, строка 47 · prototype

```
FString UAnimNotify_PlayMontageNotifyWindow::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164498)

<a id="sym-1165523"></a>

## UAnimNotify_PlayMontageNotifyWindow::CanBePlaced

Source/Runtime/AnimGraphRuntime/Public/AnimNotifies/AnimNotify_PlayMontageNotify.h, строка 50 · prototype

```
bool UAnimNotify_PlayMontageNotifyWindow::CanBePlaced(UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164499)

<a id="sym-1165524"></a>

## UAnimSequencerInstance::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 25 · prototype

```
void UAnimSequencerInstance::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InPosition,float Weight,bool bFireNotifies)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164502)

Комментарий исходника

```
Update an animation sequence player in this instance
```

<a id="sym-1165525"></a>

## UAnimSequencerInstance::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 26 · prototype

```
void UAnimSequencerInstance::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InFromPosition,float InToPosition,float Weight,bool bFireNotifies)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164503)

<a id="sym-1165526"></a>

## UAnimSequencerInstance::UpdateAnimTrackWithRootMotion

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 28 · prototype

```
void UAnimSequencerInstance::UpdateAnimTrackWithRootMotion(const FAnimSequencerData & InAnimSequencerData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164504)

<a id="sym-1165527"></a>

## UAnimSequencerInstance::ConstructNodes

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 31 · prototype

```
void UAnimSequencerInstance::ConstructNodes()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164505)

Комментарий исходника

```
Construct all nodes in this instance
```

<a id="sym-1165528"></a>

## UAnimSequencerInstance::ResetNodes

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 34 · prototype

```
void UAnimSequencerInstance::ResetNodes()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164506)

Комментарий исходника

```
Reset all nodes in this instance
```

<a id="sym-1165529"></a>

## UAnimSequencerInstance::ResetPose

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 37 · prototype

```
void UAnimSequencerInstance::ResetPose()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164507)

Комментарий исходника

```
Reset the pose for this instance
```

<a id="sym-1165530"></a>

## UAnimSequencerInstance::SavePose

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 40 · prototype

```
void UAnimSequencerInstance::SavePose()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164508)

Комментарий исходника

```
Saved the named pose to restore after
```

<a id="sym-1165531"></a>

## UAnimSequencerInstance::GetSourceAnimInstance

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 42 · function

```
UAnimInstance * UAnimSequencerInstance::GetSourceAnimInstance()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 42–42

```
42 Возвращает this
```

<a id="sym-1165532"></a>

## UAnimSequencerInstance::SetSourceAnimInstance

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 43 · function

```
void UAnimSequencerInstance::SetSourceAnimInstance(UAnimInstance * SourceAnimInstance)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает ensure(false)
```

<a id="sym-1165533"></a>

## UAnimSequencerInstance::DoesSupportDifferentSourceAnimInstance

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 44 · function

```
bool UAnimSequencerInstance::DoesSupportDifferentSourceAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1165534"></a>

## UAnimSequencerInstance::CreateAnimInstanceProxy

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstance.h, строка 48 · prototype

```
FAnimInstanceProxy * UAnimSequencerInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164501)

Комментарий исходника

```
UAnimInstance interface
```

<a id="sym-1165535"></a>

## FSequencerPlayerBase::FSequencerPlayerBase

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 28 · function

```
FSequencerPlayerBase::FSequencerPlayerBase()
```

AST · строки 28–31

```
29 Инициализирует — : PoseIndex(INDEX_NONE) , bAdditive(false)
31 Пустое тело функции.
```

<a id="sym-1165536"></a>

## FSequencerPlayerBase::IsOfType

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 34 · function

```
bool FSequencerPlayerBase::IsOfType() const
```

AST · строки 34–37

```
36 Возвращает IsOfTypeImpl(TType::GetTypeId())
```

<a id="sym-1165537"></a>

## FSequencerPlayerBase::~FSequencerPlayerBase

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 40 · prototype

```
FSequencerPlayerBase::~FSequencerPlayerBase()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165538"></a>

## FSequencerPlayerBase::IsOfTypeImpl

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 53 · function

```
bool FSequencerPlayerBase::IsOfTypeImpl(const FName & Type) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-1165539"></a>

## FRootMotionOverride::FRootMotionOverride

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 64 · function

```
FRootMotionOverride::FRootMotionOverride()
```

AST · строки 64–65

```
64 Инициализирует — :bBlendFirstChildOfRoot(false), ChildBoneIndex(INDEX_NONE), RootMotion(FTransform::Identity), PreviousTransform(FTransform::Identity)
65 Пустое тело функции.
```

<a id="sym-1165540"></a>

## FAnimSequencerData::FAnimSequencerData

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 75 · function

```
FAnimSequencerData::FAnimSequencerData(UAnimSequenceBase * InAnimSequence,int32 InSequenceId,const TOptional<FRootMotionOverride> & InRootMotion,float InFromPosition,float InToPosition,float InWeight,bool bInFireNotifies,ESwapRootBone InSwapRootBone,TOptional<FTransform> InInitialTransform,UMirrorDataTable * InMirrorDataTable)
```

AST · строки 75–87

```
76 Инициализирует — : AnimSequence(InAnimSequence) , SequenceId(InSequenceId) , RootMotion(InRootMotion) , FromPosition(InFromPosition) , ToPosition(InToPosition) , Weight(InWeight) , bFireNotifies(bInFireNotifies) , SwapRootBone(InSwapRootBone) , InitialTransform(InInitialTransform) , MirrorDataTable(InMirrorDataTable)
86 Пустое тело функции.
```

<a id="sym-1165541"></a>

## FSequencerPlayerAnimSequence::SEQUENCER_INSTANCE_PLAYER_TYPE

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 109 · prototype

```
FSequencerPlayerAnimSequence::SEQUENCER_INSTANCE_PLAYER_TYPE(FSequencerPlayerAnimSequence,FSequencerPlayerBase)
```

[Одноимённые определения макроса](macros.md#macro-1775)

<a id="sym-1165542"></a>

## FAnimSequencerInstanceProxy::FAnimSequencerInstanceProxy

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 122 · function

```
FAnimSequencerInstanceProxy::FAnimSequencerInstanceProxy()
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-1165543"></a>

## FAnimSequencerInstanceProxy::FAnimSequencerInstanceProxy

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 126 · function

```
FAnimSequencerInstanceProxy::FAnimSequencerInstanceProxy(UAnimInstance * InAnimInstance)
```

AST · строки 126–129

```
127 Инициализирует — : FAnimInstanceProxy(InAnimInstance)
128 Пустое тело функции.
```

<a id="sym-1165544"></a>

## FAnimSequencerInstanceProxy::~FAnimSequencerInstanceProxy

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 131 · prototype

```
FAnimSequencerInstanceProxy::~FAnimSequencerInstanceProxy()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164518)

<a id="sym-1165545"></a>

## FAnimSequencerInstanceProxy::Initialize

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 134 · prototype

```
void FAnimSequencerInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164509)

Комментарий исходника

```
FAnimInstanceProxy interface
```

<a id="sym-1165546"></a>

## FAnimSequencerInstanceProxy::Evaluate

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 135 · prototype

```
bool FAnimSequencerInstanceProxy::Evaluate(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164510)

<a id="sym-1165547"></a>

## FAnimSequencerInstanceProxy::PostEvaluate

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 136 · prototype

```
void FAnimSequencerInstanceProxy::PostEvaluate(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164511)

<a id="sym-1165548"></a>

## FAnimSequencerInstanceProxy::UpdateAnimationNode

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 137 · prototype

```
void FAnimSequencerInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164512)

<a id="sym-1165549"></a>

## FAnimSequencerInstanceProxy::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 140 · prototype

```
void FAnimSequencerInstanceProxy::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId,float InPosition,float Weight,bool bFireNotifies)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164520)

Комментарий исходника

```
Update an animation sequence player in this instance
```

<a id="sym-1165550"></a>

## FAnimSequencerInstanceProxy::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 141 · prototype

```
void FAnimSequencerInstanceProxy::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId,TOptional<float> InFromPosition,float InToPosition,float Weight,bool bFireNotifies)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164521)

<a id="sym-1165551"></a>

## FAnimSequencerInstanceProxy::UpdateAnimTrackWithRootMotion

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 143 · prototype

```
void FAnimSequencerInstanceProxy::UpdateAnimTrackWithRootMotion(const FAnimSequencerData & InAnimSequencerData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164522)

<a id="sym-1165552"></a>

## FAnimSequencerInstanceProxy::ResetNodes

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 146 · prototype

```
void FAnimSequencerInstanceProxy::ResetNodes()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164517)

Комментарий исходника

```
Reset all nodes in this instance
```

<a id="sym-1165553"></a>

## FAnimSequencerInstanceProxy::ResetPose

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 149 · prototype

```
void FAnimSequencerInstanceProxy::ResetPose()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164516)

Комментарий исходника

```
Reset the pose in this instance
```

<a id="sym-1165554"></a>

## FAnimSequencerInstanceProxy::ConstructNodes

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 152 · prototype

```
void FAnimSequencerInstanceProxy::ConstructNodes()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164513)

Комментарий исходника

```
Construct and link the base part of the blend tree
```

<a id="sym-1165555"></a>

## FAnimSequencerInstanceProxy::AddReferencedObjects

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 154 · prototype

```
void FAnimSequencerInstanceProxy::AddReferencedObjects(UAnimInstance * InAnimInstance,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164514)

<a id="sym-1165556"></a>

## FAnimSequencerInstanceProxy::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 158 · prototype

```
void FAnimSequencerInstanceProxy::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId,const TOptional<FRootMotionOverride> & RootMomtionOverride,TOptional<float> InFromPosition,float InToPosition,float Weight,bool bFireNotifies,UMirrorDataTable * InMirrorDataTable)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164523)

<a id="sym-1165557"></a>

## FAnimSequencerInstanceProxy::FindPlayer

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 162 · function

```
Type * FAnimSequencerInstanceProxy::FindPlayer(uint32 SequenceId) const
```

AST · строки 162–171

```
164 Объявляет — FSequencerPlayerBase* Player = SequencerToPlayerMap.FindRef(SequenceId);
165 Если (Player && Player->IsOfType<Type>())
167   Возвращает static_cast<Type*>(Player)
170 Возвращает nullptr
```

<a id="sym-1165558"></a>

## FAnimSequencerInstanceProxy::InitAnimTrack

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 188 · prototype

```
void FAnimSequencerInstanceProxy::InitAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164519)

<a id="sym-1165559"></a>

## FAnimSequencerInstanceProxy::EnsureAnimTrack

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 189 · prototype

```
void FAnimSequencerInstanceProxy::EnsureAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164524)

<a id="sym-1165560"></a>

## FAnimSequencerInstanceProxy::ClearSequencePlayerAndMirrorMaps

Source/Runtime/AnimGraphRuntime/Public/AnimSequencerInstanceProxy.h, строка 190 · prototype

```
void FAnimSequencerInstanceProxy::ClearSequencePlayerAndMirrorMaps()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164515)

<a id="sym-1165561"></a>

## FAnimationCustomVersion::FAnimationCustomVersion

Source/Runtime/AnimGraphRuntime/Public/AnimationCustomVersion.h, строка 43 · function

```
FAnimationCustomVersion::FAnimationCustomVersion()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1165562"></a>

## UAnimationStateMachineLibrary::ConvertToAnimationStateResult

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 41 · prototype

```
void UAnimationStateMachineLibrary::ConvertToAnimationStateResult(const FAnimNodeReference & Node,FAnimationStateResultReference & AnimationState,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164526)

Комментарий исходника

```
Get an anim state reference from an anim node reference
```

<a id="sym-1165563"></a>

## UAnimationStateMachineLibrary::ConvertToAnimationStateResultPure

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 45 · function

```
void UAnimationStateMachineLibrary::ConvertToAnimationStateResultPure(const FAnimNodeReference & Node,FAnimationStateResultReference & AnimationState,bool & Result)
```

AST · строки 45–50

```
47 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
48 Вызывает ConvertToAnimationStateResult(Node, AnimationState, ConversionResult)
49 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1165564"></a>

## UAnimationStateMachineLibrary::ConvertToAnimationStateMachine

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 54 · prototype

```
void UAnimationStateMachineLibrary::ConvertToAnimationStateMachine(const FAnimNodeReference & Node,FAnimationStateMachineReference & AnimationState,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164527)

Комментарий исходника

```
Get an anim state machine from an anim node reference
```

<a id="sym-1165565"></a>

## UAnimationStateMachineLibrary::ConvertToAnimationStateMachinePure

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 59 · function

```
void UAnimationStateMachineLibrary::ConvertToAnimationStateMachinePure(const FAnimNodeReference & Node,FAnimationStateMachineReference & AnimationState,bool & Result)
```

AST · строки 59–64

```
61 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
62 Вызывает ConvertToAnimationStateMachine(Node, AnimationState, ConversionResult)
63 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1165566"></a>

## UAnimationStateMachineLibrary::IsStateBlendingIn

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 68 · prototype

```
bool UAnimationStateMachineLibrary::IsStateBlendingIn(const FAnimUpdateContext & UpdateContext,const FAnimationStateResultReference & Node)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164528)

Комментарий исходника

```
Returns whether the state the node belongs to is blending in
```

<a id="sym-1165567"></a>

## UAnimationStateMachineLibrary::IsStateBlendingOut

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 72 · prototype

```
bool UAnimationStateMachineLibrary::IsStateBlendingOut(const FAnimUpdateContext & UpdateContext,const FAnimationStateResultReference & Node)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164530)

Комментарий исходника

```
Returns whether the state the node belongs to is blending out
```

<a id="sym-1165568"></a>

## UAnimationStateMachineLibrary::SetState

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 77 · prototype

```
void UAnimationStateMachineLibrary::SetState(const FAnimUpdateContext & UpdateContext,const FAnimationStateMachineReference & Node,FName TargetState,float Duration,TEnumAsByte<ETransitionLogicType::Type> BlendType,UBlendProfile * BlendProfile,EAlphaBlendOption AlphaBlendOption,UCurveFloat * CustomBlendCurve)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164532)

Комментарий исходника

```
Manually set the current state of the state machine
NOTE: Custom blend type is not supported
```

<a id="sym-1165569"></a>

## UAnimationStateMachineLibrary::GetState

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 82 · prototype

```
FName UAnimationStateMachineLibrary::GetState(const FAnimUpdateContext & UpdateContext,const FAnimationStateMachineReference & Node)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164534)

Комментарий исходника

```
Returns the name of the current state of this state machine
```

<a id="sym-1165570"></a>

## UAnimationStateMachineLibrary::GetRelevantAnimTimeRemaining

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 86 · prototype

```
float UAnimationStateMachineLibrary::GetRelevantAnimTimeRemaining(const FAnimUpdateContext & UpdateContext,const FAnimationStateResultReference & Node)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164536)

Комментарий исходника

```
Returns the remaining animation time of the state's most relevant asset player
```

<a id="sym-1165571"></a>

## UAnimationStateMachineLibrary::GetRelevantAnimTimeRemainingFraction

Source/Runtime/AnimGraphRuntime/Public/AnimationStateMachineLibrary.h, строка 90 · prototype

```
float UAnimationStateMachineLibrary::GetRelevantAnimTimeRemainingFraction(const FAnimUpdateContext & UpdateContext,const FAnimationStateResultReference & Node)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164538)

Комментарий исходника

```
Returns the remaining animation time as a fraction of the duration for the state's most relevant asset player
```

<a id="sym-1165572"></a>

## UBlendListBaseLibrary::ConvertToBlendListBase

Source/Runtime/AnimGraphRuntime/Public/BlendListBaseLibrary.h, строка 30 · prototype

```
FBlendListBaseReference UBlendListBaseLibrary::ConvertToBlendListBase(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164540)

Комментарий исходника

```
Get a blend list base context from an anim node context.
```

<a id="sym-1165573"></a>

## UBlendListBaseLibrary::ResetNode

Source/Runtime/AnimGraphRuntime/Public/BlendListBaseLibrary.h, строка 34 · prototype

```
void UBlendListBaseLibrary::ResetNode(const FBlendListBaseReference & BlendListBase)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164541)

Комментарий исходника

```
Reset target blend list node to that the next blend is executed from a blank state
```

<a id="sym-1165574"></a>

## UBlendSpaceLibrary::ConvertToBlendSpace

Source/Runtime/AnimGraphRuntime/Public/BlendSpaceLibrary.h, строка 32 · prototype

```
FBlendSpaceReference UBlendSpaceLibrary::ConvertToBlendSpace(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164544)

Комментарий исходника

```
Get a blend space context from an anim node context.
```

<a id="sym-1165575"></a>

## UBlendSpaceLibrary::ConvertToBlendSpacePure

Source/Runtime/AnimGraphRuntime/Public/BlendSpaceLibrary.h, строка 36 · function

```
void UBlendSpaceLibrary::ConvertToBlendSpacePure(const FAnimNodeReference & Node,FBlendSpaceReference & BlendSpace,bool & Result)
```

AST · строки 36–41

```
38 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
39 Записывает в BlendSpace значение ConvertToBlendSpace(Node, ConversionResult)
40 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1165576"></a>

## UBlendSpaceLibrary::GetPosition

Source/Runtime/AnimGraphRuntime/Public/BlendSpaceLibrary.h, строка 45 · prototype

```
FVector UBlendSpaceLibrary::GetPosition(const FBlendSpaceReference & BlendSpace)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164545)

Комментарий исходника

```
Get the current position of the blend space.
```

<a id="sym-1165577"></a>

## UBlendSpaceLibrary::GetFilteredPosition

Source/Runtime/AnimGraphRuntime/Public/BlendSpaceLibrary.h, строка 49 · prototype

```
FVector UBlendSpaceLibrary::GetFilteredPosition(const FBlendSpaceReference & BlendSpace)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164547)

Комментарий исходника

```
Get the current sample coordinates after going through the filtering.
```

<a id="sym-1165578"></a>

## UBlendSpaceLibrary::SnapToPosition

Source/Runtime/AnimGraphRuntime/Public/BlendSpaceLibrary.h, строка 53 · prototype

```
void UBlendSpaceLibrary::SnapToPosition(const FBlendSpaceReference & BlendSpace,FVector NewPosition)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164549)

Комментарий исходника

```
Forces the Position to the specified value
```

<a id="sym-1165579"></a>

## UBlendSpacePlayerLibrary::ConvertToBlendSpacePlayer

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 32 · prototype

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::ConvertToBlendSpacePlayer(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164552)

Комментарий исходника

```
Get a blend space player context from an anim node context.
```

<a id="sym-1165580"></a>

## UBlendSpacePlayerLibrary::ConvertToBlendSpacePlayerPure

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 36 · function

```
void UBlendSpacePlayerLibrary::ConvertToBlendSpacePlayerPure(const FAnimNodeReference & Node,FBlendSpacePlayerReference & BlendSpacePlayer,bool & Result)
```

AST · строки 36–41

```
38 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
39 Записывает в BlendSpacePlayer значение ConvertToBlendSpacePlayer(Node, ConversionResult)
40 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1165581"></a>

## UBlendSpacePlayerLibrary::SetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 45 · prototype

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetBlendSpace(const FBlendSpacePlayerReference & BlendSpacePlayer,UBlendSpace * BlendSpace)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164553)

Комментарий исходника

```
Set the current BlendSpace of the blend space player.
```

<a id="sym-1165582"></a>

## UBlendSpacePlayerLibrary::SetBlendSpaceWithInertialBlending

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 49 · prototype

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetBlendSpaceWithInertialBlending(const FAnimUpdateContext & UpdateContext,const FBlendSpacePlayerReference & BlendSpacePlayer,UBlendSpace * BlendSpace,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164555)

Комментарий исходника

```
Set the current BlendSpace of the blend space player with an interial blend time.
```

<a id="sym-1165583"></a>

## UBlendSpacePlayerLibrary::SetResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 53 · prototype

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetResetPlayTimeWhenBlendSpaceChanges(const FBlendSpacePlayerReference & BlendSpacePlayer,bool bReset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164557)

Комментарий исходника

```
Set whether the current play time should reset when BlendSpace changes of the blend space player.
```

<a id="sym-1165584"></a>

## UBlendSpacePlayerLibrary::SetPlayRate

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 57 · prototype

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetPlayRate(const FBlendSpacePlayerReference & BlendSpacePlayer,float PlayRate)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164559)

Комментарий исходника

```
Set the play rate of the blend space player.
```

<a id="sym-1165585"></a>

## UBlendSpacePlayerLibrary::SetLoop

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 61 · prototype

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetLoop(const FBlendSpacePlayerReference & BlendSpacePlayer,bool bLoop)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164561)

Комментарий исходника

```
Set the loop of the blend space player.
```

<a id="sym-1165586"></a>

## UBlendSpacePlayerLibrary::GetBlendSpace

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 65 · prototype

```
UBlendSpace * UBlendSpacePlayerLibrary::GetBlendSpace(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164563)

Комментарий исходника

```
Get the current BlendSpace of the blend space player.
```

<a id="sym-1165587"></a>

## UBlendSpacePlayerLibrary::GetPosition

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 69 · prototype

```
FVector UBlendSpacePlayerLibrary::GetPosition(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164565)

Комментарий исходника

```
Get the current position of the blend space player.
```

<a id="sym-1165588"></a>

## UBlendSpacePlayerLibrary::GetStartPosition

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 73 · prototype

```
float UBlendSpacePlayerLibrary::GetStartPosition(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164567)

Комментарий исходника

```
Get the current start position of the blend space player.
```

<a id="sym-1165589"></a>

## UBlendSpacePlayerLibrary::GetPlayRate

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 77 · prototype

```
float UBlendSpacePlayerLibrary::GetPlayRate(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164569)

Комментарий исходника

```
Get the current play rate of the blend space player.
```

<a id="sym-1165590"></a>

## UBlendSpacePlayerLibrary::GetLoop

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 81 · prototype

```
bool UBlendSpacePlayerLibrary::GetLoop(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164571)

Комментарий исходника

```
Get the current loop of the blend space player.
```

<a id="sym-1165591"></a>

## UBlendSpacePlayerLibrary::ShouldResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 85 · prototype

```
bool UBlendSpacePlayerLibrary::ShouldResetPlayTimeWhenBlendSpaceChanges(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164573)

Комментарий исходника

```
Get the current value of whether the current play time should reset when BlendSpace changes of the blend space player.
```

<a id="sym-1165592"></a>

## UBlendSpacePlayerLibrary::SnapToPosition

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 89 · prototype

```
void UBlendSpacePlayerLibrary::SnapToPosition(const FBlendSpacePlayerReference & BlendSpacePlayer,FVector NewPosition)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164575)

Комментарий исходника

```
Forces the Position to the specified value
```

<a id="sym-1165593"></a>

## UBlendSpacePlayerLibrary::SetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 93 · prototype

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetAccumulatedTime(const FBlendSpacePlayerReference & BlendSpacePlayer,float Time)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164577)

Комментарий исходника

```
Set the current accumulated time of the blend space player. For blend spaces, this is normalized (0 - 1)
```

<a id="sym-1165594"></a>

## UBlendSpacePlayerLibrary::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/BlendSpacePlayerLibrary.h, строка 97 · prototype

```
float UBlendSpacePlayerLibrary::GetAccumulatedTime(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164579)

Комментарий исходника

```
Gets the current accumulated time of the blend space player. For blend spaces, this is normalized (0 - 1)
```

<a id="sym-1165595"></a>

## FAnimPhysBoneRigidBody::FAnimPhysBoneRigidBody

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 65 · function

```
FAnimPhysBoneRigidBody::FAnimPhysBoneRigidBody(TArray<FAnimPhysShape> & Shapes,const FVector & Position,const FBoneReference & LinkedBone)
```

AST · строки 65–68

```
66 Инициализирует — : PhysBody(Shapes, Position) , BoundBone(LinkedBone)
68 Пустое тело функции.
```

<a id="sym-1165596"></a>

## FAnimPhysLinkedBody::FAnimPhysLinkedBody

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 77 · function

```
FAnimPhysLinkedBody::FAnimPhysLinkedBody(TArray<FAnimPhysShape> & Shapes,const FVector & Position,const FBoneReference & LinkedBone)
```

AST · строки 77–80

```
78 Инициализирует — : RigidBody(Shapes, Position, LinkedBone) , ParentBody(nullptr)
80 Пустое тело функции.
```

<a id="sym-1165597"></a>

## FAnimPhysConstraintSetup::FAnimPhysConstraintSetup

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 92 · function

```
FAnimPhysConstraintSetup::FAnimPhysConstraintSetup()
```

AST · строки 92–111

```
93 Инициализирует — : LinearXLimitType(AnimPhysLinearConstraintType::Limited) , LinearYLimitType(AnimPhysLinearConstraintType::Limited) , LinearZLimitType(AnimPhysLinearConstraintType::Limited) , bLinearFullyLocked(false) , LinearAxesMin(ForceInitToZero) , LinearAxesMax(ForceInitToZero) , AngularConstraintType(AnimPhysAngularConstraintType::Angular) , TwistAxis(AnimPhysTwistAxis::AxisX) , AngularTargetAxis(AnimPhysTwistAxis::AxisX) , ConeAngle(0.0f) #if WITH_EDITORONLY_DATA , AngularXAngle_DEPRECATED(0.0f) , AngularYAngle_DEPRECATED(0.0f) , AngularZAngle_DEPRECATED(0.0f) #endif , AngularLimitsMin(ForceInitToZero) , AngularLimitsMax(ForceInitToZero) , AngularTarget(ForceInitToZero)
111 Пустое тело функции.
```

<a id="sym-1165598"></a>

## FAnimPhysSphericalLimit::FAnimPhysSphericalLimit

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 215 · function

```
FAnimPhysSphericalLimit::FAnimPhysSphericalLimit()
```

AST · строки 215–219

```
216 Инициализирует — : SphereLocalOffset(FVector::ZeroVector) , LimitRadius(0.0f) , LimitType(ESphericalLimitType::Outer)
219 Пустое тело функции.
```

<a id="sym-1165599"></a>

## FAnimPhysBodyDefinition::FAnimPhysBodyDefinition

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 243 · function

```
FAnimPhysBodyDefinition::FAnimPhysBodyDefinition()
```

AST · строки 243–248

```
244 Инициализирует — : BoxExtents(10.0f, 10.0f, 10.0f) , LocalJointOffset(FVector::ZeroVector) , CollisionType(AnimPhysCollisionType::CoM) , SphereCollisionRadius(10.0f)
248 Пустое тело функции.
```

<a id="sym-1165600"></a>

## FAnimPhysBodyDefinition::operator =

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 250 · function

```
FAnimPhysBodyDefinition & FAnimPhysBodyDefinition::operator =(const FAnimPhysBodyDefinition & Other)
```

Границы Ctags · строки 250–260

```
252 Записывает в this->BoundBone значение Other.BoundBone
253 Записывает в this->BoxExtents значение Other.BoxExtents
254 Записывает в this->LocalJointOffset значение Other.LocalJointOffset
255 Записывает в this->ConstraintSetup значение Other.ConstraintSetup
256 Записывает в this->CollisionType значение Other.CollisionType
257 Записывает в this->SphereCollisionRadius значение Other.SphereCollisionRadius
259 Возвращает *this
```

<a id="sym-1165601"></a>

## FAnimConstraintOffsetPair::FAnimConstraintOffsetPair

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 288 · function

```
FAnimConstraintOffsetPair::FAnimConstraintOffsetPair(const FVector & InBody0Offset,const FVector InBody1Offset)
```

AST · строки 288–291

```
289 Инициализирует — : Body0Offset(InBody0Offset) , Body1Offset(InBody1Offset)
291 Пустое тело функции.
```

<a id="sym-1165602"></a>

## FAnimPhysSimSpaceSettings::FAnimPhysSimSpaceSettings

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 309 · prototype

```
FAnimPhysSimSpaceSettings::FAnimPhysSimSpaceSettings()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164596)

<a id="sym-1165603"></a>

## FAnimPhysSimSpaceSettings::~FAnimPhysSimSpaceSettings

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 311 · prototype

```
FAnimPhysSimSpaceSettings::~FAnimPhysSimSpaceSettings()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165604"></a>

## FAnimPhysSimSpaceSettings::FAnimPhysSimSpaceSettings

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 312 · prototype

```
FAnimPhysSimSpaceSettings::FAnimPhysSimSpaceSettings(FAnimPhysSimSpaceSettings const &)
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165605"></a>

## FAnimPhysSimSpaceSettings::operator =

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 313 · prototype

```
FAnimPhysSimSpaceSettings & FAnimPhysSimSpaceSettings::operator =(const FAnimPhysSimSpaceSettings &)
```

Явное объявление · строки 313–313

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1165606"></a>

## FAnimNode_AnimDynamics::FAnimNode_AnimDynamics

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 354 · prototype

```
FAnimNode_AnimDynamics::FAnimNode_AnimDynamics()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164597)

<a id="sym-1165607"></a>

## FAnimNode_AnimDynamics::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 561 · prototype

```
void FAnimNode_AnimDynamics::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164598)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165608"></a>

## FAnimNode_AnimDynamics::UpdateInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 562 · prototype

```
void FAnimNode_AnimDynamics::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164599)

<a id="sym-1165609"></a>

## FAnimNode_AnimDynamics::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 563 · prototype

```
void FAnimNode_AnimDynamics::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164604)

<a id="sym-1165610"></a>

## FAnimNode_AnimDynamics::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 564 · prototype

```
void FAnimNode_AnimDynamics::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164612)

<a id="sym-1165611"></a>

## FAnimNode_AnimDynamics::HasPreUpdate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 565 · function

```
bool FAnimNode_AnimDynamics::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 565–565

```
565 Возвращает true
```

<a id="sym-1165612"></a>

## FAnimNode_AnimDynamics::PreUpdate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 566 · prototype

```
void FAnimNode_AnimDynamics::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164622)

<a id="sym-1165613"></a>

## FAnimNode_AnimDynamics::NeedsDynamicReset

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 567 · function

```
bool FAnimNode_AnimDynamics::NeedsDynamicReset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 567–567

```
567 Возвращает true
```

<a id="sym-1165614"></a>

## FAnimNode_AnimDynamics::ResetDynamics

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 568 · function

```
void FAnimNode_AnimDynamics::ResetDynamics(ETeleportType InTeleportType)
```

Передаёт управление RequestInitialise с аргументами InTeleportType. Сам вызов записан как отдельная инструкция.

AST · строки 568–568

```
568 Вызывает RequestInitialise(InTeleportType)
```

<a id="sym-1165615"></a>

## FAnimNode_AnimDynamics::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 569 · prototype

```
int32 FAnimNode_AnimDynamics::GetLODThreshold() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164623)

<a id="sym-1165616"></a>

## FAnimNode_AnimDynamics::RequestInitialise

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 572 · prototype

```
void FAnimNode_AnimDynamics::RequestInitialise(ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164618)

<a id="sym-1165617"></a>

## FAnimNode_AnimDynamics::InitPhysics

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 573 · prototype

```
void FAnimNode_AnimDynamics::InitPhysics(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164619)

<a id="sym-1165618"></a>

## FAnimNode_AnimDynamics::TermPhysics

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 574 · prototype

```
void FAnimNode_AnimDynamics::TermPhysics()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164620)

<a id="sym-1165619"></a>

## FAnimNode_AnimDynamics::UpdateChainPhysicsBodyDefinitions

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 576 · prototype

```
void FAnimNode_AnimDynamics::UpdateChainPhysicsBodyDefinitions(const FReferenceSkeleton & ReferenceSkeleton)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164608)

<a id="sym-1165620"></a>

## FAnimNode_AnimDynamics::ValidateChainPhysicsBodyDefinitions

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 577 · prototype

```
void FAnimNode_AnimDynamics::ValidateChainPhysicsBodyDefinitions(const FReferenceSkeleton & ReferenceSkeleton)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164607)

<a id="sym-1165621"></a>

## FAnimNode_AnimDynamics::FindChainBoneNames

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 578 · prototype

```
void FAnimNode_AnimDynamics::FindChainBoneNames(const FReferenceSkeleton & ReferenceSkeleton,TArray<FName> & ChainBoneNames)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164605)

<a id="sym-1165622"></a>

## FAnimNode_AnimDynamics::UpdateLimits

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 579 · prototype

```
void FAnimNode_AnimDynamics::UpdateLimits(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164621)

<a id="sym-1165623"></a>

## FAnimNode_AnimDynamics::GetNumBodies

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 581 · prototype

```
int32 FAnimNode_AnimDynamics::GetNumBodies() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164614)

<a id="sym-1165624"></a>

## FAnimNode_AnimDynamics::GetPhysBody

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 582 · prototype

```
const FAnimPhysRigidBody & FAnimNode_AnimDynamics::GetPhysBody(int32 BodyIndex) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164615)

<a id="sym-1165625"></a>

## FAnimNode_AnimDynamics::GetBodyComponentSpaceTransform

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 584 · prototype

```
FTransform FAnimNode_AnimDynamics::GetBodyComponentSpaceTransform(const FAnimPhysRigidBody & Body,const USkeletalMeshComponent * const SkelComp) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164616)

<a id="sym-1165626"></a>

## FAnimNode_AnimDynamics::GetBodyLocalJointOffset

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 589 · prototype

```
FVector FAnimNode_AnimDynamics::GetBodyLocalJointOffset(const int32 BodyIndex) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164617)

Комментарий исходника

```
Accessors for editor code (mainly for visualization functions)
```

<a id="sym-1165627"></a>

## FAnimNode_AnimDynamics::ShouldDoPhysicsUpdate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 596 · prototype

```
bool FAnimNode_AnimDynamics::ShouldDoPhysicsUpdate() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164632)

<a id="sym-1165628"></a>

## FAnimNode_AnimDynamics::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 601 · prototype

```
void FAnimNode_AnimDynamics::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164611)

Комментарий исходника

```
FAnimNode_SkeletalControlBase protected interface
```

<a id="sym-1165629"></a>

## FAnimNode_AnimDynamics::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 602 · prototype

```
bool FAnimNode_AnimDynamics::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164613)

<a id="sym-1165630"></a>

## FAnimNode_AnimDynamics::GetBoneTransformInSimSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 607 · prototype

```
FTransform FAnimNode_AnimDynamics::GetBoneTransformInSimSpace(FComponentSpacePoseContext & Output,const FCompactPoseBoneIndex & BoneIndex) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164624)

Комментарий исходника

```
Given a bone index, get it's transform in the currently selected simulation space
```

<a id="sym-1165631"></a>

## FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 610 · prototype

```
FTransform FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace(AnimPhysSimSpaceType SimSpace,FComponentSpacePoseContext & Output,const FTransform & InSimTransform) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164625)

Комментарий исходника

```
Given a transform in simulation space, convert it back to component space
```

<a id="sym-1165632"></a>

## FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 611 · prototype

```
FTransform FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace(AnimPhysSimSpaceType SimSpace,FComponentSpacePoseContext & Output,const FTransform & InSimTransform,const FTransform & InCompWorldSpaceTM,const FTransform & InActorWorldSpaceTM) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164626)

<a id="sym-1165633"></a>

## FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 612 · prototype

```
FTransform FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace(AnimPhysSimSpaceType SimSpace,const USkeletalMeshComponent * const SkelComp,const FTransform & InSimTransform) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164627)

<a id="sym-1165634"></a>

## FAnimNode_AnimDynamics::GetSimToWorldSpaceTransform

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 614 · prototype

```
FTransform FAnimNode_AnimDynamics::GetSimToWorldSpaceTransform(AnimPhysSimSpaceType SimSpace,FComponentSpacePoseContext & Output) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164601)

<a id="sym-1165635"></a>

## FAnimNode_AnimDynamics::GetSimSpaceTransformFromComponentSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 617 · prototype

```
FTransform FAnimNode_AnimDynamics::GetSimSpaceTransformFromComponentSpace(AnimPhysSimSpaceType SimSpace,FComponentSpacePoseContext & Output,const FTransform & InComponentTransform) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164628)

Комментарий исходника

```
Given a transform in component space, convert it to the current sim space
```

<a id="sym-1165636"></a>

## FAnimNode_AnimDynamics::TransformWorldVectorToSimSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 620 · prototype

```
FVector FAnimNode_AnimDynamics::TransformWorldVectorToSimSpace(FComponentSpacePoseContext & Output,const FVector & InVec) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164629)

Комментарий исходника

```
Given a world-space vector, convert it into the current simulation space
```

<a id="sym-1165637"></a>

## FAnimNode_AnimDynamics::TransformWorldVectorToSimSpaceScaled

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 622 · prototype

```
FVector FAnimNode_AnimDynamics::TransformWorldVectorToSimSpaceScaled(FComponentSpacePoseContext & Output,const FVector & InVec) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164630)

<a id="sym-1165638"></a>

## FAnimNode_AnimDynamics::ConvertSimulationSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 624 · prototype

```
void FAnimNode_AnimDynamics::ConvertSimulationSpace(FComponentSpacePoseContext & Output,AnimPhysSimSpaceType From,AnimPhysSimSpaceType To) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164631)

<a id="sym-1165639"></a>

## FAnimNode_AnimDynamics::CalculateSimulationSpaceMotion

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 626 · prototype

```
void FAnimNode_AnimDynamics::CalculateSimulationSpaceMotion(AnimPhysSimSpaceType Space,FAnimPhysSimSpaceSettings Settings,FComponentSpacePoseContext & Output,const float Dt,FVector & SpaceAngularVel,FVector & SpaceAngularAcc)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164602)

<a id="sym-1165640"></a>

## FAnimNode_AnimDynamics::UpdateBodyScaling

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 629 · prototype

```
void FAnimNode_AnimDynamics::UpdateBodyScaling(const int32 BodyIndex,float Scale) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164603)

<a id="sym-1165641"></a>

## FAnimNode_AnimDynamics::DrawBodies

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 695 · prototype

```
void FAnimNode_AnimDynamics::DrawBodies(FComponentSpacePoseContext & InContext,const TArray<FAnimPhysRigidBody * > & InBodies)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164594)

<a id="sym-1165642"></a>

## FAnimNode_AnimDynamics::IsAnimDynamicsSystemEnabledFor

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_AnimDynamics.h, строка 700 · prototype

```
bool FAnimNode_AnimDynamics::IsAnimDynamicsSystemEnabledFor(int32 InLOD)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164600)

<a id="sym-1165643"></a>

## FAngularRangeLimit::FAngularRangeLimit

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 19 · function

```
FAngularRangeLimit::FAngularRangeLimit()
```

AST · строки 19–22

```
20 Инициализирует — : LimitMin(-180, -180, -180) , LimitMax(+180, +180, +180)
22 Пустое тело функции.
```

<a id="sym-1165644"></a>

## FAnimNode_ApplyLimits::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 37 · prototype

```
FAnimNode_ApplyLimits::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165645"></a>

## FAnimNode_ApplyLimits::FAnimNode_ApplyLimits

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 39 · prototype

```
FAnimNode_ApplyLimits::FAnimNode_ApplyLimits()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164633)

<a id="sym-1165646"></a>

## FAnimNode_ApplyLimits::RecalcLimits

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 47 · prototype

```
void FAnimNode_ApplyLimits::RecalcLimits()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164637)

<a id="sym-1165647"></a>

## FAnimNode_ApplyLimits::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 50 · prototype

```
void FAnimNode_ApplyLimits::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164634)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165648"></a>

## FAnimNode_ApplyLimits::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 51 · prototype

```
void FAnimNode_ApplyLimits::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164638)

<a id="sym-1165649"></a>

## FAnimNode_ApplyLimits::NeedsOnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 52 · function

```
bool FAnimNode_ApplyLimits::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1165650"></a>

## FAnimNode_ApplyLimits::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 56 · prototype

```
void FAnimNode_ApplyLimits::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164635)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165651"></a>

## FAnimNode_ApplyLimits::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 57 · prototype

```
bool FAnimNode_ApplyLimits::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164636)

<a id="sym-1165652"></a>

## FAnimNode_ApplyLimits::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ApplyLimits.h, строка 62 · prototype

```
void FAnimNode_ApplyLimits::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164639)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165653"></a>

## FAnimNode_BoneDrivenController::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_BoneDrivenController.h, строка 48 · prototype

```
FAnimNode_BoneDrivenController::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165654"></a>

## FAnimNode_BoneDrivenController::FAnimNode_BoneDrivenController

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_BoneDrivenController.h, строка 150 · prototype

```
FAnimNode_BoneDrivenController::FAnimNode_BoneDrivenController()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164640)

<a id="sym-1165655"></a>

## FAnimNode_BoneDrivenController::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_BoneDrivenController.h, строка 153 · prototype

```
void FAnimNode_BoneDrivenController::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164641)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165656"></a>

## FAnimNode_BoneDrivenController::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_BoneDrivenController.h, строка 157 · prototype

```
void FAnimNode_BoneDrivenController::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164642)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165657"></a>

## FAnimNode_BoneDrivenController::EvaluateComponentSpaceInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_BoneDrivenController.h, строка 158 · prototype

```
void FAnimNode_BoneDrivenController::EvaluateComponentSpaceInternal(FComponentSpacePoseContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164643)

<a id="sym-1165658"></a>

## FAnimNode_BoneDrivenController::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_BoneDrivenController.h, строка 159 · prototype

```
bool FAnimNode_BoneDrivenController::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164645)

<a id="sym-1165659"></a>

## FAnimNode_BoneDrivenController::ConvertTargetComponentToBits

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_BoneDrivenController.h, строка 164 · prototype

```
void FAnimNode_BoneDrivenController::ConvertTargetComponentToBits()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164646)

Комментарий исходника

```
Upgrade a node from the output enum to the output bits (change made in FAnimationCustomVersion::BoneDrivenControllerMatchingMaya)
```

<a id="sym-1165660"></a>

## FAnimNode_BoneDrivenController::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_BoneDrivenController.h, строка 170 · prototype

```
void FAnimNode_BoneDrivenController::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164647)

Комментарий исходника

```
FAnimNode_SkeletalControlBase protected interface
```

<a id="sym-1165661"></a>

## FAnimNode_BoneDrivenController::ExtractSourceValue

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_BoneDrivenController.h, строка 173 · prototype

```
const double FAnimNode_BoneDrivenController::ExtractSourceValue(const FTransform & InCurrentBoneTransform,const FTransform & InRefPoseBoneTransform)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164644)

Комментарий исходника

```
Extracts the value used to drive the target bone or parameter
```

<a id="sym-1165662"></a>

## FAnimNode_CCDIK::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CCDIK.h, строка 16 · prototype

```
FAnimNode_CCDIK::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165663"></a>

## FAnimNode_CCDIK::FAnimNode_CCDIK

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CCDIK.h, строка 60 · prototype

```
FAnimNode_CCDIK::FAnimNode_CCDIK()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164648)

<a id="sym-1165664"></a>

## FAnimNode_CCDIK::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CCDIK.h, строка 63 · prototype

```
void FAnimNode_CCDIK::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164655)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165665"></a>

## FAnimNode_CCDIK::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CCDIK.h, строка 67 · prototype

```
void FAnimNode_CCDIK::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164651)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165666"></a>

## FAnimNode_CCDIK::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CCDIK.h, строка 68 · prototype

```
bool FAnimNode_CCDIK::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164652)

<a id="sym-1165667"></a>

## FAnimNode_CCDIK::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CCDIK.h, строка 73 · prototype

```
void FAnimNode_CCDIK::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164654)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165668"></a>

## FAnimNode_CCDIK::GetCurrentLocation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CCDIK.h, строка 77 · prototype

```
FVector FAnimNode_CCDIK::GetCurrentLocation(FCSPose<FCompactPose> & MeshBases,const FCompactPoseBoneIndex & BoneIndex)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164649)

Комментарий исходника

```
Convenience function to get current (pre-translation iteration) component space location of bone by bone index
```

<a id="sym-1165669"></a>

## FAnimNode_CCDIK::GetTargetTransform

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CCDIK.h, строка 79 · prototype

```
FTransform FAnimNode_CCDIK::GetTargetTransform(const FTransform & InComponentTransform,FCSPose<FCompactPose> & MeshBases,FBoneSocketTarget & InTarget,EBoneControlSpace Space,const FVector & InOffset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164650)

<a id="sym-1165670"></a>

## FAnimNode_CCDIK::ResizeRotationLimitPerJoints

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CCDIK.h, строка 87 · prototype

```
void FAnimNode_CCDIK::ResizeRotationLimitPerJoints(int32 NewSize)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164653)

Комментарий исходника

```
resize rotation limit array based on set up
```

<a id="sym-1165671"></a>

## FConstraint::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 28 · prototype

```
FConstraint::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165672"></a>

## FConstraint::Initialize

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 55 · function

```
void FConstraint::Initialize(const FBoneContainer & RequiredBones)
```

Передаёт управление TargetBone.Initialize с аргументами RequiredBones. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает TargetBone.Initialize(RequiredBones)
```

<a id="sym-1165673"></a>

## FConstraint::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 60 · function

```
bool FConstraint::IsValidToEvaluate(const FBoneContainer & RequiredBones) const
```

AST · строки 60–63

```
62 Возвращает TargetBone.IsValidToEvaluate(RequiredBones) && PerAxis.IsValid()
```

<a id="sym-1165674"></a>

## FConstraint::FConstraint

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 65 · function

```
FConstraint::FConstraint()
```

AST · строки 65–69

```
66 Инициализирует — : OffsetOption(EConstraintOffsetOption::Offset_RefPose) , TransformType(ETransformConstraintType::Translation) , ConstraintDataIndex(INDEX_NONE)
69 Пустое тело функции.
```

<a id="sym-1165675"></a>

## FAnimNode_Constraint::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 77 · prototype

```
FAnimNode_Constraint::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165676"></a>

## FAnimNode_Constraint::FAnimNode_Constraint

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 91 · prototype

```
FAnimNode_Constraint::FAnimNode_Constraint()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164656)

<a id="sym-1165677"></a>

## FAnimNode_Constraint::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 94 · prototype

```
void FAnimNode_Constraint::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164657)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165678"></a>

## FAnimNode_Constraint::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 98 · prototype

```
void FAnimNode_Constraint::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164658)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165679"></a>

## FAnimNode_Constraint::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 99 · prototype

```
bool FAnimNode_Constraint::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164659)

<a id="sym-1165680"></a>

## FAnimNode_Constraint::ConditionalDebugDraw

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 103 · prototype

```
void FAnimNode_Constraint::ConditionalDebugDraw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164661)

<a id="sym-1165681"></a>

## FAnimNode_Constraint::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Constraint.h, строка 108 · prototype

```
void FAnimNode_Constraint::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164660)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165682"></a>

## FAnimNode_CopyBone::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBone.h, строка 21 · prototype

```
FAnimNode_CopyBone::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165683"></a>

## FAnimNode_CopyBone::FAnimNode_CopyBone

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBone.h, строка 47 · prototype

```
FAnimNode_CopyBone::FAnimNode_CopyBone()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164662)

<a id="sym-1165684"></a>

## FAnimNode_CopyBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBone.h, строка 50 · prototype

```
void FAnimNode_CopyBone::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164663)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165685"></a>

## FAnimNode_CopyBone::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBone.h, строка 54 · prototype

```
void FAnimNode_CopyBone::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164664)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165686"></a>

## FAnimNode_CopyBone::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBone.h, строка 55 · prototype

```
bool FAnimNode_CopyBone::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164665)

<a id="sym-1165687"></a>

## FAnimNode_CopyBone::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBone.h, строка 60 · prototype

```
void FAnimNode_CopyBone::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164666)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165688"></a>

## FAnimNode_CopyBoneDelta::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBoneDelta.h, строка 29 · prototype

```
FAnimNode_CopyBoneDelta::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165689"></a>

## FAnimNode_CopyBoneDelta::FAnimNode_CopyBoneDelta

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBoneDelta.h, строка 58 · prototype

```
FAnimNode_CopyBoneDelta::FAnimNode_CopyBoneDelta()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164667)

<a id="sym-1165690"></a>

## FAnimNode_CopyBoneDelta::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBoneDelta.h, строка 61 · prototype

```
void FAnimNode_CopyBoneDelta::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164668)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165691"></a>

## FAnimNode_CopyBoneDelta::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBoneDelta.h, строка 65 · prototype

```
void FAnimNode_CopyBoneDelta::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164669)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165692"></a>

## FAnimNode_CopyBoneDelta::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBoneDelta.h, строка 66 · prototype

```
bool FAnimNode_CopyBoneDelta::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164670)

<a id="sym-1165693"></a>

## FAnimNode_CopyBoneDelta::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_CopyBoneDelta.h, строка 71 · prototype

```
void FAnimNode_CopyBoneDelta::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164671)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165694"></a>

## FAnimNode_Fabrik::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 23 · prototype

```
FAnimNode_Fabrik::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165695"></a>

## FAnimNode_Fabrik::FAnimNode_Fabrik

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 67 · prototype

```
FAnimNode_Fabrik::FAnimNode_Fabrik()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164672)

<a id="sym-1165696"></a>

## FAnimNode_Fabrik::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 70 · prototype

```
void FAnimNode_Fabrik::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164679)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165697"></a>

## FAnimNode_Fabrik::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 71 · prototype

```
void FAnimNode_Fabrik::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164680)

<a id="sym-1165698"></a>

## FAnimNode_Fabrik::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 75 · prototype

```
void FAnimNode_Fabrik::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164675)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165699"></a>

## FAnimNode_Fabrik::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 76 · prototype

```
bool FAnimNode_Fabrik::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164676)

<a id="sym-1165700"></a>

## FAnimNode_Fabrik::ConditionalDebugDraw

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 79 · prototype

```
void FAnimNode_Fabrik::ConditionalDebugDraw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164677)

<a id="sym-1165701"></a>

## FAnimNode_Fabrik::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 83 · prototype

```
void FAnimNode_Fabrik::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164678)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165702"></a>

## FAnimNode_Fabrik::GetCurrentLocation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 87 · prototype

```
FVector FAnimNode_Fabrik::GetCurrentLocation(FCSPose<FCompactPose> & MeshBases,const FCompactPoseBoneIndex & BoneIndex)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164673)

Комментарий исходника

```
Convenience function to get current (pre-translation iteration) component space location of bone by bone index
```

<a id="sym-1165703"></a>

## FAnimNode_Fabrik::GetTargetTransform

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Fabrik.h, строка 88 · prototype

```
FTransform FAnimNode_Fabrik::GetTargetTransform(const FTransform & InComponentTransform,FCSPose<FCompactPose> & MeshBases,FBoneSocketTarget & InTarget,EBoneControlSpace Space,const FTransform & InOffset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164674)

<a id="sym-1165704"></a>

## FAnimNode_HandIKRetargeting::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_HandIKRetargeting.h, строка 24 · prototype

```
FAnimNode_HandIKRetargeting::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165705"></a>

## FAnimNode_HandIKRetargeting::FAnimNode_HandIKRetargeting

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_HandIKRetargeting.h, строка 54 · prototype

```
FAnimNode_HandIKRetargeting::FAnimNode_HandIKRetargeting()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164681)

<a id="sym-1165706"></a>

## FAnimNode_HandIKRetargeting::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_HandIKRetargeting.h, строка 57 · prototype

```
void FAnimNode_HandIKRetargeting::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164682)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165707"></a>

## FAnimNode_HandIKRetargeting::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_HandIKRetargeting.h, строка 61 · prototype

```
void FAnimNode_HandIKRetargeting::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164683)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165708"></a>

## FAnimNode_HandIKRetargeting::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_HandIKRetargeting.h, строка 62 · prototype

```
bool FAnimNode_HandIKRetargeting::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164684)

<a id="sym-1165709"></a>

## FAnimNode_HandIKRetargeting::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_HandIKRetargeting.h, строка 67 · prototype

```
void FAnimNode_HandIKRetargeting::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164685)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165710"></a>

## FIKChainLink::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 19 · prototype

```
FIKChainLink::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165711"></a>

## FIKChainLink::FIKChainLink

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 29 · function

```
FIKChainLink::FIKChainLink()
```

AST · строки 29–36

```
30 Инициализирует — : Location(FVector::ZeroVector) , Length(0.0) , LinkAxisZ(FVector::ZeroVector) , RealBendDir(FVector::ZeroVector) , BaseBendDir(FVector::ZeroVector) , BoneName(NAME_None)
36 Пустое тело функции.
```

<a id="sym-1165712"></a>

## FIKChainLink::FIKChainLink

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 38 · function

```
FIKChainLink::FIKChainLink(FVector InLocation,double InLength)
```

AST · строки 38–45

```
39 Инициализирует — : Location(InLocation) , Length(InLength) , LinkAxisZ(FVector::ZeroVector) , RealBendDir(FVector::ZeroVector) , BaseBendDir(FVector::ZeroVector) , BoneName(NAME_None)
45 Пустое тело функции.
```

<a id="sym-1165713"></a>

## FIKChain::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 51 · prototype

```
FIKChain::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165714"></a>

## FIKChain::FIKChain

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 66 · function

```
FIKChain::FIKChain()
```

AST · строки 66–73

```
67 Инициализирует — : MyAnimInstanceProxy(nullptr) , TotalChainLength(0.0) , NumLinks(INDEX_NONE) , HingeRotationAxis(FVector::ZeroVector) , bEnableRotationLimit(false) , bInitialized(false)
73 Пустое тело функции.
```

<a id="sym-1165715"></a>

## FIKChain::InitializeFromLegData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 75 · prototype

```
void FIKChain::InitializeFromLegData(FAnimLegIKData & InLegData,FAnimInstanceProxy * InAnimInstanceProxy)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164696)

<a id="sym-1165716"></a>

## FIKChain::ReachTarget

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 76 · prototype

```
void FIKChain::ReachTarget(const FVector & InTargetLocation,double InReachPrecision,int32 InMaxIterations,float SoftPercentLength,float SoftAlpha)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164697)

<a id="sym-1165717"></a>

## FIKChain::ApplyTwistOffset

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 82 · prototype

```
void FIKChain::ApplyTwistOffset(const float InTwistOffsetDegrees)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164698)

<a id="sym-1165718"></a>

## FIKChain::GetMaximumReach

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 84 · function

```
double FIKChain::GetMaximumReach() const
```

AST · строки 84–87

```
86 Возвращает TotalChainLength
```

<a id="sym-1165719"></a>

## FIKChain::OrientAllLinksToDirection

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 90 · prototype

```
void FIKChain::OrientAllLinksToDirection(const FVector & InDirection)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164699)

<a id="sym-1165720"></a>

## FIKChain::SolveTwoBoneIK

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 91 · prototype

```
void FIKChain::SolveTwoBoneIK(const FVector & InTargetLocation)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164700)

<a id="sym-1165721"></a>

## FIKChain::SolveFABRIK

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 92 · prototype

```
void FIKChain::SolveFABRIK(const FVector & InTargetLocation,double InReachPrecision,int32 InMaxIterations)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164708)

<a id="sym-1165722"></a>

## FIKChain::FABRIK_ForwardReach

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 94 · prototype

```
void FIKChain::FABRIK_ForwardReach(const FVector & InTargetLocation,FIKChain & IKChain)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164705)

<a id="sym-1165723"></a>

## FIKChain::FABRIK_BackwardReach

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 95 · prototype

```
void FIKChain::FABRIK_BackwardReach(const FVector & InRootTargetLocation,FIKChain & IKChain)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164706)

<a id="sym-1165724"></a>

## FIKChain::FABRIK_ApplyLinkConstraints_Forward

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 96 · prototype

```
void FIKChain::FABRIK_ApplyLinkConstraints_Forward(FIKChain & IKChain,int32 LinkIndex)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164703)

<a id="sym-1165725"></a>

## FIKChain::FABRIK_ApplyLinkConstraints_Backward

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 97 · prototype

```
void FIKChain::FABRIK_ApplyLinkConstraints_Backward(FIKChain & IKChain,int32 LinkIndex)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164704)

<a id="sym-1165726"></a>

## FIKChain::DrawDebugIKChain

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 99 · prototype

```
void FIKChain::DrawDebugIKChain(const FIKChain & IKChain,const FColor & InColor)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164702)

<a id="sym-1165727"></a>

## FAnimLegIKDefinition::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 106 · prototype

```
FAnimLegIKDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165728"></a>

## FAnimLegIKDefinition::FAnimLegIKDefinition

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 144 · function

```
FAnimLegIKDefinition::FAnimLegIKDefinition()
```

AST · строки 144–152

```
145 Инициализирует — : NumBonesInLimb(2) , MinRotationAngle(15.f) , FootBoneForwardAxis(EAxis::Y) , HingeRotationAxis(EAxis::None) , bEnableRotationLimit(false) , bEnableKneeTwistCorrection(true) , TwistOffsetCurveName(NAME_None)
152 Пустое тело функции.
```

<a id="sym-1165729"></a>

## FAnimLegIKData::InitializeTransforms

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 173 · prototype

```
void FAnimLegIKData::InitializeTransforms(FAnimInstanceProxy * MyAnimInstanceProxy,FCSPose<FCompactPose> & MeshBases)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164691)

<a id="sym-1165730"></a>

## FAnimLegIKData::FAnimLegIKData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 175 · function

```
FAnimLegIKData::FAnimLegIKData()
```

AST · строки 175–181

```
176 Инициализирует — : IKFootTransform(FTransform::Identity) , LegDefPtr(nullptr) , IKFootBoneIndex(INDEX_NONE) , TwistOffsetDegrees(0.0f) , NumBones(INDEX_NONE)
181 Пустое тело функции.
```

<a id="sym-1165731"></a>

## FAnimNode_LegIK::FAnimNode_LegIK

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 189 · prototype

```
GENERATED_USTRUCT_BODY () FAnimNode_LegIK::FAnimNode_LegIK()
```

Реализация для этой записи пока не установлена.

<a id="sym-1165732"></a>

## FAnimNode_LegIK::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 218 · prototype

```
void FAnimNode_LegIK::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164687)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165733"></a>

## FAnimNode_LegIK::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 222 · prototype

```
void FAnimNode_LegIK::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164690)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165734"></a>

## FAnimNode_LegIK::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 223 · prototype

```
void FAnimNode_LegIK::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164692)

<a id="sym-1165735"></a>

## FAnimNode_LegIK::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 224 · prototype

```
bool FAnimNode_LegIK::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164710)

<a id="sym-1165736"></a>

## FAnimNode_LegIK::OrientLegTowardsIK

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 227 · prototype

```
bool FAnimNode_LegIK::OrientLegTowardsIK(FAnimLegIKData & InLegData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164695)

<a id="sym-1165737"></a>

## FAnimNode_LegIK::DoLegReachIK

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 228 · prototype

```
bool FAnimNode_LegIK::DoLegReachIK(FAnimLegIKData & InLegData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164701)

<a id="sym-1165738"></a>

## FAnimNode_LegIK::AdjustKneeTwist

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 229 · prototype

```
bool FAnimNode_LegIK::AdjustKneeTwist(FAnimLegIKData & InLegData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164709)

<a id="sym-1165739"></a>

## FAnimNode_LegIK::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LegIK.h, строка 233 · prototype

```
void FAnimNode_LegIK::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164712)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165740"></a>

## FAnimNode_LookAt::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 41 · prototype

```
FAnimNode_LookAt::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165741"></a>

## FAnimNode_LookAt::FAnimNode_LookAt

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 104 · prototype

```
FAnimNode_LookAt::FAnimNode_LookAt()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164713)

Комментарий исходника

```
in the future, it would be nice to have more options, -i.e. lag, interpolation speed
```

<a id="sym-1165742"></a>

## FAnimNode_LookAt::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 107 · prototype

```
void FAnimNode_LookAt::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164714)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165743"></a>

## FAnimNode_LookAt::UpdateInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 108 · prototype

```
void FAnimNode_LookAt::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164722)

<a id="sym-1165744"></a>

## FAnimNode_LookAt::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 109 · prototype

```
void FAnimNode_LookAt::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164723)

<a id="sym-1165745"></a>

## FAnimNode_LookAt::EvaluateComponentSpaceInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 113 · prototype

```
void FAnimNode_LookAt::EvaluateComponentSpaceInternal(FComponentSpacePoseContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164717)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165746"></a>

## FAnimNode_LookAt::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 114 · prototype

```
void FAnimNode_LookAt::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164716)

<a id="sym-1165747"></a>

## FAnimNode_LookAt::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 115 · prototype

```
bool FAnimNode_LookAt::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164718)

<a id="sym-1165748"></a>

## FAnimNode_LookAt::GetCachedTargetLocation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 118 · function

```
FVector FAnimNode_LookAt::GetCachedTargetLocation() const
```

AST · строки 118–118

```
118 Возвращает CachedCurrentTargetLocation
```

<a id="sym-1165749"></a>

## FAnimNode_LookAt::ConditionalDebugDraw

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 121 · prototype

```
void FAnimNode_LookAt::ConditionalDebugDraw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164719)

<a id="sym-1165750"></a>

## FAnimNode_LookAt::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 126 · prototype

```
void FAnimNode_LookAt::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164721)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165751"></a>

## FAnimNode_LookAt::AlphaToBlendType

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 130 · prototype

```
float FAnimNode_LookAt::AlphaToBlendType(float InAlpha,EInterpolationBlend::Type BlendType)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164715)

Комментарий исходника

```
Turn a linear interpolated alpha into the corresponding AlphaBlendType
```

<a id="sym-1165752"></a>

## FAnimNode_LookAt::ModifyPoseFromDeltaRotation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_LookAt.h, строка 154 · prototype

```
void FAnimNode_LookAt::ModifyPoseFromDeltaRotation(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms,FTransform & InOutBoneToModifyTransform,const FQuat & DeltaRotation)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164724)

<a id="sym-1165753"></a>

## FAnimNode_ModifyBone::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ModifyBone.h, строка 33 · prototype

```
FAnimNode_ModifyBone::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165754"></a>

## FAnimNode_ModifyBone::FAnimNode_ModifyBone

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ModifyBone.h, строка 75 · prototype

```
FAnimNode_ModifyBone::FAnimNode_ModifyBone()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164725)

<a id="sym-1165755"></a>

## FAnimNode_ModifyBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ModifyBone.h, строка 78 · prototype

```
void FAnimNode_ModifyBone::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164726)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165756"></a>

## FAnimNode_ModifyBone::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ModifyBone.h, строка 82 · prototype

```
void FAnimNode_ModifyBone::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164727)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165757"></a>

## FAnimNode_ModifyBone::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ModifyBone.h, строка 83 · prototype

```
bool FAnimNode_ModifyBone::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164728)

<a id="sym-1165758"></a>

## FAnimNode_ModifyBone::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ModifyBone.h, строка 88 · prototype

```
void FAnimNode_ModifyBone::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164729)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165759"></a>

## FAnimNode_ObserveBone::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ObserveBone.h, строка 20 · prototype

```
FAnimNode_ObserveBone::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165760"></a>

## FAnimNode_ObserveBone::FAnimNode_ObserveBone

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ObserveBone.h, строка 47 · prototype

```
FAnimNode_ObserveBone::FAnimNode_ObserveBone()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164730)

<a id="sym-1165761"></a>

## FAnimNode_ObserveBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ObserveBone.h, строка 50 · prototype

```
void FAnimNode_ObserveBone::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164731)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165762"></a>

## FAnimNode_ObserveBone::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ObserveBone.h, строка 54 · prototype

```
void FAnimNode_ObserveBone::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164732)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165763"></a>

## FAnimNode_ObserveBone::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ObserveBone.h, строка 55 · prototype

```
bool FAnimNode_ObserveBone::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164733)

<a id="sym-1165764"></a>

## FAnimNode_ObserveBone::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ObserveBone.h, строка 60 · prototype

```
void FAnimNode_ObserveBone::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164734)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165765"></a>

## FAnimNode_ResetRoot::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ResetRoot.h, строка 15 · prototype

```
FAnimNode_ResetRoot::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165766"></a>

## FAnimNode_ResetRoot::FAnimNode_ResetRoot

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ResetRoot.h, строка 17 · prototype

```
FAnimNode_ResetRoot::FAnimNode_ResetRoot()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164735)

<a id="sym-1165767"></a>

## FAnimNode_ResetRoot::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ResetRoot.h, строка 22 · prototype

```
void FAnimNode_ResetRoot::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164736)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165768"></a>

## FAnimNode_ResetRoot::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ResetRoot.h, строка 23 · prototype

```
void FAnimNode_ResetRoot::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164739)

<a id="sym-1165769"></a>

## FAnimNode_ResetRoot::NeedsOnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ResetRoot.h, строка 24 · function

```
bool FAnimNode_ResetRoot::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1165770"></a>

## FAnimNode_ResetRoot::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ResetRoot.h, строка 28 · prototype

```
void FAnimNode_ResetRoot::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164737)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165771"></a>

## FAnimNode_ResetRoot::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ResetRoot.h, строка 29 · prototype

```
bool FAnimNode_ResetRoot::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164738)

<a id="sym-1165772"></a>

## FAnimNode_ResetRoot::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ResetRoot.h, строка 34 · prototype

```
void FAnimNode_ResetRoot::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164740)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165773"></a>

## FSimSpaceSettings::FSimSpaceSettings

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 58 · prototype

```
GENERATED_USTRUCT_BODY () FSimSpaceSettings::FSimSpaceSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1165774"></a>

## FSimSpaceSettings::~FSimSpaceSettings

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 62 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSimSpaceSettings::~FSimSpaceSettings()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165775"></a>

## FSimSpaceSettings::FSimSpaceSettings

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 63 · prototype

```
FSimSpaceSettings::FSimSpaceSettings(FSimSpaceSettings const &)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165776"></a>

## FSimSpaceSettings::operator =

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 64 · prototype

```
FSimSpaceSettings & FSimSpaceSettings::operator =(const FSimSpaceSettings &)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1165777"></a>

## FSimSpaceSettings::PostSerialize

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 136 · prototype

```
void FSimSpaceSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164748)

<a id="sym-1165778"></a>

## FAnimNode_RigidBody::FAnimNode_RigidBody

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 159 · prototype

```
GENERATED_USTRUCT_BODY () FAnimNode_RigidBody::FAnimNode_RigidBody()
```

Реализация для этой записи пока не установлена.

<a id="sym-1165779"></a>

## FAnimNode_RigidBody::~FAnimNode_RigidBody

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 160 · prototype

```
FAnimNode_RigidBody::~FAnimNode_RigidBody()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164750)

<a id="sym-1165780"></a>

## FAnimNode_RigidBody::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 163 · prototype

```
void FAnimNode_RigidBody::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164751)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165781"></a>

## FAnimNode_RigidBody::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 164 · prototype

```
void FAnimNode_RigidBody::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164752)

<a id="sym-1165782"></a>

## FAnimNode_RigidBody::UpdateComponentPose_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 168 · prototype

```
void FAnimNode_RigidBody::UpdateComponentPose_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164753)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165783"></a>

## FAnimNode_RigidBody::EvaluateComponentPose_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 169 · prototype

```
void FAnimNode_RigidBody::EvaluateComponentPose_AnyThread(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164754)

<a id="sym-1165784"></a>

## FAnimNode_RigidBody::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 170 · prototype

```
void FAnimNode_RigidBody::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164761)

<a id="sym-1165785"></a>

## FAnimNode_RigidBody::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 171 · prototype

```
void FAnimNode_RigidBody::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164785)

<a id="sym-1165786"></a>

## FAnimNode_RigidBody::NeedsOnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 172 · function

```
bool FAnimNode_RigidBody::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–172

```
172 Возвращает true
```

<a id="sym-1165787"></a>

## FAnimNode_RigidBody::PreUpdate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 173 · prototype

```
void FAnimNode_RigidBody::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164773)

<a id="sym-1165788"></a>

## FAnimNode_RigidBody::UpdateInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 174 · prototype

```
void FAnimNode_RigidBody::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164775)

<a id="sym-1165789"></a>

## FAnimNode_RigidBody::HasPreUpdate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 175 · function

```
bool FAnimNode_RigidBody::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–175

```
175 Возвращает true
```

<a id="sym-1165790"></a>

## FAnimNode_RigidBody::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 176 · prototype

```
bool FAnimNode_RigidBody::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164787)

<a id="sym-1165791"></a>

## FAnimNode_RigidBody::NeedsDynamicReset

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 177 · prototype

```
bool FAnimNode_RigidBody::NeedsDynamicReset() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164770)

<a id="sym-1165792"></a>

## FAnimNode_RigidBody::ResetDynamics

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 178 · prototype

```
void FAnimNode_RigidBody::ResetDynamics(ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164771)

<a id="sym-1165793"></a>

## FAnimNode_RigidBody::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 179 · prototype

```
int32 FAnimNode_RigidBody::GetLODThreshold() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164774)

<a id="sym-1165794"></a>

## FAnimNode_RigidBody::AddImpulseAtLocation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 182 · prototype

```
void FAnimNode_RigidBody::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164784)

<a id="sym-1165795"></a>

## FAnimNode_RigidBody::GetSimulation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 185 · function

```
ImmediatePhysics::FSimulation * FAnimNode_RigidBody::GetSimulation()
```

AST · строки 185–185

```
185 Возвращает PhysicsSimulation
```

<a id="sym-1165796"></a>

## FAnimNode_RigidBody::SetOverridePhysicsAsset

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 191 · prototype

```
void FAnimNode_RigidBody::SetOverridePhysicsAsset(UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164772)

Комментарий исходника

```
Set the override physics asset. This will automatically trigger a physics re-init in case the override physics asset changes. 
Users can get access to this in the Animation Blueprint via the Animation Node Functions.
```

<a id="sym-1165797"></a>

## FAnimNode_RigidBody::GetPhysicsAsset

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 193 · function

```
UPhysicsAsset * FAnimNode_RigidBody::GetPhysicsAsset() const
```

AST · строки 193–193

```
193 Возвращает UsePhysicsAsset
```

<a id="sym-1165798"></a>

## FAnimNode_RigidBody::GetPhysicsAssetToBeUsed

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 210 · prototype

```
UPhysicsAsset * FAnimNode_RigidBody::GetPhysicsAssetToBeUsed(const UAnimInstance * InAnimInstance) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164765)

Комментарий исходника

```
Get the physics asset candidate to be used while respecting the bDefaultToSkeletalMeshPhysicsAsset and the priority to the override physics asset.
```

<a id="sym-1165799"></a>

## FAnimNode_RigidBody::PostSerialize

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 365 · prototype

```
void FAnimNode_RigidBody::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164786)

<a id="sym-1165800"></a>

## FAnimNode_RigidBody::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 375 · prototype

```
void FAnimNode_RigidBody::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164783)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165801"></a>

## FAnimNode_RigidBody::InitPhysics

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 378 · prototype

```
void FAnimNode_RigidBody::InitPhysics(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164766)

<a id="sym-1165802"></a>

## FAnimNode_RigidBody::UpdateWorldGeometry

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 379 · prototype

```
void FAnimNode_RigidBody::UpdateWorldGeometry(const UWorld & World,const USkeletalMeshComponent & SKC)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164768)

<a id="sym-1165803"></a>

## FAnimNode_RigidBody::UpdateWorldForces

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 380 · prototype

```
void FAnimNode_RigidBody::UpdateWorldForces(const FTransform & ComponentToWorld,const FTransform & RootBoneTM,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164769)

<a id="sym-1165804"></a>

## FAnimNode_RigidBody::InitializeNewBodyTransformsDuringSimulation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 382 · prototype

```
void FAnimNode_RigidBody::InitializeNewBodyTransformsDuringSimulation(FComponentSpacePoseContext & Output,const FTransform & ComponentTransform,const FTransform & BaseBoneTM)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164755)

<a id="sym-1165805"></a>

## FAnimNode_RigidBody::InitSimulationSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 384 · prototype

```
void FAnimNode_RigidBody::InitSimulationSpace(const FTransform & ComponentToWorld,const FTransform & BoneToComponent)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164756)

<a id="sym-1165806"></a>

## FAnimNode_RigidBody::CalculateSimulationSpaceMotion

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 389 · prototype

```
void FAnimNode_RigidBody::CalculateSimulationSpaceMotion(ESimulationSpace Space,const FTransform & SpaceTransform,const FTransform & ComponentToWorld,const float Dt,const FSimSpaceSettings & Settings,FVector & SpaceLinearVel,FVector & SpaceAngularVel,FVector & SpaceLinearAcc,FVector & SpaceAngularAcc)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164757)

Комментарий исходника

```
Calculate simulation space transform, velocity etc to pass into the solver
```

<a id="sym-1165807"></a>

## FAnimNode_RigidBody::CollectClothColliderObjects

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 402 · prototype

```
void FAnimNode_RigidBody::CollectClothColliderObjects(const USkeletalMeshComponent * SkeletalMeshComp)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164776)

Комментарий исходника

```
Gather cloth collision sources from the supplied Skeletal Mesh and add a kinematic actor
representing each one of them to the sim.
```

<a id="sym-1165808"></a>

## FAnimNode_RigidBody::RemoveClothColliderObjects

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 405 · prototype

```
void FAnimNode_RigidBody::RemoveClothColliderObjects()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164777)

Комментарий исходника

```
Remove all cloth collider objects from the sim.
```

<a id="sym-1165809"></a>

## FAnimNode_RigidBody::UpdateClothColliderObjects

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 408 · prototype

```
void FAnimNode_RigidBody::UpdateClothColliderObjects(const FTransform & SpaceTransform)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164778)

Комментарий исходника

```
Update the sim-space transforms of all cloth collider objects.
```

<a id="sym-1165810"></a>

## FAnimNode_RigidBody::CollectWorldObjects

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 411 · prototype

```
void FAnimNode_RigidBody::CollectWorldObjects()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164779)

Комментарий исходника

```
Gather nearby world objects and add them to the sim
```

<a id="sym-1165811"></a>

## FAnimNode_RigidBody::ExpireWorldObjects

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 414 · prototype

```
void FAnimNode_RigidBody::ExpireWorldObjects()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164780)

Комментарий исходника

```
Flag invalid world objects to be removed from the sim
```

<a id="sym-1165812"></a>

## FAnimNode_RigidBody::PurgeExpiredWorldObjects

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 417 · prototype

```
void FAnimNode_RigidBody::PurgeExpiredWorldObjects()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164781)

Комментарий исходника

```
Remove simulation objects that are flagged as expired
```

<a id="sym-1165813"></a>

## FAnimNode_RigidBody::UpdateWorldObjects

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 420 · prototype

```
void FAnimNode_RigidBody::UpdateWorldObjects(const FTransform & SpaceTransform)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164782)

Комментарий исходника

```
Update sim-space transforms of world objects
```

<a id="sym-1165814"></a>

## FAnimNode_RigidBody::RunPhysicsSimulation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 423 · prototype

```
void FAnimNode_RigidBody::RunPhysicsSimulation(float DeltaSeconds,const FVector & SimSpaceGravity)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164758)

Комментарий исходника

```
Advances the simulation by a given timestep
```

<a id="sym-1165815"></a>

## FAnimNode_RigidBody::FlushDeferredSimulationTask

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 426 · prototype

```
void FAnimNode_RigidBody::FlushDeferredSimulationTask()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164759)

Комментарий исходника

```
Waits for the deferred simulation task to complete if it's not already finished
```

<a id="sym-1165816"></a>

## FAnimNode_RigidBody::DestroyPhysicsSimulation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 429 · prototype

```
void FAnimNode_RigidBody::DestroyPhysicsSimulation()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164760)

Комментарий исходника

```
Destroy the simulation and free related structures
```

<a id="sym-1165817"></a>

## FAnimNode_RigidBody::FOutputBoneData::FOutputBoneData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 457 · function

```
FAnimNode_RigidBody::FOutputBoneData::FOutputBoneData()
```

AST · строки 457–459

```
458 Инициализирует — : CompactPoseBoneIndex(INDEX_NONE)
459 Пустое тело функции.
```

<a id="sym-1165818"></a>

## FAnimNode_RigidBody::FBodyAnimData::FBodyAnimData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 469 · function

```
FAnimNode_RigidBody::FBodyAnimData::FBodyAnimData()
```

AST · строки 469–479

```
470 Инициализирует — : TransferedBoneAngularVelocity(ForceInit) , TransferedBoneLinearVelocity(ForceInitToZero) , LinearXMotion(ELinearConstraintMotion::LCM_Locked) , LinearYMotion(ELinearConstraintMotion::LCM_Locked) , LinearZMotion(ELinearConstraintMotion::LCM_Locked) , LinearLimit(0.0f) , RefPoseLength (0.f) , bIsSimulated(false) , bBodyTransformInitialized(false)
479 Пустое тело функции.
```

<a id="sym-1165819"></a>

## FAnimNode_RigidBody::FWorldObject::FWorldObject

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 500 · function

```
FAnimNode_RigidBody::FWorldObject::FWorldObject()
```

AST · строки 500–500

```
500 Инициализирует — : ActorHandle(nullptr), LastSeenTick(0), bExpired(false), bNew(true)
500 Пустое тело функции.
```

<a id="sym-1165820"></a>

## FAnimNode_RigidBody::FWorldObject::FWorldObject

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 501 · function

```
FAnimNode_RigidBody::FWorldObject::FWorldObject(ImmediatePhysics::FActorHandle * InActorHandle,int32 InLastSeenTick,TWeakObjectPtr<UPrimitiveComponent> InComponent)
```

AST · строки 501–507

```
505 Инициализирует — : Component(InComponent), ActorHandle(InActorHandle), LastSeenTick(InLastSeenTick) , bExpired(false), bNew(true)
506 Пустое тело функции.
```

<a id="sym-1165821"></a>

## FAnimNode_RigidBody::FClothCollider::FClothCollider

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 529 · function

```
FAnimNode_RigidBody::FClothCollider::FClothCollider(ImmediatePhysics::FActorHandle * const InActorHandle,const USkeletalMeshComponent * const InSkeletalMeshComponent,const uint32 InBoneIndex)
```

AST · строки 529–533

```
530 Инициализирует — : ActorHandle(InActorHandle) , SkeletalMeshComponent(InSkeletalMeshComponent) , BoneIndex(InBoneIndex)
533 Пустое тело функции.
```

<a id="sym-1165822"></a>

## SpaceToWorldTransform

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 599 · function

```
FTransform SpaceToWorldTransform(ESimulationSpace Space,const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

AST · строки 599–609

```
602 Выбор ветви — switch (Space)
604   Ветка ESimulationSpace::ComponentSpace
604     Возвращает ComponentToWorld
605   Ветка ESimulationSpace::WorldSpace
605     Возвращает FTransform::Identity
606   Ветка ESimulationSpace::BaseBoneSpace
606     Возвращает BaseBoneTM * ComponentToWorld
607   Ветка default
607     Возвращает FTransform::Identity
```

<a id="sym-1165823"></a>

## WorldVectorToSpaceNoScale

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 611 · function

```
FVector WorldVectorToSpaceNoScale(ESimulationSpace Space,const FVector & WorldDir,const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

AST · строки 611–622

```
614 Выбор ветви — switch (Space)
616   Ветка ESimulationSpace::ComponentSpace
616     Возвращает ComponentToWorld.InverseTransformVectorNoScale(WorldDir)
617   Ветка ESimulationSpace::WorldSpace
617     Возвращает WorldDir
618   Ветка ESimulationSpace::BaseBoneSpace
619     Возвращает BaseBoneTM.InverseTransformVectorNoScale(ComponentToWorld.InverseTransformVectorNoScale(WorldDir))
620   Ветка default
620     Возвращает FVector::ZeroVector
```

<a id="sym-1165824"></a>

## WorldPositionToSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 624 · function

```
FVector WorldPositionToSpace(ESimulationSpace Space,const FVector & WorldPoint,const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

AST · строки 624–635

```
627 Выбор ветви — switch (Space)
629   Ветка ESimulationSpace::ComponentSpace
629     Возвращает ComponentToWorld.InverseTransformPosition(WorldPoint)
630   Ветка ESimulationSpace::WorldSpace
630     Возвращает WorldPoint
631   Ветка ESimulationSpace::BaseBoneSpace
632     Возвращает BaseBoneTM.InverseTransformPosition(ComponentToWorld.InverseTransformPosition(WorldPoint))
633   Ветка default
633     Возвращает FVector::ZeroVector
```

<a id="sym-1165825"></a>

## ConvertCSTransformToSimSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 637 · function

```
FTransform ConvertCSTransformToSimSpace(ESimulationSpace SimSpace,const FTransform & InCSTransform,const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

AST · строки 637–647

```
640 Выбор ветви — switch (SimSpace)
642   Ветка ESimulationSpace::ComponentSpace
642     Возвращает InCSTransform
643   Ветка ESimulationSpace::WorldSpace
643     Возвращает InCSTransform * ComponentToWorld
644   Ветка ESimulationSpace::BaseBoneSpace
644     Возвращает InCSTransform.GetRelativeTransform(BaseBoneTM)
644     Выходит из ближайшего цикла или switch — break;
645   Ветка default
645     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
645     Возвращает InCSTransform
```

<a id="sym-1165826"></a>

## ConvertCSVectorToSimSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 649 · function

```
FVector ConvertCSVectorToSimSpace(ESimulationSpace SimSpace,const FVector & InCSVector,const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

AST · строки 649–659

```
652 Выбор ветви — switch (SimSpace)
654   Ветка ESimulationSpace::ComponentSpace
654     Возвращает InCSVector
655   Ветка ESimulationSpace::WorldSpace
655     Возвращает ComponentToWorld.TransformVectorNoScale(InCSVector)
656   Ветка ESimulationSpace::BaseBoneSpace
656     Возвращает BaseBoneTM.InverseTransformVectorNoScale(InCSVector)
656     Выходит из ближайшего цикла или switch — break;
657   Ветка default
657     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
657     Возвращает InCSVector
```

<a id="sym-1165827"></a>

## ConvertCSPositionToSimSpace

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 661 · function

```
FVector ConvertCSPositionToSimSpace(ESimulationSpace SimSpace,const FVector & InCSPosition,const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

AST · строки 661–671

```
664 Выбор ветви — switch (SimSpace)
666   Ветка ESimulationSpace::ComponentSpace
666     Возвращает InCSPosition
667   Ветка ESimulationSpace::WorldSpace
667     Возвращает ComponentToWorld.TransformPosition(InCSPosition)
668   Ветка ESimulationSpace::BaseBoneSpace
668     Возвращает BaseBoneTM.InverseTransformPosition(InCSPosition)
668     Выходит из ближайшего цикла или switch — break;
669   Ветка default
669     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
669     Возвращает InCSPosition
```

<a id="sym-1165828"></a>

## RigidBodyNodeIsPoseScalePropagationEnabledGlobally

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody.h, строка 673 · prototype

```
bool RigidBodyNodeIsPoseScalePropagationEnabledGlobally()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164788)

<a id="sym-1165829"></a>

## UAnimNodeRigidBodyLibrary::ConvertToRigidBodyAnimNode

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody_Library.h, строка 29 · prototype

```
FRigidBodyAnimNodeReference UAnimNodeRigidBodyLibrary::ConvertToRigidBodyAnimNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164789)

Комментарий исходника

```
Get a rigid body anim node context from an anim node context
```

<a id="sym-1165830"></a>

## UAnimNodeRigidBodyLibrary::ConvertToRigidBodyAnimNodePure

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody_Library.h, строка 33 · prototype

```
void UAnimNodeRigidBodyLibrary::ConvertToRigidBodyAnimNodePure(const FAnimNodeReference & Node,FRigidBodyAnimNodeReference & RigidBodyAnimNode,bool & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164790)

Комментарий исходника

```
Get a rigid body anim node context from an anim node context (pure)
```

<a id="sym-1165831"></a>

## UAnimNodeRigidBodyLibrary::SetOverridePhysicsAsset

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RigidBody_Library.h, строка 37 · prototype

```
FRigidBodyAnimNodeReference UAnimNodeRigidBodyLibrary::SetOverridePhysicsAsset(const FRigidBodyAnimNodeReference & Node,UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164791)

Комментарий исходника

```
Set the physics asset on the rigid body anim graph node (RBAN).
```

<a id="sym-1165832"></a>

## FAnimNode_RotationMultiplier::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RotationMultiplier.h, строка 21 · prototype

```
FAnimNode_RotationMultiplier::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165833"></a>

## FAnimNode_RotationMultiplier::FAnimNode_RotationMultiplier

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RotationMultiplier.h, строка 42 · prototype

```
FAnimNode_RotationMultiplier::FAnimNode_RotationMultiplier()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164581)

<a id="sym-1165834"></a>

## FAnimNode_RotationMultiplier::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RotationMultiplier.h, строка 45 · prototype

```
void FAnimNode_RotationMultiplier::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164582)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165835"></a>

## FAnimNode_RotationMultiplier::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RotationMultiplier.h, строка 49 · prototype

```
void FAnimNode_RotationMultiplier::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164586)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165836"></a>

## FAnimNode_RotationMultiplier::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RotationMultiplier.h, строка 50 · prototype

```
bool FAnimNode_RotationMultiplier::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164587)

<a id="sym-1165837"></a>

## FAnimNode_RotationMultiplier::ExtractAngle

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RotationMultiplier.h, строка 55 · prototype

```
FQuat FAnimNode_RotationMultiplier::ExtractAngle(const FTransform & RefPoseTransform,const FTransform & LocalBoneTransform,const EBoneAxis Axis)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164584)

Комментарий исходника

```
Extract Delta Quat of rotation around Axis of animation and reference pose for the SourceBoneIndex
```

<a id="sym-1165838"></a>

## FAnimNode_RotationMultiplier::MultiplyQuatBasedOnSourceIndex

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RotationMultiplier.h, строка 57 · prototype

```
FQuat FAnimNode_RotationMultiplier::MultiplyQuatBasedOnSourceIndex(const FTransform & RefPoseTransform,const FTransform & LocalBoneTransform,const EBoneAxis Axis,float InMultiplier,const FQuat & ReferenceQuat)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164585)

Комментарий исходника

```
Multiply scalar value Multiplier to the delta Quat of SourceBone Index's rotation
```

<a id="sym-1165839"></a>

## FAnimNode_RotationMultiplier::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_RotationMultiplier.h, строка 60 · prototype

```
void FAnimNode_RotationMultiplier::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164588)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165840"></a>

## FAnimNode_ScaleChainLength::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ScaleChainLength.h, строка 32 · prototype

```
FAnimNode_ScaleChainLength::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165841"></a>

## FAnimNode_ScaleChainLength::FAnimNode_ScaleChainLength

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ScaleChainLength.h, строка 66 · prototype

```
FAnimNode_ScaleChainLength::FAnimNode_ScaleChainLength()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164793)

<a id="sym-1165842"></a>

## FAnimNode_ScaleChainLength::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ScaleChainLength.h, строка 69 · prototype

```
void FAnimNode_ScaleChainLength::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164794)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165843"></a>

## FAnimNode_ScaleChainLength::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ScaleChainLength.h, строка 70 · prototype

```
void FAnimNode_ScaleChainLength::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164795)

<a id="sym-1165844"></a>

## FAnimNode_ScaleChainLength::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ScaleChainLength.h, строка 71 · prototype

```
void FAnimNode_ScaleChainLength::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164796)

<a id="sym-1165845"></a>

## FAnimNode_ScaleChainLength::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ScaleChainLength.h, строка 72 · prototype

```
void FAnimNode_ScaleChainLength::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164797)

<a id="sym-1165846"></a>

## FAnimNode_ScaleChainLength::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ScaleChainLength.h, строка 73 · prototype

```
void FAnimNode_ScaleChainLength::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164799)

<a id="sym-1165847"></a>

## FAnimNode_ScaleChainLength::GetInitialChainLength

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_ScaleChainLength.h, строка 77 · prototype

```
double FAnimNode_ScaleChainLength::GetInitialChainLength(FCompactPose & InLSPose,FCSPose<FCompactPose> & InCSPose) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164798)

<a id="sym-1165848"></a>

## FAnimNode_SkeletalControlBase::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 23 · prototype

```
FAnimNode_SkeletalControlBase::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165849"></a>

## FAnimNode_SkeletalControlBase::FAnimNode_SkeletalControlBase

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 65 · function

```
FAnimNode_SkeletalControlBase::FAnimNode_SkeletalControlBase()
```

AST · строки 65–72

```
66 Инициализирует — : LODThreshold(INDEX_NONE) , ActualAlpha(0.f) , AlphaInputType(EAnimAlphaInputType::Float) , bAlphaBoolEnabled(true) , Alpha(1.0f)
71 Пустое тело функции.
```

<a id="sym-1165850"></a>

## FAnimNode_SkeletalControlBase::~FAnimNode_SkeletalControlBase

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 74 · prototype

```
FAnimNode_SkeletalControlBase::~FAnimNode_SkeletalControlBase()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165851"></a>

## FAnimNode_SkeletalControlBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 83 · prototype

```
void FAnimNode_SkeletalControlBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164803)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165852"></a>

## FAnimNode_SkeletalControlBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 84 · prototype

```
void FAnimNode_SkeletalControlBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164804)

<a id="sym-1165853"></a>

## FAnimNode_SkeletalControlBase::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 85 · prototype

```
void FAnimNode_SkeletalControlBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164807)

<a id="sym-1165854"></a>

## FAnimNode_SkeletalControlBase::EvaluateComponentSpace_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 86 · prototype

```
void FAnimNode_SkeletalControlBase::EvaluateComponentSpace_AnyThread(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164811)

<a id="sym-1165855"></a>

## FAnimNode_SkeletalControlBase::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 87 · function

```
int32 FAnimNode_SkeletalControlBase::GetLODThreshold() const
```

AST · строки 87–87

```
87 Возвращает LODThreshold
```

<a id="sym-1165856"></a>

## FAnimNode_SkeletalControlBase::SetAlpha

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 91 · prototype

```
void FAnimNode_SkeletalControlBase::SetAlpha(float InAlpha)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164814)

Комментарий исходника

```
Set the alpha of this node
```

<a id="sym-1165857"></a>

## FAnimNode_SkeletalControlBase::GetAlpha

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 94 · prototype

```
float FAnimNode_SkeletalControlBase::GetAlpha() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164815)

Комментарий исходника

```
Get the alpha of this node
```

<a id="sym-1165858"></a>

## FAnimNode_SkeletalControlBase::InitializeAndValidateBoneRef

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 96 · prototype

```
void FAnimNode_SkeletalControlBase::InitializeAndValidateBoneRef(FBoneReference & BoneRef,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164816)

<a id="sym-1165859"></a>

## FAnimNode_SkeletalControlBase::AddBoneRefMissingVisualWarning

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 101 · prototype

```
void FAnimNode_SkeletalControlBase::AddBoneRefMissingVisualWarning(const FString & BoneName,const FString & SkeletalMeshName)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164817)

<a id="sym-1165860"></a>

## FAnimNode_SkeletalControlBase::AddValidationVisualWarning

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 102 · prototype

```
void FAnimNode_SkeletalControlBase::AddValidationVisualWarning(FText ValidationVisualWarning)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164818)

<a id="sym-1165861"></a>

## FAnimNode_SkeletalControlBase::HasValidationVisualWarnings

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 103 · prototype

```
bool FAnimNode_SkeletalControlBase::HasValidationVisualWarnings() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164820)

<a id="sym-1165862"></a>

## FAnimNode_SkeletalControlBase::ClearValidationVisualWarnings

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 104 · prototype

```
void FAnimNode_SkeletalControlBase::ClearValidationVisualWarnings()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164819)

<a id="sym-1165863"></a>

## FAnimNode_SkeletalControlBase::GetValidationVisualWarningMessage

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 105 · prototype

```
FText FAnimNode_SkeletalControlBase::GetValidationVisualWarningMessage() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164821)

<a id="sym-1165864"></a>

## FAnimNode_SkeletalControlBase::UpdateInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 111 · prototype

```
void FAnimNode_SkeletalControlBase::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164805)

Комментарий исходника

```
Interface for derived skeletal controls to implement
use this function to update for skeletal control base
```

<a id="sym-1165865"></a>

## FAnimNode_SkeletalControlBase::UpdateComponentPose_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 114 · prototype

```
void FAnimNode_SkeletalControlBase::UpdateComponentPose_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164806)

Комментарий исходника

```
Update incoming component pose.
```

<a id="sym-1165866"></a>

## FAnimNode_SkeletalControlBase::EvaluateComponentPose_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 117 · prototype

```
void FAnimNode_SkeletalControlBase::EvaluateComponentPose_AnyThread(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164809)

Комментарий исходника

```
Evaluate incoming component pose.
```

<a id="sym-1165867"></a>

## FAnimNode_SkeletalControlBase::EvaluateComponentSpaceInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 120 · prototype

```
void FAnimNode_SkeletalControlBase::EvaluateComponentSpaceInternal(FComponentSpacePoseContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164810)

Комментарий исходника

```
use this function to evaluate for skeletal control base
```

<a id="sym-1165868"></a>

## FAnimNode_SkeletalControlBase::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 122 · prototype

```
void FAnimNode_SkeletalControlBase::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164813)

Комментарий исходника

```
Evaluate the new component-space transforms for the affected bones.
```

<a id="sym-1165869"></a>

## FAnimNode_SkeletalControlBase::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 124 · function

```
bool FAnimNode_SkeletalControlBase::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-1165870"></a>

## FAnimNode_SkeletalControlBase::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 126 · function

```
void FAnimNode_SkeletalControlBase::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

Границы Ctags · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1165871"></a>

## FAnimNode_SkeletalControlBase::AddDebugNodeData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SkeletalControlBase.h, строка 129 · prototype

```
void FAnimNode_SkeletalControlBase::AddDebugNodeData(FString & OutDebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164812)

Комментарий исходника

```
Allow base to add info to the node debug output
```

<a id="sym-1165872"></a>

## FSplineIKCachedBoneData::FSplineIKCachedBoneData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 29 · function

```
FSplineIKCachedBoneData::FSplineIKCachedBoneData()
```

AST · строки 29–32

```
30 Инициализирует — : Bone(NAME_None) , RefSkeletonIndex(INDEX_NONE)
32 Пустое тело функции.
```

<a id="sym-1165873"></a>

## FSplineIKCachedBoneData::FSplineIKCachedBoneData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 34 · function

```
FSplineIKCachedBoneData::FSplineIKCachedBoneData(const FName & InBoneName,int32 InRefSkeletonIndex)
```

AST · строки 34–37

```
35 Инициализирует — : Bone(InBoneName) , RefSkeletonIndex(InRefSkeletonIndex)
37 Пустое тело функции.
```

<a id="sym-1165874"></a>

## FAnimNode_SplineIK::FAnimNode_SplineIK

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 104 · prototype

```
FAnimNode_SplineIK::FAnimNode_SplineIK()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164822)

<a id="sym-1165875"></a>

## FAnimNode_SplineIK::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 107 · prototype

```
void FAnimNode_SplineIK::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164823)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165876"></a>

## FAnimNode_SplineIK::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 108 · prototype

```
void FAnimNode_SplineIK::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164824)

<a id="sym-1165877"></a>

## FAnimNode_SplineIK::NeedsOnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 109 · function

```
bool FAnimNode_SplineIK::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-1165878"></a>

## FAnimNode_SplineIK::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 113 · prototype

```
void FAnimNode_SplineIK::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164825)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165879"></a>

## FAnimNode_SplineIK::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 114 · prototype

```
bool FAnimNode_SplineIK::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164826)

<a id="sym-1165880"></a>

## FAnimNode_SplineIK::GetSplineCurves

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 118 · function

```
const FSplineCurves & FAnimNode_SplineIK::GetSplineCurves() const
```

Границы Ctags · строки 118–118

```
118 Возвращает BoneSpline
```

<a id="sym-1165881"></a>

## FAnimNode_SplineIK::GetTransformedSplineCurves

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 121 · function

```
const FSplineCurves & FAnimNode_SplineIK::GetTransformedSplineCurves() const
```

Границы Ctags · строки 121–121

```
121 Возвращает TransformedSpline
```

<a id="sym-1165882"></a>

## FAnimNode_SplineIK::GetTransformedSplinePoint

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 124 · prototype

```
FTransform FAnimNode_SplineIK::GetTransformedSplinePoint(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164828)

Комментарий исходника

```
Get transformed spline point (in component space) for the spline
```

<a id="sym-1165883"></a>

## FAnimNode_SplineIK::GetControlPoint

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 127 · prototype

```
FTransform FAnimNode_SplineIK::GetControlPoint(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164829)

Комментарий исходника

```
Get specified handle transform (in component space) for the spline
```

<a id="sym-1165884"></a>

## FAnimNode_SplineIK::SetControlPoint

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 130 · prototype

```
void FAnimNode_SplineIK::SetControlPoint(int32 TransformIndex,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164830)

Комментарий исходника

```
Set specified handle transform (in component space) for the spline
```

<a id="sym-1165885"></a>

## FAnimNode_SplineIK::SetControlPointLocation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 133 · prototype

```
void FAnimNode_SplineIK::SetControlPointLocation(int32 TransformIndex,const FVector & InLocation)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164831)

Комментарий исходника

```
Set specified handle location (in component space) for the spline
```

<a id="sym-1165886"></a>

## FAnimNode_SplineIK::SetControlPointRotation

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 136 · prototype

```
void FAnimNode_SplineIK::SetControlPointRotation(int32 TransformIndex,const FQuat & InRotation)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164832)

Комментарий исходника

```
Set specified handle rotation (in component space) for the spline
```

<a id="sym-1165887"></a>

## FAnimNode_SplineIK::SetControlPointScale

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 139 · prototype

```
void FAnimNode_SplineIK::SetControlPointScale(int32 TransformIndex,const FVector & InScale)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164833)

Комментарий исходника

```
Set specified handle scale (in component space) for the spline
```

<a id="sym-1165888"></a>

## FAnimNode_SplineIK::GetNumControlPoints

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 142 · function

```
int32 FAnimNode_SplineIK::GetNumControlPoints() const
```

Возвращает результат ControlPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает ControlPoints.Num()
```

<a id="sym-1165889"></a>

## FAnimNode_SplineIK::GatherBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 145 · prototype

```
void FAnimNode_SplineIK::GatherBoneReferences(const FReferenceSkeleton & RefSkeleton)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164836)

Комментарий исходника

```
Build bone references & reallocate transforms from the supplied ref skeleton
```

<a id="sym-1165890"></a>

## FAnimNode_SplineIK::BuildBoneSpline

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 149 · prototype

```
void FAnimNode_SplineIK::BuildBoneSpline(const FReferenceSkeleton & RefSkeleton)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164837)

Комментарий исходника

```
Build spline from reference pose
```

<a id="sym-1165891"></a>

## FAnimNode_SplineIK::TransformSpline

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 153 · prototype

```
void FAnimNode_SplineIK::TransformSpline()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164834)

Комментарий исходника

```
Transform the spline using our control points
```

<a id="sym-1165892"></a>

## FAnimNode_SplineIK::FindParamAtFirstSphereIntersection

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 156 · prototype

```
float FAnimNode_SplineIK::FindParamAtFirstSphereIntersection(const FVector & InOrigin,float InRadius,int32 & StartingLinearIndex)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164835)

Комментарий исходника

```
Use our linear approximation to determine the earliest intersection with a sphere
```

<a id="sym-1165893"></a>

## FAnimNode_SplineIK::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 160 · prototype

```
void FAnimNode_SplineIK::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164827)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165894"></a>

## FAnimNode_SplineIK::GetTwist

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SplineIK.h, строка 164 · prototype

```
float FAnimNode_SplineIK::GetTwist(float InAlpha,float TotalSplineAlpha)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164838)

Комментарий исходника

```
Get the current twist value at the specified spline alpha
```

<a id="sym-1165895"></a>

## FAnimNode_SpringBone::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 22 · prototype

```
FAnimNode_SpringBone::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165896"></a>

## FAnimNode_SpringBone::FAnimNode_SpringBone

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 111 · prototype

```
FAnimNode_SpringBone::FAnimNode_SpringBone()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164839)

<a id="sym-1165897"></a>

## FAnimNode_SpringBone::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 114 · prototype

```
void FAnimNode_SpringBone::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164840)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165898"></a>

## FAnimNode_SpringBone::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 115 · prototype

```
void FAnimNode_SpringBone::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164841)

<a id="sym-1165899"></a>

## FAnimNode_SpringBone::UpdateInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 116 · prototype

```
void FAnimNode_SpringBone::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164842)

<a id="sym-1165900"></a>

## FAnimNode_SpringBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 117 · prototype

```
void FAnimNode_SpringBone::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164843)

<a id="sym-1165901"></a>

## FAnimNode_SpringBone::HasPreUpdate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 118 · function

```
bool FAnimNode_SpringBone::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-1165902"></a>

## FAnimNode_SpringBone::PreUpdate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 119 · prototype

```
void FAnimNode_SpringBone::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164848)

<a id="sym-1165903"></a>

## FAnimNode_SpringBone::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 123 · prototype

```
void FAnimNode_SpringBone::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164845)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165904"></a>

## FAnimNode_SpringBone::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 124 · prototype

```
bool FAnimNode_SpringBone::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164846)

<a id="sym-1165905"></a>

## FAnimNode_SpringBone::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_SpringBone.h, строка 129 · prototype

```
void FAnimNode_SpringBone::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164847)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165906"></a>

## FRotationLimit::FRotationLimit

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 29 · function

```
FRotationLimit::FRotationLimit()
```

AST · строки 29–32

```
30 Инициализирует — : LimitMin(-180, -180, -180) , LimitMax(+180, +180, +180)
32 Пустое тело функции.
```

<a id="sym-1165907"></a>

## FAnimNode_Trail::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 48 · prototype

```
FAnimNode_Trail::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165908"></a>

## FAnimNode_Trail::FAnimNode_Trail

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 182 · prototype

```
FAnimNode_Trail::FAnimNode_Trail()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164849)

<a id="sym-1165909"></a>

## FAnimNode_Trail::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 185 · prototype

```
void FAnimNode_Trail::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164857)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165910"></a>

## FAnimNode_Trail::UpdateInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 186 · prototype

```
void FAnimNode_Trail::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164850)

<a id="sym-1165911"></a>

## FAnimNode_Trail::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 187 · prototype

```
void FAnimNode_Trail::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164851)

<a id="sym-1165912"></a>

## FAnimNode_Trail::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 191 · prototype

```
void FAnimNode_Trail::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164852)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165913"></a>

## FAnimNode_Trail::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 192 · prototype

```
bool FAnimNode_Trail::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164853)

<a id="sym-1165914"></a>

## FAnimNode_Trail::PostLoad

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 195 · prototype

```
void FAnimNode_Trail::PostLoad()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164856)

<a id="sym-1165915"></a>

## FAnimNode_Trail::EnsureChainSize

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 198 · prototype

```
void FAnimNode_Trail::EnsureChainSize()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164858)

<a id="sym-1165916"></a>

## FAnimNode_Trail::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 202 · prototype

```
void FAnimNode_Trail::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164854)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165917"></a>

## FAnimNode_Trail::GetAlignVector

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_Trail.h, строка 205 · prototype

```
FVector FAnimNode_Trail::GetAlignVector(EAxis::Type AxisOption,bool bInvert)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164855)

<a id="sym-1165918"></a>

## FReferenceBoneFrame::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 18 · prototype

```
FReferenceBoneFrame::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165919"></a>

## FReferenceBoneFrame::FReferenceBoneFrame

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 26 · function

```
FReferenceBoneFrame::FReferenceBoneFrame()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1165920"></a>

## FAnimNode_TwistCorrectiveNode::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 38 · prototype

```
FAnimNode_TwistCorrectiveNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165921"></a>

## FAnimNode_TwistCorrectiveNode::FAnimNode_TwistCorrectiveNode

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 79 · prototype

```
FAnimNode_TwistCorrectiveNode::FAnimNode_TwistCorrectiveNode()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164859)

<a id="sym-1165922"></a>

## FAnimNode_TwistCorrectiveNode::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 82 · prototype

```
void FAnimNode_TwistCorrectiveNode::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164860)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165923"></a>

## FAnimNode_TwistCorrectiveNode::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 83 · prototype

```
void FAnimNode_TwistCorrectiveNode::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164866)

<a id="sym-1165924"></a>

## FAnimNode_TwistCorrectiveNode::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 84 · prototype

```
void FAnimNode_TwistCorrectiveNode::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164865)

<a id="sym-1165925"></a>

## FAnimNode_TwistCorrectiveNode::EvaluateComponentSpaceInternal

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 88 · prototype

```
void FAnimNode_TwistCorrectiveNode::EvaluateComponentSpaceInternal(FComponentSpacePoseContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164862)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165926"></a>

## FAnimNode_TwistCorrectiveNode::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 89 · prototype

```
bool FAnimNode_TwistCorrectiveNode::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164863)

<a id="sym-1165927"></a>

## FAnimNode_TwistCorrectiveNode::Serialize

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 93 · prototype

```
bool FAnimNode_TwistCorrectiveNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164868)

Комментарий исходника

```
Type traits support
```

<a id="sym-1165928"></a>

## FAnimNode_TwistCorrectiveNode::PostSerialize

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 94 · prototype

```
void FAnimNode_TwistCorrectiveNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164869)

<a id="sym-1165929"></a>

## FAnimNode_TwistCorrectiveNode::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 99 · prototype

```
void FAnimNode_TwistCorrectiveNode::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164864)

Комментарий исходника

```
FAnimNode_SkeletalControlBase protected interface
```

<a id="sym-1165930"></a>

## FAnimNode_TwistCorrectiveNode::GetReferenceAxis

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 108 · prototype

```
FVector FAnimNode_TwistCorrectiveNode::GetReferenceAxis(FCSPose<FCompactPose> & MeshBases,const FReferenceBoneFrame & Reference) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164861)

Комментарий исходника

```
Get Reference Axis from the MeshBases
```

<a id="sym-1165931"></a>

## FAnimNode_TwistCorrectiveNode::GetAngle

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwistCorrectiveNode.h, строка 110 · prototype

```
float FAnimNode_TwistCorrectiveNode::GetAngle(const FVector & Base,const FVector & Twist,const FTransform & ReferencetBoneTransform) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164867)

Комментарий исходника

```
Get Angle of Base, and Twist from Reference Bone Transform
```

<a id="sym-1165932"></a>

## FAnimNode_TwoBoneIK::GENERATED_USTRUCT_BODY

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwoBoneIK.h, строка 22 · prototype

```
FAnimNode_TwoBoneIK::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1165933"></a>

## FAnimNode_TwoBoneIK::FAnimNode_TwoBoneIK

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwoBoneIK.h, строка 102 · prototype

```
FAnimNode_TwoBoneIK::FAnimNode_TwoBoneIK()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164870)

<a id="sym-1165934"></a>

## FAnimNode_TwoBoneIK::GatherDebugData

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwoBoneIK.h, строка 105 · prototype

```
void FAnimNode_TwoBoneIK::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164871)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1165935"></a>

## FAnimNode_TwoBoneIK::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwoBoneIK.h, строка 106 · prototype

```
void FAnimNode_TwoBoneIK::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164877)

<a id="sym-1165936"></a>

## FAnimNode_TwoBoneIK::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwoBoneIK.h, строка 110 · prototype

```
void FAnimNode_TwoBoneIK::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164873)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165937"></a>

## FAnimNode_TwoBoneIK::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwoBoneIK.h, строка 111 · prototype

```
bool FAnimNode_TwoBoneIK::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164875)

<a id="sym-1165938"></a>

## FAnimNode_TwoBoneIK::ConditionalDebugDraw

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwoBoneIK.h, строка 113 · prototype

```
void FAnimNode_TwoBoneIK::ConditionalDebugDraw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164878)

<a id="sym-1165939"></a>

## FAnimNode_TwoBoneIK::GetTargetTransform

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwoBoneIK.h, строка 116 · prototype

```
FTransform FAnimNode_TwoBoneIK::GetTargetTransform(const FTransform & InComponentTransform,FCSPose<FCompactPose> & MeshBases,FBoneSocketTarget & InTarget,EBoneControlSpace Space,const FVector & InOffset)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164872)

Комментарий исходника

```
End of FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165940"></a>

## FAnimNode_TwoBoneIK::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/AnimNode_TwoBoneIK.h, строка 119 · prototype

```
void FAnimNode_TwoBoneIK::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164876)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-1165941"></a>

## FIKFootPelvisPullDownSolver::Solve

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/BoneControllerSolvers.h, строка 47 · prototype

```
FTransform FIKFootPelvisPullDownSolver::Solve(FTransform PelvisTransform,TArrayView<const float> FKFootDistancesToPelvis,TArrayView<const FVector> IKFootLocations,float DeltaTime)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164879)

Комментарий исходника

```
Iteratively pulls the character pelvis towards the ground based on the relationship of driven IK foot targets versus FK foot limits
```

<a id="sym-1165942"></a>

## FWarpingVectorValue::AsComponentSpaceDirection

Source/Runtime/AnimGraphRuntime/Public/BoneControllers/BoneControllerTypes.h, строка 52 · prototype

```
FVector FWarpingVectorValue::AsComponentSpaceDirection(const FAnimInstanceProxy * AnimInstanceProxy,const FTransform & IKFootRootTransform) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164880)

Комментарий исходника

```
Retrieves a normalized Component-space direction from the specified DirectionMode and Direction value
```

<a id="sym-1165943"></a>

## CommonAnimationLibrary::ScalarEasing

Source/Runtime/AnimGraphRuntime/Public/CommonAnimationLibrary.h, строка 28 · prototype

```
float CommonAnimationLibrary::ScalarEasing(float Value,const FRuntimeFloatCurve & CustomCurve,EEasingFuncType EasingType=EEasingFuncType::Linear,bool bFlip=false,float Weight=1.f)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164881)

Комментарий исходника

```
This function perform easing on a float value using a variety of easing types.
@param Value The float value to ease
@param EasingType The easing function to use
@param CustomCurve The curve to use if the easing type is "Custom"
@param bFlip If set to true the easing is flipping around
@param Weight The amount of easing to use against linear (0.0 to 1.0)
```

<a id="sym-1165944"></a>

## CommonAnimationLibrary::RetargetSingleLocation

Source/Runtime/AnimGraphRuntime/Public/CommonAnimationLibrary.h, строка 52 · prototype

```
FVector CommonAnimationLibrary::RetargetSingleLocation(FVector Location,const FTransform & Source,const FTransform & Target,const FRuntimeFloatCurve & CustomCurve,EEasingFuncType EasingType=EEasingFuncType::Linear,bool bFlipEasing=false,float EasingWeight=1.f,FVector Axis=FVector (1.f,0.f,0.f),float SourceMinimum=-1.f,float SourceMaximum=1.f,float TargetMinimum=-1.f,float TargetMaximum=1.f)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164882)

Комментарий исходника

```
This function performs retargeting of translation using an easing function.
For this a range of motion needs to be defined given a direction and the constraints.
@param Location The input location to be retargeted
@param Source The transform to be used as the frame of reference
@param Target The transform to be used as the target space
@param Axis The direction to use for the range measurement. Defaults to (1.0, 0.0, 0.0)
@param SourceMinimum The minimum of the source range
@param SourceMaximum The maximum of the source range
@param TargetMinimum The minimum of the target range
@param TargetMaximum The maximum of the target range
@param EasingType The type of easing to apply
@param CustomCurve The curve to use if the easing type is "Custom"
@param bFlipEasing If set to true the easing is flipping around
@param EasingWeight The amount of easing to use against linear (0.0 to 1.0)
```

<a id="sym-1165945"></a>

## CommonAnimationLibrary::RetargetSingleRotation

Source/Runtime/AnimGraphRuntime/Public/CommonAnimationLibrary.h, строка 85 · prototype

```
FQuat CommonAnimationLibrary::RetargetSingleRotation(const FQuat & Rotation,const FTransform & Source,const FTransform & Target,const FRuntimeFloatCurve & CustomCurve,EEasingFuncType EasingType=EEasingFuncType::Linear,bool bFlipEasing=false,float EasingWeight=1.f,ERotationComponent RotationComponent=ERotationComponent::SwingAngle,FVector TwistAxis=FVector (1.f,0.f,0.f),bool bUseAbsoluteAngle=false,float SourceMinimum=0.0f,float SourceMaximum=45.f,float TargetMinimum=0.f,float TargetMaximum=45.f)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164883)

Комментарий исходника

```
This function performs retargeting of rotation using an easing function. 
For this a range of motion needs to be defined as a euler angle, swing angle or twist
@param Rotation The input rotation to be retargeted
@param Source The transform to be used as the frame of reference
@param Target The transform to be used as the target space
@param CustomCurve The curve to use if the easing type is "Custom"
@param bFlipEasing If set to true the easing is flipping around
@param EasingWeight The amount of easing to use against linear (0.0 to 1.0)
@param RotationComponent The component of the rotation to retarget
@param TwistAxis The axis to use when extracting swing / twist rotations
@param bUseAbsoluteAngle If set to true negative angles will be flipped to positive. This can be used to mirror the rotation.
@param SourceMinimum The minimum of the source range in degrees
@param SourceMaximum The maximum of the source range in degrees
@param TargetMinimum The minimum of the target range in degrees
@param TargetMaximum The maximum of the target range in degrees
@param EasingType The type of easing to apply
```

<a id="sym-1165946"></a>

## FRotationRetargetingInfo::FRotationRetargetingInfo

Source/Runtime/AnimGraphRuntime/Public/CommonAnimationTypes.h, строка 78 · function

```
FRotationRetargetingInfo::FRotationRetargetingInfo(bool bInEnabled=true)
```

AST · строки 78–95

```
79 Инициализирует — : bEnabled(bInEnabled) , Source(FTransform::Identity) , Target(FTransform::Identity) , RotationComponent(ERotationComponent::SwingAngle) , TwistAxis(FVector(1.f, 0.f, 0.f)) , bUseAbsoluteAngle(false) , SourceMinimum(0.f) , SourceMaximum(45.f) , TargetMinimum(0.f) , TargetMaximum(45.f) , EasingType(EEasingFuncType::Linear) , CustomCurve(FRuntimeFloatCurve()) , bFlipEasing(false) , EasingWeight(1.f) , bClamp(false)
94 Пустое тело функции.
```

<a id="sym-1165947"></a>

## IAnimGraphRuntime_SequencerMixerTargetConnector::GetModularFeatureName

Source/Runtime/AnimGraphRuntime/Public/IAnimGraphRuntime_SequencerMixerTargetConnector.h, строка 13 · function

```
FName IAnimGraphRuntime_SequencerMixerTargetConnector::GetModularFeatureName()
```

AST · строки 13–17

```
15 Объявляет — static FName FeatureName = FName(TEXT("AnimGraphRuntime_SequencerMixerTargetConnector"));
16 Возвращает FeatureName
```

<a id="sym-1165948"></a>

## IAnimGraphRuntime_SequencerMixerTargetConnector::Get

Source/Runtime/AnimGraphRuntime/Public/IAnimGraphRuntime_SequencerMixerTargetConnector.h, строка 19 · function

```
const IAnimGraphRuntime_SequencerMixerTargetConnector * IAnimGraphRuntime_SequencerMixerTargetConnector::Get()
```

AST · строки 19–26

```
21 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAnimGraphRuntime_SequencerMixerTargetConnector::GetModularFeatureName()))
23   Возвращает &IModularFeatures::Get().GetModularFeature<IAnimGraphRuntime_SequencerMixerTargetConnector>(IAnimGraphRuntime_SequencerMixerTargetConnector::GetModularFeatureName())
25 Возвращает nullptr
```

<a id="sym-1165949"></a>

## IAnimGraphRuntime_SequencerMixerTargetConnector::~IAnimGraphRuntime_SequencerMixerTargetConnector

Source/Runtime/AnimGraphRuntime/Public/IAnimGraphRuntime_SequencerMixerTargetConnector.h, строка 28 · prototype

```
IAnimGraphRuntime_SequencerMixerTargetConnector::~IAnimGraphRuntime_SequencerMixerTargetConnector()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1165950"></a>

## IAnimGraphRuntime_SequencerMixerTargetConnector::ApplySequencerMixedPose

Source/Runtime/AnimGraphRuntime/Public/IAnimGraphRuntime_SequencerMixerTargetConnector.h, строка 30 · prototype

```
void IAnimGraphRuntime_SequencerMixerTargetConnector::ApplySequencerMixedPose(FPoseContext & Output,FName InTargetName) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1165951"></a>

## UKismetAnimationLibrary::K2_TwoBoneIK

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 37 · prototype

```
void UKismetAnimationLibrary::K2_TwoBoneIK(const FVector & RootPos,const FVector & JointPos,const FVector & EndPos,const FVector & JointTarget,const FVector & Effector,FVector & OutJointPos,FVector & OutEndPos,bool bAllowStretching,float StartStretchRatio,float MaxStretchScale)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164885)

Комментарий исходника

```
Computes the transform for two bones using inverse kinematics.

@param RootPos The input root position of the two bone chain
@param JointPos The input center (elbow) position of the two bone chain
@param EndPos The input end (wrist) position of the two bone chain
@param JointTarget The IK target for the write to reach
@param Effector The position of the target effector for the IK Chain.
@param OutJointPos The resulting position for the center (elbow)
@param OutEndPos The resulting position for the end (wrist)
@param bAllowStretching If set to true the bones are allowed to stretch
@param StartStretchRatio The ratio at which the bones should start to stretch. The higher the value, the later the stretching wil start.
@param MaxStretchScale The maximum multiplier for the stretch to reach.
```

<a id="sym-1165952"></a>

## UKismetAnimationLibrary::K2_LookAt

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 61 · prototype

```
FTransform UKismetAnimationLibrary::K2_LookAt(const FTransform & CurrentTransform,const FVector & TargetPosition,FVector LookAtVector,bool bUseUpVector,FVector UpVector,float ClampConeInDegree)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164886)

Комментарий исходника

```
Computes the transform which is "looking" at target position with a local axis.

@param CurrentTransform The input transform to modify
@param TargetPosition The position this transform should look at
@param LookAtVector The local vector to align with the target
@param bUseUpVector If set to true the lookat will also perform a twist rotation
@param UpVector The position to use for the upvector target (only used is bUseUpVector is turned on)
@param ClampConeInDegree A limit for only allowing the lookat to rotate as much as defined by the float value
```

<a id="sym-1165953"></a>

## UKismetAnimationLibrary::K2_DistanceBetweenTwoSocketsAndMapRange

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 85 · prototype

```
float UKismetAnimationLibrary::K2_DistanceBetweenTwoSocketsAndMapRange(const USkeletalMeshComponent * Component,const FName SocketOrBoneNameA,ERelativeTransformSpace SocketSpaceA,const FName SocketOrBoneNameB,ERelativeTransformSpace SocketSpaceB,bool bRemapRange,float InRangeMin,float InRangeMax,float OutRangeMin,float OutRangeMax)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164887)

Комментарий исходника

```
Computes the distance between two bones / sockets and can remap the range.

@param Component The skeletal component to look for the sockets / bones within
@param SocketOrBoneNameA The name of the first socket / bone
@param SocketSpaceA The space for the first socket / bone
@param SocketOrBoneNameB The name of the second socket / bone
@param SocketSpaceB The space for the second socket / bone
@param bRemapRange If set to true, the distance will be remapped using the range parameters
@param InRangeMin The minimum for the input range (commonly == 0.0)
@param InRangeMax The maximum for the input range (the max expected distance)
@param OutRangeMin The minimum for the output range (commonly == 0.0)
@param OutRangeMax The maximum for the output range (commonly == 1.0)
```

<a id="sym-1165954"></a>

## UKismetAnimationLibrary::K2_DirectionBetweenSockets

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 105 · prototype

```
FVector UKismetAnimationLibrary::K2_DirectionBetweenSockets(const USkeletalMeshComponent * Component,const FName SocketOrBoneNameFrom,const FName SocketOrBoneNameTo)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164888)

Комментарий исходника

```
Computes the direction between two bones / sockets.

@param Component The skeletal component to look for the sockets / bones within
@param SocketOrBoneNameFrom The name of the first socket / bone
@param SocketOrBoneNameTo The name of the second socket / bone
```

<a id="sym-1165955"></a>

## UKismetAnimationLibrary::K2_MakePerlinNoiseVectorAndRemap

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 121 · prototype

```
FVector UKismetAnimationLibrary::K2_MakePerlinNoiseVectorAndRemap(float X,float Y,float Z,float RangeOutMinX,float RangeOutMaxX,float RangeOutMinY,float RangeOutMaxY,float RangeOutMinZ,float RangeOutMaxZ)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164889)

Комментарий исходника

```
This function creates perlin noise from input X, Y, Z, and then range map to RangeOut, and out put to OutX, OutY, OutZ

@param X The x component for the input position of the noise
@param Y The y component for the input position of the noise
@param Z The z component for the input position of the noise
@param RangeOutMinX The minimum for the output range for the x component
@param RangeOutMaxX The maximum for the output range for the x component
@param RangeOutMinY The minimum for the output range for the y component
@param RangeOutMaxY The maximum for the output range for the y component
@param RangeOutMinZ The minimum for the output range for the z component
@param RangeOutMaxZ The maximum for the output range for the z component
```

<a id="sym-1165956"></a>

## UKismetAnimationLibrary::K2_MakePerlinNoiseAndRemap

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 141 · prototype

```
float UKismetAnimationLibrary::K2_MakePerlinNoiseAndRemap(float Value,float RangeOutMin,float RangeOutMax)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164890)

Комментарий исходника

```
This function creates perlin noise for a single float and then range map to RangeOut

@param Value The input value for the noise function
@param RangeOutMin The minimum for the output range
@param RangeOutMax The maximum for the output range
```

<a id="sym-1165957"></a>

## UKismetAnimationLibrary::K2_CalculateVelocityFromPositionHistory

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 159 · prototype

```
float UKismetAnimationLibrary::K2_CalculateVelocityFromPositionHistory(float DeltaSeconds,FVector Position,FPositionHistory & History,int32 NumberOfSamples,float VelocityMin,float VelocityMax)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164891)

Комментарий исходника

```
This function calculates the velocity of a position changing over time.
You need to hook up a valid PositionHistory variable to this for storage.

@param DeltaSeconds The time passed in seconds
@param Position The position to track over time.
@param History The history to use for storage.
@param NumberOfSamples The number of samples to use for the history. The higher the number of samples - the smoother the velocity changes.
@param VelocityMin The minimum velocity to use for normalization (if both min and max are set to 0, normalization is turned off)
@param VelocityMax The maximum velocity to use for normalization (if both min and max are set to 0, normalization is turned off)
```

<a id="sym-1165958"></a>

## UKismetAnimationLibrary::K2_CalculateVelocityFromSockets

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 187 · prototype

```
float UKismetAnimationLibrary::K2_CalculateVelocityFromSockets(float DeltaSeconds,USkeletalMeshComponent * Component,const FName SocketOrBoneName,const FName ReferenceSocketOrBone,ERelativeTransformSpace SocketSpace,FVector OffsetInBoneSpace,FPositionHistory & History,int32 NumberOfSamples,float VelocityMin,float VelocityMax,EEasingFuncType EasingType,const FRuntimeFloatCurve & CustomCurve)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164892)

Комментарий исходника

```
This function calculates the velocity of an offset position on a bone / socket over time.
The bone's / socket's motion can be expressed within a reference frame (another bone / socket). 
You need to hook up a valid PositionHistory variable to this for storage.

@param DeltaSeconds The time passed in seconds
@param Component The skeletal component to look for the bones / sockets
@param SocketOrBoneName The name of the bone / socket to track.
@param ReferenceSocketOrBone The name of the bone / socket to use as a frame of reference (or None if no frame of reference == world space).
@param SocketSpace The space to use for the two sockets / bones
@param OffsetInBoneSpace The relative position in the space of the bone / socket to track over time.
@param History The history to use for storage.
@param NumberOfSamples The number of samples to use for the history. The higher the number of samples - the smoother the velocity changes.
@param VelocityMin The minimum velocity to use for normalization (if both min and max are set to 0, normalization is turned off)
@param VelocityMax The maximum velocity to use for normalization (if both min and max are set to 0, normalization is turned off)
@param EasingType The easing function to use
@param CustomCurve The curve to use if the easing type is "Custom"
```

<a id="sym-1165959"></a>

## UKismetAnimationLibrary::K2_StartProfilingTimer

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 206 · prototype

```
void UKismetAnimationLibrary::K2_StartProfilingTimer()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164893)

Комментарий исходника

```
This function starts measuring the time for a profiling bracket
```

<a id="sym-1165960"></a>

## UKismetAnimationLibrary::K2_EndProfilingTimer

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 216 · prototype

```
float UKismetAnimationLibrary::K2_EndProfilingTimer(bool bLog=true,const FString & LogPrefix="")
```

[Разбор связанной реализации](symbols-1165.md#sym-1164894)

Комментарий исходника

```
This function ends measuring a profiling bracket and optionally logs the result

 @param bLog If set to true the result is logged to the OutputLog
 @param LogPrefix A prefix to use for the log
 @result The time spent in milliseconds
```

<a id="sym-1165961"></a>

## UKismetAnimationLibrary::CalculateDirection

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationLibrary.h, строка 225 · prototype

```
float UKismetAnimationLibrary::CalculateDirection(const FVector & Velocity,const FRotator & BaseRotation)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164895)

Комментарий исходника

```
Returns degree of the angle between Velocity and Rotation forward vector
The range of return will be from [-180, 180]. Useful for feeding directional blendspaces.
@param	Velocity		The velocity to use as direction relative to BaseRotation
@param	BaseRotation	The base rotation, e.g. of a pawn
```

<a id="sym-1165962"></a>

## FPositionHistory::FPositionHistory

Source/Runtime/AnimGraphRuntime/Public/KismetAnimationTypes.h, строка 24 · function

```
FPositionHistory::FPositionHistory()
```

AST · строки 24–29

```
25 Инициализирует — : Positions(TArray<FVector>()) , Range(0.f) , Velocities(TArray<float>()) , LastIndex(0)
29 Пустое тело функции.
```

<a id="sym-1165963"></a>

## ULayeredBoneBlendLibrary::ConvertToLayeredBoneBlend

Source/Runtime/AnimGraphRuntime/Public/LayeredBoneBlendLibrary.h, строка 32 · prototype

```
FLayeredBoneBlendReference ULayeredBoneBlendLibrary::ConvertToLayeredBoneBlend(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164896)

Комментарий исходника

```
Get a layered bone blend context from an anim node context.
```

<a id="sym-1165964"></a>

## ULayeredBoneBlendLibrary::ConvertToLayeredBlendPerBonePure

Source/Runtime/AnimGraphRuntime/Public/LayeredBoneBlendLibrary.h, строка 36 · function

```
void ULayeredBoneBlendLibrary::ConvertToLayeredBlendPerBonePure(const FAnimNodeReference & Node,FLayeredBoneBlendReference & LayeredBoneBlend,bool & Result)
```

AST · строки 36–41

```
38 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
39 Записывает в LayeredBoneBlend значение ConvertToLayeredBoneBlend(Node, ConversionResult)
40 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1165965"></a>

## ULayeredBoneBlendLibrary::GetNumPoses

Source/Runtime/AnimGraphRuntime/Public/LayeredBoneBlendLibrary.h, строка 45 · prototype

```
int32 ULayeredBoneBlendLibrary::GetNumPoses(const FLayeredBoneBlendReference & LayeredBoneBlend)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164897)

Комментарий исходника

```
Get the number of poses that a layered bone blend node has (this does not include the base pose)
```

<a id="sym-1165966"></a>

## ULayeredBoneBlendLibrary::SetBlendMask

Source/Runtime/AnimGraphRuntime/Public/LayeredBoneBlendLibrary.h, строка 55 · prototype

```
FLayeredBoneBlendReference ULayeredBoneBlendLibrary::SetBlendMask(const FAnimUpdateContext & UpdateContext,const FLayeredBoneBlendReference & LayeredBoneBlend,int32 PoseIndex,FName BlendMaskName)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164899)

Комментарий исходника

```
Sets the currently-used blend mask for a blended input pose by name.
@param	UpdateContext		The update context to use. This is used to extract the current skeleton to derive the blend mask from
@param	LayeredBoneBlend	A reference to the node
@param	PoseIndex			The pose index to set the blend mask for
@param	BlendMaskName	The name of the blend mask to use
```

<a id="sym-1165967"></a>

## ULinkedAnimGraphLibrary::ConvertToLinkedAnimGraph

Source/Runtime/AnimGraphRuntime/Public/LinkedAnimGraphLibrary.h, строка 29 · prototype

```
FLinkedAnimGraphReference ULinkedAnimGraphLibrary::ConvertToLinkedAnimGraph(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164901)

Комментарий исходника

```
Get a linked anim graph reference from an anim node reference
```

<a id="sym-1165968"></a>

## ULinkedAnimGraphLibrary::ConvertToLinkedAnimGraphPure

Source/Runtime/AnimGraphRuntime/Public/LinkedAnimGraphLibrary.h, строка 33 · function

```
void ULinkedAnimGraphLibrary::ConvertToLinkedAnimGraphPure(const FAnimNodeReference & Node,FLinkedAnimGraphReference & LinkedAnimGraph,bool & Result)
```

AST · строки 33–38

```
35 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
36 Записывает в LinkedAnimGraph значение ConvertToLinkedAnimGraph(Node, ConversionResult)
37 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1165969"></a>

## ULinkedAnimGraphLibrary::HasLinkedAnimInstance

Source/Runtime/AnimGraphRuntime/Public/LinkedAnimGraphLibrary.h, строка 42 · prototype

```
bool ULinkedAnimGraphLibrary::HasLinkedAnimInstance(const FLinkedAnimGraphReference & Node)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164902)

Комментарий исходника

```
Returns whether the node hosts an instance (e.g. linked anim graph or layer)
```

<a id="sym-1165970"></a>

## ULinkedAnimGraphLibrary::GetLinkedAnimInstance

Source/Runtime/AnimGraphRuntime/Public/LinkedAnimGraphLibrary.h, строка 46 · prototype

```
UAnimInstance * ULinkedAnimGraphLibrary::GetLinkedAnimInstance(const FLinkedAnimGraphReference & Node)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164904)

Комментарий исходника

```
Get the linked instance is hosted by this node. If the node does not host an instance then HasLinkedAnimInstance will return false
```

<a id="sym-1165971"></a>

## UMirrorAnimLibrary::ConvertToMirrorNode

Source/Runtime/AnimGraphRuntime/Public/MirrorAnimLibrary.h, строка 29 · prototype

```
FMirrorAnimNodeReference UMirrorAnimLibrary::ConvertToMirrorNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164907)

Комментарий исходника

```
Get a mirror node context from an anim node context
```

<a id="sym-1165972"></a>

## UMirrorAnimLibrary::ConvertToMirrorNodePure

Source/Runtime/AnimGraphRuntime/Public/MirrorAnimLibrary.h, строка 33 · function

```
void UMirrorAnimLibrary::ConvertToMirrorNodePure(const FAnimNodeReference & Node,FMirrorAnimNodeReference & MirrorNode,bool & Result)
```

AST · строки 33–38

```
35 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
36 Записывает в MirrorNode значение ConvertToMirrorNode(Node, ConversionResult)
37 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1165973"></a>

## UMirrorAnimLibrary::SetMirror

Source/Runtime/AnimGraphRuntime/Public/MirrorAnimLibrary.h, строка 42 · prototype

```
FMirrorAnimNodeReference UMirrorAnimLibrary::SetMirror(const FMirrorAnimNodeReference & MirrorNode,bool bInMirror)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164908)

Комментарий исходника

```
Set the mirror state
```

<a id="sym-1165974"></a>

## UMirrorAnimLibrary::SetMirrorTransitionBlendTime

Source/Runtime/AnimGraphRuntime/Public/MirrorAnimLibrary.h, строка 46 · prototype

```
FMirrorAnimNodeReference UMirrorAnimLibrary::SetMirrorTransitionBlendTime(const FMirrorAnimNodeReference & MirrorNode,float InBlendTime)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164910)

Комментарий исходника

```
Set how long to blend using inertialization when switching mirrored state
```

<a id="sym-1165975"></a>

## UMirrorAnimLibrary::GetMirror

Source/Runtime/AnimGraphRuntime/Public/MirrorAnimLibrary.h, строка 50 · prototype

```
bool UMirrorAnimLibrary::GetMirror(const FMirrorAnimNodeReference & MirrorNode)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164912)

Комментарий исходника

```
Get the mirror state
```

<a id="sym-1165976"></a>

## UMirrorAnimLibrary::GetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Public/MirrorAnimLibrary.h, строка 54 · prototype

```
UMirrorDataTable * UMirrorAnimLibrary::GetMirrorDataTable(const FMirrorAnimNodeReference & MirrorNode)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164914)

Комментарий исходника

```
Get MirrorDataTable used to perform mirroring
```

<a id="sym-1165977"></a>

## UMirrorAnimLibrary::GetMirrorTransitionBlendTime

Source/Runtime/AnimGraphRuntime/Public/MirrorAnimLibrary.h, строка 58 · prototype

```
float UMirrorAnimLibrary::GetMirrorTransitionBlendTime(const FMirrorAnimNodeReference & MirrorNode)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164916)

Комментарий исходника

```
Get how long to blend using inertialization when switching mirrored state
```

<a id="sym-1165978"></a>

## UModifyCurveAnimLibrary::ConvertToModifyCurveNode

Source/Runtime/AnimGraphRuntime/Public/ModifyCurveLibrary.h, строка 29 · prototype

```
FModifyCurveAnimNodeReference UModifyCurveAnimLibrary::ConvertToModifyCurveNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164919)

Комментарий исходника

```
Get a modify curve node context from an anim node context
```

<a id="sym-1165979"></a>

## UModifyCurveAnimLibrary::ConvertToModifyCurveNodePure

Source/Runtime/AnimGraphRuntime/Public/ModifyCurveLibrary.h, строка 33 · function

```
void UModifyCurveAnimLibrary::ConvertToModifyCurveNodePure(const FAnimNodeReference & Node,FModifyCurveAnimNodeReference & ModifyCurveNode,bool & Result)
```

AST · строки 33–38

```
35 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
36 Записывает в ModifyCurveNode значение ConvertToModifyCurveNode(Node, ConversionResult)
37 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1165980"></a>

## UModifyCurveAnimLibrary::SetCurveMap

Source/Runtime/AnimGraphRuntime/Public/ModifyCurveLibrary.h, строка 41 · prototype

```
FModifyCurveAnimNodeReference UModifyCurveAnimLibrary::SetCurveMap(const FModifyCurveAnimNodeReference & ModifyCurveNode,const TMap<FName,float> & InCurveMap)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164920)

<a id="sym-1165981"></a>

## UModifyCurveAnimLibrary::GetApplyMode

Source/Runtime/AnimGraphRuntime/Public/ModifyCurveLibrary.h, строка 44 · prototype

```
EModifyCurveApplyMode UModifyCurveAnimLibrary::GetApplyMode(const FModifyCurveAnimNodeReference & ModifyCurveNode)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164922)

<a id="sym-1165982"></a>

## UModifyCurveAnimLibrary::SetApplyMode

Source/Runtime/AnimGraphRuntime/Public/ModifyCurveLibrary.h, строка 47 · prototype

```
FModifyCurveAnimNodeReference UModifyCurveAnimLibrary::SetApplyMode(const FModifyCurveAnimNodeReference & ModifyCurveNode,EModifyCurveApplyMode InMode)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164924)

<a id="sym-1165983"></a>

## UModifyCurveAnimLibrary::GetAlpha

Source/Runtime/AnimGraphRuntime/Public/ModifyCurveLibrary.h, строка 50 · prototype

```
float UModifyCurveAnimLibrary::GetAlpha(const FModifyCurveAnimNodeReference & ModifyCurveNode)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164926)

<a id="sym-1165984"></a>

## UModifyCurveAnimLibrary::SetAlpha

Source/Runtime/AnimGraphRuntime/Public/ModifyCurveLibrary.h, строка 53 · prototype

```
FModifyCurveAnimNodeReference UModifyCurveAnimLibrary::SetAlpha(const FModifyCurveAnimNodeReference & ModifyCurveNode,float InAlpha)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164928)

<a id="sym-1165985"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMontagePlayDelegate,FName,NotifyName)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMontagePlayDelegate,FName,NotifyName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1165986"></a>

## UPlayMontageCallbackProxy::CreateProxyObjectForPlayMontage

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 38 · prototype

```
UPlayMontageCallbackProxy * UPlayMontageCallbackProxy::CreateProxyObjectForPlayMontage(class USkeletalMeshComponent * InSkeletalMeshComponent,class UAnimMontage * MontageToPlay,float PlayRate=1.f,float StartingPosition=0.f,FName StartingSection=NAME_None,bool bShouldStopAllMontages=true)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164931)

Комментарий исходника

```
Called to perform the query internally
```

<a id="sym-1165987"></a>

## UPlayMontageCallbackProxy::BeginDestroy

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 48 · prototype

```
void UPlayMontageCallbackProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164939)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1165988"></a>

## UPlayMontageCallbackProxy::OnMontageBlendingOut

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 53 · prototype

```
void UPlayMontageCallbackProxy::OnMontageBlendingOut(UAnimMontage * Montage,bool bInterrupted)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164936)

<a id="sym-1165989"></a>

## UPlayMontageCallbackProxy::OnMontageEnded

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 56 · prototype

```
void UPlayMontageCallbackProxy::OnMontageEnded(UAnimMontage * Montage,bool bInterrupted)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164937)

<a id="sym-1165990"></a>

## UPlayMontageCallbackProxy::OnNotifyBeginReceived

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 59 · prototype

```
void UPlayMontageCallbackProxy::OnNotifyBeginReceived(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164934)

<a id="sym-1165991"></a>

## UPlayMontageCallbackProxy::OnNotifyEndReceived

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 62 · prototype

```
void UPlayMontageCallbackProxy::OnNotifyEndReceived(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164935)

<a id="sym-1165992"></a>

## UPlayMontageCallbackProxy::IsNotifyValid

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 69 · prototype

```
bool UPlayMontageCallbackProxy::IsNotifyValid(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164933)

<a id="sym-1165993"></a>

## UPlayMontageCallbackProxy::UnbindDelegates

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 70 · prototype

```
void UPlayMontageCallbackProxy::UnbindDelegates()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164938)

<a id="sym-1165994"></a>

## UPlayMontageCallbackProxy::PlayMontage

Source/Runtime/AnimGraphRuntime/Public/PlayMontageCallbackProxy.h, строка 77 · prototype

```
bool UPlayMontageCallbackProxy::PlayMontage(class USkeletalMeshComponent * InSkeletalMeshComponent,class UAnimMontage * MontageToPlay,float PlayRate=1.f,float StartingPosition=0.f,FName StartingSection=NAME_None,bool bShouldStopAllMontages=true)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164932)

Комментарий исходника

```
Attempts to play a montage with the specified settings. Returns whether it started or not.
```

<a id="sym-1165995"></a>

## RBFDistanceMetric::Euclidean

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 19 · function

```
double RBFDistanceMetric::Euclidean(const FVector & A,const FVector & B)
```

Возвращает результат FVector::Distance с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FVector::Distance(A, B)
```

<a id="sym-1165996"></a>

## RBFDistanceMetric::Manhattan

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 25 · function

```
double RBFDistanceMetric::Manhattan(const FVector & A,const FVector & B)
```

AST · строки 25–29

```
27 Объявляет — FVector AbsDiff = (A - B).GetAbs();
28 Возвращает AbsDiff.X + AbsDiff.Y + AbsDiff.Z
```

<a id="sym-1165997"></a>

## RBFDistanceMetric::ArcLength

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 33 · function

```
double RBFDistanceMetric::ArcLength(const FVector & A,const FVector B)
```

AST · строки 33–36

```
35 Возвращает FMath::Acos(A.GetSafeNormal() | B.GetSafeNormal())
```

<a id="sym-1165998"></a>

## RBFDistanceMetric::Euclidean

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 42 · function

```
double RBFDistanceMetric::Euclidean(const FRotator & A,const FRotator & B)
```

AST · строки 42–50

```
44 Возвращает Euclidean(FVector(FMath::DegreesToRadians(A.Roll), FMath::DegreesToRadians(A.Pitch), FMath::DegreesToRadians(A.Yaw)), FVector(FMath::DegreesToRadians(B.Roll), FMath::DegreesToRadians(B.Pitch), FMath::DegreesToRadians(B.Yaw)))
```

<a id="sym-1165999"></a>

## RBFDistanceMetric::ArcLength

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 54 · function

```
double RBFDistanceMetric::ArcLength(const FRotator & A,const FRotator & B)
```

AST · строки 54–57

```
56 Возвращает FMath::Acos(A.Vector() | B.Vector())
```

<a id="sym-1166000"></a>

## RBFDistanceMetric::Euclidean

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 61 · function

```
double RBFDistanceMetric::Euclidean(const FQuat & A,const FQuat & B)
```

AST · строки 61–64

```
63 Возвращает (A - B).Size()
```

