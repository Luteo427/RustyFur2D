# Записи 68001–69000

[По модулям](README.md) · [Предыдущий том](symbols-0068.md) · [Следующий том](symbols-0070.md)

<a id="sym-68001"></a>

## FIKRetargetProcessor::GetFirstChainForBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 1830 · function

```
FName FIKRetargetProcessor::GetFirstChainForBone(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1830–1835

```
1832 Объявляет — const int32 BoneIndex = GetBoneIndexFromName(BoneName, SourceOrTarget);
1833 Объявляет — const TSet<FName> ChainsThatContainBone = AllBoneChains.GetChainsThatContainBone(BoneIndex, SourceOrTarget);
1834 Возвращает !ChainsThatContainBone.IsEmpty() ? *ChainsThatContainBone.begin() : NAME_None
```

<a id="sym-68002"></a>

## FIKRetargetProcessor::GetAllChainNamesForBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 1837 · function

```
TSet<FName> FIKRetargetProcessor::GetAllChainNamesForBone(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1837–1843

```
1841 Объявляет — const int32 BoneIndex = GetBoneIndexFromName(BoneName, SourceOrTarget);
1842 Возвращает AllBoneChains.GetChainsThatContainBone(BoneIndex, SourceOrTarget)
```

<a id="sym-68003"></a>

## FIKRetargetProcessor::GetFirstChainMappingForBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 1845 · function

```
bool FIKRetargetProcessor::GetFirstChainMappingForBone(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget,FName & OutChainContainingBone,FName & OutMappedChain) const
```

AST · строки 1845–1898

```
1851 Если (!ensure(bIsInitialized))
1853   Возвращает false
1856 Записывает в OutChainContainingBone значение NAME_None
1857 Записывает в OutMappedChain значение NAME_None
1860 Объявляет — const int32 BoneIndex = GetBoneIndexFromName(BoneName, SourceOrTarget);
1861 Если (BoneIndex == INDEX_NONE)
1863   Возвращает false
1867 Объявляет — const ERetargetSourceOrTarget OtherSide = (SourceOrTarget == ERetargetSourceOrTarget::Source) ? ERetargetSourceOrTarget::Target : ERetargetSourceOrTarget::Source;
1872 Объявляет — const TSet<FName> ChainsThatContainBone = AllBoneChains.GetChainsThatContainBone(BoneIndex, SourceOrTarget);
1873 Перебор — for (const FName ChainContainingBone : ChainsThatContainBone)
1875   Объявляет — const FName MappedChain = GetFirstChainMappedToChain(ChainContainingBone, SourceOrTarget);
1876   Если (MappedChain == NAME_None)
1878     Переходит к следующей итерации — continue;
1887   Если (AllBoneChains.GetResolvedBoneChainByName(MappedChain, OtherSide) == nullptr)
1889     Переходит к следующей итерации — continue;
1892   Записывает в OutChainContainingBone значение ChainContainingBone
1893   Записывает в OutMappedChain значение MappedChain
1894   Возвращает true
1897 Возвращает false
```

<a id="sym-68004"></a>

## FIKRetargetProcessor::GetGlobalRetargetPoseAtParam

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 1900 · function

```
FTransform FIKRetargetProcessor::GetGlobalRetargetPoseAtParam(const FName InChainName,const float Param,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1900–1921

```
1905 Если (const FResolvedBoneChain* Chain = GetBoneChains().GetResolvedBoneChainByName(InChainName, SourceOrTarget))
1907   Возвращает Chain->GetTransformAtChainParam(Chain->RefPoseGlobalTransforms, Param)
1916 Вызывает UE_LOGF(LogIKRig, Warning, "GetGlobalRetargetPoseAtParam: chain '%ls' is not resolved for %ls skeleton. Returning identity.", *InChainName.ToString(), SourceOrTarget == ERetargetSourceOrTarget::Source ? TEXT("Source") : TEXT("Target"))
1920 Возвращает FTransform::Identity
```

<a id="sym-68005"></a>

## FIKRetargetProcessor::GetRetargetPoseBoneTransform

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 1923 · function

```
FTransform FIKRetargetProcessor::GetRetargetPoseBoneTransform(const FName InBoneName,const ERetargetSourceOrTarget SourceOrTarget,ERetargetBoneSpace BoneSpace) const
```

AST · строки 1923–1938

```
1928 Объявляет — const int32 BoneIndex = GetBoneIndexFromName(InBoneName, SourceOrTarget);
1929 Если (!ensure(BoneIndex != INDEX_NONE))
1931   Возвращает FTransform::Identity
1934 Объявляет — const FRetargetSkeleton& Skeleton = GetSkeleton(SourceOrTarget);
1935 Объявляет — const bool bGlobal = BoneSpace == ERetargetBoneSpace::Global;
1936 Объявляет — const TArray<FTransform>& Pose = bGlobal ? Skeleton.RetargetPoses.GetGlobalRetargetPose() : Skeleton.RetargetPoses.GetLocalRetargetPose();
1937 Возвращает Pose[BoneIndex]
```

<a id="sym-68006"></a>

## FIKRetargetProcessor::GetParamOfBoneInChain

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 1940 · function

```
float FIKRetargetProcessor::GetParamOfBoneInChain(const FName InBoneName,const ERetargetSourceOrTarget SourceOrTarget,const FName InChainName) const
```

AST · строки 1940–1966

```
1945 Объявляет — FName ChainName = InChainName;
1946 Если (ChainName == NAME_None)
1948   Записывает в ChainName значение GetFirstChainForBone(InBoneName, SourceOrTarget)
1951 Объявляет — const FResolvedBoneChain* Chain = GetBoneChains().GetResolvedBoneChainByName(ChainName, SourceOrTarget);
1952 Если (!Chain)
1954   Возвращает INDEX_NONE
1957 Объявляет — const int32 BoneIndexInSkeleton = GetBoneIndexFromName(InBoneName, SourceOrTarget);
1958 Объявляет — const int32 BoneIndexInChain = Chain->BoneIndices.Find(BoneIndexInSkeleton);
1959 Если (Chain->Params.IsValidIndex(BoneIndexInChain))
1961   Возвращает Chain->Params[BoneIndexInChain]
1964 Вызывает ensureMsgf(false, TEXT("Should never fail to find a chain index if bone exists in chain."))
1965 Возвращает INDEX_NONE
```

<a id="sym-68007"></a>

## FIKRetargetProcessor::GetClosestBoneToParam

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 1968 · function

```
FName FIKRetargetProcessor::GetClosestBoneToParam(const FName InChainName,const float InParam,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1968–1998

```
1973 Объявляет — const FResolvedBoneChain* Chain = GetBoneChains().GetResolvedBoneChainByName(InChainName, SourceOrTarget);
1974 Если (!ensure(Chain != nullptr))
1976   Возвращает NAME_None
1979 Объявляет — const FRetargetSkeleton& Skeleton = GetSkeleton(SourceOrTarget);
1980 Если (Chain->BoneIndices.Num() == 1 || InParam < 0.0f)
1982   Возвращает Skeleton.BoneNames[Chain->BoneIndices[0]]
1985 Объявляет — float ClosestDistance = TNumericLimits<float>::Max();
1986 Объявляет — int32 ChainIndexOfClosestBone = 0;
1987 Цикл — for (int32 ChainIndex = 0; ChainIndex < Chain->Params.Num(); ++ChainIndex)
1989   Объявляет — const float DistanceToParam = FMath::Abs(Chain->Params[ChainIndex] - InParam);
1990   Если (DistanceToParam <= ClosestDistance)
1992     Записывает в ChainIndexOfClosestBone значение ChainIndex
1993     Записывает в ClosestDistance значение DistanceToParam
1997 Возвращает Skeleton.BoneNames[Chain->BoneIndices[ChainIndexOfClosestBone]]
```

<a id="sym-68008"></a>

## FIKRetargetProcessor::GetFirstChainMappedToChain

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2000 · function

```
FName FIKRetargetProcessor::GetFirstChainMappedToChain(const FName InChainName,const ERetargetSourceOrTarget InSourceOrTarget) const
```

AST · строки 2000–2025

```
2004 Если (!ensure(bIsInitialized))
2006   Возвращает NAME_None
2009 Перебор — for (const FInstancedStruct& OpStruct : OpStack)
2011   Объявляет — FIKRetargetOpBase* Op = const_cast<FIKRetargetOpBase*>(OpStruct.GetPtr<FIKRetargetOpBase>());
2012   Объявляет — const FRetargetChainMapping* ChainMapping = Op->GetChainMapping();
2013   Если (!ChainMapping)
2015     Переходит к следующей итерации — continue;
2017   Объявляет — const FName MappedChain = ChainMapping->GetChainMappedTo(InChainName, InSourceOrTarget);
2018   Если (MappedChain != NAME_None)
2020     Возвращает MappedChain
2024 Возвращает NAME_None
```

<a id="sym-68009"></a>

## FIKRetargetProcessor::DebugDrawAllOps

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2027 · function

```
void FIKRetargetProcessor::DebugDrawAllOps(FPrimitiveDrawInterface * InPDI,const FIKRetargetDebugDrawState & EditorState) const
```

AST · строки 2027–2068

```
2031 Объявляет — const UIKRetargeter* RetargetAsset = GetRetargetAsset();
2032 Если (!ensure(RetargetAsset))
2034   Завершает вызов без значения
2038 Объявляет — const double TargetScale = RetargetAsset->TargetMeshScale;
2039 Объявляет — const FTransform TargetTransform = FTransform(FQuat::Identity, RetargetAsset->TargetMeshOffset, FVector(TargetScale));
2047 Объявляет — const FTransform SourceTransform = FTransform(FQuat::Identity, RetargetAsset->SourceMeshOffset, FVector::OneVector);
2050 Перебор — for (const FOpEntry& OpEntry : OpEntries)
2052   Объявляет — const FIKRetargetOpBase* Op = OpEntry.Op;
2055   Если (!Op->IsEnabled() || !Op->IsInitialized() || !Op->GetSettingsConst()->bDebugDraw)
2057     Переходит к следующей итерации — continue;
2061   Если (OpEntry.Parent != nullptr && !OpEntry.Parent->Op->IsEnabled())
2063     Переходит к следующей итерации — continue;
2066   Вызывает Op->DebugDraw(InPDI, SourceTransform, TargetTransform, TargetScale, EditorState)
```

<a id="sym-68010"></a>

## FIKRetargetProcessor::UpdateOpsFromAnimSequence

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2070 · function

```
void FIKRetargetProcessor::UpdateOpsFromAnimSequence(UAnimSequence * Sequence,float FrameTime)
```

AST · строки 2070–2077

```
2072 Перебор — for (FInstancedStruct& OpStruct : OpStack)
2074   Объявляет — FIKRetargetOpBase& Op = OpStruct.GetMutable<FIKRetargetOpBase>();
2075   Вызывает Op.UpdateFromAnimSequence(Sequence, FrameTime)
```

<a id="sym-68011"></a>

## FIKRetargetProcessor::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2081 · function

```
const FRetargetSkeleton & FIKRetargetProcessor::GetSkeleton(ERetargetSourceOrTarget SourceOrTarget) const
```

Границы Ctags · строки 2081–2084

```
2083 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? SourceSkeleton : TargetSkeleton
```

<a id="sym-68012"></a>

## FIKRetargetProcessor::GetTargetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2086 · function

```
FTargetSkeleton & FIKRetargetProcessor::GetTargetSkeleton()
```

Границы Ctags · строки 2086–2089

```
2088 Возвращает TargetSkeleton
```

<a id="sym-68013"></a>

## FIKRetargetProcessor::GetTargetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2091 · function

```
const FTargetSkeleton & FIKRetargetProcessor::GetTargetSkeleton() const
```

Границы Ctags · строки 2091–2094

```
2093 Возвращает TargetSkeleton
```

<a id="sym-68014"></a>

## FIKRetargetProcessor::IsInitialized

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2096 · function

```
bool FIKRetargetProcessor::IsInitialized() const
```

AST · строки 2096–2099

```
2098 Возвращает bIsInitialized
```

<a id="sym-68015"></a>

## FIKRetargetProcessor::SetNeedsInitialized

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2101 · function

```
void FIKRetargetProcessor::SetNeedsInitialized()
```

AST · строки 2101–2109

```
2103 Записывает в bIsInitialized значение false
2105 Если (RetargeterAsset)
2107   Вызывает RetargeterAsset->IncrementVersion()
```

<a id="sym-68016"></a>

## FIKRetargetProcessor::UpdateSettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2111 · function

```
void FIKRetargetProcessor::UpdateSettingsAtRuntime(const FRetargetProfile * InProfile,const TArrayView<const FName> InOverrideSetsToApply,FInstancedPropertyBag * InVariables,TMap<FName,float> * InBoundCurveValues)
```

AST · строки 2111–2166

```
2118 Если (InProfile)
2120   Перебор — for (FInstancedStruct& OpStruct : OpStack)
2122     Вызывает InProfile->ApplyOpProfilesToOpStruct(OpStruct, ECopyOpSettingsContext::Runtime)
2127 Вызывает OverrideManager.ApplyPropertyOverridesToOps(*this, InOverrideSetsToApply, InVariables, InBoundCurveValues)
2130 Если (InProfile)
2132   Записывает в bIKForcedOff значение InProfile->bForceAllIKOff
2137 Объявляет — FName SourcePoseToApply = NAME_None;
2138 Объявляет — FName TargetPoseToApply = NAME_None;
2141 Если (InProfile)
2143   Записывает в SourcePoseToApply значение InProfile->SourceRetargetPoseName
2144   Записывает в TargetPoseToApply значение InProfile->TargetRetargetPoseName
2148 Если (const FIKRetargetPoseOp* RetargetPoseOp = GetFirstRetargetOpOfType<FIKRetargetPoseOp>())
2150   Объявляет — const FIKRetargetPoseOpSettings* Settings = reinterpret_cast<const FIKRetargetPoseOpSettings*>(RetargetPoseOp->GetSettingsConst());
2151   Если (Settings->bOverrideSourcePose && !Settings->SourcePoseToUse.IsNone())
2153     Записывает в SourcePoseToApply значение Settings->SourcePoseToUse
2155   Если (Settings->bOverrideTargetPose && !Settings->TargetPoseToUse.IsNone())
2157     Записывает в TargetPoseToApply значение Settings->TargetPoseToUse
2163 Вызывает UpdateRetargetPoseAtRuntime(SourcePoseToApply, ERetargetSourceOrTarget::Source)
2164 Вызывает UpdateRetargetPoseAtRuntime(TargetPoseToApply, ERetargetSourceOrTarget::Target)
```

<a id="sym-68017"></a>

## FIKRetargetProcessor::UpdateRetargetPoseAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2168 · function

```
void FIKRetargetProcessor::UpdateRetargetPoseAtRuntime(const FName RetargetPoseToUseName,ERetargetSourceOrTarget SourceOrTarget)
```

AST · строки 2168–2228

```
2172 Объявляет — auto LoadRetargetPoseFromAsset = [this, RetargetPoseToUseName, SourceOrTarget](const FIKRetargetPose* PoseToLoad) { // load the pose and resolve it onto the current skeleton const FName PelvisBoneName = GetPelvisBone(SourceOrTarget, ERetargetOpsToSearch::ProcessorOps); const bool bIsSource = SourceOrTarget == ERetargetSourceOrTarget::Source; const FRetargetPoseScaleWithPivot PoseScale = GetPoseScale(SourceOrTarget); FRetargetSkeleton& RetargetSkeleton = bIsSource ? SourceSkeleton : TargetSkeleton; FResolvedRetargetPose& ResolvedPose = RetargetSkeleton.RetargetPoses.AddOrUpdateRetargetPose( RetargetSkeleton, RetargetPoseToUseName, PoseToLoad, PelvisBoneName, PoseScale); // set this as the current pose to use RetargetSkeleton.RetargetPoses.CurrentRetargetPoseName = RetargetPoseToUseName; // re-load the updated pose into the bone chains AllBoneChains.UpdatePoseFromSkeleton(RetargetSkeleton, SourceOrTarget); // re-initialize the op stack (ops sometimes cache retarget poses) InitializeRetargetOps(); return &ResolvedPose; };
2199 Объявляет — const FIKRetargetPose* UnresolvedPoseFromAsset = RetargeterAsset->GetRetargetPoseByName(SourceOrTarget, RetargetPoseToUseName);
2200 Если (!UnresolvedPoseFromAsset)
2202   Завершает вызов без значения
2206 Объявляет — const bool bIsSource = SourceOrTarget == ERetargetSourceOrTarget::Source;
2207 Объявляет — FRetargetSkeleton& RetargetSkeleton = bIsSource ? SourceSkeleton : TargetSkeleton;
2208 Объявляет — const FResolvedRetargetPose* ResolvedPoseToUse = RetargetSkeleton.RetargetPoses.FindRetargetPoseByName(RetargetPoseToUseName);
2209 Если (!ResolvedPoseToUse)
2212   Записывает в ResolvedPoseToUse значение LoadRetargetPoseFromAsset(UnresolvedPoseFromAsset)
2216 Объявляет — const FName CurrentRetargetPoseName = RetargetSkeleton.RetargetPoses.CurrentRetargetPoseName;
2217 Объявляет — const FResolvedRetargetPose& CurrentResolvedPose = RetargetSkeleton.RetargetPoses.FindOrAddRetargetPose(CurrentRetargetPoseName);
2218 Объявляет — const bool bSameRetargetPose = CurrentResolvedPose.Name == ResolvedPoseToUse->Name;
2219 Объявляет — const bool bSameVersion = CurrentResolvedPose.Version == UnresolvedPoseFromAsset->GetVersion();
2220 Объявляет — const bool bSameGlobalScale = GetPoseScale(SourceOrTarget) == CurrentResolvedPose.PoseScale;
2221 Если (bSameRetargetPose && bSameVersion && bSameGlobalScale)
2223   Завершает вызов без значения
2227 Вызывает LoadRetargetPoseFromAsset(UnresolvedPoseFromAsset)
```

<a id="sym-68018"></a>

## FIKRetargetProcessor::UpdateRetargetPoseAtRuntime::__anon93e94ce00802

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2173 · function

```
FIKRetargetProcessor::UpdateRetargetPoseAtRuntime::__anon93e94ce00802(const FIKRetargetPose* PoseToLoad)
```

Лямбда AST · строки 2173–2196

```
2172 Захват лямбды — [this, RetargetPoseToUseName, SourceOrTarget]
2175 Объявляет — const FName PelvisBoneName = GetPelvisBone(SourceOrTarget, ERetargetOpsToSearch::ProcessorOps);
2176 Объявляет — const bool bIsSource = SourceOrTarget == ERetargetSourceOrTarget::Source;
2177 Объявляет — const FRetargetPoseScaleWithPivot PoseScale = GetPoseScale(SourceOrTarget);
2178 Объявляет — FRetargetSkeleton& RetargetSkeleton = bIsSource ? SourceSkeleton : TargetSkeleton;
2179 Объявляет — FResolvedRetargetPose& ResolvedPose = RetargetSkeleton.RetargetPoses.AddOrUpdateRetargetPose( RetargetSkeleton, RetargetPoseToUseName, PoseToLoad, PelvisBoneName, PoseScale);
2187 Записывает в RetargetSkeleton.RetargetPoses.CurrentRetargetPoseName значение RetargetPoseToUseName
2190 Вызывает AllBoneChains.UpdatePoseFromSkeleton(RetargetSkeleton, SourceOrTarget)
2193 Вызывает InitializeRetargetOps()
2195 Возвращает &ResolvedPose
```

<a id="sym-68019"></a>

## FIKRetargetProcessor::GetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2230 · function

```
FName FIKRetargetProcessor::GetPelvisBone(ERetargetSourceOrTarget SourceOrTarget,ERetargetOpsToSearch InOpsToSearch) const
```

AST · строки 2230–2257

```
2233 Объявляет — const FIKRetargetPelvisMotionOp* PelvisMotionOp = GetFirstRetargetOpOfType<FIKRetargetPelvisMotionOp>(InOpsToSearch);
2234 Если (PelvisMotionOp)
2236   Объявляет — FName PelvisNameFromOp = PelvisMotionOp->GetPelvisBoneName(SourceOrTarget);
2237   Если (PelvisNameFromOp != NAME_None)
2239     Возвращает PelvisNameFromOp
2243 Объявляет — const UIKRetargeter* Asset = GetRetargetAsset();
2244 Если (!Asset)
2246   Возвращает NAME_None
2250 Объявляет — const UIKRigDefinition* IKRigAsset = Asset->GetIKRig(SourceOrTarget);
2251 Если (!IKRigAsset)
2253   Возвращает NAME_None
2256 Возвращает IKRigAsset->GetPelvis()
```

<a id="sym-68020"></a>

## FIKRetargetProcessor::ApplySourceScaleToPose

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2259 · function

```
void FIKRetargetProcessor::ApplySourceScaleToPose(TArray<FTransform> & InOutSourceGlobalPose) const
```

AST · строки 2259–2301

```
2261 Объявляет — const FIKRetargetScaleSourceOp* ScaleSourceOp = GetFirstRetargetOpOfType<FIKRetargetScaleSourceOp>();
2262 Если (!ScaleSourceOp || !ScaleSourceOp->IsEnabled())
2264   Записывает в CurrentSourceScale.Factor значение 1.0
2265   Записывает в CurrentSourceScale.Pivot значение FVector::ZeroVector
2266   Завершает вызов без значения
2269 Объявляет — auto GetScalePivot = [this, &InOutSourceGlobalPose, ScaleSourceOp]() -> FVector { switch (ScaleSourceOp->Settings.ScalePivot) { case EScaleSourcePivot::ComponentOrigin: { return FVector::ZeroVector; } case EScaleSourcePivot::Bone: { const int32 ScalePivotBoneIndex = ScaleSourceOp->GetScalePivotBoneIndex(SourceSkeleton); if (!InOutSourceGlobalPose.IsValidIndex(ScalePivotBoneIndex)) { return FVector::ZeroVector; } // optionally project to floor const FVector Projection = ScaleSourceOp->Settings.bProjectScalePivotToFloor ? FVector(1,1,0) : FVector::OneVector; return InOutSourceGlobalPose[ScalePivotBoneIndex].GetTranslation() * Projection; } default: checkNoEntry(); return FVector::ZeroVector; } };
2296 Записывает в CurrentSourceScale.Factor значение ScaleSourceOp->Settings.SourceScaleFactor
2297 Записывает в CurrentSourceScale.Pivot значение GetScalePivot()
2300 Вызывает CurrentSourceScale.ScalePose(InOutSourceGlobalPose)
```

<a id="sym-68021"></a>

## FIKRetargetProcessor::ApplySourceScaleToPose::__anon93e94ce00902

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2270 · function

```
FVector FIKRetargetProcessor::ApplySourceScaleToPose::__anon93e94ce00902()
```

Лямбда AST · строки 2270–2293

```
2269 Захват лямбды — [this, &InOutSourceGlobalPose, ScaleSourceOp]
2271 Выбор ветви — switch (ScaleSourceOp->Settings.ScalePivot)
2273   Ветка EScaleSourcePivot::ComponentOrigin
2275     Возвращает FVector::ZeroVector
2277   Ветка EScaleSourcePivot::Bone
2279     Объявляет — const int32 ScalePivotBoneIndex = ScaleSourceOp->GetScalePivotBoneIndex(SourceSkeleton);
2280     Если (!InOutSourceGlobalPose.IsValidIndex(ScalePivotBoneIndex))
2282       Возвращает FVector::ZeroVector
2286     Объявляет — const FVector Projection = ScaleSourceOp->Settings.bProjectScalePivotToFloor ? FVector(1,1,0) : FVector::OneVector;
2287     Возвращает InOutSourceGlobalPose[ScalePivotBoneIndex].GetTranslation() * Projection
2289   Ветка default
2290     Вызывает checkNoEntry()
2291     Возвращает FVector::ZeroVector
```

<a id="sym-68022"></a>

## FIKRetargetProcessor::GetSourceScaleFactor

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2303 · function

```
double FIKRetargetProcessor::GetSourceScaleFactor() const
```

AST · строки 2303–2316

```
2306 Объявляет — const FIKRetargetScaleSourceOp* ScaleSourceOp = GetFirstRetargetOpOfType<FIKRetargetScaleSourceOp>(ERetargetOpsToSearch::ProcessorOps);
2308 Записывает в ScaleSourceOp значение ScaleSourceOp ? ScaleSourceOp : GetFirstRetargetOpOfType<FIKRetargetScaleSourceOp>(ERetargetOpsToSearch::AssetOps)
2309 Если (ScaleSourceOp && ScaleSourceOp->IsEnabled())
2311   Возвращает ScaleSourceOp->Settings.SourceScaleFactor
2315 Возвращает 1.0
```

<a id="sym-68023"></a>

## FIKRetargetProcessor::GetPoseScale

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProcessor.cpp, строка 2318 · function

```
const FRetargetPoseScaleWithPivot & FIKRetargetProcessor::GetPoseScale(const ERetargetSourceOrTarget InSourceOrTarget) const
```

Границы Ctags · строки 2318–2322

```
2320 Объявляет — static FRetargetPoseScaleWithPivot TargetPoseScale;
2321 Возвращает InSourceOrTarget == ERetargetSourceOrTarget::Source ? CurrentSourceScale : TargetPoseScale
```

<a id="sym-68024"></a>

## FRetargetOpProfile::FRetargetOpProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 18 · function

```
FRetargetOpProfile::FRetargetOpProfile(const FName InOpName,const UScriptStruct * InSettingsType,const FIKRetargetOpSettingsBase * InOpSettings)
```

AST · строки 18–25

```
23 Записывает в OpToApplySettingsTo значение InOpName
24 Вызывает SettingsToApply.InitializeAs(InSettingsType, reinterpret_cast<const uint8*>(InOpSettings))
```

<a id="sym-68025"></a>

## FRetargetOpProfile::CopyFromOtherOpProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 27 · function

```
void FRetargetOpProfile::CopyFromOtherOpProfile(const FRetargetOpProfile & OtherOpProfile)
```

Выполняет присваивание SettingsToApply из OtherOpProfile.SettingsToApply. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в SettingsToApply значение OtherOpProfile.SettingsToApply
```

<a id="sym-68026"></a>

## FRetargetOpProfile::CopySettingsToOp

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 32 · function

```
bool FRetargetOpProfile::CopySettingsToOp(FInstancedStruct & InOutOpStruct,ECopyOpSettingsContext InApplyContext) const
```

AST · строки 32–76

```
34 Объявляет — FIKRetargetOpBase* Op = InOutOpStruct.GetMutablePtr<FIKRetargetOpBase>();
35 Если (!ensure(Op))
37   Возвращает false
39 Объявляет — FIKRetargetOpSettingsBase* OpSettings = Op->GetSettings();
40 Если (!ensure(OpSettings))
42   Возвращает false
44 Объявляет — const UScriptStruct* OpSettingsType = Op->GetSettingsType();
45 Если (!ensure(OpSettingsType))
47   Возвращает false
50 Если (!SettingsToApply.IsValid() || OpSettingsType != SettingsToApply.GetScriptStruct())
52   Возвращает false
56 Объявляет — const FIKRetargetOpSettingsBase& OpSettingsFromProfile = SettingsToApply.Get<FIKRetargetOpSettingsBase>();
57 Выбор ветви — switch (InApplyContext)
59   Ветка ECopyOpSettingsContext::Runtime
62     Вызывает OpSettings->CopySettingsAtRuntime(&OpSettingsFromProfile)
63     Выходит из ближайшего цикла или switch — break;
65   Ветка ECopyOpSettingsContext::PreInitialize
68     Вызывает Op->CopySettingsRaw(&OpSettingsFromProfile, {} /* properties to ignore*/)
69     Выходит из ближайшего цикла или switch — break;
71   Ветка default
72     Вызывает checkNoEntry()
75 Возвращает true
```

<a id="sym-68027"></a>

## FRetargetOpProfile::CreateControllerIfNeeded

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 78 · function

```
UIKRetargetOpControllerBase * FRetargetOpProfile::CreateControllerIfNeeded(UObject * Outer)
```

AST · строки 78–97

```
80 Если (!ensure(SettingsToApply.IsValid()))
82   Возвращает nullptr
85 Если (!Controller.IsValid())
87   Объявляет — FIKRetargetOpSettingsBase* OpSettings = SettingsToApply.GetMutablePtr<FIKRetargetOpSettingsBase>();
88   Объявляет — const UClass* ClassType = OpSettings->GetControllerType();
89   Если (ensure(ClassType && ClassType->IsChildOf(UIKRetargetOpControllerBase::StaticClass())))
91     Записывает в Controller значение TStrongObjectPtr(NewObject<UIKRetargetOpControllerBase>(Outer, ClassType))
92     Записывает в Controller->OpSettingsToControl значение OpSettings
96 Возвращает Controller.Get()
```

<a id="sym-68028"></a>

## FRetargetProfile::FillProfileWithAssetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 99 · function

```
void FRetargetProfile::FillProfileWithAssetSettings(const UIKRetargeter * InAsset)
```

AST · строки 99–126

```
101 Если (!InAsset)
103   Завершает вызов без значения
107 Записывает в bApplyTargetRetargetPose значение true
108 Записывает в TargetRetargetPoseName значение InAsset->GetCurrentRetargetPoseName(ERetargetSourceOrTarget::Target)
109 Записывает в bApplySourceRetargetPose значение true
110 Записывает в SourceRetargetPoseName значение InAsset->GetCurrentRetargetPoseName(ERetargetSourceOrTarget::Source)
113 Вызывает RetargetOpProfiles.Reset()
114 Объявляет — TArray<FInstancedStruct> AssetOps = InAsset->GetRetargetOps();
115 Цикл — for (int32 OpIndex=0; OpIndex<AssetOps.Num(); ++OpIndex)
117   Объявляет — FIKRetargetOpBase* Op = AssetOps[OpIndex].GetMutablePtr<FIKRetargetOpBase>();
118   Вызывает RetargetOpProfiles.Emplace(Op->GetName(), Op->GetSettingsType(), Op->GetSettings())
122 Если (const FRetargetProfile* ProfileToUse = InAsset->GetCurrentProfile())
124   Вызывает MergeWithOtherProfile(*ProfileToUse)
```

<a id="sym-68029"></a>

## FRetargetProfile::MergeWithOtherProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 128 · function

```
void FRetargetProfile::MergeWithOtherProfile(const FRetargetProfile & OtherProfile)
```

AST · строки 128–156

```
131 Если (OtherProfile.bApplyTargetRetargetPose)
133   Записывает в TargetRetargetPoseName значение OtherProfile.TargetRetargetPoseName
135 Если (OtherProfile.bApplySourceRetargetPose)
137   Записывает в SourceRetargetPoseName значение OtherProfile.SourceRetargetPoseName
141 Перебор — for (const FRetargetOpProfile& OtherOpProfile : OtherProfile.RetargetOpProfiles)
143   Если (FRetargetOpProfile* MatchingOpProfile = FindMatchingOpProfile(OtherOpProfile))
146     Вызывает MatchingOpProfile->CopyFromOtherOpProfile(OtherOpProfile)
148   Иначе
151     Вызывает RetargetOpProfiles.Emplace(OtherOpProfile)
155 Вызывает MergeDeprecatedProperties(OtherProfile)
```

<a id="sym-68030"></a>

## FRetargetProfile::FindMatchingOpProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 158 · function

```
FRetargetOpProfile * FRetargetProfile::FindMatchingOpProfile(const FRetargetOpProfile & OtherOpProfile)
```

AST · строки 158–169

```
160 Перебор — for (FRetargetOpProfile& OpProfile : RetargetOpProfiles)
162   Если (OpProfile.OpToApplySettingsTo == OtherOpProfile.OpToApplySettingsTo && OpProfile.StaticStruct() == OtherOpProfile.StaticStruct())
164     Возвращает &OpProfile
168 Возвращает nullptr
```

<a id="sym-68031"></a>

## FRetargetProfile::ApplyOpProfilesToOpStruct

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 171 · function

```
bool FRetargetProfile::ApplyOpProfilesToOpStruct(FInstancedStruct & InOutOpStruct,const ECopyOpSettingsContext InCopyContext) const
```

AST · строки 171–191

```
175 Объявляет — const FIKRetargetOpBase* OpPtr = InOutOpStruct.GetPtr<FIKRetargetOpBase>();
176 Если (!OpPtr)
178   Возвращает false
180 Объявляет — const FName OpName = OpPtr->GetName();
182 Объявляет — bool bOpSettingsApplied = true;
183 Перебор — for (const FRetargetOpProfile& OpProfile : RetargetOpProfiles)
185   Если (OpProfile.OpToApplySettingsTo == NAME_None || OpProfile.OpToApplySettingsTo == OpName)
187     Обновляет bOpSettingsApplied операцией &= с OpProfile.CopySettingsToOp(InOutOpStruct, InCopyContext)
190 Возвращает bOpSettingsApplied
```

<a id="sym-68032"></a>

## FRetargetProfile::GetOpProfileByName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 193 · function

```
FRetargetOpProfile * FRetargetProfile::GetOpProfileByName(const FName InOpName)
```

AST · строки 193–203

```
195 Перебор — for (FRetargetOpProfile& OpProfile : RetargetOpProfiles)
197   Если (OpProfile.OpToApplySettingsTo == InOpName)
199     Возвращает &OpProfile
202 Возвращает nullptr
```

<a id="sym-68033"></a>

## URetargetProfileLibrary::CopyRetargetProfileFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 205 · function

```
FRetargetProfile URetargetProfileLibrary::CopyRetargetProfileFromRetargetAsset(const UIKRetargeter * InRetargetAsset)
```

AST · строки 205–210

```
207 Объявляет — FRetargetProfile RetargetProfile;
208 Вызывает RetargetProfile.FillProfileWithAssetSettings(InRetargetAsset)
209 Возвращает MoveTemp(RetargetProfile)
```

<a id="sym-68034"></a>

## URetargetProfileLibrary::GetOpControllerFromRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 212 · function

```
UIKRetargetOpControllerBase * URetargetProfileLibrary::GetOpControllerFromRetargetProfile(FRetargetProfile & InRetargetProfile,const FName InRetargetOpName)
```

AST · строки 212–223

```
216 Объявляет — FRetargetOpProfile* OpProfile = InRetargetProfile.GetOpProfileByName(InRetargetOpName);
217 Если (!OpProfile)
219   Возвращает nullptr
222 Возвращает OpProfile->CreateControllerIfNeeded((UObject*)GetTransientPackage())
```

<a id="sym-68035"></a>

## FRetargetProfile::MergeDeprecatedProperties

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargetProfile.cpp, строка 225 · function

```
void FRetargetProfile::MergeDeprecatedProperties(const FRetargetProfile & OtherProfile)
```

AST с фрагментами · строки 225–374

```
230 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (OtherProfile.bApplyRootSettings)
235 Объявляет — TArray<FIKRetargetPelvisMotionOpSettings*> AllSettingsInProfile;
236 Вызывает GetOpSettingsByTypeInProfile<FIKRetargetPelvisMotionOpSettings>(AllSettingsInProfile)
237 Перебор — for (FIKRetargetPelvisMotionOpSettings* SettingsInProfile : AllSettingsInProfile)
239   Записывает в SettingsInProfile->RotationAlpha значение OtherProfile.RootSettings.RotationAlpha
240   Записывает в SettingsInProfile->TranslationAlpha значение OtherProfile.RootSettings.TranslationAlpha
241   Записывает в SettingsInProfile->BlendToSourceTranslation значение OtherProfile.RootSettings.BlendToSource
242   Записывает в SettingsInProfile->BlendToSourceTranslationWeights значение OtherProfile.RootSettings.BlendToSourceWeights
243   Записывает в SettingsInProfile->ScaleHorizontal значение OtherProfile.RootSettings.ScaleHorizontal
244   Записывает в SettingsInProfile->ScaleVertical значение OtherProfile.RootSettings.ScaleVertical
245   Записывает в SettingsInProfile->TranslationOffsetGlobal значение OtherProfile.RootSettings.TranslationOffset
246   Записывает в SettingsInProfile->RotationOffsetLocal значение OtherProfile.RootSettings.RotationOffset
247   Записывает в SettingsInProfile->AffectIKHorizontal значение OtherProfile.RootSettings.AffectIKHorizontal
248   Записывает в SettingsInProfile->AffectIKVertical значение OtherProfile.RootSettings.AffectIKVertical
253 Если (OtherProfile.bApplyChainSettings)
257   Объявляет — TArray<FIKRetargetFKChainsOpSettings*> AllSettingsInProfile;
258   Вызывает GetOpSettingsByTypeInProfile<FIKRetargetFKChainsOpSettings>(AllSettingsInProfile)
259   Перебор — for (const TPair<FName,FTargetChainSettings>& Pair : OtherProfile.ChainSettings)
261     Объявляет — const FName TargetChainName = Pair.Key;
262     Объявляет — const FTargetChainSettings& OtherChainSettings = Pair.Value;
263     Перебор — for (FIKRetargetFKChainsOpSettings* SettingsInProfile : AllSettingsInProfile)
265       Перебор — for (FRetargetFKChainSettings& NewChainSettings : SettingsInProfile->ChainsToRetarget)
267         Если (NewChainSettings.TargetChainName == TargetChainName)
269           Записывает в NewChainSettings.EnableFK значение OtherChainSettings.FK.EnableFK
270           Записывает в NewChainSettings.RotationMode значение static_cast<EFKChainRotationMode>(OtherChainSettings.FK.RotationMode)
271           Записывает в NewChainSettings.RotationAlpha значение OtherChainSettings.FK.RotationAlpha
272           Записывает в NewChainSettings.TranslationMode значение static_cast<EFKChainTranslationMode>(OtherChainSettings.FK.TranslationMode)
273           Записывает в NewChainSettings.TranslationAlpha значение OtherChainSettings.FK.TranslationAlpha
282   Объявляет — TArray<FIKRetargetIKChainsOpSettings*> AllSettingsInProfile;
283   Вызывает GetOpSettingsByTypeInProfile<FIKRetargetIKChainsOpSettings>(AllSettingsInProfile)
284   Перебор — for (const TPair<FName,FTargetChainSettings>& Pair : OtherProfile.ChainSettings)
286     Объявляет — const FName TargetChainName = Pair.Key;
287     Объявляет — const FTargetChainSettings& OtherChainSettings = Pair.Value;
288     Перебор — for (FIKRetargetIKChainsOpSettings* SettingsInProfile : AllSettingsInProfile)
290       Перебор — for (FRetargetIKChainSettings& NewChainSettings : SettingsInProfile->ChainsToRetarget)
292         Если (NewChainSettings.TargetChainName == TargetChainName)
294           Записывает в NewChainSettings.EnableIK значение OtherChainSettings.IK.EnableIK
295           Записывает в NewChainSettings.BlendToSource значение OtherChainSettings.IK.BlendToSource
296           Записывает в NewChainSettings.BlendToSourceTranslation значение OtherChainSettings.IK.BlendToSourceTranslation
297           Записывает в NewChainSettings.BlendToSourceRotation значение OtherChainSettings.IK.BlendToSourceRotation
298           Записывает в NewChainSettings.BlendToSourceWeights значение OtherChainSettings.IK.BlendToSourceWeights
299           Записывает в NewChainSettings.StaticOffset значение OtherChainSettings.IK.StaticOffset
300           Записывает в NewChainSettings.StaticLocalOffset значение OtherChainSettings.IK.StaticLocalOffset
301           Записывает в NewChainSettings.StaticRotationOffset значение OtherChainSettings.IK.StaticRotationOffset
302           Записывает в NewChainSettings.ScaleVertical значение OtherChainSettings.IK.ScaleVertical
303           Записывает в NewChainSettings.Extension значение OtherChainSettings.IK.Extension
312   Объявляет — TArray<FIKRetargetSpeedPlantingOpSettings*> AllSettingsInProfile;
313   Вызывает GetOpSettingsByTypeInProfile<FIKRetargetSpeedPlantingOpSettings>(AllSettingsInProfile)
314   Перебор — for (const TPair<FName,FTargetChainSettings>& Pair : OtherProfile.ChainSettings)
316     Объявляет — const FName TargetChainName = Pair.Key;
317     Объявляет — const FTargetChainSettings& OtherChainSettings = Pair.Value;
318     Если (OtherChainSettings.SpeedPlanting.SpeedCurveName != NAME_None)
320       Перебор — for (FIKRetargetSpeedPlantingOpSettings* SettingsInProfile : AllSettingsInProfile)
322         Записывает в SettingsInProfile->SpeedThreshold значение OtherChainSettings.SpeedPlanting.SpeedThreshold
323         Записывает в SettingsInProfile->Stiffness значение OtherChainSettings.SpeedPlanting.UnplantStiffness
331   Объявляет — TArray<FIKRetargetAlignPoleVectorOpSettings*> OpSettingsInProfile;
332   Вызывает GetOpSettingsByTypeInProfile<FIKRetargetAlignPoleVectorOpSettings>(OpSettingsInProfile)
333   Перебор — for (const TPair<FName,FTargetChainSettings>& Pair : OtherProfile.ChainSettings)
335     Объявляет — const FName TargetChainName = Pair.Key;
336     Объявляет — const FTargetChainSettings& OtherChainSettings = Pair.Value;
338     Объявляет — FRetargetPoleVectorSettings SettingsToMerge;
339     Записывает в SettingsToMerge.bEnabled значение true
340     Записывает в SettingsToMerge.TargetChainName значение TargetChainName
341     Записывает в SettingsToMerge.AlignAlpha значение OtherChainSettings.FK.PoleVectorMatching
342     Записывает в SettingsToMerge.MaintainOffset значение OtherChainSettings.FK.PoleVectorMaintainOffset
343     Записывает в SettingsToMerge.StaticAngularOffset значение OtherChainSettings.FK.PoleVectorOffset
345     Перебор — for (FIKRetargetAlignPoleVectorOpSettings* SettingsInProfile : OpSettingsInProfile)
347       Вызывает SettingsInProfile->MergePoleVectorSettings(SettingsToMerge)
353 Если (OtherProfile.bApplyGlobalSettings)
357   Объявляет — TArray<FIKRetargetStrideWarpingOpSettings*> AllSettingsInProfile;
358   Вызывает GetOpSettingsByTypeInProfile<FIKRetargetStrideWarpingOpSettings>(AllSettingsInProfile)
359   Перебор — for (FIKRetargetStrideWarpingOpSettings* SettingsInProfile : AllSettingsInProfile)
361     Записывает в SettingsInProfile->DirectionSource значение OtherProfile.GlobalSettings.DirectionSource
362     Записывает в SettingsInProfile->ForwardDirection значение OtherProfile.GlobalSettings.ForwardDirection
363     Записывает в SettingsInProfile->DirectionChain значение OtherProfile.GlobalSettings.DirectionChain
364     Записывает в SettingsInProfile->WarpForwards значение OtherProfile.GlobalSettings.WarpForwards
365     Записывает в SettingsInProfile->SidewaysOffset значение OtherProfile.GlobalSettings.SidewaysOffset
366     Записывает в SettingsInProfile->WarpSplay значение OtherProfile.GlobalSettings.WarpSplay
370 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68036"></a>

## UIKRetargeter::GetSourceIKRigPropertyName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 24 · function

```
const FName UIKRetargeter::GetSourceIKRigPropertyName()
```

Возвращает результат GET_MEMBER_NAME_STRING_CHECKED с аргументами UIKRetargeter, SourceIKRigAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GET_MEMBER_NAME_STRING_CHECKED(UIKRetargeter, SourceIKRigAsset)
```

<a id="sym-68037"></a>

## UIKRetargeter::GetTargetIKRigPropertyName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 25 · function

```
const FName UIKRetargeter::GetTargetIKRigPropertyName()
```

Возвращает результат GET_MEMBER_NAME_STRING_CHECKED с аргументами UIKRetargeter, TargetIKRigAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает GET_MEMBER_NAME_STRING_CHECKED(UIKRetargeter, TargetIKRigAsset)
```

<a id="sym-68038"></a>

## UIKRetargeter::GetSourcePreviewMeshPropertyName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 26 · function

```
const FName UIKRetargeter::GetSourcePreviewMeshPropertyName()
```

Возвращает результат GET_MEMBER_NAME_STRING_CHECKED с аргументами UIKRetargeter, SourcePreviewMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает GET_MEMBER_NAME_STRING_CHECKED(UIKRetargeter, SourcePreviewMesh)
```

<a id="sym-68039"></a>

## UIKRetargeter::GetTargetPreviewMeshPropertyName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 27 · function

```
const FName UIKRetargeter::GetTargetPreviewMeshPropertyName()
```

Возвращает результат GET_MEMBER_NAME_STRING_CHECKED с аргументами UIKRetargeter, TargetPreviewMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает GET_MEMBER_NAME_STRING_CHECKED(UIKRetargeter, TargetPreviewMesh)
```

<a id="sym-68040"></a>

## UIKRetargeter::UIKRetargeter

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 30 · function

```
UIKRetargeter::UIKRetargeter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–46

```
31 Инициализирует — : Super(ObjectInitializer)
33 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RootSettings_DEPRECATED = CreateDefaultSubobject<URetargetRootSettings>(TEXT("RootSettings"));
35 Вызывает RootSettings_DEPRECATED->SetFlags(RF_Transactional)
37 Записывает в GlobalSettings_DEPRECATED значение CreateDefaultSubobject<UIKRetargetGlobalSettings>(TEXT("GlobalSettings"))
38 Вызывает GlobalSettings_DEPRECATED->SetFlags(RF_Transactional)
40 Записывает в OpStack_DEPRECATED значение CreateDefaultSubobject<URetargetOpStack>(TEXT("PostSettings"))
41 Вызывает OpStack_DEPRECATED->SetFlags(RF_Transactional)
42 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // we need this to ensure that new retargeters always have a default retarget pose CleanRetargetPoses();
```

<a id="sym-68041"></a>

## UIKRetargeter::GetIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 48 · function

```
const UIKRigDefinition * UIKRetargeter::GetIKRig(ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 48–57

```
50 Объявляет — const TSoftObjectPtr<UIKRigDefinition> SoftIKRig = SourceOrTarget == ERetargetSourceOrTarget::Source ? SourceIKRigAsset : TargetIKRigAsset;
51 Если (SoftIKRig.IsValid())
53   Возвращает SoftIKRig.Get()
56 Возвращает IsInGameThread() ? SoftIKRig.LoadSynchronous() : nullptr
```

<a id="sym-68042"></a>

## UIKRetargeter::GetIKRigWriteable

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 59 · function

```
UIKRigDefinition * UIKRetargeter::GetIKRigWriteable(ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 59–68

```
61 Объявляет — const TSoftObjectPtr<UIKRigDefinition> SoftIKRig = SourceOrTarget == ERetargetSourceOrTarget::Source ? SourceIKRigAsset : TargetIKRigAsset;
62 Если (SoftIKRig.IsValid())
64   Возвращает SoftIKRig.Get()
67 Возвращает IsInGameThread() ? SoftIKRig.LoadSynchronous() : nullptr
```

<a id="sym-68043"></a>

## UIKRetargeter::GetPreviewMesh

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 71 · function

```
USkeletalMesh * UIKRetargeter::GetPreviewMesh(ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 71–101

```
73 Если (!IsInGameThread())
75   Возвращает nullptr
79 Если (SourceOrTarget == ERetargetSourceOrTarget::Source)
81   Если (SourcePreviewMesh.IsValid())
83     Возвращает SourcePreviewMesh.LoadSynchronous()
86 Иначе
88   Если (TargetPreviewMesh.IsValid())
90     Возвращает TargetPreviewMesh.LoadSynchronous()
95 Если (const UIKRigDefinition* IKRig = GetIKRig(SourceOrTarget))
97   Возвращает IKRig->GetPreviewMesh()
100 Возвращает nullptr
```

<a id="sym-68044"></a>

## UIKRetargeter::PostDuplicate

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 104 · function

```
void UIKRetargeter::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 104–110

```
106 Вызывает Super::PostDuplicate(bDuplicateForPIE)
107 Ветка препроцессора — #if WITH_EDITORONLY_DATA
108   Записывает в Controller значение nullptr
```

<a id="sym-68045"></a>

## UIKRetargeter::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 112 · function

```
void UIKRetargeter::Serialize(FArchive & Ar)
```

AST · строки 112–116

```
114 Вызывает Super::Serialize(Ar)
115 Вызывает Ar.UsingCustomVersion(FIKRigObjectVersion::GUID)
```

<a id="sym-68046"></a>

## UIKRetargeter::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 118 · function

```
void UIKRetargeter::PostLoad()
```

AST · строки 118–161

```
120 Вызывает Super::PostLoad()
123 Вызывает SetFlags(RF_Standalone)
125 Если (IsValid(SourceIKRigAsset))
127   Вызывает SourceIKRigAsset->ConditionalPostLoad()
130 Если (IsValid(TargetIKRigAsset))
132   Вызывает TargetIKRigAsset->ConditionalPostLoad()
136 Вызывает RetargetOps.RemoveAll([](const FInstancedStruct& InOp) { return !InOp.IsValid(); })
141 Ветка препроцессора — #if WITH_EDITOR
143   Вызывает PostLoadOldSettingsToNew()
144   Вызывает PostLoadOldOpsToNewStructOps()
145   Вызывает PostLoadConvertEverythingToOps()
146   Вызывает PostLoadPutChainMappingInOps()
151 Вызывает PostLoadOpStack()
153 Ветка препроцессора — #if WITH_EDITOR
155   Вызывает PostLoadSplitIKChainsOp()
156   Вызывает PostLoadSplitOps()
159 Вызывает CleanOpStack()
160 Вызывает CleanRetargetPoses()
```

<a id="sym-68047"></a>

## UIKRetargeter::PostLoad::__anon3afe43d70102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 137 · function

```
UIKRetargeter::PostLoad::__anon3afe43d70102(const FInstancedStruct& InOp)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — []
138 Возвращает !InOp.IsValid()
```

<a id="sym-68048"></a>

## UIKRetargeter::PostLoadOldSettingsToNew

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 164 · function

```
void UIKRetargeter::PostLoadOldSettingsToNew()
```

AST с фрагментами · строки 164–209

```
166 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
168 Ветка препроцессора — #if WITH_EDITORONLY_DATA
170   Если (!FMath::IsNearlyZero(TargetActorOffset_DEPRECATED))
172     Записывает в TargetMeshOffset.X значение TargetActorOffset_DEPRECATED
176   Если (!FMath::IsNearlyZero(TargetActorScale_DEPRECATED))
178     Записывает в TargetMeshScale значение TargetActorScale_DEPRECATED
182   Если (!bRetargetRoot_DEPRECATED)
184     Записывает в GlobalSettings_DEPRECATED->Settings.bEnableRoot значение false
186   Если (!bRetargetFK_DEPRECATED)
188     Записывает в GlobalSettings_DEPRECATED->Settings.bEnableFK значение false
190   Если (!bRetargetIK_DEPRECATED)
192     Записывает в GlobalSettings_DEPRECATED->Settings.bEnableIK значение false
197 Если (!RetargetPoses.IsEmpty())
199   Записывает в TargetRetargetPoses значение RetargetPoses
203 Если (CurrentRetargetPose != NAME_None)
205   Записывает в CurrentTargetRetargetPose значение CurrentRetargetPose
208 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68049"></a>

## UIKRetargeter::PostLoadOldOpsToNewStructOps

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 211 · function

```
void UIKRetargeter::PostLoadOldOpsToNewStructOps()
```

AST с фрагментами · строки 211–259

```
213 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // validate the input FInstancedStruct is a valid subclass of FRetargetOpBase auto DerivesFromBaseOpType = [](const FInstancedStruct& InConvertedSolver) { if (!InConvertedSolver.IsValid()) { return false; } bool bIsDerivedFromBase = false; UStruct* CurrentSuperStruct = InConvertedSolver.GetScriptStruct()->GetSuperStruct(); while (CurrentSuperStruct) { if (CurrentSuperStruct == FIKRetargetOpBase::StaticStruct()) { bIsDerivedFromBase = true; break; } CurrentSuperStruct = CurrentSuperStruct->GetSuperStruct(); } return bIsDerivedFromBase; };
239 Перебор — for (TObjectPtr<URetargetOpBase> DeprecatedOp : OpStack_DEPRECATED->RetargetOps_DEPRECATED)
241   Если (DeprecatedOp == nullptr)
243     Переходит к следующей итерации — continue;
246   Объявляет — FInstancedStruct ConvertedOp;
247   Вызывает DeprecatedOp->ConvertToInstancedStruct(ConvertedOp)
248   Если (DerivesFromBaseOpType(ConvertedOp))
250     Вызывает RetargetOps.Add(ConvertedOp)
252   Иначе
254     Вызывает UE_LOGF(LogTemp, Warning, "IK Retargeter: unable to load old UObject-based op type. Conversion failed for type:  %ls", *DeprecatedOp->GetName())
258 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68050"></a>

## UIKRetargeter::PostLoadOldOpsToNewStructOps::__anon3afe43d70202

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 217 · function

```
UIKRetargeter::PostLoadOldOpsToNewStructOps::__anon3afe43d70202(const FInstancedStruct& InConvertedSolver)
```

Лямбда AST · строки 217–236

```
216 Захват лямбды — []
218 Если (!InConvertedSolver.IsValid())
220   Возвращает false
223 Объявляет — bool bIsDerivedFromBase = false;
224 Объявляет — UStruct* CurrentSuperStruct = InConvertedSolver.GetScriptStruct()->GetSuperStruct();
225 Цикл с условием — while (CurrentSuperStruct)
227   Если (CurrentSuperStruct == FIKRetargetOpBase::StaticStruct())
229     Записывает в bIsDerivedFromBase значение true
230     Выходит из ближайшего цикла или switch — break;
232   Записывает в CurrentSuperStruct значение CurrentSuperStruct->GetSuperStruct()
235 Возвращает bIsDerivedFromBase
```

<a id="sym-68051"></a>

## UIKRetargeter::PostLoadConvertEverythingToOps

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 261 · function

```
void UIKRetargeter::PostLoadConvertEverythingToOps()
```

AST с фрагментами · строки 261–473

```
264 Если (GetLinkerCustomVersion(FIKRigObjectVersion::GUID) >= FIKRigObjectVersion::ModularRetargeterOps)
266   Завершает вызов без значения
269 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // load old chain settings into new chain map ChainMap_DEPRECATED.LoadFromDeprecatedChainSettings(ChainSettings_DEPRECATED);
275 Объявляет — TArray<FInstancedStruct> OldPostOps = RetargetOps;
276 Вызывает RetargetOps.Empty()
279 Объявляет — TArray<FName> ChainsWithIK;
280 Если (IsValid(TargetIKRigAsset))
282   Объявляет — const TArray<FBoneChain>& RetargetBoneChains =TargetIKRigAsset->GetRetargetChains();
283   Перебор — for (const FBoneChain& Chain : RetargetBoneChains)
285     Если (Chain.IKGoalName != NAME_None)
287       Вызывает ChainsWithIK.Add(Chain.ChainName)
292 Объявляет — int32 OpIndex = 0;
294 Объявляет — FName RunIKOpName = FIKRetargetRunIKRigOp().GetDefaultName();
298 Если (!FMath::IsNearlyEqual(GlobalSettings_DEPRECATED->Settings.SourceScaleFactor, 1.0f))
300   Вызывает RetargetOps.EmplaceAt(OpIndex,FIKRetargetScaleSourceOp::StaticStruct())
301   Объявляет — FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetMutablePtr<FIKRetargetOpBase>();
302   Объявляет — FIKRetargetScaleSourceOpSettings* Settings = reinterpret_cast<FIKRetargetScaleSourceOpSettings*>(Op->GetSettings());
303   Записывает в Settings->SourceScaleFactor значение GlobalSettings_DEPRECATED->Settings.SourceScaleFactor
309 Вызывает RetargetOps.EmplaceAt(OpIndex,FIKRetargetPelvisMotionOp::StaticStruct())
310 Объявляет — FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetMutablePtr<FIKRetargetOpBase>();
311 Вызывает Op->SetEnabled(GlobalSettings_DEPRECATED->Settings.bEnableRoot)
312 Объявляет — FIKRetargetPelvisMotionOpSettings* Settings = reinterpret_cast<FIKRetargetPelvisMotionOpSettings*>(Op->GetSettings());
313 Записывает в Settings->SourcePelvisBone.BoneName значение SourceIKRigAsset ? SourceIKRigAsset->GetPelvis() : NAME_None
314 Записывает в Settings->TargetPelvisBone.BoneName значение TargetIKRigAsset ? TargetIKRigAsset->GetPelvis() : NAME_None
315 Записывает в Settings->RotationAlpha значение RootSettings_DEPRECATED->Settings.RotationAlpha
316 Записывает в Settings->TranslationAlpha значение RootSettings_DEPRECATED->Settings.TranslationAlpha
317 Записывает в Settings->BlendToSourceTranslation значение RootSettings_DEPRECATED->Settings.BlendToSource
318 Записывает в Settings->BlendToSourceTranslationWeights значение RootSettings_DEPRECATED->Settings.BlendToSourceWeights
319 Записывает в Settings->ScaleHorizontal значение RootSettings_DEPRECATED->Settings.ScaleHorizontal
320 Записывает в Settings->ScaleVertical значение RootSettings_DEPRECATED->Settings.ScaleVertical
323 Записывает в Settings->TranslationOffset_DEPRECATED значение RootSettings_DEPRECATED->Settings.TranslationOffset
324 Записывает в Settings->RotationOffset_DEPRECATED значение RootSettings_DEPRECATED->Settings.RotationOffset
326 Записывает в Settings->AffectIKHorizontal значение RootSettings_DEPRECATED->Settings.AffectIKHorizontal
327 Записывает в Settings->AffectIKVertical значение RootSettings_DEPRECATED->Settings.AffectIKVertical
332 Операция — ++OpIndex
333 Вызывает RetargetOps.EmplaceAt(OpIndex,FIKRetargetFKChainsOp::StaticStruct())
334 Объявляет — FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetMutablePtr<FIKRetargetOpBase>();
335 Вызывает Op->SetEnabled(GlobalSettings_DEPRECATED->Settings.bEnableFK)
336 Объявляет — FIKRetargetFKChainsOpSettings* Settings = reinterpret_cast<FIKRetargetFKChainsOpSettings*>(Op->GetSettings());
337 Перебор — for (URetargetChainSettings* Chain : ChainSettings_DEPRECATED)
339   Объявляет — FRetargetFKChainSettings ChainToRetarget;
340   Записывает в ChainToRetarget.TargetChainName значение Chain->TargetChain
341   Записывает в ChainToRetarget.EnableFK значение Chain->Settings.FK.EnableFK
342   Записывает в ChainToRetarget.RotationMode значение static_cast<EFKChainRotationMode>(Chain->Settings.FK.RotationMode)
343   Записывает в ChainToRetarget.RotationAlpha значение Chain->Settings.FK.RotationAlpha
344   Записывает в ChainToRetarget.TranslationMode значение static_cast<EFKChainTranslationMode>(Chain->Settings.FK.TranslationMode)
345   Записывает в ChainToRetarget.TranslationAlpha значение Chain->Settings.FK.TranslationAlpha
347   Вызывает Settings->ChainsToRetarget.Add(ChainToRetarget)
353 Операция — ++OpIndex
354 Вызывает RetargetOps.EmplaceAt(OpIndex,FIKRetargetIKChainsOp::StaticStruct())
355 Объявляет — FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetMutablePtr<FIKRetargetOpBase>();
356 Вызывает Op->SetParentOpName(RunIKOpName)
357 Вызывает Op->SetEnabled(GlobalSettings_DEPRECATED->Settings.bEnableIK)
358 Объявляет — FIKRetargetIKChainsOpSettings* Settings = reinterpret_cast<FIKRetargetIKChainsOpSettings*>(Op->GetSettings());
359 Перебор — for (URetargetChainSettings* Chain : ChainSettings_DEPRECATED)
361   Если (!ChainsWithIK.Contains(Chain->TargetChain))
363     Переходит к следующей итерации — continue;
365   Объявляет — FRetargetIKChainSettings ChainToRetarget;
366   Записывает в ChainToRetarget.TargetChainName значение Chain->TargetChain
367   Записывает в ChainToRetarget.EnableIK значение Chain->Settings.IK.EnableIK
368   Записывает в ChainToRetarget.BlendToSource значение Chain->Settings.IK.BlendToSource
369   Записывает в ChainToRetarget.BlendToSourceTranslation значение Chain->Settings.IK.BlendToSourceTranslation
370   Записывает в ChainToRetarget.BlendToSourceRotation значение Chain->Settings.IK.BlendToSourceRotation
371   Записывает в ChainToRetarget.BlendToSourceWeights значение Chain->Settings.IK.BlendToSourceWeights
372   Записывает в ChainToRetarget.StaticOffset значение Chain->Settings.IK.StaticOffset
373   Записывает в ChainToRetarget.StaticLocalOffset значение Chain->Settings.IK.StaticLocalOffset
374   Записывает в ChainToRetarget.StaticRotationOffset значение Chain->Settings.IK.StaticRotationOffset
375   Записывает в ChainToRetarget.ScaleVertical значение Chain->Settings.IK.ScaleVertical
376   Записывает в ChainToRetarget.Extension значение Chain->Settings.IK.Extension
378   Вызывает Settings->ChainsToRetarget.Add(ChainToRetarget)
384 Операция — ++OpIndex
385 Вызывает RetargetOps.EmplaceAt(OpIndex,FIKRetargetStrideWarpingOp::StaticStruct())
386 Объявляет — FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetMutablePtr<FIKRetargetOpBase>();
387 Вызывает Op->SetParentOpName(RunIKOpName)
388 Вызывает Op->SetEnabled(GlobalSettings_DEPRECATED->Settings.bWarping)
389 Объявляет — FIKRetargetStrideWarpingOpSettings* Settings = reinterpret_cast<FIKRetargetStrideWarpingOpSettings*>(Op->GetSettings());
390 Записывает в Settings->DirectionSource значение GlobalSettings_DEPRECATED->Settings.DirectionSource
391 Записывает в Settings->ForwardDirection значение GlobalSettings_DEPRECATED->Settings.ForwardDirection
392 Записывает в Settings->DirectionChain значение GlobalSettings_DEPRECATED->Settings.DirectionChain
393 Записывает в Settings->WarpForwards значение GlobalSettings_DEPRECATED->Settings.WarpForwards
394 Записывает в Settings->SidewaysOffset значение GlobalSettings_DEPRECATED->Settings.SidewaysOffset
395 Записывает в Settings->WarpSplay значение GlobalSettings_DEPRECATED->Settings.WarpSplay
397 Перебор — for (URetargetChainSettings* Chain : ChainSettings_DEPRECATED)
399   Если (!ChainsWithIK.Contains(Chain->TargetChain))
401     Переходит к следующей итерации — continue;
404   Если (Chain->Settings.IK.bAffectedByIKWarping)
406     Вызывает Settings->ChainSettings.Add(Chain->TargetChain)
413 Операция — ++OpIndex
414 Вызывает RetargetOps.EmplaceAt(OpIndex,FIKRetargetSpeedPlantingOp::StaticStruct())
415 Объявляет — FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetMutablePtr<FIKRetargetOpBase>();
416 Вызывает Op->SetParentOpName(RunIKOpName)
417 Объявляет — FIKRetargetSpeedPlantingOpSettings* Settings = reinterpret_cast<FIKRetargetSpeedPlantingOpSettings*>(Op->GetSettings());
418 Перебор — for (URetargetChainSettings* Chain : ChainSettings_DEPRECATED)
420   Если (!ChainsWithIK.Contains(Chain->TargetChain))
422     Переходит к следующей итерации — continue;
425   Если (Chain->Settings.SpeedPlanting.SpeedCurveName != NAME_None)
427     Объявляет — FRetargetSpeedPlantingSettings ChainToPlant;
428     Записывает в ChainToPlant.TargetChainName значение Chain->TargetChain
429     Записывает в ChainToPlant.SpeedCurveName значение Chain->Settings.SpeedPlanting.SpeedCurveName
430     Вызывает Settings->ChainsToSpeedPlant.Add(ChainToPlant)
432     Записывает в Settings->SpeedThreshold значение Chain->Settings.SpeedPlanting.SpeedThreshold
433     Записывает в Settings->Stiffness значение Chain->Settings.SpeedPlanting.UnplantStiffness
440 Операция — ++OpIndex
441 Вызывает RetargetOps.EmplaceAt(OpIndex,FIKRetargetRunIKRigOp::StaticStruct())
442 Объявляет — FIKRetargetRunIKRigOp* Op = RetargetOps[OpIndex].GetMutablePtr<FIKRetargetRunIKRigOp>();
443 Вызывает Op->SetName(RunIKOpName)
444 Объявляет — FIKRetargetRunIKRigOpSettings* Settings = reinterpret_cast<FIKRetargetRunIKRigOpSettings*>(Op->GetSettings());
445 Записывает в Settings->IKRigAsset значение TargetIKRigAsset
450 Операция — ++OpIndex
451 Вызывает RetargetOps.EmplaceAt(OpIndex,FIKRetargetAlignPoleVectorOp::StaticStruct())
452 Объявляет — FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetMutablePtr<FIKRetargetOpBase>();
453 Объявляет — FIKRetargetAlignPoleVectorOpSettings* Settings = reinterpret_cast<FIKRetargetAlignPoleVectorOpSettings*>(Op->GetSettings());
454 Перебор — for (URetargetChainSettings* Chain : ChainSettings_DEPRECATED)
456   Если (Chain->Settings.FK.PoleVectorMatching > 0.0f)
458     Объявляет — FRetargetPoleVectorSettings ChainToAlign;
459     Записывает в ChainToAlign.bEnabled значение true
460     Записывает в ChainToAlign.TargetChainName значение Chain->TargetChain
461     Записывает в ChainToAlign.AlignAlpha значение Chain->Settings.FK.PoleVectorMatching
462     Записывает в ChainToAlign.MaintainOffset значение Chain->Settings.FK.PoleVectorMaintainOffset
463     Записывает в ChainToAlign.StaticAngularOffset значение Chain->Settings.FK.PoleVectorOffset
464     Вызывает Settings->ChainsToAlign.Add(ChainToAlign)
470 Вызывает RetargetOps.Append(OldPostOps)
472 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68052"></a>

## UIKRetargeter::PostLoadPutChainMappingInOps

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 475 · function

```
void UIKRetargeter::PostLoadPutChainMappingInOps()
```

AST с фрагментами · строки 475–510

```
478 Если (GetLinkerCustomVersion(FIKRigObjectVersion::GUID) >= FIKRigObjectVersion::OpsOwnChainMapping)
480   Завершает вызов без значения
483 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // NOTE: we go through all op types that have been upgraded to support a custom IK Rig asset and // copy the global chain mapping into the op's local chain mapping.
	// Later in PostLoad(), the op stack will be cleaned which gives each op a callback to regenerate it's per-chain settings TArray<FIKRetargetRunIKRigOp*> RunIKOps = GetAllRetargetOpsOfType<FIKRetargetRunIKRigOp>();
490 Перебор — for (FIKRetargetRunIKRigOp* Op : RunIKOps)
492   Записывает в Op->ChainMapping значение ChainMap_DEPRECATED
495 Объявляет — TArray<FIKRetargetFKChainsOp*> FKChainOps = GetAllRetargetOpsOfType<FIKRetargetFKChainsOp>();
496 Перебор — for (FIKRetargetFKChainsOp* Op : FKChainOps)
498   Записывает в Op->Settings.IKRigAsset значение TargetIKRigAsset
499   Записывает в Op->Settings.ChainMapping значение ChainMap_DEPRECATED
502 Объявляет — TArray<FIKRetargetAlignPoleVectorOp*> PoleVectorOps = GetAllRetargetOpsOfType<FIKRetargetAlignPoleVectorOp>();
503 Перебор — for (FIKRetargetAlignPoleVectorOp* Op : PoleVectorOps)
505   Записывает в Op->Settings.IKRigAsset значение TargetIKRigAsset
506   Записывает в Op->ChainMapping значение ChainMap_DEPRECATED
509 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68053"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 512 · function

```
void UIKRetargeter::PostLoadSplitIKChainsOp()
```

AST · строки 512–755

```
515 Если (GetLinkerCustomVersion(FIKRigObjectVersion::GUID) >= FIKRigObjectVersion::IKChainsOpSplitIntoSeparateOps)
517   Завершает вызов без значения
520 Объявляет — auto AllChainSettingsAtDefault = [](FIKRetargetIKChainsOp* InIKOp) { const FRetargetIKChainSettings DefaultSettings; for (const FRetargetIKChainSettings& Chain : InIKOp->Settings.ChainsToRetarget) { if (Chain != DefaultSettings) { return false; } } return true; };
533 Объявляет — auto CopySettingsToRunIKRigOp = [](FIKRetargetIKChainsOp& InIKOp, FIKRetargetRunIKRigOp& InRunIKRigOp) { for (const FRetargetIKChainSettings& CopyFromChain : InIKOp.Settings.ChainsToRetarget) { for (FIKRetargetRunIKRigChainSettings& CopyToChain : InRunIKRigOp.Settings.Chains) { if (CopyFromChain.TargetChainName != CopyToChain.TargetChainName) { continue; } // copy only the enable flag to this op CopyToChain.bEnableIK = CopyFromChain.EnableIK; } } };
550 Объявляет — auto UsingBlendToSource = [](FIKRetargetIKChainsOp* InIKOp) { for (const FRetargetIKChainSettings& Chain : InIKOp->Settings.ChainsToRetarget) { if (!FMath::IsNearlyEqual(Chain.BlendToSource, 0.0)) { return true; } } return false; };
562 Объявляет — auto CopySettingsToBlendToSourceOp = [](FIKRetargetIKChainsOp& InIKOp, FIKRetargetBlendToSourceOp& InNewOp) { for (const FRetargetIKChainSettings& CopyFromChain : InIKOp.Settings.ChainsToRetarget) { for (FIKRetargetBlendToSourceChainSettings& CopyToChain : InNewOp.Settings.Chains) { if (CopyFromChain.TargetChainName != CopyToChain.TargetChainName) { continue; } CopyToChain.BlendToSource = CopyFromChain.BlendToSource; CopyToChain.TranslationAlpha = CopyFromChain.BlendToSourceTranslation; CopyToChain.RotationAlpha = CopyFromChain.BlendToSourceRotation; CopyToChain.TranslationPerAxisAlpha = CopyFromChain.BlendToSourceWeights; CopyToChain.ApplyPelvisOffset = CopyFromChain.ApplyPelvisOffsetToSourceGoals; } } };
582 Объявляет — auto UsingStaticOffsets = [](FIKRetargetIKChainsOp* InIKOp) { for (const FRetargetIKChainSettings& Chain : InIKOp->Settings.ChainsToRetarget) { if (!Chain.StaticOffset.Equals(FVector::ZeroVector)) { return true; } if (!Chain.StaticLocalOffset.Equals(FVector::ZeroVector)) { return true; } if (!Chain.StaticRotationOffset.Equals(FRotator::ZeroRotator)) { return true; } } return false; };
602 Объявляет — auto CopySettingsToOffsetOp = [](FIKRetargetIKChainsOp& InIKOp, FIKRetargetOffsetGoalsOp& InNewOp) { for (const FRetargetIKChainSettings& CopyFromChain : InIKOp.Settings.ChainsToRetarget) { for (FIKRetargetOffsetGoalsChainSettings& CopyToChain : InNewOp.Settings.Chains) { if (CopyFromChain.TargetChainName != CopyToChain.TargetChainName) { continue; } // if any of the offsets on this chain are non-default, set alpha to 1 to enable them if (!CopyFromChain.StaticOffset.Equals(FVector::ZeroVector) || !CopyFromChain.StaticLocalOffset.Equals(FVector::ZeroVector) || !CopyFromChain.StaticRotationOffset.Equals(FRotator::ZeroRotator)) { CopyToChain.Alpha = 1.0; CopyToChain.GlobalTranslationOffset = CopyFromChain.StaticOffset; CopyToChain.LocalTranslationOffset = CopyFromChain.StaticLocalOffset; CopyToChain.LocalRotationOffset = CopyFromChain.StaticRotationOffset; } } } };
627 Объявляет — auto UsingScaling = [](FIKRetargetIKChainsOp* InIKOp) { for (const FRetargetIKChainSettings& Chain : InIKOp->Settings.ChainsToRetarget) { if (!FMath::IsNearlyEqual(Chain.ScaleVertical, 1.0)) { return true; } if (!FMath::IsNearlyEqual(Chain.Extension, 1.0)) { return true; } } return false; };
643 Объявляет — auto CopySettingsToScaleGoalsOp = [](FIKRetargetIKChainsOp& InIKOp, FIKRetargetScaleGoalsOp& InNewOp) { for (const FRetargetIKChainSettings& CopyFromChain : InIKOp.Settings.ChainsToRetarget) { for (FIKRetargetScaleGoalsChainSettings& CopyToChain : InNewOp.Settings.Chains) { if (CopyFromChain.TargetChainName != CopyToChain.TargetChainName) { continue; } CopyToChain.ScaleVertical = CopyFromChain.ScaleVertical; CopyToChain.ScaleAlongChain = CopyFromChain.Extension; } } };
660 Объявляет — auto RemoveOp = [this](FIKRetargetOpBase* InOp) { int32 OpIndex = GetIndexOfRetargetOp(InOp); if (OpIndex != INDEX_NONE) { RetargetOps.RemoveAt(OpIndex); } };
672 Объявляет — TArray<FIKRetargetRunIKRigOp*> RunIKRigOps = GetAllRetargetOpsOfType<FIKRetargetRunIKRigOp>();
673 Перебор — for (FIKRetargetRunIKRigOp* Op : RunIKRigOps)
675   Вызывает Op->RegenerateChainSettings()
680 Объявляет — TArray<FIKRetargetIKChainsOp*> IKChainOps = GetAllRetargetOpsOfType<FIKRetargetIKChainsOp>();
681 Перебор — for (FIKRetargetIKChainsOp* Op : IKChainOps)
683   Объявляет — FIKRetargetOpBase* ParentOp = GetRetargetOpByNameNonConst(Op->GetParentOpName());
684   Если (!ParentOp)
688     Переходит к следующей итерации — continue;
691   Если (ParentOp->GetType() != FIKRetargetRunIKRigOp::StaticStruct())
695     Переходит к следующей итерации — continue;
698   Объявляет — FIKRetargetRunIKRigOp* RunIKRigOp = reinterpret_cast<FIKRetargetRunIKRigOp*>(ParentOp);
701   Вызывает CopySettingsToRunIKRigOp(*Op, *RunIKRigOp)
705   Если (AllChainSettingsAtDefault(Op))
707     Переходит к следующей итерации — continue;
710   Объявляет — FIKRetargetOpBase* NextOpInStack = Op;
713   Если (UsingBlendToSource(Op))
715     Объявляет — FInstancedStruct& NewOpStruct = RetargetOps.InsertDefaulted_GetRef(GetIndexOfRetargetOp(NextOpInStack) + 1);
716     Вызывает NewOpStruct.InitializeAs<FIKRetargetBlendToSourceOp>()
717     Объявляет — FIKRetargetBlendToSourceOp& NewOp = NewOpStruct.GetMutable<FIKRetargetBlendToSourceOp>();
718     Вызывает NewOp.RegenerateChainSettings(ParentOp)
719     Вызывает CopySettingsToBlendToSourceOp(*Op, NewOp)
720     Вызывает NewOp.SetEnabled(Op->IsEnabled())
721     Записывает в NextOpInStack значение &NewOp
725   Если (UsingStaticOffsets(Op))
727     Объявляет — FInstancedStruct& NewOpStruct = RetargetOps.InsertDefaulted_GetRef(GetIndexOfRetargetOp(NextOpInStack) + 1);
728     Вызывает NewOpStruct.InitializeAs<FIKRetargetOffsetGoalsOp>()
729     Объявляет — FIKRetargetOffsetGoalsOp& NewOp = NewOpStruct.GetMutable<FIKRetargetOffsetGoalsOp>();
730     Вызывает NewOp.RegenerateChainSettings(ParentOp)
731     Вызывает CopySettingsToOffsetOp(*Op, NewOp)
732     Вызывает NewOp.SetEnabled(Op->IsEnabled())
733     Записывает в NextOpInStack значение &NewOp
737   Если (UsingScaling(Op))
739     Объявляет — FInstancedStruct& NewOpStruct = RetargetOps.InsertDefaulted_GetRef(GetIndexOfRetargetOp(NextOpInStack) + 1);
740     Вызывает NewOpStruct.InitializeAs<FIKRetargetScaleGoalsOp>()
741     Объявляет — FIKRetargetScaleGoalsOp& NewOp = NewOpStruct.GetMutable<FIKRetargetScaleGoalsOp>();
742     Вызывает NewOp.RegenerateChainSettings(ParentOp)
743     Вызывает CopySettingsToScaleGoalsOp(*Op, NewOp)
744     Вызывает NewOp.SetEnabled(Op->IsEnabled())
745     Записывает в NextOpInStack значение &NewOp
751 Перебор — for (FIKRetargetIKChainsOp* Op : IKChainOps)
753   Вызывает RemoveOp(Op)
```

<a id="sym-68054"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70302

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 521 · function

```
UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70302(FIKRetargetIKChainsOp* InIKOp)
```

Лямбда AST · строки 521–531

```
520 Захват лямбды — []
522 Объявляет — const FRetargetIKChainSettings DefaultSettings;
523 Перебор — for (const FRetargetIKChainSettings& Chain : InIKOp->Settings.ChainsToRetarget)
525   Если (Chain != DefaultSettings)
527     Возвращает false
530 Возвращает true
```

<a id="sym-68055"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70402

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 534 · function

```
UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70402(FIKRetargetIKChainsOp& InIKOp, FIKRetargetRunIKRigOp& InRunIKRigOp)
```

Лямбда AST · строки 534–548

```
533 Захват лямбды — []
535 Перебор — for (const FRetargetIKChainSettings& CopyFromChain : InIKOp.Settings.ChainsToRetarget)
537   Перебор — for (FIKRetargetRunIKRigChainSettings& CopyToChain : InRunIKRigOp.Settings.Chains)
539     Если (CopyFromChain.TargetChainName != CopyToChain.TargetChainName)
541       Переходит к следующей итерации — continue;
545     Записывает в CopyToChain.bEnableIK значение CopyFromChain.EnableIK
```

<a id="sym-68056"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70502

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 551 · function

```
UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70502(FIKRetargetIKChainsOp* InIKOp)
```

Лямбда AST · строки 551–560

```
550 Захват лямбды — []
552 Перебор — for (const FRetargetIKChainSettings& Chain : InIKOp->Settings.ChainsToRetarget)
554   Если (!FMath::IsNearlyEqual(Chain.BlendToSource, 0.0))
556     Возвращает true
559 Возвращает false
```

<a id="sym-68057"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70602

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 563 · function

```
UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70602(FIKRetargetIKChainsOp& InIKOp, FIKRetargetBlendToSourceOp& InNewOp)
```

Лямбда AST · строки 563–580

```
562 Захват лямбды — []
564 Перебор — for (const FRetargetIKChainSettings& CopyFromChain : InIKOp.Settings.ChainsToRetarget)
566   Перебор — for (FIKRetargetBlendToSourceChainSettings& CopyToChain : InNewOp.Settings.Chains)
568     Если (CopyFromChain.TargetChainName != CopyToChain.TargetChainName)
570       Переходит к следующей итерации — continue;
573     Записывает в CopyToChain.BlendToSource значение CopyFromChain.BlendToSource
574     Записывает в CopyToChain.TranslationAlpha значение CopyFromChain.BlendToSourceTranslation
575     Записывает в CopyToChain.RotationAlpha значение CopyFromChain.BlendToSourceRotation
576     Записывает в CopyToChain.TranslationPerAxisAlpha значение CopyFromChain.BlendToSourceWeights
577     Записывает в CopyToChain.ApplyPelvisOffset значение CopyFromChain.ApplyPelvisOffsetToSourceGoals
```

<a id="sym-68058"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70702

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 583 · function

```
UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70702(FIKRetargetIKChainsOp* InIKOp)
```

Лямбда AST · строки 583–600

```
582 Захват лямбды — []
584 Перебор — for (const FRetargetIKChainSettings& Chain : InIKOp->Settings.ChainsToRetarget)
586   Если (!Chain.StaticOffset.Equals(FVector::ZeroVector))
588     Возвращает true
590   Если (!Chain.StaticLocalOffset.Equals(FVector::ZeroVector))
592     Возвращает true
594   Если (!Chain.StaticRotationOffset.Equals(FRotator::ZeroRotator))
596     Возвращает true
599 Возвращает false
```

<a id="sym-68059"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70802

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 603 · function

```
UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70802(FIKRetargetIKChainsOp& InIKOp, FIKRetargetOffsetGoalsOp& InNewOp)
```

Лямбда AST · строки 603–625

```
602 Захват лямбды — []
604 Перебор — for (const FRetargetIKChainSettings& CopyFromChain : InIKOp.Settings.ChainsToRetarget)
606   Перебор — for (FIKRetargetOffsetGoalsChainSettings& CopyToChain : InNewOp.Settings.Chains)
608     Если (CopyFromChain.TargetChainName != CopyToChain.TargetChainName)
610       Переходит к следующей итерации — continue;
614     Если (!CopyFromChain.StaticOffset.Equals(FVector::ZeroVector) || !CopyFromChain.StaticLocalOffset.Equals(FVector::ZeroVector) || !CopyFromChain.StaticRotationOffset.Equals(FRotator::ZeroRotator))
618       Записывает в CopyToChain.Alpha значение 1.0
619       Записывает в CopyToChain.GlobalTranslationOffset значение CopyFromChain.StaticOffset
620       Записывает в CopyToChain.LocalTranslationOffset значение CopyFromChain.StaticLocalOffset
621       Записывает в CopyToChain.LocalRotationOffset значение CopyFromChain.StaticRotationOffset
```

<a id="sym-68060"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70902

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 628 · function

```
UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70902(FIKRetargetIKChainsOp* InIKOp)
```

Лямбда AST · строки 628–641

```
627 Захват лямбды — []
629 Перебор — for (const FRetargetIKChainSettings& Chain : InIKOp->Settings.ChainsToRetarget)
631   Если (!FMath::IsNearlyEqual(Chain.ScaleVertical, 1.0))
633     Возвращает true
635   Если (!FMath::IsNearlyEqual(Chain.Extension, 1.0))
637     Возвращает true
640 Возвращает false
```

<a id="sym-68061"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70a02

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 644 · function

```
UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70a02(FIKRetargetIKChainsOp& InIKOp, FIKRetargetScaleGoalsOp& InNewOp)
```

Лямбда AST · строки 644–658

```
643 Захват лямбды — []
645 Перебор — for (const FRetargetIKChainSettings& CopyFromChain : InIKOp.Settings.ChainsToRetarget)
647   Перебор — for (FIKRetargetScaleGoalsChainSettings& CopyToChain : InNewOp.Settings.Chains)
649     Если (CopyFromChain.TargetChainName != CopyToChain.TargetChainName)
651       Переходит к следующей итерации — continue;
654     Записывает в CopyToChain.ScaleVertical значение CopyFromChain.ScaleVertical
655     Записывает в CopyToChain.ScaleAlongChain значение CopyFromChain.Extension
```

<a id="sym-68062"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70b02

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 661 · function

```
UIKRetargeter::PostLoadSplitIKChainsOp::__anon3afe43d70b02(FIKRetargetOpBase* InOp)
```

Лямбда AST · строки 661–667

```
660 Захват лямбды — [this]
662 Объявляет — int32 OpIndex = GetIndexOfRetargetOp(InOp);
663 Если (OpIndex != INDEX_NONE)
665   Вызывает RetargetOps.RemoveAt(OpIndex)
```

<a id="sym-68063"></a>

## UIKRetargeter::PostLoadSplitOps

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 757 · function

```
void UIKRetargeter::PostLoadSplitOps()
```

AST с фрагментами · строки 757–796

```
759 Объявляет — TArray<int32> OpsToRemove;
760 Объявляет — TArray<FInstancedStruct> OpsToAdd;
762 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (int32 OpIndex = 0;
764 Операция — OpIndex < RetargetOps.Num()
764 Фрагмент с неоднозначным синтаксисом — OpIndex++)
766 Объявляет — FInstancedStruct& OpStruct = RetargetOps[OpIndex];
767 Объявляет — FIKRetargetOpBase* Op = OpStruct.GetMutablePtr<FIKRetargetOpBase>();
768 Если (Op)
770   Объявляет — TArray<FInstancedStruct> NewOps;
772   Если (Op->PostLoadSplitOp(NewOps))
774     Если (NewOps.Num() > 0)
777       Вызывает OpsToRemove.Add(OpIndex)
780       Вызывает OpsToAdd.Append(MoveTemp(NewOps))
782       Вызывает UE_LOGF(LogTemp, Log, "IK Retargeter: Op %ls split into %d new ops during PostLoad", *Op->GetName().ToString(), NewOps.Num())
788 Цикл — for (int32 i = OpsToRemove.Num() - 1; i >= 0; i--)
790   Вызывает RetargetOps.RemoveAt(OpsToRemove[i])
793 Вызывает RetargetOps.Append(OpsToAdd)
795 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68064"></a>

## UIKRetargeter::GetCleanAndUniqueOpName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 800 · function

```
FName UIKRetargeter::GetCleanAndUniqueOpName(const FName & InOpName,const int32 InIndexOfOp)
```

AST · строки 800–845

```
802 Объявляет — FName OutCleanedName = InOpName;
805 Если (InOpName == NAME_None)
807   Ветка препроцессора — #if WITH_EDITOR
808     Записывает в OutCleanedName значение RetargetOps[InIndexOfOp].GetPtr<FIKRetargetOpBase>()->GetDefaultName()
809     Ветка препроцессора — #else
810       Записывает в OutCleanedName значение FName("DefaultRetargetOpName")
814 Объявляет — auto OpNameInUse = [this](const FName InOpNameToCheck, int32 InOpIndexToIgnore) { for (int32 OpIndex=0; OpIndex<RetargetOps.Num(); ++OpIndex) { if (InOpIndexToIgnore != INDEX_NONE && OpIndex == InOpIndexToIgnore) { continue; } const FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetPtr<FIKRetargetOpBase>(); if (Op->GetName() == InOpNameToCheck) { return true; } } return false; };
832 Если (!OpNameInUse(OutCleanedName, InIndexOfOp))
834   Возвращает OutCleanedName
838 Объявляет — int32 Number = OutCleanedName.GetNumber() + 1;
839 Цикл с условием — while(OpNameInUse(FName(OutCleanedName, Number), InIndexOfOp))
841   Операция — Number++
844 Возвращает FName(OutCleanedName, Number)
```

<a id="sym-68065"></a>

## UIKRetargeter::GetCleanAndUniqueOpName::__anon3afe43d70c02

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 815 · function

```
UIKRetargeter::GetCleanAndUniqueOpName::__anon3afe43d70c02(const FName InOpNameToCheck, int32 InOpIndexToIgnore)
```

Лямбда AST · строки 815–830

```
814 Захват лямбды — [this]
816 Цикл — for (int32 OpIndex=0; OpIndex<RetargetOps.Num(); ++OpIndex)
818   Если (InOpIndexToIgnore != INDEX_NONE && OpIndex == InOpIndexToIgnore)
820     Переходит к следующей итерации — continue;
823   Объявляет — const FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetPtr<FIKRetargetOpBase>();
824   Если (Op->GetName() == InOpNameToCheck)
826     Возвращает true
829 Возвращает false
```

<a id="sym-68066"></a>

## UIKRetargeter::CleanRetargetPoses

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 847 · function

```
void UIKRetargeter::CleanRetargetPoses()
```

AST · строки 847–878

```
850 Если (CurrentSourceRetargetPose == NAME_None)
852   Записывает в CurrentSourceRetargetPose значение GetDefaultPoseName()
854 Если (CurrentTargetRetargetPose == NAME_None)
856   Записывает в CurrentTargetRetargetPose значение GetDefaultPoseName()
860 Если (!SourceRetargetPoses.Contains(GetDefaultPoseName()))
862   Вызывает SourceRetargetPoses.Emplace(GetDefaultPoseName())
864 Если (!TargetRetargetPoses.Contains(GetDefaultPoseName()))
866   Вызывает TargetRetargetPoses.Emplace(GetDefaultPoseName())
870 Если (!SourceRetargetPoses.Contains(CurrentSourceRetargetPose))
872   Записывает в CurrentSourceRetargetPose значение GetDefaultPoseName()
874 Если (!TargetRetargetPoses.Contains(CurrentTargetRetargetPose))
876   Записывает в CurrentTargetRetargetPose значение GetDefaultPoseName()
```

<a id="sym-68067"></a>

## UIKRetargeter::CleanOpStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 880 · function

```
void UIKRetargeter::CleanOpStack()
```

AST · строки 880–1046

```
882 Объявляет — auto GetNamesOfTopLevelOps = [this]() -> TArray<FName> { TArray<FName> NamesOfTopLevelOps; for (FInstancedStruct& OpStruct : RetargetOps) { const FIKRetargetOpBase& Op = OpStruct.Get<FIKRetargetOpBase>(); if (Op.GetParentOpName() == NAME_None) { NamesOfTopLevelOps.Add(Op.GetName()); } } return MoveTemp(NamesOfTopLevelOps); };
896 Объявляет — auto GetChildOpNames = [this](const int32 InOpIndex) -> TArray<FName> { TArray<FName> ChildrenNames; const FName InOpName = RetargetOps[InOpIndex].Get<FIKRetargetOpBase>().GetName(); for (FInstancedStruct& OpStruct : RetargetOps) { const FIKRetargetOpBase& Op = OpStruct.Get<FIKRetargetOpBase>(); if (Op.GetParentOpName() == InOpName) { ChildrenNames.Add(Op.GetName()); } } return MoveTemp(ChildrenNames); };
911 Объявляет — auto GetIndexOfOpByName = [this](const FName InOpName) -> int32 { for (int32 OpIndex=0; OpIndex<RetargetOps.Num(); ++OpIndex) { if (RetargetOps[OpIndex].Get<FIKRetargetOpBase>().GetName() == InOpName) { return OpIndex; } } return INDEX_NONE; };
924 Цикл — for (int32 OpIndex=0; OpIndex<RetargetOps.Num(); ++OpIndex)
926   Объявляет — FIKRetargetOpBase* Op = RetargetOps[OpIndex].GetMutablePtr<FIKRetargetOpBase>();
927   Объявляет — FName OldOpName = Op->GetName();
928   Объявляет — FName CleanedOpName = GetCleanAndUniqueOpName(OldOpName, OpIndex);
929   Вызывает Op->SetName(CleanedOpName)
932   Если (OldOpName != NAME_None)
934     Перебор — for (FInstancedStruct& OpStruct : RetargetOps)
936       Объявляет — FIKRetargetOpBase& OtherOp = OpStruct.GetMutable<FIKRetargetOpBase>();
937       Если (OtherOp.GetParentOpName() == OldOpName)
939         Вызывает OtherOp.SetParentOpName(CleanedOpName)
946 Перебор — for (FInstancedStruct& OpStruct : RetargetOps)
948   Объявляет — FIKRetargetOpBase& Op = OpStruct.GetMutable<FIKRetargetOpBase>();
949   Объявляет — const UScriptStruct* ParentType = Op.GetParentOpType();
950   Если (ParentType == nullptr)
953     Переходит к следующей итерации — continue;
956   Если (GetIndexOfOpByName(Op.GetParentOpName()) != INDEX_NONE)
959     Переходит к следующей итерации — continue;
964   Перебор — for (FInstancedStruct& OtherOpStruct : RetargetOps)
966     Если (OtherOpStruct.GetScriptStruct() == ParentType)
968       Объявляет — const FIKRetargetOpBase& OtherOp = OtherOpStruct.Get<FIKRetargetOpBase>();
969       Вызывает Op.SetParentOpName(OtherOp.GetName())
970       Выходит из ближайшего цикла или switch — break;
982 Объявляет — TArray<FName> TopLevelOpsNames = GetNamesOfTopLevelOps();
983 Объявляет — TArray<FName> CorrectedOpOrder;
984 Перебор — for (const FName TopLevelOpName : TopLevelOpsNames)
986   Объявляет — const int32 OpIndex = GetIndexOfOpByName(TopLevelOpName);
987   Вызывает CorrectedOpOrder.Append(GetChildOpNames(OpIndex))
988   Вызывает CorrectedOpOrder.Add(TopLevelOpName)
992 Объявляет — TArray<FInstancedStruct> TempOps = MoveTemp(RetargetOps);
993 Перебор — for (const FName& NameOfNextOpToAdd : CorrectedOpOrder)
995   Перебор — for (FInstancedStruct& TempOpStruct : TempOps)
997     Если (!TempOpStruct.IsValid())
999       Переходит к следующей итерации — continue;
1002     Объявляет — FIKRetargetOpBase* TempOp = TempOpStruct.GetMutablePtr<FIKRetargetOpBase>();
1003     Если (TempOp->GetName() == NameOfNextOpToAdd)
1005       Вызывает RetargetOps.Add(MoveTemp(TempOpStruct))
1006       Выходит из ближайшего цикла или switch — break;
1013 Перебор — for (FInstancedStruct& OpStruct : RetargetOps)
1015   Объявляет — FIKRetargetOpBase& Op = OpStruct.GetMutable<FIKRetargetOpBase>();
1016   Объявляет — FRetargetChainMapping* ChainMapping = Op.GetChainMapping();
1017   Если (ChainMapping == nullptr)
1019     Переходит к следующей итерации — continue;
1021   Объявляет — const UIKRigDefinition* SourceIKRig = GetIKRig(ERetargetSourceOrTarget::Source);
1022   Объявляет — const UIKRigDefinition* TargetIKRig = Op.GetCustomTargetIKRig();
1023   Если (TargetIKRig == nullptr)
1025     Если (const FIKRetargetOpBase* ParentOp = GetRetargetOpByName(Op.GetParentOpName()))
1027       Записывает в TargetIKRig значение ParentOp->GetCustomTargetIKRig()
1030   Вызывает ChainMapping->ReinitializeWithIKRigs(SourceIKRig, TargetIKRig)
1034 Перебор — for (FInstancedStruct& OpStruct : RetargetOps)
1036   Объявляет — FIKRetargetOpBase& Op = OpStruct.GetMutable<FIKRetargetOpBase>();
1037   Вызывает Op.OnReinitPropertyEdited(nullptr)
1039   Если (const FIKRetargetOpBase* ParentOp = GetRetargetOpByName(Op.GetParentOpName()))
1041     Вызывает Op.OnParentReinitPropertyEdited(*ParentOp,nullptr)
1045 Вызывает ensureAlwaysMsgf(RetargetOps.Num() == TempOps.Num(), TEXT("Retarget ops were lost during cleaning."))
```

<a id="sym-68068"></a>

## UIKRetargeter::CleanOpStack::__anon3afe43d70d02

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 883 · function

```
TArray<FName> UIKRetargeter::CleanOpStack::__anon3afe43d70d02()
```

Лямбда AST · строки 883–894

```
882 Захват лямбды — [this]
884 Объявляет — TArray<FName> NamesOfTopLevelOps;
885 Перебор — for (FInstancedStruct& OpStruct : RetargetOps)
887   Объявляет — const FIKRetargetOpBase& Op = OpStruct.Get<FIKRetargetOpBase>();
888   Если (Op.GetParentOpName() == NAME_None)
890     Вызывает NamesOfTopLevelOps.Add(Op.GetName())
893 Возвращает MoveTemp(NamesOfTopLevelOps)
```

<a id="sym-68069"></a>

## UIKRetargeter::CleanOpStack::__anon3afe43d70e02

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 897 · function

```
TArray<FName> UIKRetargeter::CleanOpStack::__anon3afe43d70e02(const int32 InOpIndex)
```

Лямбда AST · строки 897–909

```
896 Захват лямбды — [this]
898 Объявляет — TArray<FName> ChildrenNames;
899 Объявляет — const FName InOpName = RetargetOps[InOpIndex].Get<FIKRetargetOpBase>().GetName();
900 Перебор — for (FInstancedStruct& OpStruct : RetargetOps)
902   Объявляет — const FIKRetargetOpBase& Op = OpStruct.Get<FIKRetargetOpBase>();
903   Если (Op.GetParentOpName() == InOpName)
905     Вызывает ChildrenNames.Add(Op.GetName())
908 Возвращает MoveTemp(ChildrenNames)
```

<a id="sym-68070"></a>

## UIKRetargeter::CleanOpStack::__anon3afe43d70f02

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 912 · function

```
int32 UIKRetargeter::CleanOpStack::__anon3afe43d70f02(const FName InOpName)
```

Лямбда AST · строки 912–921

```
911 Захват лямбды — [this]
913 Цикл — for (int32 OpIndex=0; OpIndex<RetargetOps.Num(); ++OpIndex)
915   Если (RetargetOps[OpIndex].Get<FIKRetargetOpBase>().GetName() == InOpName)
917     Возвращает OpIndex
920 Возвращает INDEX_NONE
```

<a id="sym-68071"></a>

## UIKRetargeter::PostLoadOpStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1048 · function

```
void UIKRetargeter::PostLoadOpStack()
```

AST · строки 1048–1067

```
1051 Объявляет — const FIKRigObjectVersion::Type CustomVersion = static_cast<FIKRigObjectVersion::Type>(GetLinkerCustomVersion(FIKRigObjectVersion::GUID));
1052 Перебор — for (FInstancedStruct& OpStruct : RetargetOps)
1054   Объявляет — FIKRetargetOpBase& Op = OpStruct.GetMutable<FIKRetargetOpBase>();
1055   Вызывает Op.PostLoad(CustomVersion)
1061   Если (CustomVersion >= FIKRigObjectVersion::ModularRetargeterOps && CustomVersion < FIKRigObjectVersion::EnabledStateMovedFromOpToOpSettings)
1064     Записывает в Op.GetSettings()->bEnabled значение Op.GetDeprecatedEnabledState()
```

<a id="sym-68072"></a>

## UIKRetargeter::DeclareConstructClasses

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1071 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UIKRetargeter::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 1071–1075

```
1073 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
1074 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(URetargetChainSettings::StaticClass()))
```

<a id="sym-68073"></a>

## FIKRetargetPose::GetDeltaRotationForBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1079 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FQuat FIKRetargetPose::GetDeltaRotationForBone(const FName BoneName) const
```

AST · строки 1079–1083

```
1081 Объявляет — const FQuat* BoneRotationOffset = BoneRotationOffsets.Find(BoneName);
1082 Возвращает BoneRotationOffset != nullptr ? *BoneRotationOffset : FQuat::Identity
```

<a id="sym-68074"></a>

## FIKRetargetPose::SetDeltaRotationForBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1085 · function

```
void FIKRetargetPose::SetDeltaRotationForBone(FName BoneName,const FQuat & RotationDelta)
```

AST · строки 1085–1098

```
1087 Вызывает IncrementVersion()
1089 Объявляет — FQuat* RotOffset = BoneRotationOffsets.Find(BoneName);
1090 Если (RotOffset == nullptr)
1093   Вызывает BoneRotationOffsets.Emplace(BoneName, RotationDelta)
1094   Завершает вызов без значения
1097 Записывает в *RotOffset значение RotationDelta
```

<a id="sym-68075"></a>

## FIKRetargetPose::GetRootTranslationDelta

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1100 · function

```
FVector FIKRetargetPose::GetRootTranslationDelta() const
```

AST · строки 1100–1103

```
1102 Возвращает RootTranslationOffset
```

<a id="sym-68076"></a>

## FIKRetargetPose::SetRootTranslationDelta

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1105 · function

```
void FIKRetargetPose::SetRootTranslationDelta(const FVector & TranslationDelta)
```

AST · строки 1105–1113

```
1107 Вызывает IncrementVersion()
1109 Записывает в RootTranslationOffset значение TranslationDelta
1111 Записывает в RootTranslationOffset.X значение 0.0f
1112 Записывает в RootTranslationOffset.Y значение 0.0f
```

<a id="sym-68077"></a>

## FIKRetargetPose::AddToRootTranslationDelta

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1115 · function

```
void FIKRetargetPose::AddToRootTranslationDelta(const FVector & TranslateDelta)
```

AST · строки 1115–1123

```
1117 Вызывает IncrementVersion()
1119 Обновляет RootTranslationOffset операцией += с TranslateDelta
1121 Записывает в RootTranslationOffset.X значение 0.0f
1122 Записывает в RootTranslationOffset.Y значение 0.0f
```

<a id="sym-68078"></a>

## FIKRetargetPose::SortHierarchically

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1125 · function

```
void FIKRetargetPose::SortHierarchically(const FIKRigSkeleton & Skeleton)
```

AST · строки 1125–1133

```
1129 Вызывает BoneRotationOffsets.KeySort([Skeleton](FName A, FName B) { return Skeleton.GetBoneIndexFromName(A) > Skeleton.GetBoneIndexFromName(B); })
```

<a id="sym-68079"></a>

## FIKRetargetPose::SortHierarchically::__anon3afe43d71002

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1130 · function

```
FIKRetargetPose::SortHierarchically::__anon3afe43d71002(FName A, FName B)
```

Лямбда AST · строки 1130–1132

```
1129 Захват лямбды — [Skeleton]
1131 Возвращает Skeleton.GetBoneIndexFromName(A) > Skeleton.GetBoneIndexFromName(B)
```

<a id="sym-68080"></a>

## UIKRetargeter::GetRetargetOpByName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1135 · function

```
const FIKRetargetOpBase * UIKRetargeter::GetRetargetOpByName(const FName & InOpName) const
```

AST · строки 1135–1147

```
1137 Перебор — for (const FInstancedStruct& OpStruct : RetargetOps)
1139   Объявляет — const FIKRetargetOpBase* Op = OpStruct.GetPtr<FIKRetargetOpBase>();
1140   Если (Op->GetName() == InOpName)
1142     Возвращает Op
1146 Возвращает nullptr
```

<a id="sym-68081"></a>

## UIKRetargeter::GetRetargetOpByNameNonConst

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1149 · function

```
FIKRetargetOpBase * UIKRetargeter::GetRetargetOpByNameNonConst(const FName & InOpName)
```

AST · строки 1149–1152

```
1151 Возвращает const_cast<FIKRetargetOpBase*>(GetRetargetOpByName(InOpName))
```

<a id="sym-68082"></a>

## UIKRetargeter::GetIndexOfRetargetOp

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1154 · function

```
int32 UIKRetargeter::GetIndexOfRetargetOp(const FIKRetargetOpBase * InOp) const
```

AST · строки 1154–1167

```
1156 Цикл — for (int32 OpIndex=0; OpIndex < RetargetOps.Num(); OpIndex++)
1158   Объявляет — const FInstancedStruct& OpStruct = RetargetOps[OpIndex];
1159   Объявляет — const FIKRetargetOpBase* Op = OpStruct.GetPtr<FIKRetargetOpBase>();
1160   Если (Op==InOp)
1162     Возвращает OpIndex
1166 Возвращает INDEX_NONE
```

<a id="sym-68083"></a>

## UIKRetargeter::GetCurrentRetargetPose

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1169 · function

```
const FIKRetargetPose * UIKRetargeter::GetCurrentRetargetPose(const ERetargetSourceOrTarget & SourceOrTarget) const
```

AST · строки 1169–1172

```
1171 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? &SourceRetargetPoses[CurrentSourceRetargetPose] : &TargetRetargetPoses[CurrentTargetRetargetPose]
```

<a id="sym-68084"></a>

## UIKRetargeter::GetCurrentRetargetPoseName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1174 · function

```
FName UIKRetargeter::GetCurrentRetargetPoseName(const ERetargetSourceOrTarget & SourceOrTarget) const
```

AST · строки 1174–1177

```
1176 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? CurrentSourceRetargetPose : CurrentTargetRetargetPose
```

<a id="sym-68085"></a>

## UIKRetargeter::GetRetargetPoseByName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1179 · function

```
const FIKRetargetPose * UIKRetargeter::GetRetargetPoseByName(const ERetargetSourceOrTarget & SourceOrTarget,const FName PoseName) const
```

AST · строки 1179–1184

```
1183 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? SourceRetargetPoses.Find(PoseName) : TargetRetargetPoses.Find(PoseName)
```

<a id="sym-68086"></a>

## UIKRetargeter::GetDefaultPoseName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1186 · function

```
const FName UIKRetargeter::GetDefaultPoseName()
```

AST · строки 1186–1190

```
1188 Объявляет — static const FName DefaultPoseName = "Default Pose";
1189 Возвращает DefaultPoseName
```

<a id="sym-68087"></a>

## UIKRetargeter::GetCurrentProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1192 · function

```
const FRetargetProfile * UIKRetargeter::GetCurrentProfile() const
```

Возвращает результат GetProfileByName с аргументами CurrentProfile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1192–1195

```
1194 Возвращает GetProfileByName(CurrentProfile)
```

<a id="sym-68088"></a>

## UIKRetargeter::GetProfileByName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1197 · function

```
const FRetargetProfile * UIKRetargeter::GetProfileByName(const FName & ProfileName) const
```

Возвращает результат Profiles.Find с аргументами ProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1197–1200

```
1199 Возвращает Profiles.Find(ProfileName)
```

<a id="sym-68089"></a>

## UIKRetargeter::GetOverrideSetsToApply

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1202 · function

```
const TArray<FName> & UIKRetargeter::GetOverrideSetsToApply() const
```

Границы Ctags · строки 1202–1215

```
1204 Вызывает OverridesToApply.Reset()
1206 Перебор — for (const TTuple<FName, FRetargetOverrideSet>& OverrideEntry : OverrideSets)
1208   Если (OverrideEntry.Value.bActiveByDefault)
1210     Вызывает OverridesToApply.AddUnique(OverrideEntry.Key)
1214 Возвращает OverridesToApply
```

<a id="sym-68090"></a>

## UIKRetargeter::GetOverrideSetByName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1217 · function

```
const FRetargetOverrideSet * UIKRetargeter::GetOverrideSetByName(const FName & OverrideName) const
```

Возвращает результат OverrideSets.Find с аргументами OverrideName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1217–1220

```
1219 Возвращает OverrideSets.Find(OverrideName)
```

<a id="sym-68091"></a>

## UIKRetargeter::GetChainMapByName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1226 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TObjectPtr<URetargetChainSettings> UIKRetargeter::GetChainMapByName(const FName & TargetChainName) const
```

AST · строки 1226–1235

```
1228 Объявляет — const TObjectPtr<URetargetChainSettings>* AllChainMapSettings = ChainSettings_DEPRECATED.FindByPredicate( [TargetChainName](const TObjectPtr<URetargetChainSettings>& AllChainMapSettings) { return AllChainMapSettings->TargetChain == TargetChainName; });
1234 Возвращает !AllChainMapSettings ? nullptr : AllChainMapSettings->Get()
```

<a id="sym-68092"></a>

## UIKRetargeter::GetChainMapByName::__anon3afe43d71102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1230 · function

```
UIKRetargeter::GetChainMapByName::__anon3afe43d71102(const TObjectPtr<URetargetChainSettings>& AllChainMapSettings)
```

Лямбда AST · строки 1230–1232

```
1229 Захват лямбды — [TargetChainName]
1231 Возвращает AllChainMapSettings->TargetChain == TargetChainName
```

<a id="sym-68093"></a>

## UIKRetargeter::GetChainSettingsByName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1237 · function

```
const FTargetChainSettings * UIKRetargeter::GetChainSettingsByName(const FName & TargetChainName) const
```

AST · строки 1237–1246

```
1239 Объявляет — const TObjectPtr<URetargetChainSettings> AllChainMaps = GetChainMapByName(TargetChainName);
1240 Если (AllChainMaps)
1242   Возвращает &AllChainMaps->Settings
1245 Возвращает nullptr
```

<a id="sym-68094"></a>

## UIKRetargeter::GetChainUsingGoalFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1248 · function

```
FTargetChainSettings UIKRetargeter::GetChainUsingGoalFromRetargetAsset(const UIKRetargeter * RetargetAsset,const FName IKGoalName)
```

AST · строки 1248–1284

```
1252 Объявляет — FTargetChainSettings EmptySettings;
1254 Если (!RetargetAsset)
1256   Возвращает EmptySettings
1259 Объявляет — const UIKRigDefinition* IKRig = RetargetAsset->GetIKRig(ERetargetSourceOrTarget::Target);
1260 Если (!IKRig)
1262   Возвращает EmptySettings
1265 Объявляет — const TArray<FBoneChain>& RetargetChains = IKRig->GetRetargetChains();
1266 Объявляет — const FBoneChain* ChainWithGoal = nullptr;
1267 Перебор — for (const FBoneChain& RetargetChain : RetargetChains)
1269   Если (RetargetChain.IKGoalName == IKGoalName)
1271     Записывает в ChainWithGoal значение &RetargetChain
1272     Выходит из ближайшего цикла или switch — break;
1276 Если (!ChainWithGoal)
1278   Возвращает EmptySettings
1282 Объявляет — const FTargetChainSettings* ChainSettings = RetargetAsset->GetChainSettingsByName(ChainWithGoal->ChainName);
1283 Возвращает ChainSettings ? *ChainSettings : EmptySettings
```

<a id="sym-68095"></a>

## UIKRetargeter::GetChainSettingsFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1286 · function

```
FTargetChainSettings UIKRetargeter::GetChainSettingsFromRetargetAsset(const UIKRetargeter * RetargetAsset,const FName TargetChainName,const FName OptionalProfileName)
```

AST · строки 1286–1321

```
1291 Объявляет — FTargetChainSettings OutSettings;
1293 Если (!RetargetAsset)
1295   Возвращает OutSettings
1299 Если (OptionalProfileName != NAME_None)
1301   Если (const FRetargetProfile* RetargetProfile = RetargetAsset->GetProfileByName(OptionalProfileName))
1303     Если (const FTargetChainSettings* ProfileChainSettings = RetargetProfile->ChainSettings.Find(TargetChainName))
1305       Возвращает *ProfileChainSettings
1310   Возвращает OutSettings
1314 Если (const FTargetChainSettings* AssetChainSettings = RetargetAsset->GetChainSettingsByName(TargetChainName))
1316   Возвращает *AssetChainSettings
1320 Возвращает OutSettings
```

<a id="sym-68096"></a>

## UIKRetargeter::GetChainSettingsFromRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1323 · function

```
FTargetChainSettings UIKRetargeter::GetChainSettingsFromRetargetProfile(FRetargetProfile & RetargetProfile,const FName TargetChainName)
```

Возвращает результат RetargetProfile.ChainSettings.FindOrAdd с аргументами TargetChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1323–1328

```
1327 Возвращает RetargetProfile.ChainSettings.FindOrAdd(TargetChainName)
```

<a id="sym-68097"></a>

## UIKRetargeter::GetRootSettingsFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1330 · function

```
void UIKRetargeter::GetRootSettingsFromRetargetAsset(const UIKRetargeter * RetargetAsset,const FName OptionalProfileName,FTargetRootSettings & OutSettings)
```

AST · строки 1330–1360

```
1335 Если (!RetargetAsset)
1337   Записывает в OutSettings значение FTargetRootSettings()
1338   Завершает вызов без значения
1342 Если (OptionalProfileName != NAME_None)
1344   Если (const FRetargetProfile* RetargetProfile = RetargetAsset->GetProfileByName(OptionalProfileName))
1346     Если (RetargetProfile->bApplyRootSettings)
1348       Записывает в OutSettings значение RetargetProfile->RootSettings
1349       Завершает вызов без значения
1354   Записывает в OutSettings значение FTargetRootSettings()
1355   Завершает вызов без значения
1359 Записывает в OutSettings значение RetargetAsset->GetRootSettingsUObject()->Settings
```

<a id="sym-68098"></a>

## UIKRetargeter::GetRootSettingsFromRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1362 · function

```
FTargetRootSettings UIKRetargeter::GetRootSettingsFromRetargetProfile(FRetargetProfile & RetargetProfile)
```

AST · строки 1362–1365

```
1364 Возвращает RetargetProfile.RootSettings
```

<a id="sym-68099"></a>

## UIKRetargeter::GetGlobalSettingsFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1367 · function

```
void UIKRetargeter::GetGlobalSettingsFromRetargetAsset(const UIKRetargeter * RetargetAsset,const FName OptionalProfileName,FRetargetGlobalSettings & OutSettings)
```

AST · строки 1367–1397

```
1372 Если (!RetargetAsset)
1374   Записывает в OutSettings значение FRetargetGlobalSettings()
1375   Завершает вызов без значения
1379 Если (OptionalProfileName != NAME_None)
1381   Если (const FRetargetProfile* RetargetProfile = RetargetAsset->GetProfileByName(OptionalProfileName))
1383     Если (RetargetProfile->bApplyGlobalSettings)
1385       Записывает в OutSettings значение RetargetProfile->GlobalSettings
1386       Завершает вызов без значения
1391   Записывает в OutSettings значение FRetargetGlobalSettings()
1392   Завершает вызов без значения
1396 Записывает в OutSettings значение RetargetAsset->GetGlobalSettings()
```

<a id="sym-68100"></a>

## UIKRetargeter::GetGlobalSettingsFromRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1399 · function

```
FRetargetGlobalSettings UIKRetargeter::GetGlobalSettingsFromRetargetProfile(FRetargetProfile & RetargetProfile)
```

AST · строки 1399–1402

```
1401 Возвращает RetargetProfile.GlobalSettings
```

<a id="sym-68101"></a>

## UIKRetargeter::SetGlobalSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1404 · function

```
void UIKRetargeter::SetGlobalSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FRetargetGlobalSettings & GlobalSettings)
```

AST · строки 1404–1410

```
1408 Записывает в RetargetProfile.GlobalSettings значение GlobalSettings
1409 Записывает в RetargetProfile.bApplyGlobalSettings значение true
```

<a id="sym-68102"></a>

## UIKRetargeter::SetRootSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1412 · function

```
void UIKRetargeter::SetRootSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetRootSettings & RootSettings)
```

AST · строки 1412–1418

```
1416 Записывает в RetargetProfile.RootSettings значение RootSettings
1417 Записывает в RetargetProfile.bApplyRootSettings значение true
```

<a id="sym-68103"></a>

## UIKRetargeter::SetChainSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1420 · function

```
void UIKRetargeter::SetChainSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetChainSettings & ChainSettings,const FName TargetChainName)
```

AST · строки 1420–1427

```
1425 Вызывает RetargetProfile.ChainSettings.Add(TargetChainName, ChainSettings)
1426 Записывает в RetargetProfile.bApplyChainSettings значение true
```

<a id="sym-68104"></a>

## UIKRetargeter::SetChainFKSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1429 · function

```
void UIKRetargeter::SetChainFKSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetChainFKSettings & FKSettings,const FName TargetChainName)
```

AST · строки 1429–1437

```
1434 Объявляет — FTargetChainSettings& ChainSettings = RetargetProfile.ChainSettings.FindOrAdd(TargetChainName);
1435 Записывает в ChainSettings.FK значение FKSettings
1436 Записывает в RetargetProfile.bApplyChainSettings значение true
```

<a id="sym-68105"></a>

## UIKRetargeter::SetChainIKSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1439 · function

```
void UIKRetargeter::SetChainIKSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetChainIKSettings & IKSettings,const FName TargetChainName)
```

AST · строки 1439–1447

```
1444 Объявляет — FTargetChainSettings& ChainSettings = RetargetProfile.ChainSettings.FindOrAdd(TargetChainName);
1445 Записывает в ChainSettings.IK значение IKSettings
1446 Записывает в RetargetProfile.bApplyChainSettings значение true
```

<a id="sym-68106"></a>

## UIKRetargeter::SetChainSpeedPlantSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/IKRetargeter.cpp, строка 1449 · function

```
void UIKRetargeter::SetChainSpeedPlantSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetChainSpeedPlantSettings & SpeedPlantSettings,const FName TargetChainName)
```

AST · строки 1449–1457

```
1454 Объявляет — FTargetChainSettings& ChainSettings = RetargetProfile.ChainSettings.FindOrAdd(TargetChainName);
1455 Записывает в ChainSettings.SpeedPlanting значение SpeedPlantSettings
1456 Записывает в RetargetProfile.bApplyChainSettings значение true
```

<a id="sym-68107"></a>

## FIKRetargetAdditivePoseOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 9 · function

```
const UClass * FIKRetargetAdditivePoseOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetAdditivePoseController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает UIKRetargetAdditivePoseController::StaticClass()
```

<a id="sym-68108"></a>

## FIKRetargetAdditivePoseOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 14 · function

```
void FIKRetargetAdditivePoseOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 14–23

```
17 Объявляет — static TArray<FName> PropertiesToIgnore = {};
18 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetAdditivePoseOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68109"></a>

## FIKRetargetAdditivePoseOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 25 · function

```
bool FIKRetargetAdditivePoseOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 25–35

```
32 Записывает в bIsInitialized значение true
33 Записывает в PelvisBoneName значение InProcessor.GetPelvisBone(ERetargetSourceOrTarget::Target, ERetargetOpsToSearch::ProcessorOps)
34 Возвращает true
```

<a id="sym-68110"></a>

## FIKRetargetAdditivePoseOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 37 · function

```
void FIKRetargetAdditivePoseOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Передаёт управление ApplyAdditivePose с аргументами InProcessor, OutTargetGlobalPose. Сам вызов записан как отдельная инструкция.

AST · строки 37–44

```
43 Вызывает ApplyAdditivePose(InProcessor, OutTargetGlobalPose)
```

<a id="sym-68111"></a>

## FIKRetargetAdditivePoseOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 46 · function

```
FIKRetargetOpSettingsBase * FIKRetargetAdditivePoseOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 46–49

```
48 Возвращает &Settings
```

<a id="sym-68112"></a>

## FIKRetargetAdditivePoseOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 51 · function

```
const UScriptStruct * FIKRetargetAdditivePoseOp::GetSettingsType() const
```

Возвращает результат FIKRetargetAdditivePoseOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FIKRetargetAdditivePoseOpSettings::StaticStruct()
```

<a id="sym-68113"></a>

## FIKRetargetAdditivePoseOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 56 · function

```
const UScriptStruct * FIKRetargetAdditivePoseOp::GetType() const
```

Возвращает результат FIKRetargetAdditivePoseOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FIKRetargetAdditivePoseOp::StaticStruct()
```

<a id="sym-68114"></a>

## FIKRetargetAdditivePoseOp::ApplyAdditivePose

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 61 · function

```
void FIKRetargetAdditivePoseOp::ApplyAdditivePose(FIKRetargetProcessor & InProcessor,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 61–123

```
66 Объявляет — const UIKRetargeter* RetargetAsset = InProcessor.GetRetargetAsset();
67 Объявляет — const FIKRetargetPose* RetargetPose = RetargetAsset->GetRetargetPoseByName(ERetargetSourceOrTarget::Target, Settings.PoseToApply);
68 Если (!RetargetPose)
70   Завершает вызов без значения
73 Объявляет — const FRetargetSkeleton& TargetSkeleton = InProcessor.GetSkeleton(ERetargetSourceOrTarget::Target);
76 Объявляет — const int32 PelvisBoneIndex = TargetSkeleton.FindBoneIndexByName(PelvisBoneName);
77 Если (PelvisBoneIndex != INDEX_NONE)
79   Объявляет — FTransform PelvisTransform = OutTargetGlobalPose[PelvisBoneIndex];
80   Вызывает PelvisTransform.AddToTranslation(RetargetPose->GetRootTranslationDelta())
81   Вызывает TargetSkeleton.SetGlobalTransformAndUpdateChildren(PelvisBoneIndex, PelvisTransform, OutTargetGlobalPose)
91 Перебор — for (const TTuple<FName, FQuat>& BoneDelta : RetargetPose->GetAllDeltaRotations())
93   Объявляет — const int32 BoneIndex = TargetSkeleton.FindBoneIndexByName(BoneDelta.Key);
94   Если (BoneIndex == INDEX_NONE)
98     Переходит к следующей итерации — continue;
102   Объявляет — FTransform LocalTransform = TargetSkeleton.GetLocalTransformOfSingleBone(BoneIndex, OutTargetGlobalPose);
105   Объявляет — FQuat DeltaRotation = BoneDelta.Value;
106   Если (!FMath::IsNearlyEqual(Settings.Alpha, 1.0))
108     Записывает в DeltaRotation значение FQuat::FastLerp(FQuat::Identity, DeltaRotation, Settings.Alpha)
109     Вызывает DeltaRotation.Normalize()
111   Вызывает LocalTransform.SetRotation(LocalTransform.GetRotation() * DeltaRotation)
114   Объявляет — FTransform ParentGlobalTransform = FTransform::Identity;
115   Объявляет — const int32 ParentIndex = TargetSkeleton.ParentIndices[BoneIndex];
116   Если (ParentIndex != INDEX_NONE)
118     Записывает в ParentGlobalTransform значение OutTargetGlobalPose[ParentIndex]
120   Объявляет — FTransform GlobalTransform = LocalTransform * ParentGlobalTransform;
121   Вызывает TargetSkeleton.SetGlobalTransformAndUpdateChildren(BoneIndex, GlobalTransform, OutTargetGlobalPose)
```

<a id="sym-68115"></a>

## UIKRetargetAdditivePoseController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 125 · function

```
FIKRetargetAdditivePoseOpSettings UIKRetargetAdditivePoseController::GetSettings()
```

AST · строки 125–128

```
127 Возвращает *reinterpret_cast<FIKRetargetAdditivePoseOpSettings*>(OpSettingsToControl)
```

<a id="sym-68116"></a>

## UIKRetargetAdditivePoseController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AdditivePoseOp.cpp, строка 130 · function

```
void UIKRetargetAdditivePoseController::SetSettings(FIKRetargetAdditivePoseOpSettings InSettings)
```

AST · строки 130–133

```
132 Вызывает reinterpret_cast<FIKRetargetAdditivePoseOpSettings*>(OpSettingsToControl)->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68117"></a>

## FPoleVectorMatcher::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 14 · function

```
bool FPoleVectorMatcher::Initialize(const FRetargetPoleVectorSettings * InSettings,const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FRetargetSkeleton & InSourceSkeleton,const FRetargetSkeleton & InTargetSkeleton)
```

AST · строки 14–52

```
21 Записывает в Settings значение InSettings
22 Записывает в SourceBoneChain значение &InSourceBoneChain
23 Записывает в TargetBoneChain значение &InTargetBoneChain
25 Объявляет — const TArray<FTransform>& SourceRetargetPose = InSourceSkeleton.RetargetPoses.GetGlobalRetargetPose();
26 Объявляет — const TArray<FTransform>& TargetRetargetPose = InTargetSkeleton.RetargetPoses.GetGlobalRetargetPose();
28 Записывает в SourcePoleAxis значение CalculateBestPoleAxisForChain(SourceBoneChain->BoneIndices, SourceRetargetPose)
29 Записывает в TargetPoleAxis значение CalculateBestPoleAxisForChain(TargetBoneChain->BoneIndices, TargetRetargetPose)
31 Объявляет — const FVector SourcePoleVector = CalculatePoleVector(SourcePoleAxis, SourceBoneChain->BoneIndices, SourceRetargetPose);
32 Объявляет — const FVector TargetPoleVector = CalculatePoleVector(TargetPoleAxis, TargetBoneChain->BoneIndices, TargetRetargetPose);
34 Записывает в TargetToSourceAngularOffsetAtRefPose значение static_cast<float>(FMath::Acos(FVector::DotProduct(TargetPoleVector, SourcePoleVector)))
37 Объявляет — TArray<int32> AllChildrenIndices;
38 Вызывает InTargetSkeleton.GetChildrenIndicesRecursive(TargetBoneChain->BoneIndices[0],AllChildrenIndices)
39 Объявляет — TArray<int32> ChildrenOfEndIndices = {TargetBoneChain->BoneIndices.Last()};
40 Вызывает InTargetSkeleton.GetChildrenIndicesRecursive(TargetBoneChain->BoneIndices.Last(),ChildrenOfEndIndices)
41 Вызывает AllChildrenWithinChain.Reset()
42 Перебор — for (int32 ChildIndex : AllChildrenIndices)
44   Если (ChildrenOfEndIndices.Contains(ChildIndex))
46     Переходит к следующей итерации — continue;
48   Вызывает AllChildrenWithinChain.Add(ChildIndex)
51 Возвращает true
```

<a id="sym-68118"></a>

## FPoleVectorMatcher::MatchPoleVector

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 54 · function

```
void FPoleVectorMatcher::MatchPoleVector(const TArray<FTransform> & SourceGlobalPose,const FRetargetSkeleton & TargetSkeleton,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 54–99

```
59 Объявляет — const bool bIsMatchingPoleVector = Settings->AlignAlpha > UE_KINDA_SMALL_NUMBER;
60 Объявляет — const bool bIsOffsetingPoleVector = !FMath::IsNearlyZero(Settings->StaticAngularOffset);
61 Если (!(bIsMatchingPoleVector || bIsOffsetingPoleVector))
63   Завершает вызов без значения
67 Объявляет — TArray<FTransform> AllChildrenInputLocalTransforms = TargetSkeleton.GetLocalTransformsOfMultipleBones(AllChildrenWithinChain, OutTargetGlobalPose);
70 Объявляет — const FVector TargetChainAxisNorm = GetChainAxisNormalized(TargetBoneChain->BoneIndices, OutTargetGlobalPose);
73 Объявляет — FQuat MatchingRotation = FQuat::Identity;
74 Если (bIsMatchingPoleVector)
76   Объявляет — const FVector SourcePoleVector = CalculatePoleVector(SourcePoleAxis, SourceBoneChain->BoneIndices, SourceGlobalPose);
77   Объявляет — const FVector TargetPoleVector = CalculatePoleVector(TargetPoleAxis, TargetBoneChain->BoneIndices, OutTargetGlobalPose);
79   Объявляет — const float RotateTargetToSource = static_cast<float>(FMath::Acos(FVector::DotProduct(SourcePoleVector, TargetPoleVector)));
80   Объявляет — const float MatchPoleAngle = RotateTargetToSource - (Settings->MaintainOffset ? TargetToSourceAngularOffsetAtRefPose : 0);
82   Записывает в MatchingRotation значение FQuat(TargetChainAxisNorm, MatchPoleAngle)
83   Записывает в MatchingRotation значение FQuat::FastLerp(FQuat::Identity, MatchingRotation, Settings->AlignAlpha).GetNormalized()
87 Объявляет — FQuat OffsetRotation = FQuat::Identity;
88 Если (bIsOffsetingPoleVector)
90   Записывает в OffsetRotation значение FQuat(TargetChainAxisNorm,FMath::DegreesToRadians(Settings->StaticAngularOffset))
94 Объявляет — FTransform& BaseOfChain = OutTargetGlobalPose[TargetBoneChain->BoneIndices[0]];
95 Вызывает BaseOfChain.SetRotation(MatchingRotation * OffsetRotation * BaseOfChain.GetRotation())
98 Вызывает TargetSkeleton.UpdateGlobalTransformsOfMultipleBones(AllChildrenWithinChain, AllChildrenInputLocalTransforms,OutTargetGlobalPose)
```

<a id="sym-68119"></a>

## FPoleVectorMatcher::CalculateBestPoleAxisForChain

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 101 · function

```
EAxis::Type FPoleVectorMatcher::CalculateBestPoleAxisForChain(const TArray<int32> & InBoneIndices,const TArray<FTransform> & InGlobalPose)
```

AST · строки 101–120

```
105 Вызывает check(!InBoneIndices.IsEmpty())
107 Объявляет — TArray<EAxis::Type> PreferredAxes;
111 Если (InBoneIndices.Num() == 1)
113   Возвращает EAxis::Y
116 Объявляет — const FVector ChainOrigin = InGlobalPose[InBoneIndices[0]].GetLocation();
117 Объявляет — const FVector ChainAxisNormal = (InGlobalPose[InBoneIndices.Last()].GetLocation() - ChainOrigin).GetSafeNormal();
118 Объявляет — const EAxis::Type MostDifferentAxis = GetMostDifferentAxis(InGlobalPose[InBoneIndices[0]], ChainAxisNormal);
119 Возвращает MostDifferentAxis
```

<a id="sym-68120"></a>

## FPoleVectorMatcher::CalculatePoleVector

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 122 · function

```
FVector FPoleVectorMatcher::CalculatePoleVector(const EAxis::Type & PoleAxis,const TArray<int32> & BoneIndices,const TArray<FTransform> & GlobalPose)
```

AST с фрагментами · строки 122–133

```
127 Вызывает check(!BoneIndices.IsEmpty())
129 Объявляет — const FVector ChainNormal = GetChainAxisNormalized(BoneIndices, GlobalPose);
130 Объявляет — const FVector UnitPoleAxis = GlobalPose[BoneIndices[0]].GetUnitAxis(PoleAxis);
131 Объявляет — const FVector PoleVector = FVector::VectorPlaneProject(UnitPoleAxis, ChainNormal);
132 Возвращает PoleVector.GetSafeNormal()
```

<a id="sym-68121"></a>

## FPoleVectorMatcher::GetMostDifferentAxis

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 135 · function

```
EAxis::Type FPoleVectorMatcher::GetMostDifferentAxis(const FTransform & Transform,const FVector & InNormal)
```

AST · строки 135–154

```
139 Объявляет — float MostDifferentDot = 2.0f;
140 Объявляет — EAxis::Type MostDifferentAxis = EAxis::Y;
141 Объявляет — const TArray<EAxis::Type> CardinalAxes = {EAxis::X, EAxis::Y, EAxis::Z};
142 Перебор — for (const EAxis::Type Axis : CardinalAxes)
144   Объявляет — const FVector AxisVector = Transform.GetUnitAxis(Axis);
145   Объявляет — const float AbsAxisDotNormal = static_cast<float>(FMath::Abs(FVector::DotProduct(AxisVector, InNormal)));
146   Если (AbsAxisDotNormal < MostDifferentDot)
148     Записывает в MostDifferentDot значение AbsAxisDotNormal
149     Записывает в MostDifferentAxis значение Axis
153 Возвращает MostDifferentAxis
```

<a id="sym-68122"></a>

## FPoleVectorMatcher::GetChainAxisNormalized

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 156 · function

```
FVector FPoleVectorMatcher::GetChainAxisNormalized(const TArray<int32> & BoneIndices,const TArray<FTransform> & GlobalPose)
```

AST · строки 156–163

```
160 Объявляет — const FVector ChainOrigin = GlobalPose[BoneIndices[0]].GetLocation();
161 Объявляет — const FVector ChainAxis = GlobalPose[BoneIndices.Last()].GetLocation() - ChainOrigin;
162 Возвращает ChainAxis.GetSafeNormal()
```

<a id="sym-68123"></a>

## FRetargetPoleVectorSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 165 · function

```
bool FRetargetPoleVectorSettings::operator ==(const FRetargetPoleVectorSettings & Other) const
```

AST · строки 165–171

```
167 Возвращает bEnabled == Other.bEnabled && FMath::IsNearlyEqualByULP(AlignAlpha,Other.AlignAlpha) && FMath::IsNearlyEqualByULP(StaticAngularOffset, Other.StaticAngularOffset) && MaintainOffset == Other.MaintainOffset
```

<a id="sym-68124"></a>

## FIKRetargetAlignPoleVectorOpSettings::MergePoleVectorSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 173 · function

```
void FIKRetargetAlignPoleVectorOpSettings::MergePoleVectorSettings(const FRetargetPoleVectorSettings & InSettingsToMerge)
```

AST · строки 173–184

```
175 Перебор — for (FRetargetPoleVectorSettings& ChainToAlign : ChainsToAlign)
177   Если (ChainToAlign.TargetChainName == InSettingsToMerge.TargetChainName)
179     Записывает в ChainToAlign значение InSettingsToMerge
180     Завершает вызов без значения
183 Вызывает ChainsToAlign.Add(InSettingsToMerge)
```

<a id="sym-68125"></a>

## FIKRetargetAlignPoleVectorOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 186 · function

```
const UClass * FIKRetargetAlignPoleVectorOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetAlignPoleVectorController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает UIKRetargetAlignPoleVectorController::StaticClass()
```

<a id="sym-68126"></a>

## FIKRetargetAlignPoleVectorOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 191 · function

```
void FIKRetargetAlignPoleVectorOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 191–204

```
194 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetAlignPoleVectorOpSettings, ChainsToAlign)};
195 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetAlignPoleVectorOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
202 Объявляет — const FIKRetargetAlignPoleVectorOpSettings* NewSettings = reinterpret_cast<const FIKRetargetAlignPoleVectorOpSettings*>(InSettingsToCopyFrom);
203 Вызывает IKRetargetOpUtils::CopyChainSettingsAtRuntime(NewSettings->ChainsToAlign, ChainsToAlign)
```

<a id="sym-68127"></a>

## FIKRetargetAlignPoleVectorOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 206 · function

```
bool FIKRetargetAlignPoleVectorOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 206–271

```
213 Записывает в bIsInitialized значение false
215 Вызывает PoleVectorMatchers.Reset()
218 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
219 Перебор — for (const FRetargetPoleVectorSettings& ChainSettings : Settings.ChainsToAlign)
221   Если (!ChainSettings.bEnabled)
223     Переходит к следующей итерации — continue;
226   Объявляет — const FResolvedBoneChain* TargetBoneChain = BoneChains.GetResolvedBoneChainByName( ChainSettings.TargetChainName, ERetargetSourceOrTarget::Target, Settings.IKRigAsset);
230   Если (TargetBoneChain == nullptr)
232     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("PoleVectorOpMissingChain", "Align Pole Vector Op: chain data is out of sync with IK Rig. Missing target chain, '{0}."), FText::FromName(ChainSettings.TargetChainName)))
235     Переходит к следующей итерации — continue;
239   Объявляет — const FName SourceChainName = ChainMapping.GetChainMappedTo(ChainSettings.TargetChainName, ERetargetSourceOrTarget::Target);
240   Объявляет — const FResolvedBoneChain* SourceBoneChain = BoneChains.GetResolvedBoneChainByName(SourceChainName, ERetargetSourceOrTarget::Source);
241   Если (SourceBoneChain == nullptr)
243     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("PoleVectorOpMissingSource", "Align Pole Vector Op: missing source chain. Cannot align a pole vector without a source chain, '{0}."), FText::FromName(ChainSettings.TargetChainName)))
246     Переходит к следующей итерации — continue;
250   Объявляет — FPoleVectorMatcher PoleVectorMatcher;
251   Объявляет — const bool bPoleVectorMatcherInitialized = PoleVectorMatcher.Initialize( &ChainSettings, *SourceBoneChain, *TargetBoneChain, InSourceSkeleton, InTargetSkeleton);
257   Если (!bPoleVectorMatcherInitialized)
259     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("PoleVectorOpFailedInit", "Align Pole Vector Op: failed to initialize pole matching for chain, '{0}', on Skeletal Mesh: '{1}'"), FText::FromName(ChainSettings.TargetChainName), FText::FromString(InTargetSkeleton.SkeletalMesh->GetName())))
262     Возвращает false
266   Вызывает PoleVectorMatchers.Add(PoleVectorMatcher)
269 Записывает в bIsInitialized значение !PoleVectorMatchers.IsEmpty()
270 Возвращает bIsInitialized
```

<a id="sym-68128"></a>

## FIKRetargetAlignPoleVectorOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 273 · function

```
void FIKRetargetAlignPoleVectorOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 273–284

```
279 Объявляет — const FTargetSkeleton& TargetSkeleton = InProcessor.GetTargetSkeleton();
280 Перебор — for (FPoleVectorMatcher& PoleVectorMatcher : PoleVectorMatchers)
282   Вызывает PoleVectorMatcher.MatchPoleVector(InSourceGlobalPose, TargetSkeleton, OutTargetGlobalPose)
```

<a id="sym-68129"></a>

## FIKRetargetAlignPoleVectorOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 286 · function

```
void FIKRetargetAlignPoleVectorOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

AST · строки 286–296

```
289 Объявляет — const UIKRigDefinition* SourceIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Source);
290 Объявляет — const UIKRigDefinition* TargetIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Target);
291 Вызывает ApplyIKRigs(SourceIKRig, TargetIKRig)
294 Объявляет — static bool bForceRemap = true;
295 Вызывает ChainMapping.AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
```

<a id="sym-68130"></a>

## FIKRetargetAlignPoleVectorOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 298 · function

```
void FIKRetargetAlignPoleVectorOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

AST · строки 298–313

```
304 Объявляет — const bool bAssignedSource = SourceOrTarget == ERetargetSourceOrTarget::Source;
305 Объявляет — const UIKRigDefinition* SourceIKRig = bAssignedSource ? InIKRig : ChainMapping.GetIKRig(ERetargetSourceOrTarget::Source);
306 Объявляет — const bool bAssignedTarget = SourceOrTarget == ERetargetSourceOrTarget::Target;
307 Объявляет — const UIKRigDefinition* TargetIKRig = bAssignedTarget ? InIKRig : ChainMapping.GetIKRig(ERetargetSourceOrTarget::Target);
308 Вызывает ApplyIKRigs(SourceIKRig, TargetIKRig)
311 Объявляет — static bool bForceRemap = false;
312 Вызывает ChainMapping.AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
```

<a id="sym-68131"></a>

## FIKRetargetAlignPoleVectorOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 315 · function

```
FIKRetargetOpSettingsBase * FIKRetargetAlignPoleVectorOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 315–318

```
317 Возвращает &Settings
```

<a id="sym-68132"></a>

## FIKRetargetAlignPoleVectorOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 320 · function

```
const UScriptStruct * FIKRetargetAlignPoleVectorOp::GetSettingsType() const
```

Возвращает результат FIKRetargetAlignPoleVectorOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает FIKRetargetAlignPoleVectorOpSettings::StaticStruct()
```

<a id="sym-68133"></a>

## FIKRetargetAlignPoleVectorOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 325 · function

```
const UScriptStruct * FIKRetargetAlignPoleVectorOp::GetType() const
```

Возвращает результат FIKRetargetAlignPoleVectorOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает FIKRetargetAlignPoleVectorOp::StaticStruct()
```

<a id="sym-68134"></a>

## FIKRetargetAlignPoleVectorOp::GetCustomTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 330 · function

```
const UIKRigDefinition * FIKRetargetAlignPoleVectorOp::GetCustomTargetIKRig() const
```

AST · строки 330–333

```
332 Возвращает Settings.IKRigAsset
```

<a id="sym-68135"></a>

## FIKRetargetAlignPoleVectorOp::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 335 · function

```
FRetargetChainMapping * FIKRetargetAlignPoleVectorOp::GetChainMapping()
```

Применяет унарный оператор & к ChainMapping и возвращает результат.

AST · строки 335–338

```
337 Возвращает &ChainMapping
```

<a id="sym-68136"></a>

## FIKRetargetAlignPoleVectorOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 340 · function

```
void FIKRetargetAlignPoleVectorOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

AST · строки 340–349

```
342 Перебор — for (FRetargetPoleVectorSettings& ChainSettings : Settings.ChainsToAlign)
344   Если (ChainSettings.TargetChainName == InOldChainName)
346     Записывает в ChainSettings.TargetChainName значение InNewChainName
```

<a id="sym-68137"></a>

## FIKRetargetAlignPoleVectorOp::OnReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 351 · function

```
void FIKRetargetAlignPoleVectorOp::OnReinitPropertyEdited(const FPropertyChangedEvent * InPropertyChangedEvent)
```

AST · строки 351–356

```
353 Объявляет — const UIKRigDefinition* SourceIKRig = ChainMapping.GetIKRig(ERetargetSourceOrTarget::Source);
354 Объявляет — const UIKRigDefinition* TargetIKRig = Settings.IKRigAsset;
355 Вызывает ApplyIKRigs(SourceIKRig, TargetIKRig)
```

<a id="sym-68138"></a>

## FIKRetargetAlignPoleVectorOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 359 · function

```
FText FIKRetargetAlignPoleVectorOp::GetWarningMessage() const
```

AST · строки 359–367

```
361 Если (!bIsInitialized && Settings.ChainsToAlign.IsEmpty())
363   Возвращает LOCTEXT("NoChainsAssigned", "Not initialized. No chains assigned.")
366 Возвращает FIKRetargetOpBase::GetWarningMessage()
```

<a id="sym-68139"></a>

## FIKRetargetAlignPoleVectorOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 369 · function

```
void FIKRetargetAlignPoleVectorOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.ChainsToAlign, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.ChainsToAlign, InChainName)
```

<a id="sym-68140"></a>

## FIKRetargetAlignPoleVectorOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 374 · function

```
bool FIKRetargetAlignPoleVectorOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.ChainsToAlign, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.ChainsToAlign, InChainName)
```

<a id="sym-68141"></a>

## FIKRetargetAlignPoleVectorOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 379 · function

```
uint8 * FIKRetargetAlignPoleVectorOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.ChainsToAlign, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.ChainsToAlign, InChainName)
```

<a id="sym-68142"></a>

## FIKRetargetAlignPoleVectorOp::ApplyIKRigs

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 385 · function

```
void FIKRetargetAlignPoleVectorOp::ApplyIKRigs(const UIKRigDefinition * InSourceIKRig,const UIKRigDefinition * InTargetIKRig)
```

AST · строки 385–431

```
388 Записывает в Settings.IKRigAsset значение InTargetIKRig
391 Вызывает ChainMapping.ReinitializeWithIKRigs(InSourceIKRig, InTargetIKRig)
394 Если (!ChainMapping.IsReady())
397   Завершает вызов без значения
401 Объявляет — const TArray<FBoneChain>& AllTargetChains = Settings.IKRigAsset->GetRetargetChains();
402 Объявляет — TArray<FName> RequiredTargetChains;
403 Перебор — for (const FBoneChain& ChainToRetarget : AllTargetChains)
405   Вызывает RequiredTargetChains.Add(ChainToRetarget.ChainName)
409 Вызывает Settings.ChainsToAlign.RemoveAll([&RequiredTargetChains](const FRetargetPoleVectorSettings& InChainSettings) { return !RequiredTargetChains.Contains(InChainSettings.TargetChainName); })
415 Перебор — for (const FName RequiredTargetChain : RequiredTargetChains)
417   Объявляет — bool bFound = false;
418   Перебор — for (const FRetargetPoleVectorSettings& ChainToAlign : Settings.ChainsToAlign)
420     Если (ChainToAlign.TargetChainName == RequiredTargetChain)
422       Записывает в bFound значение true
423       Выходит из ближайшего цикла или switch — break;
426   Если (!bFound)
428     Вызывает Settings.ChainsToAlign.Emplace(RequiredTargetChain)
```

<a id="sym-68143"></a>

## FIKRetargetAlignPoleVectorOp::ApplyIKRigs::__anon603672fa0102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 410 · function

```
FIKRetargetAlignPoleVectorOp::ApplyIKRigs::__anon603672fa0102(const FRetargetPoleVectorSettings& InChainSettings)
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — [&RequiredTargetChains]
411 Возвращает !RequiredTargetChains.Contains(InChainSettings.TargetChainName)
```

<a id="sym-68144"></a>

## UIKRetargetAlignPoleVectorController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 433 · function

```
FIKRetargetAlignPoleVectorOpSettings UIKRetargetAlignPoleVectorController::GetSettings()
```

AST · строки 433–436

```
435 Возвращает *reinterpret_cast<FIKRetargetAlignPoleVectorOpSettings*>(OpSettingsToControl)
```

<a id="sym-68145"></a>

## UIKRetargetAlignPoleVectorController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/AlignPoleVectorOp.cpp, строка 438 · function

```
void UIKRetargetAlignPoleVectorController::SetSettings(FIKRetargetAlignPoleVectorOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68146"></a>

## FIKRetargetBlendToSourceChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 15 · function

```
bool FIKRetargetBlendToSourceChainSettings::operator ==(const FIKRetargetBlendToSourceChainSettings & Other) const
```

AST · строки 15–20

```
17 Возвращает FMath::IsNearlyEqualByULP(BlendToSource, Other.BlendToSource) && FMath::IsNearlyEqualByULP(ApplyPelvisOffset, Other.ApplyPelvisOffset) && TranslationPerAxisAlpha.Equals(Other.TranslationPerAxisAlpha)
```

<a id="sym-68147"></a>

## FIKRetargetBlendToSourceOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 22 · function

```
const UClass * FIKRetargetBlendToSourceOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetBlendToSourceController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UIKRetargetBlendToSourceController::StaticClass()
```

<a id="sym-68148"></a>

## FIKRetargetBlendToSourceOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 27 · function

```
void FIKRetargetBlendToSourceOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 27–40

```
30 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetBlendToSourceOpSettings, Chains)};
31 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetBlendToSourceOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
38 Объявляет — const FIKRetargetBlendToSourceOpSettings* NewSettings = reinterpret_cast<const FIKRetargetBlendToSourceOpSettings*>(InSettingsToCopyFrom);
39 Вызывает IKRetargetOpUtils::CopyChainSettingsAtRuntime(NewSettings->Chains, Chains)
```

<a id="sym-68149"></a>

## FIKChainToBlend::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 42 · function

```
void FIKChainToBlend::Run(FIKRigGoalContainer & InGoalContainer,const TArray<FTransform> & InSourceGlobalPose,const FIKRetargetBlendToSourceOpSettings & InOpSettings,const FIKRetargetPelvisMotionOp * InPelvisMotionOp) const
```

AST · строки 42–114

```
48 Если (Settings->BlendToSource <= UE_KINDA_SMALL_NUMBER)
50   Завершает вызов без значения
53 Если (InOpSettings.Alpha <= UE_KINDA_SMALL_NUMBER)
55   Завершает вызов без значения
58 Объявляет — FIKRigGoal* Goal = InGoalContainer.FindGoalByName(TargetBoneChain->IKGoalName);
59 Если (!ensure(Goal))
61   Завершает вызов без значения
65 Объявляет — const double FinalPositionAlpha = Settings->BlendToSource * Settings->TranslationAlpha * InOpSettings.Alpha;
66 Если (FinalPositionAlpha > UE_KINDA_SMALL_NUMBER)
69   Объявляет — const int32 SourceEndBoneIndex = SourceBoneChain->BoneIndices.Last();
70   Объявляет — FVector SourceLocation = InSourceGlobalPose[SourceEndBoneIndex].GetLocation();
71   Если (InPelvisMotionOp && Settings->ApplyPelvisOffset > UE_KINDA_SMALL_NUMBER)
73     Объявляет — const FVector WeightedPelvisOffset = InPelvisMotionOp->GetPelvisTranslationOffset() * InPelvisMotionOp->GetAffectIKWeightAsVector();
74     Обновляет SourceLocation операцией += с WeightedPelvisOffset * Settings->ApplyPelvisOffset
78   Объявляет — const FVector PerAxisWeight = FinalPositionAlpha * Settings->TranslationPerAxisAlpha;
79   Объявляет — FVector& GoalPosition = Goal->Position;
80   Записывает в GoalPosition.X значение FMath::Lerp(GoalPosition.X, SourceLocation.X, PerAxisWeight.X)
81   Записывает в GoalPosition.Y значение FMath::Lerp(GoalPosition.Y, SourceLocation.Y, PerAxisWeight.Y)
82   Записывает в GoalPosition.Z значение FMath::Lerp(GoalPosition.Z, SourceLocation.Z, PerAxisWeight.Z)
86 Объявляет — const double FinalRotationAlpha = InOpSettings.Alpha * Settings->RotationAlpha * Settings->BlendToSource;
87 Если (FinalRotationAlpha > UE_KINDA_SMALL_NUMBER)
90   Объявляет — const int32 SourceEndBoneIndex = SourceBoneChain->BoneIndices.Last();
91   Объявляет — const FTransform& InitialSourceEndGlobal = SourceBoneChain->RefPoseGlobalTransforms.Last();
92   Объявляет — const FTransform& InitialTargetEndGlobal = TargetBoneChain->RefPoseGlobalTransforms.Last();
93   Объявляет — const FTransform& CurrentSourceEndGlobal = InSourceGlobalPose[SourceEndBoneIndex];
96   Объявляет — const FQuat CurrentSourceEndRotation = CurrentSourceEndGlobal.GetRotation();
97   Объявляет — const FQuat SourceDeltaRotation = (CurrentSourceEndRotation * InitialSourceEndGlobal.GetRotation().Inverse()).GetNormalized();
98   Объявляет — FQuat NewGoalRotation = SourceDeltaRotation * InitialTargetEndGlobal.GetRotation();
101   Записывает в NewGoalRotation значение FQuat::FastLerp(Goal->Rotation.Quaternion(), NewGoalRotation, FinalRotationAlpha)
102   Вызывает NewGoalRotation.Normalize()
105   Записывает в Goal->Rotation значение NewGoalRotation.Rotator()
108 Ветка препроцессора — #if WITH_EDITOR
110   Записывает в DebugOutputGoal значение FTransform(Goal->Rotation.Quaternion(), Goal->Position)
111   Записывает в DebugSourceGoal значение InSourceGlobalPose[SourceBoneChain->BoneIndices.Last()]
```

<a id="sym-68150"></a>

## FIKChainToBlend::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 117 · function

```
void FIKChainToBlend::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InComponentTransform,const double InDrawSize) const
```

AST · строки 117–151

```
119 Объявляет — const FTransform Source = DebugSourceGoal * InComponentTransform;
120 Объявляет — const FTransform Output = DebugOutputGoal * InComponentTransform;
122 Вызывает DrawWireSphere( InPDI, Source, FLinearColor::Blue, InDrawSize * 0.5f, 12, SDPG_MAX, 0.0f, 0.001f, false)
133 Вызывает DrawWireSphere( InPDI, Output, FLinearColor::Yellow, InDrawSize, 12, SDPG_MAX, 0.0f, 0.001f, false)
144 Вызывает DrawDashedLine( InPDI, Source.GetLocation(), Output.GetLocation(), FLinearColor::Black, 1.0f, SDPG_MAX)
```

<a id="sym-68151"></a>

## FIKRetargetBlendToSourceOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 154 · function

```
bool FIKRetargetBlendToSourceOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 154–193

```
161 Записывает в bIsInitialized значение false
164 Вызывает ChainsToBlend.Reset()
165 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
166 Объявляет — const FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
167 Перебор — for (FIKRetargetBlendToSourceChainSettings& ChainSettings : Settings.Chains)
169   Объявляет — FName TargetChainName = ChainSettings.TargetChainName;
170   Объявляет — const FResolvedBoneChain* SourceBoneChain = nullptr;
171   Объявляет — const FResolvedBoneChain* TargetBoneChain = nullptr;
172   Если (!FIKRetargetRunIKRigOp::ValidateIKChain( TargetChainName, GoalContainer, BoneChains, this, InParentOp, InLog, SourceBoneChain /*out*/, TargetBoneChain /*out*/))
182     Переходит к следующей итерации — continue;
185   Вызывает ChainsToBlend.Emplace(*SourceBoneChain, *TargetBoneChain, ChainSettings)
189 Записывает в PelvisMotionOp значение InProcessor.GetFirstRetargetOpOfType<FIKRetargetPelvisMotionOp>()
191 Записывает в bIsInitialized значение true
192 Возвращает true
```

<a id="sym-68152"></a>

## FIKRetargetBlendToSourceOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 195 · function

```
void FIKRetargetBlendToSourceOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 195–211

```
201 Если (Settings.Alpha <= UE_KINDA_SMALL_NUMBER)
203   Завершает вызов без значения
206 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
207 Перебор — for (const FIKChainToBlend& Chain : ChainsToBlend)
209   Вызывает Chain.Run(GoalContainer, InSourceGlobalPose, Settings, PelvisMotionOp)
```

<a id="sym-68153"></a>

## FIKRetargetBlendToSourceOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 213 · function

```
FIKRetargetOpSettingsBase * FIKRetargetBlendToSourceOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 213–216

```
215 Возвращает &Settings
```

<a id="sym-68154"></a>

## FIKRetargetBlendToSourceOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 218 · function

```
const UScriptStruct * FIKRetargetBlendToSourceOp::GetSettingsType() const
```

Возвращает результат FIKRetargetBlendToSourceOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает FIKRetargetBlendToSourceOpSettings::StaticStruct()
```

<a id="sym-68155"></a>

## FIKRetargetBlendToSourceOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 223 · function

```
const UScriptStruct * FIKRetargetBlendToSourceOp::GetType() const
```

Возвращает результат FIKRetargetBlendToSourceOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает FIKRetargetBlendToSourceOp::StaticStruct()
```

<a id="sym-68156"></a>

## FIKRetargetBlendToSourceOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 228 · function

```
const UScriptStruct * FIKRetargetBlendToSourceOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-68157"></a>

## FIKRetargetBlendToSourceOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 233 · function

```
void FIKRetargetBlendToSourceOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68158"></a>

## FIKRetargetBlendToSourceOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 238 · function

```
void FIKRetargetBlendToSourceOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 238–244

```
243 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68159"></a>

## FIKRetargetBlendToSourceOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 246 · function

```
void FIKRetargetBlendToSourceOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

Передаёт управление IKRetargetOpUtils::OnRetargetChainRenamed с аргументами Settings.Chains, InOldChainName, InNewChainName. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает IKRetargetOpUtils::OnRetargetChainRenamed(Settings.Chains, InOldChainName, InNewChainName)
```

<a id="sym-68160"></a>

## FIKRetargetBlendToSourceOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 251 · function

```
void FIKRetargetBlendToSourceOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

Передаёт управление RegenerateChainSettings с аргументами &InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 251–256

```
255 Вызывает RegenerateChainSettings(&InParentOp)
```

<a id="sym-68161"></a>

## FIKRetargetBlendToSourceOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 258 · function

```
void FIKRetargetBlendToSourceOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

AST · строки 258–264

```
261 Объявляет — constexpr bool bSkipUnmappedChains = false;
262 Объявляет — constexpr bool bSkipNonIKChains = true;
263 Вызывает IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig(Settings.Chains, InParentOp, bSkipUnmappedChains, bSkipNonIKChains)
```

<a id="sym-68162"></a>

## UIKRetargetBlendToSourceController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 266 · function

```
FIKRetargetBlendToSourceOpSettings UIKRetargetBlendToSourceController::GetSettings()
```

AST · строки 266–269

```
268 Возвращает *reinterpret_cast<FIKRetargetBlendToSourceOpSettings*>(OpSettingsToControl)
```

<a id="sym-68163"></a>

## UIKRetargetBlendToSourceController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 271 · function

```
void UIKRetargetBlendToSourceController::SetSettings(FIKRetargetBlendToSourceOpSettings InSettings)
```

AST · строки 271–274

```
273 Вызывает reinterpret_cast<FIKRetargetBlendToSourceOpSettings*>(OpSettingsToControl)->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68164"></a>

## FIKRetargetBlendToSourceOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 277 · function

```
void FIKRetargetBlendToSourceOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 277–288

```
284 Перебор — for (const FIKChainToBlend& Chain : ChainsToBlend)
286   Вызывает Chain.DebugDraw(InPDI, InComponentTransform, Settings.DebugDrawSize)
```

<a id="sym-68165"></a>

## FIKRetargetBlendToSourceOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 290 · function

```
void FIKRetargetBlendToSourceOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.Chains, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.Chains, InChainName)
```

<a id="sym-68166"></a>

## FIKRetargetBlendToSourceOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 295 · function

```
bool FIKRetargetBlendToSourceOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.Chains, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.Chains, InChainName)
```

<a id="sym-68167"></a>

## FIKRetargetBlendToSourceOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/BlendToSourceOp.cpp, строка 300 · function

```
uint8 * FIKRetargetBlendToSourceOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.Chains, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.Chains, InChainName)
```

<a id="sym-68168"></a>

## FIKRetargetCopyBasePoseOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 13 · function

```
const UClass * FIKRetargetCopyBasePoseOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetCopyBasePoseController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает UIKRetargetCopyBasePoseController::StaticClass()
```

<a id="sym-68169"></a>

## FIKRetargetCopyBasePoseOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 18 · function

```
void FIKRetargetCopyBasePoseOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 18–27

```
21 Объявляет — const TArray<FName> PropertiesToIgnore = {};
22 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetCopyBasePoseOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68170"></a>

## FIKRetargetCopyBasePoseOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 29 · function

```
void FIKRetargetCopyBasePoseOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

AST с фрагментами · строки 29–40

```
31 Вызывает FIKRetargetOpSettingsBase::PostLoad(InVersion)
34 Если (InVersion < FIKRigObjectVersion::CopyBasePoseConvertedToBoneReference)
36   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CopyFromStart.BoneName = CopyBasePoseRoot_DEPRECATED;
38   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68171"></a>

## FIKRetargetCopyBasePoseOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 42 · function

```
bool FIKRetargetCopyBasePoseOpSettings::Serialize(FArchive & Ar)
```

Возвращает результат SerializeOpWithVersion с аргументами Ar, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает SerializeOpWithVersion(Ar, *this)
```

<a id="sym-68172"></a>

## FIKRetargetCopyBasePoseOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 47 · function

```
bool FIKRetargetCopyBasePoseOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 47–138

```
54 Записывает в bIsInitialized значение true
57 Объявляет — const FName RootBoneToCopy = Settings.CopyFromStart.BoneName;
58 Объявляет — const int32 SourceRootBoneToCopyIndex = RootBoneToCopy == NAME_None ? 0 : InSourceSkeleton.FindBoneIndexByName(RootBoneToCopy);
59 Объявляет — const int32 TargetRootBoneToCopyIndex = RootBoneToCopy == NAME_None ? 0 : InTargetSkeleton.FindBoneIndexByName(RootBoneToCopy);
62 Если (RootBoneToCopy != NAME_None)
64   Если (SourceRootBoneToCopyIndex == INDEX_NONE)
66     Вызывает Log.LogWarning( FText::Format( LOCTEXT("MissingSourceRootToCopyFrom", "The root bone to copy from, {0} was not found in the source mesh {1}"), FText::FromName(RootBoneToCopy), FText::FromString(InSourceSkeleton.SkeletalMesh->GetName())))
71   Если (TargetRootBoneToCopyIndex == INDEX_NONE)
73     Вызывает Log.LogWarning( FText::Format( LOCTEXT("MissingTargetRootToCopyFrom", "The root bone to copy from, {0} was not found in the target mesh {1}"), FText::FromName(RootBoneToCopy), FText::FromString(InSourceSkeleton.SkeletalMesh->GetName())))
80 Объявляет — TArray<int32> BoneIndicesToExclude;
81 Перебор — for (const FBoneReference& BoneToExclude : Settings.BonesToExclude)
83   Объявляет — const int32 BoneToExcludeIndex = InTargetSkeleton.FindBoneIndexByName(BoneToExclude.BoneName);
84   Если (BoneToExcludeIndex != INDEX_NONE)
86     Вызывает BoneIndicesToExclude.Add(BoneToExcludeIndex)
87     Вызывает InTargetSkeleton.GetChildrenIndicesRecursive(BoneToExcludeIndex, BoneIndicesToExclude)
92 Вызывает SourceToTargetBoneIndexMap.Reset()
93 Цикл — for (int32 SourceBoneIndex=0; SourceBoneIndex<InSourceSkeleton.BoneNames.Num(); ++SourceBoneIndex)
96   Если (SourceRootBoneToCopyIndex != INDEX_NONE && SourceBoneIndex != SourceRootBoneToCopyIndex && !InSourceSkeleton.IsParentOf(SourceRootBoneToCopyIndex, SourceBoneIndex))
100     Переходит к следующей итерации — continue;
104   Объявляет — const int32 TargetBoneIndex = InTargetSkeleton.FindBoneIndexByName(InSourceSkeleton.BoneNames[SourceBoneIndex]);
105   Если (TargetBoneIndex == INDEX_NONE)
107     Переходит к следующей итерации — continue;
111   Если (BoneIndicesToExclude.Contains(TargetBoneIndex))
113     Переходит к следующей итерации — continue;
117   Вызывает SourceToTargetBoneIndexMap.Emplace(TargetBoneIndex, SourceBoneIndex)
121 Вызывает ChildrenToUpdate.Reset()
122 Объявляет — const int32 LastBranchIndex = InTargetSkeleton.GetCachedEndOfBranchIndex(TargetRootBoneToCopyIndex);
123 Объявляет — const bool bIsLeafBone = LastBranchIndex == INDEX_NONE;
124 Если (!bIsLeafBone)
126   Цикл — for (int32 ChildBoneIndex = TargetRootBoneToCopyIndex + 1; ChildBoneIndex <= LastBranchIndex; ChildBoneIndex++)
128     Если (SourceToTargetBoneIndexMap.Contains(ChildBoneIndex))
130       Переходит к следующей итерации — continue;
133     Вызывает ChildrenToUpdate.Add(ChildBoneIndex)
137 Возвращает true
```

<a id="sym-68173"></a>

## FIKRetargetCopyBasePoseOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 140 · function

```
void FIKRetargetCopyBasePoseOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 140–187

```
147 Если (!Settings.bCopyBasePose)
149   Завершает вызов без значения
152 Объявляет — const FRetargetSkeleton& SourceSkeleton = InProcessor.GetSkeleton(ERetargetSourceOrTarget::Source);
153 Объявляет — FTargetSkeleton& TargetSkeleton = InProcessor.GetTargetSkeleton();
156 Перебор — for (const TPair<int32, int32>& Pair : SourceToTargetBoneIndexMap)
158   Объявляет — const int32 SourceIndex = Pair.Value;
159   Объявляет — const int32 TargetIndex = Pair.Key;
162   Объявляет — const int32 TargetParentIndex = TargetSkeleton.GetParentIndex(TargetIndex);
163   Объявляет — const FTransform TargetParentGlobal = TargetParentIndex != INDEX_NONE ? OutTargetGlobalPose[TargetParentIndex] : FTransform::Identity;
164   Объявляет — const int32 SourceParentIndex = SourceSkeleton.GetParentIndex(SourceIndex);
165   Объявляет — const FTransform SourceParentGlobal = SourceParentIndex != INDEX_NONE ? InSourceGlobalPose[SourceParentIndex] : FTransform::Identity;
166   Объявляет — const FTransform& SourceGlobal = InSourceGlobalPose[SourceIndex];
167   Объявляет — const FTransform& SourceLocal = SourceGlobal.GetRelativeTransform(SourceParentGlobal);
170   Записывает в OutTargetGlobalPose[TargetIndex] значение SourceLocal * TargetParentGlobal
174 Перебор — for (int32 TargetChildIndex : ChildrenToUpdate)
176   Объявляет — const int32 ParentIndex = TargetSkeleton.GetParentIndex(TargetChildIndex);
177   Объявляет — const FTransform ParentGlobalTransform = ParentIndex != INDEX_NONE ? OutTargetGlobalPose[ParentIndex] : FTransform::Identity;
178   Объявляет — const FTransform ChildLocalTransform = TargetSkeleton.InputLocalPose[TargetChildIndex];
179   Записывает в OutTargetGlobalPose[TargetChildIndex] значение ChildLocalTransform * ParentGlobalTransform
184 Объявляет — const int32 TargetRootBoneToCopyIndex = TargetSkeleton.FindBoneIndexByName(Settings.CopyFromStart.BoneName);
185 Объявляет — const int32 ParentOfCopyRootIndex = TargetSkeleton.GetParentIndex(TargetRootBoneToCopyIndex);
186 Вызывает TargetSkeleton.UpdateLocalTransformsBelowBone(ParentOfCopyRootIndex, TargetSkeleton.InputLocalPose, OutTargetGlobalPose)
```

<a id="sym-68174"></a>

## FIKRetargetCopyBasePoseOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 189 · function

```
FIKRetargetOpSettingsBase * FIKRetargetCopyBasePoseOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 189–192

```
191 Возвращает &Settings
```

<a id="sym-68175"></a>

## FIKRetargetCopyBasePoseOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 194 · function

```
const UScriptStruct * FIKRetargetCopyBasePoseOp::GetSettingsType() const
```

Возвращает результат FIKRetargetCopyBasePoseOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает FIKRetargetCopyBasePoseOpSettings::StaticStruct()
```

<a id="sym-68176"></a>

## FIKRetargetCopyBasePoseOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 199 · function

```
const UScriptStruct * FIKRetargetCopyBasePoseOp::GetType() const
```

Возвращает результат FIKRetargetCopyBasePoseOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает FIKRetargetCopyBasePoseOp::StaticStruct()
```

<a id="sym-68177"></a>

## UIKRetargetCopyBasePoseController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 204 · function

```
FIKRetargetCopyBasePoseOpSettings UIKRetargetCopyBasePoseController::GetSettings()
```

AST · строки 204–207

```
206 Возвращает *reinterpret_cast<FIKRetargetCopyBasePoseOpSettings*>(OpSettingsToControl)
```

<a id="sym-68178"></a>

## UIKRetargetCopyBasePoseController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 209 · function

```
void UIKRetargetCopyBasePoseController::SetSettings(FIKRetargetCopyBasePoseOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68179"></a>

## UIKRetargetCopyBasePoseController::SetCopyFromStart

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 214 · function

```
void UIKRetargetCopyBasePoseController::SetCopyFromStart(const FName InBoneName) const
```

AST · строки 214–223

```
216 Объявляет — FIKRetargetCopyBasePoseOpSettings* Settings = reinterpret_cast<FIKRetargetCopyBasePoseOpSettings*>(OpSettingsToControl);
217 Если (!Settings)
219   Завершает вызов без значения
222 Записывает в Settings->CopyFromStart.BoneName значение InBoneName
```

<a id="sym-68180"></a>

## UIKRetargetCopyBasePoseController::GetCopyFromStart

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 225 · function

```
FName UIKRetargetCopyBasePoseController::GetCopyFromStart() const
```

AST · строки 225–234

```
227 Объявляет — FIKRetargetCopyBasePoseOpSettings* Settings = reinterpret_cast<FIKRetargetCopyBasePoseOpSettings*>(OpSettingsToControl);
228 Если (!Settings)
230   Возвращает NAME_None
233 Возвращает Settings->CopyFromStart.BoneName
```

<a id="sym-68181"></a>

## UIKRetargetCopyBasePoseController::AddBoneToExclude

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 236 · function

```
void UIKRetargetCopyBasePoseController::AddBoneToExclude(const FName InBoneName) const
```

AST · строки 236–245

```
238 Объявляет — FIKRetargetCopyBasePoseOpSettings* Settings = reinterpret_cast<FIKRetargetCopyBasePoseOpSettings*>(OpSettingsToControl);
239 Если (!Settings)
241   Завершает вызов без значения
244 Вызывает Settings->BonesToExclude.Add(InBoneName)
```

<a id="sym-68182"></a>

## UIKRetargetCopyBasePoseController::GetBonesToExclude

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 247 · function

```
TArray<FName> UIKRetargetCopyBasePoseController::GetBonesToExclude() const
```

AST · строки 247–263

```
249 Объявляет — FIKRetargetCopyBasePoseOpSettings* Settings = reinterpret_cast<FIKRetargetCopyBasePoseOpSettings*>(OpSettingsToControl);
250 Если (!Settings)
252   Возвращает TArray<FName>()
256 Объявляет — TArray<FName> ExcludedBoneNames;
257 Перебор — for (const FBoneReference& BoneToExclude : Settings->BonesToExclude)
259   Вызывает ExcludedBoneNames.Add(BoneToExclude.BoneName)
262 Возвращает ExcludedBoneNames
```

<a id="sym-68183"></a>

## UIKRetargetCopyBasePoseController::ResetBonesToExclude

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CopyBasePoseOp.cpp, строка 265 · function

```
void UIKRetargetCopyBasePoseController::ResetBonesToExclude() const
```

AST · строки 265–274

```
267 Объявляет — FIKRetargetCopyBasePoseOpSettings* Settings = reinterpret_cast<FIKRetargetCopyBasePoseOpSettings*>(OpSettingsToControl);
268 Если (!Settings)
270   Завершает вызов без значения
273 Вызывает Settings->BonesToExclude.Reset()
```

<a id="sym-68184"></a>

## FIKRetargetCurveRemapOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CurveRemapOp.cpp, строка 13 · function

```
const UClass * FIKRetargetCurveRemapOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetCurveRemapController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает UIKRetargetCurveRemapController::StaticClass()
```

<a id="sym-68185"></a>

## FIKRetargetCurveRemapOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CurveRemapOp.cpp, строка 18 · function

```
void FIKRetargetCurveRemapOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 18–27

```
21 Объявляет — const TArray<FName> PropertiesToIgnore = {};
22 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetCurveRemapOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68186"></a>

## FIKRetargetCurveRemapOp::AnimGraphPreUpdateMainThread

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CurveRemapOp.cpp, строка 29 · function

```
void FIKRetargetCurveRemapOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

AST · строки 29–51

```
33 Если (!IsEnabled())
35   Завершает вызов без значения
38 Вызывает SourceCurves.Empty()
41 Объявляет — const UAnimInstance* SourceAnimInstance = SourceMeshComponent.GetAnimInstance();
42 Если (!SourceAnimInstance)
44   Завершает вызов без значения
49 Объявляет — const TMap<FName, float>& AnimCurveList = SourceAnimInstance->GetAnimationCurveList(EAnimCurveType::AttributeCurve);
50 Вызывает UE::Anim::FCurveUtils::BuildUnsorted(SourceCurves, AnimCurveList)
```

<a id="sym-68187"></a>

## FIKRetargetCurveRemapOp::AnimGraphEvaluateAnyThread

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CurveRemapOp.cpp, строка 53 · function

```
void FIKRetargetCurveRemapOp::AnimGraphEvaluateAnyThread(FPoseContext & Output)
```

AST · строки 53–125

```
55 Если (!IsEnabled())
57   Завершает вызов без значения
60 Объявляет — FBlendedCurve& OutputCurves = Output.Curve;
62 Объявляет — TMap<FName, float> CurvesToRemapValues;
63 Если (Settings.bCopyAllSourceCurves)
66   Если (GetTakeInputCurvesFromSourceAnimInstance())
68     Вызывает OutputCurves.CopyFrom(SourceCurves)
72 Если (!GetTakeInputCurvesFromSourceAnimInstance())
75   Перебор — for (const FCurveRemapPair& CurveToRemap : Settings.CurvesToRemap)
77     Объявляет — bool bOutIsValid = false;
78     Объявляет — const float SourceValue = OutputCurves.Get(CurveToRemap.SourceCurve, bOutIsValid);
79     Если (bOutIsValid)
81       Вызывает CurvesToRemapValues.Add(CurveToRemap.SourceCurve, SourceValue)
86   Если (!Settings.bCopyAllSourceCurves)
88     Вызывает OutputCurves.ForEachElement([&OutputCurves](const UE::Anim::FCurveElement& InCurveElement) { OutputCurves.Set(InCurveElement.Name, 0.0f); })
96 Если (Settings.bRemapCurves)
98   Объявляет — FBlendedCurve RemapedCurves;
99   Если (GetTakeInputCurvesFromSourceAnimInstance())
101     Перебор — for (const FCurveRemapPair& CurveToRemap : Settings.CurvesToRemap)
103       Объявляет — bool bOutIsValid = false;
104       Объявляет — const float SourceValue = SourceCurves.Get(CurveToRemap.SourceCurve, bOutIsValid);
105       Если (bOutIsValid)
107         Вызывает RemapedCurves.Add(CurveToRemap.TargetCurve, SourceValue)
111   Иначе
113     Перебор — for (const FCurveRemapPair& CurveToRemap : Settings.CurvesToRemap)
115       Объявляет — float* SourceValuePtr = CurvesToRemapValues.Find(CurveToRemap.SourceCurve);
116       Если (SourceValuePtr)
118         Вызывает RemapedCurves.Add(CurveToRemap.TargetCurve, *SourceValuePtr)
123   Вызывает OutputCurves.Combine(RemapedCurves)
```

<a id="sym-68188"></a>

## FIKRetargetCurveRemapOp::AnimGraphEvaluateAnyThread::__anonf3c1a1260102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CurveRemapOp.cpp, строка 89 · function

```
FIKRetargetCurveRemapOp::AnimGraphEvaluateAnyThread::__anonf3c1a1260102(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&OutputCurves]
90 Вызывает OutputCurves.Set(InCurveElement.Name, 0.0f)
```

<a id="sym-68189"></a>

## FIKRetargetCurveRemapOp::ProcessAnimSequenceCurves

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CurveRemapOp.cpp, строка 127 · function

```
void FIKRetargetCurveRemapOp::ProcessAnimSequenceCurves(FIKRetargetCurvesOpBase::FCurveData InCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues InCurveFrameValues,FIKRetargetCurvesOpBase::FCurveData & OutCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues & OutCurveFrameValues) const
```

AST · строки 127–217

```
130 Объявляет — FIKRetargetCurvesOpBase::FCurveData SourceCurveMetaData;
131 Объявляет — FIKRetargetCurvesOpBase::FFrameValues SourceCurveFrameValues;
132 Объявляет — TArray<FName> ValidSourceTargetNames;
134 Если (Settings.bRemapCurves)
137   Вызывает SourceCurveFrameValues.SetNum(InCurveFrameValues.Num())
138   Цикл — for (int32 Frame = 0; Frame < InCurveFrameValues.Num(); ++Frame)
140     Вызывает SourceCurveFrameValues[Frame].Reserve(Settings.CurvesToRemap.Num())
142   Вызывает SourceCurveMetaData.Names.Reserve(Settings.CurvesToRemap.Num())
143   Вызывает SourceCurveMetaData.Flags.Reserve(Settings.CurvesToRemap.Num())
144   Вызывает SourceCurveMetaData.Colors.Reserve(Settings.CurvesToRemap.Num())
145   Вызывает ValidSourceTargetNames.Reserve(Settings.CurvesToRemap.Num())
146   Объявляет — int32 RemapCurveCounter = 0;
148   Перебор — for (const FCurveRemapPair& CurveToRemap : Settings.CurvesToRemap)
150     Объявляет — int32 FoundSourceIndex = InCurveMetaData.Names.IndexOfByKey(CurveToRemap.SourceCurve);
151     Если (FoundSourceIndex != INDEX_NONE)
153       Вызывает SourceCurveMetaData.Names.Add(InCurveMetaData.Names[FoundSourceIndex])
154       Вызывает SourceCurveMetaData.Flags.Add(InCurveMetaData.Flags[FoundSourceIndex])
155       Вызывает SourceCurveMetaData.Colors.Add(InCurveMetaData.Colors[FoundSourceIndex])
156       Цикл — for (int32 Frame = 0; Frame < InCurveFrameValues.Num(); ++Frame)
158         Вызывает SourceCurveFrameValues[Frame].Add(InCurveFrameValues[Frame][FoundSourceIndex])
160       Вызывает ValidSourceTargetNames.Add(Settings.CurvesToRemap[RemapCurveCounter].TargetCurve)
162     Операция — RemapCurveCounter++
166 Если (Settings.bCopyAllSourceCurves)
168   Записывает в OutCurveFrameValues значение MoveTemp(InCurveFrameValues)
169   Записывает в OutCurveMetaData значение MoveTemp(InCurveMetaData)
171 Иначе
173   Записывает в OutCurveFrameValues значение {}
174   Вызывает OutCurveFrameValues.SetNum(InCurveFrameValues.Num())
175   Цикл — for (int32 Frame = 0; Frame < InCurveFrameValues.Num(); ++Frame)
177     Вызывает OutCurveFrameValues[Frame].Reserve(ValidSourceTargetNames.Num())
179   Записывает в OutCurveMetaData значение {}
180   Вызывает OutCurveMetaData.Names.Reserve(ValidSourceTargetNames.Num())
181   Вызывает OutCurveMetaData.Flags.Reserve(ValidSourceTargetNames.Num())
182   Вызывает OutCurveMetaData.Colors.Reserve(ValidSourceTargetNames.Num())
185 Если (Settings.bRemapCurves)
187   Объявляет — int32 RemapCurveCounter = 0;
188   Перебор — for (const FName& TargetCurve : ValidSourceTargetNames)
190     Объявляет — int32 FoundTargetIndex = OutCurveMetaData.Names.IndexOfByKey(TargetCurve);
191     Если (FoundTargetIndex != INDEX_NONE)
194       Цикл — for (int32 Frame = 0; Frame < OutCurveFrameValues.Num(); ++Frame)
196         Записывает в OutCurveFrameValues[Frame][FoundTargetIndex] значение SourceCurveFrameValues[Frame][RemapCurveCounter]
198       Записывает в OutCurveMetaData.Names[FoundTargetIndex] значение TargetCurve
199       Записывает в OutCurveMetaData.Flags[FoundTargetIndex] значение SourceCurveMetaData.Flags[RemapCurveCounter]
200       Записывает в OutCurveMetaData.Colors[FoundTargetIndex] значение SourceCurveMetaData.Colors[RemapCurveCounter]
202     Иначе
205       Цикл — for (int32 Frame = 0; Frame < OutCurveFrameValues.Num(); ++Frame)
207         Вызывает OutCurveFrameValues[Frame].Add(SourceCurveFrameValues[Frame][RemapCurveCounter])
209       Вызывает OutCurveMetaData.Names.Add(TargetCurve)
210       Вызывает OutCurveMetaData.Flags.Add(SourceCurveMetaData.Flags[RemapCurveCounter])
211       Вызывает OutCurveMetaData.Colors.Add(SourceCurveMetaData.Colors[RemapCurveCounter])
214     Операция — RemapCurveCounter++
```

<a id="sym-68190"></a>

## UIKRetargetCurveRemapController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CurveRemapOp.cpp, строка 220 · function

```
FIKRetargetCurveRemapOpSettings UIKRetargetCurveRemapController::GetSettings()
```

AST · строки 220–223

```
222 Возвращает *reinterpret_cast<FIKRetargetCurveRemapOpSettings*>(OpSettingsToControl)
```

<a id="sym-68191"></a>

## UIKRetargetCurveRemapController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/CurveRemapOp.cpp, строка 225 · function

```
void UIKRetargetCurveRemapController::SetSettings(FIKRetargetCurveRemapOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68192"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 16 · prototype

```
IMPLEMENT_HIT_PROXY(HIKRetargetEditorChainProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-68193"></a>

## FChainEncoderFK::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 21 · function

```
void FChainEncoderFK::Initialize(const FResolvedBoneChain * InBoneChain)
```

AST · строки 21–27

```
23 Вызывает check(InBoneChain)
24 Записывает в BoneChain значение InBoneChain
25 Записывает в CurrentGlobalTransforms значение BoneChain->RefPoseGlobalTransforms
26 Записывает в InBoneChain->CurrentLocalTransforms значение BoneChain->RefPoseLocalTransforms
```

<a id="sym-68194"></a>

## FChainEncoderFK::EncodePose

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 29 · function

```
void FChainEncoderFK::EncodePose(const FRetargetSkeleton & SourceSkeleton,const TArray<int32> & SourceBoneIndices,const TArray<FTransform> & InSourceGlobalPose)
```

AST · строки 29–46

```
34 Вызывает check(SourceBoneIndices.Num() == CurrentGlobalTransforms.Num())
37 Цикл — for (int32 ChainIndex=0; ChainIndex<SourceBoneIndices.Num(); ++ChainIndex)
39   Объявляет — const int32 BoneIndex = SourceBoneIndices[ChainIndex];
40   Записывает в CurrentGlobalTransforms[ChainIndex] значение InSourceGlobalPose[BoneIndex]
43 Вызывает FResolvedBoneChain::FillTransformsWithLocalSpaceOfChain(SourceSkeleton, InSourceGlobalPose, SourceBoneIndices, BoneChain->CurrentLocalTransforms)
45 Записывает в ChainParentCurrentGlobalTransform значение BoneChain->ChainParentBoneIndex != INDEX_NONE ? InSourceGlobalPose[BoneChain->ChainParentBoneIndex] : FTransform::Identity
```

<a id="sym-68195"></a>

## FChainEncoderFK::TransformCurrentChainTransforms

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 48 · function

```
void FChainEncoderFK::TransformCurrentChainTransforms(const FTransform & NewParentTransform)
```

AST · строки 48–61

```
50 Цикл — for (int32 ChainIndex=0; ChainIndex<CurrentGlobalTransforms.Num(); ++ChainIndex)
52   Если (ChainIndex == 0)
54     Записывает в CurrentGlobalTransforms[ChainIndex] значение BoneChain->CurrentLocalTransforms[ChainIndex] * NewParentTransform
56   Иначе
58     Записывает в CurrentGlobalTransforms[ChainIndex] значение BoneChain->CurrentLocalTransforms[ChainIndex] * CurrentGlobalTransforms[ChainIndex-1]
```

<a id="sym-68196"></a>

## FChainDecoderCachedData::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 63 · function

```
void FChainDecoderCachedData::Initialize(const FResolvedBoneChain * InSourceBoneChain,const FResolvedBoneChain * InTargetBoneChain,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton)
```

AST · строки 63–101

```
70 Записывает в *this значение FChainDecoderCachedData()
73 Цикл — for (int32 TargetChainIndex=0; TargetChainIndex<InTargetBoneChain->BoneIndices.Num(); ++TargetChainIndex)
76   Объявляет — const int32 SourceBoneChainIndex = InTargetBoneChain->GetEquivalentBoneInOtherChain(TargetChainIndex, *InSourceBoneChain);
77   Объявляет — const int32 SourceBoneIndex = InSourceBoneChain->BoneIndices[SourceBoneChainIndex];
78   Вызывает SourceBoneIndices.Add(SourceBoneIndex)
81   Объявляет — const FTransform& SourceInitialGlobal = InSourceSkeleton.RetargetPoses.GetGlobalRetargetPose()[SourceBoneIndex];
82   Объявляет — const FTransform& SourceParentInitialGlobal = InSourceSkeleton.GetParentTransform(SourceBoneIndex, InSourceSkeleton.RetargetPoses.GetGlobalRetargetPose());
83   Объявляет — const FVector SourceInitialPosition = SourceInitialGlobal.GetTranslation();
84   Объявляет — const FVector SourceParentInitialPosition = SourceParentInitialGlobal.GetTranslation();
85   Объявляет — const FVector SourceInitialDirection = (SourceInitialPosition - SourceParentInitialPosition).GetSafeNormal();
87   Объявляет — const int32 TargetBoneIndex = InTargetBoneChain->BoneIndices[TargetChainIndex];
88   Объявляет — const FVector TargetInitialPosition = InTargetSkeleton.RetargetPoses.GetGlobalRetargetPose()[TargetBoneIndex].GetTranslation();
89   Объявляет — const FTransform& TargetParentInitialGlobal = InTargetSkeleton.GetParentTransform(TargetBoneIndex, InTargetSkeleton.RetargetPoses.GetGlobalRetargetPose());
90   Объявляет — const FVector TargetParentInitialPosition = TargetParentInitialGlobal.GetTranslation();
91   Объявляет — const FVector TargetInitialDirection = (TargetInitialPosition - TargetParentInitialPosition).GetSafeNormal();
93   Объявляет — const FQuat RefPoseGlobalDeltaRotation = FQuat::FindBetweenNormals(SourceInitialDirection, TargetInitialDirection);
95   Вызывает FromToGlobalRotationDeltas.Add(RefPoseGlobalDeltaRotation)
98   Вызывает SourceRefPoseLengths.Add(FMath::Max(KINDA_SMALL_NUMBER, (SourceInitialPosition - SourceParentInitialPosition).Size()))
99   Вызывает TargetRefPoseLengths.Add(FMath::Max(KINDA_SMALL_NUMBER, (TargetInitialPosition - TargetParentInitialPosition).Size()))
```

<a id="sym-68197"></a>

## FChainDecoderFK::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 103 · function

```
void FChainDecoderFK::Initialize(const FResolvedBoneChain * InSourceBoneChain,const FResolvedBoneChain * InTargetBoneChain,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton)
```

AST · строки 103–112

```
109 Вызывает check(InSourceBoneChain && InTargetBoneChain)
110 Записывает в BoneChain значение InTargetBoneChain
111 Вызывает CachedData.Initialize(InSourceBoneChain, InTargetBoneChain, InSourceSkeleton, InTargetSkeleton)
```

<a id="sym-68198"></a>

## FChainDecoderFK::InitializeIntermediateParentIndices

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 114 · function

```
void FChainDecoderFK::InitializeIntermediateParentIndices(const int32 InRetargetRootBoneIndex,const int32 InChainRootBoneIndex,const FTargetSkeleton & InTargetSkeleton)
```

AST · строки 114–141

```
119 Вызывает IntermediateParentIndices.Reset()
121 Объявляет — const TArray<bool>& RetargetedBonesMask = InTargetSkeleton.GetRetargetedBonesMask();
123 Объявляет — int32 ParentBoneIndex = InTargetSkeleton.ParentIndices[InChainRootBoneIndex];
124 Цикл с условием — while (true)
126   Если (ParentBoneIndex < 0 || ParentBoneIndex == InRetargetRootBoneIndex)
128     Выходит из ближайшего цикла или switch — break;
131   Если (RetargetedBonesMask[ParentBoneIndex])
133     Выходит из ближайшего цикла или switch — break;
136   Вызывает IntermediateParentIndices.Add(ParentBoneIndex)
137   Записывает в ParentBoneIndex значение InTargetSkeleton.ParentIndices[ParentBoneIndex]
140 Вызывает Algo::Reverse(IntermediateParentIndices)
```

<a id="sym-68199"></a>

## FChainDecoderFK::DecodePose

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 143 · function

```
void FChainDecoderFK::DecodePose(const FIKRetargetPelvisMotionOp * PelvisMotionOp,const FRetargetFKChainSettings & Settings,const TArray<int32> & TargetBoneIndices,FChainEncoderFK & SourceChain,const TArray<FTransform> & InSourceGlobalPose,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,TArray<FTransform> & InOutGlobalPose)
```

AST · строки 143–239

```
153 Вызывает check(TargetBoneIndices.Num() == BoneChain->Params.Num())
162 Вызывает UpdateIntermediateParents(TargetSkeleton,InOutGlobalPose)
167 Объявляет — FTransform SourceChainParentInitialDelta = SourceChain.BoneChain->ChainParentInitialGlobalTransform.GetRelativeTransform(BoneChain->ChainParentInitialGlobalTransform);
168 Объявляет — FTransform TargetChainParentCurrentGlobalTransform = BoneChain->ChainParentBoneIndex == INDEX_NONE ? FTransform::Identity : InOutGlobalPose[BoneChain->ChainParentBoneIndex];
169 Объявляет — FTransform SourceChainParentTransform = SourceChainParentInitialDelta * TargetChainParentCurrentGlobalTransform;
171 Вызывает SourceChain.TransformCurrentChainTransforms(SourceChainParentTransform)
174 Если (!Settings.EnableFK)
177   Объявляет — TArray<FTransform> RefPoseGlobalTransforms;
178   Вызывает BoneChain->FillTransformsWithGlobalRetargetPoseOfChain(TargetSkeleton, InOutGlobalPose, TargetBoneIndices, RefPoseGlobalTransforms)
180   Цикл — for (int32 ChainIndex=0; ChainIndex<TargetBoneIndices.Num(); ++ChainIndex)
182     Объявляет — const int32 BoneIndex = TargetBoneIndices[ChainIndex];
183     Записывает в InOutGlobalPose[BoneIndex] значение RefPoseGlobalTransforms[ChainIndex]
186   Завершает вызов без значения
190 Цикл — for (int32 ChainIndex=0; ChainIndex<TargetBoneIndices.Num(); ++ChainIndex)
192   Объявляет — FTransform SourceCurrentTransform;
193   Объявляет — FTransform SourceInitialTransform;
196   Объявляет — const FQuat OutRotation = RetargetRotation( ChainIndex, Settings, TargetBoneIndices, TargetSkeleton, InOutGlobalPose, SourceChain, SourceCurrentTransform, SourceInitialTransform);
207   Объявляет — const FVector OutPosition = RetargetPosition( ChainIndex, OutRotation, PelvisMotionOp, Settings, TargetBoneIndices, SourceChain, InSourceGlobalPose, SourceSkeleton, TargetSkeleton, InOutGlobalPose, SourceCurrentTransform);
221   Объявляет — const FVector OutScale = RetargetScale(ChainIndex, SourceCurrentTransform, SourceInitialTransform);
224   Объявляет — const int32 BoneIndex = TargetBoneIndices[ChainIndex];
225   Записывает в InOutGlobalPose[BoneIndex] значение FTransform(OutRotation, OutPosition, OutScale)
229 Если (Settings.RotationMode == EFKChainRotationMode::MatchChain || Settings.RotationMode == EFKChainRotationMode::MatchScaledChain)
232   Объявляет — const bool bScaleSourceChain = Settings.RotationMode == EFKChainRotationMode::MatchScaledChain;
233   Объявляет — FVector TargetChainOrigin = InOutGlobalPose[TargetBoneIndices[0]].GetTranslation();
234   Вызывает MatchChain(bScaleSourceChain, SourceChain, TargetBoneIndices, TargetChainOrigin, InOutGlobalPose)
238 Вызывает BlendByAlpha(Settings, TargetBoneIndices, TargetSkeleton, InOutGlobalPose)
```

<a id="sym-68200"></a>

## FChainDecoderFK::RetargetRotation

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 241 · function

```
FQuat FChainDecoderFK::RetargetRotation(const int32 InChainIndex,const FRetargetFKChainSettings & Settings,const TArray<int32> & TargetBoneIndices,const FTargetSkeleton & TargetSkeleton,const TArray<FTransform> & InOutGlobalPose,FChainEncoderFK & SourceChain,FTransform & OutSourceCurrentTransform,FTransform & OutSourceInitialTransform) const
```

AST · строки 241–353

```
252 Если (Settings.RotationMode == EFKChainRotationMode::CopyLocal)
255   Объявляет — const float Param = BoneChain->Params[InChainIndex];
256   Объявляет — int32 ClosestBoneChainIndex = SourceChain.BoneChain->GetBoneClosestToParam(Param);
257   Записывает в OutSourceCurrentTransform значение SourceChain.CurrentGlobalTransforms[ClosestBoneChainIndex]
258   Записывает в OutSourceInitialTransform значение SourceChain.BoneChain->RefPoseGlobalTransforms[ClosestBoneChainIndex]
261   Объявляет — const int32 BoneIndex = TargetBoneIndices[InChainIndex];
262   Объявляет — FQuat ParentGlobalRotation = FQuat::Identity;
263   Объявляет — const int32 ParentIndex = TargetSkeleton.ParentIndices[BoneIndex];
264   Если (ParentIndex != INDEX_NONE)
266     Записывает в ParentGlobalRotation значение InOutGlobalPose[ParentIndex].GetRotation()
270   Объявляет — const FQuat SourceCurrentLocalRotation = SourceChain.BoneChain->CurrentLocalTransforms[ClosestBoneChainIndex].GetRotation();
271   Объявляет — const FQuat SourceInitialLocalRotation = SourceChain.BoneChain->RefPoseLocalTransforms[ClosestBoneChainIndex].GetRotation();
272   Объявляет — const FQuat SourceLocalDelta = SourceCurrentLocalRotation * SourceInitialLocalRotation.Inverse();
274   Объявляет — const FQuat TargetLocalRefRotation = BoneChain->RefPoseLocalTransforms[InChainIndex].GetRotation();
277   Объявляет — FQuat OutRotation = ParentGlobalRotation * (SourceLocalDelta * TargetLocalRefRotation);
278   Возвращает MoveTemp(OutRotation)
282 Выбор ветви — switch (Settings.RotationMode)
284   Ветка EFKChainRotationMode::Interpolated
285   Ветка EFKChainRotationMode::MatchChain
286   Ветка EFKChainRotationMode::MatchScaledChain
290     Объявляет — const float Param = BoneChain->Params[InChainIndex];
291     Записывает в OutSourceCurrentTransform значение SourceChain.BoneChain->GetTransformAtChainParam(SourceChain.CurrentGlobalTransforms, Param)
292     Записывает в OutSourceInitialTransform значение SourceChain.BoneChain->GetTransformAtChainParam(SourceChain.BoneChain->RefPoseGlobalTransforms, Param)
293     Выходит из ближайшего цикла или switch — break;
295   Ветка EFKChainRotationMode::OneToOne
297     Объявляет — const int32 NumBonesInSourceChain = SourceChain.CurrentGlobalTransforms.Num();
298     Если (InChainIndex < NumBonesInSourceChain)
300       Записывает в OutSourceCurrentTransform значение SourceChain.CurrentGlobalTransforms[InChainIndex]
301       Записывает в OutSourceInitialTransform значение SourceChain.BoneChain->RefPoseGlobalTransforms[InChainIndex]
302     Иначе
304       Записывает в OutSourceCurrentTransform значение SourceChain.CurrentGlobalTransforms.Last()
305       Записывает в OutSourceInitialTransform значение SourceChain.BoneChain->RefPoseGlobalTransforms.Last()
307     Выходит из ближайшего цикла или switch — break;
309   Ветка EFKChainRotationMode::OneToOneReversed
311     Объявляет — const int32 NumBonesInSourceChain = SourceChain.CurrentGlobalTransforms.Num();
312     Объявляет — const int32 NumBonesInTargetChain = TargetBoneIndices.Num();
313     Объявляет — const int32 TargetStartIndex = FMath::Max(0, NumBonesInTargetChain - NumBonesInSourceChain);
314     Объявляет — const int32 SourceStartIndex = FMath::Max(0,NumBonesInSourceChain - NumBonesInTargetChain);
316     Если (InChainIndex < TargetStartIndex)
318       Записывает в OutSourceCurrentTransform значение SourceChain.BoneChain->RefPoseGlobalTransforms[0]
319       Записывает в OutSourceInitialTransform значение SourceChain.BoneChain->RefPoseGlobalTransforms[0]
321     Иначе
323       Объявляет — const int32 SourceChainIndex = SourceStartIndex + (InChainIndex - TargetStartIndex);
324       Записывает в OutSourceCurrentTransform значение SourceChain.CurrentGlobalTransforms[SourceChainIndex]
325       Записывает в OutSourceInitialTransform значение SourceChain.BoneChain->RefPoseGlobalTransforms[SourceChainIndex]
327     Выходит из ближайшего цикла или switch — break;
329   Ветка EFKChainRotationMode::None
332     Записывает в OutSourceInitialTransform значение SourceChain.BoneChain->RefPoseGlobalTransforms[0]
334     Записывает в OutSourceCurrentTransform значение SourceChain.BoneChain->RefPoseLocalTransforms[0] * SourceChain.ChainParentCurrentGlobalTransform
335     Выходит из ближайшего цикла или switch — break;
337   Ветка EFKChainRotationMode::CopyLocal
338   Ветка default
339     Вызывает checkNoEntry()
340     Выходит из ближайшего цикла или switch — break;
344 Объявляет — const FQuat SourceCurrentRotation = OutSourceCurrentTransform.GetRotation();
345 Объявляет — const FQuat SourceInitialRotation = OutSourceInitialTransform.GetRotation();
346 Объявляет — const FQuat RotationDelta = SourceCurrentRotation * SourceInitialRotation.Inverse();
349 Объявляет — const FTransform& TargetInitialTransform = BoneChain->RefPoseGlobalTransforms[InChainIndex];
350 Объявляет — const FQuat TargetInitialRotation = TargetInitialTransform.GetRotation();
351 Объявляет — FQuat Rotation = RotationDelta * TargetInitialRotation;
352 Возвращает MoveTemp(Rotation)
```

<a id="sym-68201"></a>

## FChainDecoderFK::RetargetPosition

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 355 · function

```
FVector FChainDecoderFK::RetargetPosition(const int32 InChainIndex,const FQuat & NewRotation,const FIKRetargetPelvisMotionOp * PelvisMotionOp,const FRetargetFKChainSettings & Settings,const TArray<int32> & TargetBoneIndices,FChainEncoderFK & SourceChain,const TArray<FTransform> & InSourceGlobalPose,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,TArray<FTransform> & InOutGlobalPose,const FTransform & InCurrentSourceGlobal)
```

AST · строки 355–483

```
369 Объявляет — FVector OutPosition;
371 Объявляет — const int32 BoneIndex = TargetBoneIndices[InChainIndex];
374 Объявляет — FTransform ParentGlobalTransform = FTransform::Identity;
375 Объявляет — const int32 ParentIndex = TargetSkeleton.ParentIndices[BoneIndex];
376 Если (ParentIndex != INDEX_NONE)
378   Записывает в ParentGlobalTransform значение InOutGlobalPose[ParentIndex]
381 Выбор ветви — switch (Settings.TranslationMode)
383   Ветка EFKChainTranslationMode::None
385     Объявляет — const FVector InitialLocalOffset = TargetSkeleton.RetargetPoses.GetLocalRetargetPose()[BoneIndex].GetTranslation();
386     Записывает в OutPosition значение ParentGlobalTransform.TransformPosition(InitialLocalOffset)
387     Выходит из ближайшего цикла или switch — break;
389   Ветка EFKChainTranslationMode::GloballyScaled
391     Объявляет — FVector GlobalScale = PelvisMotionOp ? PelvisMotionOp->GetGlobalScaleVector() : FVector::OneVector;
392     Записывает в OutPosition значение InCurrentSourceGlobal.GetTranslation() * GlobalScale
393     Выходит из ближайшего цикла или switch — break;
395   Ветка EFKChainTranslationMode::Absolute
397     Записывает в OutPosition значение InCurrentSourceGlobal.GetTranslation()
398     Выходит из ближайшего цикла или switch — break;
400   Ветка EFKChainTranslationMode::StretchBoneLengthUniformly
402     Если (InChainIndex==0)
404       Объявляет — const FVector InitialLocalOffset = TargetSkeleton.RetargetPoses.GetLocalRetargetPose()[BoneIndex].GetTranslation();
405       Записывает в OutPosition значение ParentGlobalTransform.TransformPosition(InitialLocalOffset)
406       Выходит из ближайшего цикла или switch — break;
409     Объявляет — double SourceChainLengthInitial = BoneChain->GetChainLength(SourceChain.BoneChain->RefPoseGlobalTransforms);
410     Объявляет — double SourceChainLengthCurrent = BoneChain->GetChainLength(SourceChain.CurrentGlobalTransforms);
411     Объявляет — double StretchRatio = SourceChainLengthInitial < UE_KINDA_SMALL_NUMBER ? 1.0f : SourceChainLengthCurrent / SourceChainLengthInitial;
413     Объявляет — const FVector InitialLocalOffset = TargetSkeleton.RetargetPoses.GetLocalRetargetPose()[BoneIndex].GetTranslation();
414     Записывает в OutPosition значение ParentGlobalTransform.TransformPosition(InitialLocalOffset * StretchRatio)
415     Выходит из ближайшего цикла или switch — break;
417   Ветка EFKChainTranslationMode::StretchBoneLengthNonUniformly
419     Объявляет — const double Param = BoneChain->Params[InChainIndex];
420     Объявляет — double StretchRatio = SourceChain.BoneChain->GetStretchAtParam( SourceChain.BoneChain->RefPoseGlobalTransforms, SourceChain.CurrentGlobalTransforms, Param);
422     Объявляет — const FVector InitialLocalOffset = TargetSkeleton.RetargetPoses.GetLocalRetargetPose()[BoneIndex].GetTranslation();
423     Записывает в OutPosition значение ParentGlobalTransform.TransformPosition(InitialLocalOffset * StretchRatio)
424     Выходит из ближайшего цикла или switch — break;
426   Ветка EFKChainTranslationMode::OrientAndScale
428     Объявляет — const double TargetRefLength = CachedData.TargetRefPoseLengths[InChainIndex];
429     Объявляет — const double SourceRefLength = CachedData.SourceRefPoseLengths[InChainIndex];
432     Объявляет — const int32 SourceBoneIndex = CachedData.SourceBoneIndices[InChainIndex];
433     Объявляет — const FTransform& SourceCurrentGlobal = InSourceGlobalPose[SourceBoneIndex];
434     Объявляет — const FTransform& SourceParentCurrentGlobal = SourceSkeleton.GetParentTransform(SourceBoneIndex, InSourceGlobalPose);
435     Объявляет — const FVector SourceCurrentTranslation = SourceCurrentGlobal.GetTranslation() - SourceParentCurrentGlobal.GetTranslation();
438     Объявляет — double SourceCurrentLength;
439     Объявляет — FVector SourceCurrentNorm;
440     Вызывает SourceCurrentTranslation.ToDirectionAndLength(SourceCurrentNorm, SourceCurrentLength)
443     Объявляет — FVector TargetNewGlobalOffset = FVector::ZeroVector;
446     Объявляет — constexpr double ThresholdLength = 0.1f;
447     Если (TargetRefLength <= ThresholdLength || SourceRefLength <= ThresholdLength)
450       Объявляет — const FVector SourceCurrentGlobalOffset = SourceCurrentNorm * (SourceCurrentLength - SourceRefLength);
452       Объявляет — const FVector InitialLocalOffset = TargetSkeleton.RetargetPoses.GetLocalRetargetPose()[BoneIndex].GetTranslation();
453       Объявляет — const FVector TargetCurrentGlobalOffset = ParentGlobalTransform.TransformPosition(InitialLocalOffset) - ParentGlobalTransform.GetLocation();
455       Записывает в TargetNewGlobalOffset значение TargetCurrentGlobalOffset + SourceCurrentGlobalOffset
457     Иначе
460       Объявляет — const double SourceLengthScaleFactor = SourceCurrentLength / SourceRefLength;
462       Записывает в TargetNewGlobalOffset значение SourceCurrentNorm * (TargetRefLength * SourceLengthScaleFactor)
464       Объявляет — const FQuat& RefPoseGlobalDeltaRotation = CachedData.FromToGlobalRotationDeltas[InChainIndex];
465       Объявляет — const FQuat CurrentGlobalRotationPlusDelta = RefPoseGlobalDeltaRotation * NewRotation;
466       Объявляет — const FQuat CurrentGlobalRotationDelta = CurrentGlobalRotationPlusDelta * NewRotation.Inverse();
467       Записывает в TargetNewGlobalOffset значение CurrentGlobalRotationDelta.RotateVector(TargetNewGlobalOffset)
471     Записывает в OutPosition значение ParentGlobalTransform.GetLocation() + TargetNewGlobalOffset
472     Выходит из ближайшего цикла или switch — break;
474   Ветка default
476     Объявляет — const FVector InitialLocalOffset = TargetSkeleton.RetargetPoses.GetLocalRetargetPose()[BoneIndex].GetTranslation();
477     Записывает в OutPosition значение ParentGlobalTransform.TransformPosition(InitialLocalOffset)
478     Выходит из ближайшего цикла или switch — break;
482 Возвращает OutPosition
```

<a id="sym-68202"></a>

## FChainDecoderFK::RetargetScale

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 485 · function

```
FVector FChainDecoderFK::RetargetScale(const int32 InChainIndex,const FTransform & InSourceCurrentTransform,const FTransform & InSourceInitialTransform) const
```

AST · строки 485–496

```
491 Объявляет — const FVector SourceCurrentScale = InSourceCurrentTransform.GetScale3D();
492 Объявляет — const FVector SourceInitialScale = InSourceInitialTransform.GetScale3D();
493 Объявляет — const FVector TargetInitialScale = BoneChain->RefPoseGlobalTransforms[InChainIndex].GetScale3D();
494 Объявляет — FVector Scale = SourceCurrentScale + (TargetInitialScale - SourceInitialScale);
495 Возвращает MoveTemp(Scale)
```

<a id="sym-68203"></a>

## FChainDecoderFK::MatchChain

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 498 · function

```
void FChainDecoderFK::MatchChain(const bool bScaleSourceChain,const FChainEncoderFK & SourceChain,const TArray<int32> & TargetBoneIndices,const FVector & TargetChainOrigin,TArray<FTransform> & InOutGlobalPose)
```

AST · строки 498–595

```
514 Если (TargetBoneIndices.Num() < 3 || SourceChain.BoneChain->BoneIndices.Num() < 3)
516   Завершает вызов без значения
520 Объявляет — TArray<FVector> SourceSplinePoints;
521 Перебор — for (const FTransform& SourceGlobalTransform : SourceChain.CurrentGlobalTransforms)
523   Вызывает SourceSplinePoints.Add(SourceGlobalTransform.GetTranslation())
527 Объявляет — FVector ChainOffset = TargetChainOrigin - SourceSplinePoints[0];
528 Перебор — for (FVector& SplinePoint : SourceSplinePoints)
530   Обновляет SplinePoint операцией += с ChainOffset
534 Если (bScaleSourceChain)
536   Объявляет — TArray <FTransform> ChainGlobalTransforms;
537   Вызывает ChainGlobalTransforms.Reset(TargetBoneIndices.Num())
538   Перебор — for (int32 BoneIndex : TargetBoneIndices)
540     Вызывает ChainGlobalTransforms.Add(InOutGlobalPose[BoneIndex])
543   Объявляет — double TargetChainLengthCurrent = BoneChain->GetChainLength(ChainGlobalTransforms);
544   Объявляет — double SourceChainLengthCurrent = BoneChain->GetChainLength(SourceChain.CurrentGlobalTransforms);
545   Объявляет — double ScaleFactor = TargetChainLengthCurrent < UE_KINDA_SMALL_NUMBER ? 1.0f : SourceChainLengthCurrent / TargetChainLengthCurrent;
546   Перебор — for (FVector& SplinePoint : SourceSplinePoints)
548     Записывает в SplinePoint значение TargetChainOrigin + (SplinePoint - TargetChainOrigin) * ScaleFactor
553 Объявляет — int32 OriginPointIndex = 0;
554 Объявляет — double OriginPointAlpha = 0.0;
555 Цикл — for (int32 ChainIndex=0; ChainIndex<TargetBoneIndices.Num() - 1; ++ChainIndex)
558   Объявляет — int32 BoneIndex = TargetBoneIndices[ChainIndex];
559   Объявляет — int32 NextBoneIndex = TargetBoneIndices[ChainIndex + 1];
560   Объявляет — const FVector StartBonePosition = InOutGlobalPose[BoneIndex].GetTranslation();
561   Объявляет — const FVector EndBonePosition = InOutGlobalPose[NextBoneIndex].GetTranslation();
562   Объявляет — const FVector EndBoneLocalPosition = InOutGlobalPose[BoneIndex].InverseTransformPosition(EndBonePosition);
563   Объявляет — FVector BoneNorm;
564   Объявляет — double BoneLength;
565   Вызывает (EndBonePosition - StartBonePosition).ToDirectionAndLength(BoneNorm, BoneLength)
568   Вызывает GetPointOnSplineDistanceFromPoint( SourceSplinePoints, OriginPointIndex, OriginPointAlpha, BoneLength, OriginPointIndex, OriginPointAlpha)
577   Объявляет — const FVector AimPointOnSpline = GetPointOnSplineFromIndexAndAlpha(SourceSplinePoints, OriginPointIndex, OriginPointAlpha);
580   Объявляет — const FVector AimNorm = (AimPointOnSpline - StartBonePosition).GetSafeNormal();
581   Объявляет — const FQuat RotationOffset = FQuat::FindBetweenNormals(BoneNorm, AimNorm);
584   Вызывает InOutGlobalPose[BoneIndex].SetRotation( RotationOffset * InOutGlobalPose[BoneIndex].GetRotation())
587   Объявляет — const FVector NewEndBonePosition = InOutGlobalPose[BoneIndex].TransformPosition(EndBoneLocalPosition);
588   Объявляет — const FVector DeltaTranslation = NewEndBonePosition - EndBonePosition;
589   Цикл — for (int32 ChildChainIndex=ChainIndex+1; ChildChainIndex<TargetBoneIndices.Num(); ++ChildChainIndex)
591     Объявляет — int32 ChildBoneIndex = TargetBoneIndices[ChildChainIndex];
592     Вызывает InOutGlobalPose[ChildBoneIndex].AddToTranslation(DeltaTranslation)
```

<a id="sym-68204"></a>

## FChainDecoderFK::BlendByAlpha

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 597 · function

```
void FChainDecoderFK::BlendByAlpha(const FRetargetFKChainSettings & Settings,const TArray<int32> & TargetBoneIndices,const FTargetSkeleton & TargetSkeleton,TArray<FTransform> & InOutGlobalPose)
```

AST · строки 597–630

```
605 Объявляет — const bool bShouldBlendRotation = !FMath::IsNearlyEqual(Settings.RotationAlpha, 1.0f);
606 Объявляет — const bool bShouldBlendTranslation = !FMath::IsNearlyEqual(Settings.TranslationAlpha, 1.0f);
607 Если (!bShouldBlendRotation && !bShouldBlendTranslation)
609   Завершает вызов без значения
613 Вызывает BoneChain->FillTransformsWithLocalSpaceOfChain(TargetSkeleton, InOutGlobalPose, TargetBoneIndices, BoneChain->CurrentLocalTransforms)
616 Цикл — for (int32 ChainIndex=0; ChainIndex<BoneChain->RefPoseLocalTransforms.Num(); ++ChainIndex)
619   Объявляет — FTransform& NewLocalTransform = BoneChain->CurrentLocalTransforms[ChainIndex];
620   Объявляет — const FTransform& RefPoseLocalTransform = BoneChain->RefPoseLocalTransforms[ChainIndex];
621   Вызывает NewLocalTransform.SetTranslation(FMath::Lerp(RefPoseLocalTransform.GetTranslation(), NewLocalTransform.GetTranslation(), Settings.TranslationAlpha))
622   Вызывает NewLocalTransform.SetRotation(FQuat::FastLerp(RefPoseLocalTransform.GetRotation(), NewLocalTransform.GetRotation(), Settings.RotationAlpha).GetNormalized())
625   Объявляет — const int32 BoneIndex = TargetBoneIndices[ChainIndex];
626   Объявляет — const int32 ParentIndex = TargetSkeleton.ParentIndices[BoneIndex];
627   Объявляет — const FTransform& ParentGlobalTransform = ParentIndex == INDEX_NONE ? FTransform::Identity : InOutGlobalPose[ParentIndex];
628   Записывает в InOutGlobalPose[BoneIndex] значение NewLocalTransform * ParentGlobalTransform
```

<a id="sym-68205"></a>

## FChainDecoderFK::GetPointOnSplineFromIndexAndAlpha

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 632 · function

```
FVector FChainDecoderFK::GetPointOnSplineFromIndexAndAlpha(const TArray<FVector> & InSplinePoints,const int32 InPointIndex,const double InSegmentAlpha)
```

AST · строки 632–653

```
637 Если (!ensure(InPointIndex>=0))
639   Возвращает InSplinePoints[0]
642 Если (InPointIndex == InSplinePoints.Num() - 1)
645   Объявляет — const FVector& LastSegmentStart = InSplinePoints[InSplinePoints.Num() - 2];
646   Объявляет — const FVector& LastSegmentEnd = InSplinePoints.Last();
647   Объявляет — const FVector LastSegmentDirection = (LastSegmentEnd - LastSegmentStart).GetSafeNormal();
648   Возвращает LastSegmentEnd + LastSegmentDirection * InSegmentAlpha
652 Возвращает FMath::Lerp(InSplinePoints[InPointIndex], InSplinePoints[InPointIndex+1], InSegmentAlpha)
```

<a id="sym-68206"></a>

## FChainDecoderFK::GetPointOnSplineDistanceFromPoint

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 655 · function

```
void FChainDecoderFK::GetPointOnSplineDistanceFromPoint(const TArray<FVector> & InSplinePoints,const int32 InOriginPointIndex,const double InOriginPointAlpha,const double InTargetDistanceFromOrigin,int32 & OutPointIndex,double & OutPointAlpha)
```

AST · строки 655–720

```
665 Объявляет — auto GetPointOnRayDistanceFromPoint = []( const FVector& RayStart, const FVector& RayDirection, const FVector& Point, const double TargetDistanceFromPointToRay) { const FVector RayStartToPoint = Point - RayStart; const double ProjectionLength = FVector::DotProduct(RayStartToPoint, RayDirection); // get the point projected onto the line formed by the ray const FVector ProjectedPoint = RayStart + (RayDirection * ProjectionLength); const double DistancePointToRay = (ProjectedPoint - Point).Size(); // check if point is further away from ray origin than TargetDistanceFromPointToRay (should not happen) if (!ensure(DistancePointToRay < TargetDistanceFromPointToRay)) { return (RayStart - Point).GetClampedToMaxSize(TargetDistanceFromPointToRay); } // pythagorean theorem to find distance from projected point to point on ray // NOTE: imagine the right angle triangle formed by Point, ProjectedPoint and the unknown point on the ray const double DistanceFromProjPointToTargetPoint = FMath::Sqrt ((TargetDistanceFromPointToRay * TargetDistanceFromPointToRay) - (DistancePointToRay * DistancePointToRay)); // calculate the point on the ray that is DistanceFromPoint away from Point return ProjectedPoint + RayDirection * DistanceFromProjPointToTargetPoint; };
693 Объявляет — const FVector OriginPoint = GetPointOnSplineFromIndexAndAlpha(InSplinePoints, InOriginPointIndex, InOriginPointAlpha);
696 Цикл — for (OutPointIndex = InOriginPointIndex; OutPointIndex < InSplinePoints.Num()-1; ++OutPointIndex)
698   Объявляет — const FVector& SegmentEnd = InSplinePoints[OutPointIndex+1];
699   Объявляет — const double DistanceOriginToSegmentEnd = (SegmentEnd - OriginPoint).Size();
700   Если (DistanceOriginToSegmentEnd < InTargetDistanceFromOrigin)
702     Переходит к следующей итерации — continue;
705   Объявляет — const FVector& RayStart = InSplinePoints[OutPointIndex];
706   Объявляет — FVector RayDirection;
707   Объявляет — double SegmentLength;
708   Вызывает (SegmentEnd - RayStart).ToDirectionAndLength(RayDirection, SegmentLength)
709   Объявляет — const FVector PointOnRay = GetPointOnRayDistanceFromPoint(RayStart, RayDirection, OriginPoint, InTargetDistanceFromOrigin);
710   Записывает в OutPointAlpha значение (PointOnRay - RayStart).Size() / SegmentLength
711   Завершает вызов без значения
715 Объявляет — const FVector& RayStart = InSplinePoints.Last();
716 Объявляет — const FVector RayDirection = (InSplinePoints.Last() - InSplinePoints[InSplinePoints.Num() - 2]).GetSafeNormal();
717 Объявляет — const FVector ExtrapolatedPointOnRay = GetPointOnRayDistanceFromPoint(RayStart, RayDirection, OriginPoint, InTargetDistanceFromOrigin);
718 Записывает в OutPointAlpha значение (ExtrapolatedPointOnRay - RayStart).Size()
719 Записывает в OutPointIndex значение InSplinePoints.Num() - 1
```

<a id="sym-68207"></a>

## FChainDecoderFK::GetPointOnSplineDistanceFromPoint::__anon9d1800930102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 670 · function

```
FChainDecoderFK::GetPointOnSplineDistanceFromPoint::__anon9d1800930102( const FVector& RayStart, const FVector& RayDirection, const FVector& Point, const double TargetDistanceFromPointToRay)
```

Лямбда AST · строки 670–690

```
665 Захват лямбды — []
671 Объявляет — const FVector RayStartToPoint = Point - RayStart;
672 Объявляет — const double ProjectionLength = FVector::DotProduct(RayStartToPoint, RayDirection);
675 Объявляет — const FVector ProjectedPoint = RayStart + (RayDirection * ProjectionLength);
676 Объявляет — const double DistancePointToRay = (ProjectedPoint - Point).Size();
679 Если (!ensure(DistancePointToRay < TargetDistanceFromPointToRay))
681   Возвращает (RayStart - Point).GetClampedToMaxSize(TargetDistanceFromPointToRay)
686 Объявляет — const double DistanceFromProjPointToTargetPoint = FMath::Sqrt ((TargetDistanceFromPointToRay * TargetDistanceFromPointToRay) - (DistancePointToRay * DistancePointToRay));
689 Возвращает ProjectedPoint + RayDirection * DistanceFromProjPointToTargetPoint
```

<a id="sym-68208"></a>

## FChainDecoderFK::UpdateIntermediateParents

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 722 · function

```
void FChainDecoderFK::UpdateIntermediateParents(const FTargetSkeleton & TargetSkeleton,TArray<FTransform> & InOutGlobalPose)
```

AST · строки 722–732

```
726 Цикл — for (int32 IntermediateIndex=0; IntermediateIndex<IntermediateParentIndices.Num(); ++IntermediateIndex)
728   Объявляет — const int32 ParentIndex = IntermediateParentIndices[IntermediateIndex];
729   Объявляет — const FTransform& ParentLocalTransform = IntermediateLocalTransforms[IntermediateIndex];
730   Вызывает TargetSkeleton.UpdateGlobalTransformOfSingleBone(ParentIndex, ParentLocalTransform, InOutGlobalPose)
```

<a id="sym-68209"></a>

## FChainDecoderFK::UpdateIntermediateLocalTransforms

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 734 · function

```
void FChainDecoderFK::UpdateIntermediateLocalTransforms(const FTargetSkeleton & TargetSkeleton,const TArray<FTransform> & InOutGlobalPose)
```

AST · строки 734–744

```
738 Вызывает IntermediateLocalTransforms.Reset(IntermediateParentIndices.Num())
739 Перебор — for (const int32& ParentIndex : IntermediateParentIndices)
741   Объявляет — const FTransform LocalTransform = TargetSkeleton.GetLocalTransformOfSingleBone(ParentIndex, InOutGlobalPose);
742   Вызывает IntermediateLocalTransforms.Add(LocalTransform)
```

<a id="sym-68210"></a>

## FChainPairFK::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 746 · function

```
bool FChainPairFK::Initialize(const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FRetargetFKChainSettings & InSettings,const FIKRigLogger & InLog)
```

AST · строки 746–771

```
755 Если (!(InSourceBoneChain.IsValid() && InTargetBoneChain.IsValid()))
757   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("FKChainInvalid", "FK Chain Op unable to retarget source chain, {0} to target chain, {1}.'"), FText::FromName(InSourceBoneChain.ChainName), FText::FromName(InTargetBoneChain.ChainName)))
760   Возвращает false
763 Записывает в SourceBoneChain значение &InSourceBoneChain
764 Записывает в TargetBoneChain значение &InTargetBoneChain
765 Записывает в Settings значение &InSettings
767 Вызывает FKEncoder.Initialize(SourceBoneChain)
768 Вызывает FKDecoder.Initialize(SourceBoneChain, TargetBoneChain, InSourceSkeleton, InTargetSkeleton)
770 Возвращает true
```

<a id="sym-68211"></a>

## FRetargetFKChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 773 · function

```
bool FRetargetFKChainSettings::operator ==(const FRetargetFKChainSettings & Other) const
```

AST · строки 773–780

```
775 Возвращает EnableFK == Other.EnableFK && RotationMode == Other.RotationMode && FMath::IsNearlyEqualByULP(RotationAlpha,Other.RotationAlpha) && TranslationMode == Other.TranslationMode && FMath::IsNearlyEqualByULP(TranslationAlpha, Other.TranslationAlpha)
```

<a id="sym-68212"></a>

## FIKRetargetFKChainsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 782 · function

```
const UClass * FIKRetargetFKChainsOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetFKChainsController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–785

```
784 Возвращает UIKRetargetFKChainsController::StaticClass()
```

<a id="sym-68213"></a>

## FIKRetargetFKChainsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 787 · function

```
void FIKRetargetFKChainsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 787–800

```
790 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetFKChainsOpSettings, ChainsToRetarget)};
791 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetFKChainsOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
798 Объявляет — const FIKRetargetFKChainsOpSettings* NewSettings = reinterpret_cast<const FIKRetargetFKChainsOpSettings*>(InSettingsToCopyFrom);
799 Вызывает IKRetargetOpUtils::CopyChainSettingsAtRuntime(NewSettings->ChainsToRetarget, ChainsToRetarget)
```

<a id="sym-68214"></a>

## FIKRetargetFKChainsOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 802 · function

```
bool FIKRetargetFKChainsOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 802–913

```
809 Записывает в bIsInitialized значение false
811 Вызывает ChainPairsFK.Reset()
814 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
815 Перебор — for (const FRetargetFKChainSettings& ChainSettings : Settings.ChainsToRetarget)
817   Объявляет — FName TargetChainName = ChainSettings.TargetChainName;
818   Объявляет — const FResolvedBoneChain* TargetBoneChain = BoneChains.GetResolvedBoneChainByName( TargetChainName, ERetargetSourceOrTarget::Target, Settings.IKRigAsset);
822   Если (TargetBoneChain == nullptr)
824     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("FKChainOpMissingChain", "FK Chain Op: chain data is out of sync with IK Rig. Missing target chain, '{0}."), FText::FromName(TargetChainName)))
827     Переходит к следующей итерации — continue;
831   Объявляет — const FName SourceChainName = Settings.ChainMapping.GetChainMappedTo(ChainSettings.TargetChainName, ERetargetSourceOrTarget::Target);
832   Объявляет — const FResolvedBoneChain* SourceBoneChain = BoneChains.GetResolvedBoneChainByName(SourceChainName, ERetargetSourceOrTarget::Source);
833   Если (SourceBoneChain == nullptr)
836     Переходит к следующей итерации — continue;
840   Объявляет — FChainPairFK ChainPair;
841   Объявляет — const bool bChainInitialized = ChainPair.Initialize( *SourceBoneChain, *TargetBoneChain, InSourceSkeleton, InTargetSkeleton, ChainSettings, InLog);
848   Если (!bChainInitialized)
850     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("FKChainOpBadChain", "FK Chain Op: could not initialize a mapped retarget chain, '{0}."), FText::FromName(TargetChainName)))
852     Переходит к следующей итерации — continue;
856   Вызывает ChainPairsFK.Add(ChainPair)
860 Объявляет — auto ChainsSorter = [this](const FChainPairFK& A, const FChainPairFK& B) { const int32 IndexA = A.TargetBoneChain->BoneIndices.Num() > 0 ? A.TargetBoneChain->BoneIndices[0] : INDEX_NONE; const int32 IndexB = B.TargetBoneChain->BoneIndices.Num() > 0 ? B.TargetBoneChain->BoneIndices[0] : INDEX_NONE; if (IndexA == IndexB) { // fallback to sorting alphabetically return A.TargetBoneChain->ChainName.LexicalLess(B.TargetBoneChain->ChainName); } return IndexA < IndexB; };
871 Вызывает ChainPairsFK.Sort(ChainsSorter)
874 Объявляет — const FName PelvisBone = InProcessor.GetPelvisBone(ERetargetSourceOrTarget::Target, ERetargetOpsToSearch::ProcessorOps);
875 Объявляет — const int32 PelvisBoneIndex = InTargetSkeleton.FindBoneIndexByName(PelvisBone);
876 Объявляет — auto IsBoneRetargeted = [this, PelvisBoneIndex](const int32 InBoneIndex) { if (PelvisBoneIndex == InBoneIndex) { return true; // never update the pelvis } for (const FChainPairFK& ChainPair : ChainPairsFK) { if (ChainPair.TargetBoneChain->BoneIndices.Contains(InBoneIndex)) { return true; } } return false; };
893 Вызывает NonRetargetedChildrenToUpdate.Reset()
894 Перебор — for (const FChainPairFK& ChainPair : ChainPairsFK)
896   Перебор — for (int32 ChainBone : ChainPair.TargetBoneChain->BoneIndices)
898     Объявляет — TArray<int32> AllChildren;
899     Вызывает InTargetSkeleton.GetChildrenIndicesRecursive(ChainBone, AllChildren)
900     Перебор — for (int32 ChildBoneIndex : AllChildren)
902       Если (!IsBoneRetargeted(ChildBoneIndex))
904         Вызывает NonRetargetedChildrenToUpdate.AddUnique(ChildBoneIndex)
911 Записывает в bIsInitialized значение !ChainPairsFK.IsEmpty()
912 Возвращает bIsInitialized
```

<a id="sym-68215"></a>

## FIKRetargetFKChainsOp::Initialize::__anon9d1800930202

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 861 · function

```
FIKRetargetFKChainsOp::Initialize::__anon9d1800930202(const FChainPairFK& A, const FChainPairFK& B)
```

Лямбда AST · строки 861–870

```
860 Захват лямбды — [this]
862 Объявляет — const int32 IndexA = A.TargetBoneChain->BoneIndices.Num() > 0 ? A.TargetBoneChain->BoneIndices[0] : INDEX_NONE;
863 Объявляет — const int32 IndexB = B.TargetBoneChain->BoneIndices.Num() > 0 ? B.TargetBoneChain->BoneIndices[0] : INDEX_NONE;
864 Если (IndexA == IndexB)
867   Возвращает A.TargetBoneChain->ChainName.LexicalLess(B.TargetBoneChain->ChainName)
869 Возвращает IndexA < IndexB
```

<a id="sym-68216"></a>

## FIKRetargetFKChainsOp::Initialize::__anon9d1800930302

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 877 · function

```
FIKRetargetFKChainsOp::Initialize::__anon9d1800930302(const int32 InBoneIndex)
```

Лямбда AST · строки 877–892

```
876 Захват лямбды — [this, PelvisBoneIndex]
878 Если (PelvisBoneIndex == InBoneIndex)
880   Возвращает true
883 Перебор — for (const FChainPairFK& ChainPair : ChainPairsFK)
885   Если (ChainPair.TargetBoneChain->BoneIndices.Contains(InBoneIndex))
887     Возвращает true
891 Возвращает false
```

<a id="sym-68217"></a>

## FIKRetargetFKChainsOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 915 · function

```
void FIKRetargetFKChainsOp::Run(FIKRetargetProcessor & Processor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 915–969

```
921 Объявляет — FTargetSkeleton& TargetSkeleton = Processor.GetTargetSkeleton();
924 Перебор — for (FChainPairFK& ChainPair : ChainPairsFK)
926   Вызывает ChainPair.FKDecoder.UpdateIntermediateLocalTransforms(TargetSkeleton, OutTargetGlobalPose)
930 Вызывает ChildrenToUpdateLocalTransforms.Reset()
931 Перебор — for (int32 NonRetargetedChildBoneIndex : NonRetargetedChildrenToUpdate)
933   Объявляет — const FTransform ChildLocalTransform = TargetSkeleton.GetLocalTransformOfSingleBone(NonRetargetedChildBoneIndex, OutTargetGlobalPose);
934   Вызывает ChildrenToUpdateLocalTransforms.Add(ChildLocalTransform)
938 Объявляет — const FIKRetargetPelvisMotionOp* PelvisMotionOp = Processor.GetFirstRetargetOpOfType<FIKRetargetPelvisMotionOp>();
939 Объявляет — const FRetargetSkeleton& SourceSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Source);
940 Перебор — for (FChainPairFK& ChainPair : ChainPairsFK)
942   Вызывает ChainPair.FKEncoder.EncodePose( SourceSkeleton, ChainPair.SourceBoneChain->BoneIndices, InSourceGlobalPose)
947   Вызывает ChainPair.FKDecoder.DecodePose( PelvisMotionOp, *ChainPair.Settings, ChainPair.TargetBoneChain->BoneIndices, ChainPair.FKEncoder, InSourceGlobalPose, SourceSkeleton, TargetSkeleton, OutTargetGlobalPose)
959 Цикл — for (int32 ChildIndex=0; ChildIndex<NonRetargetedChildrenToUpdate.Num(); ++ChildIndex)
961   Объявляет — int32 ChildBoneIndex = NonRetargetedChildrenToUpdate[ChildIndex];
962   Объявляет — const FTransform& ChildLocalTransform = ChildrenToUpdateLocalTransforms[ChildIndex];
963   Вызывает TargetSkeleton.UpdateGlobalTransformOfSingleBone(ChildBoneIndex, ChildLocalTransform, TargetSkeleton.OutputGlobalPose)
966 Ветка препроцессора — #if WITH_EDITOR
967   Вызывает SaveDebugData(OutTargetGlobalPose)
```

<a id="sym-68218"></a>

## FIKRetargetFKChainsOp::PostInitialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 971 · function

```
void FIKRetargetFKChainsOp::PostInitialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,FIKRigLogger & Log)
```

AST · строки 971–988

```
977 Объявляет — const FName TargetPelvisBoneName = Processor.GetPelvisBone(ERetargetSourceOrTarget::Target, ERetargetOpsToSearch::ProcessorOps);
978 Объявляет — const int32 TargetPelvisBoneIndex = TargetSkeleton.FindBoneIndexByName(TargetPelvisBoneName);
981 Перебор — for (FChainPairFK& FKChainPair : ChainPairsFK)
983   Вызывает FKChainPair.FKDecoder.InitializeIntermediateParentIndices( TargetPelvisBoneIndex, FKChainPair.TargetBoneChain->BoneIndices[0], TargetSkeleton)
```

<a id="sym-68219"></a>

## FIKRetargetFKChainsOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 990 · function

```
void FIKRetargetFKChainsOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

AST · строки 990–1000

```
993 Объявляет — const UIKRigDefinition* SourceIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Source);
994 Объявляет — const UIKRigDefinition* TargetIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Target);
995 Вызывает ApplyIKRigs(SourceIKRig, TargetIKRig)
998 Объявляет — static bool bForceRemap = true;
999 Вызывает Settings.ChainMapping.AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
```

<a id="sym-68220"></a>

## FIKRetargetFKChainsOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1002 · function

```
void FIKRetargetFKChainsOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

AST · строки 1002–1017

```
1008 Объявляет — const bool bAssignedSource = SourceOrTarget == ERetargetSourceOrTarget::Source;
1009 Объявляет — const UIKRigDefinition* SourceIKRig = bAssignedSource ? InIKRig : Settings.ChainMapping.GetIKRig(ERetargetSourceOrTarget::Source);
1010 Объявляет — const bool bAssignedTarget = SourceOrTarget == ERetargetSourceOrTarget::Target;
1011 Объявляет — const UIKRigDefinition* TargetIKRig = bAssignedTarget ? InIKRig : Settings.ChainMapping.GetIKRig(ERetargetSourceOrTarget::Target);
1012 Вызывает ApplyIKRigs(SourceIKRig, TargetIKRig)
1015 Объявляет — static bool bForceRemap = false;
1016 Вызывает Settings.ChainMapping.AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
```

<a id="sym-68221"></a>

## FIKRetargetFKChainsOp::CollectRetargetedBones

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1019 · function

```
void FIKRetargetFKChainsOp::CollectRetargetedBones(TSet<int32> & OutRetargetedBones) const
```

AST · строки 1019–1026

```
1022 Перебор — for (const FChainPairFK& FKChainPair : ChainPairsFK)
1024   Вызывает OutRetargetedBones.Append(FKChainPair.TargetBoneChain->BoneIndices)
```

<a id="sym-68222"></a>

## FIKRetargetFKChainsOp::GetCustomTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1028 · function

```
const UIKRigDefinition * FIKRetargetFKChainsOp::GetCustomTargetIKRig() const
```

AST · строки 1028–1031

```
1030 Возвращает Settings.IKRigAsset
```

<a id="sym-68223"></a>

## FIKRetargetFKChainsOp::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1033 · function

```
FRetargetChainMapping * FIKRetargetFKChainsOp::GetChainMapping()
```

Применяет унарный оператор & к Settings.ChainMapping и возвращает результат.

AST · строки 1033–1036

```
1035 Возвращает &Settings.ChainMapping
```

<a id="sym-68224"></a>

## FIKRetargetFKChainsOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1038 · function

```
void FIKRetargetFKChainsOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

AST · строки 1038–1047

```
1040 Перебор — for (FRetargetFKChainSettings& ChainSettings : Settings.ChainsToRetarget)
1042   Если (ChainSettings.TargetChainName == InOldChainName)
1044     Записывает в ChainSettings.TargetChainName значение InNewChainName
```

<a id="sym-68225"></a>

## FIKRetargetFKChainsOp::OnReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1049 · function

```
void FIKRetargetFKChainsOp::OnReinitPropertyEdited(const FPropertyChangedEvent * InPropertyChangedEvent)
```

AST · строки 1049–1054

```
1051 Объявляет — const UIKRigDefinition* SourceIKRig = Settings.ChainMapping.GetIKRig(ERetargetSourceOrTarget::Source);
1052 Объявляет — const UIKRigDefinition* TargetIKRig = Settings.IKRigAsset;
1053 Вызывает ApplyIKRigs(SourceIKRig, TargetIKRig)
```

<a id="sym-68226"></a>

## FIKRetargetFKChainsOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1056 · function

```
FIKRetargetOpSettingsBase * FIKRetargetFKChainsOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 1056–1059

```
1058 Возвращает &Settings
```

<a id="sym-68227"></a>

## FIKRetargetFKChainsOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1061 · function

```
const UScriptStruct * FIKRetargetFKChainsOp::GetSettingsType() const
```

Возвращает результат FIKRetargetFKChainsOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1061–1064

```
1063 Возвращает FIKRetargetFKChainsOpSettings::StaticStruct()
```

<a id="sym-68228"></a>

## FIKRetargetFKChainsOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1066 · function

```
const UScriptStruct * FIKRetargetFKChainsOp::GetType() const
```

Возвращает результат FIKRetargetFKChainsOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1066–1069

```
1068 Возвращает FIKRetargetFKChainsOp::StaticStruct()
```

<a id="sym-68229"></a>

## FIKRetargetFKChainsOp::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1071 · function

```
void FIKRetargetFKChainsOp::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

AST с фрагментами · строки 1071–1082

```
1073 Вызывает Super::PostLoad(InVersion)
1075 Если (InVersion >= FIKRigObjectVersion::OpsOwnChainMapping && InVersion < FIKRigObjectVersion::MovedChainMappingToFKChainOpSettings)
1078   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Settings.ChainMapping = ChainMapping_DEPRECATED;
1080   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68230"></a>

## FIKRetargetFKChainsOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1088 · function

```
void FIKRetargetFKChainsOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 1088–1139

```
1096 Если (!(Settings.bDrawChainLines || Settings.bDrawSingleBoneChains))
1098   Завершает вызов без значения
1102 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
1104 Перебор — for (const FFKChainDebugData& ChainDebugData : AllChainsDebugData)
1106   Объявляет — bool bIsSelected = InEditorState.SelectedChains.Contains(ChainDebugData.TargetChainName);
1107   Объявляет — FLinearColor Color = bIsSelected ? InEditorState.MainColor : InEditorState.MainColor * InEditorState.NonSelected;
1108   Объявляет — FTransform Start = ChainDebugData.StartTransform * InComponentTransform;
1109   Объявляет — FTransform End = ChainDebugData.EndTransform * InComponentTransform;
1112   Вызывает InPDI->SetHitProxy(new HIKRetargetEditorChainProxy(ChainDebugData.TargetChainName))
1113   Если (Settings.bDrawChainLines && !ChainDebugData.bIsSingleBoneChain)
1115     Вызывает InPDI->DrawLine( Start.GetLocation(), End.GetLocation(), Color, SDPG_Foreground, static_cast<float>(Settings.ChainDrawThickness * InComponentScale))
1122   Иначе
1122     Если (Settings.bDrawSingleBoneChains)
1125       Вызывает DrawWireSphere( InPDI, Start.GetLocation(), Color, Settings.ChainDrawSize, 12, SDPG_World, static_cast<float>(Settings.ChainDrawThickness * InComponentScale), 0.001f, false)
1137   Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-68231"></a>

## FIKRetargetFKChainsOp::SaveDebugData

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1141 · function

```
void FIKRetargetFKChainsOp::SaveDebugData(const TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 1141–1155

```
1143 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
1145 Вызывает AllChainsDebugData.Reset()
1146 Перебор — for (const FChainPairFK& ChainPair : ChainPairsFK)
1148   Объявляет — FFKChainDebugData ChainDebugData;
1149   Записывает в ChainDebugData.TargetChainName значение ChainPair.TargetBoneChain->ChainName
1150   Записывает в ChainDebugData.StartTransform значение OutTargetGlobalPose[ChainPair.TargetBoneChain->BoneIndices[0]]
1151   Записывает в ChainDebugData.EndTransform значение OutTargetGlobalPose[ChainPair.TargetBoneChain->BoneIndices.Last()]
1152   Записывает в ChainDebugData.bIsSingleBoneChain значение ChainPair.TargetBoneChain->BoneIndices.Num() <= 1
1153   Вызывает AllChainsDebugData.Add(ChainDebugData)
```

<a id="sym-68232"></a>

## FIKRetargetFKChainsOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1157 · function

```
void FIKRetargetFKChainsOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.ChainsToRetarget, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 1157–1160

```
1159 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.ChainsToRetarget, InChainName)
```

<a id="sym-68233"></a>

## FIKRetargetFKChainsOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1162 · function

```
bool FIKRetargetFKChainsOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.ChainsToRetarget, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1162–1165

```
1164 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.ChainsToRetarget, InChainName)
```

<a id="sym-68234"></a>

## FIKRetargetFKChainsOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1167 · function

```
uint8 * FIKRetargetFKChainsOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.ChainsToRetarget, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1167–1170

```
1169 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.ChainsToRetarget, InChainName)
```

<a id="sym-68235"></a>

## FIKRetargetFKChainsOp::ApplyIKRigs

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1174 · function

```
void FIKRetargetFKChainsOp::ApplyIKRigs(const UIKRigDefinition * InSourceIKRig,const UIKRigDefinition * InTargetIKRig)
```

AST · строки 1174–1220

```
1177 Записывает в Settings.IKRigAsset значение InTargetIKRig
1180 Вызывает Settings.ChainMapping.ReinitializeWithIKRigs(InSourceIKRig, InTargetIKRig)
1183 Если (!Settings.ChainMapping.IsReady())
1186   Завершает вызов без значения
1190 Объявляет — const TArray<FBoneChain>& AllTargetChains = Settings.IKRigAsset->GetRetargetChains();
1191 Объявляет — TArray<FName> RequiredTargetChains;
1192 Перебор — for (const FBoneChain& ChainToRetarget : AllTargetChains)
1194   Вызывает RequiredTargetChains.Add(ChainToRetarget.ChainName)
1198 Вызывает Settings.ChainsToRetarget.RemoveAll([&RequiredTargetChains](const FRetargetFKChainSettings& InChainSettings) { return !RequiredTargetChains.Contains(InChainSettings.TargetChainName); })
1204 Перебор — for (const FName RequiredTargetChain : RequiredTargetChains)
1206   Объявляет — bool bFound = false;
1207   Перебор — for (const FRetargetFKChainSettings& ChainToRetarget : Settings.ChainsToRetarget)
1209     Если (ChainToRetarget.TargetChainName == RequiredTargetChain)
1211       Записывает в bFound значение true
1212       Выходит из ближайшего цикла или switch — break;
1215   Если (!bFound)
1217     Вызывает Settings.ChainsToRetarget.Emplace(RequiredTargetChain)
```

<a id="sym-68236"></a>

## FIKRetargetFKChainsOp::ApplyIKRigs::__anon9d1800930402

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1199 · function

```
FIKRetargetFKChainsOp::ApplyIKRigs::__anon9d1800930402(const FRetargetFKChainSettings& InChainSettings)
```

Лямбда AST · строки 1199–1201

```
1198 Захват лямбды — [&RequiredTargetChains]
1200 Возвращает !RequiredTargetChains.Contains(InChainSettings.TargetChainName)
```

<a id="sym-68237"></a>

## UIKRetargetFKChainsController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1222 · function

```
FIKRetargetFKChainsOpSettings UIKRetargetFKChainsController::GetSettings()
```

AST · строки 1222–1225

```
1224 Возвращает *reinterpret_cast<FIKRetargetFKChainsOpSettings*>(OpSettingsToControl)
```

<a id="sym-68238"></a>

## UIKRetargetFKChainsController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FKChainsOp.cpp, строка 1227 · function

```
void UIKRetargetFKChainsController::SetSettings(FIKRetargetFKChainsOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 1227–1230

```
1229 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68239"></a>

## FIKRetargetFilterBoneOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 10 · function

```
const UClass * FIKRetargetFilterBoneOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetFilterBoneController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UIKRetargetFilterBoneController::StaticClass()
```

<a id="sym-68240"></a>

## FIKRetargetFilterBoneOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 15 · function

```
void FIKRetargetFilterBoneOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 15–24

```
18 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetFilterBoneOpSettings, BonesToFilter)};
19 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetFilterBoneOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68241"></a>

## FIKRetargetFilterBoneOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 26 · function

```
bool FIKRetargetFilterBoneOp::Initialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 26–52

```
32 Записывает в bIsInitialized значение false
34 Перебор — for (FFilterBoneData& FilterBoneData : Settings.BonesToFilter)
37   Записывает в FilterBoneData.TargetBone.BoneIndex значение TargetSkeleton.FindBoneIndexByName(FilterBoneData.TargetBone.BoneName)
38   Записывает в FilterBoneData.bIsReady значение FilterBoneData.TargetBone.BoneIndex != INDEX_NONE
39   Если (!FilterBoneData.bIsReady)
41     Вызывает Log.LogWarning(FText::Format( LOCTEXT("MissingSourceBone", "Filter Bone op refers to non-existant target bone, {0}."), FText::FromName(FilterBoneData.TargetBone.BoneName)))
48 Записывает в bIsInitialized значение true
50 Записывает в bResetPlayback значение true
51 Возвращает true
```

<a id="sym-68242"></a>

## FIKRetargetFilterBoneOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 54 · function

```
void FIKRetargetFilterBoneOp::Run(FIKRetargetProcessor & Processor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 54–84

```
61 Если (bResetPlayback)
64   Вызывает ResetFilters(OutTargetGlobalPose)
65   Записывает в bResetPlayback значение false
68 Объявляет — const FRetargetSkeleton& TargetSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Target);
69 Перебор — for (FFilterBoneData& FilterBoneData : Settings.BonesToFilter)
71   Если (!FilterBoneData.bIsReady)
73     Переходит к следующей итерации — continue;
76   Объявляет — FTransform TargetGlobalTransform = OutTargetGlobalPose[FilterBoneData.TargetBone.BoneIndex];
77   Объявляет — const FQuat FilteredRotation = FilterBoneData.Filter.Update(TargetGlobalTransform.GetRotation(), InDeltaTime, Settings.FilterSettings);
78   Объявляет — const FQuat FinalRotation = FQuat::FastLerp(TargetGlobalTransform.GetRotation(), FilteredRotation, Settings.Alpha).GetNormalized();
79   Вызывает TargetGlobalTransform.SetRotation(FinalRotation)
82   Вызывает TargetSkeleton.SetGlobalTransformAndUpdateChildren(FilterBoneData.TargetBone.BoneIndex, TargetGlobalTransform,OutTargetGlobalPose)
```

<a id="sym-68243"></a>

## FIKRetargetFilterBoneOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 86 · function

```
const UScriptStruct * FIKRetargetFilterBoneOp::GetSettingsType() const
```

Возвращает результат FIKRetargetFilterBoneOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FIKRetargetFilterBoneOpSettings::StaticStruct()
```

<a id="sym-68244"></a>

## FIKRetargetFilterBoneOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 91 · function

```
const UScriptStruct * FIKRetargetFilterBoneOp::GetType() const
```

Возвращает результат FIKRetargetFilterBoneOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает FIKRetargetFilterBoneOp::StaticStruct()
```

<a id="sym-68245"></a>

## FIKRetargetFilterBoneOp::OnPlaybackReset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 96 · function

```
void FIKRetargetFilterBoneOp::OnPlaybackReset()
```

AST · строки 96–102

```
98 Если (Settings.bResetPlayback)
100   Записывает в bResetPlayback значение true
```

<a id="sym-68246"></a>

## FIKRetargetFilterBoneOp::ResetFilters

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 104 · function

```
void FIKRetargetFilterBoneOp::ResetFilters(TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 104–115

```
106 Перебор — for (FFilterBoneData& FilterBoneData : Settings.BonesToFilter)
108   Если (!FilterBoneData.bIsReady)
110     Переходит к следующей итерации — continue;
113   Вызывает FilterBoneData.Filter.Reset()
```

<a id="sym-68247"></a>

## FIKRetargetFilterBoneOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 117 · function

```
FIKRetargetOpSettingsBase * FIKRetargetFilterBoneOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 117–120

```
119 Возвращает &Settings
```

<a id="sym-68248"></a>

## UIKRetargetFilterBoneController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 124 · function

```
FIKRetargetFilterBoneOpSettings UIKRetargetFilterBoneController::GetSettings()
```

AST · строки 124–127

```
126 Возвращает *reinterpret_cast<FIKRetargetFilterBoneOpSettings*>(OpSettingsToControl)
```

<a id="sym-68249"></a>

## UIKRetargetFilterBoneController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 129 · function

```
void UIKRetargetFilterBoneController::SetSettings(FIKRetargetFilterBoneOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68250"></a>

## UIKRetargetFilterBoneController::ClearBonesToFilter

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 134 · function

```
void UIKRetargetFilterBoneController::ClearBonesToFilter()
```

AST · строки 134–138

```
136 Объявляет — FIKRetargetFilterBoneOpSettings* Settings = reinterpret_cast<FIKRetargetFilterBoneOpSettings*>(OpSettingsToControl);
137 Вызывает Settings->BonesToFilter.Reset()
```

<a id="sym-68251"></a>

## UIKRetargetFilterBoneController::AddBoneToFilter

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 140 · function

```
void UIKRetargetFilterBoneController::AddBoneToFilter(const FName InTargetBone)
```

AST · строки 140–157

```
142 Объявляет — FIKRetargetFilterBoneOpSettings* Settings = reinterpret_cast<FIKRetargetFilterBoneOpSettings*>(OpSettingsToControl);
145 Перебор — for (FFilterBoneData& BonePair : Settings->BonesToFilter)
147   Если (BonePair.TargetBone == InTargetBone)
149     Завершает вызов без значения
154 Объявляет — FFilterBoneData NewBonePair;
155 Записывает в NewBonePair.TargetBone.BoneName значение InTargetBone
156 Вызывает Settings->BonesToFilter.Add(NewBonePair)
```

<a id="sym-68252"></a>

## UIKRetargetFilterBoneController::GetAllBonesToFilter

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FilterBoneOp.cpp, строка 159 · function

```
TArray<FName> UIKRetargetFilterBoneController::GetAllBonesToFilter()
```

AST · строки 159–170

```
161 Объявляет — TArray<FName> AllBonesToFilter;
163 Объявляет — FIKRetargetFilterBoneOpSettings* Settings = reinterpret_cast<FIKRetargetFilterBoneOpSettings*>(OpSettingsToControl);
164 Перебор — for (FFilterBoneData& BoneToFilter : Settings->BonesToFilter)
166   Вызывает AllBonesToFilter.Add(BoneToFilter.TargetBone.BoneName)
169 Возвращает MoveTemp(AllBonesToFilter)
```

<a id="sym-68253"></a>

## FFloorConstraintChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 20 · function

```
bool FFloorConstraintChainSettings::operator ==(const FFloorConstraintChainSettings & Other) const
```

AST · строки 20–25

```
22 Возвращает EnableFloorConstraint == Other.EnableFloorConstraint && FMath::IsNearlyEqualByULP(Alpha,Other.Alpha) && FMath::IsNearlyEqualByULP(MaintainHeightOffset, Other.MaintainHeightOffset)
```

<a id="sym-68254"></a>

## FIKRetargetFloorConstraintOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 27 · function

```
const UClass * FIKRetargetFloorConstraintOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetFloorConstraintController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UIKRetargetFloorConstraintController::StaticClass()
```

<a id="sym-68255"></a>

## FIKRetargetFloorConstraintOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 32 · function

```
void FIKRetargetFloorConstraintOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 32–93

```
35 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetFloorConstraintOpSettings, ChainsToAffect)};
36 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetFloorConstraintOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
43 Объявляет — const FIKRetargetFloorConstraintOpSettings* NewSettings = reinterpret_cast<const FIKRetargetFloorConstraintOpSettings*>(InSettingsToCopyFrom);
44 Перебор — for (const FFloorConstraintChainSettings& NewChainSettings : NewSettings->ChainsToAffect)
46   Перебор — for (FFloorConstraintChainSettings& ChainSettings : ChainsToAffect)
48     Если (ChainSettings.TargetChainName != NewChainSettings.TargetChainName)
50       Переходит к следующей итерации — continue;
54     Объявляет — const TArray<FName> IgnoreFoot = {GET_MEMBER_NAME_CHECKED(FFloorConstraintChainSettings, Foot)};
55     Вызывает FIKRetargetOpBase::CopyStructProperties( FFloorConstraintChainSettings::StaticStruct(), &NewChainSettings, &ChainSettings, IgnoreFoot)
62     Вызывает FIKRetargetOpBase::CopyStructProperties( FFloorConstraintFootDefinition::StaticStruct(), &NewChainSettings.Foot, &ChainSettings.Foot, TArray<FName>())
69     Объявляет — const TArray<FName> IgnoreToes = {GET_MEMBER_NAME_CHECKED(FFloorConstraintToesDefinition, AllToes)};
70     Вызывает FIKRetargetOpBase::CopyStructProperties( FFloorConstraintToesDefinition::StaticStruct(), &NewChainSettings.Toes, &ChainSettings.Toes, IgnoreToes)
77     Перебор — for (const FFloorConstraintToeDefinition& NewToe : NewChainSettings.Toes.AllToes)
79       Перебор — for (FFloorConstraintToeDefinition& Toe : ChainSettings.Toes.AllToes)
81         Если (Toe.ToeBone == NewToe.ToeBone)
83           Вызывает FIKRetargetOpBase::CopyStructProperties( FFloorConstraintToeDefinition::StaticStruct(), &NewToe, &Toe, TArray<FName>())
```

<a id="sym-68256"></a>

## FIKRetargetFloorConstraintOpSettings::AssignSkeletonAssets

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 96 · function

```
void FIKRetargetFloorConstraintOpSettings::AssignSkeletonAssets(const USkeleton * InSourceSkeleton,const USkeleton * InTargetSkeleton)
```

AST · строки 96–104

```
98 Вызывает FIKRetargetOpSettingsBase::AssignSkeletonAssets(InSourceSkeleton, InTargetSkeleton)
99 Перебор — for (FFloorConstraintChainSettings& Chain : ChainsToAffect)
101   Записывает в Chain.SourceSkeletonAsset значение InSourceSkeleton
102   Записывает в Chain.TargetSkeletonAsset значение InTargetSkeleton
```

<a id="sym-68257"></a>

## FFootConstraint::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 107 · function

```
void FFootConstraint::Initialize(const FTargetSkeleton & InTargetSkeleton,const FFloorConstraintFootDefinition & InFootSettings,const int32 InAnkleBoneIndex,FIKRigLogger & InLog)
```

AST · строки 107–149

```
113 Записывает в bReadyToRun значение false
115 Записывает в AnkleBoneIndex значение InAnkleBoneIndex
116 Если (!InTargetSkeleton.BoneNames.IsValidIndex(InAnkleBoneIndex))
118   Вызывает InLog.LogWarning(LOCTEXT("FootConstraintMissingAnkleBone", "Foot Constraint: missing target ankle bone."))
119   Завершает вызов без значения
122 Объявляет — const TArray<FTransform>& TargetRetargetPose = InTargetSkeleton.RetargetPoses.GetGlobalRetargetPose();
123 Записывает в CurrentAnkleGlobal значение TargetRetargetPose[AnkleBoneIndex]
125 Объявляет — const FVector MedialDirection = FVector::XAxisVector * (CurrentAnkleGlobal.GetLocation().X > 0.0 ? -1.0 : 1.0);
126 Объявляет — const FVector LateralDirection = MedialDirection * -1.0;
127 Объявляет — const FVector ToeDirection = FVector(0,1,0);
128 Объявляет — const FVector HeelDirection = -ToeDirection;
129 Объявляет — const FVector MedialOffset = MedialDirection * InFootSettings.MedialOffset;
130 Объявляет — const FVector LateralOffset = LateralDirection * InFootSettings.LateralOffset;
131 Объявляет — const FVector ToeOffset = ToeDirection * InFootSettings.ToeOffset;
132 Объявляет — const FVector HeelOffset = HeelDirection * InFootSettings.HeelOffset;
133 Объявляет — const FVector VerticalOffset = FVector(0,0, InFootSettings.VerticalOffset);
134 Объявляет — const FVector AnkleOnFloor = (CurrentAnkleGlobal.GetLocation() * FVector(1,1,0)) + VerticalOffset;
137 Записывает в PointsOrig[FrontMedial] значение AnkleOnFloor + ToeOffset + MedialOffset
138 Записывает в PointsOrig[FrontLateral] значение AnkleOnFloor + ToeOffset + LateralOffset
139 Записывает в PointsOrig[RearMedial] значение AnkleOnFloor + HeelOffset + MedialOffset
140 Записывает в PointsOrig[RearLateral] значение AnkleOnFloor + HeelOffset + LateralOffset
143 Записывает в PointsOrig[FrontMedial] значение CurrentAnkleGlobal.InverseTransformPosition(PointsOrig[FrontMedial])
144 Записывает в PointsOrig[FrontLateral] значение CurrentAnkleGlobal.InverseTransformPosition(PointsOrig[FrontLateral])
145 Записывает в PointsOrig[RearMedial] значение CurrentAnkleGlobal.InverseTransformPosition(PointsOrig[RearMedial])
146 Записывает в PointsOrig[RearLateral] значение CurrentAnkleGlobal.InverseTransformPosition(PointsOrig[RearLateral])
148 Записывает в bReadyToRun значение true
```

<a id="sym-68258"></a>

## FFootConstraint::UpdateBasePoints

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 151 · function

```
void FFootConstraint::UpdateBasePoints(const TArray<FTransform> & InGlobalPose,const FIKRigGoal * InGoal)
```

AST · строки 151–168

```
154 Если (InGoal)
156   Вызывает CurrentAnkleGlobal.SetLocation(InGoal->Position)
157   Вызывает CurrentAnkleGlobal.SetRotation(InGoal->Rotation.Quaternion())
159 Иначе
161   Записывает в CurrentAnkleGlobal значение InGlobalPose[AnkleBoneIndex]
164 Записывает в Points[FrontMedial] значение CurrentAnkleGlobal.TransformPosition(PointsOrig[FrontMedial])
165 Записывает в Points[FrontLateral] значение CurrentAnkleGlobal.TransformPosition(PointsOrig[FrontLateral])
166 Записывает в Points[RearMedial] значение CurrentAnkleGlobal.TransformPosition(PointsOrig[RearMedial])
167 Записывает в Points[RearLateral] значение CurrentAnkleGlobal.TransformPosition(PointsOrig[RearLateral])
```

<a id="sym-68259"></a>

## FFootConstraint::GetIndexOfLowestPoint

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 170 · function

```
int32 FFootConstraint::GetIndexOfLowestPoint()
```

AST · строки 170–186

```
172 Объявляет — int32 MinIndex = 0;
173 Объявляет — float MinValue = TNumericLimits<float>::Max();
175 Цикл — for (int32 i=0; i<Points.Num(); ++i)
177   Объявляет — const float Z = Points[i].Z;
178   Если (Z < MinValue)
180     Записывает в MinValue значение Z
181     Записывает в MinIndex значение i
185 Возвращает MinIndex
```

<a id="sym-68260"></a>

## FToeConstraint::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 188 · function

```
void FToeConstraint::Initialize(const FTargetSkeleton & InTargetSkeleton,const FFloorConstraintToesDefinition & InAllToeSettings,const FFloorConstraintToeDefinition & InToeSettings,const int32 InAnkleBoneIndex,FIKRigLogger & InLog)
```

AST · строки 188–223

```
195 Записывает в bToeReady значение false
197 Объявляет — const FName ToeBoneName = InToeSettings.ToeBone.BoneName;
198 Записывает в ToeBoneIndex значение InTargetSkeleton.FindBoneIndexByName(ToeBoneName)
199 Если (ToeBoneIndex == INDEX_NONE)
201   Вызывает InLog.LogWarning( FText::Format(LOCTEXT("FootConstraintMissingToeBone", "Floor Constraint: missing target toe bone, '{0}'."), FText::FromName(ToeBoneName)))
204   Завершает вызов без значения
207 Записывает в AnkleBoneIndex значение InAnkleBoneIndex
208 Если (InAnkleBoneIndex == INDEX_NONE)
210   Завершает вызов без значения
213 Записывает в Settings значение &InToeSettings
214 Записывает в AllToeSettings значение &InAllToeSettings
217 Объявляет — const TArray<FTransform>& GlobalRetargetPose = InTargetSkeleton.RetargetPoses.GetGlobalRetargetPose();
218 Записывает в InitialToeGlobal значение GlobalRetargetPose[ToeBoneIndex]
219 Объявляет — constexpr bool bUpdateLocalOffset = true;
220 Вызывает UpdateFramePoints(GlobalRetargetPose, nullptr, bUpdateLocalOffset)
222 Записывает в bToeReady значение true
```

<a id="sym-68261"></a>

## FToeConstraint::RunAfterParent

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 225 · function

```
void FToeConstraint::RunAfterParent(const FTargetSkeleton & InTargetSkeleton,TArray<FTransform> & OutGlobalPose,const FFloorConstraintChainSettings * InChainSettings,FIKRetargetFloorConstraintOpSettings & InOpSettings,const double InDeltaTime)
```

AST · строки 225–268

```
232 Если (!bToeReady)
234   Завершает вызов без значения
237 Объявляет — constexpr FIKRigGoal* NullGoal = nullptr;
238 Объявляет — bool bUpdateLocalOffset = false;
239 Вызывает UpdateFramePoints(OutGlobalPose, NullGoal, bUpdateLocalOffset)
242 Объявляет — double ThetaRadians = CalcToeCorrectionAngle();
245 Объявляет — FOneEuroFilterSettings OneEuroFilterSettings;
246 Записывает в OneEuroFilterSettings.CutoffFrequency значение AllToeSettings->CutoffFrequency
247 Записывает в OneEuroFilterSettings.Responsiveness значение AllToeSettings->Responsiveness
248 Записывает в OneEuroFilterSettings.VelocityCutoffFrequency значение AllToeSettings->VelocityCutoffFrequency
249 Записывает в ThetaRadians значение AngleFilter.Update(ThetaRadians, InDeltaTime, OneEuroFilterSettings)
252 Объявляет — const float Alpha = AllToeSettings->Alpha * InChainSettings->Alpha * InOpSettings.Alpha;
253 Записывает в ThetaRadians значение FMath::Lerp(0, ThetaRadians, Alpha)
256 Объявляет — const FQuat DeltaRotation = FQuat(PitchAxis, ThetaRadians);
259 Объявляет — FTransform NewToeGlobal = OutGlobalPose[ToeBoneIndex];
260 Вызывает NewToeGlobal.SetRotation(DeltaRotation * NewToeGlobal.GetRotation())
261 Вызывает InTargetSkeleton.SetGlobalTransformAndUpdateChildren(ToeBoneIndex, NewToeGlobal, OutGlobalPose)
263 Ветка препроцессора — #if WITH_EDITOR
265   Записывает в bUpdateLocalOffset значение true
266   Вызывает UpdateFramePoints(OutGlobalPose, NullGoal, bUpdateLocalOffset)
```

<a id="sym-68262"></a>

## FToeConstraint::UpdateFramePoints

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 270 · function

```
void FToeConstraint::UpdateFramePoints(const TArray<FTransform> & InGlobalPose,const FIKRigGoal * InGoal,bool bUpdateLocalOffset)
```

AST · строки 270–307

```
275 Объявляет — FTransform CurrentAnkleGlobal;
276 Если (InGoal)
278   Вызывает CurrentAnkleGlobal.SetLocation(InGoal->Position)
279   Вызывает CurrentAnkleGlobal.SetRotation(InGoal->Rotation.Quaternion())
281 Иначе
283   Записывает в CurrentAnkleGlobal значение InGlobalPose[AnkleBoneIndex]
286 Объявляет — const FTransform CurrentLocalToe = InGlobalPose[ToeBoneIndex].GetRelativeTransform(InGlobalPose[AnkleBoneIndex]);
287 Записывает в CurrentToeGlobal значение CurrentLocalToe * CurrentAnkleGlobal
289 Если (bUpdateLocalOffset && Settings)
292   Объявляет — FVector EndOffset = FVector::UnitY() * Settings->Length;
293   Объявляет — const FQuat YawRotation = FQuat(FVector::ZAxisVector, FMath::DegreesToRadians(Settings->YawOffset));
294   Записывает в EndOffset значение YawRotation.RotateVector(EndOffset)
295   Объявляет — FVector EndPoint = InitialToeGlobal.GetLocation() + EndOffset;
296   Записывает в EndPoint.Z значение Settings->VerticalOffset
297   Записывает в EndRelativeToToe значение InitialToeGlobal.InverseTransformPosition(EndPoint)
300   Объявляет — const FVector InitialGlobalPitchAxis = YawRotation.RotateVector(FVector::UnitX());
301   Записывает в PitchAxisRelativeToToe значение InitialToeGlobal.InverseTransformVector(InitialGlobalPitchAxis)
304 Записывает в Start значение CurrentToeGlobal.GetLocation()
305 Записывает в End значение CurrentToeGlobal.TransformPosition(EndRelativeToToe)
306 Записывает в PitchAxis значение CurrentToeGlobal.TransformVector(PitchAxisRelativeToToe)
```

<a id="sym-68263"></a>

## FToeConstraint::CalcToeCorrectionAngle

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 309 · function

```
double FToeConstraint::CalcToeCorrectionAngle()
```

AST · строки 309–424

```
311 Если (End.Z >= 0)
313   Возвращает 0
316 Объявляет — const FVector r = End - Start;
317 Если (r.IsNearlyZero())
319   Возвращает 0
377 Объявляет — const double a = r.Z;
379 Объявляет — const FVector& k = PitchAxis;
380 Объявляет — const FVector kxr = FVector::CrossProduct(k, r);
381 Объявляет — const double b = kxr.Z;
383 Объявляет — const double c = k.Z * FVector::DotProduct(k, r);
387 Объявляет — const double A = a - c;
388 Объявляет — const double B = b;
389 Объявляет — const double C = c + Start.Z;
392 Объявляет — const double R = FMath::Sqrt(A*A + B*B);
393 Если (R < UE_SMALL_NUMBER)
395   Возвращает 0
398 Объявляет — const double Phi = FMath::Atan2(B, A);
399 Объявляет — double X = -C / R;
400 Записывает в X значение FMath::Clamp(X, -1.0, 1.0)
401 Объявляет — const double AcosX = FMath::Acos(X);
404 Объявляет — const double ThetaA = FMath::UnwindRadians(Phi + AcosX);
405 Объявляет — const double ThetaB = FMath::UnwindRadians(Phi - AcosX);
409 Если (ThetaA >= 0.0 && ThetaB >= 0.0)
412   Возвращает (ThetaA <= ThetaB) ? ThetaA : ThetaB
414 Если (ThetaA >= 0.0)
416   Возвращает ThetaA
418 Если (ThetaB >= 0.0)
420   Возвращает ThetaB
423 Возвращает 0
```

<a id="sym-68264"></a>

## FFootConstraint::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 426 · function

```
void FFootConstraint::Run(FIKRigGoal & InOutGoal,const TArray<FTransform> & OutTargetGlobalPose,const FFloorConstraintChainSettings & InChainSettings,const FIKRetargetFloorConstraintOpSettings & InOpSettings)
```

AST · строки 426–446

```
432 Если (!bReadyToRun)
434   Завершает вызов без значения
438 Вызывает UpdateBasePoints(OutTargetGlobalPose, &InOutGoal)
439 Объявляет — const int32 LowestBasePointIndex = GetIndexOfLowestPoint();
440 Объявляет — const double BaseHeight = Points[LowestBasePointIndex].Z;
441 Объявляет — const double BaseDelta = BaseHeight < 0.0f ? FMath::Abs(BaseHeight) : 0.0;
444 Объявляет — const double Alpha = InChainSettings.Alpha * InOpSettings.Alpha;
445 Обновляет InOutGoal.Position.Z операцией += с BaseDelta * Alpha
```

<a id="sym-68265"></a>

## FFloorConstraint::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 448 · function

```
void FFloorConstraint::Initialize(const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FFloorConstraintChainSettings & InSettings)
```

AST · строки 448–462

```
453 Записывает в IKGoalName значение InTargetBoneChain.IKGoalName
454 Записывает в SourceEndBoneIndex значение InSourceBoneChain.BoneIndices.Last()
455 Записывает в TargetEndBoneIndex значение InTargetBoneChain.BoneIndices.Last()
456 Записывает в Settings значение &InSettings
459 Объявляет — const FTransform& SourceEndBoneRefPose = InSourceBoneChain.RefPoseGlobalTransforms.Last();
460 Объявляет — const FTransform& TargetEndBoneRefPose = InTargetBoneChain.RefPoseGlobalTransforms.Last();
461 Записывает в HeightOffsetInRefPose значение TargetEndBoneRefPose.GetTranslation().Z - SourceEndBoneRefPose.GetTranslation().Z
```

<a id="sym-68266"></a>

## FFloorConstraint::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 464 · function

```
void FFloorConstraint::Run(const FTargetSkeleton & InTargetSkeleton,FIKRigGoalContainer & InGoalContainer,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose,const FIKRetargetFloorConstraintOpSettings & InOpSettings)
```

AST · строки 464–515

```
471 Если (!Settings->EnableFloorConstraint)
473   Завершает вызов без значения
476 Если (FMath::IsNearlyZero(Settings->Alpha))
478   Завершает вызов без значения
482 Объявляет — FIKRigGoal* GoalPtr = InGoalContainer.FindGoalByName(IKGoalName);
483 Если (!ensure(GoalPtr))
485   Завершает вызов без значения
487 Объявляет — FIKRigGoal& Goal = *GoalPtr;
492 Объявляет — const float FalloffStartHeight = InOpSettings.HeightFalloffOffset;
493 Объявляет — float FalloffEndHeight = FalloffStartHeight + FMath::Max(0.0, InOpSettings.HeightFalloffDistance);
496 Объявляет — const FTransform& CurrentSourceEndGlobal = InSourceGlobalPose[SourceEndBoneIndex];
497 Объявляет — const float SourceHeight = FMath::Abs(CurrentSourceEndGlobal.GetLocation().Z);
500 Если (SourceHeight < FalloffEndHeight)
503   Объявляет — const double FalloffRange = FMath::Max(1.0,FalloffEndHeight - FalloffStartHeight);
504   Объявляет — const double Falloff = SourceHeight < FalloffStartHeight ? 1.0f : 1.0f - (SourceHeight - FalloffStartHeight) / FalloffRange;
505   Объявляет — const double Weight = Falloff * Settings->Alpha * InOpSettings.Alpha;
506   Объявляет — const double HeightOffset = FMath::Lerp(0.0f, HeightOffsetInRefPose, Settings->MaintainHeightOffset);
507   Объявляет — const double TargetHeight = SourceHeight + HeightOffset;
510   Записывает в Goal.Position.Z значение FMath::Lerp(Goal.Position.Z, TargetHeight, Weight)
514 Вызывает FootConstraint.Run(Goal, OutTargetGlobalPose, *Settings, InOpSettings)
```

<a id="sym-68267"></a>

## FIKRetargetFloorConstraintOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 517 · function

```
bool FIKRetargetFloorConstraintOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 517–592

```
524 Записывает в bIsInitialized значение false
527 Объявляет — const FIKRetargetRunIKRigOp* ParentOp = reinterpret_cast<const FIKRetargetRunIKRigOp*>(InParentOp);
528 Если (ParentOp->Settings.IKRigAsset == nullptr)
530   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingIKRig", "{0}, is missing an IK rig. No chains can be retargeted."), FText::FromName(GetName())))
532   Возвращает false
536 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
537 Вызывает FloorConstraints.Reset()
538 Перебор — for (const FFloorConstraintChainSettings& ChainSettings : Settings.ChainsToAffect)
540   Объявляет — const FName TargetChainName = ChainSettings.TargetChainName;
541   Объявляет — const FResolvedBoneChain* TargetBoneChain = BoneChains.GetResolvedBoneChainByName(TargetChainName, ERetargetSourceOrTarget::Target,ParentOp->Settings.IKRigAsset);
542   Если (!TargetBoneChain)
544     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("FloorConstraintChainNotFound", "Floor Constraint: target chain not found in IK Rig, '{0}."), FText::FromName(TargetChainName)))
546     Переходит к следующей итерации — continue;
549   Если (TargetBoneChain->IKGoalName == NAME_None)
551     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("FloorConstraintIKNotFound", "Floor Constraint: target chain has no IK Goal, '{0}."), FText::FromName(TargetChainName)))
553     Переходит к следующей итерации — continue;
557   Объявляет — const FName SourceChainName = ParentOp->ChainMapping.GetChainMappedTo(TargetChainName, ERetargetSourceOrTarget::Target);
558   Объявляет — const FResolvedBoneChain* SourceBoneChain = BoneChains.GetResolvedBoneChainByName(SourceChainName, ERetargetSourceOrTarget::Source);
559   Если (!SourceBoneChain)
561     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("FloorConstraintChainNotMapped", "Floor Constraint: found IK chain that was not mapped to a source chain, '{0}."), FText::FromName(TargetChainName)))
563     Переходит к следующей итерации — continue;
567   Если (ChainSettings.EnableFloorConstraint)
569     Объявляет — FFloorConstraint& FloorConstraint = FloorConstraints.Emplace_GetRef();
570     Вызывает FloorConstraint.Initialize(*SourceBoneChain, *TargetBoneChain, ChainSettings)
573     Если (ChainSettings.bUseFoot || ChainSettings.bUseToes)
575       Вызывает FloorConstraint.FootConstraint.Initialize(InTargetSkeleton, ChainSettings.Foot, FloorConstraint.TargetEndBoneIndex, InLog)
579     Если (ChainSettings.bUseToes)
581       Перебор — for (const FFloorConstraintToeDefinition& ToeSettings : ChainSettings.Toes.AllToes)
583         Объявляет — FToeConstraint& Toe = FloorConstraint.ToeConstraints.Emplace_GetRef();
584         Вызывает Toe.Initialize(InTargetSkeleton, ChainSettings.Toes, ToeSettings, FloorConstraint.TargetEndBoneIndex, InLog)
590 Записывает в bIsInitialized значение true
591 Возвращает true
```

<a id="sym-68268"></a>

## FIKRetargetFloorConstraintOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 594 · function

```
void FIKRetargetFloorConstraintOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 594–610

```
604 Объявляет — const FTargetSkeleton& TargetSkeleton = InProcessor.GetTargetSkeleton();
605 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
606 Перебор — for (FFloorConstraint& FloorConstraint : FloorConstraints)
608   Вызывает FloorConstraint.Run(TargetSkeleton,GoalContainer, InSourceGlobalPose, OutTargetGlobalPose, Settings)
```

<a id="sym-68269"></a>

## FIKRetargetFloorConstraintOp::RunAfterParent

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 612 · function

```
void FIKRetargetFloorConstraintOp::RunAfterParent(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 612–638

```
620 Объявляет — const FTargetSkeleton& TargetSkeleton = InProcessor.GetTargetSkeleton();
621 Перебор — for (FFloorConstraint& FloorConstraint : FloorConstraints)
623   Если (!FloorConstraint.FootConstraint.bReadyToRun)
625     Переходит к следующей итерации — continue;
628   Ветка препроцессора — #if WITH_EDITOR
630     Вызывает FloorConstraint.FootConstraint.UpdateBasePoints(OutTargetGlobalPose, nullptr)
633   Перебор — for (FToeConstraint& Toe : FloorConstraint.ToeConstraints)
635     Вызывает Toe.RunAfterParent(TargetSkeleton, OutTargetGlobalPose, FloorConstraint.Settings, Settings, InDeltaTime)
```

<a id="sym-68270"></a>

## FIKRetargetFloorConstraintOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 640 · function

```
void FIKRetargetFloorConstraintOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

AST · строки 640–646

```
643 Объявляет — constexpr bool bSkipUnmappedChains = false;
644 Объявляет — constexpr bool bSkipNonIKChains = true;
645 Вызывает IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig(Settings.ChainsToAffect, InParentOp, bSkipUnmappedChains, bSkipNonIKChains)
```

<a id="sym-68271"></a>

## FIKRetargetFloorConstraintOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 648 · function

```
void FIKRetargetFloorConstraintOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

AST · строки 648–657

```
654 Объявляет — constexpr bool bSkipUnmappedChains = false;
655 Объявляет — constexpr bool bSkipNonIKChains = true;
656 Вызывает IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig(Settings.ChainsToAffect, InParentOp, bSkipUnmappedChains, bSkipNonIKChains)
```

<a id="sym-68272"></a>

## FIKRetargetFloorConstraintOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 659 · function

```
FIKRetargetOpSettingsBase * FIKRetargetFloorConstraintOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 659–662

```
661 Возвращает &Settings
```

<a id="sym-68273"></a>

## FIKRetargetFloorConstraintOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 664 · function

```
const UScriptStruct * FIKRetargetFloorConstraintOp::GetSettingsType() const
```

Возвращает результат FIKRetargetFloorConstraintOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает FIKRetargetFloorConstraintOpSettings::StaticStruct()
```

<a id="sym-68274"></a>

## FIKRetargetFloorConstraintOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 669 · function

```
const UScriptStruct * FIKRetargetFloorConstraintOp::GetType() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает StaticStruct()
```

<a id="sym-68275"></a>

## FIKRetargetFloorConstraintOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 674 · function

```
const UScriptStruct * FIKRetargetFloorConstraintOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-68276"></a>

## FIKRetargetFloorConstraintOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 679 · function

```
void FIKRetargetFloorConstraintOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

Передаёт управление IKRetargetOpUtils::OnRetargetChainRenamed с аргументами Settings.ChainsToAffect, InOldChainName, InNewChainName. Сам вызов записан как отдельная инструкция.

AST · строки 679–682

```
681 Вызывает IKRetargetOpUtils::OnRetargetChainRenamed(Settings.ChainsToAffect, InOldChainName, InNewChainName)
```

<a id="sym-68277"></a>

## FIKRetargetFloorConstraintOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 684 · function

```
void FIKRetargetFloorConstraintOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

AST · строки 684–692

```
689 Объявляет — constexpr bool bSkipUnmappedChains = false;
690 Объявляет — constexpr bool bSkipNonIKChains = true;
691 Вызывает IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig(Settings.ChainsToAffect, &InParentOp, bSkipUnmappedChains, bSkipNonIKChains)
```

<a id="sym-68278"></a>

## FIKRetargetFloorConstraintOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 699 · function

```
void FIKRetargetFloorConstraintOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.ChainsToAffect, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 699–702

```
701 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.ChainsToAffect, InChainName)
```

<a id="sym-68279"></a>

## FIKRetargetFloorConstraintOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 704 · function

```
bool FIKRetargetFloorConstraintOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.ChainsToAffect, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.ChainsToAffect, InChainName)
```

<a id="sym-68280"></a>

## FIKRetargetFloorConstraintOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 709 · function

```
uint8 * FIKRetargetFloorConstraintOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.ChainsToAffect, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–712

```
711 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.ChainsToAffect, InChainName)
```

<a id="sym-68281"></a>

## FIKRetargetFloorConstraintOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 714 · function

```
void FIKRetargetFloorConstraintOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InTargetTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 714–761

```
721 Объявляет — static FLinearColor FootColor = FLinearColor::Green;
722 Объявляет — static FLinearColor ToeColor = FLinearColor::Blue;
723 Объявляет — constexpr float PointSize = 5.0f;
724 Объявляет — constexpr float LineThickness = 0.5f;
726 Объявляет — auto DrawFootFrame = [&](const FFootConstraint& InFoot, const FTransform& InComponentTransform) { const FVector FrontMedial = InComponentTransform.TransformPosition(InFoot.Points[FFootConstraint::FrontMedial]); const FVector FrontLateral = InComponentTransform.TransformPosition(InFoot.Points[FFootConstraint::FrontLateral]); const FVector RearMedial = InComponentTransform.TransformPosition(InFoot.Points[FFootConstraint::RearMedial]); const FVector RearLateral = InComponentTransform.TransformPosition(InFoot.Points[FFootConstraint::RearLateral]); InPDI->DrawPoint(RearMedial, FootColor, PointSize, SDPG_Foreground); InPDI->DrawPoint(RearLateral, FootColor, PointSize, SDPG_Foreground); InPDI->DrawPoint(FrontMedial, FootColor, PointSize, SDPG_Foreground); InPDI->DrawPoint(FrontLateral, FootColor, PointSize, SDPG_Foreground); DrawDashedLine(InPDI, RearMedial, RearLateral, FootColor, 1, SDPG_Foreground); DrawDashedLine(InPDI, RearMedial, FrontMedial, FootColor, 1, SDPG_Foreground); DrawDashedLine(InPDI, RearLateral, FrontLateral, FootColor, 1, SDPG_Foreground); DrawDashedLine(InPDI, FrontMedial, FrontLateral, FootColor, 1, SDPG_Foreground); };
744 Перебор — for (const FFloorConstraint& FloorConstraint : FloorConstraints)
746   Если (FloorConstraint.FootConstraint.bReadyToRun)
748     Вызывает DrawFootFrame(FloorConstraint.FootConstraint, InTargetTransform)
750     Перебор — for (const FToeConstraint& Toe : FloorConstraint.ToeConstraints)
752       Объявляет — const FVector ToeStart = InTargetTransform.TransformPosition(Toe.Start);
753       Объявляет — const FVector ToeEnd = InTargetTransform.TransformPosition(Toe.End);
754       Вызывает InPDI->DrawPoint(ToeEnd, ToeColor, PointSize, SDPG_Foreground)
755       Вызывает InPDI->DrawLine(ToeStart, ToeEnd, ToeColor, SDPG_Foreground, LineThickness)
757       Вызывает InPDI->DrawLine(ToeStart, ToeStart + Toe.PitchAxis, FLinearColor::Red, SDPG_Foreground, LineThickness)
```

<a id="sym-68282"></a>

## FIKRetargetFloorConstraintOp::DebugDraw::__anon2c2d2ef30102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 727 · function

```
FIKRetargetFloorConstraintOp::DebugDraw::__anon2c2d2ef30102(const FFootConstraint& InFoot, const FTransform& InComponentTransform)
```

Лямбда AST · строки 727–742

```
726 Захват лямбды — [&]
728 Объявляет — const FVector FrontMedial = InComponentTransform.TransformPosition(InFoot.Points[FFootConstraint::FrontMedial]);
729 Объявляет — const FVector FrontLateral = InComponentTransform.TransformPosition(InFoot.Points[FFootConstraint::FrontLateral]);
730 Объявляет — const FVector RearMedial = InComponentTransform.TransformPosition(InFoot.Points[FFootConstraint::RearMedial]);
731 Объявляет — const FVector RearLateral = InComponentTransform.TransformPosition(InFoot.Points[FFootConstraint::RearLateral]);
733 Вызывает InPDI->DrawPoint(RearMedial, FootColor, PointSize, SDPG_Foreground)
734 Вызывает InPDI->DrawPoint(RearLateral, FootColor, PointSize, SDPG_Foreground)
735 Вызывает InPDI->DrawPoint(FrontMedial, FootColor, PointSize, SDPG_Foreground)
736 Вызывает InPDI->DrawPoint(FrontLateral, FootColor, PointSize, SDPG_Foreground)
738 Вызывает DrawDashedLine(InPDI, RearMedial, RearLateral, FootColor, 1, SDPG_Foreground)
739 Вызывает DrawDashedLine(InPDI, RearMedial, FrontMedial, FootColor, 1, SDPG_Foreground)
740 Вызывает DrawDashedLine(InPDI, RearLateral, FrontLateral, FootColor, 1, SDPG_Foreground)
741 Вызывает DrawDashedLine(InPDI, FrontMedial, FrontLateral, FootColor, 1, SDPG_Foreground)
```

<a id="sym-68283"></a>

## UIKRetargetFloorConstraintController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 765 · function

```
FIKRetargetFloorConstraintOpSettings UIKRetargetFloorConstraintController::GetSettings()
```

AST · строки 765–768

```
767 Возвращает *reinterpret_cast<FIKRetargetFloorConstraintOpSettings*>(OpSettingsToControl)
```

<a id="sym-68284"></a>

## UIKRetargetFloorConstraintController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/FloorConstraintOp.cpp, строка 770 · function

```
void UIKRetargetFloorConstraintController::SetSettings(FIKRetargetFloorConstraintOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 770–773

```
772 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68285"></a>

## FIKChainRetargeter::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 23 · function

```
bool FIKChainRetargeter::Initialize(const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FRetargetIKChainSettings & InSettings,FIKRigLogger & InLog)
```

AST · строки 23–65

```
29 Если (InSourceBoneChain.BoneIndices.Num() < 2)
31   Вызывает InLog.LogWarning(LOCTEXT("SourceChainLessThanThree", "IK Chains Op: trying to retarget source bone chain with IK but it has less than 2 joints."))
32   Возвращает false
36 Записывает в SourceBoneChain значение &InSourceBoneChain
37 Записывает в TargetBoneChain значение &InTargetBoneChain
38 Записывает в Settings значение &InSettings
41 Объявляет — const FTransform& InitialSourceStartGlobal = InSourceBoneChain.RefPoseGlobalTransforms[0];
42 Объявляет — const FTransform& InitialSourceEndGlobal = InSourceBoneChain.RefPoseGlobalTransforms.Last();
43 Объявляет — const float InitialStartLength = static_cast<float>((InitialSourceStartGlobal.GetLocation() - InitialSourceEndGlobal.GetLocation()).Size());
44 Если (InitialStartLength <= UE_KINDA_SMALL_NUMBER)
46   Вызывает InLog.LogWarning(LOCTEXT("SourceZeroLengthIK", "IK Chains Op: found zero-length source bone chain."))
47   Возвращает false
49 Записывает в InvInitialLengthSource значение 1.0f / InitialStartLength
52 Объявляет — const FTransform& InitialTargetStartGlobal = InTargetBoneChain.RefPoseGlobalTransforms[0];
53 Объявляет — const FTransform& InitialTargetEndGlobal = InTargetBoneChain.RefPoseGlobalTransforms.Last();
54 Записывает в InitialTargetChainLength значение static_cast<float>((InitialTargetStartGlobal.GetTranslation() - InitialTargetEndGlobal.GetTranslation()).Size())
55 Если (InitialTargetChainLength <= UE_KINDA_SMALL_NUMBER)
57   Вызывает InLog.LogWarning(LOCTEXT("TargetZeroLengthIK", "IK Retargeter trying to retarget target bone chain with IK, but it is zero length!"))
58   Возвращает false
62 Записывает в InitialTargetEndRelativeToSourceEnd значение InitialTargetEndGlobal.GetRelativeTransform(InitialSourceEndGlobal)
64 Возвращает true
```

<a id="sym-68286"></a>

## FIKChainRetargeter::GenerateGoalTransform

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 67 · function

```
const FTransform & FIKChainRetargeter::GenerateGoalTransform(const FIKRetargetPelvisMotionOp * InPelvisMotionOp,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & InTargetGlobalPose,const FRetargetSkeleton & InSourceSkeleton,const FRetargetSkeleton & InTargetSkeleton)
```

Границы Ctags · строки 67–79

```
75 Вызывает GoalOutput.SetRotation( CalculateGoalRotation(InSourceGlobalPose) )
77 Вызывает GoalOutput.SetTranslation( CalculateGoalPosition(InPelvisMotionOp, InSourceGlobalPose, InTargetGlobalPose, InSourceSkeleton, InTargetSkeleton) )
78 Возвращает GoalOutput
```

<a id="sym-68287"></a>

## FIKChainRetargeter::CalculateGoalRotation

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 81 · function

```
FQuat FIKChainRetargeter::CalculateGoalRotation(const TArray<FTransform> & InSourceGlobalPose) const
```

AST · строки 81–106

```
84 Объявляет — const int32 SourceEndBoneIndex = SourceBoneChain->BoneIndices.Last();
85 Объявляет — const FTransform& InitialSourceEndGlobal = SourceBoneChain->RefPoseGlobalTransforms.Last();
86 Объявляет — const FTransform& InitialTargetEndGlobal = TargetBoneChain->RefPoseGlobalTransforms.Last();
87 Объявляет — const FTransform& CurrentSourceEndGlobal = InSourceGlobalPose[SourceEndBoneIndex];
90 Объявляет — const FQuat CurrentSourceEndRotation = CurrentSourceEndGlobal.GetRotation();
91 Объявляет — const FQuat SourceDeltaRotation = (CurrentSourceEndRotation * InitialSourceEndGlobal.GetRotation().Inverse()).GetNormalized();
92 Объявляет — FQuat GoalRotation = SourceDeltaRotation * InitialTargetEndGlobal.GetRotation();
95 Объявляет — const double BlendToSourceRotation = Settings->BlendToSource * Settings->BlendToSourceRotation;
96 Если (BlendToSourceRotation > UE_KINDA_SMALL_NUMBER)
98   Записывает в GoalRotation значение FQuat::FastLerp(GoalRotation, CurrentSourceEndRotation, BlendToSourceRotation)
99   Вызывает GoalRotation.Normalize()
103 Записывает в GoalRotation значение GoalRotation * Settings->StaticRotationOffset.Quaternion()
105 Возвращает MoveTemp(GoalRotation)
```

<a id="sym-68288"></a>

## FIKChainRetargeter::CalculateGoalPosition

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 108 · function

```
FVector FIKChainRetargeter::CalculateGoalPosition(const FIKRetargetPelvisMotionOp * InPelvisMotionOp,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & InTargetGlobalPose,const FRetargetSkeleton & InSourceSkeleton,const FRetargetSkeleton & InTargetSkeleton) const
```

AST · строки 108–168

```
115 Объявляет — const int32 SourceStartBoneIndex = SourceBoneChain->BoneIndices[0];
116 Объявляет — const int32 SourceEndBoneIndex = SourceBoneChain->BoneIndices.Last();
117 Объявляет — const FTransform& CurrentSourceStartGlobal = InSourceGlobalPose[SourceStartBoneIndex];
118 Объявляет — const FTransform& CurrentSourceEndGlobal = InSourceGlobalPose[SourceEndBoneIndex];
121 Объявляет — const FVector CurrentSourceChainVector = CurrentSourceEndGlobal.GetLocation() - CurrentSourceStartGlobal.GetLocation();
122 Объявляет — double CurrentSourceChainLength;
123 Объявляет — FVector CurrentSourceChainDirection;
124 Вызывает CurrentSourceChainVector.ToDirectionAndLength(CurrentSourceChainDirection, CurrentSourceChainLength)
125 Объявляет — const double NormalizedLimbLength = CurrentSourceChainLength * InvInitialLengthSource;
126 Объявляет — const FVector CurrentSourceEndDirectionNormalized = CurrentSourceChainDirection * NormalizedLimbLength;
129 Объявляет — const FVector PelvisTranslationDelta = InPelvisMotionOp ? InPelvisMotionOp->GetPelvisTranslationOffset() : FVector::ZeroVector;
130 Объявляет — const FVector AffectIKWeights = InPelvisMotionOp ? InPelvisMotionOp->GetAffectIKWeightAsVector() : FVector::ZeroVector;
131 Объявляет — const FVector InvAffectIKWeights = FVector::OneVector - AffectIKWeights;
132 Объявляет — const FVector InvRootModification = PelvisTranslationDelta * InvAffectIKWeights;
133 Объявляет — const int32 TargetStartBoneIndex = TargetBoneChain->BoneIndices[0];
134 Объявляет — const FVector CurrentTargetStartLocation = InTargetGlobalPose[TargetStartBoneIndex].GetTranslation() - InvRootModification;
135 Объявляет — FVector GoalPosition = CurrentTargetStartLocation + (CurrentSourceEndDirectionNormalized * InitialTargetChainLength);
138 Объявляет — const double BlendToSourceTranslation = Settings->BlendToSource * Settings->BlendToSourceTranslation;
139 Если (BlendToSourceTranslation > UE_KINDA_SMALL_NUMBER)
141   Объявляет — const FVector Weight = BlendToSourceTranslation * Settings->BlendToSourceWeights;
142   Объявляет — FVector SourceLocation = CurrentSourceEndGlobal.GetLocation();
143   Если (Settings->ApplyPelvisOffsetToSourceGoals)
145     Обновляет SourceLocation операцией += с PelvisTranslationDelta * AffectIKWeights
147   Записывает в GoalPosition.X значение FMath::Lerp(GoalPosition.X, SourceLocation.X, Weight.X)
148   Записывает в GoalPosition.Y значение FMath::Lerp(GoalPosition.Y, SourceLocation.Y, Weight.Y)
149   Записывает в GoalPosition.Z значение FMath::Lerp(GoalPosition.Z, SourceLocation.Z, Weight.Z)
153 Обновляет GoalPosition операцией += с Settings->StaticOffset
156 Обновляет GoalPosition операцией += с GoalOutput.GetRotation().RotateVector(Settings->StaticLocalOffset)
159 Обновляет GoalPosition.Z операцией *= с Settings->ScaleVertical
162 Если (!FMath::IsNearlyEqual(Settings->Extension, 1.0f))
164   Записывает в GoalPosition значение CurrentTargetStartLocation + (GoalPosition - CurrentTargetStartLocation) * Settings->Extension
167 Возвращает MoveTemp(GoalPosition)
```

<a id="sym-68289"></a>

## FRetargetIKChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 170 · function

```
bool FRetargetIKChainSettings::operator ==(const FRetargetIKChainSettings & Other) const
```

AST · строки 170–181

```
172 Возвращает EnableIK == Other.EnableIK && FMath::IsNearlyEqualByULP(BlendToSource, Other.BlendToSource) && BlendToSourceWeights.Equals(Other.BlendToSourceWeights) && ApplyPelvisOffsetToSourceGoals == Other.ApplyPelvisOffsetToSourceGoals && StaticOffset.Equals(Other.StaticOffset) && StaticLocalOffset.Equals(Other.StaticLocalOffset) && StaticRotationOffset.Equals(Other.StaticRotationOffset) && FMath::IsNearlyEqualByULP(ScaleVertical, Other.ScaleVertical) && FMath::IsNearlyEqualByULP(Extension, Other.Extension)
```

<a id="sym-68290"></a>

## FRetargetIKChainSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 183 · function

```
bool FRetargetIKChainSettings::Serialize(FArchive & Ar)
```

AST · строки 183–197

```
185 Вызывает Ar.UsingCustomVersion(FIKRigObjectVersion::GUID)
186 Вызывает StaticStruct()->SerializeTaggedProperties(Ar, reinterpret_cast<uint8*>(this), StaticStruct(), nullptr, nullptr)
188 Если (Ar.IsLoading())
190   Если (Ar.CustomVer(FIKRigObjectVersion::GUID) < FIKRigObjectVersion::RemovedPelvisMotionFromSourceGoals)
192     Записывает в ApplyPelvisOffsetToSourceGoals значение true
196 Возвращает true
```

<a id="sym-68291"></a>

## FIKRetargetIKChainsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 199 · function

```
const UClass * FIKRetargetIKChainsOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetIKChainsController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает UIKRetargetIKChainsController::StaticClass()
```

<a id="sym-68292"></a>

## FIKRetargetIKChainsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 204 · function

```
void FIKRetargetIKChainsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 204–217

```
207 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetIKChainsOpSettings, ChainsToRetarget)};
208 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetIKChainsOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
215 Объявляет — const FIKRetargetIKChainsOpSettings* NewSettings = reinterpret_cast<const FIKRetargetIKChainsOpSettings*>(InSettingsToCopyFrom);
216 Вызывает IKRetargetOpUtils::CopyChainSettingsAtRuntime(NewSettings->ChainsToRetarget, ChainsToRetarget)
```

<a id="sym-68293"></a>

## FIKRetargetIKChainsOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 219 · function

```
void FIKRetargetIKChainsOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

AST · строки 219–230

```
221 Вызывает FIKRetargetOpSettingsBase::PostLoad(InVersion)
223 Если (InVersion < FIKRigObjectVersion::RemovedPelvisMotionFromSourceGoals)
225   Перебор — for (FRetargetIKChainSettings& ChainSettings : ChainsToRetarget)
227     Записывает в ChainSettings.ApplyPelvisOffsetToSourceGoals значение true
```

<a id="sym-68294"></a>

## FIKRetargetIKChainsOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 232 · function

```
bool FIKRetargetIKChainsOpSettings::Serialize(FArchive & Ar)
```

Возвращает результат SerializeOpWithVersion с аргументами Ar, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает SerializeOpWithVersion(Ar, *this)
```

<a id="sym-68295"></a>

## FIKRetargetIKChainsOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 237 · function

```
bool FIKRetargetIKChainsOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 237–286

```
244 Записывает в bIsInitialized значение false
245 Вызывает IKChainRetargeters.Reset()
248 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
249 Объявляет — const FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
250 Перебор — for (FRetargetIKChainSettings& ChainSettings : Settings.ChainsToRetarget)
252   Объявляет — FName TargetChainName = ChainSettings.TargetChainName;
253   Объявляет — const FResolvedBoneChain* OutSourceBoneChain = nullptr;
254   Объявляет — const FResolvedBoneChain* OutTargetBoneChain = nullptr;
255   Если (!FIKRetargetRunIKRigOp::ValidateIKChain( TargetChainName, GoalContainer, BoneChains, this, InParentOp, InLog, OutSourceBoneChain, OutTargetBoneChain))
265     Переходит к следующей итерации — continue;
269   Объявляет — FIKChainRetargeter IKChainRetargeter;
270   Объявляет — const bool bChainInitialized = IKChainRetargeter.Initialize(*OutSourceBoneChain, *OutTargetBoneChain, ChainSettings, InLog);
271   Если (!bChainInitialized)
273     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("IKChainOpBadChain", "IK Chain Op: could not initialize a mapped retarget chain for IK, '{0}."), FText::FromName(TargetChainName)))
276     Переходит к следующей итерации — continue;
280   Вызывает IKChainRetargeters.Add(IKChainRetargeter)
284 Записывает в bIsInitialized значение !IKChainRetargeters.IsEmpty()
285 Возвращает bIsInitialized
```

<a id="sym-68296"></a>

## FIKRetargetIKChainsOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 288 · function

```
void FIKRetargetIKChainsOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 288–336

```
294 Вызывает SCOPE_CYCLE_COUNTER(STAT_IKRetargetGoals)
296 Если (InProcessor.IsIKForcedOff())
298   Завершает вызов без значения
302 Объявляет — const FIKRetargetPelvisMotionOp* PelvisMotionOp = InProcessor.GetFirstRetargetOpOfType<FIKRetargetPelvisMotionOp>();
305 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
306 Перебор — for (FIKChainRetargeter& IKChain : IKChainRetargeters)
309   Объявляет — const FTransform& GoalTransform = IKChain.GenerateGoalTransform( PelvisMotionOp, InSourceGlobalPose, OutTargetGlobalPose, InProcessor.GetSkeleton(ERetargetSourceOrTarget::Source), InProcessor.GetSkeleton(ERetargetSourceOrTarget::Target));
317   Объявляет — constexpr double PositionAlpha = 1.0;
318   Объявляет — constexpr double RotationAlpha = 1.0;
319   Объявляет — FIKRigGoal Goal = FIKRigGoal( IKChain.GetTargetChain().IKGoalName, IKChain.GetTargetChain().EndBone, GoalTransform.GetLocation(), GoalTransform.GetRotation(), PositionAlpha, RotationAlpha, EIKRigGoalSpace::Component, EIKRigGoalSpace::Component, IKChain.GetSettings()->EnableIK);
330   Вызывает GoalContainer.SetIKGoal(Goal)
333 Ветка препроцессора — #if WITH_EDITOR
334   Вызывает SaveDebugData(InProcessor, InSourceGlobalPose, OutTargetGlobalPose)
```

<a id="sym-68297"></a>

## FIKRetargetIKChainsOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 338 · function

```
void FIKRetargetIKChainsOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68298"></a>

## FIKRetargetIKChainsOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 343 · function

```
void FIKRetargetIKChainsOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 343–349

```
348 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68299"></a>

## FIKRetargetIKChainsOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 351 · function

```
FIKRetargetOpSettingsBase * FIKRetargetIKChainsOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 351–354

```
353 Возвращает &Settings
```

<a id="sym-68300"></a>

## FIKRetargetIKChainsOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 356 · function

```
const UScriptStruct * FIKRetargetIKChainsOp::GetSettingsType() const
```

Возвращает результат FIKRetargetIKChainsOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает FIKRetargetIKChainsOpSettings::StaticStruct()
```

<a id="sym-68301"></a>

## FIKRetargetIKChainsOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 361 · function

```
const UScriptStruct * FIKRetargetIKChainsOp::GetType() const
```

Возвращает результат FIKRetargetIKChainsOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает FIKRetargetIKChainsOp::StaticStruct()
```

<a id="sym-68302"></a>

## FIKRetargetIKChainsOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 366 · function

```
const UScriptStruct * FIKRetargetIKChainsOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-68303"></a>

## FIKRetargetIKChainsOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 371 · function

```
void FIKRetargetIKChainsOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

AST · строки 371–380

```
373 Перебор — for (FRetargetIKChainSettings& ChainSettings : Settings.ChainsToRetarget)
375   Если (ChainSettings.TargetChainName == InOldChainName)
377     Записывает в ChainSettings.TargetChainName значение InNewChainName
```

<a id="sym-68304"></a>

## FIKRetargetIKChainsOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 382 · function

```
void FIKRetargetIKChainsOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

Передаёт управление RegenerateChainSettings с аргументами &InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 382–387

```
386 Вызывает RegenerateChainSettings(&InParentOp)
```

<a id="sym-68305"></a>

## FIKRetargetIKChainsOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 393 · function

```
void FIKRetargetIKChainsOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 393–465

```
401 Если (!(Settings.bDrawFinalGoals || Settings.bDrawSourceLocations))
403   Завершает вызов без значения
407 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
410 Перебор — for (const FChainDebugData& ChainDebugData : AllChainsDebugData)
412   Объявляет — FTransform FinalTransform = ChainDebugData.OutputTransformEnd * InComponentTransform;
414   Объявляет — bool bIsSelected = InEditorState.SelectedChains.Contains(ChainDebugData.TargetChainName);
416   Вызывает InPDI->SetHitProxy(new HIKRetargetEditorChainProxy(ChainDebugData.TargetChainName))
418   Если (Settings.bDrawFinalGoals)
420     Объявляет — FLinearColor GoalColor = bIsSelected ? InEditorState.GoalColor : InEditorState.GoalColor * InEditorState.NonSelected;
422     Вызывает IKRigDebugRendering::DrawWireCube( InPDI, FinalTransform, GoalColor, static_cast<float>(Settings.GoalDrawSize), static_cast<float>(Settings.GoalDrawThickness * InComponentScale))
430   Если (Settings.bDrawSourceLocations)
432     Объявляет — FTransform SourceGoalTransform;
433     Вызывает SourceGoalTransform.SetTranslation(ChainDebugData.SourceTransformEnd.GetLocation())
434     Вызывает SourceGoalTransform.SetRotation(ChainDebugData.SourceTransformEnd.GetRotation())
435     Обновляет SourceGoalTransform операцией *= с InComponentTransform
437     Объявляет — FLinearColor Color = bIsSelected ? InEditorState.SourceColor : InEditorState.SourceColor * InEditorState.NonSelected;
439     Вызывает DrawWireSphere( InPDI, SourceGoalTransform, Color, Settings.GoalDrawSize, 12, SDPG_World, 0.0f, 0.001f, false)
450     Если (Settings.bDrawFinalGoals)
452       Вызывает DrawDashedLine( InPDI, SourceGoalTransform.GetLocation(), FinalTransform.GetLocation(), Color, 1.0f, SDPG_Foreground)
463   Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-68306"></a>

## FIKRetargetIKChainsOp::SaveDebugData

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 467 · function

```
void FIKRetargetIKChainsOp::SaveDebugData(const FIKRetargetProcessor & InProcessor,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 467–496

```
472 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
475 Записывает в DebugRootModification значение FVector::ZeroVector
476 Если (const FIKRetargetPelvisMotionOp* PelvisMotionOp = InProcessor.GetFirstRetargetOpOfType<FIKRetargetPelvisMotionOp>())
478   Записывает в DebugRootModification значение PelvisMotionOp->GetPelvisTranslationOffset() * PelvisMotionOp->GetAffectIKWeightAsVector()
481 Вызывает AllChainsDebugData.Reset()
482 Перебор — for (const FIKChainRetargeter& IKChainPair : IKChainRetargeters)
484   Объявляет — FChainDebugData NewChainData;
485   Объявляет — const FResolvedBoneChain& SourceChain = IKChainPair.GetSourceChain();
486   Объявляет — const FResolvedBoneChain& TargetChain = IKChainPair.GetTargetChain();
487   Записывает в NewChainData.TargetChainName значение IKChainPair.GetSettings()->TargetChainName
488   Записывает в NewChainData.InputTransformStart значение OutTargetGlobalPose[TargetChain.BoneIndices[0]]
489   Записывает в NewChainData.InputTransformEnd значение OutTargetGlobalPose[TargetChain.BoneIndices.Last()]
490   Записывает в NewChainData.OutputTransformEnd значение IKChainPair.GetGoalTransform()
491   Записывает в NewChainData.SourceTransformEnd значение InSourceGlobalPose[SourceChain.BoneIndices.Last()]
492   Объявляет — const FVector RootModification = IKChainPair.GetSettings()->ApplyPelvisOffsetToSourceGoals ? DebugRootModification : FVector::ZeroVector;
493   Вызывает NewChainData.SourceTransformEnd.AddToTranslation(RootModification)
494   Вызывает AllChainsDebugData.Add(NewChainData)
```

<a id="sym-68307"></a>

## FIKRetargetIKChainsOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 498 · function

```
void FIKRetargetIKChainsOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.ChainsToRetarget, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.ChainsToRetarget, InChainName)
```

<a id="sym-68308"></a>

## FIKRetargetIKChainsOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 503 · function

```
bool FIKRetargetIKChainsOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.ChainsToRetarget, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.ChainsToRetarget, InChainName)
```

<a id="sym-68309"></a>

## FIKRetargetIKChainsOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 508 · function

```
uint8 * FIKRetargetIKChainsOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.ChainsToRetarget, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.ChainsToRetarget, InChainName)
```

<a id="sym-68310"></a>

## FIKRetargetIKChainsOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 515 · function

```
void FIKRetargetIKChainsOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

AST · строки 515–555

```
517 Объявляет — const FIKRetargetRunIKRigOp* ParentOp = reinterpret_cast<const FIKRetargetRunIKRigOp*>(InParentOp);
518 Если (!ensure(ParentOp))
520   Завершает вызов без значения
524 Объявляет — const TArray<FName> RequiredTargetChains = ParentOp->GetRequiredTargetChains();
525 Если (RequiredTargetChains.IsEmpty())
529   Завершает вызов без значения
533 Вызывает Settings.ChainsToRetarget.RemoveAll([&RequiredTargetChains](const FRetargetIKChainSettings& InChainSettings) { return !RequiredTargetChains.Contains(InChainSettings.TargetChainName); })
539 Перебор — for (FName RequiredTargetChain : RequiredTargetChains)
541   Объявляет — bool bFound = false;
542   Перебор — for (const FRetargetIKChainSettings& ChainToRetarget : Settings.ChainsToRetarget)
544     Если (ChainToRetarget.TargetChainName == RequiredTargetChain)
546       Записывает в bFound значение true
547       Выходит из ближайшего цикла или switch — break;
550   Если (!bFound)
552     Вызывает Settings.ChainsToRetarget.Emplace(RequiredTargetChain)
```

<a id="sym-68311"></a>

## FIKRetargetIKChainsOp::RegenerateChainSettings::__anon4ed8ad760102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 534 · function

```
FIKRetargetIKChainsOp::RegenerateChainSettings::__anon4ed8ad760102(const FRetargetIKChainSettings& InChainSettings)
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — [&RequiredTargetChains]
535 Возвращает !RequiredTargetChains.Contains(InChainSettings.TargetChainName)
```

<a id="sym-68312"></a>

## UIKRetargetIKChainsController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 557 · function

```
FIKRetargetIKChainsOpSettings UIKRetargetIKChainsController::GetSettings()
```

AST · строки 557–560

```
559 Возвращает *reinterpret_cast<FIKRetargetIKChainsOpSettings*>(OpSettingsToControl)
```

<a id="sym-68313"></a>

## UIKRetargetIKChainsController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/IKChainsOp.cpp, строка 562 · function

```
void UIKRetargetIKChainsController::SetSettings(FIKRetargetIKChainsOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 562–565

```
564 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68314"></a>

## FIKRetargetOffsetGoalsChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 9 · function

```
bool FIKRetargetOffsetGoalsChainSettings::operator ==(const FIKRetargetOffsetGoalsChainSettings & Other) const
```

AST · строки 9–15

```
11 Возвращает GlobalTranslationOffset.Equals(Other.GlobalTranslationOffset) && LocalTranslationOffset.Equals(Other.LocalTranslationOffset) && GlobalRotationOffset.Equals(Other.GlobalRotationOffset) && LocalRotationOffset.Equals(Other.LocalRotationOffset)
```

<a id="sym-68315"></a>

## FIKRetargetOffsetGoalsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 17 · function

```
const UClass * FIKRetargetOffsetGoalsOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetOffsetGoalsController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UIKRetargetOffsetGoalsController::StaticClass()
```

<a id="sym-68316"></a>

## FIKRetargetOffsetGoalsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 22 · function

```
void FIKRetargetOffsetGoalsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 22–35

```
25 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetOffsetGoalsOpSettings, Chains)};
26 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetOffsetGoalsOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
33 Объявляет — const FIKRetargetOffsetGoalsOpSettings* NewSettings = reinterpret_cast<const FIKRetargetOffsetGoalsOpSettings*>(InSettingsToCopyFrom);
34 Вызывает IKRetargetOpUtils::CopyChainSettingsAtRuntime(NewSettings->Chains, Chains)
```

<a id="sym-68317"></a>

## FIKChainToOffset::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 37 · function

```
void FIKChainToOffset::Run(FIKRigGoalContainer & InGoalContainer,const FIKRetargetOffsetGoalsOpSettings & InOpSettings) const
```

AST · строки 37–76

```
39 Объявляет — FIKRigGoal* Goal = InGoalContainer.FindGoalByName(TargetBoneChain->IKGoalName);
40 Если (!ensure(Goal))
42   Завершает вызов без значения
45 Если (Settings->Alpha < UE_KINDA_SMALL_NUMBER)
47   Завершает вызов без значения
52 Объявляет — FQuat GoalRotation = Goal->Rotation.Quaternion();
54 Записывает в GoalRotation значение Settings->GlobalRotationOffset.Quaternion() * GoalRotation
56 Записывает в GoalRotation значение GoalRotation * Settings->LocalRotationOffset.Quaternion()
58 Объявляет — const float Alpha = Settings->Alpha * InOpSettings.Alpha * InOpSettings.RotationAlpha;
59 Записывает в GoalRotation значение FQuat::FastLerp(Goal->Rotation.Quaternion(), GoalRotation, Alpha)
60 Вызывает GoalRotation.Normalize()
61 Записывает в Goal->Rotation значение GoalRotation.Rotator()
66 Объявляет — FVector GoalPosition = Goal->Position;
68 Обновляет GoalPosition операцией += с Settings->GlobalTranslationOffset
70 Обновляет GoalPosition операцией += с Goal->Rotation.Quaternion().RotateVector(Settings->LocalTranslationOffset)
72 Объявляет — const float Alpha = Settings->Alpha * InOpSettings.Alpha * InOpSettings.TranslationAlpha;
73 Записывает в GoalPosition значение FMath::Lerp(Goal->Position, GoalPosition, Alpha)
74 Записывает в Goal->Position значение GoalPosition
```

<a id="sym-68318"></a>

## FIKRetargetOffsetGoalsOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 78 · function

```
bool FIKRetargetOffsetGoalsOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 78–114

```
85 Записывает в bIsInitialized значение false
88 Вызывает ChainsToOffset.Reset()
89 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
90 Объявляет — const FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
91 Перебор — for (FIKRetargetOffsetGoalsChainSettings& ChainSettings : Settings.Chains)
93   Объявляет — FName TargetChainName = ChainSettings.TargetChainName;
94   Объявляет — const FResolvedBoneChain* SourceBoneChain = nullptr;
95   Объявляет — const FResolvedBoneChain* TargetBoneChain = nullptr;
96   Если (!FIKRetargetRunIKRigOp::ValidateIKChain( TargetChainName, GoalContainer, BoneChains, this, InParentOp, InLog, SourceBoneChain /*out*/, TargetBoneChain /*out*/))
106     Переходит к следующей итерации — continue;
109   Вызывает ChainsToOffset.Emplace(*TargetBoneChain, ChainSettings)
112 Записывает в bIsInitialized значение true
113 Возвращает true
```

<a id="sym-68319"></a>

## FIKRetargetOffsetGoalsOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 116 · function

```
void FIKRetargetOffsetGoalsOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 116–132

```
122 Если (Settings.Alpha <= UE_KINDA_SMALL_NUMBER)
124   Завершает вызов без значения
127 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
128 Перебор — for (const FIKChainToOffset& Chain : ChainsToOffset)
130   Вызывает Chain.Run(GoalContainer, Settings)
```

<a id="sym-68320"></a>

## FIKRetargetOffsetGoalsOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 134 · function

```
FIKRetargetOpSettingsBase * FIKRetargetOffsetGoalsOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 134–137

```
136 Возвращает &Settings
```

<a id="sym-68321"></a>

## FIKRetargetOffsetGoalsOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 139 · function

```
const UScriptStruct * FIKRetargetOffsetGoalsOp::GetSettingsType() const
```

Возвращает результат FIKRetargetOffsetGoalsOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает FIKRetargetOffsetGoalsOpSettings::StaticStruct()
```

<a id="sym-68322"></a>

## FIKRetargetOffsetGoalsOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 144 · function

```
const UScriptStruct * FIKRetargetOffsetGoalsOp::GetType() const
```

Возвращает результат FIKRetargetOffsetGoalsOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FIKRetargetOffsetGoalsOp::StaticStruct()
```

<a id="sym-68323"></a>

## FIKRetargetOffsetGoalsOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 149 · function

```
const UScriptStruct * FIKRetargetOffsetGoalsOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-68324"></a>

## FIKRetargetOffsetGoalsOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 154 · function

```
void FIKRetargetOffsetGoalsOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68325"></a>

## FIKRetargetOffsetGoalsOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 159 · function

```
void FIKRetargetOffsetGoalsOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 159–165

```
164 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68326"></a>

## FIKRetargetOffsetGoalsOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 167 · function

```
void FIKRetargetOffsetGoalsOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

Передаёт управление IKRetargetOpUtils::OnRetargetChainRenamed с аргументами Settings.Chains, InOldChainName, InNewChainName. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает IKRetargetOpUtils::OnRetargetChainRenamed(Settings.Chains, InOldChainName, InNewChainName)
```

<a id="sym-68327"></a>

## FIKRetargetOffsetGoalsOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 172 · function

```
void FIKRetargetOffsetGoalsOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

Передаёт управление RegenerateChainSettings с аргументами &InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 172–177

```
176 Вызывает RegenerateChainSettings(&InParentOp)
```

<a id="sym-68328"></a>

## FIKRetargetOffsetGoalsOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 179 · function

```
void FIKRetargetOffsetGoalsOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

AST · строки 179–185

```
182 Объявляет — constexpr bool bSkipUnmappedChains = false;
183 Объявляет — constexpr bool bSkipNonIKChains = true;
184 Вызывает IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig(Settings.Chains, InParentOp, bSkipUnmappedChains, bSkipNonIKChains)
```

<a id="sym-68329"></a>

## UIKRetargetOffsetGoalsController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 187 · function

```
FIKRetargetOffsetGoalsOpSettings UIKRetargetOffsetGoalsController::GetSettings()
```

AST · строки 187–190

```
189 Возвращает *reinterpret_cast<FIKRetargetOffsetGoalsOpSettings*>(OpSettingsToControl)
```

<a id="sym-68330"></a>

## UIKRetargetOffsetGoalsController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 192 · function

```
void UIKRetargetOffsetGoalsController::SetSettings(FIKRetargetOffsetGoalsOpSettings InSettings)
```

AST · строки 192–195

```
194 Вызывает reinterpret_cast<FIKRetargetOffsetGoalsOpSettings*>(OpSettingsToControl)->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68331"></a>

## FIKRetargetOffsetGoalsOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 199 · function

```
void FIKRetargetOffsetGoalsOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.Chains, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.Chains, InChainName)
```

<a id="sym-68332"></a>

## FIKRetargetOffsetGoalsOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 204 · function

```
bool FIKRetargetOffsetGoalsOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.Chains, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.Chains, InChainName)
```

<a id="sym-68333"></a>

## FIKRetargetOffsetGoalsOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/OffsetGoalsOp.cpp, строка 209 · function

```
uint8 * FIKRetargetOffsetGoalsOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.Chains, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.Chains, InChainName)
```

<a id="sym-68334"></a>

## FIKRetargetPelvisMotionOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 20 · function

```
const UClass * FIKRetargetPelvisMotionOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetPelvisMotionController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UIKRetargetPelvisMotionController::StaticClass()
```

<a id="sym-68335"></a>

## FIKRetargetPelvisMotionOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 25 · function

```
void FIKRetargetPelvisMotionOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 25–36

```
28 Объявляет — const TArray<FName> PropertiesToIgnore = { GET_MEMBER_NAME_CHECKED(FIKRetargetPelvisMotionOpSettings, SourcePelvisBone), GET_MEMBER_NAME_CHECKED(FIKRetargetPelvisMotionOpSettings, TargetPelvisBone)};
31 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetPelvisMotionOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68336"></a>

## FIKRetargetPelvisMotionOpSettings::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 39 · function

```
USkeleton * FIKRetargetPelvisMotionOpSettings::GetSkeleton(const FName InPropertyName)
```

AST · строки 39–53

```
41 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FIKRetargetPelvisMotionOpSettings, SourcePelvisBone))
43   Возвращает const_cast<USkeleton*>(SourceSkeletonAsset)
46 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FIKRetargetPelvisMotionOpSettings, TargetPelvisBone))
48   Возвращает const_cast<USkeleton*>(TargetSkeletonAsset)
51 Вызывает ensureMsgf(false, TEXT("Pelvis motion op unable to get skeleton for UI widget."))
52 Возвращает nullptr
```

<a id="sym-68337"></a>

## FIKRetargetPelvisMotionOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 56 · function

```
void FIKRetargetPelvisMotionOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

AST · строки 56–70

```
58 Вызывает FIKRetargetOpSettingsBase::PostLoad(InVersion)
60 Если (InVersion < FIKRigObjectVersion::AddedDebugDrawTogglePerOp)
62   Записывает в bDebugDraw значение bEnableDebugDraw_DEPRECATED
65 Если (InVersion < FIKRigObjectVersion::AddedLocalGlobalOffsetsToPelvisOp)
67   Записывает в TranslationOffsetGlobal значение TranslationOffset_DEPRECATED
68   Записывает в RotationOffsetLocal значение RotationOffset_DEPRECATED
```

<a id="sym-68338"></a>

## FIKRetargetPelvisMotionOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 72 · function

```
bool FIKRetargetPelvisMotionOpSettings::Serialize(FArchive & Ar)
```

Возвращает результат SerializeOpWithVersion с аргументами Ar, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает SerializeOpWithVersion(Ar, *this)
```

<a id="sym-68339"></a>

## FIKRetargetPelvisMotionOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 77 · function

```
bool FIKRetargetPelvisMotionOp::Initialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 77–117

```
84 Записывает в bIsInitialized значение false
87 Вызывает Reset()
90 Объявляет — const FName SourcePelvisBoneName = Settings.SourcePelvisBone.BoneName;
91 Объявляет — const bool bPelvisEncoderInit = InitializeSource(SourcePelvisBoneName, SourceSkeleton, Log);
92 Если (!bPelvisEncoderInit)
94   Вызывает Log.LogWarning( FText::Format( LOCTEXT("NoSourceRoot", "IK Retargeter unable to initialize source root, '{0}' on skeletal mesh: '{1}'"), FText::FromName(SourcePelvisBoneName), FText::FromString(SourceSkeleton.SkeletalMesh->GetName())))
100 Объявляет — const FName TargetPelvisBoneName = Settings.TargetPelvisBone.BoneName;
101 Объявляет — const bool bPelvisDecoderInit = InitializeTarget(TargetPelvisBoneName, TargetSkeleton, Log);
102 Если (!bPelvisDecoderInit)
104   Вызывает Log.LogWarning( FText::Format( LOCTEXT("NoTargetRoot", "IK Retargeter unable to initialize target root, '{0}' on skeletal mesh: '{1}'"), FText::FromName(TargetPelvisBoneName), FText::FromString(TargetSkeleton.SkeletalMesh->GetName())))
109 Ветка препроцессора — #if WITH_EDITOR
111   Записывает в Settings.SourceSkeletonAsset значение SourceSkeleton.SkeletalMesh->GetSkeleton()
112   Записывает в Settings.TargetSkeletonAsset значение TargetSkeleton.SkeletalMesh->GetSkeleton()
115 Записывает в bIsInitialized значение bPelvisEncoderInit && bPelvisDecoderInit
116 Возвращает bIsInitialized
```

<a id="sym-68340"></a>

## FIKRetargetPelvisMotionOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 119 · function

```
void FIKRetargetPelvisMotionOp::Run(FIKRetargetProcessor & Processor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 119–135

```
125 Объявляет — FTransform NewPelvisGlobal;
126 Вызывает RetargetPelvisTransform(InSourceGlobalPose, NewPelvisGlobal)
129 Объявляет — FTargetSkeleton& TargetSkeleton = Processor.GetTargetSkeleton();
130 Вызывает TargetSkeleton.SetGlobalTransformAndUpdateChildren(Target.BoneIndex, NewPelvisGlobal, TargetSkeleton.OutputGlobalPose)
132 Ветка препроцессора — #if WITH_EDITOR
133   Записывает в CurrentPelvisTransform значение NewPelvisGlobal
```

<a id="sym-68341"></a>

## FIKRetargetPelvisMotionOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 137 · function

```
void FIKRetargetPelvisMotionOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

AST · строки 137–149

```
140 Если (const UIKRigDefinition* SourceIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Source))
142   Записывает в Settings.SourcePelvisBone.BoneName значение SourceIKRig->GetPelvis()
145 Если (const UIKRigDefinition* TargetIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Target))
147   Записывает в Settings.TargetPelvisBone.BoneName значение TargetIKRig->GetPelvis()
```

<a id="sym-68342"></a>

## FIKRetargetPelvisMotionOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 151 · function

```
void FIKRetargetPelvisMotionOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

AST · строки 151–163

```
156 Если (!InIKRig)
158   Завершает вызов без значения
161 Объявляет — FName& PelvisNameSetting = SourceOrTarget == ERetargetSourceOrTarget::Source ? Settings.SourcePelvisBone.BoneName : Settings.TargetPelvisBone.BoneName;
162 Записывает в PelvisNameSetting значение InIKRig->GetPelvis()
```

<a id="sym-68343"></a>

## FIKRetargetPelvisMotionOp::InitializeSource

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 165 · function

```
bool FIKRetargetPelvisMotionOp::InitializeSource(const FName SourcePelvisBoneName,const FRetargetSkeleton & SourceSkeleton,FIKRigLogger & Log)
```

AST · строки 165–199

```
171 Записывает в Source.BoneName значение SourcePelvisBoneName
172 Записывает в Source.BoneIndex значение SourceSkeleton.FindBoneIndexByName(SourcePelvisBoneName)
173 Если (Source.BoneIndex == INDEX_NONE)
175   Вызывает Log.LogWarning( FText::Format( LOCTEXT("MissingSourceRoot", "IK Retargeter could not find source root bone, {0} in mesh {1}"), FText::FromName(SourcePelvisBoneName), FText::FromString(SourceSkeleton.SkeletalMesh->GetName())))
178   Возвращает false
182 Объявляет — const FTransform InitialTransform = SourceSkeleton.RetargetPoses.GetGlobalRetargetPose()[Source.BoneIndex];
183 Объявляет — float InitialHeight = static_cast<float>(InitialTransform.GetTranslation().Z);
184 Записывает в Source.InitialPosition значение Source.CurrentPosition = InitialTransform.GetLocation()
185 Записывает в Source.InitialRotation значение Source.CurrentRotation = InitialTransform.GetRotation()
188 Если (InitialHeight < UE_KINDA_SMALL_NUMBER)
191   Вызывает Log.LogError(LOCTEXT("BadPelvisHeight", "The source pelvis bone is very near the ground plane. This will cause the target to be moved very far. To resolve this, please create a retarget pose with the pelvis at the correct height off the ground."))
192   Записывает в InitialHeight значение 1.0f
196 Записывает в Source.InitialHeightInverse значение 1.0f / InitialHeight
198 Возвращает true
```

<a id="sym-68344"></a>

## FIKRetargetPelvisMotionOp::InitializeTarget

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 201 · function

```
bool FIKRetargetPelvisMotionOp::InitializeTarget(const FName TargetPelvisBoneName,const FTargetSkeleton & TargetSkeleton,FIKRigLogger & Log)
```

AST · строки 201–227

```
207 Записывает в Target.BoneName значение TargetPelvisBoneName
208 Записывает в Target.BoneIndex значение TargetSkeleton.FindBoneIndexByName(TargetPelvisBoneName)
209 Если (Target.BoneIndex == INDEX_NONE)
211   Вызывает Log.LogWarning( FText::Format( LOCTEXT("CountNotFindRootBone", "IK Retargeter could not find target root bone, {0} in mesh {1}"), FText::FromName(TargetPelvisBoneName), FText::FromString(TargetSkeleton.SkeletalMesh->GetName())))
214   Возвращает false
217 Объявляет — const FTransform TargetInitialTransform = TargetSkeleton.RetargetPoses.GetGlobalRetargetPose()[Target.BoneIndex];
218 Записывает в Target.InitialHeight значение static_cast<float>(TargetInitialTransform.GetTranslation().Z)
219 Записывает в Target.InitialRotation значение TargetInitialTransform.GetRotation()
220 Записывает в Target.InitialPosition значение TargetInitialTransform.GetTranslation()
223 Объявляет — const float ScaleFactor = Source.InitialHeightInverse * Target.InitialHeight;
224 Вызывает GlobalScaleFactor.Set(ScaleFactor, ScaleFactor, ScaleFactor)
226 Возвращает true
```

<a id="sym-68345"></a>

## FIKRetargetPelvisMotionOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 229 · function

```
FIKRetargetOpSettingsBase * FIKRetargetPelvisMotionOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 229–232

```
231 Возвращает &Settings
```

<a id="sym-68346"></a>

## FIKRetargetPelvisMotionOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 234 · function

```
const UScriptStruct * FIKRetargetPelvisMotionOp::GetSettingsType() const
```

Возвращает результат FIKRetargetPelvisMotionOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает FIKRetargetPelvisMotionOpSettings::StaticStruct()
```

<a id="sym-68347"></a>

## FIKRetargetPelvisMotionOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 239 · function

```
const UScriptStruct * FIKRetargetPelvisMotionOp::GetType() const
```

Возвращает результат FIKRetargetPelvisMotionOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает FIKRetargetPelvisMotionOp::StaticStruct()
```

<a id="sym-68348"></a>

## FIKRetargetPelvisMotionOp::CollectRetargetedBones

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 244 · function

```
void FIKRetargetPelvisMotionOp::CollectRetargetedBones(TSet<int32> & OutRetargetedBones) const
```

AST · строки 244–251

```
247 Если (Target.BoneIndex != INDEX_NONE)
249   Вызывает OutRetargetedBones.Add(Target.BoneIndex)
```

<a id="sym-68349"></a>

## FIKRetargetPelvisMotionOp::GetPelvisBoneName

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 253 · function

```
FName FIKRetargetPelvisMotionOp::GetPelvisBoneName(ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 253–261

```
255 Если (!bIsInitialized)
257   Возвращает NAME_None
260 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? Source.BoneName : Target.BoneName
```

<a id="sym-68350"></a>

## FIKRetargetPelvisMotionOp::GetGlobalScaleVector

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 263 · function

```
FVector FIKRetargetPelvisMotionOp::GetGlobalScaleVector() const
```

AST · строки 263–266

```
265 Возвращает GlobalScaleFactor * FVector(Settings.ScaleHorizontal, Settings.ScaleHorizontal, Settings.ScaleVertical)
```

<a id="sym-68351"></a>

## FIKRetargetPelvisMotionOp::GetAffectIKWeightAsVector

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 268 · function

```
FVector FIKRetargetPelvisMotionOp::GetAffectIKWeightAsVector() const
```

Возвращает результат FVector с аргументами Settings.AffectIKHorizontal, Settings.AffectIKHorizontal, Settings.AffectIKVertical. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает FVector(Settings.AffectIKHorizontal, Settings.AffectIKHorizontal, Settings.AffectIKVertical)
```

<a id="sym-68352"></a>

## FIKRetargetPelvisMotionOp::GetPelvisTranslationOffset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 273 · function

```
FVector FIKRetargetPelvisMotionOp::GetPelvisTranslationOffset() const
```

AST · строки 273–276

```
275 Возвращает Target.PelvisTranslationDelta
```

<a id="sym-68353"></a>

## FIKRetargetPelvisMotionOp::GetPelvisBoneIndex

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 278 · function

```
int32 FIKRetargetPelvisMotionOp::GetPelvisBoneIndex(ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 278–281

```
280 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? Source.BoneIndex : Target.BoneIndex
```

<a id="sym-68354"></a>

## FIKRetargetPelvisMotionOp::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 283 · function

```
void FIKRetargetPelvisMotionOp::Reset()
```

AST · строки 283–287

```
285 Записывает в Source значение FPelvisSource()
286 Записывает в Target значение FPelvisTarget()
```

<a id="sym-68355"></a>

## FIKRetargetPelvisMotionOp::RetargetPelvisTransform

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 289 · function

```
void FIKRetargetPelvisMotionOp::RetargetPelvisTransform(const TArray<FTransform> & SourceGlobalPose,FTransform & OutPelvisGlobalPose)
```

AST · строки 289–391

```
294 Объявляет — const FTransform& SourceTransform = SourceGlobalPose[Source.BoneIndex];
295 Записывает в Source.CurrentPosition значение SourceTransform.GetTranslation()
296 Записывает в Source.CurrentRotation значение SourceTransform.GetRotation()
300 Объявляет — FQuat Rotation;
303 Объявляет — const FQuat RotationDelta = Source.CurrentRotation * Source.InitialRotation.Inverse();
305 Объявляет — const FQuat RetargetedRotation = RotationDelta * Target.InitialRotation;
308 Записывает в Rotation значение RetargetedRotation * Settings.RotationOffsetLocal.Quaternion()
310 Записывает в Rotation значение Settings.RotationOffsetGlobal.Quaternion() * Rotation
313 Записывает в Rotation значение FQuat::FastLerp(Target.InitialRotation, Rotation, Settings.RotationAlpha)
314 Вызывает Rotation.Normalize()
317 Записывает в Target.PelvisRotationDelta значение RetargetedRotation * Target.InitialRotation.Inverse()
321 Объявляет — FVector Position;
325 Объявляет — const FVector NormalizedSourcePosition = Source.CurrentPosition * Source.InitialHeightInverse;
326 Объявляет — const FVector PositionScaled = NormalizedSourcePosition * Target.InitialHeight;
329 Объявляет — const FVector AbsoluteDelta = Source.CurrentPosition - Source.InitialPosition;
330 Объявляет — const FVector PositionAbsolute = Target.InitialPosition + AbsoluteDelta;
333 Записывает в Position значение FMath::Lerp(PositionScaled, PositionAbsolute, Settings.BlendToAbsoluteOffset)
336 Если (!FMath::IsNearlyZero(Settings.FloorConstraintWeight))
338   Если (Source.CurrentPosition.Z <= Source.InitialPosition.Z)
341     Объявляет — const float SourceInitialCrotchHeight = Source.InitialPosition.Z - Settings.SourceCrotchOffset;
342     Объявляет — const float SourceCurrentCrotchHeight = Source.CurrentPosition.Z - Settings.SourceCrotchOffset;
343     Объявляет — const float SourceCrotchHeightPercent = SourceCurrentCrotchHeight * (1.0f / FMath::Max(1.0f, SourceInitialCrotchHeight));
344     Объявляет — const float TargetInitialCrotchHeight = Target.InitialPosition.Z - Settings.TargetCrotchOffset;
345     Объявляет — const float TargetCurrentCrotchHeight = TargetInitialCrotchHeight * SourceCrotchHeightPercent;
346     Объявляет — const float ConstrainedHeight = TargetCurrentCrotchHeight + Settings.TargetCrotchOffset;
349     Объявляет — float FinalWeight = Settings.FloorConstraintWeight;
350     Если (Settings.bUseGroundFalloff)
353       Объявляет — const float FalloffStartHeight = Target.InitialHeight * Settings.GroundFalloffHeightPercent;
354       Объявляет — const float ProximityFalloff = 1.0f - FMath::Clamp(Position.Z, 0.0f, FalloffStartHeight) / FalloffStartHeight;
355       Обновляет FinalWeight операцией *= с ProximityFalloff
358     Записывает в Position.Z значение FMath::Lerp(Position.Z, ConstrainedHeight, FinalWeight)
363 Объявляет — const FVector RetargetedPosition = Position;
366 Объявляет — const FVector PerAxisAlpha = Settings.BlendToSourceTranslation * Settings.BlendToSourceTranslationWeights;
367 Записывает в Position значение FMath::Lerp(Position, Source.CurrentPosition, PerAxisAlpha)
370 Объявляет — FVector ScaledRetargetedPosition = Position;
371 Обновляет ScaledRetargetedPosition.Z операцией *= с Settings.ScaleVertical
372 Объявляет — const FVector HorizontalOffset = (ScaledRetargetedPosition - Target.InitialPosition) * FVector(Settings.ScaleHorizontal, Settings.ScaleHorizontal, 1.0f);
373 Записывает в Position значение Target.InitialPosition + HorizontalOffset
376 Обновляет Position операцией += с Settings.TranslationOffsetGlobal
379 Обновляет Position операцией += с Rotation.RotateVector(Settings.TranslationOffsetLocal)
382 Записывает в Position значение FMath::Lerp(Target.InitialPosition, Position, Settings.TranslationAlpha)
385 Записывает в Target.PelvisTranslationDelta значение Position - RetargetedPosition
389 Вызывает OutPelvisGlobalPose.SetTranslation(Position)
390 Вызывает OutPelvisGlobalPose.SetRotation(Rotation)
```

<a id="sym-68356"></a>

## FIKRetargetPelvisMotionOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 395 · function

```
FText FIKRetargetPelvisMotionOp::GetWarningMessage() const
```

AST · строки 395–403

```
397 Если (bIsInitialized)
399   Возвращает FText::Format(LOCTEXT("PelvisOpSuccess", "Running on {0}."), FText::FromName(Target.BoneName))
402 Возвращает FIKRetargetOpBase::GetWarningMessage()
```

<a id="sym-68357"></a>

## FIKRetargetPelvisMotionOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 407 · function

```
void FIKRetargetPelvisMotionOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 407–454

```
414 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
416 Объявляет — const FTransform SourcePelvis = FTransform(Source.CurrentRotation, Source.CurrentPosition) * InSourceTransform;
417 Объявляет — const FTransform TargetPelvis = CurrentPelvisTransform * InComponentTransform;
418 Объявляет — const FVector TargetFloor = TargetPelvis.GetLocation() * FVector(1,1,0);
419 Объявляет — const FVector TargetCrotch = TargetPelvis.GetLocation() + FVector(0,0, -Settings.TargetCrotchOffset);
420 Объявляет — const FVector SourceFloor = SourcePelvis.GetLocation() * FVector(1,1,0);
421 Объявляет — const FVector SourceCrotch = SourcePelvis.GetLocation() + FVector(0,0, -Settings.SourceCrotchOffset);
422 Объявляет — const FLinearColor CircleColor = InEditorState.bIsRootSelected ? InEditorState.MainColor : InEditorState.MainColor * InEditorState.NonSelected;
423 Объявляет — const float Thickness = static_cast<float>(Settings.DebugDrawThickness * InComponentScale);
424 Объявляет — const float Size = static_cast<float>(Settings.DebugDrawSize * InComponentScale);
426 Вызывает InPDI->SetHitProxy(new HIKRetargetEditorRootProxy())
429 Вызывает DrawCoordinateSystem( InPDI, TargetFloor, TargetPelvis.GetRotation().Rotator(), Size * 2.0f, SDPG_World, Thickness * 0.25f)
438 Вызывает InPDI->DrawPoint(SourcePelvis.GetLocation(), FLinearColor::Black, Size, SDPG_Foreground)
439 Вызывает InPDI->DrawPoint(TargetPelvis.GetLocation(), FLinearColor::Black, Size, SDPG_Foreground)
442 Вызывает InPDI->DrawPoint(SourceCrotch, FLinearColor::Green, Size, SDPG_Foreground)
443 Вызывает InPDI->DrawPoint(TargetCrotch, FLinearColor::Green, Size, SDPG_Foreground)
446 Вызывает DrawDashedLine(InPDI,SourcePelvis.GetLocation(),SourceCrotch, FLinearColor::Black, 1.0f,SDPG_Foreground)
447 Вызывает DrawDashedLine(InPDI,TargetPelvis.GetLocation(),TargetCrotch, FLinearColor::Black, 1.0f,SDPG_Foreground)
450 Вызывает DrawDashedLine(InPDI,SourceCrotch,SourceFloor, CircleColor, 1.0f,SDPG_Foreground)
451 Вызывает DrawDashedLine(InPDI,TargetCrotch,TargetFloor, CircleColor, 1.0f,SDPG_Foreground)
453 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-68358"></a>

## UIKRetargetPelvisMotionController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 457 · function

```
FIKRetargetPelvisMotionOpSettings UIKRetargetPelvisMotionController::GetSettings()
```

Возвращает результат GetPelvisOpSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает GetPelvisOpSettings()
```

<a id="sym-68359"></a>

## UIKRetargetPelvisMotionController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 462 · function

```
void UIKRetargetPelvisMotionController::SetSettings(FIKRetargetPelvisMotionOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 462–465

```
464 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68360"></a>

## UIKRetargetPelvisMotionController::SetSourcePelvisBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 467 · function

```
void UIKRetargetPelvisMotionController::SetSourcePelvisBone(const FName InSourcePelvisBone)
```

AST · строки 467–470

```
469 Записывает в GetPelvisOpSettings().SourcePelvisBone.BoneName значение InSourcePelvisBone
```

<a id="sym-68361"></a>

## UIKRetargetPelvisMotionController::GetSourcePelvisBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 472 · function

```
FName UIKRetargetPelvisMotionController::GetSourcePelvisBone()
```

AST · строки 472–475

```
474 Возвращает GetPelvisOpSettings().SourcePelvisBone.BoneName
```

<a id="sym-68362"></a>

## UIKRetargetPelvisMotionController::SetTargetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 477 · function

```
void UIKRetargetPelvisMotionController::SetTargetPelvisBone(const FName InTargetPelvisBone)
```

AST · строки 477–480

```
479 Записывает в GetPelvisOpSettings().TargetPelvisBone.BoneName значение InTargetPelvisBone
```

<a id="sym-68363"></a>

## UIKRetargetPelvisMotionController::GetTargetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 482 · function

```
FName UIKRetargetPelvisMotionController::GetTargetPelvisBone()
```

AST · строки 482–485

```
484 Возвращает GetPelvisOpSettings().TargetPelvisBone.BoneName
```

<a id="sym-68364"></a>

## UIKRetargetPelvisMotionController::GetPelvisOpSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PelvisMotionOp.cpp, строка 487 · function

```
FIKRetargetPelvisMotionOpSettings & UIKRetargetPelvisMotionController::GetPelvisOpSettings() const
```

Границы Ctags · строки 487–490

```
489 Возвращает *reinterpret_cast<FIKRetargetPelvisMotionOpSettings*>(OpSettingsToControl)
```

<a id="sym-68365"></a>

## FPinBoneData::CachePinData

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 14 · function

```
void FPinBoneData::CachePinData(ERetargetSourceOrTarget InSkeletonToCopyFrom,const FIKRetargetProcessor & Processor)
```

AST · строки 14–38

```
16 Записывает в LastUsedSourceScale значение Processor.GetPoseScale(ERetargetSourceOrTarget::Source)
19 Объявляет — const FRetargetSkeleton& SkeletonToCopyFrom = Processor.GetSkeleton(InSkeletonToCopyFrom);
20 Объявляет — const FRetargetSkeleton& SkeletonToCopyTo = Processor.GetSkeleton(ERetargetSourceOrTarget::Target);
23 Объявляет — const TArray<FTransform>& FromRetargetPose = SkeletonToCopyFrom.RetargetPoses.GetGlobalRetargetPose();
24 Объявляет — const TArray<FTransform>& ToRetargetPose = SkeletonToCopyTo.RetargetPoses.GetGlobalRetargetPose();
27 Объявляет — FTransform BoneToCopyFromParentRefPoseGlobal = SkeletonToCopyFrom.GetParentTransform(BoneToCopyFrom.BoneIndex, FromRetargetPose);
28 Объявляет — FTransform BoneToCopyToParentRefPoseGlobal = SkeletonToCopyTo.GetParentTransform(BoneToCopyTo.BoneIndex, ToRetargetPose);
29 Объявляет — FTransform BoneToCopyFromRefPoseGlobal = FromRetargetPose[BoneToCopyFrom.BoneIndex];
30 Объявляет — FTransform BoneToCopyToRefPoseGlobal = ToRetargetPose[BoneToCopyTo.BoneIndex];
33 Записывает в OffsetFromBoneToCopyFromInRefPose значение BoneToCopyFromRefPoseGlobal.GetRelativeTransform(BoneToCopyToRefPoseGlobal)
35 Записывает в LocalRefPoseBoneToCopyFrom значение BoneToCopyFromParentRefPoseGlobal.GetRelativeTransform(BoneToCopyFromRefPoseGlobal)
37 Записывает в LocalRefPoseBoneToCopyTo значение BoneToCopyToParentRefPoseGlobal.GetRelativeTransform(BoneToCopyToRefPoseGlobal)
```

<a id="sym-68366"></a>

## FPinBoneData::PostSerialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 40 · function

```
void FPinBoneData::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 40–52

```
42 Если (Ar.IsLoading())
44   Если (Ar.CustomVer(FIKRigObjectVersion::GUID) < FIKRigObjectVersion::PinBoneTypeAndOffsetsUpgraded)
46     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BoneToCopyTo.BoneName = BoneToPin_DEPRECATED;
48     Записывает в BoneToCopyFrom.BoneName значение BoneToPinTo_DEPRECATED
49     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68367"></a>

## FIKRetargetPinBoneOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 54 · function

```
const UClass * FIKRetargetPinBoneOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetPinBoneController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает UIKRetargetPinBoneController::StaticClass()
```

<a id="sym-68368"></a>

## FIKRetargetPinBoneOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 59 · function

```
void FIKRetargetPinBoneOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 59–68

```
62 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetPinBoneOpSettings, BonesToPin)};
63 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetPinBoneOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68369"></a>

## FIKRetargetPinBoneOpSettings::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 71 · function

```
USkeleton * FIKRetargetPinBoneOpSettings::GetSkeleton(const FName InPropertyName)
```

AST · строки 71–88

```
73 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPinBoneData, BoneToCopyTo))
76   Возвращает const_cast<USkeleton*>(TargetSkeletonAsset)
79 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPinBoneData, BoneToCopyFrom))
82   Объявляет — const USkeleton* Skeleton = SkeletonToCopyFrom == ERetargetSourceOrTarget::Target ? TargetSkeletonAsset : SourceSkeletonAsset;
83   Возвращает const_cast<USkeleton*>(Skeleton)
86 Вызывает ensureMsgf(false, TEXT("PinBoneOp unable to get skeleton for UI widget."))
87 Возвращает nullptr
```

<a id="sym-68370"></a>

## FIKRetargetPinBoneOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 91 · function

```
void FIKRetargetPinBoneOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

AST с фрагментами · строки 91–105

```
93 Вызывает FIKRetargetOpSettingsBase::PostLoad(InVersion)
95 Если (InVersion < FIKRigObjectVersion::PinBoneTypeAndOffsetsUpgraded)
97   Перебор — for (FPinBoneData& BoneToPin : BonesToPin)
99     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BoneToPin.BoneToCopyTo.BoneName = BoneToPin.BoneToPin_DEPRECATED;
101     Записывает в BoneToPin.BoneToCopyFrom.BoneName значение BoneToPin.BoneToPinTo_DEPRECATED
102     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68371"></a>

## FIKRetargetPinBoneOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 107 · function

```
bool FIKRetargetPinBoneOpSettings::Serialize(FArchive & Ar)
```

Возвращает результат SerializeOpWithVersion с аргументами Ar, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает SerializeOpWithVersion(Ar, *this)
```

<a id="sym-68372"></a>

## FIKRetargetPinBoneOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 112 · function

```
bool FIKRetargetPinBoneOp::Initialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 112–159

```
119 Записывает в bFoundAllBonesToPin значение true
121 Перебор — for (FPinBoneData& PinData : Settings.BonesToPin)
123   Записывает в PinData.BoneToCopyTo.BoneIndex значение TargetSkeleton.FindBoneIndexByName(PinData.BoneToCopyTo.BoneName)
125   Если (Settings.SkeletonToCopyFrom == ERetargetSourceOrTarget::Source)
127     Записывает в PinData.BoneToCopyFrom.BoneIndex значение SourceSkeleton.FindBoneIndexByName(PinData.BoneToCopyFrom.BoneName)
129   Иначе
131     Записывает в PinData.BoneToCopyFrom.BoneIndex значение TargetSkeleton.FindBoneIndexByName(PinData.BoneToCopyFrom.BoneName)
134   Объявляет — const bool bFoundBoneToPin = PinData.BoneToCopyTo.BoneIndex != INDEX_NONE;
135   Объявляет — const bool bFoundBoneToPinTo = PinData.BoneToCopyFrom.BoneIndex != INDEX_NONE;
136   Если (!bFoundBoneToPin)
138     Записывает в bFoundAllBonesToPin значение false
139     Вызывает Log.LogWarning(FText::Format( LOCTEXT("MissingSourceBone", "Pin Bone retarget op refers to non-existant bone to pin, {0}."), FText::FromName(PinData.BoneToCopyTo.BoneName)))
144   Если (!bFoundBoneToPinTo)
146     Записывает в bFoundAllBonesToPin значение false
147     Вызывает Log.LogWarning(FText::Format( LOCTEXT("MissingTargetBone", "Pin Bone retarget op refers to non-existant bone to pin to, {0}."), FText::FromName(PinData.BoneToCopyFrom.BoneName)))
153   Записывает в PinData.LastUsedSourceScale.Factor значение -1.0f
157 Записывает в bIsInitialized значение true
158 Возвращает true
```

<a id="sym-68373"></a>

## FIKRetargetPinBoneOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 161 · function

```
void FIKRetargetPinBoneOp::Run(FIKRetargetProcessor & Processor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 161–217

```
167 Объявляет — const TArray<FTransform>& PoseToCopyFrom = Settings.SkeletonToCopyFrom == ERetargetSourceOrTarget::Source ? InSourceGlobalPose : OutTargetGlobalPose;
169 Перебор — for (FPinBoneData& PinData : Settings.BonesToPin)
171   Объявляет — bool bValidBoneToCopyFrom = PoseToCopyFrom.IsValidIndex(PinData.BoneToCopyFrom.BoneIndex);
172   Объявляет — bool bValidBoneToCopyTo = OutTargetGlobalPose.IsValidIndex(PinData.BoneToCopyTo.BoneIndex);
173   Если (!bValidBoneToCopyFrom || !bValidBoneToCopyTo)
175     Переходит к следующей итерации — continue;
179   Если (PinData.LastUsedSourceScale != Processor.GetPoseScale(ERetargetSourceOrTarget::Source))
181     Вызывает PinData.CachePinData(Settings.SkeletonToCopyFrom, Processor)
185   Объявляет — const FTransform NewTransform = GetNewBoneTransform(PinData, Processor, InSourceGlobalPose, OutTargetGlobalPose);
187   Объявляет — FTransform Result = Settings.LocalOffset * (NewTransform * Settings.GlobalOffset);
190   Объявляет — const FTransform& BoneToCopyToTransform = OutTargetGlobalPose[PinData.BoneToCopyTo.BoneIndex];
191   Если (!Settings.bCopyTranslation)
193     Вызывает Result.SetTranslation(BoneToCopyToTransform.GetLocation())
195   Если (!Settings.bCopyRotation)
197     Вызывает Result.SetRotation(BoneToCopyToTransform.GetRotation())
199   Если (!Settings.bCopyScale)
201     Вызывает Result.SetScale3D(BoneToCopyToTransform.GetScale3D())
205   Если (Settings.bPropagateToChildren)
208     Объявляет — const FRetargetSkeleton& TargetSkeleton = Processor.GetSkeleton(ERetargetSourceOrTarget::Target);
209     Вызывает TargetSkeleton.SetGlobalTransformAndUpdateChildren(PinData.BoneToCopyTo.BoneIndex, Result,OutTargetGlobalPose)
211   Иначе
214     Записывает в OutTargetGlobalPose[PinData.BoneToCopyTo.BoneIndex] значение Result
```

<a id="sym-68374"></a>

## FIKRetargetPinBoneOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 219 · function

```
FIKRetargetOpSettingsBase * FIKRetargetPinBoneOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 219–222

```
221 Возвращает &Settings
```

<a id="sym-68375"></a>

## FIKRetargetPinBoneOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 224 · function

```
const UScriptStruct * FIKRetargetPinBoneOp::GetSettingsType() const
```

Возвращает результат FIKRetargetPinBoneOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает FIKRetargetPinBoneOpSettings::StaticStruct()
```

<a id="sym-68376"></a>

## FIKRetargetPinBoneOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 229 · function

```
const UScriptStruct * FIKRetargetPinBoneOp::GetType() const
```

Возвращает результат FIKRetargetPinBoneOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает FIKRetargetPinBoneOp::StaticStruct()
```

<a id="sym-68377"></a>

## FIKRetargetPinBoneOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 235 · function

```
FText FIKRetargetPinBoneOp::GetWarningMessage() const
```

AST · строки 235–250

```
237 Если (IsInitialized() && IsEnabled())
239   Если (bFoundAllBonesToPin)
241     Возвращает FText::Format(LOCTEXT("ReadyToRun", "Running on {0} bone(s)."), FText::AsNumber(Settings.BonesToPin.Num()))
243   Иначе
245     Возвращает FText::Format(LOCTEXT("MissingBones", "Running, but missing {0} bones. See log."), FText::AsNumber(Settings.BonesToPin.Num()))
249 Возвращает FIKRetargetOpBase::GetWarningMessage()
```

<a id="sym-68378"></a>

## FIKRetargetPinBoneOp::GetNewBoneTransform

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 253 · function

```
FTransform FIKRetargetPinBoneOp::GetNewBoneTransform(const FPinBoneData & PinData,const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose) const
```

AST · строки 253–368

```
259 Объявляет — const TArray<FTransform>& PoseToCopyFrom = Settings.SkeletonToCopyFrom == ERetargetSourceOrTarget::Source ? InSourceGlobalPose : OutTargetGlobalPose;
260 Объявляет — const FRetargetSkeleton& CopyFrom = Processor.GetSkeleton(Settings.SkeletonToCopyFrom);
261 Объявляет — const FRetargetSkeleton& CopyTo = Processor.GetSkeleton(ERetargetSourceOrTarget::Target);
264 Объявляет — auto GetBoneToCopyFromCurrentVector = [PoseToCopyFrom, CopyFrom, PinData]() { const FTransform& BoneToCopyFromCurrent = PoseToCopyFrom[PinData.BoneToCopyFrom.BoneIndex]; const FTransform& ParentOfBoneToCopyFromCurrent = CopyFrom.GetParentTransform(PinData.BoneToCopyFrom.BoneIndex, PoseToCopyFrom); return BoneToCopyFromCurrent.GetTranslation() - ParentOfBoneToCopyFromCurrent.GetTranslation(); };
272 Объявляет — FTransform Result = FTransform::Identity;
275 Выбор ветви — switch (Settings.TranslationMode)
277   Ветка EPinBoneTranslationMode::CopyGlobalPosition
279     Вызывает Result.SetTranslation(PoseToCopyFrom[PinData.BoneToCopyFrom.BoneIndex].GetTranslation())
280     Выходит из ближайшего цикла или switch — break;
283   Ветка EPinBoneTranslationMode::CopyGlobalPositionAndMaintainOffset
285     Объявляет — const FTransform BoneToCopyFromTransform = PoseToCopyFrom[PinData.BoneToCopyFrom.BoneIndex];
286     Вызывает Result.SetTranslation((PinData.OffsetFromBoneToCopyFromInRefPose * BoneToCopyFromTransform).GetTranslation())
287     Выходит из ближайшего цикла или switch — break;
290   Ветка EPinBoneTranslationMode::CopyLocalPosition
292     Объявляет — const FVector BoneToCopyFromCurrentVector = GetBoneToCopyFromCurrentVector();
293     Объявляет — const FTransform& ParentOfBoneToCopyToCurrent = CopyTo.GetParentTransform(PinData.BoneToCopyTo.BoneIndex, OutTargetGlobalPose);
294     Вызывает Result.SetTranslation(ParentOfBoneToCopyToCurrent.GetTranslation() + BoneToCopyFromCurrentVector)
295     Выходит из ближайшего цикла или switch — break;
298   Ветка EPinBoneTranslationMode::CopyLocalPositionRelativeOffset
300     Объявляет — const double RestPoseLengthDifference = PinData.LocalRefPoseBoneToCopyTo.GetTranslation().Size() - PinData.LocalRefPoseBoneToCopyFrom.GetTranslation().Size();
301     Объявляет — const FVector BoneToCopyFromTranslationCurrent = GetBoneToCopyFromCurrentVector();
302     Объявляет — double CurrentLength;
303     Объявляет — FVector BoneToCopyFromTranslationNorm;
304     Вызывает BoneToCopyFromTranslationCurrent.ToDirectionAndLength(BoneToCopyFromTranslationNorm, CurrentLength)
305     Объявляет — const FVector BoneToCopyFromRelativeOffset = BoneToCopyFromTranslationNorm * (CurrentLength + RestPoseLengthDifference);
307     Объявляет — const FTransform& ParentOfBoneToCopyToCurrent = CopyTo.GetParentTransform(PinData.BoneToCopyTo.BoneIndex, OutTargetGlobalPose);
308     Вызывает Result.SetTranslation(ParentOfBoneToCopyToCurrent.GetTranslation() + BoneToCopyFromRelativeOffset)
309     Выходит из ближайшего цикла или switch — break;
312   Ветка EPinBoneTranslationMode::CopyLocalPositionRelativeScaled
314     Объявляет — const FVector BoneToCopyFromTranslationCurrent = GetBoneToCopyFromCurrentVector();
315     Объявляет — double LengthOfBoneToCopyFromCurrent;
316     Объявляет — FVector BoneToCopyFromTranslationNorm;
317     Вызывает BoneToCopyFromTranslationCurrent.ToDirectionAndLength(BoneToCopyFromTranslationNorm, LengthOfBoneToCopyFromCurrent)
319     Объявляет — const double LengthOfBoneToCopyFromInRefPose = PinData.LocalRefPoseBoneToCopyFrom.GetTranslation().Size();
320     Объявляет — const double BoneLengthScaleFactor = LengthOfBoneToCopyFromCurrent / LengthOfBoneToCopyFromInRefPose;
322     Объявляет — const double LengthOfBoneToCopyToInRefPose = PinData.LocalRefPoseBoneToCopyTo.GetTranslation().Size();
323     Объявляет — const FVector BoneToCopyFromRelativeOffset = BoneToCopyFromTranslationNorm * (LengthOfBoneToCopyToInRefPose * BoneLengthScaleFactor);
325     Объявляет — const FTransform& ParentOfBoneToCopyToCurrent = CopyTo.GetParentTransform(PinData.BoneToCopyTo.BoneIndex, OutTargetGlobalPose);
326     Вызывает Result.SetTranslation(ParentOfBoneToCopyToCurrent.GetTranslation() + BoneToCopyFromRelativeOffset)
328     Выходит из ближайшего цикла или switch — break;
331   Ветка default
332     Вызывает ensureAlwaysMsgf(false, TEXT("Missing translation offset mode."))
333     Выходит из ближайшего цикла или switch — break;
337 Выбор ветви — switch (Settings.RotationMode)
339   Ветка EPinBoneRotationMode::CopyGlobalRotation
341     Вызывает Result.SetRotation(PoseToCopyFrom[PinData.BoneToCopyFrom.BoneIndex].GetRotation())
342     Выходит из ближайшего цикла или switch — break;
344   Ветка EPinBoneRotationMode::MaintainOffsetFromBoneToCopyFrom
347     Объявляет — const TArray<FTransform>& FromRetargetPose = CopyFrom.RetargetPoses.GetGlobalRetargetPose();
348     Объявляет — const TArray<FTransform>& ToRetargetPose = CopyTo.RetargetPoses.GetGlobalRetargetPose();
349     Объявляет — const FQuat& SourceRefRot = FromRetargetPose[PinData.BoneToCopyFrom.BoneIndex].GetRotation();
350     Объявляет — const FQuat& TargetRefRot = ToRetargetPose[PinData.BoneToCopyTo.BoneIndex].GetRotation();
353     Объявляет — const FQuat& SourceCurrentRot = PoseToCopyFrom[PinData.BoneToCopyFrom.BoneIndex].GetRotation();
354     Объявляет — const FQuat SourceDelta = SourceCurrentRot * SourceRefRot.Inverse();
357     Вызывает Result.SetRotation(SourceDelta * TargetRefRot)
359     Выходит из ближайшего цикла или switch — break;
362   Ветка default
363     Вызывает ensureAlwaysMsgf(false, TEXT("Missing rotation offset mode."))
364     Выходит из ближайшего цикла или switch — break;
367 Возвращает Result
```

<a id="sym-68379"></a>

## FIKRetargetPinBoneOp::GetNewBoneTransform::__anon6ef696f70102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 265 · function

```
FIKRetargetPinBoneOp::GetNewBoneTransform::__anon6ef696f70102()
```

Лямбда AST · строки 265–269

```
264 Захват лямбды — [PoseToCopyFrom, CopyFrom, PinData]
266 Объявляет — const FTransform& BoneToCopyFromCurrent = PoseToCopyFrom[PinData.BoneToCopyFrom.BoneIndex];
267 Объявляет — const FTransform& ParentOfBoneToCopyFromCurrent = CopyFrom.GetParentTransform(PinData.BoneToCopyFrom.BoneIndex, PoseToCopyFrom);
268 Возвращает BoneToCopyFromCurrent.GetTranslation() - ParentOfBoneToCopyFromCurrent.GetTranslation()
```

<a id="sym-68380"></a>

## UPinBoneOp::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 371 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UPinBoneOp::Serialize(FArchive & Ar)
```

AST · строки 371–430

```
373 Вызывает Super::Serialize(Ar)
374 Вызывает Ar.UsingCustomVersion(FIKRigObjectVersion::GUID)
376 Ветка препроцессора — #if WITH_EDITORONLY_DATA
377   Если (Ar.IsLoading())
379     Если (Ar.CustomVer(FIKRigObjectVersion::GUID) < FIKRigObjectVersion::PinBoneTypeAndOffsetsUpgraded)
382       Если (bMaintainOffset_DEPRECATED)
384         Записывает в TranslationMode значение EPinBoneTranslationMode::CopyGlobalPositionAndMaintainOffset
385         Записывает в RotationMode значение EPinBoneRotationMode::MaintainOffsetFromBoneToCopyFrom
387       Иначе
389         Записывает в TranslationMode значение EPinBoneTranslationMode::CopyGlobalPosition
390         Записывает в RotationMode значение EPinBoneRotationMode::CopyGlobalRotation
394       Выбор ветви — switch (PinType_DEPRECATED)
396         Ветка EPinBoneType::FullTransform
398           Записывает в bCopyTranslation значение true
399           Записывает в bCopyRotation значение true
400           Записывает в bCopyScale значение true
401           Выходит из ближайшего цикла или switch — break;
403         Ветка EPinBoneType::TranslateOnly
405           Записывает в bCopyTranslation значение true
406           Записывает в bCopyRotation значение false
407           Записывает в bCopyScale значение false
408           Выходит из ближайшего цикла или switch — break;
410         Ветка EPinBoneType::RotateOnly
412           Записывает в bCopyTranslation значение false
413           Записывает в bCopyRotation значение true
414           Записывает в bCopyScale значение false
415           Выходит из ближайшего цикла или switch — break;
417         Ветка EPinBoneType::ScaleOnly
419           Записывает в bCopyTranslation значение false
420           Записывает в bCopyRotation значение false
421           Записывает в bCopyScale значение true
422           Выходит из ближайшего цикла или switch — break;
424         Ветка default
425           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-68381"></a>

## UIKRetargetPinBoneController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 433 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FIKRetargetPinBoneOpSettings UIKRetargetPinBoneController::GetSettings()
```

AST · строки 433–436

```
435 Возвращает *reinterpret_cast<FIKRetargetPinBoneOpSettings*>(OpSettingsToControl)
```

<a id="sym-68382"></a>

## UIKRetargetPinBoneController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 438 · function

```
void UIKRetargetPinBoneController::SetSettings(FIKRetargetPinBoneOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68383"></a>

## UIKRetargetPinBoneController::ClearAllBonePairs

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 443 · function

```
void UIKRetargetPinBoneController::ClearAllBonePairs()
```

AST · строки 443–447

```
445 Объявляет — FIKRetargetPinBoneOpSettings* Settings = reinterpret_cast<FIKRetargetPinBoneOpSettings*>(OpSettingsToControl);
446 Вызывает Settings->BonesToPin.Reset()
```

<a id="sym-68384"></a>

## UIKRetargetPinBoneController::SetBonePair

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 449 · function

```
void UIKRetargetPinBoneController::SetBonePair(const FName InBoneToCopyFrom,const FName InBoneToCopyTo)
```

AST · строки 449–468

```
451 Объявляет — FIKRetargetPinBoneOpSettings* Settings = reinterpret_cast<FIKRetargetPinBoneOpSettings*>(OpSettingsToControl);
454 Перебор — for (FPinBoneData& BonePair : Settings->BonesToPin)
456   Если (BonePair.BoneToCopyTo == InBoneToCopyTo)
458     Записывает в BonePair.BoneToCopyFrom значение InBoneToCopyFrom
459     Завершает вызов без значения
464 Объявляет — FPinBoneData NewBonePair;
465 Записывает в NewBonePair.BoneToCopyFrom.BoneName значение InBoneToCopyFrom
466 Записывает в NewBonePair.BoneToCopyTo.BoneName значение InBoneToCopyTo
467 Вызывает Settings->BonesToPin.Add(NewBonePair)
```

<a id="sym-68385"></a>

## UIKRetargetPinBoneController::GetAllBonePairs

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/PinBoneOp.cpp, строка 470 · function

```
TMap<FName,FName> UIKRetargetPinBoneController::GetAllBonePairs()
```

AST · строки 470–481

```
472 Объявляет — TMap<FName, FName> AllBonePairs;
474 Объявляет — FIKRetargetPinBoneOpSettings* Settings = reinterpret_cast<FIKRetargetPinBoneOpSettings*>(OpSettingsToControl);
475 Перебор — for (FPinBoneData& BonePair : Settings->BonesToPin)
477   Вызывает AllBonePairs.Add(BonePair.BoneToCopyTo.BoneName, BonePair.BoneToCopyFrom.BoneName)
480 Возвращает MoveTemp(AllBonePairs)
```

<a id="sym-68386"></a>

## FOneEuroScalarFilter::Update

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 7 · function

```
double FOneEuroScalarFilter::Update(double InValue,double InDeltaTime,const FOneEuroFilterSettings & InSettings)
```

AST · строки 7–42

```
12 Объявляет — auto LowPass = [](const double InPrev, const double InCurrent, const double InAlpha) -> double { return InAlpha * InCurrent + (1.0 - InAlpha) * InPrev; };
17 Если (bIsFirstRun)
19   Записывает в PrevValue значение PrevRawValue = InValue
20   Записывает в PrevValueDerivative значение 0.0
21   Записывает в bIsFirstRun значение false
24 Объявляет — const double ClampedDeltaTime = ClampDeltaTime(InDeltaTime);
27 Объявляет — const double Derivative = (InValue - PrevRawValue) / ClampedDeltaTime;
28 Записывает в PrevRawValue значение InValue
29 Объявляет — const double VelCutoffFreq = ClampFreqToFramerate(InSettings.VelocityCutoffFrequency, ClampedDeltaTime);
30 Объявляет — const double LowPassDerivative = LowPass(PrevValueDerivative, Derivative, AlphaFromHz(ClampedDeltaTime, VelCutoffFreq));
31 Записывает в PrevValueDerivative значение LowPassDerivative
34 Объявляет — const double CutoffFreq = ClampFreqToFramerate(InSettings.CutoffFrequency, ClampedDeltaTime);
35 Объявляет — const double Cutoff = CutoffFreq + InSettings.Responsiveness * FMath::Abs(LowPassDerivative);
38 Объявляет — const double Result = LowPass(PrevValue, InValue, AlphaFromHz(ClampedDeltaTime, Cutoff));
39 Записывает в PrevValue значение Result
41 Возвращает Result
```

<a id="sym-68387"></a>

## FOneEuroScalarFilter::Update::__anon3cf8abfb0102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 13 · function

```
double FOneEuroScalarFilter::Update::__anon3cf8abfb0102(const double InPrev, const double InCurrent, const double InAlpha)
```

Лямбда AST · строки 13–15

```
12 Захват лямбды — []
14 Возвращает InAlpha * InCurrent + (1.0 - InAlpha) * InPrev
```

<a id="sym-68388"></a>

## FOneEuroScalarFilter::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 44 · function

```
void FOneEuroScalarFilter::Reset(const double InValue)
```

AST · строки 44–49

```
46 Записывает в PrevValue значение PrevRawValue = InValue
47 Записывает в PrevValueDerivative значение 0.0
48 Записывает в bIsFirstRun значение false
```

<a id="sym-68389"></a>

## FOneEuroScalarFilter::AlphaFromHz

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 51 · function

```
double FOneEuroScalarFilter::AlphaFromHz(const double InDeltaTime,const double InFreqCutoffHz)
```

AST · строки 51–55

```
53 Объявляет — const double OmegaDt = 2.0 * PI * InFreqCutoffHz * InDeltaTime;
54 Возвращает OmegaDt / (1.0 + OmegaDt)
```

<a id="sym-68390"></a>

## FOneEuroScalarFilter::ClampDeltaTime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 57 · function

```
double FOneEuroScalarFilter::ClampDeltaTime(const double InDeltaTime)
```

AST · строки 57–62

```
59 Объявляет — constexpr double MAX_DELTATIME = 1.0 / 15.0;
60 Объявляет — constexpr double MIN_DELTATIME = 1.0 / 240.0;
61 Возвращает FMath::Clamp(InDeltaTime, MIN_DELTATIME, MAX_DELTATIME)
```

<a id="sym-68391"></a>

## FOneEuroScalarFilter::ClampFreqToFramerate

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 64 · function

```
double FOneEuroScalarFilter::ClampFreqToFramerate(const double InHz,const double InDeltaTime)
```

AST · строки 64–72

```
68 Объявляет — const double NyquistFreq = 0.5 / InDeltaTime;
71 Возвращает (InHz > NyquistFreq) ? NyquistFreq : InHz
```

<a id="sym-68392"></a>

## FOneEuroVectorFilter::Update

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 74 · function

```
FVector FOneEuroVectorFilter::Update(const FVector & InValue,const double InDeltaTime,const FOneEuroFilterSettings & InSettings)
```

AST · строки 74–80

```
76 Объявляет — const double NewX = X.Update(InValue.X, InDeltaTime, InSettings);
77 Объявляет — const double NewY = Y.Update(InValue.Y, InDeltaTime, InSettings);
78 Объявляет — const double NewZ = Z.Update(InValue.Z, InDeltaTime, InSettings);
79 Возвращает FVector(NewX,NewY,NewZ)
```

<a id="sym-68393"></a>

## FOneEuroVectorFilter::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 82 · function

```
void FOneEuroVectorFilter::Reset(const FVector & StartingValue)
```

AST · строки 82–87

```
84 Вызывает X.Reset(StartingValue.X)
85 Вызывает Y.Reset(StartingValue.Y)
86 Вызывает Z.Reset(StartingValue.Z)
```

<a id="sym-68394"></a>

## FOneEuroVectorFilter::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 89 · function

```
void FOneEuroVectorFilter::Reset()
```

AST · строки 89–94

```
91 Вызывает X.Reset()
92 Вызывает Y.Reset()
93 Вызывает Z.Reset()
```

<a id="sym-68395"></a>

## FOneEuroQuatFilter::Update

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetOpUtils.cpp, строка 96 · function

```
FQuat FOneEuroQuatFilter::Update(const FQuat & InTargetRotation,double InDeltaTime,const FOneEuroFilterSettings & InSettings)
```

AST · строки 96–154

```
101 Если (bIsFirstRun)
103   Записывает в PrevFilteredRot значение PrevRawTarget = InTargetRotation
104   Записывает в PrevHalfAngVel значение FVector::ZeroVector
105   Записывает в bIsFirstRun значение false
106   Возвращает InTargetRotation
113 Объявляет — const double ClampedDeltaTime = FOneEuroScalarFilter::ClampDeltaTime(InDeltaTime);
116 Объявляет — FQuat DeltaRot = InTargetRotation * PrevRawTarget.Inverse();
117 Записывает в DeltaRot значение DeltaRot.W < 0 ? -DeltaRot : DeltaRot
120 Записывает в PrevRawTarget значение InTargetRotation
124 Объявляет — const FQuat DeltaLog = DeltaRot.Log();
125 Объявляет — const FVector Phi(DeltaLog.X, DeltaLog.Y, DeltaLog.Z);
128 Объявляет — const FVector HalfAngVel = Phi / ClampedDeltaTime;
130 Объявляет — const double VelCutoffFreq = FOneEuroScalarFilter::ClampFreqToFramerate(InSettings.VelocityCutoffFrequency, ClampedDeltaTime);
131 Объявляет — const double VelAlpha = FOneEuroScalarFilter::AlphaFromHz(ClampedDeltaTime, VelCutoffFreq);
132 Записывает в PrevHalfAngVel значение FMath::Lerp(PrevHalfAngVel, HalfAngVel, VelAlpha)
135 Объявляет — const double Speed = 2.0 * PrevHalfAngVel.Size();
136 Объявляет — const double ClampedFreqCutoff = FOneEuroScalarFilter::ClampFreqToFramerate(InSettings.CutoffFrequency, ClampedDeltaTime);
137 Объявляет — const double FreqCutoff = ClampedFreqCutoff + (InSettings.Responsiveness * Speed);
139 Объявляет — const double Alpha = FOneEuroScalarFilter::AlphaFromHz(ClampedDeltaTime, FreqCutoff);
142 Объявляет — FQuat ErrorQ = InTargetRotation * PrevFilteredRot.Inverse();
143 Записывает в ErrorQ значение ErrorQ.W < 0 ? -ErrorQ : ErrorQ
144 Объявляет — FVector ErrorPhi(ErrorQ.Log().X, ErrorQ.Log().Y, ErrorQ.Log().Z);
145 Объявляет — const FVector PhiStep = ErrorPhi * Alpha;
148 Объявляет — const FQuat StepQ = FQuat(PhiStep.X, PhiStep.Y, PhiStep.Z, 0).Exp();
150 Объявляет — const FQuat NewRotation = (StepQ * PrevFilteredRot).GetNormalized();
152 Записывает в PrevFilteredRot значение NewRotation
153 Возвращает NewRotation
```

<a id="sym-68396"></a>

## FIKRetargetPoseOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetPoseOp.cpp, строка 9 · function

```
const UClass * FIKRetargetPoseOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetPoseController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает UIKRetargetPoseController::StaticClass()
```

<a id="sym-68397"></a>

## FIKRetargetPoseOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetPoseOp.cpp, строка 14 · function

```
void FIKRetargetPoseOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 14–23

```
17 Объявляет — static TArray<FName> PropertiesToIgnore = {};
18 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetPoseOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68398"></a>

## FIKRetargetPoseOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetPoseOp.cpp, строка 25 · function

```
bool FIKRetargetPoseOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 25–34

```
32 Записывает в bIsInitialized значение true
33 Возвращает true
```

<a id="sym-68399"></a>

## FIKRetargetPoseOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetPoseOp.cpp, строка 36 · function

```
void FIKRetargetPoseOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 36–43

```
41 Пустое тело функции.
```

<a id="sym-68400"></a>

## FIKRetargetPoseOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetPoseOp.cpp, строка 45 · function

```
FIKRetargetOpSettingsBase * FIKRetargetPoseOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 45–48

```
47 Возвращает &Settings
```

<a id="sym-68401"></a>

## FIKRetargetPoseOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetPoseOp.cpp, строка 50 · function

```
const UScriptStruct * FIKRetargetPoseOp::GetSettingsType() const
```

Возвращает результат FIKRetargetPoseOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FIKRetargetPoseOpSettings::StaticStruct()
```

<a id="sym-68402"></a>

## FIKRetargetPoseOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetPoseOp.cpp, строка 55 · function

```
const UScriptStruct * FIKRetargetPoseOp::GetType() const
```

Возвращает результат FIKRetargetPoseOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FIKRetargetPoseOp::StaticStruct()
```

<a id="sym-68403"></a>

## UIKRetargetPoseController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetPoseOp.cpp, строка 60 · function

```
FIKRetargetPoseOpSettings UIKRetargetPoseController::GetSettings()
```

AST · строки 60–63

```
62 Возвращает *reinterpret_cast<FIKRetargetPoseOpSettings*>(OpSettingsToControl)
```

<a id="sym-68404"></a>

## UIKRetargetPoseController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RetargetPoseOp.cpp, строка 65 · function

```
void UIKRetargetPoseController::SetSettings(FIKRetargetPoseOpSettings InSettings)
```

AST · строки 65–68

```
67 Вызывает reinterpret_cast<FIKRetargetPoseOpSettings*>(OpSettingsToControl)->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68405"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 17 · prototype

```
IMPLEMENT_HIT_PROXY(HIKRetargetEditorRootProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-68406"></a>

## FIKRetargetRootMotionOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 20 · function

```
const UClass * FIKRetargetRootMotionOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetRootMotionController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UIKRetargetRootMotionController::StaticClass()
```

<a id="sym-68407"></a>

## FIKRetargetRootMotionOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 25 · function

```
void FIKRetargetRootMotionOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 25–37

```
28 Объявляет — const TArray<FName> PropertiesToIgnore = { GET_MEMBER_NAME_CHECKED(FIKRetargetRootMotionOpSettings, SourceRoot), GET_MEMBER_NAME_CHECKED(FIKRetargetRootMotionOpSettings, TargetRoot), GET_MEMBER_NAME_CHECKED(FIKRetargetRootMotionOpSettings, TargetPelvis)};
32 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetRootMotionOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68408"></a>

## FIKRetargetRootMotionOpSettings::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 40 · function

```
USkeleton * FIKRetargetRootMotionOpSettings::GetSkeleton(const FName InPropertyName)
```

AST · строки 40–59

```
42 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FIKRetargetRootMotionOpSettings, SourceRoot))
44   Возвращает const_cast<USkeleton*>(SourceSkeletonAsset)
47 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FIKRetargetRootMotionOpSettings, TargetRoot))
49   Возвращает const_cast<USkeleton*>(TargetSkeletonAsset)
52 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FIKRetargetRootMotionOpSettings, TargetPelvis))
54   Возвращает const_cast<USkeleton*>(TargetSkeletonAsset)
57 Вызывает ensureMsgf(false, TEXT("Root motion op unable to get skeleton for UI widget."))
58 Возвращает nullptr
```

<a id="sym-68409"></a>

## FIKRetargetRootMotionOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 62 · function

```
void FIKRetargetRootMotionOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

AST с фрагментами · строки 62–72

```
64 Если (InVersion < FIKRigObjectVersion::ModularRetargeterOps)
66   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SourceRoot.BoneName = SourceRootBone_DEPRECATED;
68   Записывает в TargetRoot.BoneName значение TargetRootBone_DEPRECATED
69   Записывает в TargetPelvis.BoneName значение TargetPelvisBone_DEPRECATED
70   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-68410"></a>

## FIKRetargetRootMotionOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 74 · function

```
bool FIKRetargetRootMotionOpSettings::Serialize(FArchive & Ar)
```

Возвращает результат SerializeOpWithVersion с аргументами Ar, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает SerializeOpWithVersion(Ar, *this)
```

<a id="sym-68411"></a>

## FIKRetargetRootMotionOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 79 · function

```
bool FIKRetargetRootMotionOp::Initialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 79–131

```
86 Записывает в bIsInitialized значение false
87 Вызывает Reset()
89 Записывает в SourceRootIndex значение SourceSkeleton.BoneNames.Find(Settings.SourceRoot.BoneName)
90 Объявляет — bool bHasAllPrerequisites = true;
91 Если (SourceRootIndex == INDEX_NONE)
93   Вызывает Log.LogWarning(FText::Format(LOCTEXT("MissingSourceRootBone", "Root Motion Remap Op, missing source root bone {0}."), FText::FromName(Settings.SourceRoot.BoneName)))
95   Записывает в bHasAllPrerequisites значение false
98 Записывает в TargetRootIndex значение TargetSkeleton.BoneNames.Find(Settings.TargetRoot.BoneName)
99 Если (TargetRootIndex == INDEX_NONE)
101   Вызывает Log.LogWarning(FText::Format(LOCTEXT("MissingTargetRootBone", "Root Motion Remap Op, missing target root bone {0}."), FText::FromName(Settings.TargetRoot.BoneName)))
103   Записывает в bHasAllPrerequisites значение false
106 Записывает в TargetPelvisIndex значение TargetSkeleton.BoneNames.Find(Settings.TargetPelvis.BoneName)
107 Если (TargetPelvisIndex == INDEX_NONE)
109   Вызывает Log.LogWarning(FText::Format(LOCTEXT("MissingPelvisBone", "Root Motion Remap Op, missing target pelvis bone {0}."), FText::FromName(Settings.TargetPelvis.BoneName)))
111   Записывает в bHasAllPrerequisites значение false
115 Если (!bHasAllPrerequisites)
117   Возвращает false
121 Объявляет — const TArray<FTransform>& TargetRetargetPose = TargetSkeleton.RetargetPoses.GetGlobalRetargetPose();
122 Объявляет — const TArray<FTransform>& SourceRetargetPose = SourceSkeleton.RetargetPoses.GetGlobalRetargetPose();
124 Записывает в TargetPelvisInRefPose значение TargetRetargetPose[TargetPelvisIndex]
125 Записывает в SourceRootInRefPose значение SourceRetargetPose[SourceRootIndex]
126 Записывает в TargetRootInRefPose значение TargetRetargetPose[TargetRootIndex]
127 Записывает в TargetPelvisRelativeToTargetRootRefPose значение TargetRootInRefPose.GetRelativeTransform(TargetPelvisInRefPose)
129 Записывает в bIsInitialized значение true
130 Возвращает true
```

<a id="sym-68412"></a>

## FIKRetargetRootMotionOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 133 · function

```
void FIKRetargetRootMotionOp::Run(FIKRetargetProcessor & Processor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 133–164

```
140 Объявляет — FTransform NewRootTransform;
143 Если (Settings.RootMotionSource == ERootMotionSource::GenerateFromTargetPelvis)
145   Вызывает GenerateRootMotionFromTargetPelvis(NewRootTransform, InSourceGlobalPose, OutTargetGlobalPose)
147 Иначе
149   Вызывает CopyRootMotionFromSourceRoot(NewRootTransform, Processor, InSourceGlobalPose)
153 Если (Settings.bPropagateToNonRetargetedChildren)
155   Объявляет — const FTransform Delta = OutTargetGlobalPose[TargetRootIndex].Inverse() * NewRootTransform;
156   Перебор — for (const int32 BoneIndex : NonRetargetedChildrenOfRoot)
158     Записывает в OutTargetGlobalPose[BoneIndex] значение OutTargetGlobalPose[BoneIndex] * Delta
163 Записывает в OutTargetGlobalPose[TargetRootIndex] значение NewRootTransform * Settings.GlobalOffset
```

<a id="sym-68413"></a>

## FIKRetargetRootMotionOp::PostInitialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 166 · function

```
void FIKRetargetRootMotionOp::PostInitialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,FIKRigLogger & Log)
```

AST · строки 166–195

```
173 Объявляет — const int32 NumTargetBones = TargetSkeleton.BoneNames.Num();
174 Вызывает NonRetargetedChildrenOfRoot.Reset()
175 Цикл — for (int32 BoneIndex=1; BoneIndex<NumTargetBones; ++BoneIndex)
177   Объявляет — bool bHasNoRetargetedParent = true;
179   Объявляет — int32 ParentIndex = BoneIndex;
180   Цикл с условием — while(ParentIndex != INDEX_NONE)
182     Если (TargetSkeleton.GetIsBoneRetargeted(ParentIndex))
184       Записывает в bHasNoRetargetedParent значение false
185       Выходит из ближайшего цикла или switch — break;
187     Записывает в ParentIndex значение TargetSkeleton.ParentIndices[ParentIndex]
190   Если (bHasNoRetargetedParent)
192     Вызывает NonRetargetedChildrenOfRoot.Add(BoneIndex)
```

<a id="sym-68414"></a>

## FIKRetargetRootMotionOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 197 · function

```
void FIKRetargetRootMotionOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

AST · строки 197–232

```
199 Ветка препроцессора — #if WITH_EDITOR
202   Если (const UIKRigDefinition* SourceIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Source))
204     Записывает в Settings.SourceRoot значение SourceIKRig->GetRoot()
206   Если (const UIKRigDefinition* TargetIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Target))
208     Записывает в Settings.TargetRoot значение TargetIKRig->GetRoot()
210     Записывает в Settings.TargetPelvis значение TargetIKRig->GetPelvis()
214   Если (Settings.SourceRoot.BoneName == NAME_None)
216     Если (const USkeletalMesh* Mesh = InRetargetAsset->GetPreviewMesh(ERetargetSourceOrTarget::Source))
218       Записывает в Settings.SourceRoot значение Mesh->GetRefSkeleton().GetBoneName(0)
223   Если (Settings.TargetRoot.BoneName == NAME_None)
225     Если (const USkeletalMesh* Mesh = InRetargetAsset->GetPreviewMesh(ERetargetSourceOrTarget::Target))
227       Записывает в Settings.TargetRoot значение Mesh->GetRefSkeleton().GetBoneName(0)
```

<a id="sym-68415"></a>

## FIKRetargetRootMotionOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 234 · function

```
FIKRetargetOpSettingsBase * FIKRetargetRootMotionOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 234–237

```
236 Возвращает &Settings
```

<a id="sym-68416"></a>

## FIKRetargetRootMotionOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 239 · function

```
const UScriptStruct * FIKRetargetRootMotionOp::GetSettingsType() const
```

Возвращает результат FIKRetargetRootMotionOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает FIKRetargetRootMotionOpSettings::StaticStruct()
```

<a id="sym-68417"></a>

## FIKRetargetRootMotionOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 244 · function

```
const UScriptStruct * FIKRetargetRootMotionOp::GetType() const
```

Возвращает результат FIKRetargetRootMotionOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FIKRetargetRootMotionOp::StaticStruct()
```

<a id="sym-68418"></a>

## FIKRetargetRootMotionOp::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 249 · function

```
void FIKRetargetRootMotionOp::Reset()
```

AST · строки 249–255

```
251 Записывает в SourceRootIndex значение INDEX_NONE
252 Записывает в TargetRootIndex значение INDEX_NONE
253 Записывает в TargetPelvisIndex значение INDEX_NONE
254 Вызывает NonRetargetedChildrenOfRoot.Reset()
```

<a id="sym-68419"></a>

## FIKRetargetRootMotionOp::GenerateRootMotionFromTargetPelvis

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 257 · function

```
void FIKRetargetRootMotionOp::GenerateRootMotionFromTargetPelvis(FTransform & OutRootTransform,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & InTargetGlobalPose) const
```

AST · строки 257–296

```
265 Если (Settings.bMaintainOffsetFromPelvis)
268   Записывает в OutRootTransform значение TargetPelvisRelativeToTargetRootRefPose * InTargetGlobalPose[TargetPelvisIndex]
270 Иначе
273   Записывает в OutRootTransform значение InTargetGlobalPose[TargetPelvisIndex]
277 Если (!Settings.bRotateWithPelvis)
279   Вызывает OutRootTransform.SetRotation(TargetRootInRefPose.GetRotation())
283 Если (Settings.RootHeightSource == ERootMotionHeightSource::SnapToGround)
286   Объявляет — FVector RootTranslation = OutRootTransform.GetTranslation();
287   Записывает в RootTranslation.Z значение 0.f
288   Вызывает OutRootTransform.SetTranslation(RootTranslation)
289 Иначе
289   Если (Settings.RootHeightSource == ERootMotionHeightSource::CopyHeightFromSource)
292     Объявляет — FVector RootTranslation = OutRootTransform.GetTranslation();
293     Записывает в RootTranslation.Z значение InSourceGlobalPose[SourceRootIndex].GetTranslation().Z
294     Вызывает OutRootTransform.SetTranslation(RootTranslation)
```

<a id="sym-68420"></a>

## FIKRetargetRootMotionOp::CopyRootMotionFromSourceRoot

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 298 · function

```
void FIKRetargetRootMotionOp::CopyRootMotionFromSourceRoot(FTransform & OutRootTransform,const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose) const
```

AST · строки 298–329

```
307 Объявляет — const FQuat SourceRootRotationDelta = InSourceGlobalPose[SourceRootIndex].GetRotation() * SourceRootInRefPose.GetRotation().Inverse();
308 Вызывает OutRootTransform.SetRotation(SourceRootRotationDelta * TargetRootInRefPose.GetRotation())
311 Объявляет — FVector NewRootLocation = InSourceGlobalPose[SourceRootIndex].GetLocation();
312 Объявляет — FVector RootTranslationDelta = NewRootLocation - SourceRootInRefPose.GetTranslation();
313 Объявляет — const FIKRetargetPelvisMotionOp* PelvisMotionOp = Processor.GetFirstRetargetOpOfType<FIKRetargetPelvisMotionOp>();
314 Если (PelvisMotionOp)
316   Обновляет RootTranslationDelta операцией *= с PelvisMotionOp->GetGlobalScaleVector()
319 Записывает в NewRootLocation значение SourceRootInRefPose.GetTranslation() + RootTranslationDelta
322 Если (Settings.RootHeightSource == ERootMotionHeightSource::SnapToGround)
324   Записывает в NewRootLocation.Z значение 0.f
328 Вызывает OutRootTransform.SetTranslation(NewRootLocation)
```

<a id="sym-68421"></a>

## FIKRetargetRootMotionOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 333 · function

```
FText FIKRetargetRootMotionOp::GetWarningMessage() const
```

AST · строки 333–346

```
335 Если (SourceRootIndex == INDEX_NONE || TargetRootIndex == INDEX_NONE)
337   Возвращает FText::Format(LOCTEXT("MissingARootBone", "Missing a root bone."), FText::FromName(Settings.TargetRoot.BoneName))
340 Если (Settings.RootMotionSource == ERootMotionSource::GenerateFromTargetPelvis && TargetPelvisIndex == INDEX_NONE)
342   Возвращает FText::Format(LOCTEXT("MissingTargetPelvis", "Missing target pelvis bone."), FText::FromName(Settings.TargetRoot.BoneName))
345 Возвращает FIKRetargetOpBase::GetWarningMessage()
```

<a id="sym-68422"></a>

## URootMotionGeneratorOp::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 349 · function

```
void URootMotionGeneratorOp::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

AST · строки 349–363

```
351 Вызывает OutInstancedStruct.InitializeAs(FIKRetargetRootMotionOp::StaticStruct())
352 Объявляет — FIKRetargetRootMotionOp& NewOp = OutInstancedStruct.GetMutable<FIKRetargetRootMotionOp>();
353 Вызывает NewOp.SetEnabled(bIsEnabled)
354 Записывает в NewOp.Settings.SourceRootBone_DEPRECATED значение SourceRootBone
355 Записывает в NewOp.Settings.TargetRootBone_DEPRECATED значение TargetRootBone
356 Записывает в NewOp.Settings.TargetPelvisBone_DEPRECATED значение TargetPelvisBone
357 Записывает в NewOp.Settings.RootMotionSource значение RootMotionSource
358 Записывает в NewOp.Settings.RootHeightSource значение RootHeightSource
359 Записывает в NewOp.Settings.bPropagateToNonRetargetedChildren значение bPropagateToNonRetargetedChildren
360 Записывает в NewOp.Settings.bMaintainOffsetFromPelvis значение bMaintainOffsetFromPelvis
361 Записывает в NewOp.Settings.bRotateWithPelvis значение bRotateWithPelvis
362 Записывает в NewOp.Settings.GlobalOffset значение GlobalOffset
```

<a id="sym-68423"></a>

## UIKRetargetRootMotionController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 365 · function

```
FIKRetargetRootMotionOpSettings UIKRetargetRootMotionController::GetSettings()
```

AST · строки 365–368

```
367 Возвращает *GetSettingsPtr()
```

<a id="sym-68424"></a>

## UIKRetargetRootMotionController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 370 · function

```
void UIKRetargetRootMotionController::SetSettings(FIKRetargetRootMotionOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68425"></a>

## UIKRetargetRootMotionController::SetSourceRootBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 375 · function

```
void UIKRetargetRootMotionController::SetSourceRootBone(const FName InSourceRootBone)
```

AST · строки 375–378

```
377 Записывает в GetSettingsPtr()->SourceRoot.BoneName значение InSourceRootBone
```

<a id="sym-68426"></a>

## UIKRetargetRootMotionController::GetSourceRootBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 380 · function

```
FName UIKRetargetRootMotionController::GetSourceRootBone()
```

AST · строки 380–383

```
382 Возвращает GetSettingsPtr()->SourceRoot.BoneName
```

<a id="sym-68427"></a>

## UIKRetargetRootMotionController::SetTargetRootBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 385 · function

```
void UIKRetargetRootMotionController::SetTargetRootBone(const FName InTargetRootBone)
```

AST · строки 385–388

```
387 Записывает в GetSettingsPtr()->TargetRoot.BoneName значение InTargetRootBone
```

<a id="sym-68428"></a>

## UIKRetargetRootMotionController::GetTargetRootBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 390 · function

```
FName UIKRetargetRootMotionController::GetTargetRootBone()
```

AST · строки 390–393

```
392 Возвращает GetSettingsPtr()->TargetRoot.BoneName
```

<a id="sym-68429"></a>

## UIKRetargetRootMotionController::SetTargetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 395 · function

```
void UIKRetargetRootMotionController::SetTargetPelvisBone(const FName InTargetPelvisBone)
```

AST · строки 395–398

```
397 Записывает в GetSettingsPtr()->TargetPelvis.BoneName значение InTargetPelvisBone
```

<a id="sym-68430"></a>

## UIKRetargetRootMotionController::GetTargetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 400 · function

```
FName UIKRetargetRootMotionController::GetTargetPelvisBone()
```

AST · строки 400–403

```
402 Возвращает GetSettingsPtr()->TargetPelvis.BoneName
```

<a id="sym-68431"></a>

## UIKRetargetRootMotionController::GetSettingsPtr

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RootMotionGeneratorOp.cpp, строка 405 · function

```
FIKRetargetRootMotionOpSettings * UIKRetargetRootMotionController::GetSettingsPtr() const
```

AST · строки 405–408

```
407 Возвращает reinterpret_cast<FIKRetargetRootMotionOpSettings*>(OpSettingsToControl)
```

<a id="sym-68432"></a>

## FIKRetargetRunIKRigChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 18 · function

```
bool FIKRetargetRunIKRigChainSettings::operator ==(const FIKRetargetRunIKRigChainSettings & Other) const
```

AST · строки 18–25

```
20 Возвращает bEnableIK == Other.bEnableIK && FMath::IsNearlyEqualByULP(ChainPositionAlpha, Other.ChainPositionAlpha) && bOverrideGoalAlpha == Other.bOverrideGoalAlpha && FMath::IsNearlyEqualByULP(FinalPositionAlpha, Other.FinalPositionAlpha) && FMath::IsNearlyEqualByULP(FinalRotationAlpha, Other.FinalRotationAlpha)
```

<a id="sym-68433"></a>

## FIKRetargetRunIKRigOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 27 · function

```
const UClass * FIKRetargetRunIKRigOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetRunIKRigController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UIKRetargetRunIKRigController::StaticClass()
```

<a id="sym-68434"></a>

## FIKRetargetRunIKRigOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 32 · function

```
void FIKRetargetRunIKRigOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 32–41

```
35 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetRunIKRigOpSettings, IKRigAsset)};
36 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetRunIKRigOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68435"></a>

## FRunIKRigChain::FRunIKRigChain

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 43 · function

```
FRunIKRigChain::FRunIKRigChain(const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FIKRetargetRunIKRigChainSettings & InSettings,FIKRigLogger & InLog)
```

AST · строки 43–90

```
49 Записывает в bIsReady значение false
51 Если (InSourceBoneChain.BoneIndices.Num() < 2)
53   Вызывает InLog.LogWarning(FText::Format( LOCTEXT("SourceChainLessThanTwo","Run IK Rig Op: found source bone chain, {0} with less than 2 joints. Cannot retarget goal."), FText::FromName(InSourceBoneChain.ChainName)))
56   Завершает вызов без значения
60 Записывает в SourceBoneChain значение &InSourceBoneChain
61 Записывает в TargetBoneChain значение &InTargetBoneChain
62 Записывает в Settings значение &InSettings
65 Объявляет — const FTransform& InitialSourceStartGlobal = InSourceBoneChain.RefPoseGlobalTransforms[0];
66 Объявляет — const FTransform& InitialSourceEndGlobal = InSourceBoneChain.RefPoseGlobalTransforms.Last();
67 Объявляет — const float InitialStartLength = static_cast<float>((InitialSourceStartGlobal.GetLocation() - InitialSourceEndGlobal.GetLocation()).Size());
68 Если (InitialStartLength <= UE_KINDA_SMALL_NUMBER)
70   Вызывает InLog.LogWarning(FText::Format( LOCTEXT("SourceZeroLengthIK", "Run IK Rig Op: found source bone chain {0} with IK, but it is zero length. Cannot retarget goal."), FText::FromName(InSourceBoneChain.ChainName)))
73   Завершает вызов без значения
75 Записывает в InvInitialLengthSource значение 1.0f / InitialStartLength
78 Объявляет — const FTransform& InitialTargetStartGlobal = InTargetBoneChain.RefPoseGlobalTransforms[0];
79 Объявляет — const FTransform& InitialTargetEndGlobal = InTargetBoneChain.RefPoseGlobalTransforms.Last();
80 Записывает в InitialTargetChainLength значение static_cast<float>((InitialTargetStartGlobal.GetTranslation() - InitialTargetEndGlobal.GetTranslation()).Size())
81 Если (InitialTargetChainLength <= UE_KINDA_SMALL_NUMBER)
83   Вызывает InLog.LogWarning(FText::Format( LOCTEXT("TargetZeroLengthIK", "Run IK Rig Op: found target bone chain {0} with IK, but it is zero length. Cannot retarget goal."), FText::FromName(InTargetBoneChain.ChainName)))
86   Завершает вызов без значения
89 Записывает в bIsReady значение true
```

<a id="sym-68436"></a>

## FRunIKRigChain::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 92 · function

```
void FRunIKRigChain::Run(FIKRigGoalContainer & InGoalContainer,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & InTargetGlobalPose,const FIKRetargetRunIKRigOpSettings & InOpSettings,const FIKRetargetPelvisMotionOp * InPelvisMotionOp) const
```

AST · строки 92–155

```
99 Если (!bIsReady)
101   Завершает вызов без значения
104 Объявляет — FIKRigGoal* Goal = InGoalContainer.FindGoalByName(TargetBoneChain->IKGoalName);
105 Если (!ensure(Goal))
107   Завершает вызов без значения
110 Если (Settings->ChainPositionAlpha > UE_KINDA_SMALL_NUMBER)
113   Объявляет — const int32 SourceStartBoneIndex = SourceBoneChain->BoneIndices[0];
114   Объявляет — const int32 SourceEndBoneIndex = SourceBoneChain->BoneIndices.Last();
115   Объявляет — const FTransform& CurrentSourceStartGlobal = InSourceGlobalPose[SourceStartBoneIndex];
116   Объявляет — const FTransform& CurrentSourceEndGlobal = InSourceGlobalPose[SourceEndBoneIndex];
119   Объявляет — const FVector CurrentSourceChainVector = CurrentSourceEndGlobal.GetLocation() - CurrentSourceStartGlobal.GetLocation();
120   Объявляет — double CurrentSourceChainLength;
121   Объявляет — FVector CurrentSourceChainDirection;
122   Вызывает CurrentSourceChainVector.ToDirectionAndLength(CurrentSourceChainDirection, CurrentSourceChainLength)
123   Объявляет — const double NormalizedLimbLength = CurrentSourceChainLength * InvInitialLengthSource;
124   Объявляет — const FVector CurrentSourceEndDirectionNormalized = CurrentSourceChainDirection * NormalizedLimbLength;
127   Объявляет — const FVector PelvisTranslationDelta = InPelvisMotionOp ? InPelvisMotionOp->GetPelvisTranslationOffset() : FVector::ZeroVector;
128   Объявляет — const FVector AffectIKWeights = InPelvisMotionOp ? InPelvisMotionOp->GetAffectIKWeightAsVector() : FVector::ZeroVector;
129   Объявляет — const FVector InvAffectIKWeights = FVector::OneVector - AffectIKWeights;
130   Объявляет — const FVector InvRootModification = PelvisTranslationDelta * InvAffectIKWeights;
131   Объявляет — const int32 TargetStartBoneIndex = TargetBoneChain->BoneIndices[0];
132   Объявляет — const FVector CurrentTargetStartLocation = InTargetGlobalPose[TargetStartBoneIndex].GetTranslation() - InvRootModification;
133   Объявляет — FVector GoalPosition = CurrentTargetStartLocation + (CurrentSourceEndDirectionNormalized * InitialTargetChainLength);
136   Записывает в Goal->Position значение FMath::Lerp(Goal->Position, GoalPosition, Settings->ChainPositionAlpha)
139 Если (Settings->ChainRotationAlpha > UE_KINDA_SMALL_NUMBER)
142   Объявляет — const int32 SourceEndBoneIndex = SourceBoneChain->BoneIndices.Last();
143   Объявляет — const FTransform& CurrentSourceEndGlobal = InSourceGlobalPose[SourceEndBoneIndex];
144   Объявляет — const FTransform& InitialSourceEndGlobal = SourceBoneChain->RefPoseGlobalTransforms.Last();
145   Объявляет — const FTransform& InitialTargetEndGlobal = TargetBoneChain->RefPoseGlobalTransforms.Last();
146   Объявляет — const FQuat CurrentSourceEndRotation = CurrentSourceEndGlobal.GetRotation();
147   Объявляет — const FQuat SourceDeltaRotation = (CurrentSourceEndRotation * InitialSourceEndGlobal.GetRotation().Inverse()).GetNormalized();
150   Объявляет — const FQuat NewGoalRotation = SourceDeltaRotation * InitialTargetEndGlobal.GetRotation();
153   Записывает в Goal->Rotation значение FQuat::FastLerp(Goal->Rotation.Quaternion(), NewGoalRotation, Settings->ChainRotationAlpha).GetNormalized().Rotator()
```

<a id="sym-68437"></a>

## FRunIKRigChain::SetGoalAlpha

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 157 · function

```
void FRunIKRigChain::SetGoalAlpha(FIKRigGoalContainer & InGoalContainer)
```

AST · строки 157–178

```
159 Если (!bIsReady)
161   Завершает вызов без значения
164 Если (!Settings->bOverrideGoalAlpha)
166   Завершает вызов без значения
169 Объявляет — FIKRigGoal* Goal = InGoalContainer.FindGoalByName(TargetBoneChain->IKGoalName);
170 Если (!ensure(Goal))
172   Завершает вызов без значения
176 Записывает в Goal->PositionAlpha значение Settings->FinalPositionAlpha
177 Записывает в Goal->RotationAlpha значение Settings->FinalRotationAlpha
```

<a id="sym-68438"></a>

## FIKRetargetRunIKRigOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 180 · function

```
bool FIKRetargetRunIKRigOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 180–276

```
187 Записывает в bIsInitialized значение false
189 Если (!Settings.IKRigAsset)
191   Вызывает InLog.LogWarning( LOCTEXT("NoIKRigFound", "Run IK Rig Op: No IK Rig asset was specified."))
192   Возвращает false
196 Вызывает IKRigProcessor.Initialize(Settings.IKRigAsset, InTargetSkeleton.SkeletalMesh, InProcessor.GetIKRigGoalContainer())
199 Если (!IKRigProcessor.IsInitialized())
202   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("CouldNotInitializeIKRig", "Run IK Rig Op: unable to initialize the IK Rig, {0} for the Skeletal Mesh {1}. See previous warnings."), FText::FromString(Settings.IKRigAsset->GetName()), FText::FromString(InTargetSkeleton.SkeletalMesh->GetName())))
208 Вызывает GoalBoneIndicesMap.Reset()
209 Перебор — for (UIKRigEffectorGoal* Goal : Settings.IKRigAsset->GetGoalArray())
211   Объявляет — const int32 BoneIndex = InTargetSkeleton.FindBoneIndexByName(Goal->BoneName);
212   Если (BoneIndex != INDEX_NONE)
214     Вызывает GoalBoneIndicesMap.Add(Goal->BoneName, BoneIndex)
220 Объявляет — const TArray<UIKRigEffectorGoal*>& AllGoals = Settings.IKRigAsset->GetGoalArray();
221 Объявляет — const TMap<const UIKRigDefinition*, TArray<FResolvedBoneChain>>& AllTargetBoneChains = InProcessor.GetBoneChains().GetAllResolvedTargetBoneChains();
222 Если (const TArray<FResolvedBoneChain>* ChainsInRig = AllTargetBoneChains.Find(Settings.IKRigAsset))
224   Перебор — for (const FResolvedBoneChain& Chain : *ChainsInRig)
226     Если (Chain.IKGoalName == NAME_None)
228       Переходит к следующей итерации — continue;
231     Перебор — for (UIKRigEffectorGoal* Goal : AllGoals)
233       Если (Goal->GoalName != Chain.IKGoalName)
235         Переходит к следующей итерации — continue;
238       Если (Goal->BoneName != Chain.EndBone)
240         Вызывает InLog.LogWarning( FText::Format( LOCTEXT("TargetIKNotOnEndBone", "IK chain, '{0}' has an IK goal that is not on the End Bone of the chain."), FText::FromName(Chain.ChainName)))
243         Выходит из ближайшего цикла или switch — break;
250 Вызывает Chains.Reset()
251 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
252 Объявляет — const FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
253 Перебор — for (FIKRetargetRunIKRigChainSettings& ChainSettings : Settings.Chains)
255   Объявляет — FName TargetChainName = ChainSettings.TargetChainName;
256   Объявляет — const FResolvedBoneChain* SourceBoneChain = nullptr;
257   Объявляет — const FResolvedBoneChain* TargetBoneChain = nullptr;
258   Если (!FIKRetargetRunIKRigOp::ValidateIKChain( TargetChainName, GoalContainer, BoneChains, this, this, InLog, SourceBoneChain /*out*/, TargetBoneChain /*out*/))
268     Переходит к следующей итерации — continue;
271   Вызывает Chains.Emplace(*SourceBoneChain, *TargetBoneChain, ChainSettings, InLog)
274 Записывает в bIsInitialized значение IKRigProcessor.IsInitialized()
275 Возвращает bIsInitialized
```

<a id="sym-68439"></a>

## FIKRetargetRunIKRigOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 278 · function

```
void FIKRetargetRunIKRigOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 278–327

```
284 Если (InProcessor.IsIKForcedOff() || !InProcessor.IsInitialized())
286   Завершает вызов без значения
289 Ветка препроцессора — #if WITH_EDITOR
290   Если (GIsEditor)
294     Вызывает IKRigProcessor.CopyAllSettingsFromAsset(Settings.IKRigAsset)
298 Объявляет — FIKRigGoalContainer& GoalsFromOpStack = InProcessor.GetIKRigGoalContainer();
301 Перебор — for (FRunIKRigChain& Chain : Chains)
303   Вызывает Chain.SetGoalAlpha(GoalsFromOpStack)
307 Вызывает IKRigProcessor.ApplyGoalsFromOtherContainer(GoalsFromOpStack)
309 Ветка препроцессора — #if WITH_EDITOR
312   Вызывает SaveInitialGoalTransformsIntoDebugData(InProcessor, OutTargetGlobalPose)
316 Вызывает IKRigProcessor.SetInputPoseGlobal(OutTargetGlobalPose)
318 Вызывает IKRigProcessor.Solve()
320 Вызывает IKRigProcessor.GetOutputPoseGlobal(OutTargetGlobalPose)
322 Ветка препроцессора — #if WITH_EDITOR
325   Вызывает SaveCurrentGoalTransformsIntoDebugData()
```

<a id="sym-68440"></a>

## FIKRetargetRunIKRigOp::InitializeBeforeChildren

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 329 · function

```
void FIKRetargetRunIKRigOp::InitializeBeforeChildren(FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,FIKRigLogger & Log)
```

AST · строки 329–338

```
336 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
337 Вызывает ResetGoalContainer(InTargetSkeleton.RetargetPoses.GetGlobalRetargetPose(), GoalContainer)
```

<a id="sym-68441"></a>

## FIKRetargetRunIKRigOp::RunBeforeChildren

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 340 · function

```
void FIKRetargetRunIKRigOp::RunBeforeChildren(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 340–356

```
347 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
348 Вызывает ResetGoalContainer(OutTargetGlobalPose, GoalContainer)
351 Объявляет — const FIKRetargetPelvisMotionOp* PelvisMotionOp = InProcessor.GetFirstRetargetOpOfType<FIKRetargetPelvisMotionOp>();
352 Перебор — for (const FRunIKRigChain& Chain : Chains)
354   Вызывает Chain.Run(GoalContainer, InSourceGlobalPose, OutTargetGlobalPose, Settings, PelvisMotionOp)
```

<a id="sym-68442"></a>

## FIKRetargetRunIKRigOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 358 · function

```
void FIKRetargetRunIKRigOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

AST · строки 358–370

```
361 Записывает в Settings.IKRigAsset значение InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Target)
364 Вызывает ChainMapping.ReinitializeWithIKRigs(InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Source), Settings.IKRigAsset)
365 Объявляет — static bool bForceRemap = true;
366 Вызывает ChainMapping.AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
369 Вызывает RegenerateChainSettings()
```

<a id="sym-68443"></a>

## FIKRetargetRunIKRigOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 372 · function

```
void FIKRetargetRunIKRigOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

AST · строки 372–387

```
377 Объявляет — const bool bAssignedTarget = SourceOrTarget == ERetargetSourceOrTarget::Target;
378 Записывает в Settings.IKRigAsset значение bAssignedTarget ? InIKRig : ChainMapping.GetIKRig(ERetargetSourceOrTarget::Target)
381 Вызывает ChainMapping.ReinitializeWithIKRigs(ChainMapping.GetIKRig(ERetargetSourceOrTarget::Source), Settings.IKRigAsset)
382 Объявляет — static bool bForceRemap = false;
383 Вызывает ChainMapping.AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
386 Вызывает RegenerateChainSettings()
```

<a id="sym-68444"></a>

## FIKRetargetRunIKRigOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 389 · function

```
FIKRetargetOpSettingsBase * FIKRetargetRunIKRigOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 389–392

```
391 Возвращает &Settings
```

<a id="sym-68445"></a>

## FIKRetargetRunIKRigOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 394 · function

```
const UScriptStruct * FIKRetargetRunIKRigOp::GetSettingsType() const
```

Возвращает результат FIKRetargetRunIKRigOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает FIKRetargetRunIKRigOpSettings::StaticStruct()
```

<a id="sym-68446"></a>

## FIKRetargetRunIKRigOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 399 · function

```
const UScriptStruct * FIKRetargetRunIKRigOp::GetType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-68447"></a>

## FIKRetargetRunIKRigOp::GetCustomTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 404 · function

```
const UIKRigDefinition * FIKRetargetRunIKRigOp::GetCustomTargetIKRig() const
```

AST · строки 404–407

```
406 Возвращает Settings.IKRigAsset
```

<a id="sym-68448"></a>

## FIKRetargetRunIKRigOp::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 409 · function

```
FRetargetChainMapping * FIKRetargetRunIKRigOp::GetChainMapping()
```

Применяет унарный оператор & к ChainMapping и возвращает результат.

AST · строки 409–412

```
411 Возвращает &ChainMapping
```

<a id="sym-68449"></a>

## FIKRetargetRunIKRigOp::OnReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 414 · function

```
void FIKRetargetRunIKRigOp::OnReinitPropertyEdited(const FPropertyChangedEvent * InPropertyChangedEvent)
```

AST · строки 414–420

```
416 Вызывает ChainMapping.ReinitializeWithIKRigs(ChainMapping.GetIKRig(ERetargetSourceOrTarget::Source), Settings.IKRigAsset)
419 Вызывает RegenerateChainSettings()
```

<a id="sym-68450"></a>

## FIKRetargetRunIKRigOp::ValidateIKChain

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 422 · function

```
bool FIKRetargetRunIKRigOp::ValidateIKChain(const FName & InChainToValidate,const FIKRigGoalContainer & InGoalContainer,const FRetargeterBoneChains & InBoneChains,const FIKRetargetOpBase * InOp,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog,const FResolvedBoneChain * & OutSourceBoneChain,const FResolvedBoneChain * & OutTargetBoneChain)
```

AST · строки 422–497

```
432 Записывает в OutSourceBoneChain значение nullptr
433 Записывает в OutTargetBoneChain значение nullptr
436 Если (!ensure(InParentOp))
438   Возвращает false
442 Объявляет — const FIKRetargetRunIKRigOp* ParentOp = reinterpret_cast<const FIKRetargetRunIKRigOp*>(InParentOp);
443 Если (ParentOp->Settings.IKRigAsset == nullptr)
445   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingIKRig", "{0}, is missing an IK rig. No chains can be retargeted."), FText::FromName(InOp->GetName())))
447   Возвращает false
450 Записывает в OutTargetBoneChain значение InBoneChains.GetResolvedBoneChainByName( InChainToValidate, ERetargetSourceOrTarget::Target, ParentOp->Settings.IKRigAsset)
456 Если (OutTargetBoneChain == nullptr)
458   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("IKChainOpMissingChain", "IK chain data is out of sync with IK Rig. Missing target chain, '{0}."), FText::FromName(InChainToValidate)))
461   Возвращает false
465 Если (OutTargetBoneChain->IKGoalName == NAME_None)
467   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("IKChainOpChainHasNoIK", "An IK chain was found with no IK goal assigned to it, '{0}."), FText::FromName(InChainToValidate)))
470   Возвращает false
474 Объявляет — const FName SourceChainName = ParentOp->ChainMapping.GetChainMappedTo(InChainToValidate, ERetargetSourceOrTarget::Target);
475 Записывает в OutSourceBoneChain значение InBoneChains.GetResolvedBoneChainByName(SourceChainName, ERetargetSourceOrTarget::Source)
476 Если (OutSourceBoneChain == nullptr)
478   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("IKChainOpChainNotMapped", "Found IK chain that was not mapped to a source chain, '{0}."), FText::FromName(InChainToValidate)))
481   Возвращает false
485 Объявляет — const FIKRigGoal* Goal = InGoalContainer.FindGoalByName(OutTargetBoneChain->IKGoalName);
486 Если (!Goal)
488   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("IKChainWithMissingGoal", "Found a retarget chain, '{0}' referring to a goal that doesn't exist, '{1}'."), FText::FromName(InChainToValidate), FText::FromName(OutTargetBoneChain->IKGoalName)))
492   Возвращает false
496 Возвращает true
```

<a id="sym-68451"></a>

## FIKRetargetRunIKRigOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 503 · function

```
void FIKRetargetRunIKRigOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 503–560

```
511 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
514 Если (!(Settings.bDrawGoals || Settings.bDrawGoalBoneLocations))
516   Завершает вызов без значения
520 Перебор — for (const FRunIKRigOpGoalDebugData& GoalData : GoalDebugData)
522   Объявляет — bool bIsSelected = InEditorState.SelectedGoals.Contains(GoalData.GoalName);
524   Объявляет — FTransform Initial = GoalData.InitialGoal * InComponentTransform;
525   Объявляет — FTransform Current = GoalData.CurrentGoal * InComponentTransform;
527   Если (Settings.bDrawGoals)
529     Объявляет — FLinearColor GoalColor = bIsSelected ? InEditorState.GoalColor : InEditorState.GoalColor * InEditorState.NonSelected;
531     Вызывает IKRigDebugRendering::DrawWireCube( InPDI, Current, GoalColor, static_cast<float>(Settings.GoalDrawSize * InComponentScale), static_cast<float>(Settings.GoalDrawThickness * InComponentScale))
539   Если (Settings.bDrawGoalBoneLocations)
541     Вызывает IKRigDebugRendering::DrawWireCube( InPDI, Initial, InEditorState.Muted, static_cast<float>(Settings.GoalDrawSize * InComponentScale * 0.5), static_cast<float>(Settings.GoalDrawThickness * InComponentScale))
548     Если (Settings.bDrawGoals)
550       Вызывает DrawDashedLine( InPDI, Initial.GetLocation(), Current.GetLocation(), InEditorState.Muted, 1.0f, SDPG_Foreground)
```

<a id="sym-68452"></a>

## FIKRetargetRunIKRigOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 562 · function

```
void FIKRetargetRunIKRigOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.Chains, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 562–565

```
564 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.Chains, InChainName)
```

<a id="sym-68453"></a>

## FIKRetargetRunIKRigOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 567 · function

```
bool FIKRetargetRunIKRigOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.Chains, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.Chains, InChainName)
```

<a id="sym-68454"></a>

## FIKRetargetRunIKRigOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 572 · function

```
uint8 * FIKRetargetRunIKRigOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.Chains, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.Chains, InChainName)
```

<a id="sym-68455"></a>

## FIKRetargetRunIKRigOp::SaveInitialGoalTransformsIntoDebugData

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 577 · function

```
void FIKRetargetRunIKRigOp::SaveInitialGoalTransformsIntoDebugData(const FIKRetargetProcessor & InProcessor,const TArray<FTransform> & InTargetGlobalPose)
```

AST · строки 577–606

```
582 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
584 Вызывает GoalDebugData.Reset()
585 Объявляет — const FRetargetSkeleton& TargetSkeleton = InProcessor.GetSkeleton(ERetargetSourceOrTarget::Target);
586 Объявляет — const TArray<FIKRigGoal>& GoalArray = IKRigProcessor.GetGoalContainer().GetGoalArray();
587 Цикл — for (int32 GoalIndex=0; GoalIndex<GoalArray.Num(); ++GoalIndex)
589   Объявляет — const FIKRigGoal& Goal = GoalArray[GoalIndex];
591   Объявляет — FRunIKRigOpGoalDebugData NewGoalData;
592   Записывает в NewGoalData.GoalName значение Goal.Name
594   Объявляет — int32 BoneIndex = TargetSkeleton.FindBoneIndexByName(Goal.BoneName);
595   Если (!ensure(InTargetGlobalPose.IsValidIndex(BoneIndex)))
597     Записывает в NewGoalData.InitialGoal значение FTransform(Goal.Rotation, Goal.Position)
599   Иначе
601     Записывает в NewGoalData.InitialGoal значение InTargetGlobalPose[BoneIndex]
604   Вызывает GoalDebugData.Add(NewGoalData)
```

<a id="sym-68456"></a>

## FIKRetargetRunIKRigOp::SaveCurrentGoalTransformsIntoDebugData

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 608 · function

```
void FIKRetargetRunIKRigOp::SaveCurrentGoalTransformsIntoDebugData()
```

AST · строки 608–619

```
611 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
613 Объявляет — const TArray<FIKRigGoal>& GoalArray = IKRigProcessor.GetGoalContainer().GetGoalArray();
614 Цикл — for (int32 GoalIndex=0; GoalIndex<GoalArray.Num(); ++GoalIndex)
616   Объявляет — const FIKRigGoal& Goal = GoalArray[GoalIndex];
617   Записывает в GoalDebugData[GoalIndex].CurrentGoal значение FTransform(Goal.FinalBlendedRotation, Goal.FinalBlendedPosition)
```

<a id="sym-68457"></a>

## FIKRetargetRunIKRigOp::GetRequiredTargetChains

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 622 · function

```
TArray<FName> FIKRetargetRunIKRigOp::GetRequiredTargetChains() const
```

AST · строки 622–649

```
624 Если (!Settings.IKRigAsset)
626   Возвращает TArray<FName>{}
630 Объявляет — TArray<FName> RequiredTargetChains;
631 Объявляет — const TArray<FBoneChain>& TargetChains = Settings.IKRigAsset->GetRetargetChains();
632 Перебор — for (const FBoneChain& TargetChain : TargetChains)
634   Если (TargetChain.IKGoalName == NAME_None)
636     Переходит к следующей итерации — continue;
639   Объявляет — const FName SourceChain = ChainMapping.GetChainMappedTo(TargetChain.ChainName, ERetargetSourceOrTarget::Target);
640   Если (SourceChain == NAME_None)
642     Переходит к следующей итерации — continue;
645   Вызывает RequiredTargetChains.Add(TargetChain.ChainName)
648 Возвращает MoveTemp(RequiredTargetChains)
```

<a id="sym-68458"></a>

## FIKRetargetRunIKRigOp::ResetGoalContainer

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 651 · function

```
void FIKRetargetRunIKRigOp::ResetGoalContainer(const TArray<FTransform> & InTargetGlobalPose,FIKRigGoalContainer & InOutGoalContainer)
```

AST · строки 651–696

```
656 Если (!Settings.IKRigAsset)
658   Вызывает InOutGoalContainer.Empty()
659   Завершает вызов без значения
663 Вызывает InOutGoalContainer.FillWithGoalArray(Settings.IKRigAsset->GetGoalArray())
666 Перебор — for (FIKRigGoal& Goal : InOutGoalContainer.GetGoalArray())
668   Объявляет — const int32* BoneIndexPtr = GoalBoneIndicesMap.Find(Goal.BoneName);
669   Если (BoneIndexPtr && InTargetGlobalPose.IsValidIndex(*BoneIndexPtr))
671     Записывает в Goal.PositionSpace значение EIKRigGoalSpace::Component
672     Записывает в Goal.RotationSpace значение EIKRigGoalSpace::Component
673     Записывает в Goal.Position значение InTargetGlobalPose[*BoneIndexPtr].GetLocation()
674     Записывает в Goal.Rotation значение InTargetGlobalPose[*BoneIndexPtr].GetRotation().Rotator()
676   Иначе
678     Записывает в Goal.PositionSpace значение EIKRigGoalSpace::Additive
679     Записывает в Goal.RotationSpace значение EIKRigGoalSpace::Additive
680     Записывает в Goal.Position значение FVector::ZeroVector
681     Записывает в Goal.Rotation значение FRotator::ZeroRotator
686 Перебор — for (const FRunIKRigChain& Chain : Chains)
688   Если (!Chain.TargetBoneChain)
690     Переходит к следующей итерации — continue;
693   Объявляет — FIKRigGoal* Goal = InOutGoalContainer.FindGoalByName(Chain.TargetBoneChain->IKGoalName);
694   Записывает в Goal->bEnabled значение Chain.Settings->bEnableIK
```

<a id="sym-68459"></a>

## FIKRetargetRunIKRigOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 698 · function

```
void FIKRetargetRunIKRigOp::RegenerateChainSettings()
```

AST · строки 698–704

```
701 Объявляет — constexpr bool bSkipUnmappedChains = false;
702 Объявляет — constexpr bool bSkipNonIKChains = true;
703 Вызывает IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig(Settings.Chains, this, bSkipUnmappedChains, bSkipNonIKChains)
```

<a id="sym-68460"></a>

## UIKRetargetRunIKRigController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 706 · function

```
FIKRetargetRunIKRigOpSettings UIKRetargetRunIKRigController::GetSettings()
```

AST · строки 706–709

```
708 Возвращает *reinterpret_cast<FIKRetargetRunIKRigOpSettings*>(OpSettingsToControl)
```

<a id="sym-68461"></a>

## UIKRetargetRunIKRigController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/RunIKRigOp.cpp, строка 711 · function

```
void UIKRetargetRunIKRigController::SetSettings(FIKRetargetRunIKRigOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 711–714

```
713 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68462"></a>

## FIKRetargetScaleGoalsChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 9 · function

```
bool FIKRetargetScaleGoalsChainSettings::operator ==(const FIKRetargetScaleGoalsChainSettings & Other) const
```

AST · строки 9–14

```
11 Возвращает FMath::IsNearlyEqualByULP(ScaleVertical, Other.ScaleVertical) && FMath::IsNearlyEqualByULP(ScaleHorizontal, Other.ScaleHorizontal) && FMath::IsNearlyEqualByULP(ScaleAlongChain, Other.ScaleAlongChain)
```

<a id="sym-68463"></a>

## FIKRetargetScaleGoalsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 16 · function

```
const UClass * FIKRetargetScaleGoalsOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetScaleGoalsController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UIKRetargetScaleGoalsController::StaticClass()
```

<a id="sym-68464"></a>

## FIKRetargetScaleGoalsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 21 · function

```
void FIKRetargetScaleGoalsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 21–34

```
24 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetScaleGoalsOpSettings, Chains)};
25 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetScaleGoalsOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
32 Объявляет — const FIKRetargetScaleGoalsOpSettings* NewSettings = reinterpret_cast<const FIKRetargetScaleGoalsOpSettings*>(InSettingsToCopyFrom);
33 Вызывает IKRetargetOpUtils::CopyChainSettingsAtRuntime(NewSettings->Chains, Chains)
```

<a id="sym-68465"></a>

## FIKChainToScale::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 36 · function

```
void FIKChainToScale::Run(FIKRigGoalContainer & InGoalContainer,const TArray<FTransform> & InTargetGlobalPose,const FIKRetargetScaleGoalsOpSettings & InOpSettings) const
```

AST · строки 36–74

```
41 Объявляет — FIKRigGoal* Goal = InGoalContainer.FindGoalByName(TargetBoneChain->IKGoalName);
42 Если (!ensure(Goal))
44   Завершает вызов без значения
47 Объявляет — const bool bScalingGoal = !FMath::IsNearlyEqual(Settings->ScaleVertical, 1.0f) || !FMath::IsNearlyEqual(Settings->ScaleHorizontal, 1.0f);
48 Объявляет — const bool bExtendingGoal = !FMath::IsNearlyEqual(Settings->ScaleAlongChain, 1.0f);
49 Если (!bScalingGoal && !bExtendingGoal)
51   Завершает вызов без значения
55 Объявляет — FVector GoalPosition = Goal->Position;
58 Если (bScalingGoal)
60   Обновляет GoalPosition операцией *= с FVector(Settings->ScaleHorizontal, Settings->ScaleHorizontal, Settings->ScaleVertical)
64 Если (bExtendingGoal)
66   Объявляет — const int32 TargetStartBoneIndex = TargetBoneChain->BoneIndices[0];
67   Объявляет — const FVector CurrentTargetStartLocation = InTargetGlobalPose[TargetStartBoneIndex].GetTranslation();
68   Записывает в GoalPosition значение CurrentTargetStartLocation + (GoalPosition - CurrentTargetStartLocation) * Settings->ScaleAlongChain
72 Записывает в GoalPosition значение FMath::Lerp(Goal->Position, GoalPosition, InOpSettings.Alpha)
73 Записывает в Goal->Position значение GoalPosition
```

<a id="sym-68466"></a>

## FIKRetargetScaleGoalsOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 76 · function

```
bool FIKRetargetScaleGoalsOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 76–112

```
83 Записывает в bIsInitialized значение false
86 Вызывает ChainsToScale.Reset()
87 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
88 Объявляет — const FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
89 Перебор — for (FIKRetargetScaleGoalsChainSettings& ChainSettings : Settings.Chains)
91   Объявляет — FName TargetChainName = ChainSettings.TargetChainName;
92   Объявляет — const FResolvedBoneChain* SourceBoneChain = nullptr;
93   Объявляет — const FResolvedBoneChain* TargetBoneChain = nullptr;
94   Если (!FIKRetargetRunIKRigOp::ValidateIKChain( TargetChainName, GoalContainer, BoneChains, this, InParentOp, InLog, SourceBoneChain /*out*/, TargetBoneChain /*out*/))
104     Переходит к следующей итерации — continue;
107   Вызывает ChainsToScale.Emplace(*TargetBoneChain, ChainSettings)
110 Записывает в bIsInitialized значение true
111 Возвращает true
```

<a id="sym-68467"></a>

## FIKRetargetScaleGoalsOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 114 · function

```
void FIKRetargetScaleGoalsOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 114–130

```
120 Если (Settings.Alpha <= UE_KINDA_SMALL_NUMBER)
122   Завершает вызов без значения
125 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
126 Перебор — for (const FIKChainToScale& Chain : ChainsToScale)
128   Вызывает Chain.Run(GoalContainer, OutTargetGlobalPose, Settings)
```

<a id="sym-68468"></a>

## FIKRetargetScaleGoalsOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 132 · function

```
FIKRetargetOpSettingsBase * FIKRetargetScaleGoalsOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 132–135

```
134 Возвращает &Settings
```

<a id="sym-68469"></a>

## FIKRetargetScaleGoalsOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 137 · function

```
const UScriptStruct * FIKRetargetScaleGoalsOp::GetSettingsType() const
```

Возвращает результат FIKRetargetScaleGoalsOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FIKRetargetScaleGoalsOpSettings::StaticStruct()
```

<a id="sym-68470"></a>

## FIKRetargetScaleGoalsOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 142 · function

```
const UScriptStruct * FIKRetargetScaleGoalsOp::GetType() const
```

Возвращает результат FIKRetargetScaleGoalsOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает FIKRetargetScaleGoalsOp::StaticStruct()
```

<a id="sym-68471"></a>

## FIKRetargetScaleGoalsOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 147 · function

```
const UScriptStruct * FIKRetargetScaleGoalsOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-68472"></a>

## FIKRetargetScaleGoalsOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 152 · function

```
void FIKRetargetScaleGoalsOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68473"></a>

## FIKRetargetScaleGoalsOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 157 · function

```
void FIKRetargetScaleGoalsOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 157–163

```
162 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68474"></a>

## FIKRetargetScaleGoalsOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 165 · function

```
void FIKRetargetScaleGoalsOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

Передаёт управление IKRetargetOpUtils::OnRetargetChainRenamed с аргументами Settings.Chains, InOldChainName, InNewChainName. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает IKRetargetOpUtils::OnRetargetChainRenamed(Settings.Chains, InOldChainName, InNewChainName)
```

<a id="sym-68475"></a>

## FIKRetargetScaleGoalsOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 170 · function

```
void FIKRetargetScaleGoalsOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

Передаёт управление RegenerateChainSettings с аргументами &InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 170–175

```
174 Вызывает RegenerateChainSettings(&InParentOp)
```

<a id="sym-68476"></a>

## FIKRetargetScaleGoalsOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 177 · function

```
void FIKRetargetScaleGoalsOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

AST · строки 177–183

```
180 Объявляет — constexpr bool bSkipUnmappedChains = false;
181 Объявляет — constexpr bool bSkipNonIKChains = true;
182 Вызывает IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig(Settings.Chains, InParentOp, bSkipUnmappedChains, bSkipNonIKChains)
```

<a id="sym-68477"></a>

## UIKRetargetScaleGoalsController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 185 · function

```
FIKRetargetScaleGoalsOpSettings UIKRetargetScaleGoalsController::GetSettings()
```

AST · строки 185–188

```
187 Возвращает *reinterpret_cast<FIKRetargetScaleGoalsOpSettings*>(OpSettingsToControl)
```

<a id="sym-68478"></a>

## UIKRetargetScaleGoalsController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 190 · function

```
void UIKRetargetScaleGoalsController::SetSettings(FIKRetargetScaleGoalsOpSettings InSettings)
```

AST · строки 190–193

```
192 Вызывает reinterpret_cast<FIKRetargetScaleGoalsOpSettings*>(OpSettingsToControl)->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68479"></a>

## FIKRetargetScaleGoalsOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 196 · function

```
void FIKRetargetScaleGoalsOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 196–203

```
202 Пустое тело функции.
```

<a id="sym-68480"></a>

## FIKRetargetScaleGoalsOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 205 · function

```
void FIKRetargetScaleGoalsOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.Chains, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.Chains, InChainName)
```

<a id="sym-68481"></a>

## FIKRetargetScaleGoalsOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 210 · function

```
bool FIKRetargetScaleGoalsOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.Chains, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.Chains, InChainName)
```

<a id="sym-68482"></a>

## FIKRetargetScaleGoalsOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleGoalsOp.cpp, строка 215 · function

```
uint8 * FIKRetargetScaleGoalsOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.Chains, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.Chains, InChainName)
```

<a id="sym-68483"></a>

## FRetargetPoseScaleWithPivot::ScalePose

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 9 · function

```
bool FRetargetPoseScaleWithPivot::ScalePose(TArray<FTransform> & InOutGlobalPose) const
```

AST · строки 9–24

```
11 Если (FMath::IsNearlyEqual(Factor, 1.0))
13   Возвращает false
17 Перебор — for (FTransform& SourceBoneTransform : InOutGlobalPose)
19   Объявляет — const FVector ScaleBoneOffset = (SourceBoneTransform.GetTranslation() - Pivot) * Factor;
20   Вызывает SourceBoneTransform.SetTranslation(Pivot + ScaleBoneOffset)
23 Возвращает true
```

<a id="sym-68484"></a>

## FIKRetargetScaleSourceOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 26 · function

```
const UClass * FIKRetargetScaleSourceOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetScaleSourceController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает UIKRetargetScaleSourceController::StaticClass()
```

<a id="sym-68485"></a>

## FIKRetargetScaleSourceOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 31 · function

```
void FIKRetargetScaleSourceOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 31–40

```
34 Объявляет — static TArray<FName> PropertiesToIgnore;
35 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetScaleSourceOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68486"></a>

## FIKRetargetScaleSourceOpSettings::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 43 · function

```
USkeleton * FIKRetargetScaleSourceOpSettings::GetSkeleton(const FName InPropertyName)
```

AST · строки 43–46

```
45 Возвращает const_cast<USkeleton*>(SourceSkeletonAsset)
```

<a id="sym-68487"></a>

## FIKRetargetScaleSourceOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 49 · function

```
bool FIKRetargetScaleSourceOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 49–58

```
56 Записывает в bIsInitialized значение true
57 Возвращает true
```

<a id="sym-68488"></a>

## FIKRetargetScaleSourceOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 60 · function

```
FIKRetargetOpSettingsBase * FIKRetargetScaleSourceOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 60–63

```
62 Возвращает &Settings
```

<a id="sym-68489"></a>

## FIKRetargetScaleSourceOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 65 · function

```
const UScriptStruct * FIKRetargetScaleSourceOp::GetSettingsType() const
```

Возвращает результат FIKRetargetScaleSourceOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FIKRetargetScaleSourceOpSettings::StaticStruct()
```

<a id="sym-68490"></a>

## FIKRetargetScaleSourceOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 70 · function

```
const UScriptStruct * FIKRetargetScaleSourceOp::GetType() const
```

Возвращает результат FIKRetargetScaleSourceOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FIKRetargetScaleSourceOp::StaticStruct()
```

<a id="sym-68491"></a>

## FIKRetargetScaleSourceOp::GetScalePivotBoneIndex

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 75 · function

```
int32 FIKRetargetScaleSourceOp::GetScalePivotBoneIndex(const FRetargetSkeleton & InSourceSkeleton) const
```

AST · строки 75–84

```
77 Если (CachedScalePivotBoneName != Settings.ScalePivotBone.BoneName)
79   Записывает в CachedScalePivotBoneIndex значение InSourceSkeleton.FindBoneIndexByName(Settings.ScalePivotBone.BoneName)
80   Записывает в CachedScalePivotBoneName значение Settings.ScalePivotBone.BoneName
83 Возвращает CachedScalePivotBoneIndex
```

<a id="sym-68492"></a>

## UIKRetargetScaleSourceController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 86 · function

```
FIKRetargetScaleSourceOpSettings UIKRetargetScaleSourceController::GetSettings()
```

AST · строки 86–89

```
88 Возвращает *reinterpret_cast<FIKRetargetScaleSourceOpSettings*>(OpSettingsToControl)
```

<a id="sym-68493"></a>

## UIKRetargetScaleSourceController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/ScaleSourceOp.cpp, строка 91 · function

```
void UIKRetargetScaleSourceController::SetSettings(FIKRetargetScaleSourceOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68494"></a>

## FRetargetSpeedPlantingSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 21 · function

```
bool FRetargetSpeedPlantingSettings::operator ==(const FRetargetSpeedPlantingSettings & Other) const
```

AST · строки 21–24

```
23 Возвращает SpeedCurveName == Other.SpeedCurveName && FMath::IsNearlyEqualByULP(Alpha,Other.Alpha)
```

<a id="sym-68495"></a>

## FIKRetargetSpeedPlantingOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 26 · function

```
const UClass * FIKRetargetSpeedPlantingOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetSpeedPlantingController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает UIKRetargetSpeedPlantingController::StaticClass()
```

<a id="sym-68496"></a>

## FIKRetargetSpeedPlantingOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 31 · function

```
void FIKRetargetSpeedPlantingOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 31–44

```
34 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetSpeedPlantingOpSettings, ChainsToSpeedPlant)};
35 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetSpeedPlantingOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
42 Объявляет — const FIKRetargetSpeedPlantingOpSettings* NewSettings = reinterpret_cast<const FIKRetargetSpeedPlantingOpSettings*>(InSettingsToCopyFrom);
43 Вызывает IKRetargetOpUtils::CopyChainSettingsAtRuntime(NewSettings->ChainsToSpeedPlant, ChainsToSpeedPlant)
```

<a id="sym-68497"></a>

## FIKRetargetSpeedPlantingOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 46 · function

```
void FIKRetargetSpeedPlantingOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

AST · строки 46–49

```
48 Записывает в SpringStrength значение FMath::Sqrt(Stiffness) / (2.0 * PI)
```

<a id="sym-68498"></a>

## FSpeedPlantingGoalState::Update

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 51 · function

```
void FSpeedPlantingGoalState::Update(FIKRigGoal * IKRigGoal,const double InDeltaTime,const FIKRetargetSpeedPlantingOpSettings & InSettings)
```

AST · строки 51–160

```
56 Если (CurrentSpeedValue < 0.0f)
58   Завершает вызов без значения
61 Если (bWasReset)
63   Записывает в CurrentPosition значение TargetPosition = PlantLocation = LastTargetPosition = IKRigGoal->Position
64   Записывает в AccelerationTimer значение 0.0f
65   Записывает в bIsTrackingTarget значение true
66   Записывает в bWasReset значение false
70 Объявляет — const bool bWasPlanted = bIsPlanted;
71 Записывает в bIsPlanted значение CurrentSpeedValue < InSettings.SpeedThreshold
73 Если (bIsPlanted && !bWasPlanted)
76   Записывает в PlantLocation значение IKRigGoal->Position
79 Если (bWasPlanted && !bIsPlanted)
82   Записывает в bIsTrackingTarget значение false
86 Записывает в TargetPosition значение bIsPlanted ? PlantLocation : IKRigGoal->Position
89 Если (InSettings.BlendMethod == ESpeedPlantBlendMethod::Spring)
95   Записывает в CurrentPosition значение UKismetMathLibrary::VectorSpringInterp( CurrentPosition, TargetPosition, PositionSpringState, (InSettings.SpringStrength * 2.0 * PI) * (InSettings.SpringStrength * 2.0 * PI), 1.0, InDeltaTime, 1.0, 0.0)
105 Иначе
105   Если (InSettings.BlendMethod == ESpeedPlantBlendMethod::MoveTowards)
112     Объявляет — FVector TargetVelocity = (IKRigGoal->Position - LastTargetPosition) / FMath::Max(0.0001f, InDeltaTime);
113     Записывает в LastTargetPosition значение IKRigGoal->Position
115     Если (bIsTrackingTarget)
117       Записывает в CurrentPosition значение TargetPosition
119     Иначе
122       Объявляет — const FVector ToTarget = TargetPosition - CurrentPosition;
123       Объявляет — const float DistanceToTarget = ToTarget.Size();
124       Объявляет — const FVector DirectionToTarget = ToTarget.GetSafeNormal();
127       Объявляет — const float MaxBoostSpeed = FMath::Max(0.0f, InSettings.MaxBlendSpeed - (float)TargetVelocity.Size());
130       Объявляет — const float DistanceLimitedBoost = DistanceToTarget * InSettings.ArrivalSpeedGain;
134       Обновляет AccelerationTimer операцией += с InDeltaTime
135       Объявляет — float TimeAlpha = FMath::Clamp(AccelerationTimer / FMath::Max(0.001f, InSettings.TimeToMaxSpeed), 0.0f, 1.0f);
136       Записывает в TimeAlpha значение TimeAlpha * TimeAlpha
137       Объявляет — const float CurrentBoost = FMath::Min(TimeAlpha * MaxBoostSpeed, DistanceLimitedBoost);
140       Объявляет — FVector DesiredVelocity = TargetVelocity + (DirectionToTarget * CurrentBoost);
143       Объявляет — const FVector MoveStep = DesiredVelocity * InDeltaTime;
144       Если (MoveStep.Size() >= DistanceToTarget || DistanceToTarget < 0.1f)
147         Записывает в CurrentPosition значение TargetPosition
148         Записывает в bIsTrackingTarget значение true
149         Записывает в AccelerationTimer значение 0.0f
151       Иначе
153         Обновляет CurrentPosition операцией += с MoveStep
158 Объявляет — const float Alpha = Settings->Alpha * InSettings.Alpha;
159 Записывает в IKRigGoal->Position значение FMath::Lerp(IKRigGoal->Position, CurrentPosition, Alpha)
```

<a id="sym-68499"></a>

## FSpeedPlantingGoalState::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 162 · function

```
void FSpeedPlantingGoalState::Reset()
```

AST · строки 162–167

```
164 Записывает в bIsPlanted значение false
165 Записывает в bWasReset значение true
166 Вызывает PositionSpringState.Reset()
```

<a id="sym-68500"></a>

## FIKRetargetSpeedPlantingOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 169 · function

```
bool FIKRetargetSpeedPlantingOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 169–220

```
176 Записывает в bIsInitialized значение false
179 Если (!ensure(InParentOp))
181   Возвращает false
185 Объявляет — const FIKRetargetRunIKRigOp* ParentOp = reinterpret_cast<const FIKRetargetRunIKRigOp*>(InParentOp);
186 Если (ParentOp->Settings.IKRigAsset == nullptr)
188   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingIKRig", "{0}, is missing an IK rig. No chains can be retargeted. "), FText::FromName(GetName())))
190   Возвращает false
193 Вызывает GoalsToPlant.Reset()
195 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
196 Объявляет — const FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
197 Перебор — for (const FRetargetSpeedPlantingSettings& SettingsForChain : Settings.ChainsToSpeedPlant)
199   Объявляет — FName TargetChainName = SettingsForChain.TargetChainName;
200   Объявляет — const FResolvedBoneChain* SourceBoneChain = nullptr;
201   Объявляет — const FResolvedBoneChain* TargetBoneChain = nullptr;
202   Если (!FIKRetargetRunIKRigOp::ValidateIKChain( TargetChainName, GoalContainer, BoneChains, this, InParentOp, InLog, SourceBoneChain /*out*/, TargetBoneChain /*out*/))
212     Переходит к следующей итерации — continue;
215   Вызывает GoalsToPlant.Emplace(TargetBoneChain->IKGoalName, &SettingsForChain)
218 Записывает в bIsInitialized значение !GoalsToPlant.IsEmpty()
219 Возвращает bIsInitialized
```

<a id="sym-68501"></a>

## FIKRetargetSpeedPlantingOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 222 · function

```
void FIKRetargetSpeedPlantingOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 222–245

```
228 Если (InProcessor.IsIKForcedOff())
230   Завершает вызов без значения
233 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
235 Перебор — for (FSpeedPlantingGoalState& GoalToPlant : GoalsToPlant)
237   Объявляет — FIKRigGoal* IKRigGoal = GoalContainer.FindGoalByName(GoalToPlant.GoalName);
238   Если (!IKRigGoal)
240     Переходит к следующей итерации — continue;
243   Вызывает GoalToPlant.Update(IKRigGoal, InDeltaTime, Settings)
```

<a id="sym-68502"></a>

## FIKRetargetSpeedPlantingOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 247 · function

```
void FIKRetargetSpeedPlantingOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68503"></a>

## FIKRetargetSpeedPlantingOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 252 · function

```
void FIKRetargetSpeedPlantingOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 252–258

```
257 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68504"></a>

## FIKRetargetSpeedPlantingOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 260 · function

```
FIKRetargetOpSettingsBase * FIKRetargetSpeedPlantingOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 260–263

```
262 Возвращает &Settings
```

<a id="sym-68505"></a>

## FIKRetargetSpeedPlantingOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 265 · function

```
const UScriptStruct * FIKRetargetSpeedPlantingOp::GetSettingsType() const
```

Возвращает результат FIKRetargetSpeedPlantingOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает FIKRetargetSpeedPlantingOpSettings::StaticStruct()
```

<a id="sym-68506"></a>

## FIKRetargetSpeedPlantingOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 270 · function

```
const UScriptStruct * FIKRetargetSpeedPlantingOp::GetType() const
```

Возвращает результат FIKRetargetSpeedPlantingOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает FIKRetargetSpeedPlantingOp::StaticStruct()
```

<a id="sym-68507"></a>

## FIKRetargetSpeedPlantingOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 275 · function

```
const UScriptStruct * FIKRetargetSpeedPlantingOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-68508"></a>

## FIKRetargetSpeedPlantingOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 280 · function

```
void FIKRetargetSpeedPlantingOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

AST · строки 280–289

```
282 Перебор — for (FRetargetSpeedPlantingSettings& ChainSettings : Settings.ChainsToSpeedPlant)
284   Если (ChainSettings.TargetChainName == InOldChainName)
286     Записывает в ChainSettings.TargetChainName значение InNewChainName
```

<a id="sym-68509"></a>

## FIKRetargetSpeedPlantingOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 291 · function

```
void FIKRetargetSpeedPlantingOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

Передаёт управление RegenerateChainSettings с аргументами &InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 291–296

```
295 Вызывает RegenerateChainSettings(&InParentOp)
```

<a id="sym-68510"></a>

## FIKRetargetSpeedPlantingOp::OnPlaybackReset

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 298 · function

```
void FIKRetargetSpeedPlantingOp::OnPlaybackReset()
```

AST · строки 298–304

```
300 Перебор — for (FSpeedPlantingGoalState& GoalToPlant : GoalsToPlant)
302   Вызывает GoalToPlant.Reset()
```

<a id="sym-68511"></a>

## FIKRetargetSpeedPlantingOp::AnimGraphPreUpdateMainThread

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 306 · function

```
void FIKRetargetSpeedPlantingOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

AST · строки 306–330

```
310 Если (!bIsInitialized)
312   Завершает вызов без значения
315 Объявляет — const UAnimInstance* SourceAnimInstance = SourceMeshComponent.GetAnimInstance();
316 Если (!SourceAnimInstance)
318   Завершает вызов без значения
324 Объявляет — const TMap<FName, float>& AnimCurveList = SourceAnimInstance->GetAnimationCurveList(EAnimCurveType::AttributeCurve);
325 Перебор — for (FSpeedPlantingGoalState& GoalToPlant : GoalsToPlant)
327   Объявляет — const float* SourceValue = AnimCurveList.Find(GoalToPlant.Settings->SpeedCurveName);
328   Записывает в GoalToPlant.CurrentSpeedValue значение SourceValue ? *SourceValue : GoalToPlant.CurrentSpeedValue
```

<a id="sym-68512"></a>

## FIKRetargetSpeedPlantingOp::AnimGraphEvaluateAnyThread

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 332 · function

```
void FIKRetargetSpeedPlantingOp::AnimGraphEvaluateAnyThread(FPoseContext & Output)
```

AST · строки 332–347

```
334 Если (!bIsInitialized)
336   Завершает вызов без значения
342 Перебор — for (FSpeedPlantingGoalState& GoalToPlant : GoalsToPlant)
344   Объявляет — bool bFoundCurve = false;
345   Записывает в GoalToPlant.CurrentSpeedValue значение Output.Curve.Get(GoalToPlant.Settings->SpeedCurveName, bFoundCurve, static_cast<float>(GoalToPlant.CurrentSpeedValue))
```

<a id="sym-68513"></a>

## FIKRetargetSpeedPlantingOp::GetRequiredSpeedCurves

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 349 · function

```
TArray<FName> FIKRetargetSpeedPlantingOp::GetRequiredSpeedCurves() const
```

AST · строки 349–361

```
351 Объявляет — TArray<FName> OutSpeedCurveNames;
352 Перебор — for (const FRetargetSpeedPlantingSettings& ChainToPlant : Settings.ChainsToSpeedPlant)
354   Объявляет — const FName SpeedCurveName = ChainToPlant.SpeedCurveName;
355   Если (SpeedCurveName != NAME_None)
357     Вызывает OutSpeedCurveNames.Add(SpeedCurveName)
360 Возвращает MoveTemp(OutSpeedCurveNames)
```

<a id="sym-68514"></a>

## FIKRetargetSpeedPlantingOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 367 · function

```
void FIKRetargetSpeedPlantingOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 367–394

```
374 Перебор — for (const FSpeedPlantingGoalState& GoalToPlant : GoalsToPlant)
376   Объявляет — FLinearColor Color = GoalToPlant.bIsPlanted ? FLinearColor::Red : FLinearColor::Green;
377   Если (Settings.BlendMethod == ESpeedPlantBlendMethod::MoveTowards && !GoalToPlant.bIsTrackingTarget)
379     Записывает в Color значение FLinearColor::Yellow
382   Объявляет — const FVector WorldPosition = InComponentTransform.TransformPosition(GoalToPlant.CurrentPosition);
383   Вызывает DrawWireSphere( InPDI, WorldPosition, Color, Settings.DebugDrawSize, 12, SDPG_MAX, 0.0f, 0.001f, false)
```

<a id="sym-68515"></a>

## FIKRetargetSpeedPlantingOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 396 · function

```
FText FIKRetargetSpeedPlantingOp::GetWarningMessage() const
```

AST · строки 396–417

```
399 Если (bIsInitialized)
401   Объявляет — int32 NumMissingCurves = 0;
402   Перебор — for (const FSpeedPlantingGoalState& GoalToPlant : GoalsToPlant)
404     Если (!GoalToPlant.bFoundCurveInSourceComponent && !GoalToPlant.bFoundCurveInTargetComponent)
406       Операция — NumMissingCurves++
410   Если (NumMissingCurves > 0)
412     Возвращает FText::Format(LOCTEXT("MissingSpeedCurves", "Running, but missing {0} speed curves."), FText::AsNumber(NumMissingCurves))
416 Возвращает FIKRetargetOpBase::GetWarningMessage()
```

<a id="sym-68516"></a>

## FIKRetargetSpeedPlantingOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 419 · function

```
void FIKRetargetSpeedPlantingOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.ChainsToSpeedPlant, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.ChainsToSpeedPlant, InChainName)
```

<a id="sym-68517"></a>

## FIKRetargetSpeedPlantingOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 424 · function

```
bool FIKRetargetSpeedPlantingOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.ChainsToSpeedPlant, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.ChainsToSpeedPlant, InChainName)
```

<a id="sym-68518"></a>

## FIKRetargetSpeedPlantingOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 429 · function

```
uint8 * FIKRetargetSpeedPlantingOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.ChainsToSpeedPlant, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.ChainsToSpeedPlant, InChainName)
```

<a id="sym-68519"></a>

## FIKRetargetSpeedPlantingOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 435 · function

```
void FIKRetargetSpeedPlantingOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

AST · строки 435–440

```
437 Объявляет — constexpr bool bSkipUnmappedChains = true;
438 Объявляет — constexpr bool bSkipNonIKChains = true;
439 Вызывает IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig(Settings.ChainsToSpeedPlant, InParentOp, bSkipUnmappedChains, bSkipNonIKChains)
```

<a id="sym-68520"></a>

## UIKRetargetSpeedPlantingController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 442 · function

```
FIKRetargetSpeedPlantingOpSettings UIKRetargetSpeedPlantingController::GetSettings()
```

AST · строки 442–445

```
444 Возвращает *reinterpret_cast<FIKRetargetSpeedPlantingOpSettings*>(OpSettingsToControl)
```

<a id="sym-68521"></a>

## UIKRetargetSpeedPlantingController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/SpeedPlantingOp.cpp, строка 447 · function

```
void UIKRetargetSpeedPlantingController::SetSettings(FIKRetargetSpeedPlantingOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68522"></a>

## FChainStretcher::FChainStretcher

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 13 · function

```
FChainStretcher::FChainStretcher(const FRetargetStretchChainSettings * InSettings,const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain)
```

AST · строки 13–24

```
18 Записывает в Settings значение InSettings
19 Записывает в SourceBoneChain значение &InSourceBoneChain
20 Записывает в TargetBoneChain значение &InTargetBoneChain
23 Записывает в bIsInitialized значение false
```

<a id="sym-68523"></a>

## FChainStretcher::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 26 · function

```
void FChainStretcher::Initialize(const FRetargetSkeleton & InTargetSkeleton)
```

AST · строки 26–39

```
29 Вызывает AllChildrenOfChain.Reset()
30 Вызывает InTargetSkeleton.GetChildrenIndicesRecursive(TargetBoneChain->BoneIndices[0],AllChildrenOfChain)
32 Объявляет — const TArray<int32>& IndicesToRemove = TargetBoneChain->BoneIndices;
33 Вызывает AllChildrenOfChain.RemoveAll([&IndicesToRemove](const int32& Element) { return IndicesToRemove.Contains(Element); })
38 Записывает в bIsInitialized значение true
```

<a id="sym-68524"></a>

## FChainStretcher::Initialize::__anonccab766c0102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 34 · function

```
FChainStretcher::Initialize::__anonccab766c0102(const int32& Element)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [&IndicesToRemove]
35 Возвращает IndicesToRemove.Contains(Element)
```

<a id="sym-68525"></a>

## FChainStretcher::StretchChain

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 41 · function

```
void FChainStretcher::StretchChain(const TArray<FTransform> & InSourceGlobalPose,const FRetargetSkeleton & InTargetSkeleton,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 41–94

```
46 Если (!(Settings && Settings->bEnabled))
48   Завершает вызов без значения
51 Если (!bIsInitialized)
53   Вызывает Initialize(InTargetSkeleton)
56 Объявляет — const bool bMatchingSourceLength = !FMath::IsNearlyZero(Settings->MatchSourceLength);
57 Объявляет — const bool bScalingChainLength = !FMath::IsNearlyEqual(Settings->ScaleChainLength, 1.0f);
58 Если (!bMatchingSourceLength && !bScalingChainLength)
61   Завершает вызов без значения
65 Объявляет — TArray<FTransform> AllChildrenInputLocalTransforms = InTargetSkeleton.GetLocalTransformsOfMultipleBones(AllChildrenOfChain, OutTargetGlobalPose);
68 Объявляет — const TArray<FTransform> InputTargetChainGlobal = TargetBoneChain->GetChainTransformsFromPose(OutTargetGlobalPose);
69 Объявляет — const TArray<FTransform> InputSourceChainGlobal = SourceBoneChain->GetChainTransformsFromPose(InSourceGlobalPose);
70 Объявляет — const double CurrentTargetChainLength = FResolvedBoneChain::GetChainLength(InputTargetChainGlobal);
71 Объявляет — const double CurrentSourceChainLength = FResolvedBoneChain::GetChainLength(InputSourceChainGlobal);
72 Если (FMath::IsNearlyZero(CurrentTargetChainLength))
74   Завершает вызов без значения
78 Объявляет — double TargetLengthToMatch = FMath::Lerp(CurrentTargetChainLength, CurrentSourceChainLength, Settings->MatchSourceLength);
79 Объявляет — const double MatchLengthMultiplier = TargetLengthToMatch / CurrentTargetChainLength;
82 Цикл — for (int32 ChainIndex = 1; ChainIndex < TargetBoneChain->BoneIndices.Num(); ChainIndex++)
84   Объявляет — const FVector InputBoneVectorGlobal = InputTargetChainGlobal[ChainIndex].GetLocation() - InputTargetChainGlobal[ChainIndex-1].GetLocation();
85   Объявляет — const FVector NewBoneVector = InputBoneVectorGlobal * (MatchLengthMultiplier * Settings->ScaleChainLength);
86   Объявляет — const int32 BoneIndex = TargetBoneChain->BoneIndices[ChainIndex];
87   Объявляет — const int32 ParentBoneIndex = TargetBoneChain->BoneIndices[ChainIndex-1];
88   Объявляет — const FVector NewLocation = OutTargetGlobalPose[ParentBoneIndex].GetLocation() + NewBoneVector;
89   Вызывает OutTargetGlobalPose[BoneIndex].SetLocation(NewLocation)
93 Вызывает InTargetSkeleton.UpdateGlobalTransformsOfMultipleBones(AllChildrenOfChain, AllChildrenInputLocalTransforms,OutTargetGlobalPose)
```

<a id="sym-68526"></a>

## FRetargetStretchChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 96 · function

```
bool FRetargetStretchChainSettings::operator ==(const FRetargetStretchChainSettings & Other) const
```

AST · строки 96–101

```
98 Возвращает bEnabled == Other.bEnabled && FMath::IsNearlyEqualByULP(MatchSourceLength,Other.MatchSourceLength) && FMath::IsNearlyEqualByULP(ScaleChainLength, Other.ScaleChainLength)
```

<a id="sym-68527"></a>

## FIKRetargetStretchChainOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 103 · function

```
const UClass * FIKRetargetStretchChainOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetStretchChainController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает UIKRetargetStretchChainController::StaticClass()
```

<a id="sym-68528"></a>

## FIKRetargetStretchChainOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 108 · function

```
void FIKRetargetStretchChainOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 108–113

```
111 Объявляет — const FIKRetargetStretchChainOpSettings* NewSettings = reinterpret_cast<const FIKRetargetStretchChainOpSettings*>(InSettingsToCopyFrom);
112 Вызывает IKRetargetOpUtils::CopyChainSettingsAtRuntime(NewSettings->ChainsToStretch, ChainsToStretch)
```

<a id="sym-68529"></a>

## FIKRetargetStretchChainOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 115 · function

```
bool FIKRetargetStretchChainOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 115–159

```
122 Записывает в bIsInitialized значение false
124 Вызывает ChainStretchers.Reset()
127 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
128 Перебор — for (const FRetargetStretchChainSettings& ChainSettings : Settings.ChainsToStretch)
130   Объявляет — const FResolvedBoneChain* TargetBoneChain = BoneChains.GetResolvedBoneChainByName( ChainSettings.TargetChainName, ERetargetSourceOrTarget::Target, Settings.IKRigAsset);
134   Если (TargetBoneChain == nullptr)
136     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("ChainStretchOpMissingChain", "Chain Stretch Op: chain data is out of sync with IK Rig. Missing target chain, '{0}."), FText::FromName(ChainSettings.TargetChainName)))
139     Переходит к следующей итерации — continue;
143   Объявляет — const FName SourceChainName = ChainMapping.GetChainMappedTo(ChainSettings.TargetChainName, ERetargetSourceOrTarget::Target);
144   Объявляет — const FResolvedBoneChain* SourceBoneChain = BoneChains.GetResolvedBoneChainByName(SourceChainName, ERetargetSourceOrTarget::Source);
145   Если (SourceBoneChain == nullptr)
147     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("ChainStretchOpMissingSource", "Chain Stretch Op: missing source chain. Cannot stretch a target chain without a source chain, '{0}."), FText::FromName(ChainSettings.TargetChainName)))
150     Переходит к следующей итерации — continue;
154   Вызывает ChainStretchers.Emplace(&ChainSettings, *SourceBoneChain, *TargetBoneChain)
157 Записывает в bIsInitialized значение true
158 Возвращает true
```

<a id="sym-68530"></a>

## FIKRetargetStretchChainOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 161 · function

```
void FIKRetargetStretchChainOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 161–172

```
167 Объявляет — const FTargetSkeleton& TargetSkeleton = InProcessor.GetTargetSkeleton();
168 Перебор — for (FChainStretcher& ChainStretcher : ChainStretchers)
170   Вызывает ChainStretcher.StretchChain(InSourceGlobalPose, TargetSkeleton, OutTargetGlobalPose)
```

<a id="sym-68531"></a>

## FIKRetargetStretchChainOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 174 · function

```
void FIKRetargetStretchChainOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

AST · строки 174–184

```
177 Объявляет — const UIKRigDefinition* SourceIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Source);
178 Объявляет — const UIKRigDefinition* TargetIKRig = InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Target);
179 Вызывает ApplyIKRigs(SourceIKRig, TargetIKRig)
182 Объявляет — static bool bForceRemap = true;
183 Вызывает ChainMapping.AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
```

<a id="sym-68532"></a>

## FIKRetargetStretchChainOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 186 · function

```
void FIKRetargetStretchChainOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

AST · строки 186–201

```
192 Объявляет — const bool bAssignedSource = SourceOrTarget == ERetargetSourceOrTarget::Source;
193 Объявляет — const UIKRigDefinition* SourceIKRig = bAssignedSource ? InIKRig : ChainMapping.GetIKRig(ERetargetSourceOrTarget::Source);
194 Объявляет — const bool bAssignedTarget = SourceOrTarget == ERetargetSourceOrTarget::Target;
195 Объявляет — const UIKRigDefinition* TargetIKRig = bAssignedTarget ? InIKRig : ChainMapping.GetIKRig(ERetargetSourceOrTarget::Target);
196 Вызывает ApplyIKRigs(SourceIKRig, TargetIKRig)
199 Объявляет — static bool bForceRemap = false;
200 Вызывает ChainMapping.AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
```

<a id="sym-68533"></a>

## FIKRetargetStretchChainOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 203 · function

```
FIKRetargetOpSettingsBase * FIKRetargetStretchChainOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 203–206

```
205 Возвращает &Settings
```

<a id="sym-68534"></a>

## FIKRetargetStretchChainOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 208 · function

```
const UScriptStruct * FIKRetargetStretchChainOp::GetSettingsType() const
```

Возвращает результат FIKRetargetStretchChainOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает FIKRetargetStretchChainOpSettings::StaticStruct()
```

<a id="sym-68535"></a>

## FIKRetargetStretchChainOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 213 · function

```
const UScriptStruct * FIKRetargetStretchChainOp::GetType() const
```

Возвращает результат FIKRetargetStretchChainOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает FIKRetargetStretchChainOp::StaticStruct()
```

<a id="sym-68536"></a>

## FIKRetargetStretchChainOp::GetCustomTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 218 · function

```
const UIKRigDefinition * FIKRetargetStretchChainOp::GetCustomTargetIKRig() const
```

AST · строки 218–221

```
220 Возвращает Settings.IKRigAsset
```

<a id="sym-68537"></a>

## FIKRetargetStretchChainOp::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 223 · function

```
FRetargetChainMapping * FIKRetargetStretchChainOp::GetChainMapping()
```

Применяет унарный оператор & к ChainMapping и возвращает результат.

AST · строки 223–226

```
225 Возвращает &ChainMapping
```

<a id="sym-68538"></a>

## FIKRetargetStretchChainOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 228 · function

```
void FIKRetargetStretchChainOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

AST · строки 228–237

```
230 Перебор — for (FRetargetStretchChainSettings& ChainSettings : Settings.ChainsToStretch)
232   Если (ChainSettings.TargetChainName == InOldChainName)
234     Записывает в ChainSettings.TargetChainName значение InNewChainName
```

<a id="sym-68539"></a>

## FIKRetargetStretchChainOp::OnReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 239 · function

```
void FIKRetargetStretchChainOp::OnReinitPropertyEdited(const FPropertyChangedEvent * InPropertyChangedEvent)
```

AST · строки 239–244

```
241 Объявляет — const UIKRigDefinition* SourceIKRig = ChainMapping.GetIKRig(ERetargetSourceOrTarget::Source);
242 Объявляет — const UIKRigDefinition* TargetIKRig = Settings.IKRigAsset;
243 Вызывает ApplyIKRigs(SourceIKRig, TargetIKRig)
```

<a id="sym-68540"></a>

## FIKRetargetStretchChainOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 247 · function

```
FText FIKRetargetStretchChainOp::GetWarningMessage() const
```

AST · строки 247–255

```
249 Если (!bIsInitialized && Settings.ChainsToStretch.IsEmpty())
251   Возвращает LOCTEXT("NoChainsAssigned", "Not initialized. No chains assigned.")
254 Возвращает FIKRetargetOpBase::GetWarningMessage()
```

<a id="sym-68541"></a>

## FIKRetargetStretchChainOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 257 · function

```
void FIKRetargetStretchChainOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.ChainsToStretch, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.ChainsToStretch, InChainName)
```

<a id="sym-68542"></a>

## FIKRetargetStretchChainOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 262 · function

```
bool FIKRetargetStretchChainOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.ChainsToStretch, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.ChainsToStretch, InChainName)
```

<a id="sym-68543"></a>

## FIKRetargetStretchChainOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 267 · function

```
uint8 * FIKRetargetStretchChainOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.ChainsToStretch, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.ChainsToStretch, InChainName)
```

<a id="sym-68544"></a>

## FIKRetargetStretchChainOp::ApplyIKRigs

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 273 · function

```
void FIKRetargetStretchChainOp::ApplyIKRigs(const UIKRigDefinition * InSourceIKRig,const UIKRigDefinition * InTargetIKRig)
```

AST · строки 273–319

```
276 Записывает в Settings.IKRigAsset значение InTargetIKRig
279 Вызывает ChainMapping.ReinitializeWithIKRigs(InSourceIKRig, InTargetIKRig)
282 Если (!ChainMapping.IsReady())
285   Завершает вызов без значения
289 Объявляет — const TArray<FBoneChain>& AllTargetChains = Settings.IKRigAsset->GetRetargetChains();
290 Объявляет — TArray<FName> RequiredTargetChains;
291 Перебор — for (const FBoneChain& ChainToRetarget : AllTargetChains)
293   Вызывает RequiredTargetChains.Add(ChainToRetarget.ChainName)
297 Вызывает Settings.ChainsToStretch.RemoveAll([&RequiredTargetChains](const FRetargetStretchChainSettings& InChainSettings) { return !RequiredTargetChains.Contains(InChainSettings.TargetChainName); })
303 Перебор — for (const FName RequiredTargetChain : RequiredTargetChains)
305   Объявляет — bool bFound = false;
306   Перебор — for (const FRetargetStretchChainSettings& ChainToStretch : Settings.ChainsToStretch)
308     Если (ChainToStretch.TargetChainName == RequiredTargetChain)
310       Записывает в bFound значение true
311       Выходит из ближайшего цикла или switch — break;
314   Если (!bFound)
316     Вызывает Settings.ChainsToStretch.Emplace(RequiredTargetChain)
```

<a id="sym-68545"></a>

## FIKRetargetStretchChainOp::ApplyIKRigs::__anonccab766c0202

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 298 · function

```
FIKRetargetStretchChainOp::ApplyIKRigs::__anonccab766c0202(const FRetargetStretchChainSettings& InChainSettings)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [&RequiredTargetChains]
299 Возвращает !RequiredTargetChains.Contains(InChainSettings.TargetChainName)
```

<a id="sym-68546"></a>

## UIKRetargetStretchChainController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 321 · function

```
FIKRetargetStretchChainOpSettings UIKRetargetStretchChainController::GetSettings()
```

AST · строки 321–324

```
323 Возвращает *reinterpret_cast<FIKRetargetStretchChainOpSettings*>(OpSettingsToControl)
```

<a id="sym-68547"></a>

## UIKRetargetStretchChainController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StretchChainOp.cpp, строка 326 · function

```
void UIKRetargetStretchChainController::SetSettings(FIKRetargetStretchChainOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68548"></a>

## FRetargetStrideWarpChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 22 · function

```
bool FRetargetStrideWarpChainSettings::operator ==(const FRetargetStrideWarpChainSettings & Other) const
```

Результат определяет оператор == для левого операнда EnableStrideWarping и правого операнда Other.EnableStrideWarping.

AST · строки 22–25

```
24 Возвращает EnableStrideWarping == Other.EnableStrideWarping
```

<a id="sym-68549"></a>

## FIKRetargetStrideWarpingOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 27 · function

```
const UClass * FIKRetargetStrideWarpingOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetStrideWarpingController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UIKRetargetStrideWarpingController::StaticClass()
```

<a id="sym-68550"></a>

## FIKRetargetStrideWarpingOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 32 · function

```
void FIKRetargetStrideWarpingOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 32–45

```
35 Объявляет — const TArray<FName> PropertiesToIgnore = {GET_MEMBER_NAME_CHECKED(FIKRetargetStrideWarpingOpSettings, ChainSettings)};
36 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetStrideWarpingOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
43 Объявляет — const FIKRetargetStrideWarpingOpSettings* NewSettings = reinterpret_cast<const FIKRetargetStrideWarpingOpSettings*>(InSettingsToCopyFrom);
44 Вызывает IKRetargetOpUtils::CopyChainSettingsAtRuntime(NewSettings->ChainSettings, ChainSettings)
```

<a id="sym-68551"></a>

## FIKRetargetStrideWarpingOpSettings::GetAxisVector

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 47 · function

```
FVector FIKRetargetStrideWarpingOpSettings::GetAxisVector(const EBasicAxis & Axis)
```

AST · строки 47–67

```
49 Выбор ветви — switch (Axis)
51   Ветка EBasicAxis::X
52     Возвращает FVector::XAxisVector
53   Ветка EBasicAxis::Y
54     Возвращает FVector::YAxisVector
55   Ветка EBasicAxis::Z
56     Возвращает FVector::ZAxisVector
57   Ветка EBasicAxis::NegX
58     Возвращает -FVector::XAxisVector
59   Ветка EBasicAxis::NegY
60     Возвращает -FVector::YAxisVector
61   Ветка EBasicAxis::NegZ
62     Возвращает -FVector::ZAxisVector
63   Ветка default
64     Вызывает checkNoEntry()
65     Возвращает FVector::ZeroVector
```

<a id="sym-68552"></a>

## FIKRetargetStrideWarpingOpSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 69 · function

```
bool FIKRetargetStrideWarpingOpSettings::operator ==(const FIKRetargetStrideWarpingOpSettings & Other) const
```

AST · строки 69–77

```
71 Возвращает DirectionSource == Other.DirectionSource && ForwardDirection == Other.ForwardDirection && DirectionChain == Other.DirectionChain && FMath::IsNearlyEqualByULP(WarpForwards, Other.WarpForwards) && FMath::IsNearlyEqualByULP(SidewaysOffset, Other.SidewaysOffset) && FMath::IsNearlyEqualByULP(WarpSplay, Other.WarpSplay)
```

<a id="sym-68553"></a>

## FIKRetargetStrideWarpingOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 79 · function

```
void FIKRetargetStrideWarpingOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

AST · строки 79–87

```
81 Вызывает FIKRetargetOpSettingsBase::PostLoad(InVersion)
83 Если (InVersion < FIKRigObjectVersion::AddedDebugDrawTogglePerOp)
85   Записывает в bDebugDraw значение bEnableDebugDraw_DEPRECATED
```

<a id="sym-68554"></a>

## FIKRetargetStrideWarpingOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 89 · function

```
bool FIKRetargetStrideWarpingOpSettings::Serialize(FArchive & Ar)
```

Возвращает результат SerializeOpWithVersion с аргументами Ar, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает SerializeOpWithVersion(Ar, *this)
```

<a id="sym-68555"></a>

## FIKRetargetStrideWarpingOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 94 · function

```
bool FIKRetargetStrideWarpingOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 94–176

```
101 Записывает в bIsInitialized значение false
102 Вызывает GoalsToWarp.Reset()
105 Если (!ensure(InParentOp))
107   Возвращает false
111 Объявляет — const FIKRetargetRunIKRigOp* ParentOp = reinterpret_cast<const FIKRetargetRunIKRigOp*>(InParentOp);
112 Если (ParentOp->Settings.IKRigAsset == nullptr)
114   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingIKRig", "{0}, is missing an IK rig. No chains can be retargeted. "), FText::FromName(GetName())))
116   Возвращает false
120 Записывает в TargetIKRig значение ParentOp->Settings.IKRigAsset
122 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
123 Объявляет — const FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
124 Объявляет — const TArray<FTransform>& TargetGlobalRetargetPose = InTargetSkeleton.RetargetPoses.GetGlobalRetargetPose();
125 Перебор — for (const FRetargetStrideWarpChainSettings& ChainSettings : Settings.ChainSettings)
127   Если (!ChainSettings.EnableStrideWarping)
129     Переходит к следующей итерации — continue;
132   Объявляет — const FResolvedBoneChain* TargetBoneChain = BoneChains.GetResolvedBoneChainByName( ChainSettings.TargetChainName, ERetargetSourceOrTarget::Target, TargetIKRig);
136   Если (TargetBoneChain == nullptr)
138     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("StrideWarpingMissingChain", "Stride Warping Op: chain data is out of sync with IK Rig. Missing target chain, '{0}."), FText::FromName(ChainSettings.TargetChainName)))
141     Переходит к следующей итерации — continue;
144   Если (TargetBoneChain->IKGoalName == NAME_None)
146     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("StrideWarpingChainWithNoGoal", "Stride Warping Op: specified chain does not have an IK goal. Cannot stride warp, '{0}."), FText::FromName(ChainSettings.TargetChainName)))
149     Переходит к следующей итерации — continue;
152   Объявляет — const FIKRigGoal* Goal = GoalContainer.FindGoalByName(TargetBoneChain->IKGoalName);
153   Если (Goal == nullptr)
155     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("StrideWarpingRigWithNoGoal", "Stride Warping Op: target chain references a goal that is not present in the IK Rig, '{0}."), FText::FromName(TargetBoneChain->IKGoalName)))
158     Переходит к следующей итерации — continue;
161   Объявляет — const int32 GoalBoneIndex = InTargetSkeleton.FindBoneIndexByName(Goal->BoneName);
162   Если (GoalBoneIndex == INDEX_NONE)
164     Вызывает InLog.LogWarning( FText::Format( LOCTEXT("StrideWarpingMissingBone", "Stride Warping Op: IK goal, '{0}' references missing bone, '{1}'."), FText::FromName(TargetBoneChain->IKGoalName), FText::FromName(Goal->BoneName)))
167     Переходит к следующей итерации — continue;
171   Вызывает GoalsToWarp.Emplace(Goal->Name, TargetGlobalRetargetPose[GoalBoneIndex], ChainSettings)
174 Записывает в bIsInitialized значение !GoalsToWarp.IsEmpty()
175 Возвращает bIsInitialized
```

<a id="sym-68556"></a>

## FIKRetargetStrideWarpingOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 178 · function

```
void FIKRetargetStrideWarpingOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 178–370

```
184 Если (InProcessor.IsIKForcedOff())
186   Завершает вызов без значения
189 Объявляет — auto ConvertForwardVectorsToRotation = [](FVector& ForwardOrig, FVector& ForwardCurrent) -> FQuat { // project on floor (we only want Yaw) and normalize ForwardOrig.Z = 0.0f; ForwardCurrent.Z = 0.0f; ForwardOrig.Normalize(); ForwardCurrent.Normalize(); // rotate from orig facing direction to current return FQuat::FindBetweenNormals(ForwardOrig, ForwardCurrent); };
201 Объявляет — FVector InitialBodyPosition;
202 Объявляет — FVector CurrentBodyPosition;
203 Объявляет — FQuat CurrentRotation;
206 Выбор ветви — switch(Settings.DirectionSource)
208   Ветка EWarpingDirectionSource::Goals
210     Объявляет — TArray<FVector> InitialPoints;
211     Объявляет — TArray<FVector> CurrentPoints;
214     Объявляет — const FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
215     Перебор — for (const FStrideWarpGoalData& GoalToWarp : GoalsToWarp)
217       Объявляет — const FIKRigGoal* Goal = GoalContainer.FindGoalByName(GoalToWarp.IKRigGoalName);
218       Если (!Goal)
220         Переходит к следующей итерации — continue;
222       Объявляет — FVector A = GoalToWarp.GlobalRefPoseOfGoalBone.GetLocation();
223       Объявляет — FVector B = Goal->Position;
226       Записывает в A.Z значение 0.0f
227       Записывает в B.Z значение 0.0f
229       Вызывает InitialPoints.Add(A)
230       Вызывает CurrentPoints.Add(B)
234     Записывает в CurrentRotation значение GetRotationFromDeformedPoints( InitialPoints, CurrentPoints, InitialBodyPosition, CurrentBodyPosition)
240     Выходит из ближайшего цикла или switch — break;
242   Ветка EWarpingDirectionSource::Chain
245     Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
246     Объявляет — const FResolvedBoneChain* Chain = BoneChains.GetResolvedBoneChainByName(Settings.DirectionChain, ERetargetSourceOrTarget::Target, TargetIKRig);
247     Если (!Chain)
249       Завершает вызов без значения
252     Объявляет — const TArray<FTransform>& InitialChainTransforms = Chain->RefPoseGlobalTransforms;
253     Объявляет — const TArray<FTransform> CurrentChainTransforms = Chain->GetChainTransformsFromPose(OutTargetGlobalPose);
254     Если (!ensure(!InitialChainTransforms.IsEmpty()))
256       Завершает вызов без значения
260     Записывает в InitialBodyPosition значение FVector::ZeroVector
261     Записывает в CurrentBodyPosition значение FVector::ZeroVector
262     Цикл — for (int32 TransformIndex=0; TransformIndex<InitialChainTransforms.Num(); ++TransformIndex)
264       Обновляет InitialBodyPosition операцией += с InitialChainTransforms[TransformIndex].GetTranslation()
265       Обновляет CurrentBodyPosition операцией += с CurrentChainTransforms[TransformIndex].GetTranslation()
267     Объявляет — const float InvNum = 1.0f / static_cast<float>(InitialChainTransforms.Num());
268     Обновляет InitialBodyPosition операцией *= с InvNum
269     Обновляет CurrentBodyPosition операцией *= с InvNum
272     Объявляет — FVector ForwardOrig;
273     Объявляет — FVector ForwardCurrent;
276     Если (InitialChainTransforms.Num() == 1)
279       Объявляет — const FQuat DeltaRotation = InitialChainTransforms[0].GetRotation() * CurrentChainTransforms[0].GetRotation().Inverse();
280       Записывает в ForwardOrig значение Settings.GetAxisVector(Settings.ForwardDirection)
281       Записывает в ForwardCurrent значение DeltaRotation.RotateVector(ForwardOrig)
283     Иначе
286       Записывает в ForwardOrig значение InitialChainTransforms.Last().GetTranslation() - InitialChainTransforms[0].GetTranslation()
287       Записывает в ForwardCurrent значение CurrentChainTransforms.Last().GetTranslation() - CurrentChainTransforms[0].GetTranslation()
291     Записывает в CurrentRotation значение ConvertForwardVectorsToRotation(ForwardOrig, ForwardCurrent)
292     Выходит из ближайшего цикла или switch — break;
294   Ветка EWarpingDirectionSource::RootBone
296     Объявляет — const FTargetSkeleton& TargetSkeleton = InProcessor.GetTargetSkeleton();
297     Объявляет — const TArray<FTransform>& TargetRetargetPose = TargetSkeleton.RetargetPoses.GetGlobalRetargetPose();
299     Записывает в InitialBodyPosition значение TargetRetargetPose[0].GetTranslation()
300     Записывает в CurrentBodyPosition значение TargetSkeleton.OutputGlobalPose[0].GetTranslation()
303     Объявляет — const FQuat DeltaRotation = TargetRetargetPose[0].GetRotation() * TargetSkeleton.OutputGlobalPose[0].GetRotation().Inverse();
304     Объявляет — FVector ForwardOrig = Settings.GetAxisVector(Settings.ForwardDirection);
305     Объявляет — FVector ForwardCurrent = DeltaRotation.RotateVector(ForwardOrig);
308     Записывает в CurrentRotation значение ConvertForwardVectorsToRotation(ForwardOrig, ForwardCurrent)
309     Выходит из ближайшего цикла или switch — break;
311   Ветка default
313     Вызывает checkNoEntry()
314     Завершает вызов без значения
318 Объявляет — FTransform CurrentBodyTransform = FTransform(CurrentRotation, CurrentBodyPosition);
319 Объявляет — FTransform InitialBodyTransform = FTransform(FQuat::Identity, InitialBodyPosition);
320 Объявляет — FVector Fwd = CurrentBodyTransform.TransformVector(Settings.GetAxisVector(Settings.ForwardDirection));
321 Объявляет — FVector Side = FVector::CrossProduct(Fwd, FVector::ZAxisVector);
322 Объявляет — FVector SideOrig = FVector::CrossProduct(Settings.GetAxisVector(Settings.ForwardDirection), FVector::ZAxisVector);
325 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
326 Перебор — for (FStrideWarpGoalData& GoalToWarp : GoalsToWarp)
329   Объявляет — FIKRigGoal* Goal = GoalContainer.FindGoalByName(GoalToWarp.IKRigGoalName);
330   Если (!Goal)
332     Переходит к следующей итерации — continue;
336   Объявляет — const FVector& InitialPosition = GoalToWarp.GlobalRefPoseOfGoalBone.GetLocation();
338   Объявляет — FVector WarpedPosition = Goal->Position;
341   Объявляет — const FVector InitialGoalInOrigSpace = InitialBodyTransform.InverseTransformPosition(InitialPosition);
342   Объявляет — const FVector IntialGoalInCurrentSpace = CurrentBodyTransform.TransformPosition(InitialGoalInOrigSpace);
343   Объявляет — const FPlane FwdPlane(IntialGoalInCurrentSpace, Fwd);
344   Объявляет — const FVector GoalProjOnFwdPlane = FwdPlane.PointPlaneProject(Goal->Position, FwdPlane);
345   Записывает в WarpedPosition значение GoalProjOnFwdPlane + ((WarpedPosition - GoalProjOnFwdPlane) * Settings.WarpForwards)
349   Объявляет — float GoalSideMultiplier = static_cast<float>(FVector::DotProduct(InitialPosition.GetSafeNormal(), SideOrig));
351   Обновляет WarpedPosition операцией += с Side * Settings.SidewaysOffset * GoalSideMultiplier
354   Объявляет — FVector SplayOrigin = CurrentBodyPosition;
355   Записывает в SplayOrigin.Z значение WarpedPosition.Z
356   Записывает в WarpedPosition значение SplayOrigin + (WarpedPosition - SplayOrigin) * Settings.WarpSplay
359   Объявляет — const float Alpha = GoalToWarp.Settings->Alpha * Settings.Alpha;
360   Записывает в Goal->Position значение FMath::Lerp(Goal->Position, WarpedPosition, Alpha)
363   Записывает в Goal->PositionSpace значение EIKRigGoalSpace::Component
366 Ветка препроцессора — #if WITH_EDITOR
367   Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
368   Записывает в DebugStrideWarpingFrame значение CurrentBodyTransform
```

<a id="sym-68557"></a>

## FIKRetargetStrideWarpingOp::Run::__anonad73d78f0102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 190 · function

```
FQuat FIKRetargetStrideWarpingOp::Run::__anonad73d78f0102(FVector& ForwardOrig, FVector& ForwardCurrent)
```

Лямбда AST · строки 190–198

```
189 Захват лямбды — []
192 Записывает в ForwardOrig.Z значение 0.0f
193 Записывает в ForwardCurrent.Z значение 0.0f
194 Вызывает ForwardOrig.Normalize()
195 Вызывает ForwardCurrent.Normalize()
197 Возвращает FQuat::FindBetweenNormals(ForwardOrig, ForwardCurrent)
```

<a id="sym-68558"></a>

## FIKRetargetStrideWarpingOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 372 · function

```
void FIKRetargetStrideWarpingOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68559"></a>

## FIKRetargetStrideWarpingOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 377 · function

```
void FIKRetargetStrideWarpingOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

Передаёт управление RegenerateChainSettings с аргументами InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 377–383

```
382 Вызывает RegenerateChainSettings(InParentOp)
```

<a id="sym-68560"></a>

## FIKRetargetStrideWarpingOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 385 · function

```
FIKRetargetOpSettingsBase * FIKRetargetStrideWarpingOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 385–388

```
387 Возвращает &Settings
```

<a id="sym-68561"></a>

## FIKRetargetStrideWarpingOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 390 · function

```
const UScriptStruct * FIKRetargetStrideWarpingOp::GetSettingsType() const
```

Возвращает результат FIKRetargetStrideWarpingOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает FIKRetargetStrideWarpingOpSettings::StaticStruct()
```

<a id="sym-68562"></a>

## FIKRetargetStrideWarpingOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 395 · function

```
const UScriptStruct * FIKRetargetStrideWarpingOp::GetType() const
```

Возвращает результат FIKRetargetStrideWarpingOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает FIKRetargetStrideWarpingOp::StaticStruct()
```

<a id="sym-68563"></a>

## FIKRetargetStrideWarpingOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 400 · function

```
const UScriptStruct * FIKRetargetStrideWarpingOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-68564"></a>

## FIKRetargetStrideWarpingOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 405 · function

```
void FIKRetargetStrideWarpingOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

AST · строки 405–414

```
407 Перебор — for (FRetargetStrideWarpChainSettings& ChainSettings : Settings.ChainSettings)
409   Если (ChainSettings.TargetChainName == InOldChainName)
411     Записывает в ChainSettings.TargetChainName значение InNewChainName
```

<a id="sym-68565"></a>

## FIKRetargetStrideWarpingOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 416 · function

```
void FIKRetargetStrideWarpingOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

Передаёт управление RegenerateChainSettings с аргументами &InParentOp. Сам вызов записан как отдельная инструкция.

AST · строки 416–421

```
420 Вызывает RegenerateChainSettings(&InParentOp)
```

<a id="sym-68566"></a>

## FIKRetargetStrideWarpingOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 427 · function

```
void FIKRetargetStrideWarpingOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 427–444

```
434 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
436 Объявляет — FTransform WarpingFrame = DebugStrideWarpingFrame * InComponentTransform;
437 Вызывает DrawCoordinateSystem( InPDI, WarpingFrame.GetLocation(), WarpingFrame.GetRotation().Rotator(), static_cast<float>(Settings.DebugDrawSize * InComponentScale), SDPG_World, static_cast<float>(Settings.DebugDrawThickness * InComponentScale))
```

<a id="sym-68567"></a>

## FIKRetargetStrideWarpingOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 446 · function

```
void FIKRetargetStrideWarpingOp::ResetChainSettingsToDefault(const FName & InChainName)
```

Передаёт управление IKRetargetOpUtils::ResetChainSettingsToDefault с аргументами Settings.ChainSettings, InChainName. Сам вызов записан как отдельная инструкция.

AST · строки 446–449

```
448 Вызывает IKRetargetOpUtils::ResetChainSettingsToDefault(Settings.ChainSettings, InChainName)
```

<a id="sym-68568"></a>

## FIKRetargetStrideWarpingOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 451 · function

```
bool FIKRetargetStrideWarpingOp::AreChainSettingsAtDefault(const FName & InChainName)
```

Возвращает результат IKRetargetOpUtils::AreChainSettingsAtDefault с аргументами Settings.ChainSettings, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает IKRetargetOpUtils::AreChainSettingsAtDefault(Settings.ChainSettings, InChainName)
```

<a id="sym-68569"></a>

## FIKRetargetStrideWarpingOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 456 · function

```
uint8 * FIKRetargetStrideWarpingOp::GetChainSettingsMemory(const FName InChainName)
```

Возвращает результат IKRetargetOpUtils::GetChainSettingsMemory с аргументами Settings.ChainSettings, InChainName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает IKRetargetOpUtils::GetChainSettingsMemory(Settings.ChainSettings, InChainName)
```

<a id="sym-68570"></a>

## FIKRetargetStrideWarpingOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 462 · function

```
void FIKRetargetStrideWarpingOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

AST · строки 462–502

```
464 Объявляет — const FIKRetargetRunIKRigOp* ParentOp = reinterpret_cast<const FIKRetargetRunIKRigOp*>(InParentOp);
465 Если (!ensure(ParentOp))
467   Завершает вызов без значения
471 Объявляет — const TArray<FName> RequiredTargetChains = ParentOp->GetRequiredTargetChains();
472 Если (RequiredTargetChains.IsEmpty())
476   Завершает вызов без значения
480 Вызывает Settings.ChainSettings.RemoveAll([&RequiredTargetChains](const FRetargetStrideWarpChainSettings& InChainSettings) { return !RequiredTargetChains.Contains(InChainSettings.TargetChainName); })
486 Перебор — for (FName RequiredTargetChain : RequiredTargetChains)
488   Объявляет — bool bFound = false;
489   Перебор — for (const FRetargetStrideWarpChainSettings& ChainToStrideWarp : Settings.ChainSettings)
491     Если (ChainToStrideWarp.TargetChainName == RequiredTargetChain)
493       Записывает в bFound значение true
494       Выходит из ближайшего цикла или switch — break;
497   Если (!bFound)
499     Вызывает Settings.ChainSettings.Emplace(RequiredTargetChain)
```

<a id="sym-68571"></a>

## FIKRetargetStrideWarpingOp::RegenerateChainSettings::__anonad73d78f0202

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 481 · function

```
FIKRetargetStrideWarpingOp::RegenerateChainSettings::__anonad73d78f0202(const FRetargetStrideWarpChainSettings& InChainSettings)
```

Лямбда AST · строки 481–483

```
480 Захват лямбды — [&RequiredTargetChains]
482 Возвращает !RequiredTargetChains.Contains(InChainSettings.TargetChainName)
```

<a id="sym-68572"></a>

## UIKRetargetStrideWarpingController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 504 · function

```
FIKRetargetStrideWarpingOpSettings UIKRetargetStrideWarpingController::GetSettings()
```

AST · строки 504–507

```
506 Возвращает *reinterpret_cast<FIKRetargetStrideWarpingOpSettings*>(OpSettingsToControl)
```

<a id="sym-68573"></a>

## UIKRetargetStrideWarpingController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/StrideWarpingOp.cpp, строка 509 · function

```
void UIKRetargetStrideWarpingController::SetSettings(FIKRetargetStrideWarpingOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68574"></a>

## FIKRetargetWeaponGoalsOpSettings::FIKRetargetWeaponGoalsOpSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 16 · function

```
FIKRetargetWeaponGoalsOpSettings::FIKRetargetWeaponGoalsOpSettings()
```

AST · строки 16–28

```
19 Записывает в LeftWeaponBone.BoneName значение FName("weapon_l")
20 Записывает в RightWeaponBone.BoneName значение FName("weapon_r")
21 Записывает в LeftHandAttachBone.BoneName значение FName("hand_attach_l")
22 Записывает в RightHandAttachBone.BoneName значение FName("hand_attach_r")
23 Записывает в LeftHandBone.BoneName значение FName("hand_l")
24 Записывает в RightHandBone.BoneName значение FName("hand_r")
25 Записывает в IKHandLeftBone.BoneName значение FName("ik_hand_l")
26 Записывает в IKHandRightBone.BoneName значение FName("ik_hand_r")
27 Записывает в IKHandGun.BoneName значение FName("ik_hand_gun")
```

<a id="sym-68575"></a>

## FIKRetargetWeaponGoalsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 30 · function

```
const UClass * FIKRetargetWeaponGoalsOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetWeaponGoalsOpController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UIKRetargetWeaponGoalsOpController::StaticClass()
```

<a id="sym-68576"></a>

## FIKRetargetWeaponGoalsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 35 · function

```
void FIKRetargetWeaponGoalsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 35–53

```
38 Объявляет — const TArray<FName> PropertiesToIgnore = { GET_MEMBER_NAME_CHECKED(FIKRetargetWeaponGoalsOpSettings, LeftWeaponBone), GET_MEMBER_NAME_CHECKED(FIKRetargetWeaponGoalsOpSettings, RightWeaponBone), GET_MEMBER_NAME_CHECKED(FIKRetargetWeaponGoalsOpSettings, LeftHandAttachBone), GET_MEMBER_NAME_CHECKED(FIKRetargetWeaponGoalsOpSettings, RightHandAttachBone), GET_MEMBER_NAME_CHECKED(FIKRetargetWeaponGoalsOpSettings, LeftHandBone), GET_MEMBER_NAME_CHECKED(FIKRetargetWeaponGoalsOpSettings, RightHandBone), GET_MEMBER_NAME_CHECKED(FIKRetargetWeaponGoalsOpSettings, IKHandLeftBone), GET_MEMBER_NAME_CHECKED(FIKRetargetWeaponGoalsOpSettings, IKHandRightBone), GET_MEMBER_NAME_CHECKED(FIKRetargetWeaponGoalsOpSettings, IKHandGun)};
48 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetWeaponGoalsOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-68577"></a>

## FIKRetargetWeaponGoalOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 55 · function

```
bool FIKRetargetWeaponGoalOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 55–123

```
62 Записывает в bIsInitialized значение true
65 Записывает в BoneIndices[(int32)ERetargetWeaponBone::LeftWeapon] значение InTargetSkeleton.FindBoneIndexByName(Settings.LeftWeaponBone.BoneName)
66 Записывает в BoneIndices[(int32)ERetargetWeaponBone::RightWeapon] значение InTargetSkeleton.FindBoneIndexByName(Settings.RightWeaponBone.BoneName)
67 Записывает в BoneIndices[(int32)ERetargetWeaponBone::LeftHandAttach] значение InTargetSkeleton.FindBoneIndexByName(Settings.LeftHandAttachBone.BoneName)
68 Записывает в BoneIndices[(int32)ERetargetWeaponBone::RightHandAttach] значение InTargetSkeleton.FindBoneIndexByName(Settings.RightHandAttachBone.BoneName)
69 Записывает в BoneIndices[(int32)ERetargetWeaponBone::LeftHand] значение InTargetSkeleton.FindBoneIndexByName(Settings.LeftHandBone.BoneName)
70 Записывает в BoneIndices[(int32)ERetargetWeaponBone::RightHand] значение InTargetSkeleton.FindBoneIndexByName(Settings.RightHandBone.BoneName)
71 Записывает в BoneIndices[(int32)ERetargetWeaponBone::IKHandLeft] значение InTargetSkeleton.FindBoneIndexByName(Settings.IKHandLeftBone.BoneName)
72 Записывает в BoneIndices[(int32)ERetargetWeaponBone::IKHandRight] значение InTargetSkeleton.FindBoneIndexByName(Settings.IKHandRightBone.BoneName)
73 Записывает в BoneIndices[(int32)ERetargetWeaponBone::HandGun] значение InTargetSkeleton.FindBoneIndexByName(Settings.IKHandGun.BoneName)
76 Если (!Settings.bSuppressMissingBoneWarnings)
78   Объявляет — const UEnum* WeaponBoneEnum = StaticEnum<ERetargetWeaponBone>();
79   Вызывает check(WeaponBoneEnum)
81   Цикл — for (int32 Index = 0; Index < (int32)ERetargetWeaponBone::Count; ++Index)
83     Если (BoneIndices[Index] == INDEX_NONE)
85       Объявляет — FText BoneEnumName = WeaponBoneEnum->GetDisplayNameTextByIndex(Index);
86       Объявляет — FText ErrorMsg = FText::Format(LOCTEXT("WeaponGoalOpMissingBone", "Weapon Goals Op: Missing bone for '{0}'."),BoneEnumName);
87       Вызывает InLog.LogWarning(ErrorMsg)
93 Объявляет — const FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
94 Объявляет — const TArray<FIKRigGoal>& AllGoals = GoalContainer.GetGoalArray();
95 Записывает в LeftHandGoalName значение NAME_None
96 Записывает в RightHandGoalName значение NAME_None
97 Перебор — for (const FIKRigGoal& Goal : AllGoals)
99   Если (Goal.BoneName == Settings.LeftHandBone.BoneName)
101     Записывает в LeftHandGoalName значение Goal.Name
104   Если (Goal.BoneName == Settings.RightHandBone.BoneName)
106     Записывает в RightHandGoalName значение Goal.Name
110 Если (LeftHandGoalName == NAME_None)
112   Объявляет — FText ErrorMsg = FText::Format(LOCTEXT("WeaponGoalOpMissingLeftGoal", "Weapon Goals Op: No IK Goal found on Left Hand Bone, '{0}'."), FText::FromName(Settings.LeftHandBone.BoneName));
113   Вызывает InLog.LogWarning(ErrorMsg)
116 Если (RightHandGoalName == NAME_None)
118   Объявляет — FText ErrorMsg = FText::Format(LOCTEXT("WeaponGoalOpMissingRightGoal", "Weapon Goals Op: No IK Goal found on Right Hand Bone, '{0}'."), FText::FromName(Settings.RightHandBone.BoneName));
119   Вызывает InLog.LogWarning(ErrorMsg)
122 Возвращает bIsInitialized
```

<a id="sym-68578"></a>

## FIKRetargetWeaponGoalOp::Run

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 125 · function

```
void FIKRetargetWeaponGoalOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 125–203

```
131 Объявляет — const FTargetSkeleton& TargetSkeleton = InProcessor.GetTargetSkeleton();
134 Если (Settings.bEnableWeaponScale)
136   Объявляет — const FVector Scale(Settings.WeaponScale,Settings.WeaponScale,Settings.WeaponScale);
137   Объявляет — TArray<int32, TFixedAllocator<5>> BonesToScale = { (int32)ERetargetWeaponBone::LeftWeapon, (int32)ERetargetWeaponBone::RightWeapon, (int32)ERetargetWeaponBone::LeftHandAttach, (int32)ERetargetWeaponBone::RightHandAttach, (int32)ERetargetWeaponBone::HandGun };
143   Объявляет — const FVector FinalScale = FMath::Lerp(FVector::OneVector, Scale, Settings.Alpha);
144   Перебор — for (int32 Index : BonesToScale)
146     Объявляет — const int32 BoneIndex = BoneIndices[Index];
147     Если (BoneIndex != INDEX_NONE)
150       Объявляет — FTransform BoneTransform = OutTargetGlobalPose[BoneIndex];
151       Вызывает BoneTransform.SetScale3D(FinalScale)
152       Вызывает TargetSkeleton.SetGlobalTransformAndUpdateChildren(BoneIndex, BoneTransform, OutTargetGlobalPose)
158 Если (Settings.bSnapIKHandGun)
160   Объявляет — const int32 LeftHandBoneIndex = BoneIndices[(int32)ERetargetWeaponBone::LeftHand];
161   Объявляет — const int32 RightHandBoneIndex = BoneIndices[(int32)ERetargetWeaponBone::RightHand];
162   Объявляет — const int32 HandGunBoneIndex = BoneIndices[(int32)ERetargetWeaponBone::HandGun];
163   Объявляет — const bool bAllBonesFound = LeftHandBoneIndex != INDEX_NONE && RightHandBoneIndex != INDEX_NONE && HandGunBoneIndex != INDEX_NONE;
164   Если (bAllBonesFound)
166     Объявляет — const FTransform& LeftHand = OutTargetGlobalPose[LeftHandBoneIndex];
167     Объявляет — const FTransform& RightHand = OutTargetGlobalPose[RightHandBoneIndex];
168     Объявляет — const float Alpha = Settings.LeftRightHandIKAlpha * Settings.Alpha;
169     Объявляет — const FVector BlendedPosition = FMath::Lerp(LeftHand.GetLocation(), RightHand.GetLocation(), Alpha);
170     Объявляет — FTransform HandGunTransform = OutTargetGlobalPose[HandGunBoneIndex];
171     Вызывает HandGunTransform.SetTranslation(BlendedPosition)
172     Вызывает TargetSkeleton.SetGlobalTransformAndUpdateChildren(HandGunBoneIndex, HandGunTransform, OutTargetGlobalPose)
177 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
178 Объявляет — auto BlendGoalToIKHandBone = [&OutTargetGlobalPose](FIKRigGoal* InGoal, int32 InIKBoneIndex, float InAlpha) { const FTransform& IKBoneTransform = OutTargetGlobalPose[InIKBoneIndex]; InGoal->Position = FMath::Lerp(InGoal->Position, IKBoneTransform.GetLocation(), InAlpha); const FQuat Rotation = FQuat::FastLerp(InGoal->Rotation.Quaternion(), IKBoneTransform.GetRotation(), InAlpha); InGoal->Rotation = Rotation.GetNormalized().Rotator(); };
185 Если (FIKRigGoal* LeftHandGoal = GoalContainer.FindGoalByName(LeftHandGoalName))
187   Объявляет — const int32 IKHandLeftIndex = BoneIndices[(int32)ERetargetWeaponBone::IKHandLeft];
188   Если (IKHandLeftIndex != INDEX_NONE)
190     Объявляет — const float Alpha = Settings.LeftHandIKAlpha * Settings.Alpha;
191     Вызывает BlendGoalToIKHandBone(LeftHandGoal, IKHandLeftIndex, Alpha)
194 Если (FIKRigGoal* RightHandGoal = GoalContainer.FindGoalByName(RightHandGoalName))
196   Объявляет — const int32 IKHandRightIndex = BoneIndices[(int32)ERetargetWeaponBone::IKHandRight];
197   Если (IKHandRightIndex != INDEX_NONE)
199     Объявляет — const float Alpha = Settings.RightHandIKAlpha * Settings.Alpha;
200     Вызывает BlendGoalToIKHandBone(RightHandGoal, IKHandRightIndex, Alpha)
```

<a id="sym-68579"></a>

## FIKRetargetWeaponGoalOp::Run::__anon9bb1ebcc0102

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 179 · function

```
FIKRetargetWeaponGoalOp::Run::__anon9bb1ebcc0102(FIKRigGoal* InGoal, int32 InIKBoneIndex, float InAlpha)
```

Лямбда AST · строки 179–184

```
178 Захват лямбды — [&OutTargetGlobalPose]
180 Объявляет — const FTransform& IKBoneTransform = OutTargetGlobalPose[InIKBoneIndex];
181 Записывает в InGoal->Position значение FMath::Lerp(InGoal->Position, IKBoneTransform.GetLocation(), InAlpha)
182 Объявляет — const FQuat Rotation = FQuat::FastLerp(InGoal->Rotation.Quaternion(), IKBoneTransform.GetRotation(), InAlpha);
183 Записывает в InGoal->Rotation значение Rotation.GetNormalized().Rotator()
```

<a id="sym-68580"></a>

## FIKRetargetWeaponGoalOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 205 · function

```
FIKRetargetOpSettingsBase * FIKRetargetWeaponGoalOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 205–208

```
207 Возвращает &Settings
```

<a id="sym-68581"></a>

## FIKRetargetWeaponGoalOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 210 · function

```
const UScriptStruct * FIKRetargetWeaponGoalOp::GetSettingsType() const
```

Возвращает результат FIKRetargetWeaponGoalsOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает FIKRetargetWeaponGoalsOpSettings::StaticStruct()
```

<a id="sym-68582"></a>

## FIKRetargetWeaponGoalOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 215 · function

```
const UScriptStruct * FIKRetargetWeaponGoalOp::GetType() const
```

Возвращает результат FIKRetargetWeaponGoalOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает FIKRetargetWeaponGoalOp::StaticStruct()
```

<a id="sym-68583"></a>

## FIKRetargetWeaponGoalOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 220 · function

```
const UScriptStruct * FIKRetargetWeaponGoalOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-68584"></a>

## UIKRetargetWeaponGoalsOpController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 225 · function

```
FIKRetargetWeaponGoalsOpSettings UIKRetargetWeaponGoalsOpController::GetSettings()
```

AST · строки 225–228

```
227 Возвращает *reinterpret_cast<FIKRetargetWeaponGoalsOpSettings*>(OpSettingsToControl)
```

<a id="sym-68585"></a>

## UIKRetargetWeaponGoalsOpController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Retargeter/RetargetOps/WeaponGoalsOp.cpp, строка 230 · function

```
void UIKRetargetWeaponGoalsOpController::SetSettings(FIKRetargetWeaponGoalsOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-68586"></a>

## FIKRigGoalContainer::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDataTypes.cpp, строка 8 · function

```
void FIKRigGoalContainer::SetIKGoal(const FIKRigGoal & InGoal)
```

AST · строки 8–25

```
10 Объявляет — FIKRigGoal* Goal = FindGoalWriteable(InGoal.Name);
11 Если (!Goal)
14   Вызывает Goals.Emplace(InGoal)
16   Записывает в bRigNeedsInitialized значение true
17   Завершает вызов без значения
21 Записывает в bRigNeedsInitialized значение Goal->bEnabled != InGoal.bEnabled ? true : bRigNeedsInitialized
24 Записывает в *Goal значение InGoal
```

<a id="sym-68587"></a>

## FIKRigGoalContainer::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDataTypes.cpp, строка 27 · function

```
void FIKRigGoalContainer::SetIKGoal(const UIKRigEffectorGoal * InEffectorGoal)
```

AST · строки 27–63

```
29 Если (!InEffectorGoal)
31   Завершает вызов без значения
34 Объявляет — FIKRigGoal* Goal = FindGoalWriteable(InEffectorGoal->GoalName);
35 Если (!Goal)
38   Вызывает Goals.Emplace(InEffectorGoal)
40   Записывает в bRigNeedsInitialized значение true
41   Завершает вызов без значения
45 Записывает в Goal->Position значение InEffectorGoal->CurrentTransform.GetTranslation()
46 Записывает в Goal->Rotation значение InEffectorGoal->CurrentTransform.Rotator()
47 Записывает в Goal->PositionAlpha значение InEffectorGoal->PositionAlpha
48 Записывает в Goal->RotationAlpha значение InEffectorGoal->RotationAlpha
49 Записывает в Goal->PositionSpace значение EIKRigGoalSpace::Component
50 Записывает в Goal->RotationSpace значение EIKRigGoalSpace::Component
53 Ветка препроцессора — #if WITH_EDITOR
54   Если (InEffectorGoal->PreviewMode == EIKRigGoalPreviewMode::Additive)
56     Записывает в Goal->Position значение InEffectorGoal->CurrentTransform.GetTranslation() - InEffectorGoal->InitialTransform.GetTranslation()
57     Объявляет — const FQuat RelativeRotation = InEffectorGoal->CurrentTransform.GetRotation() * InEffectorGoal->InitialTransform.GetRotation().Inverse();
58     Записывает в Goal->Rotation значение RelativeRotation.Rotator()
59     Записывает в Goal->PositionSpace значение EIKRigGoalSpace::Additive
60     Записывает в Goal->RotationSpace значение EIKRigGoalSpace::Additive
```

<a id="sym-68588"></a>

## FIKRigGoalContainer::FindGoalByName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDataTypes.cpp, строка 65 · function

```
const FIKRigGoal * FIKRigGoalContainer::FindGoalByName(const FName & GoalName) const
```

AST · строки 65–68

```
67 Возвращает Goals.FindByPredicate([GoalName](const FIKRigGoal& Other){return Other.Name == GoalName;})
```

<a id="sym-68589"></a>

## FIKRigGoalContainer::FindGoalByName::__anon34824b400102

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDataTypes.cpp, строка 67 · function

```
FIKRigGoalContainer::FindGoalByName::__anon34824b400102(const FIKRigGoal& Other)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [GoalName]
67 Возвращает Other.Name == GoalName
```

<a id="sym-68590"></a>

## FIKRigGoalContainer::FindGoalByName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDataTypes.cpp, строка 70 · function

```
FIKRigGoal * FIKRigGoalContainer::FindGoalByName(const FName & GoalName)
```

AST · строки 70–73

```
72 Возвращает Goals.FindByPredicate([GoalName](const FIKRigGoal& Other){return Other.Name == GoalName;})
```

<a id="sym-68591"></a>

## FIKRigGoalContainer::FindGoalByName::__anon34824b400202

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDataTypes.cpp, строка 72 · function

```
FIKRigGoalContainer::FindGoalByName::__anon34824b400202(const FIKRigGoal& Other)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [GoalName]
72 Возвращает Other.Name == GoalName
```

<a id="sym-68592"></a>

## FIKRigGoalContainer::FillWithGoalArray

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDataTypes.cpp, строка 75 · function

```
const void FIKRigGoalContainer::FillWithGoalArray(const TArray<UIKRigEffectorGoal * > & InGoals)
```

AST · строки 75–82

```
77 Вызывает Empty()
78 Перебор — for (const UIKRigEffectorGoal* Goal : InGoals)
80   Вызывает SetIKGoal(Goal)
```

<a id="sym-68593"></a>

## FIKRigGoalContainer::FindGoalWriteable

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDataTypes.cpp, строка 84 · function

```
FIKRigGoal * FIKRigGoalContainer::FindGoalWriteable(const FName & GoalName) const
```

AST · строки 84–87

```
86 Возвращает const_cast<FIKRigGoal*>(FindGoalByName(GoalName))
```

<a id="sym-68594"></a>

## UIKRigDefinition::GetPreviewMeshPropertyName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 18 · function

```
const FName UIKRigDefinition::GetPreviewMeshPropertyName()
```

Возвращает результат GET_MEMBER_NAME_STRING_CHECKED с аргументами UIKRigDefinition, PreviewSkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает GET_MEMBER_NAME_STRING_CHECKED(UIKRigDefinition, PreviewSkeletalMesh)
```

<a id="sym-68595"></a>

## UIKRigEffectorGoal::GetNumericValue

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 20 · function

```
TOptional<FTransform::FReal> UIKRigEffectorGoal::GetNumericValue(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,EIKRigTransformType::Type TransformType) const
```

AST · строки 20–50

```
26 Выбор ветви — switch(TransformType)
28   Ветка EIKRigTransformType::Current
30     Возвращает SAdvancedTransformInputBox<FTransform>::GetNumericValueFromTransform( CurrentTransform, Component, Representation, SubComponent)
36   Ветка EIKRigTransformType::Reference
38     Возвращает SAdvancedTransformInputBox<FTransform>::GetNumericValueFromTransform( InitialTransform, Component, Representation, SubComponent)
44   Ветка default
46     Выходит из ближайшего цикла или switch — break;
49 Возвращает TOptional<FTransform::FReal>()
```

<a id="sym-68596"></a>

## UIKRigEffectorGoal::PrepareNumericValueChanged

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 52 · function

```
TTuple<FTransform,FTransform> UIKRigEffectorGoal::PrepareNumericValueChanged(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FTransform::FReal Value,EIKRigTransformType::Type TransformType) const
```

AST · строки 52–62

```
58 Объявляет — const FTransform& InTransform = TransformType == EIKRigTransformType::Current ? CurrentTransform : InitialTransform;
59 Объявляет — FTransform OutTransform = InTransform;
60 Вызывает SAdvancedTransformInputBox<FTransform>::ApplyNumericValueChange(OutTransform, Value, Component, Representation, SubComponent)
61 Возвращает MakeTuple(InTransform, OutTransform)
```

<a id="sym-68597"></a>

## UIKRigEffectorGoal::SetTransform

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 64 · function

```
void UIKRigEffectorGoal::SetTransform(const FTransform & InTransform,EIKRigTransformType::Type InTransformType)
```

AST · строки 64–71

```
67 Вызывает Modify()
69 Объявляет — FTransform& TransformChanged = InTransformType == EIKRigTransformType::Current ? CurrentTransform : InitialTransform;
70 Записывает в TransformChanged значение InTransform
```

<a id="sym-68598"></a>

## __anon812e929a0111::GetContentFromData

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 77 · function

```
void __anon812e929a0111::GetContentFromData(const DataType & InData,FString & Content)
```

AST · строки 77–80

```
79 Вызывает TBaseStructure<DataType>::Get()->ExportText(Content, &InData, &InData, nullptr, PPF_None, nullptr)
```

<a id="sym-68599"></a>

## __anon812e929a0111::FIKRigEffectorGoalErrorPipe::FIKRigEffectorGoalErrorPipe

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 87 · function

```
__anon812e929a0111::FIKRigEffectorGoalErrorPipe::FIKRigEffectorGoalErrorPipe()
```

AST · строки 87–90

```
88 Инициализирует — : FOutputDevice() , NumErrors(0)
90 Пустое тело функции.
```

<a id="sym-68600"></a>

## __anon812e929a0111::FIKRigEffectorGoalErrorPipe::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 92 · function

```
void __anon812e929a0111::FIKRigEffectorGoalErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 92–95

```
94 Операция — NumErrors++
```

<a id="sym-68601"></a>

## __anon812e929a0111::GetDataFromContent

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 99 · function

```
bool __anon812e929a0111::GetDataFromContent(const FString & Content,DataType & OutData)
```

AST · строки 99–105

```
101 Объявляет — FIKRigEffectorGoalErrorPipe ErrorPipe;
102 Объявляет — static UScriptStruct* DataStruct = TBaseStructure<DataType>::Get();
103 Вызывает DataStruct->ImportText(*Content, &OutData, nullptr, PPF_None, &ErrorPipe, DataStruct->GetName(), true)
104 Возвращает (ErrorPipe.NumErrors == 0)
```

<a id="sym-68602"></a>

## UIKRigEffectorGoal::OnCopyToClipboard

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 109 · function

```
void UIKRigEffectorGoal::OnCopyToClipboard(ESlateTransformComponent::Type Component,EIKRigTransformType::Type TransformType) const
```

AST · строки 109–143

```
111 Объявляет — const FTransform& Xfo = TransformType == EIKRigTransformType::Current ? CurrentTransform : InitialTransform;
113 Объявляет — FString Content;
114 Выбор ветви — switch(Component)
116   Ветка ESlateTransformComponent::Location
118     Вызывает GetContentFromData(Xfo.GetLocation(), Content)
119     Выходит из ближайшего цикла или switch — break;
121   Ветка ESlateTransformComponent::Rotation
123     Вызывает GetContentFromData(Xfo.Rotator(), Content)
124     Выходит из ближайшего цикла или switch — break;
126   Ветка ESlateTransformComponent::Scale
128     Вызывает GetContentFromData(Xfo.GetScale3D(), Content)
129     Выходит из ближайшего цикла или switch — break;
131   Ветка ESlateTransformComponent::Max
132   Ветка default
134     Вызывает GetContentFromData(Xfo, Content)
135     Выходит из ближайшего цикла или switch — break;
139 Если (!Content.IsEmpty())
141   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Content)
```

<a id="sym-68603"></a>

## UIKRigEffectorGoal::OnPasteFromClipboard

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 145 · function

```
void UIKRigEffectorGoal::OnPasteFromClipboard(ESlateTransformComponent::Type Component,EIKRigTransformType::Type TransformType)
```

AST · строки 145–198

```
147 Объявляет — FString Content;
148 Вызывает FPlatformApplicationMisc::ClipboardPaste(Content)
150 Если (Content.IsEmpty())
152   Завершает вызов без значения
155 Объявляет — FTransform& Xfo = TransformType == EIKRigTransformType::Current ? CurrentTransform : InitialTransform;
156 Вызывает Modify()
158 Выбор ветви — switch(Component)
160   Ветка ESlateTransformComponent::Location
162     Объявляет — FVector Data = Xfo.GetLocation();
163     Если (GetDataFromContent(Content, Data))
165       Вызывает Xfo.SetLocation(Data)
167     Выходит из ближайшего цикла или switch — break;
169   Ветка ESlateTransformComponent::Rotation
171     Объявляет — FRotator Data = Xfo.Rotator();
172     Если (GetDataFromContent(Content, Data))
174       Вызывает Xfo.SetRotation(FQuat(Data))
176     Выходит из ближайшего цикла или switch — break;
178   Ветка ESlateTransformComponent::Scale
180     Объявляет — FVector Data = Xfo.GetScale3D();
181     Если (GetDataFromContent(Content, Data))
183       Вызывает Xfo.SetScale3D(Data)
185     Выходит из ближайшего цикла или switch — break;
187   Ветка ESlateTransformComponent::Max
188   Ветка default
190     Объявляет — FTransform Data = Xfo;
191     Если (GetDataFromContent(Content, Data))
193       Записывает в Xfo значение Data
195     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-68604"></a>

## UIKRigEffectorGoal::TransformDiffersFromDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 200 · function

```
bool UIKRigEffectorGoal::TransformDiffersFromDefault(ESlateTransformComponent::Type Component,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 200–227

```
204 Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UIKRigEffectorGoal, CurrentTransform))
206   Выбор ветви — switch(Component)
208     Ветка ESlateTransformComponent::Location
210       Возвращает !(CurrentTransform.GetLocation() - InitialTransform.GetLocation()).IsNearlyZero()
212     Ветка ESlateTransformComponent::Rotation
214       Возвращает !(CurrentTransform.Rotator() - InitialTransform.Rotator()).IsNearlyZero()
216     Ветка ESlateTransformComponent::Scale
218       Возвращает !(CurrentTransform.GetScale3D() - InitialTransform.GetScale3D()).IsNearlyZero()
220     Ветка default
222       Возвращает false
226 Возвращает false
```

<a id="sym-68605"></a>

## UIKRigEffectorGoal::ResetTransformToDefault

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 229 · function

```
void UIKRigEffectorGoal::ResetTransformToDefault(ESlateTransformComponent::Type Component,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 229–255

```
233 Выбор ветви — switch(Component)
235   Ветка ESlateTransformComponent::Location
237     Вызывает CurrentTransform.SetLocation(InitialTransform.GetLocation())
238     Выходит из ближайшего цикла или switch — break;
240   Ветка ESlateTransformComponent::Rotation
242     Вызывает CurrentTransform.SetRotation(InitialTransform.GetRotation())
243     Выходит из ближайшего цикла или switch — break;
245   Ветка ESlateTransformComponent::Scale
247     Вызывает CurrentTransform.SetScale3D(InitialTransform.GetScale3D())
248     Выходит из ближайшего цикла или switch — break;
250   Ветка default
252     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-68606"></a>

## FRetargetDefinition::AddBoneChain

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 259 · function

```
void FRetargetDefinition::AddBoneChain(const FName & ChainName,const FName & StartBone,const FName & EndBone,const FName & GoalName)
```

AST · строки 259–275

```
265 Если (FBoneChain* Chain = GetEditableBoneChainByName(ChainName))
267   Записывает в Chain->StartBone значение StartBone
268   Записывает в Chain->EndBone значение EndBone
269   Записывает в Chain->IKGoalName значение GoalName
271 Иначе
273   Вызывает BoneChains.Emplace(ChainName, StartBone, EndBone, GoalName)
```

<a id="sym-68607"></a>

## FRetargetDefinition::GetEditableBoneChainByName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 277 · function

```
FBoneChain * FRetargetDefinition::GetEditableBoneChainByName(FName ChainName)
```

AST · строки 277–288

```
279 Перебор — for (FBoneChain& Chain : BoneChains)
281   Если (Chain.ChainName == ChainName)
283     Возвращает &Chain
287 Возвращает nullptr
```

<a id="sym-68608"></a>

## FRetargetDefinition::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 290 · function

```
bool FRetargetDefinition::Serialize(FArchive & Ar)
```

AST · строки 290–295

```
292 Вызывает Ar.UsingCustomVersion(FIKRigObjectVersion::GUID)
294 Возвращает false
```

<a id="sym-68609"></a>

## FRetargetDefinition::PostSerialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 297 · function

```
void FRetargetDefinition::PostSerialize(const FArchive & Ar)
```

AST · строки 297–308

```
299 Если (Ar.IsLoading())
301   Если (Ar.CustomVer(FIKRigObjectVersion::GUID) < FIKRigObjectVersion::AddedRootBoneToRetargetDefinition)
305     Записывает в PelvisBone значение RootBone
```

<a id="sym-68610"></a>

## UIKRigDefinition::PostDuplicate

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 310 · function

```
void UIKRigDefinition::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 310–316

```
312 Вызывает Super::PostDuplicate(bDuplicateForPIE)
313 Ветка препроцессора — #if WITH_EDITORONLY_DATA
314   Записывает в Controller значение nullptr
```

<a id="sym-68611"></a>

## UIKRigDefinition::Serialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 318 · function

```
void UIKRigDefinition::Serialize(FArchive & Ar)
```

AST · строки 318–322

```
320 Вызывает Super::Serialize(Ar)
321 Вызывает Ar.UsingCustomVersion(FIKRigObjectVersion::GUID)
```

<a id="sym-68612"></a>

## UIKRigDefinition::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 324 · function

```
void UIKRigDefinition::PostLoad()
```

AST с фрагментами · строки 324–387

```
326 Вызывает Super::PostLoad()
329 Вызывает SetFlags(RF_Standalone)
332 Объявляет — auto DerivesFromBaseSolverType = [](const FInstancedStruct& InConvertedSolver) { if (!InConvertedSolver.IsValid()) { return false; } bool bIsDerivedFromBase = false; UStruct* CurrentSuperStruct = InConvertedSolver.GetScriptStruct()->GetSuperStruct(); while (CurrentSuperStruct) { if (CurrentSuperStruct == FIKRigSolverBase::StaticStruct()) { bIsDerivedFromBase = true; break; } CurrentSuperStruct = CurrentSuperStruct->GetSuperStruct(); } return bIsDerivedFromBase; };
355 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
374 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // clean out null solvers SolverStack.RemoveAll([](const FInstancedStruct& InSolver) { return !InSolver.IsValid(); });
383 Вызывает Goals.RemoveAll([](const TObjectPtr<UIKRigEffectorGoal>& InGoal) { return !InGoal; })
```

<a id="sym-68613"></a>

## UIKRigDefinition::PostLoad::__anon812e929a0202

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 333 · function

```
UIKRigDefinition::PostLoad::__anon812e929a0202(const FInstancedStruct& InConvertedSolver)
```

Лямбда AST · строки 333–352

```
332 Захват лямбды — []
334 Если (!InConvertedSolver.IsValid())
336   Возвращает false
339 Объявляет — bool bIsDerivedFromBase = false;
340 Объявляет — UStruct* CurrentSuperStruct = InConvertedSolver.GetScriptStruct()->GetSuperStruct();
341 Цикл с условием — while (CurrentSuperStruct)
343   Если (CurrentSuperStruct == FIKRigSolverBase::StaticStruct())
345     Записывает в bIsDerivedFromBase значение true
346     Выходит из ближайшего цикла или switch — break;
348   Записывает в CurrentSuperStruct значение CurrentSuperStruct->GetSuperStruct()
351 Возвращает bIsDerivedFromBase
```

<a id="sym-68614"></a>

## UIKRigDefinition::PostLoad::__anon812e929a0302

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 378 · function

```
UIKRigDefinition::PostLoad::__anon812e929a0302(const FInstancedStruct& InSolver)
```

Лямбда AST · строки 378–380

```
377 Захват лямбды — []
379 Возвращает !InSolver.IsValid()
```

<a id="sym-68615"></a>

## UIKRigDefinition::PostLoad::__anon812e929a0402

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 384 · function

```
UIKRigDefinition::PostLoad::__anon812e929a0402(const TObjectPtr<UIKRigEffectorGoal>& InGoal)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — []
385 Возвращает !InGoal
```

<a id="sym-68616"></a>

## UIKRigDefinition::GetSolverStructs

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 389 · function

```
const TArray<FInstancedStruct> & UIKRigDefinition::GetSolverStructs() const
```

Границы Ctags · строки 389–392

```
391 Возвращает SolverStack
```

<a id="sym-68617"></a>

## UIKRigDefinition::GetRetargetChainByName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 394 · function

```
const FBoneChain * UIKRigDefinition::GetRetargetChainByName(FName ChainName) const
```

AST · строки 394–405

```
396 Перебор — for (const FBoneChain& Chain : RetargetDefinition.BoneChains)
398   Если (Chain.ChainName == ChainName)
400     Возвращает &Chain
404 Возвращает nullptr
```

<a id="sym-68618"></a>

## UIKRigDefinition::GetRetargetChainNames

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 407 · function

```
TArray<FName> UIKRigDefinition::GetRetargetChainNames() const
```

AST · строки 407–415

```
409 Объявляет — TArray<FName> OutChainNames;
410 Перебор — for (const FBoneChain& Chain : RetargetDefinition.BoneChains)
412   Вызывает OutChainNames.Add(Chain.ChainName)
414 Возвращает MoveTemp(OutChainNames)
```

<a id="sym-68619"></a>

## UIKRigDefinition::SetPreviewMesh

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 418 · function

```
void UIKRigDefinition::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty)
```

Выполняет присваивание PreviewSkeletalMesh из PreviewMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 418–421

```
420 Записывает в PreviewSkeletalMesh значение PreviewMesh
```

<a id="sym-68620"></a>

## UIKRigDefinition::GetPreviewMesh

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigDefinition.cpp, строка 423 · function

```
USkeletalMesh * UIKRigDefinition::GetPreviewMesh() const
```

Возвращает результат PreviewSkeletalMesh.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает PreviewSkeletalMesh.LoadSynchronous()
```

<a id="sym-68621"></a>

## FIKRigProcessor::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 14 · function

```
void FIKRigProcessor::Initialize(const UIKRigDefinition * InRigAsset,const USkeletalMesh * InSkeletalMesh,const FIKRigGoalContainer & InOptionalGoals)
```

AST · строки 14–211

```
19 Записывает в bInitialized значение false
22 Если (!InRigAsset)
24   Завершает вызов без значения
28 Если (bTriedToInitialize)
30   Завершает вызов без значения
34 Записывает в bTriedToInitialize значение true
37 Вызывает Skeleton.SetInputSkeleton(InSkeletalMesh, InRigAsset->GetSkeleton().ExcludedBones)
39 Если (InRigAsset->GetSkeleton().BoneNames.IsEmpty())
41   Вызывает Log.LogError(FText::Format( LOCTEXT("NoSkeleton", "Trying to initialize IK Rig, '{0}' that has no skeleton."), FText::FromString(InRigAsset->GetName())))
44   Завершает вызов без значения
47 Если (!FIKRigProcessor::IsIKRigCompatibleWithSkeleton(InRigAsset, InSkeletalMesh, &Log))
49   Вызывает Log.LogError(FText::Format( LOCTEXT("SkeletonMissingRequiredBones", "Trying to initialize IKRig, '{0}' with a Skeleton that is missing required bones. See prior warnings."), FText::FromString(InRigAsset->GetName())))
52   Завершает вызов без значения
56 Вызывает GoalContainer.Empty()
57 Если (InOptionalGoals.IsEmpty())
60   Объявляет — const TArray<UIKRigEffectorGoal*>& EffectorGoals = InRigAsset->GetGoalArray();
61   Вызывает GoalContainer.FillWithGoalArray(EffectorGoals)
63 Иначе
66   Записывает в GoalContainer значение InOptionalGoals
70 Объявляет — const TArray<FInstancedStruct>& AssetSolverStructs = InRigAsset->GetSolverStructs();
71 Объявляет — TSet<FName> AllRequiredGoals;
72 Перебор — for (const FInstancedStruct& AssetSolverStruct : AssetSolverStructs)
74   Объявляет — const FIKRigSolverBase& AssetSolver = AssetSolverStruct.Get<FIKRigSolverBase>();
75   Вызывает AssetSolver.GetRequiredGoals(AllRequiredGoals)
80 Объявляет — TSet<FName> ExcludedGoals;
81 Перебор — for (FName RequiredGoalName : AllRequiredGoals)
83   Объявляет — const FIKRigGoal* RequiredGoal = GoalContainer.FindGoalByName(RequiredGoalName);
84   Если (!RequiredGoal)
86     Вызывает ExcludedGoals.Add(RequiredGoalName)
90 Если (!InOptionalGoals.IsEmpty())
92   Перебор — for (const FIKRigGoal& InputGoal : InOptionalGoals.GetGoalArray())
94     Если (!InputGoal.bEnabled)
96       Вызывает ExcludedGoals.Add(InputGoal.Name)
102 Вызывает GoalBones.Reset()
103 Перебор — for (const FIKRigGoal& Goal : GoalContainer.GetGoalArray())
106   Объявляет — FName BoneNameToUse = Goal.BoneName;
109   Если (BoneNameToUse == NAME_None)
111     Объявляет — const TArray<UIKRigEffectorGoal*>& EffectorGoals = InRigAsset->GetGoalArray();
112     Перебор — for (const UIKRigEffectorGoal* EffectorGoal : EffectorGoals)
114       Если (EffectorGoal->GoalName == Goal.Name)
116         Записывает в BoneNameToUse значение EffectorGoal->BoneName
117         Выходит из ближайшего цикла или switch — break;
122   Объявляет — FGoalBone NewGoalBone;
123   Записывает в NewGoalBone.BoneName значение BoneNameToUse
124   Записывает в NewGoalBone.BoneIndex значение Skeleton.GetBoneIndexFromName(Goal.BoneName)
127   Если (NewGoalBone.BoneIndex == INDEX_NONE)
129     Вызывает Log.LogError(FText::Format( LOCTEXT("MissingGoalBone", "IK Rig, '{0}' has a Goal, '{1}' that references an unknown bone, '{2}'. Cannot evaluate."), FText::FromString(InRigAsset->GetName()), FText::FromName(Goal.Name), FText::FromName(Goal.BoneName) ))
132     Завершает вызов без значения
137   Если (const FGoalBone* Bone = GoalBones.Find(Goal.Name))
139     Если (Bone->BoneName != NewGoalBone.BoneName)
141       Вызывает Log.LogError(FText::Format( LOCTEXT("DuplicateGoal", "IK Rig, '{0}' has a Goal, '{1}' that references different bones in different solvers, '{2}' and '{3}'. Cannot evaluate."), FText::FromString(InRigAsset->GetName()), FText::FromName(Goal.Name), FText::FromName(Bone->BoneName), FText::FromName(NewGoalBone.BoneName)))
147       Завершает вызов без значения
152   Если (!AllRequiredGoals.Contains(Goal.Name))
154     Вызывает Log.LogWarning(FText::Format( LOCTEXT("DisconnectedGoal", "IK Rig, '{0}' has a Goal, '{1}' that is not connected to any solvers. It will have no effect."), FText::FromString(InRigAsset->GetName()), FText::FromName(Goal.Name)))
159   Вызывает GoalBones.Add(Goal.Name, NewGoalBone)
163 Вызывает Solvers.Reset(AssetSolverStructs.Num())
164 Перебор — for (const FInstancedStruct& AssetSolverStruct : AssetSolverStructs)
166   Если (!AssetSolverStruct.IsValid())
169     Вызывает Log.LogWarning(FText::Format( LOCTEXT("UnknownSolver", "IK Rig, '{0}' has null/unknown solver in it. Please remove it."), FText::FromString(InRigAsset->GetName())))
172     Переходит к следующей итерации — continue;
176   Объявляет — const int32 NewSolverIndex = Solvers.Emplace(AssetSolverStruct);
177   Объявляет — FIKRigSolverBase* NewSolver = Solvers[NewSolverIndex].GetMutablePtr<FIKRigSolverBase>();
181   Перебор — for (const FName ExcludedGoalName : ExcludedGoals)
183     Вызывает NewSolver->OnGoalRemoved(ExcludedGoalName)
187   Вызывает NewSolver->Initialize(Skeleton)
191 Объявляет — const TArray<FBoneChain>& Chains = InRigAsset->GetRetargetChains();
192 Объявляет — TArray<int32> OutBoneIndices;
193 Перебор — for (const FBoneChain& Chain : Chains)
195   Если (!Skeleton.ValidateChainAndGetBones(Chain, OutBoneIndices))
197     Вызывает Log.LogWarning(FText::Format( LOCTEXT("InvalidRetargetChain", "Invalid Retarget Chain: '{0}'. End bone is not a child of the start bone in Skeletal Mesh, '{1}'."), FText::FromString(Chain.ChainName.ToString()), FText::FromString(InSkeletalMesh->GetName())))
203 Вызывает Log.LogInfo(FText::Format( LOCTEXT("SuccessfulInit", "IK Rig, '{0}' ready to run on {1}."), FText::FromString(InRigAsset->GetName()), FText::FromString(InSkeletalMesh->GetName())))
207 Записывает в AssetInitializedWith значение InRigAsset
208 Записывает в GoalContainer.bRigNeedsInitialized значение false
209 Записывает в bTriedToInitialize значение false
210 Записывает в bInitialized значение true
```

<a id="sym-68622"></a>

## FIKRigProcessor::IsIKRigCompatibleWithSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 213 · function

```
bool FIKRigProcessor::IsIKRigCompatibleWithSkeleton(const UIKRigDefinition * InRigAsset,const FIKRigInputSkeleton & InputSkeleton,const FIKRigLogger * Log)
```

AST с фрагментами · строки 213–310

```
220 Объявляет — TSet<FName> RequiredBones;
221 Объявляет — const TArray<FInstancedStruct>& AssetSolverStructs = InRigAsset->GetSolverStructs();
222 Перебор — for (const FInstancedStruct& AssetSolverStruct : AssetSolverStructs)
224   Объявляет — const FIKRigSolverBase& AssetSolver = AssetSolverStruct.Get<FIKRigSolverBase>();
225   Вызывает AssetSolver.GetRequiredBones(RequiredBones)
228 Объявляет — const TArray<UIKRigEffectorGoal*>& Goals = InRigAsset->GetGoalArray();
229 Перебор — for (const UIKRigEffectorGoal* Goal : Goals)
231   Вызывает RequiredBones.Add(Goal->BoneName)
235 Вызывает RequiredBones.Remove(NAME_None)
237 Объявляет — bool bAllRequiredBonesFound = true;
238 Перебор — for (const FName& RequiredBone : RequiredBones)
240   Если (!InputSkeleton.BoneNames.Contains(RequiredBone))
242     Если (Log)
244       Вызывает Log->LogError(FText::Format( LOCTEXT("MissingBone", "IK Rig, '{0}' is missing a required bone, '{1}' in the Skeletal Mesh."), FText::FromString(InRigAsset->GetName()), FText::FromName(RequiredBone)))
250     Записывает в bAllRequiredBonesFound значение false
254 Если (!bAllRequiredBonesFound)
256   Возвращает false
260 Объявляет — bool bAllParentsValid = true;
261 Объявляет — const FIKRigSkeleton& AssetSkeleton = InRigAsset->GetSkeleton();
262 Перебор — for (const FName& RequiredBone : RequiredBones)
264   Объявляет — const int32 InputBoneIndex = InputSkeleton.BoneNames.Find(RequiredBone);
265   Объявляет — const int32 AssetBoneIndex = AssetSkeleton.BoneNames.Find(RequiredBone);
268   Вызывает check(InputBoneIndex != INDEX_NONE && AssetBoneIndex != INDEX_NONE)
271   Объявляет — const int32 AssetParentIndex = AssetSkeleton.ParentIndices[AssetBoneIndex];
272   Если (AssetSkeleton.BoneNames.IsValidIndex(AssetParentIndex))
274     Объявляет — const FName& AssetParentName = AssetSkeleton.BoneNames[AssetParentIndex];
275     Объявляет — const int32 InputParentIndex = InputSkeleton.ParentIndices[InputBoneIndex];
276     Если (!InputSkeleton.BoneNames.IsValidIndex(InputParentIndex))
278       Записывает в bAllParentsValid значение false
280       Если (Log)
282         Вызывает Log->LogError(FText::Format( LOCTEXT("InvalidParent", "IK Rig is running on a skeleton with a required bone, '{0}', that expected to have a valid parent. The expected parent was, '{1}'."), FText::FromName(RequiredBone), FText::FromName(AssetParentName)))
288       Переходит к следующей итерации — continue;
291     Объявляет — const FName& InputParentName = InputSkeleton.BoneNames[InputParentIndex];
292     Если (AssetParentName != InputParentName)
294       Если (Log)
297         Вызывает Log->LogWarning(FText::Format( LOCTEXT("UnexpectedParent", "IK Rig is running on a skeleton with a required bone, '{0}', that has a different parent '{1}'. The expected parent was, '{2}'."), FText::FromName(RequiredBone), FText::FromName(InputParentName), FText::FromName(AssetParentName)))
304       Переходит к следующей итерации — continue;
309 Возвращает bAllParentsValid
```

<a id="sym-68623"></a>

## FIKRigProcessor::SetInputPoseGlobal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 312 · function

```
void FIKRigProcessor::SetInputPoseGlobal(const TArray<FTransform> & InGlobalBoneTransforms)
```

AST · строки 312–320

```
314 Если (!ensure(bInitialized))
316   Завершает вызов без значения
318 Вызывает check(InGlobalBoneTransforms.Num() == Skeleton.CurrentPoseGlobal.Num())
319 Записывает в Skeleton.CurrentPoseGlobal значение InGlobalBoneTransforms
```

<a id="sym-68624"></a>

## FIKRigProcessor::SetInputBoneGlobal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 322 · function

```
void FIKRigProcessor::SetInputBoneGlobal(const int32 & InBoneIndex,const FTransform & InGlobalBoneTransform)
```

AST · строки 322–329

```
324 Если (!ensure(Skeleton.CurrentPoseGlobal.IsValidIndex(InBoneIndex)))
326   Завершает вызов без значения
328 Записывает в Skeleton.CurrentPoseGlobal[InBoneIndex] значение InGlobalBoneTransform
```

<a id="sym-68625"></a>

## FIKRigProcessor::SetInputPoseToRefPose

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 331 · function

```
void FIKRigProcessor::SetInputPoseToRefPose()
```

AST · строки 331–339

```
333 Если (!ensure(bInitialized))
335   Завершает вызов без значения
338 Записывает в Skeleton.CurrentPoseGlobal значение Skeleton.RefPoseGlobal
```

<a id="sym-68626"></a>

## FIKRigProcessor::ApplyGoalsFromOtherContainer

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 341 · function

```
void FIKRigProcessor::ApplyGoalsFromOtherContainer(const FIKRigGoalContainer & InGoalContainer)
```

AST · строки 341–347

```
343 Перебор — for (const FIKRigGoal& InGoal : InGoalContainer.GetGoalArray())
345   Вызывает SetIKGoal(InGoal)
```

<a id="sym-68627"></a>

## FIKRigProcessor::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 349 · function

```
void FIKRigProcessor::SetIKGoal(const FIKRigGoal & InGoal)
```

AST · строки 349–357

```
351 Если (!ensure(bInitialized))
353   Завершает вызов без значения
356 Вызывает GoalContainer.SetIKGoal(InGoal)
```

<a id="sym-68628"></a>

## FIKRigProcessor::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 359 · function

```
void FIKRigProcessor::SetIKGoal(const UIKRigEffectorGoal * InGoal)
```

AST · строки 359–367

```
361 Если (!ensure(bInitialized))
363   Завершает вызов без значения
366 Вызывает GoalContainer.SetIKGoal(InGoal)
```

<a id="sym-68629"></a>

## FIKRigProcessor::Solve

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 369 · function

```
void FIKRigProcessor::Solve(const FTransform & ComponentToWorld)
```

AST · строки 369–407

```
372 Если (GoalContainer.NeedsInitialized())
375   Объявляет — TArray<FTransform> InputPoseGlobal = Skeleton.CurrentPoseGlobal;
377   Объявляет — FIKRigGoalContainer CopiedGoalContainer = GoalContainer;
379   Вызывает Initialize(AssetInitializedWith, Skeleton.SkeletalMesh, CopiedGoalContainer)
381   Если (IsInitialized())
383     Вызывает SetInputPoseGlobal(InputPoseGlobal)
387 Если (!bInitialized)
389   Завершает вызов без значения
393 Вызывает Skeleton.UpdateAllLocalTransformFromGlobal()
396 Вызывает ResolveFinalGoalTransforms(ComponentToWorld)
399 Перебор — for (FInstancedStruct& SolverStruct : Solvers)
401   Объявляет — FIKRigSolverBase* Solver = SolverStruct.GetMutablePtr<FIKRigSolverBase>();
402   Если (Solver->IsEnabled())
404     Вызывает Solver->Solve(Skeleton, GoalContainer)
```

<a id="sym-68630"></a>

## FIKRigProcessor::GetOutputPoseGlobal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 409 · function

```
void FIKRigProcessor::GetOutputPoseGlobal(TArray<FTransform> & OutputPoseGlobal) const
```

Выполняет присваивание OutputPoseGlobal из Skeleton.CurrentPoseGlobal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 409–413

```
412 Записывает в OutputPoseGlobal значение Skeleton.CurrentPoseGlobal
```

<a id="sym-68631"></a>

## FIKRigProcessor::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 415 · function

```
void FIKRigProcessor::Reset()
```

AST · строки 415–422

```
417 Вызывает Solvers.Reset()
418 Вызывает GoalContainer.Empty()
419 Вызывает GoalBones.Reset()
420 Вызывает Skeleton.Reset()
421 Вызывает SetNeedsInitialized()
```

<a id="sym-68632"></a>

## FIKRigProcessor::SetNeedsInitialized

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 424 · function

```
void FIKRigProcessor::SetNeedsInitialized()
```

AST · строки 424–428

```
426 Записывает в bInitialized значение false
427 Записывает в bTriedToInitialize значение false
```

<a id="sym-68633"></a>

## FIKRigProcessor::GetSolver

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 430 · function

```
const FIKRigSolverBase * FIKRigProcessor::GetSolver(const int32 InSolverIndex) const
```

AST · строки 430–438

```
432 Если (Solvers.IsValidIndex(InSolverIndex))
434   Возвращает Solvers[InSolverIndex].GetPtr<FIKRigSolverBase>()
437 Возвращает nullptr
```

<a id="sym-68634"></a>

## FIKRigProcessor::CopyAllSettingsFromAsset

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 440 · function

```
void FIKRigProcessor::CopyAllSettingsFromAsset(const UIKRigDefinition * SourceAsset)
```

AST · строки 440–468

```
442 Если (!IsValid(SourceAsset))
444   Завершает вызов без значения
447 Если (!bInitialized)
449   Завершает вызов без значения
453 Объявляет — const TArray<UIKRigEffectorGoal*>& AssetGoals = SourceAsset->GetGoalArray();
454 Перебор — for (const UIKRigEffectorGoal* AssetGoal : AssetGoals)
456   Вызывает SetIKGoal(AssetGoal)
460 Объявляет — const TArray<FInstancedStruct>& AssetSolverStructs = SourceAsset->GetSolverStructs();
461 Вызывает check(Solvers.Num() == AssetSolverStructs.Num())
462 Цикл — for (int32 SolverIndex=0; SolverIndex<Solvers.Num(); ++SolverIndex)
464   Объявляет — const FIKRigSolverBase& AssetSolver = AssetSolverStructs[SolverIndex].Get<FIKRigSolverBase>();
465   Объявляет — FIKRigSolverBase& RunningSolver = Solvers[SolverIndex].GetMutable<FIKRigSolverBase>();
466   Вызывает RunningSolver.UpdateSettingsFromAsset(AssetSolver)
```

<a id="sym-68635"></a>

## FIKRigProcessor::GetGoalContainer

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 470 · function

```
const FIKRigGoalContainer & FIKRigProcessor::GetGoalContainer() const
```

Границы Ctags · строки 470–474

```
472 Вызывает ensure(bInitialized)
473 Возвращает GoalContainer
```

<a id="sym-68636"></a>

## FIKRigProcessor::GetGoalContainer

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 476 · function

```
FIKRigGoalContainer & FIKRigProcessor::GetGoalContainer()
```

Границы Ctags · строки 476–480

```
478 Вызывает ensure(bInitialized)
479 Возвращает GoalContainer
```

<a id="sym-68637"></a>

## FIKRigProcessor::GetGoalBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 482 · function

```
const FGoalBone * FIKRigProcessor::GetGoalBone(const FName & GoalName) const
```

Возвращает результат GoalBones.Find с аргументами GoalName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает GoalBones.Find(GoalName)
```

<a id="sym-68638"></a>

## FIKRigProcessor::GetSkeletonWriteable

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 487 · function

```
FIKRigSkeleton & FIKRigProcessor::GetSkeletonWriteable()
```

Границы Ctags · строки 487–490

```
489 Возвращает Skeleton
```

<a id="sym-68639"></a>

## FIKRigProcessor::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 492 · function

```
const FIKRigSkeleton & FIKRigProcessor::GetSkeleton() const
```

Границы Ctags · строки 492–495

```
494 Возвращает Skeleton
```

<a id="sym-68640"></a>

## FIKRigProcessor::ResolveFinalGoalTransforms

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigProcessor.cpp, строка 497 · function

```
void FIKRigProcessor::ResolveFinalGoalTransforms(const FTransform & WorldToComponent)
```

AST · строки 497–587

```
499 Перебор — for (FIKRigGoal& Goal : GoalContainer.Goals)
501   Если (!GoalBones.Contains(Goal.Name))
505     Переходит к следующей итерации — continue;
508   Объявляет — const FGoalBone& GoalBone = GoalBones[Goal.Name];
509   Объявляет — const FTransform& InputPoseBoneTransform = Skeleton.CurrentPoseGlobal[GoalBone.BoneIndex];
511   Объявляет — FVector ComponentSpaceGoalPosition = Goal.Position;
512   Объявляет — FQuat ComponentSpaceGoalRotation = Goal.Rotation.Quaternion();
516   Объявляет — int SourceBoneIndex = INDEX_NONE;
517   Если (Goal.TransformSource == EIKRigGoalTransformSource::Bone && Goal.SourceBone.BoneName != NAME_None)
519     Записывает в SourceBoneIndex значение Skeleton.GetBoneIndexFromName(Goal.SourceBone.BoneName)
522   Если (SourceBoneIndex != INDEX_NONE)
524     Записывает в ComponentSpaceGoalPosition значение Skeleton.CurrentPoseGlobal[SourceBoneIndex].GetLocation()
526   Иначе
529     Выбор ветви — switch (Goal.PositionSpace)
531       Ветка EIKRigGoalSpace::Additive
533         Записывает в ComponentSpaceGoalPosition значение Skeleton.CurrentPoseGlobal[GoalBone.BoneIndex].GetLocation() + Goal.Position
534         Выходит из ближайшего цикла или switch — break;
535       Ветка EIKRigGoalSpace::Component
537         Выходит из ближайшего цикла или switch — break;
538       Ветка EIKRigGoalSpace::World
540         Записывает в ComponentSpaceGoalPosition значение WorldToComponent.TransformPosition(Goal.Position)
541         Выходит из ближайшего цикла или switch — break;
542       Ветка default
543         Вызывает checkNoEntry()
544         Выходит из ближайшего цикла или switch — break;
549   Если (SourceBoneIndex != INDEX_NONE)
551     Записывает в ComponentSpaceGoalRotation значение Skeleton.CurrentPoseGlobal[SourceBoneIndex].GetRotation()
553   Иначе
555     Выбор ветви — switch (Goal.RotationSpace)
557       Ветка EIKRigGoalSpace::Additive
559         Записывает в ComponentSpaceGoalRotation значение Goal.Rotation.Quaternion() * Skeleton.CurrentPoseGlobal[GoalBone.BoneIndex].GetRotation()
560         Выходит из ближайшего цикла или switch — break;
561       Ветка EIKRigGoalSpace::Component
563         Выходит из ближайшего цикла или switch — break;
564       Ветка EIKRigGoalSpace::World
566         Записывает в ComponentSpaceGoalRotation значение WorldToComponent.TransformRotation(Goal.Rotation.Quaternion())
567         Выходит из ближайшего цикла или switch — break;
568       Ветка default
569         Вызывает checkNoEntry()
570         Выходит из ближайшего цикла или switch — break;
577   Записывает в Goal.FinalBlendedPosition значение FMath::Lerp( InputPoseBoneTransform.GetTranslation(), ComponentSpaceGoalPosition, Goal.PositionAlpha)
582   Записывает в Goal.FinalBlendedRotation значение FQuat::Slerp( InputPoseBoneTransform.GetRotation(), ComponentSpaceGoalRotation, Goal.RotationAlpha)
```

<a id="sym-68641"></a>

## FIKRigInputSkeleton::FIKRigInputSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 15 · function

```
FIKRigInputSkeleton::FIKRigInputSkeleton(const USkeletalMesh * SkeletalMesh)
```

Передаёт управление Initialize с аргументами SkeletalMesh. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Initialize(SkeletalMesh)
```

<a id="sym-68642"></a>

## FIKRigInputSkeleton::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 20 · function

```
void FIKRigInputSkeleton::Initialize(const USkeletalMesh * InSkeletalMesh)
```

AST · строки 20–38

```
22 Вызывает Reset()
24 Если (!InSkeletalMesh)
26   Завершает вызов без значения
29 Записывает в SkeletalMesh значение InSkeletalMesh
30 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
31 Объявляет — const TArray<FMeshBoneInfo>& BoneInfo = RefSkeleton.GetRefBoneInfo();
32 Цикл — for (int32 BoneIndex=0; BoneIndex<BoneInfo.Num(); ++BoneIndex)
34   Вызывает BoneNames.Add(BoneInfo[BoneIndex].Name)
35   Вызывает ParentIndices.Add(BoneInfo[BoneIndex].ParentIndex)
36   Вызывает LocalRefPose.Add(RefSkeleton.GetRefBonePose()[BoneIndex])
```

<a id="sym-68643"></a>

## FIKRigInputSkeleton::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 40 · function

```
void FIKRigInputSkeleton::Reset()
```

AST · строки 40–43

```
42 Записывает в *this значение FIKRigInputSkeleton()
```

<a id="sym-68644"></a>

## FIKRigSkeleton::SetInputSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 45 · function

```
void FIKRigSkeleton::SetInputSkeleton(const USkeletalMesh * InSkeletalMesh,const TArray<FName> & InExcludedBones)
```

AST · строки 45–49

```
47 Объявляет — const FIKRigInputSkeleton InputSkeleton = FIKRigInputSkeleton(InSkeletalMesh);
48 Вызывает SetInputSkeleton(InputSkeleton, InExcludedBones)
```

<a id="sym-68645"></a>

## FIKRigSkeleton::SetInputSkeleton

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 51 · function

```
void FIKRigSkeleton::SetInputSkeleton(const FIKRigInputSkeleton & InputSkeleton,const TArray<FName> & InExcludedBones)
```

AST с фрагментами · строки 51–89

```
53 Вызывает check(InputSkeleton.BoneNames.Num() == InputSkeleton.ParentIndices.Num() && InputSkeleton.BoneNames.Num() == InputSkeleton.LocalRefPose.Num())
57 Вызывает Reset()
60 Записывает в SkeletalMesh значение InputSkeleton.SkeletalMesh
63 Записывает в BoneNames значение InputSkeleton.BoneNames
64 Записывает в ParentIndices значение InputSkeleton.ParentIndices
67 Записывает в ExcludedBones значение InExcludedBones
70 Объявляет — TArray<FTransform> CompactRefPoseLocal;
72 Цикл — for (int32 BoneIndex=0; BoneIndex<InputSkeleton.BoneNames.Num(); ++BoneIndex)
75   Вызывает CompactRefPoseLocal.Add(InputSkeleton.LocalRefPose[BoneIndex])
79 Вызывает ConvertLocalPoseToGlobal(ParentIndices, CompactRefPoseLocal, RefPoseGlobal)
82 Записывает в CurrentPoseGlobal значение RefPoseGlobal
85 Вызывает UpdateAllLocalTransformFromGlobal()
88 Вызывает CachedEndOfBranchIndices.Init(FIKRIGSKELETON_INVALID_EO_BRANCH_INDEX, ParentIndices.Num())
```

<a id="sym-68646"></a>

## FIKRigSkeleton::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 91 · function

```
void FIKRigSkeleton::Reset()
```

AST · строки 91–94

```
93 Записывает в *this значение FIKRigSkeleton()
```

<a id="sym-68647"></a>

## FIKRigSkeleton::GetBoneIndexFromName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 96 · function

```
int32 FIKRigSkeleton::GetBoneIndexFromName(const FName InName) const
```

AST · строки 96–107

```
98 Цикл — for (int32 Index=0; Index<BoneNames.Num(); ++Index)
100   Если (InName == BoneNames[Index])
102     Возвращает Index
106 Возвращает INDEX_NONE
```

<a id="sym-68648"></a>

## FIKRigSkeleton::GetBoneNameFromIndex

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 109 · function

```
const FName & FIKRigSkeleton::GetBoneNameFromIndex(const int32 BoneIndex) const
```

Границы Ctags · строки 109–118

```
111 Если (BoneNames.IsValidIndex(BoneIndex))
113   Возвращает BoneNames[BoneIndex]
116 Объявляет — static const FName InvalidName(NAME_None);
117 Возвращает InvalidName
```

<a id="sym-68649"></a>

## FIKRigSkeleton::GetParentIndex

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 120 · function

```
int32 FIKRigSkeleton::GetParentIndex(const int32 BoneIndex) const
```

AST · строки 120–128

```
122 Если (!BoneNames.IsValidIndex(BoneIndex))
124   Возвращает INDEX_NONE
127 Возвращает ParentIndices[BoneIndex]
```

<a id="sym-68650"></a>

## FIKRigSkeleton::GetParentIndexThatIsNotExcluded

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 130 · function

```
int32 FIKRigSkeleton::GetParentIndexThatIsNotExcluded(const int32 BoneIndex) const
```

AST · строки 130–144

```
133 Объявляет — int32 ParentIndex = GetParentIndex(BoneIndex);
134 Цикл с условием — while(ParentIndex != INDEX_NONE)
136   Если (!IsBoneExcluded(ParentIndex))
138     Выходит из ближайшего цикла или switch — break;
140   Записывает в ParentIndex значение GetParentIndex(ParentIndex)
143 Возвращает ParentIndex
```

<a id="sym-68651"></a>

## FIKRigSkeleton::GetChildIndices

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 146 · function

```
int32 FIKRigSkeleton::GetChildIndices(const int32 ParentBoneIndex,TArray<int32> & Children) const
```

AST · строки 146–163

```
148 Вызывает Children.Reset()
150 Объявляет — const int32 LastBranchIndex = GetCachedEndOfBranchIndex(ParentBoneIndex);
151 Если (LastBranchIndex != INDEX_NONE)
153   Цикл — for (int32 BoneIndex = ParentBoneIndex + 1; BoneIndex <= LastBranchIndex; BoneIndex++)
155     Если (GetParentIndex(BoneIndex) == ParentBoneIndex)
157       Вызывает Children.Add(BoneIndex)
162 Возвращает Children.Num()
```

<a id="sym-68652"></a>

## FIKRigSkeleton::GetChildrenIndicesRecursive

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 165 · function

```
void FIKRigSkeleton::GetChildrenIndicesRecursive(const int32 BoneIndex,TArray<int32> & OutChildren) const
```

AST · строки 165–178

```
167 Объявляет — const int32 LastBranchIndex = GetCachedEndOfBranchIndex(BoneIndex);
168 Если (LastBranchIndex == INDEX_NONE)
171   Завершает вызов без значения
174 Цикл — for (int32 ChildBoneIndex = BoneIndex + 1; ChildBoneIndex <= LastBranchIndex; ChildBoneIndex++)
176   Вызывает OutChildren.Add(ChildBoneIndex)
```

<a id="sym-68653"></a>

## FIKRigSkeleton::GetCachedEndOfBranchIndex

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 180 · function

```
int32 FIKRigSkeleton::GetCachedEndOfBranchIndex(const int32 InBoneIndex) const
```

AST · строки 180–228

```
182 Если (!CachedEndOfBranchIndices.IsValidIndex(InBoneIndex))
184   Возвращает INDEX_NONE
188 Если (CachedEndOfBranchIndices[InBoneIndex] != FIKRIGSKELETON_INVALID_EO_BRANCH_INDEX)
190   Возвращает CachedEndOfBranchIndices[InBoneIndex]
193 Объявляет — const int32 NumBones = BoneNames.Num();
196 Если (InBoneIndex == 0 || InBoneIndex + 1 >= NumBones)
198   Записывает в CachedEndOfBranchIndices[InBoneIndex] значение NumBones-1
199   Возвращает CachedEndOfBranchIndices[InBoneIndex]
202 Записывает в CachedEndOfBranchIndices[InBoneIndex] значение INDEX_NONE
205 Объявляет — const int32 StartParentIndex = GetParentIndex(InBoneIndex);
207 Объявляет — int32 BoneIndex = InBoneIndex + 1;
208 Объявляет — int32 ParentIndex = GetParentIndex(BoneIndex);
212 Объявляет — int32 BoneIndexAtEndOfBranch = FIKRIGSKELETON_INVALID_EO_BRANCH_INDEX;
213 Цикл с условием — while (ParentIndex > StartParentIndex)
215   Записывает в BoneIndexAtEndOfBranch значение BoneIndex
216   Операция — BoneIndex++
217   Если (BoneIndex >= NumBones)
219     Выходит из ближайшего цикла или switch — break;
221   Записывает в ParentIndex значение GetParentIndex(BoneIndex)
225 Записывает в CachedEndOfBranchIndices[InBoneIndex] значение BoneIndexAtEndOfBranch
227 Возвращает CachedEndOfBranchIndices[InBoneIndex]
```

<a id="sym-68654"></a>

## FIKRigSkeleton::ConvertLocalPoseToGlobal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 230 · function

```
void FIKRigSkeleton::ConvertLocalPoseToGlobal(const TArray<int32> & InParentIndices,const TArray<FTransform> & InLocalPose,TArray<FTransform> & OutGlobalPose)
```

AST · строки 230–251

```
235 Вызывает check(InLocalPose.Num() == InParentIndices.Num())
237 Вызывает OutGlobalPose.Reset()
238 Цикл — for (int32 BoneIndex=0; BoneIndex<InLocalPose.Num(); ++BoneIndex)
240   Объявляет — const int32 ParentIndex = InParentIndices[BoneIndex];
241   Если (ParentIndex == INDEX_NONE)
243     Вызывает OutGlobalPose.Add(InLocalPose[BoneIndex])
244     Переходит к следующей итерации — continue;
247   Объявляет — const FTransform& ChildLocalTransform = InLocalPose[BoneIndex];
248   Объявляет — const FTransform& ParentGlobalTransform = OutGlobalPose[ParentIndex];
249   Вызывает OutGlobalPose.Add(ChildLocalTransform * ParentGlobalTransform)
```

<a id="sym-68655"></a>

## FIKRigSkeleton::UpdateAllGlobalTransformFromLocal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 253 · function

```
void FIKRigSkeleton::UpdateAllGlobalTransformFromLocal()
```

AST · строки 253–261

```
256 Записывает в CurrentPoseGlobal значение CurrentPoseLocal
257 Цикл — for (int32 BoneIndex=0; BoneIndex<CurrentPoseLocal.Num(); ++BoneIndex)
259   Вызывает UpdateGlobalTransformFromLocal(BoneIndex)
```

<a id="sym-68656"></a>

## FIKRigSkeleton::UpdateGlobalTransformFromLocal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 263 · function

```
void FIKRigSkeleton::UpdateGlobalTransformFromLocal(const int32 BoneIndex)
```

AST · строки 263–275

```
265 Объявляет — const int32 ParentIndex = ParentIndices[BoneIndex];
266 Если (ParentIndex == INDEX_NONE)
268   Записывает в CurrentPoseGlobal[BoneIndex] значение CurrentPoseLocal[BoneIndex]
269   Завершает вызов без значения
272 Объявляет — const FTransform& ChildLocalTransform = CurrentPoseLocal[BoneIndex];
273 Объявляет — const FTransform& ParentGlobalTransform = CurrentPoseGlobal[ParentIndex];
274 Записывает в CurrentPoseGlobal[BoneIndex] значение ChildLocalTransform * ParentGlobalTransform
```

<a id="sym-68657"></a>

## FIKRigSkeleton::UpdateAllLocalTransformFromGlobal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 277 · function

```
void FIKRigSkeleton::UpdateAllLocalTransformFromGlobal()
```

AST · строки 277–285

```
280 Записывает в CurrentPoseLocal значение CurrentPoseGlobal
281 Цикл — for (int32 BoneIndex=0; BoneIndex<CurrentPoseGlobal.Num(); ++BoneIndex)
283   Вызывает UpdateLocalTransformFromGlobal(BoneIndex)
```

<a id="sym-68658"></a>

## FIKRigSkeleton::UpdateLocalTransformFromGlobal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 287 · function

```
void FIKRigSkeleton::UpdateLocalTransformFromGlobal(const int32 BoneIndex)
```

AST · строки 287–300

```
289 Объявляет — const int32 ParentIndex = ParentIndices[BoneIndex];
290 Если (ParentIndex == INDEX_NONE)
292   Записывает в CurrentPoseLocal[BoneIndex] значение CurrentPoseGlobal[BoneIndex]
293   Завершает вызов без значения
296 Объявляет — const FTransform& ChildGlobal = CurrentPoseGlobal[BoneIndex];
297 Объявляет — const FTransform& ParentGlobal = CurrentPoseGlobal[ParentIndex];
298 Записывает в CurrentPoseLocal[BoneIndex] значение ChildGlobal.GetRelativeTransform(ParentGlobal)
299 Вызывает CurrentPoseLocal[BoneIndex].NormalizeRotation()
```

<a id="sym-68659"></a>

## FIKRigSkeleton::PropagateGlobalPoseBelowBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 302 · function

```
void FIKRigSkeleton::PropagateGlobalPoseBelowBone(const int32 StartBoneIndex)
```

AST · строки 302–313

```
304 Объявляет — const int32 LastBranchIndex = GetCachedEndOfBranchIndex(StartBoneIndex);
305 Если (LastBranchIndex != INDEX_NONE)
307   Цикл — for (int32 BoneIndex=StartBoneIndex+1; BoneIndex<=LastBranchIndex; ++BoneIndex)
309     Вызывает UpdateGlobalTransformFromLocal(BoneIndex)
310     Вызывает UpdateLocalTransformFromGlobal(BoneIndex)
```

<a id="sym-68660"></a>

## FIKRigSkeleton::IsBoneInDirectLineage

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 315 · function

```
bool FIKRigSkeleton::IsBoneInDirectLineage(const FName & Child,const FName & PotentialParent) const
```

AST · строки 315–340

```
317 Объявляет — const int32 ChildIndex = GetBoneIndexFromName(Child);
318 Если (ChildIndex == INDEX_NONE)
320   Возвращает false
323 Объявляет — const int32 PotentialParentIndex = GetBoneIndexFromName(PotentialParent);
324 Если (PotentialParentIndex == INDEX_NONE)
326   Возвращает false
329 Объявляет — int32 NextParentIndex = ChildIndex;
330 Цикл с условием — while(NextParentIndex != INDEX_NONE)
332   Если (NextParentIndex == PotentialParentIndex)
334     Возвращает true
336   Записывает в NextParentIndex значение ParentIndices[NextParentIndex]
339 Возвращает false
```

<a id="sym-68661"></a>

## FIKRigSkeleton::IsBoneExcluded

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 342 · function

```
bool FIKRigSkeleton::IsBoneExcluded(const int32 BoneIndex) const
```

AST · строки 342–350

```
344 Если (ensure(BoneNames.IsValidIndex(BoneIndex)))
346   Возвращает ExcludedBones.Contains(BoneNames[BoneIndex])
349 Возвращает false
```

<a id="sym-68662"></a>

## FIKRigSkeleton::NormalizeRotations

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 352 · function

```
void FIKRigSkeleton::NormalizeRotations(TArray<FTransform> & Transforms)
```

AST · строки 352–358

```
354 Перебор — for (FTransform& Transform : Transforms)
356   Вызывает Transform.NormalizeRotation()
```

<a id="sym-68663"></a>

## FIKRigSkeleton::GetChainsInList

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 360 · function

```
void FIKRigSkeleton::GetChainsInList(const TArray<int32> & SelectedBones,TArray<FBoneChain> & OutChains) const
```

AST · строки 360–408

```
363 Если (SelectedBones.IsEmpty())
365   Завершает вызов без значения
369 Объявляет — TSet<int32> SelectedParentIndices;
370 Перебор — for (const int32 SelectedBone : SelectedBones)
372   Вызывает SelectedParentIndices.Add(GetParentIndex(SelectedBone))
376 Перебор — for (const int32 SelectedBone : SelectedBones)
379   Если (SelectedParentIndices.Contains(SelectedBone))
381     Переходит к следующей итерации — continue;
385   Объявляет — int32 ChainStart;
386   Объявляет — const int32 ChainEnd = SelectedBone;
387   Объявляет — int32 ParentIndex = SelectedBone;
388   Цикл с условием — while (true)
390     Записывает в ChainStart значение ParentIndex
391     Записывает в ParentIndex значение GetParentIndex(ParentIndex)
392     Если (ParentIndex == INDEX_NONE)
394       Выходит из ближайшего цикла или switch — break;
396     Если (!SelectedBones.Contains(ParentIndex))
398       Выходит из ближайшего цикла или switch — break;
402   Объявляет — const FName ChainName = NAME_None;
403   Объявляет — const FName StartBoneName = GetBoneNameFromIndex(ChainStart);
404   Объявляет — const FName EndBoneName = GetBoneNameFromIndex(ChainEnd);
405   Объявляет — const FName GoalName = NAME_None;
406   Вызывает OutChains.Add(FBoneChain(ChainName, StartBoneName, EndBoneName, GoalName))
```

<a id="sym-68664"></a>

## FIKRigSkeleton::ValidateChainAndGetBones

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 410 · function

```
bool FIKRigSkeleton::ValidateChainAndGetBones(const FBoneChain & BoneChain,TArray<int32> & OutBoneIndices) const
```

AST · строки 410–455

```
412 Вызывает OutBoneIndices.Reset()
415 Объявляет — const int32 StartIndex = GetBoneIndexFromName(BoneChain.StartBone.BoneName);
416 Объявляет — const int32 EndIndex = GetBoneIndexFromName(BoneChain.EndBone.BoneName);
417 Объявляет — const bool bFoundStartBone = StartIndex > INDEX_NONE;
418 Объявляет — const bool bFoundEndBone = EndIndex > INDEX_NONE;
421 Объявляет — const bool bIsWellFormed = bFoundStartBone && bFoundEndBone && EndIndex >= StartIndex;
422 Если (!bIsWellFormed)
424   Возвращает false
428 Записывает в OutBoneIndices значение {EndIndex}
431 Если (EndIndex == StartIndex)
433   Возвращает true
437 Объявляет — int32 ParentIndex = GetParentIndex(EndIndex);
438 Цикл с условием — while (ParentIndex > INDEX_NONE && ParentIndex >= StartIndex)
440   Вызывает OutBoneIndices.Add(ParentIndex)
441   Записывает в ParentIndex значение GetParentIndex(ParentIndex)
445 Если (OutBoneIndices.Last() == StartIndex)
448   Вызывает Algo::Reverse(OutBoneIndices)
449   Возвращает true
453 Вызывает OutBoneIndices.Reset()
454 Возвращает false
```

<a id="sym-68665"></a>

## FIKRigSkeleton::GetMirroredBoneIndices

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 457 · function

```
bool FIKRigSkeleton::GetMirroredBoneIndices(const TArray<int32> & BoneIndices,TArray<int32> & OutMirroredIndices) const
```

AST · строки 457–575

```
461 Объявляет — auto GetDistancesToAllBones = [this](const FVector& InPoint, TArray<float>& OutDistances) { OutDistances.SetNumUninitialized(RefPoseGlobal.Num()); int32 Index = 0; for (const FTransform& BoneTransform : RefPoseGlobal) { OutDistances[Index] = static_cast<float>(FVector::Distance(InPoint, BoneTransform.GetLocation())); ++Index; } };
472 Объявляет — auto GetBonesWithinDistance = [this](const float MaxDistance, const TArray<float>& InDistances, TArray<int32>& OutBoneIndices) { OutBoneIndices.Reset(); int32 Index = 0; for (const float& Distance : InDistances) { if (Distance < MaxDistance) { OutBoneIndices.Add(Index); } ++Index; } return !OutBoneIndices.IsEmpty(); };
487 Объявляет — auto GetBoneWithClosestName = [this](const FName BaseName, const TArray<int32>& InBoneIndices) -> int32 { check(!InBoneIndices.IsEmpty()); int32 BoneWithClosestNameToBaseName = InBoneIndices[0]; const FString BaseNameStr = BaseName.ToString().ToLower(); float HighestScore = -1.f; for (const int32 BoneIndex : InBoneIndices) { FString CurrentNameStr = BoneNames[BoneIndex].ToString().ToLower(); float WorstCase = static_cast<float>(BaseNameStr.Len() + CurrentNameStr.Len()); WorstCase = WorstCase < 1.0f ? 1.0f : WorstCase; const float Score = 1.0f - (static_cast<float>(Algo::LevenshteinDistance(BaseNameStr, CurrentNameStr)) / WorstCase); if (Score > HighestScore) { HighestScore = Score; BoneWithClosestNameToBaseName = BoneIndex; } } return BoneWithClosestNameToBaseName; };
509 Объявляет — auto GetBoundingSphere = [this]()->FSphere { TArray<FVector> Points; Points.AddUninitialized(RefPoseGlobal.Num()); int32 Index=0; for (const FTransform& BoneTransform : RefPoseGlobal) { Points[Index] = BoneTransform.GetLocation(); ++Index; } return FSphere(&Points[0], Points.Num()); };
523 Объявляет — const FSphere BoundingSphere = GetBoundingSphere();
524 Если (BoundingSphere.W < KINDA_SMALL_NUMBER)
527   Возвращает false
530 Объявляет — const float MinSearchRadius = static_cast<float>(BoundingSphere.W) * 0.01f;
531 Объявляет — const float MaxSearchRadius = static_cast<float>(BoundingSphere.W);
532 Объявляет — const float SearchStep = MinSearchRadius * 2.f;
540 Вызывает OutMirroredIndices.Reset()
541 Перебор — for (const int32 BoneIndex : BoneIndices)
544   Объявляет — const FVector BoneLocation = RefPoseGlobal[BoneIndex].GetLocation();
545   Объявляет — const FVector MirroredLocation = BoneLocation * FVector(-1.f,1.f,1.f);
548   Объявляет — TArray<float> DistancesToAllBones;
549   Вызывает GetDistancesToAllBones(MirroredLocation, DistancesToAllBones)
552   Объявляет — TArray<int32> NearbyBones;
553   Объявляет — float SearchRadius = MinSearchRadius;
554   Цикл с условием — while(SearchRadius <= MaxSearchRadius)
556     Если (GetBonesWithinDistance(SearchRadius, DistancesToAllBones, NearbyBones))
558       Выходит из ближайшего цикла или switch — break;
560     Обновляет SearchRadius операцией += с SearchStep
561   Операция — ;
563   Если (NearbyBones.IsEmpty())
565     Вызывает OutMirroredIndices.Reset()
566     Возвращает false
570   Объявляет — int32 BestMatchBoneIndex = GetBoneWithClosestName(BoneNames[BoneIndex], NearbyBones);
571   Вызывает OutMirroredIndices.Add(BestMatchBoneIndex)
574 Возвращает true
```

<a id="sym-68666"></a>

## FIKRigSkeleton::GetMirroredBoneIndices::__anon9b3ccc360102

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 462 · function

```
FIKRigSkeleton::GetMirroredBoneIndices::__anon9b3ccc360102(const FVector& InPoint, TArray<float>& OutDistances)
```

Лямбда AST · строки 462–470

```
461 Захват лямбды — [this]
463 Вызывает OutDistances.SetNumUninitialized(RefPoseGlobal.Num())
464 Объявляет — int32 Index = 0;
465 Перебор — for (const FTransform& BoneTransform : RefPoseGlobal)
467   Записывает в OutDistances[Index] значение static_cast<float>(FVector::Distance(InPoint, BoneTransform.GetLocation()))
468   Операция — ++Index
```

<a id="sym-68667"></a>

## FIKRigSkeleton::GetMirroredBoneIndices::__anon9b3ccc360202

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 473 · function

```
FIKRigSkeleton::GetMirroredBoneIndices::__anon9b3ccc360202(const float MaxDistance, const TArray<float>& InDistances, TArray<int32>& OutBoneIndices)
```

Лямбда AST · строки 473–485

```
472 Захват лямбды — [this]
474 Вызывает OutBoneIndices.Reset()
475 Объявляет — int32 Index = 0;
476 Перебор — for (const float& Distance : InDistances)
478   Если (Distance < MaxDistance)
480     Вызывает OutBoneIndices.Add(Index)
482   Операция — ++Index
484 Возвращает !OutBoneIndices.IsEmpty()
```

<a id="sym-68668"></a>

## FIKRigSkeleton::GetMirroredBoneIndices::__anon9b3ccc360302

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 488 · function

```
int32 FIKRigSkeleton::GetMirroredBoneIndices::__anon9b3ccc360302(const FName BaseName, const TArray<int32>& InBoneIndices)
```

Лямбда AST · строки 488–507

```
487 Захват лямбды — [this]
489 Вызывает check(!InBoneIndices.IsEmpty())
490 Объявляет — int32 BoneWithClosestNameToBaseName = InBoneIndices[0];
491 Объявляет — const FString BaseNameStr = BaseName.ToString().ToLower();
492 Объявляет — float HighestScore = -1.f;
493 Перебор — for (const int32 BoneIndex : InBoneIndices)
495   Объявляет — FString CurrentNameStr = BoneNames[BoneIndex].ToString().ToLower();
496   Объявляет — float WorstCase = static_cast<float>(BaseNameStr.Len() + CurrentNameStr.Len());
497   Записывает в WorstCase значение WorstCase < 1.0f ? 1.0f : WorstCase
498   Объявляет — const float Score = 1.0f - (static_cast<float>(Algo::LevenshteinDistance(BaseNameStr, CurrentNameStr)) / WorstCase);
499   Если (Score > HighestScore)
501     Записывает в HighestScore значение Score
502     Записывает в BoneWithClosestNameToBaseName значение BoneIndex
506 Возвращает BoneWithClosestNameToBaseName
```

<a id="sym-68669"></a>

## FIKRigSkeleton::GetMirroredBoneIndices::__anon9b3ccc360402

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/IKRigSkeleton.cpp, строка 510 · function

```
FSphere FIKRigSkeleton::GetMirroredBoneIndices::__anon9b3ccc360402()
```

Лямбда AST · строки 510–520

```
509 Захват лямбды — [this]
511 Объявляет — TArray<FVector> Points;
512 Вызывает Points.AddUninitialized(RefPoseGlobal.Num())
513 Объявляет — int32 Index=0;
514 Перебор — for (const FTransform& BoneTransform : RefPoseGlobal)
516   Записывает в Points[Index] значение BoneTransform.GetLocation()
517   Операция — ++Index
519 Возвращает FSphere(&Points[0], Points.Num())
```

<a id="sym-68670"></a>

## FIKRigBodyMoverSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 12 · function

```
void FIKRigBodyMoverSolver::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

AST · строки 12–15

```
14 Записывает в BodyBoneIndex значение InIKRigSkeleton.GetBoneIndexFromName(Settings.StartBone)
```

<a id="sym-68671"></a>

## FIKRigBodyMoverSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 17 · function

```
void FIKRigBodyMoverSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

AST · строки 17–83

```
20 Если (BodyBoneIndex == INDEX_NONE)
22   Завершает вызов без значения
26 Если (AllGoalSettings.IsEmpty())
28   Завершает вызов без значения
32 Вызывает check(InIKRigSkeleton.RefPoseGlobal.IsValidIndex(BodyBoneIndex))
35 Объявляет — TArray<FVector> InitialPoints;
36 Объявляет — TArray<FVector> CurrentPoints;
37 Перебор — for (const FIKRigBodyMoverGoalSettings& GoalSetting : AllGoalSettings)
39   Объявляет — const FIKRigGoal* Goal = InGoals.FindGoalByName(GoalSetting.Goal);
40   Если (!Goal)
42     Завершает вызов без значения
45   Объявляет — const int32 BoneIndex = InIKRigSkeleton.GetBoneIndexFromName(GoalSetting.BoneName);
46   Объявляет — const FVector InitialPosition = InIKRigSkeleton.CurrentPoseGlobal[BoneIndex].GetTranslation();
47   Объявляет — const FVector GoalPosition = Goal->FinalBlendedPosition;
48   Объявляет — const FVector FinalPosition = FMath::Lerp(InitialPosition, GoalPosition, GoalSetting.InfluenceMultiplier);
50   Вызывает InitialPoints.Add(InitialPosition)
51   Вызывает CurrentPoints.Add(FinalPosition)
54 Объявляет — FVector InitialCentroid;
55 Объявляет — FVector CurrentCentroid;
56 Объявляет — const FQuat RotationOffset = GetRotationFromDeformedPoints( InitialPoints, CurrentPoints, InitialCentroid, CurrentCentroid);
63 Объявляет — const FVector Offset = (CurrentCentroid - InitialCentroid);
64 Объявляет — const FVector Weight( Offset.X > 0.f ? Settings.PositionPositiveX : Settings.PositionNegativeX, Offset.Y > 0.f ? Settings.PositionPositiveY : Settings.PositionNegativeY, Offset.Z > 0.f ? Settings.PositionPositiveZ : Settings.PositionNegativeZ);
70 Объявляет — FTransform& CurrentBodyTransform = InIKRigSkeleton.CurrentPoseGlobal[BodyBoneIndex];
71 Вызывает CurrentBodyTransform.AddToTranslation(Offset * (Weight*Settings.PositionAlpha))
74 Объявляет — FVector Euler = RotationOffset.Euler() * FVector(Settings.RotateXAlpha, Settings.RotateYAlpha, Settings.RotateZAlpha);
75 Объявляет — FQuat FinalRotationOffset = FQuat::MakeFromEuler(Euler);
77 Записывает в FinalRotationOffset значение FQuat::FastLerp(FQuat::Identity, FinalRotationOffset, Settings.RotationAlpha).GetNormalized()
79 Вызывает CurrentBodyTransform.SetRotation(FinalRotationOffset * CurrentBodyTransform.GetRotation())
82 Вызывает InIKRigSkeleton.PropagateGlobalPoseBelowBone(BodyBoneIndex)
```

<a id="sym-68672"></a>

## FIKRigBodyMoverSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 85 · function

```
void FIKRigBodyMoverSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

Передаёт управление OutRequiredBones.Add с аргументами Settings.StartBone. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает OutRequiredBones.Add(Settings.StartBone)
```

<a id="sym-68673"></a>

## FIKRigBodyMoverSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 90 · function

```
void FIKRigBodyMoverSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

AST · строки 90–96

```
92 Перебор — for (const FIKRigBodyMoverGoalSettings& GoalSetting : AllGoalSettings)
94   Вызывает OutRequiredGoals.Add(GoalSetting.Goal)
```

<a id="sym-68674"></a>

## FIKRigBodyMoverSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 98 · function

```
FIKRigSolverSettingsBase * FIKRigBodyMoverSolver::GetSolverSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 98–101

```
100 Возвращает &Settings
```

<a id="sym-68675"></a>

## FIKRigBodyMoverSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 103 · function

```
const UScriptStruct * FIKRigBodyMoverSolver::GetSolverSettingsType() const
```

Возвращает результат FIKRigBodyMoverSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FIKRigBodyMoverSettings::StaticStruct()
```

<a id="sym-68676"></a>

## FIKRigBodyMoverSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 108 · function

```
void FIKRigBodyMoverSolver::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

AST · строки 108–114

```
110 Объявляет — FIKRigBodyMoverGoalSettings GoalSettings;
111 Записывает в GoalSettings.Goal значение InNewGoal.GoalName
112 Записывает в GoalSettings.BoneName значение InNewGoal.BoneName
113 Вызывает AllGoalSettings.Add(GoalSettings)
```

<a id="sym-68677"></a>

## FIKRigBodyMoverSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 116 · function

```
void FIKRigBodyMoverSolver::OnGoalRemoved(const FName & InGoalName)
```

AST · строки 116–127

```
119 Объявляет — const int32 GoalIndex = GetIndexOfGoal(InGoalName);
120 Если (GoalIndex == INDEX_NONE)
122   Завершает вызов без значения
126 Вызывает AllGoalSettings.RemoveAt(GoalIndex)
```

<a id="sym-68678"></a>

## FIKRigBodyMoverSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 129 · function

```
void FIKRigBodyMoverSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

AST · строки 129–140

```
132 Объявляет — const int32 GoalIndex = GetIndexOfGoal(InOldName);
133 Если (GoalIndex == INDEX_NONE)
135   Завершает вызов без значения
139 Записывает в AllGoalSettings[GoalIndex].Goal значение InNewName
```

<a id="sym-68679"></a>

## FIKRigBodyMoverSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 142 · function

```
void FIKRigBodyMoverSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

AST · строки 142–153

```
145 Объявляет — const int32 GoalIndex = GetIndexOfGoal(InGoalName);
146 Если (GoalIndex == INDEX_NONE)
148   Завершает вызов без значения
152 Записывает в AllGoalSettings[GoalIndex].BoneName значение InNewBoneName
```

<a id="sym-68680"></a>

## FIKRigBodyMoverSolver::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 155 · function

```
FIKRigGoalSettingsBase * FIKRigBodyMoverSolver::GetGoalSettings(const FName & InGoalName)
```

AST · строки 155–164

```
157 Объявляет — const int32 GoalIndex = GetIndexOfGoal(InGoalName);
158 Если (GoalIndex == INDEX_NONE)
160   Возвращает nullptr
163 Возвращает &AllGoalSettings[GoalIndex]
```

<a id="sym-68681"></a>

## FIKRigBodyMoverSolver::GetGoalSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 166 · function

```
const UScriptStruct * FIKRigBodyMoverSolver::GetGoalSettingsType() const
```

Возвращает результат FIKRigBodyMoverGoalSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FIKRigBodyMoverGoalSettings::StaticStruct()
```

<a id="sym-68682"></a>

## FIKRigBodyMoverSolver::GetGoalsWithSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 171 · function

```
void FIKRigBodyMoverSolver::GetGoalsWithSettings(TSet<FName> & OutGoalsWithSettings) const
```

AST · строки 171–177

```
173 Перебор — for (const FIKRigBodyMoverGoalSettings& GoalSettings : AllGoalSettings)
175   Вызывает OutGoalsWithSettings.Add(GoalSettings.Goal)
```

<a id="sym-68683"></a>

## FIKRigBodyMoverSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 179 · function

```
void FIKRigBodyMoverSolver::SetStartBone(const FName & InStartBoneName)
```

Выполняет присваивание Settings.StartBone из InStartBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в Settings.StartBone значение InStartBoneName
```

<a id="sym-68684"></a>

## UIKRigBodyMoverController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 184 · function

```
FIKRigBodyMoverSettings UIKRigBodyMoverController::GetSolverSettings()
```

AST · строки 184–187

```
186 Возвращает *static_cast<FIKRigBodyMoverSettings*>(SolverToControl->GetSolverSettings())
```

<a id="sym-68685"></a>

## UIKRigBodyMoverController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 189 · function

```
void UIKRigBodyMoverController::SetSolverSettings(FIKRigBodyMoverSettings InSettings)
```

Передаёт управление SolverToControl->SetSolverSettings с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает SolverToControl->SetSolverSettings(&InSettings)
```

<a id="sym-68686"></a>

## UIKRigBodyMoverController::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 194 · function

```
FIKRigBodyMoverGoalSettings UIKRigBodyMoverController::GetGoalSettings(const FName InGoalName)
```

AST · строки 194–201

```
196 Если (FIKRigGoalSettingsBase* GoalSettings = SolverToControl->GetGoalSettings(InGoalName))
198   Возвращает *static_cast<FIKRigBodyMoverGoalSettings*>(GoalSettings)
200 Возвращает FIKRigBodyMoverGoalSettings()
```

<a id="sym-68687"></a>

## UIKRigBodyMoverController::SetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 203 · function

```
void UIKRigBodyMoverController::SetGoalSettings(const FName InGoalName,FIKRigBodyMoverGoalSettings InSettings)
```

Передаёт управление SolverToControl->SetGoalSettings с аргументами InGoalName, &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает SolverToControl->SetGoalSettings(InGoalName, &InSettings)
```

<a id="sym-68688"></a>

## FIKRigBodyMoverSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 210 · function

```
UIKRigSolverControllerBase * FIKRigBodyMoverSolver::GetSolverController(UObject * Outer)
```

AST · строки 210–213

```
212 Возвращает CreateControllerIfNeeded(Outer, UIKRigBodyMoverController::StaticClass())
```

<a id="sym-68689"></a>

## FIKRigBodyMoverSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 215 · function

```
FText FIKRigBodyMoverSolver::GetNiceName() const
```

AST · строки 215–218

```
217 Возвращает FText(LOCTEXT("SolverName", "Body Mover"))
```

<a id="sym-68690"></a>

## FIKRigBodyMoverSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 220 · function

```
bool FIKRigBodyMoverSolver::GetWarningMessage(FText & OutWarningMessage) const
```

AST · строки 220–235

```
222 Если (Settings.StartBone == NAME_None)
224   Записывает в OutWarningMessage значение LOCTEXT("MissingRoot", "Missing start bone.")
225   Возвращает true
228 Если (AllGoalSettings.IsEmpty())
230   Записывает в OutWarningMessage значение LOCTEXT("MissingGoal", "Missing goals.")
231   Возвращает true
234 Возвращает false
```

<a id="sym-68691"></a>

## FIKRigBodyMoverSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 237 · function

```
bool FIKRigBodyMoverSolver::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

Возвращает результат InIKRigSkeleton.IsBoneInDirectLineage с аргументами InBoneName, Settings.StartBone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает InIKRigSkeleton.IsBoneInDirectLineage(InBoneName, Settings.StartBone)
```

<a id="sym-68692"></a>

## FIKRigBodyMoverSolver::GetIndexOfGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 244 · function

```
int32 FIKRigBodyMoverSolver::GetIndexOfGoal(const FName & InGoalName) const
```

AST · строки 244–250

```
246 Возвращает AllGoalSettings.IndexOfByPredicate([&InGoalName](const FIKRigBodyMoverGoalSettings& InElement) { return InElement.Goal == InGoalName; })
```

<a id="sym-68693"></a>

## FIKRigBodyMoverSolver::GetIndexOfGoal::__anonf8bb0d400102

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigBodyMoverSolver.cpp, строка 247 · function

```
FIKRigBodyMoverSolver::GetIndexOfGoal::__anonf8bb0d400102(const FIKRigBodyMoverGoalSettings& InElement)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [&InGoalName]
248 Возвращает InElement.Goal == InGoalName
```

<a id="sym-68694"></a>

## FIKRigFullBodyIKSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 12 · function

```
void FIKRigFullBodyIKSolver::Initialize(const FIKRigSkeleton & InSkeleton)
```

AST · строки 12–57

```
15 Объявляет — int NumEffectors = 0;
16 Перебор — for (const FIKRigFBIKGoalSettings& Effector : AllGoalSettings)
18   Если (InSkeleton.GetBoneIndexFromName(Effector.BoneName) != INDEX_NONE)
20     Операция — ++NumEffectors
25 Объявляет — const bool bHasEffectors = NumEffectors > 0;
26 Объявляет — const bool bRootIsAssigned = Settings.RootBone != NAME_None;
27 Если (!(bHasEffectors && bRootIsAssigned))
29   Завершает вызов без значения
33 Вызывает Solver.Reset()
36 Цикл — for (int BoneIndex = 0; BoneIndex < InSkeleton.BoneNames.Num(); ++BoneIndex)
38   Объявляет — const FName& Name = InSkeleton.BoneNames[BoneIndex];
41   Объявляет — const int32 ParentIndex = InSkeleton.GetParentIndexThatIsNotExcluded(BoneIndex);
42   Объявляет — const FTransform OrigTransform = InSkeleton.RefPoseGlobal[BoneIndex];
43   Объявляет — const FVector InOrigPosition = OrigTransform.GetLocation();
44   Объявляет — const FQuat InOrigRotation = OrigTransform.GetRotation();
45   Объявляет — const bool bIsRoot = Name == Settings.RootBone;
46   Вызывает Solver.AddBone(Name, ParentIndex, InOrigPosition, InOrigRotation, bIsRoot)
50 Перебор — for (FIKRigFBIKGoalSettings& Effector : AllGoalSettings)
52   Записывает в Effector.IndexInSolver значение Solver.AddEffector(Effector.BoneName)
56 Вызывает Solver.Initialize()
```

<a id="sym-68695"></a>

## FIKRigFullBodyIKSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 59 · function

```
void FIKRigFullBodyIKSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

AST · строки 59–138

```
61 Если (!Solver.IsReadyToSimulate())
63   Завершает вызов без значения
66 Если (Solver.GetNumBones() != InIKRigSkeleton.BoneNames.Num())
68   Завершает вызов без значения
71 Объявляет — TArray<FTransform>& InOutTransforms = InIKRigSkeleton.CurrentPoseGlobal;
74 Цикл — for(int32 BoneIndex = 0; BoneIndex < Solver.GetNumBones(); BoneIndex++)
76   Вызывает Solver.SetBoneTransform(BoneIndex, InOutTransforms[BoneIndex])
80 Перебор — for (const FIKRigFBIKBoneSettings& BoneSetting : AllBoneSettings)
82   Объявляет — const int32 BoneIndex = Solver.GetBoneIndex(BoneSetting.Bone);
83   Если (PBIK::FBoneSettings* InternalSettings = Solver.GetBoneSettings(BoneIndex))
85     Вызывает BoneSetting.CopyToCoreStruct(*InternalSettings)
90 Перебор — for (const FIKRigFBIKGoalSettings& GoalSettings : AllGoalSettings)
92   Если (GoalSettings.IndexInSolver < 0)
94     Переходит к следующей итерации — continue;
97   Объявляет — const FIKRigGoal* Goal = InGoals.FindGoalByName(GoalSettings.Goal);
98   Если (!Goal)
100     Завершает вызов без значения
103   Объявляет — PBIK::FEffectorSettings EffectorSettings;
104   Записывает в EffectorSettings.PositionAlpha значение 1.0f
105   Записывает в EffectorSettings.RotationAlpha значение 1.0f
106   Записывает в EffectorSettings.StrengthAlpha значение GoalSettings.StrengthAlpha
107   Записывает в EffectorSettings.ChainDepth значение GoalSettings.ChainDepth
108   Записывает в EffectorSettings.PullChainAlpha значение GoalSettings.PullChainAlpha
109   Записывает в EffectorSettings.PinRotation значение GoalSettings.PinRotation
111   Вызывает Solver.SetEffectorGoal( GoalSettings.IndexInSolver, Goal->FinalBlendedPosition, Goal->FinalBlendedRotation, EffectorSettings)
119 Объявляет — FPBIKSolverSettings SolverSettings;
120 Записывает в SolverSettings.Iterations значение Settings.Iterations
121 Записывает в SolverSettings.SubIterations значение Settings.SubIterations
122 Записывает в SolverSettings.MassMultiplier значение Settings.MassMultiplier
123 Записывает в SolverSettings.bAllowStretch значение Settings.bAllowStretch
124 Записывает в SolverSettings.RootBehavior значение Settings.RootBehavior
125 Записывает в SolverSettings.PrePullRootSettings значение Settings.PrePullRootSettings
126 Записывает в SolverSettings.GlobalPullChainAlpha значение Settings.GlobalPullChainAlpha
127 Записывает в SolverSettings.MaxAngle значение Settings.MaxAngle
128 Записывает в SolverSettings.OverRelaxation значение Settings.OverRelaxation
131 Вызывает Solver.Solve(SolverSettings)
134 Цикл — for(int32 BoneIndex = 0; BoneIndex < Solver.GetNumBones(); BoneIndex++)
136   Вызывает Solver.GetBoneGlobalTransform(BoneIndex, InOutTransforms[BoneIndex])
```

<a id="sym-68696"></a>

## FIKRigFullBodyIKSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 140 · function

```
void FIKRigFullBodyIKSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

AST · строки 140–148

```
142 Вызывает OutRequiredBones.Add(Settings.RootBone)
144 Перебор — for (const FIKRigFBIKGoalSettings& GoalSettings : AllGoalSettings)
146   Вызывает OutRequiredBones.Add(GoalSettings.BoneName)
```

<a id="sym-68697"></a>

## FIKRigFullBodyIKSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 150 · function

```
void FIKRigFullBodyIKSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

AST · строки 150–156

```
152 Перебор — for (const FIKRigFBIKGoalSettings& GoalSettings : AllGoalSettings)
154   Вызывает OutRequiredGoals.Add(GoalSettings.Goal)
```

<a id="sym-68698"></a>

## FIKRigFullBodyIKSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 158 · function

```
FIKRigSolverSettingsBase * FIKRigFullBodyIKSolver::GetSolverSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 158–161

```
160 Возвращает &Settings
```

<a id="sym-68699"></a>

## FIKRigFullBodyIKSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 163 · function

```
const UScriptStruct * FIKRigFullBodyIKSolver::GetSolverSettingsType() const
```

Возвращает результат FIKRigFBIKSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает FIKRigFBIKSettings::StaticStruct()
```

<a id="sym-68700"></a>

## FIKRigFullBodyIKSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 170 · function

```
void FIKRigFullBodyIKSolver::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

Передаёт управление AllGoalSettings.Emplace с аргументами InNewGoal.GoalName, InNewGoal.BoneName. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает AllGoalSettings.Emplace(InNewGoal.GoalName, InNewGoal.BoneName)
```

<a id="sym-68701"></a>

## FIKRigFullBodyIKSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 175 · function

```
void FIKRigFullBodyIKSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

AST · строки 175–186

```
178 Объявляет — const int32 GoalIndex = GetIndexOfGoal(InOldName);
179 Если (GoalIndex == INDEX_NONE)
181   Завершает вызов без значения
185 Записывает в AllGoalSettings[GoalIndex].Goal значение InNewName
```

<a id="sym-68702"></a>

## FIKRigFullBodyIKSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 188 · function

```
void FIKRigFullBodyIKSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InBoneName)
```

AST · строки 188–199

```
191 Объявляет — const int32 GoalIndex = GetIndexOfGoal(InGoalName);
192 Если (GoalIndex == INDEX_NONE)
194   Завершает вызов без значения
198 Записывает в AllGoalSettings[GoalIndex].BoneName значение InBoneName
```

<a id="sym-68703"></a>

## FIKRigFullBodyIKSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 201 · function

```
void FIKRigFullBodyIKSolver::OnGoalRemoved(const FName & InGoalName)
```

AST · строки 201–212

```
204 Объявляет — const int32 GoalIndex = GetIndexOfGoal(InGoalName);
205 Если (GoalIndex == INDEX_NONE)
207   Завершает вызов без значения
211 Вызывает AllGoalSettings.RemoveAt(GoalIndex)
```

<a id="sym-68704"></a>

## FIKRigFullBodyIKSolver::UsesCustomGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 214 · function

```
bool FIKRigFullBodyIKSolver::UsesCustomGoalSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 214–217

```
216 Возвращает true
```

<a id="sym-68705"></a>

## FIKRigFullBodyIKSolver::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 219 · function

```
FIKRigGoalSettingsBase * FIKRigFullBodyIKSolver::GetGoalSettings(const FName & InGoalName)
```

AST · строки 219–228

```
221 Объявляет — const int32 GoalIndex = GetIndexOfGoal(InGoalName);
222 Если (GoalIndex == INDEX_NONE)
224   Возвращает nullptr
227 Возвращает &AllGoalSettings[GoalIndex]
```

<a id="sym-68706"></a>

## FIKRigFullBodyIKSolver::GetGoalSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 230 · function

```
const UScriptStruct * FIKRigFullBodyIKSolver::GetGoalSettingsType() const
```

Возвращает результат FIKRigFBIKGoalSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает FIKRigFBIKGoalSettings::StaticStruct()
```

<a id="sym-68707"></a>

## FIKRigFullBodyIKSolver::GetGoalsWithSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 235 · function

```
void FIKRigFullBodyIKSolver::GetGoalsWithSettings(TSet<FName> & OutGoalsWithSettings) const
```

AST · строки 235–241

```
237 Перебор — for (const FIKRigFBIKGoalSettings& GoalSettings : AllGoalSettings)
239   Вызывает OutGoalsWithSettings.Add(GoalSettings.Goal)
```

<a id="sym-68708"></a>

## FIKRigFullBodyIKSolver::UsesStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 245 · function

```
bool FIKRigFullBodyIKSolver::UsesStartBone() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 245–248

```
247 Возвращает true
```

<a id="sym-68709"></a>

## FIKRigFullBodyIKSolver::GetStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 250 · function

```
FName FIKRigFullBodyIKSolver::GetStartBone() const
```

AST · строки 250–253

```
252 Возвращает Settings.RootBone
```

<a id="sym-68710"></a>

## FIKRigFullBodyIKSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 255 · function

```
void FIKRigFullBodyIKSolver::SetStartBone(const FName & InStartBoneName)
```

Выполняет присваивание Settings.RootBone из InStartBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в Settings.RootBone значение InStartBoneName
```

<a id="sym-68711"></a>

## FIKRigFullBodyIKSolver::UsesCustomBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 262 · function

```
bool FIKRigFullBodyIKSolver::UsesCustomBoneSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 262–265

```
264 Возвращает true
```

<a id="sym-68712"></a>

## FIKRigFullBodyIKSolver::AddSettingsToBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 267 · function

```
void FIKRigFullBodyIKSolver::AddSettingsToBone(const FName & InBoneName)
```

AST · строки 267–276

```
269 Если (AllBoneSettings.ContainsByPredicate([&](const FIKRigFBIKBoneSettings& Element){return Element.Bone == InBoneName;}))
272   Завершает вызов без значения
275 Вызывает AllBoneSettings.Emplace(InBoneName)
```

<a id="sym-68713"></a>

## FIKRigFullBodyIKSolver::AddSettingsToBone::__anon9751d7e30102

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 269 · function

```
FIKRigFullBodyIKSolver::AddSettingsToBone::__anon9751d7e30102(const FIKRigFBIKBoneSettings& Element)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [&]
269 Возвращает Element.Bone == InBoneName
```

<a id="sym-68714"></a>

## FIKRigFullBodyIKSolver::RemoveSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 278 · function

```
void FIKRigFullBodyIKSolver::RemoveSettingsOnBone(const FName & InBoneName)
```

AST · строки 278–284

```
280 Вызывает AllBoneSettings.RemoveAll([&](const FIKRigFBIKBoneSettings& Element) { return Element.Bone == InBoneName; })
```

<a id="sym-68715"></a>

## FIKRigFullBodyIKSolver::RemoveSettingsOnBone::__anon9751d7e30202

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 281 · function

```
FIKRigFullBodyIKSolver::RemoveSettingsOnBone::__anon9751d7e30202(const FIKRigFBIKBoneSettings& Element)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [&]
282 Возвращает Element.Bone == InBoneName
```

<a id="sym-68716"></a>

## FIKRigFullBodyIKSolver::GetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 286 · function

```
FIKRigBoneSettingsBase * FIKRigFullBodyIKSolver::GetBoneSettings(const FName & InBoneName)
```

AST · строки 286–297

```
288 Перебор — for (FIKRigFBIKBoneSettings& BoneSetting : AllBoneSettings)
290   Если (BoneSetting.Bone == InBoneName)
292     Возвращает &BoneSetting
296 Возвращает nullptr
```

<a id="sym-68717"></a>

## FIKRigFullBodyIKSolver::GetBoneSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 299 · function

```
const UScriptStruct * FIKRigFullBodyIKSolver::GetBoneSettingsType() const
```

Возвращает результат FIKRigFBIKBoneSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает FIKRigFBIKBoneSettings::StaticStruct()
```

<a id="sym-68718"></a>

## FIKRigFullBodyIKSolver::HasSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 304 · function

```
bool FIKRigFullBodyIKSolver::HasSettingsOnBone(const FName & InBoneName) const
```

AST · строки 304–315

```
306 Перебор — for (const FIKRigFBIKBoneSettings& BoneSetting : AllBoneSettings)
308   Если (BoneSetting.Bone == InBoneName)
310     Возвращает true
314 Возвращает false
```

<a id="sym-68719"></a>

## FIKRigFullBodyIKSolver::GetBonesWithSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 317 · function

```
void FIKRigFullBodyIKSolver::GetBonesWithSettings(TSet<FName> & OutBonesWithSettings) const
```

AST · строки 317–323

```
319 Перебор — for (const FIKRigFBIKBoneSettings& BoneSetting : AllBoneSettings)
321   Вызывает OutBonesWithSettings.Add(BoneSetting.Bone)
```

<a id="sym-68720"></a>

## FIKRigFullBodyIKSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 327 · function

```
UIKRigSolverControllerBase * FIKRigFullBodyIKSolver::GetSolverController(UObject * Outer)
```

AST · строки 327–330

```
329 Возвращает CreateControllerIfNeeded(Outer, UIKRigFBIKController::StaticClass())
```

<a id="sym-68721"></a>

## FIKRigFullBodyIKSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 332 · function

```
FText FIKRigFullBodyIKSolver::GetNiceName() const
```

AST · строки 332–335

```
334 Возвращает FText(LOCTEXT("SolverName", "Full Body IK"))
```

<a id="sym-68722"></a>

## FIKRigFullBodyIKSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 337 · function

```
bool FIKRigFullBodyIKSolver::GetWarningMessage(FText & OutWarningMessage) const
```

AST · строки 337–352

```
339 Если (Settings.RootBone == NAME_None)
341   Записывает в OutWarningMessage значение LOCTEXT("MissingStart", "Missing start bone.")
342   Возвращает true
345 Если (AllGoalSettings.IsEmpty())
347   Записывает в OutWarningMessage значение LOCTEXT("MissingGoal", "Missing goals.")
348   Возвращает true
351 Возвращает false
```

<a id="sym-68723"></a>

## FIKRigFullBodyIKSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 354 · function

```
bool FIKRigFullBodyIKSolver::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

AST · строки 354–378

```
357 Если (Settings.RootBone == NAME_None || AllGoalSettings.IsEmpty())
359   Возвращает false
363 Если (!InIKRigSkeleton.IsBoneInDirectLineage(InBoneName, Settings.RootBone))
365   Возвращает false
369 Перебор — for (const FIKRigFBIKGoalSettings& Effector : AllGoalSettings)
371   Если (InIKRigSkeleton.IsBoneInDirectLineage(Effector.BoneName, InBoneName))
373     Возвращает true
377 Возвращает false
```

<a id="sym-68724"></a>

## FIKRigFullBodyIKSolver::GetIndexOfGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 382 · function

```
int32 FIKRigFullBodyIKSolver::GetIndexOfGoal(const FName & InGoalName) const
```

AST · строки 382–388

```
384 Возвращает AllGoalSettings.IndexOfByPredicate([InGoalName](const FIKRigFBIKGoalSettings& Element) { return Element.Goal == InGoalName; })
```

<a id="sym-68725"></a>

## FIKRigFullBodyIKSolver::GetIndexOfGoal::__anon9751d7e30302

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 385 · function

```
FIKRigFullBodyIKSolver::GetIndexOfGoal::__anon9751d7e30302(const FIKRigFBIKGoalSettings& Element)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [InGoalName]
386 Возвращает Element.Goal == InGoalName
```

<a id="sym-68726"></a>

## UIKRigFBIKController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 394 · function

```
FIKRigFBIKSettings UIKRigFBIKController::GetSolverSettings()
```

AST · строки 394–397

```
396 Возвращает *static_cast<FIKRigFBIKSettings*>(SolverToControl->GetSolverSettings())
```

<a id="sym-68727"></a>

## UIKRigFBIKController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 399 · function

```
void UIKRigFBIKController::SetSolverSettings(FIKRigFBIKSettings InSettings)
```

Передаёт управление SolverToControl->SetSolverSettings с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает SolverToControl->SetSolverSettings(&InSettings)
```

<a id="sym-68728"></a>

## UIKRigFBIKController::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 404 · function

```
FIKRigFBIKGoalSettings UIKRigFBIKController::GetGoalSettings(const FName InGoalName)
```

AST · строки 404–411

```
406 Если (FIKRigGoalSettingsBase* GoalSettings = SolverToControl->GetGoalSettings(InGoalName))
408   Возвращает *static_cast<FIKRigFBIKGoalSettings*>(GoalSettings)
410 Возвращает FIKRigFBIKGoalSettings()
```

<a id="sym-68729"></a>

## UIKRigFBIKController::SetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 413 · function

```
void UIKRigFBIKController::SetGoalSettings(const FName InGoalName,FIKRigFBIKGoalSettings InSettings)
```

Передаёт управление SolverToControl->SetGoalSettings с аргументами InGoalName, &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает SolverToControl->SetGoalSettings(InGoalName, &InSettings)
```

<a id="sym-68730"></a>

## UIKRigFBIKController::GetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 418 · function

```
FIKRigFBIKBoneSettings UIKRigFBIKController::GetBoneSettings(const FName InBoneName)
```

AST · строки 418–428

```
420 Если (FIKRigFBIKBoneSettings* BoneSettings = static_cast<FIKRigFBIKBoneSettings*>(SolverToControl->GetBoneSettings(InBoneName)))
422   Возвращает *BoneSettings
425 Объявляет — FIKRigFBIKBoneSettings NewBoneSettings;
426 Записывает в NewBoneSettings.Bone значение InBoneName
427 Возвращает NewBoneSettings
```

<a id="sym-68731"></a>

## UIKRigFBIKController::SetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigFullBodyIK.cpp, строка 430 · function

```
void UIKRigFBIKController::SetBoneSettings(const FName InBoneName,FIKRigFBIKBoneSettings InSettings)
```

Передаёт управление SolverToControl->SetBoneSettings с аргументами InBoneName, &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает SolverToControl->SetBoneSettings(InBoneName, &InSettings)
```

<a id="sym-68732"></a>

## FIKRigLimbSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 12 · function

```
void FIKRigLimbSolver::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

AST · строки 12–76

```
14 Вызывает Solver.Reset()
15 Вызывает ChildrenToUpdate.Empty()
17 Если (Settings.GoalName == NAME_None || Settings.EndBone == NAME_None || Settings.StartBone == NAME_None)
19   Завершает вызов без значения
22 Объявляет — int32 BoneIndex = InIKRigSkeleton.GetBoneIndexFromName(Settings.EndBone);
23 Объявляет — const int32 RootIndex = InIKRigSkeleton.GetBoneIndexFromName(Settings.StartBone);
24 Если (BoneIndex == INDEX_NONE || RootIndex == INDEX_NONE)
26   Завершает вызов без значения
30 Объявляет — TArray<int32> BoneIndices( {BoneIndex} );
31 Записывает в BoneIndex значение InIKRigSkeleton.GetParentIndex(BoneIndex)
32 Цикл с условием — while (BoneIndex != INDEX_NONE && BoneIndex >= RootIndex)
34   Вызывает BoneIndices.Add(BoneIndex)
35   Записывает в BoneIndex значение InIKRigSkeleton.GetParentIndex(BoneIndex)
36 Операция — ;
39 Если (BoneIndices.Num() < 3)
41   Завершает вызов без значения
45 Вызывает Algo::Reverse(BoneIndices)
48 Перебор — for (int32 Index: BoneIndices)
50   Объявляет — const FVector Location = InIKRigSkeleton.CurrentPoseGlobal[Index].GetLocation();
51   Вызывает Solver.AddLink(Location, Index)
54 Объявляет — const bool bInitialized = Solver.Initialize();
55 Если (bInitialized)
58   Объявляет — TArray<int32> Children;
59   Цикл — for (int32 Index = 0; Index < BoneIndices.Num()-1; ++Index)
62     Вызывает InIKRigSkeleton.GetChildIndices(BoneIndices[Index], Children)
63     Объявляет — const int32 NextIndex = BoneIndices[Index+1];
64     Перебор — for (const int32 ChildIndex: Children)
66       Если (ChildIndex != NextIndex)
68         Вызывает ChildrenToUpdate.Add(ChildIndex)
69         Вызывает GatherChildren(ChildIndex, InIKRigSkeleton, ChildrenToUpdate)
74   Вызывает GatherChildren(BoneIndices.Last(), InIKRigSkeleton, ChildrenToUpdate)
```

<a id="sym-68733"></a>

## FIKRigLimbSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 78 · function

```
void FIKRigLimbSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

AST · строки 78–116

```
80 Если (Solver.NumLinks() < 3)
82   Завершает вызов без значения
86 Объявляет — const FIKRigGoal* IKGoal = InGoals.FindGoalByName(Settings.GoalName);
87 Если (!IKGoal)
89   Завершает вызов без значения
91 Объявляет — const FVector& GoalLocation = IKGoal->FinalBlendedPosition;
92 Объявляет — const FQuat& GoalRotation = IKGoal->FinalBlendedRotation;
95 Объявляет — const bool bModifiedLimb = Solver.Solve( InIKRigSkeleton.CurrentPoseGlobal, GoalLocation, GoalRotation, Settings);
102 Если (bModifiedLimb)
105   Цикл — for (int32 Index = 0; Index < Solver.NumLinks(); Index++)
107     Вызывает InIKRigSkeleton.UpdateLocalTransformFromGlobal(Solver.GetBoneIndex(Index))
111   Перебор — for (const int32 ChildIndex: ChildrenToUpdate)
113     Вызывает InIKRigSkeleton.UpdateGlobalTransformFromLocal(ChildIndex)
```

<a id="sym-68734"></a>

## FIKRigLimbSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 118 · function

```
void FIKRigLimbSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

AST · строки 118–122

```
120 Вызывает OutRequiredBones.Add(Settings.StartBone)
121 Вызывает OutRequiredBones.Add(Settings.EndBone)
```

<a id="sym-68735"></a>

## FIKRigLimbSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 124 · function

```
void FIKRigLimbSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

Передаёт управление OutRequiredGoals.Add с аргументами Settings.GoalName. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает OutRequiredGoals.Add(Settings.GoalName)
```

<a id="sym-68736"></a>

## FIKRigLimbSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 129 · function

```
FIKRigSolverSettingsBase * FIKRigLimbSolver::GetSolverSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 129–132

```
131 Возвращает &Settings
```

<a id="sym-68737"></a>

## FIKRigLimbSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 134 · function

```
const UScriptStruct * FIKRigLimbSolver::GetSolverSettingsType() const
```

Возвращает результат FIKRigLimbSolverSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает FIKRigLimbSolverSettings::StaticStruct()
```

<a id="sym-68738"></a>

## FIKRigLimbSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 139 · function

```
void FIKRigLimbSolver::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

AST · строки 139–143

```
141 Записывает в Settings.GoalName значение InNewGoal.GoalName
142 Записывает в Settings.EndBone значение InNewGoal.BoneName
```

<a id="sym-68739"></a>

## FIKRigLimbSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 145 · function

```
void FIKRigLimbSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

AST · строки 145–151

```
147 Если (Settings.GoalName == InOldName)
149   Записывает в Settings.GoalName значение InNewName
```

<a id="sym-68740"></a>

## FIKRigLimbSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 153 · function

```
void FIKRigLimbSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

AST · строки 153–159

```
155 Если (Settings.GoalName == InGoalName)
157   Записывает в Settings.EndBone значение InNewBoneName
```

<a id="sym-68741"></a>

## FIKRigLimbSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 161 · function

```
void FIKRigLimbSolver::OnGoalRemoved(const FName & InGoalName)
```

AST · строки 161–168

```
163 Если (Settings.GoalName == InGoalName)
165   Записывает в Settings.GoalName значение NAME_None
166   Записывает в Settings.EndBone значение NAME_None
```

<a id="sym-68742"></a>

## FIKRigLimbSolver::UsesStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 170 · function

```
bool FIKRigLimbSolver::UsesStartBone() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 170–173

```
172 Возвращает true
```

<a id="sym-68743"></a>

## FIKRigLimbSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 175 · function

```
void FIKRigLimbSolver::SetStartBone(const FName & InStartBoneName)
```

Выполняет присваивание Settings.StartBone из InStartBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в Settings.StartBone значение InStartBoneName
```

<a id="sym-68744"></a>

## FIKRigLimbSolver::GetStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 180 · function

```
FName FIKRigLimbSolver::GetStartBone() const
```

AST · строки 180–183

```
182 Возвращает Settings.StartBone
```

<a id="sym-68745"></a>

## UIKRigLimbSolverController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 185 · function

```
FIKRigLimbSolverSettings UIKRigLimbSolverController::GetSolverSettings()
```

AST · строки 185–188

```
187 Возвращает *static_cast<FIKRigLimbSolverSettings*>(SolverToControl->GetSolverSettings())
```

<a id="sym-68746"></a>

## UIKRigLimbSolverController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 190 · function

```
void UIKRigLimbSolverController::SetSolverSettings(FIKRigLimbSolverSettings InSettings)
```

Передаёт управление SolverToControl->SetSolverSettings с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает SolverToControl->SetSolverSettings(&InSettings)
```

<a id="sym-68747"></a>

## FIKRigLimbSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 197 · function

```
UIKRigSolverControllerBase * FIKRigLimbSolver::GetSolverController(UObject * Outer)
```

AST · строки 197–200

```
199 Возвращает CreateControllerIfNeeded(Outer, UIKRigLimbSolverController::StaticClass())
```

<a id="sym-68748"></a>

## FIKRigLimbSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 203 · function

```
FText FIKRigLimbSolver::GetNiceName() const
```

AST · строки 203–206

```
205 Возвращает FText(LOCTEXT("SolverName", "Limb IK"))
```

<a id="sym-68749"></a>

## FIKRigLimbSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 208 · function

```
bool FIKRigLimbSolver::GetWarningMessage(FText & OutWarningMessage) const
```

AST · строки 208–229

```
210 Если (Settings.StartBone == NAME_None)
212   Записывает в OutWarningMessage значение LOCTEXT("MissingRoot", "Missing root.")
213   Возвращает true
216 Если (Settings.GoalName == NAME_None)
218   Записывает в OutWarningMessage значение LOCTEXT("MissingGoal", "Missing goal.")
219   Возвращает true
222 Если (Solver.NumLinks() < 3)
224   Записывает в OutWarningMessage значение LOCTEXT("Requires3BonesChain", "Requires at least 3 bones between root and goal.")
225   Возвращает true
228 Возвращает false
```

<a id="sym-68750"></a>

## FIKRigLimbSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 231 · function

```
bool FIKRigLimbSolver::IsBoneAffectedBySolver(const FName & BoneName,const FIKRigSkeleton & IKRigSkeleton) const
```

Возвращает результат IKRigSkeleton.IsBoneInDirectLineage с аргументами BoneName, Settings.StartBone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает IKRigSkeleton.IsBoneInDirectLineage(BoneName, Settings.StartBone)
```

<a id="sym-68751"></a>

## FIKRigLimbSolver::GatherChildren

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigLimbSolver.cpp, строка 238 · function

```
void FIKRigLimbSolver::GatherChildren(const int32 BoneIndex,const FIKRigSkeleton & InSkeleton,TArray<int32> & OutChildren)
```

AST · строки 238–247

```
240 Объявляет — TArray<int32> Children;
241 Вызывает InSkeleton.GetChildIndices(BoneIndex, Children)
242 Перебор — for (int32 ChildIndex: Children)
244   Вызывает OutChildren.Add(ChildIndex)
245   Вызывает GatherChildren(ChildIndex, InSkeleton, OutChildren)
```

<a id="sym-68752"></a>

## FIKRigPoleSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 11 · function

```
void FIKRigPoleSolver::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

AST · строки 11–58

```
13 Вызывает Chain.Empty()
15 Объявляет — int32 BoneIndex = InIKRigSkeleton.GetBoneIndexFromName(Settings.EndBone);
16 Объявляет — const int32 RootIndex = InIKRigSkeleton.GetBoneIndexFromName(Settings.StartBone);
18 Если (BoneIndex == INDEX_NONE || RootIndex == INDEX_NONE)
20   Завершает вызов без значения
24 Вызывает Chain.Add(BoneIndex)
25 Записывает в BoneIndex значение InIKRigSkeleton.GetParentIndex(BoneIndex)
26 Цикл с условием — while (BoneIndex != INDEX_NONE && BoneIndex >= RootIndex)
28   Вызывает Chain.Add(BoneIndex)
29   Записывает в BoneIndex значение InIKRigSkeleton.GetParentIndex(BoneIndex)
30 Операция — ;
33 Если (Chain.Num() < 3)
35   Вызывает Chain.Empty()
36   Завершает вызов без значения
40 Вызывает Algo::Reverse(Chain)
43 Объявляет — TArray<int32> Children;
44 Цикл — for (int32 Index = 0; Index < Chain.Num()-1; ++Index)
47   Вызывает InIKRigSkeleton.GetChildIndices(Chain[Index], Children)
48   Объявляет — const int32 NextIndex = Chain[Index+1];
49   Перебор — for (const int32 ChildIndex: Children)
51     Если (ChildIndex != NextIndex)
53       Вызывает ChildrenToUpdate.Add(ChildIndex)
54       Вызывает GatherChildren(ChildIndex, InIKRigSkeleton, ChildrenToUpdate)
```

<a id="sym-68753"></a>

## FIKRigPoleSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 60 · function

```
void FIKRigPoleSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

AST · строки 60–141

```
62 Если (Chain.Num() < 3)
64   Завершает вызов без значения
67 Объявляет — const FIKRigGoal* IKGoal = InGoals.FindGoalByName(Settings.AimAtGoal);
68 Если (!IKGoal)
70   Завершает вызов без значения
73 Объявляет — const bool bHasAlpha = Settings.Alpha > KINDA_SMALL_NUMBER;
74 Если (!bHasAlpha)
76   Завершает вызов без значения
79 Объявляет — const int32 RootIndex = Chain[0];
80 Объявляет — const int32 KneeIndex = Chain[1];
81 Объявляет — const int32 EndIndex = Chain.Last();
83 Объявляет — TArray<FTransform>& InOutTransforms = InIKRigSkeleton.CurrentPoseGlobal;
86 Объявляет — const FVector RootLocation = InOutTransforms[RootIndex].GetLocation();
87 Объявляет — const FVector KneeLocation = InOutTransforms[KneeIndex].GetLocation();
88 Объявляет — const FVector EndLocation = InOutTransforms[EndIndex].GetLocation();
90 Объявляет — const FVector RootToEnd = (EndLocation - RootLocation).GetSafeNormal();
91 Объявляет — const FVector RootToKnee = (KneeLocation - RootLocation).GetSafeNormal();
92 Если (RootToEnd.IsZero() || RootToKnee.IsZero())
94   Завершает вызов без значения
96 Объявляет — const FVector InitPlane = FVector::CrossProduct(RootToEnd, RootToKnee).GetSafeNormal();
99 Объявляет — const FVector& GoalLocation = IKGoal->FinalBlendedPosition;
100 Объявляет — const FVector RootToPole = (GoalLocation - RootLocation).GetSafeNormal();
101 Если (RootToPole.IsZero())
103   Завершает вызов без значения
105 Объявляет — const FVector TargetPlane = FVector::CrossProduct(RootToEnd, RootToPole).GetSafeNormal();
108 Если (InitPlane.IsZero() || InitPlane.Equals(TargetPlane))
110   Завершает вызов без значения
113 Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(InitPlane, TargetPlane);
114 Если (DeltaRotation.IsIdentity())
116   Завершает вызов без значения
120 Цикл — for (int32 Index = 0; Index < Chain.Num()-1; Index++)
122   Объявляет — int32 BoneIndex = Chain[Index];
123   Объявляет — FTransform& BoneTransform = InOutTransforms[BoneIndex];
126   Объявляет — const FQuat BoneRotation = BoneTransform.GetRotation();
127   Объявляет — const FQuat TargetRotation = FMath::Lerp(BoneRotation, DeltaRotation * BoneRotation, Settings.Alpha);
128   Вызывает BoneTransform.SetRotation(TargetRotation)
131   Объявляет — const FVector BoneTranslation = BoneTransform.GetLocation();
132   Объявляет — const FVector TargetTranslation = FMath::Lerp( BoneTranslation, RootLocation + DeltaRotation.RotateVector(BoneTranslation - RootLocation), Settings.Alpha);
133   Вызывает BoneTransform.SetTranslation(TargetTranslation)
137 Перебор — for (const int32 ChildIndex: ChildrenToUpdate)
139   Вызывает InIKRigSkeleton.UpdateGlobalTransformFromLocal(ChildIndex)
```

<a id="sym-68754"></a>

## FIKRigPoleSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 143 · function

```
void FIKRigPoleSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

AST · строки 143–147

```
145 Вызывает OutRequiredBones.Add(Settings.StartBone)
146 Вызывает OutRequiredBones.Add(Settings.EndBone)
```

<a id="sym-68755"></a>

## FIKRigPoleSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 149 · function

```
void FIKRigPoleSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

Передаёт управление OutRequiredGoals.Add с аргументами Settings.AimAtGoal. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает OutRequiredGoals.Add(Settings.AimAtGoal)
```

<a id="sym-68756"></a>

## FIKRigPoleSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 154 · function

```
FIKRigSolverSettingsBase * FIKRigPoleSolver::GetSolverSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 154–157

```
156 Возвращает &Settings
```

<a id="sym-68757"></a>

## FIKRigPoleSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 159 · function

```
const UScriptStruct * FIKRigPoleSolver::GetSolverSettingsType() const
```

Возвращает результат FIKRigPoleSolverSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FIKRigPoleSolverSettings::StaticStruct()
```

<a id="sym-68758"></a>

## FIKRigPoleSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 164 · function

```
void FIKRigPoleSolver::AddGoal(const UIKRigEffectorGoal & NewGoal)
```

Выполняет присваивание Settings.AimAtGoal из NewGoal.GoalName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в Settings.AimAtGoal значение NewGoal.GoalName
```

<a id="sym-68759"></a>

## FIKRigPoleSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 169 · function

```
void FIKRigPoleSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

AST · строки 169–175

```
171 Если (Settings.AimAtGoal == InOldName)
173   Записывает в Settings.AimAtGoal значение InNewName
```

<a id="sym-68760"></a>

## FIKRigPoleSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 177 · function

```
void FIKRigPoleSolver::OnGoalRemoved(const FName & InName)
```

AST · строки 177–183

```
179 Если (Settings.AimAtGoal == InName)
181   Записывает в Settings.AimAtGoal значение NAME_None
```

<a id="sym-68761"></a>

## FIKRigPoleSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 185 · function

```
void FIKRigPoleSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

AST · строки 185–191

```
187 Если (Settings.AimAtGoal == InGoalName)
189   Записывает в Settings.EndBone значение InNewBoneName
```

<a id="sym-68762"></a>

## FIKRigPoleSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 193 · function

```
void FIKRigPoleSolver::SetStartBone(const FName & InRootBoneName)
```

Выполняет присваивание Settings.StartBone из InRootBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в Settings.StartBone значение InRootBoneName
```

<a id="sym-68763"></a>

## FIKRigPoleSolver::GetStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 198 · function

```
FName FIKRigPoleSolver::GetStartBone() const
```

AST · строки 198–201

```
200 Возвращает Settings.StartBone
```

<a id="sym-68764"></a>

## FIKRigPoleSolver::SetEndBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 203 · function

```
void FIKRigPoleSolver::SetEndBone(const FName & InEndBoneName)
```

Выполняет присваивание Settings.EndBone из InEndBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в Settings.EndBone значение InEndBoneName
```

<a id="sym-68765"></a>

## FIKRigPoleSolver::GetEndBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 208 · function

```
FName FIKRigPoleSolver::GetEndBone() const
```

AST · строки 208–211

```
210 Возвращает Settings.EndBone
```

<a id="sym-68766"></a>

## UIKRigPoleSolverController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 213 · function

```
FIKRigPoleSolverSettings UIKRigPoleSolverController::GetSolverSettings()
```

AST · строки 213–216

```
215 Возвращает *static_cast<FIKRigPoleSolverSettings*>(SolverToControl->GetSolverSettings())
```

<a id="sym-68767"></a>

## UIKRigPoleSolverController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 218 · function

```
void UIKRigPoleSolverController::SetSolverSettings(FIKRigPoleSolverSettings InSettings)
```

Передаёт управление SolverToControl->SetSolverSettings с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает SolverToControl->SetSolverSettings(&InSettings)
```

<a id="sym-68768"></a>

## FIKRigPoleSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 225 · function

```
UIKRigSolverControllerBase * FIKRigPoleSolver::GetSolverController(UObject * Outer)
```

AST · строки 225–228

```
227 Возвращает CreateControllerIfNeeded(Outer, UIKRigPoleSolverController::StaticClass())
```

<a id="sym-68769"></a>

## FIKRigPoleSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 230 · function

```
FText FIKRigPoleSolver::GetNiceName() const
```

AST · строки 230–233

```
232 Возвращает FText(LOCTEXT("SolverName", "Pole Solver"))
```

<a id="sym-68770"></a>

## FIKRigPoleSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 235 · function

```
bool FIKRigPoleSolver::GetWarningMessage(FText & OutWarningMessage) const
```

AST · строки 235–262

```
237 Если (Settings.StartBone == NAME_None)
239   Записывает в OutWarningMessage значение LOCTEXT("MissingRoot", "Missing root bone.")
240   Возвращает true
243 Если (Settings.EndBone == NAME_None)
245   Записывает в OutWarningMessage значение LOCTEXT("MissingEnd", "Missing end bone.")
246   Возвращает true
249 Если (Settings.AimAtGoal == NAME_None)
251   Записывает в OutWarningMessage значение LOCTEXT("MissingGoal", "Missing aim goal.")
252   Возвращает true
255 Если (Chain.Num() < 3)
257   Записывает в OutWarningMessage значение LOCTEXT("Requires3BonesChain", "Requires at least 3 bones between root and end bones.")
258   Возвращает true
261 Возвращает false
```

<a id="sym-68771"></a>

## FIKRigPoleSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 264 · function

```
bool FIKRigPoleSolver::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

AST · строки 264–280

```
266 Объявляет — const bool bAffected = InIKRigSkeleton.IsBoneInDirectLineage(InBoneName, Settings.StartBone);
267 Если (!bAffected)
269   Возвращает false
272 Объявляет — const int32 EndIndex = Chain.IsEmpty() ? INDEX_NONE : Chain.Last();
273 Если (EndIndex == INDEX_NONE)
275   Возвращает false
278 Объявляет — const int32 ChildIndex = InIKRigSkeleton.GetBoneIndexFromName(InBoneName);
279 Возвращает ChildIndex <= EndIndex
```

<a id="sym-68772"></a>

## FIKRigPoleSolver::GatherChildren

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigPoleSolver.cpp, строка 284 · function

```
void FIKRigPoleSolver::GatherChildren(const int32 BoneIndex,const FIKRigSkeleton & InSkeleton,TArray<int32> & OutChildren)
```

AST · строки 284–293

```
286 Объявляет — TArray<int32> Children;
287 Вызывает InSkeleton.GetChildIndices(BoneIndex, Children)
288 Перебор — for (int32 ChildIndex: Children)
290   Вызывает OutChildren.Add(ChildIndex)
291   Вызывает GatherChildren(ChildIndex, InSkeleton, OutChildren)
```

<a id="sym-68773"></a>

## FIKRigSetTransform::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 11 · function

```
void FIKRigSetTransform::Initialize(const FIKRigSkeleton & IKRigSkeleton)
```

AST · строки 11–14

```
13 Записывает в BoneIndex значение IKRigSkeleton.GetBoneIndexFromName(Settings.BoneToAffect)
```

<a id="sym-68774"></a>

## FIKRigSetTransform::Solve

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 16 · function

```
void FIKRigSetTransform::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

AST · строки 16–59

```
19 Если (BoneIndex == INDEX_NONE)
21   Завершает вызов без значения
25 Объявляет — const FIKRigGoal* InGoal = InGoals.FindGoalByName(Settings.Goal);
26 Если (!InGoal)
28   Завершает вызов без значения
32 Объявляет — const bool bPositionEnabled = Settings.PositionAlpha > UE_KINDA_SMALL_NUMBER;
33 Объявляет — const bool bRotationEnabled = Settings.RotationAlpha > UE_KINDA_SMALL_NUMBER;
34 Объявляет — const bool bAnythingEnabled = bPositionEnabled || bRotationEnabled;
35 Объявляет — const bool bHasAlpha = Settings.Alpha > UE_KINDA_SMALL_NUMBER;
36 Если (!(bAnythingEnabled && bHasAlpha))
38   Завершает вызов без значения
41 Объявляет — FTransform& CurrentTransform = InIKRigSkeleton.CurrentPoseGlobal[BoneIndex];
43 Если (bPositionEnabled)
45   Объявляет — const FVector TargetPosition = FMath::Lerp(CurrentTransform.GetTranslation(), InGoal->FinalBlendedPosition, Settings.PositionAlpha * Settings.Alpha);
46   Вызывает CurrentTransform.SetLocation(TargetPosition)
49 Если (bRotationEnabled)
51   Объявляет — const FQuat TargetRotation = FMath::Lerp(CurrentTransform.GetRotation(), InGoal->FinalBlendedRotation, Settings.RotationAlpha * Settings.Alpha);
52   Вызывает CurrentTransform.SetRotation(TargetRotation)
55 Если (Settings.bPropagateToChildren)
57   Вызывает InIKRigSkeleton.PropagateGlobalPoseBelowBone(BoneIndex)
```

<a id="sym-68775"></a>

## FIKRigSetTransform::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 61 · function

```
void FIKRigSetTransform::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

Передаёт управление OutRequiredBones.Add с аргументами Settings.BoneToAffect. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает OutRequiredBones.Add(Settings.BoneToAffect)
```

<a id="sym-68776"></a>

## FIKRigSetTransform::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 66 · function

```
void FIKRigSetTransform::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

AST · строки 66–72

```
68 Если (Settings.Goal != NAME_Name)
70   Вызывает OutRequiredGoals.Add(Settings.Goal)
```

<a id="sym-68777"></a>

## FIKRigSetTransform::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 74 · function

```
FIKRigSolverSettingsBase * FIKRigSetTransform::GetSolverSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 74–77

```
76 Возвращает &Settings
```

<a id="sym-68778"></a>

## FIKRigSetTransform::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 79 · function

```
const UScriptStruct * FIKRigSetTransform::GetSolverSettingsType() const
```

Возвращает результат FIKRigSetTransformSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FIKRigSetTransformSettings::StaticStruct()
```

<a id="sym-68779"></a>

## FIKRigSetTransform::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 84 · function

```
void FIKRigSetTransform::OnGoalRemoved(const FName & InGoalName)
```

AST · строки 84–91

```
86 Если (Settings.Goal == InGoalName)
88   Записывает в Settings.Goal значение NAME_None
89   Записывает в Settings.BoneToAffect значение NAME_None
```

<a id="sym-68780"></a>

## FIKRigSetTransform::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 93 · function

```
void FIKRigSetTransform::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

AST · строки 93–97

```
95 Записывает в Settings.Goal значение InNewGoal.GoalName
96 Записывает в Settings.BoneToAffect значение InNewGoal.BoneName
```

<a id="sym-68781"></a>

## FIKRigSetTransform::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 99 · function

```
void FIKRigSetTransform::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

AST · строки 99–105

```
101 Если (Settings.Goal == InOldName)
103   Записывает в Settings.Goal значение InNewName
```

<a id="sym-68782"></a>

## FIKRigSetTransform::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 107 · function

```
void FIKRigSetTransform::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

AST · строки 107–113

```
109 Если (Settings.Goal == InGoalName)
111   Записывает в Settings.BoneToAffect значение InNewBoneName
```

<a id="sym-68783"></a>

## UIKRigSetTransformController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 115 · function

```
FIKRigSetTransformSettings UIKRigSetTransformController::GetSolverSettings()
```

AST · строки 115–118

```
117 Возвращает *static_cast<FIKRigSetTransformSettings*>(SolverToControl->GetSolverSettings())
```

<a id="sym-68784"></a>

## UIKRigSetTransformController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 120 · function

```
void UIKRigSetTransformController::SetSolverSettings(FIKRigSetTransformSettings InSettings)
```

Передаёт управление SolverToControl->SetSolverSettings с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает SolverToControl->SetSolverSettings(&InSettings)
```

<a id="sym-68785"></a>

## FIKRigSetTransform::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 127 · function

```
UIKRigSolverControllerBase * FIKRigSetTransform::GetSolverController(UObject * Outer)
```

AST · строки 127–130

```
129 Возвращает CreateControllerIfNeeded(Outer, UIKRigSetTransformController::StaticClass())
```

<a id="sym-68786"></a>

## FIKRigSetTransform::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 132 · function

```
FText FIKRigSetTransform::GetNiceName() const
```

AST · строки 132–135

```
134 Возвращает FText(LOCTEXT("SolverName", "Set Transform"))
```

<a id="sym-68787"></a>

## FIKRigSetTransform::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 137 · function

```
bool FIKRigSetTransform::GetWarningMessage(FText & OutWarningMessage) const
```

AST · строки 137–145

```
139 Если (Settings.BoneToAffect == NAME_None)
141   Записывает в OutWarningMessage значение LOCTEXT("MissingGoal", "Missing goal.")
142   Возвращает true
144 Возвращает false
```

<a id="sym-68788"></a>

## FIKRigSetTransform::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSetTransform.cpp, строка 147 · function

```
bool FIKRigSetTransform::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

Возвращает результат InIKRigSkeleton.IsBoneInDirectLineage с аргументами InBoneName, Settings.BoneToAffect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает InIKRigSkeleton.IsBoneInDirectLineage(InBoneName, Settings.BoneToAffect)
```

<a id="sym-68789"></a>

## FIKRigSolverBase::UpdateSettingsFromAsset

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSolverBase.cpp, строка 7 · function

```
void FIKRigSolverBase::UpdateSettingsFromAsset(const FIKRigSolverBase & InAssetSolver)
```

AST · строки 7–47

```
9 Объявляет — FIKRigSolverBase& AssetSolver = const_cast<FIKRigSolverBase&>(InAssetSolver);
12 Вызывает SetEnabled(AssetSolver.IsEnabled())
15 Объявляет — const UScriptStruct* SolverSettingsType = GetSolverSettingsType();
16 Объявляет — const FIKRigSolverSettingsBase* CopyFrom = AssetSolver.GetSolverSettings();
17 Объявляет — FIKRigSolverSettingsBase* CopyTo = GetSolverSettings();
18 Вызывает CopyAllEditableProperties(SolverSettingsType, CopyFrom, CopyTo)
21 Если (InAssetSolver.UsesCustomGoalSettings())
23   Объявляет — const UScriptStruct* GoalSettingsType = GetGoalSettingsType();
24   Объявляет — TSet<FName> GoalsWithSettings;
25   Вызывает InAssetSolver.GetGoalsWithSettings(GoalsWithSettings)
26   Перебор — for (FName Goal : GoalsWithSettings)
28     Объявляет — const FIKRigGoalSettingsBase* CopyFromGoalSettings = AssetSolver.GetGoalSettings(Goal);
29     Объявляет — FIKRigGoalSettingsBase* CopyToGoalSettings = GetGoalSettings(Goal);
30     Вызывает CopyAllEditableProperties(GoalSettingsType, CopyFromGoalSettings, CopyToGoalSettings)
35 Если (InAssetSolver.UsesCustomBoneSettings())
37   Объявляет — const UScriptStruct* BoneSettingsType = GetBoneSettingsType();
38   Объявляет — TSet<FName> BonesWithSettings;
39   Вызывает InAssetSolver.GetBonesWithSettings(BonesWithSettings)
40   Перебор — for (FName Bone : BonesWithSettings)
42     Объявляет — const FIKRigBoneSettingsBase* CopyFromBoneSettings = AssetSolver.GetBoneSettings(Bone);
43     Объявляет — FIKRigBoneSettingsBase* CopyToBoneSettings = GetBoneSettings(Bone);
44     Вызывает CopyAllEditableProperties(BoneSettingsType, CopyFromBoneSettings, CopyToBoneSettings)
```

<a id="sym-68790"></a>

## FIKRigSolverBase::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSolverBase.cpp, строка 49 · function

```
void FIKRigSolverBase::SetSolverSettings(const FIKRigSolverSettingsBase * InSettings)
```

AST · строки 49–52

```
51 Вызывает CopyAllEditableProperties(GetSolverSettingsType(), InSettings, GetSolverSettings())
```

<a id="sym-68791"></a>

## FIKRigSolverBase::SetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSolverBase.cpp, строка 54 · function

```
void FIKRigSolverBase::SetGoalSettings(const FName & InGoalName,FIKRigGoalSettingsBase * InSettings)
```

AST · строки 54–58

```
56 Вызывает ensure(UsesCustomGoalSettings())
57 Вызывает CopyAllEditableProperties(GetGoalSettingsType(), InSettings, GetGoalSettings(InGoalName))
```

<a id="sym-68792"></a>

## FIKRigSolverBase::SetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSolverBase.cpp, строка 60 · function

```
void FIKRigSolverBase::SetBoneSettings(const FName & InBoneName,FIKRigBoneSettingsBase * InSettings)
```

AST · строки 60–64

```
62 Вызывает ensure(UsesCustomBoneSettings())
63 Вызывает CopyAllEditableProperties(GetBoneSettingsType(), InSettings, GetBoneSettings(InBoneName))
```

<a id="sym-68793"></a>

## FIKRigSolverBase::CopyAllEditableProperties

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSolverBase.cpp, строка 66 · function

```
void FIKRigSolverBase::CopyAllEditableProperties(const UScriptStruct * SettingsType,const FIKRigSettingsBase * CopyFrom,FIKRigSettingsBase * CopyTo)
```

AST · строки 66–114

```
72 Если (!(CopyFrom && CopyTo))
74   Завершает вызов без значения
78 Если (!ensure(SettingsType && SettingsType->IsChildOf(FIKRigSettingsBase::StaticStruct())))
80   Завершает вызов без значения
84 Если (!ensure(SettingsType->IsChildOf(CopyFrom->StaticStruct())))
86   Завершает вызов без значения
90 Если (!ensure(SettingsType->IsChildOf(CopyTo->StaticStruct())))
92   Завершает вызов без значения
96 Цикл — for (TFieldIterator<FProperty> It(SettingsType); It; ++It)
98   Объявляет — const FProperty* Property = *It;
101   Если (Property->HasAnyPropertyFlags(CPF_BlueprintReadOnly | CPF_Transient))
103     Переходит к следующей итерации — continue;
107   Объявляет — const uint8* SrcValuePtr = Property->ContainerPtrToValuePtr<uint8>(CopyFrom);
108   Объявляет — uint8* DestValuePtr = Property->ContainerPtrToValuePtr<uint8>(CopyTo);
109   Если (SrcValuePtr && DestValuePtr)
111     Вызывает Property->CopyCompleteValue(DestValuePtr, SrcValuePtr)
```

<a id="sym-68794"></a>

## FIKRigSolverBase::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSolverBase.cpp, строка 118 · function

```
UIKRigSolverControllerBase * FIKRigSolverBase::GetSolverController(UObject * Outer)
```

AST · строки 118–121

```
120 Возвращает CreateControllerIfNeeded(Outer, UIKRigSolverControllerBase::StaticClass())
```

<a id="sym-68795"></a>

## FIKRigSolverBase::CreateControllerIfNeeded

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigSolverBase.cpp, строка 123 · function

```
UIKRigSolverControllerBase * FIKRigSolverBase::CreateControllerIfNeeded(UObject * Outer,const UClass * ClassType)
```

AST · строки 123–134

```
125 Если (!Controller.IsValid())
127   Если (ensure(ClassType && ClassType->IsChildOf(UIKRigSolverControllerBase::StaticClass())))
129     Записывает в Controller значение TStrongObjectPtr(NewObject<UIKRigSolverControllerBase>(Outer, ClassType))
130     Записывает в Controller->SolverToControl значение this
133 Возвращает Controller.Get()
```

<a id="sym-68796"></a>

## FIKRigStretchLimbSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 13 · function

```
void FIKRigStretchLimbSolver::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

AST · строки 13–86

```
15 Записывает в bIsInitialized значение false
18 Если (Settings.Goal.IsNone() || Settings.EndBone.IsNone() || Settings.StartBone.IsNone())
20   Завершает вызов без значения
24 Объявляет — const int32 EndBoneIndex = InIKRigSkeleton.GetBoneIndexFromName(Settings.EndBone);
25 Объявляет — const int32 StartBoneIndex = InIKRigSkeleton.GetBoneIndexFromName(Settings.StartBone);
26 Если (EndBoneIndex == INDEX_NONE || StartBoneIndex == INDEX_NONE)
28   Завершает вызов без значения
32 Записывает в BoneIndices значение {EndBoneIndex}
33 Объявляет — int32 CurrentBoneIndex = InIKRigSkeleton.GetParentIndex(EndBoneIndex);
34 Цикл с условием — while (CurrentBoneIndex != INDEX_NONE && CurrentBoneIndex >= StartBoneIndex)
36   Вызывает BoneIndices.Add(CurrentBoneIndex)
37   Записывает в CurrentBoneIndex значение InIKRigSkeleton.GetParentIndex(CurrentBoneIndex)
38 Операция — ;
41 Если (BoneIndices.Num() < 2)
43   Завершает вызов без значения
47 Вызывает Algo::Reverse(BoneIndices)
50 Объявляет — TArray<int32> AllChildren;
51 Вызывает InIKRigSkeleton.GetChildrenIndicesRecursive(StartBoneIndex, AllChildren)
52 Перебор — for (const int32 ChildBoneIndex : AllChildren)
54   Если (BoneIndices.Contains(ChildBoneIndex))
56     Переходит к следующей итерации — continue;
58   Вызывает ChildrenToUpdate.Add(ChildBoneIndex)
62 Вызывает BonePositionsPreOffset.Init(FVector::ZeroVector, BoneIndices.Num())
65 Вызывает PoleVectorParams.Reset(BoneIndices.Num())
66 Объявляет — const FVector Start = InIKRigSkeleton.RefPoseGlobal[StartBoneIndex].GetTranslation();
67 Объявляет — const FVector End = InIKRigSkeleton.RefPoseGlobal[EndBoneIndex].GetTranslation();
68 Объявляет — const FVector PoleVector = End - Start;
69 Записывает в InitialPoleVectorLenSq значение FMath::Max(UE_DOUBLE_KINDA_SMALL_NUMBER,PoleVector.SizeSquared())
70 Перебор — for (const int32 BoneIndex : BoneIndices)
72   Объявляет — const FVector BonePosition = InIKRigSkeleton.RefPoseGlobal[BoneIndex].GetTranslation();
73   Объявляет — const FVector StartToBone = BonePosition - Start;
74   Объявляет — double T = FVector::DotProduct(StartToBone, PoleVector) / InitialPoleVectorLenSq;
75   Вызывает PoleVectorParams.Add(T)
79 Перебор — for (FIKRigStretchLimbBoneSettings& BoneSettings : AllBoneSettings)
81   Объявляет — const int32 BoneIndex = InIKRigSkeleton.GetBoneIndexFromName(BoneSettings.Bone);
82   Записывает в BoneSettings.CachedChainIndex значение BoneIndices.Find(BoneIndex)
85 Записывает в bIsInitialized значение true
```

<a id="sym-68797"></a>

## FIKRigStretchLimbSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 88 · function

```
void FIKRigStretchLimbSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

AST · строки 88–133

```
90 Если (!bIsInitialized)
92   Завершает вызов без значения
96 Объявляет — const FIKRigGoal* Goal = InGoals.FindGoalByName(Settings.Goal);
97 Если (!Goal)
100   Вызывает ensureMsgf(false, TEXT("StretchLimbSolver unable to get assigned Goal."))
101   Завершает вызов без значения
105 Вызывает UpdateRestLengths(InIKRigSkeleton)
108 Вызывает AimChainAtGoal(InIKRigSkeleton, Goal->FinalBlendedPosition)
111 Вызывает StoreBonePositions(InIKRigSkeleton)
114 Вызывает SquashOrStretchChainParallel(InIKRigSkeleton, Goal->FinalBlendedPosition)
117 Вызывает SquashChainPerpendicular(InIKRigSkeleton)
120 Вызывает RunFABRIK(InIKRigSkeleton, Goal->FinalBlendedPosition)
123 Вызывает StretchChainFinal(InIKRigSkeleton, Goal->FinalBlendedPosition)
126 Вызывает UpdateBoneOrientations(InIKRigSkeleton)
129 Вызывает RotateEndBoneWithGoal(InIKRigSkeleton, Goal)
132 Вызывает UpdateFKChildren(InIKRigSkeleton)
```

<a id="sym-68798"></a>

## FIKRigStretchLimbSolver::AimChainAtGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 135 · function

```
void FIKRigStretchLimbSolver::AimChainAtGoal(FIKRigSkeleton & InIKRigSkeleton,const FVector & GoalLocation) const
```

AST · строки 135–163

```
139 Если (Settings.RotationMode != EStretchLimbRotationMode::OrientToGoal)
141   Завершает вызов без значения
147 Объявляет — const FVector& ChainStart = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[0]].GetLocation();
148 Объявляет — const FVector& ChainEnd = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices.Last()].GetLocation();
149 Объявляет — const FVector CurrentChainVector = ChainEnd - ChainStart;
150 Объявляет — const FVector NewChainVector = GoalLocation - ChainStart;
153 Объявляет — const FQuat RotationDelta = FQuat::FindBetweenVectors(CurrentChainVector, NewChainVector);
154 Объявляет — const FVector Origin = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[0]].GetLocation();
155 Перебор — for (const int32 BoneIndex : BoneIndices)
157   Объявляет — FTransform& BoneTransform = InIKRigSkeleton.CurrentPoseGlobal[BoneIndex];
158   Объявляет — const FVector RelativePosition = BoneTransform.GetLocation() - Origin;
159   Объявляет — const FVector RotatedRelativePosition = RotationDelta.RotateVector(RelativePosition);
160   Вызывает BoneTransform.SetLocation(RotatedRelativePosition + Origin)
161   Вызывает BoneTransform.SetRotation(RotationDelta * BoneTransform.GetRotation())
```

<a id="sym-68799"></a>

## FIKRigStretchLimbSolver::SquashOrStretchChainParallel

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 165 · function

```
void FIKRigStretchLimbSolver::SquashOrStretchChainParallel(FIKRigSkeleton & InIKRigSkeleton,const FVector & GoalLocation) const
```

AST · строки 165–188

```
170 Объявляет — const FVector& ChainStart = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[0]].GetLocation();
171 Объявляет — const FVector& ChainEnd = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices.Last()].GetLocation();
172 Объявляет — const FVector CurrentPoleVector = ChainEnd - ChainStart;
175 Объявляет — FVector ClampedGoal = GoalLocation;
176 Если (Settings.bEnableStretching)
178   Объявляет — const FVector UnclampedPoleVector = GoalLocation - ChainStart;
179   Объявляет — const FVector ClampedPoleVector = UnclampedPoleVector.GetClampedToMaxSize(TotalRestLength * Settings.StretchStartPercent);
180   Записывает в ClampedGoal значение ChainStart + ClampedPoleVector
184 Объявляет — const FVector NewPoleVector = ClampedGoal - ChainStart;
187 Вызывает ApplyParallelOffsetToChain(InIKRigSkeleton, ChainStart, NewPoleVector, CurrentPoleVector)
```

<a id="sym-68800"></a>

## FIKRigStretchLimbSolver::ApplyParallelOffsetToChain

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 190 · function

```
void FIKRigStretchLimbSolver::ApplyParallelOffsetToChain(FIKRigSkeleton & InIKRigSkeleton,const FVector & ChainStart,const FVector & InNewPoleVector,const FVector & CurrentPoleVector) const
```

AST · строки 190–212

```
197 Объявляет — const double NewChainLength = InNewPoleVector.Size();
198 Объявляет — const double CurrentChainLength = CurrentPoleVector.Size();
199 Если (FMath::IsNearlyEqual(CurrentChainLength, NewChainLength))
201   Завершает вызов без значения
204 Цикл — for (int32 ChainIndex = 1; ChainIndex < BoneIndices.Num(); ++ChainIndex)
206   Объявляет — FTransform& BoneGlobalTransform = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[ChainIndex]];
207   Объявляет — const FVector CurrentProjOnPoleVector = ChainStart + CurrentPoleVector * PoleVectorParams[ChainIndex];
208   Объявляет — const FVector CurrentProjToBone = BoneGlobalTransform.GetLocation() - CurrentProjOnPoleVector;
209   Объявляет — const FVector NewProjOnPoleVector = ChainStart + InNewPoleVector * PoleVectorParams[ChainIndex];
210   Вызывает BoneGlobalTransform.SetLocation(NewProjOnPoleVector + CurrentProjToBone)
```

<a id="sym-68801"></a>

## FIKRigStretchLimbSolver::SquashChainPerpendicular

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 214 · function

```
void FIKRigStretchLimbSolver::SquashChainPerpendicular(FIKRigSkeleton & InIKRigSkeleton)
```

AST · строки 214–294

```
216 Если (BoneIndices.Num() < 3)
218   Завершает вызов без значения
221 Если (Settings.SquashMode == EStretchLimbSquashMode::None || FMath::IsNearlyZero(Settings.SquashStrength))
223   Завершает вызов без значения
227 Объявляет — const FVector& ChainStart = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[0]].GetLocation();
228 Объявляет — const FVector& ChainEnd = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices.Last()].GetLocation();
229 Объявляет — const FVector PoleVector = ChainEnd - ChainStart;
230 Объявляет — const double NewPoleVectorLenSq = FMath::Max(1.e-2,PoleVector.SizeSquared());
231 Если (NewPoleVectorLenSq >= InitialPoleVectorLenSq)
233   Завершает вызов без значения
235 Объявляет — const FVector PoleNorm = PoleVector.GetSafeNormal();
238 Объявляет — TArray<FVector> SquashDirections;
239 Вызывает SquashDirections.Init(FVector::UpVector, BoneIndices.Num())
240 Цикл — for (int32 ChainIndex = 1; ChainIndex < BoneIndices.Num() - 1 ; ++ChainIndex)
242   Объявляет — const int32 BoneIndex = BoneIndices[ChainIndex];
243   Объявляет — const FVector& BonePosition = InIKRigSkeleton.CurrentPoseGlobal[BoneIndex].GetLocation();
244   Объявляет — const FVector StartToBone = BonePosition - ChainStart;
247   Объявляет — const double T = FVector::DotProduct(StartToBone, PoleNorm);
250   Объявляет — const FVector& ClosestPoint = ChainStart + T * PoleNorm;
251   Объявляет — const FVector BendDirection = (BonePosition - ClosestPoint).GetSafeNormal();
252   Записывает в SquashDirections[ChainIndex] значение BendDirection
256 Перебор — for (FIKRigStretchLimbBoneSettings BoneSetting : AllBoneSettings)
258   Если (BoneSetting.CachedChainIndex == INDEX_NONE)
260     Переходит к следующей итерации — continue;
263   Объявляет — const FTransform& BoneTransform = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[BoneSetting.CachedChainIndex]];
264   Объявляет — const FVector SquashDirection = BoneTransform.GetRotation().RotateVector(BoneSetting.SquashDirection);
265   Записывает в SquashDirections[BoneSetting.CachedChainIndex] значение SquashDirection
269 Объявляет — const double SquashRatio = 1.0 - NewPoleVectorLenSq / InitialPoleVectorLenSq;
270 Цикл — for (int32 ChainIndex = 1; ChainIndex < BoneIndices.Num() - 1 ; ++ChainIndex)
272   Объявляет — auto GetSquashFalloff = [](double InT, EStretchLimbSquashMode InSquashMode) -> double { if (InSquashMode == EStretchLimbSquashMode::Uniform) { return 1; } if (InSquashMode == EStretchLimbSquashMode::Bulge) { InT = FMath::Clamp(InT, 0.0f, 1.0f); return 2.0f * FMath::Sqrt(InT * (1.0f - InT)); // 0 at 0, 0 at 1, 1 at 0.5 } checkNoEntry(); return 1.0; };
289   Объявляет — const int32 BoneIndex = BoneIndices[ChainIndex];
290   Объявляет — const FVector& BendDirection = SquashDirections[ChainIndex];
291   Объявляет — const double Falloff = GetSquashFalloff(PoleVectorParams[ChainIndex], Settings.SquashMode);
292   Вызывает InIKRigSkeleton.CurrentPoseGlobal[BoneIndex].AddToTranslation(Settings.SquashStrength * BendDirection * Falloff * SquashRatio)
```

<a id="sym-68802"></a>

## FIKRigStretchLimbSolver::SquashChainPerpendicular::__anon2ea27b2f0102

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 273 · function

```
double FIKRigStretchLimbSolver::SquashChainPerpendicular::__anon2ea27b2f0102(double InT, EStretchLimbSquashMode InSquashMode)
```

Лямбда AST · строки 273–287

```
272 Захват лямбды — []
274 Если (InSquashMode == EStretchLimbSquashMode::Uniform)
276   Возвращает 1
279 Если (InSquashMode == EStretchLimbSquashMode::Bulge)
281   Записывает в InT значение FMath::Clamp(InT, 0.0f, 1.0f)
282   Возвращает 2.0f * FMath::Sqrt(InT * (1.0f - InT))
285 Вызывает checkNoEntry()
286 Возвращает 1.0
```

<a id="sym-68803"></a>

## FIKRigStretchLimbSolver::StretchChainFinal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 296 · function

```
void FIKRigStretchLimbSolver::StretchChainFinal(FIKRigSkeleton & InIKRigSkeleton,const FVector & GoalLocation) const
```

AST · строки 296–317

```
298 Если (!Settings.bEnableStretching)
300   Завершает вызов без значения
304 Объявляет — const FVector& ChainStart = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[0]].GetLocation();
305 Объявляет — const FVector& ChainEnd = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices.Last()].GetLocation();
306 Объявляет — const FVector CurrentPoleVector = ChainEnd - ChainStart;
307 Объявляет — FVector NewPoleVector = GoalLocation - ChainStart;
309 Если (Settings.MaximumStretchDistance >= 0.f)
312   Записывает в NewPoleVector значение NewPoleVector.GetClampedToMaxSize(TotalRestLength + Settings.MaximumStretchDistance)
316 Вызывает ApplyParallelOffsetToChain(InIKRigSkeleton, ChainStart, NewPoleVector, CurrentPoleVector)
```

<a id="sym-68804"></a>

## FIKRigStretchLimbSolver::RunFABRIK

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 319 · function

```
void FIKRigStretchLimbSolver::RunFABRIK(FIKRigSkeleton & InIKRigSkeleton,const FVector & GoalLocation)
```

AST · строки 319–366

```
321 Если (BoneIndices.Num() < 3)
323   Завершает вызов без значения
326 Если (Settings.Iterations <= 0)
328   Завершает вызов без значения
332 Объявляет — const FVector FABRIKStart = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[0]].GetLocation();
333 Объявляет — FVector FABRIKEnd = GoalLocation;
334 Если (Settings.bEnableStretching)
336   Объявляет — const FVector CurrentPoleVector = FABRIKEnd - FABRIKStart;
337   Объявляет — const FVector ClampedPoleVector = CurrentPoleVector.GetClampedToMaxSize(TotalRestLength * Settings.StretchStartPercent);
338   Записывает в FABRIKEnd значение FABRIKStart + ClampedPoleVector
342 Объявляет — TArray<FVector> BonePositions;
343 Вызывает BonePositions.Init(FVector::UpVector, BoneIndices.Num())
344 Цикл — for (int32 ChainIndex = 0; ChainIndex < BoneIndices.Num(); ++ChainIndex)
346   Объявляет — const int32 BoneIndex = BoneIndices[ChainIndex];
347   Записывает в BonePositions[ChainIndex] значение InIKRigSkeleton.CurrentPoseGlobal[BoneIndex].GetLocation()
351 Цикл — for (int32 Iteration=0; Iteration<Settings.Iterations; ++Iteration)
353   Вызывает RunFABRIKForwardPass(FABRIKStart, BonePositions)
354   Вызывает RunFABRIKBackwardPass(FABRIKEnd, BonePositions)
358 Вызывает RunFABRIKForwardPass(FABRIKStart, BonePositions)
361 Цикл — for (int32 ChainIndex = 1; ChainIndex < BoneIndices.Num(); ++ChainIndex)
363   Объявляет — const int32 BoneIndex = BoneIndices[ChainIndex];
364   Вызывает InIKRigSkeleton.CurrentPoseGlobal[BoneIndex].SetLocation(BonePositions[ChainIndex])
```

<a id="sym-68805"></a>

## FIKRigStretchLimbSolver::StoreBonePositions

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 368 · function

```
void FIKRigStretchLimbSolver::StoreBonePositions(FIKRigSkeleton & InIKRigSkeleton)
```

AST · строки 368–375

```
370 Цикл — for (int32 ChainIndex = 0; ChainIndex < BoneIndices.Num(); ++ChainIndex)
372   Объявляет — const int32 BoneIndex = BoneIndices[ChainIndex];
373   Записывает в BonePositionsPreOffset[ChainIndex] значение InIKRigSkeleton.CurrentPoseGlobal[BoneIndex].GetLocation()
```

<a id="sym-68806"></a>

## FIKRigStretchLimbSolver::UpdateBoneOrientations

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 377 · function

```
void FIKRigStretchLimbSolver::UpdateBoneOrientations(FIKRigSkeleton & InIKRigSkeleton)
```

AST · строки 377–396

```
380 Цикл — for (int32 ChainIndex = 0; ChainIndex < BoneIndices.Num() - 1; ++ChainIndex)
383   Объявляет — const FVector BoneDirectionOrig = BonePositionsPreOffset[ChainIndex+1] - BonePositionsPreOffset[ChainIndex];
386   Объявляет — const int32 BoneIndex = BoneIndices[ChainIndex];
387   Объявляет — const int32 ChildIndex = BoneIndices[ChainIndex + 1];
388   Объявляет — FTransform& BoneGlobalTransform = InIKRigSkeleton.CurrentPoseGlobal[BoneIndex];
389   Объявляет — const FTransform& ChildGlobalTransform = InIKRigSkeleton.CurrentPoseGlobal[ChildIndex];
390   Объявляет — const FVector BoneDirectionNew = ChildGlobalTransform.GetLocation() - BoneGlobalTransform.GetLocation();
393   Объявляет — const FQuat RotationDelta = FQuat::FindBetweenVectors(BoneDirectionOrig, BoneDirectionNew);
394   Вызывает BoneGlobalTransform.SetRotation( RotationDelta * BoneGlobalTransform.GetRotation() )
```

<a id="sym-68807"></a>

## FIKRigStretchLimbSolver::RunFABRIKBackwardPass

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 398 · function

```
void FIKRigStretchLimbSolver::RunFABRIKBackwardPass(const FVector & Goal,TArray<FVector> & BonePositions)
```

AST · строки 398–420

```
402 Вызывает check(BonePositions.Num() >= 2)
403 Вызывает check(RestLengths.Num() == BonePositions.Num())
406 Записывает в BonePositions.Last() значение Goal
407 Цикл — for (int32 i = BonePositions.Num() - 2; i >= 0; --i)
409   Объявляет — const double RestLength = RestLengths[i+1];
410   Объявляет — const FVector ToParent = BonePositions[i] - BonePositions[i+1];
411   Объявляет — const double CurrentLength = ToParent.Size();
412   Если (CurrentLength < KINDA_SMALL_NUMBER)
414     Переходит к следующей итерации — continue;
418   Записывает в BonePositions[i] значение BonePositions[i+1] + (RestLength / CurrentLength) * ToParent
```

<a id="sym-68808"></a>

## FIKRigStretchLimbSolver::RunFABRIKForwardPass

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 422 · function

```
void FIKRigStretchLimbSolver::RunFABRIKForwardPass(const FVector & Start,TArray<FVector> & BonePositions)
```

AST · строки 422–444

```
426 Вызывает check(BonePositions.Num() >= 2)
427 Вызывает check(RestLengths.Num() == BonePositions.Num())
430 Записывает в BonePositions[0] значение Start
431 Цикл — for (int32 i = 1; i < BonePositions.Num(); ++i)
433   Объявляет — const double RestLength = RestLengths[i];
434   Объявляет — const FVector ToChild = BonePositions[i] - BonePositions[i-1];
435   Объявляет — const double CurrentLength = ToChild.Size();
436   Если (CurrentLength < KINDA_SMALL_NUMBER)
438     Переходит к следующей итерации — continue;
442   Записывает в BonePositions[i] значение BonePositions[i-1] + (RestLength / CurrentLength) * ToChild
```

<a id="sym-68809"></a>

## FIKRigStretchLimbSolver::CalculateCurrentChainLength

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 446 · function

```
double FIKRigStretchLimbSolver::CalculateCurrentChainLength(FIKRigSkeleton & InIKRigSkeleton) const
```

AST · строки 446–459

```
448 Объявляет — double ChainLength = 0;
451 Цикл — for (int32 BoneIndex = BoneIndices.Num() - 1; BoneIndex >= 1; --BoneIndex)
453   Объявляет — const FVector& BonePosition = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[BoneIndex]].GetLocation();
454   Объявляет — const FVector& ParentPosition = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices[BoneIndex-1]].GetLocation();
455   Обновляет ChainLength операцией += с (ParentPosition - BonePosition).Length()
458 Возвращает ChainLength
```

<a id="sym-68810"></a>

## FIKRigStretchLimbSolver::UpdateRestLengths

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 461 · function

```
void FIKRigStretchLimbSolver::UpdateRestLengths(FIKRigSkeleton & InIKRigSkeleton)
```

AST · строки 461–479

```
464 Вызывает RestLengths.Reset(BoneIndices.Num())
465 Перебор — for (const int32 BoneIndex : BoneIndices)
467   Объявляет — const int32 ParentIndex = InIKRigSkeleton.GetParentIndex(BoneIndex);
468   Если (ParentIndex == INDEX_NONE)
470     Вызывает RestLengths.Add( InIKRigSkeleton.RefPoseGlobal[BoneIndex].GetTranslation().Size() )
471     Переходит к следующей итерации — continue;
473   Объявляет — const FVector ParentPosition = InIKRigSkeleton.RefPoseGlobal[ParentIndex].GetTranslation();
474   Объявляет — const FVector BonePosition = InIKRigSkeleton.RefPoseGlobal[BoneIndex].GetTranslation();
475   Вызывает RestLengths.Add((BonePosition - ParentPosition).Size())
478 Записывает в TotalRestLength значение Algo::Accumulate(RestLengths, 0.0)
```

<a id="sym-68811"></a>

## FIKRigStretchLimbSolver::UpdateFKChildren

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 481 · function

```
void FIKRigStretchLimbSolver::UpdateFKChildren(FIKRigSkeleton & InIKRigSkeleton)
```

AST · строки 481–494

```
484 Перебор — for (const int32 BoneIndex : BoneIndices)
486   Вызывает InIKRigSkeleton.UpdateLocalTransformFromGlobal(BoneIndex)
490 Перебор — for (const int32 ChildIndex: ChildrenToUpdate)
492   Вызывает InIKRigSkeleton.UpdateGlobalTransformFromLocal(ChildIndex)
```

<a id="sym-68812"></a>

## FIKRigStretchLimbSolver::RotateEndBoneWithGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 496 · function

```
void FIKRigStretchLimbSolver::RotateEndBoneWithGoal(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoal * Goal)
```

AST · строки 496–503

```
499 Объявляет — FTransform& EndBoneGlobal = InIKRigSkeleton.CurrentPoseGlobal[BoneIndices.Last()];
500 Объявляет — FQuat EndBoneGlobalRotation = FQuat::FastLerp(EndBoneGlobal.GetRotation(), Goal->FinalBlendedRotation, Settings.RotateEndBoneWithGoal);
501 Записывает в EndBoneGlobalRotation значение EndBoneGlobalRotation.GetNormalized()
502 Вызывает EndBoneGlobal.SetRotation(EndBoneGlobalRotation)
```

<a id="sym-68813"></a>

## FIKRigStretchLimbSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 505 · function

```
void FIKRigStretchLimbSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

Передаёт управление OutRequiredBones.Add с аргументами Settings.StartBone. Сам вызов записан как отдельная инструкция.

AST · строки 505–508

```
507 Вызывает OutRequiredBones.Add(Settings.StartBone)
```

<a id="sym-68814"></a>

## FIKRigStretchLimbSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 510 · function

```
void FIKRigStretchLimbSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

Передаёт управление OutRequiredGoals.Add с аргументами Settings.Goal. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает OutRequiredGoals.Add(Settings.Goal)
```

<a id="sym-68815"></a>

## FIKRigStretchLimbSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 515 · function

```
FIKRigSolverSettingsBase * FIKRigStretchLimbSolver::GetSolverSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 515–518

```
517 Возвращает &Settings
```

<a id="sym-68816"></a>

## FIKRigStretchLimbSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 520 · function

```
const UScriptStruct * FIKRigStretchLimbSolver::GetSolverSettingsType() const
```

Возвращает результат FIKRigStretchLimbSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает FIKRigStretchLimbSettings::StaticStruct()
```

<a id="sym-68817"></a>

## FIKRigStretchLimbSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 525 · function

```
void FIKRigStretchLimbSolver::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

AST · строки 525–529

```
527 Записывает в Settings.Goal значение InNewGoal.GoalName
528 Записывает в Settings.EndBone значение InNewGoal.BoneName
```

<a id="sym-68818"></a>

## FIKRigStretchLimbSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 531 · function

```
void FIKRigStretchLimbSolver::OnGoalRemoved(const FName & InGoalName)
```

AST · строки 531–538

```
533 Если (InGoalName == Settings.Goal)
535   Записывает в Settings.Goal значение NAME_None
536   Записывает в Settings.EndBone значение NAME_None
```

<a id="sym-68819"></a>

## FIKRigStretchLimbSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 540 · function

```
void FIKRigStretchLimbSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

AST · строки 540–546

```
542 Если (InOldName == Settings.Goal)
544   Записывает в Settings.Goal значение InNewName
```

<a id="sym-68820"></a>

## FIKRigStretchLimbSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 548 · function

```
void FIKRigStretchLimbSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

AST · строки 548–554

```
550 Если (InGoalName == Settings.Goal)
552   Записывает в Settings.StartBone значение InNewBoneName
```

<a id="sym-68821"></a>

## FIKRigStretchLimbSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 556 · function

```
void FIKRigStretchLimbSolver::SetStartBone(const FName & InBoneName)
```

Выполняет присваивание Settings.StartBone из InBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 556–559

```
558 Записывает в Settings.StartBone значение InBoneName
```

<a id="sym-68822"></a>

## FIKRigStretchLimbSolver::UsesCustomBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 563 · function

```
bool FIKRigStretchLimbSolver::UsesCustomBoneSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 563–566

```
565 Возвращает true
```

<a id="sym-68823"></a>

## FIKRigStretchLimbSolver::AddSettingsToBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 568 · function

```
void FIKRigStretchLimbSolver::AddSettingsToBone(const FName & InBoneName)
```

AST · строки 568–577

```
570 Если (AllBoneSettings.ContainsByPredicate([&](const FIKRigStretchLimbBoneSettings& Element){return Element.Bone == InBoneName;}))
573   Завершает вызов без значения
576 Вызывает AllBoneSettings.Emplace(InBoneName)
```

<a id="sym-68824"></a>

## FIKRigStretchLimbSolver::AddSettingsToBone::__anon2ea27b2f0202

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 570 · function

```
FIKRigStretchLimbSolver::AddSettingsToBone::__anon2ea27b2f0202(const FIKRigStretchLimbBoneSettings& Element)
```

Лямбда AST · строки 570–570

```
570 Захват лямбды — [&]
570 Возвращает Element.Bone == InBoneName
```

<a id="sym-68825"></a>

## FIKRigStretchLimbSolver::RemoveSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 579 · function

```
void FIKRigStretchLimbSolver::RemoveSettingsOnBone(const FName & InBoneName)
```

AST · строки 579–585

```
581 Вызывает AllBoneSettings.RemoveAll([&](const FIKRigStretchLimbBoneSettings& Element) { return Element.Bone == InBoneName; })
```

<a id="sym-68826"></a>

## FIKRigStretchLimbSolver::RemoveSettingsOnBone::__anon2ea27b2f0302

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 582 · function

```
FIKRigStretchLimbSolver::RemoveSettingsOnBone::__anon2ea27b2f0302(const FIKRigStretchLimbBoneSettings& Element)
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [&]
583 Возвращает Element.Bone == InBoneName
```

<a id="sym-68827"></a>

## FIKRigStretchLimbSolver::GetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 587 · function

```
FIKRigBoneSettingsBase * FIKRigStretchLimbSolver::GetBoneSettings(const FName & InBoneName)
```

AST · строки 587–598

```
589 Перебор — for (FIKRigStretchLimbBoneSettings& BoneSetting : AllBoneSettings)
591   Если (BoneSetting.Bone == InBoneName)
593     Возвращает &BoneSetting
597 Возвращает nullptr
```

<a id="sym-68828"></a>

## FIKRigStretchLimbSolver::GetBoneSettingsType

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 600 · function

```
const UScriptStruct * FIKRigStretchLimbSolver::GetBoneSettingsType() const
```

Возвращает результат FIKRigStretchLimbBoneSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает FIKRigStretchLimbBoneSettings::StaticStruct()
```

<a id="sym-68829"></a>

## FIKRigStretchLimbSolver::HasSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 605 · function

```
bool FIKRigStretchLimbSolver::HasSettingsOnBone(const FName & InBoneName) const
```

AST · строки 605–616

```
607 Перебор — for (const FIKRigStretchLimbBoneSettings& BoneSetting : AllBoneSettings)
609   Если (BoneSetting.Bone == InBoneName)
611     Возвращает true
615 Возвращает false
```

<a id="sym-68830"></a>

## FIKRigStretchLimbSolver::GetBonesWithSettings

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 618 · function

```
void FIKRigStretchLimbSolver::GetBonesWithSettings(TSet<FName> & OutBonesWithSettings) const
```

AST · строки 618–624

```
620 Перебор — for (const FIKRigStretchLimbBoneSettings& BoneSetting : AllBoneSettings)
622   Вызывает OutBonesWithSettings.Add(BoneSetting.Bone)
```

<a id="sym-68831"></a>

## FIKRigStretchLimbSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 628 · function

```
UIKRigSolverControllerBase * FIKRigStretchLimbSolver::GetSolverController(UObject * Outer)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 628–631

```
630 Возвращает nullptr
```

<a id="sym-68832"></a>

## FIKRigStretchLimbSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 633 · function

```
FText FIKRigStretchLimbSolver::GetNiceName() const
```

AST · строки 633–636

```
635 Возвращает FText(LOCTEXT("SolverName", "Stretch Limb"))
```

<a id="sym-68833"></a>

## FIKRigStretchLimbSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 638 · function

```
bool FIKRigStretchLimbSolver::GetWarningMessage(FText & OutWarningMessage) const
```

AST · строки 638–653

```
640 Если (Settings.StartBone == NAME_None)
642   Записывает в OutWarningMessage значение LOCTEXT("MissingRoot", "No start bone assigned.")
643   Возвращает true
646 Если (Settings.Goal == NAME_None)
648   Записывает в OutWarningMessage значение LOCTEXT("MissingGoal", "No goal assigned.")
649   Возвращает true
652 Возвращает false
```

<a id="sym-68834"></a>

## FIKRigStretchLimbSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/IKRigStretchLimb.cpp, строка 655 · function

```
bool FIKRigStretchLimbSolver::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

Возвращает результат InIKRigSkeleton.IsBoneInDirectLineage с аргументами InBoneName, Settings.StartBone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает InIKRigSkeleton.IsBoneInDirectLineage(InBoneName, Settings.StartBone)
```

<a id="sym-68835"></a>

## FLimbSolver::Reset

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 7 · function

```
void FLimbSolver::Reset()
```

AST · строки 7–11

```
9 Записывает в Length значение 0.f
10 Вызывает Links.Empty()
```

<a id="sym-68836"></a>

## FLimbSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 13 · function

```
bool FLimbSolver::Initialize()
```

AST · строки 13–26

```
15 Записывает в Length значение 0.f
18 Цикл — for (int32 Index = 1; Index < NumLinks(); ++Index)
20   Объявляет — FLimbLink& Link = Links[Index];
21   Записывает в Link.Length значение static_cast<float>(FVector::Dist( Link.Location, Links[Index-1].Location))
22   Обновляет Length операцией += с Link.Length
25 Возвращает (NumLinks() > 2)
```

<a id="sym-68837"></a>

## FLimbSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 28 · function

```
bool FLimbSolver::Solve(TArray<FTransform> & InOutTransforms,const FVector & InGoalLocation,const FQuat & InGoalRotation,const FLimbSolverSettings & InSettings)
```

AST · строки 28–82

```
35 Объявляет — const bool bOriented = OrientTransformsTowardsGoal( InOutTransforms, InGoalLocation);
38 Цикл — for (int32 Index = 0; Index < NumLinks(); ++Index)
40   Объявляет — const int32 BoneIndex = Links[Index].BoneIndex;
41   Записывает в Links[Index].Location значение InOutTransforms[BoneIndex].GetLocation()
45 Объявляет — const bool bReached = AnimationCore::SolveLimb( Links, Length, InGoalLocation, InSettings.ReachPrecision, InSettings.MaxIterations, InOutTransforms[Links[0].BoneIndex].GetUnitAxis(InSettings.HingeRotationAxis), InSettings.bEnableLimit, InSettings.MinRotationAngle, InSettings.ReachStepAlpha, InSettings.bAveragePull, InSettings.PullDistribution );
59 Объявляет — const bool bAdjustedKneeTwist = InSettings.bEnableTwistCorrection ? AdjustKneeTwist( InOutTransforms, FTransform( InGoalRotation, InGoalLocation), InSettings.EndBoneForwardAxis ) : false;
64 Объявляет — bool bModifiedLimb = bOriented || bReached || bAdjustedKneeTwist;
67 Объявляет — const int32 EndIndex = Links.Last().BoneIndex;
68 Объявляет — FTransform& EndTransform = InOutTransforms[EndIndex];
69 Если (bModifiedLimb || !EndTransform.GetRotation().Equals(InGoalRotation))
71   Вызывает EndTransform.SetRotation(InGoalRotation)
72   Записывает в bModifiedLimb значение true
75 Если (bModifiedLimb)
78   Вызывает UpdateTransforms(InOutTransforms)
81 Возвращает bModifiedLimb
```

<a id="sym-68838"></a>

## FLimbSolver::NumLinks

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 84 · function

```
int32 FLimbSolver::NumLinks() const
```

Возвращает результат Links.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Links.Num()
```

<a id="sym-68839"></a>

## FLimbSolver::AddLink

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 89 · function

```
int32 FLimbSolver::AddLink(const FVector & InLocation,int32 InBoneIndex)
```

Возвращает результат Links.Emplace с аргументами InLocation, InBoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Links.Emplace(InLocation, InBoneIndex)
```

<a id="sym-68840"></a>

## FLimbSolver::GetBoneIndex

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 94 · function

```
int32 FLimbSolver::GetBoneIndex(int32 Index) const
```

AST · строки 94–98

```
96 Вызывает check(Index >= INDEX_NONE && Index < Links.Num())
97 Возвращает Links[Index].BoneIndex
```

<a id="sym-68841"></a>

## FLimbSolver::OrientTransformsTowardsGoal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 100 · function

```
bool FLimbSolver::OrientTransformsTowardsGoal(TArray<FTransform> & InOutTransforms,const FVector & InGoalLocation) const
```

AST · строки 100–133

```
102 Объявляет — const int32 RootIndex = Links[0].BoneIndex;
103 Объявляет — const int32 EndIndex = Links.Last().BoneIndex;
105 Объявляет — const FVector RootLocation = InOutTransforms[RootIndex].GetLocation();
106 Объявляет — const FVector EndLocation = InOutTransforms[EndIndex].GetLocation();
108 Объявляет — const FVector InitialDir = (EndLocation - RootLocation).GetSafeNormal();
109 Объявляет — const FVector TargetDir = (InGoalLocation - RootLocation).GetSafeNormal();
112 Если (!InitialDir.IsZero() && !InitialDir.Equals(TargetDir))
114   Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(InitialDir, TargetDir);
115   Если (!DeltaRotation.IsIdentity())
118     Перебор — for (const FLimbLink& Link: Links)
120       Объявляет — FTransform& BoneTransform = InOutTransforms[Link.BoneIndex];
122       Вызывает BoneTransform.SetRotation(DeltaRotation * BoneTransform.GetRotation())
124       Объявляет — const FVector BoneLocation = BoneTransform.GetLocation();
125       Вызывает BoneTransform.SetLocation(RootLocation + DeltaRotation.RotateVector(BoneLocation - RootLocation))
128     Возвращает true
132 Возвращает false
```

<a id="sym-68842"></a>

## FLimbSolver::UpdateTransforms

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 135 · function

```
void FLimbSolver::UpdateTransforms(TArray<FTransform> & InOutTransforms)
```

AST · строки 135–164

```
138 Цикл — for (int32 Index = 1; Index < NumLinks(); Index++)
140   Объявляет — const int32 BoneIndex = Links[Index].BoneIndex;
141   Объявляет — const FTransform& BoneTransform = InOutTransforms[BoneIndex];
142   Объявляет — const FVector& TargetBoneLocation = Links[Index].Location;
144   Объявляет — const int32 ParentIndex = Links[Index-1].BoneIndex;
145   Объявляет — FTransform& ParentTransform = InOutTransforms[ParentIndex];
146   Объявляет — const FVector& TargetParentLocation = Links[Index-1].Location;
149   Объявляет — const FVector InitialDir = (BoneTransform.GetLocation() - ParentTransform.GetLocation()).GetSafeNormal();
152   Объявляет — const FVector TargetDir = (TargetBoneLocation - TargetParentLocation).GetSafeNormal();
154   Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(InitialDir, TargetDir);
155   Вызывает ParentTransform.SetRotation(DeltaRotation * ParentTransform.GetRotation())
159 Цикл — for (int32 Index = 1; Index < NumLinks(); Index++)
161   Объявляет — const int32 BoneIndex = Links[Index].BoneIndex;
162   Вызывает InOutTransforms[BoneIndex].SetTranslation(Links[Index].Location)
```

<a id="sym-68843"></a>

## FLimbSolver::AdjustKneeTwist

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 166 · function

```
bool FLimbSolver::AdjustKneeTwist(TArray<FTransform> & InOutTransforms,const FTransform & InGoalTransform,const EAxis::Type FootBoneForwardAxis)
```

AST · строки 166–208

```
168 Объявляет — const int32 EndIndex = Links.Last().BoneIndex;
169 Объявляет — const FVector FootFKLocation = InOutTransforms[EndIndex].GetLocation();
170 Объявляет — const FVector FootIKLocation = InGoalTransform.GetLocation();
172 Объявляет — const int32 RootIndex = Links[0].BoneIndex;
173 Объявляет — const FVector HipLocation = InOutTransforms[RootIndex].GetLocation();
174 Объявляет — const FVector FootAxisZ = (FootIKLocation - HipLocation).GetSafeNormal();
176 Объявляет — FVector FootFKAxisX = InOutTransforms[EndIndex].GetUnitAxis(FootBoneForwardAxis);
177 Объявляет — FVector FootIKAxisX = InGoalTransform.GetUnitAxis(FootBoneForwardAxis);
180 Объявляет — const FVector TmpFKAxisY = FVector::CrossProduct(FootAxisZ, FootFKAxisX);
181 Записывает в FootFKAxisX значение FVector::CrossProduct(TmpFKAxisY, FootAxisZ)
183 Объявляет — const FVector TmpIKAxisY = FVector::CrossProduct(FootAxisZ, FootIKAxisX);
184 Записывает в FootIKAxisX значение FVector::CrossProduct(TmpIKAxisY, FootAxisZ)
187 Если (!FootFKAxisX.IsZero() && !FootFKAxisX.Equals(FootIKAxisX))
189   Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(FootFKAxisX, FootIKAxisX);
190   Если (!DeltaRotation.IsIdentity())
193     Перебор — for (const FLimbLink& Link: Links)
195       Объявляет — FTransform& BoneTransform = InOutTransforms[Link.BoneIndex];
197       Вызывает BoneTransform.SetRotation(DeltaRotation * BoneTransform.GetRotation())
199       Объявляет — const FVector BoneLocation = BoneTransform.GetLocation();
200       Вызывает BoneTransform.SetLocation(HipLocation + DeltaRotation.RotateVector(BoneLocation - HipLocation))
203     Возвращает true
207 Возвращает false
```

<a id="sym-68844"></a>

## AnimationCore::SolveStraightLimb

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 212 · function

```
void AnimationCore::SolveStraightLimb(TArray<FLimbLink> & InOutLinks,const FVector & GoalLocation)
```

AST · строки 212–221

```
214 Объявляет — const FVector& RootLocation = InOutLinks[0].Location;
215 Объявляет — const FVector Direction = (GoalLocation - RootLocation).GetSafeNormal();
217 Цикл — for (int32 Index = 1; Index < InOutLinks.Num(); Index++)
219   Записывает в InOutLinks[Index].Location значение InOutLinks[Index-1].Location + Direction * InOutLinks[Index].Length
```

<a id="sym-68845"></a>

## AnimationCore::SolveTwoBoneIK

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 223 · function

```
void AnimationCore::SolveTwoBoneIK(TArray<FLimbLink> & InOutLinks,const FVector & InTargetLocation,const FVector & HingeRotationAxis)
```

AST · строки 223–291

```
225 Вызывает check(InOutLinks.Num() == 3)
227 Объявляет — FVector& pA = InOutLinks[2].Location;
228 Объявляет — FVector& pB = InOutLinks[1].Location;
229 Объявляет — FVector& pC = InOutLinks[0].Location;
232 Записывает в pA значение InTargetLocation
234 Объявляет — const FVector HipToFoot = pA - pC;
239 Объявляет — const float a = InOutLinks[1].Length;
240 Объявляет — const float b = static_cast<float>(HipToFoot.Length());
241 Объявляет — const float c = InOutLinks[2].Length;
243 Объявляет — const float Two_ab = 2.f * a * b;
244 Объявляет — const float CosC = !FMath::IsNearlyZero(Two_ab) ? (a * a + b * b - c * c) / Two_ab : 0.f;
245 Объявляет — const float C = FMath::Acos(CosC);
248 Объявляет — const FVector HipToFootDir = !FMath::IsNearlyZero(b) ? HipToFoot / b : FVector::ZeroVector;
249 Объявляет — const FVector HipToKnee = pB - pC;
250 Объявляет — const FVector ProjKnee = pC + HipToKnee.ProjectOnToNormal(HipToFootDir);
252 Объявляет — const FVector ProjKneeToKnee = (pB - ProjKnee);
253 Объявляет — FVector BendDir = ProjKneeToKnee.GetSafeNormal(UE_KINDA_SMALL_NUMBER);
259 Если ((HingeRotationAxis != FVector::ZeroVector) && (HipToFootDir != FVector::ZeroVector) && !FMath::IsNearlyZero(a))
261   Объявляет — const FVector HipToKneeDir = HipToKnee / a;
262   Объявляет — const float KneeBendDot = static_cast<float>(FVector::DotProduct(HipToKneeDir, HipToFootDir));
264   Объявляет — FVector& CachedRealBendDir = InOutLinks[1].RealBendDir;
265   Объявляет — FVector& CachedBaseBendDir = InOutLinks[1].BaseBendDir;
268   Если ((BendDir != FVector::ZeroVector) && (KneeBendDot < 0.99f))
270     Записывает в CachedRealBendDir значение BendDir
271     Записывает в CachedBaseBendDir значение FVector::CrossProduct(HingeRotationAxis, HipToFootDir)
274   Иначе
277     Если (CachedRealBendDir != FVector::ZeroVector)
279       Объявляет — const FVector CurrentBaseBendDir = FVector::CrossProduct(HingeRotationAxis, HipToFootDir);
280       Объявляет — const FQuat DeltaCachedToCurrBendDir = FQuat::FindBetweenNormals(CachedBaseBendDir, CurrentBaseBendDir);
281       Записывает в BendDir значение DeltaCachedToCurrBendDir.RotateVector(CachedRealBendDir)
289 Объявляет — const FVector NewKneeLoc = pC + a * (HipToFootDir * CosC + BendDir * FMath::Sin(C));
290 Записывает в pB значение NewKneeLoc
```

<a id="sym-68846"></a>

## AnimationCore::FindPlaneNormal

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 293 · function

```
FVector AnimationCore::FindPlaneNormal(const TArray<FLimbLink> & InLinks,const FVector & RootLocation,const FVector & TargetLocation)
```

AST · строки 293–311

```
295 Объявляет — const FVector AxisX = (TargetLocation - RootLocation).GetSafeNormal();
297 Цикл — for (int32 Index = 1; Index < InLinks.Num(); ++Index)
299   Объявляет — const FVector AxisY = (InLinks[Index].Location - RootLocation).GetSafeNormal();
300   Объявляет — const FVector PlaneNormal = FVector::CrossProduct(AxisX, AxisY);
303   Если (PlaneNormal.SizeSquared() > UE_SMALL_NUMBER)
305     Возвращает PlaneNormal.GetUnsafeNormal()
310 Возвращает FVector::UpVector
```

<a id="sym-68847"></a>

## AnimationCore::FABRIK_ApplyLinkConstraints_Forward

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 313 · function

```
void AnimationCore::FABRIK_ApplyLinkConstraints_Forward(TArray<FLimbLink> & InOutLinks,int32 LinkIndex,float MinRotationAngleRadians)
```

AST · строки 313–348

```
315 Если ((LinkIndex <= 0) || (LinkIndex >= InOutLinks.Num() - 1))
317   Завершает вызов без значения
320 Объявляет — const FLimbLink& ChildLink = InOutLinks[LinkIndex + 1];
321 Объявляет — const FLimbLink& CurrentLink = InOutLinks[LinkIndex];
322 Объявляет — FLimbLink& ParentLink = InOutLinks[LinkIndex - 1];
324 Объявляет — const FVector ChildAxisX = (ChildLink.Location - CurrentLink.Location).GetSafeNormal();
325 Объявляет — const FVector ChildAxisY = FVector::CrossProduct(CurrentLink.LinkAxisZ, ChildAxisX);
326 Объявляет — const FVector ParentAxisX = (ParentLink.Location - CurrentLink.Location).GetSafeNormal();
328 Объявляет — const float ParentCos = static_cast<float>(FVector::DotProduct(ParentAxisX, ChildAxisX));
329 Объявляет — const float ParentSin = static_cast<float>(FVector::DotProduct(ParentAxisX, ChildAxisY));
331 Объявляет — const bool bNeedsReorient = (ParentSin < 0.f) || (ParentCos > FMath::Cos(MinRotationAngleRadians));
334 Если (bNeedsReorient)
337   Если (ParentCos > 0.f)
340     Записывает в ParentLink.Location значение CurrentLink.Location + CurrentLink.Length * (FMath::Cos(MinRotationAngleRadians) * ChildAxisX + FMath::Sin(MinRotationAngleRadians) * ChildAxisY)
342   Иначе
345     Записывает в ParentLink.Location значение CurrentLink.Location - ChildAxisX * CurrentLink.Length
```

<a id="sym-68848"></a>

## AnimationCore::FABRIK_ApplyLinkConstraints_Backward

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 350 · function

```
void AnimationCore::FABRIK_ApplyLinkConstraints_Backward(TArray<FLimbLink> & InOutLinks,int32 LinkIndex,float MinRotationAngleRadians)
```

AST · строки 350–387

```
352 Если ((LinkIndex <= 0) || (LinkIndex >= InOutLinks.Num() - 1))
354   Завершает вызов без значения
357 Объявляет — FLimbLink& ChildLink = InOutLinks[LinkIndex + 1];
358 Объявляет — const FLimbLink& CurrentLink = InOutLinks[LinkIndex];
359 Объявляет — const FLimbLink& ParentLink = InOutLinks[LinkIndex - 1];
361 Объявляет — const FVector ParentAxisX = (ParentLink.Location - CurrentLink.Location).GetSafeNormal();
362 Объявляет — const FVector ParentAxisY = FVector::CrossProduct(CurrentLink.LinkAxisZ, ParentAxisX);
363 Объявляет — const FVector ChildAxisX = (ChildLink.Location - CurrentLink.Location).GetSafeNormal();
365 Объявляет — const float ChildCos = static_cast<float>(FVector::DotProduct(ChildAxisX, ParentAxisX));
366 Объявляет — const float ChildSin = static_cast<float>(FVector::DotProduct(ChildAxisX, ParentAxisY));
368 Объявляет — const float CosMinAngle = FMath::Cos(MinRotationAngleRadians);
371 Объявляет — const bool bNeedsReorient = (ChildSin > 0.f) || (ChildCos > CosMinAngle);
372 Если (bNeedsReorient)
375   Если (ChildCos > 0.f)
378     Объявляет — const float SinMinAngle = FMath::Sin(MinRotationAngleRadians);
379     Записывает в ChildLink.Location значение CurrentLink.Location + ChildLink.Length * (CosMinAngle * ParentAxisX - SinMinAngle * ParentAxisY)
381   Иначе
384     Записывает в ChildLink.Location значение CurrentLink.Location - ParentAxisX * ChildLink.Length
```

<a id="sym-68849"></a>

## AnimationCore::FABRIK_ForwardReach

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 389 · function

```
void AnimationCore::FABRIK_ForwardReach(TArray<FLimbLink> & InOutLinks,const FVector & InTargetLocation,float ReachStepAlpha,bool bEnableRotationLimit,float MinRotationAngleRadians)
```

AST · строки 389–433

```
396 Объявляет — const int32 NumLinks = InOutLinks.Num();
402 Объявляет — FVector EndEffectorToTarget = InTargetLocation - InOutLinks.Last().Location;
404 Объявляет — FVector EndEffectorToTargetDir;
405 Объявляет — float EndEffectToTargetSize;
406 Вызывает EndEffectorToTarget.ToDirectionAndLength(EndEffectorToTargetDir, EndEffectToTargetSize)
408 Объявляет — float Displacement = EndEffectToTargetSize;
409 Цикл — for (int32 Index = NumLinks-1; Index >= 1; Index--)
411   Объявляет — FVector EndEffectorToParent = InOutLinks[Index].Location - InOutLinks.Last().Location;
412   Объявляет — float ParentDisplacement = static_cast<float>(FVector::DotProduct(EndEffectorToParent, EndEffectorToTargetDir));
414   Записывает в Displacement значение (ParentDisplacement > 0.f) ? FMath::Min(Displacement, ParentDisplacement * ReachStepAlpha) : Displacement
417 Обновляет InOutLinks.Last().Location операцией += с EndEffectorToTargetDir * Displacement
421 Цикл — for (int32 Index = NumLinks-2; Index > 0; Index--)
423   Объявляет — const FLimbLink& ChildLink = InOutLinks[Index+1];
424   Объявляет — FLimbLink& CurrentLink = InOutLinks[Index];
426   Записывает в CurrentLink.Location значение ChildLink.Location + (CurrentLink.Location - ChildLink.Location).GetUnsafeNormal() * ChildLink.Length
428   Если (bEnableRotationLimit)
430     Вызывает FABRIK_ApplyLinkConstraints_Forward(InOutLinks, Index, MinRotationAngleRadians)
```

<a id="sym-68850"></a>

## AnimationCore::FABRIK_BackwardReach

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 435 · function

```
void AnimationCore::FABRIK_BackwardReach(TArray<FLimbLink> & InOutLinks,const FVector & InRootTargetLocation,float ReachStepAlpha,bool bEnableRotationLimit,float MinRotationAngleRadians)
```

AST · строки 435–479

```
442 Объявляет — const int32 NumLinks = InOutLinks.Num();
448 Объявляет — FVector RootToRootTarget = InRootTargetLocation - InOutLinks[0].Location;
450 Объявляет — FVector RootToRootTargetDir;
451 Объявляет — float RootToRootTargetSize;
452 Вызывает RootToRootTarget.ToDirectionAndLength(RootToRootTargetDir, RootToRootTargetSize)
454 Объявляет — float Displacement = RootToRootTargetSize;
456 Цикл — for (int32 Index = 0; Index < NumLinks-1; Index++)
458   Объявляет — FVector RootToChild = InOutLinks[Index].Location - InOutLinks[0].Location;
459   Объявляет — float ChildDisplacement = static_cast<float>(FVector::DotProduct(RootToChild, RootToRootTargetDir));
461   Записывает в Displacement значение (ChildDisplacement > 0.f) ? FMath::Min(Displacement, ChildDisplacement * ReachStepAlpha) : Displacement
464 Обновляет InOutLinks[0].Location операцией += с RootToRootTargetDir * Displacement
468 Цикл — for (int32 Index = 1; Index < NumLinks-1; Index++)
470   Объявляет — const FLimbLink& ParentLink = InOutLinks[Index-1];
471   Объявляет — FLimbLink& CurrentLink = InOutLinks[Index];
472   Записывает в CurrentLink.Location значение ParentLink.Location + (CurrentLink.Location - ParentLink.Location).GetUnsafeNormal() * CurrentLink.Length
474   Если (bEnableRotationLimit)
476     Вызывает FABRIK_ApplyLinkConstraints_Backward(InOutLinks, Index, MinRotationAngleRadians)
```

<a id="sym-68851"></a>

## AnimationCore::SolveFABRIK

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 481 · function

```
void AnimationCore::SolveFABRIK(TArray<FLimbLink> & InOutLinks,const FVector & InTargetLocation,float InReachPrecision,int32 InMaxIterations,bool bUseAngleLimit,float MinRotationAngleRadians,float ReachStepAlpha,float PullDistribution,bool bAveragePull)
```

AST · строки 481–583

```
492 Объявляет — const int32 NumLinks = InOutLinks.Num();
495 Объявляет — const float ReachPrecision = FMath::Max(InReachPrecision, UE_KINDA_SMALL_NUMBER);
497 Объявляет — const FVector RootTargetLocation = InOutLinks[0].Location;
500 Объявляет — float Slop = static_cast<float>(FVector::Dist(InOutLinks.Last().Location, InTargetLocation));
502 Если (Slop > ReachPrecision || bUseAngleLimit)
504   Если (bUseAngleLimit)
508     Объявляет — const FVector PlaneNormal = FindPlaneNormal(InOutLinks, RootTargetLocation, InTargetLocation);
510     Цикл — for (int32 Index = NumLinks-2; Index > 0; Index--)
512       Объявляет — const FLimbLink& ChildLink = InOutLinks[Index + 1];
513       Объявляет — FLimbLink& CurrentLink = InOutLinks[Index];
514       Объявляет — const FLimbLink& ParentLink = InOutLinks[Index - 1];
516       Объявляет — const FVector ChildAxisX = (ChildLink.Location - CurrentLink.Location).GetSafeNormal();
517       Объявляет — const FVector ChildAxisY = FVector::CrossProduct(PlaneNormal, ChildAxisX);
518       Объявляет — const FVector ParentAxisX = (ParentLink.Location - CurrentLink.Location).GetSafeNormal();
521       Записывает в CurrentLink.LinkAxisZ значение FVector::DotProduct(ParentAxisX, ChildAxisY) > 0.f ? PlaneNormal : -PlaneNormal
526   Объявляет — const FVector EndToTarget = InTargetLocation - InOutLinks.Last().Location;
527   Объявляет — const FVector RootToTarget = RootTargetLocation - InOutLinks[0].Location;
528   Объявляет — const FVector PullDistributionOffset = PullDistribution * (EndToTarget) + (1.f - PullDistribution) * (RootToTarget);
529   Цикл — for (int32 Index = 0; Index < NumLinks; Index++)
531     Обновляет InOutLinks[Index].Location операцией += с PullDistributionOffset
534   Объявляет — int32 IterationCount = 1;
535   Объявляет — const int32 MaxIterations = FMath::Max(InMaxIterations, 1);
536   Тело цикла — do
538     Объявляет — const float PreviousSlop = Slop;
541     Объявляет — const bool bNeedPullAveraging =(NumLinks > 3) && bAveragePull && (Slop > 1.f);
542     Если (bNeedPullAveraging)
544       Объявляет — TArray<FLimbLink> ForwardPull = InOutLinks;
545       Вызывает FABRIK_ForwardReach(ForwardPull, InTargetLocation, ReachStepAlpha, bUseAngleLimit, MinRotationAngleRadians)
547       Объявляет — TArray<FLimbLink> BackwardPull = InOutLinks;
548       Вызывает FABRIK_BackwardReach(BackwardPull,RootTargetLocation, ReachStepAlpha, bUseAngleLimit, MinRotationAngleRadians)
551       Цикл — for (int32 LinkIndex = 0; LinkIndex < NumLinks; LinkIndex++)
553         Записывает в InOutLinks[LinkIndex].Location значение 0.5f * (ForwardPull[LinkIndex].Location + BackwardPull[LinkIndex].Location)
556     Иначе
558       Вызывает FABRIK_ForwardReach(InOutLinks, InTargetLocation, ReachStepAlpha, bUseAngleLimit, MinRotationAngleRadians)
559       Вызывает FABRIK_BackwardReach(InOutLinks, RootTargetLocation, ReachStepAlpha, bUseAngleLimit, MinRotationAngleRadians)
562     Записывает в Slop значение static_cast<float>(FVector::Dist( InOutLinks.Last().Location, InTargetLocation) + FVector::Dist(InOutLinks[0].Location, RootTargetLocation))
565     Если (Slop > PreviousSlop)
567       Выходит из ближайшего цикла или switch — break;
536   Условие продолжения — ((Slop > ReachPrecision) && (++IterationCount < MaxIterations))
573   Если (!InOutLinks[0].Location.Equals(RootTargetLocation))
575     Вызывает FABRIK_BackwardReach(InOutLinks, RootTargetLocation, ReachStepAlpha, bUseAngleLimit, MinRotationAngleRadians)
579   Объявляет — FLimbLink& EndLink = InOutLinks[NumLinks-1];
580   Объявляет — const FLimbLink& ParentLink = InOutLinks[NumLinks-2];
581   Записывает в EndLink.Location значение ParentLink.Location + (EndLink.Location - ParentLink.Location).GetUnsafeNormal() * EndLink.Length
```

<a id="sym-68852"></a>

## AnimationCore::SolveLimb

Plugins/Animation/IKRig/Source/IKRig/Private/Rig/Solvers/LimbSolver.cpp, строка 585 · function

```
bool AnimationCore::SolveLimb(TArray<FLimbLink> & InOutLinks,float LimbLength,const FVector & GoalLocation,float Precision,int32 InMaxIterations,const FVector & HingeRotationAxis,bool bUseAngleLimit,float MinRotationAngle,float ReachStepAlpha,bool bAveragePull,float PullDistribution)
```

AST · строки 585–629

```
599 Объявляет — const FVector& EndLocation = InOutLinks.Last().Location;
600 Объявляет — const bool FootAtGoal = EndLocation.Equals(GoalLocation, Precision);
602 Если (FootAtGoal && !bUseAngleLimit)
604   Возвращает false
607 Объявляет — const bool bDirectSolve = ( InOutLinks.Num() == 3 );
608 Если (bDirectSolve)
610   Объявляет — const FVector& RootLocation = InOutLinks[0].Location;
613   Если (FVector::DistSquared(RootLocation, GoalLocation) >= FMath::Square(LimbLength))
615     Вызывает SolveStraightLimb(InOutLinks, GoalLocation)
617   Иначе
619     Вызывает SolveTwoBoneIK(InOutLinks, GoalLocation, HingeRotationAxis)
622 Иначе
624   Объявляет — const float MinRotationAngleRadians = FMath::DegreesToRadians(FMath::Clamp(MinRotationAngle, 0.f, 90.f));
625   Вызывает SolveFABRIK(InOutLinks, GoalLocation, Precision, InMaxIterations, bUseAngleLimit, MinRotationAngleRadians, ReachStepAlpha, PullDistribution, bAveragePull)
628 Возвращает true
```

<a id="sym-68853"></a>

## UIKRigComponent::SetIKRigGoalPositionAndRotation

Plugins/Animation/IKRig/Source/IKRig/Public/ActorComponents/IKRigComponent.h, строка 22 · function

```
void UIKRigComponent::SetIKRigGoalPositionAndRotation(const FName GoalName,const FVector Position,const FQuat Rotation,const float PositionAlpha,const float RotationAlpha)
```

AST · строки 22–40

```
29 Вызывает GoalContainer.SetIKGoal( FIKRigGoal( GoalName, NAME_None, Position, Rotation, PositionAlpha, RotationAlpha, EIKRigGoalSpace::Component, EIKRigGoalSpace::Component, true))
```

<a id="sym-68854"></a>

## UIKRigComponent::SetIKRigGoalTransform

Plugins/Animation/IKRig/Source/IKRig/Public/ActorComponents/IKRigComponent.h, строка 44 · function

```
void UIKRigComponent::SetIKRigGoalTransform(const FName GoalName,const FTransform Transform,const float PositionAlpha,const float RotationAlpha)
```

AST · строки 44–63

```
50 Объявляет — const FVector Position = Transform.GetTranslation();
51 Объявляет — const FQuat Rotation = Transform.GetRotation();
52 Вызывает GoalContainer.SetIKGoal( FIKRigGoal( GoalName, NAME_None, Position, Rotation, PositionAlpha, RotationAlpha, EIKRigGoalSpace::Component, EIKRigGoalSpace::Component, true))
```

<a id="sym-68855"></a>

## UIKRigComponent::SetIKRigGoal

Plugins/Animation/IKRig/Source/IKRig/Public/ActorComponents/IKRigComponent.h, строка 67 · function

```
void UIKRigComponent::SetIKRigGoal(const FIKRigGoal & Goal)
```

Передаёт управление GoalContainer.SetIKGoal с аргументами Goal. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает GoalContainer.SetIKGoal(Goal)
```

<a id="sym-68856"></a>

## UIKRigComponent::ClearAllGoals

Plugins/Animation/IKRig/Source/IKRig/Public/ActorComponents/IKRigComponent.h, строка 74 · function

```
void UIKRigComponent::ClearAllGoals()
```

Передаёт управление GoalContainer.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает GoalContainer.Empty()
```

<a id="sym-68857"></a>

## UIKRigComponent::AddIKGoals_Implementation

Plugins/Animation/IKRig/Source/IKRig/Public/ActorComponents/IKRigComponent.h, строка 78 · function

```
void UIKRigComponent::AddIKGoals_Implementation(TMap<FName,FIKRigGoal> & OutGoals)
```

AST · строки 78–85

```
80 Объявляет — const TArray<FIKRigGoal>& Goals = GoalContainer.GetGoalArray();
81 Перебор — for (const FIKRigGoal& Goal : Goals)
83   Вызывает OutGoals.Add(Goal.Name, Goal)
```

<a id="sym-68858"></a>

## IIKGoalCreatorInterface::AddIKGoals

Plugins/Animation/IKRig/Source/IKRig/Public/ActorComponents/IKRigInterface.h, строка 24 · prototype

```
void IIKGoalCreatorInterface::AddIKGoals(TMap<FName,FIKRigGoal> & OutGoals)
```

Явное объявление · строки 24–24

```
24 Событие IIKGoalCreatorInterface::AddIKGoals допускает переопределение в Blueprint. Нативная точка реализации — AddIKGoals_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-68859"></a>

## FAnimNode_IKRig::FAnimNode_IKRig

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 26 · prototype

```
UE_API FAnimNode_IKRig::FAnimNode_IKRig()
```

[Разбор связанной реализации](symbols-0068.md#sym-67804)

<a id="sym-68860"></a>

## FAnimNode_IKRig::GatherDebugData

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 85 · prototype

```
UE_API void FAnimNode_IKRig::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0068.md#sym-67809)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-68861"></a>

## FAnimNode_IKRig::Initialize_AnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 86 · prototype

```
UE_API void FAnimNode_IKRig::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0068.md#sym-67810)

<a id="sym-68862"></a>

## FAnimNode_IKRig::CacheBones_AnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 87 · prototype

```
UE_API void FAnimNode_IKRig::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0068.md#sym-67816)

<a id="sym-68863"></a>

## FAnimNode_IKRig::Evaluate_AnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 88 · prototype

```
UE_API void FAnimNode_IKRig::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0068.md#sym-67805)

<a id="sym-68864"></a>

## FAnimNode_IKRig::Update_AnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 89 · prototype

```
UE_API void FAnimNode_IKRig::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0068.md#sym-67811)

<a id="sym-68865"></a>

## FAnimNode_IKRig::HasPreUpdate

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 90 · function

```
bool FAnimNode_IKRig::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-68866"></a>

## FAnimNode_IKRig::PreUpdate

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 91 · prototype

```
UE_API void FAnimNode_IKRig::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0068.md#sym-67812)

<a id="sym-68867"></a>

## FAnimNode_IKRig::NeedsOnInitializeAnimInstance

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 92 · function

```
bool FAnimNode_IKRig::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-68868"></a>

## FAnimNode_IKRig::OnInitializeAnimInstance

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 93 · prototype

```
UE_API void FAnimNode_IKRig::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0068.md#sym-67813)

<a id="sym-68869"></a>

## FAnimNode_IKRig::SetProcessorNeedsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 97 · prototype

```
UE_API void FAnimNode_IKRig::SetProcessorNeedsInitialized()
```

[Разбор связанной реализации](symbols-0068.md#sym-67814)

Комментарий исходника

```
force reinitialization
```

<a id="sym-68870"></a>

## FAnimNode_IKRig::GetIKRigProcessor

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 99 · prototype

```
UE_API FIKRigProcessor * FAnimNode_IKRig::GetIKRigProcessor()
```

[Разбор связанной реализации](symbols-0068.md#sym-67815)

<a id="sym-68871"></a>

## FAnimNode_IKRig::CopyInputPoseToSolver

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 120 · prototype

```
UE_API void FAnimNode_IKRig::CopyInputPoseToSolver(FCompactPose & InputPose)
```

[Разбор связанной реализации](symbols-0068.md#sym-67806)

<a id="sym-68872"></a>

## FAnimNode_IKRig::AssignGoalTargets

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 121 · prototype

```
UE_API void FAnimNode_IKRig::AssignGoalTargets()
```

[Разбор связанной реализации](symbols-0068.md#sym-67807)

<a id="sym-68873"></a>

## FAnimNode_IKRig::CopyOutputPoseToAnimGraph

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 122 · prototype

```
UE_API void FAnimNode_IKRig::CopyOutputPoseToAnimGraph(FCompactPose & OutputPose)
```

[Разбор связанной реализации](symbols-0068.md#sym-67808)

<a id="sym-68874"></a>

## FAnimNode_IKRig::ConditionalDebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 124 · prototype

```
UE_API void FAnimNode_IKRig::ConditionalDebugDraw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67824)

<a id="sym-68875"></a>

## FAnimNode_IKRig::GetTargetClass

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 130 · function

```
UClass * FAnimNode_IKRig::GetTargetClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 130–130

```
130 Возвращает nullptr
```

<a id="sym-68876"></a>

## FAnimNode_IKRig::InitializeProperties

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 131 · prototype

```
UE_API void FAnimNode_IKRig::InitializeProperties(const UObject * InSourceInstance,UClass * InTargetClass)
```

[Разбор связанной реализации](symbols-0068.md#sym-67817)

<a id="sym-68877"></a>

## FAnimNode_IKRig::PropagateInputProperties

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_IKRig.h, строка 132 · prototype

```
UE_API void FAnimNode_IKRig::PropagateInputProperties(const UObject * InSourceInstance)
```

[Разбор связанной реализации](symbols-0068.md#sym-67823)

<a id="sym-68878"></a>

## FAnimNode_RetargetPoseFromMesh::Initialize_AnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 81 · prototype

```
UE_API void FAnimNode_RetargetPoseFromMesh::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0068.md#sym-67825)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-68879"></a>

## FAnimNode_RetargetPoseFromMesh::CacheBones_AnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 82 · prototype

```
UE_API void FAnimNode_RetargetPoseFromMesh::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0068.md#sym-67826)

<a id="sym-68880"></a>

## FAnimNode_RetargetPoseFromMesh::Update_AnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 83 · prototype

```
UE_API void FAnimNode_RetargetPoseFromMesh::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0068.md#sym-67827)

<a id="sym-68881"></a>

## FAnimNode_RetargetPoseFromMesh::Evaluate_AnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 84 · prototype

```
UE_API void FAnimNode_RetargetPoseFromMesh::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0068.md#sym-67828)

<a id="sym-68882"></a>

## FAnimNode_RetargetPoseFromMesh::HasPreUpdate

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 85 · function

```
bool FAnimNode_RetargetPoseFromMesh::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-68883"></a>

## FAnimNode_RetargetPoseFromMesh::PreUpdate

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 86 · prototype

```
UE_API void FAnimNode_RetargetPoseFromMesh::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0068.md#sym-67832)

<a id="sym-68884"></a>

## FAnimNode_RetargetPoseFromMesh::GetLODThreshold

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 87 · function

```
int32 FAnimNode_RetargetPoseFromMesh::GetLODThreshold() const
```

AST · строки 87–87

```
87 Возвращает LODThreshold
```

<a id="sym-68885"></a>

## FAnimNode_RetargetPoseFromMesh::GetTargetClass

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 91 · function

```
UClass * FAnimNode_RetargetPoseFromMesh::GetTargetClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 91–91

```
91 Возвращает nullptr
```

<a id="sym-68886"></a>

## FAnimNode_RetargetPoseFromMesh::GetRetargetProcessor

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 95 · prototype

```
UE_API FIKRetargetProcessor * FAnimNode_RetargetPoseFromMesh::GetRetargetProcessor()
```

[Разбор связанной реализации](symbols-0068.md#sym-67834)

Комментарий исходника

```
access to the runtime processor
```

<a id="sym-68887"></a>

## FAnimNode_RetargetPoseFromMesh::EnsureProcessorIsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 98 · prototype

```
UE_API bool FAnimNode_RetargetPoseFromMesh::EnsureProcessorIsInitialized(const USkeletalMeshComponent * TargetMeshComponent)
```

[Разбор связанной реализации](symbols-0068.md#sym-67835)

Комментарий исходника

```
returns true if processor is setup and ready to go, false otherwise
```

<a id="sym-68888"></a>

## FAnimNode_RetargetPoseFromMesh::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 101 · prototype

```
UE_API bool FAnimNode_RetargetPoseFromMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0068.md#sym-67837)

Комментарий исходника

```
load deprecated properties
```

<a id="sym-68889"></a>

## FAnimNode_RetargetPoseFromMesh::PostSerialize

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 102 · prototype

```
UE_API void FAnimNode_RetargetPoseFromMesh::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0068.md#sym-67838)

<a id="sym-68890"></a>

## FAnimNode_RetargetPoseFromMesh::GetAverageExecutionTime

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 105 · prototype

```
UE_API double FAnimNode_RetargetPoseFromMesh::GetAverageExecutionTime() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67839)

<a id="sym-68891"></a>

## FAnimNode_RetargetPoseFromMesh::CopyInputPropertiesToVariables

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 120 · prototype

```
void FAnimNode_RetargetPoseFromMesh::CopyInputPropertiesToVariables(const UObject * InSourceInstance)
```

[Разбор связанной реализации](symbols-0068.md#sym-67840)

Комментарий исходника

```
pulls runtime values of variables out of anim instance and stores in RuntimeVariables
```

<a id="sym-68892"></a>

## FAnimNode_RetargetPoseFromMesh::CopyBoundCurveValues

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 123 · prototype

```
void FAnimNode_RetargetPoseFromMesh::CopyBoundCurveValues(const UObject * InSourceInstance)
```

[Разбор связанной реализации](symbols-0068.md#sym-67841)

Комментарий исходника

```
fills BoundCurves from the anim instance
```

<a id="sym-68893"></a>

## FAnimNode_RetargetPoseFromMesh::GetMergedRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/AnimNode_RetargetPoseFromMesh.h, строка 126 · prototype

```
UE_API FRetargetProfile FAnimNode_RetargetPoseFromMesh::GetMergedRetargetProfile(bool bEnableIK) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67836)

Комментарий исходника

```
get a retarget profile that includes settings from the asset, plus any custom profile overrides
```

<a id="sym-68894"></a>

## FIKRigWorkData::FIKRigWorkData

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/RigUnit_IKRig.h, строка 19 · function

```
FIKRigWorkData::FIKRigWorkData()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-68895"></a>

## FIKRigGoalInput::FIKRigGoalInput

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/RigUnit_IKRig.h, строка 31 · function

```
FIKRigGoalInput::FIKRigGoalInput()
```

AST · строки 31–37

```
31 Инициализирует — : GoalName(NAME_None), Transform(FTransform::Identity), PositionAlpha(1.0), RotationAlpha(1.0)
36 Пустое тело функции.
```

<a id="sym-68896"></a>

## FRigUnit_IKRig::FRigUnit_IKRig

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/RigUnit_IKRig.h, строка 62 · function

```
FRigUnit_IKRig::FRigUnit_IKRig()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-68897"></a>

## FRigUnit_IKRig::RIGVM_METHOD

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/RigUnit_IKRig.h, строка 64 · prototype

```
FRigUnit_IKRig::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-68898"></a>

## FRigUnit_IKRig::CacheRigElements

Plugins/Animation/IKRig/Source/IKRig/Public/AnimNodes/RigUnit_IKRig.h, строка 80 · prototype

```
void FRigUnit_IKRig::CacheRigElements(TArray<FCachedRigElement> & OutMap,const TArray<FName> & InBoneNames,URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0068.md#sym-67844)

<a id="sym-68899"></a>

## FIKRigModule::StartupModule

Plugins/Animation/IKRig/Source/IKRig/Public/IKRig.h, строка 18 · prototype

```
void FIKRigModule::StartupModule()
```

[Разбор связанной реализации](symbols-0068.md#sym-67846)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-68900"></a>

## FIKRigModule::ShutdownModule

Plugins/Animation/IKRig/Source/IKRig/Public/IKRig.h, строка 19 · prototype

```
void FIKRigModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0068.md#sym-67847)

<a id="sym-68901"></a>

## IKRigDebugRendering::DrawWireCube

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigDebugRendering.h, строка 45 · function

```
void IKRigDebugRendering::DrawWireCube(FPrimitiveDrawInterface * PDI,const FTransform & Transform,FLinearColor Color,float Size,float Thickness)
```

AST · строки 45–62

```
52 Объявляет — const float Scale = FMath::Clamp(Size, 0.01f, 1000.0f);
53 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < CubeEdges.Num() - 1; EdgeIndex += 2)
55   Вызывает PDI->DrawLine( Transform.TransformPosition(CubeVertices[CubeEdges[EdgeIndex]] * Scale), Transform.TransformPosition(CubeVertices[CubeEdges[EdgeIndex + 1]] * Scale), Color, SDPG_Foreground, Thickness)
```

<a id="sym-68902"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIKRig,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-68903"></a>

## FIKRigLogger::SetLogTarget

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 15 · prototype

```
UE_API void FIKRigLogger::SetLogTarget(const UObject * InAsset)
```

[Разбор связанной реализации](symbols-0068.md#sym-67849)

Комментарий исходника

```
Assign an asset for this log to store messages for.
```

<a id="sym-68904"></a>

## FIKRigLogger::GetLogTarget

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 17 · prototype

```
UE_API FName FIKRigLogger::GetLogTarget() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67850)

Комментарий исходника

```
Get the name this log is currently outputting to
```

<a id="sym-68905"></a>

## FIKRigLogger::LogError

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 19 · prototype

```
UE_API void FIKRigLogger::LogError(const FText & Message) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67851)

Комментарий исходника

```
Log a warning message to display to user.
```

<a id="sym-68906"></a>

## FIKRigLogger::LogWarning

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 21 · prototype

```
UE_API void FIKRigLogger::LogWarning(const FText & Message) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67852)

Комментарий исходника

```
Log a warning message to display to user.
```

<a id="sym-68907"></a>

## FIKRigLogger::LogInfo

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 23 · prototype

```
UE_API void FIKRigLogger::LogInfo(const FText & Message) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67853)

Комментарий исходника

```
Log a message to display to editor output log.
```

<a id="sym-68908"></a>

## FIKRigLogger::Clear

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 25 · prototype

```
UE_API void FIKRigLogger::Clear() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67854)

Комментарий исходника

```
clear all the stored messages
```

<a id="sym-68909"></a>

## FIKRigLogger::GetErrors

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 27 · function

```
const TArray<FText> & FIKRigLogger::GetErrors() const
```

Границы Ctags · строки 27–27

```
27 Возвращает Errors
```

<a id="sym-68910"></a>

## FIKRigLogger::GetWarnings

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 28 · function

```
const TArray<FText> & FIKRigLogger::GetWarnings() const
```

Границы Ctags · строки 28–28

```
28 Возвращает Warnings
```

<a id="sym-68911"></a>

## FIKRigLogger::GetMessages

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigLogger.h, строка 29 · function

```
const TArray<FText> & FIKRigLogger::GetMessages() const
```

Границы Ctags · строки 29–29

```
29 Возвращает Messages
```

<a id="sym-68912"></a>

## FIKRigObjectVersion::FIKRigObjectVersion

Plugins/Animation/IKRig/Source/IKRig/Public/IKRigObjectVersion.h, строка 12 · prototype

```
FIKRigObjectVersion::FIKRigObjectVersion()
```

Явное объявление · строки 12–12

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-68913"></a>

## FRetargetChainPair::FRetargetChainPair

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 25 · prototype

```
FRetargetChainPair::FRetargetChainPair()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-68914"></a>

## FRetargetChainPair::FRetargetChainPair

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 26 · function

```
FRetargetChainPair::FRetargetChainPair(const FName InTargetChainName,const FName InSourceChainName)
```

AST · строки 26–27

```
26 Инициализирует — : TargetChainName(InTargetChainName), SourceChainName(InSourceChainName)
27 Пустое тело функции.
```

<a id="sym-68915"></a>

## FRetargetChainMapping::ReinitializeWithIKRigs

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 45 · prototype

```
UE_API void FRetargetChainMapping::ReinitializeWithIKRigs(const UIKRigDefinition * InSourceIKRig,const UIKRigDefinition * InTargetIKRig)
```

[Разбор связанной реализации](symbols-0068.md#sym-67855)

Комментарий исходника

```
cleans the chain mapping to reflect the chains in the provided source/target IK Rigs
NOTE: this will maintain existing mappings while removing unused ones and adding missing ones
```

<a id="sym-68916"></a>

## FRetargetChainMapping::IsReady

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 48 · prototype

```
UE_API bool FRetargetChainMapping::IsReady() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67858)

Комментарий исходника

```
returns true if both a source and target IK Rig have been loaded
```

<a id="sym-68917"></a>

## FRetargetChainMapping::HasAnyChains

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 51 · prototype

```
UE_API bool FRetargetChainMapping::HasAnyChains() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67859)

Комментарий исходника

```
returns true if any chains have been loaded, regardless of if they are mapped
```

<a id="sym-68918"></a>

## FRetargetChainMapping::GetIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 54 · prototype

```
UE_API const UIKRigDefinition * FRetargetChainMapping::GetIKRig(ERetargetSourceOrTarget SourceOrTarget)
```

[Разбор связанной реализации](symbols-0068.md#sym-67860)

Комментарий исходника

```
get one of the IK Rigs used in this mapping
```

<a id="sym-68919"></a>

## FRetargetChainMapping::HasChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 60 · prototype

```
UE_API bool FRetargetChainMapping::HasChain(const FName & InChainName,ERetargetSourceOrTarget InSourceOrTarget) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67861)

Комментарий исходника

```
Check if the chain exists.
@param InChainName the name of either a source or target chain
@param InSourceOrTarget the side that InChainName belongs to (either source or target)
@return true if the chain is present in the mapping
```

<a id="sym-68920"></a>

## FRetargetChainMapping::GetChainMappedTo

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 66 · prototype

```
UE_API FName FRetargetChainMapping::GetChainMappedTo(const FName InChainName,ERetargetSourceOrTarget InSourceOrTarget) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67864)

Комментарий исходника

```
Get the name of the bone chain mapped to this chain.
@param InChainName the name of either a source or target chain
@param InSourceOrTarget the side that InChainName belongs to (either source or target)
@return the name of the chain that InChainName is mapped to (possibly NAME_None)
```

<a id="sym-68921"></a>

## FRetargetChainMapping::FindChainPair

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 71 · prototype

```
UE_API FRetargetChainPair * FRetargetChainMapping::FindChainPair(const FName & InChainName,ERetargetSourceOrTarget InSourceOrTarget) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67865)

Комментарий исходника

```
returns the chain pair belonging to the supplied chain or nullptr if not found
@param InChainName the name of either a source or target chain
@param InSourceOrTarget the side that InChainName belongs to (either source or target)
```

<a id="sym-68922"></a>

## FRetargetChainMapping::FindChainPairConst

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 72 · prototype

```
UE_API const FRetargetChainPair * FRetargetChainMapping::FindChainPairConst(const FName & InChainName,ERetargetSourceOrTarget InSourceOrTarget) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67866)

<a id="sym-68923"></a>

## FRetargetChainMapping::GetChainPairs

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 75 · prototype

```
UE_API TArray<FRetargetChainPair> & FRetargetChainMapping::GetChainPairs()
```

[Разбор связанной реализации](symbols-0068.md#sym-67867)

Комментарий исходника

```
Get read-write access to the mapping from target to source chains (by name)
```

<a id="sym-68924"></a>

## FRetargetChainMapping::GetChainPairs

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 76 · prototype

```
UE_API const TArray<FRetargetChainPair> & FRetargetChainMapping::GetChainPairs() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67868)

<a id="sym-68925"></a>

## FRetargetChainMapping::GetChainNames

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 79 · prototype

```
UE_API TArray<FName> FRetargetChainMapping::GetChainNames(ERetargetSourceOrTarget InSourceOrTarget) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67869)

Комментарий исходника

```
Get the names of all the chains in either the source or target IK Rig
```

<a id="sym-68926"></a>

## FRetargetChainMapping::SetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 84 · prototype

```
UE_API void FRetargetChainMapping::SetChainMapping(const FName InTargetChainName,const FName InSourceChainName)
```

[Разбор связанной реализации](symbols-0068.md#sym-67870)

Комментарий исходника

```
Map target chain to a source chain.
@param InTargetChainName the name of a target chain
@param InSourceChainName the name of a source chain
```

<a id="sym-68927"></a>

## FRetargetChainMapping::SortMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 87 · prototype

```
UE_API void FRetargetChainMapping::SortMapping()
```

[Разбор связанной реализации](symbols-0068.md#sym-67871)

Комментарий исходника

```
sort mapping hierarchically (root to leaf based on Target IK Rig hierarchy)
```

<a id="sym-68928"></a>

## FRetargetChainMapping::AutoMapChains

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 90 · prototype

```
UE_API void FRetargetChainMapping::AutoMapChains(const EAutoMapChainType AutoMapType,const bool bForceRemap)
```

[Разбор связанной реализации](symbols-0068.md#sym-67875)

Комментарий исходника

```
automatically map the source and target chains together
```

<a id="sym-68929"></a>

## FRetargetChainMapping::LoadFromDeprecatedChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetChainMapping.h, строка 93 · prototype

```
UE_API PRAGMA_DISABLE_DEPRECATION_WARNINGS void FRetargetChainMapping::LoadFromDeprecatedChainSettings(const TArray<URetargetChainSettings * > & InChainSettings)
```

[Разбор связанной реализации](symbols-0068.md#sym-67876)

<a id="sym-68930"></a>

## URetargetChainSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetDeprecated.h, строка 199 · prototype

```
UE_API void URetargetChainSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0068.md#sym-67877)

Комментарий исходника

```
UObject
```

<a id="sym-68931"></a>

## URetargetRootSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetDeprecated.h, строка 262 · prototype

```
UE_API void URetargetRootSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0068.md#sym-67878)

<a id="sym-68932"></a>

## IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOpUtils.h, строка 38 · function

```
void IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig(TArray<T> & InOutChainSettings,const FIKRetargetOpBase * InRetargetOp,const bool bSkipUnmappedChains,const bool bSkipNonIKChains)
```

AST · строки 38–119

```
47 Если (!InRetargetOp)
49   Завершает вызов без значения
52 Объявляет — const UIKRigDefinition* TargetIKRig = InRetargetOp->GetCustomTargetIKRig();
53 Если (!TargetIKRig)
55   Завершает вызов без значения
58 Объявляет — const TArray<FBoneChain>& TargetChains = TargetIKRig->GetRetargetChains();
59 Если (TargetChains.IsEmpty())
61   Завершает вызов без значения
64 Объявляет — const FRetargetChainMapping* ChainMapping = InRetargetOp->GetChainMapping();
65 Если (bSkipUnmappedChains && !ChainMapping)
67   Завершает вызов без значения
71 Объявляет — TArray<FName> RequiredTargetChains;
72 Перебор — for (const FBoneChain& TargetChain : TargetChains)
74   Если (bSkipNonIKChains && TargetChain.IKGoalName == NAME_None)
76     Переходит к следующей итерации — continue;
79   Если (bSkipUnmappedChains && ChainMapping)
81     Объявляет — const FName SourceChain = ChainMapping->GetChainMappedTo(TargetChain.ChainName, ERetargetSourceOrTarget::Target);
82     Если (SourceChain == NAME_None)
84       Переходит к следующей итерации — continue;
88   Вызывает RequiredTargetChains.Add(TargetChain.ChainName)
91 Если (RequiredTargetChains.IsEmpty())
93   Завершает вызов без значения
97 Вызывает InOutChainSettings.RemoveAll([&RequiredTargetChains](const T& InChainSettings) { return !RequiredTargetChains.Contains(InChainSettings.GetName()); })
103 Перебор — for (FName RequiredTargetChain : RequiredTargetChains)
105   Объявляет — bool bFound = false;
106   Перебор — for (const T& ChainSettings : InOutChainSettings)
108     Если (ChainSettings.GetName() == RequiredTargetChain)
110       Записывает в bFound значение true
111       Выходит из ближайшего цикла или switch — break;
114   Если (!bFound)
116     Вызывает InOutChainSettings.Emplace(RequiredTargetChain)
```

<a id="sym-68933"></a>

## IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig::__anon27c612f90102

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOpUtils.h, строка 98 · function

```
IKRetargetOpUtils::SynchronizeChainSettingsWithIKRig::__anon27c612f90102(const T& InChainSettings)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [&RequiredTargetChains]
99 Возвращает !RequiredTargetChains.Contains(InChainSettings.GetName())
```

<a id="sym-68934"></a>

## IKRetargetOpUtils::OnRetargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOpUtils.h, строка 137 · function

```
void IKRetargetOpUtils::OnRetargetChainRenamed(TArray<T> & InOutChainSettings,const FName InOldChainName,const FName InNewChainName)
```

AST · строки 137–146

```
139 Перебор — for (T& ChainSettings : InOutChainSettings)
141   Если (ChainSettings.GetName() == InOldChainName)
143     Вызывает ChainSettings.SetName(InNewChainName)
```

<a id="sym-68935"></a>

## IKRetargetOpUtils::CopyChainSettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOpUtils.h, строка 165 · function

```
void IKRetargetOpUtils::CopyChainSettingsAtRuntime(const TArray<T> & InSettingsToCopyFrom,TArray<T> & InSettingsToCopyTo)
```

AST · строки 165–178

```
167 Перебор — for (const T& SettingsToCopyFrom : InSettingsToCopyFrom)
169   Перебор — for (T& SettingsToCopyTo : InSettingsToCopyTo)
171     Если (SettingsToCopyFrom.GetName() == SettingsToCopyTo.GetName())
173       Записывает в SettingsToCopyTo значение SettingsToCopyFrom
174       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-68936"></a>

## IKRetargetOpUtils::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOpUtils.h, строка 198 · function

```
void IKRetargetOpUtils::ResetChainSettingsToDefault(TArray<T> & InChainSettingsArray,const FName & InChainName)
```

AST · строки 198–209

```
200 Перебор — for (T& ChainSettings : InChainSettingsArray)
202   Если (ChainSettings.GetName() == InChainName)
205     Записывает в ChainSettings значение T(InChainName)
206     Завершает вызов без значения
```

<a id="sym-68937"></a>

## IKRetargetOpUtils::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOpUtils.h, строка 230 · function

```
bool IKRetargetOpUtils::AreChainSettingsAtDefault(const TArray<T> & InChainSettingsArray,const FName & InChainName)
```

AST · строки 230–242

```
232 Перебор — for (const T& ChainSettings : InChainSettingsArray)
234   Если (ChainSettings.GetName() == InChainName)
236     Объявляет — const T DefaultSettings(InChainName);
237     Возвращает ChainSettings == DefaultSettings
241 Возвращает true
```

<a id="sym-68938"></a>

## IKRetargetOpUtils::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOpUtils.h, строка 261 · function

```
uint8 * IKRetargetOpUtils::GetChainSettingsMemory(TArray<T> & InChainSettingsArray,const FName & InChainName)
```

AST · строки 261–272

```
263 Перебор — for (T& ChainSettings : InChainSettingsArray)
265   Если (ChainSettings.GetName() == InChainName)
267     Возвращает reinterpret_cast<uint8*>(&ChainSettings)
271 Возвращает nullptr
```

<a id="sym-68939"></a>

## FIKRetargetOpSkeletonProvider::~FIKRetargetOpSkeletonProvider

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 41 · function

```
FIKRetargetOpSkeletonProvider::~FIKRetargetOpSkeletonProvider()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-68940"></a>

## FIKRetargetOpSkeletonProvider::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 49 · function

```
USkeleton * FIKRetargetOpSkeletonProvider::GetSkeleton(const FName InPropertyName)
```

AST · строки 49–49

```
49 Возвращает const_cast<USkeleton*>(TargetSkeletonAsset)
```

<a id="sym-68941"></a>

## FIKRetargetOpSkeletonProvider::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 52 · function

```
USkeleton * FIKRetargetOpSkeletonProvider::GetSkeleton(const IPropertyHandle * InPropertyHandle)
```

AST · строки 52–52

```
52 Возвращает const_cast<USkeleton*>(TargetSkeletonAsset)
```

<a id="sym-68942"></a>

## FIKRetargetOpSettingsBase::~FIKRetargetOpSettingsBase

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 74 · prototype

```
FIKRetargetOpSettingsBase::~FIKRetargetOpSettingsBase()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-68943"></a>

## FIKRetargetOpSettingsBase::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 91 · function

```
void FIKRetargetOpSettingsBase::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает checkNoEntry()
```

<a id="sym-68944"></a>

## FIKRetargetOpSettingsBase::SerializeOpWithVersion

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 112 · function

```
bool FIKRetargetOpSettingsBase::SerializeOpWithVersion(FArchive & Ar,T & Self)
```

AST · строки 112–124

```
114 Вызывает Ar.UsingCustomVersion(FIKRigObjectVersion::GUID)
115 Вызывает T::StaticStruct()->SerializeTaggedProperties(Ar, reinterpret_cast<uint8*>(&Self), T::StaticStruct(), nullptr, nullptr)
117 Если (Ar.IsLoading())
119   Объявляет — const FIKRigObjectVersion::Type CustomVersion = static_cast<FIKRigObjectVersion::Type>(Ar.CustomVer(FIKRigObjectVersion::GUID));
120   Вызывает Self.PostLoad(CustomVersion)
123 Возвращает true
```

<a id="sym-68945"></a>

## FIKRetargetOpSettingsBase::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 128 · function

```
void FIKRetargetOpSettingsBase::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

Границы Ctags · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-68946"></a>

## FIKRetargetOpSettingsBase::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 132 · prototype

```
UE_API const UClass * FIKRetargetOpSettingsBase::GetControllerType() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67879)

Комментарий исходника

```
(optional, but recommended) provide a custom controller type (deriving from UIKRetargetOpControllerBase) as an API for editing the op
NOTE: this type will automatically be lazy instantiated when/if the user calls GetController() on the op.
```

<a id="sym-68947"></a>

## FIKRetargetOpSettingsBase::GetController

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 136 · prototype

```
UE_API UIKRetargetOpControllerBase * FIKRetargetOpSettingsBase::GetController(UObject * Outer)
```

[Разбор связанной реализации](symbols-0068.md#sym-67880)

Комментарий исходника

```
provide a scripting object to edit your custom settings type in the editor via BP/Python
NOTE: this returns an instance of whatever type is returned by GetControllerType(). This can be custom per op.
```

<a id="sym-68948"></a>

## FIKRetargetOpSettingsBase::CreateControllerIfNeeded

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 141 · prototype

```
UE_API UIKRetargetOpControllerBase * FIKRetargetOpSettingsBase::CreateControllerIfNeeded(UObject * Outer)
```

[Разбор связанной реализации](symbols-0068.md#sym-67881)

Комментарий исходника

```
helper function for settings structs to instantiate their own controller
```

<a id="sym-68949"></a>

## FIKRetargetOpSettingsBase::AssignSkeletonAssets

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 155 · prototype

```
UE_API void FIKRetargetOpSettingsBase::AssignSkeletonAssets(const USkeleton * InSourceSkeleton,const USkeleton * InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0068.md#sym-67884)

Комментарий исходника

```
assigned by the processor when an editor instance is initialized, used for UI reflection for bone selectors
NOTE: if your op has sub-settings structs that inherit from FIKRetargetOpSkeletonProvider, override this to give them pointers to the skeletons
```

<a id="sym-68950"></a>

## FOpExecutionTimer::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 163 · prototype

```
void FOpExecutionTimer::Reset()
```

[Разбор связанной реализации](symbols-0068.md#sym-67887)

Комментарий исходника

```
reset the running average execution time
```

<a id="sym-68951"></a>

## FOpExecutionTimer::StartNewFrame

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 166 · prototype

```
void FOpExecutionTimer::StartNewFrame()
```

[Разбор связанной реализации](symbols-0068.md#sym-67889)

Комментарий исходника

```
reset the per-frame time and update the running average
```

<a id="sym-68952"></a>

## FOpExecutionTimer::AddTimeThisFrame

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 170 · prototype

```
void FOpExecutionTimer::AddTimeThisFrame(const double InSeconds)
```

[Разбор связанной реализации](symbols-0068.md#sym-67888)

Комментарий исходника

```
call this to add some execution time for this frame
NOTE: this may be called multiple times per frame
```

<a id="sym-68953"></a>

## FOpExecutionTimer::GetRunningAverage

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 173 · prototype

```
UE_API double FOpExecutionTimer::GetRunningAverage() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67890)

Комментарий исходника

```
returns the current running average execution time using a 30 frame exponential moving average
```

<a id="sym-68954"></a>

## FIKRetargetOpBase::~FIKRetargetOpBase

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 197 · prototype

```
FIKRetargetOpBase::~FIKRetargetOpBase()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-68955"></a>

## FIKRetargetOpBase::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 201 · function

```
bool FIKRetargetOpBase::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 201–206

```
206 Записывает в bIsInitialized значение true
206 Возвращает true
```

<a id="sym-68956"></a>

## FIKRetargetOpBase::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 209 · function

```
void FIKRetargetOpBase::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Границы Ctags · строки 209–213

```
213 Пустое тело функции.
```

<a id="sym-68957"></a>

## FIKRetargetOpBase::PostInitialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 216 · function

```
void FIKRetargetOpBase::PostInitialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,FIKRigLogger & InLog)
```

Границы Ctags · строки 216–220

```
220 Пустое тело функции.
```

<a id="sym-68958"></a>

## FIKRetargetOpBase::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 223 · prototype

```
UE_API void FIKRetargetOpBase::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

[Разбор связанной реализации](symbols-0068.md#sym-67882)

Комментарий исходника

```
(optional) called during the PostLoad of the owning asset. Can be used to apply patches to the data for backwards compatibility.
```

<a id="sym-68959"></a>

## FIKRetargetOpBase::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 226 · function

```
void FIKRetargetOpBase::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

Границы Ctags · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-68960"></a>

## FIKRetargetOpBase::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 232 · function

```
void FIKRetargetOpBase::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

Границы Ctags · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-68961"></a>

## FIKRetargetOpBase::IsEnabled

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 235 · function

```
bool FIKRetargetOpBase::IsEnabled() const
```

AST · строки 235–235

```
235 Возвращает GetSettingsConst()->bEnabled
```

<a id="sym-68962"></a>

## FIKRetargetOpBase::SetEnabled

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 238 · function

```
void FIKRetargetOpBase::SetEnabled(const bool bEnabled)
```

AST · строки 238–238

```
238 Записывает в GetSettings()->bEnabled значение bEnabled
```

<a id="sym-68963"></a>

## FIKRetargetOpBase::IsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 241 · function

```
bool FIKRetargetOpBase::IsInitialized() const
```

AST · строки 241–241

```
241 Возвращает bIsInitialized
```

<a id="sym-68964"></a>

## FIKRetargetOpBase::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 245 · function

```
FIKRetargetOpSettingsBase * FIKRetargetOpBase::GetSettings()
```

AST · строки 245–245

```
245 Вызывает checkNoEntry()
245 Возвращает nullptr
```

<a id="sym-68965"></a>

## FIKRetargetOpBase::GetSettingsConst

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 248 · function

```
const FIKRetargetOpSettingsBase * FIKRetargetOpBase::GetSettingsConst() const
```

AST · строки 248–248

```
248 Возвращает const_cast<FIKRetargetOpBase*>(this)->GetSettings()
```

<a id="sym-68966"></a>

## FIKRetargetOpBase::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 253 · prototype

```
UE_API void FIKRetargetOpBase::SetSettings(const FIKRetargetOpSettingsBase * InSettings)
```

[Разбор связанной реализации](symbols-0068.md#sym-67883)

<a id="sym-68967"></a>

## FIKRetargetOpBase::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 256 · function

```
const UScriptStruct * FIKRetargetOpBase::GetSettingsType() const
```

AST · строки 256–256

```
256 Вызывает checkNoEntry()
256 Возвращает nullptr
```

<a id="sym-68968"></a>

## FIKRetargetOpBase::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 259 · function

```
const UScriptStruct * FIKRetargetOpBase::GetType() const
```

AST · строки 259–259

```
259 Вызывает checkNoEntry()
259 Возвращает FIKRetargetOpBase::StaticStruct()
```

<a id="sym-68969"></a>

## FIKRetargetOpBase::OnPlaybackReset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 262 · function

```
void FIKRetargetOpBase::OnPlaybackReset()
```

Границы Ctags · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-68970"></a>

## FIKRetargetOpBase::AnimGraphPreUpdateMainThread

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 266 · function

```
void FIKRetargetOpBase::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

Границы Ctags · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-68971"></a>

## FIKRetargetOpBase::AnimGraphEvaluateAnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 270 · function

```
void FIKRetargetOpBase::AnimGraphEvaluateAnyThread(FPoseContext & Output)
```

Границы Ctags · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-68972"></a>

## FIKRetargetOpBase::CollectRetargetedBones

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 274 · function

```
void FIKRetargetOpBase::CollectRetargetedBones(TSet<int32> & OutRetargetedBones) const
```

Границы Ctags · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-68973"></a>

## FIKRetargetOpBase::CanHaveChildOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 277 · function

```
bool FIKRetargetOpBase::CanHaveChildOps() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 277–277

```
277 Возвращает false
```

<a id="sym-68974"></a>

## FIKRetargetOpBase::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 280 · function

```
const UScriptStruct * FIKRetargetOpBase::GetParentOpType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 280–280

```
280 Возвращает nullptr
```

<a id="sym-68975"></a>

## FIKRetargetOpBase::InitializeBeforeChildren

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 285 · function

```
void FIKRetargetOpBase::InitializeBeforeChildren(FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,FIKRigLogger & Log)
```

Границы Ctags · строки 285–289

```
289 Пустое тело функции.
```

<a id="sym-68976"></a>

## FIKRetargetOpBase::RunBeforeChildren

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 294 · function

```
void FIKRetargetOpBase::RunBeforeChildren(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Границы Ctags · строки 294–298

```
298 Пустое тело функции.
```

<a id="sym-68977"></a>

## FIKRetargetOpBase::RunAfterParent

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 303 · function

```
void FIKRetargetOpBase::RunAfterParent(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Границы Ctags · строки 303–307

```
307 Пустое тело функции.
```

<a id="sym-68978"></a>

## FIKRetargetOpBase::IsSingleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 310 · function

```
bool FIKRetargetOpBase::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 310–310

```
310 Возвращает false
```

<a id="sym-68979"></a>

## FIKRetargetOpBase::IsAbstract

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 313 · function

```
bool FIKRetargetOpBase::IsAbstract() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 313–313

```
313 Возвращает false
```

<a id="sym-68980"></a>

## FIKRetargetOpBase::GetCustomTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 317 · function

```
const UIKRigDefinition * FIKRetargetOpBase::GetCustomTargetIKRig() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 317–317

```
317 Возвращает nullptr
```

<a id="sym-68981"></a>

## FIKRetargetOpBase::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 321 · function

```
FRetargetChainMapping * FIKRetargetOpBase::GetChainMapping()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 321–321

```
321 Возвращает nullptr
```

<a id="sym-68982"></a>

## FIKRetargetOpBase::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 324 · function

```
const FRetargetChainMapping * FIKRetargetOpBase::GetChainMapping() const
```

AST · строки 324–324

```
324 Возвращает const_cast<FIKRetargetOpBase*>(this)->GetChainMapping()
```

<a id="sym-68983"></a>

## FIKRetargetOpBase::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 329 · function

```
void FIKRetargetOpBase::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

Границы Ctags · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-68984"></a>

## FIKRetargetOpBase::OnReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 334 · function

```
void FIKRetargetOpBase::OnReinitPropertyEdited(const FPropertyChangedEvent * InPropertyChangedEvent)
```

Границы Ctags · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-68985"></a>

## FIKRetargetOpBase::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 339 · function

```
void FIKRetargetOpBase::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

Границы Ctags · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-68986"></a>

## FIKRetargetOpBase::GetDefaultName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 344 · prototype

```
UE_API FName FIKRetargetOpBase::GetDefaultName() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67885)

Комментарий исходника

```
get the nice name to display in the viewport (defaults to "DisplayName" UStruct metadata)
```

<a id="sym-68987"></a>

## FIKRetargetOpBase::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 347 · prototype

```
UE_API FText FIKRetargetOpBase::GetWarningMessage() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67886)

Комментарий исходника

```
(optional) override to display a warning message in the op stack
```

<a id="sym-68988"></a>

## FIKRetargetOpBase::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 350 · function

```
void FIKRetargetOpBase::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InTargetTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

Границы Ctags · строки 350–355

```
355 Пустое тело функции.
```

<a id="sym-68989"></a>

## FIKRetargetOpBase::HasDebugDrawing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 358 · function

```
bool FIKRetargetOpBase::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 358–358

```
358 Возвращает false
```

<a id="sym-68990"></a>

## FIKRetargetOpBase::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 361 · function

```
void FIKRetargetOpBase::ResetChainSettingsToDefault(const FName & InChainName)
```

Границы Ctags · строки 361–361

```
361 Пустое тело функции.
```

<a id="sym-68991"></a>

## FIKRetargetOpBase::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 364 · function

```
bool FIKRetargetOpBase::AreChainSettingsAtDefault(const FName & InChainName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 364–364

```
364 Возвращает true
```

<a id="sym-68992"></a>

## FIKRetargetOpBase::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 368 · function

```
uint8 * FIKRetargetOpBase::GetChainSettingsMemory(const FName InChainName)
```

AST · строки 368–368

```
368 Вызывает checkNoEntry()
368 Возвращает NULL
```

<a id="sym-68993"></a>

## FIKRetargetOpBase::UpdateFromAnimSequence

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 372 · function

```
void FIKRetargetOpBase::UpdateFromAnimSequence(UAnimSequence * Sequence,float FrameTime)
```

Границы Ctags · строки 372–372

```
372 Пустое тело функции.
```

<a id="sym-68994"></a>

## FIKRetargetOpBase::GetOverrideableProperties

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 376 · prototype

```
UE_API void FIKRetargetOpBase::GetOverrideableProperties(TSharedPtr<FRetargetPropertyOverrideNode> & OutRootNode) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67891)

Комментарий исходника

```
(optional) override this to customize which properties are available to be overridden in a profile.
NOTE: the default implementation returns all overrideable properties
```

<a id="sym-68995"></a>

## FIKRetargetOpBase::PostLoadSplitOp

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 390 · function

```
bool FIKRetargetOpBase::PostLoadSplitOp(TArray<FInstancedStruct> & OutNewOps)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 390–393

```
392 Возвращает false
```

<a id="sym-68996"></a>

## FIKRetargetOpBase::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 397 · prototype

```
UE_API FName FIKRetargetOpBase::GetName() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67892)

Комментарий исходника

```
Get the name of this op (may be customized by user)
```

<a id="sym-68997"></a>

## FIKRetargetOpBase::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 401 · prototype

```
UE_API void FIKRetargetOpBase::SetName(const FName InName)
```

[Разбор связанной реализации](symbols-0068.md#sym-67893)

Комментарий исходника

```
Set the name of this op
NOTE: InName is assumed to be unique in the stack (this constraint is enforced when setting the name from the controller)
```

<a id="sym-68998"></a>

## FIKRetargetOpBase::SetParentOpName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 406 · prototype

```
UE_API void FIKRetargetOpBase::SetParentOpName(const FName InName)
```

[Разбор связанной реализации](symbols-0068.md#sym-67894)

Комментарий исходника

```
Set the name of the op this op is "parented" to. This enforces execution order.
NOTE: InName is assumed to refer to an op that exists.
NOTE: Renaming the parent op through the controller will auto-update this.
```

<a id="sym-68999"></a>

## FIKRetargetOpBase::GetParentOpName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 409 · prototype

```
UE_API FName FIKRetargetOpBase::GetParentOpName() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67895)

Комментарий исходника

```
Get the name of the op this op is parented to (None for root level ops)
```

<a id="sym-69000"></a>

## FIKRetargetOpBase::CopySettingsRaw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 414 · prototype

```
UE_API void FIKRetargetOpBase::CopySettingsRaw(const FIKRetargetOpSettingsBase * InSettings,const TArray<FName> & InPropertiesToIgnore)
```

[Разбор связанной реализации](symbols-0068.md#sym-67896)

Комментарий исходника

```
wholesale copy all settings from the input settings into this op.
NOTE: InSettings is assumed to be castable to the type returned by GetSettingsType()
NOTE: be careful calling this on an initialized op as it may invalidate it's runtime state (use SetSettings instead)
```

