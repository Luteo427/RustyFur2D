# Записи 1316001–1317000

[По модулям](README.md) · [Предыдущий том](symbols-1316.md) · [Следующий том](symbols-1318.md)

<a id="sym-1316001"></a>

## FBoneReference::Initialize

Source/Runtime/Engine/Private/Animation/BoneReference.cpp, строка 10 · function

```
bool FBoneReference::Initialize(const FBoneContainer & RequiredBones)
```

AST · строки 10–46

```
12 Ветка препроцессора — #if WITH_EDITOR
13   Записывает в BoneName значение *BoneName.ToString().TrimStartAndEnd()
16 Если (RequiredBones.IsValid())
18   Записывает в BoneIndex значение RequiredBones.GetPoseBoneIndexForBoneName(BoneName)
20   Записывает в bUseSkeletonIndex значение false
25   Если (BoneIndex == INDEX_NONE && BoneName != NAME_None)
27     Если (USkeleton* SkeletonAsset = RequiredBones.GetSkeletonAsset())
29       Если (SkeletonAsset->GetReferenceSkeleton().FindBoneIndex(BoneName) == INDEX_NONE)
31         Вызывает UE_LOGF(LogAnimation, Log, "FBoneReference::Initialize BoneIndex for Bone '%ls' does not exist in Skeleton '%ls'", *BoneName.ToString(), *GetNameSafe(SkeletonAsset))
37   Записывает в CachedCompactPoseIndex значение RequiredBones.MakeCompactPoseIndex(GetMeshPoseIndex(RequiredBones))
39 Иначе
41   Записывает в BoneIndex значение INDEX_NONE
42   Записывает в CachedCompactPoseIndex значение FCompactPoseBoneIndex(INDEX_NONE)
45 Возвращает BoneIndex != INDEX_NONE
```

<a id="sym-1316002"></a>

## FBoneReference::Initialize

Source/Runtime/Engine/Private/Animation/BoneReference.cpp, строка 48 · function

```
bool FBoneReference::Initialize(const USkeleton * Skeleton)
```

AST · строки 48–66

```
50 Если (Skeleton && (BoneName != NAME_None))
52   Ветка препроцессора — #if WITH_EDITOR
53     Записывает в BoneName значение *BoneName.ToString().TrimStartAndEnd()
55   Записывает в BoneIndex значение Skeleton->GetReferenceSkeleton().FindBoneIndex(BoneName)
56   Записывает в bUseSkeletonIndex значение true
58 Иначе
60   Записывает в BoneIndex значение INDEX_NONE
63 Записывает в CachedCompactPoseIndex значение FCompactPoseBoneIndex(INDEX_NONE)
65 Возвращает (BoneIndex != INDEX_NONE)
```

<a id="sym-1316003"></a>

## FBoneReference::IsValidToEvaluate

Source/Runtime/Engine/Private/Animation/BoneReference.cpp, строка 68 · function

```
bool FBoneReference::IsValidToEvaluate(const FBoneContainer & RequiredBones) const
```

AST · строки 68–71

```
70 Возвращает (BoneIndex != INDEX_NONE && RequiredBones.IsValid() && RequiredBones.Contains(BoneIndex))
```

<a id="sym-1316004"></a>

## FBoneReference::GetSkeletonPoseIndex

Source/Runtime/Engine/Private/Animation/BoneReference.cpp, строка 73 · function

```
FSkeletonPoseBoneIndex FBoneReference::GetSkeletonPoseIndex(const FBoneContainer & RequiredBones) const
```

AST · строки 73–89

```
76 Если (BoneIndex != INDEX_NONE)
78   Если (bUseSkeletonIndex)
80     Возвращает FSkeletonPoseBoneIndex(BoneIndex)
82   Иначе
84     Возвращает RequiredBones.GetSkeletonPoseIndexFromMeshPoseIndex(FMeshPoseBoneIndex(BoneIndex))
88 Возвращает FSkeletonPoseBoneIndex(INDEX_NONE)
```

<a id="sym-1316005"></a>

## FBoneReference::GetMeshPoseIndex

Source/Runtime/Engine/Private/Animation/BoneReference.cpp, строка 91 · function

```
FMeshPoseBoneIndex FBoneReference::GetMeshPoseIndex(const FBoneContainer & RequiredBones) const
```

AST · строки 91–107

```
94 Если (BoneIndex != INDEX_NONE)
96   Если (bUseSkeletonIndex)
98     Возвращает RequiredBones.GetMeshPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(BoneIndex))
100   Иначе
102     Возвращает FMeshPoseBoneIndex(BoneIndex)
106 Возвращает FMeshPoseBoneIndex(INDEX_NONE)
```

<a id="sym-1316006"></a>

## FBoneReference::GetCompactPoseIndex

Source/Runtime/Engine/Private/Animation/BoneReference.cpp, строка 109 · function

```
FCompactPoseBoneIndex FBoneReference::GetCompactPoseIndex(const FBoneContainer & RequiredBones) const
```

AST · строки 109–123

```
111 Если (bUseSkeletonIndex)
114   Если (BoneIndex != INDEX_NONE)
117     Возвращает RequiredBones.GetCompactPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(BoneIndex))
119   Возвращает FCompactPoseBoneIndex(INDEX_NONE)
122 Возвращает CachedCompactPoseIndex
```

<a id="sym-1316007"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/BoneReference.cpp, строка 126 · function

```
FArchive & operator <<(FArchive & Ar,FBoneReference & B)
```

Границы Ctags · строки 126–130

```
128 Операция — Ar << B.BoneName
129 Возвращает Ar
```

<a id="sym-1316008"></a>

## FBoneReference::Serialize

Source/Runtime/Engine/Private/Animation/BoneReference.cpp, строка 132 · function

```
bool FBoneReference::Serialize(FArchive & Ar)
```

AST · строки 132–136

```
134 Операция — Ar << *this
135 Возвращает true
```

<a id="sym-1316009"></a>

## FSocketReference::InitializeSocketInfo

Source/Runtime/Engine/Private/Animation/BoneSocketReference.cpp, строка 14 · function

```
void FSocketReference::InitializeSocketInfo(const FAnimInstanceProxy * InAnimInstanceProxy)
```

AST · строки 14–40

```
16 Записывает в CachedSocketMeshBoneIndex значение FMeshPoseBoneIndex(INDEX_NONE)
17 Записывает в CachedSocketCompactBoneIndex значение FCompactPoseBoneIndex(INDEX_NONE)
19 Если (SocketName != NAME_None)
21   Объявляет — const USkeletalMeshComponent* OwnerMeshComponent = InAnimInstanceProxy->GetSkelMeshComponent();
22   Если (OwnerMeshComponent && OwnerMeshComponent->DoesSocketExist(SocketName))
24     Объявляет — USkeletalMeshSocket const* const Socket = OwnerMeshComponent->GetSocketByName(SocketName);
25     Если (Socket)
27       Записывает в CachedSocketLocalTransform значение Socket->GetSocketLocalTransform()
29       Записывает в CachedSocketMeshBoneIndex значение FMeshPoseBoneIndex(OwnerMeshComponent->GetBoneIndex(Socket->BoneName))
31       Вызывает ensureMsgf(CachedSocketMeshBoneIndex.IsValid(), TEXT("%s : socket has invalid bone."), *SocketName.ToString())
34   Иначе
37     Вызывает UE_LOGF(LogAnimation, Warning, "%ls: socket doesn't exist", *SocketName.ToString())
```

<a id="sym-1316010"></a>

## FSocketReference::InitialzeCompactBoneIndex

Source/Runtime/Engine/Private/Animation/BoneSocketReference.cpp, строка 42 · function

```
void FSocketReference::InitialzeCompactBoneIndex(const FBoneContainer & RequiredBones)
```

AST · строки 42–49

```
44 Если (CachedSocketMeshBoneIndex.IsValid())
46   Объявляет — const FSkeletonPoseBoneIndex SocketBoneSkeletonIndex = RequiredBones.GetSkeletonPoseIndexFromMeshPoseIndex(CachedSocketMeshBoneIndex);
47   Записывает в CachedSocketCompactBoneIndex значение RequiredBones.GetCompactPoseIndexFromSkeletonPoseIndex(SocketBoneSkeletonIndex)
```

<a id="sym-1316011"></a>

## FCachedAnimStateData::IsValid

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 10 · function

```
bool FCachedAnimStateData::IsValid(UAnimInstance & InAnimInstance) const
```

AST · строки 10–37

```
12 Если (!bInitialized)
14   Записывает в bInitialized значение true
15   Если ((StateMachineName != NAME_None) && (StateName != NAME_None))
17     Объявляет — const FBakedAnimationStateMachine* MachineDescription = nullptr;
18     Вызывает InAnimInstance.GetStateMachineIndexAndDescription(StateMachineName, MachineIndex, &MachineDescription)
20     Если (MachineDescription)
22       Вызывает check(MachineIndex != INDEX_NONE)
23       Записывает в StateIndex значение MachineDescription->FindStateIndex(StateName)
24       Если (StateIndex == INDEX_NONE)
26         Вызывает UE_LOGF(LogAnimation, Warning, "FCachedAnimStateData::GetWeight StateName %ls not found in StateMachineName %ls in AnimBP: %ls. Renamed or deleted?", *StateName.ToString(), *StateMachineName.ToString(), *GetNameSafe(&InAnimInstance))
29     Иначе
31       Вызывает UE_LOGF(LogAnimation, Warning, "FCachedAnimStateData::GetWeight StateMachineName %ls not found! (With State %ls in AnimBP: %ls) Renamed or deleted?", *StateMachineName.ToString(), *StateName.ToString(), *GetNameSafe(&InAnimInstance))
36 Возвращает (StateIndex != INDEX_NONE)
```

<a id="sym-1316012"></a>

## FCachedAnimStateData::IsMachineRelevant

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 39 · function

```
float FCachedAnimStateData::IsMachineRelevant(UAnimInstance & InAnimInstance) const
```

AST · строки 39–42

```
41 Возвращает IsValid(InAnimInstance) ? FAnimWeight::IsRelevant(InAnimInstance.GetInstanceMachineWeight(MachineIndex)) : false
```

<a id="sym-1316013"></a>

## FCachedAnimStateData::GetWeight

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 44 · function

```
float FCachedAnimStateData::GetWeight(UAnimInstance & InAnimInstance) const
```

AST · строки 44–47

```
46 Возвращает IsValid(InAnimInstance) ? InAnimInstance.GetInstanceStateWeight(MachineIndex, StateIndex) : 0.f
```

<a id="sym-1316014"></a>

## FCachedAnimStateData::GetGlobalWeight

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 49 · function

```
float FCachedAnimStateData::GetGlobalWeight(UAnimInstance & InAnimInstance) const
```

AST · строки 49–52

```
51 Возвращает IsValid(InAnimInstance) ? (InAnimInstance.GetInstanceMachineWeight(MachineIndex) * InAnimInstance.GetInstanceStateWeight(MachineIndex, StateIndex)) : 0.f
```

<a id="sym-1316015"></a>

## FCachedAnimStateData::IsFullWeight

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 54 · function

```
bool FCachedAnimStateData::IsFullWeight(UAnimInstance & InAnimInstance) const
```

AST · строки 54–57

```
56 Возвращает FAnimWeight::IsFullWeight(GetWeight(InAnimInstance))
```

<a id="sym-1316016"></a>

## FCachedAnimStateData::IsRelevant

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 59 · function

```
bool FCachedAnimStateData::IsRelevant(UAnimInstance & InAnimInstance) const
```

AST · строки 59–62

```
61 Возвращает FAnimWeight::IsRelevant(GetWeight(InAnimInstance))
```

<a id="sym-1316017"></a>

## FCachedAnimStateData::IsActiveState

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 64 · function

```
bool FCachedAnimStateData::IsActiveState(class UAnimInstance & InAnimInstance) const
```

AST · строки 64–67

```
66 Возвращает IsValid(InAnimInstance) ? (InAnimInstance.GetCurrentStateName(MachineIndex) == StateName) : false
```

<a id="sym-1316018"></a>

## FCachedAnimStateData::WasAnimNotifyStateActive

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 69 · function

```
bool FCachedAnimStateData::WasAnimNotifyStateActive(UAnimInstance & InAnimInstance,TSubclassOf<UAnimNotifyState> AnimNotifyStateType) const
```

AST · строки 69–72

```
71 Возвращает IsValid(InAnimInstance) ? (InAnimInstance.WasAnimNotifyStateActiveInSourceState(MachineIndex, StateIndex, AnimNotifyStateType)) : false
```

<a id="sym-1316019"></a>

## FCachedAnimStateArray::IsValid

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 74 · function

```
bool FCachedAnimStateArray::IsValid(UAnimInstance & InAnimInstance) const
```

AST · строки 74–114

```
77 Если (!bCheckedValidity)
79   Записывает в bCheckedValidity значение true
80   Записывает в bCachedIsValid значение true
82   Если (States.Num() > 1)
84     Объявляет — FName StateMachineName = NAME_None;
85     Объявляет — TArray<TPair<FName,FName>> UniqueStateNames;
87     Перебор — for (const FCachedAnimStateData& State : States)
89       Если (StateMachineName == NAME_None)
91         Записывает в StateMachineName значение State.StateMachineName
93       Иначе
93         Если ((State.StateMachineName != NAME_None) && (State.StateMachineName != StateMachineName))
96           Записывает в bHasMultipleStateMachineEntries значение true
99       Объявляет — TPair<FName, FName> StateName = TPair<FName, FName>(State.StateMachineName, State.StateName);
100       Если (!UniqueStateNames.Contains(StateName))
102         Вызывает UniqueStateNames.Add(StateName)
104       Иначе
106         Вызывает UE_LOGF(LogAnimation, Warning, "FCachedAnimStateArray::IsValid StateName %ls from state machine %ls included multiple times in AnimBP: %ls.", *State.StateName.ToString(), *State.StateMachineName.ToString(), *GetNameSafe(&InAnimInstance))
107         Записывает в bCachedIsValid значение false
113 Возвращает bCachedIsValid
```

<a id="sym-1316020"></a>

## FCachedAnimStateArray::GetTotalWeight

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 116 · function

```
float FCachedAnimStateArray::GetTotalWeight(UAnimInstance & InAnimInstance) const
```

AST · строки 116–136

```
118 Если (IsValid(InAnimInstance))
120   Объявляет — float TotalWeight = 0.f;
121   Перебор — for (const FCachedAnimStateData& State : States)
123     Обновляет TotalWeight операцией += с State.GetWeight(InAnimInstance)
126   Если (bHasMultipleStateMachineEntries)
128     Возвращает TotalWeight
130   Иначе
132     Возвращает FMath::Min(TotalWeight, 1.f)
135 Возвращает 0.f
```

<a id="sym-1316021"></a>

## FCachedAnimStateArray::IsFullWeight

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 138 · function

```
bool FCachedAnimStateArray::IsFullWeight(UAnimInstance & InAnimInstance) const
```

AST · строки 138–164

```
140 Если (bHasMultipleStateMachineEntries)
143   Если (IsValid(InAnimInstance))
145     Объявляет — TMap<FName, float> TotalWeights;
146     Перебор — for (const FCachedAnimStateData& State : States)
148       Обновляет TotalWeights.FindOrAdd(State.StateMachineName) операцией += с State.GetWeight(InAnimInstance)
150     Перебор — for (const auto& Iter : TotalWeights)
152       Если (FAnimWeight::IsFullWeight(Iter.Value))
154         Возвращает true
158   Возвращает false
160 Иначе
162   Возвращает FAnimWeight::IsFullWeight(GetTotalWeight(InAnimInstance))
```

<a id="sym-1316022"></a>

## FCachedAnimStateArray::IsRelevant

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 166 · function

```
bool FCachedAnimStateArray::IsRelevant(UAnimInstance & InAnimInstance) const
```

AST · строки 166–180

```
168 Если (IsValid(InAnimInstance))
170   Перебор — for (const FCachedAnimStateData& State : States)
172     Если (State.IsRelevant(InAnimInstance))
174       Возвращает true
179 Возвращает false
```

<a id="sym-1316023"></a>

## FCachedAnimAssetPlayerData::CacheIndices

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 182 · function

```
void FCachedAnimAssetPlayerData::CacheIndices(UAnimInstance & InAnimInstance) const
```

AST · строки 182–196

```
184 Если (!bInitialized)
186   Записывает в bInitialized значение true
187   Если ((StateMachineName != NAME_None) && (StateName != NAME_None))
189     Записывает в Index значение InAnimInstance.GetInstanceAssetPlayerIndex(StateMachineName, StateName)
190     Если (Index == INDEX_NONE)
192       Вызывает UE_LOGF(LogAnimation, Warning, "FCachedAnimAssetPlayerData::GetAssetPlayerTime StateName %ls not found in StateMachineName %ls in AnimBP: %ls. Renamed or deleted?", *StateName.ToString(), *StateMachineName.ToString(), *GetNameSafe(&InAnimInstance))
```

<a id="sym-1316024"></a>

## FCachedAnimAssetPlayerData::GetAssetPlayerTime

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 198 · function

```
float FCachedAnimAssetPlayerData::GetAssetPlayerTime(UAnimInstance & InAnimInstance) const
```

AST · строки 198–208

```
200 Вызывает CacheIndices(InAnimInstance)
202 Если (Index != INDEX_NONE)
204   Возвращает InAnimInstance.GetInstanceAssetPlayerTime(Index)
207 Возвращает 0.f
```

<a id="sym-1316025"></a>

## FCachedAnimAssetPlayerData::GetAssetPlayerTimeRatio

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 210 · function

```
float FCachedAnimAssetPlayerData::GetAssetPlayerTimeRatio(UAnimInstance & InAnimInstance) const
```

AST · строки 210–220

```
212 Вызывает CacheIndices(InAnimInstance)
214 Если (Index != INDEX_NONE)
216   Возвращает InAnimInstance.GetInstanceAssetPlayerTimeFraction(Index)
219 Возвращает 0.0f
```

<a id="sym-1316026"></a>

## FCachedAnimRelevancyData::CacheIndices

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 222 · function

```
void FCachedAnimRelevancyData::CacheIndices(UAnimInstance & InAnimInstance) const
```

AST · строки 222–251

```
224 Если (!bInitialized)
226   Записывает в bInitialized значение true
227   Если ((StateMachineName != NAME_None) && (StateName != NAME_None))
229     Если (MachineIndex == INDEX_NONE)
231       Записывает в MachineIndex значение InAnimInstance.GetStateMachineIndex(StateMachineName)
232       Если (MachineIndex == INDEX_NONE)
234         Вызывает UE_LOGF(LogAnimation, Warning, "FCachedAnimRelevancyData::CacheIndices StateMachineName %ls not found in AnimBP: %ls. Renamed or deleted?", *StateMachineName.ToString(), *GetNameSafe(&InAnimInstance))
237     Если (StateIndex == INDEX_NONE)
239       Объявляет — const FBakedAnimationStateMachine* MachinePtr = InAnimInstance.GetStateMachineInstanceDesc(StateMachineName);
240       Если (MachinePtr)
242         Записывает в StateIndex значение MachinePtr->FindStateIndex(StateName)
243         Если (StateIndex == INDEX_NONE)
245           Вызывает UE_LOGF(LogAnimation, Warning, "FCachedAnimRelevancyData::CacheIndices StateName %ls not found in StateMachineName %ls in AnimBP: %ls. Renamed or deleted?", *StateName.ToString(), *StateMachineName.ToString(), *GetNameSafe(&InAnimInstance))
```

<a id="sym-1316027"></a>

## FCachedAnimRelevancyData::GetRelevantAnimTime

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 253 · function

```
float FCachedAnimRelevancyData::GetRelevantAnimTime(UAnimInstance & InAnimInstance) const
```

AST · строки 253–263

```
255 Вызывает CacheIndices(InAnimInstance)
257 Если (MachineIndex != INDEX_NONE && StateIndex != INDEX_NONE)
259   Возвращает InAnimInstance.GetRelevantAnimTime(MachineIndex, StateIndex)
262 Возвращает 0.f
```

<a id="sym-1316028"></a>

## FCachedAnimRelevancyData::GetRelevantAnimTimeFraction

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 265 · function

```
float FCachedAnimRelevancyData::GetRelevantAnimTimeFraction(UAnimInstance & InAnimInstance) const
```

AST · строки 265–275

```
267 Вызывает CacheIndices(InAnimInstance)
269 Если (MachineIndex != INDEX_NONE && StateIndex != INDEX_NONE)
271   Возвращает InAnimInstance.GetRelevantAnimTimeFraction(MachineIndex, StateIndex)
274 Возвращает 0.f
```

<a id="sym-1316029"></a>

## FCachedAnimRelevancyData::GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 277 · function

```
float FCachedAnimRelevancyData::GetRelevantAnimTimeRemaining(UAnimInstance & InAnimInstance) const
```

AST · строки 277–287

```
279 Вызывает CacheIndices(InAnimInstance)
281 Если (MachineIndex != INDEX_NONE && StateIndex != INDEX_NONE)
283   Возвращает InAnimInstance.GetRelevantAnimTimeRemaining(MachineIndex, StateIndex)
286 Возвращает 0.f
```

<a id="sym-1316030"></a>

## FCachedAnimRelevancyData::GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 289 · function

```
float FCachedAnimRelevancyData::GetRelevantAnimTimeRemainingFraction(UAnimInstance & InAnimInstance) const
```

AST · строки 289–299

```
291 Вызывает CacheIndices(InAnimInstance)
293 Если (MachineIndex != INDEX_NONE && StateIndex != INDEX_NONE)
295   Возвращает InAnimInstance.GetRelevantAnimTimeRemainingFraction(MachineIndex, StateIndex)
298 Возвращает 0.f
```

<a id="sym-1316031"></a>

## FCachedAnimTransitionData::CacheIndices

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 301 · function

```
void FCachedAnimTransitionData::CacheIndices(UAnimInstance & InAnimInstance) const
```

AST · строки 301–330

```
303 Если (!bInitialized)
305   Записывает в bInitialized значение true
306   Если ((StateMachineName != NAME_None) && (FromStateName != NAME_None) && (ToStateName != NAME_None))
308     Если (MachineIndex == INDEX_NONE)
310       Записывает в MachineIndex значение InAnimInstance.GetStateMachineIndex(StateMachineName)
311       Если (MachineIndex == INDEX_NONE)
313         Вызывает UE_LOGF(LogAnimation, Warning, "FCachedAnimTransitionData::CacheIndices StateMachineName %ls in AnimBP: %ls not found. Renamed or deleted?", *StateMachineName.ToString(), *GetNameSafe(&InAnimInstance))
316     Если (TransitionIndex == INDEX_NONE)
318       Объявляет — const FBakedAnimationStateMachine* MachinePtr = InAnimInstance.GetStateMachineInstanceDesc(StateMachineName);
319       Если (MachinePtr)
321         Записывает в TransitionIndex значение MachinePtr->FindTransitionIndex(FromStateName, ToStateName)
322         Если (TransitionIndex == INDEX_NONE)
324           Вызывает UE_LOGF(LogAnimation, Warning, "FCachedAnimTransitionData::CacheIndices Transition from %ls to %ls not found in StateMachineName %ls in AnimBP: %ls. Renamed or deleted?", *FromStateName.ToString(), *ToStateName.ToString(), *StateMachineName.ToString(), *GetNameSafe(&InAnimInstance))
```

<a id="sym-1316032"></a>

## FCachedAnimTransitionData::GetCrossfadeDuration

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 332 · function

```
float FCachedAnimTransitionData::GetCrossfadeDuration(UAnimInstance & InAnimInstance) const
```

AST · строки 332–342

```
334 Вызывает CacheIndices(InAnimInstance)
336 Если (MachineIndex != INDEX_NONE && TransitionIndex != INDEX_NONE)
338   Возвращает InAnimInstance.GetInstanceTransitionCrossfadeDuration(MachineIndex, TransitionIndex)
341 Возвращает 0.f
```

<a id="sym-1316033"></a>

## FCachedAnimTransitionData::GetTimeElapsed

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 344 · function

```
float FCachedAnimTransitionData::GetTimeElapsed(UAnimInstance & InAnimInstance) const
```

AST · строки 344–354

```
346 Вызывает CacheIndices(InAnimInstance)
348 Если (MachineIndex != INDEX_NONE && TransitionIndex != INDEX_NONE)
350   Возвращает InAnimInstance.GetInstanceTransitionTimeElapsed(MachineIndex, TransitionIndex)
353 Возвращает 0.f
```

<a id="sym-1316034"></a>

## FCachedAnimTransitionData::GetTimeElapsedFraction

Source/Runtime/Engine/Private/Animation/CachedAnimData.cpp, строка 356 · function

```
float FCachedAnimTransitionData::GetTimeElapsedFraction(UAnimInstance & InAnimInstance) const
```

AST · строки 356–366

```
358 Вызывает CacheIndices(InAnimInstance)
360 Если (MachineIndex != INDEX_NONE && TransitionIndex != INDEX_NONE)
362   Возвращает InAnimInstance.GetInstanceTransitionTimeElapsedFraction(MachineIndex, TransitionIndex)
365 Возвращает 0.f
```

<a id="sym-1316035"></a>

## UCachedAnimDataLibrary::UCachedAnimDataLibrary

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 8 · function

```
UCachedAnimDataLibrary::UCachedAnimDataLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1316036"></a>

## UCachedAnimDataLibrary::StateMachine_IsStateRelevant

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 13 · function

```
bool UCachedAnimDataLibrary::StateMachine_IsStateRelevant(UAnimInstance * InAnimInstance,const FCachedAnimStateData & CachedAnimStateData)
```

AST · строки 13–21

```
15 Если (InAnimInstance)
17   Возвращает CachedAnimStateData.IsRelevant(*InAnimInstance)
20 Возвращает false
```

<a id="sym-1316037"></a>

## UCachedAnimDataLibrary::StateMachine_GetLocalWeight

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 23 · function

```
float UCachedAnimDataLibrary::StateMachine_GetLocalWeight(UAnimInstance * InAnimInstance,const FCachedAnimStateData & CachedAnimStateData)
```

AST · строки 23–31

```
25 Если (InAnimInstance)
27   Возвращает CachedAnimStateData.GetWeight(*InAnimInstance)
30 Возвращает 0.0f
```

<a id="sym-1316038"></a>

## UCachedAnimDataLibrary::StateMachine_GetGlobalWeight

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 33 · function

```
float UCachedAnimDataLibrary::StateMachine_GetGlobalWeight(UAnimInstance * InAnimInstance,const FCachedAnimStateData & CachedAnimStateData)
```

AST · строки 33–41

```
35 Если (InAnimInstance)
37   Возвращает CachedAnimStateData.GetGlobalWeight(*InAnimInstance)
40 Возвращает 0.0f
```

<a id="sym-1316039"></a>

## UCachedAnimDataLibrary::StateMachine_GetTotalWeight

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 43 · function

```
float UCachedAnimDataLibrary::StateMachine_GetTotalWeight(UAnimInstance * InAnimInstance,const FCachedAnimStateArray & CachedAnimStateArray)
```

AST · строки 43–51

```
45 Если (InAnimInstance)
47   Возвращает CachedAnimStateArray.GetTotalWeight(*InAnimInstance)
50 Возвращает 0.0f
```

<a id="sym-1316040"></a>

## UCachedAnimDataLibrary::StateMachine_IsFullWeight

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 53 · function

```
bool UCachedAnimDataLibrary::StateMachine_IsFullWeight(UAnimInstance * InAnimInstance,const FCachedAnimStateArray & CachedAnimStateArray)
```

AST · строки 53–61

```
55 Если (InAnimInstance)
57   Возвращает CachedAnimStateArray.IsFullWeight(*InAnimInstance)
60 Возвращает false
```

<a id="sym-1316041"></a>

## UCachedAnimDataLibrary::StateMachine_IsRelevant

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 63 · function

```
bool UCachedAnimDataLibrary::StateMachine_IsRelevant(UAnimInstance * InAnimInstance,const FCachedAnimStateArray & CachedAnimStateArray)
```

AST · строки 63–71

```
65 Если (InAnimInstance)
67   Возвращает CachedAnimStateArray.IsRelevant(*InAnimInstance)
70 Возвращает false
```

<a id="sym-1316042"></a>

## UCachedAnimDataLibrary::StateMachine_GetAssetPlayerTime

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 73 · function

```
float UCachedAnimDataLibrary::StateMachine_GetAssetPlayerTime(UAnimInstance * InAnimInstance,const FCachedAnimAssetPlayerData & CachedAnimAssetPlayerData)
```

AST · строки 73–81

```
75 Если (InAnimInstance)
77   Возвращает CachedAnimAssetPlayerData.GetAssetPlayerTime(*InAnimInstance)
80 Возвращает 0.0f
```

<a id="sym-1316043"></a>

## UCachedAnimDataLibrary::StateMachine_GetAssetPlayerTimeRatio

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 83 · function

```
float UCachedAnimDataLibrary::StateMachine_GetAssetPlayerTimeRatio(UAnimInstance * InAnimInstance,const FCachedAnimAssetPlayerData & CachedAnimAssetPlayerData)
```

AST · строки 83–91

```
85 Если (InAnimInstance)
87   Возвращает CachedAnimAssetPlayerData.GetAssetPlayerTimeRatio(*InAnimInstance)
90 Возвращает 0.0f
```

<a id="sym-1316044"></a>

## UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTime

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 93 · function

```
float UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTime(UAnimInstance * InAnimInstance,const FCachedAnimRelevancyData & CachedAnimRelevancyData)
```

AST · строки 93–101

```
95 Если (InAnimInstance)
97   Возвращает CachedAnimRelevancyData.GetRelevantAnimTime(*InAnimInstance)
100 Возвращает 0.0f
```

<a id="sym-1316045"></a>

## UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 103 · function

```
float UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTimeRemaining(UAnimInstance * InAnimInstance,const FCachedAnimRelevancyData & CachedAnimRelevancyData)
```

AST · строки 103–111

```
105 Если (InAnimInstance)
107   Возвращает CachedAnimRelevancyData.GetRelevantAnimTimeRemaining(*InAnimInstance)
110 Возвращает 0.0f
```

<a id="sym-1316046"></a>

## UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 113 · function

```
float UCachedAnimDataLibrary::StateMachine_GetRelevantAnimTimeRemainingFraction(UAnimInstance * InAnimInstance,const FCachedAnimRelevancyData & CachedAnimRelevancyData)
```

AST · строки 113–121

```
115 Если (InAnimInstance)
117   Возвращает CachedAnimRelevancyData.GetRelevantAnimTimeRemainingFraction(*InAnimInstance)
120 Возвращает 0.0f
```

<a id="sym-1316047"></a>

## UCachedAnimDataLibrary::StateMachine_GetCrossfadeDuration

Source/Runtime/Engine/Private/Animation/CachedAnimDataLibrary.cpp, строка 123 · function

```
float UCachedAnimDataLibrary::StateMachine_GetCrossfadeDuration(UAnimInstance * InAnimInstance,const FCachedAnimTransitionData & CachedAnimTransitionData)
```

AST · строки 123–131

```
125 Если (InAnimInstance)
127   Возвращает CachedAnimTransitionData.GetCrossfadeDuration(*InAnimInstance)
130 Возвращает 0.0f
```

<a id="sym-1316048"></a>

## FAnimationCurveIdentifier::PostSerialize

Source/Runtime/Engine/Private/Animation/CurveIdentifier.cpp, строка 11 · function

```
void FAnimationCurveIdentifier::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 11–24

```
13 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14   Если (Ar.IsLoading())
16     Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AnimationRemoveSmartNames)
18       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CurveName = InternalName_DEPRECATED.DisplayName;
20       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1316049"></a>

## UAnimationCurveIdentifierExtensions::SetCurveIdentifier

Source/Runtime/Engine/Private/Animation/CurveIdentifier.cpp, строка 27 · function

```
void UAnimationCurveIdentifierExtensions::SetCurveIdentifier(FAnimationCurveIdentifier & InOutIdentifier,FName Name,ERawCurveTrackTypes CurveType)
```

AST · строки 27–31

```
29 Записывает в InOutIdentifier.CurveName значение Name
30 Записывает в InOutIdentifier.CurveType значение CurveType
```

<a id="sym-1316050"></a>

## UAnimationCurveIdentifierExtensions::GetCurveIdentifier

Source/Runtime/Engine/Private/Animation/CurveIdentifier.cpp, строка 33 · function

```
FAnimationCurveIdentifier UAnimationCurveIdentifierExtensions::GetCurveIdentifier(USkeleton * InSkeleton,FName Name,ERawCurveTrackTypes CurveType)
```

AST · строки 33–40

```
35 Объявляет — FAnimationCurveIdentifier Identifier;
36 Записывает в Identifier.CurveName значение Name
37 Записывает в Identifier.CurveType значение CurveType
39 Возвращает Identifier
```

<a id="sym-1316051"></a>

## UAnimationCurveIdentifierExtensions::FindCurveIdentifier

Source/Runtime/Engine/Private/Animation/CurveIdentifier.cpp, строка 42 · function

```
FAnimationCurveIdentifier UAnimationCurveIdentifierExtensions::FindCurveIdentifier(const USkeleton * InSkeleton,FName Name,ERawCurveTrackTypes CurveType)
```

AST · строки 42–49

```
44 Объявляет — FAnimationCurveIdentifier Identifier;
45 Записывает в Identifier.CurveName значение Name
46 Записывает в Identifier.CurveType значение CurveType
48 Возвращает Identifier
```

<a id="sym-1316052"></a>

## UAnimationCurveIdentifierExtensions::GetCurveIdentifiers

Source/Runtime/Engine/Private/Animation/CurveIdentifier.cpp, строка 51 · function

```
TArray<FAnimationCurveIdentifier> UAnimationCurveIdentifierExtensions::GetCurveIdentifiers(USkeleton * InSkeleton,ERawCurveTrackTypes CurveType)
```

AST · строки 51–55

```
53 Объявляет — TArray<FAnimationCurveIdentifier> Identifiers;
54 Возвращает Identifiers
```

<a id="sym-1316053"></a>

## UAnimationCurveIdentifierExtensions::GetTransformChildCurveIdentifier

Source/Runtime/Engine/Private/Animation/CurveIdentifier.cpp, строка 57 · function

```
bool UAnimationCurveIdentifierExtensions::GetTransformChildCurveIdentifier(FAnimationCurveIdentifier & InOutIdentifier,ETransformCurveChannel Channel,EVectorCurveChannel Axis)
```

AST · строки 57–71

```
59 Если (InOutIdentifier.IsValid())
61   Если (InOutIdentifier.CurveType == ERawCurveTrackTypes::RCT_Transform)
63     Записывает в InOutIdentifier.Channel значение Channel
64     Записывает в InOutIdentifier.Axis значение Axis
66     Возвращает true
70 Возвращает false
```

<a id="sym-1316054"></a>

## UCurveSourceInterface::UCurveSourceInterface

Source/Runtime/Engine/Private/Animation/CurveSourceInterface.cpp, строка 9 · function

```
UCurveSourceInterface::UCurveSourceInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1316055"></a>

## FExposedValueHandler::ClassInitialization

Source/Runtime/Engine/Private/Animation/ExposedValueHandler.cpp, строка 18 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FExposedValueHandler::ClassInitialization(TArray<FExposedValueHandler> & InHandlers,UClass * InClass)
```

AST с фрагментами · строки 18–31

```
20 Если (const FAnimSubsystem_PropertyAccess* Subsystem = IAnimClassInterface::GetFromClass(InClass)->FindSubsystem<FAnimSubsystem_PropertyAccess>())
22   Объявляет — const FPropertyAccessLibrary& Library = Subsystem->GetLibrary();
24   Перебор — for(FExposedValueHandler& Handler : InHandlers)
26     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Handler.Initialize(InClass, Library);
28     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1316056"></a>

## FExposedValueHandler::Initialize

Source/Runtime/Engine/Private/Animation/ExposedValueHandler.cpp, строка 33 · function

```
void FExposedValueHandler::Initialize(UClass * InClass,const FPropertyAccessLibrary & InPropertyAccessLibrary)
```

AST · строки 33–39

```
35 Если (Handler)
37   Вызывает Handler->Initialize(InClass)
```

<a id="sym-1316057"></a>

## FExposedValueHandler::Execute

Source/Runtime/Engine/Private/Animation/ExposedValueHandler.cpp, строка 42 · function

```
FORCENOINLINE void FExposedValueHandler::Execute(const FAnimationBaseContext & Context) const
```

AST · строки 42–48

```
44 Если (Handler)
46   Вызывает Handler->Execute(Context)
```

<a id="sym-1316058"></a>

## FAnimNodeExposedValueHandler_Base::Initialize

Source/Runtime/Engine/Private/Animation/ExposedValueHandler.cpp, строка 50 · function

```
void FAnimNodeExposedValueHandler_Base::Initialize(const UClass * InClass)
```

AST с фрагментами · строки 50–69

```
52 Если (BoundFunction != NAME_None)
57   Ветка препроцессора — #if !WITH_EDITOR
58     Если (Function == nullptr)
58       Операция — 
61   Записывает в Function значение InClass->FindFunctionByName(BoundFunction)
62   Вызывает check(Function)
65 Иначе
67   Записывает в Function значение nullptr
```

<a id="sym-1316059"></a>

## FAnimNodeExposedValueHandler_Base::Execute

Source/Runtime/Engine/Private/Animation/ExposedValueHandler.cpp, строка 71 · function

```
void FAnimNodeExposedValueHandler_Base::Execute(const FAnimationBaseContext & InContext) const
```

AST · строки 71–77

```
73 Если (Function != nullptr)
75   Вызывает InContext.AnimInstanceProxy->GetAnimInstanceObject()->ProcessEvent(Function, nullptr)
```

<a id="sym-1316060"></a>

## FAnimNodeExposedValueHandler_PropertyAccess::Initialize

Source/Runtime/Engine/Private/Animation/ExposedValueHandler.cpp, строка 79 · function

```
void FAnimNodeExposedValueHandler_PropertyAccess::Initialize(const UClass * InClass)
```

AST · строки 79–87

```
81 Вызывает Super::Initialize(InClass)
83 Если (const FAnimSubsystem_PropertyAccess* Subsystem = IAnimClassInterface::GetFromClass(InClass)->FindSubsystem<FAnimSubsystem_PropertyAccess>())
85   Записывает в PropertyAccessLibrary значение &Subsystem->GetLibrary()
```

<a id="sym-1316061"></a>

## FAnimNodeExposedValueHandler_PropertyAccess::Execute

Source/Runtime/Engine/Private/Animation/ExposedValueHandler.cpp, строка 89 · function

```
void FAnimNodeExposedValueHandler_PropertyAccess::Execute(const FAnimationBaseContext & InContext) const
```

AST · строки 89–115

```
91 Вызывает Super::Execute(InContext)
93 Если (CopyRecords.Num() > 0)
95   Если (PropertyAccessLibrary != nullptr)
97     Объявляет — UObject* AnimInstanceObject = InContext.AnimInstanceProxy->GetAnimInstanceObject();
98     Объявляет — PropertyAccess::FCopyBatchId CopyBatch((int32)EAnimPropertyAccessCallSite::WorkerThread_Unbatched);
99     Перебор — for (const FExposedValueCopyRecord& CopyRecord : CopyRecords)
101       Если (!CopyRecord.bOnlyUpdateWhenActive || InContext.IsActive())
103         Вызывает PropertyAccess::ProcessCopy(AnimInstanceObject, *PropertyAccessLibrary, CopyBatch, CopyRecord.CopyIndex, [&CopyRecord](const FProperty* InProperty, void* InAddress) { if (CopyRecord.PostCopyOperation == EPostCopyOperation::LogicalNegateBool) { bool bValue = static_cast<const FBoolProperty*>(InProperty)->GetPropertyValue(InAddress); static_cast<const FBoolProperty*>(InProperty)->SetPropertyValue(InAddress, !bValue); } })
```

<a id="sym-1316062"></a>

## FAnimNodeExposedValueHandler_PropertyAccess::Execute::__anoncc200e7a0102

Source/Runtime/Engine/Private/Animation/ExposedValueHandler.cpp, строка 104 · function

```
FAnimNodeExposedValueHandler_PropertyAccess::Execute::__anoncc200e7a0102(const FProperty* InProperty, void* InAddress)
```

Лямбда AST · строки 104–110

```
103 Захват лямбды — [&CopyRecord]
105 Если (CopyRecord.PostCopyOperation == EPostCopyOperation::LogicalNegateBool)
107   Объявляет — bool bValue = static_cast<const FBoolProperty*>(InProperty)->GetPropertyValue(InAddress);
108   Вызывает static_cast<const FBoolProperty*>(InProperty)->SetPropertyValue(InAddress, !bValue)
```

<a id="sym-1316063"></a>

## FInputScaleBias::ApplyTo

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 13 · function

```
float FInputScaleBias::ApplyTo(float Value) const
```

AST · строки 13–16

```
15 Возвращает FMath::Clamp<float>( Value * Scale + Bias, 0.0f, 1.0f )
```

<a id="sym-1316064"></a>

## FInputScaleBias::GetFriendlyName

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 19 · function

```
FText FInputScaleBias::GetFriendlyName(FText InFriendlyName) const
```

AST · строки 19–57

```
21 Объявляет — FText OutFriendlyName = InFriendlyName;
23 Если (Scale != 1.f)
25   Объявляет — FFormatNamedArguments Args;
26   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
27   Вызывает Args.Add(TEXT("Scale"), FText::AsNumber(Scale))
29   Если (Scale == -1.f)
31     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Scale", "- {PinFriendlyName}"), Args)
33   Иначе
35     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_ScaleMul", "{Scale} * {PinFriendlyName}"), Args)
39 Если (Bias != 0.f)
41   Объявляет — FFormatNamedArguments Args;
42   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
43   Вызывает Args.Add(TEXT("Bias"), FText::AsNumber(Bias))
46   Если (Scale < 0.f)
48     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Bias", "{Bias} {PinFriendlyName}"), Args)
50   Иначе
52     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_BiasPlus", "{Bias} + {PinFriendlyName}"), Args)
56 Возвращает OutFriendlyName
```

<a id="sym-1316065"></a>

## FInputClampConstants::GetFriendlyName

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 64 · function

```
FText FInputClampConstants::GetFriendlyName(FText InFriendlyName) const
```

AST · строки 64–89

```
66 Объявляет — FText OutFriendlyName = InFriendlyName;
69 Если (bClampResult)
71   Объявляет — FFormatNamedArguments Args;
72   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
73   Вызывает Args.Add(TEXT("ClampMin"), ClampMin)
74   Вызывает Args.Add(TEXT("ClampMax"), ClampMax)
75   Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Clamp", "Clamp({PinFriendlyName}, {ClampMin}, {ClampMax})"), Args)
79 Если (bInterpResult)
81   Объявляет — FFormatNamedArguments Args;
82   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
83   Вызывает Args.Add(TEXT("InterpSpeedIncreasing"), InterpSpeedIncreasing)
84   Вызывает Args.Add(TEXT("InterpSpeedDecreasing"), InterpSpeedDecreasing)
85   Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Interp", "FInterp({PinFriendlyName}, ({InterpSpeedIncreasing}:{InterpSpeedDecreasing}))"), Args)
88 Возвращает OutFriendlyName
```

<a id="sym-1316066"></a>

## FInputClampState::ApplyTo

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 92 · function

```
float FInputClampState::ApplyTo(const FInputClampConstants & InConstants,float InValue,float InDeltaTime)
```

AST · строки 92–114

```
94 Объявляет — float Result = InValue;
96 Если (InConstants.bClampResult)
98   Записывает в Result значение FMath::Clamp<float>(Result, InConstants.ClampMin, InConstants.ClampMax)
101 Если (InConstants.bInterpResult)
103   Если (bInitialized)
105     Объявляет — const float InterpSpeed = (Result >= InterpolatedResult) ? InConstants.InterpSpeedIncreasing : InConstants.InterpSpeedDecreasing;
106     Записывает в Result значение FMath::FInterpTo(InterpolatedResult, Result, InDeltaTime, InterpSpeed)
109   Записывает в InterpolatedResult значение Result
112 Записывает в bInitialized значение true
113 Возвращает Result
```

<a id="sym-1316067"></a>

## FInputScaleBiasClamp::ApplyTo

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 119 · function

```
float FInputScaleBiasClamp::ApplyTo(float Value,float InDeltaTime) const
```

AST · строки 119–148

```
121 Объявляет — float Result = Value;
123 Если (bMapRange)
125   Записывает в Result значение FMath::GetMappedRangeValueUnclamped(InRange.ToVector2f(), OutRange.ToVector2f(), Result)
128 Записывает в Result значение Result * Scale + Bias
130 Если (bClampResult)
132   Записывает в Result значение FMath::Clamp<float>(Result, ClampMin, ClampMax)
135 Если (bInterpResult)
137   Если (bInitialized)
139     Объявляет — const float InterpSpeed = (Result >= InterpolatedResult) ? InterpSpeedIncreasing : InterpSpeedDecreasing;
140     Записывает в Result значение FMath::FInterpTo(InterpolatedResult, Result, InDeltaTime, InterpSpeed)
143   Записывает в InterpolatedResult значение Result
146 Записывает в bInitialized значение true
147 Возвращает Result
```

<a id="sym-1316068"></a>

## FInputScaleBiasClamp::GetFriendlyName

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 151 · function

```
FText FInputScaleBiasClamp::GetFriendlyName(FText InFriendlyName) const
```

AST · строки 151–221

```
153 Объявляет — FText OutFriendlyName = InFriendlyName;
156 Если (bMapRange)
158   Объявляет — FFormatNamedArguments Args;
159   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
160   Вызывает Args.Add(TEXT("InRangeMin"), InRange.Min)
161   Вызывает Args.Add(TEXT("InRangeMax"), InRange.Max)
162   Вызывает Args.Add(TEXT("OutRangeMin"), OutRange.Min)
163   Вызывает Args.Add(TEXT("OutRangeMax"), OutRange.Max)
164   Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_MapRange", "MapRange({PinFriendlyName}, In({InRangeMin}:{InRangeMax}), Out({OutRangeMin}:{OutRangeMax}))"), Args)
167 Если (Scale != 1.f)
169   Объявляет — FFormatNamedArguments Args;
170   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
171   Вызывает Args.Add(TEXT("Scale"), FText::AsNumber(Scale))
173   Если (Scale == -1.f)
175     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Scale", "- {PinFriendlyName}"), Args)
177   Иначе
179     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_ScaleMul", "{Scale} * {PinFriendlyName}"), Args)
183 Если (Bias != 0.f)
185   Объявляет — FFormatNamedArguments Args;
186   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
187   Вызывает Args.Add(TEXT("Bias"), FText::AsNumber(Bias))
190   Если (Scale < 0.f)
192     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Bias", "{Bias} {PinFriendlyName}"), Args)
194   Иначе
196     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_BiasPlus", "{Bias} + {PinFriendlyName}"), Args)
201 Если (bClampResult)
203   Объявляет — FFormatNamedArguments Args;
204   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
205   Вызывает Args.Add(TEXT("ClampMin"), ClampMin)
206   Вызывает Args.Add(TEXT("ClampMax"), ClampMax)
207   Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Clamp", "Clamp({PinFriendlyName}, {ClampMin}, {ClampMax})"), Args)
211 Если (bInterpResult)
213   Объявляет — FFormatNamedArguments Args;
214   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
215   Вызывает Args.Add(TEXT("InterpSpeedIncreasing"), InterpSpeedIncreasing)
216   Вызывает Args.Add(TEXT("InterpSpeedDecreasing"), InterpSpeedDecreasing)
217   Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Interp", "FInterp({PinFriendlyName}, ({InterpSpeedIncreasing}:{InterpSpeedDecreasing}))"), Args)
220 Возвращает OutFriendlyName
```

<a id="sym-1316069"></a>

## FInputScaleBiasClampState::ApplyTo

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 224 · function

```
float FInputScaleBiasClampState::ApplyTo(const FInputScaleBiasClampConstants & InConstants,float InValue,float InDeltaTime)
```

AST · строки 224–253

```
226 Объявляет — float Result = InValue;
228 Если (InConstants.bMapRange)
230   Записывает в Result значение FMath::GetMappedRangeValueUnclamped(InConstants.InRange.ToVector2f(), InConstants.OutRange.ToVector2f(), Result)
233 Записывает в Result значение Result * InConstants.Scale + InConstants.Bias
235 Если (InConstants.bClampResult)
237   Записывает в Result значение FMath::Clamp<float>(Result, InConstants.ClampMin, InConstants.ClampMax)
240 Если (InConstants.bInterpResult)
242   Если (bInitialized)
244     Объявляет — const float InterpSpeed = (Result >= InterpolatedResult) ? InConstants.InterpSpeedIncreasing : InConstants.InterpSpeedDecreasing;
245     Записывает в Result значение FMath::FInterpTo(InterpolatedResult, Result, InDeltaTime, InterpSpeed)
248   Записывает в InterpolatedResult значение Result
251 Записывает в bInitialized значение true
252 Возвращает Result
```

<a id="sym-1316070"></a>

## FInputScaleBiasClampState::ApplyTo

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 255 · function

```
float FInputScaleBiasClampState::ApplyTo(const FInputScaleBiasClampConstants & InConstants,float InValue) const
```

AST · строки 255–272

```
257 Объявляет — float Result = InValue;
259 Если (InConstants.bMapRange)
261   Записывает в Result значение FMath::GetMappedRangeValueUnclamped(InConstants.InRange.ToVector2f(), InConstants.OutRange.ToVector2f(), Result)
264 Записывает в Result значение Result * InConstants.Scale + InConstants.Bias
266 Если (InConstants.bClampResult)
268   Записывает в Result значение FMath::Clamp<float>(Result, InConstants.ClampMin, InConstants.ClampMax)
271 Возвращает Result
```

<a id="sym-1316071"></a>

## FInputAlphaBoolBlend::Serialize

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 275 · function

```
bool FInputAlphaBoolBlend::Serialize(FArchive & Ar)
```

AST · строки 275–289

```
277 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
278 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
280   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
281   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
284     Записывает в BlendOption значение EAlphaBlendOption::Linear
288 Возвращает false
```

<a id="sym-1316072"></a>

## FInputAlphaBoolBlend::Serialize

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 291 · function

```
bool FInputAlphaBoolBlend::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 291–306

```
293 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
294 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
296 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
298   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
299   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
302     Записывает в BlendOption значение EAlphaBlendOption::Linear
305 Возвращает false
```

<a id="sym-1316073"></a>

## FInputScaleBiasClampConstants::GetFriendlyName

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 310 · function

```
FText FInputScaleBiasClampConstants::GetFriendlyName(FText InFriendlyName) const
```

AST · строки 310–380

```
312 Объявляет — FText OutFriendlyName = InFriendlyName;
315 Если (bMapRange)
317   Объявляет — FFormatNamedArguments Args;
318   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
319   Вызывает Args.Add(TEXT("InRangeMin"), InRange.Min)
320   Вызывает Args.Add(TEXT("InRangeMax"), InRange.Max)
321   Вызывает Args.Add(TEXT("OutRangeMin"), OutRange.Min)
322   Вызывает Args.Add(TEXT("OutRangeMax"), OutRange.Max)
323   Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_MapRange", "MapRange({PinFriendlyName}, In({InRangeMin}:{InRangeMax}), Out({OutRangeMin}:{OutRangeMax}))"), Args)
326 Если (Scale != 1.f)
328   Объявляет — FFormatNamedArguments Args;
329   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
330   Вызывает Args.Add(TEXT("Scale"), FText::AsNumber(Scale))
332   Если (Scale == -1.f)
334     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Scale", "- {PinFriendlyName}"), Args)
336   Иначе
338     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_ScaleMul", "{Scale} * {PinFriendlyName}"), Args)
342 Если (Bias != 0.f)
344   Объявляет — FFormatNamedArguments Args;
345   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
346   Вызывает Args.Add(TEXT("Bias"), FText::AsNumber(Bias))
349   Если (Scale < 0.f)
351     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Bias", "{Bias} {PinFriendlyName}"), Args)
353   Иначе
355     Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_BiasPlus", "{Bias} + {PinFriendlyName}"), Args)
360 Если (bClampResult)
362   Объявляет — FFormatNamedArguments Args;
363   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
364   Вызывает Args.Add(TEXT("ClampMin"), ClampMin)
365   Вызывает Args.Add(TEXT("ClampMax"), ClampMax)
366   Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Clamp", "Clamp({PinFriendlyName}, {ClampMin}, {ClampMax})"), Args)
370 Если (bInterpResult)
372   Объявляет — FFormatNamedArguments Args;
373   Вызывает Args.Add(TEXT("PinFriendlyName"), OutFriendlyName)
374   Вызывает Args.Add(TEXT("InterpSpeedIncreasing"), InterpSpeedIncreasing)
375   Вызывает Args.Add(TEXT("InterpSpeedDecreasing"), InterpSpeedDecreasing)
376   Записывает в OutFriendlyName значение FText::Format(LOCTEXT("FInputScaleBias_Interp", "FInterp({PinFriendlyName}, ({InterpSpeedIncreasing}:{InterpSpeedDecreasing}))"), Args)
379 Возвращает OutFriendlyName
```

<a id="sym-1316074"></a>

## FInputScaleBiasClampConstants::CopyFromLegacy

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 382 · function

```
void FInputScaleBiasClampConstants::CopyFromLegacy(const FInputScaleBiasClamp & InLegacy)
```

AST · строки 382–395

```
384 Записывает в bMapRange значение InLegacy.bMapRange
385 Записывает в bClampResult значение InLegacy.bClampResult
386 Записывает в bInterpResult значение InLegacy.bInterpResult
387 Записывает в InRange значение InLegacy.InRange
388 Записывает в OutRange значение InLegacy.OutRange
389 Записывает в Scale значение InLegacy.Scale
390 Записывает в Bias значение InLegacy.Bias
391 Записывает в ClampMin значение InLegacy.ClampMin
392 Записывает в ClampMax значение InLegacy.ClampMax
393 Записывает в InterpSpeedIncreasing значение InLegacy.InterpSpeedIncreasing
394 Записывает в InterpSpeedDecreasing значение InLegacy.InterpSpeedDecreasing
```

<a id="sym-1316075"></a>

## FInputAlphaBoolBlend::ApplyTo

Source/Runtime/Engine/Private/Animation/InputScaleBias.cpp, строка 401 · function

```
float FInputAlphaBoolBlend::ApplyTo(bool bEnabled,float InDeltaTime)
```

AST · строки 401–433

```
403 Объявляет — const float TargetValue = bEnabled ? 1.f : 0.f;
405 Если (!bInitialized)
407   Если (CustomCurve != AlphaBlend.GetCustomCurve())
409     Вызывает AlphaBlend.SetCustomCurve(CustomCurve)
412   Если (BlendOption != AlphaBlend.GetBlendOption())
414     Вызывает AlphaBlend.SetBlendOption(BlendOption)
417   Вызывает AlphaBlend.SetDesiredValue(TargetValue)
418   Вызывает AlphaBlend.SetBlendTime(0.f)
419   Вызывает AlphaBlend.Reset()
420   Записывает в bInitialized значение true
422 Иначе
424   Если (AlphaBlend.GetDesiredValue() != TargetValue)
426     Вызывает AlphaBlend.SetDesiredValue(TargetValue)
427     Вызывает AlphaBlend.SetBlendTime(bEnabled ? BlendInTime : BlendOutTime)
431 Вызывает AlphaBlend.Update(InDeltaTime)
432 Возвращает AlphaBlend.GetBlendedValue()
```

<a id="sym-1316076"></a>

## FIspcTestAnimEncodingConstantKeyLerpGetPoseRotations::RunTest

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingConstantKeyLerp.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestAnimEncodingConstantKeyLerpGetPoseRotations,"Ispc.Animation.ConstantKeyLerp.GetPoseRotations",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestAnimEncodingConstantKeyLerpGetPoseRotations::RunTest(const FString & Parameters)
```

AST · строки 11–102

```
13 Объявляет — const FString CommandName("a.ConstantKeyLerp.ISPC");
14 Объявляет — auto FormatCommand = [CommandName](bool State) -> FString { return FString::Format(TEXT("{0} {1}"), { CommandName, State }); };
18 Объявляет — const IConsoleVariable* CVarISPCEnabled = IConsoleManager::Get().FindConsoleVariable(*CommandName);
19 Объявляет — bool InitialState = CVarISPCEnabled->GetBool();
20 Вызывает check(GEngine)
22 Объявляет — TArray<FTransform> ISPCTransforms;
23 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(45., 0., 0., 1.)))
24 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(-450., 180., 400., 42.)))
25 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(90., 180., 0., 1.)))
26 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(0., 0., 100., 1.)))
27 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(100., 100., 100., 1.)))
28 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(0., 0., 0., 1.)))
29 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.)))
30 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(-1., 1., -1., 1.)))
31 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., -1., 1., 1.)))
33 Объявляет — TArray<FTransform> CPPTransforms(ISPCTransforms);
34 Объявляет — TArrayView<FTransform> ISPCAtoms(ISPCTransforms);
35 Объявляет — TArrayView<FTransform> CPPAtoms(CPPTransforms);
37 Объявляет — BoneTrackArray Bones;
38 Вызывает Bones.Add(BoneTrackPair(0, 0))
39 Вызывает Bones.Add(BoneTrackPair(1, 1))
40 Вызывает Bones.Add(BoneTrackPair(2, 2))
42 Объявляет — TArray<uint8> BulkData;
43 Вызывает BulkData.Init(10, 100)
44 Объявляет — FCompressedOffsetDataBase<TArray<int32>> ScaleOffets;
45 Вызывает ScaleOffets.OffsetData.Init(30, 100)
47 Объявляет — FUECompressedAnimDataMutable CompressedData;
48 Вызывает CompressedData.CompressedTrackOffsets.Init(30, 100)
49 Записывает в CompressedData.CompressedScaleOffsets значение ScaleOffets
50 Записывает в CompressedData.CompressedByteStream значение BulkData
51 Записывает в CompressedData.KeyEncodingFormat значение AKF_ConstantKeyLerp
52 Записывает в CompressedData.RotationCompressionFormat значение ACF_Identity
53 Записывает в CompressedData.TranslationCompressionFormat значение ACF_Identity
54 Записывает в CompressedData.ScaleCompressionFormat значение ACF_Identity
55 Вызывает CompressedData.BuildFinalBuffer(BulkData)
57 Объявляет — FName AnimName;
58 Объявляет — FFrameRate FrameRate;
59 Объявляет — TArray<FTrackToSkeletonMap> SkeletonMap;
61 Вызывает GEngine->Exec(nullptr, *FormatCommand(true))
63 Объявляет — AEFConstantKeyLerp<ACF_Identity> KeyLerp;
64 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, ISPCTransforms, SkeletonMap, nullptr, false, AAT_None);
74 Вызывает KeyLerp.GetPoseRotations(ISPCAtoms, Bones, DecompressContext)
77 Вызывает GEngine->Exec(nullptr, *FormatCommand(false))
79 Объявляет — AEFConstantKeyLerp<ACF_Identity> KeyLerp;
80 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, CPPTransforms, SkeletonMap, nullptr, false, AAT_None);
90 Вызывает KeyLerp.GetPoseRotations(CPPAtoms, Bones, DecompressContext)
93 Вызывает GEngine->Exec(nullptr, *FormatCommand(InitialState))
95 Цикл — for (int32 i = 0; i < ISPCAtoms.Num(); ++i)
97   Объявляет — const FString Message(FString::Format(TEXT("Quat {0}"), { i }));
98   Вызывает TestTrue(*Message, ISPCAtoms[i].GetRotation().Equals(CPPAtoms[i].GetRotation()))
101 Возвращает true
```

<a id="sym-1316077"></a>

## FIspcTestAnimEncodingConstantKeyLerpGetPoseRotations::RunTest::__anon4ba830c80102

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingConstantKeyLerp.cpp, строка 14 · function

```
FString FIspcTestAnimEncodingConstantKeyLerpGetPoseRotations::RunTest::__anon4ba830c80102(bool State)
```

Лямбда AST · строки 14–16

```
14 Захват лямбды — [CommandName]
15 Возвращает FString::Format(TEXT("{0} {1}"), { CommandName, State })
```

<a id="sym-1316078"></a>

## FIspcTestAnimEncodingConstantKeyLerpGetPoseTranslations::RunTest

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingConstantKeyLerp.cpp, строка 105 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestAnimEncodingConstantKeyLerpGetPoseTranslations,"Ispc.Animation.ConstantKeyLerp.GetPoseTranslations",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestAnimEncodingConstantKeyLerpGetPoseTranslations::RunTest(const FString & Parameters)
```

AST · строки 105–196

```
107 Объявляет — const FString CommandName("a.ConstantKeyLerp.ISPC");
108 Объявляет — auto FormatCommand = [CommandName](bool State) -> FString { return FString::Format(TEXT("{0} {1}"), { CommandName, State }); };
112 Объявляет — const IConsoleVariable* CVarISPCEnabled = IConsoleManager::Get().FindConsoleVariable(*CommandName);
113 Объявляет — bool InitialState = CVarISPCEnabled->GetBool();
114 Вызывает check(GEngine)
116 Объявляет — TArray<FTransform> ISPCTransforms;
117 Вызывает ISPCTransforms.Add(FTransform(FVector3d(45., 0., 0.)))
118 Вызывает ISPCTransforms.Add(FTransform(FVector3d(-450., 180., 400.)))
119 Вызывает ISPCTransforms.Add(FTransform(FVector3d(90., 180., 0.)))
120 Вызывает ISPCTransforms.Add(FTransform(FVector3d(0., 0., 100.)))
121 Вызывает ISPCTransforms.Add(FTransform(FVector3d(100., 100., 100.)))
122 Вызывает ISPCTransforms.Add(FTransform(FVector3d(0., 0., 0.)))
123 Вызывает ISPCTransforms.Add(FTransform(FVector3d(1., 1., 1.)))
124 Вызывает ISPCTransforms.Add(FTransform(FVector3d(-1., 1., -1.)))
125 Вызывает ISPCTransforms.Add(FTransform(FVector3d(1., -1., 1.)))
127 Объявляет — TArray<FTransform> CPPTransforms(ISPCTransforms);
128 Объявляет — TArrayView<FTransform> ISPCAtoms(ISPCTransforms);
129 Объявляет — TArrayView<FTransform> CPPAtoms(CPPTransforms);
131 Объявляет — BoneTrackArray Bones;
132 Вызывает Bones.Add(BoneTrackPair(0, 0))
133 Вызывает Bones.Add(BoneTrackPair(1, 1))
134 Вызывает Bones.Add(BoneTrackPair(2, 2))
136 Объявляет — TArray<uint8> BulkData;
137 Вызывает BulkData.Init(10, 100)
138 Объявляет — FCompressedOffsetDataBase<TArray<int32>> ScaleOffets;
139 Вызывает ScaleOffets.OffsetData.Init(30, 100)
141 Объявляет — FUECompressedAnimDataMutable CompressedData;
142 Вызывает CompressedData.CompressedTrackOffsets.Init(30, 100)
143 Записывает в CompressedData.CompressedScaleOffsets значение ScaleOffets
144 Записывает в CompressedData.CompressedByteStream значение BulkData
145 Записывает в CompressedData.KeyEncodingFormat значение AKF_ConstantKeyLerp
146 Записывает в CompressedData.RotationCompressionFormat значение ACF_Identity
147 Записывает в CompressedData.TranslationCompressionFormat значение ACF_Identity
148 Записывает в CompressedData.ScaleCompressionFormat значение ACF_Identity
149 Вызывает CompressedData.BuildFinalBuffer(BulkData)
151 Объявляет — FName AnimName;
152 Объявляет — FFrameRate FrameRate;
153 Объявляет — TArray<FTrackToSkeletonMap> SkeletonMap;
155 Вызывает GEngine->Exec(nullptr, *FormatCommand(true))
157 Объявляет — AEFConstantKeyLerp<ACF_Identity> KeyLerp;
158 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, ISPCTransforms, SkeletonMap, nullptr, false, AAT_None);
168 Вызывает KeyLerp.GetPoseTranslations(ISPCAtoms, Bones, DecompressContext)
171 Вызывает GEngine->Exec(nullptr, *FormatCommand(false))
173 Объявляет — AEFConstantKeyLerp<ACF_Identity> KeyLerp;
174 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, CPPTransforms, SkeletonMap, nullptr, false, AAT_None);
184 Вызывает KeyLerp.GetPoseTranslations(CPPAtoms, Bones, DecompressContext)
187 Вызывает GEngine->Exec(nullptr, *FormatCommand(InitialState))
189 Цикл — for (int32 i = 0; i < ISPCAtoms.Num(); ++i)
191   Объявляет — const FString Message(FString::Format(TEXT("Translation {0}"), { i }));
192   Вызывает TestTrue(*Message, ISPCAtoms[i].GetTranslation().Equals(CPPAtoms[i].GetTranslation()))
195 Возвращает true
```

<a id="sym-1316079"></a>

## FIspcTestAnimEncodingConstantKeyLerpGetPoseTranslations::RunTest::__anon4ba830c80202

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingConstantKeyLerp.cpp, строка 108 · function

```
FString FIspcTestAnimEncodingConstantKeyLerpGetPoseTranslations::RunTest::__anon4ba830c80202(bool State)
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — [CommandName]
109 Возвращает FString::Format(TEXT("{0} {1}"), { CommandName, State })
```

<a id="sym-1316080"></a>

## FIspcTestAnimEncodingConstantKeyLerpGetPoseScales::RunTest

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingConstantKeyLerp.cpp, строка 199 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestAnimEncodingConstantKeyLerpGetPoseScales,"Ispc.Animation.ConstantKeyLerp.GetPoseScales",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestAnimEncodingConstantKeyLerpGetPoseScales::RunTest(const FString & Parameters)
```

AST · строки 199–290

```
201 Объявляет — const FString CommandName("a.ConstantKeyLerp.ISPC");
202 Объявляет — auto FormatCommand = [CommandName](bool State) -> FString { return FString::Format(TEXT("{0} {1}"), { CommandName, State }); };
206 Объявляет — const IConsoleVariable* CVarISPCEnabled = IConsoleManager::Get().FindConsoleVariable(*CommandName);
207 Объявляет — bool InitialState = CVarISPCEnabled->GetBool();
208 Вызывает check(GEngine)
210 Объявляет — TArray<FTransform> ISPCTransforms;
211 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(45., 0., 0.)))
212 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(45., 180., 0.)))
213 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(1., -90., 0.)))
214 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(1., 1., 100.)))
215 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(0., 0., 0.)))
216 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(1., 1., 1.)))
217 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(360., 360., 360.)))
218 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(9000., 9000., 9000.)))
219 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(-45., -180., 1.)))
221 Объявляет — TArray<FTransform> CPPTransforms(ISPCTransforms);
222 Объявляет — TArrayView<FTransform> ISPCAtoms(ISPCTransforms);
223 Объявляет — TArrayView<FTransform> CPPAtoms(CPPTransforms);
225 Объявляет — BoneTrackArray Bones;
226 Вызывает Bones.Add(BoneTrackPair(0, 0))
227 Вызывает Bones.Add(BoneTrackPair(1, 1))
228 Вызывает Bones.Add(BoneTrackPair(2, 2))
230 Объявляет — TArray<uint8> BulkData;
231 Вызывает BulkData.Init(10, 100)
232 Объявляет — FCompressedOffsetDataBase<TArray<int32>> ScaleOffets;
233 Вызывает ScaleOffets.OffsetData.Init(30, 100)
235 Объявляет — FUECompressedAnimDataMutable CompressedData;
236 Вызывает CompressedData.CompressedTrackOffsets.Init(30, 100)
237 Записывает в CompressedData.CompressedScaleOffsets значение ScaleOffets
238 Записывает в CompressedData.CompressedByteStream значение BulkData
239 Записывает в CompressedData.KeyEncodingFormat значение AKF_ConstantKeyLerp
240 Записывает в CompressedData.RotationCompressionFormat значение ACF_Identity
241 Записывает в CompressedData.TranslationCompressionFormat значение ACF_Identity
242 Записывает в CompressedData.ScaleCompressionFormat значение ACF_Identity
243 Вызывает CompressedData.BuildFinalBuffer(BulkData)
245 Объявляет — FName AnimName;
246 Объявляет — FFrameRate FrameRate;
247 Объявляет — TArray<FTrackToSkeletonMap> SkeletonMap;
249 Вызывает GEngine->Exec(nullptr, *FormatCommand(true))
251 Объявляет — AEFConstantKeyLerp<ACF_Identity> KeyLerp;
252 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, ISPCTransforms, SkeletonMap, nullptr, false, AAT_None);
262 Вызывает KeyLerp.GetPoseScales(ISPCAtoms, Bones, DecompressContext)
265 Вызывает GEngine->Exec(nullptr, *FormatCommand(false))
267 Объявляет — AEFConstantKeyLerp<ACF_Identity> KeyLerp;
268 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, CPPTransforms, SkeletonMap, nullptr, false, AAT_None);
278 Вызывает KeyLerp.GetPoseScales(CPPAtoms, Bones, DecompressContext)
281 Вызывает GEngine->Exec(nullptr, *FormatCommand(InitialState))
283 Цикл — for (int32 i = 0; i < ISPCAtoms.Num(); ++i)
285   Объявляет — const FString Message(FString::Format(TEXT("Scale {0}"), { i }));
286   Вызывает TestTrue(*Message, ISPCAtoms[i].GetScale3D().Equals(CPPAtoms[i].GetScale3D()))
289 Возвращает true
```

<a id="sym-1316081"></a>

## FIspcTestAnimEncodingConstantKeyLerpGetPoseScales::RunTest::__anon4ba830c80302

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingConstantKeyLerp.cpp, строка 202 · function

```
FString FIspcTestAnimEncodingConstantKeyLerpGetPoseScales::RunTest::__anon4ba830c80302(bool State)
```

Лямбда AST · строки 202–204

```
202 Захват лямбды — [CommandName]
203 Возвращает FString::Format(TEXT("{0} {1}"), { CommandName, State })
```

<a id="sym-1316082"></a>

## FIspcTestAnimEncodingPerTrackCompressionGetPoseRotations::RunTest

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingPerTrackCompression.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestAnimEncodingPerTrackCompressionGetPoseRotations,"Ispc.Animation.PerTrackCompression.GetPoseRotations",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestAnimEncodingPerTrackCompressionGetPoseRotations::RunTest(const FString & Parameters)
```

AST · строки 11–110

```
13 Объявляет — const FString CommandName("a.PerTrackCompression.ISPC");
14 Объявляет — auto FormatCommand = [CommandName](bool State) -> FString { return FString::Format(TEXT("{0} {1}"), { CommandName, State }); };
18 Объявляет — const IConsoleVariable* CVarISPCEnabled = IConsoleManager::Get().FindConsoleVariable(*CommandName);
19 Объявляет — bool InitialState = CVarISPCEnabled->GetBool();
20 Вызывает check(GEngine)
22 Объявляет — TArray<FTransform> ISPCTransforms;
23 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(45., 0., 0., 1.)))
24 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(-450., 180., 400., 42.)))
25 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(90., 180., 0., 1.)))
26 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(0., 0., 100., 1.)))
27 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(100., 100., 100., 1.)))
28 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(0., 0., 0., 1.)))
29 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.)))
30 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(-1., 1., -1., 1.)))
31 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., -1., 1., 1.)))
33 Объявляет — TArray<FTransform> CPPTransforms(ISPCTransforms);
34 Объявляет — TArrayView<FTransform> ISPCAtoms(ISPCTransforms);
35 Объявляет — TArrayView<FTransform> CPPAtoms(CPPTransforms);
37 Объявляет — BoneTrackArray Bones;
38 Вызывает Bones.Add(BoneTrackPair(0, 0))
39 Вызывает Bones.Add(BoneTrackPair(1, 1))
40 Вызывает Bones.Add(BoneTrackPair(2, 2))
42 Объявляет — TArray<uint8> BulkData;
43 Вызывает BulkData.SetNumUninitialized(100 * sizeof(int32))
44 Цикл — for (int32 i = 0; i < BulkData.Num(); i += 4)
46   Записывает в BulkData[i] значение 0
47   Записывает в BulkData[i + 1] значение ACF_Identity << 4
48   Записывает в BulkData[i + 2] значение 0
49   Записывает в BulkData[i + 3] значение 0
52 Объявляет — FCompressedOffsetDataBase<TArray<int32>> ScaleOffets;
53 Вызывает ScaleOffets.OffsetData.Init(30, 100)
55 Объявляет — FUECompressedAnimDataMutable CompressedData;
56 Вызывает CompressedData.CompressedTrackOffsets.Init(30, 100)
57 Записывает в CompressedData.CompressedScaleOffsets значение ScaleOffets
58 Записывает в CompressedData.CompressedByteStream значение BulkData
59 Записывает в CompressedData.KeyEncodingFormat значение AKF_PerTrackCompression
60 Записывает в CompressedData.RotationCompressionFormat значение ACF_Identity
61 Записывает в CompressedData.TranslationCompressionFormat значение ACF_Identity
62 Записывает в CompressedData.ScaleCompressionFormat значение ACF_Identity
63 Вызывает CompressedData.BuildFinalBuffer(BulkData)
65 Объявляет — FName AnimName;
66 Объявляет — FFrameRate FrameRate;
67 Объявляет — TArray<FTrackToSkeletonMap> SkeletonMap;
69 Вызывает GEngine->Exec(nullptr, *FormatCommand(true))
71 Объявляет — AEFPerTrackCompressionCodec KeyLerp;
72 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, ISPCTransforms, SkeletonMap, nullptr, false, AAT_None);
82 Вызывает KeyLerp.GetPoseRotations(ISPCAtoms, Bones, DecompressContext)
85 Вызывает GEngine->Exec(nullptr, *FormatCommand(false))
87 Объявляет — AEFPerTrackCompressionCodec KeyLerp;
88 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, CPPTransforms, SkeletonMap, nullptr, false, AAT_None);
98 Вызывает KeyLerp.GetPoseRotations(CPPAtoms, Bones, DecompressContext)
101 Вызывает GEngine->Exec(nullptr, *FormatCommand(InitialState))
103 Цикл — for (int32 i = 0; i < ISPCAtoms.Num(); ++i)
105   Объявляет — const FString Message(FString::Format(TEXT("Quat {0}"), { i }));
106   Вызывает TestTrue(*Message, ISPCAtoms[i].GetRotation().Equals(CPPAtoms[i].GetRotation()))
109 Возвращает true
```

<a id="sym-1316083"></a>

## FIspcTestAnimEncodingPerTrackCompressionGetPoseRotations::RunTest::__anon36d0fa900102

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingPerTrackCompression.cpp, строка 14 · function

```
FString FIspcTestAnimEncodingPerTrackCompressionGetPoseRotations::RunTest::__anon36d0fa900102(bool State)
```

Лямбда AST · строки 14–16

```
14 Захват лямбды — [CommandName]
15 Возвращает FString::Format(TEXT("{0} {1}"), { CommandName, State })
```

<a id="sym-1316084"></a>

## FIspcTestAnimEncodingPerTrackCompressionGetPoseTranslations::RunTest

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingPerTrackCompression.cpp, строка 113 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestAnimEncodingPerTrackCompressionGetPoseTranslations,"Ispc.Animation.PerTrackCompression.GetPoseTranslations",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestAnimEncodingPerTrackCompressionGetPoseTranslations::RunTest(const FString & Parameters)
```

AST · строки 113–212

```
115 Объявляет — const FString CommandName("a.PerTrackCompression.ISPC");
116 Объявляет — auto FormatCommand = [CommandName](bool State) -> FString { return FString::Format(TEXT("{0} {1}"), { CommandName, State }); };
120 Объявляет — const IConsoleVariable* CVarISPCEnabled = IConsoleManager::Get().FindConsoleVariable(*CommandName);
121 Объявляет — bool InitialState = CVarISPCEnabled->GetBool();
122 Вызывает check(GEngine)
124 Объявляет — TArray<FTransform> ISPCTransforms;
125 Вызывает ISPCTransforms.Add(FTransform(FVector3d(45., 0., 0.)))
126 Вызывает ISPCTransforms.Add(FTransform(FVector3d(-450., 180., 400.)))
127 Вызывает ISPCTransforms.Add(FTransform(FVector3d(90., 180., 0.)))
128 Вызывает ISPCTransforms.Add(FTransform(FVector3d(0., 0., 100.)))
129 Вызывает ISPCTransforms.Add(FTransform(FVector3d(100., 100., 100.)))
130 Вызывает ISPCTransforms.Add(FTransform(FVector3d(0., 0., 0.)))
131 Вызывает ISPCTransforms.Add(FTransform(FVector3d(1., 1., 1.)))
132 Вызывает ISPCTransforms.Add(FTransform(FVector3d(-1., 1., -1.)))
133 Вызывает ISPCTransforms.Add(FTransform(FVector3d(1., -1., 1.)))
135 Объявляет — TArray<FTransform> CPPTransforms(ISPCTransforms);
136 Объявляет — TArrayView<FTransform> ISPCAtoms(ISPCTransforms);
137 Объявляет — TArrayView<FTransform> CPPAtoms(CPPTransforms);
139 Объявляет — BoneTrackArray Bones;
140 Вызывает Bones.Add(BoneTrackPair(0, 0))
141 Вызывает Bones.Add(BoneTrackPair(1, 1))
142 Вызывает Bones.Add(BoneTrackPair(2, 2))
144 Объявляет — TArray<uint8> BulkData;
145 Вызывает BulkData.SetNumUninitialized(100 * sizeof(int32))
146 Цикл — for (int32 i = 0; i < BulkData.Num(); i += 4)
148   Записывает в BulkData[i] значение 0
149   Записывает в BulkData[i + 1] значение ACF_Identity << 4
150   Записывает в BulkData[i + 2] значение 0
151   Записывает в BulkData[i + 3] значение 0
154 Объявляет — FCompressedOffsetDataBase<TArray<int32>> ScaleOffets;
155 Вызывает ScaleOffets.OffsetData.Init(30, 100)
157 Объявляет — FUECompressedAnimDataMutable CompressedData;
158 Вызывает CompressedData.CompressedTrackOffsets.Init(30, 100)
159 Записывает в CompressedData.CompressedScaleOffsets значение ScaleOffets
160 Записывает в CompressedData.CompressedByteStream значение BulkData
161 Записывает в CompressedData.KeyEncodingFormat значение AKF_PerTrackCompression
162 Записывает в CompressedData.RotationCompressionFormat значение ACF_Identity
163 Записывает в CompressedData.TranslationCompressionFormat значение ACF_Identity
164 Записывает в CompressedData.ScaleCompressionFormat значение ACF_Identity
165 Вызывает CompressedData.BuildFinalBuffer(BulkData)
167 Объявляет — FName AnimName;
168 Объявляет — FFrameRate FrameRate;
169 Объявляет — TArray<FTrackToSkeletonMap> SkeletonMap;
171 Вызывает GEngine->Exec(nullptr, *FormatCommand(true))
173 Объявляет — AEFPerTrackCompressionCodec KeyLerp;
174 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, ISPCTransforms, SkeletonMap, nullptr, false, AAT_None);
184 Вызывает KeyLerp.GetPoseTranslations(ISPCAtoms, Bones, DecompressContext)
187 Вызывает GEngine->Exec(nullptr, *FormatCommand(false))
189 Объявляет — AEFPerTrackCompressionCodec KeyLerp;
190 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, CPPTransforms, SkeletonMap, nullptr, false, AAT_None);
200 Вызывает KeyLerp.GetPoseTranslations(CPPAtoms, Bones, DecompressContext)
203 Вызывает GEngine->Exec(nullptr, *FormatCommand(InitialState))
205 Цикл — for (int32 i = 0; i < ISPCAtoms.Num(); ++i)
207   Объявляет — const FString Message(FString::Format(TEXT("Translation {0}"), { i }));
208   Вызывает TestTrue(*Message, ISPCAtoms[i].GetTranslation().Equals(CPPAtoms[i].GetTranslation()))
211 Возвращает true
```

<a id="sym-1316085"></a>

## FIspcTestAnimEncodingPerTrackCompressionGetPoseTranslations::RunTest::__anon36d0fa900202

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingPerTrackCompression.cpp, строка 116 · function

```
FString FIspcTestAnimEncodingPerTrackCompressionGetPoseTranslations::RunTest::__anon36d0fa900202(bool State)
```

Лямбда AST · строки 116–118

```
116 Захват лямбды — [CommandName]
117 Возвращает FString::Format(TEXT("{0} {1}"), { CommandName, State })
```

<a id="sym-1316086"></a>

## FIspcTestAnimEncodingPerTrackCompressionGetPoseScales::RunTest

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingPerTrackCompression.cpp, строка 215 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestAnimEncodingPerTrackCompressionGetPoseScales,"Ispc.Animation.PerTrackCompression.GetPoseScales",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestAnimEncodingPerTrackCompressionGetPoseScales::RunTest(const FString & Parameters)
```

AST · строки 215–314

```
217 Объявляет — const FString CommandName("a.PerTrackCompression.ISPC");
218 Объявляет — auto FormatCommand = [CommandName](bool State) -> FString { return FString::Format(TEXT("{0} {1}"), { CommandName, State }); };
222 Объявляет — const IConsoleVariable* CVarISPCEnabled = IConsoleManager::Get().FindConsoleVariable(*CommandName);
223 Объявляет — bool InitialState = CVarISPCEnabled->GetBool();
224 Вызывает check(GEngine)
226 Объявляет — TArray<FTransform> ISPCTransforms;
227 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(45., 0., 0.)))
228 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(45., 180., 0.)))
229 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(1., -90., 0.)))
230 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(1., 1., 100.)))
231 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(0., 0., 0.)))
232 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(1., 1., 1.)))
233 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(360., 360., 360.)))
234 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(9000., 9000., 9000.)))
235 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(-45., -180., 1.)))
237 Объявляет — TArray<FTransform> CPPTransforms(ISPCTransforms);
238 Объявляет — TArrayView<FTransform> ISPCAtoms(ISPCTransforms);
239 Объявляет — TArrayView<FTransform> CPPAtoms(CPPTransforms);
241 Объявляет — BoneTrackArray Bones;
242 Вызывает Bones.Add(BoneTrackPair(0, 0))
243 Вызывает Bones.Add(BoneTrackPair(1, 1))
244 Вызывает Bones.Add(BoneTrackPair(2, 2))
246 Объявляет — TArray<uint8> BulkData;
247 Вызывает BulkData.SetNumUninitialized(100 * sizeof(int32))
248 Цикл — for (int32 i = 0; i < BulkData.Num(); i += 4)
250   Записывает в BulkData[i] значение 0
251   Записывает в BulkData[i + 1] значение ACF_Identity << 4
252   Записывает в BulkData[i + 2] значение 0
253   Записывает в BulkData[i + 3] значение 0
256 Объявляет — FCompressedOffsetDataBase<TArray<int32>> ScaleOffets;
257 Вызывает ScaleOffets.OffsetData.Init(30, 100)
259 Объявляет — FUECompressedAnimDataMutable CompressedData;
260 Вызывает CompressedData.CompressedTrackOffsets.Init(30, 100)
261 Записывает в CompressedData.CompressedScaleOffsets значение ScaleOffets
262 Записывает в CompressedData.CompressedByteStream значение BulkData
263 Записывает в CompressedData.KeyEncodingFormat значение AKF_PerTrackCompression
264 Записывает в CompressedData.RotationCompressionFormat значение ACF_Identity
265 Записывает в CompressedData.TranslationCompressionFormat значение ACF_Identity
266 Записывает в CompressedData.ScaleCompressionFormat значение ACF_Identity
267 Вызывает CompressedData.BuildFinalBuffer(BulkData)
269 Объявляет — FName AnimName;
270 Объявляет — FFrameRate FrameRate;
271 Объявляет — TArray<FTrackToSkeletonMap> SkeletonMap;
273 Вызывает GEngine->Exec(nullptr, *FormatCommand(true))
275 Объявляет — AEFPerTrackCompressionCodec KeyLerp;
276 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, ISPCTransforms, SkeletonMap, nullptr, false, AAT_None);
286 Вызывает KeyLerp.GetPoseScales(ISPCAtoms, Bones, DecompressContext)
289 Вызывает GEngine->Exec(nullptr, *FormatCommand(false))
291 Объявляет — AEFPerTrackCompressionCodec KeyLerp;
292 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, CPPTransforms, SkeletonMap, nullptr, false, AAT_None);
302 Вызывает KeyLerp.GetPoseScales(CPPAtoms, Bones, DecompressContext)
305 Вызывает GEngine->Exec(nullptr, *FormatCommand(InitialState))
307 Цикл — for (int32 i = 0; i < ISPCAtoms.Num(); ++i)
309   Объявляет — const FString Message(FString::Format(TEXT("Scale {0}"), { i }));
310   Вызывает TestTrue(*Message, ISPCAtoms[i].GetScale3D().Equals(CPPAtoms[i].GetScale3D()))
313 Возвращает true
```

<a id="sym-1316087"></a>

## FIspcTestAnimEncodingPerTrackCompressionGetPoseScales::RunTest::__anon36d0fa900302

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingPerTrackCompression.cpp, строка 218 · function

```
FString FIspcTestAnimEncodingPerTrackCompressionGetPoseScales::RunTest::__anon36d0fa900302(bool State)
```

Лямбда AST · строки 218–220

```
218 Захват лямбды — [CommandName]
219 Возвращает FString::Format(TEXT("{0} {1}"), { CommandName, State })
```

<a id="sym-1316088"></a>

## FIspcTestAnimEncodingVariableKeyLerpGetPoseRotations::RunTest

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingVariableKeyLerp.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestAnimEncodingVariableKeyLerpGetPoseRotations,"Ispc.Animation.VariableKeyLerp.GetPoseRotations",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestAnimEncodingVariableKeyLerpGetPoseRotations::RunTest(const FString & Parameters)
```

AST · строки 11–102

```
13 Объявляет — const FString CommandName("a.VariableKeyLerp.ISPC");
14 Объявляет — auto FormatCommand = [CommandName](bool State) -> FString { return FString::Format(TEXT("{0} {1}"), { CommandName, State }); };
18 Объявляет — const IConsoleVariable* CVarISPCEnabled = IConsoleManager::Get().FindConsoleVariable(*CommandName);
19 Объявляет — bool InitialState = CVarISPCEnabled->GetBool();
20 Вызывает check(GEngine)
22 Объявляет — TArray<FTransform> ISPCTransforms;
23 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(45., 0., 0., 1.)))
24 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(-450., 180., 400., 42.)))
25 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(90., 180., 0., 1.)))
26 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(0., 0., 100., 1.)))
27 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(100., 100., 100., 1.)))
28 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(0., 0., 0., 1.)))
29 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.)))
30 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(-1., 1., -1., 1.)))
31 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., -1., 1., 1.)))
33 Объявляет — TArray<FTransform> CPPTransforms(ISPCTransforms);
34 Объявляет — TArrayView<FTransform> ISPCAtoms(ISPCTransforms);
35 Объявляет — TArrayView<FTransform> CPPAtoms(CPPTransforms);
37 Объявляет — BoneTrackArray Bones;
38 Вызывает Bones.Add(BoneTrackPair(0, 0))
39 Вызывает Bones.Add(BoneTrackPair(1, 1))
40 Вызывает Bones.Add(BoneTrackPair(2, 2))
42 Объявляет — TArray<uint8> BulkData;
43 Вызывает BulkData.Init(10, 100)
44 Объявляет — FCompressedOffsetDataBase<TArray<int32>> ScaleOffets;
45 Вызывает ScaleOffets.OffsetData.Init(30, 100)
47 Объявляет — FUECompressedAnimDataMutable CompressedData;
48 Вызывает CompressedData.CompressedTrackOffsets.Init(30, 100)
49 Записывает в CompressedData.CompressedScaleOffsets значение ScaleOffets
50 Записывает в CompressedData.CompressedByteStream значение BulkData
51 Записывает в CompressedData.KeyEncodingFormat значение AKF_VariableKeyLerp
52 Записывает в CompressedData.RotationCompressionFormat значение ACF_Identity
53 Записывает в CompressedData.TranslationCompressionFormat значение ACF_Identity
54 Записывает в CompressedData.ScaleCompressionFormat значение ACF_Identity
55 Вызывает CompressedData.BuildFinalBuffer(BulkData)
57 Объявляет — FName AnimName;
58 Объявляет — FFrameRate FrameRate;
59 Объявляет — TArray<FTrackToSkeletonMap> SkeletonMap;
61 Вызывает GEngine->Exec(nullptr, *FormatCommand(true))
63 Объявляет — AEFVariableKeyLerp<ACF_Identity> KeyLerp;
64 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, ISPCTransforms, SkeletonMap, nullptr, false, AAT_None);
74 Вызывает KeyLerp.GetPoseRotations(ISPCAtoms, Bones, DecompressContext)
77 Вызывает GEngine->Exec(nullptr, *FormatCommand(false))
79 Объявляет — AEFVariableKeyLerp<ACF_Identity> KeyLerp;
80 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, CPPTransforms, SkeletonMap, nullptr, false, AAT_None);
90 Вызывает KeyLerp.GetPoseRotations(CPPAtoms, Bones, DecompressContext)
93 Вызывает GEngine->Exec(nullptr, *FormatCommand(InitialState))
95 Цикл — for (int32 i = 0; i < ISPCAtoms.Num(); ++i)
97   Объявляет — const FString Message(FString::Format(TEXT("Quat {0}"), { i }));
98   Вызывает TestTrue(*Message, ISPCAtoms[i].GetRotation().Equals(CPPAtoms[i].GetRotation()))
101 Возвращает true
```

<a id="sym-1316089"></a>

## FIspcTestAnimEncodingVariableKeyLerpGetPoseRotations::RunTest::__anond7ee7fa40102

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingVariableKeyLerp.cpp, строка 14 · function

```
FString FIspcTestAnimEncodingVariableKeyLerpGetPoseRotations::RunTest::__anond7ee7fa40102(bool State)
```

Лямбда AST · строки 14–16

```
14 Захват лямбды — [CommandName]
15 Возвращает FString::Format(TEXT("{0} {1}"), { CommandName, State })
```

<a id="sym-1316090"></a>

## FIspcTestAnimEncodingVariableKeyLerpGetPoseTranslations::RunTest

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingVariableKeyLerp.cpp, строка 105 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestAnimEncodingVariableKeyLerpGetPoseTranslations,"Ispc.Animation.VariableKeyLerp.GetPoseTranslations",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestAnimEncodingVariableKeyLerpGetPoseTranslations::RunTest(const FString & Parameters)
```

AST · строки 105–196

```
107 Объявляет — const FString CommandName("a.VariableKeyLerp.ISPC");
108 Объявляет — auto FormatCommand = [CommandName](bool State) -> FString { return FString::Format(TEXT("{0} {1}"), { CommandName, State }); };
112 Объявляет — const IConsoleVariable* CVarISPCEnabled = IConsoleManager::Get().FindConsoleVariable(*CommandName);
113 Объявляет — bool InitialState = CVarISPCEnabled->GetBool();
114 Вызывает check(GEngine)
116 Объявляет — TArray<FTransform> ISPCTransforms;
117 Вызывает ISPCTransforms.Add(FTransform(FVector3d(45., 0., 0.)))
118 Вызывает ISPCTransforms.Add(FTransform(FVector3d(-450., 180., 400.)))
119 Вызывает ISPCTransforms.Add(FTransform(FVector3d(90., 180., 0.)))
120 Вызывает ISPCTransforms.Add(FTransform(FVector3d(0., 0., 100.)))
121 Вызывает ISPCTransforms.Add(FTransform(FVector3d(100., 100., 100.)))
122 Вызывает ISPCTransforms.Add(FTransform(FVector3d(0., 0., 0.)))
123 Вызывает ISPCTransforms.Add(FTransform(FVector3d(1., 1., 1.)))
124 Вызывает ISPCTransforms.Add(FTransform(FVector3d(-1., 1., -1.)))
125 Вызывает ISPCTransforms.Add(FTransform(FVector3d(1., -1., 1.)))
127 Объявляет — TArray<FTransform> CPPTransforms(ISPCTransforms);
128 Объявляет — TArrayView<FTransform> ISPCAtoms(ISPCTransforms);
129 Объявляет — TArrayView<FTransform> CPPAtoms(CPPTransforms);
131 Объявляет — BoneTrackArray Bones;
132 Вызывает Bones.Add(BoneTrackPair(0, 0))
133 Вызывает Bones.Add(BoneTrackPair(1, 1))
134 Вызывает Bones.Add(BoneTrackPair(2, 2))
136 Объявляет — TArray<uint8> BulkData;
137 Вызывает BulkData.Init(10, 100)
138 Объявляет — FCompressedOffsetDataBase<TArray<int32>> ScaleOffets;
139 Вызывает ScaleOffets.OffsetData.Init(30, 100)
141 Объявляет — FUECompressedAnimDataMutable CompressedData;
142 Вызывает CompressedData.CompressedTrackOffsets.Init(30, 100)
143 Записывает в CompressedData.CompressedScaleOffsets значение ScaleOffets
144 Записывает в CompressedData.CompressedByteStream значение BulkData
145 Записывает в CompressedData.KeyEncodingFormat значение AKF_VariableKeyLerp
146 Записывает в CompressedData.RotationCompressionFormat значение ACF_Identity
147 Записывает в CompressedData.TranslationCompressionFormat значение ACF_Identity
148 Записывает в CompressedData.ScaleCompressionFormat значение ACF_Identity
149 Вызывает CompressedData.BuildFinalBuffer(BulkData)
151 Объявляет — FName AnimName;
152 Объявляет — FFrameRate FrameRate;
153 Объявляет — TArray<FTrackToSkeletonMap> SkeletonMap;
155 Вызывает GEngine->Exec(nullptr, *FormatCommand(true))
157 Объявляет — AEFVariableKeyLerp<ACF_Identity> KeyLerp;
158 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, ISPCTransforms, SkeletonMap, nullptr, false, AAT_None);
168 Вызывает KeyLerp.GetPoseTranslations(ISPCAtoms, Bones, DecompressContext)
171 Вызывает GEngine->Exec(nullptr, *FormatCommand(false))
173 Объявляет — AEFVariableKeyLerp<ACF_Identity> KeyLerp;
174 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, CPPTransforms, SkeletonMap, nullptr, false, AAT_None);
184 Вызывает KeyLerp.GetPoseTranslations(CPPAtoms, Bones, DecompressContext)
187 Вызывает GEngine->Exec(nullptr, *FormatCommand(InitialState))
189 Цикл — for (int32 i = 0; i < ISPCAtoms.Num(); ++i)
191   Объявляет — const FString Message(FString::Format(TEXT("Translation {0}"), { i }));
192   Вызывает TestTrue(*Message, ISPCAtoms[i].GetTranslation().Equals(CPPAtoms[i].GetTranslation()))
195 Возвращает true
```

<a id="sym-1316091"></a>

## FIspcTestAnimEncodingVariableKeyLerpGetPoseTranslations::RunTest::__anond7ee7fa40202

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingVariableKeyLerp.cpp, строка 108 · function

```
FString FIspcTestAnimEncodingVariableKeyLerpGetPoseTranslations::RunTest::__anond7ee7fa40202(bool State)
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — [CommandName]
109 Возвращает FString::Format(TEXT("{0} {1}"), { CommandName, State })
```

<a id="sym-1316092"></a>

## FIspcTestAnimEncodingVariableKeyLerpGetPoseScales::RunTest

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingVariableKeyLerp.cpp, строка 199 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIspcTestAnimEncodingVariableKeyLerpGetPoseScales,"Ispc.Animation.VariableKeyLerp.GetPoseScales",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIspcTestAnimEncodingVariableKeyLerpGetPoseScales::RunTest(const FString & Parameters)
```

AST · строки 199–290

```
201 Объявляет — const FString CommandName("a.VariableKeyLerp.ISPC");
202 Объявляет — auto FormatCommand = [CommandName](bool State) -> FString { return FString::Format(TEXT("{0} {1}"), { CommandName, State }); };
206 Объявляет — const IConsoleVariable* CVarISPCEnabled = IConsoleManager::Get().FindConsoleVariable(*CommandName);
207 Объявляет — bool InitialState = CVarISPCEnabled->GetBool();
208 Вызывает check(GEngine)
210 Объявляет — TArray<FTransform> ISPCTransforms;
211 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(45., 0., 0.)))
212 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(45., 180., 0.)))
213 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(1., -90., 0.)))
214 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(1., 1., 100.)))
215 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(0., 0., 0.)))
216 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(1., 1., 1.)))
217 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(360., 360., 360.)))
218 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(9000., 9000., 9000.)))
219 Вызывает ISPCTransforms.Add(FTransform(FQuat4d(1., 1., 1., 1.), FVector3d(1., 1., 1.), FVector3d(-45., -180., 1.)))
221 Объявляет — TArray<FTransform> CPPTransforms(ISPCTransforms);
222 Объявляет — TArrayView<FTransform> ISPCAtoms(ISPCTransforms);
223 Объявляет — TArrayView<FTransform> CPPAtoms(CPPTransforms);
225 Объявляет — BoneTrackArray Bones;
226 Вызывает Bones.Add(BoneTrackPair(0, 0))
227 Вызывает Bones.Add(BoneTrackPair(1, 1))
228 Вызывает Bones.Add(BoneTrackPair(2, 2))
230 Объявляет — TArray<uint8> BulkData;
231 Вызывает BulkData.Init(10, 100)
232 Объявляет — FCompressedOffsetDataBase<TArray<int32>> ScaleOffets;
233 Вызывает ScaleOffets.OffsetData.Init(30, 100)
235 Объявляет — FUECompressedAnimDataMutable CompressedData;
236 Вызывает CompressedData.CompressedTrackOffsets.Init(30, 100)
237 Записывает в CompressedData.CompressedScaleOffsets значение ScaleOffets
238 Записывает в CompressedData.CompressedByteStream значение BulkData
239 Записывает в CompressedData.KeyEncodingFormat значение AKF_VariableKeyLerp
240 Записывает в CompressedData.RotationCompressionFormat значение ACF_Identity
241 Записывает в CompressedData.TranslationCompressionFormat значение ACF_Identity
242 Записывает в CompressedData.ScaleCompressionFormat значение ACF_Identity
243 Вызывает CompressedData.BuildFinalBuffer(BulkData)
245 Объявляет — FName AnimName;
246 Объявляет — FFrameRate FrameRate;
247 Объявляет — TArray<FTrackToSkeletonMap> SkeletonMap;
249 Вызывает GEngine->Exec(nullptr, *FormatCommand(true))
251 Объявляет — AEFVariableKeyLerp<ACF_Identity> KeyLerp;
252 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, ISPCTransforms, SkeletonMap, nullptr, false, AAT_None);
262 Вызывает KeyLerp.GetPoseScales(ISPCAtoms, Bones, DecompressContext)
265 Вызывает GEngine->Exec(nullptr, *FormatCommand(false))
267 Объявляет — AEFVariableKeyLerp<ACF_Identity> KeyLerp;
268 Объявляет — FAnimSequenceDecompressionContext DecompressContext(FrameRate, 1, EAnimInterpolationType::Linear, AnimName, CompressedData, CPPTransforms, SkeletonMap, nullptr, false, AAT_None);
278 Вызывает KeyLerp.GetPoseScales(CPPAtoms, Bones, DecompressContext)
281 Вызывает GEngine->Exec(nullptr, *FormatCommand(InitialState))
283 Цикл — for (int32 i = 0; i < ISPCAtoms.Num(); ++i)
285   Объявляет — const FString Message(FString::Format(TEXT("Scale {0}"), { i }));
286   Вызывает TestTrue(*Message, ISPCAtoms[i].GetScale3D().Equals(CPPAtoms[i].GetScale3D()))
289 Возвращает true
```

<a id="sym-1316093"></a>

## FIspcTestAnimEncodingVariableKeyLerpGetPoseScales::RunTest::__anond7ee7fa40302

Source/Runtime/Engine/Private/Animation/IspcTestAnimEncodingVariableKeyLerp.cpp, строка 202 · function

```
FString FIspcTestAnimEncodingVariableKeyLerpGetPoseScales::RunTest::__anond7ee7fa40302(bool State)
```

Лямбда AST · строки 202–204

```
202 Захват лямбды — [CommandName]
203 Возвращает FString::Format(TEXT("{0} {1}"), { CommandName, State })
```

<a id="sym-1316094"></a>

## UMeshDeformerCollection::GetMeshDeformers

Source/Runtime/Engine/Private/Animation/MeshDeformerCollection.cpp, строка 8 · function

```
TArray<TSoftObjectPtr<UMeshDeformer>> UMeshDeformerCollection::GetMeshDeformers() const
```

AST · строки 8–16

```
10 Объявляет — TSet<TObjectPtr<const UMeshDeformerCollection>> VisitedCollection;
11 Объявляет — TArray<TSoftObjectPtr<UMeshDeformer>> Deformers;
13 Вызывает GetMeshDeformers_Internal(VisitedCollection, Deformers)
15 Возвращает Deformers
```

<a id="sym-1316095"></a>

## UMeshDeformerCollection::GetMeshDeformers_Internal

Source/Runtime/Engine/Private/Animation/MeshDeformerCollection.cpp, строка 18 · function

```
void UMeshDeformerCollection::GetMeshDeformers_Internal(TSet<TObjectPtr<const UMeshDeformerCollection>> & InOutVisitedCollection,TArray<TSoftObjectPtr<UMeshDeformer>> & InOutMeshDeformers) const
```

AST · строки 18–45

```
23 Если (InOutVisitedCollection.Contains(this))
25   Завершает вызов без значения
28 Перебор — for (const TSoftObjectPtr<UMeshDeformer>& Deformer : MeshDeformers)
30   Если (!Deformer.IsNull())
32     Вызывает InOutMeshDeformers.AddUnique(Deformer)
36 Вызывает InOutVisitedCollection.Add(this)
38 Перебор — for (const TObjectPtr<UMeshDeformerCollection>& MeshDeformerCollection : MeshDeformerCollections)
40   Если (MeshDeformerCollection)
42     Вызывает MeshDeformerCollection->GetMeshDeformers_Internal(InOutVisitedCollection, InOutMeshDeformers)
```

<a id="sym-1316096"></a>

## FMeshDeformerGeometry::FMeshDeformerGeometry

Source/Runtime/Engine/Private/Animation/MeshDeformerGeometry.cpp, строка 5 · function

```
FMeshDeformerGeometry::FMeshDeformerGeometry()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1316097"></a>

## FMeshDeformerGeometry::Reset

Source/Runtime/Engine/Private/Animation/MeshDeformerGeometry.cpp, строка 9 · function

```
void FMeshDeformerGeometry::Reset()
```

AST · строки 9–14

```
11 Записывает в PositionUpdatedFrame значение TangentUpdatedFrame = ColorUpdatedFrame = 0
12 Записывает в Position значение PrevPosition = Tangent = Color = nullptr
13 Записывает в PositionSRV значение PrevPositionSRV = TangentSRV = ColorSRV = nullptr
```

<a id="sym-1316098"></a>

## FMeshDeformerGeometry::FMeshDeformerGeometry

Source/Runtime/Engine/Private/Animation/MeshDeformerGeometry.h, строка 14 · prototype

```
FMeshDeformerGeometry::FMeshDeformerGeometry()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316096)

<a id="sym-1316099"></a>

## FMeshDeformerGeometry::Reset

Source/Runtime/Engine/Private/Animation/MeshDeformerGeometry.h, строка 17 · prototype

```
void FMeshDeformerGeometry::Reset()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316097)

Комментарий исходника

```
Reset the stored data.
```

<a id="sym-1316100"></a>

## FMeshDeformerGeometryReadbackRequest::~FMeshDeformerGeometryReadbackRequest

Source/Runtime/Engine/Private/Animation/MeshDeformerGeometryReadback.cpp, строка 6 · function

```
FMeshDeformerGeometryReadbackRequest::~FMeshDeformerGeometryReadbackRequest()
```

AST · строки 6–25

```
10 Если (MeshDescriptionCallback_AnyThread.IsSet())
12   Если (!bMeshDescriptionHandled)
14     Вызывает MeshDescriptionCallback_AnyThread(FMeshDescription())
18 Если (VertexDataArraysCallback_AnyThread.IsSet())
20   Если (!bVertexDataArraysHandled)
22     Вызывает VertexDataArraysCallback_AnyThread(FMeshDeformerGeometryReadbackVertexDataArrays())
```

<a id="sym-1316101"></a>

## FMirrorTableRow::FMirrorTableRow

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 25 · function

```
FMirrorTableRow::FMirrorTableRow(const FMirrorTableRow & Other)
```

AST · строки 25–28

```
27 Записывает в *this значение Other
```

<a id="sym-1316102"></a>

## FMirrorTableRow::operator =

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 30 · function

```
FMirrorTableRow & FMirrorTableRow::operator =(FMirrorTableRow const & Other)
```

Границы Ctags · строки 30–42

```
32 Если (this == &Other)
34   Возвращает *this
37 Записывает в Name значение Other.Name
38 Записывает в MirroredName значение Other.MirroredName
39 Записывает в MirrorEntryType значение Other.MirrorEntryType
40 Записывает в bEnabled значение Other.bEnabled
41 Возвращает *this
```

<a id="sym-1316103"></a>

## FMirrorTableRow::operator ==

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 44 · function

```
bool FMirrorTableRow::operator ==(FMirrorTableRow const & Other) const
```

AST · строки 44–47

```
46 Возвращает (Name == Other.Name && MirroredName == Other.MirroredName && MirrorEntryType == Other.MirrorEntryType && bEnabled == Other.bEnabled)
```

<a id="sym-1316104"></a>

## FMirrorTableRow::operator !=

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 49 · function

```
bool FMirrorTableRow::operator !=(FMirrorTableRow const & Other) const
```

AST · строки 49–52

```
51 Возвращает (Name != Other.Name || MirroredName != Other.MirroredName || MirrorEntryType != Other.MirrorEntryType || bEnabled != Other.bEnabled)
```

<a id="sym-1316105"></a>

## FMirrorTableRow::operator <

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 54 · function

```
bool FMirrorTableRow::operator <(FMirrorTableRow const & Other) const
```

AST · строки 54–68

```
56 Если (MirrorEntryType == Other.MirrorEntryType)
58   Если (Name != Other.Name)
60     Возвращает Name.LexicalLess(Other.Name)
62   Иначе
64     Возвращает MirroredName.LexicalLess(Other.MirroredName)
67 Возвращает MirrorEntryType < Other.MirrorEntryType
```

<a id="sym-1316106"></a>

## UMirrorDataTable::UMirrorDataTable

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 70 · function

```
UMirrorDataTable::UMirrorDataTable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 70–78

```
71 Инициализирует — : Super(ObjectInitializer), MirrorAxis(EAxis::X)
74 Ветка препроцессора — #if WITH_EDITOR
75   Вызывает OnDataTableChanged().AddUObject(this, &UMirrorDataTable::FillMirrorArrays)
```

<a id="sym-1316107"></a>

## UMirrorDataTable::PostLoad

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 80 · function

```
void UMirrorDataTable::PostLoad()
```

AST · строки 80–93

```
82 Вызывает Super::PostLoad()
84 Вызывает FillMirrorArrays()
86 Ветка препроцессора — #if WITH_EDITOR
88   Если (GetSkeletonSyncStatus() == ESyncStatus::Stale)
90     Вызывает UE_LOGF(LogAnimation, Warning, "MirrorDataTable '%ls' is out of date with its skeleton. Consider reimporting from skeleton.", *GetName())
```

<a id="sym-1316108"></a>

## UMirrorDataTable::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 97 · function

```
void UMirrorDataTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 97–113

```
99 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
101 Если (MemberName == GET_MEMBER_NAME_CHECKED(UMirrorDataTable, Skeleton))
103   Вызывает InvalidateCachedSkeletonData()
104   Вызывает FillMirrorArrays()
106 Иначе
106   Если (MemberName != GET_MEMBER_NAME_CHECKED(UMirrorDataTable, bMirrorRootMotion))
109     Вызывает FillMirrorArrays()
112 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1316109"></a>

## UMirrorDataTable::GetSettingsMirrorName

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 117 · function

```
FName UMirrorDataTable::GetSettingsMirrorName(FName InName)
```

AST · строки 117–126

```
119 Объявляет — UAnimationSettings* AnimationSettings = UAnimationSettings::Get();
120 Объявляет — FName MirrorName;
121 Если (AnimationSettings)
123   Записывает в MirrorName значение GetMirrorName(InName, AnimationSettings->MirrorFindReplaceExpressions)
125 Возвращает MirrorName
```

<a id="sym-1316110"></a>

## UMirrorDataTable::GetMirrorName

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 128 · function

```
FName UMirrorDataTable::GetMirrorName(FName InName,const TArray<FMirrorFindReplaceExpression> & MirrorFindReplaceExpressions)
```

AST · строки 128–191

```
130 Объявляет — FName ReplacedName = NAME_None;
131 Объявляет — FString InNameString = InName.ToString();
132 Объявляет — bool bFound = false;
134 Перебор — for (const FMirrorFindReplaceExpression& regExStr : MirrorFindReplaceExpressions)
136   Объявляет — FString FindString = regExStr.FindExpression.ToString();
137   Объявляет — FString ReplaceString = regExStr.ReplaceExpression.ToString();
139   Выбор ветви — switch (regExStr.FindReplaceMethod)
141     Ветка EMirrorFindReplaceMethod::Prefix
143       Если (InNameString.StartsWith(FindString, ESearchCase::CaseSensitive))
145         Записывает в ReplaceString значение ReplaceString + InNameString.Mid(FindString.Len())
146         Записывает в bFound значение true
148       Выходит из ближайшего цикла или switch — break;
150     Ветка EMirrorFindReplaceMethod::Suffix
152       Если (InNameString.EndsWith(FindString, ESearchCase::CaseSensitive))
154         Записывает в ReplaceString значение InNameString.LeftChop(FindString.Len()) + ReplaceString
155         Записывает в bFound значение true
157       Выходит из ближайшего цикла или switch — break;
159     Ветка EMirrorFindReplaceMethod::RegularExpression
161       Объявляет — FRegexPattern MatherPatter(FindString);
162       Объявляет — FRegexMatcher Matcher(MatherPatter, InNameString);
163       Цикл с условием — while (Matcher.FindNext())
165         Цикл — for (int32 CaptureIndex = 1; CaptureIndex < 10; CaptureIndex++)
167           Объявляет — FString CaptureResult = Matcher.GetCaptureGroup(CaptureIndex);
168           Объявляет — int32 CaptureBegin = Matcher.GetCaptureGroupBeginning(CaptureIndex);
169           Объявляет — int32 CaptureEnd = Matcher.GetCaptureGroupEnding(CaptureIndex);
170           Объявляет — FString CaptureRegion = CaptureResult.Mid(CaptureBegin, CaptureEnd - CaptureBegin);
171           Если (CaptureResult.IsEmpty())
173             Выходит из ближайшего цикла или switch — break;
175           Объявляет — FString MatchString = FString::Printf(TEXT("$%i"), CaptureIndex);
176           Записывает в ReplaceString значение ReplaceString.Replace(*MatchString, *CaptureResult)
178         Записывает в bFound значение true
180       Выходит из ближайшего цикла или switch — break;
184   Если (bFound)
186     Записывает в ReplacedName значение *ReplaceString
187     Выходит из ближайшего цикла или switch — break;
190 Возвращает ReplacedName
```

<a id="sym-1316111"></a>

## UMirrorDataTable::FindReplace

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 193 · function

```
FName UMirrorDataTable::FindReplace(FName InName) const
```

Возвращает результат GetMirrorName с аргументами InName, MirrorFindReplaceExpressions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает GetMirrorName(InName, MirrorFindReplaceExpressions)
```

<a id="sym-1316112"></a>

## UMirrorDataTable::FindBestMirroredBone

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 198 · function

```
FName UMirrorDataTable::FindBestMirroredBone(const FName InBoneName,const FReferenceSkeleton & InRefSkeleton,EAxis::Type InMirrorAxis,const float SearchThreshold)
```

AST · строки 198–281

```
204 Объявляет — const int32 SourceBoneIndex = InRefSkeleton.FindBoneIndex(InBoneName);
205 Если (!ensureMsgf(SourceBoneIndex != INDEX_NONE, TEXT("Trying to find a mirror for a bone that isn't in the skeleton.")))
207   Возвращает NAME_None
211 Объявляет — const FName MirroredName = GetSettingsMirrorName(InBoneName);
212 Если (InRefSkeleton.FindBoneIndex(MirroredName) != INDEX_NONE)
214   Возвращает MirroredName
218 Объявляет — TArray<FTransform> RefPoseGlobal;
219 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(InRefSkeleton, InRefSkeleton.GetRefBonePose(), RefPoseGlobal)
220 Объявляет — FVector MirroredLocation = RefPoseGlobal[SourceBoneIndex].GetLocation();
221 Выбор ветви — switch (InMirrorAxis)
223   Ветка EAxis::X
224     Обновляет MirroredLocation.X операцией *= с -1.f
225     Выходит из ближайшего цикла или switch — break;
226   Ветка EAxis::Y
227     Обновляет MirroredLocation.Y операцией *= с -1.f
228     Выходит из ближайшего цикла или switch — break;
229   Ветка EAxis::Z
230     Обновляет MirroredLocation.Z операцией *= с -1.f
231     Выходит из ближайшего цикла или switch — break;
232   Ветка default
233     Вызывает checkNoEntry()
237 Объявляет — TArray<int32> BonesWithinThreshold;
238 Объявляет — int32 ClosestBone = 0;
239 Объявляет — int32 CurrentBone = 0;
240 Объявляет — float ClosestDistSq = TNumericLimits<float>::Max();
241 Перебор — for (const FTransform& BoneTransform : RefPoseGlobal)
243   Объявляет — const float DistSq = (BoneTransform.GetLocation() - MirroredLocation).SizeSquared();
244   Если (DistSq < ClosestDistSq)
246     Записывает в ClosestDistSq значение DistSq
247     Записывает в ClosestBone значение CurrentBone
249   Если (DistSq <= FMath::Pow(SearchThreshold, 2.f))
251     Вызывает BonesWithinThreshold.Add(CurrentBone)
253   Операция — ++CurrentBone
257 Если (BonesWithinThreshold.Num() <= 1)
259   Возвращает InRefSkeleton.GetBoneName(ClosestBone)
265 Объявляет — const FString SourceBoneStr = InBoneName.ToString().ToLower();
266 Объявляет — float BestScore = 0.f;
267 Объявляет — int32 BestBoneIndex = INDEX_NONE;
268 Перебор — for (const int32 BoneToTestIndex : BonesWithinThreshold)
270   Объявляет — FString BoneToTestStr = InRefSkeleton.GetBoneName(BoneToTestIndex).ToString().ToLower();
271   Объявляет — const float WorstCase = SourceBoneStr.Len() + BoneToTestStr.Len();
272   Объявляет — const float Score = 1.0f - (Algo::LevenshteinDistance(BoneToTestStr, SourceBoneStr) / WorstCase);
273   Если (Score > BestScore)
275     Записывает в BestBoneIndex значение BoneToTestIndex
276     Записывает в BestScore значение Score
280 Возвращает InRefSkeleton.GetBoneName(BestBoneIndex)
```

<a id="sym-1316113"></a>

## UMirrorDataTable::FFindReplaceOptions::AddMissingOnly

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 285 · function

```
UMirrorDataTable::FFindReplaceOptions UMirrorDataTable::FFindReplaceOptions::AddMissingOnly()
```

Границы Ctags · строки 285–288

```
287 Возвращает { EFlags::AddMissingRows, false }
```

<a id="sym-1316114"></a>

## UMirrorDataTable::FFindReplaceOptions::UpdateExisting

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 290 · function

```
UMirrorDataTable::FFindReplaceOptions UMirrorDataTable::FFindReplaceOptions::UpdateExisting()
```

Границы Ctags · строки 290–293

```
292 Возвращает { EFlags::UpdateExistingRows | EFlags::DisableStaleRows, false }
```

<a id="sym-1316115"></a>

## UMirrorDataTable::FFindReplaceOptions::Sync

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 295 · function

```
UMirrorDataTable::FFindReplaceOptions UMirrorDataTable::FFindReplaceOptions::Sync()
```

Границы Ctags · строки 295–298

```
297 Возвращает { EFlags::UpdateExistingRows | EFlags::AddMissingRows | EFlags::DisableStaleRows, false }
```

<a id="sym-1316116"></a>

## UMirrorDataTable::FFindReplaceOptions::WithNotification

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 300 · function

```
UMirrorDataTable::FFindReplaceOptions & UMirrorDataTable::FFindReplaceOptions::WithNotification(bool bInShowNotification)
```

Границы Ctags · строки 300–304

```
302 Записывает в bShowNotification значение bInShowNotification
303 Возвращает *this
```

<a id="sym-1316117"></a>

## UMirrorDataTable::FindReplaceMirroredNames

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 306 · function

```
void UMirrorDataTable::FindReplaceMirroredNames()
```

AST · строки 306–309

```
308 Вызывает UpdateFromFindReplaceExpressions(FFindReplaceOptions::AddMissingOnly())
```

<a id="sym-1316118"></a>

## UMirrorDataTable::UpdateFromFindReplaceExpressions

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 311 · function

```
void UMirrorDataTable::UpdateFromFindReplaceExpressions(const FFindReplaceOptions & Options)
```

AST · строки 311–653

```
313 Если (!Skeleton)
315   Завершает вызов без значения
319 Вызывает UE_LOGF(LogAnimation, Log, "Starting operation to update MirrorDataTable (%ls) via Find Replace expressions", *GetName())
322 Объявляет — const bool bShouldUpdateExisting = EnumHasAnyFlags(Options.Flags, FFindReplaceOptions::EFlags::UpdateExistingRows);
323 Объявляет — const bool bShouldAddMissing = EnumHasAnyFlags(Options.Flags, FFindReplaceOptions::EFlags::AddMissingRows);
324 Объявляет — const bool bShouldDisableStale = EnumHasAnyFlags(Options.Flags, FFindReplaceOptions::EFlags::DisableStaleRows);
327 Объявляет — constexpr int32 NumProgressSteps = 7;
328 Объявляет — FScopedSlowTask Progress(NumProgressSteps, LOCTEXT("FindReplaceMirroredNamesOperation", "Finding and/or replacing mirror pairs..."));
331 Объявляет — constexpr bool bShowCancelButton = true;
332 Вызывает Progress.MakeDialog(bShowCancelButton)
335 Объявляет — TStaticArray<FCategoryState, 5> CategoryStates;
336 Вызывает InitCategoryEntryStates(CategoryStates)
338 Объявляет — bool bChangedTable = false;
339 Объявляет — bool bModified = false;
342 Объявляет — int NumAddedRows = 0;
343 Объявляет — int NumUpdatedRows = 0;
344 Объявляет — int NumStaleRows = 0;
345 Объявляет — int NumDuplicateRows = 0;
348 Объявляет — auto TryToModify = [this, &bModified, &bChangedTable]() { // Ensure we only modify once to avoid storing extra data in transaction buffer. if (!bModified) { Modify(); bModified = true; } // Any time we try to modify it means we changed the internal data of the table. bChangedTable = true; };
362 Объявляет — auto FindOrAddMirrorRow = [this, &TryToModify, &CategoryStates, &NumAddedRows](const FName& EntryName, const EMirrorRowType::Type RowType, const bool bAllowAdd) -> FMirrorTableRow* { FCategoryState& State = CategoryStates[RowType]; // Get the actual row name in the data table. if (const FName* ExistingRowName = State.EntryNameToRowName.Find(EntryName)) { return FindRow<FMirrorTableRow>(*ExistingRowName, TEXT("UMirrorDataTable::FindOrAddMirrorRow"), false); } // We couldn't find the row, but we aren't able to add a new one, exit. if (!bAllowAdd || !RowStruct) { return nullptr; } // Get unique row name across data table entries. const FName NewRowName = MakeUniqueMirrorRowName(EntryName, RowType); // Add new row to data table. { TryToModify(); // Allocate data to store information, using UScriptStruct to know its size uint8* RowData = (uint8*)FMemory::Malloc(RowStruct->GetStructureSize()); RowStruct->InitializeStruct(RowData); // Directly add rows to avoid using FDataTableEditorUtils, which is not appropriate at this point // equivalent to FDataTableEditorUtils::AddRow(DataTable, BoneName). This is so we can batch changes and only fire notifications at the end. AddRowInternal(NewRowName, RowData); ++NumAddedRows; UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Added new row '%ls'", *GetName(), *NewRowName.ToString()); } // Keep the cached state accurate for the rest of this run. State.ExistingEntryNames.Add(EntryName); State.EntryNameToRowName.Add(EntryName, NewRowName); return FindRow<FMirrorTableRow>(NewRowName, TEXT("UMirrorDataTable::FindOrAddMirrorRow"), false); };
406 Объявляет — auto UpdateOrAddMirrorRow = [this, &TryToModify, &CategoryStates, &FindOrAddMirrorRow, &NumUpdatedRows, bShouldUpdateExisting, bShouldAddMissing] (const FName& EntryName, const FName& MirroredName, EMirrorRowType::Type RowType, bool bEnabled) { FCategoryState& State = CategoryStates[RowType]; // Ambiguous table state. Skip auto-update one of multiple rows. if (State.DuplicateEntryNames.Contains(EntryName)) { UE_LOGF(LogAnimation, Warning, "MirrorDataTable '%ls': Ambiguous table state. Skipping auto-update of entry '%ls' due to it having duplicates.", *GetName(), *EntryName.ToString()); return; } // Mark this entry as present in the current skeleton scan. State.ProcessedEntryNames.Add(EntryName); const bool bHasExistingEntry = State.ExistingEntryNames.Contains(EntryName); FMirrorTableRow* MirrorRow = nullptr; if (bHasExistingEntry) { // Reliable lookup using actual row name FName ExistingRowName = State.EntryNameToRowName.FindRef(EntryName); MirrorRow = FindRow<FMirrorTableRow>(ExistingRowName, TEXT("UMirrorDataTable::UpdateOrAddMirrorRow"), false); // Update values. if (MirrorRow && bShouldUpdateExisting) { TryToModify(); const FMirrorTableRow UpdatedRow = { EntryName, MirroredName, RowType, bEnabled }; const bool bHasAnythingChanged = UpdatedRow != *MirrorRow; *MirrorRow = UpdatedRow; if (bHasAnythingChanged) { ++NumUpdatedRows; } UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Updated data for row '%ls'.", *GetName(), *ExistingRowName.ToString()); } } else { MirrorRow = FindOrAddMirrorRow(EntryName, RowType, bShouldAddMissing); if (MirrorRow) { // TryToModify() is already called by FindOrAddMirrorRow(). MirrorRow->Name = EntryName; MirrorRow->MirroredName = MirroredName; MirrorRow->MirrorEntryType = RowType; MirrorRow->bEnabled = bEnabled; } } };
465 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
468 Объявляет — UAnimationSettings* AnimationSettings = UAnimationSettings::Get();
469 Объявляет — auto GetMirroredName = [&AnimationSettings, this](const FName& InName) -> FName { FName MirroredName = FindReplace(InName); if (MirroredName.IsNone()) { if (AnimationSettings && AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf) { MirroredName = InName; UE_LOGF(LogAnimation, Warning, "MirrorDataTable '%ls': No mirror entry found for '%ls', falling back to self.", *GetName(), *InName.ToString()); } else { UE_LOGF(LogAnimation, Warning, "MirrorDataTable '%ls': No mirror entry found for '%ls'.", *GetName(), *InName.ToString()); } } return MirroredName; };
489 Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("FindReplaceMirroredNamesOperation_AddingBones", "Adding bone mirror pair entries..."))
490 Если (BoneScope == EMirrorTableBoneRefreshScope::ExplicitBoneList && BoneScopeNameList.Num() > 0)
492   Перебор — for (const FName& BoneName : BoneScopeNameList)
494     Если (RefSkeleton.FindBoneIndex(BoneName) == INDEX_NONE)
496       Переходит к следующей итерации — continue;
498     Объявляет — const FName MirroredName = GetMirroredName(BoneName);
499     Объявляет — const bool bEnabled = !MirroredName.IsNone() && RefSkeleton.FindBoneIndex(MirroredName) != INDEX_NONE;
500     Вызывает UpdateOrAddMirrorRow(BoneName, MirroredName, EMirrorRowType::Bone, bEnabled)
503 Иначе
505   Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetNum(); ++BoneIndex)
507     Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
508     Объявляет — const FName MirroredName = GetMirroredName(BoneName);
509     Объявляет — const bool bEnabled = !MirroredName.IsNone() && RefSkeleton.FindBoneIndex(MirroredName) != INDEX_NONE;
510     Вызывает UpdateOrAddMirrorRow(BoneName, MirroredName, EMirrorRowType::Bone, bEnabled)
515 Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("FindReplaceMirroredNamesOperation_AddingNotifies", "Adding animation notify mirror pair entries..."))
516 Перебор — for (const FName& Notify : Skeleton->AnimationNotifies)
518   Объявляет — const FName MirroredName = GetMirroredName(Notify);
519   Объявляет — const bool bEnabled = !MirroredName.IsNone() && Skeleton->AnimationNotifies.Contains(MirroredName);
521   Вызывает UpdateOrAddMirrorRow(Notify, MirroredName, EMirrorRowType::AnimationNotify, bEnabled)
525 Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("FindReplaceMirroredNamesOperation_AddingSyncMarkers", "Adding sync marker mirror pair entries..."))
526 Перебор — for (const FName& SyncMarker : Skeleton->GetExistingMarkerNames())
528   Объявляет — const FName MirroredName = GetMirroredName(SyncMarker);
529   Объявляет — const bool bEnabled = !MirroredName.IsNone() && Skeleton->GetExistingMarkerNames().Contains(MirroredName);
531   Вызывает UpdateOrAddMirrorRow(SyncMarker, MirroredName, EMirrorRowType::SyncMarker, bEnabled)
535 Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("FindReplaceMirroredNamesOperation_AddingCurves", "Adding curve mirror pair entries..."))
537 Объявляет — TArray<FName> CurveNames;
538 Вызывает Skeleton->GetCurveMetaDataNames(CurveNames)
540 Перебор — for (const FName& CurveName : CurveNames)
542   Объявляет — const FName MirroredName = GetMirroredName(CurveName);
543   Объявляет — const bool bEnabled = !MirroredName.IsNone() && CurveNames.Contains(MirroredName);
545   Вызывает UpdateOrAddMirrorRow(CurveName, MirroredName, EMirrorRowType::Curve, bEnabled)
552 Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("FindReplaceMirroredNamesOperation_DisabledEntriesMissingFromSkeleton", "Disabling skeleton based entries missing from the associated skeleton ..."))
553 Если (bShouldDisableStale)
556   Объявляет — constexpr int CategoriesToCheck = (CategoryStates.Num() - 1);
558   Цикл — for (int CategoryIndex = 0; CategoryIndex < CategoriesToCheck; ++CategoryIndex)
560     Объявляет — FCategoryState& State = CategoryStates[CategoryIndex];
563     Объявляет — TSet<FName> StaleEntryNames = State.ExistingEntryNames.Difference(State.ProcessedEntryNames);
565     Перебор — for (const FName& EntryName : StaleEntryNames)
568       Если (State.DuplicateEntryNames.Contains(EntryName))
570         Переходит к следующей итерации — continue;
574       Объявляет — const FName* StaleRowName = State.EntryNameToRowName.Find(EntryName);
575       Если (!StaleRowName)
577         Переходит к следующей итерации — continue;
581       Объявляет — FMirrorTableRow* StaleMirrorRow = FindRow<FMirrorTableRow>(*StaleRowName, TEXT("UMirrorDataTable::ApplyFindReplaceExpressions"), false);
582       Если (!StaleMirrorRow)
584         Переходит к следующей итерации — continue;
588       Если (StaleMirrorRow->bEnabled)
590         Вызывает TryToModify()
592         Записывает в StaleMirrorRow->bEnabled значение false
594         Операция — ++NumStaleRows
596         Вызывает UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Disabled stale row '%ls'.", *GetName(), *StaleRowName->ToString())
603 Цикл — for (int CategoryIndex = 0; CategoryIndex < CategoryStates.Num(); ++CategoryIndex)
605   Обновляет NumDuplicateRows операцией += с CategoryStates[CategoryIndex].DuplicateEntryNames.Num()
609 Объявляет — const bool bIsFullyRefreshed = bShouldUpdateExisting && bShouldAddMissing && bShouldDisableStale;
610 Объявляет — const bool bAreAnyWarningsPresent = NumDuplicateRows > 0;
611 Если (bIsFullyRefreshed && !bAreAnyWarningsPresent)
613   Записывает в SkeletonHierarchyGuid значение Skeleton->GetGuid()
614   Записывает в SkeletonVirtualBonesHierarchyGuid значение Skeleton->GetVirtualBoneGuid()
618 Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("FindReplaceMirroredNamesOperation_UpdatingRuntimeData", "Updating runtime mirror maps..."))
619 Если (bChangedTable)
621   Вызывает OnDataTableChanged().Broadcast()
626   Вызывает FDataTableEditorUtils::BroadcastPostChange(this, FDataTableEditorUtils::EDataTableChangeInfo::RowList)
630 Если (Options.bShowNotification)
632   Объявляет — const bool bFailure = bAreAnyWarningsPresent;
633   Объявляет — const FText FormatFailure = LOCTEXT("MirrorReimportSummary_Failure", "Update complete with warnings. See log for Details. Skipped auto-update for {3} duplicate entries. Added {0} entries, updated {1} entries, disabled {2} stale entries.");
634   Объявляет — const FText FormatSuccess = LOCTEXT("MirrorReimportSummary_Success", "Update complete. See log for details. Added {0} entries, updated {1} entries, disabled {2} stale entries.");
635   Объявляет — const FText Message = FText::Format( bFailure ? FormatFailure : FormatSuccess, NumAddedRows, NumUpdatedRows, NumStaleRows, NumDuplicateRows );
643   Объявляет — FNotificationInfo Info(Message);
644   Записывает в Info.bFireAndForget значение true
645   Записывает в Info.ExpireDuration значение 7.0f
646   Записывает в Info.bUseSuccessFailIcons значение true
648   Если (TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info))
650     Вызывает Notification->SetCompletionState(bFailure ? SNotificationItem::CS_Fail: SNotificationItem::CS_Success)
```

<a id="sym-1316119"></a>

## UMirrorDataTable::UpdateFromFindReplaceExpressions::__anon103514e40102

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 349 · function

```
UMirrorDataTable::UpdateFromFindReplaceExpressions::__anon103514e40102()
```

Лямбда AST · строки 349–359

```
348 Захват лямбды — [this, &bModified, &bChangedTable]
351 Если (!bModified)
353   Вызывает Modify()
354   Записывает в bModified значение true
358 Записывает в bChangedTable значение true
```

<a id="sym-1316120"></a>

## UMirrorDataTable::UpdateFromFindReplaceExpressions::__anon103514e40202

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 363 · function

```
FMirrorTableRow * UMirrorDataTable::UpdateFromFindReplaceExpressions::__anon103514e40202(const FName& EntryName, const EMirrorRowType::Type RowType, const bool bAllowAdd)
```

Лямбда AST · строки 363–403

```
362 Захват лямбды — [this, &TryToModify, &CategoryStates, &NumAddedRows]
364 Объявляет — FCategoryState& State = CategoryStates[RowType];
367 Если (const FName* ExistingRowName = State.EntryNameToRowName.Find(EntryName))
369   Возвращает FindRow<FMirrorTableRow>(*ExistingRowName, TEXT("UMirrorDataTable::FindOrAddMirrorRow"), false)
373 Если (!bAllowAdd || !RowStruct)
375   Возвращает nullptr
379 Объявляет — const FName NewRowName = MakeUniqueMirrorRowName(EntryName, RowType);
383 Вызывает TryToModify()
386 Объявляет — uint8* RowData = (uint8*)FMemory::Malloc(RowStruct->GetStructureSize());
387 Вызывает RowStruct->InitializeStruct(RowData)
391 Вызывает AddRowInternal(NewRowName, RowData)
393 Операция — ++NumAddedRows
395 Вызывает UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Added new row '%ls'", *GetName(), *NewRowName.ToString())
399 Вызывает State.ExistingEntryNames.Add(EntryName)
400 Вызывает State.EntryNameToRowName.Add(EntryName, NewRowName)
402 Возвращает FindRow<FMirrorTableRow>(NewRowName, TEXT("UMirrorDataTable::FindOrAddMirrorRow"), false)
```

<a id="sym-1316121"></a>

## UMirrorDataTable::UpdateFromFindReplaceExpressions::__anon103514e40302

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 408 · function

```
UMirrorDataTable::UpdateFromFindReplaceExpressions::__anon103514e40302(const FName& EntryName, const FName& MirroredName, EMirrorRowType::Type RowType, bool bEnabled)
```

Лямбда AST · строки 408–463

```
406 Захват лямбды — [this, &TryToModify, &CategoryStates, &FindOrAddMirrorRow, &NumUpdatedRows, bShouldUpdateExisting, bShouldAddMissing]
409 Объявляет — FCategoryState& State = CategoryStates[RowType];
412 Если (State.DuplicateEntryNames.Contains(EntryName))
414   Вызывает UE_LOGF(LogAnimation, Warning, "MirrorDataTable '%ls': Ambiguous table state. Skipping auto-update of entry '%ls' due to it having duplicates.", *GetName(), *EntryName.ToString())
415   Завершает вызов без значения
419 Вызывает State.ProcessedEntryNames.Add(EntryName)
421 Объявляет — const bool bHasExistingEntry = State.ExistingEntryNames.Contains(EntryName);
423 Объявляет — FMirrorTableRow* MirrorRow = nullptr;
425 Если (bHasExistingEntry)
428   Объявляет — FName ExistingRowName = State.EntryNameToRowName.FindRef(EntryName);
429   Записывает в MirrorRow значение FindRow<FMirrorTableRow>(ExistingRowName, TEXT("UMirrorDataTable::UpdateOrAddMirrorRow"), false)
433   Если (MirrorRow && bShouldUpdateExisting)
435     Вызывает TryToModify()
437     Объявляет — const FMirrorTableRow UpdatedRow = { EntryName, MirroredName, RowType, bEnabled };
438     Объявляет — const bool bHasAnythingChanged = UpdatedRow != *MirrorRow;
440     Записывает в *MirrorRow значение UpdatedRow
442     Если (bHasAnythingChanged)
444       Операция — ++NumUpdatedRows
447     Вызывает UE_LOGF(LogAnimation, Log, "MirrorDataTable '%ls': Updated data for row '%ls'.", *GetName(), *ExistingRowName.ToString())
450 Иначе
452   Записывает в MirrorRow значение FindOrAddMirrorRow(EntryName, RowType, bShouldAddMissing)
453   Если (MirrorRow)
457     Записывает в MirrorRow->Name значение EntryName
458     Записывает в MirrorRow->MirroredName значение MirroredName
459     Записывает в MirrorRow->MirrorEntryType значение RowType
460     Записывает в MirrorRow->bEnabled значение bEnabled
```

<a id="sym-1316122"></a>

## UMirrorDataTable::UpdateFromFindReplaceExpressions::__anon103514e40402

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 470 · function

```
FName UMirrorDataTable::UpdateFromFindReplaceExpressions::__anon103514e40402(const FName& InName)
```

Лямбда AST · строки 470–486

```
469 Захват лямбды — [&AnimationSettings, this]
471 Объявляет — FName MirroredName = FindReplace(InName);
473 Если (MirroredName.IsNone())
475   Если (AnimationSettings && AnimationSettings->bOnMirrorPairFindReplaceFailedMapToSelf)
477     Записывает в MirroredName значение InName
478     Вызывает UE_LOGF(LogAnimation, Warning, "MirrorDataTable '%ls': No mirror entry found for '%ls', falling back to self.", *GetName(), *InName.ToString())
480   Иначе
482     Вызывает UE_LOGF(LogAnimation, Warning, "MirrorDataTable '%ls': No mirror entry found for '%ls'.", *GetName(), *InName.ToString())
485 Возвращает MirroredName
```

<a id="sym-1316123"></a>

## UMirrorDataTable::GetSkeletonSyncStatus

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 655 · function

```
UMirrorDataTable::ESyncStatus UMirrorDataTable::GetSkeletonSyncStatus() const
```

AST · строки 655–670

```
657 Если (!Skeleton)
659   Возвращает ESyncStatus::Unknown
662 Если (!SkeletonHierarchyGuid.IsValid())
664   Возвращает ESyncStatus::Unknown
667 Объявляет — const bool bIsUpToDate = Skeleton->GetGuid() == SkeletonHierarchyGuid && Skeleton->GetVirtualBoneGuid() == SkeletonVirtualBonesHierarchyGuid;
669 Возвращает bIsUpToDate ? ESyncStatus::UpToDate : ESyncStatus::Stale
```

<a id="sym-1316124"></a>

## UMirrorDataTable::InvalidateCachedSkeletonData

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 672 · function

```
void UMirrorDataTable::InvalidateCachedSkeletonData()
```

AST · строки 672–679

```
675 Объявляет — static constexpr FGuid StaleGuid(MAX_uint32, MAX_uint32, MAX_uint32, MAX_uint32);
677 Записывает в SkeletonHierarchyGuid значение StaleGuid
678 Записывает в SkeletonVirtualBonesHierarchyGuid значение StaleGuid
```

<a id="sym-1316125"></a>

## UMirrorDataTable::FillCompactPoseMirrorBones

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 683 · function

```
void UMirrorDataTable::FillCompactPoseMirrorBones(const FBoneContainer & BoneContainer,const TCustomBoneIndexArray<FSkeletonPoseBoneIndex,FSkeletonPoseBoneIndex> & MirrorBoneIndexes,TCustomBoneIndexArray<FCompactPoseBoneIndex,FCompactPoseBoneIndex> & OutCompactPoseMirrorBones)
```

AST · строки 683–707

```
685 Объявляет — const int32 NumReqBones = BoneContainer.GetCompactPoseNumBones();
686 Вызывает OutCompactPoseMirrorBones.Reset(NumReqBones)
688 Если (MirrorBoneIndexes.Num() > 0)
690   Цикл — for (int32 CompactBoneIndex = 0; CompactBoneIndex < NumReqBones; ++CompactBoneIndex)
692     Объявляет — FSkeletonPoseBoneIndex SkeletonPoseBoneIndex = BoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(FCompactPoseBoneIndex(CompactBoneIndex));
695     Объявляет — const FSkeletonPoseBoneIndex MirrorIndex = MirrorBoneIndexes.IsValidIndex(SkeletonPoseBoneIndex.GetInt()) ? MirrorBoneIndexes[SkeletonPoseBoneIndex] : FSkeletonPoseBoneIndex(INDEX_NONE);
697     Вызывает OutCompactPoseMirrorBones.Add(BoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(MirrorIndex))
700 Иначе
702   Цикл — for (int32 CompactBoneIndex = 0; CompactBoneIndex < NumReqBones; ++CompactBoneIndex)
704     Вызывает OutCompactPoseMirrorBones.Add(FCompactPoseBoneIndex(INDEX_NONE))
```

<a id="sym-1316126"></a>

## UMirrorDataTable::FillMirrorBoneIndexes

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 709 · function

```
void UMirrorDataTable::FillMirrorBoneIndexes(const USkeleton * InSkeleton,TCustomBoneIndexArray<FSkeletonPoseBoneIndex,FSkeletonPoseBoneIndex> & OutMirrorBoneIndexes) const
```

AST · строки 709–751

```
711 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = InSkeleton->GetReferenceSkeleton();
714 Вызывает OutMirrorBoneIndexes.SetNumUninitialized(ReferenceSkeleton.GetNum())
715 Вызывает FMemory::Memset(OutMirrorBoneIndexes.GetData(), INDEX_NONE, OutMirrorBoneIndexes.Num() * OutMirrorBoneIndexes.GetTypeSize())
717 Объявляет — TMap<FName, FName> NameToMirrorNameBoneMap;
718 Вызывает ForeachRow<FMirrorTableRow>(TEXT("UMirrorDataTable::FillMirrorBoneIndexes"), [&NameToMirrorNameBoneMap](const FName& Key, const FMirrorTableRow& Value) mutable { if (Value.MirrorEntryType == EMirrorRowType::Bone && Value.bEnabled) { NameToMirrorNameBoneMap.Add(Value.Name, Value.MirroredName); } } )
727 Если (MirrorAxis != EAxis::None)
729   Цикл — for (int32 BoneIndex = 0; BoneIndex < OutMirrorBoneIndexes.Num(); ++BoneIndex)
731     Если (!OutMirrorBoneIndexes[BoneIndex].IsValid())
734       Объявляет — FName SourceBoneName = ReferenceSkeleton.GetBoneName(BoneIndex);
735       Объявляет — int32 MirrorBoneIndex = INDEX_NONE;
737       Объявляет — FName* MirroredBoneName = NameToMirrorNameBoneMap.Find(SourceBoneName);
738       Если (!SourceBoneName.IsNone() && MirroredBoneName)
740         Записывает в MirrorBoneIndex значение ReferenceSkeleton.FindBoneIndex(*MirroredBoneName)
743       Записывает в OutMirrorBoneIndexes[BoneIndex] значение FSkeletonPoseBoneIndex(MirrorBoneIndex)
744       Если (MirrorBoneIndex != INDEX_NONE)
746         Записывает в OutMirrorBoneIndexes[MirrorBoneIndex] значение FSkeletonPoseBoneIndex(BoneIndex)
```

<a id="sym-1316127"></a>

## UMirrorDataTable::FillMirrorBoneIndexes::__anon103514e40502

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 719 · function

```
UMirrorDataTable::FillMirrorBoneIndexes::__anon103514e40502(const FName& Key, const FMirrorTableRow& Value)
```

Лямбда AST · строки 719–724

```
718 Захват лямбды — [&NameToMirrorNameBoneMap]
720 Если (Value.MirrorEntryType == EMirrorRowType::Bone && Value.bEnabled)
722   Вызывает NameToMirrorNameBoneMap.Add(Value.Name, Value.MirroredName)
```

<a id="sym-1316128"></a>

## UMirrorDataTable::FillCompactPoseAndComponentRefRotations

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 753 · function

```
void UMirrorDataTable::FillCompactPoseAndComponentRefRotations(const FBoneContainer & BoneContainer,TCustomBoneIndexArray<FCompactPoseBoneIndex,FCompactPoseBoneIndex> & OutCompactPoseMirrorBones,TCustomBoneIndexArray<FQuat,FCompactPoseBoneIndex> & OutComponentSpaceRefRotations) const
```

AST · строки 753–775

```
758 Объявляет — TCustomBoneIndexArray<FSkeletonPoseBoneIndex, FSkeletonPoseBoneIndex> MirrorBoneIndexes;
759 Вызывает FillMirrorBoneIndexes(BoneContainer.GetSkeletonAsset(), MirrorBoneIndexes)
760 Вызывает FillCompactPoseMirrorBones(BoneContainer, MirrorBoneIndexes, OutCompactPoseMirrorBones)
762 Объявляет — const int32 NumBones = BoneContainer.GetCompactPoseNumBones();
763 Вызывает OutComponentSpaceRefRotations.SetNumUninitialized(NumBones)
764 Если (NumBones > 0 && BoneContainer.GetRefPoseArray().Num() > 0)
766   Записывает в OutComponentSpaceRefRotations[FCompactPoseBoneIndex(0)] значение BoneContainer.GetRefPoseTransform(FCompactPoseBoneIndex(0)).GetRotation()
769 Цикл — for (FCompactPoseBoneIndex BoneIndex(1); BoneIndex < NumBones; ++BoneIndex)
771   Объявляет — const FCompactPoseBoneIndex ParentBoneIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
772   Записывает в OutComponentSpaceRefRotations[BoneIndex] значение OutComponentSpaceRefRotations[ParentBoneIndex] * BoneContainer.GetRefPoseTransform(BoneIndex).GetRotation()
```

<a id="sym-1316129"></a>

## UMirrorDataTable::FillMirrorArrays

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 777 · function

```
void UMirrorDataTable::FillMirrorArrays()
```

AST · строки 777–827

```
779 Вызывает DisabledEntries.Empty()
780 Вызывает SyncToMirrorSyncMap.Empty()
781 Вызывает AnimNotifyToMirrorAnimNotifyMap.Empty()
782 Вызывает CurveToMirrorCurveMap.Empty()
784 Если (!Skeleton)
786   Вызывает BoneToMirrorBoneIndex.Empty()
787   Завершает вызов без значения
790 Вызывает FillMirrorBoneIndexes(Skeleton, BoneToMirrorBoneIndex)
792 Вызывает ForeachRow<FMirrorTableRow>(TEXT("UMirrorDataTable::FillMirrorArrays"), [this](const FName& Key, const FMirrorTableRow& Value) mutable { if (!Value.bEnabled) { DisabledEntries.Add(Value.MirroredName); return; } switch (Value.MirrorEntryType) { case EMirrorRowType::Curve: { // curves swap, so only one entry should exist. For instance, if the table has (Left, Right) and (Right, Left) only add one item const FName* TestMirroredMatch = CurveToMirrorCurveMap.Find(Value.MirroredName); if (TestMirroredMatch == nullptr || *TestMirroredMatch != Value.Name) { CurveToMirrorCurveMap.Add(Value.Name, Value.MirroredName); } break; } case EMirrorRowType::SyncMarker: { SyncToMirrorSyncMap.Add(Value.Name, Value.MirroredName); break; } case EMirrorRowType::AnimationNotify: { AnimNotifyToMirrorAnimNotifyMap.Add(Value.Name, Value.MirroredName); break; } default: break; } } )
```

<a id="sym-1316130"></a>

## UMirrorDataTable::FillMirrorArrays::__anon103514e40602

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 793 · function

```
UMirrorDataTable::FillMirrorArrays::__anon103514e40602(const FName& Key, const FMirrorTableRow& Value)
```

Лямбда AST · строки 793–825

```
792 Захват лямбды — [this]
794 Если (!Value.bEnabled)
796   Вызывает DisabledEntries.Add(Value.MirroredName)
797   Завершает вызов без значения
800 Выбор ветви — switch (Value.MirrorEntryType)
802   Ветка EMirrorRowType::Curve
805     Объявляет — const FName* TestMirroredMatch = CurveToMirrorCurveMap.Find(Value.MirroredName);
806     Если (TestMirroredMatch == nullptr || *TestMirroredMatch != Value.Name)
808       Вызывает CurveToMirrorCurveMap.Add(Value.Name, Value.MirroredName)
810     Выходит из ближайшего цикла или switch — break;
812   Ветка EMirrorRowType::SyncMarker
814     Вызывает SyncToMirrorSyncMap.Add(Value.Name, Value.MirroredName)
815     Выходит из ближайшего цикла или switch — break;
817   Ветка EMirrorRowType::AnimationNotify
819     Вызывает AnimNotifyToMirrorAnimNotifyMap.Add(Value.Name, Value.MirroredName)
820     Выходит из ближайшего цикла или switch — break;
822   Ветка default
823     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1316131"></a>

## UMirrorDataTable::InitCategoryEntryStates

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 829 · function

```
void UMirrorDataTable::InitCategoryEntryStates(TStaticArray<FCategoryState,5> & OutStates) const
```

AST с фрагментами · строки 829–853

```
831 Объявляет — static FString CategoryNames[] = { "Bone", "AnimationNotify", "Curve", "SyncMarker", "Custom" };
833 Вызывает ForeachRow<FMirrorTableRow>(TEXT("UMirrorDataTable::BuildCategoryEntryState"), [&OutStates](const FName& RowName, const FMirrorTableRow& Value) { const int32 CategoryIndex = Value.MirrorEntryType; check(CategoryIndex >= 0 && CategoryIndex < OutStates.Num()) FCategoryState & State = OutStates[CategoryIndex]; // We can assume that bones, notifies, sync markers, and curves are uniquely named. // However, if any matching row name (of the same type) was manually added this can lead to duplicates, in this we just skip updating them and inform user. if (const FName* ExistingRowName = State.EntryNameToRowName.Find(Value.Name)) { UE_LOGF(LogAnimation, Warning, "Duplicate mirror table entry `%ls` found in category `%ls`. Existing row `%ls`, duplicate row `%ls`.", *Value.Name.ToString(), *CategoryNames[CategoryIndex], *ExistingRowName->ToString(), *RowName.ToString()) State.DuplicateEntryNames.Add(Value.Name); return; } State.ExistingEntryNames.Add(Value.Name); State.EntryNameToRowName.Add(Value.Name, RowName); } )
```

<a id="sym-1316132"></a>

## UMirrorDataTable::InitCategoryEntryStates::__anon103514e40702

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 834 · function

```
UMirrorDataTable::InitCategoryEntryStates::__anon103514e40702(const FName& RowName, const FMirrorTableRow& Value)
```

Лямбда AST с фрагментами · строки 834–851

```
833 Захват лямбды — [&OutStates]
835 Объявляет — const int32 CategoryIndex = Value.MirrorEntryType;
836 Вызывает check(CategoryIndex >= 0 && CategoryIndex < OutStates.Num())
838 Объявляет — FCategoryState & State = OutStates[CategoryIndex];
842 Если (const FName* ExistingRowName = State.EntryNameToRowName.Find(Value.Name))
844   Вызывает UE_LOGF(LogAnimation, Warning, "Duplicate mirror table entry `%ls` found in category `%ls`. Existing row `%ls`, duplicate row `%ls`.", *Value.Name.ToString(), *CategoryNames[CategoryIndex], *ExistingRowName->ToString(), *RowName.ToString()) State.DuplicateEntryNames.Add(Value.Name)
846   Завершает вызов без значения
849 Вызывает State.ExistingEntryNames.Add(Value.Name)
850 Вызывает State.EntryNameToRowName.Add(Value.Name, RowName)
```

<a id="sym-1316133"></a>

## UMirrorDataTable::MakeUniqueMirrorRowName

Source/Runtime/Engine/Private/Animation/MirrorDataTable.cpp, строка 855 · function

```
FName UMirrorDataTable::MakeUniqueMirrorRowName(const FName EntryName,const EMirrorRowType::Type RowType) const
```

AST · строки 855–875

```
857 Объявляет — static const FString CategorySuffix[] = { TEXT(":Bone"), TEXT(":Notify"), TEXT(":Curve"), TEXT(":SyncMarker"), TEXT(":Custom") };
859 Объявляет — FName CandidateRowName = EntryName;
860 Объявляет — uint32 RenamedAttempts = 0;
862 Цикл с условием — while (FindRow<FMirrorTableRow>(CandidateRowName, TEXT("UMirrorDataTable::MakeUniqueMirrorRowName"), false))
864   Объявляет — FString RowString = EntryName.ToString() + CategorySuffix[RowType];
865   Если (RenamedAttempts > 0)
867     Вызывает RowString.Appendf(TEXT("%u"), RenamedAttempts)
870   Записывает в CandidateRowName значение FName(*RowString)
871   Операция — ++RenamedAttempts
874 Возвращает CandidateRowName
```

<a id="sym-1316134"></a>

## IMPLEMENT_ANIMGRAPH_MESSAGE

Source/Runtime/Engine/Private/Animation/MirrorSyncScope.cpp, строка 7 · prototype

```
IMPLEMENT_ANIMGRAPH_MESSAGE(UE::Anim::FMirrorSyncScope)
```

[Одноимённые определения макроса](macros.md#macro-628)

<a id="sym-1316135"></a>

## UE::Anim::IsMirrorSyncIdentical

Source/Runtime/Engine/Private/Animation/MirrorSyncScope.cpp, строка 13 · function

```
bool UE::Anim::IsMirrorSyncIdentical(const UMirrorDataTable * MirrorTableA,const UMirrorDataTable * MirrorTableB)
```

AST · строки 13–32

```
15 Если (MirrorTableA == MirrorTableB)
17   Возвращает true
19 Если (MirrorTableA->SyncToMirrorSyncMap.Num() == MirrorTableB->SyncToMirrorSyncMap.Num())
21   Перебор — for (auto& Elem : MirrorTableA->SyncToMirrorSyncMap)
23     Объявляет — const FName* BValue = MirrorTableB->SyncToMirrorSyncMap.Find(Elem.Key);
24     Если ( BValue == nullptr || *BValue != Elem.Value)
26       Возвращает false
29   Возвращает true
31 Возвращает false
```

<a id="sym-1316136"></a>

## UE::Anim::FMirrorSyncScope::FMirrorSyncScope

Source/Runtime/Engine/Private/Animation/MirrorSyncScope.cpp, строка 34 · function

```
UE::Anim::FMirrorSyncScope::FMirrorSyncScope(const FAnimationBaseContext & InContext,const UMirrorDataTable * InMirrorDataTable)
```

AST · строки 34–68

```
35 Инициализирует — : MirrorDataTable(InMirrorDataTable)
37 Объявляет — bool bClearMirrorSync = false;
38 Если (FMirrorSyncScope* ParentMirrorScope = InContext.GetMessage<FMirrorSyncScope>())
42   Записывает в MirrorScopeDepth значение ParentMirrorScope->GetMirrorScopeDepth() + 1
43   Записывает в OuterScopeMirrorDataTable значение ParentMirrorScope->MirrorDataTable
44   Если (MirrorScopeDepth % 2 == 0)
46     Записывает в bClearMirrorSync значение IsMirrorSyncIdentical(ParentMirrorScope->MirrorDataTable, MirrorDataTable)
50 Если (InContext.SharedContext)
52   Объявляет — TWeakPtr<FAnimSyncGroupScope> SyncScope;
53   Вызывает InContext.SharedContext->MessageStack.TopMessageWeakPtr<FAnimSyncGroupScope>([&SyncScope](TWeakPtr<FAnimSyncGroupScope>& InMessage) { SyncScope = InMessage; })
57   Записывает в AnimSyncGroupScope значение SyncScope
60 Если (TSharedPtr<FAnimSyncGroupScope> PinnedSyncGroupScope = AnimSyncGroupScope.Pin())
62   Если (bClearMirrorSync)
64     Записывает в MirrorDataTable значение nullptr
66   Вызывает PinnedSyncGroupScope.Get()->SetMirror(MirrorDataTable)
```

<a id="sym-1316137"></a>

## UE::Anim::FMirrorSyncScope::FMirrorSyncScope::__anon8b9138590102

Source/Runtime/Engine/Private/Animation/MirrorSyncScope.cpp, строка 54 · function

```
UE::Anim::FMirrorSyncScope::FMirrorSyncScope::__anon8b9138590102(TWeakPtr<FAnimSyncGroupScope>& InMessage)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [&SyncScope]
55 Записывает в SyncScope значение InMessage
```

<a id="sym-1316138"></a>

## UE::Anim::FMirrorSyncScope::~FMirrorSyncScope

Source/Runtime/Engine/Private/Animation/MirrorSyncScope.cpp, строка 70 · function

```
UE::Anim::FMirrorSyncScope::~FMirrorSyncScope()
```

AST · строки 70–76

```
72 Если (TSharedPtr<FAnimSyncGroupScope> PinnedSyncGroupScope = AnimSyncGroupScope.Pin())
74   Вызывает PinnedSyncGroupScope->SetMirror(OuterScopeMirrorDataTable)
```

<a id="sym-1316139"></a>

## UE::Anim::FMirrorSyncScope::GetMirrorScopeDepth

Source/Runtime/Engine/Private/Animation/MirrorSyncScope.cpp, строка 78 · function

```
int32 UE::Anim::FMirrorSyncScope::GetMirrorScopeDepth() const
```

AST · строки 78–81

```
80 Возвращает MirrorScopeDepth
```

<a id="sym-1316140"></a>

## UE::Anim::FMirrorSyncScope::MakeUniqueEventContextData

Source/Runtime/Engine/Private/Animation/MirrorSyncScope.cpp, строка 83 · function

```
TUniquePtr<const IAnimNotifyEventContextDataInterface> UE::Anim::FMirrorSyncScope::MakeUniqueEventContextData() const
```

AST · строки 83–86

```
85 Возвращает MakeUnique<FAnimNotifyMirrorContext>(MirrorDataTable)
```

<a id="sym-1316141"></a>

## __anon2f0c21990111::CubicCRSplineInterpSafe

Source/Runtime/Engine/Private/Animation/MotionTrajectoryTypes.cpp, строка 30 · function

```
U __anon2f0c21990111::CubicCRSplineInterpSafe(const U & P0,const U & P1,const U & P2,const U & P3,const float I,const float A=0.5f)
```

AST · строки 30–55

```
32 Объявляет — float D1;
33 Объявляет — float D2;
34 Объявляет — float D3;
36 Если (TIsFloatingPoint<U>::Value)
38   Записывает в D1 значение FMath::Abs(P1 - P0)
39   Записывает в D2 значение FMath::Abs(P2 - P1)
40   Записывает в D3 значение FMath::Abs(P3 - P2)
42 Иначе
44   Записывает в D1 значение static_cast<float>(FVector::Distance(P0, P1))
45   Записывает в D2 значение static_cast<float>(FVector::Distance(P2, P1))
46   Записывает в D3 значение static_cast<float>(FVector::Distance(P3, P2))
49 Объявляет — const float T0 = 0.f;
50 Объявляет — const float T1 = T0 + FMath::Pow(D1, A);
51 Объявляет — const float T2 = T1 + FMath::Pow(D2, A);
52 Объявляет — const float T3 = T2 + FMath::Pow(D3, A);
54 Возвращает FMath::CubicCRSplineInterpSafe(P0, P1, P2, P3, T0, T1, T2, T3, FMath::Lerp(T1, T2, I))
```

<a id="sym-1316142"></a>

## FTrajectorySample::IsZeroSample

Source/Runtime/Engine/Private/Animation/MotionTrajectoryTypes.cpp, строка 58 · function

```
bool FTrajectorySample::IsZeroSample() const
```

AST · строки 58–64

```
61 Возвращает LinearVelocity.IsNearlyZero() && Transform.GetTranslation().IsNearlyZero() && Transform.GetRotation().IsIdentity()
```

<a id="sym-1316143"></a>

## FTrajectorySample::Lerp

Source/Runtime/Engine/Private/Animation/MotionTrajectoryTypes.cpp, строка 68 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTrajectorySample FTrajectorySample::Lerp(const FTrajectorySample & Sample,float Alpha) const
```

AST · строки 68–77

```
70 Объявляет — FTrajectorySample Interp;
71 Записывает в Interp.AccumulatedSeconds значение FMath::Lerp(AccumulatedSeconds, Sample.AccumulatedSeconds, Alpha)
72 Записывает в Interp.LinearVelocity значение FMath::Lerp(LinearVelocity, Sample.LinearVelocity, Alpha)
74 Вызывает Interp.Transform.Blend(Transform, Sample.Transform, Alpha)
76 Возвращает Interp
```

<a id="sym-1316144"></a>

## FTrajectorySample::SmoothInterp

Source/Runtime/Engine/Private/Animation/MotionTrajectoryTypes.cpp, строка 79 · function

```
FTrajectorySample FTrajectorySample::SmoothInterp(const FTrajectorySample & PrevSample,const FTrajectorySample & Sample,const FTrajectorySample & NextSample,float Alpha) const
```

AST · строки 79–110

```
84 Объявляет — FTrajectorySample Interp;
85 Записывает в Interp.AccumulatedSeconds значение CubicCRSplineInterpSafe(PrevSample.AccumulatedSeconds, AccumulatedSeconds, Sample.AccumulatedSeconds, NextSample.AccumulatedSeconds, Alpha)
86 Записывает в Interp.LinearVelocity значение CubicCRSplineInterpSafe(PrevSample.LinearVelocity, LinearVelocity, Sample.LinearVelocity, NextSample.LinearVelocity, Alpha)
88 Вызывает Interp.Transform.SetLocation(CubicCRSplineInterpSafe( PrevSample.Transform.GetLocation(), Transform.GetLocation(), Sample.Transform.GetLocation(), NextSample.Transform.GetLocation(), Alpha))
94 Объявляет — FQuat Q0 = PrevSample.Transform.GetRotation().W >= 0.0f ? PrevSample.Transform.GetRotation() : -PrevSample.Transform.GetRotation();
96 Объявляет — FQuat Q1 = Transform.GetRotation().W >= 0.0f ? Transform.GetRotation() : -Transform.GetRotation();
98 Объявляет — FQuat Q2 = Sample.Transform.GetRotation().W >= 0.0f ? Sample.Transform.GetRotation() : -Sample.Transform.GetRotation();
100 Объявляет — FQuat Q3 = NextSample.Transform.GetRotation().W >= 0.0f ? NextSample.Transform.GetRotation() : -NextSample.Transform.GetRotation();
103 Объявляет — FQuat T0, T1;
104 Вызывает FQuat::CalcTangents(Q0, Q1, Q2, 0.0f, T0)
105 Вызывает FQuat::CalcTangents(Q1, Q2, Q3, 0.0f, T1)
107 Вызывает Interp.Transform.SetRotation(FQuat::Squad(Q1, T0, Q2, T1, Alpha))
109 Возвращает Interp
```

<a id="sym-1316145"></a>

## FTrajectorySample::PrependOffset

Source/Runtime/Engine/Private/Animation/MotionTrajectoryTypes.cpp, строка 112 · function

```
void FTrajectorySample::PrependOffset(const FTransform DeltaTransform,float DeltaSeconds)
```

AST · строки 112–117

```
114 Обновляет AccumulatedSeconds операцией += с DeltaSeconds
115 Обновляет Transform операцией *= с DeltaTransform
116 Записывает в LinearVelocity значение DeltaTransform.TransformVectorNoScale(LinearVelocity)
```

<a id="sym-1316146"></a>

## FTrajectorySample::TransformReferenceFrame

Source/Runtime/Engine/Private/Animation/MotionTrajectoryTypes.cpp, строка 119 · function

```
void FTrajectorySample::TransformReferenceFrame(const FTransform DeltaTransform)
```

AST · строки 119–123

```
121 Записывает в Transform значение DeltaTransform.Inverse() * Transform * DeltaTransform
122 Записывает в LinearVelocity значение DeltaTransform.TransformVectorNoScale(LinearVelocity)
```

<a id="sym-1316147"></a>

## UNodeMappingContainer::UNodeMappingContainer

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 9 · function

```
UNodeMappingContainer::UNodeMappingContainer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1316148"></a>

## UNodeMappingContainer::AddMapping

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 15 · function

```
void UNodeMappingContainer::AddMapping(const FName & InSourceNode,const FName & InTargetNode)
```

AST · строки 15–22

```
17 Если (SourceItems.Find(InSourceNode) && (InTargetNode == NAME_None || TargetItems.Find(InTargetNode)))
19   Объявляет — FName& TargetNode = SourceToTarget.Add(InSourceNode);
20   Записывает в TargetNode значение InTargetNode
```

<a id="sym-1316149"></a>

## UNodeMappingContainer::DeleteMapping

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 24 · function

```
void UNodeMappingContainer::DeleteMapping(const FName & InSourceNode)
```

Передаёт управление SourceToTarget.Remove с аргументами InSourceNode. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает SourceToTarget.Remove(InSourceNode)
```

<a id="sym-1316150"></a>

## UNodeMappingContainer::GetSourceAsset

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 29 · function

```
UObject * UNodeMappingContainer::GetSourceAsset()
```

AST · строки 29–37

```
31 Если (!SourceAsset.IsValid())
33   Вызывает SourceAsset.LoadSynchronous()
36 Возвращает SourceAsset.Get()
```

<a id="sym-1316151"></a>

## UNodeMappingContainer::GetTargetAsset

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 39 · function

```
UObject * UNodeMappingContainer::GetTargetAsset()
```

AST · строки 39–47

```
41 Если (!TargetAsset.IsValid())
43   Вызывает TargetAsset.LoadSynchronous()
46 Возвращает TargetAsset.Get()
```

<a id="sym-1316152"></a>

## UNodeMappingContainer::GetDisplayName

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 49 · function

```
FString UNodeMappingContainer::GetDisplayName() const
```

Возвращает результат SourceAsset.GetAssetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает SourceAsset.GetAssetName()
```

<a id="sym-1316153"></a>

## UNodeMappingContainer::SetAsset

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 54 · function

```
void UNodeMappingContainer::SetAsset(UObject * InAsset,TMap<FName,FNodeItem> & OutItems)
```

AST · строки 54–92

```
56 Если (InAsset)
58   Объявляет — const UBlueprint* BPAsset = Cast<UBlueprint>(InAsset);
59   Объявляет — INodeMappingProviderInterface* Interface = nullptr;
62   Если (BPAsset)
64     Объявляет — UObject* BPAssetCDO = BPAsset->GeneratedClass->GetDefaultObject();
65     Записывает в Interface значение Cast<INodeMappingProviderInterface>(BPAssetCDO)
67   Иначе
69     Записывает в Interface значение Cast<INodeMappingProviderInterface>(InAsset)
73   Если (Interface)
75     Объявляет — TArray<FName> Names;
76     Объявляет — TArray<FNodeItem> NodeItems;
79     Вызывает Interface->GetMappableNodeData(Names, NodeItems)
82     Если (ensure(Names.Num() == NodeItems.Num()))
84       Цикл — for (int32 Index = 0; Index < Names.Num(); ++Index)
86         Объявляет — FNodeItem& ItemValue = OutItems.Add(Names[Index]);
87         Записывает в ItemValue значение NodeItems[Index]
```

<a id="sym-1316154"></a>

## UNodeMappingContainer::RefreshDataFromAssets

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 94 · function

```
void UNodeMappingContainer::RefreshDataFromAssets()
```

AST · строки 94–98

```
96 Вызывает SetSourceAsset(GetSourceAsset())
97 Вызывает SetTargetAsset(GetTargetAsset())
```

<a id="sym-1316155"></a>

## UNodeMappingContainer::SetSourceAsset

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 100 · function

```
void UNodeMappingContainer::SetSourceAsset(UObject * InSourceAsset)
```

AST · строки 100–109

```
103 Записывает в SourceAsset значение InSourceAsset
104 Вызывает SetAsset(InSourceAsset, SourceItems)
108 Вызывает ValidateMapping()
```

<a id="sym-1316156"></a>

## UNodeMappingContainer::SetTargetAsset

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 111 · function

```
void UNodeMappingContainer::SetTargetAsset(UObject * InTargetAsset)
```

AST · строки 111–120

```
114 Записывает в TargetAsset значение InTargetAsset
115 Вызывает SetAsset(InTargetAsset, TargetItems)
119 Вызывает ValidateMapping()
```

<a id="sym-1316157"></a>

## UNodeMappingContainer::ValidateMapping

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 122 · function

```
void UNodeMappingContainer::ValidateMapping()
```

AST · строки 122–140

```
124 Объявляет — TArray<FName> ItemsToRemove;
126 Цикл — for (auto Iter = SourceToTarget.CreateIterator(); Iter; ++Iter)
129   Если (!SourceItems.Find(Iter.Key()) || !TargetItems.Find(Iter.Value()))
131     Вызывает ItemsToRemove.Add(Iter.Key())
136 Цикл — for (int32 Index = 0; Index < ItemsToRemove.Num(); ++Index)
138   Вызывает SourceToTarget.Remove(ItemsToRemove[Index])
```

<a id="sym-1316158"></a>

## UNodeMappingContainer::AddDefaultMapping

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 142 · function

```
void UNodeMappingContainer::AddDefaultMapping()
```

AST · строки 142–156

```
145 Цикл — for (auto Iter = SourceItems.CreateConstIterator(); Iter; ++Iter)
147   Объявляет — const FName& SourceName = Iter.Key();
150   Если (TargetItems.Contains(SourceName))
153     Вызывает AddMapping(SourceName, SourceName)
```

<a id="sym-1316159"></a>

## UNodeMappingContainer::GetTargetToSourceMappingTable

Source/Runtime/Engine/Private/Animation/NodeMappingContainer.cpp, строка 160 · function

```
void UNodeMappingContainer::GetTargetToSourceMappingTable(TMap<FName,FName> & OutMappingTable) const
```

AST · строки 160–169

```
162 Вызывает OutMappingTable.Reset()
163 Цикл — for (auto Iter = SourceToTarget.CreateConstIterator(); Iter; ++Iter)
166   Объявляет — FName& Value = OutMappingTable.FindOrAdd(Iter.Value());
167   Записывает в Value значение Iter.Key()
```

<a id="sym-1316160"></a>

## UNodeMappingProviderInterface::UNodeMappingProviderInterface

Source/Runtime/Engine/Private/Animation/NodeMappingProviderInterface.cpp, строка 7 · function

```
UNodeMappingProviderInterface::UNodeMappingProviderInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1316161"></a>

## FPoseDataContainer::Serialize

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 44 · function

```
bool FPoseDataContainer::Serialize(FArchive & Ar)
```

AST · строки 44–51

```
46 Ветка препроцессора — #if WITH_EDITORONLY_DATA
47   Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
50 Возвращает false
```

<a id="sym-1316162"></a>

## FPoseDataContainer::PostSerialize

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 53 · function

```
void FPoseDataContainer::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 53–68

```
55 Ветка препроцессора — #if WITH_EDITORONLY_DATA
56   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AnimationRemoveSmartNames)
58     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
63     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
67 Вызывает RebuildCurveIndexTable()
```

<a id="sym-1316163"></a>

## FPoseDataContainer::Reset

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 70 · function

```
void FPoseDataContainer::Reset()
```

AST · строки 70–79

```
73 Вызывает PoseFNames.Reset()
74 Вызывает SortedCurveIndices.Reset()
75 Вызывает Poses.Reset()
76 Вызывает Tracks.Reset()
77 Вызывает TrackBoneIndices.Reset()
78 Вызывает Curves.Reset()
```

<a id="sym-1316164"></a>

## FPoseDataContainer::GetPoseCurve

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 81 · function

```
void FPoseDataContainer::GetPoseCurve(const FPoseData * PoseData,FBlendedCurve & OutCurve) const
```

AST · строки 81–100

```
83 Если (PoseData)
85   Объявляет — const TArray<float>& CurveValues = PoseData->CurveData;
86   Вызывает checkSlow(CurveValues.Num() == Curves.Num())
88   Объявляет — auto GetNameFromIndex = [this](int32 InCurveIndex) { return Curves[SortedCurveIndices[InCurveIndex]].GetName(); };
93   Объявляет — auto GetValueFromIndex = [this, &CurveValues](int32 InCurveIndex) { return CurveValues[SortedCurveIndices[InCurveIndex]]; };
98   Вызывает UE::Anim::FCurveUtils::BuildSorted(OutCurve, CurveValues.Num(), GetNameFromIndex, GetValueFromIndex, OutCurve.GetFilter())
```

<a id="sym-1316165"></a>

## FPoseDataContainer::GetPoseCurve::__anon3ed8459e0102

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 89 · function

```
FPoseDataContainer::GetPoseCurve::__anon3ed8459e0102(int32 InCurveIndex)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this]
90 Возвращает Curves[SortedCurveIndices[InCurveIndex]].GetName()
```

<a id="sym-1316166"></a>

## FPoseDataContainer::GetPoseCurve::__anon3ed8459e0202

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 94 · function

```
FPoseDataContainer::GetPoseCurve::__anon3ed8459e0202(int32 InCurveIndex)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [this, &CurveValues]
95 Возвращает CurveValues[SortedCurveIndices[InCurveIndex]]
```

<a id="sym-1316167"></a>

## FPoseDataContainer::BlendPoseCurve

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 102 · function

```
void FPoseDataContainer::BlendPoseCurve(const FPoseData * PoseData,FBlendedCurve & InOutCurve,float Weight) const
```

AST · строки 102–121

```
104 Если (PoseData)
106   Объявляет — const TArray<float>& CurveValues = PoseData->CurveData;
107   Вызывает checkSlow(CurveValues.Num() == Curves.Num())
109   Объявляет — FBlendedCurve Curve;
110   Вызывает Curve.SetFilter(InOutCurve.GetFilter())
112   Вызывает GetPoseCurve(PoseData, Curve)
114   Вызывает UE::Anim::FNamedValueArrayUtils::Union(InOutCurve, Curve, [Weight](UE::Anim::FCurveElement& InOutElement, const UE::Anim::FCurveElement& InElement, UE::Anim::ENamedValueUnionFlags InFlags) { InOutElement.Value = InElement.Value * Weight + InOutElement.Value; InOutElement.Flags |= InElement.Flags; })
```

<a id="sym-1316168"></a>

## FPoseDataContainer::BlendPoseCurve::__anon3ed8459e0302

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 116 · function

```
FPoseDataContainer::BlendPoseCurve::__anon3ed8459e0302(UE::Anim::FCurveElement& InOutElement, const UE::Anim::FCurveElement& InElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 116–119

```
115 Захват лямбды — [Weight]
117 Записывает в InOutElement.Value значение InElement.Value * Weight + InOutElement.Value
118 Обновляет InOutElement.Flags операцией |= с InElement.Flags
```

<a id="sym-1316169"></a>

## FPoseDataContainer::BlendPoseCurve

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 123 · function

```
void FPoseDataContainer::BlendPoseCurve(const FPoseData * PoseData,FPoseAssetExtractionContext * InOutContext,float Weight) const
```

AST · строки 123–137

```
125 Если (PoseData)
127   Объявляет — const TArray<float>& CurveValues = PoseData->CurveData;
128   Вызывает checkSlow(CurveValues.Num() == Curves.Num())
130   Объявляет — FBlendedCurve Curve;
131   Вызывает Curve.SetFilter(InOutContext->GetCurveFilter())
133   Вызывает GetPoseCurve(PoseData, Curve)
135   Вызывает InOutContext->BlendPoseCurve(Curve, Weight)
```

<a id="sym-1316170"></a>

## FPoseDataContainer::FindPoseData

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 139 · function

```
FPoseData * FPoseDataContainer::FindPoseData(FName PoseName)
```

AST · строки 139–148

```
141 Объявляет — int32 PoseIndex = PoseFNames.Find(PoseName);
142 Если (PoseIndex != INDEX_NONE)
144   Возвращает &Poses[PoseIndex]
147 Возвращает nullptr
```

<a id="sym-1316171"></a>

## FPoseDataContainer::FindOrAddPoseData

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 150 · function

```
FPoseData * FPoseDataContainer::FindOrAddPoseData(FName PoseName)
```

AST · строки 150–160

```
152 Объявляет — int32 PoseIndex = PoseFNames.Find(PoseName);
153 Если (PoseIndex == INDEX_NONE)
155   Записывает в PoseIndex значение PoseFNames.Add(PoseName)
156   Вызывает verify(PoseIndex == Poses.AddZeroed(1))
159 Возвращает &Poses[PoseIndex]
```

<a id="sym-1316172"></a>

## FPoseDataContainer::GetDefaultTransform

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 162 · function

```
FTransform FPoseDataContainer::GetDefaultTransform(const FName & InTrackName,USkeleton * InSkeleton,const TArray<FTransform> & RefPose) const
```

AST · строки 162–171

```
164 Если (InSkeleton)
166   Объявляет — int32 SkeletonIndex = InSkeleton->GetReferenceSkeleton().FindBoneIndex(InTrackName);
167   Возвращает GetDefaultTransform(SkeletonIndex, RefPose)
170 Возвращает FTransform::Identity
```

<a id="sym-1316173"></a>

## FPoseDataContainer::GetDefaultTransform

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 173 · function

```
FTransform FPoseDataContainer::GetDefaultTransform(int32 SkeletonIndex,const TArray<FTransform> & RefPose) const
```

AST · строки 173–181

```
175 Если (RefPose.IsValidIndex(SkeletonIndex))
177   Возвращает RefPose[SkeletonIndex]
180 Возвращает FTransform::Identity
```

<a id="sym-1316174"></a>

## FPoseDataContainer::AddOrUpdatePose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 185 · function

```
void FPoseDataContainer::AddOrUpdatePose(const FName & InPoseName,const TArray<FTransform> & InLocalSpacePose,const TArray<float> & InCurveData)
```

AST · строки 185–198

```
188 Если (ensureAlways(InLocalSpacePose.Num() == Tracks.Num()) && ensureAlways(InCurveData.Num() == Curves.Num()))
191   Объявляет — FPoseData* PoseDataPtr = FindOrAddPoseData(InPoseName);
193   Записывает в PoseDataPtr->SourceLocalSpacePose значение InLocalSpacePose
194   Записывает в PoseDataPtr->SourceCurveData значение InCurveData
```

<a id="sym-1316175"></a>

## FPoseDataContainer::InsertTrack

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 200 · function

```
bool FPoseDataContainer::InsertTrack(const FName & InTrackName,USkeleton * InSkeleton,const TArray<FTransform> & RefPose)
```

AST · строки 200–234

```
202 Вызывает check(InSkeleton)
205 Если (Tracks.Contains(InTrackName) == false)
207   Объявляет — int32 SkeletonIndex = InSkeleton->GetReferenceSkeleton().FindBoneIndex(InTrackName);
208   Объявляет — int32 TrackIndex = INDEX_NONE;
209   Если (SkeletonIndex != INDEX_NONE)
211     Вызывает Tracks.Add(InTrackName)
212     Записывает в TrackIndex значение Tracks.Num() - 1
215     Объявляет — const FTransform DefaultPose = GetDefaultTransform(SkeletonIndex, RefPose);
217     Перебор — for (FPoseData& PoseData : Poses)
219       Вызывает ensureAlways(PoseData.SourceLocalSpacePose.Num() == TrackIndex)
221       Вызывает PoseData.SourceLocalSpacePose.Add(DefaultPose)
224       Вызывает ensureAlways(PoseData.SourceLocalSpacePose.Num() == Tracks.Num())
227     Возвращает true
230   Возвращает false
233 Возвращает false
```

<a id="sym-1316176"></a>

## FPoseDataContainer::FillUpSkeletonPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 236 · function

```
bool FPoseDataContainer::FillUpSkeletonPose(FPoseData * PoseData,const USkeleton * InSkeleton)
```

AST · строки 236–252

```
238 Если (PoseData)
240   Объявляет — int32 TrackIndex = 0;
241   Объявляет — const TArray<FTransform>& RefPose = InSkeleton->GetRefLocalPoses();
242   Перебор — for (const int32& SkeletonIndex : TrackBoneIndices)
244     Записывает в PoseData->SourceLocalSpacePose[TrackIndex] значение RefPose[SkeletonIndex]
245     Операция — ++TrackIndex
248   Возвращает true
251 Возвращает false
```

<a id="sym-1316177"></a>

## FPoseDataContainer::RenamePose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 254 · function

```
void FPoseDataContainer::RenamePose(FName OldPoseName,FName NewPoseName)
```

AST · строки 254–261

```
256 Объявляет — int32 PoseIndex = PoseFNames.Find(OldPoseName);
257 Если (PoseIndex != INDEX_NONE)
259   Записывает в PoseFNames[PoseIndex] значение NewPoseName
```

<a id="sym-1316178"></a>

## FPoseDataContainer::DeletePose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 263 · function

```
int32 FPoseDataContainer::DeletePose(FName PoseName)
```

AST · строки 263–274

```
265 Объявляет — int32 PoseIndex = PoseFNames.Find(PoseName);
266 Если (PoseIndex != INDEX_NONE)
268   Вызывает PoseFNames.RemoveAt(PoseIndex)
269   Вызывает Poses.RemoveAt(PoseIndex)
270   Возвращает PoseIndex
273 Возвращает INDEX_NONE
```

<a id="sym-1316179"></a>

## FPoseDataContainer::DeleteCurve

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 276 · function

```
bool FPoseDataContainer::DeleteCurve(FName CurveName)
```

AST · строки 276–296

```
278 Цикл — for (int32 CurveIndex = 0; CurveIndex < Curves.Num(); ++CurveIndex)
280   Если (Curves[CurveIndex].GetName() == CurveName)
282     Вызывает Curves.RemoveAt(CurveIndex)
285     Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
287       Вызывает Poses[PoseIndex].CurveData.RemoveAt(CurveIndex)
288       Вызывает Poses[PoseIndex].SourceCurveData.RemoveAt(CurveIndex)
291     Возвращает true
295 Возвращает false
```

<a id="sym-1316180"></a>

## FPoseDataContainer::RetrieveSourcePoseFromExistingPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 298 · function

```
void FPoseDataContainer::RetrieveSourcePoseFromExistingPose(bool bAdditive,int32 InBasePoseIndex,const TArray<FTransform> & InBasePose,const TArray<float> & InBaseCurve)
```

AST · строки 298–338

```
300 Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
302   Объявляет — FPoseData& PoseData = Poses[PoseIndex];
305   Если (bAdditive && PoseIndex != InBasePoseIndex)
307     Вызывает PoseData.SourceLocalSpacePose.Reset(InBasePose.Num())
308     Вызывает PoseData.SourceLocalSpacePose.AddUninitialized(InBasePose.Num())
310     Вызывает PoseData.SourceCurveData.Reset(InBaseCurve.Num())
311     Вызывает PoseData.SourceCurveData.AddUninitialized(InBaseCurve.Num())
314     Объявляет — TArray<FTransform> AdditivePose = PoseData.LocalSpacePose;
315     Объявляет — const ScalarRegister AdditiveWeight(1.f);
317     Вызывает check(AdditivePose.Num() == InBasePose.Num())
318     Цикл — for (int32 BoneIndex = 0; BoneIndex < AdditivePose.Num(); ++BoneIndex)
320       Записывает в PoseData.SourceLocalSpacePose[BoneIndex] значение InBasePose[BoneIndex]
321       Вызывает PoseData.SourceLocalSpacePose[BoneIndex].AccumulateWithAdditiveScale(AdditivePose[BoneIndex], AdditiveWeight)
324     Объявляет — int32 CurveNum = Curves.Num();
325     Вызывает checkSlow(CurveNum == PoseData.CurveData.Num())
326     Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveNum; ++CurveIndex)
328       Записывает в PoseData.SourceCurveData[CurveIndex] значение InBaseCurve[CurveIndex] + PoseData.CurveData[CurveIndex]
331   Иначе
334     Записывает в PoseData.SourceLocalSpacePose значение PoseData.LocalSpacePose
335     Записывает в PoseData.SourceCurveData значение PoseData.CurveData
```

<a id="sym-1316181"></a>

## FPoseDataContainer::ConvertToFullPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 341 · function

```
void FPoseDataContainer::ConvertToFullPose(USkeleton * InSkeleton,const TArray<FTransform> & RefPose)
```

AST · строки 341–369

```
343 Вызывает TrackPoseInfluenceIndices.Reset()
344 Вызывает TrackPoseInfluenceIndices.SetNum(Tracks.Num())
347 Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
349   Объявляет — FPoseData& Pose = Poses[PoseIndex];
350   Вызывает check(Pose.SourceLocalSpacePose.Num() == Tracks.Num())
351   Вызывает Pose.LocalSpacePose.Reset()
352   Если (InSkeleton)
354     Цикл — for (int32 TrackIndex = 0; TrackIndex < Tracks.Num(); ++TrackIndex)
357       Объявляет — FTransform DefaultTransform = GetDefaultTransform(Tracks[TrackIndex], InSkeleton, RefPose);
358       Если (!Pose.SourceLocalSpacePose[TrackIndex].Equals(DefaultTransform, UE_KINDA_SMALL_NUMBER))
360         Объявляет — int32 NewIndex = Pose.LocalSpacePose.Add(Pose.SourceLocalSpacePose[TrackIndex]);
361         Вызывает TrackPoseInfluenceIndices[TrackIndex].Influences.Emplace(FPoseAssetInfluence{PoseIndex, NewIndex})
367   Записывает в Pose.CurveData значение Pose.SourceCurveData
```

<a id="sym-1316182"></a>

## FPoseDataContainer::ConvertToAdditivePose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 371 · function

```
void FPoseDataContainer::ConvertToAdditivePose(const TArray<FTransform> & InBasePose,const TArray<float> & InBaseCurve)
```

AST · строки 371–407

```
373 Вызывает check(InBaseCurve.Num() == Curves.Num())
374 Объявляет — const FTransform AdditiveIdentity(FQuat::Identity, FVector::ZeroVector, FVector::ZeroVector);
376 Вызывает TrackPoseInfluenceIndices.Reset()
377 Вызывает TrackPoseInfluenceIndices.SetNum(Tracks.Num())
379 Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
381   Объявляет — FPoseData& PoseData = Poses[PoseIndex];
383   Вызывает PoseData.LocalSpacePose.Reset()
384   Вызывает PoseData.CurveData.Reset(PoseData.SourceCurveData.Num())
385   Вызывает PoseData.CurveData.AddUninitialized(PoseData.SourceCurveData.Num())
387   Вызывает check(PoseData.SourceLocalSpacePose.Num() == InBasePose.Num())
388   Цикл — for (int32 BoneIndex = 0; BoneIndex < InBasePose.Num(); ++BoneIndex)
391     Объявляет — FTransform NewTransform = PoseData.SourceLocalSpacePose[BoneIndex];
392     Вызывает FAnimationRuntime::ConvertTransformToAdditive(NewTransform, InBasePose[BoneIndex])
393     Если (!NewTransform.Equals(AdditiveIdentity))
395       Объявляет — const int32 Index = PoseData.LocalSpacePose.Add(NewTransform);
396       Вызывает TrackPoseInfluenceIndices[BoneIndex].Influences.Emplace(FPoseAssetInfluence{PoseIndex, Index})
400   Объявляет — int32 CurveNum = Curves.Num();
401   Вызывает checkSlow(CurveNum == PoseData.CurveData.Num())
402   Цикл — for (int32 CurveIndex = 0; CurveIndex < CurveNum; ++CurveIndex)
404     Записывает в PoseData.CurveData[CurveIndex] значение PoseData.SourceCurveData[CurveIndex] - InBaseCurve[CurveIndex]
```

<a id="sym-1316183"></a>

## FPoseDataContainer::RebuildCurveIndexTable

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 410 · function

```
void FPoseDataContainer::RebuildCurveIndexTable()
```

AST · строки 410–423

```
413 Вызывает SortedCurveIndices.SetNumUninitialized(Curves.Num())
414 Цикл — for(int32 NameIndex = 0; NameIndex < SortedCurveIndices.Num(); ++NameIndex)
416   Записывает в SortedCurveIndices[NameIndex] значение NameIndex
419 Вызывает SortedCurveIndices.Sort([&Curves = Curves](int32 LHS, int32 RHS) { return Curves[LHS].GetName().FastLess(Curves[RHS].GetName()); })
```

<a id="sym-1316184"></a>

## FPoseDataContainer::RebuildCurveIndexTable::__anon3ed8459e0402

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 420 · function

```
FPoseDataContainer::RebuildCurveIndexTable::__anon3ed8459e0402(int32 LHS, int32 RHS)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — [&Curves = Curves]
421 Возвращает Curves[LHS].GetName().FastLess(Curves[RHS].GetName())
```

<a id="sym-1316185"></a>

## UPoseAsset::UPoseAsset

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 427 · function

```
UPoseAsset::UPoseAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 427–432

```
428 Инициализирует — : Super(ObjectInitializer) , bAdditivePose(false) , BasePoseIndex(-1)
431 Пустое тело функции.
```

<a id="sym-1316186"></a>

## FBoneIndices::FBoneIndices

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 442 · function

```
FBoneIndices::FBoneIndices(int32 InSkeletonBoneIndex,FCompactPoseBoneIndex InCompactBoneIndex)
```

AST · строки 442–445

```
443 Инициализирует — : SkeletonBoneIndex(InSkeletonBoneIndex) , CompactBoneIndex(InCompactBoneIndex)
445 Пустое тело функции.
```

<a id="sym-1316187"></a>

## UPoseAsset::GetBaseAnimationPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 456 · function

```
void UPoseAsset::GetBaseAnimationPose(struct FCompactPose & OutPose,FBlendedCurve & OutCurve) const
```

AST · строки 456–461

```
458 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
459 Объявляет — FAnimationPoseData OutPoseData(OutPose, OutCurve, TempAttributes);
460 Вызывает GetBaseAnimationPose(OutPoseData)
```

<a id="sym-1316188"></a>

## UPoseAsset::GetBaseAnimationPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 463 · function

```
void UPoseAsset::GetBaseAnimationPose(FAnimationPoseData & OutAnimationPoseData) const
```

AST · строки 463–511

```
465 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
466 Если (bAdditivePose && PoseContainer.Poses.IsValidIndex(BasePoseIndex))
468   Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
470   Объявляет — const FBoneContainer& RequiredBones = OutPose.GetBoneContainer();
471   Объявляет — USkeleton* MySkeleton = GetSkeleton();
473   Вызывает OutPose.ResetToRefPose()
476   Объявляет — FPoseAssetEvalData& EvalData = FPoseAssetEvalData::Get();
477   Объявляет — TArray<FBoneIndices>& BoneIndices = EvalData.BoneIndices;
478   Объявляет — const int32 TrackNum = PoseContainer.Tracks.Num();
479   Вызывает BoneIndices.SetNumUninitialized(TrackNum, EAllowShrinking::No)
481   Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(GetSkeleton(), RequiredBones.GetSkeletonAsset());
482   Цикл — for(int32 TrackIndex = 0; TrackIndex < TrackNum; ++TrackIndex)
484     Объявляет — const int32 SkeletonBoneIndex = SkeletonRemapping.IsValid() ? SkeletonRemapping.GetTargetSkeletonBoneIndex(PoseContainer.TrackBoneIndices[TrackIndex]) : PoseContainer.TrackBoneIndices[TrackIndex];
485     Объявляет — const FCompactPoseBoneIndex PoseBoneIndex = RequiredBones.GetCompactPoseIndexFromSkeletonIndex(SkeletonBoneIndex);
487     Записывает в BoneIndices[TrackIndex].SkeletonBoneIndex значение SkeletonBoneIndex
488     Записывает в BoneIndices[TrackIndex].CompactBoneIndex значение PoseBoneIndex
491   Объявляет — const TArray<FTransform>& PoseTransform = PoseContainer.Poses[BasePoseIndex].LocalSpacePose;
493   Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackNum; ++TrackIndex)
495     Объявляет — const FBoneIndices& LocalBoneIndices = BoneIndices[TrackIndex];
497     Если (LocalBoneIndices.CompactBoneIndex != INDEX_NONE)
499       Объявляет — FTransform& OutTransform = OutPose[LocalBoneIndices.CompactBoneIndex];
500       Записывает в OutTransform значение PoseTransform[TrackIndex]
501       Вызывает FAnimationRuntime::RetargetBoneTransform(MySkeleton, GetRetargetTransformsSourceName(), GetRetargetTransforms(), OutTransform, LocalBoneIndices.SkeletonBoneIndex, LocalBoneIndices.CompactBoneIndex, RequiredBones, false)
505   Вызывает PoseContainer.GetPoseCurve(&PoseContainer.Poses[BasePoseIndex], OutCurve)
507 Иначе
509   Вызывает OutPose.ResetToRefPose()
```

<a id="sym-1316189"></a>

## BlendFromIdentityAndAccumulateAdditively_Custom

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 517 · function

```
void BlendFromIdentityAndAccumulateAdditively_Custom(FTransform & FinalAtom,const FTransform & SourceAtom,float BlendWeight)
```

AST · строки 517–536

```
519 Объявляет — const FTransform AdditiveIdentity(FQuat::Identity, FVector::ZeroVector, FVector::ZeroVector);
521 Объявляет — FTransform Delta = SourceAtom;
523 Если (BlendWeight < (1.f - ZERO_ANIMWEIGHT_THRESH))
525   Вызывает Delta.Blend(AdditiveIdentity, Delta, BlendWeight)
528 Вызывает FinalAtom.SetRotation(Delta.GetRotation() * FinalAtom.GetRotation())
529 Вызывает FinalAtom.SetTranslation(FinalAtom.GetTranslation() + Delta.GetTranslation())
531 Вызывает FinalAtom.SetScale3D(FinalAtom.GetScale3D() + Delta.GetScale3D())
533 Вызывает FinalAtom.DiagnosticCheckNaN_All()
535 Вызывает FinalAtom.NormalizeRotation()
```

<a id="sym-1316190"></a>

## UPoseAsset::GetAnimationCurveOnly

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 538 · function

```
void UPoseAsset::GetAnimationCurveOnly(TArray<FName> & InCurveNames,TArray<float> & InCurveValues,TArray<FName> & OutCurveNames,TArray<float> & OutCurveValues) const
```

AST · строки 538–616

```
541 Если (ensure(InCurveNames.Num() == InCurveValues.Num()) && InCurveNames.Num() > 0)
543   Объявляет — USkeleton* MySkeleton = GetSkeleton();
544   Вызывает check(MySkeleton)
546   Объявляет — FPoseAssetEvalData& EvalData = FPoseAssetEvalData::Get();
547   Объявляет — const int32 NumPoses = PoseContainer.Poses.Num();
548   Объявляет — TArray<float>& PoseWeights = EvalData.PoseWeights;
549   Вызывает PoseWeights.Reset()
550   Вызывает PoseWeights.SetNumZeroed(NumPoses, EAllowShrinking::No)
552   Объявляет — TArray<int32>& WeightedPoseIndices = EvalData.PoseWeightedIndices;
553   Вызывает WeightedPoseIndices.Reset()
555   Объявляет — bool bNormalizeWeight = bAdditivePose == false;
556   Объявляет — float TotalWeight = 0.f;
558   Цикл — for (int32 CurveIndex = 0; CurveIndex < InCurveNames.Num(); ++CurveIndex)
560     Объявляет — int32 PoseIndex = PoseContainer.PoseFNames.Find(InCurveNames[CurveIndex]);
561     Если (ensure(PoseIndex != INDEX_NONE))
563       Объявляет — const FPoseData& PoseData = PoseContainer.Poses[PoseIndex];
564       Объявляет — const float Value = InCurveValues[CurveIndex];
568       Если ((!bAdditivePose || PoseIndex != BasePoseIndex) && FAnimationRuntime::HasWeight(Value))
570         Обновляет TotalWeight операцией += с Value
571         Записывает в PoseWeights[PoseIndex] значение Value
572         Вызывает WeightedPoseIndices.Add(PoseIndex)
577   Объявляет — const int32 TotalNumberOfValidPoses = WeightedPoseIndices.Num();
578   Если (TotalNumberOfValidPoses > 0)
581     Объявляет — FBlendedCurve BlendedCurve;
584     Если (bNormalizeWeight && TotalWeight > 1.f)
586       Перебор — for (const int32& WeightedPoseIndex : WeightedPoseIndices)
588         Объявляет — float& PoseWeight = PoseWeights[WeightedPoseIndex];
589         Обновляет PoseWeight операцией /= с TotalWeight
591         Объявляет — const FPoseData& Pose = PoseContainer.Poses[WeightedPoseIndex];
592         Вызывает PoseContainer.BlendPoseCurve(&Pose, BlendedCurve, PoseWeight)
595     Иначе
597       Перебор — for (const int32& WeightedPoseIndex : WeightedPoseIndices)
599         Объявляет — const FPoseData& Pose = PoseContainer.Poses[WeightedPoseIndex];
600         Объявляет — const float& PoseWeight = PoseWeights[WeightedPoseIndex];
602         Вызывает PoseContainer.BlendPoseCurve(&Pose, BlendedCurve, PoseWeight)
606     Вызывает OutCurveNames.Reset()
607     Вызывает OutCurveValues.Reset()
609     Вызывает BlendedCurve.ForEachElement([&OutCurveNames, &OutCurveValues](const UE::Anim::FCurveElement& InElement) { OutCurveNames.Add(InElement.Name); OutCurveValues.Add(InElement.Value); })
```

<a id="sym-1316191"></a>

## UPoseAsset::GetAnimationCurveOnly::__anon3ed8459e0502

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 610 · function

```
UPoseAsset::GetAnimationCurveOnly::__anon3ed8459e0502(const UE::Anim::FCurveElement& InElement)
```

Лямбда AST · строки 610–613

```
609 Захват лямбды — [&OutCurveNames, &OutCurveValues]
611 Вызывает OutCurveNames.Add(InElement.Name)
612 Вызывает OutCurveValues.Add(InElement.Value)
```

<a id="sym-1316192"></a>

## UPoseAsset::GetAnimationPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 618 · function

```
bool UPoseAsset::GetAnimationPose(struct FCompactPose & OutPose,FBlendedCurve & OutCurve,const FAnimExtractContext & ExtractionContext) const
```

AST · строки 618–623

```
620 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
621 Объявляет — FAnimationPoseData OutPoseData(OutPose, OutCurve, TempAttributes);
622 Возвращает GetAnimationPose(OutPoseData, ExtractionContext)
```

<a id="sym-1316193"></a>

## FPoseAssetAnimBPExtractionContext::FPoseAssetAnimBPExtractionContext

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 629 · function

```
FPoseAssetAnimBPExtractionContext::FPoseAssetAnimBPExtractionContext(const FAnimExtractContext & InExtractionContext,struct FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 629–635

```
630 Инициализирует — : FPoseAssetExtractionContext() , ExtractionContext(InExtractionContext) , AnimationPoseData(OutAnimationPoseData) , RetargetBoneTransformContext(OutAnimationPoseData.GetPose().GetBoneContainer())
634 Пустое тело функции.
```

<a id="sym-1316194"></a>

## FPoseAssetAnimBPExtractionContext::NumPoses

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 637 · function

```
int32 FPoseAssetAnimBPExtractionContext::NumPoses() const
```

Возвращает результат ExtractionContext.PoseCurves.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–640

```
639 Возвращает ExtractionContext.PoseCurves.Num()
```

<a id="sym-1316195"></a>

## FPoseAssetAnimBPExtractionContext::GetPoseName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 642 · function

```
const FName & FPoseAssetAnimBPExtractionContext::GetPoseName(const int32 & InPoseIndex) const
```

Границы Ctags · строки 642–645

```
644 Возвращает ExtractionContext.PoseCurves[InPoseIndex].Name
```

<a id="sym-1316196"></a>

## FPoseAssetAnimBPExtractionContext::GetPoseIndexInPoseAsset

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 647 · function

```
int32 FPoseAssetAnimBPExtractionContext::GetPoseIndexInPoseAsset(const int32 & InPoseIndex) const
```

AST · строки 647–650

```
649 Возвращает ExtractionContext.PoseCurves[InPoseIndex].PoseIndex
```

<a id="sym-1316197"></a>

## FPoseAssetAnimBPExtractionContext::GetPoseWeight

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 652 · function

```
float FPoseAssetAnimBPExtractionContext::GetPoseWeight(const int32 & InPoseIndex) const
```

AST · строки 652–655

```
654 Возвращает ExtractionContext.PoseCurves[InPoseIndex].Value
```

<a id="sym-1316198"></a>

## FPoseAssetAnimBPExtractionContext::GetTargetSkeleton

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 657 · function

```
const USkeleton * FPoseAssetAnimBPExtractionContext::GetTargetSkeleton(bool bEvenIfUnreachable) const
```

AST · строки 657–660

```
659 Возвращает AnimationPoseData.GetPose().GetBoneContainer().GetSkeletonAsset(bEvenIfUnreachable)
```

<a id="sym-1316199"></a>

## FPoseAssetAnimBPExtractionContext::IsOutputBoneRequired

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 662 · function

```
bool FPoseAssetAnimBPExtractionContext::IsOutputBoneRequired(const int32 & InOutputBoneIndex) const
```

Возвращает результат ExtractionContext.IsBoneRequired с аргументами InOutputBoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает ExtractionContext.IsBoneRequired(InOutputBoneIndex)
```

<a id="sym-1316200"></a>

## FPoseAssetAnimBPExtractionContext::GetOutputPoseBoneIndexFromSkeletonPoseBoneIndex

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 667 · function

```
int32 FPoseAssetAnimBPExtractionContext::GetOutputPoseBoneIndexFromSkeletonPoseBoneIndex(const int32 & InSkeletonBoneIndex) const
```

AST · строки 667–670

```
669 Возвращает AnimationPoseData.GetPose().GetBoneContainer().GetCompactPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(InSkeletonBoneIndex)).GetInt()
```

<a id="sym-1316201"></a>

## FPoseAssetAnimBPExtractionContext::GetCurveFilter

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 672 · function

```
const UE::Anim::FCurveFilter * FPoseAssetAnimBPExtractionContext::GetCurveFilter() const
```

AST · строки 672–675

```
674 Возвращает AnimationPoseData.GetCurve().GetFilter()
```

<a id="sym-1316202"></a>

## FPoseAssetAnimBPExtractionContext::ResetPoseToAdditiveIdentity

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 677 · function

```
void FPoseAssetAnimBPExtractionContext::ResetPoseToAdditiveIdentity()
```

AST · строки 677–680

```
679 Вызывает AnimationPoseData.GetPose().ResetToAdditiveIdentity()
```

<a id="sym-1316203"></a>

## FPoseAssetAnimBPExtractionContext::ResetPoseToRefPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 682 · function

```
void FPoseAssetAnimBPExtractionContext::ResetPoseToRefPose()
```

AST · строки 682–685

```
684 Вызывает AnimationPoseData.GetPose().ResetToRefPose()
```

<a id="sym-1316204"></a>

## FPoseAssetAnimBPExtractionContext::GetOutputTransform

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 687 · function

```
FTransform & FPoseAssetAnimBPExtractionContext::GetOutputTransform(const int32 & InOutputBoneIndex)
```

Границы Ctags · строки 687–690

```
689 Возвращает AnimationPoseData.GetPose()[FCompactPoseBoneIndex(InOutputBoneIndex)]
```

<a id="sym-1316205"></a>

## FPoseAssetAnimBPExtractionContext::GetRetargetBoneTransformContext

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 692 · function

```
const FAnimationRuntimeRetargetBoneTransformContext * FPoseAssetAnimBPExtractionContext::GetRetargetBoneTransformContext() const
```

Применяет унарный оператор & к RetargetBoneTransformContext и возвращает результат.

AST · строки 692–695

```
694 Возвращает &RetargetBoneTransformContext
```

<a id="sym-1316206"></a>

## FPoseAssetAnimBPExtractionContext::NumCurves

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 697 · function

```
int32 FPoseAssetAnimBPExtractionContext::NumCurves() const
```

AST · строки 697–700

```
699 Возвращает AnimationPoseData.GetCurve().Num()
```

<a id="sym-1316207"></a>

## FPoseAssetAnimBPExtractionContext::BlendPoseCurve

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 702 · function

```
void FPoseAssetAnimBPExtractionContext::BlendPoseCurve(const FBlendedCurve & InCurve,float InWeight)
```

AST · строки 702–710

```
704 Вызывает UE::Anim::FNamedValueArrayUtils::Union(AnimationPoseData.GetCurve(), InCurve, [InWeight](UE::Anim::FCurveElement& InOutElement, const UE::Anim::FCurveElement& InElement, UE::Anim::ENamedValueUnionFlags InFlags) { InOutElement.Value = InElement.Value * InWeight + InOutElement.Value; InOutElement.Flags |= InElement.Flags; })
```

<a id="sym-1316208"></a>

## FPoseAssetAnimBPExtractionContext::BlendPoseCurve::__anon3ed8459e0602

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 706 · function

```
FPoseAssetAnimBPExtractionContext::BlendPoseCurve::__anon3ed8459e0602(UE::Anim::FCurveElement& InOutElement, const UE::Anim::FCurveElement& InElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 706–709

```
705 Захват лямбды — [InWeight]
707 Записывает в InOutElement.Value значение InElement.Value * InWeight + InOutElement.Value
708 Обновляет InOutElement.Flags операцией |= с InElement.Flags
```

<a id="sym-1316209"></a>

## UPoseAsset::GetAnimationPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 719 · function

```
bool UPoseAsset::GetAnimationPose(struct FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext,const bool bIgnoreSourceAnimationCurves,const bool bAllowNegativeWeights) const
```

AST · строки 719–723

```
721 Объявляет — FPoseAssetAnimBPExtractionContext PoseAssetExtractionContext(ExtractionContext, OutAnimationPoseData);
722 Возвращает GetAnimationPose(&PoseAssetExtractionContext, bIgnoreSourceAnimationCurves, bAllowNegativeWeights)
```

<a id="sym-1316210"></a>

## UPoseAsset::GetAnimationPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 725 · function

```
bool UPoseAsset::GetAnimationPose(FPoseAssetExtractionContext * InOutContext,const bool bIgnoreSourceAnimationCurves,const bool bAllowNegativeWeights) const
```

AST · строки 725–1006

```
727 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(PoseAssetGetAnimationPose, !IsInGameThread())
728 Вызывает check(InOutContext)
731 Если (InOutContext->NumPoses())
733   Объявляет — USkeleton* MySkeleton = GetSkeleton();
735   Вызывает check(PoseContainer.IsValid())
737   Если (bAdditivePose)
739     Вызывает InOutContext->ResetPoseToAdditiveIdentity()
741   Иначе
743     Вызывает InOutContext->ResetPoseToRefPose()
746   Объявляет — const int32 TrackNum = PoseContainer.Tracks.Num();
748   Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(GetSkeleton(), InOutContext->GetTargetSkeleton());
750   Если (InOutContext->NumPoses() == 1)
752     Объявляет — FPoseCurve Curve = InOutContext->GetPoseCurve(0);
753     Объявляет — const int32 PoseIndex = Curve.PoseIndex;
754     Если (ensure(PoseIndex != INDEX_NONE))
756       Объявляет — const FPoseData& Pose = PoseContainer.Poses[PoseIndex];
758       Объявляет — const float Weight = bAdditivePose ? Curve.Value : FMath::Clamp(Curve.Value, 0.f, 1.f);
759       Объявляет — const float WeightToCheck = bAllowNegativeWeights ? FMath::Abs(Weight) : Weight;
762       Если (FAnimWeight::IsRelevant(WeightToCheck))
764         Если (!bIgnoreSourceAnimationCurves)
767           Вызывает PoseContainer.BlendPoseCurve(&Pose, InOutContext, Weight)
771         Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackNum; ++TrackIndex)
773           Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex = FSkeletonPoseBoneIndex(SkeletonRemapping.IsValid() ? SkeletonRemapping.GetTargetSkeletonBoneIndex(PoseContainer.TrackBoneIndices[TrackIndex]) : PoseContainer.TrackBoneIndices[TrackIndex]);
774           Объявляет — const FCompactPoseBoneIndex CompactIndex(InOutContext->GetOutputPoseBoneIndexFromSkeletonPoseBoneIndex(SkeletonBoneIndex.GetInt()));
777           Если (!CompactIndex.IsValid() || !InOutContext->IsOutputBoneRequired(CompactIndex.GetInt()))
779             Переходит к следующей итерации — continue;
783           Объявляет — const TArray<FPoseAssetInfluence>& PoseInfluences = PoseContainer.TrackPoseInfluenceIndices[TrackIndex].Influences;
784           Объявляет — const int32 InfluenceIndex = PoseInfluences.IndexOfByPredicate([PoseIndex](const FPoseAssetInfluence& Influence) -> bool { return Influence.PoseIndex == PoseIndex; });
789           Если (InfluenceIndex != INDEX_NONE)
791             Объявляет — FTransform& OutBoneTransform = InOutContext->GetOutputTransform(CompactIndex.GetInt());
792             Объявляет — const FPoseAssetInfluence& Influence = PoseInfluences[InfluenceIndex];
793             Объявляет — const int32& BonePoseIndex = Influence.BoneTransformIndex;
795             Объявляет — const FPoseData& PoseData = PoseContainer.Poses[PoseIndex];
796             Объявляет — const FTransform& BonePose = PoseData.LocalSpacePose[BonePoseIndex];
799             Если (bAdditivePose)
801               Вызывает BlendFromIdentityAndAccumulateAdditively_Custom(OutBoneTransform, BonePose, Weight)
803             Иначе
803               Если (FAnimWeight::IsFullWeight(Weight))
805                 Записывает в OutBoneTransform значение BonePose
807               Иначе
809                 Записывает в OutBoneTransform значение OutBoneTransform * ScalarRegister( 1 - Weight)
810                 Вызывает OutBoneTransform.AccumulateWithShortestRotation(BonePose, ScalarRegister(Weight))
814             Вызывает FAnimationRuntime::RetargetBoneTransform(MySkeleton, GetRetargetTransformsSourceName(), GetRetargetTransforms(), OutBoneTransform, SkeletonBoneIndex.GetInt(), CompactIndex, InOutContext->GetRetargetBoneTransformContext(), bAdditivePose)
815             Вызывает OutBoneTransform.NormalizeRotation()
819         Возвращает true
823   Иначе
826     Объявляет — FPoseAssetEvalData& EvalData = FPoseAssetEvalData::Get();
829     Объявляет — TArray<FBoneIndices>& BoneIndices = EvalData.BoneIndices;
830     Вызывает BoneIndices.SetNumUninitialized(TrackNum, EAllowShrinking::No)
832     Цикл — for(int32 TrackIndex = 0; TrackIndex < TrackNum; ++TrackIndex)
834       Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex = FSkeletonPoseBoneIndex(SkeletonRemapping.IsValid() ? SkeletonRemapping.GetTargetSkeletonBoneIndex(PoseContainer.TrackBoneIndices[TrackIndex]) : PoseContainer.TrackBoneIndices[TrackIndex]);
835       Объявляет — const FCompactPoseBoneIndex CompactIndex(InOutContext->GetOutputPoseBoneIndexFromSkeletonPoseBoneIndex(SkeletonBoneIndex.GetInt()));
838       Записывает в BoneIndices[TrackIndex].SkeletonBoneIndex значение SkeletonBoneIndex.GetInt()
839       Записывает в BoneIndices[TrackIndex].CompactBoneIndex значение CompactIndex
844     Объявляет — const bool bNormalizeWeight = bAdditivePose == false;
845     Объявляет — const int32 NumPoses = PoseContainer.Poses.Num();
846     Объявляет — TArray<float>& PoseWeights = EvalData.PoseWeights;
847     Вызывает PoseWeights.Reset()
848     Вызывает PoseWeights.SetNumZeroed(NumPoses, EAllowShrinking::No)
850     Объявляет — TArray<int32>& WeightedPoseIndices = EvalData.PoseWeightedIndices;
851     Вызывает WeightedPoseIndices.Reset()
853     Объявляет — TArray<bool>& WeightedPoses = EvalData.WeightedPoses;
854     Вызывает WeightedPoses.Reset()
855     Вызывает WeightedPoses.SetNumZeroed(NumPoses, EAllowShrinking::No)
857     Объявляет — float TotalWeight = 0.f;
860     Объявляет — const int32 NumPoseCurves = InOutContext->NumPoses();
861     Цикл — for (int32 CurveIndex = 0; CurveIndex < NumPoseCurves; ++CurveIndex)
863       Объявляет — const FPoseCurve Curve = InOutContext->GetPoseCurve(CurveIndex);
864       Объявляет — const int32 PoseIndex = Curve.PoseIndex;
865       Если (ensure(PoseIndex != INDEX_NONE))
867         Объявляет — const FPoseData& PoseData = PoseContainer.Poses[PoseIndex];
868         Объявляет — const float Value = Curve.Value;
872         Объявляет — const float WeightToCheck = bAllowNegativeWeights ? FMath::Abs(Value) : Value;
873         Если ((!bAdditivePose || PoseIndex != BasePoseIndex) && FAnimationRuntime::HasWeight(WeightToCheck))
875           Обновляет TotalWeight операцией += с WeightToCheck
878           Записывает в PoseWeights[PoseIndex] значение Value
879           Вызывает WeightedPoseIndices.Add(PoseIndex)
880           Записывает в WeightedPoses[PoseIndex] значение true
885     Объявляет — const int32 TotalNumberOfValidPoses = WeightedPoseIndices.Num();
886     Если (TotalNumberOfValidPoses > 0)
889       Если (bNormalizeWeight && TotalWeight > 1.f)
891         Перебор — for (const int32& WeightedPoseIndex : WeightedPoseIndices)
893           Объявляет — float& PoseWeight = PoseWeights[WeightedPoseIndex];
894           Обновляет PoseWeight операцией /= с TotalWeight
896           Если (!bIgnoreSourceAnimationCurves)
899             Объявляет — const FPoseData& Pose = PoseContainer.Poses[WeightedPoseIndex];
900             Вызывает PoseContainer.BlendPoseCurve(&Pose, InOutContext, PoseWeight)
904       Иначе
906         Если (!bIgnoreSourceAnimationCurves)
912           Перебор — for (const int32& WeightedPoseIndex : WeightedPoseIndices)
914             Объявляет — const FPoseData& Pose = PoseContainer.Poses[WeightedPoseIndex];
915             Объявляет — const float& Weight = PoseWeights[WeightedPoseIndex];
916             Вызывает PoseContainer.BlendPoseCurve(&Pose, InOutContext, Weight)
922       Объявляет — FTransform OutBoneTransform;
923       Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackNum; ++TrackIndex)
925         Объявляет — const FCompactPoseBoneIndex& CompactIndex = BoneIndices[TrackIndex].CompactBoneIndex;
928         Если (CompactIndex == INDEX_NONE || !InOutContext->IsOutputBoneRequired(CompactIndex.GetInt()))
930           Переходит к следующей итерации — continue;
933         Объявляет — const TArray<FPoseAssetInfluence>& PoseInfluences = PoseContainer.TrackPoseInfluenceIndices[TrackIndex].Influences;
936         Если (bAdditivePose || PoseInfluences.Num() == 0)
938           Записывает в OutBoneTransform значение InOutContext->GetOutputTransform(CompactIndex.GetInt())
941         Объявляет — const int32 NumInfluences = PoseInfluences.Num();
942         Если (NumInfluences)
944           Объявляет — float TotalLocalWeight = 0.f;
945           Объявляет — bool bSet = false;
947           Цикл — for (int32 Index = 0; Index < NumInfluences; ++Index)
949             Объявляет — const FPoseAssetInfluence& Influence = PoseInfluences[Index];
950             Объявляет — const int32& PoseIndex = Influence.PoseIndex;
951             Объявляет — const int32& BonePoseIndex = Influence.BoneTransformIndex;
954             Если (WeightedPoses[PoseIndex])
956               Объявляет — const float& Weight = PoseWeights[PoseIndex];
957               Обновляет TotalLocalWeight операцией += с FMath::Abs(Weight)
959               Объявляет — const FPoseData& PoseData = PoseContainer.Poses[PoseIndex];
960               Объявляет — const FTransform& BonePose = PoseData.LocalSpacePose[BonePoseIndex];
963               Если (!bSet && !bAdditivePose)
965                 Записывает в OutBoneTransform значение BonePose * ScalarRegister(Weight)
966                 Записывает в bSet значение true
968               Иначе
970                 Если (bAdditivePose)
972                   Вызывает BlendFromIdentityAndAccumulateAdditively_Custom(OutBoneTransform, BonePose, Weight)
974                 Иначе
976                   Вызывает OutBoneTransform.AccumulateWithShortestRotation(BonePose, ScalarRegister(Weight))
983           Если (!FAnimWeight::IsRelevant(TotalLocalWeight))
985             Записывает в OutBoneTransform значение InOutContext->GetOutputTransform(CompactIndex.GetInt())
987           Иначе
987             Если (!FAnimWeight::IsFullWeight(TotalLocalWeight) && !bAdditivePose)
989               Вызывает OutBoneTransform.AccumulateWithShortestRotation(InOutContext->GetOutputTransform(CompactIndex.GetInt()), ScalarRegister(1.f - TotalLocalWeight))
994         Вызывает FAnimationRuntime::RetargetBoneTransform(MySkeleton, GetRetargetTransformsSourceName(), GetRetargetTransforms(), OutBoneTransform, BoneIndices[TrackIndex].SkeletonBoneIndex, CompactIndex, InOutContext->GetRetargetBoneTransformContext(), bAdditivePose)
996         Записывает в InOutContext->GetOutputTransform(CompactIndex.GetInt()) значение OutBoneTransform
997         Вызывает InOutContext->GetOutputTransform(CompactIndex.GetInt()).NormalizeRotation()
1000       Возвращает true
1005 Возвращает false
```

<a id="sym-1316211"></a>

## UPoseAsset::GetAnimationPose::__anon3ed8459e0702

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 785 · function

```
bool UPoseAsset::GetAnimationPose::__anon3ed8459e0702(const FPoseAssetInfluence& Influence)
```

Лямбда AST · строки 785–787

```
784 Захват лямбды — [PoseIndex]
786 Возвращает Influence.PoseIndex == PoseIndex
```

<a id="sym-1316212"></a>

## UPoseAsset::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1008 · function

```
bool UPoseAsset::IsPostLoadThreadSafe() const
```

Результат определяет оператор == для левого операнда WITH_EDITORONLY_DATA и правого операнда 0.

AST · строки 1008–1011

```
1010 Возвращает WITH_EDITORONLY_DATA == 0
```

<a id="sym-1316213"></a>

## UPoseAsset::PostLoad

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1013 · function

```
void UPoseAsset::PostLoad()
```

AST с фрагментами · строки 1013–1123

```
1015 Вызывает Super::PostLoad()
1017 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1020   Если (GetLinkerCustomVersion(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::PoseAssetSupportPerBoneMask && GetLinkerCustomVersion(FAnimPhysObjectVersion::GUID) >= FAnimPhysObjectVersion::SaveEditorOnlyFullPoseForPoseAsset)
1024     Перебор — for (FPoseData& Pose : PoseContainer.Poses)
1026       Записывает в Pose.SourceCurveData значение Pose.CurveData
1027       Записывает в Pose.SourceLocalSpacePose значение Pose.LocalSpacePose
1030     Вызывает PostProcessData()
1033   Если (GetLinkerCustomVersion(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::SaveEditorOnlyFullPoseForPoseAsset)
1035     Объявляет — TArray<FTransform> BasePose;
1036     Объявляет — TArray<float> BaseCurves;
1039     Если (PoseContainer.Poses.IsValidIndex(BasePoseIndex))
1041       Записывает в BasePose значение PoseContainer.Poses[BasePoseIndex].LocalSpacePose
1042       Записывает в BaseCurves значение PoseContainer.Poses[BasePoseIndex].CurveData
1043       Вызывает check(BasePose.Num() == PoseContainer.Tracks.Num())
1045     Иначе
1047       Вызывает GetBasePoseTransform(BasePose, BaseCurves)
1050     Вызывает PoseContainer.RetrieveSourcePoseFromExistingPose(bAdditivePose, GetBasePoseIndex(), BasePose, BaseCurves)
1053   Если (GetLinkerCustomVersion(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::PoseAssetSupportPerBoneMask && GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::RemoveUnnecessaryTracksFromPose)
1057     Вызывает PostProcessData()
1060   Если (GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::PoseAssetRuntimeRefactor)
1062     Вызывает PostProcessData()
1065   Если (GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::PoseAssetRawDataGUIDUpdate)
1067     Если (SourceAnimation)
1070       Вызывает SourceAnimation->ConditionalPreload()
1071       Вызывает SourceAnimation->ConditionalPostLoad()
1073       Объявляет — const FGuid DataModelGuid = GetSourceAnimationGuid();
1074       Если (SourceAnimationRawDataGUID.IsValid() && SourceAnimationRawDataGUID != DataModelGuid)
1076         Объявляет — FFormatNamedArguments Args;
1077         Вызывает Args.Add(TEXT("AssetName"), FText::FromString(GetPathName()))
1078         Вызывает Args.Add(TEXT("SourceAsset"), FText::FromString(SourceAnimation->GetPathName()))
1080         Вызывает Args.Add(TEXT("Stored"), FText::FromString(SourceAnimationRawDataGUID.ToString()))
1081         Вызывает Args.Add(TEXT("Found"), FText::FromString(DataModelGuid.ToString()))
1083         Объявляет — const FText ResultText = FText::Format(LOCTEXT("PoseAssetSourceOutOfDate", "PoseAsset {AssetName} is out-of-date with its source animation {SourceAsset} {Stored} vs {Found}"), Args);
1084         Вызывает UE_LOGF(LogAnimation, Warning,"%ls", *ResultText.ToString())
1090   Объявляет — USkeleton* MySkeleton = GetSkeleton();
1091   Если (MySkeleton)
1095     Если (GetLinkerCustomVersion(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::MoveCurveTypesToSkeleton || MySkeleton->GetLinkerCustomVersion(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::MoveCurveTypesToSkeleton)
1099       Перебор — for (FAnimCurveBase& Curve : PoseContainer.Curves)
1101         Объявляет — bool bMorphtargetSet = Curve.GetCurveTypeFlag(AACF_DriveMorphTarget_DEPRECATED);
1102         Объявляет — bool bMaterialSet = Curve.GetCurveTypeFlag(AACF_DriveMaterial_DEPRECATED);
1105         Если (bMorphtargetSet || bMaterialSet)
1107           Вызывает MySkeleton->AccumulateCurveMetaData(Curve.GetName(), bMaterialSet, bMorphtargetSet)
1114   Если (RemoveInvalidTracks())
1116     Вызывает PostProcessData()
1118   Фрагмент с неоднозначным синтаксисом — else
1121 Вызывает UpdateTrackBoneIndices()
```

<a id="sym-1316214"></a>

## UPoseAsset::Serialize

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1125 · function

```
void UPoseAsset::Serialize(FArchive & Ar)
```

AST · строки 1125–1133

```
1127 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
1128 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
1129 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1130 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
1132 Вызывает Super::Serialize(Ar)
```

<a id="sym-1316215"></a>

## UPoseAsset::PreSave

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1135 · function

```
void UPoseAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1135–1144

```
1137 Ветка препроцессора — #if WITH_EDITOR
1138   Если (!ObjectSaveContext.IsProceduralSave())
1140     Вызывает UpdateRetargetSourceAssetData()
1143 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-1316216"></a>

## UPoseAsset::GetAssetRegistryTags

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1146 · function

```
void UPoseAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 1146–1176

```
1148 Вызывает Super::GetAssetRegistryTags(Context)
1151 Вызывает Context.AddTag(FAssetRegistryTag("Poses", FString::FromInt(GetNumPoses()), FAssetRegistryTag::TT_Numerical))
1152 Ветка препроцессора — #if WITH_EDITOR
1153   Объявляет — TArray<FName> Names;
1154   Вызывает Names.Reserve(PoseContainer.PoseFNames.Num() + PoseContainer.Curves.Num())
1156   Перебор — for (const FName& PoseName : PoseContainer.PoseFNames)
1158     Вызывает Names.Add(PoseName)
1161   Перебор — for (const FAnimCurveBase& Curve : PoseContainer.Curves)
1163     Вызывает Names.AddUnique(Curve.GetName())
1169   Объявляет — FString PoseNameList = USkeleton::CurveTagDelimiter;
1170   Перебор — for(const FName& Name : Names)
1172     Обновляет PoseNameList операцией += с FString::Printf(TEXT("%s%s"), *Name.ToString(), *USkeleton::CurveTagDelimiter)
1174   Вызывает Context.AddTag(FAssetRegistryTag(USkeleton::CurveNameTag, PoseNameList, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1316217"></a>

## UPoseAsset::GetNumPoses

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1178 · function

```
int32 UPoseAsset::GetNumPoses() const
```

Возвращает результат PoseContainer.GetNumPoses без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1178–1181

```
1180 Возвращает PoseContainer.GetNumPoses()
```

<a id="sym-1316218"></a>

## UPoseAsset::GetNumCurves

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1183 · function

```
int32 UPoseAsset::GetNumCurves() const
```

Возвращает результат PoseContainer.Curves.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1183–1186

```
1185 Возвращает PoseContainer.Curves.Num()
```

<a id="sym-1316219"></a>

## UPoseAsset::GetNumTracks

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1188 · function

```
int32 UPoseAsset::GetNumTracks() const
```

Возвращает результат PoseContainer.Tracks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1191

```
1190 Возвращает PoseContainer.Tracks.Num()
```

<a id="sym-1316220"></a>

## UPoseAsset::GetPoseFNames

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1193 · function

```
const TArray<FName> & UPoseAsset::GetPoseFNames() const
```

Границы Ctags · строки 1193–1196

```
1195 Возвращает PoseContainer.PoseFNames
```

<a id="sym-1316221"></a>

## UPoseAsset::GetTrackNames

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1198 · function

```
const TArray<FName> & UPoseAsset::GetTrackNames() const
```

Границы Ctags · строки 1198–1201

```
1200 Возвращает PoseContainer.Tracks
```

<a id="sym-1316222"></a>

## UPoseAsset::GetCurveFNames

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1203 · function

```
const TArray<FName> UPoseAsset::GetCurveFNames() const
```

AST · строки 1203–1212

```
1205 Объявляет — TArray<FName> CurveNames;
1206 Цикл — for (int32 CurveIndex = 0; CurveIndex < PoseContainer.Curves.Num(); ++CurveIndex)
1208   Вызывает CurveNames.Add(PoseContainer.Curves[CurveIndex].GetName())
1211 Возвращает CurveNames
```

<a id="sym-1316223"></a>

## UPoseAsset::GetCurveData

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1214 · function

```
const TArray<FAnimCurveBase> & UPoseAsset::GetCurveData() const
```

Границы Ctags · строки 1214–1217

```
1216 Возвращает PoseContainer.Curves
```

<a id="sym-1316224"></a>

## UPoseAsset::GetCurveValues

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1219 · function

```
const TArray<float> & UPoseAsset::GetCurveValues(const int32 PoseIndex) const
```

Возвращает результат GetRawCurveValues с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1219–1222

```
1221 Возвращает GetRawCurveValues(PoseIndex)
```

<a id="sym-1316225"></a>

## UPoseAsset::GetFullCurveValues

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1226 · function

```
const TArray<float> & UPoseAsset::GetFullCurveValues(const int32 PoseIndex) const
```

Границы Ctags · строки 1226–1235

```
1228 Если (PoseContainer.Poses.IsValidIndex(PoseIndex))
1230   Возвращает PoseContainer.Poses[PoseIndex].SourceCurveData
1233 Объявляет — static const TArray<float> EmptyCurveValues;
1234 Возвращает EmptyCurveValues
```

<a id="sym-1316226"></a>

## UPoseAsset::GetRawCurveValues

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1239 · function

```
const TArray<float> & UPoseAsset::GetRawCurveValues(const int32 PoseIndex) const
```

Границы Ctags · строки 1239–1248

```
1241 Если (PoseContainer.Poses.IsValidIndex(PoseIndex))
1243   Возвращает PoseContainer.Poses[PoseIndex].CurveData
1246 Объявляет — static const TArray<float> EmptyCurveValues;
1247 Возвращает EmptyCurveValues
```

<a id="sym-1316227"></a>

## UPoseAsset::GetCurveValue

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1250 · function

```
bool UPoseAsset::GetCurveValue(const int32 PoseIndex,const int32 CurveIndex,float & OutValue) const
```

AST · строки 1250–1265

```
1252 Объявляет — bool bSuccess = false;
1254 Если (PoseContainer.Poses.IsValidIndex(PoseIndex))
1256   Объявляет — const FPoseData& PoseData = PoseContainer.Poses[PoseIndex];
1257   Если (PoseData.CurveData.IsValidIndex(CurveIndex))
1259     Записывает в OutValue значение PoseData.CurveData[CurveIndex]
1260     Записывает в bSuccess значение true
1264 Возвращает bSuccess
```

<a id="sym-1316228"></a>

## UPoseAsset::GetTrackIndexByName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1267 · function

```
const int32 UPoseAsset::GetTrackIndexByName(const FName & InTrackName) const
```

AST · строки 1267–1278

```
1269 Объявляет — int32 ResultTrackIndex = INDEX_NONE;
1272 Если (InTrackName != NAME_None)
1274   Записывает в ResultTrackIndex значение PoseContainer.Tracks.Find(InTrackName)
1277 Возвращает ResultTrackIndex
```

<a id="sym-1316229"></a>

## UPoseAsset::ContainsPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1281 · function

```
bool UPoseAsset::ContainsPose(const FName & InPoseName) const
```

AST · строки 1281–1292

```
1283 Перебор — for (const FName& PoseName : PoseContainer.PoseFNames)
1285   Если (PoseName == InPoseName)
1287     Возвращает true
1291 Возвращает false
```

<a id="sym-1316230"></a>

## UPoseAsset::RenamePose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1295 · function

```
void UPoseAsset::RenamePose(const FName & OriginalPoseName,const FName & NewPoseName)
```

Передаёт управление ModifyPoseName с аргументами OriginalPoseName, NewPoseName. Сам вызов записан как отдельная инструкция.

AST · строки 1295–1298

```
1297 Вызывает ModifyPoseName(OriginalPoseName, NewPoseName)
```

<a id="sym-1316231"></a>

## UPoseAsset::GetBasePoseName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1300 · function

```
FName UPoseAsset::GetBasePoseName() const
```

AST · строки 1300–1303

```
1302 Возвращает PoseContainer.PoseFNames.IsValidIndex(BasePoseIndex) ? PoseContainer.PoseFNames[BasePoseIndex] : NAME_None
```

<a id="sym-1316232"></a>

## UPoseAsset::SetBasePoseName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1305 · function

```
bool UPoseAsset::SetBasePoseName(const FName & NewBasePoseName)
```

AST · строки 1305–1323

```
1307 Если (NewBasePoseName != NAME_None)
1309   Объявляет — const int32 NewIndex = PoseContainer.PoseFNames.IndexOfByKey(NewBasePoseName);
1310   Если (NewIndex != INDEX_NONE)
1312     Записывает в BasePoseIndex значение NewIndex
1313     Возвращает true
1315   Иначе
1317     Возвращает false
1321 Записывает в BasePoseIndex значение INDEX_NONE
1322 Возвращает true
```

<a id="sym-1316233"></a>

## UPoseAsset::GetPoseNames

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1325 · function

```
void UPoseAsset::GetPoseNames(TArray<FName> & PoseNames) const
```

AST · строки 1325–1332

```
1327 Объявляет — const int32 NumPoses = GetNumPoses();
1328 Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
1330   Вызывает PoseNames.Add(GetPoseNameByIndex(PoseIndex))
```

<a id="sym-1316234"></a>

## UPoseAsset::PostProcessData

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1334 · function

```
void UPoseAsset::PostProcessData()
```

AST · строки 1334–1351

```
1336 Вызывает RemoveInvalidTracks()
1339 Если (bAdditivePose)
1341   Вызывает ConvertToAdditivePose(GetBasePoseIndex())
1343 Иначе
1345   Вызывает ConvertToFullPose()
1348 Вызывает UpdateTrackBoneIndices()
1350 Вызывает PoseContainer.RebuildCurveIndexTable()
```

<a id="sym-1316235"></a>

## UPoseAsset::BreakAnimationSequenceGUIDComparison

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1353 · function

```
void UPoseAsset::BreakAnimationSequenceGUIDComparison()
```

Передаёт управление SourceAnimationRawDataGUID.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1353–1356

```
1355 Вызывает SourceAnimationRawDataGUID.Invalidate()
```

<a id="sym-1316236"></a>

## UPoseAsset::AddPoseWithUniqueName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1358 · function

```
FName UPoseAsset::AddPoseWithUniqueName(const USkeletalMeshComponent * MeshComponent)
```

AST · строки 1358–1368

```
1360 Объявляет — const FName NewPoseName = GetUniquePoseName(this);
1361 Вызывает AddOrUpdatePose(NewPoseName, MeshComponent)
1363 Вызывает PostProcessData()
1365 Вызывает OnPoseListChanged.Broadcast()
1367 Возвращает NewPoseName
```

<a id="sym-1316237"></a>

## UPoseAsset::AddReferencePose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1370 · function

```
void UPoseAsset::AddReferencePose(const FName & PoseName,const FReferenceSkeleton & RefSkeleton)
```

AST · строки 1370–1387

```
1372 Объявляет — TArray<FTransform> BoneTransforms;
1373 Объявляет — TArray<FName> TrackNames;
1375 Объявляет — const TArray<FTransform>& ReferencePose = RefSkeleton.GetRefBonePose();
1376 Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetNum(); ++BoneIndex)
1378   Вызывает TrackNames.Add(RefSkeleton.GetBoneName(BoneIndex))
1379   Вызывает BoneTransforms.Add(ReferencePose[BoneIndex])
1382 Объявляет — TArray<float> NewCurveValues;
1383 Вызывает NewCurveValues.AddZeroed(PoseContainer.Curves.Num())
1385 Вызывает AddOrUpdatePose(PoseName, TrackNames, BoneTransforms, NewCurveValues)
1386 Вызывает PostProcessData()
```

<a id="sym-1316238"></a>

## UPoseAsset::AddOrUpdatePose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1389 · function

```
void UPoseAsset::AddOrUpdatePose(const FName & PoseName,const USkeletalMeshComponent * MeshComponent,bool bUpdateCurves)
```

AST · строки 1389–1432

```
1391 Объявляет — const USkeleton* MySkeleton = GetSkeleton();
1392 Если (MySkeleton && MeshComponent && MeshComponent->GetSkeletalMeshAsset())
1394   Объявляет — TArray<FName> TrackNames;
1396   Объявляет — TArray<FTransform> BoneTransform = MeshComponent->GetComponentSpaceTransforms();
1397   Объявляет — const FReferenceSkeleton& RefSkeleton = MeshComponent->GetSkeletalMeshAsset()->GetRefSkeleton();
1398   Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetNum(); ++BoneIndex)
1400     Вызывает TrackNames.Add(RefSkeleton.GetBoneName(BoneIndex))
1404   Цикл — for (int32 BoneIndex = BoneTransform.Num() - 1; BoneIndex >= 0; --BoneIndex)
1406     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
1407     Если (ParentIndex != INDEX_NONE)
1409       Записывает в BoneTransform[BoneIndex] значение BoneTransform[BoneIndex].GetRelativeTransform(BoneTransform[ParentIndex])
1413   Объявляет — TArray<float> NewCurveValues;
1414   Вызывает NewCurveValues.AddZeroed(PoseContainer.Curves.Num())
1416   Объявляет — const FBlendedHeapCurve& MeshCurves = MeshComponent->GetAnimationCurves();
1418   Цикл — for (int32 NewCurveIndex = 0; NewCurveIndex < NewCurveValues.Num(); ++NewCurveIndex)
1420     Объявляет — const FAnimCurveBase& Curve = PoseContainer.Curves[NewCurveIndex];
1421     Объявляет — const float MeshCurveValue = MeshCurves.Get(Curve.GetName());
1422     Записывает в NewCurveValues[NewCurveIndex] значение MeshCurveValue
1425   Вызывает BreakAnimationSequenceGUIDComparison()
1428   Объявляет — const FPoseData* PoseData = PoseContainer.FindPoseData(PoseName);
1429   Вызывает AddOrUpdatePose(PoseName, TrackNames, BoneTransform, (PoseData && !bUpdateCurves) ? PoseData->CurveData : NewCurveValues)
1430   Вызывает PostProcessData()
```

<a id="sym-1316239"></a>

## UPoseAsset::AddOrUpdatePose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1434 · function

```
void UPoseAsset::AddOrUpdatePose(const FName & PoseName,const TArray<FName> & TrackNames,const TArray<FTransform> & LocalTransform,const TArray<float> & CurveValues)
```

AST · строки 1434–1482

```
1436 Объявляет — const USkeleton* MySkeleton = GetSkeleton();
1437 Если (MySkeleton)
1440   Вызывает CombineTracks(TrackNames)
1442   Объявляет — const bool bNewPose = PoseContainer.FindPoseData(PoseName) == nullptr;
1443   Объявляет — FPoseData* PoseData = PoseContainer.FindOrAddPoseData(PoseName);
1445   Вызывает check(PoseData)
1451   Объявляет — const int32 TotalTracks = PoseContainer.Tracks.Num();
1452   Вызывает PoseData->SourceLocalSpacePose.Reset(TotalTracks)
1453   Вызывает PoseData->SourceLocalSpacePose.AddUninitialized(TotalTracks)
1454   Вызывает PoseData->SourceLocalSpacePose.SetNumZeroed(TotalTracks, EAllowShrinking::Yes)
1459   Вызывает PoseContainer.FillUpSkeletonPose(PoseData, MySkeleton)
1460   Вызывает check(CurveValues.Num() == PoseContainer.Curves.Num())
1461   Записывает в PoseData->SourceCurveData значение CurveValues
1465   Цикл — for (int32 Index = 0; Index < TrackNames.Num(); ++Index)
1468     Объявляет — const FName& TrackName = TrackNames[Index];
1470     Объявляет — const int32 InternalTrackIndex = PoseContainer.Tracks.Find(TrackName);
1472     Записывает в PoseData->SourceLocalSpacePose[InternalTrackIndex] значение LocalTransform[Index]
1475   Вызывает BreakAnimationSequenceGUIDComparison()
1477   Если (bNewPose)
1479     Вызывает OnPoseListChanged.Broadcast()
```

<a id="sym-1316240"></a>

## UPoseAsset::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1483 · function

```
void UPoseAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 1483–1518

```
1485 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1487 Если (PropertyChangedEvent.Property)
1489   Объявляет — bool bConvertToAdditivePose = false;
1490   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPoseAsset, RetargetSourceAsset))
1493   Записывает в bConvertToAdditivePose значение true
1494   Вызывает UpdateRetargetSourceAssetData()
1496   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPoseAsset, RetargetSource))
1500   Записывает в bConvertToAdditivePose значение true
1503   Если (bConvertToAdditivePose)
1505     Объявляет — USkeleton* MySkeleton = GetSkeleton();
1506     Если (MySkeleton)
1509       Вызывает ConvertToAdditivePose(GetBasePoseIndex())
1513   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPoseAsset, SourceAnimation))
1515     Вызывает BreakAnimationSequenceGUIDComparison()
```

<a id="sym-1316241"></a>

## UPoseAsset::CombineTracks

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1520 · function

```
void UPoseAsset::CombineTracks(const TArray<FName> & NewTracks)
```

AST · строки 1520–1537

```
1522 Объявляет — USkeleton* MySkeleton = GetSkeleton();
1523 Если (MySkeleton)
1525   Перебор — for (const FName& NewTrack : NewTracks)
1527     Если (PoseContainer.Tracks.Contains(NewTrack) == false)
1532       Вызывает PoseContainer.InsertTrack(NewTrack, MySkeleton, GetRetargetTransforms())
1533       Вызывает UpdateTrackBoneIndices()
```

<a id="sym-1316242"></a>

## UPoseAsset::Reinitialize

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1539 · function

```
void UPoseAsset::Reinitialize()
```

AST · строки 1539–1545

```
1541 Вызывает PoseContainer.Reset()
1543 Записывает в bAdditivePose значение false
1544 Записывает в BasePoseIndex значение INDEX_NONE
```

<a id="sym-1316243"></a>

## UPoseAsset::RenamePoseOrCurveName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1547 · function

```
void UPoseAsset::RenamePoseOrCurveName(const FName & InOriginalName,const FName & InNewName)
```

AST · строки 1547–1574

```
1549 Если (PoseContainer.PoseFNames.Contains(InNewName) || PoseContainer.Curves.ContainsByPredicate([InNewName](const FAnimCurveBase& InCurve){ return InCurve.GetName() == InNewName; }))
1552   Завершает вызов без значения
1555 Перебор — for (FName Name : PoseContainer.PoseFNames)
1557   Если (Name == InOriginalName)
1559     Записывает в Name значение InNewName
1560     Выходит из ближайшего цикла или switch — break;
1564 Перебор — for (FAnimCurveBase& Curve : PoseContainer.Curves)
1566   Если (Curve.GetName() == InOriginalName)
1568     Вызывает Curve.SetName(InNewName)
1569     Выходит из ближайшего цикла или switch — break;
1573 Вызывает PoseContainer.RebuildCurveIndexTable()
```

<a id="sym-1316244"></a>

## UPoseAsset::RenamePoseOrCurveName::__anon3ed8459e0802

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1549 · function

```
UPoseAsset::RenamePoseOrCurveName::__anon3ed8459e0802(const FAnimCurveBase& InCurve)
```

Лямбда AST · строки 1549–1549

```
1549 Захват лямбды — [InNewName]
1549 Возвращает InCurve.GetName() == InNewName
```

<a id="sym-1316245"></a>

## UPoseAsset::RemovePoseOrCurveNames

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1576 · function

```
void UPoseAsset::RemovePoseOrCurveNames(const TArray<FName> & InNamesToRemove)
```

AST · строки 1576–1580

```
1578 Вызывает DeletePoses(InNamesToRemove)
1579 Вызывает DeleteCurves(InNamesToRemove)
```

<a id="sym-1316246"></a>

## UPoseAsset::CreatePoseFromAnimation

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1582 · function

```
void UPoseAsset::CreatePoseFromAnimation(class UAnimSequence * AnimSequence,const TArray<FName> * InPoseNames)
```

AST · строки 1582–1679

```
1584 Если (AnimSequence)
1586   Объявляет — USkeleton* TargetSkeleton = AnimSequence->GetSkeleton();
1587   Если (TargetSkeleton)
1589     Вызывает SetSkeleton(TargetSkeleton)
1590     Записывает в SourceAnimation значение AnimSequence
1593     Вызывает Reinitialize()
1595     Объявляет — int32 NumPoses = AnimSequence->GetNumberOfSampledKeys();
1596     Если (InPoseNames && InPoseNames->Num() > NumPoses)
1598       Записывает в NumPoses значение InPoseNames->Num()
1601     Если (NumPoses > 0)
1604       Объявляет — FMemMark Mark(FMemStack::Get());
1607       Объявляет — IAnimationDataModel* DataModel = AnimSequence->GetDataModel();
1609       Объявляет — TArray<FName> TrackNames;
1610       Вызывает DataModel->GetBoneTrackNames(TrackNames)
1612       Перебор — for (const FName& TrackName : TrackNames)
1614         Вызывает PoseContainer.Tracks.Add(TrackName)
1618       Объявляет — TArray<FTransform> NewPose;
1620       Объявляет — const int32 NumTracks = TrackNames.Num();
1621       Вызывает NewPose.Reset(NumTracks)
1622       Вызывает NewPose.AddUninitialized(NumTracks)
1624       Объявляет — const double IntervalBetweenKeys = (NumPoses > 1)? AnimSequence->GetPlayLength() / (NumPoses -1 ) : 0.f;
1627       Объявляет — const FAnimationCurveData& AnimationCurveData = DataModel->GetCurveData();
1628       Объявляет — const int32 TotalFloatCurveCount = AnimationCurveData.FloatCurves.Num();
1630       Если (TotalFloatCurveCount > 0)
1632         Перебор — for (const FFloatCurve& Curve : AnimationCurveData.FloatCurves)
1634           Вызывает PoseContainer.Curves.Add(FAnimCurveBase(Curve.GetName(), Curve.GetCurveTypeFlags()))
1639       Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
1641         Объявляет — TArray<float> CurveData;
1642         Вызывает CurveData.Reserve(TotalFloatCurveCount)
1644         Объявляет — FName NewPoseName = (InPoseNames && InPoseNames->IsValidIndex(PoseIndex))? (*InPoseNames)[PoseIndex] : GetUniquePoseName(this);
1646         Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
1648           Записывает в NewPose[TrackIndex] значение AnimSequence->GetDataModel()->GetBoneTrackTransform(TrackNames[TrackIndex], FFrameNumber(PoseIndex))
1651         Если (TotalFloatCurveCount > 0)
1656           Объявляет — FBlendedCurve SourceCurve;
1657           Вызывает AnimSequence->EvaluateCurveData(SourceCurve, FAnimExtractContext(PoseIndex*IntervalBetweenKeys), true)
1659           Вызывает SourceCurve.ForEachElement([&CurveData](const UE::Anim::FCurveElement& InElement) { CurveData.Add(InElement.Value); })
1663           Вызывает check(CurveData.Num() == PoseContainer.Curves.Num())
1667         Вызывает PoseContainer.AddOrUpdatePose(NewPoseName, NewPose, CurveData)
1670       Вызывает PostProcessData()
1674     Вызывает UE::Anim::GRegeneratedPoseAssets.Set(this)
1676     Записывает в SourceAnimationRawDataGUID значение GetSourceAnimationGuid()
```

<a id="sym-1316247"></a>

## UPoseAsset::CreatePoseFromAnimation::__anon3ed8459e0902

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1660 · function

```
UPoseAsset::CreatePoseFromAnimation::__anon3ed8459e0902(const UE::Anim::FCurveElement& InElement)
```

Лямбда AST · строки 1660–1662

```
1659 Захват лямбды — [&CurveData]
1661 Вызывает CurveData.Add(InElement.Value)
```

<a id="sym-1316248"></a>

## UPoseAsset::UpdatePoseFromAnimation

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1681 · function

```
void UPoseAsset::UpdatePoseFromAnimation(class UAnimSequence * AnimSequence)
```

AST · строки 1681–1710

```
1683 Если (AnimSequence)
1688   Объявляет — const TArray<FName> OldPoseNames = PoseContainer.PoseFNames;
1689   Объявляет — const bool bOldAdditive = bAdditivePose;
1690   Объявляет — int32 OldBasePoseIndex = BasePoseIndex;
1691   Вызывает CreatePoseFromAnimation(AnimSequence, &OldPoseNames)
1694   Если (bOldAdditive)
1696     Если (PoseContainer.Poses.IsValidIndex(OldBasePoseIndex) == false)
1699       Записывает в OldBasePoseIndex значение INDEX_NONE
1703     Вызывает ConvertToAdditivePose(OldBasePoseIndex)
1706   Вызывает PoseContainer.RebuildCurveIndexTable()
1708   Вызывает OnPoseListChanged.Broadcast()
```

<a id="sym-1316249"></a>

## UPoseAsset::ModifyPoseName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1712 · function

```
bool UPoseAsset::ModifyPoseName(FName OldPoseName,FName NewPoseName)
```

AST · строки 1712–1729

```
1714 Если (ContainsPose(NewPoseName))
1717   Возвращает false
1720 Если (FPoseData* PoseData = PoseContainer.FindPoseData(OldPoseName))
1722   Вызывает PoseContainer.RenamePose(OldPoseName, NewPoseName)
1723   Вызывает OnPoseListChanged.Broadcast()
1725   Возвращает true
1728 Возвращает false
```

<a id="sym-1316250"></a>

## UPoseAsset::DeletePoses

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1731 · function

```
int32 UPoseAsset::DeletePoses(TArray<FName> PoseNamesToDelete)
```

AST · строки 1731–1763

```
1733 Объявляет — int32 ItemsDeleted = 0;
1735 Перебор — for (const FName& PoseName : PoseNamesToDelete)
1737   Объявляет — int32 PoseIndexDeleted = PoseContainer.DeletePose(PoseName);
1738   Если (PoseIndexDeleted != INDEX_NONE)
1740     Операция — ++ItemsDeleted
1742     Если (BasePoseIndex == PoseIndexDeleted)
1744       Записывает в BasePoseIndex значение INDEX_NONE
1747     Иначе
1747       Если (BasePoseIndex > PoseIndexDeleted)
1749         Операция — --BasePoseIndex
1754 Если (ItemsDeleted)
1756   Вызывает BreakAnimationSequenceGUIDComparison()
1759 Вызывает PostProcessData()
1760 Вызывает OnPoseListChanged.Broadcast()
1762 Возвращает ItemsDeleted
```

<a id="sym-1316251"></a>

## UPoseAsset::DeleteCurves

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1765 · function

```
int32 UPoseAsset::DeleteCurves(TArray<FName> CurveNamesToDelete)
```

AST · строки 1765–1780

```
1767 Объявляет — int32 ItemsDeleted = 0;
1769 Перебор — for (const FName& CurveName : CurveNamesToDelete)
1771   Если (PoseContainer.DeleteCurve(CurveName))
1773     Операция — ++ItemsDeleted
1777 Вызывает OnPoseListChanged.Broadcast()
1779 Возвращает ItemsDeleted
```

<a id="sym-1316252"></a>

## UPoseAsset::ConvertToFullPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1782 · function

```
void UPoseAsset::ConvertToFullPose()
```

AST · строки 1782–1786

```
1784 Вызывает PoseContainer.ConvertToFullPose(GetSkeleton(), GetRetargetTransforms())
1785 Записывает в bAdditivePose значение false
```

<a id="sym-1316253"></a>

## UPoseAsset::ConvertToAdditivePose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1788 · function

```
void UPoseAsset::ConvertToAdditivePose(int32 NewBasePoseIndex)
```

AST · строки 1788–1802

```
1791 Вызывает check(NewBasePoseIndex == -1 || PoseContainer.Poses.IsValidIndex(NewBasePoseIndex))
1793 Записывает в BasePoseIndex значение NewBasePoseIndex
1795 Объявляет — TArray<FTransform> BasePose;
1796 Объявляет — TArray<float> BaseCurves;
1797 Вызывает GetBasePoseTransform(BasePose, BaseCurves)
1799 Вызывает PoseContainer.ConvertToAdditivePose(BasePose, BaseCurves)
1801 Записывает в bAdditivePose значение true
```

<a id="sym-1316254"></a>

## UPoseAsset::GetFullPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1804 · function

```
bool UPoseAsset::GetFullPose(int32 PoseIndex,TArray<FTransform> & OutTransforms) const
```

AST · строки 1804–1814

```
1806 Если (!PoseContainer.Poses.IsValidIndex(PoseIndex))
1808   Возвращает false
1812 Записывает в OutTransforms значение PoseContainer.Poses[PoseIndex].SourceLocalSpacePose
1813 Возвращает true
```

<a id="sym-1316255"></a>

## UPoseAsset::GetFullPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1816 · function

```
const TArray<FTransform> & UPoseAsset::GetFullPose(int32 PoseIndex) const
```

Границы Ctags · строки 1816–1825

```
1818 Если (PoseContainer.Poses.IsValidIndex(PoseIndex))
1820   Возвращает PoseContainer.Poses[PoseIndex].SourceLocalSpacePose
1823 Объявляет — static const TArray<FTransform> EmptyTransforms;
1824 Возвращает EmptyTransforms
```

<a id="sym-1316256"></a>

## UPoseAsset::GetRawPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1829 · function

```
bool UPoseAsset::GetRawPose(int32 PoseIndex,TArray<FTransform> & OutTransforms) const
```

AST · строки 1829–1839

```
1831 Если (!PoseContainer.Poses.IsValidIndex(PoseIndex))
1833   Возвращает false
1837 Записывает в OutTransforms значение PoseContainer.Poses[PoseIndex].LocalSpacePose
1838 Возвращает true
```

<a id="sym-1316257"></a>

## UPoseAsset::GetRawPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1841 · function

```
const TArray<FTransform> & UPoseAsset::GetRawPose(int32 PoseIndex) const
```

Границы Ctags · строки 1841–1850

```
1843 Если (PoseContainer.Poses.IsValidIndex(PoseIndex))
1845   Возвращает PoseContainer.Poses[PoseIndex].LocalSpacePose
1848 Объявляет — static const TArray<FTransform> EmptyTransforms;
1849 Возвращает EmptyTransforms
```

<a id="sym-1316258"></a>

## UPoseAsset::GetComponentSpaceTransform

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1854 · function

```
FTransform UPoseAsset::GetComponentSpaceTransform(FName BoneName,const TArray<FTransform> & LocalTransforms) const
```

AST · строки 1854–1880

```
1856 Объявляет — const FReferenceSkeleton& RefSkel = GetSkeleton()->GetReferenceSkeleton();
1859 Объявляет — FTransform ComponentSpaceTransform = FTransform::Identity;
1862 Объявляет — int32 BoneIndex = RefSkel.FindBoneIndex(BoneName);
1863 Цикл с условием — while (BoneIndex != INDEX_NONE)
1865   Записывает в BoneName значение RefSkel.GetBoneName(BoneIndex)
1866   Объявляет — int32 TrackIndex = GetTrackIndexByName(BoneName);
1870   Объявляет — FTransform BoneLocalTM = (TrackIndex != INDEX_NONE) ? LocalTransforms[TrackIndex] : RefSkel.GetRefBonePose()[BoneIndex];
1873   Записывает в ComponentSpaceTransform значение ComponentSpaceTransform * BoneLocalTM
1876   Записывает в BoneIndex значение RefSkel.GetParentIndex(BoneIndex)
1879 Возвращает ComponentSpaceTransform
```

<a id="sym-1316259"></a>

## UPoseAsset::GetLocalSpaceTransform

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1882 · function

```
const FTransform & UPoseAsset::GetLocalSpaceTransform(FName BoneName,int32 PoseIndex) const
```

Границы Ctags · строки 1882–1891

```
1884 Объявляет — const int32 TrackIdx = GetTrackIndexByName(BoneName);
1885 Если (!PoseContainer.Poses.IsValidIndex(PoseIndex) || TrackIdx == INDEX_NONE)
1887   Вызывает UE_LOGF(LogAnimation, Error, "Can't find bone with name %ls when trying to get local space transform", *BoneName.ToString())
1888   Возвращает FTransform::Identity
1890 Возвращает PoseContainer.Poses[PoseIndex].SourceLocalSpacePose[TrackIdx]
```

<a id="sym-1316260"></a>

## UPoseAsset::GetLocalSpaceTransform

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1893 · function

```
const FTransform & UPoseAsset::GetLocalSpaceTransform(int32 TrackIndex,int32 PoseIndex) const
```

Границы Ctags · строки 1893–1904

```
1895 Если (!PoseContainer.Poses.IsValidIndex(PoseIndex))
1897   Возвращает FTransform::Identity
1899 Если (!PoseContainer.Poses[PoseIndex].SourceLocalSpacePose.IsValidIndex(TrackIndex))
1901   Возвращает FTransform::Identity
1903 Возвращает PoseContainer.Poses[PoseIndex].SourceLocalSpacePose[TrackIndex]
```

<a id="sym-1316261"></a>

## UPoseAsset::ConvertSpace

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1906 · function

```
bool UPoseAsset::ConvertSpace(bool bNewAdditivePose,int32 NewBasePoseIndex)
```

AST · строки 1906–1914

```
1909 Записывает в bAdditivePose значение bNewAdditivePose
1910 Записывает в BasePoseIndex значение NewBasePoseIndex
1911 Вызывает PostProcessData()
1913 Возвращает true
```

<a id="sym-1316262"></a>

## UPoseAsset::GetPoseIndexByName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1917 · function

```
const int32 UPoseAsset::GetPoseIndexByName(const FName & InBasePoseName) const
```

AST · строки 1917–1928

```
1919 Цикл — for (int32 PoseIndex = 0; PoseIndex < PoseContainer.PoseFNames.Num(); ++PoseIndex)
1921   Если (PoseContainer.PoseFNames[PoseIndex] == InBasePoseName)
1923     Возвращает PoseIndex
1927 Возвращает INDEX_NONE
```

<a id="sym-1316263"></a>

## UPoseAsset::GetCurveIndexByName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1930 · function

```
const int32 UPoseAsset::GetCurveIndexByName(const FName & InCurveName) const
```

AST · строки 1930–1941

```
1932 Цикл — for (int32 TestIdx = 0; TestIdx < PoseContainer.Curves.Num(); TestIdx++)
1934   Объявляет — const FAnimCurveBase& Curve = PoseContainer.Curves[TestIdx];
1935   Если (Curve.GetName() == InCurveName)
1937     Возвращает TestIdx
1940 Возвращает INDEX_NONE
```

<a id="sym-1316264"></a>

## UPoseAsset::UpdateTrackBoneIndices

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1944 · function

```
void UPoseAsset::UpdateTrackBoneIndices()
```

AST · строки 1944–1959

```
1946 Объявляет — USkeleton* MySkeleton = GetSkeleton();
1947 Вызывает PoseContainer.TrackBoneIndices.Reset()
1948 Если (MySkeleton)
1950   Объявляет — const FReferenceSkeleton& RefSkeleton = MySkeleton->GetReferenceSkeleton();
1952   Вызывает PoseContainer.TrackBoneIndices.SetNumZeroed(PoseContainer.Tracks.Num())
1953   Цикл — for (int32 TrackIndex = 0; TrackIndex < PoseContainer.Tracks.Num(); ++TrackIndex)
1955     Объявляет — const FName& TrackName = PoseContainer.Tracks[TrackIndex];
1956     Записывает в PoseContainer.TrackBoneIndices[TrackIndex] значение RefSkeleton.FindBoneIndex(TrackName)
```

<a id="sym-1316265"></a>

## UPoseAsset::RemoveInvalidTracks

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1961 · function

```
bool UPoseAsset::RemoveInvalidTracks()
```

AST · строки 1961–1985

```
1963 Объявляет — const USkeleton* MySkeleton = GetSkeleton();
1964 Объявляет — const int32 InitialNumTracks = PoseContainer.Tracks.Num();
1966 Если (MySkeleton)
1968   Объявляет — const FReferenceSkeleton& RefSkeleton = MySkeleton->GetReferenceSkeleton();
1971   Цикл — for (int32 TrackIndex = 0; TrackIndex < PoseContainer.Tracks.Num(); ++TrackIndex)
1973     Объявляет — const FName& TrackName = PoseContainer.Tracks[TrackIndex];
1974     Объявляет — const int32 SkeletonTrackIndex = RefSkeleton.FindBoneIndex(TrackName);
1975     Если (SkeletonTrackIndex == INDEX_NONE)
1978       Вызывает PoseContainer.DeleteTrack(TrackIndex)
1979       Операция — --TrackIndex
1984 Возвращает InitialNumTracks != PoseContainer.Tracks.Num()
```

<a id="sym-1316266"></a>

## UPoseAsset::SetRetargetSourceAsset

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 1988 · function

```
void UPoseAsset::SetRetargetSourceAsset(USkeletalMesh * InRetargetSourceAsset)
```

AST с фрагментами · строки 1988–2002

```
1990 Если (InRetargetSourceAsset != nullptr && InRetargetSourceAsset->HasAnyFlags(RF_Transient))
1992   Вызывает UE_LOGF(LogAnimation, Error, "Error, Transient asset [%ls] can not be assigned as Retarget Source for Pose Asset [%ls]. Please, use a non transient asset as retarget surce." , *(InRetargetSourceAsset->GetFullName()) , *GetFullName())
1995   Вызывает ensure(false)
1996   Завершает вызов без значения
1999 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RetargetSourceAsset = InRetargetSourceAsset;
2001 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1316267"></a>

## UPoseAsset::ClearRetargetSourceAsset

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2004 · function

```
void UPoseAsset::ClearRetargetSourceAsset()
```

AST с фрагментами · строки 2004–2009

```
2006 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RetargetSourceAsset.Reset();
2008 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1316268"></a>

## UPoseAsset::GetRetargetSourceAsset

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2011 · function

```
const TSoftObjectPtr<USkeletalMesh> & UPoseAsset::GetRetargetSourceAsset() const
```

Границы Ctags с фрагментами · строки 2011–2016

```
2013 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RetargetSourceAsset;
2015 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1316269"></a>

## UPoseAsset::UpdateRetargetSourceAssetData

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2018 · function

```
void UPoseAsset::UpdateRetargetSourceAssetData()
```

AST с фрагментами · строки 2018–2033

```
2020 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS USkeletalMesh* SourceReferenceMesh = RetargetSourceAsset.LoadSynchronous();
2022 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const USkeleton* MySkeleton = GetSkeleton();
2025 Если (SourceReferenceMesh && MySkeleton)
2027   Вызывает FAnimationRuntime::MakeSkeletonRefPoseFromMesh(SourceReferenceMesh, MySkeleton, RetargetSourceAssetReferencePose)
2029 Иначе
2031   Вызывает RetargetSourceAssetReferencePose.Empty()
```

<a id="sym-1316270"></a>

## UPoseAsset::GetRetargetTransforms

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2036 · function

```
const TArray<FTransform> & UPoseAsset::GetRetargetTransforms() const
```

Границы Ctags · строки 2036–2055

```
2038 Если (RetargetSource.IsNone() && RetargetSourceAssetReferencePose.Num() > 0)
2040   Возвращает RetargetSourceAssetReferencePose
2042 Иначе
2044   Объявляет — const USkeleton* MySkeleton = GetSkeleton();
2045   Если (MySkeleton)
2047     Возвращает MySkeleton->GetRefLocalPoses(RetargetSource)
2049   Иначе
2051     Объявляет — static TArray<FTransform> EmptyTransformArray;
2052     Возвращает EmptyTransformArray
```

<a id="sym-1316271"></a>

## UPoseAsset::GetRetargetTransformsSourceName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2057 · function

```
FName UPoseAsset::GetRetargetTransformsSourceName() const
```

AST · строки 2057–2067

```
2059 Если (RetargetSource.IsNone() && RetargetSourceAssetReferencePose.Num() > 0)
2061   Возвращает GetOutermost()->GetFName()
2063 Иначе
2065   Возвращает RetargetSource
```

<a id="sym-1316272"></a>

## FPoseDataContainer::DeleteTrack

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2069 · function

```
void FPoseDataContainer::DeleteTrack(int32 TrackIndex)
```

AST · строки 2069–2079

```
2071 Вызывает Tracks.RemoveAt(TrackIndex)
2072 Перебор — for (FPoseData& Pose : Poses)
2074   Ветка препроцессора — #if WITH_EDITOR
2076     Вызывает Pose.SourceLocalSpacePose.RemoveAt(TrackIndex)
```

<a id="sym-1316273"></a>

## UPoseAsset::GetUniquePoseName

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2082 · function

```
FName UPoseAsset::GetUniquePoseName(UPoseAsset * PoseAsset)
```

AST · строки 2082–2095

```
2084 Вызывает check(PoseAsset)
2085 Объявляет — int32 NameIndex = 0;
2086 Объявляет — FName NewName;
2088 Тело цикла — do
2090   Записывает в NewName значение FName(*FString::Printf(TEXT("Pose_%d"), NameIndex++))
2088 Условие продолжения — (PoseAsset->ContainsPose(NewName))
2094 Возвращает NewName
```

<a id="sym-1316274"></a>

## UPoseAsset::GetSourceAnimationGuid

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2097 · function

```
FGuid UPoseAsset::GetSourceAnimationGuid() const
```

AST · строки 2097–2117

```
2099 Если (SourceAnimation)
2101   Объявляет — IAnimationDataModel::FGuidGenerationSettings Settings;
2102   Если (GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::AnimModelGuidGenerationSettings)
2104     Записывает в Settings.bIncludeTimingData значение false
2108   Если (UE::Anim::GRegeneratedPoseAssets.Get(this))
2110     Записывает в Settings.bIncludeTimingData значение true
2113   Возвращает SourceAnimation->GetDataModel()->GenerateGuid(Settings)
2116 Возвращает FGuid()
```

<a id="sym-1316275"></a>

## UPoseAsset::RemapTracksToNewSkeleton

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2119 · function

```
void UPoseAsset::RemapTracksToNewSkeleton(USkeleton * NewSkeleton,bool bConvertSpaces)
```

AST · строки 2119–2124

```
2121 Вызывает Super::RemapTracksToNewSkeleton(NewSkeleton, bConvertSpaces)
2123 Вызывает PostProcessData()
```

<a id="sym-1316276"></a>

## UPoseAsset::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2126 · function

```
bool UPoseAsset::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive)
```

AST · строки 2126–2135

```
2128 Вызывает Super::GetAllAnimationSequencesReferred(AnimationAssets, bRecursive)
2129 Если (SourceAnimation)
2131   Вызывает SourceAnimation->HandleAnimReferenceCollection(AnimationAssets, bRecursive)
2134 Возвращает AnimationAssets.Num() > 0
```

<a id="sym-1316277"></a>

## UPoseAsset::ReplaceReferredAnimations

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2137 · function

```
void UPoseAsset::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

AST · строки 2137–2148

```
2139 Вызывает Super::ReplaceReferredAnimations(ReplacementMap)
2140 Если (SourceAnimation)
2142   Объявляет — UAnimSequence* const* ReplacementAsset = (UAnimSequence*const*)ReplacementMap.Find(SourceAnimation);
2143   Если (ReplacementAsset)
2145     Записывает в SourceAnimation значение *ReplacementAsset
```

<a id="sym-1316278"></a>

## UPoseAsset::GetBasePoseTransform

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2152 · function

```
bool UPoseAsset::GetBasePoseTransform(TArray<FTransform> & OutBasePose,TArray<float> & OutBaseCurve) const
```

AST · строки 2152–2197

```
2154 Объявляет — int32 TotalNumTrack = PoseContainer.Tracks.Num();
2155 Вызывает OutBasePose.Reset(TotalNumTrack)
2157 Если (BasePoseIndex == -1)
2159   Вызывает OutBasePose.AddUninitialized(TotalNumTrack)
2161   Объявляет — USkeleton* MySkeleton = GetSkeleton();
2162   Если (MySkeleton)
2164     Цикл — for (int32 TrackIndex = 0; TrackIndex < PoseContainer.Tracks.Num(); ++TrackIndex)
2166       Объявляет — const FName& TrackName = PoseContainer.Tracks[TrackIndex];
2167       Записывает в OutBasePose[TrackIndex] значение PoseContainer.GetDefaultTransform(TrackName, MySkeleton, GetRetargetTransforms())
2170   Иначе
2172     Цикл — for (int32 TrackIndex = 0; TrackIndex < PoseContainer.Tracks.Num(); ++TrackIndex)
2174       Вызывает OutBasePose[TrackIndex].SetIdentity()
2179   Вызывает OutBaseCurve.AddZeroed(PoseContainer.Curves.Num())
2180   Вызывает check(OutBasePose.Num() == TotalNumTrack)
2181   Возвращает true
2183 Иначе
2183   Если (PoseContainer.Poses.IsValidIndex(BasePoseIndex))
2185     Ветка препроцессора — #if WITH_EDITOR
2186       Записывает в OutBasePose значение PoseContainer.Poses[BasePoseIndex].SourceLocalSpacePose
2187       Записывает в OutBaseCurve значение PoseContainer.Poses[BasePoseIndex].SourceCurveData
2188       Ветка препроцессора — #else
2189         Объявляет — TArray<FPoseAssetInfluenceForPose> Influences;
2190         Вызывает ConvertToFullPose(GetBasePoseIndex(), OutBasePose, Influences, OutBaseCurve)
2192     Вызывает check(OutBasePose.Num() == TotalNumTrack)
2193     Возвращает true
2196 Возвращает false
```

<a id="sym-1316279"></a>

## UPoseAsset::GetTrackInfluencesForPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2199 · function

```
bool UPoseAsset::GetTrackInfluencesForPose(const int32 PoseIndex,TArray<FPoseAssetInfluenceForPose> & OutInfluences) const
```

AST · строки 2199–2227

```
2201 Вызывает OutInfluences.Reset()
2204 Если (PoseIndex == BasePoseIndex && bAdditivePose)
2206   Возвращает true
2209 Если (!PoseContainer.Poses.IsValidIndex(PoseIndex))
2211   Возвращает false
2213 Цикл — for (int32 TrackIndex = 0; TrackIndex < PoseContainer.TrackPoseInfluenceIndices.Num(); ++TrackIndex)
2215   Объявляет — const FPoseAssetInfluences& Influences = PoseContainer.TrackPoseInfluenceIndices[TrackIndex];
2216   Перебор — for (const FPoseAssetInfluence& Influence : Influences.Influences)
2218     Если (Influence.PoseIndex == PoseIndex)
2220       Объявляет — const int32 TransformIndex = OutInfluences.Num();
2221       Вызывает OutInfluences.Emplace(TrackIndex, TransformIndex)
2222       Выходит из ближайшего цикла или switch — break;
2226 Возвращает true
```

<a id="sym-1316280"></a>

## UPoseAsset::GetTrackInfluencesForPoses

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2229 · function

```
bool UPoseAsset::GetTrackInfluencesForPoses(const TArrayView<const FPoseCurve> & InPoses,TArray<FPoseAssetInfluenceForPose> & OutInfluences) const
```

AST · строки 2229–2266

```
2231 Вызывает OutInfluences.Reset()
2233 Объявляет — TArray<bool> IncludePose;
2234 Вызывает IncludePose.AddZeroed(GetNumPoses())
2235 Перебор — for (const FPoseCurve& Pose : InPoses)
2237   Если (Pose.PoseIndex == BasePoseIndex)
2239     Переходит к следующей итерации — continue;
2241   Если (!PoseContainer.Poses.IsValidIndex(Pose.PoseIndex))
2243     Переходит к следующей итерации — continue;
2245   Если (!FAnimWeight::IsRelevant(FMath::Abs(Pose.Value)))
2247     Переходит к следующей итерации — continue;
2249   Записывает в IncludePose[Pose.PoseIndex] значение true
2252 Цикл — for (int32 TrackIndex = 0; TrackIndex < PoseContainer.TrackPoseInfluenceIndices.Num(); ++TrackIndex)
2254   Объявляет — const FPoseAssetInfluences& Influences = PoseContainer.TrackPoseInfluenceIndices[TrackIndex];
2255   Перебор — for (const FPoseAssetInfluence& Influence : Influences.Influences)
2257     Если (IncludePose.IsValidIndex(Influence.PoseIndex) && IncludePose[Influence.PoseIndex])
2259       Объявляет — const int32 TransformIndex = OutInfluences.Num();
2260       Вызывает OutInfluences.Emplace(TrackIndex, TransformIndex)
2261       Выходит из ближайшего цикла или switch — break;
2265 Возвращает true
```

<a id="sym-1316281"></a>

## UPoseAsset::ConvertToFullPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2268 · function

```
bool UPoseAsset::ConvertToFullPose(const int32 PoseIndex,TArray<FTransform> & OutFullPose,TArray<FPoseAssetInfluenceForPose> & OutInfluences,TArray<float> & OutFullCurves) const
```

AST · строки 2268–2273

```
2270 Возвращает ConvertToFullPose(PoseIndex, OutFullPose, OutInfluences) && ConvertToFullPose(PoseIndex, OutFullCurves)
```

<a id="sym-1316282"></a>

## UPoseAsset::ConvertToFullPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2275 · function

```
bool UPoseAsset::ConvertToFullPose(const int32 PoseIndex,TArray<FTransform> & OutFullPose,TArray<FPoseAssetInfluenceForPose> & OutInfluences) const
```

AST · строки 2275–2317

```
2277 Если (!GetTrackInfluencesForPose(PoseIndex, OutInfluences))
2279   Возвращает false
2282 Если (PoseIndex == BasePoseIndex || !bAdditivePose)
2284   Записывает в OutFullPose значение PoseContainer.Poses[PoseIndex].LocalSpacePose
2286 Иначе
2286   Если (BasePoseIndex == INDEX_NONE)
2288     Объявляет — const TArray<FTransform>& AdditivePose = PoseContainer.Poses[PoseIndex].LocalSpacePose;
2289     Объявляет — const TArray<FTransform>& RetargetTransforms = GetRetargetTransforms();
2291     Вызывает OutFullPose.Reset()
2292     Вызывает OutFullPose.Reserve(OutInfluences.Num())
2294     Перебор — for (const FPoseAssetInfluenceForPose& Influence : OutInfluences)
2296       Объявляет — const FTransform& BaseTransform = PoseContainer.GetDefaultTransform(Influence.TrackIndex, RetargetTransforms);
2297       Объявляет — FTransform& BoneTransform = OutFullPose.Add_GetRef(BaseTransform);
2298       Вызывает BlendFromIdentityAndAccumulateAdditively_Custom(BoneTransform, AdditivePose[Influence.BoneTransformIndex], 1)
2301   Иначе
2303     Объявляет — const TArray<FTransform>& AdditivePose = PoseContainer.Poses[PoseIndex].LocalSpacePose;
2304     Объявляет — const TArray<FTransform>& BasePose = PoseContainer.Poses[BasePoseIndex].LocalSpacePose;
2306     Вызывает OutFullPose.Reset()
2307     Вызывает OutFullPose.Reserve(OutInfluences.Num())
2309     Перебор — for (const FPoseAssetInfluenceForPose& Influence : OutInfluences)
2311       Объявляет — FTransform& BoneTransform = OutFullPose.Add_GetRef(BasePose[Influence.TrackIndex]);
2312       Вызывает BlendFromIdentityAndAccumulateAdditively_Custom(BoneTransform, AdditivePose[Influence.BoneTransformIndex], 1)
2316 Возвращает true
```

<a id="sym-1316283"></a>

## UPoseAsset::ConvertToFullPose

Source/Runtime/Engine/Private/Animation/PoseAsset.cpp, строка 2319 · function

```
bool UPoseAsset::ConvertToFullPose(const int32 PoseIndex,TArray<float> & OutFullCurves) const
```

AST · строки 2319–2340

```
2321 Если (PoseIndex == BasePoseIndex || BasePoseIndex == INDEX_NONE || !bAdditivePose)
2323   Записывает в OutFullCurves значение PoseContainer.Poses[PoseIndex].CurveData
2325 Иначе
2327   Объявляет — const TArray<float>& BaseCurves = PoseContainer.Poses[BasePoseIndex].CurveData;
2328   Объявляет — const TArray<float>& AdditiveCurves = PoseContainer.Poses[PoseIndex].CurveData;
2329   Вызывает check(BaseCurves.Num() == AdditiveCurves.Num())
2330   Вызывает OutFullCurves.Reset()
2331   Вызывает OutFullCurves.Reserve(BaseCurves.Num())
2333   Цикл — for (int32 CurveIndex = 0; CurveIndex < BaseCurves.Num(); ++CurveIndex)
2335     Вызывает OutFullCurves.Add(BaseCurves[CurveIndex] + AdditiveCurves[CurveIndex])
2339 Возвращает true
```

<a id="sym-1316284"></a>

## FPreviewAssetAttachContainer::AddAttachedObject

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 7 · function

```
void FPreviewAssetAttachContainer::AddAttachedObject(UObject * AttachObject,FName AttachPointName)
```

AST · строки 7–13

```
9 Объявляет — FPreviewAttachedObjectPair Pair;
10 Записывает в Pair.AttachedTo значение AttachPointName
11 Вызывает Pair.SetAttachedObject(AttachObject)
12 Вызывает AttachedObjects.Add( Pair )
```

<a id="sym-1316285"></a>

## FPreviewAssetAttachContainer::AddUniqueAttachedObject

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 15 · function

```
void FPreviewAssetAttachContainer::AddUniqueAttachedObject(UObject * AttachObject,FName AttachPointName)
```

AST · строки 15–29

```
17 Перебор — for (const FPreviewAttachedObjectPair& AttachedObject : AttachedObjects)
19   Если (AttachedObject.GetAttachedObject() == AttachObject && AttachedObject.AttachedTo == AttachPointName)
21     Завершает вызов без значения
25 Объявляет — FPreviewAttachedObjectPair Pair;
26 Записывает в Pair.AttachedTo значение AttachPointName
27 Вызывает Pair.SetAttachedObject(AttachObject)
28 Вызывает AttachedObjects.Add(Pair)
```

<a id="sym-1316286"></a>

## FPreviewAssetAttachContainer::RemoveAttachedObject

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 31 · function

```
void FPreviewAssetAttachContainer::RemoveAttachedObject(UObject * ObjectToRemove,FName AttachName)
```

AST · строки 31–43

```
33 Цикл — for( int i = AttachedObjects.Num() - 1; i >= 0; --i )
35   Объявляет — FPreviewAttachedObjectPair& Pair = AttachedObjects[i];
37   Если ( Pair.GetAttachedObject() == ObjectToRemove && Pair.AttachedTo == AttachName )
39     Вызывает AttachedObjects.RemoveAtSwap( i, EAllowShrinking::No)
40     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1316287"></a>

## FPreviewAssetAttachContainer::GetAttachedObjectByAttachName

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 45 · function

```
UObject * FPreviewAssetAttachContainer::GetAttachedObjectByAttachName(FName AttachName) const
```

AST · строки 45–55

```
47 Цикл — for( int i = 0; i < AttachedObjects.Num(); ++i )
49   Если ( AttachedObjects[i].AttachedTo == AttachName )
51     Возвращает AttachedObjects[i].GetAttachedObject()
54 Возвращает NULL
```

<a id="sym-1316288"></a>

## FPreviewAssetAttachContainer::ClearAllAttachedObjects

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 57 · function

```
void FPreviewAssetAttachContainer::ClearAllAttachedObjects()
```

Передаёт управление AttachedObjects.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает AttachedObjects.Empty()
```

<a id="sym-1316289"></a>

## FPreviewAssetAttachContainer::Num

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 62 · function

```
int32 FPreviewAssetAttachContainer::Num() const
```

Возвращает результат AttachedObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает AttachedObjects.Num()
```

<a id="sym-1316290"></a>

## FPreviewAssetAttachContainer::operator []

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 67 · function

```
FPreviewAttachedObjectPair & FPreviewAssetAttachContainer::operator [](int32 i)
```

Возвращает результат индексирования AttachedObjects значением i. Проверка допустимости индекса внутри оператора [] зависит от типа AttachedObjects.

Границы Ctags · строки 67–70

```
69 Возвращает AttachedObjects[i]
```

<a id="sym-1316291"></a>

## FPreviewAssetAttachContainer::operator []

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 72 · function

```
const FPreviewAttachedObjectPair & FPreviewAssetAttachContainer::operator [](int32 i) const
```

Возвращает результат индексирования AttachedObjects значением i. Проверка допустимости индекса внутри оператора [] зависит от типа AttachedObjects.

Границы Ctags · строки 72–75

```
74 Возвращает AttachedObjects[i]
```

<a id="sym-1316292"></a>

## FPreviewAssetAttachContainer::CreateConstIterator

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 77 · function

```
TConstIterator FPreviewAssetAttachContainer::CreateConstIterator() const
```

Возвращает результат AttachedObjects.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает AttachedObjects.CreateConstIterator()
```

<a id="sym-1316293"></a>

## FPreviewAssetAttachContainer::CreateIterator

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 82 · function

```
TIterator FPreviewAssetAttachContainer::CreateIterator()
```

Возвращает результат AttachedObjects.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает AttachedObjects.CreateIterator()
```

<a id="sym-1316294"></a>

## FPreviewAssetAttachContainer::RemoveAtSwap

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 87 · function

```
void FPreviewAssetAttachContainer::RemoveAtSwap(int32 Index,EAllowShrinking AllowShrinking)
```

Передаёт управление AttachedObjects.RemoveAtSwap с аргументами  Index, AllowShrinking . Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает AttachedObjects.RemoveAtSwap( Index, AllowShrinking )
```

<a id="sym-1316295"></a>

## FPreviewAssetAttachContainer::RemoveAtSwap

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 92 · function

```
void FPreviewAssetAttachContainer::RemoveAtSwap(int32 Index,int32 Count,EAllowShrinking AllowShrinking)
```

Передаёт управление AttachedObjects.RemoveAtSwap с аргументами  Index, Count, AllowShrinking . Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает AttachedObjects.RemoveAtSwap( Index, Count, AllowShrinking )
```

<a id="sym-1316296"></a>

## FPreviewAssetAttachContainer::SaveAttachedObjectsFromDeprecatedProperties

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 97 · function

```
void FPreviewAssetAttachContainer::SaveAttachedObjectsFromDeprecatedProperties()
```

AST · строки 97–103

```
99 Перебор — for (FPreviewAttachedObjectPair& Pair : AttachedObjects)
101   Вызывает Pair.SaveAttachedObjectFromDeprecatedProperty()
```

<a id="sym-1316297"></a>

## FPreviewAssetAttachContainer::ValidatePreviewAttachedObjects

Source/Runtime/Engine/Private/Animation/PreviewAssetAttachComponent.cpp, строка 105 · function

```
int32 FPreviewAssetAttachContainer::ValidatePreviewAttachedObjects()
```

AST · строки 105–121

```
107 Объявляет — int32 NumBrokenAssets = 0;
109 Цикл — for (int32 i = AttachedObjects.Num() - 1; i >= 0; --i)
111   Объявляет — FPreviewAttachedObjectPair& PreviewAttachedObject = AttachedObjects[i];
113   Если (!PreviewAttachedObject.GetAttachedObject())
115     Вызывает AttachedObjects.RemoveAtSwap(i)
116     Операция — ++NumBrokenAssets
120 Возвращает NumBrokenAssets
```

<a id="sym-1316298"></a>

## UPreviewCollectionInterface::UPreviewCollectionInterface

Source/Runtime/Engine/Private/Animation/PreviewCollectionInterface.cpp, строка 8 · function

```
UPreviewCollectionInterface::UPreviewCollectionInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1316299"></a>

## UPreviewMeshCollection::GetPreviewSkeletalMeshes

Source/Runtime/Engine/Private/Animation/PreviewMeshCollection.cpp, строка 7 · function

```
void UPreviewMeshCollection::GetPreviewSkeletalMeshes(TArray<USkeletalMesh * > & OutList,TArray<TSubclassOf<UAnimInstance>> & OutAnimBP) const
```

AST · строки 7–34

```
9 Вызывает OutList.Empty()
10 Вызывает OutAnimBP.Empty()
12 Цикл — for (int32 MeshIndex = 0; MeshIndex < SkeletalMeshes.Num(); ++MeshIndex)
14   Объявляет — const FPreviewMeshCollectionEntry& Entry = SkeletalMeshes[MeshIndex];
17   Если (Entry.SkeletalMesh.LoadSynchronous())
19     Вызывает OutList.Add(Entry.SkeletalMesh.Get())
20     Объявляет — TSubclassOf<UAnimInstance> SubClass = nullptr;
22     Если (Entry.AnimBlueprint.LoadSynchronous())
24       Объявляет — const UAnimBlueprint* AnimBP = Entry.AnimBlueprint.Get();
25       Если (UClass* AnimInstanceClass = Cast<UClass>(AnimBP->GeneratedClass))
27         Записывает в SubClass значение AnimInstanceClass
31     Вызывает OutAnimBP.Add(SubClass)
```

<a id="sym-1316300"></a>

## FReferenceSkeletonModifier::FReferenceSkeletonModifier

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 10 · function

```
FReferenceSkeletonModifier::FReferenceSkeletonModifier(USkeleton * InSkeleton)
```

AST · строки 10–13

```
11 Инициализирует — : RefSkeleton(InSkeleton->ReferenceSkeleton), Skeleton(InSkeleton)
13 Пустое тело функции.
```

<a id="sym-1316301"></a>

## FReferenceSkeletonModifier::~FReferenceSkeletonModifier

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 15 · function

```
FReferenceSkeletonModifier::~FReferenceSkeletonModifier()
```

Передаёт управление RefSkeleton.RebuildRefSkeleton с аргументами Skeleton, true. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает RefSkeleton.RebuildRefSkeleton(Skeleton, true)
```

<a id="sym-1316302"></a>

## FReferenceSkeletonModifier::UpdateRefPoseTransform

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 20 · function

```
void FReferenceSkeletonModifier::UpdateRefPoseTransform(const int32 BoneIndex,const FTransform & BonePose)
```

Передаёт управление RefSkeleton.UpdateRefPoseTransform с аргументами BoneIndex, BonePose. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает RefSkeleton.UpdateRefPoseTransform(BoneIndex, BonePose)
```

<a id="sym-1316303"></a>

## FReferenceSkeletonModifier::Add

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 25 · function

```
void FReferenceSkeletonModifier::Add(const FMeshBoneInfo & BoneInfo,const FTransform & BonePose,const bool bAllowMultipleRoots)
```

AST · строки 25–29

```
27 Объявляет — TGuardValue OperationGuard(RefSkeleton.bOnlyOneRootAllowed, !bAllowMultipleRoots);
28 Вызывает RefSkeleton.Add(BoneInfo, BonePose)
```

<a id="sym-1316304"></a>

## FReferenceSkeletonModifier::Remove

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 31 · function

```
void FReferenceSkeletonModifier::Remove(const FName & BoneName,const bool bRemoveChildren)
```

Передаёт управление RefSkeleton.Remove с аргументами BoneName, bRemoveChildren. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает RefSkeleton.Remove(BoneName, bRemoveChildren)
```

<a id="sym-1316305"></a>

## FReferenceSkeletonModifier::Rename

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 36 · function

```
void FReferenceSkeletonModifier::Rename(const FName & InOldName,const FName & InNewName)
```

Передаёт управление RefSkeleton.Rename с аргументами InOldName, InNewName. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает RefSkeleton.Rename(InOldName, InNewName)
```

<a id="sym-1316306"></a>

## FReferenceSkeletonModifier::SetParent

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 41 · function

```
int32 FReferenceSkeletonModifier::SetParent(const FName & InBoneName,const FName & InParentName,const bool bAllowMultipleRoots)
```

AST · строки 41–45

```
43 Объявляет — TGuardValue OperationGuard(RefSkeleton.bOnlyOneRootAllowed, !bAllowMultipleRoots);
44 Возвращает RefSkeleton.SetParent(InBoneName, InParentName)
```

<a id="sym-1316307"></a>

## FReferenceSkeletonModifier::FindBoneIndex

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 47 · function

```
int32 FReferenceSkeletonModifier::FindBoneIndex(const FName & BoneName) const
```

Возвращает результат RefSkeleton.FindRawBoneIndex с аргументами BoneName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает RefSkeleton.FindRawBoneIndex(BoneName)
```

<a id="sym-1316308"></a>

## FReferenceSkeletonModifier::GetRefBoneInfo

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 52 · function

```
const TArray<FMeshBoneInfo> & FReferenceSkeletonModifier::GetRefBoneInfo() const
```

Возвращает результат RefSkeleton.GetRawRefBoneInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–55

```
54 Возвращает RefSkeleton.GetRawRefBoneInfo()
```

<a id="sym-1316309"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 57 · function

```
FArchive & operator <<(FArchive & Ar,FMeshBoneInfo & F)
```

Границы Ctags · строки 57–82

```
59 Операция — Ar << F.Name << F.ParentIndex
61 Если (Ar.IsLoading() && (Ar.UEVer() < VER_UE4_REFERENCE_SKELETON_REFACTOR))
63   Объявляет — FColor DummyColor = FColor::White;
64   Операция — Ar << DummyColor
67 Ветка препроцессора — #if WITH_EDITORONLY_DATA
68   Если (Ar.UEVer() >= VER_UE4_STORE_BONE_EXPORT_NAMES)
70     Если (!Ar.IsCooking() && !Ar.IsFilterEditorOnly())
72       Операция — Ar << F.ExportName
75   Иначе
77     Записывает в F.ExportName значение F.Name.ToString()
81 Возвращает Ar
```

<a id="sym-1316310"></a>

## GetComponentSpaceTransform

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 87 · function

```
FTransform GetComponentSpaceTransform(TArray<uint8> & ComponentSpaceFlags,TArray<FTransform> & ComponentSpaceTransforms,FReferenceSkeleton & RefSkeleton,int32 TargetIndex)
```

AST · строки 87–98

```
89 Объявляет — FTransform& This = ComponentSpaceTransforms[TargetIndex];
91 Если (!ComponentSpaceFlags[TargetIndex])
93   Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(TargetIndex);
94   Обновляет This операцией *= с GetComponentSpaceTransform(ComponentSpaceFlags, ComponentSpaceTransforms, RefSkeleton, ParentIndex)
95   Записывает в ComponentSpaceFlags[TargetIndex] значение 1
97 Возвращает This
```

<a id="sym-1316311"></a>

## FReferenceSkeleton::Remove

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 100 · function

```
void FReferenceSkeleton::Remove(const FName InBoneName,const bool bRemoveChildren)
```

AST · строки 100–201

```
102 Объявляет — const int32 RawBoneIndex = FindRawBoneIndex(InBoneName);
103 Если (RawBoneIndex == INDEX_NONE)
105   Вызывает UE_LOGF(LogAnimation, Error, "Remove: '%ls' not found.", *InBoneName.ToString())
106   Завершает вызов без значения
109 Объявляет — const FMeshBoneInfo& BoneInfo = RawRefBoneInfo[RawBoneIndex];
110 Объявляет — const int32 RawParentIndex = BoneInfo.ParentIndex;
113 Если (RawParentIndex == INDEX_NONE)
116   Объявляет — const int32 NumRoots = Algo::CountIf(RawRefBoneInfo, [](const FMeshBoneInfo& BoneInfo) { return BoneInfo.ParentIndex == INDEX_NONE; });
117   Если (NumRoots == 1)
119     Вызывает UE_LOGF(LogAnimation, Error, "Remove: cannot remove root bone as it's the only one in the hierarchy.")
120     Завершает вызов без значения
125 Вызывает checkSlow((RawRefBoneInfo.Num() == RawRefBonePose.Num()) && (RawRefBoneInfo.Num() == RawNameToIndexMap.Num()))
128 Объявляет — TArray<int32> Children;
129 Вызывает GetRawDirectChildBones(RawBoneIndex, Children)
130 Вызывает Children.Sort([](const int32 Index0, const int32 Index1) {return Index0 > Index1;} )
133 Объявляет — auto ReIndexBones = [this, RawBoneIndex, RawParentIndex](const bool bUpdateParent) { for (int32 NextIndex=RawBoneIndex+1; NextIndex < GetRawBoneNum(); NextIndex++) { FMeshBoneInfo& Bone = RawRefBoneInfo[NextIndex]; // update parent if (Bone.ParentIndex > RawBoneIndex) { Bone.ParentIndex -= 1; } else if (bUpdateParent && (Bone.ParentIndex == RawBoneIndex)) { Bone.ParentIndex = RawParentIndex; } // update cached index RawNameToIndexMap[Bone.Name] -= 1; } };
154 Если (bRemoveChildren)
157   Перебор — for (const int32 ChildIndex: Children)
159     Вызывает Remove(RawRefBoneInfo[ChildIndex].Name, bRemoveChildren)
163   Вызывает ReIndexBones(false)
166   Вызывает RawRefBonePose.RemoveAt(RawBoneIndex, 1)
167   Вызывает RawRefBoneInfo.RemoveAt(RawBoneIndex, 1)
168   Вызывает RawNameToIndexMap.Remove(InBoneName)
170   Завершает вызов без значения
176 Объявляет — FTransform ParentGlobal = FTransform::Identity;
177 Объявляет — int32 ParentIndex = RawParentIndex;
178 Цикл с условием — while (ParentIndex > INDEX_NONE)
180   Записывает в ParentGlobal значение ParentGlobal * RawRefBonePose[ParentIndex]
181   Операция — ParentIndex--
185 Объявляет — const FTransform BoneGlobal = RawRefBonePose[RawBoneIndex] * ParentGlobal;
188 Перебор — for (const int32 ChildIndex: Children)
190   Объявляет — const FTransform ChildrenGlobal = RawRefBonePose[ChildIndex] * BoneGlobal;
191   Записывает в RawRefBonePose[ChildIndex] значение ChildrenGlobal.GetRelativeTransform(ParentGlobal)
195 Вызывает ReIndexBones(true)
198 Вызывает RawRefBonePose.RemoveAt(RawBoneIndex, 1)
199 Вызывает RawRefBoneInfo.RemoveAt(RawBoneIndex, 1)
200 Вызывает RawNameToIndexMap.Remove(InBoneName)
```

<a id="sym-1316312"></a>

## FReferenceSkeleton::Remove::__anon38c1c05b0102

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 116 · function

```
FReferenceSkeleton::Remove::__anon38c1c05b0102(const FMeshBoneInfo& BoneInfo)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Возвращает BoneInfo.ParentIndex == INDEX_NONE
```

<a id="sym-1316313"></a>

## FReferenceSkeleton::Remove::__anon38c1c05b0202

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 130 · function

```
FReferenceSkeleton::Remove::__anon38c1c05b0202(const int32 Index0, const int32 Index1)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Возвращает Index0 > Index1
```

<a id="sym-1316314"></a>

## FReferenceSkeleton::Remove::__anon38c1c05b0302

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 134 · function

```
FReferenceSkeleton::Remove::__anon38c1c05b0302(const bool bUpdateParent)
```

Лямбда AST · строки 134–152

```
133 Захват лямбды — [this, RawBoneIndex, RawParentIndex]
135 Цикл — for (int32 NextIndex=RawBoneIndex+1; NextIndex < GetRawBoneNum(); NextIndex++)
137   Объявляет — FMeshBoneInfo& Bone = RawRefBoneInfo[NextIndex];
140   Если (Bone.ParentIndex > RawBoneIndex)
142     Обновляет Bone.ParentIndex операцией -= с 1
144   Иначе
144     Если (bUpdateParent && (Bone.ParentIndex == RawBoneIndex))
146       Записывает в Bone.ParentIndex значение RawParentIndex
150   Обновляет RawNameToIndexMap[Bone.Name] операцией -= с 1
```

<a id="sym-1316315"></a>

## FReferenceSkeleton::Rename

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 203 · function

```
void FReferenceSkeleton::Rename(const FName InBoneName,const FName InNewName)
```

AST · строки 203–220

```
205 Объявляет — const int32 RawBoneIndex = FindRawBoneIndex(InBoneName);
206 Объявляет — const bool bCaseSensitiveOnly = InBoneName == InNewName && !InBoneName.IsEqual(InNewName, ENameCase::CaseSensitive);
207 Объявляет — const int32 RawNewBoneIndex = bCaseSensitiveOnly ? INDEX_NONE : FindRawBoneIndex(InNewName);
208 Если (RawBoneIndex == INDEX_NONE || RawNewBoneIndex != INDEX_NONE)
210   Завершает вызов без значения
213 Объявляет — FMeshBoneInfo& BoneInfo = RawRefBoneInfo[RawBoneIndex];
214 Записывает в BoneInfo.Name значение InNewName
215 Ветка препроцессора — #if WITH_EDITORONLY_DATA
216   Записывает в BoneInfo.ExportName значение BoneInfo.Name.ToString()
218 Вызывает RawNameToIndexMap.Remove(InBoneName)
219 Вызывает RawNameToIndexMap.Add(InNewName, RawBoneIndex)
```

<a id="sym-1316316"></a>

## FReferenceSkeletonLocals::FHierarchy::FHierarchy

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 233 · function

```
FReferenceSkeletonLocals::FHierarchy::FHierarchy(const FReferenceSkeleton & InRefSkeleton)
```

AST · строки 233–277

```
235 Объявляет — const TArray<FMeshBoneInfo>& Infos = InRefSkeleton.GetRawRefBoneInfo();
236 Объявляет — const int32 NumBones = Infos.Num();
237 Если (NumBones > 0)
239   Объявляет — const TArray<FTransform>& Poses = InRefSkeleton.GetRawRefBonePose();
241   Вызывает Elements.Reserve(NumBones)
242   Вызывает Transforms.Reserve(NumBones)
243   Объявляет — TBitArray<> TransformCached(false, NumBones);
246   Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
248     Объявляет — FElement NewElement({ Index, nullptr, {} });
249     Вызывает Elements.Emplace(MoveTemp(NewElement))
250     Вызывает Transforms.Add(Poses[Index])
254   Объявляет — auto GetGlobalTransform = [this, &TransformCached](const FElement& Element, auto&& GetGlobalTransformArg) { if (TransformCached[Element.RawIndex]) { return Transforms[Element.RawIndex]; } if (Element.Parent) { Transforms[Element.RawIndex] *= GetGlobalTransformArg(*Element.Parent, GetGlobalTransformArg); Transforms[Element.RawIndex].NormalizeRotation(); } TransformCached[Element.RawIndex] = true; return Transforms[Element.RawIndex]; };
271   Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
273     Вызывает SetParent(Index, Infos[Index].ParentIndex)
274     Вызывает GetGlobalTransform(Elements[Index], GetGlobalTransform)
```

<a id="sym-1316317"></a>

## FReferenceSkeletonLocals::FHierarchy::FHierarchy::__anon38c1c05b0402

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 255 · function

```
FReferenceSkeletonLocals::FHierarchy::FHierarchy::__anon38c1c05b0402(const FElement& Element, auto&& GetGlobalTransformArg)
```

Лямбда AST · строки 255–269

```
254 Захват лямбды — [this, &TransformCached]
256 Если (TransformCached[Element.RawIndex])
258   Возвращает Transforms[Element.RawIndex]
261 Если (Element.Parent)
263   Обновляет Transforms[Element.RawIndex] операцией *= с GetGlobalTransformArg(*Element.Parent, GetGlobalTransformArg)
264   Вызывает Transforms[Element.RawIndex].NormalizeRotation()
267 Записывает в TransformCached[Element.RawIndex] значение true
268 Возвращает Transforms[Element.RawIndex]
```

<a id="sym-1316318"></a>

## FReferenceSkeletonLocals::FHierarchy::SetParent

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 280 · function

```
void FReferenceSkeletonLocals::FHierarchy::SetParent(const int32 InChildIndex,const int32 InParentIndex)
```

AST · строки 280–298

```
282 Вызывает check(Elements.IsValidIndex(InChildIndex))
283 Вызывает check(InParentIndex >= INDEX_NONE && InParentIndex < Elements.Num())
285 Объявляет — FElement& Child = Elements[InChildIndex];
286 Если (Child.Parent)
288   Вызывает Child.Parent->Children.Remove(&Child)
289   Записывает в Child.Parent значение nullptr
292 Если (Elements.IsValidIndex(InParentIndex))
294   Объявляет — FElement& Parent = Elements[InParentIndex];
295   Записывает в Child.Parent значение &Parent
296   Вызывает Parent.Children.Add(&Child)
```

<a id="sym-1316319"></a>

## FReferenceSkeletonLocals::FHierarchy::GetNewToOldIndexes

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 301 · function

```
void FReferenceSkeletonLocals::FHierarchy::GetNewToOldIndexes(TArray<int32> & OutMapping)
```

AST · строки 301–356

```
303 Вызывает OutMapping.Reset(0)
303 Вызывает OutMapping.Reserve(Elements.Num())
305 Объявляет — TBitArray<> Visited(false, Elements.Num());
307 Объявляет — auto ElementToIndex = [this, &Visited, &OutMapping](const FElement& Element, auto&& ElementToIndexArg) -> void { // make sure the parent is added first if (Element.Parent && !Visited[Element.Parent->RawIndex]) { ElementToIndexArg(*Element.Parent, ElementToIndexArg); } // add the element if (!Visited[Element.RawIndex]) { OutMapping.Add(Element.RawIndex); Visited[Element.RawIndex] = true; } // add it's direct children for (const FElement* Child: Element.Children) { if (!Visited[Child->RawIndex]) { OutMapping.Add(Child->RawIndex); Visited[Child->RawIndex] = true; } } // recurse for (const FElement* Child: Element.Children) { ElementToIndexArg(*Child, ElementToIndexArg); } };
341 Объявляет — const int32 FirstRoot = Elements.IndexOfByPredicate([](const FElement& Element) { return Element.Parent == nullptr; });
346 Если (ensure(FirstRoot != INDEX_NONE))
348   Вызывает ElementToIndex(Elements[FirstRoot], ElementToIndex)
352 Перебор — for (const FElement& Element: Elements)
354   Вызывает ElementToIndex(Element, ElementToIndex)
```

<a id="sym-1316320"></a>

## FReferenceSkeletonLocals::FHierarchy::GetNewToOldIndexes::__anon38c1c05b0502

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 308 · function

```
void FReferenceSkeletonLocals::FHierarchy::GetNewToOldIndexes::__anon38c1c05b0502(const FElement& Element, auto&& ElementToIndexArg)
```

Лямбда AST · строки 308–337

```
307 Захват лямбды — [this, &Visited, &OutMapping]
310 Если (Element.Parent && !Visited[Element.Parent->RawIndex])
312   Вызывает ElementToIndexArg(*Element.Parent, ElementToIndexArg)
316 Если (!Visited[Element.RawIndex])
318   Вызывает OutMapping.Add(Element.RawIndex)
319   Записывает в Visited[Element.RawIndex] значение true
323 Перебор — for (const FElement* Child: Element.Children)
325   Если (!Visited[Child->RawIndex])
327     Вызывает OutMapping.Add(Child->RawIndex)
328     Записывает в Visited[Child->RawIndex] значение true
333 Перебор — for (const FElement* Child: Element.Children)
335   Вызывает ElementToIndexArg(*Child, ElementToIndexArg)
```

<a id="sym-1316321"></a>

## FReferenceSkeletonLocals::FHierarchy::GetNewToOldIndexes::__anon38c1c05b0602

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 342 · function

```
FReferenceSkeletonLocals::FHierarchy::GetNewToOldIndexes::__anon38c1c05b0602(const FElement& Element)
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — []
343 Возвращает Element.Parent == nullptr
```

<a id="sym-1316322"></a>

## FReferenceSkeleton::SetParent

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 363 · function

```
int32 FReferenceSkeleton::SetParent(const FName InBoneName,const FName InParentName)
```

AST · строки 363–467

```
365 Если (InBoneName == InParentName)
367   Возвращает INDEX_NONE
370 Объявляет — const int32 BoneIndex = FindRawBoneIndex(InBoneName);
371 Если (BoneIndex == INDEX_NONE)
373   Вызывает UE_LOGF(LogAnimation, Error, "SetParent: bone '%ls' not found.", *InBoneName.ToString())
374   Возвращает INDEX_NONE
377 Объявляет — const int32 NewParentIndex = FindRawBoneIndex(InParentName);
378 Если (NewParentIndex == INDEX_NONE && InParentName != NAME_None)
380   Вызывает UE_LOGF(LogAnimation, Error, "SetParent: parent bone '%ls' not found.", *InParentName.ToString())
381   Возвращает INDEX_NONE
384 Если (RawRefBoneInfo[BoneIndex].ParentIndex == NewParentIndex)
386   Возвращает INDEX_NONE
389 Объявляет — auto GetParentIndex = [&](const int32 InBoneIndex) -> int32 { return RawRefBoneInfo.IsValidIndex(InBoneIndex) ? RawRefBoneInfo[InBoneIndex].ParentIndex : INDEX_NONE; };
394 Объявляет — int32 ParentParentIndex = GetParentIndex(NewParentIndex);
395 Цикл с условием — while (ParentParentIndex > INDEX_NONE)
397   Если (ParentParentIndex == BoneIndex)
399     Вызывает UE_LOGF(LogAnimation, Error, "SetParent: cannot parent '%ls' to one of its children.", *InBoneName.ToString())
400     Возвращает INDEX_NONE
402   Записывает в ParentParentIndex значение GetParentIndex(ParentParentIndex)
405 Объявляет — using namespace FReferenceSkeletonLocals;
408 Объявляет — FHierarchy Hierarchy(*this);
411 Вызывает Hierarchy.SetParent(BoneIndex, NewParentIndex)
414 Объявляет — TArray<int32> NewToOldIndexes;
414 Вызывает Hierarchy.GetNewToOldIndexes(NewToOldIndexes)
416 Объявляет — const TArray<FMeshBoneInfo>& Infos = GetRawRefBoneInfo();
418 Вызывает check(NewToOldIndexes.Num() == Infos.Num())
420 Объявляет — const TArray<FElement>& Elements = Hierarchy.Elements;
421 Объявляет — const TArray<FTransform>& Transforms = Hierarchy.Transforms;
423 Объявляет — const int32 NumElements = Elements.Num();
424 Объявляет — TArray<FMeshBoneInfo> NewRawRefBoneInfo;
424 Вызывает NewRawRefBoneInfo.Reserve(NumElements)
425 Объявляет — TArray<FTransform> NewRawRefBonePose;
425 Вызывает NewRawRefBonePose.Reserve(NumElements)
426 Объявляет — TMap<FName, int32> NewNameToIndexMap;
426 Вызывает NewNameToIndexMap.Reserve(NumElements)
429 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
431   Объявляет — const int32 NewIndex = NewToOldIndexes[Index];
432   Объявляет — const FElement& Element = Elements[NewIndex];
435   Объявляет — const int32 OldIndex = Element.RawIndex;
436   Объявляет — FMeshBoneInfo& NewBoneInfo = NewRawRefBoneInfo.Add_GetRef(Infos[OldIndex]);
439   Объявляет — int32 NewParentIdx = INDEX_NONE;
440   Если (const FElement* NewParent = Element.Parent)
442     Записывает в NewParentIdx значение NewToOldIndexes.IndexOfByPredicate([NewParent](int32 InIndex) { return NewParent->RawIndex == InIndex; })
447   Записывает в NewBoneInfo.ParentIndex значение NewParentIdx
450   Объявляет — FTransform& Pose = NewRawRefBonePose.Add_GetRef(Transforms[NewIndex]);
451   Если (NewParentIdx != INDEX_NONE)
453     Записывает в Pose значение Transforms[NewIndex].GetRelativeTransform(Transforms[Element.Parent->RawIndex])
454     Вызывает Pose.NormalizeRotation()
458   Вызывает NewNameToIndexMap.Add(NewBoneInfo.Name, Index)
462 Записывает в RawRefBonePose значение MoveTemp(NewRawRefBonePose)
463 Записывает в RawRefBoneInfo значение MoveTemp(NewRawRefBoneInfo)
464 Записывает в RawNameToIndexMap значение MoveTemp(NewNameToIndexMap)
466 Возвращает *RawNameToIndexMap.Find(InBoneName)
```

<a id="sym-1316323"></a>

## FReferenceSkeleton::SetParent::__anon38c1c05b0702

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 390 · function

```
int32 FReferenceSkeleton::SetParent::__anon38c1c05b0702(const int32 InBoneIndex)
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [&]
391 Возвращает RawRefBoneInfo.IsValidIndex(InBoneIndex) ? RawRefBoneInfo[InBoneIndex].ParentIndex : INDEX_NONE
```

<a id="sym-1316324"></a>

## FReferenceSkeleton::SetParent::__anon38c1c05b0802

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 443 · function

```
FReferenceSkeleton::SetParent::__anon38c1c05b0802(int32 InIndex)
```

Лямбда AST · строки 443–445

```
442 Захват лямбды — [NewParent]
444 Возвращает NewParent->RawIndex == InIndex
```

<a id="sym-1316325"></a>

## FReferenceSkeleton::GetRawSourceBoneIndex

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 469 · function

```
int32 FReferenceSkeleton::GetRawSourceBoneIndex(const USkeleton * Skeleton,const FName & SourceBoneName) const
```

AST · строки 469–482

```
471 Перебор — for (const FVirtualBone& VB : Skeleton->GetVirtualBones())
474   Если (VB.VirtualBoneName == SourceBoneName)
478     Возвращает FindBoneIndex(VB.TargetBoneName)
481 Возвращает FindBoneIndex(SourceBoneName)
```

<a id="sym-1316326"></a>

## FReferenceSkeleton::RebuildRefSkeleton

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 484 · function

```
void FReferenceSkeleton::RebuildRefSkeleton(const USkeleton * Skeleton,bool bRebuildNameMap)
```

AST · строки 484–545

```
486 Если (bRebuildNameMap)
489   Вызывает RebuildNameToIndexMap()
492 Объявляет — const int32 NumVirtualBones = Skeleton ? Skeleton->GetVirtualBones().Num() : 0;
493 Записывает в FinalRefBoneInfo значение TArray<FMeshBoneInfo>(RawRefBoneInfo, NumVirtualBones)
494 Записывает в FinalRefBonePose значение TArray<FTransform>(RawRefBonePose, NumVirtualBones)
495 Записывает в FinalNameToIndexMap значение RawNameToIndexMap
497 Вызывает RequiredVirtualBones.Reset(NumVirtualBones)
498 Вызывает UsedVirtualBoneData.Reset(NumVirtualBones)
500 Вызывает InvalidateEndOfBranchCache()
502 Если (NumVirtualBones > 0)
504   Объявляет — TArray<uint8> ComponentSpaceFlags;
505   Вызывает ComponentSpaceFlags.AddZeroed(RawRefBonePose.Num())
506   Записывает в ComponentSpaceFlags[0] значение 1
508   Объявляет — TArray<FTransform> ComponentSpaceTransforms = TArray<FTransform>(RawRefBonePose);
510   Цикл — for (int32 VirtualBoneIdx = 0; VirtualBoneIdx < NumVirtualBones; ++VirtualBoneIdx)
512     Объявляет — const int32 ActualIndex = VirtualBoneIdx + RawRefBoneInfo.Num();
513     Объявляет — const FVirtualBone& VB = Skeleton->GetVirtualBones()[VirtualBoneIdx];
515     Объявляет — const int32 SourceIndex = GetRawSourceBoneIndex(Skeleton, VB.SourceBoneName);
516     Объявляет — const int32 ParentIndex = FindBoneIndex(VB.SourceBoneName);
517     Объявляет — const int32 TargetIndex = FindBoneIndex(VB.TargetBoneName);
518     Если (ParentIndex != INDEX_NONE && TargetIndex != INDEX_NONE)
520       Вызывает FinalRefBoneInfo.Add(FMeshBoneInfo(VB.VirtualBoneName, VB.VirtualBoneName.ToString(), ParentIndex))
522       Объявляет — const FTransform TargetCS = GetComponentSpaceTransform(ComponentSpaceFlags, ComponentSpaceTransforms, *this, TargetIndex);
523       Объявляет — const FTransform SourceCS = GetComponentSpaceTransform(ComponentSpaceFlags, ComponentSpaceTransforms, *this, SourceIndex);
525       Объявляет — FTransform VBTransform = TargetCS.GetRelativeTransform(SourceCS);
527       Объявляет — const int32 NewBoneIndex = FinalRefBonePose.Add(VBTransform);
528       Записывает в FinalNameToIndexMap.Add(VB.VirtualBoneName) значение NewBoneIndex
529       Вызывает RequiredVirtualBones.Add(NewBoneIndex)
530       Вызывает UsedVirtualBoneData.Add(FVirtualBoneRefData(NewBoneIndex, SourceIndex, TargetIndex))
535 Если (Skeleton && (this == &Skeleton->GetReferenceSkeleton()))
538   Вызывает UE::Anim::FSkeletonRemappingRegistry::Get().RefreshMappings(Skeleton)
540   Ветка препроцессора — #if WITH_EDITOR
542     Вызывает Skeleton->HandleReferenceSkeletonChange()
```

<a id="sym-1316327"></a>

## FReferenceSkeleton::RemoveDuplicateBones

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 547 · function

```
void FReferenceSkeleton::RemoveDuplicateBones(const UObject * Requester,TArray<FBoneIndexType> & DuplicateBones)
```

AST · строки 547–623

```
550 Объявляет — const int32 NumBones = RawRefBoneInfo.Num();
551 Вызывает DuplicateBones.Empty()
553 Объявляет — TMap<FName, int32> BoneNameCheck;
554 Объявляет — bool bRemovedBones = false;
555 Цикл — for (int32 BoneIndex = NumBones - 1; BoneIndex >= 0; BoneIndex--)
557   Объявляет — const FName& BoneName = GetBoneName(BoneIndex);
558   Объявляет — const int32* FoundBoneIndexPtr = BoneNameCheck.Find(BoneName);
561   Если (FoundBoneIndexPtr == NULL)
563     Вызывает BoneNameCheck.Add(BoneName, BoneIndex)
565   Иначе
567     Объявляет — const int32 DuplicateBoneIndex = *FoundBoneIndexPtr;
568     Вызывает DuplicateBones.Add(DuplicateBoneIndex)
570     Вызывает UE_LOGF(LogAnimation, Warning, "RemoveDuplicateBones: duplicate bone name (%ls) detected for (%ls)! Indices: %d and %d. Removing the latter.", *BoneName.ToString(), *GetNameSafe(Requester), DuplicateBoneIndex, BoneIndex)
574     Вызывает RawRefBonePose.RemoveAt(DuplicateBoneIndex, 1)
575     Вызывает RawRefBoneInfo.RemoveAt(DuplicateBoneIndex, 1)
579     Цикл — for (int32 j = DuplicateBoneIndex; j < GetRawBoneNum(); j++)
581       Если (GetParentIndex(j) >= DuplicateBoneIndex)
583         Обновляет RawRefBoneInfo[j].ParentIndex операцией -= с 1
588     Вызывает BoneNameCheck.Add(BoneName, BoneIndex)
591     Записывает в bRemovedBones значение true
596 Если (bRemovedBones || (RawNameToIndexMap.Num() == 0))
598   Объявляет — const USkeleton* Skeleton = Cast<USkeleton>(Requester);
599   Если (!Skeleton)
601     Если (const USkeletalMesh* Mesh = Cast<USkeletalMesh>(Requester))
603       Записывает в Skeleton значение Mesh->GetSkeleton()
605     Иначе
607       Вызывает UE_LOGF(LogAnimation, Warning, "RemoveDuplicateBones: Object supplied as requester (%ls) needs to be either Skeleton or SkeletalMesh", *GetFullNameSafe(Requester))
612   Цикл — for (int32 BoneIndex = 0; BoneIndex < GetRawBoneNum(); BoneIndex++)
614     Вызывает RawRefBonePose[BoneIndex].NormalizeRotation()
617   Объявляет — const bool bRebuildNameMap = true;
618   Вызывает RebuildRefSkeleton(Skeleton, bRebuildNameMap)
622 Вызывает checkSlow((RawRefBoneInfo.Num() == RawRefBonePose.Num()) && (RawRefBoneInfo.Num() == RawNameToIndexMap.Num()))
```

<a id="sym-1316328"></a>

## FReferenceSkeleton::RebuildNameToIndexMap

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 625 · function

```
void FReferenceSkeleton::RebuildNameToIndexMap()
```

AST · строки 625–647

```
628 Вызывает RawNameToIndexMap.Empty()
631 Объявляет — const int32 NumBones = RawRefBoneInfo.Num();
632 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
634   Объявляет — const FName& BoneName = RawRefBoneInfo[BoneIndex].Name;
635   Если (BoneName != NAME_None)
637     Вызывает RawNameToIndexMap.Add(BoneName, BoneIndex)
639   Иначе
641     Вызывает UE_LOGF(LogAnimation, Warning, "RebuildNameToIndexMap: Bone with no name detected for index: %d", BoneIndex)
646 Вызывает checkSlow(RawNameToIndexMap.Num() == NumBones)
```

<a id="sym-1316329"></a>

## FReferenceSkeleton::GetDataSize

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 649 · function

```
SIZE_T FReferenceSkeleton::GetDataSize() const
```

AST · строки 649–663

```
651 Объявляет — SIZE_T ResourceSize = 0;
653 Обновляет ResourceSize операцией += с RawRefBoneInfo.GetAllocatedSize()
654 Обновляет ResourceSize операцией += с RawRefBonePose.GetAllocatedSize()
656 Обновляет ResourceSize операцией += с FinalRefBoneInfo.GetAllocatedSize()
657 Обновляет ResourceSize операцией += с FinalRefBonePose.GetAllocatedSize()
659 Обновляет ResourceSize операцией += с RawNameToIndexMap.GetAllocatedSize()
660 Обновляет ResourceSize операцией += с FinalNameToIndexMap.GetAllocatedSize()
662 Возвращает ResourceSize
```

<a id="sym-1316330"></a>

## __anon38c1c05b0911::ComposeAbsoluteTransforms

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 667 · function

```
void __anon38c1c05b0911::ComposeAbsoluteTransforms(const FReferenceSkeleton & InRefSkeleton,TConstArrayView<FTransform> InBoneSpaceTransforms,TArray<FTransform> & OutAbsoluteTransforms)
```

AST · строки 667–687

```
673 Вызывает OutAbsoluteTransforms.SetNumUninitialized(InBoneSpaceTransforms.Num())
675 Цикл — for (int32 BoneIndex = 0; BoneIndex < InBoneSpaceTransforms.Num(); BoneIndex++)
677   Объявляет — const int32 ParentIndex = InRefSkeleton.GetParentIndex(BoneIndex);
678   Если (ParentIndex >= 0)
680     Записывает в OutAbsoluteTransforms[BoneIndex] значение InBoneSpaceTransforms[BoneIndex] * OutAbsoluteTransforms[ParentIndex]
682   Иначе
684     Записывает в OutAbsoluteTransforms[BoneIndex] значение InBoneSpaceTransforms[BoneIndex]
```

<a id="sym-1316331"></a>

## __anon38c1c05b0911::ComposeSingleAbsoluteTransform

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 689 · function

```
FTransform __anon38c1c05b0911::ComposeSingleAbsoluteTransform(const int32 InBoneIndex,const FReferenceSkeleton & InRefSkeleton,TConstArrayView<FTransform> InBoneSpaceTransforms)
```

AST · строки 689–706

```
695 Объявляет — FTransform AbsolutePose = InBoneSpaceTransforms[InBoneIndex];
697 Объявляет — int32 ParentIndex = InRefSkeleton.GetParentIndex(InBoneIndex);
699 Цикл с условием — while(ParentIndex != INDEX_NONE)
701   Записывает в AbsolutePose значение AbsolutePose * InBoneSpaceTransforms[ParentIndex]
702   Записывает в ParentIndex значение InRefSkeleton.GetParentIndex(ParentIndex)
705 Возвращает AbsolutePose
```

<a id="sym-1316332"></a>

## FReferenceSkeleton::GetRawBoneAbsoluteTransforms

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 712 · function

```
void FReferenceSkeleton::GetRawBoneAbsoluteTransforms(TArray<FTransform> & OutAbsoluteTransforms) const
```

Передаёт управление ComposeAbsoluteTransforms с аргументами *this, RawRefBonePose, OutAbsoluteTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 712–715

```
714 Вызывает ComposeAbsoluteTransforms(*this, RawRefBonePose, OutAbsoluteTransforms)
```

<a id="sym-1316333"></a>

## FReferenceSkeleton::GetBoneAbsoluteTransforms

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 717 · function

```
void FReferenceSkeleton::GetBoneAbsoluteTransforms(TArray<FTransform> & OutAbsoluteTransforms) const
```

Передаёт управление ComposeAbsoluteTransforms с аргументами *this, FinalRefBonePose, OutAbsoluteTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 717–720

```
719 Вызывает ComposeAbsoluteTransforms(*this, FinalRefBonePose, OutAbsoluteTransforms)
```

<a id="sym-1316334"></a>

## FReferenceSkeleton::GetRawBoneAbsoluteTransform

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 722 · function

```
FTransform FReferenceSkeleton::GetRawBoneAbsoluteTransform(const int32 InRawBoneIndex) const
```

AST · строки 722–730

```
724 Если (ensure(IsValidRawIndex(InRawBoneIndex)))
726   Возвращает ComposeSingleAbsoluteTransform(InRawBoneIndex, *this, RawRefBonePose)
729 Возвращает FTransform::Identity
```

<a id="sym-1316335"></a>

## FReferenceSkeleton::GetBoneAbsoluteTransform

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 732 · function

```
FTransform FReferenceSkeleton::GetBoneAbsoluteTransform(const int32 InBoneIndex) const
```

AST · строки 732–740

```
734 Если (ensure(IsValidIndex(InBoneIndex)))
736   Возвращает ComposeSingleAbsoluteTransform(InBoneIndex, *this, FinalRefBonePose)
739 Возвращает FTransform::Identity
```

<a id="sym-1316336"></a>

## FReferenceSkeleton::GetRawChildrenIndicesCached

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 742 · function

```
void FReferenceSkeleton::GetRawChildrenIndicesCached(const int32 BoneIndex,TArray<int32> & OutChildren) const
```

AST · строки 742–758

```
744 Объявляет — const int32 LastBranchIndex = GetCachedEndOfBranchIndex(BoneIndex);
745 Если (LastBranchIndex == INDEX_NONE)
748   Завершает вызов без значения
751 Цикл — for (int32 ChildBoneIndex = BoneIndex + 1; ChildBoneIndex <= LastBranchIndex; ChildBoneIndex++)
753   Если (GetParentIndex(ChildBoneIndex) == BoneIndex)
755     Вызывает OutChildren.Add(ChildBoneIndex)
```

<a id="sym-1316337"></a>

## FReferenceSkeleton::GetRawChildrenIndicesRecursiveCached

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 760 · function

```
void FReferenceSkeleton::GetRawChildrenIndicesRecursiveCached(const int32 BoneIndex,TArray<int32> & OutChildren) const
```

AST · строки 760–773

```
762 Объявляет — const int32 LastBranchIndex = GetCachedEndOfBranchIndex(BoneIndex);
763 Если (LastBranchIndex == INDEX_NONE)
766   Завершает вызов без значения
769 Цикл — for (int32 ChildBoneIndex = BoneIndex + 1; ChildBoneIndex <= LastBranchIndex; ChildBoneIndex++)
771   Вызывает OutChildren.Add(ChildBoneIndex)
```

<a id="sym-1316338"></a>

## FReferenceSkeleton::EnsureParentsExist

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 780 · function

```
void FReferenceSkeleton::EnsureParentsExist(TArray<FBoneIndexType> & InOutBoneSortedArray) const
```

AST · строки 780–857

```
782 Объявляет — bool bWarn = false;
783 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
787   Записывает в bWarn значение true
790 Объявляет — const int32 NumBones = GetNum();
791 Если (NumBones == 0)
793   Если (bWarn && !InOutBoneSortedArray.IsEmpty())
795     Вызывает UE_LOGF(LogAnimation, Log, "FReferenceSkeleton::EnsureParentsExist, RefSkeleton is empty. Removing all bones from InOutBoneSortedArray.")
797   Вызывает InOutBoneSortedArray.Empty()
798   Завершает вызов без значения
802 Вызывает InOutBoneSortedArray.RemoveAll([bWarn, NumBones](const FBoneIndexType BoneIndex) { const bool bRemove = BoneIndex >= NumBones; if (bWarn && bRemove) { UE_LOGF(LogAnimation, Log, "FReferenceSkeleton::EnsureParentsExist, invalid BoneIndex[%d / %d]. Removing bone from InOutBoneSortedArray.", BoneIndex, NumBones); } return bRemove; })
814 Если (InOutBoneSortedArray.IsEmpty())
816   Завершает вызов без значения
820 Объявляет — TArray<bool>& BoneExists = FEnsureParentsExistScratchArea::Get().BoneExists;
821 Вызывает BoneExists.Reset()
822 Вызывает BoneExists.Init(false, NumBones)
824 Объявляет — int32 i = 0;
825 Цикл с условием — while (i < InOutBoneSortedArray.Num())
827   Объявляет — const int32 BoneIndex = InOutBoneSortedArray[i];
830   Если (BoneIndex > 0)
832     Записывает в BoneExists[BoneIndex] значение true
834     Объявляет — const int32 ParentIndex = GetParentIndex(BoneIndex);
839     Если (BoneExists.IsValidIndex(ParentIndex) && !BoneExists[ParentIndex])
841       Вызывает InOutBoneSortedArray.InsertUninitialized(i)
842       Записывает в InOutBoneSortedArray[i] значение ParentIndex
843       Записывает в BoneExists[ParentIndex] значение true
846     Иначе
848       Операция — i++
851   Иначе
853     Записывает в BoneExists[0] значение true
854     Операция — i++
```

<a id="sym-1316339"></a>

## FReferenceSkeleton::EnsureParentsExist::__anon38c1c05b0a02

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 803 · function

```
FReferenceSkeleton::EnsureParentsExist::__anon38c1c05b0a02(const FBoneIndexType BoneIndex)
```

Лямбда AST · строки 803–812

```
802 Захват лямбды — [bWarn, NumBones]
804 Объявляет — const bool bRemove = BoneIndex >= NumBones;
805 Если (bWarn && bRemove)
807   Вызывает UE_LOGF(LogAnimation, Log, "FReferenceSkeleton::EnsureParentsExist, invalid BoneIndex[%d / %d]. Removing bone from InOutBoneSortedArray.", BoneIndex, NumBones)
811 Возвращает bRemove
```

<a id="sym-1316340"></a>

## FReferenceSkeleton::EnsureParentsExistAndSort

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 859 · function

```
void FReferenceSkeleton::EnsureParentsExistAndSort(TArray<FBoneIndexType> & InOutBoneUnsortedArray) const
```

AST · строки 859–866

```
861 Вызывает InOutBoneUnsortedArray.Sort()
863 Вызывает EnsureParentsExist(InOutBoneUnsortedArray)
865 Вызывает InOutBoneUnsortedArray.Sort()
```

<a id="sym-1316341"></a>

## FReferenceSkeleton::GetChildrenInternal

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 868 · function

```
int32 FReferenceSkeleton::GetChildrenInternal(int32 InParentBoneIndex,TArray<int32> & OutChildren,const bool bRaw) const
```

AST · строки 868–883

```
870 Вызывает OutChildren.Reset()
872 Объявляет — const int32 NumBones = bRaw ? GetRawBoneNum() : GetNum();
873 Цикл — for (int32 ChildIndex = InParentBoneIndex + 1; ChildIndex < NumBones; ChildIndex++)
875   Объявляет — const int32 ParentIndex = bRaw ? GetRawParentIndex(ChildIndex) : GetParentIndex(ChildIndex);
876   Если (ParentIndex == InParentBoneIndex)
878     Вызывает OutChildren.Add(ChildIndex)
882 Возвращает OutChildren.Num()
```

<a id="sym-1316342"></a>

## FReferenceSkeleton::GetCachedEndOfBranchIndex

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 885 · function

```
int32 FReferenceSkeleton::GetCachedEndOfBranchIndex(const int32 InBoneIndex) const
```

AST · строки 885–929

```
887 Если (!CachedEndOfBranchIndicesRaw.IsValidIndex(InBoneIndex))
889   Возвращает INDEX_NONE
893 Если (CachedEndOfBranchIndicesRaw[InBoneIndex] != BRANCH_CACHE_INVALID_INDEX)
895   Возвращает CachedEndOfBranchIndicesRaw[InBoneIndex]
898 Объявляет — const int32 NumBones = GetRawBoneNum();
901 Если (InBoneIndex == 0 || InBoneIndex + 1 >= NumBones)
903   Записывает в CachedEndOfBranchIndicesRaw[InBoneIndex] значение GetRawBoneNum()-1
904   Возвращает CachedEndOfBranchIndicesRaw[InBoneIndex]
907 Объявляет — const int32 StartParentIndex = GetParentIndex(InBoneIndex);
908 Объявляет — int32 BoneIndex = InBoneIndex + 1;
909 Объявляет — int32 ParentIndex = GetParentIndex(BoneIndex);
913 Объявляет — int32 BoneIndexAtEndOfBranch = BRANCH_CACHE_INVALID_INDEX;
914 Цикл с условием — while (ParentIndex > StartParentIndex)
916   Записывает в BoneIndexAtEndOfBranch значение BoneIndex
917   Операция — BoneIndex++
918   Если (BoneIndex >= NumBones)
920     Выходит из ближайшего цикла или switch — break;
922   Записывает в ParentIndex значение GetParentIndex(BoneIndex)
926 Записывает в CachedEndOfBranchIndicesRaw[InBoneIndex] значение BoneIndexAtEndOfBranch
928 Возвращает CachedEndOfBranchIndicesRaw[InBoneIndex]
```

<a id="sym-1316343"></a>

## FReferenceSkeleton::GetDirectChildBones

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 931 · function

```
int32 FReferenceSkeleton::GetDirectChildBones(int32 ParentBoneIndex,TArray<int32> & Children) const
```

Возвращает результат GetChildrenInternal с аргументами ParentBoneIndex, Children, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 931–934

```
933 Возвращает GetChildrenInternal(ParentBoneIndex, Children, false)
```

<a id="sym-1316344"></a>

## FReferenceSkeleton::GetRawDirectChildBones

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 936 · function

```
int32 FReferenceSkeleton::GetRawDirectChildBones(int32 ParentBoneIndex,TArray<int32> & Children) const
```

Возвращает результат GetChildrenInternal с аргументами ParentBoneIndex, Children, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 936–939

```
938 Возвращает GetChildrenInternal(ParentBoneIndex, Children, true)
```

<a id="sym-1316345"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/ReferenceSkeleton.cpp, строка 941 · function

```
FArchive & operator <<(FArchive & Ar,FReferenceSkeleton & F)
```

Границы Ctags · строки 941–968

```
943 Операция — Ar << F.RawRefBoneInfo
944 Операция — Ar << F.RawRefBonePose
946 Если (Ar.UEVer() >= VER_UE4_REFERENCE_SKELETON_REFACTOR)
948   Операция — Ar << F.RawNameToIndexMap
952 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_FIXUP_ROOTBONE_PARENT)
954   Если ((F.RawRefBoneInfo.Num() > 0) && (F.RawRefBoneInfo[0].ParentIndex != INDEX_NONE))
956     Записывает в F.RawRefBoneInfo[0].ParentIndex значение INDEX_NONE
960 Если (Ar.IsLoading())
962   Записывает в F.FinalRefBoneInfo значение F.RawRefBoneInfo
963   Записывает в F.FinalRefBonePose значение F.RawRefBonePose
964   Записывает в F.FinalNameToIndexMap значение F.RawNameToIndexMap
967 Возвращает Ar
```

<a id="sym-1316346"></a>

## ASkeletalMeshActor::ASkeletalMeshActor

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 19 · function

```
ASkeletalMeshActor::ASkeletalMeshActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–30

```
20 Инициализирует — : Super(ObjectInitializer)
23 Записывает в SkeletalMeshComponent значение CreateDefaultSubobject<USkeletalMeshComponent>(TEXT("SkeletalMeshComponent0"))
24 Записывает в SkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPose
26 Вызывает SkeletalMeshComponent->SetCollisionProfileName(UCollisionProfile::PhysicsActor_ProfileName)
27 Записывает в RootComponent значение SkeletalMeshComponent
29 Записывает в bShouldDoAnimNotifies значение true
```

<a id="sym-1316347"></a>

## ASkeletalMeshActor::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 32 · function

```
void ASkeletalMeshActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 32–40

```
34 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
36 Вызывает DOREPLIFETIME(ASkeletalMeshActor, ReplicatedMesh)
37 Вызывает DOREPLIFETIME(ASkeletalMeshActor, ReplicatedPhysAsset)
38 Вызывает DOREPLIFETIME(ASkeletalMeshActor, ReplicatedMaterial0)
39 Вызывает DOREPLIFETIME(ASkeletalMeshActor, ReplicatedMaterial1)
```

<a id="sym-1316348"></a>

## ASkeletalMeshActor::CheckForErrors

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 44 · function

```
void ASkeletalMeshActor::CheckForErrors()
```

AST · строки 44–98

```
46 Вызывает Super::CheckForErrors()
48 Если (SkeletalMeshComponent)
50   Объявляет — UPhysicsAsset * const PhysicsAsset = SkeletalMeshComponent->GetPhysicsAsset();
51   Если (!PhysicsAsset)
53     Если (SkeletalMeshComponent->CastShadow && SkeletalMeshComponent->bCastDynamicShadow && IsStaticLightingAllowed())
57       Объявляет — FFormatNamedArguments Arguments;
58       Вызывает Arguments.Add(TEXT("DetailedInfo"), FText::FromString(GetDetailedInfo()))
59       Вызывает FMessageLog("MapCheck").PerformanceWarning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_SkelMeshActorNoPhysAsset", "SkeletalMeshActor '{DetailedInfo}' casts shadow but has no PhysicsAsset assigned.  The shadow will be low res and inefficient"), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::SkelMeshActorNoPhysAsset))
66   Если (SkeletalMeshComponent->CastShadow && SkeletalMeshComponent->bCastDynamicShadow && SkeletalMeshComponent->IsRegistered() && SkeletalMeshComponent->Bounds.SphereRadius > 2000.0f && IsStaticLightingAllowed())
72     Объявляет — FFormatNamedArguments Arguments;
73     Вызывает Arguments.Add(TEXT("DetailedInfo"), FText::FromString(GetDetailedInfo()))
75     Вызывает FMessageLog("MapCheck").PerformanceWarning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_ActorLargeShadowCaster", "{DetailedInfo} : Large actor casts a shadow and will cause an extreme performance hit unless shadow casting is disabled"), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::ActorLargeShadowCaster))
81   Если (SkeletalMeshComponent->GetSkeletalMeshAsset() == NULL)
83     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_SkeletalMeshNull", "Skeletal mesh actor has NULL SkeletalMesh property"))) ->AddToken(FMapErrorToken::Create(FMapErrors::SkeletalMeshNull))
89 Иначе
91   Объявляет — FFormatNamedArguments Arguments;
92   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
93   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_SkeletalMeshComponent", "Skeletal mesh actor has NULL SkeletalMeshComponent property"))) ->AddToken(FMapErrorToken::Create(FMapErrors::SkeletalMeshComponent))
```

<a id="sym-1316349"></a>

## ASkeletalMeshActor::GetDetailedInfoInternal

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 101 · function

```
FString ASkeletalMeshActor::GetDetailedInfoInternal() const
```

AST · строки 101–115

```
103 Объявляет — FString Result;
105 Если (SkeletalMeshComponent)
107   Записывает в Result значение SkeletalMeshComponent->GetDetailedInfoInternal()
109 Иначе
111   Записывает в Result значение TEXT("No_SkeletalMeshComponent")
114 Возвращает Result
```

<a id="sym-1316350"></a>

## ASkeletalMeshActor::PostInitializeComponents

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 117 · function

```
void ASkeletalMeshActor::PostInitializeComponents()
```

AST · строки 117–131

```
119 Вызывает Super::PostInitializeComponents()
121 Если (GetLocalRole() == ROLE_Authority && SkeletalMeshComponent)
123   Записывает в ReplicatedMesh значение SkeletalMeshComponent->GetSkeletalMeshAsset()
127 Если (SkeletalMeshComponent)
129   Записывает в ReplicatedPhysAsset значение SkeletalMeshComponent->GetPhysicsAsset()
```

<a id="sym-1316351"></a>

## ASkeletalMeshActor::OnRep_ReplicatedMesh

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 133 · function

```
void ASkeletalMeshActor::OnRep_ReplicatedMesh()
```

Передаёт управление SkeletalMeshComponent->SetSkeletalMesh с аргументами ReplicatedMesh. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает SkeletalMeshComponent->SetSkeletalMesh(ReplicatedMesh)
```

<a id="sym-1316352"></a>

## ASkeletalMeshActor::OnRep_ReplicatedPhysAsset

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 138 · function

```
void ASkeletalMeshActor::OnRep_ReplicatedPhysAsset()
```

Передаёт управление SkeletalMeshComponent->SetPhysicsAsset с аргументами ReplicatedPhysAsset. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает SkeletalMeshComponent->SetPhysicsAsset(ReplicatedPhysAsset)
```

<a id="sym-1316353"></a>

## ASkeletalMeshActor::OnRep_ReplicatedMaterial0

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 143 · function

```
void ASkeletalMeshActor::OnRep_ReplicatedMaterial0()
```

Передаёт управление SkeletalMeshComponent->SetMaterial с аргументами 0, ReplicatedMaterial0. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает SkeletalMeshComponent->SetMaterial(0, ReplicatedMaterial0)
```

<a id="sym-1316354"></a>

## ASkeletalMeshActor::OnRep_ReplicatedMaterial1

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 148 · function

```
void ASkeletalMeshActor::OnRep_ReplicatedMaterial1()
```

Передаёт управление SkeletalMeshComponent->SetMaterial с аргументами 1, ReplicatedMaterial1. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает SkeletalMeshComponent->SetMaterial(1, ReplicatedMaterial1)
```

<a id="sym-1316355"></a>

## ASkeletalMeshActor::GetReferencedContentObjects

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 155 · function

```
bool ASkeletalMeshActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 155–174

```
157 Вызывает Super::GetReferencedContentObjects(Objects)
159 Если (SkeletalMeshComponent)
161   Если (SkeletalMeshComponent->GetSkeletalMeshAsset())
163     Вызывает Objects.Add(SkeletalMeshComponent->GetSkeletalMeshAsset())
166   Если (SkeletalMeshComponent->GetAnimationMode() == EAnimationMode::Type::AnimationSingleNode && SkeletalMeshComponent->AnimationData.AnimToPlay)
169     Вызывает Objects.Add(SkeletalMeshComponent->AnimationData.AnimToPlay)
173 Возвращает true
```

<a id="sym-1316356"></a>

## ASkeletalMeshActor::EditorReplacedActor

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 176 · function

```
void ASkeletalMeshActor::EditorReplacedActor(AActor * OldActor)
```

AST · строки 176–189

```
178 Вызывает Super::EditorReplacedActor(OldActor)
180 Если (ASkeletalMeshActor * OldSkelMeshActor = Cast<ASkeletalMeshActor>(OldActor))
183   Если (SkeletalMeshComponent && OldSkelMeshActor->SkeletalMeshComponent && SkeletalMeshComponent->GetSkeletalMeshAsset() == NULL)
186     Вызывает SkeletalMeshComponent->SetSkeletalMesh(OldSkelMeshActor->SkeletalMeshComponent->GetSkeletalMeshAsset())
```

<a id="sym-1316357"></a>

## ASkeletalMeshActor::LoadedFromAnotherClass

Source/Runtime/Engine/Private/Animation/SkeletalMeshActor.cpp, строка 191 · function

```
void ASkeletalMeshActor::LoadedFromAnotherClass(const FName & OldClassName)
```

AST · строки 191–212

```
193 Вызывает Super::LoadedFromAnotherClass(OldClassName)
195 Если (GetLinkerUEVersion() < VER_UE4_REMOVE_SKELETALPHYSICSACTOR)
197   Объявляет — static FName SkeletalPhysicsActor_NAME("SkeletalPhysicsActor");
198   Объявляет — static FName KAsset_NAME("KAsset");
200   Если (OldClassName == SkeletalPhysicsActor_NAME || OldClassName == KAsset_NAME)
202     Записывает в SkeletalMeshComponent->KinematicBonesUpdateType значение EKinematicBonesUpdateToPhysics::SkipSimulatingBones
203     Записывает в SkeletalMeshComponent->BodyInstance.bSimulatePhysics значение true
204     Записывает в SkeletalMeshComponent->bBlendPhysics значение true
206     Записывает в bAlwaysRelevant значение true
207     Вызывает SetReplicatingMovement(true)
208     Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
209     Записывает в bReplicates значение true
```

<a id="sym-1316358"></a>

## FSkeletalMeshVertexAttributeInfo::IsEnabledForRender

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 10 · function

```
bool FSkeletalMeshVertexAttributeInfo::IsEnabledForRender() const
```

Возвращает результат EnabledForRender.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает EnabledForRender.GetValue()
```

<a id="sym-1316359"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 17 · function

```
FArchive & operator <<(FArchive & Ar,FSkeletalMeshModelVertexAttribute & Attribute)
```

Границы Ctags · строки 17–23

```
19 Операция — Ar << Attribute.DataType
20 Операция — Ar << Attribute.Values
21 Операция — Ar << Attribute.ComponentCount
22 Возвращает Ar
```

<a id="sym-1316360"></a>

## FSkeletalMeshVertexAttributeRenderData::~FSkeletalMeshVertexAttributeRenderData

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 27 · function

```
FSkeletalMeshVertexAttributeRenderData::~FSkeletalMeshVertexAttributeRenderData()
```

AST · строки 27–33

```
29 Перебор — for (const TTuple<FName, FSkeletalMeshAttributeVertexBuffer*>& BufferItem: Buffers)
31   Операция — delete BufferItem.Value
```

<a id="sym-1316361"></a>

## FSkeletalMeshVertexAttributeRenderData::AddAttribute

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 36 · function

```
bool FSkeletalMeshVertexAttributeRenderData::AddAttribute(const FName InName,const ESkeletalMeshVertexAttributeDataType InDataType,const int32 InNumVertices,const int32 InComponentCount,const TArray<float> & InValues)
```

AST · строки 36–73

```
44 Вызывает check(InComponentCount >= 1 && InComponentCount <= 4)
46 Объявляет — FSkeletalMeshAttributeVertexBuffer* Buffer;
47 Если (Buffers.Contains(InName))
49   Записывает в Buffer значение Buffers[InName]
51 Иначе
53   Записывает в Buffer значение Buffers.Add(InName, new FSkeletalMeshAttributeVertexBuffer)
56 Объявляет — EPixelFormat PixelFormat = PF_Unknown;
57 Выбор ветви — switch(InDataType)
59   Ветка ESkeletalMeshVertexAttributeDataType::NUInt8
61     Записывает в PixelFormat значение PF_R8
62     Выходит из ближайшего цикла или switch — break;
63   Ветка ESkeletalMeshVertexAttributeDataType::Float
64     Записывает в PixelFormat значение PF_R32_FLOAT
65     Выходит из ближайшего цикла или switch — break;
66   Ветка ESkeletalMeshVertexAttributeDataType::HalfFloat
67     Записывает в PixelFormat значение PF_R16F
68     Выходит из ближайшего цикла или switch — break;
71 Вызывает Buffer->Init(PixelFormat, InNumVertices, InComponentCount, InValues)
72 Возвращает true
```

<a id="sym-1316362"></a>

## FSkeletalMeshVertexAttributeRenderData::GetAttributeBuffer

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 76 · function

```
FSkeletalMeshAttributeVertexBuffer * FSkeletalMeshVertexAttributeRenderData::GetAttributeBuffer(FName InName) const
```

AST · строки 76–80

```
78 Объявляет — FSkeletalMeshAttributeVertexBuffer* const* BufferPtr = Buffers.Find(InName);
79 Возвращает BufferPtr ? *BufferPtr : nullptr
```

<a id="sym-1316363"></a>

## FSkeletalMeshVertexAttributeRenderData::InitResources

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 82 · function

```
void FSkeletalMeshVertexAttributeRenderData::InitResources()
```

AST · строки 82–89

```
84 Вызывает check(IsInGameThread())
85 Перебор — for (const TTuple<FName, FSkeletalMeshAttributeVertexBuffer*>& BufferItem: Buffers)
87   Вызывает BeginInitResource(BufferItem.Value)
```

<a id="sym-1316364"></a>

## FSkeletalMeshVertexAttributeRenderData::ReleaseResources

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 91 · function

```
void FSkeletalMeshVertexAttributeRenderData::ReleaseResources()
```

AST · строки 91–98

```
93 Вызывает check(IsInGameThread())
94 Перебор — for (const TTuple<FName, FSkeletalMeshAttributeVertexBuffer*>& BufferItem: Buffers)
96   Вызывает BeginReleaseResource(BufferItem.Value)
```

<a id="sym-1316365"></a>

## FSkeletalMeshVertexAttributeRenderData::CleanUp

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 101 · function

```
void FSkeletalMeshVertexAttributeRenderData::CleanUp()
```

AST · строки 101–107

```
103 Перебор — for (const TTuple<FName, FSkeletalMeshAttributeVertexBuffer*>& BufferItem: Buffers)
105   Вызывает BufferItem.Value->CleanUp()
```

<a id="sym-1316366"></a>

## FSkeletalMeshVertexAttributeRenderData::GetResourceSize

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 110 · function

```
int32 FSkeletalMeshVertexAttributeRenderData::GetResourceSize() const
```

AST · строки 110–118

```
112 Объявляет — int32 Size = 0;
113 Перебор — for (const TTuple<FName, FSkeletalMeshAttributeVertexBuffer*>& BufferItem: Buffers)
115   Обновляет Size операцией += с BufferItem.Value->GetResourceSize()
117 Возвращает Size
```

<a id="sym-1316367"></a>

## FSkeletalMeshVertexAttributeRenderData::Serialize

Source/Runtime/Engine/Private/Animation/SkeletalMeshVertexAttribute.cpp, строка 125 · function

```
void FSkeletalMeshVertexAttributeRenderData::Serialize(FArchive & Ar)
```

AST · строки 125–153

```
127 Если (Ar.IsLoading())
129   Объявляет — int32 Count;
130   Операция — Ar << Count
131   Вызывает Buffers.Reset()
132   Цикл — for (int32 Index = 0; Index < Count && !Ar.IsError(); Index++)
134     Объявляет — FName Name;
135     Операция — Ar << Name
136     Объявляет — FSkeletalMeshAttributeVertexBuffer* Buffer = new FSkeletalMeshAttributeVertexBuffer;
137     Вызывает Buffer->Serialize(Ar)
138     Вызывает Buffers.Add(Name, Buffer)
139     Вызывает Buffer->SetResourceName(SkeletalMeshResourceNames::SkeletalMeshAttributeVertexBufferName)
142 Иначе
144   Объявляет — int32 Count = Buffers.Num();
145   Операция — Ar << Count
146   Перебор — for (const TTuple<FName, FSkeletalMeshAttributeVertexBuffer*>& BufferItem: Buffers)
148     Объявляет — FName Name = BufferItem.Key;
149     Операция — Ar << Name
150     Вызывает BufferItem.Value->Serialize(Ar)
```

<a id="sym-1316368"></a>

## SerializeReferencePose

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 68 · function

```
void SerializeReferencePose(FArchive & Ar,FReferencePose & P,UObject * Outer)
```

AST · строки 68–98

```
70 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
72 Операция — Ar << P.PoseName
73 Операция — Ar << P.ReferencePose
74 Ветка препроцессора — #if WITH_EDITORONLY_DATA
76   Если (!Ar.IsCooking() && (!Ar.IsLoading() || !Outer->GetOutermost()->bIsCookedForEditor))
78     Если (Ar.IsLoading() && Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::ChangeRetargetSourceReferenceToSoftObjectPtr)
80       Объявляет — USkeletalMesh* SourceMesh = nullptr;
81       Операция — Ar << SourceMesh
82       Записывает в P.SourceReferenceMesh значение SourceMesh
84     Иначе
87       Объявляет — FName PackageName;
88       Объявляет — FName PropertyName;
89       Объявляет — ESoftObjectPathCollectType CollectType = ESoftObjectPathCollectType::AlwaysCollect;
90       Объявляет — ESoftObjectPathSerializeType SerializeType = ESoftObjectPathSerializeType::AlwaysSerialize;
91       Объявляет — FSoftObjectPathThreadContext& ThreadContext = FSoftObjectPathThreadContext::Get();
92       Вызывает ThreadContext.GetSerializationOptions(PackageName, PropertyName, CollectType, SerializeType)
93       Объявляет — FSoftObjectPathSerializationScope SerializationScope(PackageName, PropertyName, ESoftObjectPathCollectType::EditorOnlyCollect, SerializeType);
94       Операция — Ar << P.SourceReferenceMesh
```

<a id="sym-1316369"></a>

## SkipPrefix

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 100 · function

```
const TCHAR * SkipPrefix(const FString & InName)
```

AST · строки 100–105

```
102 Объявляет — const int32 PrefixLength = VirtualBoneNameHelpers::VirtualBonePrefix.Len();
103 Вызывает check(InName.Len() > PrefixLength)
104 Возвращает &InName[PrefixLength]
```

<a id="sym-1316370"></a>

## VirtualBoneNameHelpers::AddVirtualBonePrefix

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 111 · function

```
FString VirtualBoneNameHelpers::AddVirtualBonePrefix(const FString & InName)
```

AST · строки 111–114

```
113 Возвращает VirtualBonePrefix + InName
```

<a id="sym-1316371"></a>

## VirtualBoneNameHelpers::RemoveVirtualBonePrefix

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 116 · function

```
FName VirtualBoneNameHelpers::RemoveVirtualBonePrefix(const FString & InName)
```

AST · строки 116–119

```
118 Возвращает FName(SkipPrefix(InName))
```

<a id="sym-1316372"></a>

## VirtualBoneNameHelpers::CheckVirtualBonePrefix

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 121 · function

```
bool VirtualBoneNameHelpers::CheckVirtualBonePrefix(const FString & InName)
```

Возвращает результат InName.StartsWith с аргументами VirtualBonePrefix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает InName.StartsWith(VirtualBonePrefix)
```

<a id="sym-1316373"></a>

## USkeleton::IsCompatibleForEditor

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 128 · function

```
bool USkeleton::IsCompatibleForEditor(const USkeleton * InSkeleton) const
```

AST · строки 128–131

```
130 Возвращает IsCompatibleForEditor(FAssetData(InSkeleton))
```

<a id="sym-1316374"></a>

## USkeleton::IsCompatibleForEditor

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 133 · function

```
bool USkeleton::IsCompatibleForEditor(const FAssetData & AssetData,const TCHAR * InTag) const
```

AST · строки 133–143

```
135 Если (AssetData.GetClass() == USkeleton::StaticClass())
137   Возвращает IsCompatibleForEditor(AssetData.GetExportTextName())
139 Иначе
141   Возвращает IsCompatibleForEditor(AssetData.GetTagValueRef<FString>(InTag))
```

<a id="sym-1316375"></a>

## USkeleton::IsCompatibleForEditor

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 145 · function

```
bool USkeleton::IsCompatibleForEditor(const FString & SkeletonAssetString) const
```

AST · строки 145–196

```
148 Объявляет — TStringBuilder<128> SkeletonStringBuilder;
149 Вызывает FAssetData(this, FAssetData::ECreationFlags::SkipAssetRegistryTagsGathering).GetExportTextName(SkeletonStringBuilder)
150 Объявляет — const TCHAR* SkeletonString = SkeletonStringBuilder.ToString();
151 Если (SkeletonAssetString == SkeletonString)
153   Возвращает true
157 Если (AreAllSkeletonsCompatibleDelegate.IsBound() && AreAllSkeletonsCompatibleDelegate.Execute())
159   Возвращает true
163 Если (CompatibleSkeletons.Num() > 0)
165   Объявляет — const FSoftObjectPath InPath(SkeletonAssetString);
166   Перебор — for (const TSoftObjectPtr<USkeleton>& CompatibleSkeleton : CompatibleSkeletons)
168     Если (CompatibleSkeleton.ToSoftObjectPath() == InPath)
170       Возвращает true
176 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
177 Объявляет — constexpr bool bIncludeOnlyOnDiskAssets = true;
178 Объявляет — const FAssetData SkeletonAssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(*SkeletonAssetString), bIncludeOnlyOnDiskAssets);
179 Объявляет — const FString TagValue = SkeletonAssetData.GetTagValueRef<FString>(USkeleton::CompatibleSkeletonsNameTag);
180 Если (!TagValue.IsEmpty())
182   Объявляет — TArray<FString> OtherCompatibleSkeletons;
183   Если (TagValue.ParseIntoArray(OtherCompatibleSkeletons, *USkeleton::CompatibleSkeletonsTagDelimiter, true) > 0)
185     Перебор — for (const FString& OtherCompatibleSkeleton : OtherCompatibleSkeletons)
187       Если (OtherCompatibleSkeleton == SkeletonString)
189         Возвращает true
195 Возвращает false
```

<a id="sym-1316376"></a>

## USkeleton::ShouldFilterAsset

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 198 · function

```
bool USkeleton::ShouldFilterAsset(const FAssetData & InAssetData,const TCHAR * InTag) const
```

AST · строки 198–201

```
200 Возвращает !IsCompatibleForEditor(InAssetData, InTag)
```

<a id="sym-1316377"></a>

## USkeleton::GetCompatibleSkeletonAssets

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 203 · function

```
void USkeleton::GetCompatibleSkeletonAssets(TArray<FAssetData> & OutAssets) const
```

AST · строки 203–244

```
205 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
208 Если (AreAllSkeletonsCompatibleDelegate.IsBound() && AreAllSkeletonsCompatibleDelegate.Execute())
210   Объявляет — TArray<FAssetData> AllSkeletons;
211   Объявляет — FARFilter ARFilter;
212   Вызывает ARFilter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
213   Вызывает AssetRegistry.GetAssets(ARFilter, AllSkeletons)
215   Вызывает OutAssets.Append(AllSkeletons)
217 Иначе
220   Объявляет — FAssetData AssetDataThis(this);
221   Вызывает OutAssets.Add(AssetDataThis)
224   Перебор — for(TSoftObjectPtr<USkeleton> CompatibleSkeleton : CompatibleSkeletons)
226     Объявляет — const FAssetData SkeletonAssetData = AssetRegistry.GetAssetByObjectPath(CompatibleSkeleton.ToSoftObjectPath());
227     Если (SkeletonAssetData.IsValid())
229       Вызывает OutAssets.Add(SkeletonAssetData)
235   Объявляет — TArray<FAssetData> SkeletonsCompatibleWithThis;
236   Объявляет — FARFilter ARFilter;
237   Вызывает ARFilter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
238   Вызывает ARFilter.TagsAndValues.Add(CompatibleSkeletonsNameTag, AssetDataThis.GetExportTextName())
239   Вызывает AssetRegistry.GetAssets(ARFilter, SkeletonsCompatibleWithThis)
241   Вызывает OutAssets.Append(SkeletonsCompatibleWithThis)
```

<a id="sym-1316378"></a>

## USkeleton::GetCompatibleAssets

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 246 · function

```
void USkeleton::GetCompatibleAssets(UClass * AssetClass,const TCHAR * InTag,TArray<FAssetData> & OutAssets) const
```

AST · строки 246–274

```
248 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
250 Если (AreAllSkeletonsCompatibleDelegate.IsBound() && AreAllSkeletonsCompatibleDelegate.Execute())
253   Объявляет — FARFilter ARFilter;
254   Вызывает ARFilter.ClassPaths.Add(AssetClass->GetClassPathName())
255   Записывает в ARFilter.bRecursiveClasses значение true
256   Вызывает AssetRegistry.GetAssets(ARFilter, OutAssets)
258 Иначе
260   Объявляет — FARFilter ARFilter;
261   Вызывает ARFilter.ClassPaths.Add(AssetClass->GetClassPathName())
262   Записывает в ARFilter.bRecursiveClasses значение true
264   Объявляет — TArray<FAssetData> CompatibleSkeletonAssets;
265   Вызывает GetCompatibleSkeletonAssets(CompatibleSkeletonAssets)
267   Перебор — for (const FAssetData& CompatibleSkeleton : CompatibleSkeletonAssets)
269     Вызывает ARFilter.TagsAndValues.Add(InTag, CompatibleSkeleton.GetExportTextName())
272   Вызывает AssetRegistry.GetAssets(ARFilter, OutAssets)
```

<a id="sym-1316379"></a>

## USkeleton::AddCompatibleSkeleton

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 278 · function

```
void USkeleton::AddCompatibleSkeleton(const USkeleton * SourceSkeleton)
```

AST · строки 278–281

```
280 Вызывает CompatibleSkeletons.AddUnique(const_cast<USkeleton*>(SourceSkeleton))
```

<a id="sym-1316380"></a>

## USkeleton::AddCompatibleSkeletonSoft

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 283 · function

```
void USkeleton::AddCompatibleSkeletonSoft(const TSoftObjectPtr<USkeleton> & SourceSkeleton)
```

Передаёт управление CompatibleSkeletons.AddUnique с аргументами SourceSkeleton. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает CompatibleSkeletons.AddUnique(SourceSkeleton)
```

<a id="sym-1316381"></a>

## USkeleton::RemoveCompatibleSkeleton

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 288 · function

```
void USkeleton::RemoveCompatibleSkeleton(const USkeleton * SourceSkeleton)
```

AST · строки 288–291

```
290 Вызывает CompatibleSkeletons.Remove(const_cast<USkeleton*>(SourceSkeleton))
```

<a id="sym-1316382"></a>

## USkeleton::RemoveCompatibleSkeleton

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 293 · function

```
void USkeleton::RemoveCompatibleSkeleton(const TSoftObjectPtr<USkeleton> & SourceSkeleton)
```

Передаёт управление CompatibleSkeletons.Remove с аргументами SourceSkeleton. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает CompatibleSkeletons.Remove(SourceSkeleton)
```

<a id="sym-1316383"></a>

## USkeleton::USkeleton

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 299 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS USkeleton::USkeleton(const FObjectInitializer & ObjectInitializer)
```

AST · строки 299–312

```
300 Инициализирует — : Super(ObjectInitializer)
302 Записывает в CachedSoftObjectPtr значение TSoftObjectPtr<USkeleton>(this)
304 Ветка препроцессора — #if WITH_EDITORONLY_DATA
305   Записывает в PreviewForwardAxis значение EAxis::Y
308 Если (HasAnyFlags(RF_ClassDefaultObject))
310   Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddStatic(&USkeleton::HandlePackageReloaded)
```

<a id="sym-1316384"></a>

## USkeleton::BeginDestroy

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 315 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USkeleton::BeginDestroy()
```

AST · строки 315–326

```
317 Ветка препроцессора — #if WITH_EDITOR
318   Вызывает UE::Anim::FAnimSequenceCompilingManager::Get().FinishCompilation({this})
321 Вызывает Super::BeginDestroy()
322 Если (HasAnyFlags(RF_ClassDefaultObject))
324   Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
```

<a id="sym-1316385"></a>

## USkeleton::PostInitProperties

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 328 · function

```
void USkeleton::PostInitProperties()
```

AST · строки 328–338

```
330 Вызывает Super::PostInitProperties()
334 Если (!IsTemplate())
336   Вызывает RegenerateGuid()
```

<a id="sym-1316386"></a>

## USkeleton::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 340 · function

```
bool USkeleton::IsPostLoadThreadSafe() const
```

Результат определяет оператор == для левого операнда WITH_EDITORONLY_DATA и правого операнда 0.

AST · строки 340–343

```
342 Возвращает WITH_EDITORONLY_DATA == 0
```

<a id="sym-1316387"></a>

## USkeleton::PostLoad

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 345 · function

```
void USkeleton::PostLoad()
```

AST с фрагментами · строки 345–392

```
347 Вызывает Super::PostLoad()
348 Вызывает LLM_SCOPE(ELLMTag::Animation)
350 Ветка препроцессора — #if WITH_EDITORONLY_DATA
351   Если ( GetLinker() && (GetLinker()->UEVer() < VER_UE4_REFERENCE_SKELETON_REFACTOR) )
354     Вызывает ConvertToFReferenceSkeleton()
359 Вызывает check(Guid.IsValid())
362 Записывает в CompatibleSkeletons значение CompatibleSkeletons.FilterByPredicate([](const TSoftObjectPtr<USkeleton>& Skeleton) { return Skeleton.ToSoftObjectPath().IsValid(); })
367 Ветка препроцессора — #if WITH_EDITORONLY_DATA
368   Если (GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AnimationRemoveSmartNames)
371     Объявляет — UAnimCurveMetaData* AnimCurveMetaData = GetOrCreateCurveMetaDataObject();
372     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
380     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
382   Иначе
385     Вызывает GetOrCreateCurveMetaDataObject()
390 Вызывает RefreshSkeletonMetaData()
```

<a id="sym-1316388"></a>

## USkeleton::PostLoad::__anon0acca8cc0102

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 363 · function

```
USkeleton::PostLoad::__anon0acca8cc0102(const TSoftObjectPtr<USkeleton>& Skeleton)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — []
364 Возвращает Skeleton.ToSoftObjectPath().IsValid()
```

<a id="sym-1316389"></a>

## USkeleton::PostDuplicate

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 394 · function

```
void USkeleton::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 394–403

```
396 Вызывает Super::PostDuplicate(bDuplicateForPIE)
398 Если (!bDuplicateForPIE)
401   Вызывает RegenerateGuid()
```

<a id="sym-1316390"></a>

## USkeleton::Serialize

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 405 · function

```
void USkeleton::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 405–518

```
407 Вызывает Ar.UsingCustomVersion(FAnimObjectVersion::GUID)
408 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
410 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT("USkeleton::Serialize"), STAT_Skeleton_Serialize, STATGROUP_LoadTime )
412 Вызывает Super::Serialize(Ar)
414 Если ( Ar.UEVer() >= VER_UE4_REFERENCE_SKELETON_REFACTOR )
416   Операция — Ar << ReferenceSkeleton
419 Если (Ar.UEVer() >= VER_UE4_FIX_ANIMATIONBASEPOSE_SERIALIZATION)
422   Если (Ar.IsLoading())
424     Объявляет — int32 NumOfRetargetSources;
425     Операция — Ar << NumOfRetargetSources
427     Объявляет — FName RetargetSourceName;
428     Объявляет — FReferencePose RetargetSource;
429     Вызывает AnimRetargetSources.Empty(NumOfRetargetSources)
430     Цикл — for (int32 Index=0; Index<NumOfRetargetSources; ++Index)
432       Операция — Ar << RetargetSourceName
433       Вызывает SerializeReferencePose(Ar, RetargetSource, this)
435       Вызывает AnimRetargetSources.Add(RetargetSourceName, RetargetSource)
438   Иначе
440     Объявляет — int32 NumOfRetargetSources = AnimRetargetSources.Num();
441     Операция — Ar << NumOfRetargetSources
443     Цикл — for (auto Iter = AnimRetargetSources.CreateIterator(); Iter; ++Iter)
445       Операция — Ar << Iter.Key()
446       Вызывает SerializeReferencePose(Ar, Iter.Value(), this)
450 Иначе
453   Цикл — for (auto Iter = AnimRetargetSources.CreateIterator(); Iter; ++Iter)
455     Операция — Ar << Iter.Key()
456     Вызывает SerializeReferencePose(Ar, Iter.Value(), this)
460 Если (Ar.UEVer() < VER_UE4_SKELETON_GUID_SERIALIZATION)
462   Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton '%ls' has not been saved since version 'VER_UE4_SKELETON_GUID_SERIALIZATION' This asset will not cook deterministically until it is resaved.", *GetPathName())
463   Вызывает RegenerateGuid()
465 Иначе
467   Операция — Ar << Guid
470 Ветка препроцессора — #if WITH_EDITORONLY_DATA
473   Если (Ar.UEVer() >= VER_UE4_SKELETON_ADD_SMARTNAMES)
475     Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
476     Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::RemovedSmartNameContainerPayload)
479       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SmartNames_DEPRECATED.Serialize(Ar, IsTemplate());
481       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
487 Если (Ar.UEVer() < VER_UE4_FIX_SLOT_NAME_DUPLICATION)
490   Вызывает BuildSlotToGroupMap(true)
492 Иначе
494   Вызывает BuildSlotToGroupMap()
497 Ветка препроцессора — #if WITH_EDITORONLY_DATA
498   Если (Ar.UEVer() < VER_UE4_SKELETON_ASSET_PROPERTY_TYPE_CHANGE)
500     Вызывает PreviewAttachedAssetContainer.SaveAttachedObjectsFromDeprecatedProperties()
504 Если (Ar.CustomVer(FAnimObjectVersion::GUID) >= FAnimObjectVersion::StoreMarkerNamesOnSkeleton)
506   Объявляет — FStripDataFlags StripFlags(Ar);
507   Если (!StripFlags.IsEditorDataStripped())
509     Операция — Ar << ExistingMarkerNames
513 Если (Ar.IsLoading())
515   Объявляет — const bool bRebuildNameMap = false;
516   Вызывает ReferenceSkeleton.RebuildRefSkeleton(this, bRebuildNameMap)
```

<a id="sym-1316391"></a>

## USkeleton::PreEditUndo

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 521 · function

```
void USkeleton::PreEditUndo()
```

Передаёт управление ClearCacheData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 521–525

```
524 Вызывает ClearCacheData()
```

<a id="sym-1316392"></a>

## USkeleton::PostEditUndo

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 527 · function

```
void USkeleton::PostEditUndo()
```

AST · строки 527–534

```
529 Вызывает Super::PostEditUndo()
533 Вызывает HandleVirtualBoneChanges()
```

<a id="sym-1316393"></a>

## USkeleton::ConvertToFReferenceSkeleton

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 538 · function

```
void USkeleton::ConvertToFReferenceSkeleton()
```

AST · строки 538–563

```
540 Ветка препроцессора — #if WITH_EDITORONLY_DATA
541   Объявляет — FReferenceSkeletonModifier RefSkelModifier(ReferenceSkeleton, this);
543   Вызывает check( BoneTree.Num() == RefLocalPoses_DEPRECATED.Num() )
545   Объявляет — const int32 NumRefBones = RefLocalPoses_DEPRECATED.Num();
546   Вызывает ReferenceSkeleton.Empty()
548   Цикл — for(int32 BoneIndex=0; BoneIndex<NumRefBones; BoneIndex++)
550     Объявляет — const FBoneNode& BoneNode = BoneTree[BoneIndex];
551     Объявляет — FMeshBoneInfo BoneInfo(BoneNode.Name_DEPRECATED, BoneNode.Name_DEPRECATED.ToString(), BoneNode.ParentIndex_DEPRECATED);
552     Объявляет — const FTransform& BoneTransform = RefLocalPoses_DEPRECATED[BoneIndex];
555     Вызывает RefSkelModifier.Add(BoneInfo, BoneTransform)
561   Вызывает ensure (AnimRetargetSources.Num() == 0)
```

<a id="sym-1316394"></a>

## USkeleton::RemoveMarkerName

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 568 · function

```
bool USkeleton::RemoveMarkerName(FName MarkerName)
```

AST · строки 568–576

```
570 Если (ExistingMarkerNames.Contains(MarkerName))
572   Вызывает Modify()
575 Возвращает ExistingMarkerNames.Remove(MarkerName) != 0
```

<a id="sym-1316395"></a>

## USkeleton::RenameMarkerName

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 578 · function

```
bool USkeleton::RenameMarkerName(FName InOldName,FName InNewName)
```

AST · строки 578–600

```
580 Если (ExistingMarkerNames.Contains(InOldName))
582   Вызывает Modify()
585 Если (ExistingMarkerNames.Contains(InNewName))
587   Возвращает ExistingMarkerNames.Remove(InOldName) != 0
590 Перебор — for(FName& MarkerName : ExistingMarkerNames)
592   Если (MarkerName == InOldName)
594     Записывает в MarkerName значение InNewName
595     Возвращает true
599 Возвращает false
```

<a id="sym-1316396"></a>

## USkeleton::DoesParentChainMatch

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 604 · function

```
bool USkeleton::DoesParentChainMatch(int32 StartBoneIndex,const USkinnedAsset * InSkinnedAsset) const
```

AST · строки 604–646

```
606 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeleton::DoesParentChainMatch)
607 Объявляет — const FReferenceSkeleton& SkeletonRefSkel = ReferenceSkeleton;
608 Объявляет — const FReferenceSkeleton& MeshRefSkel = InSkinnedAsset->GetRefSkeleton();
611 Если ( StartBoneIndex == 0 )
614   Возвращает (SkeletonRefSkel.GetBoneName(0) == MeshRefSkel.GetBoneName(0))
617 Объявляет — int32 SkeletonBoneIndex = StartBoneIndex;
619 Объявляет — int32 MeshBoneIndex = MeshRefSkel.FindBoneIndex( SkeletonRefSkel.GetBoneName(SkeletonBoneIndex) );
620 Если ( MeshBoneIndex == INDEX_NONE )
622   Возвращает false
624 Тело цикла — do
627   Объявляет — int32 ParentSkeletonBoneIndex = SkeletonRefSkel.GetParentIndex(SkeletonBoneIndex);
628   Объявляет — int32 ParentMeshBoneIndex = MeshRefSkel.GetParentIndex(MeshBoneIndex);
631   Если ( (ParentSkeletonBoneIndex == INDEX_NONE) || (ParentMeshBoneIndex == INDEX_NONE) )
633     Возвращает (ParentSkeletonBoneIndex == ParentMeshBoneIndex)
637   Если ( SkeletonRefSkel.GetBoneName(ParentSkeletonBoneIndex) != MeshRefSkel.GetBoneName(ParentMeshBoneIndex) )
639     Возвращает false
643   Записывает в SkeletonBoneIndex значение ParentSkeletonBoneIndex
644   Записывает в MeshBoneIndex значение ParentMeshBoneIndex
624 Условие продолжения — ( true )
```

<a id="sym-1316397"></a>

## USkeleton::IsCompatibleMesh

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 648 · function

```
bool USkeleton::IsCompatibleMesh(const USkinnedAsset * InSkinnedAsset,bool bDoParentChainCheck) const
```

AST · строки 648–723

```
650 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeleton::IsCompatibleMesh)
652 Объявляет — int32 NumOfBoneMatches = 0;
654 Объявляет — const FReferenceSkeleton& SkeletonRefSkel = ReferenceSkeleton;
655 Объявляет — const FReferenceSkeleton& MeshRefSkel = InSkinnedAsset->GetRefSkeleton();
656 Объявляет — const int32 NumBones = MeshRefSkel.GetRawBoneNum();
659 Цикл — for (int32 MeshBoneIndex=0; MeshBoneIndex<NumBones; MeshBoneIndex++)
661   Объявляет — FName MeshBoneName = MeshRefSkel.GetBoneName(MeshBoneIndex);
663   Объявляет — int32 SkeletonBoneIndex = SkeletonRefSkel.FindBoneIndex( MeshBoneName );
666   Если ( SkeletonBoneIndex != INDEX_NONE )
668     Операция — ++NumOfBoneMatches
671     Если (bDoParentChainCheck && !DoesParentChainMatch(SkeletonBoneIndex, InSkinnedAsset))
673       Вызывает UE_LOGF(LogAnimation, Verbose, "%ls : Hierarchy does not match.", *MeshBoneName.ToString())
674       Возвращает false
677   Иначе
679     Объявляет — int32 CurrentBoneId = MeshBoneIndex;
681     Цикл с условием — while (SkeletonBoneIndex == INDEX_NONE && CurrentBoneId != INDEX_NONE)
684       Объявляет — const int32 ParentMeshBoneIndex = MeshRefSkel.GetParentIndex(CurrentBoneId);
685       Если ( ParentMeshBoneIndex != INDEX_NONE )
688         Объявляет — FName ParentBoneName = MeshRefSkel.GetBoneName(ParentMeshBoneIndex);
689         Записывает в SkeletonBoneIndex значение SkeletonRefSkel.FindBoneIndex(ParentBoneName)
693       Если ( ParentMeshBoneIndex == 0 )
695         Выходит из ближайшего цикла или switch — break;
697       Иначе
699         Записывает в CurrentBoneId значение ParentMeshBoneIndex
704     Если ( SkeletonBoneIndex == INDEX_NONE )
706       Вызывает UE_LOGF(LogAnimation, Verbose, "%ls : Missing joint on skeleton.  Make sure to assign to the skeleton.", *MeshBoneName.ToString())
707       Возвращает false
711     Если (bDoParentChainCheck && !DoesParentChainMatch(SkeletonBoneIndex, InSkinnedAsset))
713       Вызывает UE_LOGF(LogAnimation, Verbose, "%ls : Hierarchy does not match.", *MeshBoneName.ToString())
714       Возвращает false
722 Возвращает (NumOfBoneMatches > 0)
```

<a id="sym-1316398"></a>

## USkeleton::ClearCacheData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 725 · function

```
void USkeleton::ClearCacheData()
```

AST · строки 725–731

```
728 Объявляет — UE::TWriteScopeLock Lock(SkinnedAssetLinkupCacheLock);
729 Вызывает SkinnedAssetLinkupCache.Empty()
```

<a id="sym-1316399"></a>

## USkeleton::FindOrAddMeshLinkupData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 733 · function

```
const FSkeletonToMeshLinkup & USkeleton::FindOrAddMeshLinkupData(const USkinnedAsset * InSkinnedAsset)
```

Границы Ctags · строки 733–745

```
735 Объявляет — const TUniquePtr<FSkeletonToMeshLinkup>* SkeletonToMeshLinkupPtr = nullptr;
738 Объявляет — UE::TReadScopeLock Lock(SkinnedAssetLinkupCacheLock);
739 Записывает в SkeletonToMeshLinkupPtr значение SkinnedAssetLinkupCache.Find(InSkinnedAsset)
742 Возвращает (SkeletonToMeshLinkupPtr != nullptr) ? *SkeletonToMeshLinkupPtr->Get() : AddMeshLinkupData(InSkinnedAsset)
```

<a id="sym-1316400"></a>

## USkeleton::AddMeshLinkupData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 747 · function

```
const FSkeletonToMeshLinkup & USkeleton::AddMeshLinkupData(const USkinnedAsset * InSkinnedAsset)
```

Границы Ctags · строки 747–766

```
749 Объявляет — TUniquePtr<FSkeletonToMeshLinkup> TmpLinkup = MakeUnique<FSkeletonToMeshLinkup>();
750 Вызывает BuildLinkupData(InSkinnedAsset, *TmpLinkup.Get())
752 Объявляет — const TObjectKey<USkinnedAsset> SkinnedAssetKey(InSkinnedAsset);
753 Объявляет — const uint32 SkinnedAssetHash = GetTypeHash(SkinnedAssetKey);
756 Объявляет — UE::TWriteScopeLock Lock(SkinnedAssetLinkupCacheLock);
757 Если (const TUniquePtr<FSkeletonToMeshLinkup>* SkeletonToMeshLinkupPtr = SkinnedAssetLinkupCache.FindByHash(SkinnedAssetHash, SkinnedAssetKey))
761   Возвращает *SkeletonToMeshLinkupPtr->Get()
764 Возвращает *SkinnedAssetLinkupCache.AddByHash(SkinnedAssetHash, SkinnedAssetKey, MoveTemp(TmpLinkup)).Get()
```

<a id="sym-1316401"></a>

## USkeleton::RemoveLinkup

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 768 · function

```
void USkeleton::RemoveLinkup(const USkinnedAsset * InSkinnedAsset)
```

AST · строки 768–774

```
771 Объявляет — UE::TWriteScopeLock Lock(SkinnedAssetLinkupCacheLock);
772 Вызывает SkinnedAssetLinkupCache.Remove(InSkinnedAsset)
```

<a id="sym-1316402"></a>

## USkeleton::BuildLinkupData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 776 · function

```
void USkeleton::BuildLinkupData(const USkinnedAsset * InSkinnedAsset,FSkeletonToMeshLinkup & NewMeshLinkup)
```

AST · строки 776–872

```
778 Объявляет — const FReferenceSkeleton& SkeletonRefSkel = ReferenceSkeleton;
779 Объявляет — const FReferenceSkeleton& MeshRefSkel = InSkinnedAsset->GetRefSkeleton();
784 Объявляет — const int32 NumMeshBones = MeshRefSkel.GetNum();
785 Вызывает NewMeshLinkup.MeshToSkeletonTable.Empty(NumMeshBones)
786 Вызывает NewMeshLinkup.MeshToSkeletonTable.AddUninitialized(NumMeshBones)
788 Ветка препроцессора — #if WITH_EDITOR
789   Объявляет — TArray<FString> MissingBoneNames;
790   Объявляет — bool bPopulatedMissingBoneNames = false;
793 Цикл — for (int32 MeshBoneIndex = 0; MeshBoneIndex < NumMeshBones; MeshBoneIndex++)
795   Объявляет — const FName MeshBoneName = MeshRefSkel.GetBoneName(MeshBoneIndex);
796   Объявляет — int32 SkeletonBoneIndex = SkeletonRefSkel.FindBoneIndex(MeshBoneName);
798   Если (SkeletonBoneIndex == INDEX_NONE)
800     Объявляет — bool bSpawnedErrorMessage = false;
802     Ветка препроцессора — #if WITH_EDITOR
808       Если (!bPopulatedMissingBoneNames)
810         Вызывает MissingBoneNames.Add(MeshBoneName.ToString())
811         Цикл — for (int32 CheckMeshBoneIndex = MeshBoneIndex + 1; CheckMeshBoneIndex < NumMeshBones; ++CheckMeshBoneIndex)
813           Объявляет — const FName MissingMeshBoneName = MeshRefSkel.GetBoneName(CheckMeshBoneIndex);
814           Если (SkeletonRefSkel.FindBoneIndex(MissingMeshBoneName) == INDEX_NONE)
816             Вызывает MissingBoneNames.Add(MissingMeshBoneName.ToString())
819         Записывает в bPopulatedMissingBoneNames значение true
823       Объявляет — const bool bSuccessfulMerge = MergeAllBonesToBoneTree(InSkinnedAsset);
826       Записывает в SkeletonBoneIndex значение SkeletonRefSkel.FindBoneIndex(MeshBoneName)
828       Объявляет — static FName NAME_LoadErrors("LoadErrors");
830       Если (IsInGameThread() || IsInSlateThread())
834         Объявляет — const FString AllMissingBonesNames = bSuccessfulMerge ? FString::Join(MissingBoneNames, TEXT(",")) : MeshBoneName.ToString();
836         Объявляет — FMessageLog LoadErrors(NAME_LoadErrors);
838         Объявляет — TSharedRef<FTokenizedMessage> Message = LoadErrors.Info();
839         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("SkeletonBuildLinkupMissingBones1", "The Skeleton ")))
840         Вызывает Message->AddToken(FAssetNameToken::Create(GetPathName(), FText::FromString(GetNameSafe(this))))
841         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("SkeletonBuildLinkupMissingBones2", " is missing bones that SkeletalMesh ")))
842         Вызывает Message->AddToken(FAssetNameToken::Create(InSkinnedAsset->GetPathName(), FText::FromString(GetNameSafe(InSkinnedAsset))))
843         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("SkeletonBuildLinkupMissingBones3", "  needs. They will be added now. Please save the Skeleton!")))
844         Вызывает Message->AddToken(FTextToken::Create(FText::Format(LOCTEXT("SkeletonBuildLinkupMissingBones4", " Missing bone name(s): {0}"), FText::FromString(AllMissingBonesNames))))
845         Вызывает LoadErrors.Open()
847         Записывает в bSpawnedErrorMessage значение true
852     Если (!bSpawnedErrorMessage)
855       Вызывает UE_LOGF(LogAnimation, Error, "USkeleton::BuildLinkup: The Skeleton %ls, is missing bones that SkeletalMesh %ls needs. MeshBoneName %ls", *GetNameSafe(this), *GetNameSafe(InSkinnedAsset), *MeshBoneName.ToString())
860   Записывает в NewMeshLinkup.MeshToSkeletonTable[MeshBoneIndex] значение SkeletonBoneIndex
863 Объявляет — const int32 NumSkeletonBones = SkeletonRefSkel.GetNum();
864 Вызывает NewMeshLinkup.SkeletonToMeshTable.Empty(NumSkeletonBones)
865 Вызывает NewMeshLinkup.SkeletonToMeshTable.AddUninitialized(NumSkeletonBones)
867 Цикл — for (int32 SkeletonBoneIndex=0; SkeletonBoneIndex<NumSkeletonBones; SkeletonBoneIndex++)
869   Объявляет — const int32 MeshBoneIndex = MeshRefSkel.FindBoneIndex( SkeletonRefSkel.GetBoneName(SkeletonBoneIndex) );
870   Записывает в NewMeshLinkup.SkeletonToMeshTable[SkeletonBoneIndex] значение MeshBoneIndex
```

<a id="sym-1316403"></a>

## USkeleton::RebuildLinkup

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 875 · function

```
void USkeleton::RebuildLinkup(const USkinnedAsset * InSkinnedAsset)
```

AST · строки 875–881

```
878 Вызывает RemoveLinkup(InSkinnedAsset)
880 Вызывает AddMeshLinkupData(InSkinnedAsset)
```

<a id="sym-1316404"></a>

## USkeleton::UpdateReferencePoseFromMesh

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 883 · function

```
void USkeleton::UpdateReferencePoseFromMesh(const USkinnedAsset * InSkinnedAsset)
```

AST · строки 883–900

```
885 Вызывает check(InSkinnedAsset)
887 Объявляет — FReferenceSkeletonModifier RefSkelModifier(ReferenceSkeleton, this);
889 Цикл — for (int32 BoneIndex = 0; BoneIndex < ReferenceSkeleton.GetRawBoneNum(); BoneIndex++)
892   Объявляет — const int32 MeshBoneIndex = InSkinnedAsset->GetRefSkeleton().FindRawBoneIndex(ReferenceSkeleton.GetBoneName(BoneIndex));
893   Если (MeshBoneIndex != INDEX_NONE)
895     Вызывает RefSkelModifier.UpdateRefPoseTransform(BoneIndex, InSkinnedAsset->GetRefSkeleton().GetRefBonePose()[MeshBoneIndex])
899 Вызывает MarkPackageDirty()
```

<a id="sym-1316405"></a>

## USkeleton::RecreateBoneTree

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 902 · function

```
bool USkeleton::RecreateBoneTree(USkinnedAsset * InSkinnedAsset)
```

AST · строки 902–915

```
904 Если ( InSkinnedAsset )
907   Вызывает RegenerateGuid()
908   Вызывает BoneTree.Empty()
909   Вызывает ReferenceSkeleton.Empty()
911   Возвращает MergeAllBonesToBoneTree(InSkinnedAsset)
914 Возвращает false
```

<a id="sym-1316406"></a>

## USkeleton::MergeAllBonesToBoneTree

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 917 · function

```
bool USkeleton::MergeAllBonesToBoneTree(const USkinnedAsset * InSkinnedAsset,bool bShowProgress)
```

AST · строки 917–940

```
919 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeleton::MergeAllBonesToBoneTree)
920 Если ( InSkinnedAsset )
922   Объявляет — TArray<int32> RequiredBoneIndices;
925   Вызывает RequiredBoneIndices.AddUninitialized(InSkinnedAsset->GetRefSkeleton().GetRawBoneNum())
927   Цикл — for (int32 I=0; I<InSkinnedAsset->GetRefSkeleton().GetRawBoneNum(); ++I)
929     Записывает в RequiredBoneIndices[I] значение I
932   Если ( RequiredBoneIndices.Num() > 0 )
935     Возвращает MergeBonesToBoneTree( InSkinnedAsset, RequiredBoneIndices, bShowProgress)
939 Возвращает false
```

<a id="sym-1316407"></a>

## USkeleton::CreateReferenceSkeletonFromMesh

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 942 · function

```
bool USkeleton::CreateReferenceSkeletonFromMesh(const USkinnedAsset * InSkinnedAsset,const TArray<int32> & RequiredRefBones)
```

AST · строки 942–981

```
944 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeleton::CreateReferenceSkeletonFromMesh)
946 Объявляет — TArray<int32> FilteredRequiredBones;
947 Вызывает FAnimationRuntime::ExcludeBonesWithNoParents(RequiredRefBones, InSkinnedAsset->GetRefSkeleton(), FilteredRequiredBones)
949 Объявляет — FReferenceSkeletonModifier RefSkelModifier(ReferenceSkeleton, this);
951 Если ( FilteredRequiredBones.Num() > 0 )
953   Объявляет — const int32 NumBones = FilteredRequiredBones.Num();
954   Вызывает ReferenceSkeleton.Empty(NumBones)
955   Вызывает BoneTree.Empty(NumBones)
956   Вызывает BoneTree.AddZeroed(NumBones)
958   Цикл — for (int32 Index=0; Index<FilteredRequiredBones.Num(); Index++)
960     Объявляет — const int32& BoneIndex = FilteredRequiredBones[Index];
962     Объявляет — FMeshBoneInfo NewMeshBoneInfo = InSkinnedAsset->GetRefSkeleton().GetRefBoneInfo()[BoneIndex];
964     Если ( BoneIndex == 0 )
966       Записывает в NewMeshBoneInfo.ParentIndex значение INDEX_NONE
968     Иначе
970       Объявляет — const int32 ParentIndex = InSkinnedAsset->GetRefSkeleton().GetParentIndex(BoneIndex);
971       Объявляет — const FName ParentName = InSkinnedAsset->GetRefSkeleton().GetBoneName(ParentIndex);
972       Записывает в NewMeshBoneInfo.ParentIndex значение ReferenceSkeleton.FindRawBoneIndex(ParentName)
974     Вызывает RefSkelModifier.Add(NewMeshBoneInfo, InSkinnedAsset->GetRefSkeleton().GetRefBonePose()[BoneIndex])
977   Возвращает true
980 Возвращает false
```

<a id="sym-1316408"></a>

## USkeleton::MergeBonesToBoneTree

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 984 · function

```
bool USkeleton::MergeBonesToBoneTree(const USkinnedAsset * InSkinnedAsset,const TArray<int32> & RequiredRefBones,bool bShowProgress)
```

AST · строки 984–1118

```
987 Объявляет — bool bSuccess = false;
988 Объявляет — bool bShouldHandleHierarchyChange = false;
991 Вызывает ClearCacheData()
994 Если ( BoneTree.Num() == 0 )
996   Записывает в bSuccess значение CreateReferenceSkeletonFromMesh(InSkinnedAsset, RequiredRefBones)
997   Записывает в bShouldHandleHierarchyChange значение true
999 Иначе
1002   Объявляет — const bool bDoParentChainCheck = !CVarAllowIncompatibleSkeletalMeshMerge.GetValueOnGameThread();
1003   Если ( IsCompatibleMesh(InSkinnedAsset, bDoParentChainCheck) )
1005     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeleton::MergeBonesToBoneTree::CompatibleBranch)
1007     Объявляет — const FReferenceSkeleton& InputRefSkeleton = InSkinnedAsset->GetRefSkeleton();
1008     Объявляет — const TArray<FMeshBoneInfo>& InputBoneInfos = InputRefSkeleton.GetRefBoneInfo();
1011     Объявляет — TArray<int32> FilteredRequiredBones;
1012     Вызывает FAnimationRuntime::ExcludeBonesWithNoParents(RequiredRefBones, InputRefSkeleton, FilteredRequiredBones)
1016     Объявляет — FReferenceSkeletonModifier RefSkelModifier(ReferenceSkeleton, this);
1019     Перебор — for (const int32 MeshBoneIndex : FilteredRequiredBones)
1021       Объявляет — const FName& InputBoneName = InputRefSkeleton.GetBoneName(MeshBoneIndex);
1022       Объявляет — const int32 SkeletonBoneIndex = ReferenceSkeleton.FindRawBoneIndex(InputBoneName);
1025       Если ( SkeletonBoneIndex == INDEX_NONE )
1027         Объявляет — FMeshBoneInfo NewMeshBoneInfo = InputBoneInfos[MeshBoneIndex];
1029         Если ( ReferenceSkeleton.GetRawBoneNum() == 0 )
1031           Записывает в NewMeshBoneInfo.ParentIndex значение INDEX_NONE
1033         Иначе
1035           Записывает в NewMeshBoneInfo.ParentIndex значение ReferenceSkeleton.FindRawBoneIndex(InputRefSkeleton.GetBoneName(InputRefSkeleton.GetParentIndex(MeshBoneIndex)))
1038         Вызывает RefSkelModifier.Add(NewMeshBoneInfo, InputRefSkeleton.GetRefBonePose()[MeshBoneIndex])
1039         Вызывает BoneTree.AddDefaulted(1)
1040         Записывает в bShouldHandleHierarchyChange значение true
1042       Иначе
1045         Объявляет — const FName& BoneName = ReferenceSkeleton.GetBoneName(SkeletonBoneIndex);
1046         Если (InputBoneName == BoneName && !InputBoneName.IsEqual(BoneName, ENameCase::CaseSensitive))
1048           Вызывает RefSkelModifier.Rename(BoneName, InputBoneName)
1055     Объявляет — FReferenceSkeletonModifier RefSkelModifier(ReferenceSkeleton, this);
1057     Объявляет — TMap<FName, FBoneNode> NameToBoneNode;
1058     Объявляет — const int32 NumBones = BoneTree.Num();
1059     Вызывает check(NumBones == ReferenceSkeleton.GetRawRefBoneInfo().Num())
1062     Перебор — for (const int32 MeshBoneIndex : FilteredRequiredBones)
1064       Объявляет — const FName BoneName = InputRefSkeleton.GetBoneName(MeshBoneIndex);
1065       Объявляет — const int32 SkeletonBoneIndex = ReferenceSkeleton.FindRawBoneIndex(BoneName);
1067       Если (SkeletonBoneIndex != INDEX_NONE)
1070         Объявляет — const int32 MeshParentIndex = InputRefSkeleton.GetParentIndex(MeshBoneIndex);
1071         Объявляет — const int32 SkeletonParentIndex = ReferenceSkeleton.GetRawParentIndex(SkeletonBoneIndex);
1072         Объявляет — const FName MeshParentName = MeshParentIndex != INDEX_NONE ? InputRefSkeleton.GetBoneName(MeshParentIndex) : NAME_None;
1073         Объявляет — const FName SkeletonParentName = SkeletonParentIndex != INDEX_NONE ? ReferenceSkeleton.GetRawRefBoneInfo()[SkeletonParentIndex].Name : NAME_None;
1075         Если (MeshParentName != SkeletonParentName)
1078           Если (NameToBoneNode.Num() == 0)
1080             Вызывает NameToBoneNode.Reserve(NumBones)
1081             Цикл — for(int32 BoneTreeIndex = 0; BoneTreeIndex < NumBones; ++BoneTreeIndex)
1083               Вызывает NameToBoneNode.Add(ReferenceSkeleton.GetRawRefBoneInfo()[BoneTreeIndex].Name, BoneTree[BoneTreeIndex])
1087           Вызывает RefSkelModifier.SetParent(BoneName, MeshParentName)
1088           Записывает в bShouldHandleHierarchyChange значение true
1093     Если (NameToBoneNode.Num() > 0)
1096       Вызывает BoneTree.Reset()
1097       Цикл — for(int32 BoneTreeIndex = 0; BoneTreeIndex < NumBones; ++BoneTreeIndex)
1099         Объявляет — FName BoneName = ReferenceSkeleton.GetRawRefBoneInfo()[BoneTreeIndex].Name;
1100         Вызывает BoneTree.Add(NameToBoneNode.FindChecked(BoneName))
1105     Записывает в bSuccess значение true
1110 Если (bShouldHandleHierarchyChange)
1112   Ветка препроцессора — #if WITH_EDITOR
1113     Вызывает HandleSkeletonHierarchyChange(bShowProgress)
1117 Возвращает bSuccess
```

<a id="sym-1316409"></a>

## USkeleton::SetBoneTranslationRetargetingMode

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1120 · function

```
void USkeleton::SetBoneTranslationRetargetingMode(const int32 BoneIndex,EBoneTranslationRetargetingMode::Type NewRetargetingMode,bool bChildrenToo)
```

AST · строки 1120–1136

```
1122 Записывает в BoneTree[BoneIndex].TranslationRetargetingMode значение NewRetargetingMode
1124 Если ( bChildrenToo )
1127   Объявляет — const int32 NumBones = ReferenceSkeleton.GetRawBoneNum();
1128   Цикл — for(int32 ChildIndex=BoneIndex+1; ChildIndex<NumBones; ChildIndex++)
1130     Если ( ReferenceSkeleton.BoneIsChildOf(ChildIndex, BoneIndex) )
1132       Записывает в BoneTree[ChildIndex].TranslationRetargetingMode значение NewRetargetingMode
```

<a id="sym-1316410"></a>

## USkeleton::GetRefLocalPoses

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1138 · function

```
const TArray<FTransform> & USkeleton::GetRefLocalPoses(FName RetargetSource) const
```

Границы Ctags · строки 1138–1148

```
1140 Если ( RetargetSource != NAME_None )
1142   Если (const FReferencePose* FoundRetargetSource = AnimRetargetSources.Find(RetargetSource))
1144     Возвращает FoundRetargetSource->ReferencePose
1147 Возвращает ReferenceSkeleton.GetRefBonePose()
```

<a id="sym-1316411"></a>

## USkeleton::GetRetargetSourceForMesh

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1152 · function

```
FName USkeleton::GetRetargetSourceForMesh(USkinnedAsset * InSkinnedAsset) const
```

AST · строки 1152–1164

```
1154 Объявляет — FSoftObjectPath MeshPath(InSkinnedAsset);
1155 Перебор — for(const TPair<FName, FReferencePose>& AnimRetargetSource : AnimRetargetSources)
1157   Если (AnimRetargetSource.Value.SourceReferenceMesh.ToSoftObjectPath() == MeshPath)
1159     Возвращает AnimRetargetSource.Key
1163 Возвращает NAME_None
```

<a id="sym-1316412"></a>

## USkeleton::GetRetargetSources

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1166 · function

```
void USkeleton::GetRetargetSources(TArray<FName> & OutRetargetSources) const
```

AST · строки 1166–1172

```
1168 Перебор — for(const TPair<FName, FReferencePose>& AnimRetargetSource : AnimRetargetSources)
1170   Вызывает OutRetargetSources.Add(AnimRetargetSource.Key)
```

<a id="sym-1316413"></a>

## USkeleton::GetSkeletonBoneIndexFromMeshBoneIndex

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1176 · function

```
int32 USkeleton::GetSkeletonBoneIndexFromMeshBoneIndex(const USkinnedAsset * InSkinnedAsset,const int32 MeshBoneIndex)
```

AST · строки 1176–1181

```
1178 Вызывает check(MeshBoneIndex != INDEX_NONE)
1179 Объявляет — const FSkeletonToMeshLinkup& LinkupTable = FindOrAddMeshLinkupData(InSkinnedAsset);
1180 Возвращает LinkupTable.MeshToSkeletonTable[MeshBoneIndex]
```

<a id="sym-1316414"></a>

## USkeleton::GetMeshBoneIndexFromSkeletonBoneIndex

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1183 · function

```
int32 USkeleton::GetMeshBoneIndexFromSkeletonBoneIndex(const USkinnedAsset * InSkinnedAsset,const int32 SkeletonBoneIndex)
```

AST · строки 1183–1188

```
1185 Вызывает check(SkeletonBoneIndex != INDEX_NONE)
1186 Объявляет — const FSkeletonToMeshLinkup& LinkupTable = FindOrAddMeshLinkupData(InSkinnedAsset);
1187 Возвращает LinkupTable.SkeletonToMeshTable[SkeletonBoneIndex]
```

<a id="sym-1316415"></a>

## USkeleton::GetPreviewMesh

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1191 · function

```
USkeletalMesh * USkeleton::GetPreviewMesh(bool bFindIfNotSet)
```

AST · строки 1191–1218

```
1193 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1194   Объявляет — USkeletalMesh* PreviewMesh = PreviewSkeletalMesh.LoadSynchronous();
1196   Если (PreviewMesh && !IsCompatibleForEditor(PreviewMesh->GetSkeleton()))
1198     Вызывает PreviewSkeletalMesh.Reset()
1199     Записывает в PreviewMesh значение nullptr
1203   Если (!PreviewMesh && bFindIfNotSet)
1205     Объявляет — USkeletalMesh* CompatibleSkeletalMesh = FindCompatibleMesh();
1206     Если (CompatibleSkeletalMesh)
1208       Вызывает SetPreviewMesh(CompatibleSkeletalMesh, false)
1210       Записывает в PreviewMesh значение PreviewSkeletalMesh.Get()
1214   Возвращает PreviewMesh
1215   Ветка препроцессора — #else
1216     Возвращает nullptr
```

<a id="sym-1316416"></a>

## USkeleton::GetPreviewMesh

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1220 · function

```
USkeletalMesh * USkeleton::GetPreviewMesh() const
```

AST · строки 1220–1231

```
1222 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1223   Если (!PreviewSkeletalMesh.IsValid())
1225     Вызывает PreviewSkeletalMesh.LoadSynchronous()
1227   Возвращает PreviewSkeletalMesh.Get()
1228   Ветка препроцессора — #else
1229     Возвращает nullptr
```

<a id="sym-1316417"></a>

## USkeleton::SetPreviewMesh

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1233 · function

```
void USkeleton::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty)
```

AST · строки 1233–1243

```
1235 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1236   Если (bMarkAsDirty)
1238     Вызывает Modify()
1241   Записывает в PreviewSkeletalMesh значение PreviewMesh
```

<a id="sym-1316418"></a>

## USkeleton::UpdateRetargetSource

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1246 · function

```
void USkeleton::UpdateRetargetSource(const FName Name)
```

AST · строки 1246–1273

```
1248 Объявляет — FReferencePose * PoseFound = AnimRetargetSources.Find(Name);
1250 Если (PoseFound)
1252   Объявляет — USkeletalMesh* ReferenceMesh;
1254   Если (PoseFound->SourceReferenceMesh.IsValid())
1256     Записывает в ReferenceMesh значение PoseFound->SourceReferenceMesh.Get()
1258   Иначе
1260     Вызывает PoseFound->SourceReferenceMesh.LoadSynchronous()
1261     Записывает в ReferenceMesh значение PoseFound->SourceReferenceMesh.Get()
1264   Если (ReferenceMesh)
1266     Вызывает FAnimationRuntime::MakeSkeletonRefPoseFromMesh(ReferenceMesh, this, PoseFound->ReferencePose)
1268   Иначе
1270     Вызывает UE_LOGF(LogAnimation, Warning, "Reference Mesh for Retarget Source %ls has been removed.", *GetName())
```

<a id="sym-1316419"></a>

## USkeleton::RefreshAllRetargetSources

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1275 · function

```
void USkeleton::RefreshAllRetargetSources()
```

AST · строки 1275–1281

```
1277 Цикл — for (auto Iter = AnimRetargetSources.CreateConstIterator(); Iter; ++Iter)
1279   Вызывает UpdateRetargetSource(Iter.Key())
```

<a id="sym-1316420"></a>

## USkeleton::GetChildBones

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1283 · function

```
int32 USkeleton::GetChildBones(int32 ParentBoneIndex,TArray<int32> & Children) const
```

Возвращает результат ReferenceSkeleton.GetDirectChildBones с аргументами ParentBoneIndex, Children. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1283–1286

```
1285 Возвращает ReferenceSkeleton.GetDirectChildBones(ParentBoneIndex, Children)
```

<a id="sym-1316421"></a>

## USkeleton::CollectAnimationNotifies

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1288 · function

```
void USkeleton::CollectAnimationNotifies(TArray<FName> & OutNotifies) const
```

AST · строки 1288–1328

```
1291 Если (&AnimationNotifies != &OutNotifies)
1293   Перебор — for(const FName& NotifyName : AnimationNotifies)
1295     Вызывает OutNotifies.AddUnique(NotifyName)
1299 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1304 Объявляет — TArray<FAssetData> AssetList;
1305 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UAnimSequenceBase::StaticClass()->GetClassPathName(), AssetList, true)
1308 Объявляет — FString CurrentSkeletonName = FAssetData(this).GetExportTextName();
1309 Цикл — for (auto Iter = AssetList.CreateConstIterator(); Iter; ++Iter)
1311   Объявляет — const FAssetData& Asset = *Iter;
1312   Объявляет — const FString SkeletonValue = Asset.GetTagValueRef<FString>(TEXT("Skeleton"));
1313   Если (SkeletonValue == CurrentSkeletonName)
1315     Объявляет — FString Value;
1316     Если (Asset.GetTagValue(USkeleton::AnimNotifyTag, Value))
1318       Объявляет — TArray<FString> NotifyList;
1319       Вызывает Value.ParseIntoArray(NotifyList, *USkeleton::AnimNotifyTagDelimiter, true)
1320       Цикл — for (auto NotifyIter = NotifyList.CreateConstIterator(); NotifyIter; ++NotifyIter)
1322         Объявляет — FString NotifyName = *NotifyIter;
1323         Вызывает OutNotifies.AddUnique(FName(*NotifyName))
```

<a id="sym-1316422"></a>

## USkeleton::AddNewAnimationNotify

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1330 · function

```
void USkeleton::AddNewAnimationNotify(FName NewAnimNotifyName)
```

AST · строки 1330–1336

```
1332 Если (NewAnimNotifyName!=NAME_None)
1334   Вызывает AnimationNotifies.AddUnique( NewAnimNotifyName)
```

<a id="sym-1316423"></a>

## USkeleton::RemoveAnimationNotify

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1338 · function

```
void USkeleton::RemoveAnimationNotify(FName AnimNotifyName)
```

AST · строки 1338–1344

```
1340 Если (AnimNotifyName != NAME_None)
1342   Вызывает AnimationNotifies.Remove(AnimNotifyName)
```

<a id="sym-1316424"></a>

## USkeleton::RenameAnimationNotify

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1346 · function

```
void USkeleton::RenameAnimationNotify(FName OldAnimNotifyName,FName NewAnimNotifyName)
```

AST · строки 1346–1359

```
1348 Если (!AnimationNotifies.Contains(NewAnimNotifyName))
1350   Перебор — for(FName& NotifyName : AnimationNotifies)
1352     Если (NotifyName == OldAnimNotifyName)
1354       Записывает в NotifyName значение NewAnimNotifyName
1355       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1316425"></a>

## USkeleton::FindCompatibleMesh

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1361 · function

```
USkeletalMesh * USkeleton::FindCompatibleMesh() const
```

AST · строки 1361–1380

```
1363 Объявляет — FARFilter Filter;
1364 Вызывает Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
1366 Объявляет — FString SkeletonString = FAssetData(this).GetExportTextName();
1368 Вызывает Filter.TagsAndValues.Add(USkeletalMesh::GetSkeletonMemberName(), SkeletonString)
1370 Объявляет — TArray<FAssetData> AssetList;
1371 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1372 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetList)
1374 Если (AssetList.Num() > 0)
1376   Возвращает Cast<USkeletalMesh>(AssetList[0].GetAsset())
1379 Возвращает nullptr
```

<a id="sym-1316426"></a>

## USkeleton::GetAssetPreviewMesh

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1382 · function

```
USkeletalMesh * USkeleton::GetAssetPreviewMesh(UObject * InAsset)
```

AST · строки 1382–1410

```
1384 Объявляет — USkeletalMesh* PreviewMesh = nullptr;
1388 Если (UAnimationAsset* AnimAsset = Cast<UAnimationAsset>(InAsset))
1390   Записывает в PreviewMesh значение AnimAsset->GetPreviewMesh()
1392 Иначе
1392   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InAsset))
1394     Записывает в PreviewMesh значение AnimBlueprint->GetPreviewMesh()
1397 Если (!PreviewMesh)
1400   Объявляет — const USkeleton* ThisSkeleton = this;
1401   Записывает в PreviewMesh значение ThisSkeleton->GetPreviewMesh()
1402   Если (PreviewMesh && !PreviewMesh->IsCompiling())
1405     Записывает в PreviewMesh значение GetPreviewMesh(false)
1409 Возвращает PreviewMesh
```

<a id="sym-1316427"></a>

## USkeleton::LoadAdditionalPreviewSkeletalMeshes

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1412 · function

```
void USkeleton::LoadAdditionalPreviewSkeletalMeshes()
```

Передаёт управление AdditionalPreviewSkeletalMeshes.LoadSynchronous без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1412–1415

```
1414 Вызывает AdditionalPreviewSkeletalMeshes.LoadSynchronous()
```

<a id="sym-1316428"></a>

## USkeleton::GetAdditionalPreviewSkeletalMeshes

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1417 · function

```
UDataAsset * USkeleton::GetAdditionalPreviewSkeletalMeshes() const
```

Возвращает результат AdditionalPreviewSkeletalMeshes.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1417–1420

```
1419 Возвращает AdditionalPreviewSkeletalMeshes.Get()
```

<a id="sym-1316429"></a>

## USkeleton::SetAdditionalPreviewSkeletalMeshes

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1422 · function

```
void USkeleton::SetAdditionalPreviewSkeletalMeshes(UDataAsset * InPreviewCollectionAsset)
```

AST · строки 1422–1427

```
1424 Вызывает Modify()
1426 Записывает в AdditionalPreviewSkeletalMeshes значение InPreviewCollectionAsset
```

<a id="sym-1316430"></a>

## USkeleton::ValidatePreviewAttachedObjects

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1429 · function

```
int32 USkeleton::ValidatePreviewAttachedObjects()
```

AST · строки 1429–1438

```
1431 Объявляет — int32 NumBrokenAssets = PreviewAttachedAssetContainer.ValidatePreviewAttachedObjects();
1433 Если (NumBrokenAssets > 0)
1435   Вызывает MarkPackageDirty()
1437 Возвращает NumBrokenAssets
```

<a id="sym-1316431"></a>

## USkeleton::RemoveBonesFromSkeleton

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1442 · function

```
void USkeleton::RemoveBonesFromSkeleton(const TArray<FName> & BonesToRemove,bool bRemoveChildBones)
```

AST · строки 1442–1454

```
1444 Объявляет — TArray<int32> BonesRemoved = ReferenceSkeleton.RemoveBonesByName(this, BonesToRemove);
1445 Если (BonesRemoved.Num() > 0)
1447   Вызывает BonesRemoved.Sort()
1448   Цикл — for(int32 Index = BonesRemoved.Num()-1; Index >=0; --Index)
1450     Вызывает BoneTree.RemoveAt(BonesRemoved[Index])
1452   Вызывает HandleSkeletonHierarchyChange()
```

<a id="sym-1316432"></a>

## USkeleton::HandleSkeletonHierarchyChange

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1456 · function

```
void USkeleton::HandleSkeletonHierarchyChange(bool bShowProgress)
```

AST · строки 1456–1527

```
1458 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeleton::HandleSkeletonHierarchyChange)
1459 Вызывает MarkPackageDirty()
1461 Вызывает RegenerateGuid()
1464 Вызывает ClearCacheData()
1466 Цикл — for (int i = VirtualBones.Num() - 1; i >= 0; --i)
1468   Объявляет — FVirtualBone& VB = VirtualBones[i];
1471   Если (ReferenceSkeleton.FindBoneIndex(VB.SourceBoneName) == INDEX_NONE || ReferenceSkeleton.FindBoneIndex(VB.TargetBoneName) == INDEX_NONE)
1475     Вызывает VirtualBones.RemoveAt(i)
1480 Вызывает UE::Anim::FSkeletonRemappingRegistry::Get().RefreshMappings(this)
1483 Объявляет — int32 NumLoadedAssets = 0;
1484 Цикл — for (TObjectIterator<UAnimationAsset> It; It; ++It)
1486   Объявляет — UAnimationAsset* CurrentAnimation = *It;
1487   Если (CurrentAnimation->GetSkeleton() == this)
1489     Операция — NumLoadedAssets++
1493 Объявляет — FScopedSlowTask SlowTask((float)NumLoadedAssets, LOCTEXT("HandleSkeletonHierarchyChange", "Rebuilding animations..."), bShowProgress);
1494 Если (bShowProgress)
1496   Вызывает SlowTask.MakeDialog()
1499 Цикл — for (TObjectIterator<UAnimationAsset> It; It; ++It)
1501   Объявляет — UAnimationAsset* CurrentAnimation = *It;
1502   Если (CurrentAnimation->GetSkeleton() == this)
1504     Если (bShowProgress)
1506       Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("HandleSkeletonHierarchyChange_Format", "Rebuilding Animation: {0}"), FText::FromString(CurrentAnimation->GetName())))
1509     Вызывает CurrentAnimation->ValidateSkeleton()
1513 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1514   Вызывает RefreshAllRetargetSources()
1517 Вызывает RefreshSkeletonMetaData()
1520 Перебор — for (UBlendProfile* Profile : BlendProfiles)
1522   Вызывает Profile->RefreshBoneEntriesFromName()
1523   Вызывает Profile->CleanupBoneEntries()
1526 Вызывает OnSkeletonHierarchyChanged.Broadcast()
```

<a id="sym-1316433"></a>

## USkeleton::HandleReferenceSkeletonChange

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1529 · function

```
void USkeleton::HandleReferenceSkeletonChange() const
```

AST · строки 1529–1533

```
1531 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeleton::HandleReferenceSkeletonChange)
1532 Вызывает OnReferenceSkeletonChanged.Broadcast()
```

<a id="sym-1316434"></a>

## USkeleton::RegisterOnSkeletonHierarchyChanged

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1535 · function

```
void USkeleton::RegisterOnSkeletonHierarchyChanged(const FOnSkeletonHierarchyChanged & Delegate)
```

Передаёт управление OnSkeletonHierarchyChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1535–1538

```
1537 Вызывает OnSkeletonHierarchyChanged.Add(Delegate)
```

<a id="sym-1316435"></a>

## USkeleton::UnregisterOnSkeletonHierarchyChanged

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1540 · function

```
void USkeleton::UnregisterOnSkeletonHierarchyChanged(FDelegateUserObject Unregister)
```

Передаёт управление OnSkeletonHierarchyChanged.RemoveAll с аргументами Unregister. Сам вызов записан как отдельная инструкция.

AST · строки 1540–1543

```
1542 Вызывает OnSkeletonHierarchyChanged.RemoveAll(Unregister)
```

<a id="sym-1316436"></a>

## USkeleton::RegisterOnReferenceSkeletonChanged

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1545 · function

```
void USkeleton::RegisterOnReferenceSkeletonChanged(const FOnReferenceSkeletonChanged & Delegate)
```

Передаёт управление OnReferenceSkeletonChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1545–1548

```
1547 Вызывает OnReferenceSkeletonChanged.Add(Delegate)
```

<a id="sym-1316437"></a>

## USkeleton::UnregisterOnReferenceSkeletonChanged

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1550 · function

```
void USkeleton::UnregisterOnReferenceSkeletonChanged(FDelegateUserObject Unregister)
```

Передаёт управление OnReferenceSkeletonChanged.RemoveAll с аргументами Unregister. Сам вызов записан как отдельная инструкция.

AST · строки 1550–1553

```
1552 Вызывает OnReferenceSkeletonChanged.RemoveAll(Unregister)
```

<a id="sym-1316438"></a>

## USkeleton::GetSlotGroups

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1559 · function

```
const TArray<FAnimSlotGroup> & USkeleton::GetSlotGroups() const
```

Границы Ctags · строки 1559–1562

```
1561 Возвращает SlotGroups
```

<a id="sym-1316439"></a>

## USkeleton::BuildSlotToGroupMap

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1564 · function

```
void USkeleton::BuildSlotToGroupMap(bool bInRemoveDuplicates)
```

AST · строки 1564–1593

```
1566 Вызывает SlotToGroupNameMap.Empty()
1568 Перебор — for (FAnimSlotGroup& SlotGroup : SlotGroups)
1570   Перебор — for (const FName& SlotName : SlotGroup.SlotNames)
1572     Вызывает SlotToGroupNameMap.Add(SlotName, SlotGroup.GroupName)
1577 Если (bInRemoveDuplicates)
1579   Перебор — for(FAnimSlotGroup& SlotGroup : SlotGroups)
1581     Вызывает SlotGroup.SlotNames.Empty(SlotGroup.SlotNames.Num())
1583     Перебор — for(TPair<FName, FName>& SlotToGroupPair : SlotToGroupNameMap)
1585       Если (SlotToGroupPair.Value == SlotGroup.GroupName)
1587         Вызывает SlotGroup.SlotNames.Add(SlotToGroupPair.Key)
```

<a id="sym-1316440"></a>

## USkeleton::FindAnimSlotGroup

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1595 · function

```
FAnimSlotGroup * USkeleton::FindAnimSlotGroup(const FName & InGroupName)
```

AST · строки 1595–1601

```
1597 Возвращает SlotGroups.FindByPredicate([&InGroupName](const FAnimSlotGroup& Item) { return Item.GroupName == InGroupName; })
```

<a id="sym-1316441"></a>

## USkeleton::FindAnimSlotGroup::__anon0acca8cc0202

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1598 · function

```
USkeleton::FindAnimSlotGroup::__anon0acca8cc0202(const FAnimSlotGroup& Item)
```

Лямбда AST · строки 1598–1600

```
1597 Захват лямбды — [&InGroupName]
1599 Возвращает Item.GroupName == InGroupName
```

<a id="sym-1316442"></a>

## USkeleton::FindAnimSlotGroup

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1603 · function

```
const FAnimSlotGroup * USkeleton::FindAnimSlotGroup(const FName & InGroupName) const
```

AST · строки 1603–1609

```
1605 Возвращает SlotGroups.FindByPredicate([&InGroupName](const FAnimSlotGroup& Item) { return Item.GroupName == InGroupName; })
```

<a id="sym-1316443"></a>

## USkeleton::FindAnimSlotGroup::__anon0acca8cc0302

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1606 · function

```
USkeleton::FindAnimSlotGroup::__anon0acca8cc0302(const FAnimSlotGroup& Item)
```

Лямбда AST · строки 1606–1608

```
1605 Захват лямбды — [&InGroupName]
1607 Возвращает Item.GroupName == InGroupName
```

<a id="sym-1316444"></a>

## USkeleton::ContainsSlotName

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1611 · function

```
bool USkeleton::ContainsSlotName(const FName & InSlotName) const
```

Возвращает результат SlotToGroupNameMap.Contains с аргументами InSlotName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1611–1614

```
1613 Возвращает SlotToGroupNameMap.Contains(InSlotName)
```

<a id="sym-1316445"></a>

## USkeleton::RegisterSlotNode

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1616 · function

```
bool USkeleton::RegisterSlotNode(const FName & InSlotName)
```

AST · строки 1616–1626

```
1619 Если (!ContainsSlotName(InSlotName))
1621   Вызывает SetSlotGroupName(InSlotName, FAnimSlotGroup::DefaultGroupName)
1622   Возвращает true
1625 Возвращает false
```

<a id="sym-1316446"></a>

## USkeleton::SetSlotGroupName

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1628 · function

```
void USkeleton::SetSlotGroupName(const FName & InSlotName,const FName & InGroupName)
```

AST · строки 1628–1659

```
1631 Объявляет — const FName* FoundGroupNamePtr = SlotToGroupNameMap.Find(InSlotName);
1634 Если (FoundGroupNamePtr && ((*FoundGroupNamePtr) != InGroupName))
1636   Объявляет — FAnimSlotGroup* OldSlotGroupPtr = FindAnimSlotGroup(*FoundGroupNamePtr);
1637   Если (OldSlotGroupPtr)
1639     Вызывает OldSlotGroupPtr->SlotNames.RemoveSingleSwap(InSlotName)
1644 Если ((FoundGroupNamePtr == NULL) || (*FoundGroupNamePtr != InGroupName))
1647   Объявляет — FAnimSlotGroup* SlotGroupPtr = FindAnimSlotGroup(InGroupName);
1648   Если (SlotGroupPtr == NULL)
1650     Вызывает SlotGroups.AddZeroed(1)
1651     Записывает в SlotGroupPtr значение &SlotGroups.Last()
1652     Записывает в SlotGroupPtr->GroupName значение InGroupName
1655   Вызывает SlotGroupPtr->SlotNames.Add(InSlotName)
1657   Вызывает SlotToGroupNameMap.Add(InSlotName, InGroupName)
```

<a id="sym-1316447"></a>

## USkeleton::AddSlotGroupName

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1661 · function

```
bool USkeleton::AddSlotGroupName(const FName & InNewGroupName)
```

AST · строки 1661–1674

```
1663 Объявляет — FAnimSlotGroup* ExistingSlotGroupPtr = FindAnimSlotGroup(InNewGroupName);
1664 Если (ExistingSlotGroupPtr == NULL)
1667   Вызывает SlotGroups.AddZeroed(1)
1668   Записывает в ExistingSlotGroupPtr значение &SlotGroups.Last()
1669   Записывает в ExistingSlotGroupPtr->GroupName значение InNewGroupName
1670   Возвращает true
1673 Возвращает false
```

<a id="sym-1316448"></a>

## USkeleton::GetSlotGroupName

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1676 · function

```
FName USkeleton::GetSlotGroupName(const FName & InSlotName) const
```

AST · строки 1676–1686

```
1678 Объявляет — const FName* FoundGroupNamePtr = SlotToGroupNameMap.Find(InSlotName);
1679 Если (FoundGroupNamePtr)
1681   Возвращает *FoundGroupNamePtr
1685 Возвращает FAnimSlotGroup::DefaultGroupName
```

<a id="sym-1316449"></a>

## USkeleton::RemoveSlotName

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1688 · function

```
void USkeleton::RemoveSlotName(const FName & InSlotName)
```

AST · строки 1688–1697

```
1690 Объявляет — FName GroupName = GetSlotGroupName(InSlotName);
1692 Если (SlotToGroupNameMap.Remove(InSlotName) > 0)
1694   Объявляет — FAnimSlotGroup* SlotGroup = FindAnimSlotGroup(GroupName);
1695   Вызывает SlotGroup->SlotNames.Remove(InSlotName)
```

<a id="sym-1316450"></a>

## USkeleton::RemoveSlotGroup

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1699 · function

```
void USkeleton::RemoveSlotGroup(const FName & InSlotGroupName)
```

AST · строки 1699–1713

```
1701 Объявляет — FAnimSlotGroup* SlotGroup = FindAnimSlotGroup(InSlotGroupName);
1703 Перебор — for(const FName& SlotName : SlotGroup->SlotNames)
1705   Вызывает SlotToGroupNameMap.Remove(SlotName)
1709 Вызывает SlotGroups.RemoveAll([&InSlotGroupName](const FAnimSlotGroup& Item) { return Item.GroupName == InSlotGroupName; })
```

<a id="sym-1316451"></a>

## USkeleton::RemoveSlotGroup::__anon0acca8cc0402

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1710 · function

```
USkeleton::RemoveSlotGroup::__anon0acca8cc0402(const FAnimSlotGroup& Item)
```

Лямбда AST · строки 1710–1712

```
1709 Захват лямбды — [&InSlotGroupName]
1711 Возвращает Item.GroupName == InSlotGroupName
```

<a id="sym-1316452"></a>

## USkeleton::RenameSlotName

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1715 · function

```
void USkeleton::RenameSlotName(const FName & OldName,const FName & NewName)
```

AST с фрагментами · строки 1715–1723

```
1718 Объявляет — check(ContainsSlotName(OldName))
1720 Объявляет — FName GroupName = GetSlotGroupName(OldName);
1721 Вызывает RemoveSlotName(OldName)
1722 Вызывает SetSlotGroupName(NewName, GroupName)
```

<a id="sym-1316453"></a>

## USkeleton::AddCurveMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1725 · function

```
bool USkeleton::AddCurveMetaData(FName CurveName,bool bTransact)
```

AST · строки 1725–1729

```
1727 Объявляет — UAnimCurveMetaData* AnimCurveMetaData = GetOrCreateCurveMetaDataObject();
1728 Возвращает AnimCurveMetaData->AddCurveMetaData(CurveName, bTransact)
```

<a id="sym-1316454"></a>

## USkeleton::RenameCurveMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1733 · function

```
bool USkeleton::RenameCurveMetaData(FName OldName,FName NewName)
```

AST · строки 1733–1740

```
1735 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAssetUserData<UAnimCurveMetaData>())
1737   Возвращает AnimCurveMetaData->RenameCurveMetaData(OldName, NewName)
1739 Возвращает false
```

<a id="sym-1316455"></a>

## USkeleton::RemoveCurveMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1742 · function

```
bool USkeleton::RemoveCurveMetaData(FName CurveName)
```

AST · строки 1742–1749

```
1744 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAssetUserData<UAnimCurveMetaData>())
1746   Возвращает AnimCurveMetaData->RemoveCurveMetaData(CurveName)
1748 Возвращает false
```

<a id="sym-1316456"></a>

## USkeleton::RemoveCurveMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1751 · function

```
bool USkeleton::RemoveCurveMetaData(TArrayView<FName> CurveNames)
```

AST · строки 1751–1758

```
1753 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAssetUserData<UAnimCurveMetaData>())
1755   Возвращает AnimCurveMetaData->RemoveCurveMetaData(CurveNames)
1757 Возвращает false
```

<a id="sym-1316457"></a>

## USkeleton::GetCurveMetaDataMaterial

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1760 · function

```
bool USkeleton::GetCurveMetaDataMaterial(FName CurveName) const
```

AST · строки 1760–1768

```
1762 Если (const UAnimCurveMetaData* AnimCurveMetaData = const_cast<USkeleton*>(this)->GetAssetUserData<UAnimCurveMetaData>())
1764   Возвращает AnimCurveMetaData->GetCurveMetaDataMaterial(CurveName)
1767 Возвращает false
```

<a id="sym-1316458"></a>

## USkeleton::GetCurveMetaDataMorphTarget

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1770 · function

```
bool USkeleton::GetCurveMetaDataMorphTarget(FName CurveName) const
```

AST · строки 1770–1778

```
1772 Если (const UAnimCurveMetaData* AnimCurveMetaData = const_cast<USkeleton*>(this)->GetAssetUserData<UAnimCurveMetaData>())
1774   Возвращает AnimCurveMetaData->GetCurveMetaDataMorphTarget(CurveName)
1777 Возвращает false
```

<a id="sym-1316459"></a>

## USkeleton::SetCurveMetaDataMaterial

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1780 · function

```
void USkeleton::SetCurveMetaDataMaterial(FName CurveName,bool bOverrideMaterial)
```

AST · строки 1780–1786

```
1782 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAssetUserData<UAnimCurveMetaData>())
1784   Вызывает AnimCurveMetaData->SetCurveMetaDataMaterial(CurveName, bOverrideMaterial)
```

<a id="sym-1316460"></a>

## USkeleton::SetCurveMetaDataMorphTarget

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1788 · function

```
void USkeleton::SetCurveMetaDataMorphTarget(FName CurveName,bool bOverrideMorphTarget)
```

AST · строки 1788–1794

```
1790 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAssetUserData<UAnimCurveMetaData>())
1792   Вызывает AnimCurveMetaData->SetCurveMetaDataMorphTarget(CurveName, bOverrideMorphTarget)
```

<a id="sym-1316461"></a>

## USkeleton::GetAnimCurveUidVersion

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1798 · function

```
uint16 USkeleton::GetAnimCurveUidVersion() const
```

AST · строки 1798–1805

```
1800 Если (UAnimCurveMetaData* AnimCurveMetaData = const_cast<USkeleton*>(this)->GetAssetUserData<UAnimCurveMetaData>())
1802   Возвращает AnimCurveMetaData->GetVersionNumber()
1804 Возвращает 0
```

<a id="sym-1316462"></a>

## USkeleton::GetCurveMetaDataNames

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1807 · function

```
void USkeleton::GetCurveMetaDataNames(TArray<FName> & OutNames) const
```

AST · строки 1807–1813

```
1809 Если (const UAnimCurveMetaData* AnimCurveMetaData = const_cast<USkeleton*>(this)->GetAssetUserData<UAnimCurveMetaData>())
1811   Возвращает AnimCurveMetaData->GetCurveMetaDataNames(OutNames)
```

<a id="sym-1316463"></a>

## USkeleton::RegenerateGuid

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1815 · function

```
void USkeleton::RegenerateGuid()
```

AST · строки 1815–1819

```
1817 Записывает в Guid значение FGuid::NewGuid()
1818 Вызывает check(Guid.IsValid())
```

<a id="sym-1316464"></a>

## USkeleton::RegenerateVirtualBoneGuid

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1821 · function

```
void USkeleton::RegenerateVirtualBoneGuid()
```

AST · строки 1821–1825

```
1823 Записывает в VirtualBoneGuid значение FGuid::NewGuid()
1824 Вызывает check(VirtualBoneGuid.IsValid())
```

<a id="sym-1316465"></a>

## USkeleton::GetCurveMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1827 · function

```
FCurveMetaData * USkeleton::GetCurveMetaData(FName CurveName)
```

AST · строки 1827–1834

```
1829 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAssetUserData<UAnimCurveMetaData>())
1831   Возвращает AnimCurveMetaData->GetCurveMetaData(CurveName)
1833 Возвращает nullptr
```

<a id="sym-1316466"></a>

## USkeleton::GetCurveMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1836 · function

```
const FCurveMetaData * USkeleton::GetCurveMetaData(FName CurveName) const
```

AST · строки 1836–1843

```
1838 Если (const UAnimCurveMetaData* AnimCurveMetaData = const_cast<USkeleton*>(this)->GetAssetUserData<UAnimCurveMetaData>())
1840   Возвращает AnimCurveMetaData->GetCurveMetaData(CurveName)
1842 Возвращает nullptr
```

<a id="sym-1316467"></a>

## USkeleton::ForEachCurveMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1845 · function

```
void USkeleton::ForEachCurveMetaData(TFunctionRef<void (FName,const FCurveMetaData &)> InFunction) const
```

AST · строки 1845–1851

```
1847 Если (const UAnimCurveMetaData* AnimCurveMetaData = const_cast<USkeleton*>(this)->GetAssetUserData<UAnimCurveMetaData>())
1849   Вызывает AnimCurveMetaData->ForEachCurveMetaData(InFunction)
```

<a id="sym-1316468"></a>

## USkeleton::GetNumCurveMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1853 · function

```
int32 USkeleton::GetNumCurveMetaData() const
```

AST · строки 1853–1860

```
1855 Если (const UAnimCurveMetaData* AnimCurveMetaData = const_cast<USkeleton*>(this)->GetAssetUserData<UAnimCurveMetaData>())
1857   Возвращает AnimCurveMetaData->GetNumCurveMetaData()
1859 Возвращает 0
```

<a id="sym-1316469"></a>

## USkeleton::AccumulateCurveMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1862 · function

```
void USkeleton::AccumulateCurveMetaData(FName CurveName,bool bMaterialSet,bool bMorphtargetSet)
```

AST · строки 1862–1884

```
1864 Если (bMaterialSet || bMorphtargetSet)
1867   Вызывает AddCurveMetaData(CurveName)
1869   Объявляет — FCurveMetaData* FoundCurveMetaData = GetCurveMetaData(CurveName);
1870   Вызывает check(FoundCurveMetaData)
1872   Объявляет — bool bOldMaterial = FoundCurveMetaData->Type.bMaterial;
1873   Объявляет — bool bOldMorphtarget = FoundCurveMetaData->Type.bMorphtarget;
1875   Обновляет FoundCurveMetaData->Type.bMaterial операцией |= с bMaterialSet
1876   Обновляет FoundCurveMetaData->Type.bMorphtarget операцией |= с bMorphtargetSet
1878   Если (bOldMaterial != FoundCurveMetaData->Type.bMaterial || bOldMorphtarget != FoundCurveMetaData->Type.bMorphtarget)
1881     Вызывает MarkPackageDirty()
```

<a id="sym-1316470"></a>

## USkeleton::AddNewVirtualBone

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1886 · function

```
bool USkeleton::AddNewVirtualBone(const FName SourceBoneName,const FName TargetBoneName)
```

AST · строки 1886–1890

```
1888 Объявляет — FName Dummy;
1889 Возвращает AddNewVirtualBone(SourceBoneName, TargetBoneName, Dummy)
```

<a id="sym-1316471"></a>

## USkeleton::AddNewVirtualBone

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1892 · function

```
bool USkeleton::AddNewVirtualBone(const FName SourceBoneName,const FName TargetBoneName,FName & NewVirtualBoneName)
```

AST · строки 1892–1911

```
1894 Перебор — for (const FVirtualBone& SSBone : VirtualBones)
1896   Если (SSBone.SourceBoneName == SourceBoneName && SSBone.TargetBoneName == TargetBoneName)
1899     Возвращает false
1902 Вызывает Modify()
1903 Вызывает VirtualBones.Add(FVirtualBone(SourceBoneName, TargetBoneName))
1904 Записывает в NewVirtualBoneName значение VirtualBones.Last().VirtualBoneName
1906 Вызывает RegenerateVirtualBoneGuid()
1907 Вызывает HandleVirtualBoneChanges()
1910 Возвращает true
```

<a id="sym-1316472"></a>

## USkeleton::AddNewNamedVirtualBone

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1913 · function

```
bool USkeleton::AddNewNamedVirtualBone(const FName SourceBoneName,const FName TargetBoneName,const FName VirtualBoneName)
```

AST · строки 1913–1937

```
1915 Если (!VirtualBoneNameHelpers::CheckVirtualBonePrefix(VirtualBoneName.ToString()))
1917   Возвращает false
1920 Перебор — for (const FVirtualBone& SSBone : VirtualBones)
1922   Если ((SSBone.SourceBoneName == SourceBoneName && SSBone.TargetBoneName == TargetBoneName) || SSBone.VirtualBoneName == VirtualBoneName)
1925     Возвращает false
1929 Вызывает Modify()
1931 Вызывает VirtualBones.Emplace(SourceBoneName, TargetBoneName, VirtualBoneName)
1933 Вызывает RegenerateVirtualBoneGuid()
1934 Вызывает HandleVirtualBoneChanges()
1936 Возвращает true
```

<a id="sym-1316473"></a>

## FindBoneByName

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1939 · function

```
int32 FindBoneByName(const FName & BoneName,TArray<FVirtualBone> & Bones)
```

AST · строки 1939–1949

```
1941 Цикл — for (int32 Idx = 0; Idx < Bones.Num(); ++Idx)
1943   Если (Bones[Idx].VirtualBoneName == BoneName)
1945     Возвращает Idx
1948 Возвращает INDEX_NONE
```

<a id="sym-1316474"></a>

## USkeleton::RemoveVirtualBones

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1951 · function

```
void USkeleton::RemoveVirtualBones(const TArray<FName> & BonesToRemove)
```

AST · строки 1951–1989

```
1953 Вызывает Modify()
1954 Перебор — for (const FName& BoneName : BonesToRemove)
1956   Объявляет — int32 Idx = FindBoneByName(BoneName, VirtualBones);
1957   Если (Idx != INDEX_NONE)
1959     Объявляет — FName Parent = VirtualBones[Idx].SourceBoneName;
1960     Перебор — for (FVirtualBone& VB : VirtualBones)
1962       Если (VB.SourceBoneName == BoneName)
1964         Записывает в VB.SourceBoneName значение Parent
1967     Вызывает VirtualBones.RemoveAt(Idx,EAllowShrinking::No)
1970     Объявляет — int32 BoneIdx = GetReferenceSkeleton().FindBoneIndex(BoneName);
1971     Если (BoneIdx != INDEX_NONE)
1973       Перебор — for (UBlendProfile* Profile : BlendProfiles)
1975         Вызывает Profile->RemoveEntry(BoneIdx)
1981 Вызывает RegenerateVirtualBoneGuid()
1982 Вызывает HandleVirtualBoneChanges()
1985 Перебор — for (UBlendProfile* Profile : BlendProfiles)
1987   Вызывает Profile->RefreshBoneEntriesFromName()
```

<a id="sym-1316475"></a>

## USkeleton::RenameVirtualBone

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 1991 · function

```
void USkeleton::RenameVirtualBone(const FName OriginalBoneName,const FName NewBoneName)
```

AST · строки 1991–2034

```
1993 Объявляет — bool bModified = false;
1995 Перебор — for (FVirtualBone& VB : VirtualBones)
1997   Если (VB.VirtualBoneName == OriginalBoneName)
1999     Если (!bModified)
2001       Записывает в bModified значение true
2002       Вызывает Modify()
2005     Записывает в VB.VirtualBoneName значение NewBoneName
2008   Если (VB.SourceBoneName == OriginalBoneName)
2010     Если (!bModified)
2012       Записывает в bModified значение true
2013       Вызывает Modify()
2015     Записывает в VB.SourceBoneName значение NewBoneName
2019 Если (bModified)
2021   Вызывает RegenerateVirtualBoneGuid()
2022   Вызывает HandleVirtualBoneChanges()
2025   Объявляет — int32 BoneIdx = GetReferenceSkeleton().FindBoneIndex(NewBoneName);
2026   Если (BoneIdx != INDEX_NONE)
2028     Перебор — for (UBlendProfile* Profile : BlendProfiles)
2030       Вызывает Profile->RefreshBoneEntry(BoneIdx)
```

<a id="sym-1316476"></a>

## USkeleton::HandleVirtualBoneChanges

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2036 · function

```
void USkeleton::HandleVirtualBoneChanges()
```

AST · строки 2036–2098

```
2038 Объявляет — constexpr bool bRebuildNameMap = false;
2039 Вызывает ReferenceSkeleton.RebuildRefSkeleton(this, bRebuildNameMap)
2043 Объявляет — TArray<USkeletalMesh*> SkeletalMeshTransacting;
2045 Цикл — for (TObjectIterator<USkeletalMesh> ItMesh; ItMesh; ++ItMesh)
2047   Объявляет — USkeletalMesh* SkelMesh = *ItMesh;
2048   Если (SkelMesh->GetSkeleton() == this)
2051     Вызывает SkelMesh->GetRefSkeleton().RebuildRefSkeleton(this, bRebuildNameMap)
2052     Вызывает RebuildLinkup(SkelMesh)
2054     Ветка препроцессора — #if WITH_EDITOR
2055       Если (SkelMesh->IsTransacting())
2057         Вызывает SkeletalMeshTransacting.Add(SkelMesh)
2064 Вызывает RefreshSkeletonMetaData()
2066 Объявляет — auto NeedsReRegistration = [this, &SkeletalMeshTransacting](const ISkinnedMeshComponent* InMeshComponent) { if (!InMeshComponent) { return false; } USkinnedAsset* SkinnedAsset = InMeshComponent->GetSkinnedAsset(); if (!SkinnedAsset || SkinnedAsset->GetSkeleton() != this) { return false; } #if WITH_EDITOR return !SkeletalMeshTransacting.Contains(SkinnedAsset); #else return true; #endif };
2086 Ветка препроцессора — #if WITH_EDITOR
2087   Объявляет — FObjectCacheContextScope ObjectCacheScope;
2088   Перебор — for (ISkinnedMeshComponent* Component : ObjectCacheScope.GetContext().GetSkinnedMeshComponents())
2090     Если (NeedsReRegistration(Component))
2092       Вызывает Component->PostSkeletalHierarchyChange()
2096   Вызывает OnSkeletonHierarchyChanged.Broadcast()
```

<a id="sym-1316477"></a>

## USkeleton::HandleVirtualBoneChanges::__anon0acca8cc0502

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2067 · function

```
USkeleton::HandleVirtualBoneChanges::__anon0acca8cc0502(const ISkinnedMeshComponent* InMeshComponent)
```

Лямбда AST · строки 2067–2084

```
2066 Захват лямбды — [this, &SkeletalMeshTransacting]
2068 Если (!InMeshComponent)
2070   Возвращает false
2073 Объявляет — USkinnedAsset* SkinnedAsset = InMeshComponent->GetSkinnedAsset();
2074 Если (!SkinnedAsset || SkinnedAsset->GetSkeleton() != this)
2076   Возвращает false
2079 Ветка препроцессора — #if WITH_EDITOR
2080   Возвращает !SkeletalMeshTransacting.Contains(SkinnedAsset)
2081   Ветка препроцессора — #else
2082     Возвращает true
```

<a id="sym-1316478"></a>

## USkeleton::GetAssetRegistryTags

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2101 · function

```
void USkeleton::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 2101–2148

```
2103 Вызывает Super::GetAssetRegistryTags(Context)
2105 Объявляет — TStringBuilder<256> CompatibleSkeletonsBuilder;
2107 Перебор — for(const TSoftObjectPtr<USkeleton>& CompatibleSkeleton : CompatibleSkeletons)
2109   Объявляет — const FString ExportPath = FObjectPropertyBase::GetExportPath(USkeleton::StaticClass()->GetClassPathName(), CompatibleSkeleton.ToSoftObjectPath().GetAssetPathString());
2110   Вызывает CompatibleSkeletonsBuilder.Append(ExportPath)
2111   Вызывает CompatibleSkeletonsBuilder.Append(USkeleton::CompatibleSkeletonsTagDelimiter)
2114 Вызывает Context.AddTag(FAssetRegistryTag(USkeleton::CompatibleSkeletonsNameTag, CompatibleSkeletonsBuilder.ToString(), FAssetRegistryTag::TT_Hidden))
2117 Объявляет — TStringBuilder<256> NotifiesBuilder;
2118 Вызывает NotifiesBuilder.Append(USkeleton::AnimNotifyTagDelimiter)
2120 Перебор — for(FName NotifyName : AnimationNotifies)
2122   Вызывает NotifiesBuilder.Append(NotifyName.ToString())
2123   Вызывает NotifiesBuilder.Append(USkeleton::AnimNotifyTagDelimiter)
2126 Вызывает Context.AddTag(FAssetRegistryTag(USkeleton::AnimNotifyTag, NotifiesBuilder.ToString(), FAssetRegistryTag::TT_Hidden))
2129 Объявляет — TStringBuilder<256> SyncMarkersBuilder;
2130 Вызывает SyncMarkersBuilder.Append(USkeleton::AnimSyncMarkerTagDelimiter)
2132 Перебор — for(FName SyncMarker : ExistingMarkerNames)
2134   Вызывает SyncMarkersBuilder.Append(SyncMarker.ToString())
2135   Вызывает SyncMarkersBuilder.Append(USkeleton::AnimSyncMarkerTagDelimiter)
2138 Вызывает Context.AddTag(FAssetRegistryTag(USkeleton::AnimSyncMarkerTag, SyncMarkersBuilder.ToString(), FAssetRegistryTag::TT_Hidden))
2141 Перебор — for(const UAssetUserData* AssetUserDataItem : *GetAssetUserDataArray())
2143   Если (AssetUserDataItem)
2145     Вызывает AssetUserDataItem->GetAssetRegistryTags(Context)
```

<a id="sym-1316479"></a>

## USkeleton::GetBlendProfile

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2152 · function

```
UBlendProfile * USkeleton::GetBlendProfile(const FName & InProfileName)
```

AST · строки 2152–2162

```
2154 Перебор — for (const TObjectPtr<UBlendProfile>& Profile : BlendProfiles)
2156   Если (Profile->GetFName() == InProfileName)
2158     Возвращает Profile
2161 Возвращает nullptr
```

<a id="sym-1316480"></a>

## USkeleton::CreateNewBlendProfile

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2164 · function

```
UBlendProfile * USkeleton::CreateNewBlendProfile(const FName & InProfileName)
```

AST · строки 2164–2171

```
2166 Вызывает Modify()
2167 Объявляет — UBlendProfile* NewProfile = NewObject<UBlendProfile>(this, InProfileName, RF_Public | RF_Transactional);
2168 Вызывает BlendProfiles.Add(NewProfile)
2170 Возвращает NewProfile
```

<a id="sym-1316481"></a>

## USkeleton::RenameBlendProfile

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2173 · function

```
UBlendProfile * USkeleton::RenameBlendProfile(const FName & InProfileName,const FName & InNewProfileName)
```

AST · строки 2173–2189

```
2175 Если (!GetBlendProfile(InNewProfileName))
2177   Объявляет — UBlendProfile* BlendProfile = GetBlendProfile(InProfileName);
2178   Если (BlendProfile)
2180     Вызывает Modify()
2181     Если (BlendProfile->Rename(*InNewProfileName.ToString(), this, REN_DontCreateRedirectors))
2183       Возвращает BlendProfile
2188 Возвращает nullptr
```

<a id="sym-1316482"></a>

## USkeleton::FindSocket

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2191 · function

```
USkeletalMeshSocket * USkeleton::FindSocket(FName InSocketName) const
```

AST · строки 2191–2195

```
2193 Объявляет — int32 DummyIndex;
2194 Возвращает FindSocketAndIndex(InSocketName, DummyIndex)
```

<a id="sym-1316483"></a>

## USkeleton::FindSocketAndIndex

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2197 · function

```
USkeletalMeshSocket * USkeleton::FindSocketAndIndex(FName InSocketName,int32 & OutIndex) const
```

AST · строки 2197–2216

```
2199 Записывает в OutIndex значение INDEX_NONE
2200 Если (InSocketName == NAME_None)
2202   Возвращает nullptr
2205 Цикл — for (int32 i = 0; i < Sockets.Num(); ++i)
2207   Объявляет — USkeletalMeshSocket* Socket = Sockets[i];
2208   Если (Socket && Socket->SocketName == InSocketName)
2210     Записывает в OutIndex значение i
2211     Возвращает Socket
2215 Возвращает nullptr
```

<a id="sym-1316484"></a>

## USkeleton::AddAssetUserData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2219 · function

```
void USkeleton::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 2219–2226

```
2221 Если (InUserData != NULL)
2223   Вызывает RemoveUserDataOfClass(InUserData->GetClass())
2224   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-1316485"></a>

## USkeleton::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2228 · function

```
UAssetUserData * USkeleton::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 2228–2240

```
2230 Объявляет — const TArray<UAssetUserData*>* ArrayPtr = GetAssetUserDataArray();
2231 Цикл — for (int32 DataIdx = 0; DataIdx < ArrayPtr->Num(); DataIdx++)
2233   Объявляет — UAssetUserData* Datum = (*ArrayPtr)[DataIdx];
2234   Если (Datum != NULL && Datum->IsA(InUserDataClass))
2236     Возвращает Datum
2239 Возвращает NULL
```

<a id="sym-1316486"></a>

## USkeleton::RemoveUserDataOfClass

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2242 · function

```
void USkeleton::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 2242–2265

```
2244 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
2246   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
2247   Если (Datum != NULL && Datum->IsA(InUserDataClass))
2249     Вызывает AssetUserData.RemoveAt(DataIdx)
2250     Завершает вызов без значения
2254 Ветка препроцессора — #if WITH_EDITOR
2255   Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserDataEditorOnly.Num(); DataIdx++)
2257     Объявляет — UAssetUserData* Datum = AssetUserDataEditorOnly[DataIdx];
2258     Если (Datum != NULL && Datum->IsA(InUserDataClass))
2260       Вызывает AssetUserDataEditorOnly.RemoveAt(DataIdx)
2261       Завершает вызов без значения
```

<a id="sym-1316487"></a>

## USkeleton::GetAssetUserDataArray

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2267 · function

```
const TArray<UAssetUserData * > * USkeleton::GetAssetUserDataArray() const
```

AST · строки 2267–2285

```
2269 Ветка препроцессора — #if WITH_EDITOR
2270   Если (IsRunningCookCommandlet())
2272     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
2274   Иначе
2276     Объявляет — static thread_local TArray<TObjectPtr<UAssetUserData>> CachedAssetUserData;
2277     Вызывает CachedAssetUserData.Reset()
2278     Вызывает CachedAssetUserData.Append(AssetUserData)
2279     Вызывает CachedAssetUserData.Append(AssetUserDataEditorOnly)
2280     Возвращает &ToRawPtrTArrayUnsafe(CachedAssetUserData)
2282   Ветка препроцессора — #else
2283     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-1316488"></a>

## USkeleton::HandlePackageReloaded

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2287 · function

```
void USkeleton::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 2287–2299

```
2289 Если (InPackageReloadPhase == EPackageReloadPhase::PostPackageFixup)
2291   Перебор — for (const auto& RepointedObjectPair : InPackageReloadedEvent->GetRepointedObjects())
2293     Если (USkeleton* NewObject = Cast<USkeleton>(RepointedObjectPair.Value))
2295       Вызывает NewObject->HandleVirtualBoneChanges()
```

<a id="sym-1316489"></a>

## USkeleton::RefreshSkeletonMetaData

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2301 · function

```
void USkeleton::RefreshSkeletonMetaData()
```

AST · строки 2301–2307

```
2303 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAssetUserData<UAnimCurveMetaData>())
2305   Вызывает AnimCurveMetaData->RefreshBoneIndices(this)
```

<a id="sym-1316490"></a>

## USkeleton::GetOrCreateCurveMetaDataObject

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2309 · function

```
UAnimCurveMetaData * USkeleton::GetOrCreateCurveMetaDataObject()
```

AST · строки 2309–2319

```
2311 Объявляет — UAnimCurveMetaData* AnimCurveMetaData = GetAssetUserData<UAnimCurveMetaData>();
2312 Если (AnimCurveMetaData == nullptr)
2314   Записывает в AnimCurveMetaData значение NewObject<UAnimCurveMetaData>(this, NAME_None, RF_Transactional)
2315   Вызывает AddAssetUserData(AnimCurveMetaData)
2318 Возвращает AnimCurveMetaData
```

<a id="sym-1316491"></a>

## USkeleton::GetUseRetargetModesFromCompatibleSkeleton

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2321 · function

```
bool USkeleton::GetUseRetargetModesFromCompatibleSkeleton() const
```

AST · строки 2321–2324

```
2323 Возвращает bUseRetargetModesFromCompatibleSkeleton
```

<a id="sym-1316492"></a>

## USkeleton::SetUseRetargetModesFromCompatibleSkeleton

Source/Runtime/Engine/Private/Animation/Skeleton.cpp, строка 2326 · function

```
void USkeleton::SetUseRetargetModesFromCompatibleSkeleton(bool bUse)
```

Выполняет присваивание bUseRetargetModesFromCompatibleSkeleton из bUse. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2326–2329

```
2328 Записывает в bUseRetargetModesFromCompatibleSkeleton значение bUse
```

<a id="sym-1316493"></a>

## FSkeletonRemapping::FSkeletonRemapping

Source/Runtime/Engine/Private/Animation/SkeletonRemapping.cpp, строка 8 · function

```
FSkeletonRemapping::FSkeletonRemapping(const USkeleton * InSourceSkeleton,const USkeleton * InTargetSkeleton)
```

AST · строки 8–13

```
9 Инициализирует — : SourceSkeleton(InSourceSkeleton) , TargetSkeleton(InTargetSkeleton)
12 Вызывает GenerateMapping()
```

<a id="sym-1316494"></a>

## FSkeletonRemapping::RegenerateMapping

Source/Runtime/Engine/Private/Animation/SkeletonRemapping.cpp, строка 15 · function

```
void FSkeletonRemapping::RegenerateMapping()
```

AST · строки 15–22

```
17 Вызывает SourceToTargetBoneIndexes.Reset()
18 Вызывает TargetToSourceBoneIndexes.Reset()
19 Вызывает RetargetingTable.Reset()
21 Вызывает GenerateMapping()
```

<a id="sym-1316495"></a>

## FSkeletonRemapping::GenerateMapping

Source/Runtime/Engine/Private/Animation/SkeletonRemapping.cpp, строка 24 · function

```
void FSkeletonRemapping::GenerateMapping()
```

AST · строки 24–195

```
26 Если (!GetSourceSkeleton().IsValid() || !GetTargetSkeleton().IsValid())
28   Завершает вызов без значения
31 Объявляет — const FReferenceSkeleton& SourceReferenceSkeleton = SourceSkeleton->GetReferenceSkeleton();
32 Объявляет — const FReferenceSkeleton& TargetReferenceSkeleton = TargetSkeleton->GetReferenceSkeleton();
34 Объявляет — const int32 SourceNumBones = SourceReferenceSkeleton.GetNum();
35 Объявляет — const int32 TargetNumBones = TargetReferenceSkeleton.GetNum();
37 Вызывает SourceToTargetBoneIndexes.SetNumUninitialized(SourceNumBones)
38 Вызывает TargetToSourceBoneIndexes.SetNumUninitialized(TargetNumBones)
39 Вызывает RetargetingTable.SetNumUninitialized(TargetNumBones)
41 Объявляет — TArrayView<const FTransform> SourceLocalTransforms;
42 Объявляет — TArrayView<const FTransform> TargetLocalTransforms;
68 Цикл — for (int32 SourceBoneIndex = 0; SourceBoneIndex < SourceNumBones; ++SourceBoneIndex)
70   Объявляет — const FName BoneName = SourceReferenceSkeleton.GetBoneName(SourceBoneIndex);
71   Объявляет — const int32 TargetBoneIndex = TargetReferenceSkeleton.FindBoneIndex(BoneName);
72   Записывает в SourceToTargetBoneIndexes[SourceBoneIndex] значение TargetBoneIndex
76 Записывает в SourceLocalTransforms значение MakeArrayView(SourceReferenceSkeleton.GetRefBonePose())
77 Записывает в TargetLocalTransforms значение MakeArrayView(TargetReferenceSkeleton.GetRefBonePose())
81 Записывает в SourceToTargetBoneIndexes[0] значение 0
84 Вызывает FMemory::Memset(TargetToSourceBoneIndexes.GetData(), static_cast<uint8>(INDEX_NONE), TargetNumBones * TargetToSourceBoneIndexes.GetTypeSize())
85 Цикл — for (int32 SourceBoneIndex = 0; SourceBoneIndex < SourceNumBones; ++SourceBoneIndex)
87   Объявляет — const int32 TargetBoneIndex = SourceToTargetBoneIndexes[SourceBoneIndex];
88   Если (TargetBoneIndex != INDEX_NONE)
90     Записывает в TargetToSourceBoneIndexes[TargetBoneIndex] значение SourceBoneIndex
94 Объявляет — TArray<FTransform> SourceComponentTransforms;
95 Объявляет — TArray<FTransform> TargetComponentTransforms;
96 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(SourceReferenceSkeleton, SourceLocalTransforms, SourceComponentTransforms)
97 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(TargetReferenceSkeleton, TargetLocalTransforms, TargetComponentTransforms)
168 Записывает в RetargetingTable[0] значение MakeTuple(FQuat::Identity, SourceLocalTransforms[0].GetRotation().Inverse() * TargetLocalTransforms[0].GetRotation())
169 Цикл — for (int32 TargetBoneIndex = 1; TargetBoneIndex < TargetNumBones; ++TargetBoneIndex)
171   Объявляет — const int32 SourceBoneIndex = TargetToSourceBoneIndexes[TargetBoneIndex];
172   Если (SourceBoneIndex != INDEX_NONE)
174     Объявляет — const int32 SourceParentIndex = SourceReferenceSkeleton.GetParentIndex(SourceBoneIndex);
175     Объявляет — const int32 TargetParentIndex = TargetReferenceSkeleton.GetParentIndex(TargetBoneIndex);
176     Вызывает check(SourceParentIndex != INDEX_NONE)
177     Вызывает check(TargetParentIndex != INDEX_NONE)
179     Объявляет — const FQuat PS = SourceComponentTransforms[SourceParentIndex].GetRotation();
180     Объявляет — const FQuat PT = TargetComponentTransforms[TargetParentIndex].GetRotation();
182     Объявляет — const FQuat RS = SourceLocalTransforms[SourceBoneIndex].GetRotation();
183     Объявляет — const FQuat RT = TargetLocalTransforms[TargetBoneIndex].GetRotation();
185     Объявляет — const FQuat Q0 = PT.Inverse() * PS;
186     Объявляет — const FQuat Q1 = RS.Inverse() * PS.Inverse() * PT * RT;
188     Записывает в RetargetingTable[TargetBoneIndex] значение MakeTuple(Q0, Q1)
190   Иначе
192     Записывает в RetargetingTable[TargetBoneIndex] значение MakeTuple(FQuat::Identity, FQuat::Identity)
```

<a id="sym-1316496"></a>

## FSkeletonRemapping::ComposeWith

Source/Runtime/Engine/Private/Animation/SkeletonRemapping.cpp, строка 197 · function

```
void FSkeletonRemapping::ComposeWith(const FSkeletonRemapping & OtherSkeletonRemapping)
```

AST · строки 197–248

```
199 Вызывает check(OtherSkeletonRemapping.SourceSkeleton == TargetSkeleton)
201 Записывает в TargetSkeleton значение OtherSkeletonRemapping.TargetSkeleton
203 Объявляет — const int32 SourceNumBones = SourceToTargetBoneIndexes.Num();
204 Объявляет — const int32 TargetNumBones = OtherSkeletonRemapping.TargetToSourceBoneIndexes.Num();
206 Объявляет — TArray<int32> NewTargetToSourceBoneIndexes;
207 Объявляет — TArray<TTuple<FQuat, FQuat>> NewRetargetingTable;
209 Вызывает NewTargetToSourceBoneIndexes.SetNumUninitialized(TargetNumBones)
210 Вызывает NewRetargetingTable.SetNumUninitialized(TargetNumBones)
213 Цикл — for (int32 NewTargetBoneIndex = 0; NewTargetBoneIndex < TargetNumBones; ++NewTargetBoneIndex)
215   Объявляет — const int32 OldTargetBoneIndex = OtherSkeletonRemapping.TargetToSourceBoneIndexes[NewTargetBoneIndex];
216   Объявляет — const int32 OldSourceBoneIndex = (OldTargetBoneIndex != INDEX_NONE) ? TargetToSourceBoneIndexes[OldTargetBoneIndex] : INDEX_NONE;
218   Если (OldSourceBoneIndex != INDEX_NONE)
220     Объявляет — const TTuple<FQuat, FQuat>& OldQQ = RetargetingTable[OldTargetBoneIndex];
221     Объявляет — const TTuple<FQuat, FQuat>& NewQQ = OtherSkeletonRemapping.RetargetingTable[NewTargetBoneIndex];
222     Объявляет — const FQuat Q0 = NewQQ.Get<0>() * OldQQ.Get<0>();
223     Объявляет — const FQuat Q1 = OldQQ.Get<1>() * NewQQ.Get<1>();
225     Записывает в NewTargetToSourceBoneIndexes[NewTargetBoneIndex] значение OldSourceBoneIndex
226     Записывает в NewRetargetingTable[NewTargetBoneIndex] значение MakeTuple(Q0, Q1)
228   Иначе
230     Записывает в NewTargetToSourceBoneIndexes[NewTargetBoneIndex] значение INDEX_NONE
231     Записывает в NewRetargetingTable[NewTargetBoneIndex] значение MakeTuple(FQuat::Identity, FQuat::Identity)
235 Записывает в TargetToSourceBoneIndexes значение MoveTemp(NewTargetToSourceBoneIndexes)
236 Записывает в RetargetingTable значение MoveTemp(NewRetargetingTable)
239 Вызывает FMemory::Memset(SourceToTargetBoneIndexes.GetData(), static_cast<uint8>(INDEX_NONE), SourceNumBones * SourceToTargetBoneIndexes.GetTypeSize())
240 Цикл — for (int32 TargetBoneIndex = 0; TargetBoneIndex < TargetNumBones; ++TargetBoneIndex)
242   Объявляет — const int32 SourceBoneIndex = TargetToSourceBoneIndexes[TargetBoneIndex];
243   Если (SourceBoneIndex != INDEX_NONE)
245     Записывает в SourceToTargetBoneIndexes[SourceBoneIndex] значение TargetBoneIndex
```

<a id="sym-1316497"></a>

## FSkeletonRemapping::GetSourceToTargetCurveMapping

Source/Runtime/Engine/Private/Animation/SkeletonRemapping.cpp, строка 250 · function

```
const TArray<SmartName::UID_Type> & FSkeletonRemapping::GetSourceToTargetCurveMapping() const
```

Границы Ctags · строки 250–254

```
252 Объявляет — static TArray<SmartName::UID_Type> Dummy;
253 Возвращает Dummy
```

<a id="sym-1316498"></a>

## UE::Anim::FSkeletonRemappingRegistryPrivate::HandlePostGarbageCollect

Source/Runtime/Engine/Private/Animation/SkeletonRemappingRegistry.cpp, строка 18 · function

```
void UE::Anim::FSkeletonRemappingRegistryPrivate::HandlePostGarbageCollect()
```

AST · строки 18–43

```
21 Если (GSkeletonRemappingRegistry)
23   Объявляет — UE::TWriteScopeLock WriteLock(GSkeletonRemappingRegistry->MappingsLock);
25   Цикл — for(auto Iter = GSkeletonRemappingRegistry->Mappings.CreateIterator(); Iter; ++Iter)
27     Объявляет — const FSkeletonRemappingRegistry::FWeakSkeletonPair& SkeletonPair = Iter.Key();
28     Если (SkeletonPair.Key.Get() == nullptr || SkeletonPair.Value.Get() == nullptr)
30       Вызывает Iter.RemoveCurrent()
34   Цикл — for(auto Iter = GSkeletonRemappingRegistry->PerSkeletonMappings.CreateIterator(); Iter; ++Iter)
36     Объявляет — const TWeakObjectPtr<const USkeleton>& SkeletonPtr = Iter.Key();
37     Если (SkeletonPtr.Get() == nullptr)
39       Вызывает Iter.RemoveCurrent()
```

<a id="sym-1316499"></a>

## UE::Anim::FSkeletonRemappingRegistry::Get

Source/Runtime/Engine/Private/Animation/SkeletonRemappingRegistry.cpp, строка 48 · function

```
FSkeletonRemappingRegistry & UE::Anim::FSkeletonRemappingRegistry::Get()
```

Границы Ctags · строки 48–52

```
50 Вызывает checkf(GSkeletonRemappingRegistry, TEXT("Skeleton remapping registry is not instanced. It is only valid to access this while the engine module is loaded."))
51 Возвращает *GSkeletonRemappingRegistry
```

<a id="sym-1316500"></a>

## UE::Anim::FSkeletonRemappingRegistry::Init

Source/Runtime/Engine/Private/Animation/SkeletonRemappingRegistry.cpp, строка 54 · function

```
void UE::Anim::FSkeletonRemappingRegistry::Init()
```

AST · строки 54–58

```
56 Записывает в GSkeletonRemappingRegistry значение new FSkeletonRemappingRegistry()
57 Записывает в FSkeletonRemappingRegistryPrivate::PostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddStatic(&FSkeletonRemappingRegistryPrivate::HandlePostGarbageCollect)
```

<a id="sym-1316501"></a>

## UE::Anim::FSkeletonRemappingRegistry::Destroy

Source/Runtime/Engine/Private/Animation/SkeletonRemappingRegistry.cpp, строка 60 · function

```
void UE::Anim::FSkeletonRemappingRegistry::Destroy()
```

AST · строки 60–65

```
62 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(FSkeletonRemappingRegistryPrivate::PostGarbageCollectHandle)
63 Операция — delete GSkeletonRemappingRegistry
64 Записывает в GSkeletonRemappingRegistry значение nullptr
```

<a id="sym-1316502"></a>

## UE::Anim::FSkeletonRemappingRegistry::GetRemapping

Source/Runtime/Engine/Private/Animation/SkeletonRemappingRegistry.cpp, строка 67 · function

```
const FSkeletonRemapping & UE::Anim::FSkeletonRemappingRegistry::GetRemapping(const USkeleton * InSourceSkeleton,const USkeleton * InTargetSkeleton)
```

Границы Ctags · строки 67–109

```
69 Если (InSourceSkeleton == InTargetSkeleton)
71   Возвращает DefaultMapping
74 Объявляет — const FWeakSkeletonPair Pair(InSourceSkeleton, InTargetSkeleton);
75 Объявляет — const uint32 PairHash = GetTypeHash(Pair);
78 Объявляет — UE::TReadScopeLock ReadLock(MappingsLock);
80 Объявляет — const TSharedPtr<FSkeletonRemapping>* ExistingMapping = Mappings.FindByHash(PairHash, Pair);
81 Если (ExistingMapping && ExistingMapping->IsValid())
83   Возвращает *ExistingMapping->Get()
88 Объявляет — TSharedPtr<FSkeletonRemapping> NewMapping = MakeShared<FSkeletonRemapping>(InSourceSkeleton, InTargetSkeleton);
91 Объявляет — UE::TWriteScopeLock WriteLock(MappingsLock);
94 Объявляет — const TSharedPtr<FSkeletonRemapping>* ExistingMapping = Mappings.FindByHash(PairHash, Pair);
95 Если (ExistingMapping && ExistingMapping->IsValid())
97   Возвращает *ExistingMapping->Get()
101 Вызывает Mappings.AddByHash(PairHash, Pair, NewMapping)
104 Вызывает PerSkeletonMappings.Add(InSourceSkeleton, NewMapping)
105 Вызывает PerSkeletonMappings.Add(InTargetSkeleton, NewMapping)
107 Возвращает *NewMapping
```

<a id="sym-1316503"></a>

## UE::Anim::FSkeletonRemappingRegistry::RefreshMappings

Source/Runtime/Engine/Private/Animation/SkeletonRemappingRegistry.cpp, строка 111 · function

```
void UE::Anim::FSkeletonRemappingRegistry::RefreshMappings(const USkeleton * InSkeleton)
```

AST · строки 111–123

```
113 Объявляет — TArray<TSharedPtr<FSkeletonRemapping>> ExistingMappings;
115 Объявляет — UE::TWriteScopeLock WriteLock(MappingsLock);
116 Вызывает PerSkeletonMappings.MultiFind(InSkeleton, ExistingMappings)
118 Перебор — for(const TSharedPtr<FSkeletonRemapping>& ExistingMapping : ExistingMappings)
120   Вызывает ExistingMapping->RegenerateMapping()
```

<a id="sym-1316504"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSkinWeightProfileManager,Warning,Display)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1316505"></a>

## FSkinWeightProfileManager::FSkinWeightProfileManager

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 38 · function

```
FSkinWeightProfileManager::FSkinWeightProfileManager(UWorld * InWorld)
```

AST · строки 38–52

```
38 Инициализирует — : LastGamethreadProfileIndex(INDEX_NONE), WeakWorld(nullptr)
40 Если (InWorld)
42   Записывает в TickFunction.TickGroup значение ETickingGroup::TG_PrePhysics
43   Записывает в TickFunction.EndTickGroup значение ETickingGroup::TG_PostUpdateWork
44   Записывает в TickFunction.bCanEverTick значение true
45   Записывает в TickFunction.bStartWithTickEnabled значение true
46   Записывает в TickFunction.bTickEvenWhenPaused значение false
47   Записывает в TickFunction.Owner значение this
48   Вызывает TickFunction.RegisterTickFunction(InWorld->PersistentLevel)
50   Записывает в WeakWorld значение InWorld
```

<a id="sym-1316506"></a>

## FSkinWeightProfileManager::OnWorldInit

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 56 · function

```
void FSkinWeightProfileManager::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 56–62

```
58 Вызывает check(WorldManagers.Find(World) == nullptr)
60 Объявляет — FSkinWeightProfileManager* NewWorldMan = new FSkinWeightProfileManager(World);
61 Записывает в WorldManagers.Add(World) значение NewWorldMan
```

<a id="sym-1316507"></a>

## FSkinWeightProfileManager::OnWorldCleanup

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 64 · function

```
void FSkinWeightProfileManager::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 64–71

```
66 Если (FSkinWeightProfileManager* *WorldMan = WorldManagers.Find(World))
68   Операция — delete (*WorldMan)
69   Вызывает WorldManagers.Remove(World)
```

<a id="sym-1316508"></a>

## FSkinWeightProfileManager::OnPreWorldFinishDestroy

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 73 · function

```
void FSkinWeightProfileManager::OnPreWorldFinishDestroy(UWorld * World)
```

AST · строки 73–80

```
75 Если (FSkinWeightProfileManager * *WorldMan = WorldManagers.Find(World))
77   Операция — delete (*WorldMan)
78   Вызывает WorldManagers.Remove(World)
```

<a id="sym-1316509"></a>

## FSkinWeightProfileManager::OnWorldBeginTearDown

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 82 · function

```
void FSkinWeightProfileManager::OnWorldBeginTearDown(UWorld * World)
```

AST · строки 82–89

```
84 Если (FSkinWeightProfileManager * *WorldMan = WorldManagers.Find(World))
86   Операция — delete (*WorldMan)
87   Вызывает WorldManagers.Remove(World)
```

<a id="sym-1316510"></a>

## FSkinWeightProfileManager::Get

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 91 · function

```
FSkinWeightProfileManager * FSkinWeightProfileManager::Get(UWorld * World)
```

AST · строки 91–99

```
93 Если (FSkinWeightProfileManager * *WorldMan = WorldManagers.Find(World))
95   Возвращает *WorldMan
98 Возвращает nullptr
```

<a id="sym-1316511"></a>

## FSkinWeightProfileManager::AllowCPU

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 101 · function

```
bool FSkinWeightProfileManager::AllowCPU()
```

Возвращает результат FSkinWeightProfilesData::AllowCPU без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FSkinWeightProfilesData::AllowCPU()
```

<a id="sym-1316512"></a>

## FSkinWeightProfileManager::HandleDelayedLoads

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 106 · function

```
bool FSkinWeightProfileManager::HandleDelayedLoads()
```

Возвращает результат FSkinWeightProfilesData::HandleDelayedLoads без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FSkinWeightProfilesData::HandleDelayedLoads()
```

<a id="sym-1316513"></a>

## FSkinWeightProfileManager::OnStartup

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 111 · function

```
void FSkinWeightProfileManager::OnStartup()
```

AST · строки 111–117

```
113 Вызывает FWorldDelegates::OnPreWorldInitialization.AddStatic(&OnWorldInit)
114 Вызывает FWorldDelegates::OnPostWorldCleanup.AddStatic(&OnWorldCleanup)
115 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.AddStatic(&OnPreWorldFinishDestroy)
116 Вызывает FWorldDelegates::OnWorldBeginTearDown.AddStatic(&OnWorldBeginTearDown)
```

<a id="sym-1316514"></a>

## FSkinWeightProfileManager::OnShutdown

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 119 · function

```
void FSkinWeightProfileManager::OnShutdown()
```

AST · строки 119–129

```
121 Перебор — for (TPair<UWorld*, FSkinWeightProfileManager*>& Pair : WorldManagers)
123   Если (Pair.Value)
125     Операция — delete Pair.Value
128 Вызывает WorldManagers.Empty()
```

<a id="sym-1316515"></a>

## FSkinWeightProfileManager::RequestSkinWeightProfileStack

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 131 · function

```
void FSkinWeightProfileManager::RequestSkinWeightProfileStack(FSkinWeightProfileStack InProfileStack,USkinnedAsset * SkinnedAsset,UObject * Requester,FRequestFinished & Callback,int32 LODIndex)
```

AST · строки 131–177

```
140 Если (USkeletalMesh* const Mesh = Cast<USkeletalMesh>(SkinnedAsset))
143   Объявляет — FSetProfileRequest ProfileRequest;
144   Записывает в ProfileRequest.ProfileStack значение InProfileStack.Normalized()
145   Записывает в ProfileRequest.Callback значение Callback
146   Записывает в ProfileRequest.WeakSkeletalMesh значение Mesh
147   Записывает в ProfileRequest.IdentifyingObject значение Requester
149   Вызывает UE_LOGF(LogSkinWeightProfileManager, Display, "RequestSkinWeightProfile [%ls | %ls]", *Mesh->GetName(), *Requester->GetName())
151   Если (LODIndex == INDEX_NONE)
154     Объявляет — constexpr bool bForceLowestLODIdx = true;
155     Объявляет — const int32 NumLODS = Mesh->GetLODNum();
156     Цикл — for (int32 index = Mesh->GetMinLodIdx(bForceLowestLODIdx); index < NumLODS; ++index)
158       Вызывает ProfileRequest.LODIndices.Add(index)
161   Иначе
163     Вызывает ProfileRequest.LODIndices.Add(LODIndex)
167   Объявляет — const int32 Index = PendingSetProfileRequests.Add(ProfileRequest);
170   Объявляет — int32& NumRequestsForMesh = PendingMeshes.FindOrAdd(Mesh, 0);
171   Операция — ++NumRequestsForMesh
173   Записывает в WaitingForStreaming значение false
175   Вызывает TickFunction.SetTickFunctionEnable(true)
```

<a id="sym-1316516"></a>

## FSkinWeightProfileManager::CancelSkinWeightProfileRequest

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 179 · function

```
void FSkinWeightProfileManager::CancelSkinWeightProfileRequest(UObject * Requester)
```

AST · строки 179–192

```
181 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SkinWeightProfileManager_CancelSkinWeightProfileRequest)
183 Перебор — for (FSetProfileRequest& Request : PendingSetProfileRequests)
185   Если (Request.IdentifyingObject == Requester || Request.WeakSkeletalMesh == Requester)
187     Записывает в WaitingForStreaming значение false
188     Вызывает CanceledRequest.Add(Request)
189     Вызывает UE_LOGF(LogSkinWeightProfileManager, Display, "Cancel [%ls]", *Requester->GetName())
```

<a id="sym-1316517"></a>

## FSkinWeightProfileManager::DoTick

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 194 · function

```
void FSkinWeightProfileManager::DoTick(float DeltaTime,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 194–323

```
196 Ветка препроцессора — #if PROFILE_SKIN_WEIGHT_MANAGER
197   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(SkinWeightProfileManagerGT)
198   Вызывает CSV_CUSTOM_STAT_GLOBAL(SkinWeightProfileManager_PendingMeshes, PendingMeshes.Num(), ECsvCustomStatOp::Set)
199   Вызывает CSV_CUSTOM_STAT_GLOBAL(SkinWeightProfileManager_PendingRequests, PendingSetProfileRequests.Num(), ECsvCustomStatOp::Set)
202 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SkinWeightProfileManager_Tick)
204 Записывает в LastGamethreadProfileIndex значение INDEX_NONE
206 Если (PendingSetProfileRequests.Num())
208   Если (ShouldSkipTick())
210     Завершает вызов без значения
213   Записывает в WaitingForStreaming значение false
215   Если (AsyncTask.IsValid())
217     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(AsyncTask, ENamedThreads::GameThread)
218     Вызывает AsyncTask.SafeRelease()
223   Вызывает TickReleaseStreamOutProtection_GameThread()
225   Объявляет — bool bInProgressRequestsExist = false;
226   Цикл — for (int32 RequestIndex = 0; RequestIndex < PendingSetProfileRequests.Num(); ++RequestIndex)
228     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SkinWeightProfileManager_TickMesh)
230     Объявляет — FSetProfileRequest& Request = PendingSetProfileRequests[RequestIndex];
232     Записывает в Request.ExpectedResidentLODs значение INDEX_NONE
235     Объявляет — bool bRemove = Request.IdentifyingObject.IsStale() || Request.WeakSkeletalMesh.IsStale() || CanceledRequest.ContainsByPredicate([Request](FSetProfileRequest& B) { return Request.IdentifyingObject == B.IdentifyingObject && Request.WeakSkeletalMesh == B.WeakSkeletalMesh && Request.ProfileStack == B.ProfileStack; });
241     Объявляет — const USkeletalMesh* SkeletalMesh = Request.WeakSkeletalMesh.Get();
242     Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh ? SkeletalMesh->GetResourceForRendering() : nullptr;
244     Записывает в bRemove значение bRemove ? true : (RenderData == nullptr)
246     Если (!bRemove)
248       Вызывает check(SkeletalMesh)
249       Объявляет — bool bAllBuffersReady = true;
250       Объявляет — int32 MinResidentLODsToWaitFor = INDEX_NONE;
251       Цикл — for (int32 LODProfileArrayIndex = 0; LODProfileArrayIndex < Request.LODIndices.Num(); ++LODProfileArrayIndex)
253         Объявляет — int32 LODRenderDataArrayIndex = Request.LODIndices[LODProfileArrayIndex];
254         Объявляет — const FSkinWeightProfilesData& SkinWeightProfilesData = RenderData->LODRenderData[LODRenderDataArrayIndex].SkinWeightProfilesData;
255         Если (!SkinWeightProfilesData.ContainsOverrideBuffer(Request.ProfileStack))
257           Записывает в bAllBuffersReady значение false
258           Объявляет — int32 NumResidentLODsRequired = ConvertLODIndexToCount(*SkeletalMesh, LODRenderDataArrayIndex);
259           Если (ShouldIgnoreLOD(SkinWeightProfilesData, *SkeletalMesh, NumResidentLODsRequired))
263             Записывает в MinResidentLODsToWaitFor значение (MinResidentLODsToWaitFor == INDEX_NONE) ? NumResidentLODsRequired : FMath::Min(MinResidentLODsToWaitFor, NumResidentLODsRequired)
267           Иначе
269             Записывает в bInProgressRequestsExist значение true
270             Если (!GSkipLODWithoutDataOrStreamingRequest)
272               Выходит из ближайшего цикла или switch — break;
278       Записывает в Request.ExpectedResidentLODs значение MinResidentLODsToWaitFor
280       Если (bAllBuffersReady)
282         Если (Request.IdentifyingObject.IsValid())
284           Вызывает UE_LOGF(LogSkinWeightProfileManager, Display, "Callback [%ls | %ls]", *SkeletalMesh->GetName(), *Request.IdentifyingObject->GetName())
285           Вызывает Request.Callback(Request.WeakSkeletalMesh, Request.ProfileStack)
286           Записывает в bRemove значение true
291     Если (bRemove)
293       Вызывает CleanupRequest(Request)
294       Вызывает CanceledRequest.Remove(Request)
295       Вызывает PendingSetProfileRequests.RemoveAtSwap(RequestIndex)
296       Операция — --RequestIndex
300   Если (bInProgressRequestsExist || !GSkipLODWithoutDataOrStreamingRequest)
303     Записывает в LastGamethreadProfileIndex значение PendingSetProfileRequests.Num() - 1
305     Если (MyCompletionGraphEvent)
307       Записывает в AsyncTask значение TGraphTask<FSkinWeightProfileManagerAsyncTask>::CreateTask(nullptr, CurrentThread).ConstructAndDispatchWhenReady(this)
308       Вызывает TickFunction.GetCompletionHandle()->DontCompleteUntil(AsyncTask)
311   Иначе
314     Записывает в WaitingForStreaming значение true
317 Иначе
320   Вызывает TickReleaseStreamOutProtection_GameThread()
321   Вызывает TickFunction.SetTickFunctionEnable(false)
```

<a id="sym-1316518"></a>

## FSkinWeightProfileManager::DoTick::__anon3f2f46900102

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 237 · function

```
FSkinWeightProfileManager::DoTick::__anon3f2f46900102(FSetProfileRequest& B)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [Request]
238 Возвращает Request.IdentifyingObject == B.IdentifyingObject && Request.WeakSkeletalMesh == B.WeakSkeletalMesh && Request.ProfileStack == B.ProfileStack
```

<a id="sym-1316519"></a>

## FSkinWeightProfileManager::RegisterStreamOutProtection_AsyncSafe

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 325 · function

```
void FSkinWeightProfileManager::RegisterStreamOutProtection_AsyncSafe(USkinnedAsset * SkinnedAsset)
```

AST · строки 325–333

```
327 Если (!SkinnedAsset)
329   Завершает вызов без значения
331 Объявляет — FScopeLock Lock(&ProtectedSkinnedAssetsCS);
332 Вызывает ProtectedSkinnedAssets.Add(TWeakObjectPtr<USkinnedAsset>(SkinnedAsset))
```

<a id="sym-1316520"></a>

## FSkinWeightProfileManager::TickReleaseStreamOutProtection_GameThread

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 335 · function

```
void FSkinWeightProfileManager::TickReleaseStreamOutProtection_GameThread()
```

AST · строки 335–396

```
337 Операция — using EReadbackStatus = FSkinWeightProfilesData::EReadbackStatus;
339 Объявляет — FScopeLock Lock(&ProtectedSkinnedAssetsCS);
340 Если (ProtectedSkinnedAssets.IsEmpty())
342   Завершает вызов без значения
345 Объявляет — IRenderAssetStreamingManager& RAMgr = IStreamingManager::Get().GetRenderAssetStreamingManager();
347 Цикл — for (auto It = ProtectedSkinnedAssets.CreateIterator(); It; ++It)
349   Объявляет — USkinnedAsset* Asset = It->Get();
352   Если (!Asset)
354     Вызывает It.RemoveCurrent()
355     Переходит к следующей итерации — continue;
358   Объявляет — const FSkeletalMeshRenderData* RenderData = Asset->GetResourceForRendering();
359   Если (!RenderData)
361     Вызывает RAMgr.UnregisterStreamOutProtectedAsset(Asset)
362     Вызывает It.RemoveCurrent()
363     Переходит к следующей итерации — continue;
378   Объявляет — bool bAnyStillPending = false;
379   Перебор — for (const FSkeletalMeshLODRenderData& LODData : RenderData->LODRenderData)
381     Объявляет — const EReadbackStatus Status = LODData.SkinWeightProfilesData.GetReadbackStatus();
382     Если (Status == EReadbackStatus::PendingGPUReadback || Status == EReadbackStatus::GPUReadbackEnqueued)
385       Записывает в bAnyStillPending значение true
386       Выходит из ближайшего цикла или switch — break;
390   Если (!bAnyStillPending)
392     Вызывает RAMgr.UnregisterStreamOutProtectedAsset(Asset)
393     Вызывает It.RemoveCurrent()
```

<a id="sym-1316521"></a>

## FSkinWeightProfileManager::Tick

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 398 · function

```
void FSkinWeightProfileManager::Tick(float DeltaTime)
```

Передаёт управление DoTick с аргументами DeltaTime, ENamedThreads::GameThread, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает DoTick(DeltaTime, ENamedThreads::GameThread, nullptr)
```

<a id="sym-1316522"></a>

## FSkinWeightProfileManager::IsTickable

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 403 · function

```
bool FSkinWeightProfileManager::IsTickable() const
```

Возвращает результат WeakWorld.IsExplicitlyNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает WeakWorld.IsExplicitlyNull()
```

<a id="sym-1316523"></a>

## FSkinWeightProfileManager::GetStatId

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 408 · function

```
TStatId FSkinWeightProfileManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSkinWeightProfileManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSkinWeightProfileManager, STATGROUP_Tickables)
```

<a id="sym-1316524"></a>

## FSkinWeightProfileManager::CleanupRequest

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 413 · function

```
void FSkinWeightProfileManager::CleanupRequest(const FSetProfileRequest & Request)
```

AST · строки 413–441

```
415 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SkinWeightProfileManager_CleanupRequest)
417 Если (int32* RequestsPtr = PendingMeshes.Find(Request.WeakSkeletalMesh))
419   Объявляет — int32& NumPendingRequests = *RequestsPtr;
420   Операция — --NumPendingRequests
423   Если (NumPendingRequests == 0)
425     Вызывает PendingMeshes.Remove(Request.WeakSkeletalMesh)
427     Если (USkeletalMesh * SkeletalMesh = Request.WeakSkeletalMesh.Get())
429       Если (FSkeletalMeshRenderData * RenderData = SkeletalMesh->GetResourceForRendering())
431         Перебор — for (FSkeletalMeshLODRenderData& LODRenderData : RenderData->LODRenderData)
433           Объявляет — FSkinWeightProfilesData& SkinweightData = LODRenderData.SkinWeightProfilesData;
434           Вызывает SkinweightData.ResetGPUReadback()
```

<a id="sym-1316525"></a>

## FSkinWeightProfileManager::ShouldIgnoreLOD

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 443 · function

```
bool FSkinWeightProfileManager::ShouldIgnoreLOD(const FSkinWeightProfilesData & SkinWeightProfilesData,const USkeletalMesh & SkeletalMesh,int32 NumResidentLODsRequired) const
```

AST · строки 443–465

```
445 Если (!GSkipLODWithoutDataOrStreamingRequest)
447   Возвращает false
451 Объявляет — const FStreamableRenderResourceState& SRRState = SkeletalMesh.GetStreamableResourceState();
452 Если (SRRState.NumResidentLODs >= NumResidentLODsRequired)
454   Возвращает false
458 Если (SkeletalMesh.HasPendingInitOrStreaming())
460   Возвращает false
464 Возвращает true
```

<a id="sym-1316526"></a>

## FSkinWeightProfileManager::ShouldSkipTick

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 468 · function

```
bool FSkinWeightProfileManager::ShouldSkipTick() const
```

AST · строки 468–490

```
470 Если (!WaitingForStreaming || PendingSetProfileRequests.IsEmpty() || !GSkipLODWithoutDataOrStreamingRequest)
472   Возвращает false
475 Перебор — for (const FSetProfileRequest& Request : PendingSetProfileRequests)
477   Если (Request.ExpectedResidentLODs == INDEX_NONE || Request.IdentifyingObject.IsStale())
479     Возвращает false
482   Объявляет — const USkeletalMesh* Mesh = Request.WeakSkeletalMesh.Get();
483   Если (!Mesh || (Mesh->GetStreamableResourceState().NumResidentLODs >= Request.ExpectedResidentLODs))
485     Возвращает false
489 Возвращает true
```

<a id="sym-1316527"></a>

## FSkinWeightProfileManager::ConvertLODIndexToCount

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 492 · function

```
int32 FSkinWeightProfileManager::ConvertLODIndexToCount(const USkeletalMesh & SkeletalMesh,int32 Index) const
```

AST · строки 492–496

```
494 Объявляет — const FStreamableRenderResourceState& SRRState = SkeletalMesh.GetStreamableResourceState();
495 Возвращает (SRRState.MaxNumLODs - (Index - SRRState.AssetLODBias))
```

<a id="sym-1316528"></a>

## FSkinWeightProfileManager::IsTickableWhenPaused

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 498 · function

```
bool FSkinWeightProfileManager::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 498–501

```
500 Возвращает false
```

<a id="sym-1316529"></a>

## FSkinWeightProfileManager::IsTickableInEditor

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 503 · function

```
bool FSkinWeightProfileManager::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 503–506

```
505 Возвращает true
```

<a id="sym-1316530"></a>

## FSkinWeightProfileManagerTickFunction::ExecuteTick

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 508 · function

```
void FSkinWeightProfileManagerTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление Owner->DoTick с аргументами DeltaTime, CurrentThread, MyCompletionGraphEvent. Сам вызов записан как отдельная инструкция.

AST · строки 508–511

```
510 Вызывает Owner->DoTick(DeltaTime, CurrentThread, MyCompletionGraphEvent)
```

<a id="sym-1316531"></a>

## FSkinWeightProfileManagerTickFunction::DiagnosticMessage

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 513 · function

```
FString FSkinWeightProfileManagerTickFunction::DiagnosticMessage()
```

Возвращает результат TEXT с аргументами "FSkinWeightProfileManagerTickFunction::Tick". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает TEXT("FSkinWeightProfileManagerTickFunction::Tick")
```

<a id="sym-1316532"></a>

## FSkinWeightProfileManagerTickFunction::DiagnosticContext

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 518 · function

```
FName FSkinWeightProfileManagerTickFunction::DiagnosticContext(bool bDetailed)
```

Возвращает результат FName с аргументами "FSkinWeightProfileManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает FName("FSkinWeightProfileManager")
```

<a id="sym-1316533"></a>

## FSkinWeightProfileManagerAsyncTask::GetDesiredThread

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 523 · function

```
ENamedThreads::Type FSkinWeightProfileManagerAsyncTask::GetDesiredThread()
```

AST · строки 523–542

```
525 Ветка препроцессора — #if WITH_EDITOR
527   Возвращает ENamedThreads::GameThread
528   Ветка препроцессора — #else
530     Если (CVarForceSkinWeightProfileManagerAsyncTaskOnGT.GetValueOnAnyThread())
532       Возвращает ENamedThreads::GameThread
535     Ветка препроцессора — #if PLATFORM_ANDROID
536       Возвращает IsRunningRHIInSeparateThread() ? ENamedThreads::RHIThread : ENamedThreads::ActualRenderingThread
537       Ветка препроцессора — #else
538         Возвращает ENamedThreads::AnyBackgroundHiPriTask
```

<a id="sym-1316534"></a>

## FSkinWeightProfileManagerAsyncTask::DoTask

Source/Runtime/Engine/Private/Animation/SkinWeightProfileManager.cpp, строка 545 · function

```
void FSkinWeightProfileManagerAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 545–623

```
547 Ветка препроцессора — #if PROFILE_SKIN_WEIGHT_MANAGER
548   Вызывает CSV_SCOPED_TIMING_STAT_GLOBAL(SkinWeightProfileManagerAsync)
551 Объявляет — const TArray<FSetProfileRequest>& OwnerRequests = Owner->PendingSetProfileRequests;
553 Вызывает checkf(Owner->LastGamethreadProfileIndex < OwnerRequests.Num(), TEXT("Invalid state"))
555 Цикл — for (int32 RequestIndex = 0; RequestIndex <= Owner->LastGamethreadProfileIndex; ++RequestIndex)
557   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SkinWeightProfileManager_TickMeshAsync)
559   Объявляет — const FSetProfileRequest& Request = OwnerRequests[RequestIndex];
560   Если (const USkeletalMesh* SkeletalMesh = Request.WeakSkeletalMesh.Get())
562     Если (GSkipHasPendingInitOrStreamingSkeletalMesh && SkeletalMesh->HasPendingInitOrStreaming())
562       Переходит к следующей итерации — continue;
564     Если (FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering())
566       Перебор — for (const int32 LODIndex : Request.LODIndices)
568         Объявляет — FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LODIndex];
569         Объявляет — FSkinWeightProfilesData& SkinweightData = LODRenderData.SkinWeightProfilesData;
572         Если (FSkinWeightProfileManager::HandleDelayedLoads() && SkinweightData.HasProfileStack(Request.ProfileStack))
574           Переходит к следующей итерации — continue;
578         Если (FSkinWeightProfileManager::AllowCPU() && ((FSkinWeightProfileManager::HandleDelayedLoads() && LODRenderData.SkinWeightVertexBuffer.GetDataVertexBuffer()->IsWeightDataValid()) || (!FSkinWeightProfileManager::HandleDelayedLoads() && LODRenderData.SkinWeightVertexBuffer.GetNeedsCPUAccess())))
582           Вызывает SkinweightData.InitialiseProfileBuffer(Request.ProfileStack)
584         Иначе
586           Если (SkinweightData.IsPendingReadback())
588             Если (!IStreamingManager::Get_Concurrent() || !IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::SkeletalMesh))
590               Вызывает SkinweightData.EnqueueGPUReadback()
592             Иначе
596               Объявляет — USkeletalMesh* MutableMesh = const_cast<USkeletalMesh*>(SkeletalMesh);
597               Объявляет — IRenderAssetStreamingManager& RAMgr = IStreamingManager::Get().GetRenderAssetStreamingManager();
598               Если (RAMgr.TryRegisterStreamOutProtectedAsset(MutableMesh))
600                 Вызывает SkinweightData.EnqueueGPUReadback()
601                 Вызывает Owner->RegisterStreamOutProtection_AsyncSafe(MutableMesh)
607           Иначе
607             Если (SkinweightData.IsGPUReadbackFinished())
609               Если (SkinweightData.IsGPUReadbackFinished() && !SkinweightData.IsDataReadbackPending())
611                 Вызывает SkinweightData.EnqueueDataReadback()
613               Иначе
613                 Если (SkinweightData.IsDataReadbackFinished())
615                   Вызывает SkinweightData.InitialiseProfileBuffer(Request.ProfileStack)
```

<a id="sym-1316535"></a>

## FSmartNameMapping::FSmartNameMapping

Source/Runtime/Engine/Private/Animation/SmartName.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSmartNameMapping::FSmartNameMapping()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1316536"></a>

## FSmartNameMapping::Serialize

Source/Runtime/Engine/Private/Animation/SmartName.cpp, строка 20 · function

```
void FSmartNameMapping::Serialize(FArchive & Ar)
```

AST · строки 20–53

```
22 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
23 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
24 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::SmartNameRefactor)
26   Если (Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::SmartNameRefactorForDeterministicCooking)
28     Объявляет — TMap<FName, FGuid> TempGuidMap;
29     Операция — Ar << TempGuidMap
32 Иначе
32   Если (Ar.UEVer() >= VER_UE4_SKELETON_ADD_SMARTNAMES)
34     Объявляет — SmartName::UID_Type NextUidTemp;
35     Операция — Ar << NextUidTemp
37     Объявляет — TMap<SmartName::UID_Type, FName> TempUidMap;
38     Операция — Ar << TempUidMap
41 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::MoveCurveTypesToSkeleton)
43   Операция — Ar << CurveMetaDataMap
46 Если (Ar.IsLoading())
48   Вызывает CurveMetaDataMap.GenerateKeyArray(CurveNameList)
49   Ветка препроцессора — #if !WITH_EDITOR
50     Вызывает CurveMetaDataMap.GenerateValueArray(CurveMetaDataList)
```

<a id="sym-1316537"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/SmartName.cpp, строка 55 · function

```
FArchive & operator <<(FArchive & Ar,FSmartNameMapping & Elem)
```

Границы Ctags · строки 55–60

```
57 Вызывает Elem.Serialize(Ar)
59 Возвращает Ar
```

<a id="sym-1316538"></a>

## FSmartNameContainer::GetContainerInternal

Source/Runtime/Engine/Private/Animation/SmartName.cpp, строка 67 · function

```
FSmartNameMapping * FSmartNameContainer::GetContainerInternal(const FName & ContainerName)
```

Возвращает результат NameMappings.Find с аргументами ContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает NameMappings.Find(ContainerName)
```

<a id="sym-1316539"></a>

## FSmartNameContainer::GetContainerInternal

Source/Runtime/Engine/Private/Animation/SmartName.cpp, строка 72 · function

```
const FSmartNameMapping * FSmartNameContainer::GetContainerInternal(const FName & ContainerName) const
```

Возвращает результат NameMappings.Find с аргументами ContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает NameMappings.Find(ContainerName)
```

<a id="sym-1316540"></a>

## FSmartNameContainer::Serialize

Source/Runtime/Engine/Private/Animation/SmartName.cpp, строка 77 · function

```
void FSmartNameContainer::Serialize(FArchive & Ar,bool bIsTemplate)
```

AST с фрагментами · строки 77–89

```
79 Ветка препроцессора — #if WITH_EDITORONLY_DATA
80   Если (Ar.IsCooking() && !bIsTemplate)
82     Операция — Ar << LoadedNameMappings
84   Фрагмент с неоднозначным синтаксисом — else
87 Операция — Ar << NameMappings
```

<a id="sym-1316541"></a>

## FSmartName::Serialize

Source/Runtime/Engine/Private/Animation/SmartName.cpp, строка 96 · function

```
bool FSmartName::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 96–120

```
98 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
99 Операция — Ar << DisplayName
100 Если (Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::RemoveUIDFromSmartNameSerialize)
102   Объявляет — SmartName::UID_Type TempUID;
103   Операция — Ar << TempUID
105 Ветка препроцессора — #if WITH_EDITOR
106   Объявляет — else if (Ar.IsTransacting() || Ar.HasAnyPortFlags(PPF_Duplicate))
108   Операция — Ar << UID
113 Если (Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::SmartNameRefactorForDeterministicCooking)
115   Объявляет — FGuid TempGUID;
116   Операция — Ar << TempGUID
119 Возвращает true
```

<a id="sym-1316542"></a>

## FTimeStretchCurve::IsValid

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 8 · function

```
bool FTimeStretchCurve::IsValid() const
```

AST · строки 8–11

```
10 Возвращает Markers.Num() > 0
```

<a id="sym-1316543"></a>

## FTimeStretchCurve::Reset

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 13 · function

```
void FTimeStretchCurve::Reset()
```

Передаёт управление Markers.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Markers.Reset()
```

<a id="sym-1316544"></a>

## FTimeStretchCurve::BakeFromFloatCurve

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 18 · function

```
void FTimeStretchCurve::BakeFromFloatCurve(const FFloatCurve & TimeStretchCurve,float InSequenceLength)
```

AST · строки 18–180

```
22 Объявляет — const float DesiredSamplingRate = FMath::Clamp(SamplingRate, 1.f, 240.f);
23 Объявляет — const int32 NumTimeStretchCurveSegments = FMath::Max(FMath::FloorToInt(InSequenceLength * DesiredSamplingRate), 1);
28 Объявляет — const float SamplingTimeStep = InSequenceLength / (float)NumTimeStretchCurveSegments;
31 Объявляет — float MaxValue = 0.f;
32 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumTimeStretchCurveSegments; SegmentIndex++)
34   Объявляет — const float EvaluationTime = (float)SegmentIndex * SamplingTimeStep;
35   Объявляет — const float CurveValue = FMath::Max(TimeStretchCurve.Evaluate(EvaluationTime), 0.f);
36   Вызывает Markers.Add(FTimeStretchCurveMarker(EvaluationTime, CurveValue))
38   Если (CurveValue > MaxValue)
40     Записывает в MaxValue значение CurveValue
45 Если (MaxValue < UE_KINDA_SMALL_NUMBER)
47   Вызывает Reset()
48   Завершает вызов без значения
52 Перебор — for (FTimeStretchCurveMarker& CurrMarker : Markers)
54   Обновляет CurrMarker.Alpha операцией /= с MaxValue
60 Объявляет — const int32 NumSegments = Markers.Num();
61 Объявляет — int32 MarkerIndex = 0;
62 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments - 2; SegmentIndex++)
64   Объявляет — const FTimeStretchCurveMarker& CurrMarker = Markers[MarkerIndex + 0];
65   Объявляет — const FTimeStretchCurveMarker& NextMarker = Markers[MarkerIndex + 1];
67   Если (FMath::IsNearlyEqual(CurrMarker.Alpha, NextMarker.Alpha, CurveValueMinPrecision))
69     Вызывает Markers.RemoveAt(MarkerIndex + 1, EAllowShrinking::No)
71   Иначе
73     Операция — MarkerIndex++
77 Вызывает Markers.Shrink()
81 Если (Markers.Num() <= 2)
83   Вызывает Reset()
84   Завершает вызов без значения
93 Объявляет — const float U = 1.f;
96 Объявляет — const float S_Max = 100.f;
100 Объявляет — const float S_Min = -1.f + 0.01f;
102 Объявляет — float P_Target_Min = 0.f;
103 Объявляет — float P_Target_Max = 0.f;
104 Записывает в Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_Original] значение 0.f
105 Записывает в Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_TargetMin] значение 0.f
106 Записывает в Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_TargetMax] значение 0.f
108 Объявляет — const int32 NumMarkers = Markers.Num();
109 Цикл — for (int32 MarkerIndex = 0; MarkerIndex < NumMarkers - 1; MarkerIndex++)
111   Объявляет — FTimeStretchCurveMarker& CurrMarker = Markers[MarkerIndex];
113   Записывает в CurrMarker.Time[(uint8)ETimeStretchCurveMapping::T_TargetMin] значение P_Target_Min
114   Записывает в CurrMarker.Time[(uint8)ETimeStretchCurveMapping::T_TargetMax] значение P_Target_Max
116   Объявляет — const float CurrMarkerT_Original = CurrMarker.Time[(uint8)ETimeStretchCurveMapping::T_Original];
117   Объявляет — const float NextMarkerT_Original = Markers[MarkerIndex + 1].Time[(uint8)ETimeStretchCurveMapping::T_Original];
119   Объявляет — const float dT_Original_i = (NextMarkerT_Original - CurrMarkerT_Original);
120   Объявляет — const float C_i = CurrMarker.Alpha;
121   Обновляет Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_Original] операцией += с dT_Original_i * C_i
125   Объявляет — const float PlayRate_TargetMin_i = (U * (1.f + S_Max * C_i));
126   Обновляет P_Target_Min операцией += с dT_Original_i / PlayRate_TargetMin_i
128   Объявляет — const float CurrMarkerT_TargetMin = CurrMarker.Time[(uint8)ETimeStretchCurveMapping::T_TargetMin];
129   Объявляет — const float NextMarkerT_TargetMin = P_Target_Min;
130   Объявляет — const float dT_TargetMin_i = (NextMarkerT_TargetMin - CurrMarkerT_TargetMin);
131   Обновляет Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_TargetMin] операцией += с dT_TargetMin_i * C_i
136   Объявляет — const float PlayRate_TargetMax_i = (U * (1.f + S_Min * C_i));
137   Обновляет P_Target_Max операцией += с dT_Original_i / PlayRate_TargetMax_i
139   Объявляет — const float CurrMarkerT_TargetMax = CurrMarker.Time[(uint8)ETimeStretchCurveMapping::T_TargetMax];
140   Объявляет — const float NextMarkerT_TargetMax = P_Target_Max;
141   Объявляет — const float dT_TargetMax_i = (NextMarkerT_TargetMax - CurrMarkerT_TargetMax);
142   Обновляет Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_TargetMax] операцией += с dT_TargetMax_i * C_i
146 Объявляет — FTimeStretchCurveMarker& LastMarker = Markers[NumMarkers - 1];
147 Записывает в LastMarker.Time[(uint8)ETimeStretchCurveMapping::T_Original] значение InSequenceLength
148 Записывает в LastMarker.Time[(uint8)ETimeStretchCurveMapping::T_TargetMin] значение P_Target_Min
149 Записывает в LastMarker.Time[(uint8)ETimeStretchCurveMapping::T_TargetMax] значение P_Target_Max
154 Объявляет — bool bHasValidData = true;
156 Объявляет — const FTimeStretchCurveMarker& LastMarker = Markers.Last();
158 Объявляет — const float T_Original = LastMarker.Time[(uint8)ETimeStretchCurveMapping::T_Original];
159 Объявляет — const float T_TargetMin = LastMarker.Time[(uint8)ETimeStretchCurveMapping::T_TargetMin];
160 Объявляет — const float T_TargetMax = LastMarker.Time[(uint8)ETimeStretchCurveMapping::T_TargetMax];
164 Если (FMath::IsNearlyZero(T_TargetMin) || FMath::IsNearlyZero(T_TargetMax))
166   Записывает в bHasValidData значение false
170 Если (FMath::IsNearlyEqual(T_Original, T_TargetMin) || FMath::IsNearlyEqual(T_Original, T_TargetMax))
172   Записывает в bHasValidData значение false
176 Если (!bHasValidData)
178   Вызывает Reset()
```

<a id="sym-1316545"></a>

## FTimeStretchCurveInstance::InitializeFromPlayRate

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 182 · function

```
void FTimeStretchCurveInstance::InitializeFromPlayRate(float InPlayRate,const FTimeStretchCurve & TimeStretchCurve)
```

AST · строки 182–376

```
185 Записывает в bHasValidData значение false
186 Если (!TimeStretchCurve.IsValid() || FMath::IsNearlyZero(InPlayRate))
188   Завершает вызов без значения
191 Записывает в T_Original значение TimeStretchCurve.Markers.Last().Time[(uint8)ETimeStretchCurveMapping::T_Original]
192 Записывает в T_Target значение T_Original / FMath::Abs(InPlayRate)
196 Объявляет — float Alpha;
197 Объявляет — float U;
198 Объявляет — ETimeStretchCurveMapping CachedBoundType;
200 Объявляет — const int32 NumMarkers = TimeStretchCurve.Markers.Num();
201 Объявляет — const int32 LastMarkerIndex = NumMarkers - 1;
203 Если (T_Target < T_Original)
205   Объявляет — const float T_TargetMin = TimeStretchCurve.Markers[LastMarkerIndex].Time[(uint8)ETimeStretchCurveMapping::T_TargetMin];
206   Если (T_Target < T_TargetMin)
209     Вызывает check(!FMath::IsNearlyZero(T_TargetMin))
210     Записывает в U значение T_Target / T_TargetMin
211     Записывает в Alpha значение 1.f
213   Иначе
216     Вызывает check(!FMath::IsNearlyEqual(T_Original, T_TargetMin))
217     Записывает в U значение 1.f
218     Записывает в Alpha значение (T_Original - T_Target) / (T_Original - T_TargetMin)
221   Записывает в CachedBoundType значение ETimeStretchCurveMapping::T_TargetMin
223 Иначе
225   Объявляет — const float T_TargetMax = TimeStretchCurve.Markers[LastMarkerIndex].Time[(uint8)ETimeStretchCurveMapping::T_TargetMax];
226   Если (T_Target > T_TargetMax)
229     Вызывает check(!FMath::IsNearlyZero(T_TargetMax))
230     Записывает в U значение T_Target / T_TargetMax
231     Записывает в Alpha значение 1.f
233   Иначе
236     Вызывает check(!FMath::IsNearlyEqual(T_Original, T_TargetMax))
237     Записывает в U значение 1.f
238     Записывает в Alpha значение (T_Target - T_Original) / (T_TargetMax - T_Original)
241   Записывает в CachedBoundType значение ETimeStretchCurveMapping::T_TargetMax
251 Вызывает P_Marker_Target.Reset(NumMarkers)
252 Вызывает P_Marker_Target.AddUninitialized(NumMarkers)
253 Цикл — for (int32 MarkerIndex = 0; MarkerIndex < LastMarkerIndex; MarkerIndex++)
255   Объявляет — const FTimeStretchCurveMarker& CurrMarker = TimeStretchCurve.Markers[MarkerIndex];
256   Объявляет — const float MarkerT_Original = CurrMarker.Time[(uint8)ETimeStretchCurveMapping::T_Original];
257   Объявляет — const float MarkerT_TargetBound = CurrMarker.Time[(uint8)CachedBoundType];
259   Объявляет — const float MarkerT_Target = U * FMath::LerpStable<float>(MarkerT_Original, MarkerT_TargetBound, Alpha);
260   Записывает в P_Marker_Target[MarkerIndex] значение MarkerT_Target
264 Записывает в P_Marker_Target[LastMarkerIndex] значение T_Target
276 Объявляет — const float Sum_dT_i_by_C_i_Original = TimeStretchCurve.Sum_dT_i_by_C_i[(uint8)ETimeStretchCurveMapping::T_Original];
277 Объявляет — const float Sum_dT_i_by_C_i_TargetBound = TimeStretchCurve.Sum_dT_i_by_C_i[(uint8)CachedBoundType];
278 Объявляет — const float Sum_dT_i_by_C_i_Target = U * FMath::LerpStable<float>(Sum_dT_i_by_C_i_Original, Sum_dT_i_by_C_i_TargetBound, Alpha);
280 Объявляет — const float U_by_Sum_dT_i_by_C_i_Target = U * Sum_dT_i_by_C_i_Target;
281 Если (FMath::IsNearlyZero(U_by_Sum_dT_i_by_C_i_Target))
283   Завершает вызов без значения
285 Объявляет — const float S = (T_Original - T_Target * U) / U_by_Sum_dT_i_by_C_i_Target;
292 Если (S <= -1.f)
294   Завершает вызов без значения
300 Объявляет — const float OverallPlayRate = U * (1.f + S);
301 Если (OverallPlayRate < UE_SMALL_NUMBER)
303   Завершает вызов без значения
307 Вызывает check(FMath::IsFinite(S) && !FMath::IsNaN(S))
308 Вызывает check(FMath::IsFinite(U) && !FMath::IsNaN(U))
317 Вызывает P_Marker_Original.Reset(NumMarkers)
318 Вызывает P_Marker_Original.AddUninitialized(NumMarkers)
319 Объявляет — float MarkerP_Original = 0.f;
321 Цикл — for (int32 MarkerIndex = 0; MarkerIndex < LastMarkerIndex; MarkerIndex++)
323   Записывает в P_Marker_Original[MarkerIndex] значение MarkerP_Original
325   Объявляет — const float P_CurrMarker_Target = P_Marker_Target[MarkerIndex + 0];
326   Объявляет — const float P_NextMarker_Target = P_Marker_Target[MarkerIndex + 1];
328   Объявляет — const float dT_Target_i = (P_NextMarker_Target - P_CurrMarker_Target);
329   Объявляет — const float C_i = TimeStretchCurve.Markers[MarkerIndex].Alpha;
331   Обновляет MarkerP_Original операцией += с dT_Target_i * U * (1.f + S * C_i)
335 Записывает в P_Marker_Original[LastMarkerIndex] значение T_Original
347 Цикл — for (int32 MarkerIndex = 0; MarkerIndex < P_Marker_Original.Num() - 1; MarkerIndex++)
349   Объявляет — const float P_CurrMarker_Target = P_Marker_Target[MarkerIndex + 0];
350   Объявляет — const float P_NextMarker_Target = P_Marker_Target[MarkerIndex + 1];
352   Объявляет — const float P_CurrMarker_Original = P_Marker_Original[MarkerIndex + 0];
353   Объявляет — const float P_NextMarker_Original = P_Marker_Original[MarkerIndex + 1];
355   Объявляет — const float dT_Target = (P_NextMarker_Target - P_CurrMarker_Target);
356   Объявляет — const float dT_Original = (P_NextMarker_Original - P_CurrMarker_Original);
358   Если (FMath::IsNearlyZero(dT_Target, UE_KINDA_SMALL_NUMBER) || FMath::IsNearlyZero(dT_Original, UE_KINDA_SMALL_NUMBER))
360     Вызывает P_Marker_Target.RemoveAt(MarkerIndex + 1, EAllowShrinking::No)
361     Вызывает P_Marker_Original.RemoveAt(MarkerIndex + 1, EAllowShrinking::No)
362     Операция — MarkerIndex--
368 Если (P_Marker_Original.Num() <= 2)
370   Завершает вызов без значения
375 Записывает в bHasValidData значение true
```

<a id="sym-1316546"></a>

## FTimeStretchCurveInstance::UpdateMarkerIndexForPosition

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 378 · function

```
void FTimeStretchCurveInstance::UpdateMarkerIndexForPosition(int32 & InOutMarkerIndex,float InPosition,const TArray<float> & InMarkerPositions) const
```

AST · строки 378–399

```
380 Вызывает check(bHasValidData)
383 Если ((InOutMarkerIndex < 0) || (InOutMarkerIndex > (InMarkerPositions.Num() - 2)))
385   Записывает в InOutMarkerIndex значение BinarySearchMarkerIndex(InPosition, InMarkerPositions)
386   Завершает вызов без значения
390 Если (IsValidMarkerForPosition(InOutMarkerIndex, InPosition, InMarkerPositions))
392   Завершает вызов без значения
398 Записывает в InOutMarkerIndex значение BinarySearchMarkerIndex(InPosition, InMarkerPositions)
```

<a id="sym-1316547"></a>

## FTimeStretchCurveInstance::IsValidMarkerForPosition

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 401 · function

```
bool FTimeStretchCurveInstance::IsValidMarkerForPosition(int32 InMarkerIndex,float InPosition,const TArray<float> & InMarkerPositions) const
```

AST · строки 401–409

```
403 Вызывает check(bHasValidData)
405 Объявляет — const float P_CurrMarker = InMarkerPositions[InMarkerIndex + 0];
406 Объявляет — const float P_NextMarker = InMarkerPositions[InMarkerIndex + 1];
408 Возвращает AreValidMarkerBookendsForPosition(InPosition, P_CurrMarker, P_NextMarker)
```

<a id="sym-1316548"></a>

## FTimeStretchCurveInstance::AreValidMarkerBookendsForPosition

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 411 · function

```
bool FTimeStretchCurveInstance::AreValidMarkerBookendsForPosition(float InPosition,float InP_CurrMarker,float InP_NextMarker) const
```

AST · строки 411–416

```
413 Объявляет — const bool bCurrIsValid = (InPosition >= InP_CurrMarker);
414 Объявляет — const bool bNextIsValid = (InPosition <= InP_NextMarker);
415 Возвращает bCurrIsValid && bNextIsValid
```

<a id="sym-1316549"></a>

## FTimeStretchCurveInstance::BinarySearchMarkerIndex

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 418 · function

```
int32 FTimeStretchCurveInstance::BinarySearchMarkerIndex(float InPosition,const TArray<float> & InMarkerPositions) const
```

AST · строки 418–462

```
420 Вызывает check(bHasValidData)
422 Объявляет — const int32 NumMarkers = InMarkerPositions.Num();
423 Вызывает ensure(NumMarkers > 0)
425 Объявляет — int32 first = 0;
426 Объявляет — int32 last = NumMarkers - 2;
427 Объявляет — int32 MarkerIndex = INDEX_NONE;
428 Объявляет — float P_CurrMarker = 0.f;
429 Объявляет — float P_NextMarker = 0.f;
431 Цикл с условием — while (first <= last)
433   Записывает в MarkerIndex значение (last + first) / 2
435   Записывает в P_CurrMarker значение InMarkerPositions[MarkerIndex + 0]
436   Записывает в P_NextMarker значение InMarkerPositions[MarkerIndex + 1]
438   Если (AreValidMarkerBookendsForPosition(InPosition, P_CurrMarker, P_NextMarker))
440     Возвращает MarkerIndex
442   Иначе
442     Если (InPosition > P_NextMarker)
444       Записывает в first значение MarkerIndex + 1
446     Иначе
446       Если (InPosition < P_CurrMarker)
448         Записывает в last значение MarkerIndex - 1
450       Иначе
452         Вызывает ensure(false)
453         Выходит из ближайшего цикла или switch — break;
458 Вызывает ensure(MarkerIndex != INDEX_NONE)
459 Вызывает ensure(AreValidMarkerBookendsForPosition(InPosition, P_CurrMarker, P_NextMarker))
461 Возвращает MarkerIndex
```

<a id="sym-1316550"></a>

## FTimeStretchCurveInstance::Convert_P_Original_To_Target

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 464 · function

```
float FTimeStretchCurveInstance::Convert_P_Original_To_Target(int32 InMarkerIndex,float In_P_Original) const
```

AST · строки 464–482

```
466 Вызывает check(bHasValidData)
468 Объявляет — const float P_CurrMarker_Original = P_Marker_Original[InMarkerIndex + 0];
469 Объявляет — const float P_NextMarker_Original = P_Marker_Original[InMarkerIndex + 1];
472 Объявляет — const float Alpha = (In_P_Original - P_CurrMarker_Original) / (P_NextMarker_Original - P_CurrMarker_Original);
474 Вызывает ensure(Alpha >= 0.f)
475 Вызывает ensure(Alpha <= 1.f)
477 Объявляет — const float P_CurrMarker_Target = P_Marker_Target[InMarkerIndex + 0];
478 Объявляет — const float P_NextMarker_Target = P_Marker_Target[InMarkerIndex + 1];
480 Объявляет — const float Out_P_Target = P_CurrMarker_Target + Alpha * (P_NextMarker_Target - P_CurrMarker_Target);
481 Возвращает Out_P_Target
```

<a id="sym-1316551"></a>

## FTimeStretchCurveInstance::Convert_P_Target_To_Original

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 484 · function

```
float FTimeStretchCurveInstance::Convert_P_Target_To_Original(int32 InMarkerIndex,float In_P_Target) const
```

AST · строки 484–502

```
486 Вызывает check(bHasValidData)
488 Объявляет — const float P_CurrMarker_Target = P_Marker_Target[InMarkerIndex + 0];
489 Объявляет — const float P_NextMarker_Target = P_Marker_Target[InMarkerIndex + 1];
492 Объявляет — const float Alpha = (In_P_Target - P_CurrMarker_Target) / (P_NextMarker_Target - P_CurrMarker_Target);
494 Вызывает ensure(Alpha >= 0.f)
495 Вызывает ensure(Alpha <= 1.f)
497 Объявляет — const float P_CurrMarker_Original = P_Marker_Original[InMarkerIndex + 0];
498 Объявляет — const float P_NextMarker_Original = P_Marker_Original[InMarkerIndex + 1];
500 Объявляет — const float Out_P_Original = P_CurrMarker_Original + Alpha * (P_NextMarker_Original - P_CurrMarker_Original);
501 Возвращает Out_P_Original
```

<a id="sym-1316552"></a>

## FTimeStretchCurveInstance::Clamp_P_Target

Source/Runtime/Engine/Private/Animation/TimeStretchCurve.cpp, строка 504 · function

```
float FTimeStretchCurveInstance::Clamp_P_Target(float In_P_Target) const
```

AST · строки 504–507

```
506 Возвращает FMath::Clamp(In_P_Target, 0.f, P_Marker_Target.Last())
```

<a id="sym-1316553"></a>

## FTransformTrajectorySample::Lerp

Source/Runtime/Engine/Private/Animation/TrajectoryTypes.cpp, строка 12 · function

```
FTransformTrajectorySample FTransformTrajectorySample::Lerp(const FTransformTrajectorySample & Other,float Alpha) const
```

AST · строки 12–24

```
14 Вызывает check(Facing.IsNormalized())
15 Вызывает check(Other.Facing.IsNormalized())
17 Объявляет — FTransformTrajectorySample Result;
19 Записывает в Result.Facing значение FQuat::FastLerp(Facing, Other.Facing, Alpha).GetNormalized()
20 Записывает в Result.Position значение FMath::Lerp(Position, Other.Position, Alpha)
21 Записывает в Result.TimeInSeconds значение FMath::Lerp(TimeInSeconds, Other.TimeInSeconds, Alpha)
23 Возвращает Result
```

<a id="sym-1316554"></a>

## FTransformTrajectorySample::SetTransform

Source/Runtime/Engine/Private/Animation/TrajectoryTypes.cpp, строка 26 · function

```
void FTransformTrajectorySample::SetTransform(const FTransform & Transform)
```

AST · строки 26–30

```
28 Записывает в Position значение Transform.GetTranslation()
29 Записывает в Facing значение Transform.GetRotation()
```

<a id="sym-1316555"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/TrajectoryTypes.cpp, строка 32 · function

```
FArchive & operator <<(FArchive & Ar,FTransformTrajectorySample & Sample)
```

Границы Ctags · строки 32–38

```
34 Операция — Ar << Sample.Facing
35 Операция — Ar << Sample.Position
36 Операция — Ar << Sample.TimeInSeconds
37 Возвращает Ar
```

<a id="sym-1316556"></a>

## FTransformTrajectory::GetSampleAtTime

Source/Runtime/Engine/Private/Animation/TrajectoryTypes.cpp, строка 40 · function

```
FTransformTrajectorySample FTransformTrajectory::GetSampleAtTime(float Time,bool bExtrapolate) const
```

AST · строки 40–70

```
42 Объявляет — const int32 Num = Samples.Num();
43 Если (Num > 1)
45   Объявляет — const int32 LowerBoundIdx = Algo::LowerBound(Samples, Time, [](const FTransformTrajectorySample& TrajectorySample, float Value) { return Value > TrajectorySample.TimeInSeconds; });
50   Объявляет — const int32 NextIdx = FMath::Clamp(LowerBoundIdx, 1, Samples.Num() - 1);
51   Объявляет — const int32 PrevIdx = NextIdx - 1;
53   Объявляет — const float Denominator = Samples[NextIdx].TimeInSeconds - Samples[PrevIdx].TimeInSeconds;
54   Если (!FMath::IsNearlyZero(Denominator))
56     Объявляет — const float Numerator = Time - Samples[PrevIdx].TimeInSeconds;
57     Объявляет — const float LerpValue = bExtrapolate ? Numerator / Denominator : FMath::Clamp(Numerator / Denominator, 0.f, 1.f);
58     Возвращает Samples[PrevIdx].Lerp(Samples[NextIdx], LerpValue)
61   Возвращает Samples[PrevIdx]
64 Если (Num > 0)
66   Возвращает Samples[0]
69 Возвращает FTransformTrajectorySample()
```

<a id="sym-1316557"></a>

## FTransformTrajectory::GetSampleAtTime::__anon7b2fcf230102

Source/Runtime/Engine/Private/Animation/TrajectoryTypes.cpp, строка 46 · function

```
FTransformTrajectory::GetSampleAtTime::__anon7b2fcf230102(const FTransformTrajectorySample& TrajectorySample, float Value)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Возвращает Value > TrajectorySample.TimeInSeconds
```

<a id="sym-1316558"></a>

## UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory

Source/Runtime/Engine/Private/Animation/TrajectoryTypes.cpp, строка 72 · function

```
void UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(const FTransformTrajectory & Trajectory,const UWorld * World,const float DebugThickness,float HeightOffset)
```

AST · строки 72–107

```
74 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
75   Объявляет — const FVector OffsetVector = FVector::UpVector * HeightOffset;
77   Объявляет — const int32 LastIndex = Trajectory.Samples.Num() - 1;
78   Если (LastIndex >= 0)
80     Цикл — for (int32 Index = 0; ; ++Index)
82       Объявляет — const FVector Pos = Trajectory.Samples[Index].Position + OffsetVector;
84       Вызывает DrawDebugSphere(World, Pos, 1.f, 4, FColor::Black, false, -1.f, SDPG_Foreground, DebugThickness)
86       Объявляет — const FRotationMatrix R(FRotator(Trajectory.Samples[Index].Facing));
87       Объявляет — const FVector X = R.GetScaledAxis( EAxis::X );
88       Объявляет — const FVector Y = R.GetScaledAxis( EAxis::Y );
90       Объявляет — const float Scale = 12.f;
92       Объявляет — const bool IsPast = Trajectory.Samples[Index].TimeInSeconds <= 0.f;
94       Вызывает DrawDebugLine(World, Pos, Pos + X * Scale, IsPast ? FColor::Red : FColor::Blue, false, -1.f, SDPG_Foreground, DebugThickness)
95       Вызывает DrawDebugLine(World, Pos, Pos + Y * Scale, IsPast ? FColor::Orange : FColor::Turquoise, false, -1.f, SDPG_Foreground, DebugThickness)
97       Если (Index == LastIndex)
99         Выходит из ближайшего цикла или switch — break;
102       Объявляет — const FVector NextPos = Trajectory.Samples[Index + 1].Position + OffsetVector;
103       Вызывает DrawDebugLine(World, Pos, NextPos, FColor::Black, false, -1.f, SDPG_Foreground, DebugThickness)
```

<a id="sym-1316559"></a>

## UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory

Source/Runtime/Engine/Private/Animation/TrajectoryTypes.cpp, строка 111 · function

```
void UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(const FTransformTrajectory & Trajectory,FAnimInstanceProxy & AnimInstanceProxy,const float DebugThickness,float HeightOffset,int MaxHistorySamples,int MaxPredictionSamples)
```

AST · строки 111–165

```
113 Объявляет — const FVector OffsetVector = FVector::UpVector * HeightOffset;
115 Объявляет — int AvailableHistorySamplesCount = 0;
117 Если (MaxHistorySamples != -1 || MaxPredictionSamples != -1)
119   Цикл — for (int32 i = 0; i < Trajectory.Samples.Num(); ++i)
121     Если (Trajectory.Samples[i].TimeInSeconds <= 0)
123       Операция — ++AvailableHistorySamplesCount
125     Иначе
127       Выходит из ближайшего цикла или switch — break;
132 Объявляет — const int32 LastIndex = Trajectory.Samples.Num() - 1;
133 Объявляет — const int32 ZeroTimeIndex = AvailableHistorySamplesCount - 1;
134 Объявляет — const int32 StartIndex = MaxHistorySamples < 0 ? 0 : FMath::Max(AvailableHistorySamplesCount - MaxHistorySamples, 0);
135 Объявляет — const int32 EndIndex = MaxPredictionSamples < 0 ? LastIndex : FMath::Min(ZeroTimeIndex + MaxPredictionSamples, LastIndex);
137 Если (LastIndex >= 0 && StartIndex <= EndIndex)
139   Цикл — for (int32 Index = StartIndex; ; ++Index)
141     Объявляет — const FVector Pos = Trajectory.Samples[Index].Position + OffsetVector;
143     Вызывает AnimInstanceProxy.AnimDrawDebugSphere(Trajectory.Samples[Index].Position + OffsetVector, 1.f, 4, FColor::Black, false, -1.f, DebugThickness, SDPG_Foreground)
145     Объявляет — const FRotationMatrix R(FRotator(Trajectory.Samples[Index].Facing));
146     Объявляет — const FVector X = R.GetScaledAxis( EAxis::X );
147     Объявляет — const FVector Y = R.GetScaledAxis( EAxis::Y );
149     Объявляет — const float Scale = 12.f;
151     Объявляет — const bool IsPast = Trajectory.Samples[Index].TimeInSeconds <= 0.f;
153     Вызывает AnimInstanceProxy.AnimDrawDebugLine(Pos, Pos + X * Scale, IsPast ? FColor::Red : FColor::Blue, false, -1.f, DebugThickness, SDPG_Foreground)
154     Вызывает AnimInstanceProxy.AnimDrawDebugLine(Pos, Pos + Y * Scale, IsPast ? FColor::Orange : FColor::Turquoise, false, -1.f, DebugThickness, SDPG_Foreground)
156     Если (Index == EndIndex)
158       Выходит из ближайшего цикла или switch — break;
161     Объявляет — const FVector NextPos = Trajectory.Samples[Index + 1].Position + OffsetVector;
162     Вызывает AnimInstanceProxy.AnimDrawDebugLine(Pos, NextPos, FColor::Black, false, -1.f, DebugThickness, SDPG_Foreground)
```

<a id="sym-1316560"></a>

## UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory

Source/Runtime/Engine/Private/Animation/TrajectoryTypes.cpp, строка 167 · function

```
void UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(const FTransformTrajectory & Trajectory,const UObject * Owner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const float DebugThickness,float HeightOffset,bool bDisplayVelocity)
```

AST · строки 167–222

```
169 Ветка препроцессора — #if ENABLE_VISUAL_LOG
171   Объявляет — UWorld* World = nullptr;
172   Объявляет — FVisualLogEntry* CurrentEntry = nullptr;
173   Если (FVisualLogger::CheckVisualLogInputInternal(Owner, Category.GetCategoryName(), Verbosity, &World, &CurrentEntry) == false)
175     Завершает вызов без значения
178   Объявляет — const FVector OffsetVector = FVector::UpVector * HeightOffset;
180   Объявляет — const int32 LastIndex = Trajectory.Samples.Num() - 1;
181   Если (LastIndex >= 0)
183     Цикл — for (int32 Index = 0; ; ++Index)
185       Объявляет — const FVector Pos = Trajectory.Samples[Index].Position + OffsetVector;
187       Вызывает CurrentEntry->AddSphere(Pos, 1, Category.GetCategoryName(), Verbosity, FColor::Black, TEXT(""), true)
189       Объявляет — const FRotationMatrix R(FRotator(Trajectory.Samples[Index].Facing));
190       Объявляет — const FVector X = R.GetScaledAxis(EAxis::X);
191       Объявляет — const FVector Y = R.GetScaledAxis(EAxis::Y);
193       Объявляет — const float Scale = 12.f;
195       Объявляет — const bool IsPast = Trajectory.Samples[Index].TimeInSeconds <= 0.f;
197       Объявляет — FVector Velocity = FVector::ZeroVector;
198       Объявляет — FString VelocityDebugStr;
199       Если (Index > 0 && bDisplayVelocity)
201         Объявляет — float DeltaTime = Trajectory.Samples[Index].TimeInSeconds - Trajectory.Samples[Index - 1].TimeInSeconds;
202         Если (DeltaTime > 0.f)
204           Записывает в Velocity значение (Trajectory.Samples[Index].Position - Trajectory.Samples[Index - 1].Position) / DeltaTime
205           Записывает в VelocityDebugStr значение FString::Printf(TEXT("Velocity: %.3f"), Velocity.Size())
209       Вызывает CurrentEntry->AddSegment(Pos, Pos + X * Scale, Category.GetCategoryName(), Verbosity, IsPast ? FColor::Red : FColor::Blue, VelocityDebugStr, DebugThickness)
210       Вызывает CurrentEntry->AddSegment(Pos, Pos + Y * Scale, Category.GetCategoryName(), Verbosity, IsPast ? FColor::Orange : FColor::Turquoise, TEXT(""), DebugThickness)
212       Если (Index == LastIndex)
214         Выходит из ближайшего цикла или switch — break;
217       Объявляет — const FVector NextPos = Trajectory.Samples[Index + 1].Position + OffsetVector;
218       Вызывает CurrentEntry->AddSegment(Pos, NextPos, Category.GetCategoryName(), Verbosity, FColor::Black, TEXT(""), DebugThickness)
```

<a id="sym-1316561"></a>

## operator <<

Source/Runtime/Engine/Private/Animation/TrajectoryTypes.cpp, строка 226 · function

```
FArchive & operator <<(FArchive & Ar,FTransformTrajectory & Trajectory)
```

Границы Ctags · строки 226–230

```
228 Операция — Ar << Trajectory.Samples
229 Возвращает Ar
```

<a id="sym-1316562"></a>

## UVariableFrameStrippingSettings::UVariableFrameStrippingSettings

Source/Runtime/Engine/Private/Animation/VariableFrameStrippingSettings.cpp, строка 12 · function

```
UVariableFrameStrippingSettings::UVariableFrameStrippingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в UseVariableFrameStripping значение FPerPlatformBool(false)
16 Записывает в FrameStrippingRate значение 3
```

<a id="sym-1316563"></a>

## UVariableFrameStrippingSettings::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/VariableFrameStrippingSettings.cpp, строка 21 · function

```
void UVariableFrameStrippingSettings::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 21–32

```
23 Объявляет — const ITargetPlatform* TargetPlatform = KeyArgs.TargetPlatform;
24 Если (TargetPlatform != nullptr)
26   Объявляет — FName TargetPlatformName = TargetPlatform->GetTargetPlatformInfo().IniPlatformName;
27   Объявляет — bool PerPlatformUse = UseVariableFrameStripping.GetValueForPlatform(TargetPlatformName);
28   Операция — Ar << PerPlatformUse
29   Объявляет — int32 PerPlatformRate = FrameStrippingRate.GetValueForPlatform(TargetPlatformName);
30   Операция — Ar << PerPlatformRate
```

<a id="sym-1316564"></a>

## FAnimGroupInstance::TestTickRecordForLeadership

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 37 · function

```
void FAnimGroupInstance::TestTickRecordForLeadership(EAnimGroupRole::Type MembershipType)
```

AST · строки 37–105

```
39 Вызывает check(ActivePlayers.Num() > 0)
43 Объявляет — const int32 TestIndex = ActivePlayers.Num() - 1;
44 Объявляет — FAnimTickRecord& Candidate = ActivePlayers[TestIndex];
47 Если (Candidate.SourceAsset->IsA<UAnimMontage>())
50   Если (Candidate.EffectiveBlendWeight > MontageLeaderWeight)
53     Объявляет — const int32 LastIndex = TestIndex - 1;
54     Если (LastIndex >= 0)
57       Вызывает ActivePlayers.RemoveAt(LastIndex, 1)
61     Вызывает check(ActivePlayers.Num() == 1)
66     Записывает в MontageLeaderWeight значение Candidate.EffectiveBlendWeight
67     Записывает в Candidate.LeaderScore значение LEADERSCORE_MONTAGE
69   Иначе
71     Если (TestIndex != 0)
75       Вызывает ActivePlayers.RemoveAt(TestIndex, 1)
79   Вызывает ensureAlways(ActivePlayers.Num() == 1)
82 Иначе
84   Выбор ветви — switch (MembershipType)
86     Ветка EAnimGroupRole::CanBeLeader
87     Ветка EAnimGroupRole::TransitionLeader
88       Записывает в Candidate.LeaderScore значение Candidate.EffectiveBlendWeight
89       Выходит из ближайшего цикла или switch — break;
90     Ветка EAnimGroupRole::AlwaysLeader
91     Ветка EAnimGroupRole::ExclusiveAlwaysLeader
93       Записывает в Candidate.LeaderScore значение LEADERSCORE_ALWAYSLEADER
94       Выходит из ближайшего цикла или switch — break;
95     Ветка default
96     Ветка EAnimGroupRole::AlwaysFollower
97     Ветка EAnimGroupRole::TransitionFollower
101       Записывает в Candidate.LeaderScore значение LEADERSCORE_FOLLOWER_OFFSET + Candidate.EffectiveBlendWeight
102       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1316565"></a>

## FAnimGroupInstance::Finalize

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 107 · function

```
void FAnimGroupInstance::Finalize(const FAnimGroupInstance * PreviousGroup)
```

AST · строки 107–119

```
110 Если (!PreviousGroup || PreviousGroup->GroupLeaderIndex != GroupLeaderIndex || (PreviousGroup->MontageLeaderWeight > 0.f && MontageLeaderWeight == 0.f))
112   Вызывает UE_LOGF(LogAnimMarkerSync, Log, "Resetting Marker Sync Groups")
114   Цикл — for (int32 RecordIndex = GroupLeaderIndex + 1; RecordIndex < ActivePlayers.Num(); ++RecordIndex)
116     Вызывает ActivePlayers[RecordIndex].MarkerTickRecord->Reset()
```

<a id="sym-1316566"></a>

## FAnimGroupInstance::Prepare

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 121 · function

```
void FAnimGroupInstance::Prepare(const FAnimGroupInstance * PreviousGroup)
```

AST · строки 121–227

```
124 Вызывает ActivePlayers.Sort()
127 Объявляет — const TArray<FName>* MarkerNames = ActivePlayers[0].SourceAsset->GetUniqueMarkerNames();
128 Объявляет — const bool bLeaderHasMarkers = MarkerNames && !MarkerNames->IsEmpty();
130 Если (bLeaderHasMarkers)
133   Записывает в ValidMarkers значение *MarkerNames
136   Записывает в ActivePlayers[0].bCanUseMarkerSync значение true
137   Записывает в bCanUseMarkerSync значение true
140   Цикл — for (int32 ActivePlayerIndex = 0; ActivePlayerIndex < ActivePlayers.Num(); ++ActivePlayerIndex)
142     Объявляет — FAnimTickRecord& Candidate = ActivePlayers[ActivePlayerIndex];
145     Если (PreviousGroup)
147       Объявляет — bool bCandidateFound = false;
149       Перебор — for (const FAnimTickRecord& PrevRecord : PreviousGroup->ActivePlayers)
151         Если (PrevRecord.MarkerTickRecord == Candidate.MarkerTickRecord)
154           Если (PrevRecord.SourceAsset != Candidate.SourceAsset)
156             Вызывает Candidate.MarkerTickRecord->Reset()
158           Записывает в bCandidateFound значение true
159           Выходит из ближайшего цикла или switch — break;
163       Если (!bCandidateFound)
165         Вызывает Candidate.MarkerTickRecord->Reset()
170     Если (ActivePlayerIndex != 0 && ValidMarkers.Num() > 0)
173       Объявляет — const TArray<FName>* PlayerMarkerNames = Candidate.SourceAsset->GetUniqueMarkerNames();
174       Объявляет — const bool bFollowerHasMarkers = PlayerMarkerNames && !PlayerMarkerNames->IsEmpty();
176       Если (bFollowerHasMarkers)
179         Записывает в Candidate.bCanUseMarkerSync значение true
182         Цикл — for (int32 ValidMarkerIndex = ValidMarkers.Num() - 1; ValidMarkerIndex >= 0; --ValidMarkerIndex)
184           Объявляет — FName& MarkerName = ValidMarkers[ValidMarkerIndex];
186           Если (!PlayerMarkerNames->Contains(MarkerName))
188             Вызывает ValidMarkers.RemoveAtSwap(ValidMarkerIndex, EAllowShrinking::No)
196   Записывает в bCanUseMarkerSync значение ValidMarkers.Num() > 0
199   Вызывает ValidMarkers.Sort(FNameLexicalLess())
202   Если (!PreviousGroup || (ValidMarkers != PreviousGroup->ValidMarkers))
204     Цикл — for (int32 InternalActivePlayerIndex = 0; InternalActivePlayerIndex < ActivePlayers.Num(); ++InternalActivePlayerIndex)
206       Вызывает ActivePlayers[InternalActivePlayerIndex].MarkerTickRecord->Reset()
212 Если (!bLeaderHasMarkers || !bCanUseMarkerSync)
215   Записывает в bCanUseMarkerSync значение false
218   Вызывает ValidMarkers.Reset()
221   Перебор — for (FAnimTickRecord& AnimTickRecord : ActivePlayers)
223     Вызывает AnimTickRecord.MarkerTickRecord->Reset()
224     Записывает в AnimTickRecord.bCanUseMarkerSync значение false
```

<a id="sym-1316567"></a>

## FAnimTickRecord::AllocateContextDataContainer

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 229 · function

```
void FAnimTickRecord::AllocateContextDataContainer()
```

AST · строки 229–232

```
231 Записывает в ContextData значение MakeShared<TArray<TUniquePtr<const UE::Anim::IAnimNotifyEventContextDataInterface>>>()
```

<a id="sym-1316568"></a>

## FAnimTickRecord::FAnimTickRecord

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 234 · function

```
FAnimTickRecord::FAnimTickRecord(UAnimSequenceBase * InSequence,bool bInLooping,float InPlayRate,bool bInIsEvaluator,float InFinalBlendWeight,float & InCurrentTime,FMarkerTickRecord & InMarkerTickRecord)
```

AST · строки 234–243

```
236 Записывает в SourceAsset значение InSequence
237 Записывает в TimeAccumulator значение &InCurrentTime
238 Записывает в MarkerTickRecord значение &InMarkerTickRecord
239 Записывает в PlayRateMultiplier значение InPlayRate
240 Записывает в EffectiveBlendWeight значение InFinalBlendWeight
241 Записывает в bLooping значение bInLooping
242 Записывает в bIsEvaluator значение bInIsEvaluator
```

<a id="sym-1316569"></a>

## FAnimTickRecord::FAnimTickRecord

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 245 · function

```
FAnimTickRecord::FAnimTickRecord(UBlendSpace * InBlendSpace,const FVector & InBlendInput,TArray<FBlendSampleData> & InBlendSampleDataCache,FBlendFilter & InBlendFilter,bool bInLooping,float InPlayRate,bool bTeleportToTime,bool bInIsEvaluator,float InFinalBlendWeight,float & InCurrentTime,FMarkerTickRecord & InMarkerTickRecord)
```

AST · строки 245–261

```
249 Записывает в SourceAsset значение InBlendSpace
250 Записывает в BlendSpace.BlendSpacePositionX значение InBlendInput.X
251 Записывает в BlendSpace.BlendSpacePositionY значение InBlendInput.Y
252 Записывает в BlendSpace.BlendSampleDataCache значение &InBlendSampleDataCache
253 Записывает в BlendSpace.BlendFilter значение &InBlendFilter
254 Записывает в BlendSpace.bTeleportToTime значение bTeleportToTime
255 Записывает в TimeAccumulator значение &InCurrentTime
256 Записывает в MarkerTickRecord значение &InMarkerTickRecord
257 Записывает в PlayRateMultiplier значение InPlayRate
258 Записывает в EffectiveBlendWeight значение InFinalBlendWeight
259 Записывает в bLooping значение bInLooping
260 Записывает в bIsEvaluator значение bInIsEvaluator
```

<a id="sym-1316570"></a>

## FAnimTickRecord::FAnimTickRecord

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 263 · function

```
FAnimTickRecord::FAnimTickRecord(UAnimMontage * InMontage,float InCurrentPosition,float InWeight,TArray<FPassedMarker> & InMarkersPassedThisTick,FMarkerTickRecord & InMarkerTickRecord)
```

AST · строки 263–272

```
265 Записывает в SourceAsset значение InMontage
266 Записывает в Montage.CurrentPosition значение InCurrentPosition
267 Записывает в Montage.MarkersPassedThisTick значение &InMarkersPassedThisTick
268 Записывает в MarkerTickRecord значение &InMarkerTickRecord
269 Записывает в PlayRateMultiplier значение 1.f
270 Записывает в EffectiveBlendWeight значение InWeight
271 Записывает в bLooping значение false
```

<a id="sym-1316571"></a>

## FAnimTickRecord::FAnimTickRecord

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 274 · function

```
FAnimTickRecord::FAnimTickRecord(UPoseAsset * InPoseAsset,float InFinalBlendWeight)
```

AST · строки 274–278

```
276 Записывает в SourceAsset значение InPoseAsset
277 Записывает в EffectiveBlendWeight значение InFinalBlendWeight
```

<a id="sym-1316572"></a>

## FAnimTickRecord::GatherContextData

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 280 · function

```
void FAnimTickRecord::GatherContextData(const FAnimationUpdateContext & InContext)
```

AST · строки 280–297

```
282 Записывает в bActiveContext значение InContext.IsActive()
283 Если (InContext.GetSharedContext())
285   Объявляет — TArray<TUniquePtr<const UE::Anim::IAnimNotifyEventContextDataInterface>> NewContextData;
286   Вызывает InContext.GetSharedContext()->MessageStack.MakeEventContextData(NewContextData)
287   Если (NewContextData.Num())
289     Если (!ContextData.IsValid())
291       Вызывает AllocateContextDataContainer()
294     Вызывает ContextData->Append(MoveTemp(NewContextData))
```

<a id="sym-1316573"></a>

## UAnimationAsset::PostLoad

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 302 · function

```
void UAnimationAsset::PostLoad()
```

AST · строки 302–332

```
304 Вызывает LLM_SCOPE(ELLMTag::Animation)
306 Вызывает Super::PostLoad()
310 Если (Skeleton)
312   Вызывает Skeleton->ConditionalPreload()
313   Вызывает Skeleton->ConditionalPostLoad()
316 Ветка препроцессора — #if WITH_EDITORONLY_DATA
318   Если (ParentAsset)
320     Вызывает ParentAsset->ConditionalPreload()
321     Вызывает ParentAsset->ConditionalPostLoad()
325 Вызывает ValidateSkeleton()
327 Вызывает check( Skeleton==NULL || SkeletonGuid.IsValid() )
329 Ветка препроцессора — #if WITH_EDITOR
330   Вызывает UpdateParentAsset()
```

<a id="sym-1316574"></a>

## UAnimationAsset::Serialize

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 334 · function

```
void UAnimationAsset::Serialize(FArchive & Ar)
```

AST · строки 334–344

```
336 Вызывает LLM_SCOPE(ELLMTag::Animation)
338 Вызывает Super::Serialize(Ar)
340 Если (Ar.UEVer() >= VER_UE4_SKELETON_GUID_SERIALIZATION)
342   Операция — Ar << SkeletonGuid
```

<a id="sym-1316575"></a>

## UAnimationAsset::FindMetaDataByClass

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 346 · function

```
UAnimMetaData * UAnimationAsset::FindMetaDataByClass(const TSubclassOf<UAnimMetaData> MetaDataClass) const
```

AST · строки 346–363

```
348 Объявляет — UAnimMetaData* FoundMetaData = nullptr;
350 Если (UClass* TargetClass = MetaDataClass.Get())
352   Перебор — for (UAnimMetaData* MetaDataInstance : MetaData)
354     Если (MetaDataInstance && MetaDataInstance->IsA(TargetClass))
356       Записывает в FoundMetaData значение MetaDataInstance
357       Выходит из ближайшего цикла или switch — break;
362 Возвращает FoundMetaData
```

<a id="sym-1316576"></a>

## UAnimationAsset::AddMetaData

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 365 · function

```
void UAnimationAsset::AddMetaData(UAnimMetaData * MetaDataInstance)
```

Передаёт управление MetaData.Add с аргументами MetaDataInstance. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает MetaData.Add(MetaDataInstance)
```

<a id="sym-1316577"></a>

## UAnimationAsset::RemoveMetaData

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 370 · function

```
void UAnimationAsset::RemoveMetaData(UAnimMetaData * MetaDataInstance)
```

Передаёт управление MetaData.Remove с аргументами MetaDataInstance. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает MetaData.Remove(MetaDataInstance)
```

<a id="sym-1316578"></a>

## UAnimationAsset::RemoveMetaData

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 375 · function

```
void UAnimationAsset::RemoveMetaData(TArrayView<UAnimMetaData * > MetaDataInstances)
```

AST · строки 375–382

```
377 Вызывает MetaData.RemoveAll( [&](UAnimMetaData* MetaDataInstance) { return MetaDataInstances.Contains(MetaDataInstance); })
```

<a id="sym-1316579"></a>

## UAnimationAsset::RemoveMetaData::__anon4ddb0d180102

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 379 · function

```
UAnimationAsset::RemoveMetaData::__anon4ddb0d180102(UAnimMetaData* MetaDataInstance)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [&]
380 Возвращает MetaDataInstances.Contains(MetaDataInstance)
```

<a id="sym-1316580"></a>

## UAnimationAsset::SetSkeleton

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 384 · function

```
void UAnimationAsset::SetSkeleton(USkeleton * NewSkeleton)
```

AST · строки 384–398

```
386 Ветка препроцессора — #if WITH_EDITOR
387   Вызывает OnSetSkeleton(NewSkeleton)
389 Записывает в Skeleton значение NewSkeleton
390 Если (Skeleton)
392   Записывает в SkeletonGuid значение NewSkeleton->GetGuid()
394 Иначе
396   Вызывает SkeletonGuid.Invalidate()
```

<a id="sym-1316581"></a>

## UAnimationAsset::GetPreviewMesh

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 400 · function

```
USkeletalMesh * UAnimationAsset::GetPreviewMesh(bool bFindIfNotSet)
```

AST · строки 400–415

```
402 Ветка препроцессора — #if WITH_EDITORONLY_DATA
403   Объявляет — USkeletalMesh* PreviewMesh = PreviewSkeletalMesh.LoadSynchronous();
405   Если (PreviewMesh && (PreviewMesh->GetSkeleton() == nullptr || !PreviewMesh->GetSkeleton()->IsCompatibleForEditor(Skeleton)))
407     Записывает в PreviewMesh значение nullptr
408     Вызывает SetPreviewMesh(nullptr)
411   Возвращает PreviewMesh
412   Ветка препроцессора — #else
413     Возвращает nullptr
```

<a id="sym-1316582"></a>

## UAnimationAsset::GetPreviewMesh

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 417 · function

```
USkeletalMesh * UAnimationAsset::GetPreviewMesh() const
```

AST · строки 417–428

```
419 Ветка препроцессора — #if WITH_EDITORONLY_DATA
420   Если (!PreviewSkeletalMesh.IsValid())
422     Вызывает PreviewSkeletalMesh.LoadSynchronous()
424   Возвращает PreviewSkeletalMesh.Get()
425   Ветка препроцессора — #else
426     Возвращает nullptr
```

<a id="sym-1316583"></a>

## UAnimationAsset::SetPreviewMesh

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 430 · function

```
void UAnimationAsset::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty)
```

AST · строки 430–439

```
432 Ветка препроцессора — #if WITH_EDITORONLY_DATA
433   Если (bMarkAsDirty)
435     Вызывает Modify()
437   Записывает в PreviewSkeletalMesh значение PreviewMesh
```

<a id="sym-1316584"></a>

## UAnimationAsset::RemapTracksToNewSkeleton

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 442 · function

```
void UAnimationAsset::RemapTracksToNewSkeleton(USkeleton * NewSkeleton,bool bConvertSpaces)
```

Передаёт управление SetSkeleton с аргументами NewSkeleton. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает SetSkeleton(NewSkeleton)
```

<a id="sym-1316585"></a>

## UAnimationAsset::ReplaceSkeleton

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 447 · function

```
bool UAnimationAsset::ReplaceSkeleton(USkeleton * NewSkeleton,bool bConvertSpaces)
```

AST · строки 447–514

```
450 Если (NewSkeleton && (NewSkeleton != Skeleton || NewSkeleton->GetGuid() != SkeletonGuid))
452   Вызывает OnSetSkeleton(NewSkeleton)
455   Объявляет — TArray<UAnimationAsset*> AnimAssetsToReplace;
458   Вызывает AnimAssetsToReplace.Add(this)
461   Вызывает GetAllAnimationSequencesReferred(AnimAssetsToReplace)
463   Объявляет — TArray<UAnimSequence*> Sequences;
466   Перебор — for (UAnimationAsset* AnimAsset : AnimAssetsToReplace)
469     Вызывает AnimAsset->ConditionalPreload()
470     Вызывает AnimAsset->ConditionalPostLoad()
472     Если (AnimAsset->GetSkeleton() != GetSkeleton())
474       Вызывает UE_LOGF(LogAnimation, Warning, "AnimationAsset referencing asset using different skeleton. This will generate undeterministic builds and may cause additional warnings from undeterministic ordering of skeleton conforming. Please Fix the Asset : AnimationAsset: [%ls] (Skeleton: [%ls]) - ReferencedAsset : [%ls] (Skeleton: [%ls]) (Conforming Skeleton from [%ls] to [%ls]", *GetPathName(), *GetSkeleton()->GetPathName(), *AnimAsset->GetPathName(), *AnimAsset->GetSkeleton()->GetPathName(), *AnimAsset->GetSkeleton()->GetPathName(), *NewSkeleton->GetPathName())
485     Если (UAnimSequence* Sequence = Cast<UAnimSequence>(AnimAsset))
487       Вызывает Sequences.Add(Sequence)
489     Иначе
493       Вызывает AnimAsset->RemapTracksToNewSkeleton(NewSkeleton, bConvertSpaces)
497   Вызывает UE::Anim::FAnimSequenceCompilingManager::Get().FinishCompilation(Sequences)
498   Перебор — for (UAnimSequence* Sequence : Sequences)
500     Вызывает Sequence->GetController().OpenBracket(LOCTEXT("ReplaceSkeleton_Bracket", "Replacing USkeleton"))
501     Вызывает Sequence->RemapTracksToNewSkeleton(NewSkeleton, bConvertSpaces)
505   Перебор — for (UAnimSequence* Sequence : Sequences)
507     Вызывает Sequence->GetController().CloseBracket()
510   Возвращает true
513 Возвращает false
```

<a id="sym-1316586"></a>

## UAnimationAsset::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 516 · function

```
bool UAnimationAsset::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationSequences,bool bRecursive)
```

AST · строки 516–531

```
530 Возвращает (AnimationSequences.Num() > 0)
```

<a id="sym-1316587"></a>

## UAnimationAsset::HandleAnimReferenceCollection

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 533 · function

```
void UAnimationAsset::HandleAnimReferenceCollection(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive)
```

AST · строки 533–541

```
535 Вызывает AnimationAssets.AddUnique(this)
536 Если (bRecursive)
539   Вызывает GetAllAnimationSequencesReferred(AnimationAssets)
```

<a id="sym-1316588"></a>

## UAnimationAsset::ReplaceReferredAnimations

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 543 · function

```
void UAnimationAsset::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

AST · строки 543–569

```
547 Если (ParentAsset)
550   Записывает в ParentAsset значение nullptr
551   Записывает в AssetMappingTable значение nullptr
```

<a id="sym-1316589"></a>

## UAnimationAsset::UpdateParentAsset

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 571 · function

```
void UAnimationAsset::UpdateParentAsset()
```

AST · строки 571–594

```
573 Вызывает ValidateParentAsset()
575 Если (ParentAsset)
577   Объявляет — TArray<UAnimationAsset*> AnimAssetsReferencedDirectly;
578   Если (ParentAsset->GetAllAnimationSequencesReferred(AnimAssetsReferencedDirectly, false))
580     Вызывает AssetMappingTable->RefreshAssetList(AnimAssetsReferencedDirectly)
583 Иначе
586   Записывает в ParentAsset значение nullptr
587   Записывает в AssetMappingTable значение nullptr
590 Если (ParentAsset)
592   Вызывает RefreshParentAssetData()
```

<a id="sym-1316590"></a>

## UAnimationAsset::ValidateParentAsset

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 596 · function

```
void UAnimationAsset::ValidateParentAsset()
```

AST · строки 596–615

```
598 Если (ParentAsset)
600   Если (ParentAsset->GetSkeleton() != GetSkeleton())
603     Вызывает UE_LOGF(LogAnimation, Warning, "%ls: ParentAsset %ls linked to different skeleton. Removing the reference.", *GetName(), *GetNameSafe(ParentAsset))
604     Записывает в ParentAsset значение nullptr
605     Вызывает Modify()
607   Иначе
607     Если (ParentAsset->StaticClass() != StaticClass())
610       Вызывает UE_LOGF(LogAnimation, Warning, "%ls: ParentAsset %ls class type doesn't match. Removing the reference.", *GetName(), *GetNameSafe(ParentAsset))
611       Записывает в ParentAsset значение nullptr
612       Вызывает Modify()
```

<a id="sym-1316591"></a>

## UAnimationAsset::RefreshParentAssetData

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 617 · function

```
void UAnimationAsset::RefreshParentAssetData()
```

AST · строки 617–624

```
620 Вызывает ParentAsset->ChildrenAssets.AddUnique(this)
621 Записывает в MetaData значение ParentAsset->MetaData
622 Записывает в PreviewPoseAsset значение ParentAsset->PreviewPoseAsset
623 Записывает в PreviewSkeletalMesh значение ParentAsset->PreviewSkeletalMesh
```

<a id="sym-1316592"></a>

## UAnimationAsset::SetParentAsset

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 626 · function

```
void UAnimationAsset::SetParentAsset(UAnimationAsset * InParentAsset)
```

AST · строки 626–653

```
629 Если (InParentAsset && InParentAsset->HasParentAsset() == false && InParentAsset->StaticClass() == StaticClass() && InParentAsset->GetSkeleton() == GetSkeleton())
632   Записывает в ParentAsset значение InParentAsset
636   Если (AssetMappingTable == nullptr)
638     Записывает в AssetMappingTable значение NewObject<UAssetMappingTable>(this)
640   Иначе
642     Вызывает AssetMappingTable->Clear()
645   Вызывает UpdateParentAsset()
647 Иначе
650   Записывает в ParentAsset значение nullptr
651   Записывает в AssetMappingTable значение nullptr
```

<a id="sym-1316593"></a>

## UAnimationAsset::RemapAsset

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 655 · function

```
bool UAnimationAsset::RemapAsset(UAnimationAsset * SourceAsset,UAnimationAsset * TargetAsset)
```

AST · строки 655–667

```
657 Если (AssetMappingTable)
659   Если (AssetMappingTable->RemapAsset(SourceAsset, TargetAsset))
661     Вызывает RefreshParentAssetData()
662     Возвращает true
666 Возвращает false
```

<a id="sym-1316594"></a>

## UAnimationAsset::ValidateSkeleton

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 670 · function

```
void UAnimationAsset::ValidateSkeleton()
```

AST · строки 670–682

```
672 Если (Skeleton && Skeleton->GetGuid() != SkeletonGuid)
674   Ветка препроцессора — #if WITH_EDITOR
676     Вызывает ReplaceSkeleton(Skeleton)
677     Вызывает UE_LOGF(LogAnimation, Verbose, "Needed to reset skeleton. Resave this asset to speed up load time: %ls", *GetPathNameSafe(this))
678     Ветка препроцессора — #else
679       Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton GUID is out-of-date, this should have been updated during cook. %ls", *GetPathNameSafe(this))
```

<a id="sym-1316595"></a>

## UAnimationAsset::AddAssetUserData

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 684 · function

```
void UAnimationAsset::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 684–695

```
686 Если (InUserData != NULL)
688   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass(InUserData->GetClass());
689   Если (ExistingData != NULL)
691     Вызывает AssetUserData.Remove(ExistingData)
693   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-1316596"></a>

## UAnimationAsset::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 697 · function

```
UAssetUserData * UAnimationAsset::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 697–708

```
699 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
701   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
702   Если (Datum != NULL && Datum->IsA(InUserDataClass))
704     Возвращает Datum
707 Возвращает NULL
```

<a id="sym-1316597"></a>

## UAnimationAsset::RemoveUserDataOfClass

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 710 · function

```
void UAnimationAsset::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 710–721

```
712 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
714   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
715   Если (Datum != NULL && Datum->IsA(InUserDataClass))
717     Вызывает AssetUserData.RemoveAt(DataIdx)
718     Завершает вызов без значения
```

<a id="sym-1316598"></a>

## UAnimationAsset::GetAssetUserDataArray

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 723 · function

```
const TArray<UAssetUserData * > * UAnimationAsset::GetAssetUserDataArray() const
```

AST · строки 723–726

```
725 Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-1316599"></a>

## UAnimationAsset::PostEditChangeProperty

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 729 · function

```
void UAnimationAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 729–740

```
731 Перебор — for (UAssetUserData* Datum : AssetUserData)
733   Если (Datum != nullptr)
735     Вызывает Datum->PostEditChangeOwner(PropertyChangedEvent)
739 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1316600"></a>

## UAnimationAsset::GetAssetRegistryTags

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 742 · function

```
void UAnimationAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 742–755

```
744 Вызывает Super::GetAssetRegistryTags(Context)
746 Перебор — for (const UAssetUserData* UserData : AssetUserData)
748   Если (UserData)
750     Вызывает UserData->GetAssetRegistryTags(Context)
754 Вызывает Context.AddTag( FAssetRegistryTag("HasParentAsset", HasParentAsset() ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Hidden) )
```

<a id="sym-1316601"></a>

## UAnimationAsset::IsDataValid

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 757 · function

```
EDataValidationResult UAnimationAsset::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 757–775

```
759 Объявляет — EDataValidationResult Result = UObject::IsDataValid(Context);
760 Перебор — for (const UAssetUserData* Datum : AssetUserData)
762   Если (Datum != nullptr && Datum->IsDataValid(Context) == EDataValidationResult::Invalid)
764     Записывает в Result значение EDataValidationResult::Invalid
767 Перебор — for (const UAnimMetaData* Datum : MetaData)
769   Если (Datum != nullptr)
771     Записывает в Result значение CombineDataValidationResults(Result, Datum->IsDataValid(Context))
774 Возвращает Result
```

<a id="sym-1316602"></a>

## FBlendSampleData::NormalizeDataWeight

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 783 · function

```
void FBlendSampleData::NormalizeDataWeight(TArray<FBlendSampleData> & SampleDataList)
```

AST · строки 783–850

```
785 Объявляет — float TotalSum = 0.f;
787 Вызывает check(SampleDataList.Num() > 0)
788 Объявляет — const int32 NumBones = SampleDataList[0].PerBoneBlendData.Num();
790 Объявляет — FMemMark Mark(FMemStack::Get());
791 Объявляет — TArray<float, TMemStackAllocator<>> PerBoneTotalSums;
792 Вызывает PerBoneTotalSums.AddZeroed(NumBones)
794 Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
796   Вызывает checkf(SampleDataList[PoseIndex].PerBoneBlendData.Num() == NumBones, TEXT("Attempted to normalise a blend sample list, but the samples have differing numbers of bones."))
798   Обновляет TotalSum операцией += с SampleDataList[PoseIndex].TotalWeight
800   Если (SampleDataList[PoseIndex].PerBoneBlendData.Num() > 0)
803     Цикл — for (int32 BoneIndex = 0; BoneIndex<NumBones; BoneIndex++)
805       Обновляет PerBoneTotalSums[BoneIndex] операцией += с SampleDataList[PoseIndex].PerBoneBlendData[BoneIndex]
811 Если (TotalSum > ZERO_ANIMWEIGHT_THRESH)
813   Если (FMath::Abs<float>(TotalSum - 1.f) > ZERO_ANIMWEIGHT_THRESH)
815     Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
817       Обновляет SampleDataList[PoseIndex].TotalWeight операцией /= с TotalSum
821 Иначе
823   Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
825     Записывает в SampleDataList[PoseIndex].TotalWeight значение 1.0f / SampleDataList.Num()
830 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
832   Если (PerBoneTotalSums[BoneIndex] > ZERO_ANIMWEIGHT_THRESH)
834     Если (FMath::Abs<float>(PerBoneTotalSums[BoneIndex] - 1.f) > ZERO_ANIMWEIGHT_THRESH)
836       Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
838         Обновляет SampleDataList[PoseIndex].PerBoneBlendData[BoneIndex] операцией /= с PerBoneTotalSums[BoneIndex]
842   Иначе
844     Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
846       Записывает в SampleDataList[PoseIndex].PerBoneBlendData[BoneIndex] значение 1.0f / SampleDataList.Num()
```

<a id="sym-1316603"></a>

## FBlendSampleData::NormalizeDataWeight

Source/Runtime/Engine/Private/AnimationAsset.cpp, строка 852 · function

```
void FBlendSampleData::NormalizeDataWeight(const TArrayView<FBlendSampleData * > & SampleDataList)
```

AST · строки 852–919

```
854 Объявляет — float TotalSum = 0.f;
856 Вызывает check(SampleDataList.Num() > 0)
857 Объявляет — const int32 NumBones = SampleDataList[0]->PerBoneBlendData.Num();
859 Объявляет — FMemMark Mark(FMemStack::Get());
860 Объявляет — TArray<float, TMemStackAllocator<>> PerBoneTotalSums;
861 Вызывает PerBoneTotalSums.AddZeroed(NumBones)
863 Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
865   Вызывает checkf(SampleDataList[PoseIndex]->PerBoneBlendData.Num() == NumBones, TEXT("Attempted to normalise a blend sample list, but the samples have differing numbers of bones."))
867   Обновляет TotalSum операцией += с SampleDataList[PoseIndex]->TotalWeight
869   Если (SampleDataList[PoseIndex]->PerBoneBlendData.Num() > 0)
872     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
874       Обновляет PerBoneTotalSums[BoneIndex] операцией += с SampleDataList[PoseIndex]->PerBoneBlendData[BoneIndex]
880 Если (TotalSum > ZERO_ANIMWEIGHT_THRESH)
882   Если (FMath::Abs<float>(TotalSum - 1.f) > ZERO_ANIMWEIGHT_THRESH)
884     Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
886       Обновляет SampleDataList[PoseIndex]->TotalWeight операцией /= с TotalSum
890 Иначе
892   Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
894     Записывает в SampleDataList[PoseIndex]->TotalWeight значение 1.0f / SampleDataList.Num()
899 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
901   Если (PerBoneTotalSums[BoneIndex] > ZERO_ANIMWEIGHT_THRESH)
903     Если (FMath::Abs<float>(PerBoneTotalSums[BoneIndex] - 1.f) > ZERO_ANIMWEIGHT_THRESH)
905       Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
907         Обновляет SampleDataList[PoseIndex]->PerBoneBlendData[BoneIndex] операцией /= с PerBoneTotalSums[BoneIndex]
911   Иначе
913     Цикл — for (int32 PoseIndex = 0; PoseIndex < SampleDataList.Num(); PoseIndex++)
915       Записывает в SampleDataList[PoseIndex]->PerBoneBlendData[BoneIndex] значение 1.0f / SampleDataList.Num()
```

<a id="sym-1316604"></a>

## LLM_DEFINE_TAG

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 11 · prototype

```
LLM_DEFINE_TAG(AssetCompilation,NAME_None,NAME_None,GET_STATFNAME (STAT_AssetCompilationLLM),GET_STATFNAME (STAT_AssetCompilationSummaryLLM))
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1316605"></a>

## __anona66d36f50102

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 51 · function

```
__anona66d36f50102()
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — []
52 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
```

<a id="sym-1316606"></a>

## AssetCompilingManagerImpl::EnsureInitializedCVars

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 88 · function

```
void AssetCompilingManagerImpl::EnsureInitializedCVars()
```

AST · строки 88–104

```
90 Ветка препроцессора — #if WITH_EDITOR
91   Объявляет — static bool bIsInitialized = false;
93   Если (!bIsInitialized)
95     Записывает в bIsInitialized значение true
97     Вызывает AsyncCompilationHelpers::EnsureInitializedCVars( TEXT("asset"), CVarAsyncCompilationStandard.AsyncCompilation, CVarAsyncCompilationStandard.AsyncCompilationMaxConcurrency )
```

<a id="sym-1316607"></a>

## AssetCompilingManagerImpl::FAssetCompilingManagerMemoryQueue::Reserve

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 111 · function

```
void AssetCompilingManagerImpl::FAssetCompilingManagerMemoryQueue::Reserve(uint64 Memory,IRequestOwner & Owner,TUniqueFunction<void ()> && OnComplete)
```

AST · строки 111–114

```
113 Вызывает LaunchTaskInThreadPool(Memory,TEXT("FAssetCompilingManagerMemoryQueue"), Owner, FAssetCompilingManager::Get().GetThreadPool(), MoveTemp(OnComplete))
```

<a id="sym-1316608"></a>

## FMemoryBoundQueuedThreadPoolWrapper::__anona66d36f50202

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 131 · function

```
FMemoryBoundQueuedThreadPoolWrapper::__anona66d36f50202(EQueuedWorkPriority InPriority)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — []
131 Возвращает InPriority
```

<a id="sym-1316609"></a>

## FMemoryBoundQueuedThreadPoolWrapper::__anona66d36f50302

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 133 · function

```
FMemoryBoundQueuedThreadPoolWrapper::__anona66d36f50302()
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Возвращает GetMemoryAvailableForAssetCompilation()
```

<a id="sym-1316610"></a>

## FMemoryBoundQueuedThreadPoolWrapper::FMemoryBoundQueuedThreadPoolWrapper

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 131 · function

```
FMemoryBoundQueuedThreadPoolWrapper::FMemoryBoundQueuedThreadPoolWrapper(FQueuedThreadPool * InWrappedQueuedThreadPool,TFunction<int32 ()> InMaxForegroundConcurrency,TFunction<int32 ()> InMaxBackgroundConcurrency,TFunction<EQueuedWorkPriority (EQueuedWorkPriority)> InPriorityMapper=[](EQueuedWorkPriority InPriority){})
```

AST · строки 131–137

```
132 Инициализирует — : FQueuedThreadPoolWrapper(InWrappedQueuedThreadPool, -1, InPriorityMapper) , MemoryInfo([this]() { return GetMemoryAvailableForAssetCompilation(); }) , MaxForegroundConcurrency(InMaxForegroundConcurrency) , MaxBackgroundConcurrency(InMaxBackgroundConcurrency)
136 Пустое тело функции.
```

<a id="sym-1316611"></a>

## FMemoryBoundQueuedThreadPoolWrapper::GetEstimatedMemory

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 140 · function

```
int64 FMemoryBoundQueuedThreadPoolWrapper::GetEstimatedMemory() const
```

Возвращает результат TotalEstimatedMemory.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает TotalEstimatedMemory.load(std::memory_order_relaxed)
```

<a id="sym-1316612"></a>

## FMemoryBoundQueuedThreadPoolWrapper::GetHardMemoryLimit

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 145 · function

```
int64 FMemoryBoundQueuedThreadPoolWrapper::GetHardMemoryLimit()
```

AST · строки 145–148

```
147 Возвращает (int64)CVarAsyncAssetCompilationMaxMemoryUsage.GetValueOnAnyThread() * 1024ll * 1024ll * 1024ll
```

<a id="sym-1316613"></a>

## FMemoryBoundQueuedThreadPoolWrapper::IsMemoryConstrained

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 149 · function

```
bool FMemoryBoundQueuedThreadPoolWrapper::IsMemoryConstrained()
```

AST · строки 149–152

```
151 Возвращает GetHardMemoryLimit() != 0
```

<a id="sym-1316614"></a>

## FMemoryBoundQueuedThreadPoolWrapper::GetDefaultMemoryPerAsset

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 154 · function

```
int64 FMemoryBoundQueuedThreadPoolWrapper::GetDefaultMemoryPerAsset() const
```

AST · строки 154–157

```
156 Возвращает FMath::Max(0ll, (int64)CVarAsyncAssetCompilationMemoryPerCore.GetValueOnAnyThread(false) * 1024ll * 1024ll * 1024ll)
```

<a id="sym-1316615"></a>

## FMemoryBoundQueuedThreadPoolWrapper::GetMemoryAvailableForAssetCompilation

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 159 · function

```
int64 FMemoryBoundQueuedThreadPoolWrapper::GetMemoryAvailableForAssetCompilation() const
```

AST · строки 159–208

```
161 Объявляет — const FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
165 Вызывает UE_LOGF(LogAsyncCompilation, Verbose, "GetMemoryAvailableForAssetCompilation UsedPhysical = %.3f MB (Peak %.3f MB) UsedVirtual = %.3f MB (Peak %.3f MB) AvailPhysical = %.3f MB AvailVirtual = %.3f MB ", MemoryStats.UsedPhysical/(1024*1024.f), MemoryStats.PeakUsedPhysical/(1024*1024.f), MemoryStats.UsedVirtual/(1024*1024.f), MemoryStats.PeakUsedVirtual/(1024*1024.f), MemoryStats.AvailablePhysical/(1024*1024.f), MemoryStats.AvailableVirtual/(1024*1024.f))
176 Объявляет — const int64 SystemAvailableMemory = (int64)FMath::Min3(MemoryStats.AvailablePhysical, MemoryStats.AvailableVirtual, (uint64)INT64_MAX);
178 Объявляет — const int64 HardMemoryLimit = GetHardMemoryLimit();
179 Объявляет — const int64 LeaveMemoryHeadRoom = 64 * 1024 * 1024;
182 Если (HardMemoryLimit == 0)
183   Возвращает FMath::Max(0, SystemAvailableMemory - LeaveMemoryHeadRoom)
186 Объявляет — const int64 MemoryAvailableAgainstHardLimit = FMath::Max(0, HardMemoryLimit - TotalEstimatedMemory);
188 Если (SystemAvailableMemory < MemoryAvailableAgainstHardLimit)
190   Объявляет — int64 CurrentDefecit = MemoryAvailableAgainstHardLimit - SystemAvailableMemory;
192   Если (CurrentDefecit > LargestDefecit)
194     Записывает в LargestDefecit значение CurrentDefecit
195     Вызывает UE_LOGF(LogAsyncCompilation, VeryVerbose, "Memory available for asset compilation less than exptected: (Hard Limit %.3f MB - SystemAvailableMemory %.3f MB) < MemoryAvailableAgainstHardLimit = %.3f MB", HardMemoryLimit / (1024.f * 1024.f), SystemAvailableMemory / (1024.f * 1024.f), MemoryAvailableAgainstHardLimit / (1024.f * 1024.f))
202 Объявляет — const int64 MemoryAvailableForAssetCompilation = FMath::Min( FMath::Max(0, MemoryAvailableAgainstHardLimit - LeaveMemoryHeadRoom), FMath::Max(0, SystemAvailableMemory - LeaveMemoryHeadRoom) );
207 Возвращает MemoryAvailableForAssetCompilation
```

<a id="sym-1316616"></a>

## FMemoryBoundQueuedThreadPoolWrapper::GetRequiredMemory

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 210 · function

```
int64 FMemoryBoundQueuedThreadPoolWrapper::GetRequiredMemory(const IQueuedWork * InWork) const
```

AST · строки 210–221

```
212 Объявляет — int64 RequiredMemory = InWork->GetRequiredMemory();
215 Если (RequiredMemory == -1)
217   Записывает в RequiredMemory значение GetDefaultMemoryPerAsset()
220 Возвращает RequiredMemory
```

<a id="sym-1316617"></a>

## FMemoryBoundQueuedThreadPoolWrapper::MemorySharingInfo::MemorySharingInfo

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 230 · function

```
FMemoryBoundQueuedThreadPoolWrapper::MemorySharingInfo::MemorySharingInfo(TFunction<int64 ()> InGetAvailableMemory)
```

AST · строки 230–239

```
231 Инициализирует — : GetAvailableMemory(InGetAvailableMemory)
233 Записывает в MemoryInMiBToBorrowFromSCW значение GConfig->GetIntOrDefault(TEXT("AssetCompilation"), TEXT("MemoryToBorrowFromSCW"), 2000, GEngineIni)
234 Записывает в IsMemorySharingEnabled значение GConfig->GetBoolOrDefault(TEXT("AssetCompilation"), TEXT("SCWMemorySharingEnabled"), false, GEngineIni)
236 Объявляет — const FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
237 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
238 Вызывает UE_LOGF(LogAsyncCompilation, Display, "MemorySharingInfo: UsedMemory=%lldMiB, MaxMemoryAvailable=%lldMiB", MemoryStats.UsedVirtual / 1024ull / 1024ull, MemoryConstants.TotalVirtual / 1024ull / 1024ull)
```

<a id="sym-1316618"></a>

## FMemoryBoundQueuedThreadPoolWrapper::MemorySharingInfo::LogMemoryInfo

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 241 · function

```
void FMemoryBoundQueuedThreadPoolWrapper::MemorySharingInfo::LogMemoryInfo() const
```

AST · строки 241–246

```
243 Объявляет — const FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
244 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
245 Вызывает UE_LOGF(LogAsyncCompilation, Display, "MemorySharingInfo: UsedMemory=%lldMiB, MaxMemoryAvailable=%lldMiB Currently Available=%lldMiB", MemoryStats.UsedVirtual / 1024 / 1024, MemoryConstants.TotalVirtual / 1024 / 1024, GetAvailableMemory() / 1024 / 1024)
```

<a id="sym-1316619"></a>

## FMemoryBoundQueuedThreadPoolWrapper::MemorySharingInfo::IsSCWMemoryWithinLimit

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 248 · function

```
bool FMemoryBoundQueuedThreadPoolWrapper::MemorySharingInfo::IsSCWMemoryWithinLimit() const
```

AST · строки 248–254

```
250 Объявляет — FShaderCompileMemoryUsage SCWMemoryUsage = GShaderCompilingManager->GetExternalMemoryUsage();
251 Объявляет — FShaderCompilerMemoryLimits SCWMemoryLimits = GetShaderCompilerCurrentMemoryLimits();
253 Возвращает SCWMemoryUsage.VirtualMemory <= static_cast<uint64>(SCWMemoryLimits.CurrentLimit * 1024ull * 1024ull)
```

<a id="sym-1316620"></a>

## FMemoryBoundQueuedThreadPoolWrapper::FMemoryBoundScheduledWork::FMemoryBoundScheduledWork

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 260 · function

```
FMemoryBoundQueuedThreadPoolWrapper::FMemoryBoundScheduledWork::FMemoryBoundScheduledWork(MemorySharingInfo & InMemoryInfo)
```

AST · строки 260–264

```
261 Инициализирует — : MemoryInfo(InMemoryInfo)
263 Вызывает FQueuedThreadPoolWrapper::FScheduledWork()
```

<a id="sym-1316621"></a>

## FMemoryBoundQueuedThreadPoolWrapper::FMemoryBoundScheduledWork::DoThreadedWork

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 270 · function

```
void FMemoryBoundQueuedThreadPoolWrapper::FMemoryBoundScheduledWork::DoThreadedWork()
```

AST · строки 270–326

```
272 Если (MemoryInfo.IsMemorySharingEnabled && FMemoryBoundQueuedThreadPoolWrapper::IsMemoryConstrained())
274   Объявляет — auto WaitForSCWMemory = [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(FMemoryBoundScheduledWork::WaitForSCWMemory); const float MaxWaitTimeSeconds = 2.0f; const float PerIterationWaitTimeSeconds = 0.2f; const int WaitIterations = static_cast<int>(MaxWaitTimeSeconds / PerIterationWaitTimeSeconds ); TRACE_COUNTER_INCREMENT(AsyncDelayedTask); TRACE_COUNTER_INCREMENT(AsyncDelayedTaskActive); int Counter = 0; for (Counter = 0; Counter < WaitIterations; Counter++) { if (MemoryInfo.IsSCWMemoryWithinLimit()) break; FPlatformProcess::Sleep(PerIterationWaitTimeSeconds); } if (Counter > 0) { UE_LOGF(LogAsyncCompilation, Display, "Waited for SCW memory: %d iterations for a total of %f seconds", Counter, Counter * PerIterationWaitTimeSeconds); if (Counter == WaitIterations) { UE_LOGF(LogAsyncCompilation, Display, "Waited for the maximum allowed time for SCW to reduce memory usage, proceeding with work anyway"); } } TRACE_COUNTER_DECREMENT(AsyncDelayedTaskActive); };
310   Если (RequiredMemory > FMemoryBoundQueuedThreadPoolWrapper::GetHardMemoryLimit())
312     Вызывает SetShaderCompilerAssetMemoryLoanInMiB(MemoryInfo.MemoryInMiBToBorrowFromSCW)
313     Вызывает WaitForSCWMemory()
314     Вызывает FQueuedThreadPoolWrapper::FScheduledWork::DoThreadedWork()
315     Вызывает SetShaderCompilerAssetMemoryLoanInMiB(0)
317   Иначе
319     Вызывает FQueuedThreadPoolWrapper::FScheduledWork::DoThreadedWork()
322 Иначе
324   Вызывает FQueuedThreadPoolWrapper::FScheduledWork::DoThreadedWork()
```

<a id="sym-1316622"></a>

## FMemoryBoundQueuedThreadPoolWrapper::FMemoryBoundScheduledWork::DoThreadedWork::__anona66d36f50402

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 275 · function

```
FMemoryBoundQueuedThreadPoolWrapper::FMemoryBoundScheduledWork::DoThreadedWork::__anona66d36f50402()
```

Лямбда AST · строки 275–308

```
274 Захват лямбды — [this]
276 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMemoryBoundScheduledWork::WaitForSCWMemory)
278 Объявляет — const float MaxWaitTimeSeconds = 2.0f;
279 Объявляет — const float PerIterationWaitTimeSeconds = 0.2f;
280 Объявляет — const int WaitIterations = static_cast<int>(MaxWaitTimeSeconds / PerIterationWaitTimeSeconds );
282 Вызывает TRACE_COUNTER_INCREMENT(AsyncDelayedTask)
283 Вызывает TRACE_COUNTER_INCREMENT(AsyncDelayedTaskActive)
285 Объявляет — int Counter = 0;
286 Цикл — for (Counter = 0; Counter < WaitIterations; Counter++)
288   Если (MemoryInfo.IsSCWMemoryWithinLimit())
289     Выходит из ближайшего цикла или switch — break;
291   Вызывает FPlatformProcess::Sleep(PerIterationWaitTimeSeconds)
294 Если (Counter > 0)
296   Вызывает UE_LOGF(LogAsyncCompilation, Display, "Waited for SCW memory: %d iterations for a total of %f seconds", Counter, Counter * PerIterationWaitTimeSeconds)
301   Если (Counter == WaitIterations)
303     Вызывает UE_LOGF(LogAsyncCompilation, Display, "Waited for the maximum allowed time for SCW to reduce memory usage, proceeding with work anyway")
307 Вызывает TRACE_COUNTER_DECREMENT(AsyncDelayedTaskActive)
```

<a id="sym-1316623"></a>

## FMemoryBoundQueuedThreadPoolWrapper::AllocateScheduledWork

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 329 · function

```
FScheduledWork * FMemoryBoundQueuedThreadPoolWrapper::AllocateScheduledWork()
```

AST · строки 329–332

```
331 Возвращает new FMemoryBoundScheduledWork(MemoryInfo)
```

<a id="sym-1316624"></a>

## FMemoryBoundQueuedThreadPoolWrapper::UpdateCounters

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 334 · function

```
void FMemoryBoundQueuedThreadPoolWrapper::UpdateCounters()
```

AST · строки 334–339

```
336 Вызывает TRACE_COUNTER_SET(AsyncCompilationAvailableMemory, GetMemoryAvailableForAssetCompilation())
337 Вызывает TRACE_COUNTER_SET(AsyncCompilationTotalEstimatedMemory, TotalEstimatedMemory)
338 Вызывает TRACE_COUNTER_SET(AsyncCompilationConcurrency, GetCurrentConcurrency())
```

<a id="sym-1316625"></a>

## FMemoryBoundQueuedThreadPoolWrapper::OnScheduled

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 341 · function

```
void FMemoryBoundQueuedThreadPoolWrapper::OnScheduled(const IQueuedWork * InWork)
```

AST · строки 341–363

```
343 Объявляет — FMemoryBoundScheduledWork* Work = (FMemoryBoundScheduledWork*)InWork;
344 Записывает в Work->RequiredMemory значение GetRequiredMemory(InWork)
345 Обновляет TotalEstimatedMemory операцией += с Work->RequiredMemory
347 Объявляет — const TCHAR * DebugName = Work->GetDebugName();
348 Если ( DebugName == nullptr )
350   Записывает в DebugName значение TEXT("No DebugName")
353 Записывает в Work->TraceRegionId значение TRACE_BEGIN_REGION_WITH_ID(*FString::Printf(TEXT("%s (%.3f MiB)"), DebugName, Work->RequiredMemory/(1024*1024.f)), TEXT("AsyncCompilation"))
355 Вызывает UE_LOGF(LogAsyncCompilation, Verbose, "OnScheduled [%ls] Work->RequiredMemory = %.3f MB TotalEstimatedMemory = %.3f MB (TraceId %lld)", DebugName, Work->RequiredMemory/(1024.f*1024.f), TotalEstimatedMemory/(1024.f*1024.f), Work->TraceRegionId )
362 Вызывает UpdateCounters()
```

<a id="sym-1316626"></a>

## FMemoryBoundQueuedThreadPoolWrapper::OnUnscheduled

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 365 · function

```
void FMemoryBoundQueuedThreadPoolWrapper::OnUnscheduled(const IQueuedWork * InWork)
```

AST · строки 365–384

```
367 Объявляет — FMemoryBoundScheduledWork* Work = (FMemoryBoundScheduledWork*)InWork;
368 Обновляет TotalEstimatedMemory операцией -= с Work->RequiredMemory
369 Вызывает check(TotalEstimatedMemory >= 0)
371 Если (Work->TraceRegionId)
373   Вызывает TRACE_END_REGION_WITH_ID(Work->TraceRegionId)
377 Вызывает UE_LOGF(LogAsyncCompilation, Verbose, "OnUnscheduled Work->RequiredMemory = %.3f MB TotalEstimatedMemory = %.3f MB (TraceId %lld)", Work->RequiredMemory/(1024.f*1024.f), TotalEstimatedMemory/(1024.f*1024.f), Work->TraceRegionId )
383 Вызывает UpdateCounters()
```

<a id="sym-1316627"></a>

## FMemoryBoundQueuedThreadPoolWrapper::GetAdjustedMaxConcurrency

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 386 · function

```
int32 FMemoryBoundQueuedThreadPoolWrapper::GetAdjustedMaxConcurrency(EQueuedWorkPriority Priority) const
```

AST · строки 386–399

```
391 Если (Priority <= EQueuedWorkPriority::Highest)
393   Возвращает MaxBackgroundConcurrency() + MaxForegroundConcurrency()
395 Иначе
397   Возвращает MaxBackgroundConcurrency()
```

<a id="sym-1316628"></a>

## FMemoryBoundQueuedThreadPoolWrapper::GetMaxConcurrency

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 401 · function

```
int32 FMemoryBoundQueuedThreadPoolWrapper::GetMaxConcurrency() const
```

AST · строки 401–494

```
403 Объявляет — int64 NewRequiredMemory = 0;
406 Объявляет — EQueuedWorkPriority Priority;
407 Объявляет — IQueuedWork* NextWork = QueuedWork.Peek(&Priority);
408 Если (NextWork)
410   Обновляет NewRequiredMemory операцией += с GetRequiredMemory(NextWork)
413 Объявляет — int32 DynamicMaxConcurrency = GetAdjustedMaxConcurrency(Priority);
414 Объявляет — int32 Concurrency = FQueuedThreadPoolWrapper::GetCurrentConcurrency();
416 Объявляет — int64 AvailableAssetCompilationMemory = GetMemoryAvailableForAssetCompilation();
426 Если ( NewRequiredMemory > 0 && NewRequiredMemory >= AvailableAssetCompilationMemory )
428   Если ( Concurrency == 0 )
432     Объявляет — const TCHAR* DebugName = nullptr;
433     Если (NextWork)
435       Записывает в DebugName значение NextWork->GetDebugName()
437     Если (DebugName == nullptr)
439       Записывает в DebugName значение TEXT("No DebugName")
442     Объявляет — const bool bHasMemoryEstimate = NextWork && NextWork->GetRequiredMemory() >= 0;
443     Если (bHasMemoryEstimate)
445       Объявляет — const int64 HardMemoryLimit = GetHardMemoryLimit();
446       Если (NewRequiredMemory > HardMemoryLimit && HardMemoryLimit > 0)
450         Вызывает UE_LOGFMT_NSLOC(LogAsyncCompilation, Warning, "AsyncAssetCompilation", "HardMemoryLimitExceeded", "BEWARE: AssetCompile memory estimate is greater than the hard memory limit, but we're running it [{TaskName}] anyway! " "RequiredMemory = {TotalEstimatedMemory} MiB + {RequiredMemory} MiB, AvailableAssetCompilationMemory = {AvailableAssetCompilationMemory} MiB, HardMemoryLimit = {HardMemoryLimit} MiB", ("TaskName", DebugName), ("RequiredMemory", FString::SanitizeFloat(NewRequiredMemory / (1024.f * 1024.f), 3)), ("TotalEstimatedMemory", FString::SanitizeFloat(TotalEstimatedMemory / (1024.f * 1024.f), 3)), ("AvailableAssetCompilationMemory", FString::SanitizeFloat(AvailableAssetCompilationMemory / (1024.f * 1024.f), 3)), ("HardMemoryLimit", FString::SanitizeFloat(HardMemoryLimit / (1024.f * 1024.f), 3)) )
460       Иначе
462         Вызывает UE_LOGFMT_NSLOC(LogAsyncCompilation, Display, "AsyncAssetCompilation", "MemoryLimitExceeded", "BEWARE: AssetCompile memory estimate is greater than available, but we're running it [{TaskName}] anyway! " "RequiredMemory = {TotalEstimatedMemory} MiB + {RequiredMemory} MiB, MemoryLimit = {AvailableAssetCompilationMemory} MiB ", ("TaskName", DebugName), ("RequiredMemory", FString::SanitizeFloat(NewRequiredMemory / (1024.f * 1024.f), 3)), ("TotalEstimatedMemory", FString::SanitizeFloat(TotalEstimatedMemory / (1024.f * 1024.f), 3)), ("AvailableAssetCompilationMemory", FString::SanitizeFloat(AvailableAssetCompilationMemory / (1024.f * 1024.f), 3)) )
475     Записывает в DynamicMaxConcurrency значение 1
478   Иначе
480     Вызывает UE_LOGF(LogAsyncCompilation, Verbose, "CONCURRENCY LIMITED to %d/%d; RequiredMemory = %.3f MB + %.3f MB AvailableAssetCompilationMemory = %.3f MB ", Concurrency,DynamicMaxConcurrency, NewRequiredMemory/(1024*1024.f), TotalEstimatedMemory/(1024*1024.f), AvailableAssetCompilationMemory/(1024*1024.f))
486     Записывает в DynamicMaxConcurrency значение Concurrency
491 Вызывает TRACE_COUNTER_SET(AsyncCompilationMaxConcurrency, DynamicMaxConcurrency)
493 Возвращает DynamicMaxConcurrency
```

<a id="sym-1316629"></a>

## FMemoryBoundQueuedThreadPoolWrapper::AddQueuedWork

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 496 · function

```
void FMemoryBoundQueuedThreadPoolWrapper::AddQueuedWork(IQueuedWork * InQueuedWork,EQueuedWorkPriority InPriority)
```

AST · строки 496–519

```
500 Объявляет — int64 RequiredMemory = InQueuedWork->GetRequiredMemory();
501 Объявляет — const TCHAR * DebugName = InQueuedWork->GetDebugName();
503 Если ( DebugName == nullptr )
505   Записывает в DebugName значение TEXT("No DebugName")
508 Если ( RequiredMemory <= 0 )
511   Вызывает UE_LOGF(LogAsyncCompilation, Display, "AddQueuedWork [%ls] did not supply a RequiredMemory estimate. This is a bug, all asset types should provide an estimate. When no estimate is provided asset compilation is slowed as the queue has to operate very conservatively.",DebugName)
513 Иначе
515   Вызывает UE_LOGF(LogAsyncCompilation, Verbose, "AddQueuedWork [%ls] RequiredMemory = %lld",DebugName,RequiredMemory)
518 Вызывает FQueuedThreadPoolWrapper::AddQueuedWork(InQueuedWork,InPriority)
```

<a id="sym-1316630"></a>

## FAssetCompilingManager::GetRegisteredManagers

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 533 · function

```
TArrayView<IAssetCompilingManager * const> FAssetCompilingManager::GetRegisteredManagers() const
```

AST · строки 533–536

```
535 Возвращает TArrayView<IAssetCompilingManager* const>(AssetCompilingManagers)
```

<a id="sym-1316631"></a>

## FAssetCompilingManager::FAssetCompilingManager

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 538 · function

```
FAssetCompilingManager::FAssetCompilingManager()
```

AST · строки 538–559

```
540 Ветка препроцессора — #if WITH_EDITOR
541   Вызывает AssetCompilingManagerImpl::EnsureInitializedCVars()
543   Вызывает RegisterManager(&FStaticMeshCompilingManager::Get())
544   Вызывает RegisterManager(&FSkinnedAssetCompilingManager::Get())
545   Вызывает RegisterManager(&FTextureCompilingManager::Get())
546   Вызывает RegisterManager(&FActorDeferredScriptManager::Get())
547   Вызывает RegisterManager(&FSoundWaveCompilingManager::Get())
548   Вызывает RegisterManager(&UE::Anim::FAnimSequenceCompilingManager::Get())
549   Вызывает RegisterManager(&FAnimBankCompilingManager::Get())
550   Вызывает RegisterManager(&FAnimSequenceTransformProviderCompilingManager::Get())
555   Вызывает GetThreadPool()
557   Вызывает IModularFeatures::Get().RegisterModularFeature(UE::DerivedData::IBuildSchedulerMemoryQueue::FeatureName, &AssetCompilingManagerImpl::GMemoryQueue)
```

<a id="sym-1316632"></a>

## FAssetCompilingManager::~FAssetCompilingManager

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 561 · function

```
FAssetCompilingManager::~FAssetCompilingManager()
```

AST · строки 561–566

```
563 Ветка препроцессора — #if WITH_EDITOR
564   Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::DerivedData::IBuildSchedulerMemoryQueue::FeatureName, &AssetCompilingManagerImpl::GMemoryQueue)
```

<a id="sym-1316633"></a>

## FAssetCompilingManager::GetThreadPool

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 570 · function

```
FQueuedThreadPool * FAssetCompilingManager::GetThreadPool() const
```

AST · строки 570–603

```
572 Ветка препроцессора — #if WITH_EDITOR
573   Объявляет — static FQueuedThreadPoolWrapper* GAssetThreadPool = nullptr;
574   Если (GAssetThreadPool == nullptr && GLargeThreadPool != nullptr)
581     Объявляет — auto MaxBackgroundConcurrency = []() { return FMath::Max(1, GLargeThreadPool->GetNumThreads() / 2); };
584     Объявляет — auto MaxForegroundConcurrency = []() { return FMath::Max(0, GNumForegroundWorkers); };
589     Записывает в GAssetThreadPool значение new FMemoryBoundQueuedThreadPoolWrapper(GLargeThreadPool, MaxForegroundConcurrency, MaxBackgroundConcurrency, [](EQueuedWorkPriority Priority) { return Priority <= EQueuedWorkPriority::Highest ? Priority : EQueuedWorkPriority::Low; })
591     Вызывает AsyncCompilationHelpers::BindThreadPoolToCVar( GAssetThreadPool, CVarAsyncCompilationStandard.AsyncCompilation, CVarAsyncCompilationStandard.AsyncCompilationResume, CVarAsyncCompilationStandard.AsyncCompilationMaxConcurrency )
599   Возвращает GAssetThreadPool
600   Ветка препроцессора — #else
601     Возвращает GThreadPool
```

<a id="sym-1316634"></a>

## FAssetCompilingManager::GetThreadPool::__anona66d36f50502

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 581 · function

```
FAssetCompilingManager::GetThreadPool::__anona66d36f50502()
```

Лямбда AST · строки 581–581

```
581 Захват лямбды — []
581 Возвращает FMath::Max(1, GLargeThreadPool->GetNumThreads() / 2)
```

<a id="sym-1316635"></a>

## FAssetCompilingManager::GetThreadPool::__anona66d36f50602

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 584 · function

```
FAssetCompilingManager::GetThreadPool::__anona66d36f50602()
```

Лямбда AST · строки 584–584

```
584 Захват лямбды — []
584 Возвращает FMath::Max(0, GNumForegroundWorkers)
```

<a id="sym-1316636"></a>

## FAssetCompilingManager::GetThreadPool::__anona66d36f50702

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 589 · function

```
FAssetCompilingManager::GetThreadPool::__anona66d36f50702(EQueuedWorkPriority Priority)
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — []
589 Возвращает Priority <= EQueuedWorkPriority::Highest ? Priority : EQueuedWorkPriority::Low
```

<a id="sym-1316637"></a>

## FAssetCompilingManager::RegisterManager

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 608 · function

```
bool FAssetCompilingManager::RegisterManager(IAssetCompilingManager * InAssetCompilingManager)
```

AST · строки 608–643

```
610 Если (AssetCompilingManagers.Contains(InAssetCompilingManager))
612   Возвращает false
615 Вызывает AssetCompilingManagers.Add(InAssetCompilingManager)
616 Вызывает AssetCompilingManagersWithValidDependencies.Add(InAssetCompilingManager)
618 Объявляет — auto GetVertexDependencies = [this](IAssetCompilingManager* CurrentManager) { TArray<IAssetCompilingManager*> Connections; for (FName DependentTypeName : CurrentManager->GetDependentTypeNames()) { IAssetCompilingManager** DependentManager = Algo::FindBy(AssetCompilingManagersWithValidDependencies, DependentTypeName, [](const IAssetCompilingManager* Manager) { return Manager->GetAssetTypeName(); }); if (DependentManager) { Connections.Add(*DependentManager); } } return Connections; };
636 Если (!Algo::TopologicalSort(AssetCompilingManagers, GetVertexDependencies))
638   Вызывает AssetCompilingManagersWithValidDependencies.Remove(InAssetCompilingManager)
639   Вызывает UE_LOGF(LogAsyncCompilation, Error, "AssetCompilingManager %ls introduced a circular dependency, it's dependencies will be ignored", *InAssetCompilingManager->GetAssetTypeName().ToString())
642 Возвращает true
```

<a id="sym-1316638"></a>

## FAssetCompilingManager::RegisterManager::__anona66d36f50802

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 620 · function

```
FAssetCompilingManager::RegisterManager::__anona66d36f50802(IAssetCompilingManager* CurrentManager)
```

Лямбда AST · строки 620–634

```
619 Захват лямбды — [this]
621 Объявляет — TArray<IAssetCompilingManager*> Connections;
622 Перебор — for (FName DependentTypeName : CurrentManager->GetDependentTypeNames())
624   Объявляет — IAssetCompilingManager** DependentManager = Algo::FindBy(AssetCompilingManagersWithValidDependencies, DependentTypeName, [](const IAssetCompilingManager* Manager) { return Manager->GetAssetTypeName(); });
627   Если (DependentManager)
629     Вызывает Connections.Add(*DependentManager)
633 Возвращает Connections
```

<a id="sym-1316639"></a>

## FAssetCompilingManager::RegisterManager::__anona66d36f50802::__anona66d36f50902

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 625 · function

```
FAssetCompilingManager::RegisterManager::__anona66d36f50802::__anona66d36f50902(const IAssetCompilingManager* Manager)
```

Лямбда AST · строки 625–625

```
625 Захват лямбды — []
625 Возвращает Manager->GetAssetTypeName()
```

<a id="sym-1316640"></a>

## FAssetCompilingManager::UnregisterManager

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 645 · function

```
bool FAssetCompilingManager::UnregisterManager(IAssetCompilingManager * InAssetCompilingManager)
```

AST · строки 645–655

```
647 Если (!AssetCompilingManagers.Contains(InAssetCompilingManager))
649   Возвращает false
652 Вызывает AssetCompilingManagers.Remove(InAssetCompilingManager)
653 Вызывает AssetCompilingManagersWithValidDependencies.Remove(InAssetCompilingManager)
654 Возвращает true
```

<a id="sym-1316641"></a>

## FAssetCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 660 · function

```
int32 FAssetCompilingManager::GetNumRemainingAssets() const
```

AST · строки 660–669

```
662 Объявляет — int32 RemainingAssets = 0;
663 Перебор — for (IAssetCompilingManager* AssetCompilingManager : AssetCompilingManagers)
665   Обновляет RemainingAssets операцией += с AssetCompilingManager->GetNumRemainingAssets()
668 Возвращает RemainingAssets
```

<a id="sym-1316642"></a>

## FAssetCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 674 · function

```
void FAssetCompilingManager::FinishAllCompilation()
```

AST · строки 674–683

```
676 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAssetCompilingManager::FinishAllCompilation")
677 Перебор — for (IAssetCompilingManager* AssetCompilingManager : AssetCompilingManagers)
679   Вызывает AssetCompilingManager->FinishAllCompilation()
682 Вызывает UpdateNumRemainingAssets()
```

<a id="sym-1316643"></a>

## FAssetCompilingManager::FinishCompilationForObjects

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 688 · function

```
void FAssetCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

AST · строки 688–724

```
690 Ветка препроцессора — #if WITH_EDITOR
691   Если (InObjects.Num())
693     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetCompilingManager::FinishCompilationForObjects)
695     Перебор — for (IAssetCompilingManager* AssetCompilingManager : AssetCompilingManagers)
697       Вызывает AssetCompilingManager->FinishCompilationForObjects(InObjects)
700     Объявляет — bool bAreObjectsStillCompiling = false;
701     Перебор — for (const UObject* Object : InObjects)
703       Если (const IInterface_AsyncCompilation* AsyncCompilationInterface = Cast<IInterface_AsyncCompilation>(Object))
705         Если (AsyncCompilationInterface->IsCompiling())
707           Записывает в bAreObjectsStillCompiling значение true
709           Вызывает ensureMsgf(false, TEXT("A finish compilation has been requested on %s but it is still being compiled, this might indicate a missing implementation of IAssetCompilingManager::FinishCompilationForObjects"), *Object->GetFullName())
713           Выходит из ближайшего цикла или switch — break;
718     Если (bAreObjectsStillCompiling)
720       Вызывает FinishAllCompilation()
```

<a id="sym-1316644"></a>

## FAssetCompilingManager::MarkCompilationAsCanceled

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 729 · function

```
void FAssetCompilingManager::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

AST · строки 729–742

```
731 Ветка препроцессора — #if WITH_EDITOR
732   Если (InObjects.Num())
734     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetCompilingManager::MarkCompilationAsCanceled)
736     Перебор — for (IAssetCompilingManager* AssetCompilingManager : AssetCompilingManagers)
738       Вызывает AssetCompilingManager->MarkCompilationAsCanceled(InObjects)
```

<a id="sym-1316645"></a>

## FAssetCompilingManager::Shutdown

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 747 · function

```
void FAssetCompilingManager::Shutdown()
```

AST · строки 747–760

```
749 Перебор — for (IAssetCompilingManager* AssetCompilingManager : AssetCompilingManagers)
751   Вызывает AssetCompilingManager->Shutdown()
754 Ветка препроцессора — #if WITH_EDITOR
755   Если (FParse::Param(FCommandLine::Get(), TEXT("DumpAsyncStallsOnExit")))
757     Вызывает AsyncCompilationHelpers::DumpStallStacks()
```

<a id="sym-1316646"></a>

## FAssetCompilingManager::Get

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 762 · function

```
FAssetCompilingManager & FAssetCompilingManager::Get()
```

Границы Ctags · строки 762–766

```
764 Объявляет — static FAssetCompilingManager Singleton;
765 Возвращает Singleton
```

<a id="sym-1316647"></a>

## FAssetCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 768 · function

```
void FAssetCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 768–779

```
771 Объявляет — FObjectCacheContextScope ObjectCacheScope;
773 Перебор — for (IAssetCompilingManager* AssetCompilingManager : AssetCompilingManagers)
775   Вызывает AssetCompilingManager->ProcessAsyncTasks(bLimitExecutionTime)
778 Вызывает UpdateNumRemainingAssets()
```

<a id="sym-1316648"></a>

## FAssetCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 781 · function

```
void FAssetCompilingManager::ProcessAsyncTasks(const AssetCompilation::FProcessAsyncTaskParams & Params)
```

AST · строки 781–792

```
784 Объявляет — FObjectCacheContextScope ObjectCacheScope;
786 Перебор — for (IAssetCompilingManager* AssetCompilingManager : AssetCompilingManagers)
788   Вызывает AssetCompilingManager->ProcessAsyncTasks(Params)
791 Вызывает UpdateNumRemainingAssets()
```

<a id="sym-1316649"></a>

## FAssetCompilingManager::UpdateNumRemainingAssets

Source/Runtime/Engine/Private/AssetCompilingManager.cpp, строка 794 · function

```
void FAssetCompilingManager::UpdateNumRemainingAssets()
```

AST · строки 794–822

```
796 Объявляет — const int32 NumRemainingAssets = GetNumRemainingAssets();
797 Если (LastNumRemainingAssets > 0 && NumRemainingAssets == 0)
802   Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().Broadcast({})
804 Записывает в LastNumRemainingAssets значение NumRemainingAssets
806 Ветка препроцессора — #if WITH_EDITOR
810   Если (NumRemainingAssets > 0)
812     Если (!ResponsiveModeHandle.IsValid() && FSlateApplication::IsInitialized())
814       Записывает в ResponsiveModeHandle значение FSlateThrottleManager::Get().EnterResponsiveMode()
817   Иначе
817     Если (ResponsiveModeHandle.IsValid())
819       Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(ResponsiveModeHandle)
```

<a id="sym-1316650"></a>

## LLM_DEFINE_TAG

Source/Runtime/Engine/Private/AssetManager.cpp, строка 58 · prototype

```
LLM_DEFINE_TAG(AssetManager)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1316651"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/AssetManager.cpp, строка 60 · prototype

```
DEFINE_LOG_CATEGORY(LogAssetManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1316652"></a>

## FPrimaryAssetLoadState::GetBundleNamesOffset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 81 · function

```
SIZE_T FPrimaryAssetLoadState::GetBundleNamesOffset()
```

AST · строки 81–84

```
83 Возвращает Align(sizeof(TSharedPtr<FStreamableHandle>), alignof(FName))
```

<a id="sym-1316653"></a>

## FPrimaryAssetLoadState::GetDownloadParamsOffset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 86 · function

```
SIZE_T FPrimaryAssetLoadState::GetDownloadParamsOffset(uint16 InNumBundles)
```

AST · строки 86–89

```
88 Возвращает Align(GetBundleNamesOffset() + sizeof(FName) * InNumBundles, alignof(FAssetManagerDownloadParams))
```

<a id="sym-1316654"></a>

## FPrimaryAssetLoadState::ReallocStorage

Source/Runtime/Engine/Private/AssetManager.cpp, строка 91 · function

```
void FPrimaryAssetLoadState::ReallocStorage(uint16 InNumBundles,bool bInWithDownloadParams)
```

AST · строки 91–100

```
93 Вызывает FMemory::Free(Storage)
95 Объявляет — const SIZE_T StorageSize = bInWithDownloadParams ? (GetDownloadParamsOffset(InNumBundles) + sizeof(FAssetManagerDownloadParams)) : (GetBundleNamesOffset() + sizeof(FName) * InNumBundles);
99 Записывает в Storage значение reinterpret_cast<uint8*>(FMemory::Malloc(StorageSize))
```

<a id="sym-1316655"></a>

## FPrimaryAssetLoadState::NeedsRealloc

Source/Runtime/Engine/Private/AssetManager.cpp, строка 102 · function

```
bool FPrimaryAssetLoadState::NeedsRealloc(uint16 InNumBundles,bool bInWithDownloadParams) const
```

AST · строки 102–105

```
104 Возвращает !Storage || InNumBundles != NumBundleNames || bInWithDownloadParams != bWithDownloadParams
```

<a id="sym-1316656"></a>

## FPrimaryAssetLoadState::DestroyStoredItems

Source/Runtime/Engine/Private/AssetManager.cpp, строка 107 · function

```
void FPrimaryAssetLoadState::DestroyStoredItems()
```

AST · строки 107–116

```
109 Вызывает check(Storage)
110 Вызывает DestructItem(GetHandleInternal())
111 Вызывает DestructItems(GetBundleNamesInternal(), NumBundleNames)
112 Если (FAssetManagerDownloadParams* DownloadParams = GetDownloadParamsInternal())
114   Вызывает DestructItem(DownloadParams)
```

<a id="sym-1316657"></a>

## FPrimaryAssetLoadState::GetHandleInternal

Source/Runtime/Engine/Private/AssetManager.cpp, строка 119 · function

```
TSharedPtr<FStreamableHandle> * FPrimaryAssetLoadState::GetHandleInternal()
```

AST · строки 119–123

```
121 Вызывает check(Storage)
122 Возвращает UE_LAUNDER(reinterpret_cast<TSharedPtr<FStreamableHandle>*>(Storage))
```

<a id="sym-1316658"></a>

## FPrimaryAssetLoadState::GetHandleInternal

Source/Runtime/Engine/Private/AssetManager.cpp, строка 125 · function

```
const TSharedPtr<FStreamableHandle> * FPrimaryAssetLoadState::GetHandleInternal() const
```

AST · строки 125–128

```
127 Возвращает const_cast<FPrimaryAssetLoadState*>(this)->GetHandleInternal()
```

<a id="sym-1316659"></a>

## FPrimaryAssetLoadState::GetBundleNamesInternal

Source/Runtime/Engine/Private/AssetManager.cpp, строка 131 · function

```
FName * FPrimaryAssetLoadState::GetBundleNamesInternal()
```

AST · строки 131–135

```
133 Вызывает check(Storage)
134 Возвращает UE_LAUNDER(reinterpret_cast<FName*>(Storage + GetBundleNamesOffset()))
```

<a id="sym-1316660"></a>

## FPrimaryAssetLoadState::GetBundleNamesInternal

Source/Runtime/Engine/Private/AssetManager.cpp, строка 137 · function

```
const FName * FPrimaryAssetLoadState::GetBundleNamesInternal() const
```

AST · строки 137–140

```
139 Возвращает const_cast<FPrimaryAssetLoadState*>(this)->GetBundleNamesInternal()
```

<a id="sym-1316661"></a>

## FPrimaryAssetLoadState::GetDownloadParamsInternal

Source/Runtime/Engine/Private/AssetManager.cpp, строка 143 · function

```
FAssetManagerDownloadParams * FPrimaryAssetLoadState::GetDownloadParamsInternal()
```

AST · строки 143–152

```
145 Если (bWithDownloadParams)
147   Вызывает check(Storage)
148   Возвращает UE_LAUNDER(reinterpret_cast<FAssetManagerDownloadParams*>(Storage + GetDownloadParamsOffset(NumBundleNames)))
151 Возвращает nullptr
```

<a id="sym-1316662"></a>

## FPrimaryAssetLoadState::GetDownloadParamsInternal

Source/Runtime/Engine/Private/AssetManager.cpp, строка 154 · function

```
const FAssetManagerDownloadParams * FPrimaryAssetLoadState::GetDownloadParamsInternal() const
```

AST · строки 154–157

```
156 Возвращает const_cast<FPrimaryAssetLoadState*>(this)->GetDownloadParamsInternal()
```

<a id="sym-1316663"></a>

## FPrimaryAssetLoadState::FPrimaryAssetLoadState

Source/Runtime/Engine/Private/AssetManager.cpp, строка 162 · prototype

```
FPrimaryAssetLoadState::FPrimaryAssetLoadState()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1316664"></a>

## FPrimaryAssetLoadState::FPrimaryAssetLoadState

Source/Runtime/Engine/Private/AssetManager.cpp, строка 163 · prototype

```
FPrimaryAssetLoadState::FPrimaryAssetLoadState(const FPrimaryAssetLoadState &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1316665"></a>

## FPrimaryAssetLoadState::FPrimaryAssetLoadState

Source/Runtime/Engine/Private/AssetManager.cpp, строка 165 · function

```
FPrimaryAssetLoadState::FPrimaryAssetLoadState(FPrimaryAssetLoadState && Other)
```

AST · строки 165–173

```
166 Инициализирует — : Storage(Other.Storage) , NumBundleNames(Other.NumBundleNames) , bWithDownloadParams(Other.bWithDownloadParams)
170 Записывает в Other.Storage значение nullptr
171 Записывает в Other.NumBundleNames значение 0
172 Записывает в Other.bWithDownloadParams значение false
```

<a id="sym-1316666"></a>

## FPrimaryAssetLoadState::operator =

Source/Runtime/Engine/Private/AssetManager.cpp, строка 175 · prototype

```
FPrimaryAssetLoadState & FPrimaryAssetLoadState::operator =(const FPrimaryAssetLoadState &)
```

Явное объявление · строки 175–175

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1316667"></a>

## FPrimaryAssetLoadState::operator =

Source/Runtime/Engine/Private/AssetManager.cpp, строка 177 · function

```
FPrimaryAssetLoadState & FPrimaryAssetLoadState::operator =(FPrimaryAssetLoadState && Other)
```

Границы Ctags · строки 177–194

```
179 Если (Storage)
181   Вызывает DestroyStoredItems()
182   Вызывает FMemory::Free(Storage)
185 Записывает в Storage значение Other.Storage
186 Записывает в NumBundleNames значение Other.NumBundleNames
187 Записывает в bWithDownloadParams значение Other.bWithDownloadParams
189 Записывает в Other.Storage значение nullptr
190 Записывает в Other.NumBundleNames значение 0
191 Записывает в Other.bWithDownloadParams значение false
193 Возвращает *this
```

<a id="sym-1316668"></a>

## FPrimaryAssetLoadState::~FPrimaryAssetLoadState

Source/Runtime/Engine/Private/AssetManager.cpp, строка 196 · function

```
FPrimaryAssetLoadState::~FPrimaryAssetLoadState()
```

AST · строки 196–204

```
198 Если (Storage)
200   Вызывает DestroyStoredItems()
201   Вызывает FMemory::Free(Storage)
202   Записывает в Storage значение nullptr
```

<a id="sym-1316669"></a>

## FPrimaryAssetLoadState::IsSame

Source/Runtime/Engine/Private/AssetManager.cpp, строка 206 · function

```
bool FPrimaryAssetLoadState::IsSame(TConstArrayView<FName> InBundleNames,const TOptional<FAssetManagerDownloadParams> & InDownloadParams) const
```

AST · строки 206–220

```
208 Если (NumBundleNames == InBundleNames.Num() && bWithDownloadParams == InDownloadParams.IsSet())
211   Если (bWithDownloadParams && *GetDownloadParamsInternal() != InDownloadParams)
213     Возвращает false
216   Возвращает Algo::Compare(InBundleNames, GetBundleNames())
219 Возвращает false
```

<a id="sym-1316670"></a>

## FPrimaryAssetLoadState::SetState

Source/Runtime/Engine/Private/AssetManager.cpp, строка 222 · function

```
void FPrimaryAssetLoadState::SetState(TSharedPtr<FStreamableHandle> InHandle,TConstArrayView<FName> InBundleNames,TOptional<FAssetManagerDownloadParams> InDownloadParams)
```

AST · строки 222–256

```
224 Объявляет — const uint16 InNumBundleNames = IntCastChecked<uint16>(InBundleNames.Num());
226 Если (NeedsRealloc(InNumBundleNames, InDownloadParams.IsSet()))
228   Если (Storage)
230     Вызывает DestroyStoredItems()
232   Вызывает ReallocStorage(InNumBundleNames, InDownloadParams.IsSet())
233   Записывает в NumBundleNames значение InNumBundleNames
234   Записывает в bWithDownloadParams значение InDownloadParams.IsSet()
236   Операция — new(Storage) TSharedPtr<FStreamableHandle>(MoveTemp(InHandle))
238   Вызывает ConstructItems<FName>(GetBundleNamesInternal(), InBundleNames.GetData(), InNumBundleNames)
240   Если (InDownloadParams)
242     Операция — new(GetDownloadParamsInternal()) FAssetManagerDownloadParams(MoveTemp(*InDownloadParams))
245 Иначе
247   Записывает в *GetHandleInternal() значение MoveTemp(InHandle)
249   Вызывает CopyAssignItems(GetBundleNamesInternal(), InBundleNames.GetData(), InNumBundleNames)
251   Если (InDownloadParams)
253     Записывает в *GetDownloadParamsInternal() значение MoveTemp(*InDownloadParams)
```

<a id="sym-1316671"></a>

## FPrimaryAssetLoadState::MoveStateFrom

Source/Runtime/Engine/Private/AssetManager.cpp, строка 258 · function

```
void FPrimaryAssetLoadState::MoveStateFrom(TSharedPtr<FStreamableHandle> InHandle,FPrimaryAssetLoadState && InOther)
```

AST · строки 258–265

```
260 Записывает в *this значение MoveTemp(InOther)
261 Если (Storage)
263   Записывает в *GetHandleInternal() значение MoveTemp(InHandle)
```

<a id="sym-1316672"></a>

## FPrimaryAssetLoadState::GetHandle

Source/Runtime/Engine/Private/AssetManager.cpp, строка 267 · function

```
const TSharedPtr<FStreamableHandle> & FPrimaryAssetLoadState::GetHandle() const
```

Границы Ctags · строки 267–274

```
269 Если (Storage)
271   Возвращает *GetHandleInternal()
273 Возвращает InvalidHandle
```

<a id="sym-1316673"></a>

## FPrimaryAssetLoadState::GetBundleNames

Source/Runtime/Engine/Private/AssetManager.cpp, строка 276 · function

```
TConstArrayView<FName> FPrimaryAssetLoadState::GetBundleNames() const
```

AST · строки 276–283

```
278 Если (Storage)
280   Возвращает MakeArrayView(GetBundleNamesInternal(), NumBundleNames)
282 Возвращает {}
```

<a id="sym-1316674"></a>

## FPrimaryAssetLoadState::IsValid

Source/Runtime/Engine/Private/AssetManager.cpp, строка 286 · function

```
bool FPrimaryAssetLoadState::IsValid() const
```

AST · строки 286–290

```
288 Объявляет — const TSharedPtr<FStreamableHandle>& Handle = GetHandle();
289 Возвращает Handle.IsValid() && Handle->IsActive()
```

<a id="sym-1316675"></a>

## FPrimaryAssetLoadState::Reset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 293 · function

```
void FPrimaryAssetLoadState::Reset(bool bCancelHandle)
```

AST · строки 293–314

```
295 Объявляет — const TSharedPtr<FStreamableHandle>& Handle = GetHandle();
296 Если (Handle.IsValid())
298   Если (Handle->IsActive() && bCancelHandle)
301     Вызывает Handle->CancelHandle()
305 Если (Storage)
307   Вызывает DestroyStoredItems()
308   Вызывает FMemory::Free(Storage)
309   Записывает в Storage значение nullptr
312 Записывает в NumBundleNames значение 0
313 Записывает в bWithDownloadParams значение false
```

<a id="sym-1316676"></a>

## FPrimaryAssetLoadState::IsSame

Source/Runtime/Engine/Private/AssetManager.cpp, строка 333 · function

```
bool FPrimaryAssetLoadState::IsSame(TConstArrayView<FName> InBundleNames,const TOptional<FAssetManagerDownloadParams> & InDownloadParams) const
```

AST · строки 333–336

```
335 Возвращает Algo::Compare(InBundleNames, BundleNames) && (InDownloadParams == DownloadParams)
```

<a id="sym-1316677"></a>

## FPrimaryAssetLoadState::SetState

Source/Runtime/Engine/Private/AssetManager.cpp, строка 338 · function

```
void FPrimaryAssetLoadState::SetState(TSharedPtr<FStreamableHandle> InHandle,TConstArrayView<FName> InBundleNames,TOptional<FAssetManagerDownloadParams> InDownloadParams)
```

AST · строки 338–343

```
340 Записывает в Handle значение MoveTemp(InHandle)
341 Записывает в BundleNames значение InBundleNames
342 Записывает в DownloadParams значение MoveTemp(InDownloadParams)
```

<a id="sym-1316678"></a>

## FPrimaryAssetLoadState::MoveStateFrom

Source/Runtime/Engine/Private/AssetManager.cpp, строка 345 · function

```
void FPrimaryAssetLoadState::MoveStateFrom(TSharedPtr<FStreamableHandle> InHandle,FPrimaryAssetLoadState && InOther)
```

AST · строки 345–350

```
347 Записывает в Handle значение MoveTemp(InHandle)
348 Записывает в BundleNames значение MoveTemp(InOther.BundleNames)
349 Записывает в DownloadParams значение MoveTemp(InOther.DownloadParams)
```

<a id="sym-1316679"></a>

## FPrimaryAssetLoadState::GetHandle

Source/Runtime/Engine/Private/AssetManager.cpp, строка 352 · function

```
const TSharedPtr<FStreamableHandle> & FPrimaryAssetLoadState::GetHandle() const
```

Границы Ctags · строки 352–352

```
352 Возвращает Handle
```

<a id="sym-1316680"></a>

## FPrimaryAssetLoadState::GetBundleNames

Source/Runtime/Engine/Private/AssetManager.cpp, строка 354 · function

```
const TArray<FName> & FPrimaryAssetLoadState::GetBundleNames() const
```

Границы Ctags · строки 354–354

```
354 Возвращает BundleNames
```

<a id="sym-1316681"></a>

## FPrimaryAssetLoadState::IsValid

Source/Runtime/Engine/Private/AssetManager.cpp, строка 358 · function

```
bool FPrimaryAssetLoadState::IsValid() const
```

AST · строки 358–358

```
358 Возвращает Handle.IsValid() && Handle->IsActive()
```

<a id="sym-1316682"></a>

## FPrimaryAssetLoadState::Reset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 361 · function

```
void FPrimaryAssetLoadState::Reset(bool bCancelHandle)
```

AST · строки 361–375

```
363 Если (Handle.IsValid())
365   Если (Handle->IsActive() && bCancelHandle)
368     Вызывает Handle->CancelHandle()
371   Записывает в Handle значение nullptr
373 Вызывает BundleNames.Reset()
374 Вызывает DownloadParams.Reset()
```

<a id="sym-1316683"></a>

## FPrimaryAssetData::FPrimaryAssetData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 386 · function

```
FPrimaryAssetData::FPrimaryAssetData()
```

AST · строки 386–386

```
386 Пустое тело функции.
```

<a id="sym-1316684"></a>

## FPrimaryAssetData::GetAssetPtr

Source/Runtime/Engine/Private/AssetManager.cpp, строка 389 · function

```
const FSoftObjectPtr & FPrimaryAssetData::GetAssetPtr() const
```

Границы Ctags · строки 389–389

```
389 Возвращает AssetPtr
```

<a id="sym-1316685"></a>

## FPrimaryAssetData::GetARLookupPath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 391 · function

```
const FSoftObjectPath & FPrimaryAssetData::GetARLookupPath() const
```

Границы Ctags · строки 391–391

```
391 Возвращает ARLookupPath
```

<a id="sym-1316686"></a>

## FPrimaryAssetData::IsLoaded

Source/Runtime/Engine/Private/AssetManager.cpp, строка 393 · function

```
bool FPrimaryAssetData::IsLoaded() const
```

Возвращает результат CurrentState.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–393

```
393 Возвращает CurrentState.IsValid()
```

<a id="sym-1316687"></a>

## FPrimaryAssetTypeData::GetAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 421 · prototype

```
const TMap<FName,FPrimaryAssetData> & FPrimaryAssetTypeData::GetAssets() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316697)

Комментарий исходника

```
Each PrimaryAssetType has a list of PrimaryAssetNames that are PrimaryAssets of its type, and a map to store a
FPrimaryAssetData for each one, including the SoftObjectPtr to the asset represented by that Name.
The AssetManager also has a reverse map from SoftObjectPath to the PrimaryAssetId
(PrimaryAssetTypeName + PrimaryAssetName) for every PrimaryAsset.
We need to modify the list of assets and the reverse map together, so direct access to this->AssetMap is
private, and modifying it is done through functions that take the ReverseMap as an additional In/Out argument.
```

<a id="sym-1316688"></a>

## FPrimaryAssetTypeData::FindOrAddAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 422 · prototype

```
FPrimaryAssetData & FPrimaryAssetTypeData::FindOrAddAsset(FName AssetName,const FSoftObjectPtr & AssetPtr,const FSoftObjectPath & ARLookupPath,TMap<FSoftObjectPath,FPrimaryAssetId> & InOutReverseMap)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316698)

<a id="sym-1316689"></a>

## FPrimaryAssetTypeData::RemoveAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 424 · prototype

```
void FPrimaryAssetTypeData::RemoveAsset(FName AssetName,TMap<FSoftObjectPath,FPrimaryAssetId> & InOutReverseMap)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316699)

<a id="sym-1316690"></a>

## FPrimaryAssetTypeData::RemoveAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 425 · prototype

```
void FPrimaryAssetTypeData::RemoveAssets(TConstArrayView<FName> AssetNames,TMap<FSoftObjectPath,FPrimaryAssetId> & InOutReverseMap)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316700)

<a id="sym-1316691"></a>

## FPrimaryAssetTypeData::ResetAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 426 · prototype

```
void FPrimaryAssetTypeData::ResetAssets(TMap<FSoftObjectPath,FPrimaryAssetId> & InOutReverseMap)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316701)

<a id="sym-1316692"></a>

## FPrimaryAssetTypeData::ShrinkAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 427 · prototype

```
void FPrimaryAssetTypeData::ShrinkAssets()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316702)

<a id="sym-1316693"></a>

## FPrimaryAssetTypeData::FPrimaryAssetTypeData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 438 · function

```
FPrimaryAssetTypeData::FPrimaryAssetTypeData()
```

AST · строки 438–438

```
438 Пустое тело функции.
```

<a id="sym-1316694"></a>

## FPrimaryAssetTypeData::~FPrimaryAssetTypeData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 439 · prototype

```
FPrimaryAssetTypeData::~FPrimaryAssetTypeData()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316696)

<a id="sym-1316695"></a>

## FPrimaryAssetTypeData::FPrimaryAssetTypeData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 441 · function

```
FPrimaryAssetTypeData::FPrimaryAssetTypeData(FName InPrimaryAssetType,UClass * InAssetBaseClass,bool bInHasBlueprintClasses,bool bInIsEditorOnly)
```

AST · строки 441–443

```
442 Инициализирует — : Info(InPrimaryAssetType, InAssetBaseClass, bInHasBlueprintClasses, bInIsEditorOnly)
443 Пустое тело функции.
```

<a id="sym-1316696"></a>

## FPrimaryAssetTypeData::~FPrimaryAssetTypeData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 450 · function

```
FPrimaryAssetTypeData::~FPrimaryAssetTypeData()
```

AST · строки 450–455

```
454 Вызывает checkf(AssetMap.IsEmpty(), TEXT("FPrimaryAssetTypeData is being destructed while still containing assets"))
```

<a id="sym-1316697"></a>

## FPrimaryAssetTypeData::GetAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 457 · function

```
const TMap<FName,FPrimaryAssetData> & FPrimaryAssetTypeData::GetAssets() const
```

Границы Ctags · строки 457–460

```
459 Возвращает AssetMap
```

<a id="sym-1316698"></a>

## FPrimaryAssetTypeData::FindOrAddAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 462 · function

```
FPrimaryAssetData & FPrimaryAssetTypeData::FindOrAddAsset(FName AssetName,const FSoftObjectPtr & AssetPtr,const FSoftObjectPath & ARLookupPath,TMap<FSoftObjectPath,FPrimaryAssetId> & InOutReverseMap)
```

Границы Ctags · строки 462–485

```
465 Объявляет — FPrimaryAssetData& ExistingAssetData = AssetMap.FindOrAdd(AssetName);
466 Объявляет — const FSoftObjectPath& OldAssetRef = ExistingAssetData.AssetPtr.ToSoftObjectPath();
468 Если (!OldAssetRef.IsNull())
470   Вызывает InOutReverseMap.Remove(OldAssetRef)
473 Записывает в ExistingAssetData.AssetPtr значение AssetPtr
474 Записывает в ExistingAssetData.ARLookupPath значение ARLookupPath
476 Объявляет — const FSoftObjectPath& NewAssetRef = ExistingAssetData.AssetPtr.ToSoftObjectPath();
478 Если (!NewAssetRef.IsNull())
480   Вызывает InOutReverseMap.Add(NewAssetRef, FPrimaryAssetId(Info.PrimaryAssetType, AssetName))
482 Записывает в Info.NumberOfAssets значение AssetMap.Num()
484 Возвращает ExistingAssetData
```

<a id="sym-1316699"></a>

## FPrimaryAssetTypeData::RemoveAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 487 · function

```
void FPrimaryAssetTypeData::RemoveAsset(FName AssetName,TMap<FSoftObjectPath,FPrimaryAssetId> & InOutReverseMap)
```

AST · строки 487–499

```
489 Объявляет — FPrimaryAssetData ExistingAssetData;
490 Если (AssetMap.RemoveAndCopyValue(AssetName, ExistingAssetData))
492   Объявляет — const FSoftObjectPath& OldAssetRef = ExistingAssetData.AssetPtr.ToSoftObjectPath();
493   Если (!OldAssetRef.IsNull())
495     Вызывает InOutReverseMap.Remove(OldAssetRef)
498 Записывает в Info.NumberOfAssets значение AssetMap.Num()
```

<a id="sym-1316700"></a>

## FPrimaryAssetTypeData::RemoveAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 501 · function

```
void FPrimaryAssetTypeData::RemoveAssets(TConstArrayView<FName> AssetNames,TMap<FSoftObjectPath,FPrimaryAssetId> & InOutReverseMap)
```

AST · строки 501–516

```
503 Объявляет — FPrimaryAssetData ExistingAssetData;
504 Перебор — for (FName AssetName : AssetNames)
506   Если (AssetMap.RemoveAndCopyValue(AssetName, ExistingAssetData))
508     Объявляет — const FSoftObjectPath& OldAssetRef = ExistingAssetData.AssetPtr.ToSoftObjectPath();
509     Если (!OldAssetRef.IsNull())
511       Вызывает InOutReverseMap.Remove(OldAssetRef)
515 Записывает в Info.NumberOfAssets значение AssetMap.Num()
```

<a id="sym-1316701"></a>

## FPrimaryAssetTypeData::ResetAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 519 · function

```
void FPrimaryAssetTypeData::ResetAssets(TMap<FSoftObjectPath,FPrimaryAssetId> & InOutReverseMap)
```

AST · строки 519–532

```
521 Перебор — for (const TPair<FName, FPrimaryAssetData>& Pair : AssetMap)
523   Объявляет — const FPrimaryAssetData& AssetData = Pair.Value;
524   Объявляет — const FSoftObjectPath& AssetRef = AssetData.AssetPtr.ToSoftObjectPath();
525   Если (!AssetRef.IsNull())
527     Вызывает InOutReverseMap.Remove(AssetRef)
530 Вызывает AssetMap.Reset()
531 Записывает в Info.NumberOfAssets значение 0
```

<a id="sym-1316702"></a>

## FPrimaryAssetTypeData::ShrinkAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 534 · function

```
void FPrimaryAssetTypeData::ShrinkAssets()
```

Передаёт управление AssetMap.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 534–537

```
536 Вызывает AssetMap.Shrink()
```

<a id="sym-1316703"></a>

## FCompiledAssetManagerSearchRules::FCompiledAssetManagerSearchRules

Source/Runtime/Engine/Private/AssetManager.cpp, строка 542 · function

```
FCompiledAssetManagerSearchRules::FCompiledAssetManagerSearchRules(const FAssetManagerSearchRules & InRules)
```

AST · строки 542–576

```
543 Инициализирует — : FAssetManagerSearchRules(InRules) , bShouldCallDelegate(InRules.ShouldIncludeDelegate.IsBound()) , bShouldCheckWildcards(false)
547 Перебор — for (const FString& String : IncludePatterns)
549   Если (String.Len())
551     Вызывает IncludeWildcards.Add(String)
552     Записывает в bShouldCheckWildcards значение true
556 Перебор — for (const FString& String : ExcludePatterns)
558   Если (String.Len())
560     Вызывает ExcludeWildcards.Add(String)
561     Записывает в bShouldCheckWildcards значение true
566 Если (AssetBaseClass)
568   Вызывает AssetClassNames.Add(AssetBaseClass->GetClassPathName())
570   Ветка препроцессора — #if WITH_EDITOR
572     Объявляет — TArray<FString> OldNames = FLinkerLoad::FindPreviousPathNamesForClass(AssetBaseClass->GetPathName(), false);
573     Вызывает AssetClassNames.Append(OldNames)
```

<a id="sym-1316704"></a>

## FCompiledAssetManagerSearchRules::PassesWildcardsAndDelegates

Source/Runtime/Engine/Private/AssetManager.cpp, строка 578 · function

```
bool FCompiledAssetManagerSearchRules::PassesWildcardsAndDelegates(const FAssetData & AssetData,const UAssetManager * AssetManager) const
```

AST · строки 578–624

```
580 Если (bShouldCheckWildcards)
583   Объявляет — FString PackageString = AssetData.PackageName.ToString();
584   Перебор — for (const FString& Wildcard : ExcludeWildcards)
586     Если (PackageString.MatchesWildcard(Wildcard, ESearchCase::IgnoreCase))
588       Возвращает false
592   Объявляет — bool bPassesInclude = (IncludeWildcards.Num() == 0);
593   Перебор — for (const FString& Wildcard : IncludeWildcards)
595     Если (PackageString.MatchesWildcard(Wildcard, ESearchCase::IgnoreCase))
597       Записывает в bPassesInclude значение true
598       Выходит из ближайшего цикла или switch — break;
601   Если (!bPassesInclude)
603     Возвращает false
607 Если (!bSkipManagerIncludeCheck)
609   Если (!AssetManager->ShouldIncludeInAssetSearch(AssetData, *this))
611     Возвращает false
615 Если (bShouldCallDelegate)
617   Если (!ShouldIncludeDelegate.Execute(AssetData, *this))
619     Возвращает false
623 Возвращает true
```

<a id="sym-1316705"></a>

## FInitialBulkScanHelper::StartOnce

Source/Runtime/Engine/Private/AssetManager.cpp, строка 653 · function

```
void FInitialBulkScanHelper::StartOnce(UAssetManager * Manager)
```

AST · строки 653–660

```
655 Если (Scanner == nullptr)
657   Вызывает Manager->PushBulkScanning()
658   Записывает в Scanner значение Manager
```

<a id="sym-1316706"></a>

## FInitialBulkScanHelper::StopOnce

Source/Runtime/Engine/Private/AssetManager.cpp, строка 662 · function

```
void FInitialBulkScanHelper::StopOnce()
```

AST · строки 662–672

```
664 Если (Scanner)
666   Вызывает Scanner->PopBulkScanning()
668 Иначе
670   Записывает в Scanner значение reinterpret_cast<UAssetManager*>(8)
```

<a id="sym-1316707"></a>

## __anonff18fbd30102

Source/Runtime/Engine/Private/AssetManager.cpp, строка 678 · function

```
__anonff18fbd30102
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1316707)

<a id="sym-1316708"></a>

## __anonff18fbd30102::__anonff18fbd30202

Source/Runtime/Engine/Private/AssetManager.cpp, строка 678 · function

```
__anonff18fbd30102::__anonff18fbd30202
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1316708)

<a id="sym-1316709"></a>

## UE::AssetManager::Private::GetPreloadPrimaryAssetsLoadList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 685 · function

```
TArray<FSoftObjectPath> UE::AssetManager::Private::GetPreloadPrimaryAssetsLoadList(const UAssetManager * Self,const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,bool bLoadRecursive,FStringBuilderBase & DebugValid,FStringBuilderBase & DebugInvalid)
```

AST · строки 685–739

```
689 Объявляет — TArray<FSoftObjectPath> PathsToLoad;
690 Объявляет — bool ExceededMaxLength = false;
692 Перебор — for (const FPrimaryAssetId& PrimaryAssetId : AssetsToLoad)
694   Если (Self->GetPrimaryAssetLoadList(PathsToLoad, PrimaryAssetId, LoadBundles, bLoadRecursive, false))
696     Если (DebugValid.Len() < MaxDebugWarningLen)
698       Операция — DebugValid << (DebugValid.Len() > 0 ? TEXT(", ") : TEXT("")) << PrimaryAssetId.ToString()
700     Иначе
702       Записывает в ExceededMaxLength значение true
705   Иначе
707     Если (DebugInvalid.Len() < MaxDebugWarningLen)
709       Операция — DebugInvalid << (DebugInvalid.Len() > 0 ? TEXT(", ") : TEXT("")) << PrimaryAssetId.ToString()
711     Иначе
713       Записывает в ExceededMaxLength значение true
718 Если (DebugInvalid.Len() > 0)
720   Если (DebugValid.Len() > 0)
722     Операция — DebugInvalid << TEXT(" (Valid: ") << DebugValid << TEXT(")")
725   Операция — DebugInvalid << (ExceededMaxLength ? TEXT("...") : TEXT(""))
727   Вызывает UE_LOGF(LogAssetManager, Warning, "Requested preload of some Primary Assets failed: %ls", *DebugInvalid)
730   Объявляет — int TrimEndLen = FMath::Max(0, DebugInvalid.Len() - MaxEnsureMessageLen);
731   Если (TrimEndLen > 0)
733     Вызывает DebugInvalid.RemoveSuffix(TrimEndLen)
734     Операция — DebugInvalid << TEXT("...")
738 Возвращает PathsToLoad
```

<a id="sym-1316710"></a>

## UAssetManager::UAssetManager

Source/Runtime/Engine/Private/AssetManager.cpp, строка 742 · function

```
UAssetManager::UAssetManager()
```

AST · строки 742–757

```
744 Записывает в bIsGlobalAsyncScanEnvironment значение false
745 Записывает в bShouldGuessTypeAndName значение false
746 Записывает в bShouldUseSynchronousLoad значение false
747 Записывает в bIsLoadingFromPakFiles значение false
748 Записывает в bShouldAcquireMissingChunksOnLoad значение false
749 Записывает в bTargetPlatformsAllowDevelopmentObjects значение false
750 Записывает в NumBulkScanRequests значение 0
751 Записывает в bIsManagementDatabaseCurrent значение false
752 Записывает в bIsPrimaryAssetDirectoryCurrent значение false
753 Записывает в bUpdateManagementDatabaseAfterScan значение false
754 Записывает в bIncludeOnlyOnDiskAssets значение true
755 Записывает в bHasCompletedInitialScan значение false
756 Записывает в NumberOfSpawnedNotifications значение 0
```

<a id="sym-1316711"></a>

## UAssetManager::BeginDestroy

Source/Runtime/Engine/Private/AssetManager.cpp, строка 759 · function

```
void UAssetManager::BeginDestroy()
```

AST · строки 759–769

```
761 Вызывает Super::BeginDestroy()
765 Перебор — for (TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& Pair : AssetTypeMap)
767   Вызывает Pair.Value->ResetAssets(AssetPathMap)
```

<a id="sym-1316712"></a>

## UAssetManager::PostInitProperties

Source/Runtime/Engine/Private/AssetManager.cpp, строка 771 · function

```
void UAssetManager::PostInitProperties()
```

AST · строки 771–851

```
773 Вызывает Super::PostInitProperties()
775 Если (!HasAnyFlags(RF_ClassDefaultObject))
777   Объявляет — const UAssetManagerSettings& Settings = GetSettings();
778   Ветка препроцессора — #if WITH_EDITOR
779     Объявляет — IAssetRegistry& AssetRegistry = GetAssetRegistry();
781     Записывает в bIsGlobalAsyncScanEnvironment значение AssetRegistry.IsSearchAllAssets()
783     Если (bIsGlobalAsyncScanEnvironment)
786       Вызывает AssetRegistry.OnKnownGathersComplete().AddUObject(this, &UAssetManager::OnAssetRegistryFilesLoaded)
787       Вызывает AssetRegistry.OnInMemoryAssetCreated().AddUObject(this, &UAssetManager::OnInMemoryAssetCreated)
788       Вызывает AssetRegistry.OnInMemoryAssetDeleted().AddUObject(this, &UAssetManager::OnInMemoryAssetDeleted)
789       Вызывает AssetRegistry.OnAssetRenamed().AddUObject(this, &UAssetManager::OnAssetRenamed)
790       Вызывает AssetRegistry.OnAssetRemoved().AddUObject(this, &UAssetManager::OnAssetRemoved)
793     Вызывает FEditorDelegates::PreBeginPIE.AddUObject(this, &UAssetManager::PreBeginPIE)
794     Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UAssetManager::EndPIE)
795     Вызывает FCoreUObjectDelegates::OnObjectPreSave.AddUObject(this, &UAssetManager::OnObjectPreSave)
798     Записывает в bShouldGuessTypeAndName значение Settings.bShouldGuessTypeAndNameInEditor
799     Записывает в bOnlyCookProductionAssets значение Settings.bOnlyCookProductionAssets
802     Записывает в bIncludeOnlyOnDiskAssets значение false
803     Ветка препроцессора — #else
805       Записывает в bShouldGuessTypeAndName значение false
808       Записывает в bIsLoadingFromPakFiles значение FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile")) != nullptr
809       Записывает в bShouldAcquireMissingChunksOnLoad значение Settings.bShouldAcquireMissingChunksOnLoad
812   Записывает в bShouldUseSynchronousLoad значение IsRunningCommandlet()
814   Если (Settings.bShouldManagerDetermineTypeAndName)
816     Вызывает FCoreUObjectDelegates::GetPrimaryAssetIdForObject.BindUObject(this, &UAssetManager::DeterminePrimaryAssetIdForObject)
819   Вызывает LoadRedirectorMaps()
821   Вызывает StreamableManager.SetManagerName(FString::Printf(TEXT("%s.StreamableManager"), *GetPathName()))
824   Вызывает AllAssetSearchRoots.Add(TEXT("/Game"))
826   Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddUObject(this, &UAssetManager::CallPreGarbageCollect)
828   Объявляет — TMap<FString, int32> PakChunkNameToChunkId;
830   Объявляет — TMap<int32, FString> ChunkIdStringOverride;
831   Вызывает GetPakChunkIdToStringMapping(ChunkIdStringOverride)
832   Вызывает PakChunkNameToChunkId.Reserve(ChunkIdStringOverride.Num())
833   Перебор — for (const TPair<int32, FString>& ChunkToString : ChunkIdStringOverride)
835     Вызывает PakChunkNameToChunkId.Add(ChunkToString.Value, ChunkToString.Key)
838   Если (PakChunkNameToChunkId.Num())
840     Вызывает UE_LOGF(LogAssetManager, Display, "Detected PakchunkId override config. Binding PakChunkId override delegate.")
841     Вызывает FCoreDelegates::PakChunkIdOverrideDelegate.BindLambda([LocalPakChunkNameToChunkId = MoveTemp(PakChunkNameToChunkId)](const FString& InPakchunkName) { return LocalPakChunkNameToChunkId.Contains(InPakchunkName) ? LocalPakChunkNameToChunkId[InPakchunkName] : INDEX_NONE; })
845     Если (FPakPlatformFile* Pak = (FPakPlatformFile*)FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile")))
847       Вызывает Pak->RefreshPakChunkIndicies()
```

<a id="sym-1316713"></a>

## UAssetManager::PostInitProperties::__anonff18fbd30302

Source/Runtime/Engine/Private/AssetManager.cpp, строка 842 · function

```
UAssetManager::PostInitProperties::__anonff18fbd30302(const FString& InPakchunkName)
```

Лямбда AST · строки 842–844

```
841 Захват лямбды — [LocalPakChunkNameToChunkId = MoveTemp(PakChunkNameToChunkId)]
843 Возвращает LocalPakChunkNameToChunkId.Contains(InPakchunkName) ? LocalPakChunkNameToChunkId[InPakchunkName] : INDEX_NONE
```

<a id="sym-1316714"></a>

## UAssetManager::GetCachedPrimaryAssetEncryptionKeyGuid

Source/Runtime/Engine/Private/AssetManager.cpp, строка 853 · function

```
void UAssetManager::GetCachedPrimaryAssetEncryptionKeyGuid(FPrimaryAssetId InPrimaryAssetId,FGuid & OutGuid)
```

AST · строки 853–860

```
855 Вызывает OutGuid.Invalidate()
856 Если (const FGuid* Guid = PrimaryAssetEncryptionKeyCache.Find(InPrimaryAssetId))
858   Записывает в OutGuid значение *Guid
```

<a id="sym-1316715"></a>

## UAssetManager::IsValid

Source/Runtime/Engine/Private/AssetManager.cpp, строка 862 · function

```
bool UAssetManager::IsValid()
```

Возвращает результат IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–865

```
864 Возвращает IsInitialized()
```

<a id="sym-1316716"></a>

## UAssetManager::IsInitialized

Source/Runtime/Engine/Private/AssetManager.cpp, строка 867 · function

```
bool UAssetManager::IsInitialized()
```

AST · строки 867–870

```
869 Возвращает GEngine && GEngine->AssetManager
```

<a id="sym-1316717"></a>

## UAssetManager::Get

Source/Runtime/Engine/Private/AssetManager.cpp, строка 872 · function

```
UAssetManager & UAssetManager::Get()
```

Границы Ctags · строки 872–885

```
874 Объявляет — UAssetManager* Singleton = GEngine->AssetManager;
876 Если (Singleton)
878   Возвращает *Singleton
880 Иначе
882   Вызывает UE_LOGF(LogAssetManager, Fatal, "Cannot use AssetManager if no AssetManagerClassName is defined!")
883   Возвращает *NewObject<UAssetManager>()
```

<a id="sym-1316718"></a>

## UAssetManager::GetIfValid

Source/Runtime/Engine/Private/AssetManager.cpp, строка 887 · function

```
UAssetManager * UAssetManager::GetIfValid()
```

Возвращает результат GetIfInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–890

```
889 Возвращает GetIfInitialized()
```

<a id="sym-1316719"></a>

## UAssetManager::GetIfInitialized

Source/Runtime/Engine/Private/AssetManager.cpp, строка 892 · function

```
UAssetManager * UAssetManager::GetIfInitialized()
```

Выбирает возвращаемое выражение по условию GEngine. При истинном условии вычисляется GEngine->AssetManager, при ложном — nullptr.

AST · строки 892–895

```
894 Возвращает GEngine ? GEngine->AssetManager : nullptr
```

<a id="sym-1316720"></a>

## UAssetManager::CreatePrimaryAssetIdFromChunkId

Source/Runtime/Engine/Private/AssetManager.cpp, строка 897 · function

```
FPrimaryAssetId UAssetManager::CreatePrimaryAssetIdFromChunkId(int32 ChunkId)
```

AST · строки 897–907

```
899 Если (ChunkId == INDEX_NONE)
901   Возвращает FPrimaryAssetId()
905 Объявляет — static FName ChunkName = "Chunk";
906 Возвращает FPrimaryAssetId(PackageChunkType, FName(ChunkName, ChunkId + 1))
```

<a id="sym-1316721"></a>

## UAssetManager::ExtractChunkIdFromPrimaryAssetId

Source/Runtime/Engine/Private/AssetManager.cpp, строка 909 · function

```
int32 UAssetManager::ExtractChunkIdFromPrimaryAssetId(const FPrimaryAssetId & PrimaryAssetId)
```

AST · строки 909–916

```
911 Если (PrimaryAssetId.PrimaryAssetType == PackageChunkType)
913   Возвращает PrimaryAssetId.PrimaryAssetName.GetNumber() - 1
915 Возвращает INDEX_NONE
```

<a id="sym-1316722"></a>

## UAssetManager::GetAssetRegistry

Source/Runtime/Engine/Private/AssetManager.cpp, строка 918 · function

```
IAssetRegistry & UAssetManager::GetAssetRegistry() const
```

Границы Ctags · строки 918–927

```
920 Если (!CachedAssetRegistry)
922   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
923   Записывает в CachedAssetRegistry значение &AssetRegistryModule.Get()
926 Возвращает *CachedAssetRegistry
```

<a id="sym-1316723"></a>

## UAssetManager::GetSettings

Source/Runtime/Engine/Private/AssetManager.cpp, строка 929 · function

```
const UAssetManagerSettings & UAssetManager::GetSettings() const
```

Границы Ctags · строки 929–936

```
931 Если (!CachedSettings)
933   Записывает в CachedSettings значение GetDefault<UAssetManagerSettings>()
935 Возвращает *CachedSettings
```

<a id="sym-1316724"></a>

## UAssetManager::GetTimerManager

Source/Runtime/Engine/Private/AssetManager.cpp, строка 938 · function

```
FTimerManager * UAssetManager::GetTimerManager() const
```

AST с фрагментами · строки 938–965

```
940 Ветка препроцессора — #if WITH_EDITOR
941   Если (GEditor)
944     Если (GEditor->IsTimerManagerValid())
946       Возвращает &GEditor->GetTimerManager().Get()
949   Фрагмент с неоднозначным синтаксисом — else
953 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
954 Перебор — for (const FWorldContext& WorldContext : WorldContexts)
956   Если (WorldContext.WorldType == EWorldType::Game && WorldContext.OwningGameInstance)
958     Возвращает &WorldContext.OwningGameInstance->GetTimerManager()
964 Возвращает nullptr
```

<a id="sym-1316725"></a>

## UAssetManager::DeterminePrimaryAssetIdForObject

Source/Runtime/Engine/Private/AssetManager.cpp, строка 967 · function

```
FPrimaryAssetId UAssetManager::DeterminePrimaryAssetIdForObject(const UObject * Object) const
```

AST · строки 967–1019

```
969 Объявляет — const UObject* AssetObject = Object;
971 Если (Object->HasAnyFlags(RF_ClassDefaultObject))
973   Записывает в AssetObject значение Object->GetClass()
976 Объявляет — FString AssetPath = AssetObject->GetPathName();
977 Объявляет — FPrimaryAssetId RegisteredId = GetPrimaryAssetIdForPath(FSoftObjectPath(AssetObject));
979 Если (RegisteredId.IsValid())
981   Возвращает RegisteredId
984 Объявляет — FPrimaryAssetType FoundType;
987 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
989   Объявляет — const FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
992   Если (Object->IsA(TypeData.Info.AssetBaseClassLoaded))
995     Перебор — for (const FString& ScanPath : TypeData.RealAssetScanPaths)
997       Если (AssetPath.StartsWith(ScanPath))
999         Если (FoundType.IsValid())
1001           Вызывает UE_LOGF(LogAssetManager, Warning, "Found Duplicate PrimaryAssetType %ls for asset %ls which is already registered as %ls, it is not possible to have conflicting directories when bShouldManagerDetermineTypeAndName is true!", *TypeData.Info.PrimaryAssetType.ToString(), *AssetPath, *FoundType.ToString())
1003         Иначе
1005           Записывает в FoundType значение TypeData.Info.PrimaryAssetType
1012 Если (FoundType.IsValid())
1015   Возвращает FPrimaryAssetId(FoundType, FPackageName::GetShortFName(AssetObject->GetOutermost()->GetName()))
1018 Возвращает FPrimaryAssetId()
```

<a id="sym-1316726"></a>

## UAssetManager::IsAssetDataBlueprintOfClassSet

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1021 · function

```
bool UAssetManager::IsAssetDataBlueprintOfClassSet(const FAssetData & AssetData,const TSet<FTopLevelAssetPath> & ClassNameSet) const
```

Возвращает результат UAssetRegistryHelpers::IsAssetDataBlueprintOfClassSet с аргументами AssetData, ClassNameSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1024

```
1023 Возвращает UAssetRegistryHelpers::IsAssetDataBlueprintOfClassSet(AssetData, ClassNameSet)
```

<a id="sym-1316727"></a>

## UAssetManager::SearchAssetRegistryPaths

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1026 · function

```
int32 UAssetManager::SearchAssetRegistryPaths(TArray<FAssetData> & OutAssetDataList,const FAssetManagerSearchRules & Rules) const
```

AST · строки 1026–1148

```
1028 Если (!Rules.AssetBaseClass)
1030   Возвращает 0
1032 Если (Rules.AssetScanPaths.IsEmpty())
1034   Возвращает 0
1036 Объявляет — TArray<FString> Directories, PackageNames;
1037 Объявляет — TArray<FString> ScanPaths = Rules.AssetScanPaths;
1039 Если (!Rules.bSkipVirtualPathExpansion)
1041   Вызывает ExpandVirtualPaths(ScanPaths)
1044 Перебор — for (const FString& Path : ScanPaths)
1046   Объявляет — int32 DotIndex = INDEX_NONE;
1047   Если (Path.FindChar('.', DotIndex))
1049     Объявляет — FString PackageName = Path.Mid(0, DotIndex);
1051     Вызывает PackageNames.AddUnique(MoveTemp(PackageName))
1053   Иначе
1053     Если (Path.Len() > 0)
1055       Вызывает Directories.AddUnique(GetNormalizedPackagePath(Path, false))
1059 Ветка препроцессора — #if WITH_EDITOR
1061   Объявляет — const bool bShouldDoSynchronousScan = !bIsGlobalAsyncScanEnvironment || Rules.bForceSynchronousScan;
1062   Если (bShouldDoSynchronousScan)
1064     Вызывает ScanPathsSynchronous(ScanPaths)
1068 Объявляет — FCompiledAssetManagerSearchRules CompiledRules(Rules);
1069 Объявляет — int32 InitialAssetCount = OutAssetDataList.Num();
1070 Объявляет — FARFilter ARFilter;
1071 Объявляет — IAssetRegistry& AssetRegistry = GetAssetRegistry();
1073 Если (Rules.AssetBaseClass)
1076   Если (!Rules.bHasBlueprintClasses)
1079     Записывает в ARFilter.ClassPaths значение CompiledRules.AssetClassNames
1080     Записывает в ARFilter.bRecursiveClasses значение true
1082   Иначе
1085     Вызывает ARFilter.ClassPaths.Add(UBlueprintCore::StaticClass()->GetClassPathName())
1086     Записывает в ARFilter.bRecursiveClasses значение true
1088     Вызывает GetAssetRegistry().GetDerivedClassNames(CompiledRules.AssetClassNames, TSet<FTopLevelAssetPath>(), CompiledRules.DerivedClassNames)
1092 Объявляет — const bool bBothDirectoriesAndPackageNames = (Directories.Num() > 0 && PackageNames.Num() > 0);
1093 Перебор — for (const FString& Directory : Directories)
1095   Вызывает ARFilter.PackagePaths.Add(FName(*Directory))
1098 Если (!bBothDirectoriesAndPackageNames)
1101   Перебор — for (const FString& PackageName : PackageNames)
1103     Вызывает ARFilter.PackageNames.Add(FName(*PackageName))
1107 Записывает в ARFilter.bRecursivePaths значение true
1108 Записывает в ARFilter.bIncludeOnlyOnDiskAssets значение !GIsEditor || IsRunningCookCommandlet()
1110 Объявляет — auto FilterLambda = [this, &OutAssetDataList, &CompiledRules](const FAssetData& AssetData) { // Verify blueprint class if (CompiledRules.bHasBlueprintClasses) { if (!IsAssetDataBlueprintOfClassSet(AssetData, CompiledRules.DerivedClassNames)) { return true; } } if (!CompiledRules.PassesWildcardsAndDelegates(AssetData, this)) { return true; } // Passed all filters OutAssetDataList.Add(AssetData); return true; };
1132 Если (bBothDirectoriesAndPackageNames)
1135   Вызывает AssetRegistry.EnumerateAssets(ARFilter, FilterLambda)
1137   Перебор — for (const FString& PackageName : PackageNames)
1139     Вызывает ARFilter.PackageNames.Add(FName(*PackageName))
1141   Вызывает ARFilter.PackagePaths.Empty()
1145 Вызывает AssetRegistry.EnumerateAssets(ARFilter, FilterLambda)
1147 Возвращает OutAssetDataList.Num() - InitialAssetCount
```

<a id="sym-1316728"></a>

## UAssetManager::SearchAssetRegistryPaths::__anonff18fbd30402

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1111 · function

```
UAssetManager::SearchAssetRegistryPaths::__anonff18fbd30402(const FAssetData& AssetData)
```

Лямбда AST · строки 1111–1130

```
1110 Захват лямбды — [this, &OutAssetDataList, &CompiledRules]
1113 Если (CompiledRules.bHasBlueprintClasses)
1115   Если (!IsAssetDataBlueprintOfClassSet(AssetData, CompiledRules.DerivedClassNames))
1117     Возвращает true
1121 Если (!CompiledRules.PassesWildcardsAndDelegates(AssetData, this))
1123   Возвращает true
1127 Вызывает OutAssetDataList.Add(AssetData)
1129 Возвращает true
```

<a id="sym-1316729"></a>

## UAssetManager::DoesAssetMatchSearchRules

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1150 · function

```
bool UAssetManager::DoesAssetMatchSearchRules(const FAssetData & AssetData,const FAssetManagerSearchRules & Rules) const
```

AST · строки 1150–1206

```
1153 Объявляет — FCompiledAssetManagerSearchRules CompiledRules(Rules);
1156 Если (Rules.AssetBaseClass)
1158   Вызывает GetAssetRegistry().GetDerivedClassNames(CompiledRules.AssetClassNames, TSet<FTopLevelAssetPath>(), CompiledRules.DerivedClassNames)
1160   Если (!Rules.bHasBlueprintClasses)
1162     Если (!CompiledRules.DerivedClassNames.Contains(AssetData.AssetClassPath))
1164       Возвращает false
1167   Иначе
1169     Если (!IsAssetDataBlueprintOfClassSet(AssetData, CompiledRules.DerivedClassNames))
1171       Возвращает false
1176 Объявляет — TArray<FString> ScanPaths = Rules.AssetScanPaths;
1178 Если (!Rules.bSkipVirtualPathExpansion)
1180   Вызывает ExpandVirtualPaths(ScanPaths)
1184 Объявляет — bool bFoundPath = ScanPaths.Num() == 0;
1185 Перебор — for (FString& Path : ScanPaths)
1187   Вызывает NormalizePackagePath(Path, false)
1188   Если (AssetData.PackageName.ToString().StartsWith(Path))
1190     Записывает в bFoundPath значение true
1191     Выходит из ближайшего цикла или switch — break;
1195 Если (!bFoundPath)
1197   Возвращает false
1200 Если (!CompiledRules.PassesWildcardsAndDelegates(AssetData, this))
1202   Возвращает false
1205 Возвращает true
```

<a id="sym-1316730"></a>

## UAssetManager::ShouldIncludeInAssetSearch

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1208 · function

```
bool UAssetManager::ShouldIncludeInAssetSearch(const FAssetData & AssetData,const FAssetManagerSearchRules & SearchRules) const
```

AST · строки 1208–1223

```
1210 Объявляет — const UAssetManagerSettings& Settings = GetSettings();
1212 Если (Settings.DirectoriesToExclude.Num() > 0)
1216   Если (IsPathExcludedFromScan(AssetData.PackageName.ToString()))
1218     Возвращает false
1222 Возвращает true
```

<a id="sym-1316731"></a>

## UAssetManager::ScanPathsSynchronous

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1225 · function

```
void UAssetManager::ScanPathsSynchronous(const TArray<FString> & PathsToScan) const
```

AST · строки 1225–1296

```
1227 Объявляет — TArray<FString> Directories;
1228 Объявляет — TArray<FString> PackageFilenames;
1230 Перебор — for (const FString& Path : PathsToScan)
1232   Объявляет — bool bAlreadyScanned = false;
1233   Объявляет — int32 DotIndex = INDEX_NONE;
1234   Если (Path.FindChar('.', DotIndex))
1236     Объявляет — FString PackageName = FPackageName::ObjectPathToPackageName(Path);
1238     Перебор — for (const FString& AlreadyScanned : AlreadyScannedDirectories)
1240       Если (PackageName == AlreadyScanned || PackageName.StartsWith(AlreadyScanned + TEXT("/")))
1242         Записывает в bAlreadyScanned значение true
1243         Выходит из ближайшего цикла или switch — break;
1247     Если (!bAlreadyScanned)
1249       Объявляет — FString AssetFilename;
1251       Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName, AssetFilename, FPackageName::GetAssetPackageExtension()))
1253         Вызывает PackageFilenames.AddUnique(AssetFilename)
1256       Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName, AssetFilename, FPackageName::GetMapPackageExtension()))
1258         Вызывает PackageFilenames.AddUnique(AssetFilename)
1262   Иначе
1264     Перебор — for (const FString& AlreadyScanned : AlreadyScannedDirectories)
1266       Если (Path == AlreadyScanned || Path.StartsWith(AlreadyScanned + TEXT("/")))
1268         Записывает в bAlreadyScanned значение true
1269         Выходит из ближайшего цикла или switch — break;
1273     Если (!bAlreadyScanned)
1275       Вызывает AlreadyScannedDirectories.Add(Path)
1278       Объявляет — FString OnDiskPath;
1280       Если (FPackageName::TryConvertLongPackageNameToFilename(Path / TEXT(""), OnDiskPath))
1282         Вызывает Directories.AddUnique(Path)
1288 Если (Directories.Num() > 0)
1290   Вызывает GetAssetRegistry().ScanPathsSynchronous(Directories)
1292 Если (PackageFilenames.Num() > 0)
1294   Вызывает GetAssetRegistry().ScanFilesSynchronous(PackageFilenames)
```

<a id="sym-1316732"></a>

## UAssetManager::ScanPathsForPrimaryAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1298 · function

```
int32 UAssetManager::ScanPathsForPrimaryAssets(FPrimaryAssetType PrimaryAssetType,const TArray<FString> & Paths,UClass * BaseClass,bool bHasBlueprintClasses,bool bIsEditorOnly,bool bForceSynchronousScan)
```

AST с фрагментами · строки 1298–1455

```
1300 Вызывает LLM_SCOPE_BYTAG(AssetManager)
1301 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetManager::ScanPathsForPrimaryAssets)
1303 Если (bIsEditorOnly && !GIsEditor)
1305   Возвращает 0
1308 Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
1310 Вызывает check(BaseClass)
1312 Если (!FoundType)
1314   Вызывает UE_LOGF(LogAssetManager, VeryVerbose, "UAssetManager::ScanPathsForPrimaryAssets adding TypeData to AssetTypeMap: '%ls', (Paths=%ls%ls)", *PrimaryAssetType.ToString(), *FString::Join(TArrayView<const FString>(Paths).Left(FMath::Min(Paths.Num(), 3)), TEXT(", ")), (Paths.Num() > 3) ? TEXT(", ...") : TEXT(""))
1319   Объявляет — TSharedPtr<FPrimaryAssetTypeData> NewAsset = MakeShareable(new FPrimaryAssetTypeData(PrimaryAssetType, BaseClass, bHasBlueprintClasses, bIsEditorOnly));
1321   Записывает в FoundType значение &AssetTypeMap.Add(PrimaryAssetType, NewAsset.ToSharedRef())
1325 Вызывает check(FoundType)
1327 Объявляет — FPrimaryAssetTypeData& TypeData = FoundType->Get();
1330 Если (TypeData.Info.AssetBaseClassLoaded != BaseClass || TypeData.Info.bHasBlueprintClasses != bHasBlueprintClasses || TypeData.Info.bIsEditorOnly != bIsEditorOnly)
1332   Объявляет — auto CalculateEnsureMessage = [&TypeData, &Paths, BaseClass, bHasBlueprintClasses, bIsEditorOnly]() { FString Message; if (TypeData.Info.AssetBaseClassLoaded != BaseClass) { Message += FString::Printf(TEXT(", (BaseClass: '%s' != expected: '%s')"), *GetNameSafe(BaseClass), *GetNameSafe(TypeData.Info.AssetBaseClassLoaded.Get())); } if (TypeData.Info.bHasBlueprintClasses != bHasBlueprintClasses) { Message += FString::Printf(TEXT(", (bHasBlueprintClasses: '%d' != expected: '%d')"), bHasBlueprintClasses, TypeData.Info.bHasBlueprintClasses); } if (TypeData.Info.bIsEditorOnly != bIsEditorOnly) { Message += FString::Printf(TEXT(", (bIsEditorOnly: '%d' != expected: '%d')"), bIsEditorOnly, TypeData.Info.bIsEditorOnly); } if (Paths.Num() > 0) { // Context about where first PrimaryAssetType was set Message += FString::Printf(TEXT(", (Paths=%s%s)"), *FString::Join(TArrayView<const FString>(Paths).Left(FMath::Min(Paths.Num(), 3)), TEXT(", ")), (Paths.Num() > 3) ? TEXT(", ...") : TEXT("")); } Message += TEXT(". Another plugin, ini, or system has different parameters for this PrimaryAssetType name. Run with -LogCmds=\"LogAssetManager VeryVerbose\" to log more information."); return Message; };
1363   Вызывает ensureMsgf(false, TEXT("UAssetManager::ScanPathsForPrimaryAssets TypeData parameters did not match PrimaryAssetType '%s'%s"), *TypeData.Info.PrimaryAssetType.ToString(), *CalculateEnsureMessage())
1364   Возвращает 0
1368 Перебор — for (const FString& Path : Paths)
1370   Вызывает InternalAddAssetScanPath(TypeData, Path)
1373 Ветка препроцессора — #if WITH_EDITOR
1375   Объявляет — const bool bShouldDoSynchronousScan = !bIsGlobalAsyncScanEnvironment || bForceSynchronousScan;
1376   Если (!bShouldDoSynchronousScan && GetAssetRegistry().IsGathering())
1379     Перебор — for (const FString& Path : Paths)
1381       Вызывает TypeData.DeferredAssetScanPaths.Add(Path)
1385     Возвращает 0
1389 Объявляет — FAssetManagerSearchRules SearchRules;
1390 Записывает в SearchRules.AssetBaseClass значение BaseClass
1391 Записывает в SearchRules.AssetScanPaths значение Paths
1392 Записывает в SearchRules.bHasBlueprintClasses значение bHasBlueprintClasses
1393 Записывает в SearchRules.bForceSynchronousScan значение bForceSynchronousScan
1396 Вызывает ExpandVirtualPaths(SearchRules.AssetScanPaths)
1397 Записывает в SearchRules.bSkipVirtualPathExpansion значение true
1398 Перебор — for (const FString& Path : SearchRules.AssetScanPaths)
1400   Вызывает TypeData.RealAssetScanPaths.Add(Path)
1403 Объявляет — TArray<FAssetData> AssetDataList;
1404 Вызывает SearchAssetRegistryPaths(AssetDataList, SearchRules)
1406 Объявляет — int32 NumAdded = 0;
1408 Перебор — for (FAssetData& Data : AssetDataList)
1410   Если (!Data.IsTopLevelAsset())
1413     Переходит к следующей итерации — continue;
1415   Объявляет — FPrimaryAssetId PrimaryAssetId = ExtractPrimaryAssetIdFromData(Data, PrimaryAssetType);
1418   Если (!PrimaryAssetId.IsValid() || PrimaryAssetId.PrimaryAssetType == UAssetManager::SuppressionType || PrimaryAssetId.PrimaryAssetType != PrimaryAssetType)
1421     Если (PrimaryAssetId.PrimaryAssetType == UAssetManager::SuppressionType)
1426     Иначе
1426       Если (!PrimaryAssetId.IsValid())
1428         Вызывает UE_LOGF(LogAssetManager, Warning, "Ignoring primary asset %ls - PrimaryAssetType %ls - invalid primary asset ID", *Data.GetObjectPathString(), *PrimaryAssetType.ToString())
1430       Иначе
1433         Объявляет — static TSet<TPair<FPrimaryAssetType, FPrimaryAssetType>> IssuedWarnings;
1435         Объявляет — TTuple<FPrimaryAssetType, FPrimaryAssetType> ConflictPair(PrimaryAssetType, PrimaryAssetId.PrimaryAssetType);
1436         Если (!IssuedWarnings.Contains(ConflictPair))
1438           Объявляет — FString ConflictMsg = FString::Printf(TEXT("Ignoring PrimaryAssetType %s - Conflicts with %s - Asset: %s"), *PrimaryAssetType.ToString(), *PrimaryAssetId.PrimaryAssetType.ToString(), *Data.AssetName.ToString());
1440           Вызывает UE_LOGF(LogAssetManager, Display, "%ls", *ConflictMsg)
1441           Вызывает IssuedWarnings.Add(ConflictPair)
1444     Переходит к следующей итерации — continue;
1447   Операция — NumAdded++
1449   Вызывает TryUpdateCachedAssetData(PrimaryAssetId, Data, false)
1452 Вызывает OnObjectReferenceListInvalidated()
1454 Возвращает NumAdded
```

<a id="sym-1316733"></a>

## UAssetManager::ScanPathsForPrimaryAssets::__anonff18fbd30502

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1333 · function

```
UAssetManager::ScanPathsForPrimaryAssets::__anonff18fbd30502()
```

Лямбда AST · строки 1333–1361

```
1332 Захват лямбды — [&TypeData, &Paths, BaseClass, bHasBlueprintClasses, bIsEditorOnly]
1334 Объявляет — FString Message;
1335 Если (TypeData.Info.AssetBaseClassLoaded != BaseClass)
1337   Обновляет Message операцией += с FString::Printf(TEXT(", (BaseClass: '%s' != expected: '%s')"), *GetNameSafe(BaseClass), *GetNameSafe(TypeData.Info.AssetBaseClassLoaded.Get()))
1340 Если (TypeData.Info.bHasBlueprintClasses != bHasBlueprintClasses)
1342   Обновляет Message операцией += с FString::Printf(TEXT(", (bHasBlueprintClasses: '%d' != expected: '%d')"), bHasBlueprintClasses, TypeData.Info.bHasBlueprintClasses)
1345 Если (TypeData.Info.bIsEditorOnly != bIsEditorOnly)
1347   Обновляет Message операцией += с FString::Printf(TEXT(", (bIsEditorOnly: '%d' != expected: '%d')"), bIsEditorOnly, TypeData.Info.bIsEditorOnly)
1350 Если (Paths.Num() > 0)
1353   Обновляет Message операцией += с FString::Printf(TEXT(", (Paths=%s%s)"), *FString::Join(TArrayView<const FString>(Paths).Left(FMath::Min(Paths.Num(), 3)), TEXT(", ")), (Paths.Num() > 3) ? TEXT(", ...") : TEXT(""))
1358 Обновляет Message операцией += с TEXT(". Another plugin, ini, or system has different parameters for this PrimaryAssetType name. Run with -LogCmds=\"LogAssetManager VeryVerbose\" to log more information.")
1360 Возвращает Message
```

<a id="sym-1316734"></a>

## UAssetManager::PushBulkScanning

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1457 · function

```
void UAssetManager::PushBulkScanning()
```

AST · строки 1457–1463

```
1459 Если (++NumBulkScanRequests == 1)
1461   Вызывает StartBulkScanning()
```

<a id="sym-1316735"></a>

## UAssetManager::PopBulkScanning

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1465 · function

```
void UAssetManager::PopBulkScanning()
```

AST · строки 1465–1472

```
1467 Вызывает ensure(NumBulkScanRequests > 0)
1468 Если (--NumBulkScanRequests == 0)
1470   Вызывает StopBulkScanning()
```

<a id="sym-1316736"></a>

## UAssetManager::RemoveScanPathsForPrimaryAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1474 · function

```
void UAssetManager::RemoveScanPathsForPrimaryAssets(FPrimaryAssetType PrimaryAssetType,const TArray<FString> & Paths,UClass * BaseClass,bool bHasBlueprintClasses,bool bIsEditorOnly)
```

AST · строки 1474–1517

```
1476 Если (bIsEditorOnly && !GIsEditor)
1478   Завершает вызов без значения
1481 Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
1483 Вызывает check(BaseClass)
1485 Если (!FoundType)
1487   Завершает вызов без значения
1490 Объявляет — FPrimaryAssetTypeData& TypeData = FoundType->Get();
1493 Если (!ensureMsgf(TypeData.Info.AssetBaseClassLoaded == BaseClass && TypeData.Info.bHasBlueprintClasses == bHasBlueprintClasses && TypeData.Info.bIsEditorOnly == bIsEditorOnly, TEXT("UAssetManager::RemoveScanPathsForPrimaryAssets TypeData parameters did not match for type '%s'"), *TypeData.Info.PrimaryAssetType.ToString()))
1495   Завершает вызов без значения
1498 Объявляет — TArray<FString> RemovedPaths;
1499 Вызывает RemovedPaths.Reserve(Paths.Num())
1500 Перебор — for (const FString& Path : Paths)
1502   Если (TypeData.Info.AssetScanPaths.Remove(Path))
1504     Вызывает RemovedPaths.Add(Path)
1507   Вызывает TypeData.DeferredAssetScanPaths.Remove(Path)
1508   Вызывает TypeData.AdditionalAssetScanPaths.Remove(Path)
1512 Вызывает ExpandVirtualPaths(RemovedPaths)
1513 Перебор — for (const FString& Path : RemovedPaths)
1515   Вызывает TypeData.RealAssetScanPaths.Remove(Path)
```

<a id="sym-1316737"></a>

## UAssetManager::InternalAddAssetScanPath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1519 · function

```
void UAssetManager::InternalAddAssetScanPath(FPrimaryAssetTypeData & TypeData,const FString & AssetScanPath)
```

AST · строки 1519–1527

```
1521 Вызывает TypeData.Info.AssetScanPaths.AddUnique(AssetScanPath)
1523 Если (!IsScanningFromInitialConfig())
1525   Вызывает TypeData.AdditionalAssetScanPaths.Add(AssetScanPath)
```

<a id="sym-1316738"></a>

## UAssetManager::RemovePrimaryAssetType

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1529 · function

```
void UAssetManager::RemovePrimaryAssetType(FPrimaryAssetType PrimaryAssetType)
```

AST · строки 1529–1540

```
1531 Объявляет — TSharedRef<FPrimaryAssetTypeData>* TypeDataRef;
1532 Записывает в TypeDataRef значение AssetTypeMap.Find(PrimaryAssetType)
1533 Если (TypeDataRef)
1535   Объявляет — TSharedPtr<FPrimaryAssetTypeData> TypeDataPtr = *TypeDataRef;
1536   Вызывает AssetTypeMap.Remove(PrimaryAssetType)
1537   Вызывает TypeDataPtr->ResetAssets(AssetPathMap)
1538   Вызывает OnObjectReferenceListInvalidated()
```

<a id="sym-1316739"></a>

## UAssetManager::RemovePrimaryAssetsForTypeInMountPoint

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1542 · function

```
void UAssetManager::RemovePrimaryAssetsForTypeInMountPoint(FPrimaryAssetType PrimaryAssetType,FStringView RootPath)
```

AST · строки 1542–1566

```
1544 Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
1546 Если (!FoundType)
1548   Завершает вызов без значения
1551 Объявляет — FPrimaryAssetTypeData& TypeData = FoundType->Get();
1553 Объявляет — TArray<FName> AssetsToRemove;
1554 Вызывает AssetsToRemove.Reserve(TypeData.GetAssets().Num())
1555 Перебор — for (const TPair<FName, FPrimaryAssetData>& Pair : TypeData.GetAssets())
1557   Объявляет — FNameBuilder PackageName(Pair.Value.GetAssetPtr().GetLongPackageFName());
1558   Если (PackageName.ToView().StartsWith(RootPath))
1560     Вызывает AssetsToRemove.Add(Pair.Key)
1564 Вызывает TypeData.RemoveAssets(AssetsToRemove, AssetPathMap)
1565 Вызывает OnObjectReferenceListInvalidated()
```

<a id="sym-1316740"></a>

## UAssetManager::StartBulkScanning

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1568 · function

```
void UAssetManager::StartBulkScanning()
```

AST · строки 1568–1576

```
1570 Вызывает check(IsBulkScanning())
1572 Записывает в NumberOfSpawnedNotifications значение 0
1573 Записывает в bOldTemporaryCachingMode значение GetAssetRegistry().GetTemporaryCachingMode()
1575 Вызывает GetAssetRegistry().SetTemporaryCachingMode(true)
```

<a id="sym-1316741"></a>

## UAssetManager::StopBulkScanning

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1578 · function

```
void UAssetManager::StopBulkScanning()
```

AST · строки 1578–1595

```
1580 Вызывает check(!IsBulkScanning())
1582 Вызывает GetAssetRegistry().SetTemporaryCachingMode(bOldTemporaryCachingMode)
1584 Вызывает OnObjectReferenceListInvalidated()
1587 Вызывает AssetPathMap.Shrink()
1588 Вызывает AssetTypeMap.Shrink()
1589 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& Pair : AssetTypeMap)
1591   Объявляет — FPrimaryAssetTypeData& AssetTypeData = *Pair.Value;
1592   Вызывает AssetTypeData.ShrinkAssets()
1593   Вызывает AssetTypeData.RealAssetScanPaths.Shrink()
```

<a id="sym-1316742"></a>

## UAssetManager::RegisterSpecificPrimaryAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1597 · function

```
bool UAssetManager::RegisterSpecificPrimaryAsset(const FPrimaryAssetId & PrimaryAssetId,const FAssetData & NewAssetData)
```

AST · строки 1597–1622

```
1599 Если (!PrimaryAssetId.IsValid())
1601   Возвращает false
1604 Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetId.PrimaryAssetType);
1605 Если (!FoundType)
1607   Возвращает false
1610 Объявляет — FPrimaryAssetTypeData& TypeData = FoundType->Get();
1611 Если (!TryUpdateCachedAssetData(PrimaryAssetId, NewAssetData, false))
1613   Возвращает false
1617 Вызывает InternalAddAssetScanPath(TypeData, NewAssetData.GetSoftObjectPath().ToString())
1619 Вызывает OnObjectReferenceListInvalidated()
1621 Возвращает true
```

<a id="sym-1316743"></a>

## TryToSoftObjectPath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1628 · prototype

```
bool TryToSoftObjectPath(const FAssetData & AssetData,FSoftObjectPath & OutSoftObjectPath)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316814)

<a id="sym-1316744"></a>

## UAssetManager::TryUpdateCachedAssetData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1630 · function

```
bool UAssetManager::TryUpdateCachedAssetData(const FPrimaryAssetId & PrimaryAssetId,const FAssetData & NewAssetData,bool bAllowDuplicates)
```

AST с фрагментами · строки 1630–1736

```
1632 Вызывает check(PrimaryAssetId.IsValid())
1634 Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetId.PrimaryAssetType);
1636 Если (!ensure(FoundType))
1638   Возвращает false
1640 Иначе
1642   Объявляет — FPrimaryAssetTypeData& TypeData = FoundType->Get();
1644   Объявляет — const FPrimaryAssetData* OldData = TypeData.GetAssets().Find(PrimaryAssetId.PrimaryAssetName);
1646   Объявляет — FSoftObjectPath NewAssetPath;
1647   Если (!TryToSoftObjectPath<EAssetDataCanBeSubobject::No>(NewAssetData, NewAssetPath))
1649     Вызывает UE_LOGF(LogAssetManager, Warning, "Tried to add primary asset %ls, but it is not a TopLevelAsset and so cannot be a primary asset", *NewAssetData.GetObjectPathString())
1651     Возвращает false
1654   Вызывает ensure(NewAssetPath.IsAsset())
1656   Если (OldData && OldData->GetAssetPtr().ToSoftObjectPath() != NewAssetPath)
1658     Вызывает UE_LOGF(LogAssetManager, Warning, "Found duplicate PrimaryAssetID %ls, path %ls conflicts with existing path %ls. Two different primary assets can not have the same type and name.", *PrimaryAssetId.ToString(), *OldData->GetAssetPtr().ToString(), *NewAssetPath.ToString())
1662     Ветка препроцессора — #if WITH_EDITOR
1663       Если (GIsEditor)
1665         Объявляет — const int MaxNotificationsPerFrame = 5;
1666         Если (NumberOfSpawnedNotifications++ < MaxNotificationsPerFrame)
1668           Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("DuplicateAssetId", "Duplicate Asset ID {0} used by both {1} and {2}, rename one to avoid a conflict."), FText::FromString(PrimaryAssetId.ToString()), FText::FromString(OldData->GetAssetPtr().ToSoftObjectPath().GetLongPackageName()), FText::FromString(NewAssetPath.GetLongPackageName())));
1672           Записывает в Info.ExpireDuration значение 30.0f
1674           Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
1675           Если (Notification.IsValid())
1677             Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
1681       Фрагмент с неоднозначным синтаксисом — else
1684     Если (!bAllowDuplicates && !TypeData.Info.bIsEditorOnly)
1686       Вызывает ensureMsgf(!OldData, TEXT("Found Duplicate PrimaryAssetID %s! Path %s conflicts with existing path %s"), *PrimaryAssetId.ToString(), *OldData->GetAssetPtr().ToString(), *NewAssetPath.ToString())
1692   Объявляет — FSoftObjectPath NewARLookupPath = NewAssetData.GetSoftObjectPath();
1693   Объявляет — FSoftObjectPtr NewAssetPtr = FSoftObjectPtr(NewAssetPath);
1694   Вызывает TypeData.FindOrAddAsset(PrimaryAssetId.PrimaryAssetName, NewAssetPtr, NewARLookupPath, AssetPathMap)
1697   Объявляет — IAssetRegistry& LocalAssetRegistry = GetAssetRegistry();
1698   Объявляет — FPrimaryAssetId SavedId = NewAssetData.GetPrimaryAssetId();
1699   Объявляет — FPrimaryAssetId ObjectPathId = LocalAssetRegistry.GetAssetByObjectPath(NewARLookupPath, true).GetPrimaryAssetId();
1700   Если (SavedId != PrimaryAssetId || (ObjectPathId.IsValid() && SavedId != ObjectPathId))
1702     Вызывает LocalAssetRegistry.SetPrimaryAssetIdForObjectPath(NewARLookupPath, PrimaryAssetId)
1705   Если (NewAssetData.TaggedAssetBundles)
1707     Вызывает CachedAssetBundles.Add(PrimaryAssetId, NewAssetData.TaggedAssetBundles)
1709     Ветка препроцессора — #if WITH_EDITOR
1710       Если (GIsEditor)
1716         Если (!TypeData.Info.bIsEditorOnly)
1718           Объявляет — TArray<FTopLevelAssetPath>& Paths = AssetBundlePathsForPackage.FindOrAdd(NewAssetData.PackageName);
1719           Вызывает Paths.Empty()
1720           Перебор — for (const FAssetBundleEntry& Entry : NewAssetData.TaggedAssetBundles->Bundles)
1722             Вызывает Paths.Append(Entry.AssetPaths)
1724           Вызывает Paths.Sort([](const FTopLevelAssetPath& A, const FTopLevelAssetPath& B) { return A.CompareFast(B) < 0; })
1725           Вызывает Paths.SetNum(Algo::Unique(Paths))
1730   Иначе
1730     Если (OldData)
1732       Вызывает CachedAssetBundles.Remove(PrimaryAssetId)
1735 Возвращает true
```

<a id="sym-1316745"></a>

## UAssetManager::TryUpdateCachedAssetData::__anonff18fbd30602

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1724 · function

```
UAssetManager::TryUpdateCachedAssetData::__anonff18fbd30602(const FTopLevelAssetPath& A, const FTopLevelAssetPath& B)
```

Лямбда AST · строки 1724–1724

```
1724 Захват лямбды — []
1724 Возвращает A.CompareFast(B) < 0
```

<a id="sym-1316746"></a>

## UAssetManager::ScanPathForPrimaryAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1738 · function

```
int32 UAssetManager::ScanPathForPrimaryAssets(FPrimaryAssetType PrimaryAssetType,const FString & Path,UClass * BaseClass,bool bHasBlueprintClasses,bool bIsEditorOnly,bool bForceSynchronousScan)
```

Возвращает результат ScanPathsForPrimaryAssets с аргументами PrimaryAssetType, TArray<FString>{Path}, BaseClass, bHasBlueprintClasses, bIsEditorOnly, bForceSynchronousScan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1738–1741

```
1740 Возвращает ScanPathsForPrimaryAssets(PrimaryAssetType, TArray<FString>{Path}, BaseClass, bHasBlueprintClasses, bIsEditorOnly, bForceSynchronousScan)
```

<a id="sym-1316747"></a>

## UAssetManager::AddDynamicAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1743 · function

```
bool UAssetManager::AddDynamicAsset(const FPrimaryAssetId & PrimaryAssetId,const FSoftObjectPath & AssetPath,const FAssetBundleData & BundleData)
```

AST · строки 1743–1797

```
1745 Если (!ensure(PrimaryAssetId.IsValid()))
1747   Возвращает false
1750 Если (!ensure(AssetPath.IsNull() || AssetPath.IsAsset()))
1752   Возвращает false
1755 Объявляет — FPrimaryAssetType PrimaryAssetType = PrimaryAssetId.PrimaryAssetType;
1756 Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
1758 Если (!FoundType)
1760   Объявляет — TSharedPtr<FPrimaryAssetTypeData> NewAsset = MakeShareable(new FPrimaryAssetTypeData());
1761   Записывает в NewAsset->Info.PrimaryAssetType значение PrimaryAssetType
1762   Записывает в NewAsset->Info.bIsDynamicAsset значение true
1764   Записывает в FoundType значение &AssetTypeMap.Add(PrimaryAssetType, NewAsset.ToSharedRef())
1768 Вызывает check(FoundType)
1770 Объявляет — FPrimaryAssetTypeData& TypeData = FoundType->Get();
1773 Если (!ensure(TypeData.Info.bIsDynamicAsset))
1775   Возвращает false
1778 Объявляет — const FPrimaryAssetData* OldData = TypeData.GetAssets().Find(PrimaryAssetId.PrimaryAssetName);
1779 Если (OldData && OldData->GetAssetPtr().ToSoftObjectPath() != AssetPath)
1781   Вызывает UE_LOGF(LogAssetManager, Warning, "AddDynamicAsset on %ls called with conflicting path. Path %ls is replacing path %ls", *PrimaryAssetId.ToString(), *OldData->GetAssetPtr().ToString(), *AssetPath.ToString())
1785 Если (BundleData.Bundles.Num() > 0)
1787   Вызывает TypeData.FindOrAddAsset(PrimaryAssetId.PrimaryAssetName, FSoftObjectPtr(AssetPath), AssetPath, AssetPathMap)
1788   Вызывает CachedAssetBundles.Add(PrimaryAssetId, MakeShared<FAssetBundleData, ESPMode::ThreadSafe>(BundleData))
1790 Иначе
1790   Если (OldData)
1792     Вызывает CachedAssetBundles.Remove(PrimaryAssetId)
1793     Вызывает TypeData.RemoveAsset(PrimaryAssetId.PrimaryAssetName, AssetPathMap)
1796 Возвращает true
```

<a id="sym-1316748"></a>

## UAssetManager::RecursivelyExpandBundleData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1799 · function

```
void UAssetManager::RecursivelyExpandBundleData(FAssetBundleData & BundleData) const
```

AST · строки 1799–1838

```
1801 Объявляет — TArray<FTopLevelAssetPath> ReferencesToExpand;
1802 Объявляет — TSet<FName> FoundBundleNames;
1804 Перебор — for (const FAssetBundleEntry& Entry : BundleData.Bundles)
1806   Вызывает FoundBundleNames.Add(Entry.BundleName)
1808   Перебор — for (const FTopLevelAssetPath& Reference : Entry.AssetPaths)
1810     Вызывает ReferencesToExpand.AddUnique(Reference)
1815 Цикл — for (int32 i = 0; i < ReferencesToExpand.Num(); i++)
1817   Объявляет — FPrimaryAssetId FoundId = GetPrimaryAssetIdForPath(FSoftObjectPath(ReferencesToExpand[i]));
1818   Объявляет — TArray<FAssetBundleEntry> FoundEntries;
1820   Если (FoundId.IsValid() && GetAssetBundleEntries(FoundId, FoundEntries))
1822     Перебор — for (const FAssetBundleEntry& FoundEntry : FoundEntries)
1825       Если (FoundBundleNames.Contains(FoundEntry.BundleName))
1827         Вызывает BundleData.AddBundleAssets(FoundEntry.BundleName, FoundEntry.AssetPaths)
1829         Перебор — for (const FTopLevelAssetPath& FoundReference : FoundEntry.AssetPaths)
1832           Вызывает ReferencesToExpand.AddUnique(FoundReference)
```

<a id="sym-1316749"></a>

## UAssetManager::SetPrimaryAssetTypeRules

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1840 · function

```
void UAssetManager::SetPrimaryAssetTypeRules(FPrimaryAssetType PrimaryAssetType,const FPrimaryAssetRules & Rules)
```

AST · строки 1840–1849

```
1843 Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
1845 Если (ensure(FoundType))
1847   Записывает в (*FoundType)->Info.Rules значение Rules
```

<a id="sym-1316750"></a>

## UAssetManager::SetPrimaryAssetRules

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1851 · function

```
void UAssetManager::SetPrimaryAssetRules(FPrimaryAssetId PrimaryAssetId,const FPrimaryAssetRules & Rules)
```

AST · строки 1851–1864

```
1853 Объявляет — static FPrimaryAssetRules DefaultRules;
1854 Вызывает LLM_SCOPE_BYTAG(AssetManager)
1856 Объявляет — FPrimaryAssetRulesExplicitOverride ExplicitRules;
1857 Записывает в ExplicitRules.Rules значение Rules
1858 Записывает в ExplicitRules.bOverridePriority значение (Rules.Priority != DefaultRules.Priority)
1859 Записывает в ExplicitRules.bOverrideApplyRecursively значение (Rules.bApplyRecursively != DefaultRules.bApplyRecursively)
1860 Записывает в ExplicitRules.bOverrideChunkId значение (Rules.ChunkId != DefaultRules.ChunkId)
1861 Записывает в ExplicitRules.bOverrideCookRule значение (Rules.CookRule != DefaultRules.CookRule)
1863 Вызывает SetPrimaryAssetRulesExplicitly(PrimaryAssetId, ExplicitRules)
```

<a id="sym-1316751"></a>

## UAssetManager::SetPrimaryAssetRulesExplicitly

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1866 · function

```
void UAssetManager::SetPrimaryAssetRulesExplicitly(FPrimaryAssetId PrimaryAssetId,const FPrimaryAssetRulesExplicitOverride & ExplicitRules)
```

AST · строки 1866–1882

```
1868 Если (!ExplicitRules.HasAnyOverride())
1870   Вызывает AssetRuleOverrides.Remove(PrimaryAssetId)
1872 Иначе
1874   Если (!GIsEditor && AssetRuleOverrides.Find(PrimaryAssetId))
1876     Вызывает UE_LOGF(LogAssetManager, Error, "Duplicate Rule overrides found for asset %ls!", *PrimaryAssetId.ToString())
1879   Вызывает AssetRuleOverrides.Add(PrimaryAssetId, ExplicitRules)
1881 Записывает в bIsManagementDatabaseCurrent значение false
```

<a id="sym-1316752"></a>

## UAssetManager::GetPrimaryAssetRules

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1884 · function

```
FPrimaryAssetRules UAssetManager::GetPrimaryAssetRules(FPrimaryAssetId PrimaryAssetId) const
```

AST · строки 1884–1911

```
1886 Объявляет — FPrimaryAssetRules Result;
1889 Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetId.PrimaryAssetType);
1891 Если (FoundType)
1893   Записывает в Result значение (*FoundType)->Info.Rules
1896   Объявляет — const FPrimaryAssetRulesExplicitOverride* FoundRulesOverride = AssetRuleOverrides.Find(PrimaryAssetId);
1898   Если (FoundRulesOverride)
1900     Вызывает FoundRulesOverride->OverrideRulesExplicitly(Result)
1903   Если (Result.Priority < 0)
1906     Записывает в Result.Priority значение 1
1910 Возвращает Result
```

<a id="sym-1316753"></a>

## UAssetManager::GetPrimaryAssetData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1913 · function

```
bool UAssetManager::GetPrimaryAssetData(const FPrimaryAssetId & PrimaryAssetId,FAssetData & AssetData) const
```

AST · строки 1913–1928

```
1915 Объявляет — const FPrimaryAssetData* NameData = GetNameData(PrimaryAssetId);
1917 Если (NameData)
1919   Объявляет — FAssetData CachedAssetData = GetAssetRegistry().GetAssetByObjectPath(NameData->GetARLookupPath(), bIncludeOnlyOnDiskAssets);
1921   Если (CachedAssetData.IsValid())
1923     Записывает в AssetData значение MoveTemp(CachedAssetData)
1924     Возвращает true
1927 Возвращает false
```

<a id="sym-1316754"></a>

## UAssetManager::GetPrimaryAssetDataList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1930 · function

```
bool UAssetManager::GetPrimaryAssetDataList(FPrimaryAssetType PrimaryAssetType,TArray<FAssetData> & AssetDataList) const
```

AST · строки 1930–1953

```
1932 Объявляет — IAssetRegistry& Registry = GetAssetRegistry();
1933 Объявляет — bool bAdded = false;
1934 Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
1936 Если (FoundType)
1938   Объявляет — const FPrimaryAssetTypeData& TypeData = FoundType->Get();
1940   Перебор — for (const TPair<FName, FPrimaryAssetData>& Pair : TypeData.GetAssets())
1942     Объявляет — FAssetData CachedAssetData = Registry.GetAssetByObjectPath(Pair.Value.GetARLookupPath(), bIncludeOnlyOnDiskAssets);
1944     Если (CachedAssetData.IsValid())
1946       Записывает в bAdded значение true
1947       Вызывает AssetDataList.Add(MoveTemp(CachedAssetData))
1952 Возвращает bAdded
```

<a id="sym-1316755"></a>

## UAssetManager::GetPrimaryAssetObject

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1955 · function

```
UObject * UAssetManager::GetPrimaryAssetObject(const FPrimaryAssetId & PrimaryAssetId) const
```

AST · строки 1955–1965

```
1957 Объявляет — const FPrimaryAssetData* NameData = GetNameData(PrimaryAssetId);
1959 Если (NameData)
1961   Возвращает NameData->GetAssetPtr().Get()
1964 Возвращает nullptr
```

<a id="sym-1316756"></a>

## UAssetManager::GetPrimaryAssetObjectList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1967 · function

```
bool UAssetManager::GetPrimaryAssetObjectList(FPrimaryAssetType PrimaryAssetType,TArray<UObject * > & ObjectList) const
```

AST · строки 1967–1989

```
1969 Объявляет — bool bAdded = false;
1970 Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
1972 Если (FoundType)
1974   Объявляет — const FPrimaryAssetTypeData& TypeData = FoundType->Get();
1976   Перебор — for (const TPair<FName, FPrimaryAssetData>& Pair : TypeData.GetAssets())
1978     Объявляет — UObject* FoundObject = Pair.Value.GetAssetPtr().Get();
1980     Если (FoundObject)
1982       Вызывает ObjectList.Add(FoundObject)
1983       Записывает в bAdded значение true
1988 Возвращает bAdded
```

<a id="sym-1316757"></a>

## UAssetManager::GetPrimaryAssetPath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 1991 · function

```
FSoftObjectPath UAssetManager::GetPrimaryAssetPath(const FPrimaryAssetId & PrimaryAssetId) const
```

AST · строки 1991–2000

```
1993 Объявляет — const FPrimaryAssetData* NameData = GetNameData(PrimaryAssetId);
1995 Если (NameData)
1997   Возвращает NameData->GetAssetPtr().ToSoftObjectPath()
1999 Возвращает FSoftObjectPath()
```

<a id="sym-1316758"></a>

## UAssetManager::GetPrimaryAssetPathList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2002 · function

```
bool UAssetManager::GetPrimaryAssetPathList(FPrimaryAssetType PrimaryAssetType,TArray<FSoftObjectPath> & AssetPathList) const
```

AST · строки 2002–2021

```
2004 Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
2006 Если (FoundType)
2008   Объявляет — const FPrimaryAssetTypeData& TypeData = FoundType->Get();
2010   Перебор — for (const TPair<FName, FPrimaryAssetData>& Pair : TypeData.GetAssets())
2012     Объявляет — const FSoftObjectPtr& AssetPtr = Pair.Value.GetAssetPtr();
2013     Если (!AssetPtr.IsNull())
2015       Вызывает AssetPathList.AddUnique(AssetPtr.ToSoftObjectPath())
2020 Возвращает AssetPathList.Num() > 0
```

<a id="sym-1316759"></a>

## UAssetManager::GetPrimaryAssetIdForObject

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2023 · function

```
FPrimaryAssetId UAssetManager::GetPrimaryAssetIdForObject(UObject * Object) const
```

AST · строки 2023–2027

```
2026 Возвращает GetPrimaryAssetIdForPath(FSoftObjectPath(Object))
```

<a id="sym-1316760"></a>

## UAssetManager::GetPrimaryAssetIdForData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2029 · function

```
FPrimaryAssetId UAssetManager::GetPrimaryAssetIdForData(const FAssetData & AssetData) const
```

AST · строки 2029–2032

```
2031 Возвращает GetPrimaryAssetIdForPath(GetAssetPathForData(AssetData))
```

<a id="sym-1316761"></a>

## UAssetManager::GetPrimaryAssetIdForPath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2034 · function

```
FPrimaryAssetId UAssetManager::GetPrimaryAssetIdForPath(const FSoftObjectPath & ObjectPath) const
```

AST · строки 2034–2055

```
2036 Объявляет — const FPrimaryAssetId* FoundIdentifier = AssetPathMap.Find(ObjectPath);
2039 Если (!FoundIdentifier)
2041   Объявляет — FSoftObjectPath RedirectedPath = GetRedirectedAssetPath(ObjectPath);
2043   Если (!RedirectedPath.IsNull())
2045     Записывает в FoundIdentifier значение AssetPathMap.Find(RedirectedPath)
2049 Если (FoundIdentifier)
2051   Возвращает *FoundIdentifier
2054 Возвращает FPrimaryAssetId()
```

<a id="sym-1316762"></a>

## UAssetManager::GetPrimaryAssetIdForPackage

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2057 · function

```
FPrimaryAssetId UAssetManager::GetPrimaryAssetIdForPackage(FName PackagePath) const
```

AST · строки 2057–2085

```
2059 Объявляет — FString PackageString = PackagePath.ToString();
2060 Объявляет — FString AssetName = FPackageName::GetShortName(PackageString);
2062 Объявляет — FPrimaryAssetId FoundId;
2063 Объявляет — FSoftObjectPath PossibleAssetPath(FString::Printf(TEXT("%s.%s"), *PackageString, *AssetName));
2066 Если (PossibleAssetPath.IsValid())
2068   Записывает в FoundId значение GetPrimaryAssetIdForPath(PossibleAssetPath)
2070   Если (FoundId.IsValid())
2072     Возвращает FoundId
2077 Записывает в PossibleAssetPath значение FSoftObjectPath(FString::Printf(TEXT("%s.%s_C"), *PackageString, *AssetName))
2079 Если (PossibleAssetPath.IsValid())
2081   Записывает в FoundId значение GetPrimaryAssetIdForPath(PossibleAssetPath)
2084 Возвращает FoundId
```

<a id="sym-1316763"></a>

## UAssetManager::ExtractPrimaryAssetIdFromData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2087 · function

```
FPrimaryAssetId UAssetManager::ExtractPrimaryAssetIdFromData(const FAssetData & AssetData,FPrimaryAssetType SuggestedType) const
```

AST · строки 2087–2132

```
2089 Объявляет — FPrimaryAssetId FoundId = AssetData.GetPrimaryAssetId();
2091 Если (!FoundId.IsValid() && SuggestedType.IsValid())
2093   Если (AssetData.PackageFlags & PKG_ContainsMap)
2099     Если (FPackageName::IsUnderGeneratedPackageSubPath(WriteToString<256>(AssetData.PackageName)))
2101       Возвращает FPrimaryAssetId(UAssetManager::SuppressionType, AssetData.PackageName)
2105   Объявляет — FName SuggestedAssetName = AssetData.AssetName;
2106   Если (SuggestedType == MapType)
2109     Записывает в SuggestedAssetName значение AssetData.PackageName
2112   Если (bShouldGuessTypeAndName)
2114     Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(SuggestedType);
2116     Если (ensure(FoundType))
2119       Объявляет — FPrimaryAssetId OldID = GetPrimaryAssetIdForPath(GetAssetPathForData(AssetData));
2121       Если (OldID.IsValid())
2123         Возвращает OldID
2126       Возвращает FPrimaryAssetId(SuggestedType, SuggestedAssetName)
2131 Возвращает FoundId
```

<a id="sym-1316764"></a>

## UAssetManager::GetPrimaryAssetIdList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2134 · function

```
bool UAssetManager::GetPrimaryAssetIdList(FPrimaryAssetType PrimaryAssetType,TArray<FPrimaryAssetId> & PrimaryAssetIdList,EAssetManagerFilter Filter) const
```

AST · строки 2134–2152

```
2136 Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
2138 Если (FoundType)
2140   Объявляет — const FPrimaryAssetTypeData& TypeData = FoundType->Get();
2142   Перебор — for (const TPair<FName, FPrimaryAssetData>& Pair : TypeData.GetAssets())
2144     Если ((!(Filter & EAssetManagerFilter::UnloadedOnly)) || ((Pair.Value.CurrentState.GetBundleNames().Num() == 0) && (Pair.Value.PendingState.GetBundleNames().Num() == 0)))
2146       Вызывает PrimaryAssetIdList.Add(FPrimaryAssetId(PrimaryAssetType, Pair.Key))
2151 Возвращает PrimaryAssetIdList.Num() > 0
```

<a id="sym-1316765"></a>

## UAssetManager::GetPrimaryAssetTypeInfo

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2154 · function

```
bool UAssetManager::GetPrimaryAssetTypeInfo(FPrimaryAssetType PrimaryAssetType,FPrimaryAssetTypeInfo & AssetTypeInfo) const
```

AST · строки 2154–2166

```
2156 Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
2158 Если (FoundType)
2160   Записывает в AssetTypeInfo значение (*FoundType)->Info
2162   Возвращает true
2165 Возвращает false
```

<a id="sym-1316766"></a>

## UAssetManager::GetPrimaryAssetTypeInfoList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2168 · function

```
void UAssetManager::GetPrimaryAssetTypeInfoList(TArray<FPrimaryAssetTypeInfo> & AssetTypeInfoList) const
```

AST · строки 2168–2176

```
2170 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
2172   Объявляет — const FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
2174   Вызывает AssetTypeInfoList.Add(TypeData.Info)
```

<a id="sym-1316767"></a>

## UAssetManager::GetPrimaryAssetsInPath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2178 · function

```
void UAssetManager::GetPrimaryAssetsInPath(FPrimaryAssetType PrimaryAssetType,FStringView Path,TArray<FPrimaryAssetId> & PrimaryAssetIdList) const
```

AST · строки 2178–2193

```
2180 Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetType);
2181 Если (FoundType)
2183   Объявляет — const FPrimaryAssetTypeData& TypeData = FoundType->Get();
2184   Перебор — for (const TPair<FName, FPrimaryAssetData>& Pair : TypeData.GetAssets())
2186     Объявляет — FNameBuilder PackageName(Pair.Value.GetAssetPtr().GetLongPackageFName());
2187     Если (PackageName.ToView().StartsWith(Path))
2189       Вызывает PrimaryAssetIdList.Add(FPrimaryAssetId(PrimaryAssetType, Pair.Key))
```

<a id="sym-1316768"></a>

## UAssetManager::ChangeBundleStateForPrimaryAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2195 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::ChangeBundleStateForPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToChange,const TArray<FName> & AddBundles,const TArray<FName> & RemoveBundles,bool bRemoveAllBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location)
```

AST · строки 2195–2366

```
2203 Объявляет — TArray<TSharedPtr<FStreamableHandle> > AllHandles;
2204 Объявляет — int32 MoviePlayerNumAssets = 0;
2205 Перебор — for (const FPrimaryAssetId& PrimaryAssetId : AssetsToChange)
2207   Операция — MoviePlayerNumAssets++
2209   Если (MoviePlayerNumAssets >= 500)
2211     Записывает в MoviePlayerNumAssets значение 0
2212     Вызывает FMoviePlayerProxy::BlockingTick()
2215   Объявляет — FPrimaryAssetData* NameData = GetNameData(PrimaryAssetId);
2217   Если (NameData)
2219     Вызывает FPlatformMisc::PumpEssentialAppMessages()
2224     Объявляет — TArray<FName, TInlineAllocator<32>> NewBundleState;
2226     Если (!bRemoveAllBundles)
2228       Записывает в NewBundleState значение NameData->PendingState.IsValid() ? NameData->PendingState.GetBundleNames() : NameData->CurrentState.GetBundleNames()
2230       Перебор — for (const FName& RemoveBundle : RemoveBundles)
2232         Вызывает NewBundleState.Remove(RemoveBundle)
2236     Перебор — for (const FName& AddBundle : AddBundles)
2238       Вызывает NewBundleState.AddUnique(AddBundle)
2241     Вызывает NewBundleState.Sort(FNameLexicalLess())
2244     Если (NameData->PendingState.IsValid())
2246       Если (NameData->PendingState.IsSame(NewBundleState, LoadParams.DownloadParams))
2249         Вызывает AllHandles.Add(NameData->PendingState.GetHandle())
2250         Переходит к следующей итерации — continue;
2254       Объявляет — constexpr const bool bCancelHandle = true;
2255       Вызывает NameData->PendingState.Reset(bCancelHandle)
2257     Иначе
2257       Если (NameData->CurrentState.IsValid() && NameData->CurrentState.IsSame(NewBundleState, LoadParams.DownloadParams))
2260         Переходит к следующей итерации — continue;
2263     Объявляет — TArray<FSoftObjectPath> PathsToLoad;
2266     Объявляет — const FSoftObjectPath& AssetPath = NameData->GetAssetPtr().ToSoftObjectPath();
2268     Если (!AssetPath.IsNull())
2271       Вызывает PathsToLoad.Add(AssetPath)
2274     Перебор — for (const FName& BundleName : NewBundleState)
2276       Объявляет — FAssetBundleEntry Entry = GetAssetBundleEntry(PrimaryAssetId, BundleName);
2278       Если (Entry.IsValid())
2280         Перебор — for (const FTopLevelAssetPath& Path : Entry.AssetPaths)
2282           Вызывает PathsToLoad.AddUnique(FSoftObjectPath(Path))
2285       Иначе
2287         Вызывает UE_LOGF(LogAssetManager, Verbose, "ChangeBundleStateForPrimaryAssets: No assets for bundle %ls::%ls", *PrimaryAssetId.ToString(), *BundleName.ToString())
2291     Если (PathsToLoad.Num() == 0)
2294       Вызывает NameData->CurrentState.SetState({}, NewBundleState, LoadParams.DownloadParams)
2295       Переходит к следующей итерации — continue;
2298     Объявляет — TStringBuilder<1024> DebugName;
2299     Вызывает PrimaryAssetId.AppendString(DebugName)
2301     Если (NewBundleState.Num() > 0)
2303       Операция — DebugName << TEXT(" (")
2305       Цикл — for (int32 Index = 0; Index < NewBundleState.Num(); Index++)
2307         Если (Index > 0)
2309           Операция — DebugName << TEXT(", ")
2311         Вызывает NewBundleState[Index].AppendString(DebugName)
2314       Операция — DebugName << TEXT(")")
2317     Объявляет — FAssetManagerLoadParams AssetListLoadParams;
2318     Записывает в AssetListLoadParams.Priority значение LoadParams.Priority
2319     Записывает в AssetListLoadParams.DownloadParams значение CopyTemp(LoadParams.DownloadParams)
2321     Объявляет — TSharedPtr<FStreamableHandle> NewHandle = LoadAssetList(MoveTemp(PathsToLoad), MoveTemp(AssetListLoadParams), FString(DebugName), CopyTemp(Location));
2322     Если (NewHandle && !NewHandle->HasLoadCompleted())
2328       Вызывает NameData->PendingState.SetState(NewHandle, NewBundleState, LoadParams.DownloadParams)
2330       Вызывает NewHandle->BindCompleteDelegate(FStreamableDelegateWithHandle::CreateUObject(this, &UAssetManager::OnAssetStateChangeCompleted, PrimaryAssetId))
2331       Вызывает NewHandle->BindCancelDelegate(FStreamableDelegateWithHandle::CreateUObject(this, &UAssetManager::OnAssetStateChangeCompleted, PrimaryAssetId))
2333     Иначе
2336       Вызывает NameData->PendingState.SetState({}, NewBundleState, LoadParams.DownloadParams)
2338       Вызывает OnAssetStateChangeCompleted(NewHandle, PrimaryAssetId)
2341     Если (!NewHandle.IsValid())
2344       Переходит к следующей итерации — continue;
2347     Вызывает AllHandles.Add(NewHandle)
2349   Иначе
2351     Вызывает WarnAboutInvalidPrimaryAsset(PrimaryAssetId, TEXT("ChangeBundleStateForPrimaryAssets failed to find NameData"))
2355 Объявляет — FStreamableAsyncLoadParams CombinedHandleParams;
2356 Записывает в CombinedHandleParams.OnComplete значение MoveTemp(LoadParams.OnComplete)
2357 Записывает в CombinedHandleParams.OnCancel значение MoveTemp(LoadParams.OnCancel)
2358 Записывает в CombinedHandleParams.OnUpdate значение MoveTemp(LoadParams.OnUpdate)
2360 Возвращает StreamableManager.CreateCombinedHandle( AllHandles, FStreamableHandle::HandleDebugName_CombinedHandle, EStreamableManagerCombinedHandleOptions::None, MoveTemp(CombinedHandleParams), CopyTemp(Location))
```

<a id="sym-1316769"></a>

## UAssetManager::ChangeBundleStateForMatchingPrimaryAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2368 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::ChangeBundleStateForMatchingPrimaryAssets(const TArray<FName> & NewBundles,const TArray<FName> & OldBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location)
```

AST · строки 2368–2381

```
2370 Объявляет — TArray<FPrimaryAssetId> AssetsToChange;
2372 Если (GetPrimaryAssetsWithBundleState(AssetsToChange, TArray<FPrimaryAssetType>(), OldBundles))
2375   Возвращает ChangeBundleStateForPrimaryAssets(AssetsToChange, NewBundles, OldBundles, false, MoveTemp(LoadParams), MoveTemp(Location))
2379 Вызывает FStreamableHandle::ExecuteDelegate(MoveTemp(LoadParams.OnComplete))
2380 Возвращает nullptr
```

<a id="sym-1316770"></a>

## UAssetManager::GetPrimaryAssetLoadSet

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2383 · function

```
bool UAssetManager::GetPrimaryAssetLoadSet(TSet<FSoftObjectPath> & OutAssetLoadSet,const FPrimaryAssetId & PrimaryAssetId,const TArray<FName> & LoadBundles,bool bLoadRecursive) const
```

AST · строки 2383–2389

```
2385 Объявляет — TArray<FSoftObjectPath> Array;
2386 Объявляет — bool bReturnValue = GetPrimaryAssetLoadList(Array, PrimaryAssetId, LoadBundles, bLoadRecursive, false);
2387 Вызывает OutAssetLoadSet.Append(Array)
2388 Возвращает bReturnValue
```

<a id="sym-1316771"></a>

## UAssetManager::GetPrimaryAssetLoadList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2391 · function

```
bool UAssetManager::GetPrimaryAssetLoadList(TArray<FSoftObjectPath> & OutAssetLoadList,const FPrimaryAssetId & PrimaryAssetId,const TArray<FName> & LoadBundles,bool bLoadRecursive,bool bEnsureUniqueness) const
```

AST · строки 2391–2448

```
2393 Объявляет — const FPrimaryAssetData* NameData = GetNameData(PrimaryAssetId);
2394 Если (NameData)
2397   Объявляет — const FSoftObjectPath& AssetPath = NameData->GetAssetPtr().ToSoftObjectPath();
2398   Если (!AssetPath.IsNull())
2401     Если (bEnsureUniqueness)
2403       Вызывает OutAssetLoadList.AddUnique(AssetPath)
2405     Иначе
2407       Вызывает OutAssetLoadList.Add(AssetPath)
2412   Объявляет — FAssetBundleData TempBundleData;
2413   Перебор — for (const FName& BundleName : LoadBundles)
2415     Объявляет — FAssetBundleEntry Entry = GetAssetBundleEntry(PrimaryAssetId, BundleName);
2417     Если (Entry.IsValid())
2419       Вызывает TempBundleData.Bundles.Add(Entry)
2423   Если (bLoadRecursive)
2425     Вызывает RecursivelyExpandBundleData(TempBundleData)
2428   Перебор — for (const FAssetBundleEntry& Entry : TempBundleData.Bundles)
2430     Перебор — for (const FTopLevelAssetPath& Path : Entry.AssetPaths)
2432       Если (bEnsureUniqueness)
2434         Вызывает OutAssetLoadList.AddUnique(FSoftObjectPath(Path))
2436       Иначе
2438         Вызывает OutAssetLoadList.Add(FSoftObjectPath(Path))
2443 Иначе
2445   Вызывает WarnAboutInvalidPrimaryAsset(PrimaryAssetId, TEXT("GetPrimaryAssetLoadList failed to find NameData"))
2447 Возвращает NameData != nullptr
```

<a id="sym-1316772"></a>

## UAssetManager::PreloadPrimaryAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2450 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::PreloadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,bool bLoadRecursive,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location)
```

AST · строки 2450–2462

```
2452 Объявляет — TStringBuilder<256> DebugValid;
2453 Объявляет — TStringBuilder<256> DebugInvalid;
2455 Объявляет — TArray<FSoftObjectPath> PathsToLoad = UE::AssetManager::Private::GetPreloadPrimaryAssetsLoadList(this, AssetsToLoad, LoadBundles, bLoadRecursive, DebugValid, DebugInvalid);
2457 Объявляет — TSharedPtr<FStreamableHandle> ReturnHandle = LoadAssetList(MoveTemp(PathsToLoad), MoveTemp(LoadParams), FString(*DebugValid), MoveTemp(Location));
2459 Вызывает ensureMsgf(ReturnHandle.IsValid(), TEXT("Requested preload of Primary Assets failed: %s"), *DebugInvalid)
2461 Возвращает ReturnHandle
```

<a id="sym-1316773"></a>

## UAssetManager::PredownloadPrimaryAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2464 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::PredownloadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,bool bLoadRecursive,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location)
```

AST · строки 2464–2476

```
2466 Объявляет — TStringBuilder<256> DebugValid;
2467 Объявляет — TStringBuilder<256> DebugInvalid;
2469 Объявляет — TArray<FSoftObjectPath> PathsToLoad = UE::AssetManager::Private::GetPreloadPrimaryAssetsLoadList(this, AssetsToLoad, LoadBundles, bLoadRecursive, DebugValid, DebugInvalid);
2471 Объявляет — TSharedPtr<FStreamableHandle> ReturnHandle = DownloadAssetList(MoveTemp(PathsToLoad), MoveTemp(LoadParams), FString(*DebugValid), MoveTemp(Location));
2473 Вызывает ensureMsgf(ReturnHandle.IsValid(), TEXT("Requested predownload of Primary Assets failed: %s"), *DebugInvalid)
2475 Возвращает TSharedPtr<FStreamableHandle>()
```

<a id="sym-1316774"></a>

## UAssetManager::OnAssetStateChangeCompleted

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2478 · function

```
void UAssetManager::OnAssetStateChangeCompleted(TSharedPtr<FStreamableHandle> BoundHandle,FPrimaryAssetId PrimaryAssetId)
```

AST · строки 2478–2530

```
2480 Объявляет — FPrimaryAssetData* NameData = GetNameData(PrimaryAssetId);
2482 Если (NameData)
2484   Если (!ensureAlwaysMsgf(BoundHandle.IsValid(), TEXT("Received null handle for asset load request (%s)!"), *PrimaryAssetId.ToString()))
2487     Вызывает NameData->PendingState.Reset(true)
2488     Завершает вызов без значения
2491   Если (!NameData->PendingState.GetHandle().IsValid() || NameData->PendingState.GetHandle() == BoundHandle)
2494     Если (BoundHandle->HasError())
2496       Объявляет — const ::StreamableManager::FAdditionalContext* AdditionalContext = BoundHandle->GetError()->GetErrorContext<::StreamableManager::FAdditionalContext>();
2498       Если (AdditionalContext)
2500         Вызывает UE_LOGF(LogAssetManager, Warning, "OnAssetStateChangeCompleted: Received error (%ls) loading asset! Primary asset id:(%ls) erroring asset:%ls", *BoundHandle->GetError()->GetErrorMessage(true).ToString(), *PrimaryAssetId.ToString(), *AdditionalContext->MissingObject)
2502       Иначе
2504         Вызывает UE_LOGF(LogAssetManager, Warning, "OnAssetStateChangeCompleted: Received error (%ls) loading asset! Primary asset id:(%ls)", *BoundHandle->GetError()->GetErrorMessage(true).ToString(), *PrimaryAssetId.ToString())
2508     Иначе
2508       Если (BoundHandle->WasCanceled())
2510         Вызывает UE_LOGF(LogAssetManager, Verbose, "OnAssetStateChangeCompleted: Request was canceled (%ls)", *PrimaryAssetId.ToString())
2512       Иначе
2514         Вызывает NameData->CurrentState.MoveStateFrom(BoundHandle, MoveTemp(NameData->PendingState))
2516         Вызывает NotifyOnAssetStateChangeCompleted(PrimaryAssetId)
2519     Вызывает NameData->PendingState.Reset(false)
2521   Иначе
2521     Если (NameData->PendingState.GetHandle().IsValid())
2523       Вызывает UE_LOGF(LogAssetManager, Verbose, "OnAssetStateChangeCompleted: Received after pending data changed, ignoring (%ls)", *PrimaryAssetId.ToString())
2526 Иначе
2528   Вызывает UE_LOGF(LogAssetManager, Error, "OnAssetStateChangeCompleted: Received for invalid asset! (%ls)", *PrimaryAssetId.ToString())
```

<a id="sym-1316775"></a>

## UAssetManager::LoadPrimaryAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2532 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location)
```

AST · строки 2532–2535

```
2534 Возвращает ChangeBundleStateForPrimaryAssets(AssetsToLoad, LoadBundles, TArray<FName>(), true, MoveTemp(LoadParams), MoveTemp(Location))
```

<a id="sym-1316776"></a>

## UAssetManager::LoadPrimaryAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2537 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAsset(const FPrimaryAssetId & AssetToLoad,const TArray<FName> & LoadBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location)
```

AST · строки 2537–2540

```
2539 Возвращает LoadPrimaryAssets(TArray<FPrimaryAssetId>{AssetToLoad}, LoadBundles, MoveTemp(LoadParams), MoveTemp(Location))
```

<a id="sym-1316777"></a>

## UAssetManager::LoadPrimaryAssetsWithType

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2542 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAssetsWithType(FPrimaryAssetType PrimaryAssetType,const TArray<FName> & LoadBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location)
```

AST · строки 2542–2547

```
2544 Объявляет — TArray<FPrimaryAssetId> Assets;
2545 Вызывает GetPrimaryAssetIdList(PrimaryAssetType, Assets)
2546 Возвращает LoadPrimaryAssets(Assets, LoadBundles, MoveTemp(LoadParams), MoveTemp(Location))
```

<a id="sym-1316778"></a>

## UAssetManager::GetPrimaryAssetHandle

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2549 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::GetPrimaryAssetHandle(const FPrimaryAssetId & PrimaryAssetId,bool bForceCurrent,TArray<FName> * Bundles) const
```

AST · строки 2549–2565

```
2551 Объявляет — const FPrimaryAssetData* NameData = GetNameData(PrimaryAssetId);
2553 Если (!NameData)
2555   Возвращает nullptr
2558 Объявляет — const FPrimaryAssetLoadState& LoadState = (bForceCurrent || !NameData->PendingState.IsValid()) ? NameData->CurrentState : NameData->PendingState;
2560 Если (Bundles)
2562   Записывает в *Bundles значение LoadState.GetBundleNames()
2564 Возвращает LoadState.GetHandle()
```

<a id="sym-1316779"></a>

## UAssetManager::GetPrimaryAssetsWithBundleState

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2567 · function

```
bool UAssetManager::GetPrimaryAssetsWithBundleState(TArray<FPrimaryAssetId> & PrimaryAssetList,const TArray<FPrimaryAssetType> & ValidTypes,const TArray<FName> & RequiredBundles,const TArray<FName> & ExcludedBundles,bool bForceCurrent) const
```

AST · строки 2567–2623

```
2569 Объявляет — bool bFoundAny = false;
2571 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
2573   Если (ValidTypes.Num() > 0 && !ValidTypes.Contains(FPrimaryAssetType(TypePair.Key)))
2576     Переходит к следующей итерации — continue;
2579   Объявляет — const FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
2581   Перебор — for (const TPair<FName, FPrimaryAssetData>& NamePair : TypeData.GetAssets())
2583     Объявляет — const FPrimaryAssetData& NameData = NamePair.Value;
2585     Объявляет — const FPrimaryAssetLoadState& LoadState = (bForceCurrent || !NameData.PendingState.IsValid()) ? NameData.CurrentState : NameData.PendingState;
2587     Если (!LoadState.IsValid())
2590       Переходит к следующей итерации — continue;
2593     Объявляет — bool bFailedTest = false;
2596     Перебор — for (const FName& RequiredName : RequiredBundles)
2598       Если (!LoadState.GetBundleNames().Contains(RequiredName))
2600         Записывает в bFailedTest значение true
2601         Выходит из ближайшего цикла или switch — break;
2605     Перебор — for (const FName& ExcludedName : ExcludedBundles)
2607       Если (LoadState.GetBundleNames().Contains(ExcludedName))
2609         Записывает в bFailedTest значение true
2610         Выходит из ближайшего цикла или switch — break;
2614     Если (!bFailedTest)
2616       Вызывает PrimaryAssetList.Add(FPrimaryAssetId(TypePair.Key, NamePair.Key))
2617       Записывает в bFoundAny значение true
2622 Возвращает bFoundAny
```

<a id="sym-1316780"></a>

## UAssetManager::GetPrimaryAssetBundleStateMap

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2625 · function

```
void UAssetManager::GetPrimaryAssetBundleStateMap(TMap<FPrimaryAssetId,TArray<FName>> & BundleStateMap,bool bForceCurrent) const
```

AST · строки 2625–2649

```
2627 Вызывает BundleStateMap.Reset()
2629 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
2631   Объявляет — const FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
2633   Перебор — for (const TPair<FName, FPrimaryAssetData>& NamePair : TypeData.GetAssets())
2635     Объявляет — const FPrimaryAssetData& NameData = NamePair.Value;
2637     Объявляет — const FPrimaryAssetLoadState& LoadState = (bForceCurrent || !NameData.PendingState.IsValid()) ? NameData.CurrentState : NameData.PendingState;
2639     Если (!LoadState.IsValid())
2641       Переходит к следующей итерации — continue;
2644     Объявляет — FPrimaryAssetId AssetID(TypePair.Key, NamePair.Key);
2646     Вызывает BundleStateMap.Add(AssetID, TArray<FName>(LoadState.GetBundleNames()))
```

<a id="sym-1316781"></a>

## UAssetManager::UnloadPrimaryAssets

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2651 · function

```
int32 UAssetManager::UnloadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToUnload)
```

AST · строки 2651–2676

```
2653 Объявляет — int32 NumUnloaded = 0;
2655 Перебор — for (const FPrimaryAssetId& PrimaryAssetId : AssetsToUnload)
2657   Объявляет — FPrimaryAssetData* NameData = GetNameData(PrimaryAssetId);
2659   Если (NameData)
2662     Если (NameData->CurrentState.IsValid() || NameData->PendingState.IsValid())
2664       Операция — NumUnloaded++
2665       Вызывает NameData->CurrentState.Reset(true)
2666       Вызывает NameData->PendingState.Reset(true)
2669   Иначе
2671     Вызывает WarnAboutInvalidPrimaryAsset(PrimaryAssetId, TEXT("UnloadPrimaryAssets failed to find NameData"))
2675 Возвращает NumUnloaded
```

<a id="sym-1316782"></a>

## UAssetManager::UnloadPrimaryAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2678 · function

```
int32 UAssetManager::UnloadPrimaryAsset(const FPrimaryAssetId & AssetToUnload)
```

Возвращает результат UnloadPrimaryAssets с аргументами TArray<FPrimaryAssetId>{AssetToUnload}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2678–2681

```
2680 Возвращает UnloadPrimaryAssets(TArray<FPrimaryAssetId>{AssetToUnload})
```

<a id="sym-1316783"></a>

## UAssetManager::UnloadPrimaryAssetsWithType

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2683 · function

```
int32 UAssetManager::UnloadPrimaryAssetsWithType(FPrimaryAssetType PrimaryAssetType)
```

AST · строки 2683–2688

```
2685 Объявляет — TArray<FPrimaryAssetId> Assets;
2686 Вызывает GetPrimaryAssetIdList(PrimaryAssetType, Assets)
2687 Возвращает UnloadPrimaryAssets(Assets)
```

<a id="sym-1316784"></a>

## UE::AssetManager::Private::GetStreamableAsyncLoadParams

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2692 · function

```
FStreamableAsyncLoadParams UE::AssetManager::Private::GetStreamableAsyncLoadParams(FAssetManagerLoadParams && LoadParams)
```

AST · строки 2692–2708

```
2694 Объявляет — FStreamableAsyncLoadParams Params;
2695 Записывает в Params.OnComplete значение MoveTemp(LoadParams.OnComplete)
2696 Записывает в Params.OnCancel значение MoveTemp(LoadParams.OnCancel)
2697 Записывает в Params.OnUpdate значение MoveTemp(LoadParams.OnUpdate)
2698 Записывает в Params.Priority значение LoadParams.Priority
2700 Если (LoadParams.DownloadParams)
2702   Вызывает Params.DownloadParams.Emplace()
2703   Записывает в Params.DownloadParams->Priority значение LoadParams.DownloadParams->Priority
2704   Записывает в Params.DownloadParams->bInstallSoftReferences значение LoadParams.DownloadParams->bInstallSoftReferences
2707 Возвращает Params
```

<a id="sym-1316785"></a>

## UAssetManager::LoadAssetList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2711 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadAssetList(TArray<FSoftObjectPath> && AssetList,FAssetManagerLoadParams && LoadParams,FString && DebugName,UE::FSourceLocation && Location)
```

AST · строки 2711–2752

```
2713 Объявляет — TArray<int32> MissingChunks, ErrorChunks;
2715 Если (bShouldAcquireMissingChunksOnLoad)
2717   Вызывает FindMissingChunkList(AssetList, MissingChunks, ErrorChunks)
2719   Если (ErrorChunks.Num() > 0)
2722     Вызывает UE_LOGF(LogAssetManager, Error, "Failure loading %ls, Required chunk %d does not exist!", *DebugName, ErrorChunks[0])
2723     Возвращает nullptr
2727 Объявляет — TSharedPtr<FStreamableHandle> NewHandle;
2731 Если (!LoadParams.DownloadParams && bShouldUseSynchronousLoad && MissingChunks.Num() == 0)
2733   Записывает в NewHandle значение StreamableManager.RequestSyncLoad(MoveTemp(AssetList), false, MoveTemp(DebugName), MoveTemp(Location))
2734   Вызывает FStreamableHandle::ExecuteDelegate(MoveTemp(LoadParams.OnComplete), NewHandle)
2736 Иначе
2738   Объявляет — FStreamableAsyncLoadParams Params = UE::AssetManager::Private::GetStreamableAsyncLoadParams(MoveTemp(LoadParams));
2739   Записывает в Params.TargetsToStream значение MoveTemp(AssetList)
2740   Записывает в Params.bManageActiveHandle значение false
2741   Записывает в Params.bStartStalled значение MissingChunks.Num() > 0
2743   Записывает в NewHandle значение StreamableManager.RequestAsyncLoad(MoveTemp(Params), MoveTemp(DebugName), MoveTemp(Location))
2745   Если (MissingChunks.Num() > 0 && NewHandle.IsValid())
2747     Вызывает AcquireChunkList(MissingChunks, FAssetManagerAcquireResourceDelegate(), EChunkPriority::Immediate, NewHandle)
2751 Возвращает NewHandle
```

<a id="sym-1316786"></a>

## UAssetManager::DownloadAssetList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2754 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::DownloadAssetList(TArray<FSoftObjectPath> && AssetList,FAssetManagerLoadParams && LoadParams,FString && DebugName,UE::FSourceLocation && Location)
```

AST · строки 2754–2768

```
2756 Если (!LoadParams.DownloadParams)
2758   Вызывает UE_LOGF(LogAssetManager, Error, "Failure downloading %ls, no download params!", *DebugName)
2759   Возвращает nullptr
2762 Объявляет — FStreamableAsyncLoadParams Params = UE::AssetManager::Private::GetStreamableAsyncLoadParams(MoveTemp(LoadParams));
2763 Записывает в Params.TargetsToStream значение MoveTemp(AssetList)
2764 Записывает в Params.bManageActiveHandle значение false
2765 Записывает в Params.DownloadParams->bDownloadOnly значение true
2767 Возвращает StreamableManager.RequestAsyncLoad(MoveTemp(Params), MoveTemp(DebugName), MoveTemp(Location))
```

<a id="sym-1316787"></a>

## UAssetManager::GetAssetBundleEntry

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2770 · function

```
FAssetBundleEntry UAssetManager::GetAssetBundleEntry(const FPrimaryAssetId & BundleScope,FName BundleName) const
```

AST · строки 2770–2784

```
2772 Если (const TSharedPtr<FAssetBundleData, ESPMode::ThreadSafe>* FoundMap = CachedAssetBundles.Find(BundleScope))
2774   Перебор — for (FAssetBundleEntry& Entry : (**FoundMap).Bundles)
2776     Если (Entry.BundleName == BundleName)
2778       Возвращает Entry
2783 Возвращает FAssetBundleEntry()
```

<a id="sym-1316788"></a>

## UAssetManager::GetAssetBundleEntries

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2786 · function

```
bool UAssetManager::GetAssetBundleEntries(const FPrimaryAssetId & BundleScope,TArray<FAssetBundleEntry> & OutEntries) const
```

AST · строки 2786–2795

```
2788 Если (const TSharedPtr<FAssetBundleData, ESPMode::ThreadSafe>* FoundMap = CachedAssetBundles.Find(BundleScope))
2790   Вызывает OutEntries.Append((**FoundMap).Bundles)
2791   Возвращает (**FoundMap).Bundles.Num() > 0
2794 Возвращает false
```

<a id="sym-1316789"></a>

## UAssetManager::FindMissingChunkList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2797 · function

```
bool UAssetManager::FindMissingChunkList(const TArray<FSoftObjectPath> & AssetList,TArray<int32> & OutMissingChunkList,TArray<int32> & OutErrorChunkList) const
```

AST · строки 2797–2897

```
2799 Если (!bIsLoadingFromPakFiles)
2801   Возвращает false
2805 Объявляет — TMap<int32, EChunkLocation::Type> ChunkLocationCache;
2808 Ветка препроцессора — #if ENABLE_PLATFORM_CHUNK_INSTALL
2809   Объявляет — IPlatformChunkInstall* ChunkInstall = FPlatformMisc::GetPlatformChunkInstall();
2813 Объявляет — FPakPlatformFile* Pak = (FPakPlatformFile*)FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile"));
2814 Вызывает check(Pak)
2816 Перебор — for (const FSoftObjectPath& Asset : AssetList)
2818   Объявляет — FAssetData FoundData;
2819   Вызывает GetAssetDataForPath(Asset, FoundData)
2820   Объявляет — TSet<int32> FoundChunks, MissingChunks, ErrorChunks;
2822   Перебор — for (int32 PakchunkId : FoundData.GetChunkIDs())
2824     Если (!ChunkLocationCache.Contains(PakchunkId))
2826       Ветка препроцессора — #if ENABLE_PLATFORM_CHUNK_INSTALL
2827         Объявляет — EChunkLocation::Type Location = ChunkInstall->GetPakchunkLocation(PakchunkId);
2828         Ветка препроцессора — #else
2829           Объявляет — EChunkLocation::Type Location = EChunkLocation::LocalFast;
2834       Если (Location >= EChunkLocation::LocalSlow && Pak->AnyChunksAvailable())
2836         Записывает в Location значение Pak->GetPakChunkLocation(PakchunkId)
2839       Вызывает ChunkLocationCache.Add(PakchunkId, Location)
2841     Объявляет — EChunkLocation::Type ChunkLocation = ChunkLocationCache[PakchunkId];
2843     Выбор ветви — switch (ChunkLocation)
2845       Ветка EChunkLocation::DoesNotExist
2846         Вызывает ErrorChunks.Add(PakchunkId)
2847         Выходит из ближайшего цикла или switch — break;
2848       Ветка EChunkLocation::NotAvailable
2849         Вызывает MissingChunks.Add(PakchunkId)
2850         Выходит из ближайшего цикла или switch — break;
2851       Ветка EChunkLocation::LocalSlow
2852       Ветка EChunkLocation::LocalFast
2853         Вызывает FoundChunks.Add(PakchunkId)
2854         Выходит из ближайшего цикла или switch — break;
2859   Если (FoundChunks.Num() == 0)
2861     Если (MissingChunks.Num() > 0)
2863       Объявляет — int32 MissingChunkToAdd = -1;
2865       Перебор — for (int32 MissingChunkId : MissingChunks)
2867         Если (OutMissingChunkList.Contains(MissingChunkId))
2870           Записывает в MissingChunkToAdd значение -1
2871           Выходит из ближайшего цикла или switch — break;
2873         Иначе
2873           Если (MissingChunkToAdd == -1)
2876             Записывает в MissingChunkToAdd значение MissingChunkId
2880       Если (MissingChunkToAdd != -1)
2882         Вызывает OutMissingChunkList.Add(MissingChunkToAdd)
2885     Иначе
2885       Если (ErrorChunks.Num() > 0)
2888         Перебор — for (int32 ErrorChunkId : ErrorChunks)
2890           Вызывает OutErrorChunkList.Add(ErrorChunkId)
2896 Возвращает OutMissingChunkList.Num() > 0 || OutErrorChunkList.Num() > 0
```

<a id="sym-1316790"></a>

## UAssetManager::AcquireChunkList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2899 · function

```
void UAssetManager::AcquireChunkList(const TArray<int32> & ChunkList,FAssetManagerAcquireResourceDelegate CompleteDelegate,EChunkPriority::Type Priority,TSharedPtr<FStreamableHandle> StalledHandle)
```

AST · строки 2899–2920

```
2901 Ветка препроцессора — #if ENABLE_PLATFORM_CHUNK_INSTALL
2902   Объявляет — FPendingChunkInstall* PendingChunkInstall = new(PendingChunkInstalls) FPendingChunkInstall;
2903   Записывает в PendingChunkInstall->ManualCallback значение MoveTemp(CompleteDelegate)
2904   Записывает в PendingChunkInstall->RequestedChunks значение ChunkList
2905   Записывает в PendingChunkInstall->PendingChunks значение ChunkList
2906   Записывает в PendingChunkInstall->StalledStreamableHandle значение StalledHandle
2908   Объявляет — IPlatformChunkInstall* ChunkInstall = FPlatformMisc::GetPlatformChunkInstall();
2910   Если (!ChunkInstallDelegateHandle.IsValid())
2912     Записывает в ChunkInstallDelegateHandle значение ChunkInstall->AddChunkInstallDelegate(FPlatformChunkInstallDelegate::CreateUObject(this, &ThisClass::OnChunkDownloaded))
2915   Перебор — for (int32 MissingChunk : PendingChunkInstall->PendingChunks)
2917     Вызывает ChunkInstall->PrioritizePakchunk(MissingChunk, Priority)
```

<a id="sym-1316791"></a>

## UAssetManager::AcquireResourcesForAssetList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2922 · function

```
void UAssetManager::AcquireResourcesForAssetList(const TArray<FSoftObjectPath> & AssetList,FAssetManagerAcquireResourceDelegate CompleteDelegate,EChunkPriority::Type Priority)
```

AST · строки 2922–2925

```
2924 Вызывает AcquireResourcesForAssetList(AssetList, FAssetManagerAcquireResourceDelegateEx::CreateLambda([CompleteDelegate = MoveTemp(CompleteDelegate)](bool bSuccess, const TArray<int32>& Unused) { CompleteDelegate.ExecuteIfBound(bSuccess); }), Priority)
```

<a id="sym-1316792"></a>

## UAssetManager::AcquireResourcesForAssetList::__anonff18fbd30702

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2924 · function

```
UAssetManager::AcquireResourcesForAssetList::__anonff18fbd30702(bool bSuccess, const TArray<int32>& Unused)
```

Лямбда AST · строки 2924–2924

```
2924 Захват лямбды — [CompleteDelegate = MoveTemp(CompleteDelegate)]
2924 Вызывает CompleteDelegate.ExecuteIfBound(bSuccess)
```

<a id="sym-1316793"></a>

## UAssetManager::AcquireResourcesForAssetList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2927 · function

```
void UAssetManager::AcquireResourcesForAssetList(const TArray<FSoftObjectPath> & AssetList,FAssetManagerAcquireResourceDelegateEx CompleteDelegate,EChunkPriority::Type Priority)
```

AST · строки 2927–2949

```
2929 Объявляет — TArray<int32> MissingChunks, ErrorChunks;
2930 Вызывает FindMissingChunkList(AssetList, MissingChunks, ErrorChunks)
2931 Если (ErrorChunks.Num() > 0)
2934   Объявляет — FStreamableDelegateWithHandle TempDelegate = FStreamableDelegateWithHandle::CreateLambda( [CompleteDelegate = MoveTemp(CompleteDelegate), MissingChunks](const TSharedPtr<struct FStreamableHandle>&) { CompleteDelegate.ExecuteIfBound(false, MissingChunks); });
2936   Вызывает FStreamableHandle::ExecuteDelegate(MoveTemp(TempDelegate))
2938 Иначе
2938   Если (MissingChunks.Num() == 0)
2941     Объявляет — FStreamableDelegateWithHandle TempDelegate = FStreamableDelegateWithHandle::CreateLambda( [CompleteDelegate = MoveTemp(CompleteDelegate)](const TSharedPtr<struct FStreamableHandle>&) { CompleteDelegate.ExecuteIfBound(true, TArray<int32>()); });
2943     Вызывает FStreamableHandle::ExecuteDelegate(MoveTemp(TempDelegate))
2945   Иначе
2947     Вызывает AcquireChunkList(MissingChunks, FAssetManagerAcquireResourceDelegate::CreateLambda([CompleteDelegate = MoveTemp(CompleteDelegate), MissingChunks](bool bSuccess) { CompleteDelegate.ExecuteIfBound(bSuccess, MissingChunks); }), Priority, nullptr)
```

<a id="sym-1316794"></a>

## UAssetManager::AcquireResourcesForAssetList::__anonff18fbd30802

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2935 · function

```
UAssetManager::AcquireResourcesForAssetList::__anonff18fbd30802(const TSharedPtr<struct FStreamableHandle>&)
```

Лямбда AST · строки 2935–2935

```
2935 Захват лямбды — [CompleteDelegate = MoveTemp(CompleteDelegate), MissingChunks]
2935 Вызывает CompleteDelegate.ExecuteIfBound(false, MissingChunks)
```

<a id="sym-1316795"></a>

## UAssetManager::AcquireResourcesForAssetList::__anonff18fbd30902

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2942 · function

```
UAssetManager::AcquireResourcesForAssetList::__anonff18fbd30902(const TSharedPtr<struct FStreamableHandle>&)
```

Лямбда AST · строки 2942–2942

```
2942 Захват лямбды — [CompleteDelegate = MoveTemp(CompleteDelegate)]
2942 Вызывает CompleteDelegate.ExecuteIfBound(true, TArray<int32>())
```

<a id="sym-1316796"></a>

## UAssetManager::AcquireResourcesForAssetList::__anonff18fbd30a02

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2947 · function

```
UAssetManager::AcquireResourcesForAssetList::__anonff18fbd30a02(bool bSuccess)
```

Лямбда AST · строки 2947–2947

```
2947 Захват лямбды — [CompleteDelegate = MoveTemp(CompleteDelegate), MissingChunks]
2947 Вызывает CompleteDelegate.ExecuteIfBound(bSuccess, MissingChunks)
```

<a id="sym-1316797"></a>

## UAssetManager::AcquireResourcesForPrimaryAssetList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2951 · function

```
void UAssetManager::AcquireResourcesForPrimaryAssetList(const TArray<FPrimaryAssetId> & PrimaryAssetList,FAssetManagerAcquireResourceDelegate CompleteDelegate,EChunkPriority::Type Priority)
```

AST · строки 2951–2991

```
2953 Объявляет — TSet<FSoftObjectPath> PathsToLoad;
2954 Объявляет — TSharedPtr<FStreamableHandle> ReturnHandle;
2956 Перебор — for (const FPrimaryAssetId& PrimaryAssetId : PrimaryAssetList)
2958   Объявляет — FPrimaryAssetData* NameData = GetNameData(PrimaryAssetId);
2960   Если (NameData)
2963     Объявляет — const FSoftObjectPath& AssetPath = NameData->GetAssetPtr().ToSoftObjectPath();
2965     Если (!AssetPath.IsNull())
2968       Вызывает PathsToLoad.Add(AssetPath)
2971     Объявляет — TArray<FAssetBundleEntry> BundleEntries;
2972     Вызывает GetAssetBundleEntries(PrimaryAssetId, BundleEntries)
2973     Перебор — for (const FAssetBundleEntry& Entry : BundleEntries)
2975       Если (Entry.IsValid())
2977         Перебор — for (const FTopLevelAssetPath& Path : Entry.AssetPaths)
2979           Вызывает PathsToLoad.Emplace(FSoftObjectPath(Path))
2984   Иначе
2986     Вызывает WarnAboutInvalidPrimaryAsset(PrimaryAssetId, TEXT("AcquireResourcesForPrimaryAssetList failed to find NameData"))
2990 Вызывает AcquireResourcesForAssetList(PathsToLoad.Array(), MoveTemp(CompleteDelegate), Priority)
```

<a id="sym-1316798"></a>

## UAssetManager::GetResourceAcquireProgress

Source/Runtime/Engine/Private/AssetManager.cpp, строка 2993 · function

```
bool UAssetManager::GetResourceAcquireProgress(int32 & OutAcquiredCount,int32 & OutRequestedCount) const
```

AST · строки 2993–3004

```
2995 Записывает в OutAcquiredCount значение OutRequestedCount = 0
2997 Перебор — for (const FPendingChunkInstall& PendingChunkInstall : PendingChunkInstalls)
2999   Обновляет OutRequestedCount операцией += с PendingChunkInstall.RequestedChunks.Num()
3000   Обновляет OutAcquiredCount операцией += с (PendingChunkInstall.RequestedChunks.Num() - PendingChunkInstall.PendingChunks.Num())
3003 Возвращает PendingChunkInstalls.Num() > 0
```

<a id="sym-1316799"></a>

## UAssetManager::OnChunkDownloaded

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3006 · function

```
void UAssetManager::OnChunkDownloaded(uint32 ChunkId,bool bSuccess)
```

AST · строки 3006–3083

```
3008 Ветка препроцессора — #if ENABLE_PLATFORM_CHUNK_INSTALL
3009   Объявляет — IPlatformChunkInstall* ChunkInstall = FPlatformMisc::GetPlatformChunkInstall();
3012   Цикл — for (int32 i = 0; i < PendingChunkInstalls.Num(); i++)
3015     Объявляет — FPendingChunkInstall PendingChunkInstall = PendingChunkInstalls[i];
3016     Если (PendingChunkInstall.PendingChunks.Contains(ChunkId))
3018       Объявляет — bool bFailed = !bSuccess;
3019       Объявляет — TArray<int32> NewPendingList;
3022       Перебор — for (int32 PendingPakchunkId : PendingChunkInstall.PendingChunks)
3024         Объявляет — EChunkLocation::Type ChunkLocation = ChunkInstall->GetPakchunkLocation(PendingPakchunkId);
3026         Выбор ветви — switch (ChunkLocation)
3028           Ветка EChunkLocation::DoesNotExist
3029             Записывает в bFailed значение true
3030             Выходит из ближайшего цикла или switch — break;
3031           Ветка EChunkLocation::NotAvailable
3032             Вызывает NewPendingList.Add(PendingPakchunkId)
3033             Выходит из ближайшего цикла или switch — break;
3037       Если (bFailed)
3040         Вызывает PendingChunkInstalls.RemoveAt(i)
3041         Операция — i--
3043         Если (PendingChunkInstall.StalledStreamableHandle.IsValid())
3045           Вызывает PendingChunkInstall.StalledStreamableHandle->CancelHandle()
3048         Вызывает PendingChunkInstall.ManualCallback.ExecuteIfBound(false)
3050       Иначе
3050         Если (NewPendingList.Num() == 0)
3053           Вызывает PendingChunkInstalls.RemoveAt(i)
3054           Операция — i--
3056           Если (PendingChunkInstall.StalledStreamableHandle.IsValid())
3061             Объявляет — TArray<FSoftObjectPath> RequestedAssets;
3062             Вызывает PendingChunkInstall.StalledStreamableHandle->GetRequestedAssets(RequestedAssets)
3063             Перебор — for (const FSoftObjectPath& Path : RequestedAssets)
3065               Объявляет — FName Name(*Path.GetLongPackageName());
3066               Если (FLinkerLoad::IsKnownMissingPackage(Name))
3068                 Вызывает FLinkerLoad::RemoveKnownMissingPackage(Name)
3071             Вызывает PendingChunkInstall.StalledStreamableHandle->StartStalledHandle()
3074           Вызывает PendingChunkInstall.ManualCallback.ExecuteIfBound(true)
3076         Иначе
3078           Записывает в PendingChunkInstalls[i].PendingChunks значение NewPendingList
```

<a id="sym-1316800"></a>

## UAssetManager::OnAssetRegistryAvailableAfterInitialization

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3085 · function

```
bool UAssetManager::OnAssetRegistryAvailableAfterInitialization(FName InName,FAssetRegistryState & OutNewState)
```

AST · строки 3085–3199

```
3087 Ветка препроцессора — #if WITH_EDITOR
3088   Вызывает UE_LOGF(LogAssetManager, Warning, "UAssetManager::OnAssetRegistryAvailableAfterInitialization is only supported in cooked builds, but was called from the editor!")
3089   Возвращает false
3090   Ветка препроцессора — #else
3092     Объявляет — bool bLoaded = false;
3093     Объявляет — double RegistrationTime = 0.0;
3096     Вызывает SCOPE_SECONDS_COUNTER(RegistrationTime)
3098     Объявляет — IAssetRegistry& LocalAssetRegistry = GetAssetRegistry();
3101     Объявляет — TArray<uint8> Bytes;
3102     Объявляет — const FString Filename = FPaths::ProjectDir() / (TEXT("AssetRegistry") + InName.ToString()) + TEXT(".bin");
3104     Объявляет — FPakPlatformFile* PakPlatformFile = (FPakPlatformFile*)(FPlatformFileManager::Get().FindPlatformFile(FPakPlatformFile::GetTypeName()));
3105     Объявляет — bool bFileExists = PakPlatformFile != nullptr ? PakPlatformFile->FindFileInPakFiles(*Filename) : FPaths::FileExists(Filename);
3106     Если (bFileExists && FFileHelper::LoadFileToArray(Bytes, *Filename))
3108       Записывает в bLoaded значение true
3109       Объявляет — FMemoryReader Ar(Bytes);
3110       Вызывает OutNewState.Load(Ar)
3114     Если (bLoaded)
3116       Вызывает LocalAssetRegistry.AppendState(OutNewState)
3120       Объявляет — TArray<FString> RootPathsToInvalidate;
3121       Вызывает OutNewState.EnumerateAllPaths([&RootPathsToInvalidate](const FName PackagePath) { FString RootPath = FPackageName::SplitPackageNameRoot(PackagePath, nullptr); RootPath.InsertAt(0, TEXT('/')); RootPathsToInvalidate.AddUnique(MoveTemp(RootPath)); })
3127       Перебор — for (const FString& RootPathToInvalidate : RootPathsToInvalidate)
3129         Вызывает FPackageLocalizationManager::Get().InvalidateRootSourcePath(RootPathToInvalidate)
3133       Объявляет — TArray<FAssetData> NewAssetData;
3134       Объявляет — bool bRebuildReferenceList = false;
3135       Если (OutNewState.GetAllAssets(TSet<FName>(), NewAssetData))
3138         Объявляет — const bool bPathExclusionsExists = GetSettings().DirectoriesToExclude.Num() > 0;
3140         Перебор — for (const FAssetData& AssetData : NewAssetData)
3142           Если (!bPathExclusionsExists || !IsPathExcludedFromScan(AssetData.PackageName.ToString()))
3144             Объявляет — FPrimaryAssetId PrimaryAssetId = AssetData.GetPrimaryAssetId();
3145             Если (PrimaryAssetId.IsValid() && AssetData.IsTopLevelAsset())
3147               Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetId.PrimaryAssetType);
3148               Если (FoundType)
3150                 Объявляет — FPrimaryAssetTypeData& TypeData = FoundType->Get();
3151                 Если (ShouldScanPrimaryAssetType(TypeData.Info))
3154                   Объявляет — bool bFoundPath = false;
3155                   Перебор — for (const FString& Path : TypeData.RealAssetScanPaths)
3157                     Если (AssetData.PackageName.ToString().StartsWith(Path))
3159                       Записывает в bFoundPath значение true
3160                       Выходит из ближайшего цикла или switch — break;
3164                   Если (bFoundPath)
3166                     Объявляет — FString GuidString;
3167                     Если (AssetData.GetTagValue(GetEncryptionKeyAssetTagName(), GuidString))
3169                       Объявляет — FGuid Guid;
3170                       Вызывает FGuid::Parse(GuidString, Guid)
3171                       Вызывает check(!PrimaryAssetEncryptionKeyCache.Contains(PrimaryAssetId))
3172                       Вызывает PrimaryAssetEncryptionKeyCache.Add(PrimaryAssetId, Guid)
3173                       Вызывает UE_LOGF(LogAssetManager, Verbose, "Found encrypted primary asset '%ls' using keys '%ls'", *PrimaryAssetId.PrimaryAssetName.ToString(), *GuidString)
3177                     Если (TryUpdateCachedAssetData(PrimaryAssetId, AssetData, false))
3179                       Записывает в bRebuildReferenceList значение true
3189       Если (bRebuildReferenceList)
3191         Вызывает OnObjectReferenceListInvalidated()
3196     Вызывает UE_CLOGF(bLoaded, LogAssetManager, Log, "Registered new asset registry '%ls' in %.4fs", *InName.ToString(), RegistrationTime)
3197     Возвращает bLoaded
```

<a id="sym-1316801"></a>

## UAssetManager::GetNameData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3201 · function

```
FPrimaryAssetData * UAssetManager::GetNameData(const FPrimaryAssetId & PrimaryAssetId,bool bCheckRedirector)
```

AST · строки 3201–3204

```
3203 Возвращает const_cast<FPrimaryAssetData*>(AsConst(*this).GetNameData(PrimaryAssetId))
```

<a id="sym-1316802"></a>

## UAssetManager::GetNameData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3206 · function

```
const FPrimaryAssetData * UAssetManager::GetNameData(const FPrimaryAssetId & PrimaryAssetId,bool bCheckRedirector) const
```

AST · строки 3206–3233

```
3208 Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetId.PrimaryAssetType);
3210 Если (FoundType)
3212   Объявляет — const FPrimaryAssetData* FoundName = (*FoundType)->GetAssets().Find(PrimaryAssetId.PrimaryAssetName);
3214   Если (FoundName)
3216     Возвращает FoundName
3221 Если (bCheckRedirector)
3223   Объявляет — FPrimaryAssetId RedirectedId = GetRedirectedPrimaryAssetId(PrimaryAssetId);
3225   Если (RedirectedId.IsValid())
3228     Возвращает GetNameData(RedirectedId, false)
3232 Возвращает nullptr
```

<a id="sym-1316803"></a>

## UAssetManager::OnObjectReferenceListInvalidated

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3235 · function

```
void UAssetManager::OnObjectReferenceListInvalidated()
```

AST · строки 3235–3239

```
3237 Записывает в bIsManagementDatabaseCurrent значение false
3238 Записывает в bObjectReferenceListDirty значение true
```

<a id="sym-1316804"></a>

## UAssetManager::CallPreGarbageCollect

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3241 · function

```
void UAssetManager::CallPreGarbageCollect()
```

Передаёт управление PreGarbageCollect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3241–3244

```
3243 Вызывает PreGarbageCollect()
```

<a id="sym-1316805"></a>

## UAssetManager::PreGarbageCollect

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3246 · function

```
void UAssetManager::PreGarbageCollect()
```

AST · строки 3246–3265

```
3248 Если (bObjectReferenceListDirty)
3250   Записывает в bObjectReferenceListDirty значение false
3251   Вызывает ObjectReferenceList.Reset()
3254   Перебор — for (TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
3256     Объявляет — FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
3259     Если (!TypeData.Info.bIsDynamicAsset)
3261       Вызывает ObjectReferenceList.AddUnique(TypeData.Info.AssetBaseClassLoaded)
```

<a id="sym-1316806"></a>

## UAssetManager::LoadRedirectorMaps

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3267 · function

```
void UAssetManager::LoadRedirectorMaps()
```

AST · строки 3267–3313

```
3269 Вызывает AssetPathRedirects.Reset()
3270 Вызывает PrimaryAssetIdRedirects.Reset()
3271 Вызывает PrimaryAssetTypeRedirects.Reset()
3273 Объявляет — const UAssetManagerSettings& Settings = GetSettings();
3275 Перебор — for (const FAssetManagerRedirect& Redirect : Settings.PrimaryAssetTypeRedirects)
3277   Вызывает PrimaryAssetTypeRedirects.Add(FName(*Redirect.Old), FName(*Redirect.New))
3280 Перебор — for (const FAssetManagerRedirect& Redirect : Settings.PrimaryAssetIdRedirects)
3282   Вызывает PrimaryAssetIdRedirects.Add(Redirect.Old, Redirect.New)
3285 Перебор — for (const FAssetManagerRedirect& Redirect : Settings.AssetPathRedirects)
3287   Вызывает AssetPathRedirects.Add(FSoftObjectPath(*Redirect.Old), FSoftObjectPath(*Redirect.New))
3291 Перебор — for (const TPair<FSoftObjectPath, FSoftObjectPath>& Pair : AssetPathRedirects)
3293   Объявляет — const FSoftObjectPath OldPath = Pair.Key;
3294   Объявляет — FSoftObjectPath NewPath = Pair.Value;
3295   Объявляет — TSet<FSoftObjectPath> CollapsedPaths;
3296   Вызывает CollapsedPaths.Add(OldPath)
3297   Вызывает CollapsedPaths.Add(NewPath)
3298   Цикл с условием — while (FSoftObjectPath* NewPathValue = AssetPathRedirects.Find(NewPath)) // Does the NewPath exist as a key?
3300     Записывает в NewPath значение *NewPathValue
3301     Если (CollapsedPaths.Contains(NewPath))
3303       Вызывает UE_LOGF(LogAssetManager, Error, "AssetPathRedirect cycle detected when redirecting: %ls to %ls", *OldPath.ToString(), *NewPath.ToString())
3304       Выходит из ближайшего цикла или switch — break;
3306     Иначе
3308       Вызывает CollapsedPaths.Add(NewPath)
3311   Записывает в AssetPathRedirects[OldPath] значение NewPath
```

<a id="sym-1316807"></a>

## UAssetManager::GetRedirectedPrimaryAssetId

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3315 · function

```
FPrimaryAssetId UAssetManager::GetRedirectedPrimaryAssetId(const FPrimaryAssetId & OldId) const
```

AST · строки 3315–3335

```
3317 Объявляет — FString OldIdString = OldId.ToString();
3319 Объявляет — const FString* FoundId = PrimaryAssetIdRedirects.Find(OldIdString);
3321 Если (FoundId)
3323   Возвращает FPrimaryAssetId(*FoundId)
3327 Объявляет — const FName* FoundType = PrimaryAssetTypeRedirects.Find(OldId.PrimaryAssetType);
3329 Если (FoundType)
3331   Возвращает FPrimaryAssetId(*FoundType, OldId.PrimaryAssetName)
3334 Возвращает FPrimaryAssetId()
```

<a id="sym-1316808"></a>

## UAssetManager::GetPreviousPrimaryAssetIds

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3337 · function

```
void UAssetManager::GetPreviousPrimaryAssetIds(const FPrimaryAssetId & NewId,TArray<FPrimaryAssetId> & OutOldIds) const
```

AST · строки 3337–3357

```
3339 Объявляет — FString NewIdString = NewId.ToString();
3341 Перебор — for (const TPair<FString, FString>& Redirect : PrimaryAssetIdRedirects)
3343   Если (Redirect.Value == NewIdString)
3345     Вызывает OutOldIds.AddUnique(FPrimaryAssetId(Redirect.Key))
3350 Перебор — for (const TPair<FName, FName>& Redirect : PrimaryAssetTypeRedirects)
3352   Если (Redirect.Value == NewId.PrimaryAssetType.GetName())
3354     Вызывает OutOldIds.AddUnique(FPrimaryAssetId(Redirect.Key, NewId.PrimaryAssetName))
```

<a id="sym-1316809"></a>

## UAssetManager::GetRedirectedAssetPath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3359 · function

```
FSoftObjectPath UAssetManager::GetRedirectedAssetPath(const FSoftObjectPath & ObjectPath) const
```

AST · строки 3359–3367

```
3361 Объявляет — const FSoftObjectPath* RedirectedName = AssetPathRedirects.Find(ObjectPath.GetWithoutSubPath());
3362 Если (!RedirectedName)
3364   Возвращает FSoftObjectPath()
3366 Возвращает FSoftObjectPath(RedirectedName->GetAssetPath(), ObjectPath.GetSubPathString())
```

<a id="sym-1316810"></a>

## UAssetManager::ExtractSoftObjectPaths

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3369 · function

```
void UAssetManager::ExtractSoftObjectPaths(const UStruct * Struct,const void * StructValue,TArray<FSoftObjectPath> & FoundAssetReferences,const TArray<FName> & PropertiesToSkip) const
```

AST · строки 3369–3424

```
3371 Если (!ensure(Struct && StructValue))
3373   Завершает вызов без значения
3376 Цикл — for (TPropertyValueIterator<const FProperty> It(Struct, StructValue); It; ++It)
3378   Объявляет — const FProperty* Property = It.Key();
3379   Объявляет — const void* PropertyValue = It.Value();
3381   Если (PropertiesToSkip.Contains(Property->GetFName()))
3383     Вызывает It.SkipRecursiveProperty()
3384     Переходит к следующей итерации — continue;
3387   Объявляет — FSoftObjectPath FoundRef;
3388   Если (const FSoftClassProperty* AssetClassProp = CastField<FSoftClassProperty>(Property))
3390     Объявляет — const TSoftClassPtr<UObject>* AssetClassPtr = reinterpret_cast<const TSoftClassPtr<UObject>*>(PropertyValue);
3391     Если (AssetClassPtr)
3393       Записывает в FoundRef значение AssetClassPtr->ToSoftObjectPath()
3396   Иначе
3396     Если (const FSoftObjectProperty* AssetProp = CastField<FSoftObjectProperty>(Property))
3398       Объявляет — const TSoftObjectPtr<UObject>* AssetPtr = reinterpret_cast<const TSoftObjectPtr<UObject>*>(PropertyValue);
3399       Если (AssetPtr)
3401         Записывает в FoundRef значение AssetPtr->ToSoftObjectPath()
3404     Иначе
3404       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
3407         Если (StructProperty->Struct == TBaseStructure<FSoftObjectPath>::Get() || StructProperty->Struct == TBaseStructure<FSoftClassPath>::Get())
3409           Объявляет — const FSoftObjectPath* AssetRefPtr = reinterpret_cast<const FSoftObjectPath*>(PropertyValue);
3410           Если (AssetRefPtr)
3412             Записывает в FoundRef значение *AssetRefPtr
3416           Вызывает It.SkipRecursiveProperty()
3419   Если (!FoundRef.IsNull())
3421     Вызывает FoundAssetReferences.AddUnique(FoundRef)
```

<a id="sym-1316811"></a>

## UAssetManager::GetAssetDataForPath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3426 · function

```
bool UAssetManager::GetAssetDataForPath(const FSoftObjectPath & ObjectPath,FAssetData & AssetData) const
```

AST · строки 3426–3469

```
3428 Если (ObjectPath.IsNull())
3430   Возвращает false
3433 Объявляет — IAssetRegistry& AssetRegistry = GetAssetRegistry();
3435 Объявляет — FString AssetPath = ObjectPath.ToString();
3438 Объявляет — FSoftObjectPath RedirectedPath = GetRedirectedAssetPath(ObjectPath);
3440 Если (RedirectedPath.IsValid())
3442   Записывает в AssetPath значение RedirectedPath.ToString()
3445 Вызывает GetAssetDataForPathInternal(AssetRegistry, AssetPath, AssetData)
3447 Ветка препроцессора — #if WITH_EDITOR
3449   Если (!AssetData.IsValid())
3451     Вызывает ScanPathsSynchronous(TArray<FString>{AssetPath})
3453     Вызывает GetAssetDataForPathInternal(AssetRegistry, AssetPath, AssetData)
3457   Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = AssetData.TagsAndValues.FindTag("DestinationObject");
3458   Цикл с условием — while (Result.IsSet())
3460     Объявляет — FString DestinationObjectPath = Result.GetValue();
3461     Вызывает ConstructorHelpers::StripObjectClass(DestinationObjectPath)
3462     Записывает в AssetData значение AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(DestinationObjectPath))
3463     Записывает в Result значение AssetData.TagsAndValues.FindTag("DestinationObject")
3468 Возвращает AssetData.IsValid()
```

<a id="sym-1316812"></a>

## EndsWithBlueprint

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3471 · function

```
bool EndsWithBlueprint(const FTopLevelAssetPath & Name)
```

AST · строки 3471–3477

```
3474 Объявляет — TStringBuilder<512> AssetName;
3475 Вызывает Name.GetAssetName().ToString(AssetName)
3476 Возвращает AssetName.ToView().EndsWith(TEXT("Blueprint"))
```

<a id="sym-1316813"></a>

## ContainsSubobjectDelimiter

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3479 · function

```
bool ContainsSubobjectDelimiter(FName Name)
```

AST · строки 3479–3484

```
3481 Объявляет — TCHAR Buffer[NAME_SIZE];
3482 Объявляет — FStringView View(Buffer, Name.GetPlainNameString(Buffer));
3483 Возвращает UE::String::FindFirstChar(View, SUBOBJECT_DELIMITER_CHAR) != INDEX_NONE
```

<a id="sym-1316814"></a>

## TryToSoftObjectPath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3487 · function

```
bool TryToSoftObjectPath(const FAssetData & AssetData,FSoftObjectPath & OutObjectPath)
```

AST · строки 3487–3516

```
3489 Если (!AssetData.IsValid())
3491   Записывает в OutObjectPath значение FSoftObjectPath()
3492   Возвращает false
3494 Иначе
3494   Если (EndsWithBlueprint(AssetData.AssetClassPath))
3496     Объявляет — TStringBuilder<256> AssetPath;
3497     Операция — AssetPath << AssetData.ToSoftObjectPath() << TEXT("_C")
3498     Записывает в OutObjectPath значение FSoftObjectPath(FStringView(AssetPath))
3499     Возвращает true
3501   Иначе
3501     Если (ScanForSubobject == EAssetDataCanBeSubobject::Yes)
3503       Записывает в OutObjectPath значение FSoftObjectPath(AssetData.GetSoftObjectPath())
3504       Возвращает true
3506     Иначе
3508       Если (!AssetData.IsTopLevelAsset())
3510         Записывает в OutObjectPath значение FSoftObjectPath()
3511         Возвращает false
3513       Записывает в OutObjectPath значение AssetData.GetSoftObjectPath()
3514       Возвращает true
```

<a id="sym-1316815"></a>

## UAssetManager::GetAssetPathForData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3518 · function

```
FSoftObjectPath UAssetManager::GetAssetPathForData(const FAssetData & AssetData) const
```

AST · строки 3518–3523

```
3520 Объявляет — FSoftObjectPath Result;
3521 Вызывает TryToSoftObjectPath<EAssetDataCanBeSubobject::Yes>(AssetData, Result)
3522 Возвращает Result
```

<a id="sym-1316816"></a>

## UAssetManager::GetPakStringToChunkIdMapping

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3525 · function

```
void UAssetManager::GetPakStringToChunkIdMapping(TMap<FString,int32> & StringOverrideToChunkId)
```

AST · строки 3525–3534

```
3527 Объявляет — TMap<int32, FString> ChunkIdStringOverride;
3528 Вызывает GetPakChunkIdToStringMapping(ChunkIdStringOverride)
3530 Перебор — for (const TPair<int32, FString>& IdAndStringPair : ChunkIdStringOverride)
3532   Вызывает StringOverrideToChunkId.Add(IdAndStringPair.Value, IdAndStringPair.Key)
```

<a id="sym-1316817"></a>

## UAssetManager::GetAssetDataForPathInternal

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3536 · function

```
void UAssetManager::GetAssetDataForPathInternal(IAssetRegistry & AssetRegistry,const FString & AssetPath,OUT FAssetData & OutAssetData) const
```

AST · строки 3536–3556

```
3539 Объявляет — bool bIsClass = AssetPath.EndsWith(TEXT("_C"), ESearchCase::CaseSensitive) && !AssetPath.Contains(TEXT("_C."), ESearchCase::CaseSensitive);
3543 Если (bIsClass)
3547   Записывает в OutAssetData значение AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(AssetPath.LeftChop(2)), bIncludeOnlyOnDiskAssets)
3549   Если (OutAssetData.IsValid())
3551     Завершает вызов без значения
3555 Записывает в OutAssetData значение AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(AssetPath), bIncludeOnlyOnDiskAssets)
```

<a id="sym-1316818"></a>

## UAssetManager::WriteCustomReport

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3558 · function

```
bool UAssetManager::WriteCustomReport(FString FileName,TArray<FString> & FileLines) const
```

AST · строки 3558–3590

```
3561 Объявляет — bool ReportGenerated = false;
3564 Если (FileLines.Num())
3567   Объявляет — FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() + TEXT("Reports/"));
3568   Объявляет — FString FullPath = FString::Printf(TEXT("%s%s"), *FileLocation, *FileName);
3571   Объявляет — FArchive* LogFile = IFileManager::Get().CreateFileWriter(*FullPath);
3573   Если (LogFile != NULL)
3575     Цикл — for (int32 Index = 0; Index < FileLines.Num(); ++Index)
3577       Объявляет — FString LogEntry = FString::Printf(TEXT("%s"), *FileLines[Index]) + LINE_TERMINATOR;
3578       Вызывает LogFile->Serialize(TCHAR_TO_ANSI(*LogEntry), LogEntry.Len())
3581     Вызывает LogFile->Close()
3582     Операция — delete LogFile
3585     Записывает в ReportGenerated значение true
3589 Возвращает ReportGenerated
```

<a id="sym-1316819"></a>

## UAssetManager::DumpAssetTypeSummary

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3598 · function

```
void UAssetManager::DumpAssetTypeSummary()
```

AST · строки 3598–3615

```
3600 Вызывает check(UAssetManager::IsInitialized())
3602 Объявляет — UAssetManager& Manager = Get();
3603 Объявляет — TArray<FPrimaryAssetTypeInfo> TypeInfos;
3605 Вызывает Manager.GetPrimaryAssetTypeInfoList(TypeInfos)
3607 Вызывает TypeInfos.Sort([](const FPrimaryAssetTypeInfo& LHS, const FPrimaryAssetTypeInfo& RHS) { return LHS.PrimaryAssetType.LexicalLess(RHS.PrimaryAssetType); })
3609 Вызывает UE_LOGF(LogAssetManager, Log, "=========== Asset Manager Type Summary ===========")
3611 Перебор — for (const FPrimaryAssetTypeInfo& TypeInfo : TypeInfos)
3613   Вызывает UE_LOGF(LogAssetManager, Log, "  %ls: Class %ls, Count %d, Paths %ls", *TypeInfo.PrimaryAssetType.ToString(), *TypeInfo.AssetBaseClassLoaded->GetName(), TypeInfo.NumberOfAssets, *FString::Join(TypeInfo.AssetScanPaths, TEXT(", ")))
```

<a id="sym-1316820"></a>

## UAssetManager::DumpAssetTypeSummary::__anonff18fbd30b02

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3607 · function

```
UAssetManager::DumpAssetTypeSummary::__anonff18fbd30b02(const FPrimaryAssetTypeInfo& LHS, const FPrimaryAssetTypeInfo& RHS)
```

Лямбда AST · строки 3607–3607

```
3607 Захват лямбды — []
3607 Возвращает LHS.PrimaryAssetType.LexicalLess(RHS.PrimaryAssetType)
```

<a id="sym-1316821"></a>

## UAssetManager::DumpLoadedAssetState

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3623 · function

```
void UAssetManager::DumpLoadedAssetState()
```

AST · строки 3623–3686

```
3625 Вызывает check(UAssetManager::IsInitialized())
3627 Объявляет — UAssetManager& Manager = Get();
3628 Объявляет — TArray<FPrimaryAssetTypeInfo> TypeInfos;
3630 Вызывает Manager.GetPrimaryAssetTypeInfoList(TypeInfos)
3632 Вызывает TypeInfos.Sort([](const FPrimaryAssetTypeInfo& LHS, const FPrimaryAssetTypeInfo& RHS) { return LHS.PrimaryAssetType.LexicalLess(RHS.PrimaryAssetType); })
3634 Вызывает UE_LOGF(LogAssetManager, Log, "=========== Asset Manager Loaded Asset State ===========")
3636 Перебор — for (const FPrimaryAssetTypeInfo& TypeInfo : TypeInfos)
3638   Операция — struct FLoadedInfo { FName AssetName; bool bPending; FString BundleState; FLoadedInfo(FName InAssetName, bool bInPending, const FString& InBundleState) : AssetName(InAssetName), bPending(bInPending), BundleState(InBundleState) {} }
3647   Объявляет — TArray<FLoadedInfo> LoadedInfos;
3649   Объявляет — FPrimaryAssetTypeData& TypeData = Manager.AssetTypeMap.Find(TypeInfo.PrimaryAssetType)->Get();
3651   Перебор — for (const TPair<FName, FPrimaryAssetData>& NamePair : TypeData.GetAssets())
3653     Объявляет — const FPrimaryAssetData& NameData = NamePair.Value;
3655     Если (NameData.PendingState.IsValid() || NameData.CurrentState.IsValid())
3657       Объявляет — const FPrimaryAssetLoadState& LoadState = (!NameData.PendingState.IsValid()) ? NameData.CurrentState : NameData.PendingState;
3659       Объявляет — FString BundleString;
3661       Перебор — for (const FName& BundleName : LoadState.GetBundleNames())
3663         Если (!BundleString.IsEmpty())
3665           Обновляет BundleString операцией += с TEXT(", ")
3667         Обновляет BundleString операцией += с BundleName.ToString()
3670       Вызывает LoadedInfos.Emplace(NamePair.Key, NameData.PendingState.IsValid(), BundleString)
3674   Если (LoadedInfos.Num() > 0)
3676     Вызывает UE_LOGF(LogAssetManager, Log, "  Type %ls:", *TypeInfo.PrimaryAssetType.ToString())
3678     Вызывает LoadedInfos.Sort([](const FLoadedInfo& LHS, const FLoadedInfo& RHS) { return LHS.AssetName.LexicalLess(RHS.AssetName); })
3680     Перебор — for (FLoadedInfo& LoadedInfo : LoadedInfos)
3682       Вызывает UE_LOGF(LogAssetManager, Log, "    %ls: %ls, (%ls)", *LoadedInfo.AssetName.ToString(), LoadedInfo.bPending ? TEXT("pending load") : TEXT("loaded"), *LoadedInfo.BundleState)
```

<a id="sym-1316822"></a>

## UAssetManager::DumpLoadedAssetState::__anonff18fbd30c02

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3632 · function

```
UAssetManager::DumpLoadedAssetState::__anonff18fbd30c02(const FPrimaryAssetTypeInfo& LHS, const FPrimaryAssetTypeInfo& RHS)
```

Лямбда AST · строки 3632–3632

```
3632 Захват лямбды — []
3632 Возвращает LHS.PrimaryAssetType.LexicalLess(RHS.PrimaryAssetType)
```

<a id="sym-1316823"></a>

## UAssetManager::DumpLoadedAssetState::FLoadedInfo::FLoadedInfo

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3644 · function

```
UAssetManager::DumpLoadedAssetState::FLoadedInfo::FLoadedInfo(FName InAssetName,bool bInPending,const FString & InBundleState)
```

AST · строки 3644–3644

```
3644 Инициализирует — : AssetName(InAssetName), bPending(bInPending), BundleState(InBundleState)
3644 Пустое тело функции.
```

<a id="sym-1316824"></a>

## UAssetManager::DumpLoadedAssetState::__anonff18fbd30d02

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3678 · function

```
UAssetManager::DumpLoadedAssetState::__anonff18fbd30d02(const FLoadedInfo& LHS, const FLoadedInfo& RHS)
```

Лямбда AST · строки 3678–3678

```
3678 Захват лямбды — []
3678 Возвращает LHS.AssetName.LexicalLess(RHS.AssetName)
```

<a id="sym-1316825"></a>

## UAssetManager::DumpBundlesForAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3694 · function

```
void UAssetManager::DumpBundlesForAsset(const TArray<FString> & Args)
```

AST · строки 3694–3730

```
3696 Если (Args.Num() < 1)
3698   Вызывает UE_LOGF(LogAssetManager, Warning, "Too few arguments for DumpBundlesForAsset. Include the primary asset id (i.e. Map:Entry)")
3699   Завершает вызов без значения
3702 Объявляет — FString PrimaryAssetIdString = Args[0];
3703 Если (!PrimaryAssetIdString.Contains(TEXT(":")))
3705   Вызывает UE_LOGF(LogAssetManager, Warning, "Incorrect argument for DumpBundlesForAsset. Arg should be the primary asset id (i.e. Map:Entry)")
3706   Завершает вызов без значения
3709 Вызывает check(UAssetManager::IsInitialized())
3711 Объявляет — UAssetManager& Manager = Get();
3713 Объявляет — FPrimaryAssetId PrimaryAssetId(PrimaryAssetIdString);
3714 Объявляет — const TSharedPtr<FAssetBundleData, ESPMode::ThreadSafe>* FoundMap = Manager.CachedAssetBundles.Find(PrimaryAssetId);
3715 Если (!FoundMap)
3717   Вызывает UE_LOGF(LogAssetManager, Display, "Could not find bundles for primary asset %ls.", *PrimaryAssetIdString)
3718   Завершает вызов без значения
3721 Вызывает UE_LOGF(LogAssetManager, Display, "Dumping bundles for primary asset %ls...", *PrimaryAssetIdString)
3722 Перебор — for (const FAssetBundleEntry& Entry : (**FoundMap).Bundles)
3724   Вызывает UE_LOGF(LogAssetManager, Display, "  Bundle: %ls (%d assets)", *Entry.BundleName.ToString(), Entry.AssetPaths.Num())
3725   Перебор — for (const FTopLevelAssetPath& Path : Entry.AssetPaths)
3727     Вызывает UE_LOGF(LogAssetManager, Display, "    %ls", *Path.ToString())
```

<a id="sym-1316826"></a>

## UAssetManager::DumpAssetRegistryInfo

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3738 · function

```
void UAssetManager::DumpAssetRegistryInfo()
```

AST · строки 3738–3759

```
3740 Вызывает UE_LOGF(LogAssetManager, Log, "=========== Asset Registry Summary ===========")
3741 Вызывает UE_LOGF(LogAssetManager, Log, "Current Registry Memory:")
3743 Объявляет — UAssetManager& Manager = Get();
3746 Вызывает Manager.GetAssetRegistry().GetAllocatedSize(true)
3748 Ветка препроцессора — #if WITH_EDITOR
3749   Вызывает UE_LOGF(LogAssetManager, Log, "Estimated Cooked Registry Memory:")
3751   Объявляет — FAssetRegistryState State;
3752   Объявляет — FAssetRegistrySerializationOptions SaveOptions;
3754   Вызывает Manager.GetAssetRegistry().InitializeSerializationOptions(SaveOptions)
3755   Вызывает Manager.GetAssetRegistry().InitializeTemporaryAssetRegistryState(State, SaveOptions)
3757   Вызывает State.GetAllocatedSize(true)
```

<a id="sym-1316827"></a>

## UAssetManager::DumpReferencersForPackage

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3767 · function

```
void UAssetManager::DumpReferencersForPackage(const TArray<FString> & PackageNames)
```

AST · строки 3767–3801

```
3769 Если (PackageNames.Num() == 0)
3771   Завершает вызов без значения
3774 Вызывает check(UAssetManager::IsInitialized())
3775 Объявляет — UAssetManager& Manager = Get();
3776 Объявляет — IAssetRegistry& AssetRegistry = Manager.GetAssetRegistry();
3778 Объявляет — TArray<FString> ReportLines;
3780 Вызывает ReportLines.Add(TEXT("digraph { "))
3782 Перебор — for (const FString& PackageString : PackageNames)
3784   Объявляет — TArray<FAssetIdentifier> FoundReferencers;
3786   Вызывает AssetRegistry.GetReferencers(FName(*PackageString), FoundReferencers, UE::AssetRegistry::EDependencyCategory::Package)
3788   Перебор — for (const FAssetIdentifier& Identifier : FoundReferencers)
3790     Объявляет — FString ReferenceString = Identifier.ToString();
3792     Вызывает ReportLines.Add(FString::Printf(TEXT("\t\"%s\" -> \"%s\";"), *ReferenceString, *PackageString))
3794     Вызывает UE_LOGF(LogAssetManager, Log, "%ls depends on %ls", *ReferenceString, *PackageString)
3798 Вызывает ReportLines.Add(TEXT("}"))
3800 Вызывает Manager.WriteCustomReport(FString::Printf(TEXT("ReferencersForPackage%s%s.gv"), *PackageNames[0], *FDateTime::Now().ToString()), ReportLines)
```

<a id="sym-1316828"></a>

## UAssetManager::GetAllReferencersForPackage

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3803 · function

```
void UAssetManager::GetAllReferencersForPackage(TSet<FAssetData> & OutFoundAssets,const TArray<FName> & InPackageNames,int32 MaxDepth)
```

AST · строки 3803–3834

```
3805 Вызывает ensureMsgf(MaxDepth > 0, TEXT("Max depth to search for referencers should be greater than 0"))
3807 Объявляет — UAssetManager& Manager = Get();
3808 Объявляет — IAssetRegistry& AssetRegistry = Manager.GetAssetRegistry();
3810 Объявляет — TSet<FName> PackagesForNextLoop;
3811 Объявляет — TSet<FName> CurrentPackagesToProcess;
3813 Вызывает CurrentPackagesToProcess.Append(InPackageNames)
3814 Цикл — for (int32 CurrentDepth = 0; CurrentDepth < MaxDepth; CurrentDepth++)
3816   Перебор — for (const FName& PackageName : CurrentPackagesToProcess)
3818     Объявляет — FARFilter Filter;
3819     Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
3820     Вызывает AssetRegistry.GetReferencers(PackageName, Filter.PackageNames, UE::AssetRegistry::EDependencyCategory::Package)
3822     Объявляет — TArray<FAssetData> AssetReferencers;
3823     Вызывает AssetRegistry.GetAssets(Filter, AssetReferencers)
3824     Вызывает OutFoundAssets.Append(AssetReferencers)
3825     Перебор — for (const FAssetData& AssetData : AssetReferencers)
3827       Вызывает PackagesForNextLoop.Add(AssetData.PackageName)
3830   Вызывает CurrentPackagesToProcess.Reset()
3831   Вызывает CurrentPackagesToProcess.Append(PackagesForNextLoop)
3832   Вызывает PackagesForNextLoop.Reset()
```

<a id="sym-1316829"></a>

## UAssetManager::GetEncryptionKeyAssetTagName

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3836 · function

```
FName UAssetManager::GetEncryptionKeyAssetTagName()
```

AST · строки 3836–3840

```
3838 Объявляет — static const FName NAME_EncryptionKey("EncryptionKey");
3839 Возвращает NAME_EncryptionKey
```

<a id="sym-1316830"></a>

## UAssetManager::ShouldScanPrimaryAssetType

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3842 · function

```
bool UAssetManager::ShouldScanPrimaryAssetType(FPrimaryAssetTypeInfo & TypeInfo) const
```

AST · строки 3842–3865

```
3844 Если (!ensureMsgf(TypeInfo.PrimaryAssetType != PackageChunkType.GetName(), TEXT("Cannot use %s as an asset manager type, this is reserved for internal use"), *TypeInfo.PrimaryAssetType.ToString()))
3847   Возвращает false
3850 Если (TypeInfo.bIsEditorOnly && !GIsEditor)
3852   Возвращает false
3855 Объявляет — bool bIsValid, bBaseClassWasLoaded;
3856 Вызывает TypeInfo.FillRuntimeData(bIsValid, bBaseClassWasLoaded)
3858 Если (bBaseClassWasLoaded)
3861   Вызывает GetAssetRegistry().SetTemporaryCachingModeInvalidated()
3864 Возвращает bIsValid
```

<a id="sym-1316831"></a>

## UAssetManager::ScanPrimaryAssetTypesFromConfig

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3867 · function

```
void UAssetManager::ScanPrimaryAssetTypesFromConfig()
```

AST · строки 3867–3899

```
3869 Вызывает SCOPED_BOOT_TIMING("UAssetManager::ScanPrimaryAssetTypesFromConfig")
3870 Объявляет — IAssetRegistry& AssetRegistry = GetAssetRegistry();
3871 Объявляет — const UAssetManagerSettings& Settings = GetSettings();
3873 Вызывает PushBulkScanning()
3874 Объявляет — TGuardValue<bool> ScopeGuard(bScanningFromInitialConfig, true);
3876 Объявляет — double LastPumpTime = FPlatformTime::Seconds();
3877 Перебор — for (FPrimaryAssetTypeInfo TypeInfo : Settings.PrimaryAssetTypesToScan)
3880   Если (!ShouldScanPrimaryAssetType(TypeInfo))
3882     Переходит к следующей итерации — continue;
3885   Вызывает UE_CLOGF(AssetTypeMap.Find(TypeInfo.PrimaryAssetType), LogAssetManager, Error, "Found multiple \"%ls\" Primary Asset Type entries in \"Primary Asset Types To Scan\" config. Only a single entry per type is supported.", *TypeInfo.PrimaryAssetType.ToString())
3887   Вызывает ScanPathsForPrimaryAssets(TypeInfo.PrimaryAssetType, TypeInfo.AssetScanPaths, TypeInfo.AssetBaseClassLoaded, TypeInfo.bHasBlueprintClasses, TypeInfo.bIsEditorOnly, false)
3889   Вызывает SetPrimaryAssetTypeRules(TypeInfo.PrimaryAssetType, TypeInfo.Rules)
3891   Если (FPlatformTime::Seconds() > (LastPumpTime + 0.033f))
3893     Вызывает FPlatformApplicationMisc::PumpMessages(IsInGameThread())
3894     Записывает в LastPumpTime значение FPlatformTime::Seconds()
3898 Вызывает PopBulkScanning()
```

<a id="sym-1316832"></a>

## UAssetManager::ScanPrimaryAssetRulesFromConfig

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3901 · function

```
void UAssetManager::ScanPrimaryAssetRulesFromConfig()
```

AST · строки 3901–3921

```
3903 Объявляет — const UAssetManagerSettings& Settings = GetSettings();
3906 Перебор — for (const FPrimaryAssetRulesOverride& Override : Settings.PrimaryAssetRules)
3908   Если (Override.PrimaryAssetId.PrimaryAssetType == PrimaryAssetLabelType)
3910     Вызывает UE_LOGF(LogAssetManager, Error, "Cannot specify Rules overrides for Labels in ini! You most modify asset %ls!", *Override.PrimaryAssetId.ToString())
3911     Переходит к следующей итерации — continue;
3914   Вызывает SetPrimaryAssetRules(Override.PrimaryAssetId, Override.Rules)
3917 Перебор — for (const FPrimaryAssetRulesCustomOverride& Override : Settings.CustomPrimaryAssetRules)
3919   Вызывает ApplyCustomPrimaryAssetRulesOverride(Override)
```

<a id="sym-1316833"></a>

## UAssetManager::ApplyCustomPrimaryAssetRulesOverride

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3923 · function

```
void UAssetManager::ApplyCustomPrimaryAssetRulesOverride(const FPrimaryAssetRulesCustomOverride & CustomOverride)
```

AST · строки 3923–3935

```
3925 Объявляет — TArray<FPrimaryAssetId> PrimaryAssets;
3926 Вызывает GetPrimaryAssetIdList(CustomOverride.PrimaryAssetType, PrimaryAssets)
3928 Перебор — for (FPrimaryAssetId PrimaryAssetId : PrimaryAssets)
3930   Если (DoesPrimaryAssetMatchCustomOverride(PrimaryAssetId, CustomOverride))
3932     Вызывает SetPrimaryAssetRules(PrimaryAssetId, CustomOverride.Rules)
```

<a id="sym-1316834"></a>

## UAssetManager::DoesPrimaryAssetMatchCustomOverride

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3937 · function

```
bool UAssetManager::DoesPrimaryAssetMatchCustomOverride(FPrimaryAssetId PrimaryAssetId,const FPrimaryAssetRulesCustomOverride & CustomOverride) const
```

AST · строки 3937–3953

```
3939 Если (!CustomOverride.FilterDirectory.Path.IsEmpty())
3941   Объявляет — FSoftObjectPath AssetPath = GetPrimaryAssetPath(PrimaryAssetId);
3942   Объявляет — FString PathString = AssetPath.ToString();
3944   Если (!PathString.Contains(CustomOverride.FilterDirectory.Path))
3946     Возвращает false
3952 Возвращает true
```

<a id="sym-1316835"></a>

## UAssetManager::CallOrRegister_OnCompletedInitialScan

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3955 · function

```
void UAssetManager::CallOrRegister_OnCompletedInitialScan(FSimpleMulticastDelegate::FDelegate && Delegate)
```

AST · строки 3955–3965

```
3957 Если (IsInitialized() && Get().HasInitialScanCompleted())
3959   Вызывает Delegate.Execute()
3961 Иначе
3963   Вызывает OnCompletedInitialScanDelegate.Add(MoveTemp(Delegate))
```

<a id="sym-1316836"></a>

## UAssetManager::CallOrRegister_OnAssetManagerCreated

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3967 · function

```
void UAssetManager::CallOrRegister_OnAssetManagerCreated(FSimpleMulticastDelegate::FDelegate && Delegate)
```

AST · строки 3967–3977

```
3969 Если (IsInitialized())
3971   Вызывает Delegate.Execute()
3973 Иначе
3975   Вызывает OnAssetManagerCreatedDelegate.Add(MoveTemp(Delegate))
```

<a id="sym-1316837"></a>

## UAssetManager::HasInitialScanCompleted

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3979 · function

```
bool UAssetManager::HasInitialScanCompleted() const
```

AST · строки 3979–3982

```
3981 Возвращает bHasCompletedInitialScan
```

<a id="sym-1316838"></a>

## UAssetManager::Register_OnAddedAssetSearchRoot

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3984 · function

```
FDelegateHandle UAssetManager::Register_OnAddedAssetSearchRoot(FOnAddedAssetSearchRoot::FDelegate && Delegate)
```

AST · строки 3984–3987

```
3986 Возвращает OnAddedAssetSearchRootDelegate.Add(MoveTemp(Delegate))
```

<a id="sym-1316839"></a>

## UAssetManager::Unregister_OnAddedAssetSearchRoot

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3989 · function

```
void UAssetManager::Unregister_OnAddedAssetSearchRoot(FDelegateHandle DelegateHandle)
```

Передаёт управление OnAddedAssetSearchRootDelegate.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 3989–3992

```
3991 Вызывает OnAddedAssetSearchRootDelegate.Remove(DelegateHandle)
```

<a id="sym-1316840"></a>

## UAssetManager::ExpandVirtualPaths

Source/Runtime/Engine/Private/AssetManager.cpp, строка 3994 · function

```
bool UAssetManager::ExpandVirtualPaths(TArray<FString> & InOutPaths) const
```

AST · строки 3994–4045

```
3996 Объявляет — bool bMadeChange = false;
3997 Цикл — for (int32 ReadIndex = 0; ReadIndex < InOutPaths.Num(); ReadIndex++)
3999   Объявляет — const FString* PatternString = nullptr;
4000   Объявляет — const TArray<FString>* ReplacementStrings = nullptr;
4003   Если (InOutPaths[ReadIndex].Contains(AssetSearchRootsVirtualPath))
4005     Записывает в PatternString значение &AssetSearchRootsVirtualPath
4006     Записывает в ReplacementStrings значение &GetAssetSearchRoots(true)
4008   Иначе
4008     Если (InOutPaths[ReadIndex].Contains(DynamicSearchRootsVirtualPath))
4010       Записывает в PatternString значение &DynamicSearchRootsVirtualPath
4011       Записывает в ReplacementStrings значение &GetAssetSearchRoots(false)
4014   Если (PatternString)
4016     Записывает в bMadeChange значение true
4017     Объявляет — int32 NumReplacements = ReplacementStrings->Num();
4018     Если (NumReplacements == 0)
4021       Вызывает InOutPaths.RemoveAt(ReadIndex)
4022       Операция — ReadIndex--
4023       Переходит к следующей итерации — continue;
4027     Объявляет — FString ReadString = InOutPaths[ReadIndex];
4028     Если (NumReplacements > 1)
4030       Вызывает InOutPaths.InsertDefaulted(ReadIndex + 1, NumReplacements - 1)
4033     Цикл — for (int32 ReplaceIndex = 0; ReplaceIndex < NumReplacements; ReplaceIndex++)
4036       Записывает в InOutPaths[ReadIndex + ReplaceIndex] значение ReadString.Replace(**PatternString, *((*ReplacementStrings)[ReplaceIndex]))
4040     Обновляет ReadIndex операцией += с (NumReplacements - 1)
4044 Возвращает bMadeChange
```

<a id="sym-1316841"></a>

## UAssetManager::AddAssetSearchRoot

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4047 · function

```
void UAssetManager::AddAssetSearchRoot(const FString & NewRootPath)
```

AST · строки 4047–4062

```
4050 Объявляет — FString NormalizedPath = GetNormalizedPackagePath(NewRootPath, false);
4052 Если (AllAssetSearchRoots.Contains(NormalizedPath))
4054   Вызывает UE_LOGF(LogAssetManager, Error, "AddAssetSearchRoot called twice with path %ls!", *NormalizedPath)
4055   Завершает вызов без значения
4058 Вызывает AllAssetSearchRoots.Add(NormalizedPath)
4059 Вызывает AddedAssetSearchRoots.Add(NormalizedPath)
4061 Вызывает OnAddedAssetSearchRootDelegate.Broadcast(NormalizedPath)
```

<a id="sym-1316842"></a>

## UAssetManager::GetAssetSearchRoots

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4064 · function

```
const TArray<FString> & UAssetManager::GetAssetSearchRoots(bool bIncludeStartupRoots) const
```

Выбирает возвращаемое выражение по условию bIncludeStartupRoots. При истинном условии вычисляется AllAssetSearchRoots, при ложном — AddedAssetSearchRoots.

Границы Ctags · строки 4064–4067

```
4066 Возвращает bIncludeStartupRoots ? AllAssetSearchRoots : AddedAssetSearchRoots
```

<a id="sym-1316843"></a>

## UAssetManager::PostInitialAssetScan

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4069 · function

```
void UAssetManager::PostInitialAssetScan()
```

AST · строки 4069–4091

```
4072 Вызывает ScanPrimaryAssetRulesFromConfig()
4074 Записывает в bIsPrimaryAssetDirectoryCurrent значение true
4076 Если (!bHasCompletedInitialScan)
4079   Записывает в bHasCompletedInitialScan значение true
4080   Вызывает OnCompletedInitialScanDelegate.Broadcast()
4081   Вызывает OnCompletedInitialScanDelegate.Clear()
4084 Ветка препроцессора — #if WITH_EDITOR
4085   Если (bUpdateManagementDatabaseAfterScan)
4087     Записывает в bUpdateManagementDatabaseAfterScan значение false
4088     Вызывает UpdateManagementDatabase(EUpdateManagementDatabaseFlags::BuildChunkMap | EUpdateManagementDatabaseFlags::ForceRefresh)
```

<a id="sym-1316844"></a>

## UAssetManager::GetManagedPackageList

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4093 · function

```
bool UAssetManager::GetManagedPackageList(FPrimaryAssetId PrimaryAssetId,TArray<FName> & PackagePathList) const
```

AST · строки 4093–4111

```
4095 Объявляет — bool bFoundAny = false;
4096 Объявляет — TArray<FAssetIdentifier> FoundDependencies;
4097 Объявляет — TArray<FString> DependencyStrings;
4099 Объявляет — IAssetRegistry& AssetRegistry = GetAssetRegistry();
4100 Вызывает AssetRegistry.GetDependencies(PrimaryAssetId, FoundDependencies, UE::AssetRegistry::EDependencyCategory::Manage)
4102 Перебор — for (const FAssetIdentifier& Identifier : FoundDependencies)
4104   Если (Identifier.PackageName != NAME_None)
4106     Записывает в bFoundAny значение true
4107     Вызывает PackagePathList.Add(Identifier.PackageName)
4110 Возвращает bFoundAny
```

<a id="sym-1316845"></a>

## UAssetManager::GetPackageCookRuleManagers

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4113 · function

```
bool UAssetManager::GetPackageCookRuleManagers(FName PackageName,bool bRecurseToParents,TMap<FPrimaryAssetId,UE::AssetRegistry::EDependencyProperty> & Managers) const
```

Возвращает результат GetPackageManagersInternal с аргументами PackageName, true /* bUseCookRuleReferences */, bRecurseToParents, Managers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4113–4118

```
4116 Возвращает GetPackageManagersInternal(PackageName, true /* bUseCookRuleReferences */, bRecurseToParents, Managers)
```

<a id="sym-1316846"></a>

## UAssetManager::GetPackageManagers

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4120 · function

```
bool UAssetManager::GetPackageManagers(FName PackageName,bool bRecurseToParents,TSet<FPrimaryAssetId> & ManagerSet) const
```

AST · строки 4120–4130

```
4123 Объявляет — TMap<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty> Managers;
4124 Объявляет — bool bFoundAny = GetPackageManagers(PackageName, bRecurseToParents, Managers);
4125 Перебор — for (TPair<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty>& Pair : Managers)
4127   Вызывает ManagerSet.Add(Pair.Key)
4129 Возвращает bFoundAny
```

<a id="sym-1316847"></a>

## UAssetManager::GetPackageManagers

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4132 · function

```
bool UAssetManager::GetPackageManagers(FName PackageName,bool bRecurseToParents,TMap<FPrimaryAssetId,UE::AssetRegistry::EDependencyProperty> & Managers) const
```

Возвращает результат GetPackageManagersInternal с аргументами PackageName, false /* bUseCookRuleReferences */, bRecurseToParents, Managers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4132–4137

```
4135 Возвращает GetPackageManagersInternal(PackageName, false /* bUseCookRuleReferences */, bRecurseToParents, Managers)
```

<a id="sym-1316848"></a>

## UAssetManager::GetPackageManagersInternal

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4139 · function

```
bool UAssetManager::GetPackageManagersInternal(FName PackageName,bool bUseCookRuleReferences,bool bRecurseToParents,TMap<FPrimaryAssetId,UE::AssetRegistry::EDependencyProperty> & Managers) const
```

AST · строки 4139–4208

```
4143 Объявляет — IAssetRegistry& AssetRegistry = GetAssetRegistry();
4144 Объявляет — auto UnionManageProperties = [](UE::AssetRegistry::EDependencyProperty A, UE::AssetRegistry::EDependencyProperty B) { return A | B; };
4151 Объявляет — const TMap<FPrimaryAssetId, TArray<FPrimaryAssetId>>& UsedParentMap = bUseCookRuleReferences ? CookRuleManagementParentMap : ManagementParentMap;
4153 Объявляет — UE::AssetRegistry::EDependencyProperty RequiredProperties = bUseCookRuleReferences ? UE::AssetRegistry::EDependencyProperty::CookRule : UE::AssetRegistry::EDependencyProperty::None;
4156 Объявляет — bool bFoundAny = false;
4157 Объявляет — TArray<FAssetDependency> ReferencingPrimaryAssets;
4158 Вызывает ReferencingPrimaryAssets.Reserve(128)
4160 Объявляет — UE::AssetRegistry::FDependencyQuery RequiredPropertiesQuery;
4161 Записывает в RequiredPropertiesQuery.Required значение RequiredProperties
4162 Вызывает AssetRegistry.GetReferencers(PackageName, ReferencingPrimaryAssets, UE::AssetRegistry::EDependencyCategory::Manage, RequiredPropertiesQuery)
4165 Цикл — for (int32 IdentifierIndex = 0; IdentifierIndex < ReferencingPrimaryAssets.Num(); IdentifierIndex++)
4167   Объявляет — FAssetDependency& AssetDependency = ReferencingPrimaryAssets[IdentifierIndex];
4168   Объявляет — FPrimaryAssetId PrimaryAssetId = AssetDependency.AssetId.GetPrimaryAssetId();
4169   Если (!PrimaryAssetId.IsValid())
4171     Переходит к следующей итерации — continue;
4173   Записывает в bFoundAny значение true
4174   Объявляет — UE::AssetRegistry::EDependencyProperty& ExistingProperties = Managers.FindOrAdd( PrimaryAssetId, UE::AssetRegistry::EDependencyProperty::None);
4176   Записывает в ExistingProperties значение UnionManageProperties(ExistingProperties, AssetDependency.Properties)
4178   Если (bRecurseToParents)
4180     Объявляет — const TArray<FPrimaryAssetId>* ManagementParents = UsedParentMap.Find(PrimaryAssetId);
4181     Если (ManagementParents)
4185       Объявляет — UE::AssetRegistry::EDependencyCategory IndirectCategory = AssetDependency.Category;
4186       Объявляет — UE::AssetRegistry::EDependencyProperty IndirectProperties = AssetDependency.Properties;
4187       Вызывает EnumRemoveFlags(IndirectProperties, UE::AssetRegistry::EDependencyProperty::Direct)
4188       Перебор — for (const FPrimaryAssetId& Manager : *ManagementParents)
4191         Объявляет — UE::AssetRegistry::EDependencyProperty& ExistingParent = Managers.FindOrAdd(Manager, (UE::AssetRegistry::EDependencyProperty)-1);
4193         Если (ExistingParent == (UE::AssetRegistry::EDependencyProperty)-1)
4195           Записывает в ExistingParent значение UE::AssetRegistry::EDependencyProperty::None
4197           Объявляет — FAssetDependency& Added = ReferencingPrimaryAssets.Emplace_GetRef();
4198           Записывает в Added.AssetId значение Manager
4199           Записывает в Added.Category значение IndirectCategory
4201           Записывает в Added.Properties значение IndirectProperties
4207 Возвращает bFoundAny
```

<a id="sym-1316849"></a>

## UAssetManager::GetPackageManagersInternal::__anonff18fbd30e02

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4145 · function

```
UAssetManager::GetPackageManagersInternal::__anonff18fbd30e02(UE::AssetRegistry::EDependencyProperty A, UE::AssetRegistry::EDependencyProperty B)
```

Лямбда AST · строки 4145–4147

```
4144 Захват лямбды — []
4146 Возвращает A | B
```

<a id="sym-1316850"></a>

## UAssetManager::StartInitialLoading

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4210 · function

```
void UAssetManager::StartInitialLoading()
```

AST · строки 4210–4221

```
4213 Вызывает GetAssetRegistry().WaitForPremadeAssetRegistry()
4215 Вызывает GInitialBulkScan.StartOnce(this)
4217 Вызывает ScanPrimaryAssetTypesFromConfig()
4219 Вызывает OnAssetManagerCreatedDelegate.Broadcast()
4220 Вызывает OnAssetManagerCreatedDelegate.Clear()
```

<a id="sym-1316851"></a>

## UAssetManager::FinishInitialLoading

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4223 · function

```
void UAssetManager::FinishInitialLoading()
```

AST · строки 4223–4242

```
4226 Объявляет — bool bWaitingOnDeferredScan = false;
4228 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
4230   Объявляет — const FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
4232   Если (TypeData.DeferredAssetScanPaths.Num())
4234     Записывает в bWaitingOnDeferredScan значение true
4238 Если (!bWaitingOnDeferredScan)
4240   Вызывает PostInitialAssetScan()
```

<a id="sym-1316852"></a>

## UAssetManager::IsPathExcludedFromScan

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4244 · function

```
bool UAssetManager::IsPathExcludedFromScan(const FString & Path) const
```

AST · строки 4244–4257

```
4246 Объявляет — const UAssetManagerSettings& Settings = GetSettings();
4248 Перебор — for (const FDirectoryPath& ExcludedPath : Settings.DirectoriesToExclude)
4250   Если (Path.Contains(ExcludedPath.Path))
4252     Возвращает true
4256 Возвращает false
```

<a id="sym-1316853"></a>

## UAssetManager::IsScanningFromInitialConfig

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4259 · function

```
bool UAssetManager::IsScanningFromInitialConfig() const
```

AST · строки 4259–4262

```
4261 Возвращает bScanningFromInitialConfig
```

<a id="sym-1316854"></a>

## UAssetManager::GetContentRootPathFromPackageName

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4264 · function

```
bool UAssetManager::GetContentRootPathFromPackageName(const FString & PackageName,FString & OutContentRootPath)
```

AST · строки 4264–4277

```
4266 Если (PackageName.StartsWith(TEXT("/"), ESearchCase::CaseSensitive))
4268   Объявляет — const int32 SecondSlashIndex = PackageName.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, 1);
4269   Если (SecondSlashIndex != INDEX_NONE)
4271     Записывает в OutContentRootPath значение PackageName.Mid(0, SecondSlashIndex + 1)
4272     Возвращает true
4276 Возвращает false
```

<a id="sym-1316855"></a>

## UAssetManager::NormalizePackagePath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4279 · function

```
void UAssetManager::NormalizePackagePath(FString & InOutPath,bool bIncludeFinalSlash)
```

AST · строки 4279–4293

```
4281 Вызывает InOutPath.ReplaceInline(TEXT("//"), TEXT("/"), ESearchCase::CaseSensitive)
4283 Объявляет — bool bEndsInSlash = InOutPath.EndsWith(TEXT("/"), ESearchCase::CaseSensitive);
4285 Если (bIncludeFinalSlash && !bEndsInSlash)
4287   Обновляет InOutPath операцией += с TEXT("/")
4289 Иначе
4289   Если (!bIncludeFinalSlash && bEndsInSlash)
4291     Вызывает InOutPath.LeftChopInline(1)
```

<a id="sym-1316856"></a>

## UAssetManager::GetNormalizedPackagePath

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4295 · function

```
FString UAssetManager::GetNormalizedPackagePath(const FString & InPath,bool bIncludeFinalSlash)
```

AST · строки 4295–4300

```
4297 Объявляет — FString ReturnPath = InPath;
4298 Вызывает NormalizePackagePath(ReturnPath, bIncludeFinalSlash)
4299 Возвращает MoveTemp(ReturnPath)
```

<a id="sym-1316857"></a>

## UAssetManager::WarnAboutInvalidPrimaryAsset

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4302 · function

```
void UAssetManager::WarnAboutInvalidPrimaryAsset(const FPrimaryAssetId & PrimaryAssetId,const FString & Message) const
```

AST · строки 4302–4323

```
4304 Если (!WarningInvalidAssets.Contains(PrimaryAssetId))
4306   Вызывает WarningInvalidAssets.Add(PrimaryAssetId)
4308   Объявляет — const UAssetManagerSettings& Settings = GetSettings();
4309   Если (Settings.bShouldWarnAboutInvalidAssets)
4311     Объявляет — const TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetId.PrimaryAssetType);
4313     Если (FoundType)
4315       Вызывает UE_LOGF(LogAssetManager, Warning, "Invalid Primary Asset Id %ls: %ls", *PrimaryAssetId.ToString(), *Message)
4317     Иначе
4319       Вызывает UE_LOGF(LogAssetManager, Warning, "Invalid Primary Asset Type %ls: %ls", *PrimaryAssetId.ToString(), *Message)
```

<a id="sym-1316858"></a>

## UAssetManager::InvalidatePrimaryAssetDirectory

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4325 · function

```
void UAssetManager::InvalidatePrimaryAssetDirectory()
```

Выполняет присваивание bIsPrimaryAssetDirectoryCurrent из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4325–4328

```
4327 Записывает в bIsPrimaryAssetDirectoryCurrent значение false
```

<a id="sym-1316859"></a>

## UAssetManager::RefreshPrimaryAssetDirectory

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4330 · function

```
void UAssetManager::RefreshPrimaryAssetDirectory(bool bForceRefresh)
```

AST · строки 4330–4378

```
4332 Вызывает WarningInvalidAssets.Reset()
4335 Если (!HasInitialScanCompleted())
4337   Завершает вызов без значения
4340 Если (bForceRefresh || !bIsPrimaryAssetDirectoryCurrent)
4342   Вызывает PushBulkScanning()
4343   Объявляет — TGuardValue<bool> ScopeGuard(bScanningFromInitialConfig, true);
4345   Перебор — for (TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
4347     Объявляет — FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
4350     Объявляет — bool bIsValid, bBaseClassWasLoaded;
4351     Вызывает TypeData.Info.FillRuntimeData(bIsValid, bBaseClassWasLoaded)
4353     Если (bBaseClassWasLoaded)
4356       Вызывает GetAssetRegistry().SetTemporaryCachingModeInvalidated()
4359     Если (!bIsValid)
4361       Переходит к следующей итерации — continue;
4364     Если (TypeData.Info.AssetScanPaths.Num())
4367       Вызывает TypeData.ResetAssets(AssetPathMap)
4370       Вызывает ScanPathsForPrimaryAssets(TypePair.Key, TypeData.Info.AssetScanPaths, TypeData.Info.AssetBaseClassLoaded, TypeData.Info.bHasBlueprintClasses, TypeData.Info.bIsEditorOnly, false)
4374   Вызывает PopBulkScanning()
4376   Вызывает PostInitialAssetScan()
```

<a id="sym-1316860"></a>

## UAssetManager::ShouldSetManager

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4382 · function

```
EAssetSetManagerResult::Type UAssetManager::ShouldSetManager(UE::AssetRegistry::FShouldSetManagerContext & Context) const
```

AST · строки 4382–4432

```
4384 Объявляет — FPrimaryAssetId ManagerPrimaryAssetId = Context.Manager.GetPrimaryAssetId();
4385 Объявляет — FPrimaryAssetId TargetPrimaryAssetId = Context.Target.GetPrimaryAssetId();
4386 Если (TargetPrimaryAssetId.IsValid())
4389   Возвращает EAssetSetManagerResult::SetButDoNotRecurse
4393 Если (EnumHasAnyFlags(Context.TargetAssetFlags, UE::AssetRegistry::EAssetSetManagerAssetFlags::ScriptPackage))
4395   Возвращает EAssetSetManagerResult::DoNotSet
4398 Если (Context.EdgeFlags & EAssetSetManagerFlags::TargetHasExistingManager)
4401   Если (Context.EdgeFlags & EAssetSetManagerFlags::IsDirectSet)
4403     Возвращает EAssetSetManagerResult::SetButDoNotRecurse
4405   Иначе
4407     Возвращает EAssetSetManagerResult::DoNotSet
4410 Иначе
4410   Если (Context.EdgeFlags & EAssetSetManagerFlags::TargetHasDirectManager)
4414     Объявляет — bool bIsOwnershipReference = Context.EdgeFlags & EAssetSetManagerFlags::IsDirectSet;
4416     Если (ManagerPrimaryAssetId.PrimaryAssetType == MapType)
4419       Записывает в bIsOwnershipReference значение true
4422     Если (bIsOwnershipReference)
4424       Возвращает EAssetSetManagerResult::SetButDoNotRecurse
4426     Иначе
4428       Возвращает EAssetSetManagerResult::DoNotSet
4431 Возвращает EAssetSetManagerResult::SetAndRecurse
```

<a id="sym-1316861"></a>

## UAssetManager::OnAssetRegistryFilesLoaded

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4434 · function

```
void UAssetManager::OnAssetRegistryFilesLoaded()
```

AST · строки 4434–4455

```
4436 Вызывает PushBulkScanning()
4437 Объявляет — TGuardValue<bool> ScopeGuard(bScanningFromInitialConfig, true);
4439 Перебор — for (TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
4441   Объявляет — FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
4443   Если (TypeData.DeferredAssetScanPaths.Num())
4446     Вызывает ScanPathsForPrimaryAssets(TypePair.Key, TypeData.DeferredAssetScanPaths.Array(), TypeData.Info.AssetBaseClassLoaded, TypeData.Info.bHasBlueprintClasses, TypeData.Info.bIsEditorOnly, false)
4448     Вызывает TypeData.DeferredAssetScanPaths.Empty()
4452 Вызывает PopBulkScanning()
4454 Вызывает PostInitialAssetScan()
```

<a id="sym-1316862"></a>

## UAssetManager::UpdateManagementDatabase

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4457 · function

```
void UAssetManager::UpdateManagementDatabase(bool bForceRefresh)
```

AST · строки 4457–4465

```
4459 Объявляет — EUpdateManagementDatabaseFlags UpdateFlags = EUpdateManagementDatabaseFlags::BuildChunkMap;
4460 Если (bForceRefresh)
4462   Обновляет UpdateFlags операцией |= с EUpdateManagementDatabaseFlags::ForceRefresh
4464 Вызывает UpdateManagementDatabase(UpdateFlags)
```

<a id="sym-1316863"></a>

## UAssetManager::UpdateManagementDatabase

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4467 · function

```
void UAssetManager::UpdateManagementDatabase(EUpdateManagementDatabaseFlags InFlags)
```

AST · строки 4467–4702

```
4469 Если (!GIsEditor)
4472   Вызывает UE_LOGF(LogAssetManager, Error, "UpdateManagementDatabase does not work in standalone game because it doesn't load the entire Asset Registry!")
4476 Объявляет — IAssetRegistry& AssetRegistry = GetAssetRegistry();
4478 Если (AssetRegistry.IsGathering())
4480   Записывает в bUpdateManagementDatabaseAfterScan значение true
4481   Завершает вызов без значения
4484 Объявляет — const bool bForceRefresh = EnumHasAnyFlags(InFlags, EUpdateManagementDatabaseFlags::ForceRefresh);
4485 Если (bIsManagementDatabaseCurrent && !bForceRefresh)
4487   Завершает вызов без значения
4489 Вызывает LLM_SCOPE_BYTAG(AssetManager)
4491 Вызывает CookRuleManagementParentMap.Reset()
4492 Вызывает ManagementParentMap.Reset()
4495 Вызывает ApplyPrimaryAssetLabels()
4498 Объявляет — TMap<int32, TMultiMap<FAssetIdentifier, FAssetIdentifier> > PriorityManagementMap;
4501 Объявляет — TMultiMap<FAssetIdentifier, FAssetIdentifier> NoReferenceManagementMap;
4504 Объявляет — const UProjectPackagingSettings* ProjectPackagingSettings = GetDefault<UProjectPackagingSettings>();
4505 Объявляет — const bool bWillBuildChunkMap = ProjectPackagingSettings && ProjectPackagingSettings->bGenerateChunks && EnumHasAnyFlags(InFlags, EUpdateManagementDatabaseFlags::BuildChunkMap);
4506 Объявляет — TSet<FName> PackagesToUpdateChunksFor;
4507 Объявляет — TArray<FName> AssetPackagesReferenced;
4509 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
4511   Объявляет — const FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
4513   Перебор — for (const TPair<FName, FPrimaryAssetData>& NamePair : TypeData.GetAssets())
4515     Объявляет — const FPrimaryAssetData& NameData = NamePair.Value;
4516     Объявляет — FPrimaryAssetId PrimaryAssetId(TypePair.Key, NamePair.Key);
4518     Объявляет — FPrimaryAssetRules Rules = GetPrimaryAssetRules(PrimaryAssetId);
4521     Вызывает AssetPackagesReferenced.Reset()
4523     Объявляет — const FSoftObjectPath& AssetRef = NameData.GetAssetPtr().ToSoftObjectPath();
4525     Если (AssetRef.IsValid())
4527       Объявляет — FName PackageName = FName(*AssetRef.GetLongPackageName());
4529       Если (PackageName == NAME_None)
4531         Вызывает UE_LOGF(LogAssetManager, Warning, "Ignoring 'None' reference originating from %ls from NameData", *PrimaryAssetId.ToString())
4533       Иначе
4535         Вызывает AssetPackagesReferenced.Add(PackageName)
4536         Если (bWillBuildChunkMap)
4538           Вызывает PackagesToUpdateChunksFor.Add(PackageName)
4545     Если (const TSharedPtr<FAssetBundleData, ESPMode::ThreadSafe>* BundleMap = CachedAssetBundles.Find(PrimaryAssetId))
4547       Перебор — for (const FAssetBundleEntry& Entry : (**BundleMap).Bundles)
4549         Перебор — for (const FTopLevelAssetPath& BundleAssetRef : Entry.AssetPaths)
4551           Объявляет — FName PackageName = BundleAssetRef.GetPackageName();
4553           Если (PackageName.IsNone())
4555             Вызывает UE_LOGF(LogAssetManager, Warning, "Ignoring 'None' reference originating from %ls from Bundle %ls", *PrimaryAssetId.ToString(), *PrimaryAssetId.ToString())
4557           Иначе
4559             Вызывает AssetPackagesReferenced.Add(PackageName)
4560             Если (bWillBuildChunkMap)
4562               Вызывает PackagesToUpdateChunksFor.Add(PackageName)
4569     Вызывает Algo::Sort(AssetPackagesReferenced, FNameLexicalLess())
4570     Вызывает AssetPackagesReferenced.SetNum(Algo::Unique(AssetPackagesReferenced), EAllowShrinking::No)
4571     Перебор — for (const FName& AssetPackage : AssetPackagesReferenced)
4573       Объявляет — TMultiMap<FAssetIdentifier, FAssetIdentifier>& ManagerMap = Rules.bApplyRecursively ? PriorityManagementMap.FindOrAdd(Rules.Priority) : NoReferenceManagementMap;
4575       Вызывает ManagerMap.Add(PrimaryAssetId, AssetPackage)
4580 Объявляет — TArray<int32> PriorityArray;
4581 Вызывает PriorityManagementMap.GenerateKeyArray(PriorityArray)
4584 Вызывает PriorityArray.Sort([](const int32& LHS, const int32& RHS) { return LHS > RHS; })
4586 Объявляет — FScopedSlowTask SlowTask(PriorityArray.Num(), LOCTEXT("BuildingManagementDatabase", "Building Asset Management Database"));
4587 Объявляет — const bool bShowCancelButton = false;
4588 Объявляет — const bool bAllowInPIE = true;
4589 Вызывает SlowTask.MakeDialog(bShowCancelButton, bAllowInPIE)
4591 Объявляет — auto SetManagerPredicate = [this, bWillBuildChunkMap, &PackagesToUpdateChunksFor](UE::AssetRegistry::FShouldSetManagerContext& Context) { EAssetSetManagerResult::Type Result = this->ShouldSetManager(Context); if (bWillBuildChunkMap && Result != EAssetSetManagerResult::DoNotSet && Context.Target.IsPackage()) { PackagesToUpdateChunksFor.Add(Context.Target.PackageName); } return Result; };
4600 Объявляет — auto SetManagerPredicateDirectSet = [](UE::AssetRegistry::FShouldSetManagerContext& Context) { return EAssetSetManagerResult::SetButDoNotRecurse; };
4605 Объявляет — UE::AssetRegistry::FSetManageReferencesContext SetManageContext;
4607 Цикл — for (int32 PriorityIndex = 0; PriorityIndex < PriorityArray.Num(); PriorityIndex++)
4609   Записывает в SetManageContext.ManagerMap значение PriorityManagementMap.Find(PriorityArray[PriorityIndex])
4610   Записывает в SetManageContext.bClearExisting значение PriorityIndex == 0
4611   Записывает в SetManageContext.RecurseType значение UE::AssetRegistry::EDependencyCategory::Package
4612   Записывает в SetManageContext.ShouldSetManager значение SetManagerPredicate
4613   Вызывает SlowTask.EnterProgressFrame(1)
4615   Вызывает AssetRegistry.SetManageReferences(SetManageContext)
4618 Записывает в SetManageContext.bClearExisting значение false
4619 Записывает в SetManageContext.RecurseType значение UE::AssetRegistry::EDependencyCategory::None
4620 Записывает в SetManageContext.ShouldSetManager значение SetManagerPredicateDirectSet
4623 Если (NoReferenceManagementMap.Num() > 0)
4625   Записывает в SetManageContext.ManagerMap значение &NoReferenceManagementMap
4626   Вызывает AssetRegistry.SetManageReferences(SetManageContext)
4629 Объявляет — TMultiMap<FAssetIdentifier, FAssetIdentifier> PrimaryAssetIdManagementMap;
4630 Объявляет — TArray<int32> ChunkList;
4631 Объявляет — TArray<int32> ExistingChunkList;
4634 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
4636   Объявляет — const FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
4638   Перебор — for (const TPair<FName, FPrimaryAssetData>& NamePair : TypeData.GetAssets())
4640     Объявляет — const FPrimaryAssetData& NameData = NamePair.Value;
4641     Объявляет — FPrimaryAssetId PrimaryAssetId(TypePair.Key, NamePair.Key);
4642     Объявляет — const FSoftObjectPath& AssetRef = NameData.GetAssetPtr().ToSoftObjectPath();
4646     Объявляет — TMap<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty> Managers;
4648     Если (AssetRef.IsValid())
4650       Объявляет — FName PackageName = FName(*AssetRef.GetLongPackageName());
4652       Если (GetPackageManagers(PackageName, false, Managers) && Managers.Num() > 1)
4655         Перебор — for (const TPair<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty>& ManagerPair : Managers)
4657           Если (ManagerPair.Key != PrimaryAssetId)
4660             Если (EnumHasAnyFlags(ManagerPair.Value, UE::AssetRegistry::EDependencyProperty::CookRule))
4662               Вызывает CookRuleManagementParentMap.FindOrAdd(PrimaryAssetId).AddUnique(ManagerPair.Key)
4664             Вызывает ManagementParentMap.FindOrAdd(PrimaryAssetId).AddUnique(ManagerPair.Key)
4666             Вызывает PrimaryAssetIdManagementMap.Add(ManagerPair.Key, PrimaryAssetId)
4671     Иначе
4673       Вызывает Managers.Add(PrimaryAssetId, UE::AssetRegistry::EDependencyProperty::ManageMask)
4678     Вызывает ChunkList.Reset()
4679     Объявляет — TSet<FPrimaryAssetId> ManagersSet;
4680     Вызывает Managers.GetKeys(ManagersSet)
4681     Вызывает GetPrimaryAssetSetChunkIds(ManagersSet, nullptr, ExistingChunkList, ChunkList)
4683     Перебор — for (int32 ChunkId : ChunkList)
4685       Объявляет — FPrimaryAssetId ChunkPrimaryAsset = CreatePrimaryAssetIdFromChunkId(ChunkId);
4686       Вызывает PrimaryAssetIdManagementMap.Add(ChunkPrimaryAsset, PrimaryAssetId)
4691 Если (PrimaryAssetIdManagementMap.Num() > 0)
4693   Записывает в SetManageContext.ManagerMap значение &PrimaryAssetIdManagementMap
4694   Вызывает AssetRegistry.SetManageReferences(SetManageContext)
4697 Если (bWillBuildChunkMap)
4699   Записывает в CachedChunkMap значение BuildChunkMap(PackagesToUpdateChunksFor, {}, {})
4701 Записывает в bIsManagementDatabaseCurrent значение true
```

<a id="sym-1316864"></a>

## UAssetManager::UpdateManagementDatabase::__anonff18fbd30f02

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4584 · function

```
UAssetManager::UpdateManagementDatabase::__anonff18fbd30f02(const int32& LHS, const int32& RHS)
```

Лямбда AST · строки 4584–4584

```
4584 Захват лямбды — []
4584 Возвращает LHS > RHS
```

<a id="sym-1316865"></a>

## UAssetManager::UpdateManagementDatabase::__anonff18fbd31002

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4592 · function

```
UAssetManager::UpdateManagementDatabase::__anonff18fbd31002(UE::AssetRegistry::FShouldSetManagerContext& Context)
```

Лямбда AST · строки 4592–4599

```
4591 Захват лямбды — [this, bWillBuildChunkMap, &PackagesToUpdateChunksFor]
4593 Объявляет — EAssetSetManagerResult::Type Result = this->ShouldSetManager(Context);
4594 Если (bWillBuildChunkMap && Result != EAssetSetManagerResult::DoNotSet && Context.Target.IsPackage())
4596   Вызывает PackagesToUpdateChunksFor.Add(Context.Target.PackageName)
4598 Возвращает Result
```

<a id="sym-1316866"></a>

## UAssetManager::UpdateManagementDatabase::__anonff18fbd31102

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4601 · function

```
UAssetManager::UpdateManagementDatabase::__anonff18fbd31102(UE::AssetRegistry::FShouldSetManagerContext& Context)
```

Лямбда AST · строки 4601–4603

```
4600 Захват лямбды — []
4602 Возвращает EAssetSetManagerResult::SetButDoNotRecurse
```

<a id="sym-1316867"></a>

## UAssetManager::GetChunkManagementMap

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4704 · function

```
const TMap<int32,FAssetManagerChunkInfo> & UAssetManager::GetChunkManagementMap() const
```

Границы Ctags · строки 4704–4707

```
4706 Возвращает CachedChunkMap
```

<a id="sym-1316868"></a>

## UAssetManager::ApplyPrimaryAssetLabels

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4709 · function

```
void UAssetManager::ApplyPrimaryAssetLabels()
```

AST · строки 4709–4722

```
4712 Объявляет — FSoftObjectPathSerializationScope SerializationScope(NAME_None, NAME_None, ESoftObjectPathCollectType::NeverCollect, ESoftObjectPathSerializeType::AlwaysSerialize);
4714 Объявляет — TSharedPtr<FStreamableHandle> Handle = LoadPrimaryAssetsWithType(PrimaryAssetLabelType);
4716 Если (Handle.IsValid())
4718   Вызывает Handle->WaitUntilComplete()
```

<a id="sym-1316869"></a>

## UAssetManager::ModifyCook

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4724 · function

```
void UAssetManager::ModifyCook(TConstArrayView<const ITargetPlatform * > TargetPlatforms,TArray<FName> & PackagesToCook,TArray<FName> & PackagesToNeverCook)
```

AST · строки 4724–4825

```
4726 Вызывает check(TargetPlatforms.Num() > 0)
4727 Записывает в bTargetPlatformsAllowDevelopmentObjects значение TargetPlatforms[0]->AllowsDevelopmentObjects()
4728 Перебор — for (const ITargetPlatform* TargetPlatform : TargetPlatforms.Slice(1,TargetPlatforms.Num() - 1))
4730   Если (TargetPlatform->AllowsDevelopmentObjects() != bTargetPlatformsAllowDevelopmentObjects)
4732     Объявляет — const ITargetPlatform* PlatformThatDoesNotAllow = bTargetPlatformsAllowDevelopmentObjects ? TargetPlatform : TargetPlatforms[0];
4734     Вызывает UE_LOGF(LogAssetManager, Error, "Cooking platform %ls and %ls in a single cook is not supported, because they have different values for AllowsDevelopmentObjects. " "This cook session will use AllowsDevelopmentObjects = true, which will add packages to platform %ls that should not be present.", *TargetPlatforms[0]->PlatformName(), *TargetPlatform->PlatformName(), *PlatformThatDoesNotAllow->PlatformName())
4738     Записывает в bTargetPlatformsAllowDevelopmentObjects значение true
4739     Выходит из ближайшего цикла или switch — break;
4743 Вызывает UpdateManagementDatabase()
4746 Объявляет — TArray<FPrimaryAssetTypeInfo> TypeList;
4748 Вызывает GetPrimaryAssetTypeInfoList(TypeList)
4750 Объявляет — bool bIncludeDevelopmentAssets = !bOnlyCookProductionAssets || bTargetPlatformsAllowDevelopmentObjects;
4753 Объявляет — FName TransientPackageName = GetTransientPackage()->GetFName();
4756 Объявляет — TSet<FName> PackagesToCookSet(PackagesToCook);
4757 Объявляет — TSet<FName> PackagesToNeverCookSet(PackagesToNeverCook);
4760 Объявляет — TArray<FName> AssetPackages;
4761 Перебор — for (const FPrimaryAssetTypeInfo& TypeInfo : TypeList)
4764   Объявляет — TArray<FPrimaryAssetId> AssetIdList;
4765   Вызывает GetPrimaryAssetIdList(TypeInfo.PrimaryAssetType, AssetIdList)
4766   Вызывает AssetPackages.Reset()
4768   Перебор — for (const FPrimaryAssetId& PrimaryAssetId : AssetIdList)
4770     Объявляет — FAssetData AssetData;
4771     Если (GetPrimaryAssetData(PrimaryAssetId, AssetData) && AssetData.PackageName != TransientPackageName)
4774       Вызывает AssetPackages.Add(AssetData.PackageName)
4778     Объявляет — TArray<FAssetBundleEntry> FoundEntries;
4779     Если (GetAssetBundleEntries(PrimaryAssetId, FoundEntries))
4781       Перебор — for (const FAssetBundleEntry& FoundEntry : FoundEntries)
4783         Перебор — for (const FTopLevelAssetPath& FoundReference : FoundEntry.AssetPaths)
4785           Объявляет — FName PackageName = FoundReference.GetPackageName();
4786           Вызывает AssetPackages.Add(PackageName)
4791   Вызывает Algo::Sort(AssetPackages, FNameFastLess())
4792   Вызывает AssetPackages.SetNum(Algo::Unique(AssetPackages), EAllowShrinking::No)
4794   Перебор — for (FName PackageName : AssetPackages)
4796     Объявляет — EPrimaryAssetCookRule CookRule = GetPackageCookRule(PackageName);
4797     Объявляет — bool bAlwaysCook = CookRule == EPrimaryAssetCookRule::AlwaysCook || (bIncludeDevelopmentAssets && ( CookRule == EPrimaryAssetCookRule::DevelopmentAlwaysProductionUnknownCook || CookRule == EPrimaryAssetCookRule::DevelopmentAlwaysProductionNeverCook));
4801     Объявляет — bool bCanCook = VerifyCanCookPackage(nullptr, PackageName, false);
4803     Если (bAlwaysCook && bCanCook && !TypeInfo.bIsEditorOnly)
4806       Объявляет — bool bAlreadyInSet;
4807       Вызывает PackagesToCookSet.Add(PackageName, &bAlreadyInSet)
4808       Если (!bAlreadyInSet)
4810         Вызывает PackagesToCook.Add(PackageName)
4813     Иначе
4813       Если (!bCanCook)
4816         Объявляет — bool bAlreadyInSet;
4817         Вызывает PackagesToNeverCookSet.Add(PackageName, &bAlreadyInSet)
4818         Если (!bAlreadyInSet)
4820           Вызывает PackagesToNeverCook.Add(PackageName)
```

<a id="sym-1316870"></a>

## UAssetManager::ModifyDLCCook

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4827 · function

```
void UAssetManager::ModifyDLCCook(const FString & DLCName,TConstArrayView<const ITargetPlatform * > TargetPlatforms,TArray<FName> & PackagesToCook,TArray<FName> & PackagesToNeverCook)
```

AST · строки 4827–4857

```
4830 Вызывает UE_LOGF(LogAssetManager, Display, "ModifyDLCCook: Scanning Plugin Directory %ls for assets, and adding them to the cook list", *DLCName)
4831 Объявляет — FString DLCPath;
4832 Объявляет — FString ExternalMountPointName;
4833 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(DLCName))
4835   Записывает в DLCPath значение Plugin->GetContentDir()
4836   Записывает в ExternalMountPointName значение Plugin->GetMountedAssetPath()
4838 Иначе
4840   Записывает в DLCPath значение FPaths::ProjectPluginsDir() / DLCName / TEXT("Content")
4841   Записывает в ExternalMountPointName значение FString::Printf(TEXT("/%s/"), *DLCName)
4844 Объявляет — TArray<FString> Files;
4845 Вызывает IFileManager::Get().FindFilesRecursive(Files, *DLCPath, *(FString("*") + FPackageName::GetAssetPackageExtension()), true, false, false)
4846 Вызывает IFileManager::Get().FindFilesRecursive(Files, *DLCPath, *(FString("*") + FPackageName::GetMapPackageExtension()), true, false, false)
4847 Перебор — for (const FString& CurrentFile : Files)
4849   Объявляет — const FString StdFile = FPaths::CreateStandardFilename(CurrentFile);
4850   Вызывает PackagesToCook.AddUnique(FName(StdFile))
4851   Объявляет — FString LongPackageName;
4852   Если (!FPackageName::IsValidLongPackageName(StdFile) && !FPackageName::TryConvertFilenameToLongPackageName(StdFile, LongPackageName))
4854     Вызывает FPackageName::RegisterMountPoint(ExternalMountPointName, DLCPath)
```

<a id="sym-1316871"></a>

## UAssetManager::ModifyCookReferences

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4859 · function

```
void UAssetManager::ModifyCookReferences(FName PackageName,TArray<FName> & PackagesToCook)
```

AST · строки 4859–4873

```
4861 Объявляет — TArray<FTopLevelAssetPath>* Paths = AssetBundlePathsForPackage.Find(PackageName);
4862 Если (!Paths)
4864   Завершает вызов без значения
4866 Вызывает PackagesToCook.Reserve(Paths->Num())
4867 Перебор — for (const FTopLevelAssetPath& Path : *Paths)
4869   Вызывает PackagesToCook.Add(Path.GetPackageName())
4871 Вызывает Algo::Sort(PackagesToCook, FNameFastLess())
4872 Вызывает PackagesToCook.SetNum(Algo::Unique(PackagesToCook))
```

<a id="sym-1316872"></a>

## UAssetManager::GatherPublicAssetsForPackage

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4875 · function

```
void UAssetManager::GatherPublicAssetsForPackage(FName PackagePath,TSet<FSoftObjectPath> & AssetsToCook) const
```

AST · строки 4875–4907

```
4877 Объявляет — FARFilter Filter;
4878 Вызывает Filter.PackagePaths.Add(PackagePath)
4879 Записывает в Filter.bRecursivePaths значение true
4880 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
4881 Обновляет Filter.WithoutPackageFlags операцией |= с PKG_NotExternallyReferenceable
4883 Вызывает GetAssetRegistry().EnumerateAssets(Filter, [&AssetsToCook](const FAssetData& AssetData) { // Only TopLevelAssets can be API exposed if (AssetData.IsTopLevelAsset()) { // this package can be externally referenced; include it in the cook if (!AssetData.PackageName.IsNone()) { UE_LOGF(LogAssetManager, Verbose, "GatherPublicAssetsForPackage: Adding public package [%ls] (instigator: [%ls]", *AssetData.PackageName.ToString(), *AssetData.AssetName.ToString()); AssetsToCook.Add(AssetData.GetSoftObjectPath()); } else { UE_LOGF(LogAssetManager, Error, "GatherPublicAssetsForPackage: Failed to resolve package for asset [%ls]", *AssetData.AssetName.ToString()); } } return true; })
```

<a id="sym-1316873"></a>

## UAssetManager::GatherPublicAssetsForPackage::__anonff18fbd31202

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4884 · function

```
UAssetManager::GatherPublicAssetsForPackage::__anonff18fbd31202(const FAssetData& AssetData)
```

Лямбда AST · строки 4884–4906

```
4883 Захват лямбды — [&AssetsToCook]
4886 Если (AssetData.IsTopLevelAsset())
4889   Если (!AssetData.PackageName.IsNone())
4891     Вызывает UE_LOGF(LogAssetManager, Verbose, "GatherPublicAssetsForPackage: Adding public package [%ls] (instigator: [%ls]", *AssetData.PackageName.ToString(), *AssetData.AssetName.ToString())
4895     Вызывает AssetsToCook.Add(AssetData.GetSoftObjectPath())
4897   Иначе
4899     Вызывает UE_LOGF(LogAssetManager, Error, "GatherPublicAssetsForPackage: Failed to resolve package for asset [%ls]", *AssetData.AssetName.ToString())
4905 Возвращает true
```

<a id="sym-1316874"></a>

## UAssetManager::GatherPublicAssetsForPackage

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4909 · function

```
void UAssetManager::GatherPublicAssetsForPackage(FName PackagePath,TArray<FName> & PackagesToCook) const
```

AST · строки 4909–4932

```
4911 Объявляет — TSet<FSoftObjectPath> AssetsToCook;
4912 Вызывает GatherPublicAssetsForPackage(PackagePath, AssetsToCook)
4914 Если (AssetsToCook.Num() > 0)
4916   Объявляет — TSet<FName> PackagesToCookSet;
4917   Вызывает PackagesToCookSet.Reserve(PackagesToCook.Num() + AssetsToCook.Num())
4918   Вызывает PackagesToCookSet.Append(PackagesToCook)
4920   Вызывает PackagesToCook.Reserve(PackagesToCook.Num() + AssetsToCook.Num())
4921   Перебор — for (const FSoftObjectPath& AssetToCook : AssetsToCook)
4923     Объявляет — const FName PackageToCook = AssetToCook.GetLongPackageFName();
4924     Объявляет — bool bAlreadyInSet = false;
4925     Вызывает PackagesToCookSet.Add(PackageToCook, &bAlreadyInSet)
4926     Если (!bAlreadyInSet)
4928       Вызывает PackagesToCook.Add(PackageToCook)
```

<a id="sym-1316875"></a>

## UAssetManager::ShouldCookForPlatform

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4934 · function

```
bool UAssetManager::ShouldCookForPlatform(const UPackage * Package,const ITargetPlatform * TargetPlatform)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4934–4937

```
4936 Возвращает true
```

<a id="sym-1316876"></a>

## UAssetManager::GetPackageCookRule

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4939 · function

```
EPrimaryAssetCookRule UAssetManager::GetPackageCookRule(FName PackageName) const
```

AST · строки 4939–4955

```
4941 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetManager::GetPackageCookRule)
4943 Объявляет — TMap<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty> Managers;
4944 Вызывает GetPackageCookRuleManagers(PackageName, true, Managers)
4946 Объявляет — TOptional<TTuple<FPrimaryAssetId, FPrimaryAssetId>> ConflictIds;
4947 Объявляет — EPrimaryAssetCookRule CookRule = CalculateCookRuleUnion(Managers, &ConflictIds);
4948 Если (ConflictIds)
4950   Вызывает UE_LOGF(LogAssetManager, Error, "GetPackageCookRule: Conflicting Cook Rule for package %ls! %ls and %ls have the same priority and disagree.", *PackageName.ToString(), *ConflictIds->Get<0>().ToString(), *ConflictIds->Get<1>().ToString())
4954 Возвращает CookRule
```

<a id="sym-1316877"></a>

## UAssetManager::CalculateCookRuleUnion

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4957 · function

```
EPrimaryAssetCookRule UAssetManager::CalculateCookRuleUnion(const TMap<FPrimaryAssetId,UE::AssetRegistry::EDependencyProperty> & Managers,TOptional<TPair<FPrimaryAssetId,FPrimaryAssetId>> * OutConflictIds) const
```

AST · строки 4957–4969

```
4960 Объявляет — FPrimaryAssetCookRuleUnion Union;
4961 Перебор — for (const TPair<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty>& Pair : Managers)
4963   Объявляет — FPrimaryAssetRules Rules = GetPrimaryAssetRules(Pair.Key);
4964   Объявляет — bool bDirect = EnumHasAllFlags(Pair.Value, UE::AssetRegistry::EDependencyProperty::Direct);
4965   Вызывает Union.UnionWith(Rules.CookRule, bDirect, Pair.Key, Rules.Priority)
4968 Возвращает Union.GetRule(OutConflictIds)
```

<a id="sym-1316878"></a>

## FPrimaryAssetCookRuleUnion::UnionWith

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4971 · function

```
void FPrimaryAssetCookRuleUnion::UnionWith(EPrimaryAssetCookRule CookRule,bool bDirectReference,const FPrimaryAssetId & Id,int32 Priority)
```

AST · строки 4971–5040

```
4973 Объявляет — auto MarkExcluded = [this, bDirectReference, &Id, Priority](EPrimaryAssetProductionLevel LowestLevelToExclude) { // Exclusion only applies to direct references if (bDirectReference) { for (int32 LevelInt = (int32)LowestLevelToExclude; LevelInt < (int32)EPrimaryAssetProductionLevel::Count; ++LevelInt) { FAssignmentInfo& Info = ExclusionByLevel[LevelInt]; if (!Info.bSet || Info.Priority < Priority) { Info.bSet = true; Info.Priority = Priority; Info.Id = Id; } } } };
4990 Объявляет — auto MarkIncluded = [this, &Id, Priority](EPrimaryAssetProductionLevel HighestLevelToInclude) { // Referenced applies to direct and indirect references for (int32 LevelInt = 0; LevelInt <= (int32)HighestLevelToInclude; ++LevelInt) { FAssignmentInfo& Info = InclusionByLevel[LevelInt]; if (!Info.bSet || Info.Priority < Priority) { Info.bSet = true; Info.Priority = Priority; Info.Id = Id; } } };
5005 Выбор ветви — switch (CookRule)
5007   Ветка EPrimaryAssetCookRule::Unknown
5010     Выходит из ближайшего цикла или switch — break;
5011   Ветка EPrimaryAssetCookRule::NeverCook
5014     Вызывает MarkExcluded(EPrimaryAssetProductionLevel::Development)
5015     Выходит из ближайшего цикла или switch — break;
5016   Ветка EPrimaryAssetCookRule::ProductionNeverCook
5019     Вызывает MarkExcluded(EPrimaryAssetProductionLevel::Production)
5020     Выходит из ближайшего цикла или switch — break;
5021   Ветка EPrimaryAssetCookRule::DevelopmentAlwaysProductionNeverCook
5024     Вызывает MarkIncluded(EPrimaryAssetProductionLevel::Development)
5025     Вызывает MarkExcluded(EPrimaryAssetProductionLevel::Production)
5026     Выходит из ближайшего цикла или switch — break;
5027   Ветка EPrimaryAssetCookRule::DevelopmentAlwaysProductionUnknownCook
5030     Вызывает MarkIncluded(EPrimaryAssetProductionLevel::Development)
5031     Выходит из ближайшего цикла или switch — break;
5032   Ветка EPrimaryAssetCookRule::AlwaysCook
5034     Вызывает MarkIncluded(EPrimaryAssetProductionLevel::Production)
5035     Выходит из ближайшего цикла или switch — break;
5036   Ветка default
5037     Вызывает checkNoEntry()
5038     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1316879"></a>

## FPrimaryAssetCookRuleUnion::UnionWith::__anonff18fbd31302

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4974 · function

```
FPrimaryAssetCookRuleUnion::UnionWith::__anonff18fbd31302(EPrimaryAssetProductionLevel LowestLevelToExclude)
```

Лямбда AST · строки 4974–4989

```
4973 Захват лямбды — [this, bDirectReference, &Id, Priority]
4976 Если (bDirectReference)
4978   Цикл — for (int32 LevelInt = (int32)LowestLevelToExclude; LevelInt < (int32)EPrimaryAssetProductionLevel::Count; ++LevelInt)
4980     Объявляет — FAssignmentInfo& Info = ExclusionByLevel[LevelInt];
4981     Если (!Info.bSet || Info.Priority < Priority)
4983       Записывает в Info.bSet значение true
4984       Записывает в Info.Priority значение Priority
4985       Записывает в Info.Id значение Id
```

<a id="sym-1316880"></a>

## FPrimaryAssetCookRuleUnion::UnionWith::__anonff18fbd31402

Source/Runtime/Engine/Private/AssetManager.cpp, строка 4991 · function

```
FPrimaryAssetCookRuleUnion::UnionWith::__anonff18fbd31402(EPrimaryAssetProductionLevel HighestLevelToInclude)
```

Лямбда AST · строки 4991–5003

```
4990 Захват лямбды — [this, &Id, Priority]
4993 Цикл — for (int32 LevelInt = 0; LevelInt <= (int32)HighestLevelToInclude; ++LevelInt)
4995   Объявляет — FAssignmentInfo& Info = InclusionByLevel[LevelInt];
4996   Если (!Info.bSet || Info.Priority < Priority)
4998     Записывает в Info.bSet значение true
4999     Записывает в Info.Priority значение Priority
5000     Записывает в Info.Id значение Id
```

<a id="sym-1316881"></a>

## FPrimaryAssetCookRuleUnion::GetRule

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5042 · function

```
EPrimaryAssetCookRule FPrimaryAssetCookRuleUnion::GetRule(TOptional<TTuple<FPrimaryAssetId,FPrimaryAssetId>> * OutConflictId)
```

AST · строки 5042–5091

```
5044 Если (OutConflictId)
5046   Вызывает OutConflictId->Reset()
5049 Объявляет — FAssignmentInfo& ProdInclusion= InclusionByLevel[(int32)EPrimaryAssetProductionLevel::Production];
5050 Объявляет — FAssignmentInfo& ProdExclusion= ExclusionByLevel[(int32)EPrimaryAssetProductionLevel::Production];
5051 Объявляет — FAssignmentInfo& DevInclusion = InclusionByLevel[(int32)EPrimaryAssetProductionLevel::Development];
5052 Объявляет — FAssignmentInfo& DevExclusion = ExclusionByLevel[(int32)EPrimaryAssetProductionLevel::Development];
5053 Если (DevExclusion.bSet && (!DevInclusion.bSet || DevInclusion.Priority <= DevExclusion.Priority))
5055   Если (DevInclusion.bSet && DevInclusion.Priority == DevExclusion.Priority)
5057     Вызывает OutConflictId->Emplace(DevExclusion.Id, DevInclusion.Id)
5059   Возвращает EPrimaryAssetCookRule::NeverCook
5062 Если (ProdExclusion.bSet && (!ProdInclusion.bSet || ProdInclusion.Priority <= ProdExclusion.Priority))
5064   Если (ProdInclusion.bSet && ProdInclusion.Priority == ProdExclusion.Priority)
5066     Вызывает OutConflictId->Emplace(ProdExclusion.Id, ProdInclusion.Id)
5069   Если (!DevInclusion.bSet)
5071     Возвращает EPrimaryAssetCookRule::ProductionNeverCook
5073   Иначе
5075     Возвращает EPrimaryAssetCookRule::DevelopmentAlwaysProductionNeverCook
5079 Если (!DevInclusion.bSet)
5081   Возвращает EPrimaryAssetCookRule::Unknown
5083 Иначе
5083   Если (!ProdInclusion.bSet)
5085     Возвращает EPrimaryAssetCookRule::DevelopmentAlwaysProductionUnknownCook
5087   Иначе
5089     Возвращает EPrimaryAssetCookRule::AlwaysCook
```

<a id="sym-1316882"></a>

## GetInstigatorChainString

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5093 · function

```
FString GetInstigatorChainString(UE::Cook::ICookInfo * CookInfo,FName PackageName)
```

AST · строки 5093–5109

```
5095 Если (!CookInfo)
5097   Возвращает FString("<NoCookInfo>")
5099 Объявляет — TArray<UE::Cook::FInstigator> Chain = CookInfo->GetInstigatorChain(PackageName);
5100 Объявляет — TStringBuilder<1024> Result;
5101 Объявляет — bool bFirst = true;
5102 Перебор — for (const UE::Cook::FInstigator& Instigator : Chain)
5104   Операция — Result << (bFirst ? TEXT("") : TEXT(" <- "))
5105   Записывает в bFirst значение false
5106   Операция — Result << TEXT("{ ") << Instigator.ToString() << TEXT(" }")
5108 Возвращает FString(Result)
```

<a id="sym-1316883"></a>

## UAssetManager::VerifyCanCookPackage

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5111 · function

```
bool UAssetManager::VerifyCanCookPackage(UE::Cook::ICookInfo * CookInfo,FName PackageName,bool bLogError) const
```

AST · строки 5111–5157

```
5113 Объявляет — bool bRetVal = true;
5114 Объявляет — EPrimaryAssetCookRule CookRule = GetPackageCookRule(PackageName);
5115 Если (CookRule == EPrimaryAssetCookRule::NeverCook)
5117   Если (bLogError)
5119     Вызывает UE_LOGF(LogAssetManager, Error, "Package %ls is set to NeverCook, but something is trying to cook it! Instigators: %ls", *PackageName.ToString(), *GetInstigatorChainString(CookInfo, PackageName))
5123   Записывает в bRetVal значение false
5125 Иначе
5125   Если ((CookRule == EPrimaryAssetCookRule::ProductionNeverCook || CookRule == EPrimaryAssetCookRule::DevelopmentAlwaysProductionNeverCook) && bOnlyCookProductionAssets && !bTargetPlatformsAllowDevelopmentObjects)
5128     Если (bLogError)
5130       Вызывает UE_LOGF(LogAssetManager, Warning, "Package %ls is set to ProductionNeverCook, and bOnlyCookProductionAssets is true, but something is trying to cook it! Instigators: %ls", *PackageName.ToString(), *GetInstigatorChainString(CookInfo, PackageName))
5134     Записывает в bRetVal значение false
5137 Если (!bRetVal && bLogError)
5139   Объявляет — TMap<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty> Managers;
5140   Вызывает GetPackageCookRuleManagers(PackageName, true, Managers)
5141   Вызывает UE_LOGF(LogAssetManager, Display, "Listing Managers... (Count:%d)", Managers.Num())
5142   Перебор — for (const TPair<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty>& PrimaryAssetPair : Managers)
5144     Вызывает UE_LOGF(LogAssetManager, Display, "  %ls", *PrimaryAssetPair.Key.ToString())
5147   Объявляет — TArray<FName> PackageReferencers;
5148   Вызывает GetAssetRegistry().GetReferencers(PackageName, PackageReferencers, UE::AssetRegistry::EDependencyCategory::Package)
5149   Вызывает UE_LOGF(LogAssetManager, Display, "Listing known direct referencers... (Count:%d)", PackageReferencers.Num())
5150   Перебор — for (FName PackageReferencer : PackageReferencers)
5152     Вызывает UE_LOGF(LogAssetManager, Display, "  %ls", *PackageReferencer.ToString())
5156 Возвращает bRetVal
```

<a id="sym-1316884"></a>

## UAssetManager::GetPackageChunkIds

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5159 · function

```
bool UAssetManager::GetPackageChunkIds(FName PackageName,const ITargetPlatform * TargetPlatform,TArrayView<const int32> ExistingChunkList,TArray<int32> & OutChunkList,TArray<int32> * OutOverrideChunkList) const
```

AST · строки 5159–5187

```
5162 Вызывает OutChunkList.Append(ExistingChunkList.GetData(), ExistingChunkList.Num())
5163 Если (OutOverrideChunkList)
5165   Вызывает OutOverrideChunkList->Append(ExistingChunkList.GetData(), ExistingChunkList.Num())
5168 Если (PackageName.ToString().StartsWith(TEXT("/Engine/"), ESearchCase::CaseSensitive))
5171   Вызывает OutChunkList.AddUnique(0)
5173   Если (OutOverrideChunkList)
5175     Вызывает OutOverrideChunkList->AddUnique(0)
5180 Объявляет — TMap<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty> Managers;
5181 Вызывает Managers.Reserve(128)
5183 Вызывает GetPackageManagers(PackageName, true, Managers)
5184 Объявляет — TSet<FPrimaryAssetId> ManagersSet;
5185 Вызывает Managers.GetKeys(ManagersSet)
5186 Возвращает GetPrimaryAssetSetChunkIds(ManagersSet, TargetPlatform, ExistingChunkList, OutChunkList)
```

<a id="sym-1316885"></a>

## UAssetManager::UpdateCachedChunkMapAfterCook

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5189 · function

```
void UAssetManager::UpdateCachedChunkMapAfterCook(const TSet<FName> & AllCookedPackages,const TSet<FName> & StartupPackages)
```

AST · строки 5189–5192

```
5191 Записывает в CachedChunkMap значение BuildChunkMap(AllCookedPackages, StartupPackages, AllCookedPackages)
```

<a id="sym-1316886"></a>

## UAssetManager::GetPrimaryAssetSetChunkIds

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5194 · function

```
bool UAssetManager::GetPrimaryAssetSetChunkIds(const TSet<FPrimaryAssetId> & PrimaryAssetSet,const class ITargetPlatform * TargetPlatform,TArrayView<const int32> ExistingChunkList,TArray<int32> & OutChunkList) const
```

AST · строки 5194–5198

```
5197 Возвращает GetPrimaryAssetSetChunkIds(PrimaryAssetSet.Array(), TargetPlatform, ExistingChunkList, OutChunkList)
```

<a id="sym-1316887"></a>

## UAssetManager::GetPrimaryAssetSetChunkIds

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5200 · function

```
bool UAssetManager::GetPrimaryAssetSetChunkIds(TConstArrayView<FPrimaryAssetId> PrimaryAssets,const class ITargetPlatform * TargetPlatform,TArrayView<const int32> ExistingChunkList,TArray<int32> & OutChunkList) const
```

AST · строки 5200–5227

```
5203 Объявляет — bool bFoundAny = false;
5204 Объявляет — int32 HighestChunk = 0;
5205 Перебор — for (const FPrimaryAssetId& PrimaryAssetId : PrimaryAssets)
5207   Объявляет — FPrimaryAssetRules Rules = GetPrimaryAssetRules(PrimaryAssetId);
5209   Если (Rules.ChunkId != INDEX_NONE)
5211     Записывает в bFoundAny значение true
5212     Вызывает OutChunkList.AddUnique(Rules.ChunkId)
5214     Если (Rules.ChunkId > HighestChunk)
5216       Записывает в HighestChunk значение Rules.ChunkId
5222 Объявляет — UChunkDependencyInfo* DependencyInfo = GetMutableDefault<UChunkDependencyInfo>();
5223 Вызывает DependencyInfo->GetOrBuildChunkDependencyGraph(HighestChunk)
5224 Вызывает DependencyInfo->RemoveRedundantChunks(OutChunkList)
5226 Возвращает bFoundAny
```

<a id="sym-1316888"></a>

## UAssetManager::PreBeginPIE

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5229 · function

```
void UAssetManager::PreBeginPIE(bool bStartSimulate)
```

AST · строки 5229–5246

```
5231 Если (HasInitialScanCompleted())
5234   Вызывает RefreshPrimaryAssetDirectory()
5236 Иначе
5239   Вызывает GetAssetRegistry().WaitForCompletion()
5241   Вызывает ensure(HasInitialScanCompleted())
5245 Вызывает GetPrimaryAssetBundleStateMap(PrimaryAssetStateBeforePIE, false)
```

<a id="sym-1316889"></a>

## UAssetManager::EndPIE

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5248 · function

```
void UAssetManager::EndPIE(bool bStartSimulate)
```

AST · строки 5248–5282

```
5251 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
5253   Объявляет — const FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
5255   Перебор — for (const TPair<FName, FPrimaryAssetData>& NamePair : TypeData.GetAssets())
5257     Объявляет — const FPrimaryAssetData& NameData = NamePair.Value;
5258     Объявляет — const FPrimaryAssetLoadState& LoadState = (!NameData.PendingState.IsValid()) ? NameData.CurrentState : NameData.PendingState;
5260     Если (!LoadState.IsValid())
5263       Переходит к следующей итерации — continue;
5266     Объявляет — FPrimaryAssetId AssetID(TypePair.Key, NamePair.Key);
5268     Объявляет — TArray<FName>* BundleState = PrimaryAssetStateBeforePIE.Find(AssetID);
5270     Если (BundleState)
5273       Вызывает LoadPrimaryAsset(AssetID, *BundleState)
5275     Иначе
5278       Вызывает UnloadPrimaryAsset(AssetID)
```

<a id="sym-1316890"></a>

## UAssetManager::BuildChunkMap

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5284 · function

```
TMap<int32,FAssetManagerChunkInfo> UAssetManager::BuildChunkMap(const TSet<FName> & PackagesToUpdateChunksFor) const
```

Возвращает результат BuildChunkMap с аргументами PackagesToUpdateChunksFor, {}, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5284–5287

```
5286 Возвращает BuildChunkMap(PackagesToUpdateChunksFor, {}, {})
```

<a id="sym-1316891"></a>

## UAssetManager::BuildChunkMap

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5289 · function

```
TMap<int32,FAssetManagerChunkInfo> UAssetManager::BuildChunkMap(const TSet<FName> & PackagesToUpdateChunksFor,const TSet<FName> & StartupPackages,const TSet<FName> & PackageThatWereCooked) const
```

AST · строки 5289–5357

```
5291 Объявляет — TMap<int32, FAssetManagerChunkInfo> ReturnChunkMap;
5293 Объявляет — TArray<int32> ChunkList;
5294 Объявляет — TArray<int32> ExistingChunkList;
5297 Перебор — for (const TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : AssetTypeMap)
5299   Объявляет — const FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
5300   Перебор — for (const TPair<FName, FPrimaryAssetData>& NamePair : TypeData.GetAssets())
5302     Объявляет — const FPrimaryAssetData& NameData = NamePair.Value;
5303     Объявляет — FPrimaryAssetId PrimaryAssetId(TypePair.Key, NamePair.Key);
5304     Объявляет — const FSoftObjectPath& AssetRef = NameData.GetAssetPtr().ToSoftObjectPath();
5306     Объявляет — TSet<FPrimaryAssetId> Managers;
5307     Если (AssetRef.IsValid())
5309       Объявляет — FName PackageName = FName(*AssetRef.GetLongPackageName());
5310       Объявляет — TMap<FPrimaryAssetId, UE::AssetRegistry::EDependencyProperty> ManagersMap;
5311       Вызывает GetPackageManagers(PackageName, false, ManagersMap)
5312       Вызывает ManagersMap.GetKeys(Managers)
5314     Иначе
5316       Вызывает Managers.Add(PrimaryAssetId)
5320     Вызывает ChunkList.Reset()
5321     Вызывает GetPrimaryAssetSetChunkIds(Managers, nullptr, ExistingChunkList, ChunkList)
5323     Перебор — for (int32 ChunkId : ChunkList)
5325       Объявляет — FPrimaryAssetId ChunkPrimaryAsset = CreatePrimaryAssetIdFromChunkId(ChunkId);
5327       Вызывает ReturnChunkMap.FindOrAdd(ChunkId).ExplicitAssets.Add(PrimaryAssetId)
5334 Объявляет — TArray<int32> OverrideChunkList;
5335 Перебор — for (FName PackageName : PackagesToUpdateChunksFor)
5337   Вызывает ChunkList.Reset()
5338   Вызывает OverrideChunkList.Reset()
5339   Вызывает GetPackageChunkIds(PackageName, nullptr, ExistingChunkList, ChunkList, &OverrideChunkList)
5341   Если (ChunkList.Num() > 0)
5343     Перебор — for (int32 ChunkId : ChunkList)
5345       Вызывает ReturnChunkMap.FindOrAdd(ChunkId).AllAssets.Add(PackageName)
5347       Если (OverrideChunkList.Contains(ChunkId))
5350         Вызывает ReturnChunkMap.FindOrAdd(ChunkId).ExplicitAssets.Add(PackageName)
5356 Возвращает ReturnChunkMap
```

<a id="sym-1316892"></a>

## UAssetManager::ReinitializeFromConfig

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5359 · function

```
void UAssetManager::ReinitializeFromConfig()
```

AST · строки 5359–5412

```
5362 Перебор — for (TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& Pair : AssetTypeMap)
5364   Если (!Pair.Value->Info.bIsDynamicAsset)
5366     Вызывает Pair.Value->ResetAssets(AssetPathMap)
5369 Вызывает check(AssetPathMap.IsEmpty())
5370 Вызывает CookRuleManagementParentMap.Reset()
5371 Вызывает ManagementParentMap.Reset()
5372 Вызывает CachedAssetBundles.Reset()
5373 Вызывает AlreadyScannedDirectories.Reset()
5375 Объявляет — TMap<FName, TSharedRef<FPrimaryAssetTypeData>> OldAssetTypeMap = MoveTemp(AssetTypeMap);
5376 Вызывает AssetTypeMap.Reset()
5379 Объявляет — const UAssetManagerSettings& Settings = GetSettings();
5380 Записывает в bShouldGuessTypeAndName значение Settings.bShouldGuessTypeAndNameInEditor
5381 Записывает в bShouldAcquireMissingChunksOnLoad значение Settings.bShouldAcquireMissingChunksOnLoad
5382 Записывает в bOnlyCookProductionAssets значение Settings.bOnlyCookProductionAssets
5384 Если (FCoreUObjectDelegates::GetPrimaryAssetIdForObject.IsBoundToObject(this))
5386   Вызывает FCoreUObjectDelegates::GetPrimaryAssetIdForObject.Unbind()
5388 Если (Settings.bShouldManagerDetermineTypeAndName)
5390   Вызывает FCoreUObjectDelegates::GetPrimaryAssetIdForObject.BindUObject(this, &UAssetManager::DeterminePrimaryAssetIdForObject)
5393 Вызывает LoadRedirectorMaps()
5394 Вызывает ScanPrimaryAssetTypesFromConfig()
5397 Перебор — for (TPair<FName, TSharedRef<FPrimaryAssetTypeData>>& TypePair : OldAssetTypeMap)
5399   Объявляет — FPrimaryAssetTypeData& TypeData = TypePair.Value.Get();
5401   Если (TypeData.Info.bIsDynamicAsset)
5404     Вызывает AssetTypeMap.Add(TypePair.Key, TypePair.Value)
5406   Иначе
5406     Если (TypeData.AdditionalAssetScanPaths.Num())
5409       Вызывает ScanPathsForPrimaryAssets(TypePair.Key, TypeData.AdditionalAssetScanPaths.Array(), TypeData.Info.AssetBaseClassLoaded, TypeData.Info.bHasBlueprintClasses, TypeData.Info.bIsEditorOnly, false)
```

<a id="sym-1316893"></a>

## UAssetManager::OnInMemoryAssetCreated

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5414 · function

```
void UAssetManager::OnInMemoryAssetCreated(UObject * Object)
```

AST · строки 5414–5462

```
5417 Если (GIsPlayInEditorWorld || !Object || Object->HasAnyFlags(RF_ClassDefaultObject))
5419   Завершает вызов без значения
5422 Объявляет — FPrimaryAssetId PrimaryAssetId = Object->GetPrimaryAssetId();
5424 Если (PrimaryAssetId.IsValid())
5426   Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetId.PrimaryAssetType);
5428   Если (FoundType)
5430     Объявляет — IAssetRegistry& AssetRegistry = GetAssetRegistry();
5432     Объявляет — FPrimaryAssetTypeData& TypeData = FoundType->Get();
5434     Объявляет — FAssetData NewAssetData;
5436     Вызывает GetAssetDataForPathInternal(AssetRegistry, Object->GetPathName(), NewAssetData)
5438     Если (NewAssetData.IsValid() && NewAssetData.IsTopLevelAsset())
5441       Объявляет — bool bFoundPath = false;
5442       Перебор — for (const FString& Path : TypeData.RealAssetScanPaths)
5444         Если (NewAssetData.PackageName.ToString().StartsWith(Path))
5446           Записывает в bFoundPath значение true
5447           Выходит из ближайшего цикла или switch — break;
5451       Если (bFoundPath)
5454         Если (TryUpdateCachedAssetData(PrimaryAssetId, NewAssetData, true))
5456           Вызывает OnObjectReferenceListInvalidated()
```

<a id="sym-1316894"></a>

## UAssetManager::OnInMemoryAssetDeleted

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5464 · function

```
void UAssetManager::OnInMemoryAssetDeleted(UObject * Object)
```

AST · строки 5464–5475

```
5467 Если (GIsPlayInEditorWorld || !Object)
5469   Завершает вызов без значения
5472 Объявляет — FPrimaryAssetId PrimaryAssetId = Object->GetPrimaryAssetId();
5474 Вызывает RemovePrimaryAssetId(PrimaryAssetId)
```

<a id="sym-1316895"></a>

## UAssetManager::OnObjectPreSave

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5477 · function

```
void UAssetManager::OnObjectPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST · строки 5477–5497

```
5480 Объявляет — const bool bIsAssetOrClass = Object->IsAsset() || Object->IsA(UClass::StaticClass());
5481 Если (!bIsAssetOrClass)
5483   Завершает вызов без значения
5486 Объявляет — FPrimaryAssetId FoundPrimaryAssetId = GetPrimaryAssetIdForPath(FSoftObjectPath(Object));
5487 Если (FoundPrimaryAssetId.IsValid())
5489   Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(FoundPrimaryAssetId.PrimaryAssetType);
5490   Объявляет — FPrimaryAssetId ObjectPrimaryAssetId = Object->GetPrimaryAssetId();
5492   Если (FoundPrimaryAssetId != ObjectPrimaryAssetId && !(*FoundType)->Info.bIsEditorOnly)
5494     Вызывает UE_LOGF(LogAssetManager, Error, "Registered PrimaryAssetId %ls for asset %ls does not match object's real id of %ls! This will not load properly at runtime!", *FoundPrimaryAssetId.ToString(), *Object->GetPathName(), *ObjectPrimaryAssetId.ToString())
```

<a id="sym-1316896"></a>

## UAssetManager::OnAssetRenamed

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5499 · function

```
void UAssetManager::OnAssetRenamed(const FAssetData & NewData,const FString & OldPath)
```

AST · строки 5499–5521

```
5502 Если (GIsPlayInEditorWorld || !NewData.IsValid())
5504   Завершает вызов без значения
5507 Объявляет — FPrimaryAssetId OldPrimaryAssetId = GetPrimaryAssetIdForPath(OldPath);
5510 Если (!OldPrimaryAssetId.IsValid())
5512   Записывает в OldPrimaryAssetId значение GetPrimaryAssetIdForPath(OldPath + TEXT("_C"))
5515 Вызывает RemovePrimaryAssetId(OldPrimaryAssetId)
5518 Объявляет — UObject *NewObject = NewData.GetAsset();
5520 Вызывает OnInMemoryAssetCreated(NewObject)
```

<a id="sym-1316897"></a>

## UAssetManager::OnAssetRemoved

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5523 · function

```
void UAssetManager::OnAssetRemoved(const FAssetData & Data)
```

AST · строки 5523–5539

```
5527 Объявляет — FPrimaryAssetId PrimaryAssetId = GetPrimaryAssetIdForPath(Data.GetSoftObjectPath());
5530 Если (!PrimaryAssetId.IsValid())
5532   Объявляет — FSoftObjectPath Path(WriteToString<FName::StringBufferSize>(Data.GetSoftObjectPath(), TEXT("_C")));
5533   Записывает в PrimaryAssetId значение GetPrimaryAssetIdForPath(Path)
5536 Вызывает CachedAssetBundles.Remove(PrimaryAssetId)
5538 Вызывает RemovePrimaryAssetId(PrimaryAssetId)
```

<a id="sym-1316898"></a>

## UAssetManager::RemovePrimaryAssetId

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5541 · function

```
void UAssetManager::RemovePrimaryAssetId(const FPrimaryAssetId & PrimaryAssetId)
```

AST · строки 5541–5555

```
5543 Если (PrimaryAssetId.IsValid() && GetNameData(PrimaryAssetId))
5547   Объявляет — TSharedRef<FPrimaryAssetTypeData>* FoundType = AssetTypeMap.Find(PrimaryAssetId.PrimaryAssetType);
5548   Вызывает check(FoundType)
5549   Объявляет — FPrimaryAssetTypeData& TypeData = FoundType->Get();
5551   Вызывает TypeData.RemoveAsset(PrimaryAssetId.PrimaryAssetName, AssetPathMap)
5553   Вызывает OnObjectReferenceListInvalidated()
```

<a id="sym-1316899"></a>

## UAssetManager::RefreshAssetData

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5557 · function

```
void UAssetManager::RefreshAssetData(UObject * ChangedObject)
```

AST · строки 5557–5608

```
5560 Если (ChangedObject->HasAnyFlags(RF_ClassDefaultObject))
5562   Объявляет — UBlueprintGeneratedClass* AssetClass = Cast<UBlueprintGeneratedClass>(ChangedObject->GetClass());
5563   Если (AssetClass)
5565     Вызывает RefreshAssetData(AssetClass)
5567   Завершает вызов без значения
5571 Объявляет — IAssetRegistry& AssetRegistry = GetAssetRegistry();
5572 Объявляет — FSoftObjectPath ChangedObjectPath(ChangedObject);
5573 Объявляет — FPrimaryAssetId PrimaryAssetId = ChangedObject->GetPrimaryAssetId();
5574 Объявляет — FPrimaryAssetId OldPrimaryAssetId = GetPrimaryAssetIdForPath(ChangedObjectPath);
5577 Если (!OldPrimaryAssetId.IsValid())
5579   Записывает в OldPrimaryAssetId значение GetPrimaryAssetIdForPath(ChangedObjectPath.ToString() + TEXT("_C"))
5582 Если (PrimaryAssetId.IsValid() && OldPrimaryAssetId == PrimaryAssetId)
5585   Объявляет — UClass* Class = Cast<UClass>(ChangedObject);
5586   Объявляет — FAssetData NewData(Class && Class->ClassGeneratedBy ? ToRawPtr(Class->ClassGeneratedBy) : ToRawPtr(ChangedObject));
5588   Если (ensure(NewData.IsValid()))
5590     Вызывает TryUpdateCachedAssetData(PrimaryAssetId, NewData, false)
5593 Иначе
5596   Если (OldPrimaryAssetId.IsValid())
5599     Вызывает RemovePrimaryAssetId(OldPrimaryAssetId)
5602   Если (PrimaryAssetId.IsValid())
5605     Вызывает OnInMemoryAssetCreated(ChangedObject)
```

<a id="sym-1316900"></a>

## UAssetManager::InitializeAssetBundlesFromMetadata

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5610 · function

```
void UAssetManager::InitializeAssetBundlesFromMetadata(const UStruct * Struct,const void * StructValue,FAssetBundleData & AssetBundle,FName DebugName) const
```

AST · строки 5610–5614

```
5612 Объявляет — TSet<const void*> AllVisitedStructValues;
5613 Вызывает InitializeAssetBundlesFromMetadata_Recursive(Struct, StructValue, AssetBundle, DebugName, AllVisitedStructValues)
```

<a id="sym-1316901"></a>

## UAssetManager::InitializeAssetBundlesFromMetadata_Recursive

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5616 · function

```
void UAssetManager::InitializeAssetBundlesFromMetadata_Recursive(const UStruct * Struct,const void * StructValue,FAssetBundleData & AssetBundle,FName DebugName,TSet<const void * > & AllVisitedStructValues) const
```

AST · строки 5616–5722

```
5618 Объявляет — static FName AssetBundlesName = "AssetBundles";
5619 Объявляет — static FName IncludeAssetBundlesName = "IncludeAssetBundles";
5621 Если (!ensure(Struct && StructValue))
5623   Завершает вызов без значения
5626 Если (AllVisitedStructValues.Contains(StructValue))
5628   Завершает вызов без значения
5631 Вызывает AllVisitedStructValues.Add(StructValue)
5633 Цикл — for (TPropertyValueIterator<const FProperty> It(Struct, StructValue); It; ++It)
5635   Объявляет — const FProperty* Property = It.Key();
5636   Объявляет — const void* PropertyValue = It.Value();
5638   Объявляет — FSoftObjectPath FoundRef;
5639   Если (const FSoftClassProperty* AssetClassProp = CastField<FSoftClassProperty>(Property))
5641     Объявляет — const FSoftObjectPtr& AssetClassPtr = AssetClassProp->GetPropertyValue(PropertyValue);
5642     Записывает в FoundRef значение AssetClassPtr.ToSoftObjectPath()
5644   Иначе
5644     Если (const FSoftObjectProperty* AssetProp = CastField<FSoftObjectProperty>(Property))
5646       Объявляет — const FSoftObjectPtr& AssetClassPtr = AssetProp->GetPropertyValue(PropertyValue);
5647       Записывает в FoundRef значение AssetClassPtr.ToSoftObjectPath()
5649     Иначе
5649       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
5652         Если (StructProperty->Struct == TBaseStructure<FSoftObjectPath>::Get() || StructProperty->Struct == TBaseStructure<FSoftClassPath>::Get())
5654           Объявляет — const FSoftObjectPath* AssetRefPtr = reinterpret_cast<const FSoftObjectPath*>(PropertyValue);
5655           Если (AssetRefPtr)
5657             Записывает в FoundRef значение *AssetRefPtr
5660           Вызывает It.SkipRecursiveProperty()
5663       Иначе
5663         Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
5665           Если (ObjectProperty->PropertyFlags & CPF_InstancedReference || ObjectProperty->GetOwnerProperty()->HasMetaData(IncludeAssetBundlesName))
5667             Объявляет — const UObject* Object = ObjectProperty->GetObjectPropertyValue(PropertyValue);
5668             Если (Object != nullptr)
5670               Вызывает InitializeAssetBundlesFromMetadata_Recursive(Object->GetClass(), Object, AssetBundle, Object->GetFName(), AllVisitedStructValues)
5675   Если (!FoundRef.IsNull())
5677     Если (!FoundRef.GetLongPackageName().IsEmpty())
5680       Объявляет — TSet<FName> BundleSet;
5682       Объявляет — TArray<const FProperty*> PropertyChain;
5683       Вызывает It.GetPropertyChain(PropertyChain)
5685       Перебор — for (const FProperty* PropertyToSearch : PropertyChain)
5687         Если (PropertyToSearch->HasMetaData(AssetBundlesName))
5689           Объявляет — TSet<FName> LocalBundleSet;
5690           Объявляет — TArray<FString> BundleList;
5691           Объявляет — const FString& BundleString = PropertyToSearch->GetMetaData(AssetBundlesName);
5692           Вызывает BundleString.ParseIntoArrayWS(BundleList, TEXT(","))
5694           Перебор — for (const FString& BundleNameString : BundleList)
5696             Вызывает LocalBundleSet.Add(FName(*BundleNameString))
5700           Если (BundleSet.Num() == 0)
5702             Записывает в BundleSet значение LocalBundleSet
5704           Иначе
5706             Записывает в BundleSet значение BundleSet.Intersect(LocalBundleSet)
5711       Перебор — for (const FName& BundleName : BundleSet)
5713         Вызывает AssetBundle.AddBundleAsset(BundleName, FoundRef.GetAssetPath())
5716     Иначе
5718       Вызывает UE_LOGF(LogAssetManager, Error, "Asset bundle reference with invalid package name in %ls. Property:%ls", *DebugName.ToString(), *GetNameSafe(Property))
```

<a id="sym-1316902"></a>

## __anonff18fbd31502

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5734 · function

```
__anonff18fbd31502(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 5734–5755

```
5733 Захват лямбды — []
5735 Если (Params.Num() == 0)
5737   Вызывает UE_LOGF(LogAssetManager, Log, "No types specified")
5740 Перебор — for (const FString& Param : Params)
5742   Объявляет — const FPrimaryAssetType TypeToLoad(*Param);
5744   Объявляет — FPrimaryAssetTypeInfo Info;
5745   Если (UAssetManager::Get().GetPrimaryAssetTypeInfo(TypeToLoad, /*out*/ Info))
5747     Вызывает UE_LOGF(LogAssetManager, Log, "LoadPrimaryAssetsWithType(%ls)", *Param)
5748     Вызывает UAssetManager::Get().LoadPrimaryAssetsWithType(TypeToLoad)
5750   Иначе
5752     Вызывает UE_LOGF(LogAssetManager, Log, "Cannot get type info for PrimaryAssetType %ls", *Param)
```

<a id="sym-1316903"></a>

## __anonff18fbd31602

Source/Runtime/Engine/Private/AssetManager.cpp, строка 5763 · function

```
__anonff18fbd31602(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 5763–5784

```
5762 Захват лямбды — []
5764 Если (Params.Num() == 0)
5766   Вызывает UE_LOGF(LogAssetManager, Log, "No types specified")
5769 Перебор — for (const FString& Param : Params)
5771   Объявляет — const FPrimaryAssetType TypeToUnload(*Param);
5773   Объявляет — FPrimaryAssetTypeInfo Info;
5774   Если (UAssetManager::Get().GetPrimaryAssetTypeInfo(TypeToUnload, /*out*/ Info))
5776     Объявляет — int32 NumUnloaded = UAssetManager::Get().UnloadPrimaryAssetsWithType(TypeToUnload);
5777     Вызывает UE_LOGF(LogAssetManager, Log, "UnloadPrimaryAssetsWithType(%ls): Unloaded %d assets", *Param, NumUnloaded)
5779   Иначе
5781     Вызывает UE_LOGF(LogAssetManager, Log, "Cannot get type info for PrimaryAssetType %ls", *Param)
```

<a id="sym-1316904"></a>

## FPrimaryAssetTypeInfo::HasValidConfigData

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 12 · function

```
bool FPrimaryAssetTypeInfo::HasValidConfigData() const
```

AST · строки 12–27

```
14 Если (PrimaryAssetType == NAME_None)
16   Возвращает false
19 Если (AssetBaseClass.IsNull())
21   Возвращает false
26 Возвращает true
```

<a id="sym-1316905"></a>

## FPrimaryAssetTypeInfo::CanModifyConfigData

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 29 · function

```
bool FPrimaryAssetTypeInfo::CanModifyConfigData() const
```

AST · строки 29–33

```
32 Возвращает AssetScanPaths.Num() == 0
```

<a id="sym-1316906"></a>

## FPrimaryAssetTypeInfo::HasValidRuntimeData

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 35 · function

```
bool FPrimaryAssetTypeInfo::HasValidRuntimeData() const
```

AST · строки 35–54

```
37 Если (PrimaryAssetType == NAME_None)
39   Возвращает false
42 Если (AssetBaseClassLoaded == nullptr)
44   Возвращает false
48 Если ((AssetScanPaths.Num() == 0) && (Directories.Num() + SpecificAssets.Num() > 0))
50   Возвращает false
53 Возвращает true
```

<a id="sym-1316907"></a>

## FPrimaryAssetTypeInfo::FillRuntimeData

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 56 · function

```
void FPrimaryAssetTypeInfo::FillRuntimeData(bool & bIsValid,bool & bBaseClassWasLoaded)
```

AST · строки 56–106

```
58 Записывает в bBaseClassWasLoaded значение false
59 Записывает в bIsValid значение false
61 Если (PrimaryAssetType == NAME_None)
64   Завершает вызов без значения
67 Если (!ensureMsgf(!AssetBaseClass.IsNull(), TEXT("Primary Asset Type %s must have a class set!"), *PrimaryAssetType.ToString()))
69   Завершает вызов без значения
73 Вызывает AssetBaseClass.ResetWeakPtr()
74 Записывает в AssetBaseClassLoaded значение AssetBaseClass.Get()
76 Если (!AssetBaseClassLoaded)
78   Записывает в bBaseClassWasLoaded значение true
79   Записывает в AssetBaseClassLoaded значение AssetBaseClass.LoadSynchronous()
82 Если (!ensureMsgf(AssetBaseClassLoaded, TEXT("Failed to load class %s for Primary Asset Type %s!"), *AssetBaseClass.ToString(), *PrimaryAssetType.ToString()))
84   Записывает в bBaseClassWasLoaded значение false
85   Завершает вызов без значения
88 Перебор — for (const FSoftObjectPath& AssetRef : SpecificAssets)
90   Если (!AssetRef.IsNull())
92     Вызывает AssetScanPaths.AddUnique(AssetRef.ToString())
96 Перебор — for (const FDirectoryPath& PathRef : Directories)
98   Если (!PathRef.Path.IsEmpty())
100     Вызывает AssetScanPaths.AddUnique(UAssetManager::GetNormalizedPackagePath(PathRef.Path, false))
105 Записывает в bIsValid значение ensureMsgf(HasValidRuntimeData(), TEXT("Failed to FillRuntimeData for Primary Asset Type %s"), *PrimaryAssetType.ToString())
```

<a id="sym-1316908"></a>

## FPrimaryAssetRules::IsDefault

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 108 · function

```
bool FPrimaryAssetRules::IsDefault() const
```

AST · строки 108–111

```
110 Возвращает *this == FPrimaryAssetRules()
```

<a id="sym-1316909"></a>

## FPrimaryAssetRules::OverrideRules

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 113 · function

```
void FPrimaryAssetRules::OverrideRules(const FPrimaryAssetRules & OverrideRules)
```

AST · строки 113–136

```
115 Объявляет — static FPrimaryAssetRules DefaultRules;
117 Если (OverrideRules.Priority != DefaultRules.Priority)
119   Записывает в Priority значение OverrideRules.Priority
122 Если (OverrideRules.bApplyRecursively != DefaultRules.bApplyRecursively)
124   Записывает в bApplyRecursively значение OverrideRules.bApplyRecursively
127 Если (OverrideRules.ChunkId != DefaultRules.ChunkId)
129   Записывает в ChunkId значение OverrideRules.ChunkId
132 Если (OverrideRules.CookRule != DefaultRules.CookRule)
134   Записывает в CookRule значение OverrideRules.CookRule
```

<a id="sym-1316910"></a>

## FPrimaryAssetRulesExplicitOverride::OverrideRulesExplicitly

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 138 · function

```
void FPrimaryAssetRulesExplicitOverride::OverrideRulesExplicitly(FPrimaryAssetRules & RulesToOverride) const
```

AST · строки 138–159

```
140 Если (bOverridePriority)
142   Записывает в RulesToOverride.Priority значение Rules.Priority
145 Если (bOverrideApplyRecursively)
147   Записывает в RulesToOverride.bApplyRecursively значение Rules.bApplyRecursively
150 Если (bOverrideChunkId)
152   Записывает в RulesToOverride.ChunkId значение Rules.ChunkId
155 Если (bOverrideCookRule)
157   Записывает в RulesToOverride.CookRule значение Rules.CookRule
```

<a id="sym-1316911"></a>

## FPrimaryAssetRules::PropagateCookRules

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 161 · function

```
void FPrimaryAssetRules::PropagateCookRules(const FPrimaryAssetRules & ParentRules)
```

AST · строки 161–174

```
163 Объявляет — static FPrimaryAssetRules DefaultRules;
165 Если (ParentRules.ChunkId != DefaultRules.ChunkId && ChunkId == DefaultRules.ChunkId)
167   Записывает в ChunkId значение ParentRules.ChunkId
170 Если (ParentRules.CookRule != DefaultRules.CookRule && CookRule == DefaultRules.CookRule)
172   Записывает в CookRule значение ParentRules.CookRule
```

<a id="sym-1316912"></a>

## FAssetManagerSearchRules::AreRulesSet

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 176 · function

```
bool FAssetManagerSearchRules::AreRulesSet() const
```

AST · строки 176–192

```
178 Если (AssetScanPaths.Num() || ExcludePatterns.Num() || IncludePatterns.Num())
180   Возвращает true
182 Иначе
182   Если (AssetBaseClass)
184     Возвращает true
186   Иначе
186     Если (ShouldIncludeDelegate.IsBound())
188       Возвращает true
191 Возвращает false
```

<a id="sym-1316913"></a>

## UAssetManagerSettings::PostReloadConfig

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 194 · function

```
void UAssetManagerSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 194–199

```
196 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
198 Вызывает UAssetManager::Get().LoadRedirectorMaps()
```

<a id="sym-1316914"></a>

## SerializeForLog

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 201 · function

```
void SerializeForLog(FCbWriter & Writer,const FPrimaryAssetRules & Value)
```

AST · строки 201–211

```
203 Вызывает Writer.BeginObject()
204 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("PrimaryAssetRules"))
206 Вызывает Writer.AddInteger(ANSITEXTVIEW("Priority"), Value.Priority)
207 Вызывает Writer.AddInteger(ANSITEXTVIEW("ChunkId"), Value.ChunkId)
208 Вызывает Writer.AddBool(ANSITEXTVIEW("Recursive"), Value.bApplyRecursively)
209 Вызывает Writer.AddString(ANSITEXTVIEW("CookRule"), UEnum::GetValueAsString(Value.CookRule))
210 Вызывает Writer.EndObject()
```

<a id="sym-1316915"></a>

## UAssetManagerSettings::PostInitProperties

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 214 · function

```
void UAssetManagerSettings::PostInitProperties()
```

AST · строки 214–219

```
216 Вызывает Super::PostInitProperties()
218 Вызывает ApplyMetaDataTagsSettings()
```

<a id="sym-1316916"></a>

## UAssetManagerSettings::ApplyMetaDataTagsSettings

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 221 · function

```
void UAssetManagerSettings::ApplyMetaDataTagsSettings()
```

AST · строки 221–239

```
223 Объявляет — TSet<FName>& GlobalTagsForAssetRegistry = UObject::GetMetaDataTagsForAssetRegistry();
224 Перебор — for (FName Tag : MetaDataTagsForAssetRegistry)
226   Если (!Tag.IsNone())
228     Если (!GlobalTagsForAssetRegistry.Contains(Tag))
230       Вызывает GlobalTagsForAssetRegistry.Add(Tag)
232     Иначе
235       Вызывает UE_LOGF(LogAssetManager, Warning, "Cannot use duplicate metadata tag '%ls' for Asset Registry", *Tag.ToString())
```

<a id="sym-1316917"></a>

## UAssetManagerSettings::ClearMetaDataTagsSettings

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 241 · function

```
void UAssetManagerSettings::ClearMetaDataTagsSettings()
```

AST · строки 241–251

```
243 Объявляет — TSet<FName>& GlobalTagsForAssetRegistry = UObject::GetMetaDataTagsForAssetRegistry();
244 Перебор — for (FName Tag : MetaDataTagsForAssetRegistry)
246   Если (!Tag.IsNone())
248     Вызывает GlobalTagsForAssetRegistry.Remove(Tag)
```

<a id="sym-1316918"></a>

## UAssetManagerSettings::PreEditChange

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 253 · function

```
void UAssetManagerSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 253–265

```
255 Вызывает Super::PreEditChange(PropertyAboutToChange)
257 Если (PropertyAboutToChange != nullptr)
259   Объявляет — FName PropertyName = PropertyAboutToChange->GetFName();
260   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAssetManagerSettings, MetaDataTagsForAssetRegistry))
262     Вызывает ClearMetaDataTagsSettings()
```

<a id="sym-1316919"></a>

## UAssetManagerSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/AssetManagerTypes.cpp, строка 267 · function

```
void UAssetManagerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 267–299

```
269 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
271 Объявляет — FName PropertyName = (PropertyChangedEvent.MemberProperty != NULL) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
272 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAssetManagerSettings, MetaDataTagsForAssetRegistry))
274   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
277     Объявляет — int32 Index = PropertyChangedEvent.GetArrayIndex(PropertyName.ToString());
278     Если (Index > 0)
280       Объявляет — TSet<FName>::TIterator It = MetaDataTagsForAssetRegistry.CreateIterator();
281       Цикл — for (int32 i = 0; i < Index; ++i)
283         Операция — ++It
285       Объявляет — FName NewValue = It ? *It : FName();
286       Если (UObject::GetMetaDataTagsForAssetRegistry().Contains(NewValue))
288         Записывает в *It значение FName()
289         Вызывает UE_LOGF(LogAssetManager, Warning, "Cannot use duplicate metadata tag '%ls' for Asset Registry", *NewValue.ToString())
293   Вызывает ApplyMetaDataTagsSettings()
295 Иначе
295   Если (PropertyChangedEvent.Property && UAssetManager::IsInitialized())
297     Вызывает UAssetManager::Get().ReinitializeFromConfig()
```

<a id="sym-1316920"></a>

## UAssetUserData::UAssetUserData

Source/Runtime/Engine/Private/AssetUserData.cpp, строка 10 · function

```
UAssetUserData::UAssetUserData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : UObject(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1316921"></a>

## UInterface_AssetUserData::UInterface_AssetUserData

Source/Runtime/Engine/Private/AssetUserData.cpp, строка 18 · function

```
UInterface_AssetUserData::UInterface_AssetUserData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-1316922"></a>

## UAsyncActionLoadPrimaryAssetBase::Activate

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 9 · function

```
void UAsyncActionLoadPrimaryAssetBase::Activate()
```

AST · строки 9–37

```
11 Вызывает check(UAssetManager::IsInitialized())
12 Объявляет — UAssetManager& Manager = UAssetManager::Get();
13 Выбор ветви — switch (Operation)
15   Ветка EAssetManagerOperation::Load
16     Записывает в LoadHandle значение Manager.LoadPrimaryAssets(AssetsToLoad, LoadBundles)
17     Выходит из ближайшего цикла или switch — break;
18   Ветка EAssetManagerOperation::ChangeBundleStateMatching
19     Записывает в LoadHandle значение Manager.ChangeBundleStateForMatchingPrimaryAssets(LoadBundles, OldBundles)
20     Выходит из ближайшего цикла или switch — break;
21   Ветка EAssetManagerOperation::ChangeBundleStateList
22     Записывает в LoadHandle значение Manager.ChangeBundleStateForPrimaryAssets(AssetsToLoad, LoadBundles, OldBundles)
23     Выходит из ближайшего цикла или switch — break;
26 Если (LoadHandle.IsValid())
28   Если (!LoadHandle->HasLoadCompleted())
30     Вызывает LoadHandle->BindCompleteDelegate(FStreamableDelegate::CreateUObject(this, &UAsyncActionLoadPrimaryAssetBase::HandleLoadCompleted))
31     Завершает вызов без значения
36 Вызывает HandleLoadCompleted()
```

<a id="sym-1316923"></a>

## UAsyncActionLoadPrimaryAssetBase::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 39 · function

```
void UAsyncActionLoadPrimaryAssetBase::HandleLoadCompleted()
```

AST · строки 39–43

```
41 Вызывает LoadHandle.Reset()
42 Вызывает SetReadyToDestroy()
```

<a id="sym-1316924"></a>

## UAsyncActionLoadPrimaryAssetBase::GetCurrentlyLoadedAssets

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 45 · function

```
void UAsyncActionLoadPrimaryAssetBase::GetCurrentlyLoadedAssets(TArray<UObject * > & AssetList)
```

AST · строки 45–58

```
47 Вызывает check(UAssetManager::IsInitialized())
48 Объявляет — UAssetManager& Manager = UAssetManager::Get();
50 Перебор — for (const FPrimaryAssetId& IdToLoad : AssetsToLoad)
52   Объявляет — UObject* LoadedObject = Manager.GetPrimaryAssetObject(IdToLoad);
53   Если (LoadedObject)
55     Вызывает AssetList.Add(LoadedObject)
```

<a id="sym-1316925"></a>

## UAsyncActionLoadPrimaryAsset::AsyncLoadPrimaryAsset

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 60 · function

```
UAsyncActionLoadPrimaryAsset * UAsyncActionLoadPrimaryAsset::AsyncLoadPrimaryAsset(UObject * WorldContextObject,FPrimaryAssetId PrimaryAsset,const TArray<FName> & LoadBundles)
```

AST · строки 60–69

```
62 Объявляет — UAsyncActionLoadPrimaryAsset* Action = NewObject<UAsyncActionLoadPrimaryAsset>();
63 Вызывает Action->AssetsToLoad.Add(PrimaryAsset)
64 Записывает в Action->LoadBundles значение LoadBundles
65 Записывает в Action->Operation значение EAssetManagerOperation::Load
66 Вызывает Action->RegisterWithGameInstance(WorldContextObject)
68 Возвращает Action
```

<a id="sym-1316926"></a>

## UAsyncActionLoadPrimaryAsset::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 71 · function

```
void UAsyncActionLoadPrimaryAsset::HandleLoadCompleted()
```

AST · строки 71–85

```
73 Объявляет — UObject* AssetLoaded = nullptr;
74 Объявляет — TArray<UObject*> AssetList;
76 Вызывает GetCurrentlyLoadedAssets(AssetList)
78 Если (AssetList.Num() > 0)
80   Записывает в AssetLoaded значение AssetList[0]
83 Вызывает Super::HandleLoadCompleted()
84 Вызывает Completed.Broadcast(AssetLoaded)
```

<a id="sym-1316927"></a>

## UAsyncActionLoadPrimaryAssetClass::AsyncLoadPrimaryAssetClass

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 87 · function

```
UAsyncActionLoadPrimaryAssetClass * UAsyncActionLoadPrimaryAssetClass::AsyncLoadPrimaryAssetClass(UObject * WorldContextObject,FPrimaryAssetId PrimaryAsset,const TArray<FName> & LoadBundles)
```

AST · строки 87–96

```
89 Объявляет — UAsyncActionLoadPrimaryAssetClass* Action = NewObject<UAsyncActionLoadPrimaryAssetClass>();
90 Вызывает Action->AssetsToLoad.Add(PrimaryAsset)
91 Записывает в Action->LoadBundles значение LoadBundles
92 Записывает в Action->Operation значение EAssetManagerOperation::Load
93 Вызывает Action->RegisterWithGameInstance(WorldContextObject)
95 Возвращает Action
```

<a id="sym-1316928"></a>

## UAsyncActionLoadPrimaryAssetClass::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 98 · function

```
void UAsyncActionLoadPrimaryAssetClass::HandleLoadCompleted()
```

AST · строки 98–112

```
100 Объявляет — TSubclassOf<UObject> AssetLoaded = nullptr;
101 Объявляет — TArray<UObject*> AssetList;
103 Вызывает GetCurrentlyLoadedAssets(AssetList)
105 Если (AssetList.Num() > 0)
107   Записывает в AssetLoaded значение Cast<UClass>(AssetList[0])
110 Вызывает Super::HandleLoadCompleted()
111 Вызывает Completed.Broadcast(AssetLoaded)
```

<a id="sym-1316929"></a>

## UAsyncActionLoadPrimaryAssetList::AsyncLoadPrimaryAssetList

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 114 · function

```
UAsyncActionLoadPrimaryAssetList * UAsyncActionLoadPrimaryAssetList::AsyncLoadPrimaryAssetList(UObject * WorldContextObject,const TArray<FPrimaryAssetId> & PrimaryAssetList,const TArray<FName> & LoadBundles)
```

AST · строки 114–123

```
116 Объявляет — UAsyncActionLoadPrimaryAssetList* Action = NewObject<UAsyncActionLoadPrimaryAssetList>();
117 Записывает в Action->AssetsToLoad значение PrimaryAssetList
118 Записывает в Action->LoadBundles значение LoadBundles
119 Записывает в Action->Operation значение EAssetManagerOperation::Load
120 Вызывает Action->RegisterWithGameInstance(WorldContextObject)
122 Возвращает Action
```

<a id="sym-1316930"></a>

## UAsyncActionLoadPrimaryAssetList::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 125 · function

```
void UAsyncActionLoadPrimaryAssetList::HandleLoadCompleted()
```

AST · строки 125–133

```
127 Объявляет — TArray<UObject*> AssetList;
129 Вызывает GetCurrentlyLoadedAssets(AssetList)
131 Вызывает Super::HandleLoadCompleted()
132 Вызывает Completed.Broadcast(AssetList)
```

<a id="sym-1316931"></a>

## UAsyncActionLoadPrimaryAssetClassList::AsyncLoadPrimaryAssetClassList

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 135 · function

```
UAsyncActionLoadPrimaryAssetClassList * UAsyncActionLoadPrimaryAssetClassList::AsyncLoadPrimaryAssetClassList(UObject * WorldContextObject,const TArray<FPrimaryAssetId> & PrimaryAssetList,const TArray<FName> & LoadBundles)
```

AST · строки 135–144

```
137 Объявляет — UAsyncActionLoadPrimaryAssetClassList* Action = NewObject<UAsyncActionLoadPrimaryAssetClassList>();
138 Записывает в Action->AssetsToLoad значение PrimaryAssetList
139 Записывает в Action->LoadBundles значение LoadBundles
140 Записывает в Action->Operation значение EAssetManagerOperation::Load
141 Вызывает Action->RegisterWithGameInstance(WorldContextObject)
143 Возвращает Action
```

<a id="sym-1316932"></a>

## UAsyncActionLoadPrimaryAssetClassList::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 146 · function

```
void UAsyncActionLoadPrimaryAssetClassList::HandleLoadCompleted()
```

AST · строки 146–165

```
148 Объявляет — TArray<TSubclassOf<UObject>> AssetClassList;
149 Объявляет — TArray<UObject*> AssetList;
151 Вызывает GetCurrentlyLoadedAssets(AssetList)
153 Перебор — for (UObject* LoadedAsset : AssetList)
155   Объявляет — UClass* LoadedClass = Cast<UClass>(LoadedAsset);
157   Если (LoadedClass)
159     Вызывает AssetClassList.Add(LoadedClass)
163 Вызывает Super::HandleLoadCompleted()
164 Вызывает Completed.Broadcast(AssetClassList)
```

<a id="sym-1316933"></a>

## UAsyncActionChangePrimaryAssetBundles::AsyncChangeBundleStateForMatchingPrimaryAssets

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 167 · function

```
UAsyncActionChangePrimaryAssetBundles * UAsyncActionChangePrimaryAssetBundles::AsyncChangeBundleStateForMatchingPrimaryAssets(UObject * WorldContextObject,const TArray<FName> & NewBundles,const TArray<FName> & OldBundles)
```

AST · строки 167–176

```
169 Объявляет — UAsyncActionChangePrimaryAssetBundles* Action = NewObject<UAsyncActionChangePrimaryAssetBundles>();
170 Записывает в Action->LoadBundles значение NewBundles
171 Записывает в Action->OldBundles значение OldBundles
172 Записывает в Action->Operation значение EAssetManagerOperation::ChangeBundleStateMatching
173 Вызывает Action->RegisterWithGameInstance(WorldContextObject)
175 Возвращает Action
```

<a id="sym-1316934"></a>

## UAsyncActionChangePrimaryAssetBundles::AsyncChangeBundleStateForPrimaryAssetList

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 178 · function

```
UAsyncActionChangePrimaryAssetBundles * UAsyncActionChangePrimaryAssetBundles::AsyncChangeBundleStateForPrimaryAssetList(UObject * WorldContextObject,const TArray<FPrimaryAssetId> & PrimaryAssetList,const TArray<FName> & AddBundles,const TArray<FName> & RemoveBundles)
```

AST · строки 178–188

```
180 Объявляет — UAsyncActionChangePrimaryAssetBundles* Action = NewObject<UAsyncActionChangePrimaryAssetBundles>();
181 Записывает в Action->LoadBundles значение AddBundles
182 Записывает в Action->OldBundles значение RemoveBundles
183 Записывает в Action->AssetsToLoad значение PrimaryAssetList
184 Записывает в Action->Operation значение EAssetManagerOperation::ChangeBundleStateList
185 Вызывает Action->RegisterWithGameInstance(WorldContextObject)
187 Возвращает Action
```

<a id="sym-1316935"></a>

## UAsyncActionChangePrimaryAssetBundles::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.cpp, строка 190 · function

```
void UAsyncActionChangePrimaryAssetBundles::HandleLoadCompleted()
```

AST · строки 190–194

```
192 Вызывает Super::HandleLoadCompleted()
193 Вызывает Completed.Broadcast()
```

<a id="sym-1316936"></a>

## UAsyncActionLoadPrimaryAssetBase::Activate

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 21 · prototype

```
void UAsyncActionLoadPrimaryAssetBase::Activate()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316922)

Комментарий исходника

```
Execute the actual load
```

<a id="sym-1316937"></a>

## UAsyncActionLoadPrimaryAssetBase::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 26 · prototype

```
void UAsyncActionLoadPrimaryAssetBase::HandleLoadCompleted()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316923)

Комментарий исходника

```
Called from asset manager
```

<a id="sym-1316938"></a>

## UAsyncActionLoadPrimaryAssetBase::GetCurrentlyLoadedAssets

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 29 · prototype

```
void UAsyncActionLoadPrimaryAssetBase::GetCurrentlyLoadedAssets(TArray<UObject * > & AssetList)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316924)

Комментарий исходника

```
Gets all UObjects matching AssetsToLoad that are already in memory
```

<a id="sym-1316939"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 54 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPrimaryAssetLoaded,UObject *,Loaded)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPrimaryAssetLoaded,UObject *,Loaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1316940"></a>

## UAsyncActionLoadPrimaryAsset::AsyncLoadPrimaryAsset

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 68 · prototype

```
UAsyncActionLoadPrimaryAsset * UAsyncActionLoadPrimaryAsset::AsyncLoadPrimaryAsset(UObject * WorldContextObject,FPrimaryAssetId PrimaryAsset,const TArray<FName> & LoadBundles)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316925)

Комментарий исходника

```
Load a primary asset object into memory, this will cause it to stay loaded until it is explicitly unloaded.
The completed event will happen when the load succeeds or fails, you should cast the Loaded object to verify it is the correct type.
If LoadBundles is specified, those bundles are loaded along with the asset.
```

<a id="sym-1316941"></a>

## UAsyncActionLoadPrimaryAsset::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 76 · prototype

```
void UAsyncActionLoadPrimaryAsset::HandleLoadCompleted()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316926)

Комментарий исходника

```
Called from asset manager
```

<a id="sym-1316942"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 79 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPrimaryAssetClassLoaded,TSubclassOf<UObject>,Loaded)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPrimaryAssetClassLoaded,TSubclassOf<UObject>,Loaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1316943"></a>

## UAsyncActionLoadPrimaryAssetClass::AsyncLoadPrimaryAssetClass

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 93 · prototype

```
UAsyncActionLoadPrimaryAssetClass * UAsyncActionLoadPrimaryAssetClass::AsyncLoadPrimaryAssetClass(UObject * WorldContextObject,FPrimaryAssetId PrimaryAsset,const TArray<FName> & LoadBundles)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316927)

Комментарий исходника

```
Load a primary asset class  into memory, this will cause it to stay loaded until it is explicitly unloaded.
The completed event will happen when the load succeeds or fails, you should cast the Loaded class to verify it is the correct type.
If LoadBundles is specified, those bundles are loaded along with the asset.
```

<a id="sym-1316944"></a>

## UAsyncActionLoadPrimaryAssetClass::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 101 · prototype

```
void UAsyncActionLoadPrimaryAssetClass::HandleLoadCompleted()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316928)

Комментарий исходника

```
Called from asset manager
```

<a id="sym-1316945"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 104 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPrimaryAssetListLoaded,const TArray<UObject * > &,Loaded)
```

Явное объявление · строки 104–104

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPrimaryAssetListLoaded,const TArray<UObject * > &,Loaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1316946"></a>

## UAsyncActionLoadPrimaryAssetList::AsyncLoadPrimaryAssetList

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 118 · prototype

```
UAsyncActionLoadPrimaryAssetList * UAsyncActionLoadPrimaryAssetList::AsyncLoadPrimaryAssetList(UObject * WorldContextObject,const TArray<FPrimaryAssetId> & PrimaryAssetList,const TArray<FName> & LoadBundles)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316929)

Комментарий исходника

```
Load a list of primary asset objects into memory, this will cause them to stay loaded until explicitly unloaded.
The completed event will happen when the load succeeds or fails, and the Loaded list will contain all of the requested assets found at completion.
If LoadBundles is specified, those bundles are loaded along with the assets.
```

<a id="sym-1316947"></a>

## UAsyncActionLoadPrimaryAssetList::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 126 · prototype

```
void UAsyncActionLoadPrimaryAssetList::HandleLoadCompleted()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316930)

Комментарий исходника

```
Called from asset manager
```

<a id="sym-1316948"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 129 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPrimaryAssetClassListLoaded,const TArray<TSubclassOf<UObject>> &,Loaded)
```

Явное объявление · строки 129–129

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPrimaryAssetClassListLoaded,const TArray<TSubclassOf<UObject>> &,Loaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1316949"></a>

## UAsyncActionLoadPrimaryAssetClassList::AsyncLoadPrimaryAssetClassList

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 143 · prototype

```
UAsyncActionLoadPrimaryAssetClassList * UAsyncActionLoadPrimaryAssetClassList::AsyncLoadPrimaryAssetClassList(UObject * WorldContextObject,const TArray<FPrimaryAssetId> & PrimaryAssetList,const TArray<FName> & LoadBundles)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316931)

Комментарий исходника

```
Load a list of primary asset classes into memory, this will cause them to stay loaded until explicitly unloaded.
The completed event will happen when the load succeeds or fails, and the Loaded list will contain all of the requested classes found at completion.
If LoadBundles is specified, those bundles are loaded along with the assets.
```

<a id="sym-1316950"></a>

## UAsyncActionLoadPrimaryAssetClassList::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 151 · prototype

```
void UAsyncActionLoadPrimaryAssetClassList::HandleLoadCompleted()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316932)

Комментарий исходника

```
Called from asset manager
```

<a id="sym-1316951"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 154 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPrimaryAssetBundlesChanged)
```

Явное объявление · строки 154–154

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPrimaryAssetBundlesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1316952"></a>

## UAsyncActionChangePrimaryAssetBundles::AsyncChangeBundleStateForMatchingPrimaryAssets

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 167 · prototype

```
UAsyncActionChangePrimaryAssetBundles * UAsyncActionChangePrimaryAssetBundles::AsyncChangeBundleStateForMatchingPrimaryAssets(UObject * WorldContextObject,const TArray<FName> & NewBundles,const TArray<FName> & OldBundles)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316933)

Комментарий исходника

```
Change the bundle state of all assets that match OldBundles to instead contain NewBundles.
This will not change the loaded status of primary assets but will load or unload secondary assets based on the bundles.
```

<a id="sym-1316953"></a>

## UAsyncActionChangePrimaryAssetBundles::AsyncChangeBundleStateForPrimaryAssetList

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 175 · prototype

```
UAsyncActionChangePrimaryAssetBundles * UAsyncActionChangePrimaryAssetBundles::AsyncChangeBundleStateForPrimaryAssetList(UObject * WorldContextObject,const TArray<FPrimaryAssetId> & PrimaryAssetList,const TArray<FName> & AddBundles,const TArray<FName> & RemoveBundles)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316934)

Комментарий исходника

```
Change the bundle state of specific assets in PrimaryAssetList. 
AddBundles are added to the final state and RemoveBundles are removed, an empty array will make no change.
This will not change the loaded status of primary assets but will load or unload secondary assets based on the bundles.
```

<a id="sym-1316954"></a>

## UAsyncActionChangePrimaryAssetBundles::HandleLoadCompleted

Source/Runtime/Engine/Private/AsyncActionLoadPrimaryAsset.h, строка 183 · prototype

```
void UAsyncActionChangePrimaryAssetBundles::HandleLoadCompleted()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316935)

Комментарий исходника

```
Called from asset manager
```

<a id="sym-1316955"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogAsyncCompilation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1316956"></a>

## FAsyncCompilationNotification::Update

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 27 · function

```
void FAsyncCompilationNotification::Update(int32 NumJobs)
```

AST · строки 27–69

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Вызывает check(IsInGameThread())
33   Объявляет — auto GetProgressMessage = [this, NumJobs]() { FFormatNamedArguments Args; // Always use the plural form when displaying the notification Args.Add(TEXT("AssetType"), FText::Format(AssetNameFormat, FText::AsNumber(100))); Args.Add(TEXT("NumJobs"), FText::AsNumber(NumJobs)); return FText::Format(LOCTEXT("AsyncCompilationProgress", "Preparing {AssetType} ({NumJobs})"), Args); };
43   Если (NumJobs == 0)
45     Если (NotificationHandle.IsValid())
47       Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(NotificationHandle, StartNumJobs, StartNumJobs, GetProgressMessage())
49     Записывает в StartNumJobs значение 0
50     Записывает в NotificationHandle значение FProgressNotificationHandle()
52   Иначе
54     Если (!NotificationHandle.IsValid())
56       Записывает в StartNumJobs значение NumJobs
57       Записывает в NotificationHandle значение FSlateNotificationManager::Get().StartProgressNotification(GetProgressMessage(), StartNumJobs)
59     Иначе
61       Если (NumJobs > StartNumJobs)
63         Записывает в StartNumJobs значение NumJobs
65       Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(NotificationHandle, StartNumJobs - NumJobs, StartNumJobs, GetProgressMessage())
```

<a id="sym-1316957"></a>

## FAsyncCompilationNotification::Update::__anon51ddd0480102

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 35 · function

```
FAsyncCompilationNotification::Update::__anon51ddd0480102()
```

Лямбда AST · строки 35–41

```
34 Захват лямбды — [this, NumJobs]
36 Объявляет — FFormatNamedArguments Args;
38 Вызывает Args.Add(TEXT("AssetType"), FText::Format(AssetNameFormat, FText::AsNumber(100)))
39 Вызывает Args.Add(TEXT("NumJobs"), FText::AsNumber(NumJobs))
40 Возвращает FText::Format(LOCTEXT("AsyncCompilationProgress", "Preparing {AssetType} ({NumJobs})"), Args)
```

<a id="sym-1316958"></a>

## AsyncCompilationHelpers::DumpStallStacks

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 75 · prototype

```
void AsyncCompilationHelpers::DumpStallStacks()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316972)

<a id="sym-1316959"></a>

## __anon51ddd0480202

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 82 · function

```
__anon51ddd0480202(const TArray<FString>& Args)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — []
83 Вызывает AsyncCompilationHelpers::DumpStallStacks()
```

<a id="sym-1316960"></a>

## AsyncCompilationHelpers::FinishCompilation

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 91 · function

```
void AsyncCompilationHelpers::FinishCompilation(TFunctionRef<ICompilable & (int32 Index)> Getter,int32 Num,const FText & AssetType,const FLogCategoryBase & LogCategory,TFunctionRef<void (ICompilable *)> PostCompileSingle)
```

AST · строки 91–232

```
101 Если (Num <= 0)
103   Завершает вызов без значения
106 Вызывает check(IsInGameThread())
108 Объявляет — FObjectCacheContextScope ObjectCacheScope;
110 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
111 Ветка препроцессора — #if WITH_EDITOR
112   Объявляет — TOptional<FScopedSlowTask> SlowTask;
116   Если (!FUObjectThreadContext::Get().IsRoutingPostLoad && !GIsGarbageCollecting)
118     Объявляет — FFormatNamedArguments Args;
119     Вызывает Args.Add(TEXT("AssetType"), AssetType.ToLower())
121     Вызывает SlowTask.Emplace((float)Num, FText::Format(LOCTEXT("WaitingOnFinishCompilation", "Waiting on {AssetType} preparation"), Args), true)
122     Вызывает SlowTask->MakeDialogDelayed(1.0f, false /*bShowCancelButton*/, false /*bAllowInPIE*/)
125   Объявляет — auto FormatProgress = [&AssetType](int32 Done, int32 Total, FName ObjectName) { FFormatNamedArguments Args; Args.Add(TEXT("AssetType"), AssetType.ToLower()); Args.Add(TEXT("Done"), Done); Args.Add(TEXT("Total"), Total); Args.Add(TEXT("ObjectName"), FText::FromName(ObjectName)); return FText::Format(LOCTEXT("WaitingOnFinishCompilationWithCount", "Waiting for {AssetType} to be ready {Done}/{Total} ({ObjectName}) ..."), Args); };
138 Объявляет — FQueuedThreadPool* AssetThreadPool = FAssetCompilingManager::Get().GetThreadPool();
139 Цикл — for (int32 Index = 0; Index < Num; ++Index)
141   Вызывает Getter(Index).Reschedule(AssetThreadPool, EQueuedWorkPriority::Blocking)
144 Объявляет — const double MaxProcessingTimeSeconds = 0.016f;
145 Объявляет — double StartTimeSeconds = FPlatformTime::Seconds();
146 Объявляет — int32 NumDone = 0;
147 Объявляет — TBitArray<> JobsToFinish(true, Num);
148 Объявляет — TBitArray<> LoggedSlowTask(false, Num);
149 Цикл — for(;;)
151   Цикл — for (TBitArray<>::FWordIterator It(JobsToFinish); It; ++It)
153     Объявляет — const uint32_t BaseIndex = It.GetIndex();
154     Объявляет — uint32_t Word = It.GetWord();
155     Объявляет — uint32_t WordJobState = Word;
156     Цикл с условием — while (Word)
158       Объявляет — const uint32_t BitIndex = FBitSet::GetAndClearNextBit(Word);
159       Объявляет — const uint32_t JobIndex = (BaseIndex * FBitSet::BitsPerWord) + BitIndex;
161       Объявляет — ICompilable& Job = Getter(JobIndex);
164       Если (Job.WaitCompletionWithTimeout(0.0f))
168         Обновляет WordJobState операцией &= с ~(1u << BitIndex)
169         Вызывает PostCompileSingle(&Job)
170         Операция — NumDone++
172         Ветка препроцессора — #if WITH_EDITOR
173           Если (SlowTask.IsSet())
175             Объявляет — FText Progress = FormatProgress(NumDone, Num, Job.GetName());
176             Вызывает SlowTask->EnterProgressFrame(1.0f, Progress)
179         Переходит к следующей итерации — continue;
182     Вызывает It.SetWord(WordJobState)
185   Если (NumDone >= Num)
187     Выходит из ближайшего цикла или switch — break;
191   Объявляет — int IncompleteJobIndex = JobsToFinish.Find(true);
192   Вызывает check(IncompleteJobIndex != INDEX_NONE)
193   Объявляет — ICompilable& IncompleteJob = Getter(IncompleteJobIndex);
196   Объявляет — float ElapsedTimeSeconds = float(FPlatformTime::Seconds() - StartTimeSeconds);
197   Если (!IncompleteJob.WaitCompletionWithTimeout(MaxProcessingTimeSeconds - ElapsedTimeSeconds))
199     Ветка препроцессора — #if WITH_EDITOR
201       Если (SlowTask.IsSet())
203         Объявляет — FText Progress = FormatProgress(NumDone, Num, IncompleteJob.GetName());
206         Если (!LoggedSlowTask[IncompleteJobIndex])
208           Вызывает UE_LOG_REF(LogCategory, Display, TEXT("%s"), *Progress.ToString())
209           Записывает в LoggedSlowTask[IncompleteJobIndex] значение true
212         Вызывает SlowTask->EnterProgressFrame(0.0f, Progress)
218       Если (GShaderCompilingManager && GShaderCompilingManager->IsCompiling())
220         Объявляет — const bool bLimitExecutionTime = true;
221         Объявляет — const bool bBlockOnGlobalShaderCompletion = false;
222         Вызывает GShaderCompilingManager->ProcessAsyncResults(bLimitExecutionTime, bBlockOnGlobalShaderCompletion)
225     Записывает в StartTimeSeconds значение FPlatformTime::Seconds()
229 Ветка препроцессора — #if WITH_EDITOR
230   Вызывает SaveStallStack(FPlatformTime::Cycles64() - StartTime)
```

<a id="sym-1316961"></a>

## AsyncCompilationHelpers::FinishCompilation::__anon51ddd0480302

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 127 · function

```
AsyncCompilationHelpers::FinishCompilation::__anon51ddd0480302(int32 Done, int32 Total, FName ObjectName)
```

Лямбда AST · строки 127–134

```
126 Захват лямбды — [&AssetType]
128 Объявляет — FFormatNamedArguments Args;
129 Вызывает Args.Add(TEXT("AssetType"), AssetType.ToLower())
130 Вызывает Args.Add(TEXT("Done"), Done)
131 Вызывает Args.Add(TEXT("Total"), Total)
132 Вызывает Args.Add(TEXT("ObjectName"), FText::FromName(ObjectName))
133 Возвращает FText::Format(LOCTEXT("WaitingOnFinishCompilationWithCount", "Waiting for {AssetType} to be ready {Done}/{Total} ({ObjectName}) ..."), Args)
```

<a id="sym-1316962"></a>

## AsyncCompilationHelpers::EnsureInitializedCVars

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 235 · function

```
void AsyncCompilationHelpers::EnsureInitializedCVars(const TCHAR * InName,TAutoConsoleVariable<int32> & InCVarAsyncCompilation,TAutoConsoleVariable<int32> & InCVarAsyncCompilationMaxConcurrency,FName InExperimentalSettingsName)
```

AST · строки 235–310

```
241 Если (InExperimentalSettingsName != NAME_None)
244   Объявляет — bool bIsEnabled = false;
245   Если (GConfig->GetBool(TEXT("/Script/UnrealEd.EditorExperimentalSettings"), *InExperimentalSettingsName.ToString(), bIsEnabled, GEditorPerProjectIni))
247     Вызывает InCVarAsyncCompilation->Set(bIsEnabled ? 1 : 0, ECVF_SetByProjectSetting)
255   Вызывает FDelayedAutoRegisterHelper(EDelayedRegisterRunPhase::ObjectSystemReady, [&InCVarAsyncCompilation, InExperimentalSettingsName]() { auto UpdateCVarFromSettings = [&InCVarAsyncCompilation, InExperimentalSettingsName] { const UEditorExperimentalSettings* Settings = GetDefault<UEditorExperimentalSettings>(); FProperty* Property = Settings->GetClass()->FindPropertyByName(InExperimentalSettingsName); if (Property) { if (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property)) { bool bIsEnabled = BoolProperty->GetPropertyValue(BoolProperty->ContainerPtrToValuePtr<void>(Settings)); InCVarAsyncCompilation->Set(bIsEnabled ? 1 : 0, ECVF_SetByProjectSetting); } } }; GetMutableDefault<UEditorExperimentalSettings>()->OnSettingChanged().AddLambda( [UpdateCVarFromSettings, InExperimentalSettingsName](FName Name) { if (Name == InExperimentalSettingsName) { UpdateCVarFromSettings(); } } ); UpdateCVarFromSettings(); } )
288 Объявляет — FString Value;
289 Если (FParse::Value(FCommandLine::Get(), *FString::Printf(TEXT("-async%scompilation="), InName), Value))
291   Объявляет — int32 AsyncCompilationValue = 0;
292   Если (Value == TEXT("1") || Value == TEXT("on"))
294     Записывает в AsyncCompilationValue значение 1
297   Если (Value == TEXT("2") || Value == TEXT("paused"))
299     Записывает в AsyncCompilationValue значение 2
302   Вызывает InCVarAsyncCompilation->Set(AsyncCompilationValue, ECVF_SetByCommandline)
305 Объявляет — int32 MaxConcurrency = -1;
306 Если (FParse::Value(FCommandLine::Get(), *FString::Printf(TEXT("-async%scompilationmaxconcurrency="), InName), MaxConcurrency))
308   Вызывает InCVarAsyncCompilationMaxConcurrency->Set(MaxConcurrency, ECVF_SetByCommandline)
```

<a id="sym-1316963"></a>

## AsyncCompilationHelpers::EnsureInitializedCVars::__anon51ddd0480402

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 257 · function

```
AsyncCompilationHelpers::EnsureInitializedCVars::__anon51ddd0480402()
```

Лямбда AST · строки 257–284

```
256 Захват лямбды — [&InCVarAsyncCompilation, InExperimentalSettingsName]
258 Объявляет — auto UpdateCVarFromSettings = [&InCVarAsyncCompilation, InExperimentalSettingsName] { const UEditorExperimentalSettings* Settings = GetDefault<UEditorExperimentalSettings>(); FProperty* Property = Settings->GetClass()->FindPropertyByName(InExperimentalSettingsName); if (Property) { if (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property)) { bool bIsEnabled = BoolProperty->GetPropertyValue(BoolProperty->ContainerPtrToValuePtr<void>(Settings)); InCVarAsyncCompilation->Set(bIsEnabled ? 1 : 0, ECVF_SetByProjectSetting); } } };
273 Вызывает GetMutableDefault<UEditorExperimentalSettings>()->OnSettingChanged().AddLambda( [UpdateCVarFromSettings, InExperimentalSettingsName](FName Name) { if (Name == InExperimentalSettingsName) { UpdateCVarFromSettings(); } } )
283 Вызывает UpdateCVarFromSettings()
```

<a id="sym-1316964"></a>

## AsyncCompilationHelpers::EnsureInitializedCVars::__anon51ddd0480402::__anon51ddd0480502

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 260 · function

```
AsyncCompilationHelpers::EnsureInitializedCVars::__anon51ddd0480402::__anon51ddd0480502
```

Лямбда AST · строки 260–271

```
259 Захват лямбды — [&InCVarAsyncCompilation, InExperimentalSettingsName]
261 Объявляет — const UEditorExperimentalSettings* Settings = GetDefault<UEditorExperimentalSettings>();
262 Объявляет — FProperty* Property = Settings->GetClass()->FindPropertyByName(InExperimentalSettingsName);
263 Если (Property)
265   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
267     Объявляет — bool bIsEnabled = BoolProperty->GetPropertyValue(BoolProperty->ContainerPtrToValuePtr<void>(Settings));
268     Вызывает InCVarAsyncCompilation->Set(bIsEnabled ? 1 : 0, ECVF_SetByProjectSetting)
```

<a id="sym-1316965"></a>

## AsyncCompilationHelpers::EnsureInitializedCVars::__anon51ddd0480402::__anon51ddd0480602

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 275 · function

```
AsyncCompilationHelpers::EnsureInitializedCVars::__anon51ddd0480402::__anon51ddd0480602(FName Name)
```

Лямбда AST · строки 275–280

```
274 Захват лямбды — [UpdateCVarFromSettings, InExperimentalSettingsName]
276 Если (Name == InExperimentalSettingsName)
278   Вызывает UpdateCVarFromSettings()
```

<a id="sym-1316966"></a>

## AsyncCompilationHelpers::BindThreadPoolToCVar

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 312 · function

```
void AsyncCompilationHelpers::BindThreadPoolToCVar(FQueuedThreadPoolWrapper * InThreadPoolWrapper,TAutoConsoleVariable<int32> & InCVarAsyncCompilation,TAutoConsoleVariable<int32> & InCVarAsyncCompilationResume,TAutoConsoleVariable<int32> & InCVarAsyncCompilationMaxConcurrency)
```

AST · строки 312–362

```
319 Вызывает InCVarAsyncCompilation->SetOnChangedCallback( FConsoleVariableDelegate::CreateLambda( [InThreadPoolWrapper](IConsoleVariable* Variable) { if (Variable->GetInt() == 2) { InThreadPoolWrapper->Pause(); } else { InThreadPoolWrapper->Resume(); } } ) )
335 Вызывает InCVarAsyncCompilationResume->SetOnChangedCallback( FConsoleVariableDelegate::CreateLambda( [InThreadPoolWrapper](IConsoleVariable* Variable) { if (Variable->GetInt() > 0) { InThreadPoolWrapper->Resume(Variable->GetInt()); } } ) )
347 Вызывает InCVarAsyncCompilationMaxConcurrency->SetOnChangedCallback( FConsoleVariableDelegate::CreateLambda( [InThreadPoolWrapper](IConsoleVariable* Variable) { InThreadPoolWrapper->SetMaxConcurrency(Variable->GetInt()); } ) )
356 Если (InCVarAsyncCompilation->GetInt() == 2)
358   Вызывает InThreadPoolWrapper->Pause()
361 Вызывает InThreadPoolWrapper->SetMaxConcurrency(InCVarAsyncCompilationMaxConcurrency->GetInt())
```

<a id="sym-1316967"></a>

## AsyncCompilationHelpers::BindThreadPoolToCVar::__anon51ddd0480702

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 322 · function

```
AsyncCompilationHelpers::BindThreadPoolToCVar::__anon51ddd0480702(IConsoleVariable* Variable)
```

Лямбда AST · строки 322–331

```
321 Захват лямбды — [InThreadPoolWrapper]
323 Если (Variable->GetInt() == 2)
325   Вызывает InThreadPoolWrapper->Pause()
327 Иначе
329   Вызывает InThreadPoolWrapper->Resume()
```

<a id="sym-1316968"></a>

## AsyncCompilationHelpers::BindThreadPoolToCVar::__anon51ddd0480802

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 338 · function

```
AsyncCompilationHelpers::BindThreadPoolToCVar::__anon51ddd0480802(IConsoleVariable* Variable)
```

Лямбда AST · строки 338–343

```
337 Захват лямбды — [InThreadPoolWrapper]
339 Если (Variable->GetInt() > 0)
341   Вызывает InThreadPoolWrapper->Resume(Variable->GetInt())
```

<a id="sym-1316969"></a>

## AsyncCompilationHelpers::BindThreadPoolToCVar::__anon51ddd0480902

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 350 · function

```
AsyncCompilationHelpers::BindThreadPoolToCVar::__anon51ddd0480902(IConsoleVariable* Variable)
```

Лямбда AST · строки 350–352

```
349 Захват лямбды — [InThreadPoolWrapper]
351 Вызывает InThreadPoolWrapper->SetMaxConcurrency(Variable->GetInt())
```

<a id="sym-1316970"></a>

## AsyncCompilationHelpers::FAsyncCompilationStandardCVars::FAsyncCompilationStandardCVars

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 364 · function

```
AsyncCompilationHelpers::FAsyncCompilationStandardCVars::FAsyncCompilationStandardCVars(const TCHAR * AssetType,const TCHAR * AssetTypePluralLowerCase,const FConsoleCommandDelegate & FinishAllCommand)
```

AST · строки 364–396

```
365 Инициализирует — : AsyncCompilation( *FString::Printf(TEXT("Editor.Async%sCompilation"), AssetType), 0, // Constructor default is disabled, need to be activated by one of the activation method *FString::Printf( TEXT("1 - Async %s compilation is enabled.\n") TEXT("2 - Async %s compilation is enabled but on pause (for debugging).\n") TEXT("When enabled, %s will be replaced by placeholders until they are ready\n") TEXT("to reduce stalls on the game thread and improve overall editor performance."), AssetTypePluralLowerCase, AssetTypePluralLowerCase, AssetTypePluralLowerCase ), ECVF_Default) , AsyncCompilationMaxConcurrency( *FString::Printf(TEXT("Editor.Async%sCompilationMaxConcurrency"), AssetType), -1, *FString::Printf( TEXT("Set the maximum number of concurrent %s compilation, -1 for unlimited."), AssetTypePluralLowerCase ), ECVF_Default) , AsyncCompilationFinishAll( *FString::Printf(TEXT("Editor.Async%sCompilationFinishAll"), AssetType), *FString::Printf(TEXT("Finish all %s compilations"), AssetTypePluralLowerCase), FinishAllCommand) , AsyncCompilationResume( *FString::Printf(TEXT("Editor.Async%sCompilationResume"), AssetType), 0, TEXT("Number of queued work to resume while paused."), ECVF_Default)
395 Пустое тело функции.
```

<a id="sym-1316971"></a>

## AsyncCompilationHelpers::SaveStallStack

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 409 · function

```
void AsyncCompilationHelpers::SaveStallStack(uint64 Cycles)
```

AST · строки 409–425

```
411 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AsyncCompilationHelpers::SaveStallStack)
413 Объявляет — uint64 Backtrace[FStackData::MaxDepth];
414 Объявляет — const uint32 Depth = FPlatformStackWalk::CaptureStackBackTrace(Backtrace, FStackData::MaxDepth);
415 Объявляет — const uint64 StackHash = CityHash64(reinterpret_cast<const char*>(Backtrace), Depth * sizeof(Backtrace[0]));
418 Объявляет — FRWScopeLock Scope(BackTracesLock, SLT_Write);
419 Объявляет — FStackData& StackData = BackTraces.FindOrAdd(StackHash);
420 Если (StackData.Count++ == 0)
422   Вызывает FPlatformMemory::Memcpy(StackData.Backtrace, Backtrace, sizeof(StackData.Backtrace))
424 Обновляет StackData.Cycles операцией += с Cycles
```

<a id="sym-1316972"></a>

## AsyncCompilationHelpers::DumpStallStacks

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 427 · function

```
void AsyncCompilationHelpers::DumpStallStacks()
```

AST · строки 427–465

```
429 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AsyncCompilationHelpers::DumpStallStacks)
431 Объявляет — FRWScopeLock Scope(BackTracesLock, SLT_Write);
432 Объявляет — TArray<FStackData*> Stacks;
433 Перебор — for (TPair<uint64, FStackData>& Pair : BackTraces)
435   Вызывает Stacks.Add(&Pair.Value)
438 Вызывает Algo::SortBy(Stacks, [](const FStackData* StackData) { return StackData->Cycles; })
440 Объявляет — const int32 HumanReadableStringSize = 4096;
441 Объявляет — ANSICHAR HumanReadableString[HumanReadableStringSize];
442 Объявляет — int64 TotalCount = 0;
444 Объявляет — uint64 TotalCycles = 0;
445 Перебор — for (FStackData* StackData : Stacks)
447   Записывает в HumanReadableString[0] значение '\0'
450   Цикл — for (int32 Index = 2; Index < FStackData::MaxDepth && StackData->Backtrace[Index]; ++Index)
452     Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(Index, StackData->Backtrace[Index], HumanReadableString, HumanReadableStringSize)
453     Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, LINE_TERMINATOR_ANSI)
456   Обновляет TotalCount операцией += с StackData->Count
457   Обновляет TotalCycles операцией += с StackData->Cycles
458   Вызывает UE_LOGF(LogAsyncCompilation, Display, "Async Compilation Stall Stack: (Count: %llu, Time: %ls)\n%ls", StackData->Count, *FPlatformTime::PrettyTime(FPlatformTime::ToSeconds64(StackData->Cycles)), ANSI_TO_TCHAR(HumanReadableString))
461 Если (TotalCount)
463   Вызывает UE_LOGF(LogAsyncCompilation, Display, "Async Compilation Stall Stack: (Total Count: %llu, Total Time: %ls)", TotalCount, *FPlatformTime::PrettyTime(FPlatformTime::ToSeconds64(TotalCycles)))
```

<a id="sym-1316973"></a>

## AsyncCompilationHelpers::DumpStallStacks::__anon51ddd0480a02

Source/Runtime/Engine/Private/AsyncCompilationHelpers.cpp, строка 438 · function

```
AsyncCompilationHelpers::DumpStallStacks::__anon51ddd0480a02(const FStackData* StackData)
```

Лямбда AST · строки 438–438

```
438 Захват лямбды — []
438 Возвращает StackData->Cycles
```

<a id="sym-1316974"></a>

## AAtmosphericFog::AAtmosphericFog

Source/Runtime/Engine/Private/Atmosphere/AtmosphericFog.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AAtmosphericFog::AAtmosphericFog(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–71

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в AtmosphericFogComponent значение CreateDefaultSubobject<UAtmosphericFogComponent>(TEXT("AtmosphericFogComponent0"))
23 Записывает в RootComponent значение AtmosphericFogComponent
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("ArrowComponent0"))
28   Если (!IsRunningCommandlet())
31     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> FogTextureObject; FName ID_Fog; FText NAME_Fog; FConstructorStatics() : FogTextureObject(TEXT("/Engine/EditorResources/S_AtmosphericHeightFog")) , ID_Fog(TEXT("Fog")) , NAME_Fog(NSLOCTEXT("SpriteCategory", "Fog", "Fog")) { } }
43     Объявляет — static FConstructorStatics ConstructorStatics;
45     Если (GetSpriteComponent())
47       Записывает в GetSpriteComponent()->Sprite значение ConstructorStatics.FogTextureObject.Get()
48       Вызывает GetSpriteComponent()->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
49       Записывает в GetSpriteComponent()->SpriteInfo.Category значение ConstructorStatics.ID_Fog
50       Записывает в GetSpriteComponent()->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Fog
51       Вызывает GetSpriteComponent()->SetupAttachment(AtmosphericFogComponent)
54     Если (ArrowComponent)
56       Записывает в ArrowComponent->ArrowColor значение FColor(150, 200, 255)
58       Записывает в ArrowComponent->bTreatAsASprite значение true
59       Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_Fog
60       Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Fog
61       Вызывает ArrowComponent->SetupAttachment(AtmosphericFogComponent)
62       Записывает в ArrowComponent->bLightAttachment значение true
63       Записывает в ArrowComponent->bIsScreenSizeScaled значение true
69 Записывает в PrimaryActorTick.bCanEverTick значение true
70 Вызывает SetHidden(false)
```

<a id="sym-1316975"></a>

## AAtmosphericFog::AAtmosphericFog::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Atmosphere/AtmosphericFog.cpp, строка 36 · function

```
AAtmosphericFog::AAtmosphericFog::FConstructorStatics::FConstructorStatics()
```

AST · строки 36–41

```
37 Инициализирует — : FogTextureObject(TEXT("/Engine/EditorResources/S_AtmosphericHeightFog")) , ID_Fog(TEXT("Fog")) , NAME_Fog(NSLOCTEXT("SpriteCategory", "Fog", "Fog"))
40 Пустое тело функции.
```

<a id="sym-1316976"></a>

## UAtmosphericFogComponent::UAtmosphericFogComponent

Source/Runtime/Engine/Private/Atmosphere/AtmosphericFogComponent.cpp, строка 18 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UAtmosphericFogComponent::UAtmosphericFogComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–23

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bIsAtmosphericFog значение true
22 Вызывает SetPositionToMatchDeprecatedAtmosphericFog()
```

<a id="sym-1316977"></a>

## UAtmosphericFogComponent::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Atmosphere/AtmosphericFogComponent.cpp, строка 25 · function

```
bool UAtmosphericFogComponent::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-1316978"></a>

## UAtmosphericFogComponent::~UAtmosphericFogComponent

Source/Runtime/Engine/Private/Atmosphere/AtmosphericFogComponent.cpp, строка 30 · function

```
UAtmosphericFogComponent::~UAtmosphericFogComponent()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1316979"></a>

## UAtmosphericFogComponent::Serialize

Source/Runtime/Engine/Private/Atmosphere/AtmosphericFogComponent.cpp, строка 34 · function

```
void UAtmosphericFogComponent::Serialize(FArchive & Ar)
```

AST · строки 34–68

```
36 Вызывает Super::Serialize(Ar)
38 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
40 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::RemovedAtmosphericFog && Ar.IsLoading())
43   Объявляет — FByteBulkData TempTransmittanceData;
44   Объявляет — FByteBulkData TempIrradianceData;
45   Объявляет — FByteBulkData TempInscatterData;
47   Если (Ar.UEVer() >= VER_UE4_ATMOSPHERIC_FOG_CACHE_DATA)
49     Вызывает TempTransmittanceData.Serialize(Ar, this, INDEX_NONE, false)
50     Вызывает TempIrradianceData.Serialize(Ar, this, INDEX_NONE, false)
53   Вызывает TempInscatterData.Serialize(Ar, this, INDEX_NONE, false)
55   Объявляет — int32 CounterVal = 0;
56   Операция — Ar << CounterVal
58   Вызывает SetPositionToMatchDeprecatedAtmosphericFog()
66   Вызывает SetDummyStaticLightingGUIDs()
```

<a id="sym-1316980"></a>

## FBaseAttenuationSettings::FBaseAttenuationSettings

Source/Runtime/Engine/Private/Attenuation.cpp, строка 17 · function

```
FBaseAttenuationSettings::FBaseAttenuationSettings()
```

AST · строки 17–28

```
18 Инициализирует — : DistanceAlgorithm(EAttenuationDistanceModel::Linear) , AttenuationShape(EAttenuationShape::Sphere) , FalloffMode(ENaturalSoundFalloffMode::Continues) , dBAttenuationAtMax(MinAttenuationValueDb) , AttenuationShapeExtents(400.f, 0.f, 0.f) , ConeOffset(0.f) , FalloffDistance(3600.f) , ConeSphereRadius(0.f) , ConeSphereFalloffDistance(0.f)
27 Пустое тело функции.
```

<a id="sym-1316981"></a>

## FBaseAttenuationSettings::~FBaseAttenuationSettings

Source/Runtime/Engine/Private/Attenuation.cpp, строка 30 · prototype

```
FBaseAttenuationSettings::~FBaseAttenuationSettings()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1316982"></a>

## FBaseAttenuationSettings::GetMaxDimension

Source/Runtime/Engine/Private/Attenuation.cpp, строка 32 · function

```
float FBaseAttenuationSettings::GetMaxDimension() const
```

AST · строки 32–59

```
34 Объявляет — float MaxDimension = GetMaxFalloffDistance();
36 Выбор ветви — switch (AttenuationShape)
38   Ветка EAttenuationShape::Sphere
39   Ветка EAttenuationShape::Cone
41     Обновляет MaxDimension операцией += с AttenuationShapeExtents.X
42     Выходит из ближайшего цикла или switch — break;
44   Ветка EAttenuationShape::Box
46     Обновляет MaxDimension операцией += с FMath::Max3(AttenuationShapeExtents.X, AttenuationShapeExtents.Y, AttenuationShapeExtents.Z)
47     Выходит из ближайшего цикла или switch — break;
49   Ветка EAttenuationShape::Capsule
51     Обновляет MaxDimension операцией += с FMath::Max(AttenuationShapeExtents.X, AttenuationShapeExtents.Y)
52     Выходит из ближайшего цикла или switch — break;
54   Ветка default
55     Вызывает check(false)
58 Возвращает FMath::Clamp(MaxDimension, 0.0f, static_cast<float>(FAudioDevice::GetMaxWorldDistance()))
```

<a id="sym-1316983"></a>

## FBaseAttenuationSettings::GetMaxFalloffDistance

Source/Runtime/Engine/Private/Attenuation.cpp, строка 61 · function

```
float FBaseAttenuationSettings::GetMaxFalloffDistance() const
```

AST · строки 61–136

```
63 Объявляет — static const float WorldMax = static_cast<float>(FAudioDevice::GetMaxWorldDistance());
64 Если (FalloffDistance > WorldMax)
66   Возвращает WorldMax
69 Объявляет — float MaxFalloffDistance = FalloffDistance;
70 Выбор ветви — switch (DistanceAlgorithm)
72   Ветка EAttenuationDistanceModel::Custom
74     Объявляет — const FRichCurve* Curve = CustomAttenuationCurve.GetRichCurveConst();
75     Вызывает check(Curve)
77     Объявляет — float LastTime = 0.0f;
78     Объявляет — const FRichCurveKey* LastKey = nullptr;
79     Перебор — for (const FRichCurveKey& Key : Curve->Keys)
81       Если (Key.Time > LastTime)
83         Записывает в LastTime значение Key.Time
84         Записывает в LastKey значение &Key
88     Объявляет — const float MaxValue = LastKey ? FMath::Max(LastKey->Value, 0.0f) : 0.0f;
91     Если (FMath::IsNearlyZero(MaxValue, MinAttenuationValue))
93       Обновляет MaxFalloffDistance операцией *= с LastTime
96     Иначе
98       Записывает в MaxFalloffDistance значение WorldMax
101     Выходит из ближайшего цикла или switch — break;
103   Ветка EAttenuationDistanceModel::NaturalSound
105     Выбор ветви — switch (FalloffMode)
107       Ветка ENaturalSoundFalloffMode::Hold
109         Записывает в MaxFalloffDistance значение WorldMax
111         Выходит из ближайшего цикла или switch — break;
113       Ветка ENaturalSoundFalloffMode::Continues
115         Записывает в MaxFalloffDistance значение FalloffDistance * MinAttenuationValueDb / FMath::Min(dBAttenuationAtMax, -UE_KINDA_SMALL_NUMBER)
117         Выходит из ближайшего цикла или switch — break;
119       Ветка ENaturalSoundFalloffMode::Silent
120       Ветка default
121         Выходит из ближайшего цикла или switch — break;
124     Выходит из ближайшего цикла или switch — break;
127   Ветка EAttenuationDistanceModel::Inverse
128   Ветка EAttenuationDistanceModel::Linear
129   Ветка EAttenuationDistanceModel::Logarithmic
130   Ветка EAttenuationDistanceModel::LogReverse
131   Ветка default
132     Выходит из ближайшего цикла или switch — break;
135 Возвращает MaxFalloffDistance
```

<a id="sym-1316984"></a>

## FBaseAttenuationSettings::Evaluate

Source/Runtime/Engine/Private/Attenuation.cpp, строка 138 · function

```
float FBaseAttenuationSettings::Evaluate(const FTransform & Origin,const FVector Location,const float DistanceScale) const
```

AST · строки 138–168

```
140 Объявляет — float AttenuationMultiplier = 1.f;
142 Выбор ветви — switch (AttenuationShape)
144   Ветка EAttenuationShape::Sphere
146     Объявляет — const float Distance = FMath::Max<float>(FVector::Dist( Origin.GetTranslation(), Location ) - AttenuationShapeExtents.X, 0.f);
147     Записывает в AttenuationMultiplier значение AttenuationEval(Distance, FalloffDistance, DistanceScale)
148     Выходит из ближайшего цикла или switch — break;
151   Ветка EAttenuationShape::Box
152     Записывает в AttenuationMultiplier значение AttenuationEvalBox(Origin, Location, DistanceScale)
153     Выходит из ближайшего цикла или switch — break;
155   Ветка EAttenuationShape::Capsule
156     Записывает в AttenuationMultiplier значение AttenuationEvalCapsule(Origin, Location, DistanceScale)
157     Выходит из ближайшего цикла или switch — break;
159   Ветка EAttenuationShape::Cone
160     Записывает в AttenuationMultiplier значение AttenuationEvalCone(Origin, Location, DistanceScale)
161     Выходит из ближайшего цикла или switch — break;
163   Ветка default
164     Вызывает check(false)
167 Возвращает AttenuationMultiplier
```

<a id="sym-1316985"></a>

## FBaseAttenuationSettings::AttenuationEval

Source/Runtime/Engine/Private/Attenuation.cpp, строка 170 · function

```
float FBaseAttenuationSettings::AttenuationEval(const float Distance,const float Falloff,const float DistanceScale) const
```

AST с фрагментами · строки 170–258

```
178 Объявляет — const float FalloffCopy = FMath::Max(Falloff, 1.0f);
179 Объявляет — float DistanceCopy = Distance * DistanceScale;
181 Объявляет — float Result = 0.0f;
182 Выбор ветви — switch (DistanceAlgorithm)
184   Ветка EAttenuationDistanceModel::Linear
186     Записывает в Result значение (1.0f - (DistanceCopy / FalloffCopy))
187     Выходит из ближайшего цикла или switch — break;
189   Ветка EAttenuationDistanceModel::Logarithmic
191     Записывает в DistanceCopy значение FMath::Max(DistanceCopy, UE_KINDA_SMALL_NUMBER)
192     Записывает в Result значение 0.5f * -FMath::Loge(DistanceCopy / FalloffCopy)
194     Выходит из ближайшего цикла или switch — break;
196   Ветка EAttenuationDistanceModel::Inverse
198     Записывает в DistanceCopy значение FMath::Max(DistanceCopy, UE_KINDA_SMALL_NUMBER)
199     Записывает в Result значение 0.02f / (DistanceCopy / FalloffCopy)
201     Выходит из ближайшего цикла или switch — break;
203   Ветка EAttenuationDistanceModel::LogReverse
205     Если (DistanceCopy > FalloffCopy)
207       Записывает в Result значение 0.0f
209     Иначе
211       Объявляет — const float Argument = FMath::Max(1.0f - (DistanceCopy / FalloffCopy), UE_KINDA_SMALL_NUMBER);
212       Записывает в Result значение 1.0f + 0.5f * FMath::Loge(Argument)
215     Выходит из ближайшего цикла или switch — break;
217   Ветка EAttenuationDistanceModel::NaturalSound
219     Вызывает check(dBAttenuationAtMax <= 0.0f)
220     Объявляет — float Alpha = DistanceCopy / FalloffCopy;
221     Если (FalloffMode == ENaturalSoundFalloffMode::Hold)
223       Записывает в Alpha значение FMath::Clamp(Alpha, 0.0f, 1.0f)
224       Записывает в Result значение Audio::ConvertToLinear(Alpha * dBAttenuationAtMax)
226     Иначе
226       Если (FalloffMode == ENaturalSoundFalloffMode::Silent)
228         Записывает в Alpha значение FMath::Clamp(Alpha, 0.0f, 1.0f)
229         Если (Alpha < 1.0f)
231           Записывает в Result значение Audio::ConvertToLinear(Alpha * dBAttenuationAtMax)
233         Иначе
235           Записывает в Result значение 0.0f
238       Иначе
240         Записывает в Result значение Audio::ConvertToLinear(Alpha * dBAttenuationAtMax)
242     Выходит из ближайшего цикла или switch — break;
245   Ветка EAttenuationDistanceModel::Custom
247     Записывает в Result значение CustomAttenuationCurve.GetRichCurveConst()->Eval(DistanceCopy / FalloffCopy)
248     Выходит из ближайшего цикла или switch — break;
250   Ветка default
251     Вызывает checkf(false, TEXT("Unknown attenuation distance algorithm!"))
257 Возвращает FMath::Clamp(Result, 0.0f, 1.0f)
```

<a id="sym-1316986"></a>

## FBaseAttenuationSettings::AttenuationEvalBox

Source/Runtime/Engine/Private/Attenuation.cpp, строка 260 · function

```
float FBaseAttenuationSettings::AttenuationEvalBox(const FTransform & Origin,const FVector Location,const float DistanceScale) const
```

AST · строки 260–269

```
262 Объявляет — const float DistanceSq = ComputeSquaredDistanceFromBoxToPoint(-AttenuationShapeExtents, AttenuationShapeExtents, Origin.InverseTransformPositionNoScale(Location));
263 Если (FMath::IsNearlyZero(DistanceSq) || DistanceSq < FalloffDistance * FalloffDistance)
265   Возвращает AttenuationEval(FMath::Sqrt(DistanceSq), FalloffDistance, DistanceScale)
268 Возвращает 0.f
```

<a id="sym-1316987"></a>

## FBaseAttenuationSettings::AttenuationEvalCapsule

Source/Runtime/Engine/Private/Attenuation.cpp, строка 271 · function

```
float FBaseAttenuationSettings::AttenuationEvalCapsule(const FTransform & Origin,const FVector Location,const float DistanceScale) const
```

AST · строки 271–292

```
273 Объявляет — float Distance = 0.f;
274 Объявляет — const float CapsuleHalfHeight = AttenuationShapeExtents.X;
275 Объявляет — const float CapsuleRadius = AttenuationShapeExtents.Y;
278 Если (CapsuleHalfHeight <= CapsuleRadius )
280   Записывает в Distance значение FMath::Max<FVector::FReal>(FVector::Dist( Origin.GetTranslation(), Location ) - CapsuleRadius, 0.f)
282 Иначе
284   Объявляет — const FVector PointOffset = (CapsuleHalfHeight - CapsuleRadius) * Origin.GetUnitAxis( EAxis::Z );
285   Объявляет — const FVector StartPoint = Origin.GetTranslation() + PointOffset;
286   Объявляет — const FVector EndPoint = Origin.GetTranslation() - PointOffset;
288   Записывает в Distance значение FMath::PointDistToSegment(Location, StartPoint, EndPoint) - CapsuleRadius
291 Возвращает AttenuationEval(Distance, FalloffDistance, DistanceScale)
```

<a id="sym-1316988"></a>

## FBaseAttenuationSettings::AttenuationEvalCone

Source/Runtime/Engine/Private/Attenuation.cpp, строка 294 · function

```
float FBaseAttenuationSettings::AttenuationEvalCone(const FTransform & Origin,const FVector Location,const float DistanceScale) const
```

AST · строки 294–330

```
296 Объявляет — const FVector Forward = Origin.GetUnitAxis( EAxis::X );
298 Объявляет — float AttenuationMultiplier = 1.f;
299 Объявляет — float SphereAttenuationMultiplier = 0.f;
301 Объявляет — const FVector ConeOrigin = Origin.GetTranslation() - (Forward * ConeOffset);
304 Если (!FMath::IsNearlyZero(ConeSphereRadius))
306   Объявляет — const float SphereDistance = FMath::Max<float>(FVector::Dist(ConeOrigin, Location) - ConeSphereRadius, 0.f);
307   Записывает в SphereAttenuationMultiplier значение AttenuationEval(SphereDistance, ConeSphereFalloffDistance, DistanceScale)
311 Если (ConeSphereRadius >= AttenuationShapeExtents.X)
313   Записывает в AttenuationMultiplier значение SphereAttenuationMultiplier
315 Иначе
317   Объявляет — const float Distance = FMath::Max(FVector::Dist(ConeOrigin, Location) - AttenuationShapeExtents.X, 0.f);
318   Обновляет AttenuationMultiplier операцией *= с AttenuationEval(Distance, FalloffDistance, DistanceScale)
320   Если (AttenuationMultiplier > 0.f)
322     Объявляет — const float theta = FMath::RadiansToDegrees(FMath::Abs(FMath::Acos(FVector::DotProduct(Forward, (Location - ConeOrigin).GetSafeNormal()))));
323     Обновляет AttenuationMultiplier операцией *= с AttenuationEval(theta - AttenuationShapeExtents.Y, AttenuationShapeExtents.Z, 1.0f)
326   Записывает в AttenuationMultiplier значение FMath::Max(AttenuationMultiplier, SphereAttenuationMultiplier)
329 Возвращает AttenuationMultiplier
```

<a id="sym-1316989"></a>

## FBaseAttenuationSettings::CollectAttenuationShapesForVisualization

Source/Runtime/Engine/Private/Attenuation.cpp, строка 332 · function

```
void FBaseAttenuationSettings::CollectAttenuationShapesForVisualization(TMultiMap<EAttenuationShape::Type,AttenuationShapeDetails> & ShapeDetailsMap) const
```

AST · строки 332–342

```
334 Объявляет — AttenuationShapeDetails ShapeDetails;
335 Записывает в ShapeDetails.Extents значение AttenuationShapeExtents
336 Записывает в ShapeDetails.Falloff значение FalloffDistance
337 Записывает в ShapeDetails.ConeOffset значение ConeOffset
338 Записывает в ShapeDetails.ConeSphereRadius значение ConeSphereRadius
339 Записывает в ShapeDetails.ConeSphereFalloff значение ConeSphereFalloffDistance
341 Вызывает ShapeDetailsMap.Add(AttenuationShape, MoveTemp(ShapeDetails))
```

<a id="sym-1316990"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Audio.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogAudio)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1316991"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Audio.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioDebug)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1316992"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_AudioMemorySize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1316993"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 37 · prototype

```
DEFINE_STAT(STAT_ActiveSounds)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1316994"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 38 · prototype

```
DEFINE_STAT(STAT_AudioSources)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1316995"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 39 · prototype

```
DEFINE_STAT(STAT_AudioVirtualLoops)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1316996"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 40 · prototype

```
DEFINE_STAT(STAT_WaveInstances)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1316997"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_WavesDroppedDueToPriority)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1316998"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_AudioMaxChannels)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1316999"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 43 · prototype

```
DEFINE_STAT(STAT_AudioMaxStoppingSources)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317000"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_AudibleWavesDroppedDueToPriority)
```

[Одноимённые определения макроса](macros.md#macro-451)

