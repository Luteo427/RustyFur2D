# Записи 1817001–1818000

[По модулям](README.md) · [Предыдущий том](symbols-1817.md) · [Следующий том](symbols-1819.md)

<a id="sym-1817001"></a>

## FbxNode::Pivots::GetPivotState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2262 · function

```
FbxNode::EPivotState FbxNode::Pivots::GetPivotState(int id) const
```

AST · строки 2262–2266

```
2264 Вызывает FBX_ASSERT(id == 0 || id == 1)
2265 Возвращает mPivotState[id]
```

<a id="sym-1817002"></a>

## FbxNode::Pivots::SetPivotState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2268 · function

```
void FbxNode::Pivots::SetPivotState(int id,FbxNode::EPivotState pVal)
```

AST · строки 2268–2275

```
2270 Вызывает FBX_ASSERT(id == 0 || id == 1)
2271 Если (pVal == FbxNode::ePivotReference)
2271   Завершает вызов без значения
2272 Записывает в mPivotState[id] значение pVal
2273 Если (mPivot[id])
2274   Вызывает mPivot[id]->SetPivotState(pVal)
```

<a id="sym-1817003"></a>

## FbxNode::Pivots::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2280 · function

```
void FbxNode::Pivots::Reset()
```

AST · строки 2280–2289

```
2282 Вызывает smDefaultPivot.Reset()
2283 Цикл — for (int i = 0; i < 2; i++)
2285   Записывает в mIsDefault[i] значение true
2286   Записывает в mPivotState[i] значение FbxNode::ePivotReference
2287   Если (mPivot[i])
2287     Вызывает mPivot[i]->Reset()
```

<a id="sym-1817004"></a>

## FbxNode::LinkToCharacter::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2301 · function

```
bool FbxNode::LinkToCharacter::operator ==(LinkToCharacter & pLinkToCharacter)
```

AST · строки 2301–2311

```
2303 Если (mCharacter == pLinkToCharacter.mCharacter && mType == pLinkToCharacter.mType && mIndex == pLinkToCharacter.mIndex && mSubIndex == pLinkToCharacter.mSubIndex)
2308   Возвращает true
2310 Иначе
2310   Возвращает false
```

<a id="sym-1817005"></a>

## FbxNode::AddChildName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2319 · prototype

```
void FbxNode::AddChildName(const char * pChildName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817006"></a>

## FbxNode::GetChildName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2320 · prototype

```
char * FbxNode::GetChildName(FbxUInt pIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817007"></a>

## FbxNode::GetChildNameCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2321 · prototype

```
FbxUInt FbxNode::GetChildNameCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817008"></a>

## FbxNode::GetTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2323 · prototype

```
FbxTransform & FbxNode::GetTransform()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817009"></a>

## FbxNode::GetTranslationLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2324 · prototype

```
FbxLimits & FbxNode::GetTranslationLimits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817010"></a>

## FbxNode::GetRotationLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2325 · prototype

```
FbxLimits & FbxNode::GetRotationLimits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817011"></a>

## FbxNode::GetScalingLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2326 · prototype

```
FbxLimits & FbxNode::GetScalingLimits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817012"></a>

## FbxNode::GetPivots

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2327 · prototype

```
Pivots & FbxNode::GetPivots()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817013"></a>

## FbxNode::UpdatePivotsAndLimitsFromProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2329 · prototype

```
void FbxNode::UpdatePivotsAndLimitsFromProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817014"></a>

## FbxNode::UpdatePropertiesFromPivotsAndLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2330 · prototype

```
void FbxNode::UpdatePropertiesFromPivotsAndLimits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817015"></a>

## FbxNode::SetRotationActiveProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2332 · prototype

```
void FbxNode::SetRotationActiveProperty(bool pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817016"></a>

## FbxNode::PivotSetToMBTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2333 · prototype

```
void FbxNode::PivotSetToMBTransform(EPivotSet pPivotSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817017"></a>

## FbxNode::AddCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2335 · prototype

```
int FbxNode::AddCharacterLink(FbxCharacter * pCharacter,int pCharacterLinkType,int pNodeId,int pNodeSubId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817018"></a>

## FbxNode::RemoveCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2336 · prototype

```
int FbxNode::RemoveCharacterLink(FbxCharacter * pCharacter,int pCharacterLinkType,int pNodeId,int pNodeSubId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817019"></a>

## FbxNode::DeepCloneWithNodeAttributes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2339 · prototype

```
FbxNode * FbxNode::DeepCloneWithNodeAttributes()
```

Комментарий исходника

```
Duplicate this node as well as all its node attributes and the Target and UpTarget objects.
```

<a id="sym-1817020"></a>

## FbxNode::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2341 · prototype

```
FbxObject & FbxNode::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817021"></a>

## FbxNode::GetTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2342 · prototype

```
const char * FbxNode::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817022"></a>

## FbxNode::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2343 · prototype

```
FbxStringList FbxNode::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817023"></a>

## FbxNode::PropertyNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2344 · prototype

```
bool FbxNode::PropertyNotify(EPropertyNotifyType pType,FbxProperty & pProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817024"></a>

## FbxNode::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2357 · prototype

```
void FbxNode::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817025"></a>

## FbxNode::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2358 · prototype

```
void FbxNode::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817026"></a>

## FbxNode::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2359 · prototype

```
void FbxNode::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817027"></a>

## FbxNode::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2361 · prototype

```
void FbxNode::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817028"></a>

## FbxNode::GetAnimationIntervalRecursive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2362 · prototype

```
bool FbxNode::GetAnimationIntervalRecursive(FbxTimeSpan & pTimeInterval,FbxAnimLayer * pAnimLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817029"></a>

## FbxNode::ResetLimitsRecursive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2367 · prototype

```
void FbxNode::ResetLimitsRecursive(FbxNode * pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817030"></a>

## FbxNode::ConvertPivotAnimationRecurseLoop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2369 · prototype

```
void FbxNode::ConvertPivotAnimationRecurseLoop(FbxAnimStack * pAnimStack,const EPivotSet pConversionTarget,const double pFrameRate,const bool pKeyReduce,GeomInstSet & pGeomInstSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817031"></a>

## FbxNode::ConvertPivotAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2370 · prototype

```
void FbxNode::ConvertPivotAnimation(FbxAnimStack * pAnimStack,const EPivotSet pConversionTarget,const double pFrameRate,const bool pKeyReduce,GeomInstSet & pGeomInstSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817032"></a>

## FbxNode::ConvertPivotAnimation_SetupMatrixConverter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2371 · prototype

```
bool FbxNode::ConvertPivotAnimation_SetupMatrixConverter(FbxAnimCurveFilterMatrixConverter & pConverter,const EPivotSet & pSrcSet,const EPivotSet & pDstSet,const double pFrameRate,const bool pKeyReduce,GeomInstSet & pGeomInstSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817033"></a>

## FbxNode::ConvertPivotAnimation_ApplyGeometryPivot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2372 · prototype

```
void FbxNode::ConvertPivotAnimation_ApplyGeometryPivot(const EPivotSet & pSrcSet,const EPivotSet & pDstSet,GeomInstSet & pGeomInstSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817034"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2385 · function

```
EFbxType FbxTypeOf(const EFbxRotationOrder &)
```

AST · строки 2385–2385

```
2385 Возвращает eFbxEnum
```

<a id="sym-1817035"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2386 · function

```
EFbxType FbxTypeOf(const FbxTransform::EInheritType &)
```

AST · строки 2386–2386

```
2386 Возвращает eFbxEnum
```

<a id="sym-1817036"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnode.h, строка 2387 · function

```
EFbxType FbxTypeOf(const EFbxQuatInterpMode &)
```

AST · строки 2387–2387

```
2387 Возвращает eFbxEnum
```

<a id="sym-1817037"></a>

## FbxNodeAttribute::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnodeattribute.h, строка 31 · prototype

```
FbxNodeAttribute::FBXSDK_OBJECT_DECLARE(FbxNodeAttribute,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817038"></a>

## FbxNodeAttribute::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnodeattribute.h, строка 99 · prototype

```
FbxNodeAttribute::EType FbxNodeAttribute::GetAttributeType() const
```

Комментарий исходника

```
Return the type of node attribute.
This class is pure virtual.
```

<a id="sym-1817039"></a>

## FbxNodeAttribute::GetNodeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnodeattribute.h, строка 104 · prototype

```
int FbxNodeAttribute::GetNodeCount() const
```

Комментарий исходника

```
Return the node count using this attribute.
\return  The count of nodes with this attribute set.
```

<a id="sym-1817040"></a>

## FbxNodeAttribute::GetNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnodeattribute.h, строка 110 · prototype

```
FbxNode * FbxNodeAttribute::GetNode(int pIndex=0) const
```

Комментарий исходника

```
Return the node this attribute is set to.
\param pIndex	The index of the node to retrieve
\return			Pointer to the node, or \c NULL if the current attribute is not set to a node.
```

<a id="sym-1817041"></a>

## FbxNodeAttribute::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnodeattribute.h, строка 117 · prototype

```
void FbxNodeAttribute::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817042"></a>

## FbxNull::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnull.h, строка 27 · prototype

```
FbxNull::FBXSDK_OBJECT_DECLARE(FbxNull,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817043"></a>

## FbxNull::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnull.h, строка 31 · prototype

```
FbxNodeAttribute::EType FbxNull::GetAttributeType() const
```

Комментарий исходника

```
! Returns the EType::eNull node attribute type.
```

<a id="sym-1817044"></a>

## FbxNull::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnull.h, строка 34 · prototype

```
void FbxNull::Reset()
```

Комментарий исходника

```
! Resets the default values.
```

<a id="sym-1817045"></a>

## FbxNull::GetSizeDefaultValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnull.h, строка 54 · prototype

```
double FbxNull::GetSizeDefaultValue() const
```

Комментарий исходника

```
Returns the default size value.
\return             The default size of this object (100).
```

<a id="sym-1817046"></a>

## FbxNull::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnull.h, строка 104 · prototype

```
FbxObject & FbxNull::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817047"></a>

## FbxNull::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnull.h, строка 107 · prototype

```
void FbxNull::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817048"></a>

## FbxNull::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnull.h, строка 108 · prototype

```
void FbxNull::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817049"></a>

## FbxNull::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnull.h, строка 111 · prototype

```
FbxStringList FbxNull::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817050"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnull.h, строка 115 · function

```
EFbxType FbxTypeOf(const FbxNull::ELook &)
```

AST · строки 115–115

```
115 Возвращает eFbxEnum
```

<a id="sym-1817051"></a>

## FbxNurbs::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 33 · prototype

```
FbxNurbs::FBXSDK_OBJECT_DECLARE(FbxNurbs,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817052"></a>

## FbxNurbs::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 37 · prototype

```
FbxNodeAttribute::EType FbxNurbs::GetAttributeType() const
```

Комментарий исходника

```
! Returns the FbxNodeAttribute::EType::eNurbs node attribute type.
```

<a id="sym-1817053"></a>

## FbxNurbs::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 40 · prototype

```
void FbxNurbs::Reset()
```

Комментарий исходника

```
! Resets the NURBS surface its default values.
```

<a id="sym-1817054"></a>

## FbxNurbs::SetSurfaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 50 · prototype

```
void FbxNurbs::SetSurfaceMode(FbxGeometry::ESurfaceMode pMode)
```

Комментарий исходника

```
Sets the surface mode.
\param pMode        Surface mode identifier (see class FbxGeometry)
```

<a id="sym-1817055"></a>

## FbxNurbs::GetSurfaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 55 · function

```
ESurfaceMode FbxNurbs::GetSurfaceMode() const
```

AST · строки 55–55

```
55 Возвращает mSurfaceMode
```

<a id="sym-1817056"></a>

## FbxNurbs::InitControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 74 · prototype

```
void FbxNurbs::InitControlPoints(int pUCount,EType pUType,int pVCount,EType pVType)
```

Комментарий исходника

```
Allocates memory space for an array of control points as well as knot
and multiplicity vectors.
\param pUCount      Number of U-dimension control points.
\param pUType       U-dimension NURBS type.
\param pVCount      Number of V-dimension control points.
\param pVType       V-dimension NURBS type.
\remarks            Always call this function after FbxNurbs::SetOrder().
```

<a id="sym-1817057"></a>

## FbxNurbs::GetUCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 79 · function

```
int FbxNurbs::GetUCount() const
```

AST · строки 79–79

```
79 Возвращает mUCount
```

<a id="sym-1817058"></a>

## FbxNurbs::GetVCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 84 · function

```
int FbxNurbs::GetVCount() const
```

AST · строки 84–84

```
84 Возвращает mVCount
```

<a id="sym-1817059"></a>

## FbxNurbs::GetNurbsUType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 89 · function

```
EType FbxNurbs::GetNurbsUType() const
```

AST · строки 89–89

```
89 Возвращает mUType
```

<a id="sym-1817060"></a>

## FbxNurbs::GetNurbsVType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 94 · function

```
EType FbxNurbs::GetNurbsVType() const
```

AST · строки 94–94

```
94 Возвращает mVType
```

<a id="sym-1817061"></a>

## FbxNurbs::GetUKnotCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 99 · prototype

```
int FbxNurbs::GetUKnotCount() const
```

Комментарий исходника

```
Returns the number of elements in the U-dimension knot vector. See FbxNurbsCurve for more information.
\return             The number of elements in the U-dimension knot vector.
```

<a id="sym-1817062"></a>

## FbxNurbs::GetUKnotVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 104 · prototype

```
double * FbxNurbs::GetUKnotVector() const
```

Комментарий исходника

```
Returns the U-dimension knot vector.
\return             Pointer to the U-dimension knot vector.
```

<a id="sym-1817063"></a>

## FbxNurbs::GetVKnotCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 109 · prototype

```
int FbxNurbs::GetVKnotCount() const
```

Комментарий исходника

```
Returns the number of elements in the V-dimension knot vector. See FbxNurbsCurve for more information.
\return             The number of elements in the V-dimension knot vector.
```

<a id="sym-1817064"></a>

## FbxNurbs::GetVKnotVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 114 · prototype

```
double * FbxNurbs::GetVKnotVector() const
```

Комментарий исходника

```
Returns the V-dimension knot vector.
\return             Pointer to the V-dimension knot vector.
```

<a id="sym-1817065"></a>

## FbxNurbs::GetUMultiplicityVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 121 · prototype

```
int * FbxNurbs::GetUMultiplicityVector() const
```

Комментарий исходника

```
Returns multiplicity of U-dimension control points.
\return             Pointer to the array of multiplicity values.
\remarks            The length of this vector is equal to the U count.
                    Its elements are set to 1 by default.
```

<a id="sym-1817066"></a>

## FbxNurbs::GetVMultiplicityVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 128 · prototype

```
int * FbxNurbs::GetVMultiplicityVector() const
```

Комментарий исходника

```
Returns multiplicity of V-dimension control points.
\return             Pointer to the array of multiplicity values.
\remarks            The length of this vector is equal to the V count.
                    Its elements are set to 1 by default.
```

<a id="sym-1817067"></a>

## FbxNurbs::SetOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 134 · prototype

```
void FbxNurbs::SetOrder(FbxUInt pUOrder,FbxUInt pVOrder)
```

Комментарий исходника

```
Sets the order of the NURBS surface.
\param pUOrder      NURBS order in U dimension.
\param pVOrder      NURBS order in V dimension.
```

<a id="sym-1817068"></a>

## FbxNurbs::GetUOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 139 · function

```
int FbxNurbs::GetUOrder() const
```

AST · строки 139–139

```
139 Возвращает mUOrder
```

<a id="sym-1817069"></a>

## FbxNurbs::GetVOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 144 · function

```
int FbxNurbs::GetVOrder() const
```

AST · строки 144–144

```
144 Возвращает mVOrder
```

<a id="sym-1817070"></a>

## FbxNurbs::SetStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 151 · prototype

```
void FbxNurbs::SetStep(int pUStep,int pVStep)
```

Комментарий исходника

```
Sets the NURBS step.
The step value is the number of divisions between adjacent control points.
\param pUStep       Steps in U dimension.
\param pVStep       Steps in V dimension.
```

<a id="sym-1817071"></a>

## FbxNurbs::GetUStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 156 · function

```
int FbxNurbs::GetUStep() const
```

AST · строки 156–156

```
156 Возвращает mUStep
```

<a id="sym-1817072"></a>

## FbxNurbs::GetVStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 161 · function

```
int FbxNurbs::GetVStep() const
```

AST · строки 161–161

```
161 Возвращает mVStep
```

<a id="sym-1817073"></a>

## FbxNurbs::GetUSpanCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 168 · prototype

```
int FbxNurbs::GetUSpanCount() const
```

Комментарий исходника

```
Calculates the number of surface spans in the U dimension.
See FbxNurbsCurve::GetSpanCount() for more information.
\return             The number of spans in the U dimension if the surface has been initialized.
                    If the spans have not been initialized, returns -1.
```

<a id="sym-1817074"></a>

## FbxNurbs::GetVSpanCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 175 · prototype

```
int FbxNurbs::GetVSpanCount() const
```

Комментарий исходника

```
Calculates the number of surface spans in the V dimension.
See FbxNurbsCurve::GetSpanCount() for more information.
\return             The number of spans in the V dimension if the surface has been initialized.
                    If the spans have not been initialized, returns -1.
```

<a id="sym-1817075"></a>

## FbxNurbs::SetApplyFlipUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 187 · prototype

```
void FbxNurbs::SetApplyFlipUV(bool pFlag)
```

Комментарий исходника

```
Sets the flag that induces UV flipping at export.
\param pFlag        If \c true, UV flipping occurs.
```

<a id="sym-1817076"></a>

## FbxNurbs::GetApplyFlipUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 192 · prototype

```
bool FbxNurbs::GetApplyFlipUV() const
```

Комментарий исходника

```
Returns the flag that induces UV flipping at export.
\return             The current state of the UV flip flag.
```

<a id="sym-1817077"></a>

## FbxNurbs::SetApplyFlipLinks

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 197 · prototype

```
void FbxNurbs::SetApplyFlipLinks(bool pFlag)
```

Комментарий исходника

```
Sets the flag that induces link flipping at export.
\param pFlag        If \c true, the links control points indices are flipped.
```

<a id="sym-1817078"></a>

## FbxNurbs::GetApplyFlipLinks

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 202 · prototype

```
bool FbxNurbs::GetApplyFlipLinks() const
```

Комментарий исходника

```
Returns the flag that induces link flipping at export.
\return             The current state of the link flip flag.
```

<a id="sym-1817079"></a>

## FbxNurbs::GetApplyFlip

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 207 · function

```
bool FbxNurbs::GetApplyFlip() const
```

AST · строки 207–207

```
207 Возвращает GetApplyFlipUV() || GetApplyFlipLinks()
```

<a id="sym-1817080"></a>

## FbxNurbs::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 228 · prototype

```
FbxObject & FbxNurbs::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817081"></a>

## FbxNurbs::SetControlPointAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 229 · function

```
void FbxNurbs::SetControlPointAt(const FbxVector4 & pCtrlPoint,int pIndex)
```

Передаёт управление ParentClass::SetControlPointAt с аргументами pCtrlPoint, pIndex. Сам вызов записан как отдельная инструкция.

AST · строки 229–229

```
229 Вызывает ParentClass::SetControlPointAt(pCtrlPoint, pIndex)
```

<a id="sym-1817082"></a>

## FbxNurbs::InitControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 230 · function

```
void FbxNurbs::InitControlPoints(int pCount)
```

Передаёт управление ParentClass::InitControlPoints с аргументами pCount. Сам вызов записан как отдельная инструкция.

AST · строки 230–230

```
230 Вызывает ParentClass::InitControlPoints(pCount)
```

<a id="sym-1817083"></a>

## FbxNurbs::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 233 · prototype

```
void FbxNurbs::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817084"></a>

## FbxNurbs::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbs.h, строка 234 · prototype

```
void FbxNurbs::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817085"></a>

## FbxNurbsCurve::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 62 · prototype

```
FbxNurbsCurve::FBXSDK_OBJECT_DECLARE(FbxNurbsCurve,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817086"></a>

## FbxNurbsCurve::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 66 · prototype

```
FbxNodeAttribute::EType FbxNurbsCurve::GetAttributeType() const
```

Комментарий исходника

```
! Returns the EType::eNurbsCurve node attribute type.
```

<a id="sym-1817087"></a>

## FbxNurbsCurve::InitControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 96 · prototype

```
void FbxNurbsCurve::InitControlPoints(int pCount,EType pVType)
```

Комментарий исходника

```
Allocates memory space for the control points array as well as for the knot 
vector.
\param pCount           Number of control points.
\param pVType           NURBS type.
\remarks                This function should always be called after FbxNurbsCurve::SetOrder().
```

<a id="sym-1817088"></a>

## FbxNurbsCurve::GetKnotVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 101 · function

```
double * FbxNurbsCurve::GetKnotVector() const
```

AST · строки 101–101

```
101 Возвращает mKnotVector
```

<a id="sym-1817089"></a>

## FbxNurbsCurve::GetKnotCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 106 · prototype

```
int FbxNurbsCurve::GetKnotCount() const
```

Комментарий исходника

```
Returns the number of elements in the knot vector.
\return                 The number of knots.
```

<a id="sym-1817090"></a>

## FbxNurbsCurve::SetOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 112 · function

```
void FbxNurbsCurve::SetOrder(int pOrder)
```

Выполняет присваивание mOrder из pOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в mOrder значение pOrder
```

<a id="sym-1817091"></a>

## FbxNurbsCurve::GetOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 117 · function

```
int FbxNurbsCurve::GetOrder() const
```

AST · строки 117–117

```
117 Возвращает mOrder
```

<a id="sym-1817092"></a>

## FbxNurbsCurve::SetStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 123 · function

```
void FbxNurbsCurve::SetStep(int pStep)
```

Выполняет присваивание mStep из pStep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в mStep значение pStep
```

<a id="sym-1817093"></a>

## FbxNurbsCurve::GetStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 129 · function

```
int FbxNurbsCurve::GetStep() const
```

AST · строки 129–129

```
129 Возвращает mStep
```

<a id="sym-1817094"></a>

## FbxNurbsCurve::SetDimension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 136 · function

```
void FbxNurbsCurve::SetDimension(EDimension pDimension)
```

Выполняет присваивание mDimension из pDimension. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в mDimension значение pDimension
```

<a id="sym-1817095"></a>

## FbxNurbsCurve::GetDimension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 141 · function

```
EDimension FbxNurbsCurve::GetDimension() const
```

AST · строки 141–141

```
141 Возвращает mDimension
```

<a id="sym-1817096"></a>

## FbxNurbsCurve::IsRational

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 146 · prototype

```
bool FbxNurbsCurve::IsRational()
```

Комментарий исходника

```
Determines if the curve is rational or not.
\return                 \c True if the curve is rational, return \c false if not.
```

<a id="sym-1817097"></a>

## FbxNurbsCurve::GetSpanCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 160 · prototype

```
int FbxNurbsCurve::GetSpanCount() const
```

Комментарий исходника

```
Calculates the number of curve spans with the following:
Where
S = Number of spans
N = Number of CVs
M = Order of the curve

S = N - M + 1;

In this calculation N includes the duplicate CVs for closed and periodic curves. 

\return                 The number of curve spans if the curve has been initialized, returns -1 if the curve has not been initialized.
```

<a id="sym-1817098"></a>

## FbxNurbsCurve::GetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 165 · function

```
EType FbxNurbsCurve::GetType() const
```

AST · строки 165–165

```
165 Возвращает mNurbsType
```

<a id="sym-1817099"></a>

## FbxNurbsCurve::IsPolyline

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 172 · function

```
bool FbxNurbsCurve::IsPolyline() const
```

AST · строки 172–172

```
172 Возвращает ( GetOrder() == 2 )
```

<a id="sym-1817100"></a>

## FbxNurbsCurve::IsBezier

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 178 · prototype

```
bool FbxNurbsCurve::IsBezier() const
```

Комментарий исходника

```
This function determines if this NURBS curve is a Bezier curve.
Bezier curves are a special case of NURBS curve. 
\return                 \c True if curve is a Bezier curve. If it is not a Bezier curve return \c false.
```

<a id="sym-1817101"></a>

## FbxNurbsCurve::TessellateCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 185 · prototype

```
int FbxNurbsCurve::TessellateCurve(FbxArray<FbxVector4> & pPointArray,int pStep=16)
```

Комментарий исходника

```
Evaluate the point on the curve. Save the result as a point array. Meanwhile, return the length of the point array.
\param pPointArray           Save the evaluate result as a point array.
\param pStep                 The evaluation frequency between two neighbor knots. Its default value is 16, which is same as Maya.
\return The length of the point array.
```

<a id="sym-1817102"></a>

## FbxNurbsCurve::TessellateCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 191 · prototype

```
FbxLine * FbxNurbsCurve::TessellateCurve(int pStep=16)
```

Комментарий исходника

```
Evaluate the point on the curve. Per the evaluation result, create a FbxLine and return the pointer to the line.
\param pStep                 The evaluation frequency between two neighbor knots. Its default value is 16, which is same as Maya.
\return A line to hold the tessellate points.
```

<a id="sym-1817103"></a>

## FbxNurbsCurve::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 197 · prototype

```
FbxObject & FbxNurbsCurve::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817104"></a>

## FbxNurbsCurve::FullMultiplicity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 199 · prototype

```
bool FbxNurbsCurve::FullMultiplicity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817105"></a>

## FbxNurbsCurve::SetControlPointAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 213 · function

```
void FbxNurbsCurve::SetControlPointAt(const FbxVector4 & pCtrlPoint,int pIndex)
```

Передаёт управление ParentClass::SetControlPointAt с аргументами pCtrlPoint, pIndex. Сам вызов записан как отдельная инструкция.

AST · строки 213–213

```
213 Вызывает ParentClass::SetControlPointAt(pCtrlPoint, pIndex)
```

<a id="sym-1817106"></a>

## FbxNurbsCurve::InitControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 214 · function

```
void FbxNurbsCurve::InitControlPoints(int pCount)
```

Передаёт управление ParentClass::InitControlPoints с аргументами pCount. Сам вызов записан как отдельная инструкция.

AST · строки 214–214

```
214 Вызывает ParentClass::InitControlPoints(pCount)
```

<a id="sym-1817107"></a>

## FbxNurbsCurve::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 217 · prototype

```
void FbxNurbsCurve::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817108"></a>

## FbxNurbsCurve::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 218 · prototype

```
void FbxNurbsCurve::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817109"></a>

## FbxNurbsCurve::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbscurve.h, строка 220 · prototype

```
void FbxNurbsCurve::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817110"></a>

## FbxNurbsSurface::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 35 · prototype

```
FbxNurbsSurface::FBXSDK_OBJECT_DECLARE(FbxNurbsSurface,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817111"></a>

## FbxNurbsSurface::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 39 · prototype

```
FbxNodeAttribute::EType FbxNurbsSurface::GetAttributeType() const
```

Комментарий исходника

```
! Returns the FbxNodeAttribute::EType::eNurbsSurface node attribute type.
```

<a id="sym-1817112"></a>

## FbxNurbsSurface::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 42 · prototype

```
void FbxNurbsSurface::Reset()
```

Комментарий исходника

```
! Resets the NURBS surface its default values.
```

<a id="sym-1817113"></a>

## FbxNurbsSurface::SetSurfaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 52 · prototype

```
void FbxNurbsSurface::SetSurfaceMode(FbxGeometry::ESurfaceMode pMode)
```

Комментарий исходника

```
Sets the surface mode.
\param pMode            Surface mode identifier (see class FbxGeometry).
```

<a id="sym-1817114"></a>

## FbxNurbsSurface::GetSurfaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 57 · function

```
ESurfaceMode FbxNurbsSurface::GetSurfaceMode() const
```

AST · строки 57–57

```
57 Возвращает mSurfaceMode
```

<a id="sym-1817115"></a>

## FbxNurbsSurface::InitControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 79 · prototype

```
void FbxNurbsSurface::InitControlPoints(int pUCount,EType pUType,int pVCount,EType pVType)
```

Комментарий исходника

```
Allocates memory space for an array of control points as well as knot
and multiplicity vectors.
\param pUCount      Number of U-dimension control points.
\param pUType       U-dimension NURBS type.
\param pVCount      Number of V-dimension control points.
\param pVType       V-dimension NURBS type.
\remarks            Always call this function after FbxNurbsSurface::SetOrder().
```

<a id="sym-1817116"></a>

## FbxNurbsSurface::GetUCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 84 · function

```
int FbxNurbsSurface::GetUCount() const
```

AST · строки 84–84

```
84 Возвращает mUCount
```

<a id="sym-1817117"></a>

## FbxNurbsSurface::GetVCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 89 · function

```
int FbxNurbsSurface::GetVCount() const
```

AST · строки 89–89

```
89 Возвращает mVCount
```

<a id="sym-1817118"></a>

## FbxNurbsSurface::GetNurbsUType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 94 · function

```
EType FbxNurbsSurface::GetNurbsUType() const
```

AST · строки 94–94

```
94 Возвращает mUType
```

<a id="sym-1817119"></a>

## FbxNurbsSurface::GetNurbsVType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 99 · function

```
EType FbxNurbsSurface::GetNurbsVType() const
```

AST · строки 99–99

```
99 Возвращает mVType
```

<a id="sym-1817120"></a>

## FbxNurbsSurface::GetUKnotCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 104 · prototype

```
int FbxNurbsSurface::GetUKnotCount() const
```

Комментарий исходника

```
Returns the number of elements in the U-dimension knot vector. See FbxNurbsCurve for more information.
\return             The number of elements in the U-dimension knot vector.
```

<a id="sym-1817121"></a>

## FbxNurbsSurface::GetUKnotVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 109 · prototype

```
double * FbxNurbsSurface::GetUKnotVector() const
```

Комментарий исходника

```
Returns the U-dimension knot vector.
\return             Pointer to the U-dimension knot vector.
```

<a id="sym-1817122"></a>

## FbxNurbsSurface::GetVKnotCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 114 · prototype

```
int FbxNurbsSurface::GetVKnotCount() const
```

Комментарий исходника

```
Returns the number of elements in the V-dimension knot vector. See FbxNurbsCurve for more information.
\return             The number of elements in the V-dimension knot vector.
```

<a id="sym-1817123"></a>

## FbxNurbsSurface::GetVKnotVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 119 · prototype

```
double * FbxNurbsSurface::GetVKnotVector() const
```

Комментарий исходника

```
Returns the V-dimension knot vector.
\return             Pointer to the V-dimension knot vector.
```

<a id="sym-1817124"></a>

## FbxNurbsSurface::SetOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 125 · prototype

```
void FbxNurbsSurface::SetOrder(FbxUInt pUOrder,FbxUInt pVOrder)
```

Комментарий исходника

```
Sets the order of the NURBS surface.
\param pUOrder      NURBS order in U dimension.
\param pVOrder      NURBS order in V dimension.
```

<a id="sym-1817125"></a>

## FbxNurbsSurface::GetUOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 130 · function

```
int FbxNurbsSurface::GetUOrder() const
```

AST · строки 130–130

```
130 Возвращает mUOrder
```

<a id="sym-1817126"></a>

## FbxNurbsSurface::GetVOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 135 · function

```
int FbxNurbsSurface::GetVOrder() const
```

AST · строки 135–135

```
135 Возвращает mVOrder
```

<a id="sym-1817127"></a>

## FbxNurbsSurface::SetStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 142 · prototype

```
void FbxNurbsSurface::SetStep(int pUStep,int pVStep)
```

Комментарий исходника

```
Sets the NURBS step.
The step value is the number of divisions between adjacent control points.
\param pUStep       Steps in U dimension.
\param pVStep       Steps in V dimension.
```

<a id="sym-1817128"></a>

## FbxNurbsSurface::GetUStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 147 · function

```
int FbxNurbsSurface::GetUStep() const
```

AST · строки 147–147

```
147 Возвращает mUStep
```

<a id="sym-1817129"></a>

## FbxNurbsSurface::GetVStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 152 · function

```
int FbxNurbsSurface::GetVStep() const
```

AST · строки 152–152

```
152 Возвращает mVStep
```

<a id="sym-1817130"></a>

## FbxNurbsSurface::GetUSpanCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 159 · prototype

```
int FbxNurbsSurface::GetUSpanCount() const
```

Комментарий исходника

```
Calculates the number of surface spans in the U dimension.
See FbxNurbsCurve::GetSpanCount() for more information.
\return             The number of spans in the U dimension if the surface has been initialized.
                    If the spans have not been initialized, returns -1.
```

<a id="sym-1817131"></a>

## FbxNurbsSurface::GetVSpanCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 166 · prototype

```
int FbxNurbsSurface::GetVSpanCount() const
```

Комментарий исходника

```
Calculates the number of surface spans in the V dimension.
See FbxNurbsCurve::GetSpanCount() for more information.
\return             The number of spans in the V dimension if the surface has been initialized.
                    If the spans have not been initialized, returns -1.
```

<a id="sym-1817132"></a>

## FbxNurbsSurface::SetApplyFlipUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 178 · prototype

```
void FbxNurbsSurface::SetApplyFlipUV(bool pFlag)
```

Комментарий исходника

```
Sets the flag that induces UV flipping at export.
\param pFlag        If \c true, UV flipping occurs.
```

<a id="sym-1817133"></a>

## FbxNurbsSurface::GetApplyFlipUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 183 · prototype

```
bool FbxNurbsSurface::GetApplyFlipUV() const
```

Комментарий исходника

```
Returns the flag that induces UV flipping at export.
\return             The current state of the UV flip flag.
```

<a id="sym-1817134"></a>

## FbxNurbsSurface::SetApplyFlipLinks

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 188 · prototype

```
void FbxNurbsSurface::SetApplyFlipLinks(bool pFlag)
```

Комментарий исходника

```
Sets the flag that induces link flipping at export.
\param pFlag        If \c true, the links control points indices are flipped.
```

<a id="sym-1817135"></a>

## FbxNurbsSurface::GetApplyFlipLinks

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 193 · prototype

```
bool FbxNurbsSurface::GetApplyFlipLinks() const
```

Комментарий исходника

```
Returns the flag that induces link flipping at export.
\return             The current state of the link flip flag.
```

<a id="sym-1817136"></a>

## FbxNurbsSurface::GetApplyFlip

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 198 · function

```
bool FbxNurbsSurface::GetApplyFlip() const
```

AST · строки 198–198

```
198 Возвращает GetApplyFlipUV() || GetApplyFlipLinks()
```

<a id="sym-1817137"></a>

## FbxNurbsSurface::AddCurveOnSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 204 · prototype

```
void FbxNurbsSurface::AddCurveOnSurface(FbxNode * pCurve)
```

Комментарий исходника

```
Adds a curve to the NURBS surface.
Adds a 2D, parametric space curve to this surface
\param pCurve       The curve to be added to the surface.
```

<a id="sym-1817138"></a>

## FbxNurbsSurface::GetCurveOnSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 210 · prototype

```
FbxNode * FbxNurbsSurface::GetCurveOnSurface(int pIndex)
```

Комментарий исходника

```
Retrieves a curve from this surface
\param pIndex        Index of the curve to retrieve (Valid range is 0 to GetCurveOnSurfaceCount() - 1).
\return              The curve at the specified index, or returns NULL if pIndex is out of range.
```

<a id="sym-1817139"></a>

## FbxNurbsSurface::GetCurveOnSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 216 · prototype

```
const FbxNode * FbxNurbsSurface::GetCurveOnSurface(int pIndex) const
```

Комментарий исходника

```
Retrieves a curve from this surface
\param pIndex        Index of the curve to retrieve (Valid range is 0 to GetCurveOnSurfaceCount() - 1).
\return              The curve at the specified index, or returns NULL if pIndex is out of range.
```

<a id="sym-1817140"></a>

## FbxNurbsSurface::GetCurveOnSurfaceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 221 · prototype

```
int FbxNurbsSurface::GetCurveOnSurfaceCount() const
```

Комментарий исходника

```
Returns the number of curves on this surface.
\return              The number of curves on this surface.
```

<a id="sym-1817141"></a>

## FbxNurbsSurface::RemoveCurveOnSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 227 · prototype

```
bool FbxNurbsSurface::RemoveCurveOnSurface(FbxNode * pCurve)
```

Комментарий исходника

```
Removes a curve from this surface.
\param pCurve        The curve to be removed.
\return              \c True if the curve is removed successfully, if unsuccessful, returns \c false.
```

<a id="sym-1817142"></a>

## FbxNurbsSurface::IsRational

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 234 · prototype

```
bool FbxNurbsSurface::IsRational() const
```

Комментарий исходника

```
Checks if the surface has all rational control points.
\return             \c True if rational, \c false otherwise
```

<a id="sym-1817143"></a>

## FbxNurbsSurface::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 251 · prototype

```
FbxObject & FbxNurbsSurface::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817144"></a>

## FbxNurbsSurface::InitControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 252 · function

```
void FbxNurbsSurface::InitControlPoints(int pCount)
```

Передаёт управление ParentClass::InitControlPoints с аргументами pCount. Сам вызов записан как отдельная инструкция.

AST · строки 252–252

```
252 Вызывает ParentClass::InitControlPoints(pCount)
```

<a id="sym-1817145"></a>

## FbxNurbsSurface::SetFlipNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 254 · prototype

```
void FbxNurbsSurface::SetFlipNormals(bool pFlipNormals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817146"></a>

## FbxNurbsSurface::GetFlipNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 255 · prototype

```
bool FbxNurbsSurface::GetFlipNormals() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817147"></a>

## FbxNurbsSurface::IsValidKnots

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 256 · prototype

```
bool FbxNurbsSurface::IsValidKnots() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817148"></a>

## FbxNurbsSurface::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 259 · prototype

```
void FbxNurbsSurface::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817149"></a>

## FbxNurbsSurface::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxnurbssurface.h, строка 260 · prototype

```
void FbxNurbsSurface::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817150"></a>

## FbxOpticalReference::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxopticalreference.h, строка 28 · prototype

```
FbxOpticalReference::FBXSDK_OBJECT_DECLARE(FbxOpticalReference,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817151"></a>

## FbxOpticalReference::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxopticalreference.h, строка 32 · prototype

```
FbxNodeAttribute::EType FbxOpticalReference::GetAttributeType() const
```

Комментарий исходника

```
! Return the type of node attribute which is FbxNodeAttribute::EType::eOpticalReference.
```

<a id="sym-1817152"></a>

## FbxOpticalReference::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxopticalreference.h, строка 39 · prototype

```
FbxStringList FbxOpticalReference::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817153"></a>

## FbxPatch::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 28 · prototype

```
FbxPatch::FBXSDK_OBJECT_DECLARE(FbxPatch,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817154"></a>

## FbxPatch::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 32 · prototype

```
FbxNodeAttribute::EType FbxPatch::GetAttributeType() const
```

Комментарий исходника

```
! Returns the FbxNodeAttribute::EType::ePatch node attribute type.
```

<a id="sym-1817155"></a>

## FbxPatch::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 35 · prototype

```
void FbxPatch::Reset()
```

Комментарий исходника

```
! Resets the patch to its default values.
```

<a id="sym-1817156"></a>

## FbxPatch::SetSurfaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 45 · prototype

```
void FbxPatch::SetSurfaceMode(FbxGeometry::ESurfaceMode pMode)
```

Комментарий исходника

```
Sets the surface mode.
\param pMode Surface mode identifier (see Class FbxGeometry).
```

<a id="sym-1817157"></a>

## FbxPatch::GetSurfaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 50 · function

```
FbxGeometry::ESurfaceMode FbxPatch::GetSurfaceMode() const
```

AST · строки 50–50

```
50 Возвращает mSurfaceMode
```

<a id="sym-1817158"></a>

## FbxPatch::InitControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 74 · prototype

```
void FbxPatch::InitControlPoints(int pUCount,EType pUType,int pVCount,EType pVType)
```

Комментарий исходника

```
Allocates memory space for the control points array.
\param pUCount      Number of U-dimension control points.
\param pUType       U-dimension patch type. 
\param pVCount      Number of V-dimension control points.
\param pVType       V-dimension patch type.
```

<a id="sym-1817159"></a>

## FbxPatch::GetUCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 79 · function

```
int FbxPatch::GetUCount() const
```

AST · строки 79–79

```
79 Возвращает mUCount
```

<a id="sym-1817160"></a>

## FbxPatch::GetVCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 84 · function

```
int FbxPatch::GetVCount() const
```

AST · строки 84–84

```
84 Возвращает mVCount
```

<a id="sym-1817161"></a>

## FbxPatch::GetPatchUType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 89 · function

```
EType FbxPatch::GetPatchUType() const
```

AST · строки 89–89

```
89 Возвращает mUType
```

<a id="sym-1817162"></a>

## FbxPatch::GetPatchVType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 94 · function

```
EType FbxPatch::GetPatchVType() const
```

AST · строки 94–94

```
94 Возвращает mVType
```

<a id="sym-1817163"></a>

## FbxPatch::SetStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 101 · prototype

```
void FbxPatch::SetStep(int pUStep,int pVStep)
```

Комментарий исходника

```
Sets the patch step.
The step is the number of divisions between adjacent control points.
\param pUStep       Steps in U-dimension.
\param pVStep       Steps in V-dimension.
```

<a id="sym-1817164"></a>

## FbxPatch::GetUStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 106 · function

```
int FbxPatch::GetUStep() const
```

AST · строки 106–106

```
106 Возвращает mUStep
```

<a id="sym-1817165"></a>

## FbxPatch::GetVStep

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 111 · function

```
int FbxPatch::GetVStep() const
```

AST · строки 111–111

```
111 Возвращает mVStep
```

<a id="sym-1817166"></a>

## FbxPatch::SetClosed

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 117 · prototype

```
void FbxPatch::SetClosed(bool pU,bool pV)
```

Комментарий исходника

```
Sets closed flags.
\param pU           Set to \c true if the patch is closed in U dimension.
\param pV           Set to \c true if the patch is closed in V dimension.
```

<a id="sym-1817167"></a>

## FbxPatch::GetUClosed

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 122 · function

```
bool FbxPatch::GetUClosed() const
```

AST · строки 122–122

```
122 Возвращает mUClosed
```

<a id="sym-1817168"></a>

## FbxPatch::GetVClosed

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 127 · function

```
bool FbxPatch::GetVClosed() const
```

AST · строки 127–127

```
127 Возвращает mVClosed
```

<a id="sym-1817169"></a>

## FbxPatch::SetUCapped

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 135 · prototype

```
void FbxPatch::SetUCapped(bool pUBottom,bool pUTop)
```

Комментарий исходника

```
Sets U-capped flags.
\param pUBottom     Set to \c true if the patch is capped at the bottom in the U-dimension.
\param pUTop \c     Set to \c true if the patch is capped on the top in the U-dimension.
\remarks            Capping options are saved but not loaded by Motionbuilder because they
                    are computed from the patch topography.
```

<a id="sym-1817170"></a>

## FbxPatch::GetUCappedBottom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 140 · function

```
bool FbxPatch::GetUCappedBottom() const
```

AST · строки 140–140

```
140 Возвращает mUCappedBottom
```

<a id="sym-1817171"></a>

## FbxPatch::GetUCappedTop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 145 · function

```
bool FbxPatch::GetUCappedTop() const
```

AST · строки 145–145

```
145 Возвращает mUCappedTop
```

<a id="sym-1817172"></a>

## FbxPatch::SetVCapped

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 153 · prototype

```
void FbxPatch::SetVCapped(bool pVBottom,bool pVTop)
```

Комментарий исходника

```
Sets V-capped flags.
\param pVBottom     Sets to \c true if the patch is capped at the bottom in the V-dimension.
\param pVTop        Sets to \c true if the patch is capped on the top in the V-dimension.
\remarks            Capping options are saved but not loaded by Motionbuilder because they
                    are computed from the patch topography.
```

<a id="sym-1817173"></a>

## FbxPatch::GetVCappedBottom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 158 · function

```
bool FbxPatch::GetVCappedBottom() const
```

AST · строки 158–158

```
158 Возвращает mVCappedBottom
```

<a id="sym-1817174"></a>

## FbxPatch::GetVCappedTop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 163 · function

```
bool FbxPatch::GetVCappedTop() const
```

AST · строки 163–163

```
163 Возвращает mVCappedTop
```

<a id="sym-1817175"></a>

## FbxPatch::ContentWriteTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 176 · prototype

```
bool FbxPatch::ContentWriteTo(FbxStream & pStream) const
```

Комментарий исходника

```
Writes the content of the patch to the given stream.
\param pStream  The destination stream.
\return         \c True if the content is successfully processed by the receiving stream.
                If it is not successful, returns \c false.
```

<a id="sym-1817176"></a>

## FbxPatch::ContentReadFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 183 · prototype

```
bool FbxPatch::ContentReadFrom(const FbxStream & pStream)
```

Комментарий исходника

```
Reads the content of the patch from the given stream.
\param pStream  The source stream.
\return         \c True if the patch completes with the data received from the stream successfully. 
                If it is not successful, returns \c false.
```

<a id="sym-1817177"></a>

## FbxPatch::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 190 · prototype

```
FbxObject & FbxPatch::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817178"></a>

## FbxPatch::InitControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 191 · function

```
void FbxPatch::InitControlPoints(int pCount)
```

Передаёт управление ParentClass::InitControlPoints с аргументами pCount. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает ParentClass::InitControlPoints(pCount)
```

<a id="sym-1817179"></a>

## FbxPatch::SetControlPointAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 192 · function

```
void FbxPatch::SetControlPointAt(const FbxVector4 & pCtrlPoint,int pIndex)
```

Передаёт управление ParentClass::SetControlPointAt с аргументами pCtrlPoint, pIndex. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает ParentClass::SetControlPointAt(pCtrlPoint, pIndex)
```

<a id="sym-1817180"></a>

## FbxPatch::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 195 · prototype

```
void FbxPatch::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817181"></a>

## FbxPatch::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxpatch.h, строка 196 · prototype

```
void FbxPatch::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817182"></a>

## FbxProceduralGeometry::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxproceduralgeometry.h, строка 29 · prototype

```
FbxProceduralGeometry::FBXSDK_OBJECT_DECLARE(FbxProceduralGeometry,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817183"></a>

## FbxShape::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 44 · prototype

```
FbxShape::FBXSDK_OBJECT_DECLARE(FbxShape,FbxGeometryBase)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817184"></a>

## FbxShape::SetLegacyStyle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 51 · prototype

```
void FbxShape::SetLegacyStyle(bool pState)
```

Комментарий исходника

```
Sets the shape style.
\param pState \c true if this shape is in Legacy style, \c false otherwise.
\see For more details on shape style see FbxShape.
```

<a id="sym-1817185"></a>

## FbxShape::IsLegacyStyle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 58 · prototype

```
bool FbxShape::IsLegacyStyle() const
```

Комментарий исходника

```
Get the shape style.
\return \c true if this shape is in Legacy style, \c false otherwise.
\remark When in Legacy style, only position and normals would be considered.
\see For more details on shape style see FbxShape.
```

<a id="sym-1817186"></a>

## FbxShape::SetAbsoluteMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 66 · prototype

```
void FbxShape::SetAbsoluteMode(bool pAbsolute)
```

Комментарий исходника

```
Set whether the values are saved as absolute values or as relative values. Default is relative values.
\param pAbsolute true will save the shape as absolute values, false will save the shape values as relative to the 
base geometry of the FbxBlendShape (FbxShape::GetBaseGeometry).
\remark In legacy style we always use relative values and this value is ignored.
\see For more details on shape style see FbxShape.
```

<a id="sym-1817187"></a>

## FbxShape::IsAbsoluteMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 74 · prototype

```
bool FbxShape::IsAbsoluteMode() const
```

Комментарий исходника

```
Get whether the blend shape values are saved as absolute values or as relative values.
\return \c true shape control points and attributes will be saved using their absolute values, 
\c false shape control points and attribute will be saved in relative values to the base geometry of the FbxBlendShape 
\remark In legacy style we always use relative values.
(FbxShape::GetBaseGeometry).
```

<a id="sym-1817188"></a>

## FbxShape::SetBlendShapeChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 80 · prototype

```
bool FbxShape::SetBlendShapeChannel(FbxBlendShapeChannel * pBlendShapeChannel)
```

Комментарий исходника

```
Set the blend shape channel that contains this target shape.
\param pBlendShapeChannel      Pointer to the blend shape channel to set.
\return                        \c true on success, \c false otherwise.
```

<a id="sym-1817189"></a>

## FbxShape::GetBlendShapeChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 85 · prototype

```
FbxBlendShapeChannel * FbxShape::GetBlendShapeChannel() const
```

Комментарий исходника

```
Get the blend shape channel that contains this target shape.
\return                        a pointer to the blend shape channel if set or NULL.
```

<a id="sym-1817190"></a>

## FbxShape::GetBaseGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 96 · prototype

```
FbxGeometry * FbxShape::GetBaseGeometry()
```

Комментарий исходника

```
Get the base geometry of this target shape.
\return                        a pointer to the base geometry if set or NULL.
\remarks Since target shape can only connected to its base geometry through
         blend shape channel and blend shape deformer.
         So only when this target shape is connected to a blend shape channel,
         and the blend shape channel is connected to a blend shape deformer,
         and the blend shape deformer is used on a base geometry, then to get 
         base geometry will success.
```

<a id="sym-1817191"></a>

## FbxShape::GetControlPointIndicesCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 102 · prototype

```
int FbxShape::GetControlPointIndicesCount() const
```

Комментарий исходника

```
Get the length of the arrays of control point indices and weights.
\return     Length of the arrays of control point indices and weights.
            Returns 0 if no control point indices have been added or the arrays have been reset.
```

<a id="sym-1817192"></a>

## FbxShape::GetControlPointIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 108 · prototype

```
int * FbxShape::GetControlPointIndices() const
```

Комментарий исходника

```
Get the array of control point indices.
\return     Pointer to the array of control point indices.
            \c NULL if no control point indices have been added or the array has been reset.
```

<a id="sym-1817193"></a>

## FbxShape::SetControlPointIndicesCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 114 · prototype

```
void FbxShape::SetControlPointIndicesCount(int pCount)
```

Комментарий исходника

```
Set the array size for the control point indices
\param pCount The new count.
```

<a id="sym-1817194"></a>

## FbxShape::AddControlPointIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 119 · prototype

```
void FbxShape::AddControlPointIndex(int pIndex)
```

Комментарий исходника

```
Add a control point index to the control point indices array
\param pIndex The control point index to add.
```

<a id="sym-1817195"></a>

## FbxShape::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 126 · prototype

```
void FbxShape::Reset()
```

Комментарий исходника

```
Restore the shape to its initial state.
Calling this function will clear the following:
\li Pointer to blend shape channel.
\li Control point indices.
```

<a id="sym-1817196"></a>

## FbxShape::Compact

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 141 · prototype

```
void FbxShape::Compact()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817197"></a>

## FbxShape::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 142 · prototype

```
FbxObject & FbxShape::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817198"></a>

## FbxShape::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 143 · prototype

```
FbxObject * FbxShape::Clone(FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817199"></a>

## FbxShape::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 146 · prototype

```
void FbxShape::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817200"></a>

## FbxShape::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 147 · prototype

```
FbxNodeAttribute::EType FbxShape::GetAttributeType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817201"></a>

## FbxShape::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxshape.h, строка 148 · prototype

```
FbxStringList FbxShape::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817202"></a>

## FbxSkeleton::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 36 · prototype

```
FbxSkeleton::FBXSDK_OBJECT_DECLARE(FbxSkeleton,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817203"></a>

## FbxSkeleton::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 40 · prototype

```
FbxNodeAttribute::EType FbxSkeleton::GetAttributeType() const
```

Комментарий исходника

```
! Return the type of node attribute (i.e: FbxNodeAttribute::EType::eSkeleton).
```

<a id="sym-1817204"></a>

## FbxSkeleton::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 43 · prototype

```
void FbxSkeleton::Reset()
```

Комментарий исходника

```
! Reset the skeleton to default values and type to \c eRoot.
```

<a id="sym-1817205"></a>

## FbxSkeleton::SetSkeletonType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 66 · prototype

```
void FbxSkeleton::SetSkeletonType(EType pSkeletonType)
```

Комментарий исходника

```
Set the skeleton type.
\param pSkeletonType Skeleton type identifier.
```

<a id="sym-1817206"></a>

## FbxSkeleton::GetSkeletonType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 71 · prototype

```
EType FbxSkeleton::GetSkeletonType() const
```

Комментарий исходника

```
Get the skeleton type.
\return Skeleton type identifier.
```

<a id="sym-1817207"></a>

## FbxSkeleton::GetSkeletonTypeIsSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 78 · prototype

```
bool FbxSkeleton::GetSkeletonTypeIsSet() const
```

Комментарий исходника

```
Get a flag to know if the skeleton type was set.
\return \c true if a call to SetSkeletonType() has been made.
\remarks When the attribute is not set, the application can choose to ignore the attribute or use the default value.
\remarks The flag is set back to \c false when Reset() is called.
```

<a id="sym-1817208"></a>

## FbxSkeleton::GetSkeletonTypeDefaultValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 83 · prototype

```
EType FbxSkeleton::GetSkeletonTypeDefaultValue() const
```

Комментарий исходника

```
Get the default value for the skeleton type.
\return \c eRoot
```

<a id="sym-1817209"></a>

## FbxSkeleton::GetLimbLengthDefaultValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 88 · prototype

```
double FbxSkeleton::GetLimbLengthDefaultValue() const
```

Комментарий исходника

```
Get the default value for the limb length.
\return 1.0
```

<a id="sym-1817210"></a>

## FbxSkeleton::GetLimbNodeSizeDefaultValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 93 · prototype

```
double FbxSkeleton::GetLimbNodeSizeDefaultValue() const
```

Комментарий исходника

```
Get the default value for the limb node size.
\return 100.0
```

<a id="sym-1817211"></a>

## FbxSkeleton::SetLimbNodeColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 100 · prototype

```
bool FbxSkeleton::SetLimbNodeColor(const FbxColor & pColor)
```

Комментарий исходника

```
Set limb or limb node color.
\param pColor RGB values for the limb color.
\return \c true if skeleton type is \c eLimb or \c eLimbNode, \c false otherwise.
\remarks Limb or limb node color is only set if skeleton type is \c eLimb or \c eLimbNode.
```

<a id="sym-1817212"></a>

## FbxSkeleton::GetLimbNodeColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 106 · prototype

```
FbxColor FbxSkeleton::GetLimbNodeColor() const
```

Комментарий исходника

```
Get limb or limb node color.
\return Currently set limb color.
\remarks Limb or limb node color is only valid if skeleton type is \c eLimb or \c eLimbNode.
```

<a id="sym-1817213"></a>

## FbxSkeleton::GetLimbNodeColorIsSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 113 · prototype

```
bool FbxSkeleton::GetLimbNodeColorIsSet() const
```

Комментарий исходника

```
Get a flag to know if the limb node color was set.
\return \c true if a call to SetLimbNodeColor() has been made.
\remarks When the attribute is not set, the application can choose to ignore the attribute or use the default value.
\remarks The flag is set back to \c false when Reset() is called.
```

<a id="sym-1817214"></a>

## FbxSkeleton::GetLimbNodeColorDefaultValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 118 · prototype

```
FbxColor FbxSkeleton::GetLimbNodeColorDefaultValue() const
```

Комментарий исходника

```
Get the default value for the limb node color.
\return R=0.8, G=0.8, B=0.8
```

<a id="sym-1817215"></a>

## FbxSkeleton::IsSkeletonRoot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 125 · prototype

```
bool FbxSkeleton::IsSkeletonRoot() const
```

Комментарий исходника

```
To see if this skeleton is Root.
\return \c true if this is root of the skeleton, \c false otherwise.
\remarks if a skeleton node do not have a parent or its parent is not a skeleton node itself, then this 
skeleton is root in the hierarchy.
```

<a id="sym-1817216"></a>

## FbxSkeleton::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 178 · prototype

```
FbxObject & FbxSkeleton::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817217"></a>

## FbxSkeleton::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 181 · prototype

```
void FbxSkeleton::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817218"></a>

## FbxSkeleton::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 182 · prototype

```
void FbxSkeleton::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817219"></a>

## FbxSkeleton::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 184 · prototype

```
void FbxSkeleton::Reset(bool pResetProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817220"></a>

## FbxSkeleton::GetTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 186 · prototype

```
const char * FbxSkeleton::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817221"></a>

## FbxSkeleton::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskeleton.h, строка 187 · prototype

```
FbxStringList FbxSkeleton::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817222"></a>

## FbxSkin::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 39 · prototype

```
FbxSkin::FBXSDK_OBJECT_DECLARE(FbxSkin,FbxDeformer)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817223"></a>

## FbxSkin::SetDeformAccuracy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 47 · prototype

```
void FbxSkin::SetDeformAccuracy(double pDeformAccuracy)
```

Комментарий исходника

```
Set deformation accuracy.
\remarks Use the Accuracy option to set the accuracy of skin deformations. 
100% is full accuracy and 1% is a rough estimation of the envelope deformation. 
\param pDeformAccuracy         value for deformation accuracy.
```

<a id="sym-1817224"></a>

## FbxSkin::GetDeformAccuracy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 52 · prototype

```
double FbxSkin::GetDeformAccuracy() const
```

Комментарий исходника

```
Get deformation accuracy.
\return                        deformation accuracy value.
```

<a id="sym-1817225"></a>

## FbxSkin::SetGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 58 · prototype

```
bool FbxSkin::SetGeometry(FbxGeometry * pGeometry)
```

Комментарий исходника

```
Set the geometry affected by this skin deformer.
\param pGeometry               Pointer to the geometry object to set.
\return                        \c true on success, \c false otherwise.
```

<a id="sym-1817226"></a>

## FbxSkin::GetGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 63 · prototype

```
FbxGeometry * FbxSkin::GetGeometry()
```

Комментарий исходника

```
Get the geometry affected by this skin deformer.
\return                        a pointer to the geometry if set or NULL.
```

<a id="sym-1817227"></a>

## FbxSkin::AddCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 69 · prototype

```
bool FbxSkin::AddCluster(FbxCluster * pCluster)
```

Комментарий исходника

```
Add a cluster.
\param pCluster                Pointer to the cluster object to add.
\return                        \c true on success, \c false otherwise.
```

<a id="sym-1817228"></a>

## FbxSkin::RemoveCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 75 · prototype

```
FbxCluster * FbxSkin::RemoveCluster(FbxCluster * pCluster)
```

Комментарий исходника

```
Remove cluster at given index.
\param pCluster                Pointer to the cluster to remove from this skin deformer.
\return                        Pointer to cluster or \c NULL if pCluster is not owned by this skin deformer.
```

<a id="sym-1817229"></a>

## FbxSkin::GetClusterCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 80 · prototype

```
int FbxSkin::GetClusterCount() const
```

Комментарий исходника

```
Get the number of clusters.
\return                        Number of clusters that have been added to this object.
```

<a id="sym-1817230"></a>

## FbxSkin::GetCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 86 · prototype

```
FbxCluster * FbxSkin::GetCluster(int pIndex)
```

Комментарий исходника

```
Get cluster at given index.
\param pIndex                  Index of cluster.
\return                        Pointer to cluster or \c NULL if index is out of range.
```

<a id="sym-1817231"></a>

## FbxSkin::GetCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 92 · prototype

```
const FbxCluster * FbxSkin::GetCluster(int pIndex) const
```

Комментарий исходника

```
Get cluster at given index.
\param pIndex                  Index of cluster.
\return                        Pointer to cluster or \c NULL if index is out of range.
```

<a id="sym-1817232"></a>

## FbxSkin::GetDeformerType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 97 · function

```
EDeformerType FbxSkin::GetDeformerType() const
```

AST · строки 97–97

```
97 Возвращает eSkin
```

<a id="sym-1817233"></a>

## FbxSkin::SetSkinningType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 117 · prototype

```
void FbxSkin::SetSkinningType(EType pType)
```

Комментарий исходника

```
Set the skinning type.
\param pType     The skinning type.
```

<a id="sym-1817234"></a>

## FbxSkin::GetSkinningType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 122 · prototype

```
EType FbxSkin::GetSkinningType() const
```

Комментарий исходника

```
Get the skinning type.
\return     The skinning type.
```

<a id="sym-1817235"></a>

## FbxSkin::AddControlPointIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 140 · prototype

```
void FbxSkin::AddControlPointIndex(int pIndex,double pBlendWeight=0)
```

Комментарий исходника

```
Add an element in both arrays of control point indices and blendWeights.
\param pIndex          The index of the control point.
\param pBlendWeight    The blend weight for this control point. The value should between 0 and 1. 
                       Any value that is less than 0 will be set to 0, any value that is greater than 1 will be set to 1.
                       0 means completely linear skinning, 1 means completely dual quaternion skinning,
                       a value between 0 and 1 means the weighted blending of the above two skinning methods.
```

<a id="sym-1817236"></a>

## FbxSkin::GetControlPointIndicesCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 146 · prototype

```
int FbxSkin::GetControlPointIndicesCount() const
```

Комментарий исходника

```
Get the length of the arrays of control point indices and blend weights.
\return     Length of the arrays of control point indices and blend weights.
            Returns 0 if no control point indices have been added or the arrays have been reset.
```

<a id="sym-1817237"></a>

## FbxSkin::GetControlPointIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 152 · prototype

```
int * FbxSkin::GetControlPointIndices() const
```

Комментарий исходника

```
Get the array of control point indices.
\return     Pointer to the array of control point indices.
            \c NULL if no control point indices have been added or the array has been reset.
```

<a id="sym-1817238"></a>

## FbxSkin::GetControlPointBlendWeights

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 158 · prototype

```
double * FbxSkin::GetControlPointBlendWeights() const
```

Комментарий исходника

```
Get the array of control point blend weights.
\return     Pointer to the array of control point blend weights.
            \c NULL if no control point indices have been added or the array has been reset.
```

<a id="sym-1817239"></a>

## FbxSkin::SetControlPointIWCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 164 · prototype

```
void FbxSkin::SetControlPointIWCount(int pCount)
```

Комментарий исходника

```
Set the array size for the three arrays: the array of control point indices, the array of weights
and the array of blend weights.
\param pCount The new count.
```

<a id="sym-1817240"></a>

## FbxSkin::Compact

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 172 · prototype

```
void FbxSkin::Compact()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817241"></a>

## FbxSkin::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 173 · prototype

```
FbxObject & FbxSkin::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817242"></a>

## FbxSkin::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 174 · prototype

```
FbxObject * FbxSkin::Clone(FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817243"></a>

## FbxSkin::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 177 · prototype

```
void FbxSkin::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817244"></a>

## FbxSkin::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxskin.h, строка 178 · prototype

```
FbxStringList FbxSkin::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817245"></a>

## FbxSubDeformer::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdeformer.h, строка 57 · prototype

```
FbxSubDeformer::FBXSDK_OBJECT_DECLARE(FbxSubDeformer,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817246"></a>

## FbxSubDeformer::SetMultiLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdeformer.h, строка 63 · prototype

```
void FbxSubDeformer::SetMultiLayer(bool pMultiLayer)
```

Комментарий исходника

```
Set multi layer state flag.
\param pMultiLayer               If \c true, multi-layering is enabled.
```

<a id="sym-1817247"></a>

## FbxSubDeformer::GetMultiLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdeformer.h, строка 68 · prototype

```
bool FbxSubDeformer::GetMultiLayer() const
```

Комментарий исходника

```
Get multilayer state.
\return                         The state of the multi-layer flag.
```

<a id="sym-1817248"></a>

## FbxSubDeformer::GetSubDeformerType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdeformer.h, строка 83 · function

```
EType FbxSubDeformer::GetSubDeformerType() const
```

AST · строки 83–83

```
83 Возвращает eUnknown
```

<a id="sym-1817249"></a>

## FbxSubDeformer::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdeformer.h, строка 90 · prototype

```
void FbxSubDeformer::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817250"></a>

## FbxSubDeformer::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdeformer.h, строка 91 · function

```
FbxStringList FbxSubDeformer::GetTypeFlags() const
```

Возвращает результат FbxStringList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает FbxStringList()
```

<a id="sym-1817251"></a>

## FbxSubDiv::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 32 · prototype

```
FbxSubDiv::FBXSDK_OBJECT_DECLARE(FbxSubDiv,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817252"></a>

## FbxSubDiv::InitSubdivLevel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 64 · prototype

```
void FbxSubDiv::InitSubdivLevel(int pLevelCount,EScheme pScheme=eCatmullClark,ETesselationPattern pPattern=ePower2)
```

Комментарий исходника

```
InitSubdivLevel Initialize the subdiv
\param pLevelCount  number of levels
\param pScheme      subdivision scheme
\param pPattern     Tessellation pattern
```

<a id="sym-1817253"></a>

## FbxSubDiv::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 68 · prototype

```
FbxNodeAttribute::EType FbxSubDiv::GetAttributeType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817254"></a>

## FbxSubDiv::GetBaseMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 78 · prototype

```
FbxMesh * FbxSubDiv::GetBaseMesh() const
```

Комментарий исходника

```
Get the base mesh
```

<a id="sym-1817255"></a>

## FbxSubDiv::GetFinestMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 81 · prototype

```
FbxMesh * FbxSubDiv::GetFinestMesh() const
```

Комментарий исходника

```
Get the mesh from finest level
```

<a id="sym-1817256"></a>

## FbxSubDiv::SetFinestMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 84 · prototype

```
bool FbxSubDiv::SetFinestMesh(FbxMesh * pMesh)
```

Комментарий исходника

```
Set the finest mesh
```

<a id="sym-1817257"></a>

## FbxSubDiv::SetBaseMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 87 · prototype

```
bool FbxSubDiv::SetBaseMesh(FbxMesh * pMesh)
```

Комментарий исходника

```
Set the finest mesh
```

<a id="sym-1817258"></a>

## FbxSubDiv::GetMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 90 · prototype

```
FbxMesh * FbxSubDiv::GetMesh(int pLevel) const
```

Комментарий исходника

```
Get the mesh from specific level
```

<a id="sym-1817259"></a>

## FbxSubDiv::SetSubdivLevelMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 97 · prototype

```
void FbxSubDiv::SetSubdivLevelMesh(int pLevel,FbxMesh * pMesh)
```

Комментарий исходника

```
SetSubdivLevelMesh Set certain subdivision mesh
\param pLevel   working level
\param pMesh    new level mesh. pLevel = 0 means base mesh, 
pLevel = MaxLevel -1 means finest mesh
```

<a id="sym-1817260"></a>

## FbxSubDiv::GetLevelCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 99 · prototype

```
int FbxSubDiv::GetLevelCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817261"></a>

## FbxSubDiv::SetLevelCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 100 · prototype

```
void FbxSubDiv::SetLevelCount(int pLevelCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817262"></a>

## FbxSubDiv::GetCurrentLevel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 102 · prototype

```
int FbxSubDiv::GetCurrentLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817263"></a>

## FbxSubDiv::SetCurrentLevel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 103 · prototype

```
void FbxSubDiv::SetCurrentLevel(int pCurrentLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817264"></a>

## FbxSubDiv::GetCurrentMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 105 · prototype

```
FbxMesh * FbxSubDiv::GetCurrentMesh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817265"></a>

## FbxSubDiv::GetSubdivScheme

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 107 · prototype

```
FbxSubDiv::EScheme FbxSubDiv::GetSubdivScheme() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817266"></a>

## FbxSubDiv::GetTessPattern

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 109 · prototype

```
FbxSubDiv::ETesselationPattern FbxSubDiv::GetTessPattern() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817267"></a>

## FbxSubDiv::SetSubdivScheme

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 111 · prototype

```
void FbxSubDiv::SetSubdivScheme(FbxSubDiv::EScheme pScheme)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817268"></a>

## FbxSubDiv::SetTessPattern

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 113 · prototype

```
void FbxSubDiv::SetTessPattern(FbxSubDiv::ETesselationPattern pPattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817269"></a>

## FbxSubDiv::GetDisplaySmoothness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 115 · prototype

```
FbxSubDiv::EDisplaySmoothness FbxSubDiv::GetDisplaySmoothness() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817270"></a>

## FbxSubDiv::SetDisplaySmoothness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 117 · prototype

```
void FbxSubDiv::SetDisplaySmoothness(FbxSubDiv::EDisplaySmoothness pSmoothness)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817271"></a>

## FbxSubDiv::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxsubdiv.h, строка 120 · prototype

```
void FbxSubDiv::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817272"></a>

## FbxBoundary::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 32 · prototype

```
FbxBoundary::FBXSDK_OBJECT_DECLARE(FbxBoundary,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817273"></a>

## FbxBoundary::AddCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 48 · prototype

```
void FbxBoundary::AddCurve(FbxNurbsCurve * pCurve)
```

Комментарий исходника

```
Adds an edge to this boundary.
\param pCurve       The curve to be appended to the end of this boundary
```

<a id="sym-1817274"></a>

## FbxBoundary::GetCurveCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 53 · prototype

```
int FbxBoundary::GetCurveCount() const
```

Комментарий исходника

```
Returns the number of edges within this boundary.
\return             The number of edges within this boundary
```

<a id="sym-1817275"></a>

## FbxBoundary::GetCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 61 · prototype

```
FbxNurbsCurve * FbxBoundary::GetCurve(int pIndex)
```

Комментарий исходника

```
Returns the edge at the specified index.
\param pIndex       The specified index, no bound checking is done.
\return             The edge at the specified index if
                    pIndex is in the range [0, GetEdgeCount() ),
                    otherwise the return value is undefined.
```

<a id="sym-1817276"></a>

## FbxBoundary::GetCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 69 · prototype

```
const FbxNurbsCurve * FbxBoundary::GetCurve(int pIndex) const
```

Комментарий исходника

```
Returns the edge at the specified index.
\param pIndex       The specified index, no bound checking is done.
\return             The edge at the specified index if
                    pIndex is in the range [0, GetEdgeCount() ),
                    otherwise, the return value is undefined.
```

<a id="sym-1817277"></a>

## FbxBoundary::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 73 · prototype

```
FbxNodeAttribute::EType FbxBoundary::GetAttributeType() const
```

Комментарий исходника

```
! Returns the type of node attribute.
```

<a id="sym-1817278"></a>

## FbxBoundary::IsPointInControlHull

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 79 · prototype

```
bool FbxBoundary::IsPointInControlHull(const FbxVector4 & pPoint)
```

Комментарий исходника

```
Detects if the point is in the boundary's control hull.
\param pPoint       The point to be detected.
\return             \c True if the point is in the boundary's control hull, returns \c false if it is not in the control hull.
```

<a id="sym-1817279"></a>

## FbxBoundary::ComputePointInBoundary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 84 · prototype

```
FbxVector4 FbxBoundary::ComputePointInBoundary()
```

Комментарий исходника

```
Computes the origin point in the boundary
\return             The origin point.
```

<a id="sym-1817280"></a>

## FbxBoundary::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 90 · prototype

```
FbxObject & FbxBoundary::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817281"></a>

## FbxBoundary::ClearCurves

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 92 · prototype

```
void FbxBoundary::ClearCurves()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817282"></a>

## FbxBoundary::CopyCurves

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 93 · prototype

```
void FbxBoundary::CopyCurves(FbxBoundary const & pOther)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817283"></a>

## FbxBoundary::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 94 · prototype

```
bool FbxBoundary::IsValid(bool mustClosed=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817284"></a>

## FbxBoundary::IsCounterClockwise

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 95 · prototype

```
bool FbxBoundary::IsCounterClockwise()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817285"></a>

## FbxBoundary::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 98 · prototype

```
void FbxBoundary::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817286"></a>

## FbxBoundary::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 100 · prototype

```
void FbxBoundary::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817287"></a>

## FbxBoundary::LineSegmentIntersect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 101 · prototype

```
bool FbxBoundary::LineSegmentIntersect(const FbxVector4 & pStart1,const FbxVector4 & pEnd1,const FbxVector4 & pStart2,const FbxVector4 & pEnd2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817288"></a>

## FbxTrimNurbsSurface::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 111 · prototype

```
FbxTrimNurbsSurface::FBXSDK_OBJECT_DECLARE(FbxTrimNurbsSurface,FbxGeometry)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817289"></a>

## FbxTrimNurbsSurface::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 114 · prototype

```
FbxNodeAttribute::EType FbxTrimNurbsSurface::GetAttributeType() const
```

Комментарий исходника

```
! Returns the type of node attribute.
```

<a id="sym-1817290"></a>

## FbxTrimNurbsSurface::GetTrimRegionCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 121 · prototype

```
int FbxTrimNurbsSurface::GetTrimRegionCount() const
```

Комментарий исходника

```
Returns the number of regions on this trimmed NURBS surface.
Note: There is always at least one region.
\return             The number of regions
```

<a id="sym-1817291"></a>

## FbxTrimNurbsSurface::BeginTrimRegion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 126 · prototype

```
void FbxTrimNurbsSurface::BeginTrimRegion()
```

Комментарий исходника

```
Calls this function before adding boundaries to a new trim region.
The number of regions is incremented on this call.
```

<a id="sym-1817292"></a>

## FbxTrimNurbsSurface::EndTrimRegion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 132 · prototype

```
void FbxTrimNurbsSurface::EndTrimRegion()
```

Комментарий исходника

```
Calls this function after the last boundary for a given region is added.
If no boundaries are added between the calls to BeginTrimRegion
and EndTrimRegion, the last region is removed.
```

<a id="sym-1817293"></a>

## FbxTrimNurbsSurface::AddBoundary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 143 · prototype

```
bool FbxTrimNurbsSurface::AddBoundary(FbxBoundary * pBoundary)
```

Комментарий исходника

```
Appends a trimming boundary to the set of trimming boundaries.
The first boundary specified for a given trim region should be
the outer boundary. All other boundaries are inner boundaries.
This must be called after a call to BeginTrimRegion(). Boundaries
cannot be shared among regions. Duplicate the boundary if necessary.
\param pBoundary        The boundary to add.
\return                 \c True if the boundary is added successfully.
                        If the boundary is not added successfully, returns \c false.
```

<a id="sym-1817294"></a>

## FbxTrimNurbsSurface::GetBoundary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 152 · prototype

```
FbxBoundary * FbxTrimNurbsSurface::GetBoundary(int pIndex,int pRegionIndex=0)
```

Комментарий исходника

```
Returns the boundary at a given index for the specified region
\param pIndex           The index of the boundary to retrieve, no bound checking is done.
\param pRegionIndex     The index of the region which is bordered by the boundary.
\return                 The trimming boundary at index pIndex,
                        if pIndex is in the range [0, GetBoundaryCount() ),
                        otherwise the result is undefined.
```

<a id="sym-1817295"></a>

## FbxTrimNurbsSurface::GetBoundary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 161 · prototype

```
const FbxBoundary * FbxTrimNurbsSurface::GetBoundary(int pIndex,int pRegionIndex=0) const
```

Комментарий исходника

```
Returns the boundary at a given index for the specified region
\param pIndex           The index of the boundary to retrieve, no bound checking is done.
\param pRegionIndex     The index of the region which is bordered by the boundary.
\return                 The trimming boundary at index pIndex,
                        if pIndex is in the range [0, GetBoundaryCount() ),
                        otherwise the result is undefined.
```

<a id="sym-1817296"></a>

## FbxTrimNurbsSurface::GetBoundaryCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 167 · prototype

```
int FbxTrimNurbsSurface::GetBoundaryCount(int pRegionIndex=0) const
```

Комментарий исходника

```
Returns the number of boundaries for a given region.
\param pRegionIndex     The index of the region. 
\return                 The number of trim boundaries for the given region.
```

<a id="sym-1817297"></a>

## FbxTrimNurbsSurface::SetNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 172 · prototype

```
void FbxTrimNurbsSurface::SetNurbsSurface(const FbxNurbsSurface * pNurbs)
```

Комментарий исходника

```
Sets the NURBS surface that is trimmed by the trimming boundaries.
\param pNurbs           The NURBS surface to be trimmed.
```

<a id="sym-1817298"></a>

## FbxTrimNurbsSurface::GetNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 177 · prototype

```
FbxNurbsSurface * FbxTrimNurbsSurface::GetNurbsSurface()
```

Комментарий исходника

```
Returns the NURBS surface that is trimmed by the trim boundaries.
\return                 A pointer to the (untrimmed) NURBS surface.
```

<a id="sym-1817299"></a>

## FbxTrimNurbsSurface::GetNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 182 · prototype

```
const FbxNurbsSurface * FbxTrimNurbsSurface::GetNurbsSurface() const
```

Комментарий исходника

```
Returns the NURBS surface that is trimmed by the trim boundaries.
\return                 A pointer to the (untrimmed) NURBS surface.
```

<a id="sym-1817300"></a>

## FbxTrimNurbsSurface::SetFlipNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 188 · function

```
void FbxTrimNurbsSurface::SetFlipNormals(bool pFlip)
```

Выполняет присваивание mFlipNormals из pFlip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в mFlipNormals значение pFlip
```

<a id="sym-1817301"></a>

## FbxTrimNurbsSurface::GetFlipNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 193 · function

```
bool FbxTrimNurbsSurface::GetFlipNormals() const
```

AST · строки 193–193

```
193 Возвращает mFlipNormals
```

<a id="sym-1817302"></a>

## FbxTrimNurbsSurface::GetControlPointsCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 195 · prototype

```
int FbxTrimNurbsSurface::GetControlPointsCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817303"></a>

## FbxTrimNurbsSurface::SetControlPointAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 203 · prototype

```
void FbxTrimNurbsSurface::SetControlPointAt(const FbxVector4 & pCtrlPoint,const FbxVector4 & pNormal,int pIndex,bool pI2DSearch=false)
```

Комментарий исходника

```
Sets the control point and the normal values for a specified index.
\param pCtrlPoint         The value of the control point.
\param pNormal            The value of the normal.
\param pIndex             The specified index.
\param pI2DSearch         Unused in this implementation.
```

<a id="sym-1817304"></a>

## FbxTrimNurbsSurface::SetControlPointAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 209 · function

```
void FbxTrimNurbsSurface::SetControlPointAt(const FbxVector4 & pCtrlPoint,int pIndex)
```

Передаёт управление ParentClass::SetControlPointAt с аргументами pCtrlPoint, pIndex. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает ParentClass::SetControlPointAt(pCtrlPoint, pIndex)
```

<a id="sym-1817305"></a>

## FbxTrimNurbsSurface::GetControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 214 · prototype

```
FbxVector4 * FbxTrimNurbsSurface::GetControlPoints(FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Returns the NURBS surface's control points.
\param pStatus         The FbxStatus object to hold error codes.
```

<a id="sym-1817306"></a>

## FbxTrimNurbsSurface::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 220 · prototype

```
FbxObject & FbxTrimNurbsSurface::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817307"></a>

## FbxTrimNurbsSurface::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 222 · prototype

```
bool FbxTrimNurbsSurface::IsValid(bool mustClosed=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817308"></a>

## FbxTrimNurbsSurface::ClearBoundaries

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 223 · prototype

```
void FbxTrimNurbsSurface::ClearBoundaries()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817309"></a>

## FbxTrimNurbsSurface::CopyBoundaries

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 224 · prototype

```
void FbxTrimNurbsSurface::CopyBoundaries(FbxTrimNurbsSurface const & pOther)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817310"></a>

## FbxTrimNurbsSurface::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 225 · prototype

```
bool FbxTrimNurbsSurface::IsValid(int pRegion,bool mustClosed=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817311"></a>

## FbxTrimNurbsSurface::RebuildRegions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 226 · prototype

```
void FbxTrimNurbsSurface::RebuildRegions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817312"></a>

## FbxTrimNurbsSurface::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxtrimnurbssurface.h, строка 229 · prototype

```
void FbxTrimNurbsSurface::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817313"></a>

## FbxVertexCacheDeformer::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxvertexcachedeformer.h, строка 29 · prototype

```
FbxVertexCacheDeformer::FBXSDK_OBJECT_DECLARE(FbxVertexCacheDeformer,FbxDeformer)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817314"></a>

## FbxVertexCacheDeformer::SetCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxvertexcachedeformer.h, строка 45 · prototype

```
void FbxVertexCacheDeformer::SetCache(FbxCache * pCache)
```

Комментарий исходника

```
Assign a cache object to be used by this deformer.
\param pCache The cache object.
```

<a id="sym-1817315"></a>

## FbxVertexCacheDeformer::GetCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxvertexcachedeformer.h, строка 49 · prototype

```
FbxCache * FbxVertexCacheDeformer::GetCache() const
```

Комментарий исходника

```
Get the cache object used by this deformer.
\return A pointer to the cache object used by this deformer, or \c NULL if no cache object is assigned.
```

<a id="sym-1817316"></a>

## FbxVertexCacheDeformer::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxvertexcachedeformer.h, строка 67 · prototype

```
FbxObject & FbxVertexCacheDeformer::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817317"></a>

## FbxVertexCacheDeformer::GetDeformerType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxvertexcachedeformer.h, строка 68 · function

```
EDeformerType FbxVertexCacheDeformer::GetDeformerType() const
```

AST · строки 68–68

```
68 Возвращает FbxDeformer::eVertexCache
```

<a id="sym-1817318"></a>

## FbxVertexCacheDeformer::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxvertexcachedeformer.h, строка 71 · prototype

```
void FbxVertexCacheDeformer::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817319"></a>

## FbxVertexCacheDeformer::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxvertexcachedeformer.h, строка 72 · prototype

```
FbxStringList FbxVertexCacheDeformer::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817320"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxvertexcachedeformer.h, строка 76 · function

```
EFbxType FbxTypeOf(const FbxVertexCacheDeformer::ECacheChannelType &)
```

AST · строки 76–76

```
76 Возвращает eFbxEnum
```

<a id="sym-1817321"></a>

## FbxWeightedMapping::FbxWeightedMapping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 58 · prototype

```
FbxWeightedMapping::FbxWeightedMapping(int pSourceSize,int pDestinationSize)
```

Комментарий исходника

```
Constructor.
Initialize the source set and destination set.
\param pSourceSize       Source set size
\param pDestinationSize  Destination set size
```

<a id="sym-1817322"></a>

## FbxWeightedMapping::~FbxWeightedMapping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 61 · prototype

```
FbxWeightedMapping::~FbxWeightedMapping()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817323"></a>

## FbxWeightedMapping::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 69 · prototype

```
void FbxWeightedMapping::Reset(int pSourceSize,int pDestinationSize)
```

Комментарий исходника

```
Remove all weighted relations and give new source and destination sets sizes.
\param pSourceSize       New source set size.
\param pDestinationSize  New destination set size.
```

<a id="sym-1817324"></a>

## FbxWeightedMapping::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 76 · prototype

```
void FbxWeightedMapping::Add(int pSourceIndex,int pDestinationIndex,double pWeight)
```

Комментарий исходника

```
Add a weighted mapping relation.
\param pSourceIndex         Index of the source object.  
\param pDestinationIndex    Index of the destination object.  
\param pWeight              Weight of the mapping.
```

<a id="sym-1817325"></a>

## FbxWeightedMapping::GetElementCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 81 · prototype

```
int FbxWeightedMapping::GetElementCount(ESet pSet) const
```

Комментарий исходника

```
Get the number of elements of a set.
\param pSet source or destination set.
```

<a id="sym-1817326"></a>

## FbxWeightedMapping::GetRelationCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 89 · prototype

```
int FbxWeightedMapping::GetRelationCount(ESet pSet,int pElement) const
```

Комментарий исходника

```
Get the number of relations an element of a set is linked to.
For example, for one object (which index is specified by pElement) in source set (specified by pSet),
the function return how many objects (as destination) the object (as source) mapping to.
\param pSet     Source or destination set.              
\param pElement Object index in the set.
```

<a id="sym-1817327"></a>

## FbxWeightedMapping::GetRelation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 97 · prototype

```
Element & FbxWeightedMapping::GetRelation(ESet pSet,int pElement,int pIndex)
```

Комментарий исходника

```
Get one of the relations an element of a set is linked to.
\param pSet         Source or destination set.                 
\param pElement     Object index in the set.          
\param pIndex       Relation index of the object linked to.
\return                  Element gives the index of an element in the other set and the assigned weight.
```

<a id="sym-1817328"></a>

## FbxWeightedMapping::GetRelationIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 106 · prototype

```
int FbxWeightedMapping::GetRelationIndex(ESet pSet,int pElementInSet,int pElementInOtherSet) const
```

Комментарий исходника

```
Given the index of an element in the other set, get the index of one of the relations 
 an element of a set is linked to. Returns -1 if there is not relation between these elements.
\param pSet             Source or destination set.  
\param pElementInSet    Object index in the set.
\param pElementInOtherSet   Object index in another set.
\return                  The index of one of the relations, -1 if there is not relation between these elements.
```

<a id="sym-1817329"></a>

## FbxWeightedMapping::GetRelationSum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 114 · prototype

```
double FbxWeightedMapping::GetRelationSum(ESet pSet,int pElement,bool pAbsoluteValue) const
```

Комментарий исходника

```
Get the sum of the weights from the relations an element of a set is linked to.
\param pSet             Source or destination set.  
\param pElement         Object index in the set.
\param pAbsoluteValue   Flag to convert negative value to positive value.
\return                 The sum of the weights  from the relations.
```

<a id="sym-1817330"></a>

## FbxWeightedMapping::Normalize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 121 · prototype

```
void FbxWeightedMapping::Normalize(ESet pSet,bool pAbsoluteValue)
```

Комментарий исходника

```
Normalize the weights of the relations of all the elements of a set.
\param pSet             Source or destination set. 
\param pAbsoluteValue   Flag to convert negative value to positive value.
```

<a id="sym-1817331"></a>

## FbxWeightedMapping::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 123 · prototype

```
FbxWeightedMapping & FbxWeightedMapping::operator =(const FbxWeightedMapping & pWMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817332"></a>

## FbxWeightedMapping::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxweightedmapping.h, строка 128 · prototype

```
void FbxWeightedMapping::Clear()
```

Комментарий исходника

```
! Remove all weighted relations.
```

<a id="sym-1817333"></a>

## FbxBindingOperator::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 51 · prototype

```
FbxBindingOperator::FBXSDK_OBJECT_DECLARE(FbxBindingOperator,FbxBindingTableBase)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817334"></a>

## FbxBindingOperator::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 60 · function

```
bool FbxBindingOperator::Evaluate(const FbxObject * pObject,FBXTYPE * pResult) const
```

AST · строки 60–75

```
62 Объявляет — EFbxType lResultType;
63 Объявляет — void* lResult = NULL;
65 Объявляет — bool lSuccess = Evaluate(pObject, &lResultType, &lResult);
67 Если (lSuccess)
69   Вызывает FbxTypeCopy(*pResult, lResult, lResultType)
72 Вызывает FreeEvaluationResult(lResultType, lResult)
74 Возвращает lSuccess
```

<a id="sym-1817335"></a>

## FbxBindingOperator::ReverseEvaluation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 86 · function

```
bool FbxBindingOperator::ReverseEvaluation(const FbxObject * pObject,FBXTYPE * pInOut,bool setObj=false,int index=0) const
```

AST · строки 86–104

```
90 Объявляет — const void* lIn = pInOut;
91 Объявляет — void* lOut = NULL;
92 Объявляет — EFbxType lOutType;
94 Объявляет — bool lSuccess = ReverseEvaluate(pObject, lIn, &lOut, &lOutType, setObj, index);
96 Если (lSuccess)
98   Вызывает FbxTypeCopy(*pInOut, lOut, lOutType)
101 Вызывает FreeEvaluationResult(lOutType, lOut)
103 Возвращает lSuccess
```

<a id="sym-1817336"></a>

## FbxBindingOperator::EvaluateEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 120 · function

```
bool FbxBindingOperator::EvaluateEntry(const FbxObject * pObject,const char * pEntryDestinationName,FBXTYPE * pResult) const
```

AST · строки 120–135

```
122 Объявляет — EFbxType lResultType;
123 Объявляет — void* lResult = NULL;
125 Объявляет — bool lSuccess = EvaluateEntry(pObject, pEntryDestinationName, &lResultType, &lResult);
127 Если (lSuccess)
129   Вызывает FbxTypeCopy(*pResult, lResult, lResultType)
132 Вызывает FreeEvaluationResult(lResultType, lResult)
134 Возвращает lSuccess
```

<a id="sym-1817337"></a>

## FbxBindingOperator::RegisterFunctions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 171 · prototype

```
void FbxBindingOperator::RegisterFunctions()
```

Комментарий исходника

```
\internal
```

<a id="sym-1817338"></a>

## FbxBindingOperator::UnregisterFunctions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 176 · prototype

```
void FbxBindingOperator::UnregisterFunctions()
```

Комментарий исходника

```
\internal
```

<a id="sym-1817339"></a>

## FbxBindingOperator::Function::~Function

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 187 · function

```
FbxBindingOperator::Function::~Function()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1817340"></a>

## FbxBindingOperator::Function::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 197 · prototype

```
bool FbxBindingOperator::Function::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817341"></a>

## FbxBindingOperator::Function::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 210 · prototype

```
bool FbxBindingOperator::Function::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817342"></a>

## FbxBindingOperator::FunctionCreatorBase::~FunctionCreatorBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 220 · function

```
FbxBindingOperator::FunctionCreatorBase::~FunctionCreatorBase()
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1817343"></a>

## FbxBindingOperator::FunctionCreatorBase::GetFunctionName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 225 · prototype

```
const char * FbxBindingOperator::FunctionCreatorBase::GetFunctionName() const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817344"></a>

## FbxBindingOperator::FunctionCreatorBase::CreateFunction

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 229 · prototype

```
Function * FbxBindingOperator::FunctionCreatorBase::CreateFunction() const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817345"></a>

## FbxBindingOperator::FunctionCreator::GetFunctionName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 243 · function

```
const char * FbxBindingOperator::FunctionCreator::GetFunctionName() const
```

AST · строки 243–246

```
245 Возвращает FUNCTION::FunctionName
```

<a id="sym-1817346"></a>

## FbxBindingOperator::FunctionCreator::CreateFunction

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 250 · function

```
Function * FbxBindingOperator::FunctionCreator::CreateFunction() const
```

AST · строки 250–253

```
252 Возвращает FbxNew< FUNCTION >()
```

<a id="sym-1817347"></a>

## FbxBindingOperator::FunctionRegistry::RegisterFunctionCreator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 265 · function

```
void FbxBindingOperator::FunctionRegistry::RegisterFunctionCreator(FunctionCreatorBase const & pCreator)
```

AST · строки 265–268

```
267 Вызывает sRegistry.Insert(pCreator.GetFunctionName(), &pCreator)
```

<a id="sym-1817348"></a>

## FbxBindingOperator::FunctionRegistry::UnregisterFunctionCreator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 273 · function

```
void FbxBindingOperator::FunctionRegistry::UnregisterFunctionCreator(FunctionCreatorBase const & pCreator)
```

AST · строки 273–276

```
275 Вызывает sRegistry.Remove(pCreator.GetFunctionName())
```

<a id="sym-1817349"></a>

## FbxBindingOperator::FunctionRegistry::FindCreator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 281 · function

```
const FunctionCreatorBase * FbxBindingOperator::FunctionRegistry::FindCreator(const char * pName)
```

AST · строки 281–293

```
283 Объявляет — RegistryType::RecordType* lRecord = sRegistry.Find(pName);
285 Если (lRecord)
287   Возвращает lRecord->GetValue()
289 Иначе
291   Возвращает NULL
```

<a id="sym-1817350"></a>

## FbxBindingOperator::EvaluateEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 305 · prototype

```
bool FbxBindingOperator::EvaluateEntry(const FbxObject * pObject,const char * pEntryDestinationName,EFbxType * pResultType,void ** pResult) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817351"></a>

## FbxBindingOperator::GetEntryProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 306 · prototype

```
bool FbxBindingOperator::GetEntryProperty(const FbxObject * pObject,const char * pEntryDestinationName,FbxProperty & pProp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817352"></a>

## FbxBindingOperator::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 309 · prototype

```
void FbxBindingOperator::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817353"></a>

## FbxBindingOperator::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 310 · prototype

```
void FbxBindingOperator::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817354"></a>

## FbxBindingOperator::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 311 · prototype

```
void FbxBindingOperator::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817355"></a>

## FbxBindingOperator::InstantiateFunction

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 313 · prototype

```
void FbxBindingOperator::InstantiateFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817356"></a>

## FbxBindingOperator::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 314 · prototype

```
bool FbxBindingOperator::Evaluate(const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817357"></a>

## FbxBindingOperator::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 315 · prototype

```
bool FbxBindingOperator::ReverseEvaluate(const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817358"></a>

## FbxBindingOperator::FreeEvaluationResult

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 316 · prototype

```
void FbxBindingOperator::FreeEvaluationResult(EFbxType pResultType,void * pResult) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1818.md#sym-1817334) · [строка 101](symbols-1818.md#sym-1817335) · [строка 132](symbols-1818.md#sym-1817336)

<a id="sym-1817359"></a>

## FbxNodePositionBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 341 · prototype

```
bool FbxNodePositionBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluate the position of the node that is bound with this operator via a certain property.
  The position of the node is represented by translation.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned, eFbxDouble4 in this case.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817360"></a>

## FbxNodePositionBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 344 · prototype

```
bool FbxNodePositionBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Комментарий исходника

```
! Inverse evaluation for this binding function is not implemented yet.
```

<a id="sym-1817361"></a>

## FbxNodePositionBOF::FbxNodePositionBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 350 · prototype

```
FbxNodePositionBOF::FbxNodePositionBOF()
```

Вхождение вызова · строки 350–350

```
350 В теле другой функции вызывается FbxNodePositionBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817362"></a>

## FbxNodePositionBOF::~FbxNodePositionBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 351 · prototype

```
FbxNodePositionBOF::~FbxNodePositionBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817363"></a>

## FbxNodeDirectionBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 373 · prototype

```
bool FbxNodeDirectionBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluate the direction of the node that is bound with this operator via a certain property.
  The direction of the node is represented by Euler rotation.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned, eFbxDouble4 in this case.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817364"></a>

## FbxNodeDirectionBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 376 · prototype

```
bool FbxNodeDirectionBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Комментарий исходника

```
! Inverse evaluation for this binding function is not implemented yet.
```

<a id="sym-1817365"></a>

## FbxNodeDirectionBOF::FbxNodeDirectionBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 382 · prototype

```
FbxNodeDirectionBOF::FbxNodeDirectionBOF()
```

Вхождение вызова · строки 382–382

```
382 В теле другой функции вызывается FbxNodeDirectionBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817366"></a>

## FbxNodeDirectionBOF::~FbxNodeDirectionBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 383 · prototype

```
FbxNodeDirectionBOF::~FbxNodeDirectionBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817367"></a>

## FbxAssignBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 401 · prototype

```
bool FbxAssignBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object property specified by "X" and returns it.
\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType Will be filled by the type of the result.
\param pResult Will be filled by a pointer to a buffer that hold the result.
```

<a id="sym-1817368"></a>

## FbxAssignBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 404 · prototype

```
bool FbxAssignBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Комментарий исходника

```
! Inverse evaluation for this binding function is not implemented yet.
```

<a id="sym-1817369"></a>

## FbxAssignBOF::FbxAssignBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 410 · prototype

```
FbxAssignBOF::FbxAssignBOF()
```

Вхождение вызова · строки 410–410

```
410 В теле другой функции вызывается FbxAssignBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817370"></a>

## FbxAssignBOF::~FbxAssignBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 411 · prototype

```
FbxAssignBOF::~FbxAssignBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817371"></a>

## FbxConditionalBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 438 · prototype

```
bool FbxConditionalBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object property specified by "predicate".
If the property value is true (!= 0, != ""), returns the value of the
property specified by "ifTrue", else returns the value of the property
specified by "ifFalse".

Currently the data types supported for the input property are
limited to "integer", "boolean", "float", "double" and "string".
\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817372"></a>

## FbxConditionalBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 439 · prototype

```
bool FbxConditionalBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817373"></a>

## FbxConditionalBOF::FbxConditionalBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 445 · prototype

```
FbxConditionalBOF::FbxConditionalBOF()
```

Вхождение вызова · строки 445–445

```
445 В теле другой функции вызывается FbxConditionalBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817374"></a>

## FbxConditionalBOF::~FbxConditionalBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 446 · prototype

```
FbxConditionalBOF::~FbxConditionalBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817375"></a>

## FbxSwitchBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 473 · prototype

```
bool FbxSwitchBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object property specified by "predicate".
Returns the value of the property specified by "case_n", where n
is the value of "predicate". If there is no case_n entry, returns
the value of the property specified by "default".

Currently the data types supported for the predicate property are
limited to "integer" and "boolean".
\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817376"></a>

## FbxSwitchBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 474 · prototype

```
bool FbxSwitchBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817377"></a>

## FbxSwitchBOF::FbxSwitchBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 480 · prototype

```
FbxSwitchBOF::FbxSwitchBOF()
```

Вхождение вызова · строки 480–480

```
480 В теле другой функции вызывается FbxSwitchBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817378"></a>

## FbxSwitchBOF::~FbxSwitchBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 481 · prototype

```
FbxSwitchBOF::~FbxSwitchBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817379"></a>

## FbxTRSToMatrixBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 501 · prototype

```
bool FbxTRSToMatrixBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object properties specified by "T", "R" and "S" and
  return a transform matrix.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817380"></a>

## FbxTRSToMatrixBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 502 · prototype

```
bool FbxTRSToMatrixBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817381"></a>

## FbxTRSToMatrixBOF::FbxTRSToMatrixBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 508 · prototype

```
FbxTRSToMatrixBOF::FbxTRSToMatrixBOF()
```

Вхождение вызова · строки 508–508

```
508 В теле другой функции вызывается FbxTRSToMatrixBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817382"></a>

## FbxTRSToMatrixBOF::~FbxTRSToMatrixBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 509 · prototype

```
FbxTRSToMatrixBOF::~FbxTRSToMatrixBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817383"></a>

## FbxAddBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 529 · prototype

```
bool FbxAddBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object properties specified by "X" and "Y"
  return X+Y as a float.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817384"></a>

## FbxAddBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 530 · prototype

```
bool FbxAddBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817385"></a>

## FbxAddBOF::FbxAddBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 536 · prototype

```
FbxAddBOF::FbxAddBOF()
```

Вхождение вызова · строки 536–536

```
536 В теле другой функции вызывается FbxAddBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817386"></a>

## FbxAddBOF::~FbxAddBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 537 · prototype

```
FbxAddBOF::~FbxAddBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817387"></a>

## FbxSubstractBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 557 · prototype

```
bool FbxSubstractBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object properties specified by "X" and "Y"
  return X-Y as a float.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817388"></a>

## FbxSubstractBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 558 · prototype

```
bool FbxSubstractBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817389"></a>

## FbxSubstractBOF::FbxSubstractBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 564 · prototype

```
FbxSubstractBOF::FbxSubstractBOF()
```

Вхождение вызова · строки 564–564

```
564 В теле другой функции вызывается FbxSubstractBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817390"></a>

## FbxSubstractBOF::~FbxSubstractBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 565 · prototype

```
FbxSubstractBOF::~FbxSubstractBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817391"></a>

## FbxMultiplyBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 585 · prototype

```
bool FbxMultiplyBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object properties specified by "X" and "Y"
  return X*Y as a float.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817392"></a>

## FbxMultiplyBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 587 · prototype

```
bool FbxMultiplyBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Комментарий исходника

```
Set index to 1 to get realWorldScale.
```

<a id="sym-1817393"></a>

## FbxMultiplyBOF::FbxMultiplyBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 593 · prototype

```
FbxMultiplyBOF::FbxMultiplyBOF()
```

Вхождение вызова · строки 593–593

```
593 В теле другой функции вызывается FbxMultiplyBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817394"></a>

## FbxMultiplyBOF::~FbxMultiplyBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 594 · prototype

```
FbxMultiplyBOF::~FbxMultiplyBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817395"></a>

## FbxMultiplyDistBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 614 · prototype

```
bool FbxMultiplyDistBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object properties specified by "X" and "Y"
  return X*Y as a float.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817396"></a>

## FbxMultiplyDistBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 615 · prototype

```
bool FbxMultiplyDistBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817397"></a>

## FbxMultiplyDistBOF::FbxMultiplyDistBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 621 · prototype

```
FbxMultiplyDistBOF::FbxMultiplyDistBOF()
```

Вхождение вызова · строки 621–621

```
621 В теле другой функции вызывается FbxMultiplyDistBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817398"></a>

## FbxMultiplyDistBOF::~FbxMultiplyDistBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 622 · prototype

```
FbxMultiplyDistBOF::~FbxMultiplyDistBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817399"></a>

## FbxOneOverXBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 641 · prototype

```
bool FbxOneOverXBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object properties specified by "X"
  return 1/X as a float.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817400"></a>

## FbxOneOverXBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 642 · prototype

```
bool FbxOneOverXBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817401"></a>

## FbxOneOverXBOF::FbxOneOverXBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 648 · prototype

```
FbxOneOverXBOF::FbxOneOverXBOF()
```

Вхождение вызова · строки 648–648

```
648 В теле другой функции вызывается FbxOneOverXBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817402"></a>

## FbxOneOverXBOF::~FbxOneOverXBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 649 · prototype

```
FbxOneOverXBOF::~FbxOneOverXBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817403"></a>

## FbxPowerBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 668 · prototype

```
bool FbxPowerBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object properties specified by "X" and "Y"
  return X^Y as a float.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817404"></a>

## FbxPowerBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 669 · prototype

```
bool FbxPowerBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817405"></a>

## FbxPowerBOF::FbxPowerBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 675 · prototype

```
FbxPowerBOF::FbxPowerBOF()
```

Вхождение вызова · строки 675–675

```
675 В теле другой функции вызывается FbxPowerBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817406"></a>

## FbxPowerBOF::~FbxPowerBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 676 · prototype

```
FbxPowerBOF::~FbxPowerBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817407"></a>

## FbxDegreeToRadianBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 695 · prototype

```
bool FbxDegreeToRadianBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object property specified by "X"
  return X converted to radian as a float.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817408"></a>

## FbxDegreeToRadianBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 696 · prototype

```
bool FbxDegreeToRadianBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817409"></a>

## FbxDegreeToRadianBOF::FbxDegreeToRadianBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 702 · prototype

```
FbxDegreeToRadianBOF::FbxDegreeToRadianBOF()
```

Вхождение вызова · строки 702–702

```
702 В теле другой функции вызывается FbxDegreeToRadianBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817410"></a>

## FbxDegreeToRadianBOF::~FbxDegreeToRadianBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 703 · prototype

```
FbxDegreeToRadianBOF::~FbxDegreeToRadianBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817411"></a>

## FbxVectorDegreeToVectorRadianBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 723 · prototype

```
bool FbxVectorDegreeToVectorRadianBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object property specified by "X"
  return X converted to radian as a vector3.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817412"></a>

## FbxVectorDegreeToVectorRadianBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 724 · prototype

```
bool FbxVectorDegreeToVectorRadianBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817413"></a>

## FbxVectorDegreeToVectorRadianBOF::FbxVectorDegreeToVectorRadianBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 730 · prototype

```
FbxVectorDegreeToVectorRadianBOF::FbxVectorDegreeToVectorRadianBOF()
```

Вхождение вызова · строки 730–730

```
730 В теле другой функции вызывается FbxVectorDegreeToVectorRadianBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817414"></a>

## FbxVectorDegreeToVectorRadianBOF::~FbxVectorDegreeToVectorRadianBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 731 · prototype

```
FbxVectorDegreeToVectorRadianBOF::~FbxVectorDegreeToVectorRadianBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817415"></a>

## FbxSphericalToCartesianBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 752 · prototype

```
bool FbxSphericalToCartesianBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Evaluates the object property specified by "rho", "theta" and "phi"
  return the converted Cartesian coordinates as a double3.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817416"></a>

## FbxSphericalToCartesianBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 753 · prototype

```
bool FbxSphericalToCartesianBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817417"></a>

## FbxSphericalToCartesianBOF::FbxSphericalToCartesianBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 759 · prototype

```
FbxSphericalToCartesianBOF::FbxSphericalToCartesianBOF()
```

Вхождение вызова · строки 759–759

```
759 В теле другой функции вызывается FbxSphericalToCartesianBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817418"></a>

## FbxSphericalToCartesianBOF::~FbxSphericalToCartesianBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 760 · prototype

```
FbxSphericalToCartesianBOF::~FbxSphericalToCartesianBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817419"></a>

## FbxIsYupBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 781 · prototype

```
bool FbxIsYupBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Check if the scene coordinate system is y-up
  return a bool.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817420"></a>

## FbxIsYupBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 782 · prototype

```
bool FbxIsYupBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817421"></a>

## FbxIsYupBOF::FbxIsYupBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 788 · prototype

```
FbxIsYupBOF::FbxIsYupBOF()
```

Вхождение вызова · строки 788–788

```
788 В теле другой функции вызывается FbxIsYupBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817422"></a>

## FbxIsYupBOF::~FbxIsYupBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 789 · prototype

```
FbxIsYupBOF::~FbxIsYupBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817423"></a>

## FbxSymbolIDBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 812 · prototype

```
bool FbxSymbolIDBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Check in the symbol table the string and returns its unique ID as an integer

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817424"></a>

## FbxSymbolIDBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 813 · prototype

```
bool FbxSymbolIDBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817425"></a>

## FbxSymbolIDBOF::FbxSymbolIDBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 819 · prototype

```
FbxSymbolIDBOF::FbxSymbolIDBOF()
```

Вхождение вызова · строки 819–819

```
819 В теле другой функции вызывается FbxSymbolIDBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817426"></a>

## FbxSymbolIDBOF::~FbxSymbolIDBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 820 · prototype

```
FbxSymbolIDBOF::~FbxSymbolIDBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817427"></a>

## FbxSpotDistributionChooserBOF::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 843 · prototype

```
bool FbxSpotDistributionChooserBOF::Evaluate(const FbxBindingOperator * pOperator,const FbxObject * pObject,EFbxType * pResultType,void ** pResult) const
```

Комментарий исходника

```
Check the enum of the spot distribution and returns the correct value
  as an int.

\param pOperator Operator running on the object.
\param pObject The object that will be evaluated.
\param pResultType The type of the result to be returned.
\param pResult A pointer to a buffer that can hold the result.
\return \c true on success, \c false otherwise.
```

<a id="sym-1817428"></a>

## FbxSpotDistributionChooserBOF::ReverseEvaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 846 · prototype

```
bool FbxSpotDistributionChooserBOF::ReverseEvaluate(const FbxBindingOperator * pOperator,const FbxObject * pTarget,const void * pIn,void ** pOut,EFbxType * pOutType,bool setObj,int index) const
```

Комментарий исходника

```
! Inverse evaluation for this binding function is not implemented yet.
```

<a id="sym-1817429"></a>

## FbxSpotDistributionChooserBOF::FbxSpotDistributionChooserBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 852 · prototype

```
FbxSpotDistributionChooserBOF::FbxSpotDistributionChooserBOF()
```

Вхождение вызова · строки 852–852

```
852 В теле другой функции вызывается FbxSpotDistributionChooserBOF(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817430"></a>

## FbxSpotDistributionChooserBOF::~FbxSpotDistributionChooserBOF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingoperator.h, строка 853 · prototype

```
FbxSpotDistributionChooserBOF::~FbxSpotDistributionChooserBOF()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817431"></a>

## FbxBindingsEntryView::FbxBindingsEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingsentryview.h, строка 39 · prototype

```
FbxBindingsEntryView::FbxBindingsEntryView(FbxBindingTableEntry * pEntry,bool pAsSource,bool pCreate=false)
```

Комментарий исходника

```
Constructor.
\param pEntry           The binding table entry to create the entry view for.
\param pAsSource        \c true to create the entry view as source, \c false as destination.
\param pCreate          \c true to create the entry view, \c false otherwise.
```

<a id="sym-1817432"></a>

## FbxBindingsEntryView::~FbxBindingsEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingsentryview.h, строка 42 · prototype

```
FbxBindingsEntryView::~FbxBindingsEntryView()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817433"></a>

## FbxBindingsEntryView::GetBindingTableName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingsentryview.h, строка 47 · prototype

```
const char * FbxBindingsEntryView::GetBindingTableName() const
```

Комментарий исходника

```
Get the binding table's name for the binding entry.
\return           The binding table's name.
```

<a id="sym-1817434"></a>

## FbxBindingsEntryView::SetBindingTableName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingsentryview.h, строка 52 · prototype

```
void FbxBindingsEntryView::SetBindingTableName(const char * pName)
```

Комментарий исходника

```
Set the binding table's name for binding entry.
\param pName      The binding table's name to set.
```

<a id="sym-1817435"></a>

## FbxBindingsEntryView::EntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingsentryview.h, строка 58 · prototype

```
const char * FbxBindingsEntryView::EntryType() const
```

Комментарий исходника

```
Get the entry type.
\return       Entry type as string "FbxBindingsEntry".
\remarks Always use EntryType() to get the right entry type.
```

<a id="sym-1817436"></a>

## FbxBindingTable::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtable.h, строка 32 · prototype

```
FbxBindingTable::FBXSDK_OBJECT_DECLARE(FbxBindingTable,FbxBindingTableBase)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817437"></a>

## FbxBindingTable::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtable.h, строка 141 · prototype

```
void FbxBindingTable::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817438"></a>

## FbxBindingTableBase::FBXSDK_ABSTRACT_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtablebase.h, строка 32 · prototype

```
FbxBindingTableBase::FBXSDK_ABSTRACT_OBJECT_DECLARE(FbxBindingTableBase,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-536)

<a id="sym-1817439"></a>

## FbxBindingTableBase::AddNewEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtablebase.h, строка 38 · prototype

```
FbxBindingTableEntry & FbxBindingTableBase::AddNewEntry()
```

Комментарий исходника

```
Adds a new entry to the binding table.
\return The new entry.
```

<a id="sym-1817440"></a>

## FbxBindingTableBase::GetEntryCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtablebase.h, строка 43 · prototype

```
size_t FbxBindingTableBase::GetEntryCount() const
```

Комментарий исходника

```
Query the number of table entries.
\return The number of entries.
```

<a id="sym-1817441"></a>

## FbxBindingTableBase::GetEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtablebase.h, строка 49 · prototype

```
FbxBindingTableEntry const & FbxBindingTableBase::GetEntry(size_t pIndex) const
```

Комментарий исходника

```
Access a table entry. 
\param pIndex Valid range is [0, GetEntryCount()-1].
\return A valid table entry if pIndex is valid. Otherwise the value is undefined.
```

<a id="sym-1817442"></a>

## FbxBindingTableBase::GetEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtablebase.h, строка 55 · prototype

```
FbxBindingTableEntry & FbxBindingTableBase::GetEntry(size_t pIndex)
```

Комментарий исходника

```
Access a table entry.
\param pIndex Valid range is [0, GetEntryCount()-1].
\return A valid table entry if pIndex is valid. Otherwise the value is undefined.
```

<a id="sym-1817443"></a>

## FbxBindingTableBase::GetEntryForSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtablebase.h, строка 62 · prototype

```
const FbxBindingTableEntry * FbxBindingTableBase::GetEntryForSource(const char * pSrcName) const
```

Комментарий исходника

```
Retrieve the table entry  for the given source value.
\param pSrcName The source value to query.
\return The corresponding entry, or NULL if no entry in
            the table has a source equal in value to pSrcName.
```

<a id="sym-1817444"></a>

## FbxBindingTableBase::GetEntryForDestination

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtablebase.h, строка 69 · prototype

```
const FbxBindingTableEntry * FbxBindingTableBase::GetEntryForDestination(const char * pDestName) const
```

Комментарий исходника

```
Retrieve the table entry for the given destination value.
\param pDestName The destination value to query.
\return The corresponding entry, or NULL if no entry in
            the table has a destination equal in value to pDestName.
```

<a id="sym-1817445"></a>

## FbxBindingTableBase::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtablebase.h, строка 77 · prototype

```
FbxObject & FbxBindingTableBase::Copy(const FbxObject & pObject)
```

Комментарий исходника

```
Remark: This method copies the mEntries table AND clears the UserData on the resulting copy to prevent shared memory
data between clones/copies.
```

<a id="sym-1817446"></a>

## FbxBindingTableEntry::FbxBindingTableEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 36 · prototype

```
FbxBindingTableEntry::FbxBindingTableEntry()
```

Комментарий исходника

```
@{
!Constructor.
```

<a id="sym-1817447"></a>

## FbxBindingTableEntry::FbxBindingTableEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 42 · prototype

```
FbxBindingTableEntry::FbxBindingTableEntry(const FbxBindingTableEntry & pEntry)
```

Комментарий исходника

```
Copy constructor.
\param pEntry FbxBindingTableEntry to be copied. 
\remark the UserDataPtr is a shared pointer.
```

<a id="sym-1817448"></a>

## FbxBindingTableEntry::~FbxBindingTableEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 45 · prototype

```
FbxBindingTableEntry::~FbxBindingTableEntry()
```

Комментарий исходника

```
!Destructor.
```

<a id="sym-1817449"></a>

## FbxBindingTableEntry::SetSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 55 · prototype

```
void FbxBindingTableEntry::SetSource(const char * pSource)
```

Комментарий исходника

```
Set the source. 
\param pSource             The source to set.
```

<a id="sym-1817450"></a>

## FbxBindingTableEntry::GetSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 58 · prototype

```
const char * FbxBindingTableEntry::GetSource() const
```

Комментарий исходника

```
!Retrieve the source.
```

<a id="sym-1817451"></a>

## FbxBindingTableEntry::SetDestination

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 63 · prototype

```
void FbxBindingTableEntry::SetDestination(const char * pDestination)
```

Комментарий исходника

```
Set the destination. 
\param pDestination             The destination to set.
```

<a id="sym-1817452"></a>

## FbxBindingTableEntry::GetDestination

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 66 · prototype

```
const char * FbxBindingTableEntry::GetDestination() const
```

Комментарий исходника

```
!Retrieve the destination.
```

<a id="sym-1817453"></a>

## FbxBindingTableEntry::SetEntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 72 · prototype

```
void FbxBindingTableEntry::SetEntryType(const char * pType,bool pAsSource)
```

Комментарий исходника

```
Set the source type or destination type. 
\param pType             The source type or destination type to set.
\param pAsSource         Flag indicates source type or destination type to set.
```

<a id="sym-1817454"></a>

## FbxBindingTableEntry::GetEntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 78 · prototype

```
const char * FbxBindingTableEntry::GetEntryType(bool pAsSource) const
```

Комментарий исходника

```
Get the source type or destination type. 
\param pAsSource         Flag indicates source type or destination type to get.
\return                  Source type or destination type.
```

<a id="sym-1817455"></a>

## FbxBindingTableEntry::GetUserDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 83 · prototype

```
void * FbxBindingTableEntry::GetUserDataPtr()
```

Комментарий исходника

```
Retrieve user data pointer.
\return User data pointer.
```

<a id="sym-1817456"></a>

## FbxBindingTableEntry::GetUserDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 88 · prototype

```
const void * FbxBindingTableEntry::GetUserDataPtr() const
```

Комментарий исходника

```
Retrieve user data pointer.
\return User data pointer.
```

<a id="sym-1817457"></a>

## FbxBindingTableEntry::SetUserDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 93 · prototype

```
void FbxBindingTableEntry::SetUserDataPtr(void * pData)
```

Комментарий исходника

```
Set user data pointer.
\param pData user data pointer.
```

<a id="sym-1817458"></a>

## FbxBindingTableEntry::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxbindingtableentry.h, строка 100 · prototype

```
FbxBindingTableEntry & FbxBindingTableEntry::operator =(const FbxBindingTableEntry & pEntry)
```

Комментарий исходника

```
Assignment operator.
\param pEntry FbxBindingTableEntry assigned to this one.
\remark the UserDataPtr is a shared pointer.
```

<a id="sym-1817459"></a>

## FbxConstantEntryView::FbxConstantEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxconstantentryview.h, строка 41 · prototype

```
FbxConstantEntryView::FbxConstantEntryView(FbxBindingTableEntry * pEntry,bool pAsSource,bool pCreate=false)
```

Комментарий исходника

```
Constructor.
\param pEntry           The binding table entry to create the entry view for.
\param pAsSource        \c true to create the entry view as source, \c false as destination.
\param pCreate          \c true to create the entry view, \c false otherwise.
```

<a id="sym-1817460"></a>

## FbxConstantEntryView::~FbxConstantEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxconstantentryview.h, строка 44 · prototype

```
FbxConstantEntryView::~FbxConstantEntryView()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817461"></a>

## FbxConstantEntryView::GetConstantName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxconstantentryview.h, строка 49 · prototype

```
const char * FbxConstantEntryView::GetConstantName() const
```

Комментарий исходника

```
Get the constant string for binding entry.
\return           The constant string.
```

<a id="sym-1817462"></a>

## FbxConstantEntryView::SetConstantName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxconstantentryview.h, строка 54 · prototype

```
void FbxConstantEntryView::SetConstantName(const char * pName)
```

Комментарий исходника

```
Set the constant string for binding entry.
\param pName      The constant string to set.
```

<a id="sym-1817463"></a>

## FbxConstantEntryView::EntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxconstantentryview.h, строка 60 · prototype

```
const char * FbxConstantEntryView::EntryType() const
```

Комментарий исходника

```
Get the entry type.
\return       Entry type as string "FbxConstantEntry".
\remarks Always use EntryType() to get the right entry type.
```

<a id="sym-1817464"></a>

## FbxEntryView::FbxEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxentryview.h, строка 43 · prototype

```
FbxEntryView::FbxEntryView(FbxBindingTableEntry * pEntry,bool pAsSource,bool pCreate=false)
```

Комментарий исходника

```
Constructor.
\param pEntry           The binding table entry to create the entry view for.
\param pAsSource        \c true to create the entry view as source, \c false as destination.
\param pCreate          \c true to create the entry view, \c false otherwise.
```

<a id="sym-1817465"></a>

## FbxEntryView::~FbxEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxentryview.h, строка 46 · prototype

```
FbxEntryView::~FbxEntryView()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817466"></a>

## FbxEntryView::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxentryview.h, строка 56 · prototype

```
bool FbxEntryView::IsValid() const
```

Комментарий исходника

```
Check whether this entry view is valid or not.
If this entry view corresponds with an valid entry which is not NULL, and the
entry type of this entry view is the same as that of the entry it corresponds with,
then this entry view is valid.
\return     \c true if the entry view is valid, \c false otherwise.
```

<a id="sym-1817467"></a>

## FbxEntryView::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxentryview.h, строка 61 · prototype

```
bool FbxEntryView::Create()
```

Комментарий исходника

```
Create a new entry view.
\return     \c true if the entry view is created successfully, \c false otherwise.
```

<a id="sym-1817468"></a>

## FbxEntryView::EntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxentryview.h, строка 65 · prototype

```
const char * FbxEntryView::EntryType() const
```

Комментарий исходника

```
Get the entry type of this entry view.
```

<a id="sym-1817469"></a>

## FbxFileTexture::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 36 · prototype

```
FbxFileTexture::FBXSDK_OBJECT_DECLARE(FbxFileTexture,FbxTexture)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817470"></a>

## FbxFileTexture::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 56 · prototype

```
void FbxFileTexture::Reset()
```

Комментарий исходника

```
Resets the default texture values.
\remarks            The texture file name is not reset.
```

<a id="sym-1817471"></a>

## FbxFileTexture::SetFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 63 · prototype

```
bool FbxFileTexture::SetFileName(const char * pName)
```

Комментарий исходника

```
Sets the associated texture file. 
\param pName        The absolute path of the texture file.   
\return             \c True if successful, returns \c false otherwise.
\remarks            The texture file name must be valid, you cannot leave the name empty.
```

<a id="sym-1817472"></a>

## FbxFileTexture::SetRelativeFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 70 · prototype

```
bool FbxFileTexture::SetRelativeFileName(const char * pName)
```

Комментарий исходника

```
Sets the associated texture file. 
\param pName        The relative path of the texture file.   
\return             \c True if successful, returns \c false otherwise.
\remarks            The texture file name must be valid.
```

<a id="sym-1817473"></a>

## FbxFileTexture::GetFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 76 · prototype

```
const char * FbxFileTexture::GetFileName() const
```

Комментарий исходника

```
Returns the absolute texture file path.
\return             The absolute texture file path.
\remarks            An empty string is returned if FbxFileTexture::SetFileName() has not been called before.
```

<a id="sym-1817474"></a>

## FbxFileTexture::GetRelativeFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 82 · prototype

```
const char * FbxFileTexture::GetRelativeFileName() const
```

Комментарий исходника

```
Returns the relative texture file path.
\return             The relative texture file path.
\remarks            An empty string is returned if FbxFileTexture::SetRelativeFileName() has not been called before.
```

<a id="sym-1817475"></a>

## FbxFileTexture::SetMaterialUse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 95 · prototype

```
void FbxFileTexture::SetMaterialUse(EMaterialUse pMaterialUse)
```

Комментарий исходника

```
Sets the material use.
\param pMaterialUse         Specify how texture uses model material.
```

<a id="sym-1817476"></a>

## FbxFileTexture::GetMaterialUse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 100 · prototype

```
EMaterialUse FbxFileTexture::GetMaterialUse() const
```

Комментарий исходника

```
Returns the material use.
\return                     How the texture uses model material.
```

<a id="sym-1817477"></a>

## FbxFileTexture::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 110 · prototype

```
FbxObject & FbxFileTexture::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817478"></a>

## FbxFileTexture::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 112 · prototype

```
bool FbxFileTexture::operator ==(FbxFileTexture const & pTexture) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817479"></a>

## FbxFileTexture::GetMediaName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 114 · prototype

```
FbxString & FbxFileTexture::GetMediaName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817480"></a>

## FbxFileTexture::SetMediaName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 115 · prototype

```
void FbxFileTexture::SetMediaName(const char * pMediaName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817481"></a>

## FbxFileTexture::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 118 · prototype

```
void FbxFileTexture::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817482"></a>

## FbxFileTexture::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 119 · prototype

```
void FbxFileTexture::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817483"></a>

## FbxFileTexture::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 121 · prototype

```
void FbxFileTexture::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817484"></a>

## FbxFileTexture::SyncVideoFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 122 · prototype

```
void FbxFileTexture::SyncVideoFileName(const char * pFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817485"></a>

## FbxFileTexture::SyncVideoRelativeFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxfiletexture.h, строка 123 · prototype

```
void FbxFileTexture::SyncVideoRelativeFileName(const char * pFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817486"></a>

## FbxImplementation::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 52 · prototype

```
FbxImplementation::FBXSDK_OBJECT_DECLARE(FbxImplementation,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817487"></a>

## FbxImplementation::GetConstants

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 94 · prototype

```
FbxProperty FbxImplementation::GetConstants() const
```

Комментарий исходника

```
! Property to store the shader parameters(constants) values in this implementation.
```

<a id="sym-1817488"></a>

## FbxImplementation::AddNewTable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 101 · prototype

```
FbxBindingTable * FbxImplementation::AddNewTable(const char * pTargetName,const char * pTargetType)
```

Комментарий исходника

```
Add a new binding table to the table list.
\param pTargetName The target name for the binding table.
\param pTargetType The target type for the binding table.
\return the new binding table.
```

<a id="sym-1817489"></a>

## FbxImplementation::GetRootTable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 106 · prototype

```
const FbxBindingTable * FbxImplementation::GetRootTable() const
```

Комментарий исходника

```
Retrieves a handle on the root binding table.
\return A const pointer to the root table or NULL if it does not exist.
```

<a id="sym-1817490"></a>

## FbxImplementation::GetRootTable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 111 · prototype

```
FbxBindingTable * FbxImplementation::GetRootTable()
```

Комментарий исходника

```
Retrieves a handle on the root binding table.
\return A pointer to the root table or NULL if it does not exist.
```

<a id="sym-1817491"></a>

## FbxImplementation::GetTableCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 116 · prototype

```
int FbxImplementation::GetTableCount() const
```

Комментарий исходника

```
Gets the number of binding tables.
\return the number of binding tables.
```

<a id="sym-1817492"></a>

## FbxImplementation::GetTable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 122 · prototype

```
const FbxBindingTable * FbxImplementation::GetTable(int pIndex) const
```

Комментарий исходника

```
Retrieves a handle on the (pIndex)th binding table.
\param pIndex The index of the table to retrieve. Valid values are [ 0, GetTableCount() ).
\return A const pointer to the pIndex-th table or NULL if pIndex is out of range.
```

<a id="sym-1817493"></a>

## FbxImplementation::GetTable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 127 · prototype

```
FbxBindingTable * FbxImplementation::GetTable(int pIndex)
```

Комментарий исходника

```
Retrieves a handle on the (pIndex)th binding table.
\param pIndex The index of the table to retrieve. Valid values are [ 0, GetTableCount() ).
\return A const pointer to the pIndex-th table or NULL if pIndex is out of range.
```

<a id="sym-1817494"></a>

## FbxImplementation::GetTableByTargetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 133 · prototype

```
const FbxBindingTable * FbxImplementation::GetTableByTargetName(const char * pName) const
```

Комментарий исходника

```
Returns the binding table that has the given target name.
\param pName The target name of the table to look for.
\return A const pointer to the binding table with the given target name, or NULL if there is no such binding table.
```

<a id="sym-1817495"></a>

## FbxImplementation::GetTableByTargetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 139 · prototype

```
FbxBindingTable * FbxImplementation::GetTableByTargetName(const char * pName)
```

Комментарий исходника

```
Returns the binding table that has the given target name.
\param pName The target name of the table to look for.
\return A pointer to the binding table with the given target name, or NULL if there is no such binding table.
```

<a id="sym-1817496"></a>

## FbxImplementation::GetTableByTargetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 145 · prototype

```
const FbxBindingTable * FbxImplementation::GetTableByTargetType(const char * pTargetName) const
```

Комментарий исходника

```
Returns the binding table that has the given target type.
\param pTargetName The target type to look for.
\return A const pointer to the binding table with the given target type, or NULL if there is no such binding table.
```

<a id="sym-1817497"></a>

## FbxImplementation::GetTableByTargetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 151 · prototype

```
FbxBindingTable * FbxImplementation::GetTableByTargetType(const char * pTargetName)
```

Комментарий исходника

```
Returns the binding table that has the given target type.
\param pTargetName The target type to look for.
\return A pointer to the binding table with the given target type, or NULL if there is no such binding table.
```

<a id="sym-1817498"></a>

## FbxImplementation::AddNewBindingOperator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 159 · prototype

```
FbxBindingOperator * FbxImplementation::AddNewBindingOperator(const char * pTargetName,const char * pFunctionName)
```

Комментарий исходника

```
Add a new binding operator to the operator list.
\param pTargetName The target name for the binding operator.
\param pFunctionName The function name for the binding operator.
\return The new operator.
```

<a id="sym-1817499"></a>

## FbxImplementation::GetBindingOperatorCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 164 · prototype

```
int FbxImplementation::GetBindingOperatorCount() const
```

Комментарий исходника

```
Gets the number of binding operators.
\return the number of binding operators.
```

<a id="sym-1817500"></a>

## FbxImplementation::GetOperatorByTargetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 170 · prototype

```
const FbxBindingOperator * FbxImplementation::GetOperatorByTargetName(const char * pTargetName) const
```

Комментарий исходника

```
Returns the binding operator that has the given name.
\param pTargetName The target name of the binding operator to look for.
\return A const pointer to the binding operator with the given name, or NULL if there is no such binding table.
```

<a id="sym-1817501"></a>

## FbxImplementation::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementation.h, строка 235 · prototype

```
void FbxImplementation::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817502"></a>

## FbxImplementationFilter::FbxImplementationFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementationfilter.h, строка 71 · prototype

```
FbxImplementationFilter::FbxImplementationFilter(const char * pShadingAPI=sCHR_ANY_SHADING_API,const char * pShadingAPIVersion=sCHR_ANY_SHADING_API_VERSION,const char * pShadingLanguage=sCHR_ANY_SHADING_LANGUAGE,const char * pShadingLanguageVersion=sCHR_ANY_SHADING_LANGUAGE_VERSION)
```

Комментарий исходника

```
Constructor
\param pShadingAPI a string containing the implementation API name:
	MentalRay
	OpenGL
	DirectX

\param pShadingAPIVersion a string containing the implementation API version:
	eg. 1.0

\param pShadingLanguage a string identifying the implementation language name:
	GLSL	= GL Shading Language
	HLSL	= High Level Shading Language
	CGFX	= CG effect(NVidia)
	RIB		= RenderMan (RIB)
	etc...

\param pShadingLanguageVersion a string identifying the implementation language version:
	eg. 1.0

\remarks by default the created criteria correspond to any shader
```

<a id="sym-1817503"></a>

## FbxImplementationFilter::~FbxImplementationFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementationfilter.h, строка 79 · prototype

```
FbxImplementationFilter::~FbxImplementationFilter()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817504"></a>

## FbxImplementationFilter::Match

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementationfilter.h, строка 84 · prototype

```
bool FbxImplementationFilter::Match(const FbxObject * pObjectPtr) const
```

Комментарий исходника

```
Tells if this filter matches the given shading node implementation
\param pObjectPtr The given shading node implementation
```

<a id="sym-1817505"></a>

## FbxImplementationFilter::IsShadingObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementationfilter.h, строка 105 · prototype

```
bool FbxImplementationFilter::IsShadingObject(const FbxObject * pObject)
```

Комментарий исходника

```
Utility method to determine if the given object is a shading node
that we recognize.
```

<a id="sym-1817506"></a>

## FbxImplementationFilter::Criteria

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementationfilter.h, строка 110 · prototype

```
FbxCriteria FbxImplementationFilter::Criteria()
```

Комментарий исходника

```
Returns a criteria suitable for use with querying connections 
to shading nodes that we recognize, on FbxObject.
```

<a id="sym-1817507"></a>

## GetImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementationutils.h, строка 30 · prototype

```
FBXSDK_DLL const FbxImplementation * GetImplementation(const FbxObject * pObject,const char * pImplementationTarget)
```

Комментарий исходника

```
Get FbxImplementation from FbxObject.
\param pObject                  FbxObject to get FbxImplementation.
\param pImplementationTarget    Name of the implementation property to get.
\return FbxImplementation      Pointer to FbxImplementation.
```

<a id="sym-1817508"></a>

## GetBoundPropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbximplementationutils.h, строка 40 · function

```
bool GetBoundPropertyValue(const FbxBindingTable * pBindingTable,const char * pEntryName,const FbxImplementation * pImplementation,const FbxObject * pBoundObject,T & pValue)
```

AST · строки 40–75

```
46 Если ((NULL != pImplementation) && (NULL != pBindingTable) && (NULL != pBoundObject) && (NULL != pEntryName))
48   Объявляет — const FbxBindingTableEntry* lEntry = pBindingTable->GetEntryForDestination(pEntryName);
50   Если (NULL != lEntry)
52     Если (strcmp(lEntry->GetEntryType(true), FbxPropertyEntryView::sEntryType) == 0)
54       Объявляет — const char* lPropName = lEntry->GetSource();
55       Объявляет — FbxProperty lProp = pBoundObject->FindPropertyHierarchical(lPropName);
56       Если (lProp.IsValid())
58         Записывает в pValue значение lProp.Get<T>()
59         Возвращает true
62     Иначе
62       Если (strcmp(lEntry->GetEntryType(true), FbxOperatorEntryView::sEntryType) == 0)
64         Объявляет — const char* lOperatorName = lEntry->GetSource();
65         Объявляет — const FbxBindingOperator* lOp = pImplementation->GetOperatorByTargetName(lOperatorName);
66         Если (lOp)
68           Возвращает lOp->Evaluate(pBoundObject, &pValue)
74 Возвращает false
```

<a id="sym-1817509"></a>

## FbxLayeredTexture::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 45 · prototype

```
FbxLayeredTexture::FBXSDK_OBJECT_DECLARE(FbxLayeredTexture,FbxTexture)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817510"></a>

## FbxLayeredTexture::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 122 · prototype

```
bool FbxLayeredTexture::operator ==(const FbxLayeredTexture & pOther) const
```

Комментарий исходника

```
Equivalence operator.
\param pOther                      The object for comparison.
\return                            \c True if pOther is equivalent to this object, returns \c false otherwise.
```

<a id="sym-1817511"></a>

## FbxLayeredTexture::SetTextureBlendMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 129 · prototype

```
bool FbxLayeredTexture::SetTextureBlendMode(int pIndex,EBlendMode pMode)
```

Комментарий исходника

```
Sets the blending mode of a specified texture.
\param pIndex                      The texture index.
\param pMode                       The blend mode to be set.
\return                            \c True if successful, returns \c false otherwise.
```

<a id="sym-1817512"></a>

## FbxLayeredTexture::GetTextureBlendMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 136 · prototype

```
bool FbxLayeredTexture::GetTextureBlendMode(int pIndex,EBlendMode & pMode) const
```

Комментарий исходника

```
Returns the blending mode of a specified texture
\param pIndex                      The texture index.
\param pMode                       The parameter that will hold the returned blend mode.
\return                            \c True if successful, returns \c false otherwise.
```

<a id="sym-1817513"></a>

## FbxLayeredTexture::SetTextureAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 143 · prototype

```
bool FbxLayeredTexture::SetTextureAlpha(int pIndex,double pAlpha)
```

Комментарий исходника

```
Sets the alpha of a specified texture.
\param pIndex                      The texture index.
\param pAlpha                      The alpha to be set.
\return                            \c True if successful, returns \c false otherwise.
```

<a id="sym-1817514"></a>

## FbxLayeredTexture::GetTextureAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 150 · prototype

```
bool FbxLayeredTexture::GetTextureAlpha(int pIndex,double & pAlpha) const
```

Комментарий исходника

```
Returns the alpha of a specified texture
\param pIndex                      The texture index.
\param pAlpha                      The parameter that will hold the returned alpha.
\return                            \c True if successful, returns \c false otherwise.
```

<a id="sym-1817515"></a>

## FbxLayeredTexture::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 156 · prototype

```
FbxObject & FbxLayeredTexture::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817516"></a>

## FbxLayeredTexture::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 169 · prototype

```
bool FbxLayeredTexture::ConnectNotify(FbxConnectEvent const & pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817517"></a>

## FbxLayeredTexture::RemoveInputData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 171 · prototype

```
bool FbxLayeredTexture::RemoveInputData(int pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817518"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayeredtexture.h, строка 175 · function

```
EFbxType FbxTypeOf(const FbxLayeredTexture::EBlendMode &)
```

AST · строки 175–175

```
175 Возвращает eFbxEnum
```

<a id="sym-1817519"></a>

## FbxLayerEntryView::FbxLayerEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayerentryview.h, строка 47 · prototype

```
FbxLayerEntryView::FbxLayerEntryView(FbxBindingTableEntry * pEntry,bool pAsSource,bool pCreate=false)
```

Комментарий исходника

```
Constructor.
\param pEntry           The binding table entry to create the entry view for.
\param pAsSource        \c true to create the entry view as source, \c false as destination.
\param pCreate          \c true to create the entry view, \c false otherwise.
```

<a id="sym-1817520"></a>

## FbxLayerEntryView::~FbxLayerEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayerentryview.h, строка 50 · prototype

```
FbxLayerEntryView::~FbxLayerEntryView()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817521"></a>

## FbxLayerEntryView::SetLayerElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayerentryview.h, строка 57 · prototype

```
void FbxLayerEntryView::SetLayerElement(int pLayerIndex,FbxLayerElement::EType pType,bool pUVSet)
```

Комментарий исходника

```
Set the layer element for the binding entry.
\param pLayerIndex      LayerElement index.
\param pType            LayerElement type.
\param pUVSet           Whether this is a UVSet LayerElement.
```

<a id="sym-1817522"></a>

## FbxLayerEntryView::GetLayerElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayerentryview.h, строка 64 · prototype

```
void FbxLayerEntryView::GetLayerElement(int & pLayerIndex,FbxLayerElement::EType & pType,bool & pUVSet) const
```

Комментарий исходника

```
Get the layer element for binding entry.
\param pLayerIndex      LayerElement index.
\param pType            LayerElement type.
\param pUVSet           Whether this is a UVSet LayerElement.
```

<a id="sym-1817523"></a>

## FbxLayerEntryView::GetLayerElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayerentryview.h, строка 70 · prototype

```
FbxLayerElement * FbxLayerEntryView::GetLayerElement(FbxLayerContainer * pContainer) const
```

Комментарий исходника

```
Get the layer element for binding entry.
\param pContainer           FbxLayerContainer to get the layer element from.
\return                     The layer element for binding entry.
```

<a id="sym-1817524"></a>

## FbxLayerEntryView::EntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxlayerentryview.h, строка 76 · prototype

```
const char * FbxLayerEntryView::EntryType() const
```

Комментарий исходника

```
Get the entry type.
\return       Entry type as string "FbxLayerEntry".
\remarks Always use EntryType() to get the right entry type.
```

<a id="sym-1817525"></a>

## FbxOperatorEntryView::FbxOperatorEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxoperatorentryview.h, строка 42 · prototype

```
FbxOperatorEntryView::FbxOperatorEntryView(FbxBindingTableEntry * pEntry,bool pAsSource,bool pCreate=false)
```

Комментарий исходника

```
Constructor.
\param pEntry           The binding table entry to create the entry view for.
\param pAsSource        \c true to create the entry view as source, \c false as destination.
\param pCreate          \c true to create the entry view, \c false otherwise.
```

<a id="sym-1817526"></a>

## FbxOperatorEntryView::~FbxOperatorEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxoperatorentryview.h, строка 45 · prototype

```
FbxOperatorEntryView::~FbxOperatorEntryView()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817527"></a>

## FbxOperatorEntryView::GetOperatorName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxoperatorentryview.h, строка 50 · prototype

```
const char * FbxOperatorEntryView::GetOperatorName() const
```

Комментарий исходника

```
Get the operator name from the binding entry.
  \return The operator name.
```

<a id="sym-1817528"></a>

## FbxOperatorEntryView::SetOperatorName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxoperatorentryview.h, строка 55 · prototype

```
void FbxOperatorEntryView::SetOperatorName(const char * pName)
```

Комментарий исходника

```
Set the operator name to the binding entry.
  \param pName The operator name to set.
```

<a id="sym-1817529"></a>

## FbxOperatorEntryView::EntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxoperatorentryview.h, строка 61 · prototype

```
const char * FbxOperatorEntryView::EntryType() const
```

Комментарий исходника

```
Get the entry type.
\return       Entry type as string "FbxOperatorEntry".
\remarks Always use EntryType() to get the right entry type.
```

<a id="sym-1817530"></a>

## FbxProceduralTexture::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxproceduraltexture.h, строка 29 · prototype

```
FbxProceduralTexture::FBXSDK_OBJECT_DECLARE(FbxProceduralTexture,FbxTexture)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817531"></a>

## FbxProceduralTexture::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxproceduraltexture.h, строка 43 · prototype

```
void FbxProceduralTexture::Reset()
```

Комментарий исходника

```
Resets the default procedural texture values.
```

<a id="sym-1817532"></a>

## FbxProceduralTexture::SetBlob

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxproceduraltexture.h, строка 55 · prototype

```
void FbxProceduralTexture::SetBlob(FbxBlob & pBlob)
```

Комментарий исходника

```
Sets the blob.
\param pBlob Blob containing information for the procedural texture
```

<a id="sym-1817533"></a>

## FbxProceduralTexture::GetBlob

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxproceduraltexture.h, строка 60 · prototype

```
FbxBlob FbxProceduralTexture::GetBlob() const
```

Комментарий исходника

```
Get the blob.
\return Blob containing information for the procedural texture
```

<a id="sym-1817534"></a>

## FbxProceduralTexture::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxproceduraltexture.h, строка 68 · prototype

```
FbxObject & FbxProceduralTexture::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817535"></a>

## FbxProceduralTexture::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxproceduraltexture.h, строка 70 · prototype

```
bool FbxProceduralTexture::operator ==(FbxProceduralTexture const & pTexture) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817536"></a>

## FbxProceduralTexture::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxproceduraltexture.h, строка 73 · prototype

```
void FbxProceduralTexture::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817537"></a>

## FbxProceduralTexture::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxproceduraltexture.h, строка 74 · prototype

```
void FbxProceduralTexture::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817538"></a>

## FbxProceduralTexture::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxproceduraltexture.h, строка 76 · prototype

```
void FbxProceduralTexture::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817539"></a>

## FbxPropertyEntryView::FbxPropertyEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxpropertyentryview.h, строка 57 · prototype

```
FbxPropertyEntryView::FbxPropertyEntryView(FbxBindingTableEntry * pEntry,bool pAsSource,bool pCreate=false)
```

Комментарий исходника

```
Constructor.
\param pEntry           The binding table entry to create the entry view for.
\param pAsSource        \c true to create the entry view as source, \c false as destination.
\param pCreate          \c true to create the entry view, \c false otherwise.
```

<a id="sym-1817540"></a>

## FbxPropertyEntryView::~FbxPropertyEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxpropertyentryview.h, строка 60 · prototype

```
FbxPropertyEntryView::~FbxPropertyEntryView()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817541"></a>

## FbxPropertyEntryView::GetProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxpropertyentryview.h, строка 66 · prototype

```
const char * FbxPropertyEntryView::GetProperty() const
```

Комментарий исходника

```
Get the property name from the binding entry.
  \return The property name.
```

<a id="sym-1817542"></a>

## FbxPropertyEntryView::SetProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxpropertyentryview.h, строка 71 · prototype

```
void FbxPropertyEntryView::SetProperty(const char * pPropertyName)
```

Комментарий исходника

```
Set the property name to the binding entry.
  \param pPropertyName The property name to set.
```

<a id="sym-1817543"></a>

## FbxPropertyEntryView::EntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxpropertyentryview.h, строка 77 · prototype

```
const char * FbxPropertyEntryView::EntryType() const
```

Комментарий исходника

```
Get the entry type.
\return       Entry type as string "FbxPropertyEntry".
\remarks Always use EntryType() to get the right entry type.
```

<a id="sym-1817544"></a>

## FbxSemanticEntryView::FbxSemanticEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsemanticentryview.h, строка 60 · prototype

```
FbxSemanticEntryView::FbxSemanticEntryView(FbxBindingTableEntry * pEntry,bool pAsSource,bool pCreate=false)
```

Комментарий исходника

```
Constructor.
\param pEntry           The binding table entry to create the entry view for.
\param pAsSource        \c true to create the entry view as source, \c false as destination.
\param pCreate          \c true to create the entry view, \c false otherwise.
```

<a id="sym-1817545"></a>

## FbxSemanticEntryView::~FbxSemanticEntryView

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsemanticentryview.h, строка 63 · prototype

```
FbxSemanticEntryView::~FbxSemanticEntryView()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817546"></a>

## FbxSemanticEntryView::SetSemantic

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsemanticentryview.h, строка 69 · prototype

```
void FbxSemanticEntryView::SetSemantic(const char * pSemantic)
```

Комментарий исходника

```
Set the semantic to the binding entry.
  \param pSemantic The semantic string to set.
```

<a id="sym-1817547"></a>

## FbxSemanticEntryView::GetSemantic

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsemanticentryview.h, строка 75 · prototype

```
FbxString FbxSemanticEntryView::GetSemantic(bool pAppendIndex=true) const
```

Комментарий исходника

```
Get the semantic from the binding entry.
  \param  pAppendIndex \c true if the returned semantic append a index, \c false otherwise.
  \return The semantic.
```

<a id="sym-1817548"></a>

## FbxSemanticEntryView::GetIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsemanticentryview.h, строка 80 · prototype

```
int FbxSemanticEntryView::GetIndex() const
```

Комментарий исходника

```
Get the semantic index suffix.
  \return Semantic index suffix.
```

<a id="sym-1817549"></a>

## FbxSemanticEntryView::EntryType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsemanticentryview.h, строка 86 · prototype

```
const char * FbxSemanticEntryView::EntryType() const
```

Комментарий исходника

```
Get the entry type.
\return       Entry type as string "FbxSemanticEntry".
\remarks Always use EntryType() to get the right entry type.
```

<a id="sym-1817550"></a>

## FbxSurfaceLambert::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacelambert.h, строка 27 · prototype

```
FbxSurfaceLambert::FBXSDK_OBJECT_DECLARE(FbxSurfaceLambert,FbxSurfaceMaterial)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817551"></a>

## FbxSurfaceLambert::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacelambert.h, строка 134 · prototype

```
void FbxSurfaceLambert::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817552"></a>

## FbxSurfaceLambert::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacelambert.h, строка 137 · prototype

```
void FbxSurfaceLambert::Init()
```

Комментарий исходника

```
Local
```

<a id="sym-1817553"></a>

## FbxSurfaceMaterial::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerial.h, строка 27 · prototype

```
FbxSurfaceMaterial::FBXSDK_OBJECT_DECLARE(FbxSurfaceMaterial,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817554"></a>

## FbxSurfaceMaterial::SetColorParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerial.h, строка 95 · prototype

```
bool FbxSurfaceMaterial::SetColorParameter(FbxProperty pProperty,FbxColor const & pColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817555"></a>

## FbxSurfaceMaterial::GetColorParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerial.h, строка 96 · prototype

```
bool FbxSurfaceMaterial::GetColorParameter(FbxProperty pProperty,FbxColor & pColor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817556"></a>

## FbxSurfaceMaterial::SetDoubleParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerial.h, строка 97 · prototype

```
bool FbxSurfaceMaterial::SetDoubleParameter(FbxProperty pProperty,double pDouble)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817557"></a>

## FbxSurfaceMaterial::GetDoubleParameter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerial.h, строка 98 · prototype

```
bool FbxSurfaceMaterial::GetDoubleParameter(FbxProperty pProperty,double pDouble) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817558"></a>

## FbxSurfaceMaterial::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerial.h, строка 100 · prototype

```
void FbxSurfaceMaterial::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817559"></a>

## FbxSurfaceMaterialUtils::GetPropertiesNames

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerialutils.h, строка 180 · prototype

```
bool FbxSurfaceMaterialUtils::GetPropertiesNames(FbxArray<FbxString * > & pPropertiesNames,const FbxSurfaceMaterial * pMaterial,int pImplementationId=0,int pBindingTableId=0)
```

Комментарий исходника

```
Fill an array with the name of all defined properties in the FbxSurfaceMaterial.

\param pPropertiesNames List of names of all the properties defined on the material.
\param pMaterial Material object to query.

\param pImplementationId If the \c pMaterial have some implementation definitions, this parameter specifies which one to use.
\param pBindingTableId  If the \c pMaterial have some implementation definitions, this parameter specifies which binding table in the
       implementation defintion to use.

\return \c true if the operation was successfull and \c false otherwise.

\remark The strings are allocated with FbxNew and must be deleted by the caller. Also, the \c pPropertiesNames array is not re-initialized
        before it is filled and, on error conditions, is left untouched.
\remark If an Implementation is defined, the returned names are retrieved from the Destination entries of the Binding table else,
        the names are simply the properties names.
```

<a id="sym-1817560"></a>

## FbxSurfaceMaterialUtils::GetProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerialutils.h, строка 193 · prototype

```
FbxProperty FbxSurfaceMaterialUtils::GetProperty(const char * pPropertyName,const FbxSurfaceMaterial * pMaterial,int pImplementationId=0,int pBindingTableId=0)
```

Комментарий исходника

```
Get the named property.

\param pPropertyName Name of the property to query (as returned by the GetPropertiesNames() function).
\param pMaterial Material object to query.

\param pImplementationId If the \c pMaterial have some implementation definitions, this parameter specifies which one to use.
\param pBindingTableId  If the \c pMaterial have some implementation definitions, this parameter specifies which binding table in the
       implementation defintion to use.

\remark The returned property must always be tested for its validity before using it.
```

<a id="sym-1817561"></a>

## FbxSurfaceMaterialUtils::GetImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerialutils.h, строка 203 · prototype

```
const FbxImplementation * FbxSurfaceMaterialUtils::GetImplementation(const FbxSurfaceMaterial * pMaterial,int pImplementationId=0)
```

Комментарий исходника

```
Get an implementation object from the material.

\param pMaterial Material object to query.
\param pImplementationId If the \c pMaterial have some implementation definitions, this parameter specifies which one to use.

\return Either the DefaultImplementation, the one specified by the \c pImplementationId index or null if none are present.
\remark The DefaultImplementation is returned \b only if no other implementations are connected to the material.
```

<a id="sym-1817562"></a>

## FbxSurfaceMaterialUtils::CreateShaderMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerialutils.h, строка 223 · prototype

```
FbxSurfaceMaterial * FbxSurfaceMaterialUtils::CreateShaderMaterial(FbxScene * pScene,const char * pName,const char * pShadingLanguage,const char * pShadingLanguageVersion,const char * pShadingRenderAPI,const char * pShadingRenderAPIVersion,const char * pImplementation=nullptr)
```

Комментарий исходника

```
Create an empty Shader defintion.
This function can be the starting point to define a Shader material.

\param pScene Scene containing the newly allocated objects.
\param pName Name of the material.
\param pShadingLanguage Either one of the FBXSDK_SHADING_LANGUAGE_??? macros or a custom name.
\param pShadingLanguageVersion The shader language version.
\param pShadingRenderAPI Either one of the FBXSDK_RENDERING_API_??? macros or a custom name.
\param pShadingRenderAPIVersion The shader render API version.
\param pImplementation Either one of the FBXSDK_IMPLEMENTATION_??? macros or a custom name.

\return The allocated FbxSusrfaceMaterial object with empty implementation and binding table already connected.
\remark Using a custom name for any of the parameters may cause applications to not understand the material
        definition.
\remark If an error occurs at any step during the creation, the memory is cleared and the function returns null.
\remark Once the FbxSurfaceMaterial is created the client has to manually add the properties to it using the 
        AddPropery() function.
```

<a id="sym-1817563"></a>

## FbxSurfaceMaterialUtils::AddProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerialutils.h, строка 241 · prototype

```
FbxProperty FbxSurfaceMaterialUtils::AddProperty(FbxSurfaceMaterial * pMaterial,const char * pPropertyName,const char * pShaderParam,const FbxDataType & pDataType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817564"></a>

## FbxSurfaceMaterialUtils::GetTable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacematerialutils.h, строка 244 · prototype

```
const FbxBindingTable * FbxSurfaceMaterialUtils::GetTable(const FbxImplementation * pImpl,int pTableId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817565"></a>

## FbxSurfacePhong::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacephong.h, строка 27 · prototype

```
FbxSurfacePhong::FBXSDK_OBJECT_DECLARE(FbxSurfacePhong,FbxSurfaceLambert)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817566"></a>

## FbxSurfacePhong::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacephong.h, строка 83 · prototype

```
void FbxSurfacePhong::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817567"></a>

## FbxSurfacePhong::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxsurfacephong.h, строка 86 · prototype

```
void FbxSurfacePhong::Init()
```

Комментарий исходника

```
Local
```

<a id="sym-1817568"></a>

## FbxTexture::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 28 · prototype

```
FbxTexture::FBXSDK_OBJECT_DECLARE(FbxTexture,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817569"></a>

## FbxTexture::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 209 · prototype

```
void FbxTexture::Reset()
```

Комментарий исходника

```
Resets the default texture values.
```

<a id="sym-1817570"></a>

## FbxTexture::SetSwapUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 215 · prototype

```
void FbxTexture::SetSwapUV(bool pSwapUV)
```

Комментарий исходника

```
Sets the swap UV flag.
\param pSwapUV      Set to \c true if the swap UV flag is enabled.
\remarks            If the swap UV flag is enabled, the texture's width and height are swapped.
```

<a id="sym-1817571"></a>

## FbxTexture::GetSwapUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 221 · prototype

```
bool FbxTexture::GetSwapUV() const
```

Комментарий исходника

```
Returns the swap UV flag.
\return             \c True if the swap UV flag is enabled.
\remarks            If the swap UV flag is enabled, the texture's width and height are swapped.
```

<a id="sym-1817572"></a>

## FbxTexture::SetPremultiplyAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 227 · prototype

```
void FbxTexture::SetPremultiplyAlpha(bool pPremultiplyAlpha)
```

Комментарий исходника

```
Sets the PremultiplyAlpha flag.
\param pPremultiplyAlpha       Set to \c true if the method of storing alpha is PremultiplyAlpha.
\remarks                        If PremultiplyAlpha flag is true, the R, G, and B components you store have already been multiplied in with the alpha.
```

<a id="sym-1817573"></a>

## FbxTexture::GetPremultiplyAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 233 · prototype

```
bool FbxTexture::GetPremultiplyAlpha() const
```

Комментарий исходника

```
Returns the PremultiplyAlpha flag.
\return             \c True if the method of storing alpha is PremultiplyAlpha.
\remarks            If PremultiplyAlpha flag is true, the R, G, and B components you store have already been multiplied in with the alpha.
```

<a id="sym-1817574"></a>

## FbxTexture::SetAlphaSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 247 · prototype

```
void FbxTexture::SetAlphaSource(EAlphaSource pAlphaSource)
```

Комментарий исходника

```
Sets the alpha source.
\param pAlphaSource The alpha source identifier.
```

<a id="sym-1817575"></a>

## FbxTexture::GetAlphaSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 252 · prototype

```
EAlphaSource FbxTexture::GetAlphaSource() const
```

Комментарий исходника

```
Returns the alpha source.
\return             The alpha source identifier for this texture.
```

<a id="sym-1817576"></a>

## FbxTexture::SetCropping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 263 · prototype

```
void FbxTexture::SetCropping(int pLeft,int pTop,int pRight,int pBottom)
```

Комментарий исходника

```
Sets cropping.
\param pLeft        Left cropping value.
\param pTop         Top cropping value.
\param pRight       Right cropping value.
\param pBottom      Bottom cropping value.
\remarks            The defined rectangle is not checked for invalid values.
                    The caller must verify that the rectangle
                    is meaningful for this texture.
```

<a id="sym-1817577"></a>

## FbxTexture::GetCroppingLeft

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 268 · prototype

```
int FbxTexture::GetCroppingLeft() const
```

Комментарий исходника

```
Returns left cropping.
\return             The left side of the cropping rectangle.
```

<a id="sym-1817578"></a>

## FbxTexture::GetCroppingTop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 273 · prototype

```
int FbxTexture::GetCroppingTop() const
```

Комментарий исходника

```
Returns top cropping.
\return             The top side of the cropping rectangle.
```

<a id="sym-1817579"></a>

## FbxTexture::GetCroppingRight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 278 · prototype

```
int FbxTexture::GetCroppingRight() const
```

Комментарий исходника

```
Returns right cropping.
\return             The right side of the cropping rectangle.
```

<a id="sym-1817580"></a>

## FbxTexture::GetCroppingBottom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 283 · prototype

```
int FbxTexture::GetCroppingBottom() const
```

Комментарий исходника

```
Returns bottom cropping.
\return             The bottom side of the cropping rectangle.
```

<a id="sym-1817581"></a>

## FbxTexture::SetMappingType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 302 · prototype

```
void FbxTexture::SetMappingType(EMappingType pMappingType)
```

Комментарий исходника

```
Sets the mapping type.
\param pMappingType The mapping type identifier.
```

<a id="sym-1817582"></a>

## FbxTexture::GetMappingType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 307 · prototype

```
EMappingType FbxTexture::GetMappingType() const
```

Комментарий исходника

```
Returns the mapping type.
\return             The mapping type identifier.
```

<a id="sym-1817583"></a>

## FbxTexture::SetPlanarMappingNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 321 · prototype

```
void FbxTexture::SetPlanarMappingNormal(EPlanarMappingNormal pPlanarMappingNormal)
```

Комментарий исходника

```
Sets the normal orientations for planar mapping.
\param pPlanarMappingNormal The identifier for planar mapping normal orientation.
```

<a id="sym-1817584"></a>

## FbxTexture::GetPlanarMappingNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 326 · prototype

```
EPlanarMappingNormal FbxTexture::GetPlanarMappingNormal() const
```

Комментарий исходника

```
Returns the normal orientations for planar mapping.
\return                     The identifier for planar mapping normal orientation.
```

<a id="sym-1817585"></a>

## FbxTexture::SetTextureUse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 343 · prototype

```
void FbxTexture::SetTextureUse(ETextureUse pTextureUse)
```

Комментарий исходника

```
Sets the texture use.
\param pTextureUse          The texture use identifier.
```

<a id="sym-1817586"></a>

## FbxTexture::GetTextureUse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 348 · prototype

```
ETextureUse FbxTexture::GetTextureUse() const
```

Комментарий исходника

```
Returns the texture use.
\return                     The texture use identifier.
```

<a id="sym-1817587"></a>

## FbxTexture::SetWrapMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 355 · prototype

```
void FbxTexture::SetWrapMode(EWrapMode pWrapU,EWrapMode pWrapV)
```

Комментарий исходника

```
Sets the U and V wrap mode.
\param pWrapU               Wrap mode identifier.
\param pWrapV               Wrap mode identifier.
```

<a id="sym-1817588"></a>

## FbxTexture::GetWrapModeU

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 360 · prototype

```
EWrapMode FbxTexture::GetWrapModeU() const
```

Комментарий исходника

```
Returns the U wrap mode.
\return                     U wrap mode identifier.
```

<a id="sym-1817589"></a>

## FbxTexture::GetWrapModeV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 365 · prototype

```
EWrapMode FbxTexture::GetWrapModeV() const
```

Комментарий исходника

```
Returns the V wrap mode.
\return                     V wrap mode identifier.
```

<a id="sym-1817590"></a>

## FbxTexture::SetBlendMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 371 · prototype

```
void FbxTexture::SetBlendMode(EBlendMode pBlendMode)
```

Комментарий исходника

```
Sets the blend mode.
\param pBlendMode           Blend mode identifier.
```

<a id="sym-1817591"></a>

## FbxTexture::GetBlendMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 376 · prototype

```
EBlendMode FbxTexture::GetBlendMode() const
```

Комментарий исходника

```
Returns the blend mode.
\return                     Blend mode identifier.
```

<a id="sym-1817592"></a>

## FbxTexture::SetDefaultT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 395 · function

```
void FbxTexture::SetDefaultT(const FbxVector4 & pT)
```

Передаёт управление Translation.Set с аргументами  pT . Сам вызов записан как отдельная инструкция.

AST · строки 395–395

```
395 Вызывает Translation.Set( pT )
```

<a id="sym-1817593"></a>

## FbxTexture::GetDefaultT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 407 · prototype

```
FbxVector4 & FbxTexture::GetDefaultT(FbxVector4 & pT) const
```

Комментарий исходника

```
Returns the default translation vector. 
\param pT           The first element is the U translation applied to 
                    the texture. A displacement of one unit is equal to the texture
                    width after the U scaling is applied. The second element is the
                    V translation applied to the texture. A displacement of one unit is 
                    equal to the texture height after the V scaling is applied.
                    The third and fourth elements have no effect on texture 
                    translation.
\return             The input parameter completed with appropriate data.
```

<a id="sym-1817594"></a>

## FbxTexture::SetDefaultR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 417 · function

```
void FbxTexture::SetDefaultR(const FbxVector4 & pR)
```

AST · строки 417–417

```
417 Вызывает Rotation.Set( FbxDouble3(pR[0],pR[1],pR[2]) )
```

<a id="sym-1817595"></a>

## FbxTexture::GetDefaultR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 428 · prototype

```
FbxVector4 & FbxTexture::GetDefaultR(FbxVector4 & pR) const
```

Комментарий исходника

```
Returns the default rotation vector. 
\param pR           First element is the texture rotation around the 
                    U axis in degrees. Second element is the texture rotation 
                    around the V axis in degrees. Third element is the texture 
                    rotation around the W axis in degrees.
\return             Input parameter filled with appropriate data.
\remarks            The W axis is oriented towards the result of the 
                    vector product of the U axis and V axis i.e. W = U x V.
```

<a id="sym-1817596"></a>

## FbxTexture::SetDefaultS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 437 · function

```
void FbxTexture::SetDefaultS(const FbxVector4 & pS)
```

AST · строки 437–437

```
437 Вызывает Scaling.Set( FbxDouble3(pS[0],pS[1],pS[2]) )
```

<a id="sym-1817597"></a>

## FbxTexture::GetDefaultS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 446 · prototype

```
FbxVector4 & FbxTexture::GetDefaultS(FbxVector4 & pS) const
```

Комментарий исходника

```
Returns the default scale vector. 
\param pS           The first element is scale applied to the texture width. 
                    The second element is scale applied to the texture height. The third 
                    and fourth elements have no effect on the texture. 
\remarks            A scale value less than 1 stretches the texture.
                    A scale value greater than 1 compresses the texture.
```

<a id="sym-1817598"></a>

## FbxTexture::SetDefaultAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 458 · prototype

```
void FbxTexture::SetDefaultAlpha(double pAlpha)
```

Комментарий исходника

```
Sets the default alpha.
\param pAlpha       A value on a scale from 0 to 1, with 0 being transparent.
```

<a id="sym-1817599"></a>

## FbxTexture::GetDefaultAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 463 · prototype

```
double FbxTexture::GetDefaultAlpha() const
```

Комментарий исходника

```
Returns the default alpha.
\return             A value on a scale from 0 to 1, with 0 being transparent.
```

<a id="sym-1817600"></a>

## FbxTexture::SetTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 481 · prototype

```
void FbxTexture::SetTranslation(double pU,double pV)
```

Комментарий исходника

```
Sets translation.
\param pU       Horizontal translation applied to a texture. A displacement 
                of one unit is equal to the texture's width after applying U scaling.
\param pV       Vertical translation applied to a texture. A displacement 
                of one unit is equal to the texture's height after applying V scaling.
```

<a id="sym-1817601"></a>

## FbxTexture::GetTranslationU

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 487 · prototype

```
double FbxTexture::GetTranslationU() const
```

Комментарий исходника

```
Returns translation applied to the texture width.
\remarks        A displacement of one unit is equal to the texture's width 
                after applying U scaling.
```

<a id="sym-1817602"></a>

## FbxTexture::GetTranslationV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 493 · prototype

```
double FbxTexture::GetTranslationV() const
```

Комментарий исходника

```
Returns translation applied to the texture height.
\remarks        A displacement of one unit is equal to the texture's height 
                after applying V scaling.
```

<a id="sym-1817603"></a>

## FbxTexture::SetRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 502 · prototype

```
void FbxTexture::SetRotation(double pU,double pV,double pW=0.0)
```

Комментарий исходника

```
Sets rotation.
\param pU       Texture rotation around the U axis in degrees.
\param pV       Texture rotation around the V axis in degrees.
\param pW       Texture rotation around the W axis in degrees.
\remarks        The W axis is oriented toward the result of the vector product of 
                the U and V axes that is W = U x V.
```

<a id="sym-1817604"></a>

## FbxTexture::GetRotationU

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 505 · prototype

```
double FbxTexture::GetRotationU() const
```

Комментарий исходника

```
! Returns the texture rotation around the U axis in degrees.
```

<a id="sym-1817605"></a>

## FbxTexture::GetRotationV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 508 · prototype

```
double FbxTexture::GetRotationV() const
```

Комментарий исходника

```
! Returns the texture rotation around the V axis in degrees.
```

<a id="sym-1817606"></a>

## FbxTexture::GetRotationW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 511 · prototype

```
double FbxTexture::GetRotationW() const
```

Комментарий исходника

```
! Returns the texture rotation around the W axis in degrees.
```

<a id="sym-1817607"></a>

## FbxTexture::SetScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 519 · prototype

```
void FbxTexture::SetScale(double pU,double pV)
```

Комментарий исходника

```
Sets scale.
\param pU       Scale applied to the texture width. 
\param pV       Scale applied to the texture height. 
\remarks        A scale value less than 1 stretches the texture.
                A scale value greater than 1 compresses the texture.
```

<a id="sym-1817608"></a>

## FbxTexture::GetScaleU

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 525 · prototype

```
double FbxTexture::GetScaleU() const
```

Комментарий исходника

```
Returns scale applied to the texture width. 
\remarks        A scale value less than 1 stretches the texture.
                A scale value greater than 1 compresses the texture.
```

<a id="sym-1817609"></a>

## FbxTexture::GetScaleV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 531 · prototype

```
double FbxTexture::GetScaleV() const
```

Комментарий исходника

```
Returns scale applied to the texture height. 
\remarks        A scale value less than 1 stretches the texture.
                A scale value greater than 1 compresses the texture.
```

<a id="sym-1817610"></a>

## FbxTexture::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 538 · prototype

```
FbxObject & FbxTexture::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817611"></a>

## FbxTexture::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 540 · prototype

```
bool FbxTexture::operator ==(FbxTexture const & pTexture) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817612"></a>

## FbxTexture::SetUVTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 542 · prototype

```
void FbxTexture::SetUVTranslation(FbxVector2 & pT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817613"></a>

## FbxTexture::GetUVTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 543 · prototype

```
FbxVector2 & FbxTexture::GetUVTranslation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817614"></a>

## FbxTexture::SetUVScaling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 544 · prototype

```
void FbxTexture::SetUVScaling(FbxVector2 & pS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817615"></a>

## FbxTexture::GetUVScaling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 545 · prototype

```
FbxVector2 & FbxTexture::GetUVScaling()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817616"></a>

## FbxTexture::GetTextureType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 547 · prototype

```
FbxString FbxTexture::GetTextureType()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817617"></a>

## FbxTexture::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 550 · prototype

```
void FbxTexture::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817618"></a>

## FbxTexture::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 551 · prototype

```
void FbxTexture::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817619"></a>

## FbxTexture::PropertyNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 553 · prototype

```
bool FbxTexture::PropertyNotify(EPropertyNotifyType pType,FbxProperty & pProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817620"></a>

## FbxTexture::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 555 · prototype

```
void FbxTexture::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817621"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 570 · function

```
EFbxType FbxTypeOf(const FbxTexture::EUnifiedMappingType &)
```

AST · строки 570–570

```
570 Возвращает eFbxEnum
```

<a id="sym-1817622"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 571 · function

```
EFbxType FbxTypeOf(const FbxTexture::ETextureUse6 &)
```

AST · строки 571–571

```
571 Возвращает eFbxEnum
```

<a id="sym-1817623"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 572 · function

```
EFbxType FbxTypeOf(const FbxTexture::EWrapMode &)
```

AST · строки 572–572

```
572 Возвращает eFbxEnum
```

<a id="sym-1817624"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/shading/fbxtexture.h, строка 573 · function

```
EFbxType FbxTypeOf(const FbxTexture::EBlendMode &)
```

AST · строки 573–573

```
573 Возвращает eFbxEnum
```

<a id="sym-1817625"></a>

## FbxCloneManager::CloneSetElement::CloneSetElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 84 · prototype

```
FbxCloneManager::CloneSetElement::CloneSetElement(int pSrcPolicy=0,int pExternalDstPolicy=0,FbxObject::ECloneType pCloneType=FbxObject::eReferenceClone)
```

Комментарий исходника

```
Constructor.
\param pSrcPolicy Specify how to handle source connections. Valid values are 0, sConnectToOriginal,
                  sConnectToClone or sConnectToOriginal|sConnectToClone.
\param pExternalDstPolicy Specify how to handle destination connections to objects NOT in
                          the clone set. Valid values are 0 or sConnectToOriginal.
\param pCloneType Specify the type of cloning. FbxObject::Clone uses the same parameter.
```

<a id="sym-1817626"></a>

## FbxCloneManager::FbxCloneManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 122 · prototype

```
FbxCloneManager::FbxCloneManager()
```

Комментарий исходника

```
Constructor
```

<a id="sym-1817627"></a>

## FbxCloneManager::~FbxCloneManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 126 · prototype

```
FbxCloneManager::~FbxCloneManager()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1817628"></a>

## FbxCloneManager::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 195 · prototype

```
FbxObject * FbxCloneManager::Clone(const FbxObject * pObject,FbxObject * pContainer=NULL)
```

Комментарий исходника

```
This function simplifies the process of cloning one object and all its depedency graph by automatically preparing
the CloneSet and calling the Clone method using the code below.

\code
FbxCloneManager                  cloneManager;
FbxCloneManager::CloneSet        cloneSet;
FbxCloneManager::CloneSetElement defaultCloneOptions(FbxCloneManager::sConnectToClone,
                                                     FbxCloneManager::sConnectToOriginal, 
                                                     FbxObject::eDeepClone);
FbxObject* lReturnObj = (FbxObject*)pObject;

cloneManager.AddDependents(cloneSet, pObject, defaultCloneOptions, FbxCriteria::ObjectType(FbxObject::ClassId));    
cloneSet.Insert((FbxObject*)pObject, defaultCloneOptions); 

// collect all the FbxCharacters, if any (these are indirect dependencies not visible by the AddDependents recursion)
FbxArray<FbxObject*> lExtras;
FbxCloneManager::CloneSet::RecordType* lIterator = cloneSet.Minimum();
while( lIterator )
{
    FbxObject* lObj = lIterator->GetKey();
    cloneManager.LookForIndirectDependent(lObj, cloneSet, lExtras);
    lIterator = lIterator->Successor();
}

// and add them to cloneSet
for (int i = 0, c = lExtras.GetCount(); i < c; i++)
{
    FbxObject* lObj = lExtras[i];
    cloneManager.AddDependents(cloneSet, lObj, defaultCloneOptions);
    cloneSet.Insert(lObj, defaultCloneOptions); 
}

// clone everything
if (cloneManager.Clone(cloneSet, pContainer))
{
    // get the clone of pObject
    CloneSet::RecordType* lIterator = cloneSet.Find((FbxObject* const)pObject);
    if( lIterator )
    {
        lReturnObj = lIterator->GetValue().mObjectClone;
    }    
}
return lReturnObj;
\endcode

\param pObject Object to clone.
\param pContainer This object (typically a scene or document) will contain the new clones.
\return The clone of \e pObject if all its depedency graph have been cloned successfully, NULL otherwise.
\remark It is advised not to use an FbxNode object for \e pContainer to group the cloned dependency graph. 
        Some objects of the FBX SDK are not meant to be connected to FbxNode objects and if they are, the final scene 
        will not comply to the FBX standard and its behavior cannot be guaranteed.
\remark If \e pContainer is left \c NULL the cloned objects only exists in the FbxSdkManager and need to be 
        manually connected to the scene in order to be saved to disk.

Example:
\code
    FbxObject* lObj2BCloned = ...
    FbxNode* myNewParent = FbxNode::Create(lNewScene, "Clone");
    lNewScene->GetRootNode()->AddChild(lN);

    FbxCloneManager cloneManager;
    FbxNode *lClone = (FbxNode*)cloneManager.Clone(lObj2BCloned);

    // make sure the cloned object is connected to the scene
    lClone->ConnectDstObject(lNewScene);
\endcode
```

<a id="sym-1817629"></a>

## FbxCloneManager::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 224 · prototype

```
bool FbxCloneManager::Clone(CloneSet & pSet,FbxObject * pContainer=NULL) const
```

Комментарий исходника

```
Clone all objects in the set using the given policies for duplication
of connections. Each CloneSetElement in the set will have its mObjectClone
pointer set to the newly created clone. The following code shows how to access the cloned objects:

\code
    if (cloneManager.Clone(cloneSet, pContainer))
    {
        // access the clones
        FbxCloneManager::CloneSet::RecordType* lIterator = cloneSet.Minimum();
        while( lIterator )
        {
            FbxObject* lOriginalObject = lIterator->GetKey();
            FbxObject* lClonedObject   = lIterator->GetValue().mObjectClone;
            lIterator = lIterator->Successor();
        }
    }
\endcode

\param pSet Set of objects to clone
\param pContainer This object (typically a scene or document) will contain the new clones
\return true if all objects were cloned, false otherwise.
\remark It is advised not to use an FbxNode object for \e pContainer to group the cloned dependency graph. 
        Some objects of the FBX SDK are not meant to be connected to FbxNode objects and if they are, the final scene 
        will not comply to the FBX standard and its behavior cannot be guaranteed.
\remark If \e pContainer is left \c NULL the cloned objects only exists in the FbxSdkManager and need to be 
        manually connected to the scene in order to be saved to disk.
```

<a id="sym-1817630"></a>

## FbxCloneManager::AddDependents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 252 · prototype

```
void FbxCloneManager::AddDependents(CloneSet & pSet,const FbxObject * pObject,const CloneSetElement & pCloneOptions=CloneSetElement (),FbxCriteria pTypes=FbxCriteria::ObjectType (FbxObject::ClassId),int pDepth=sMaximumCloneDepth) const
```

Комментарий исходника

```
Add all dependents of the given object to the CloneSet.
Dependents of items already in the set are ignored to prevent
infinite recursion on cyclic dependencies.
\param pSet The set to add items.
\param pObject Object to add dependents to
\param pCloneOptions  
\param pTypes Types of dependent objects to consider
\param pDepth Maximum recursive depth. Valid range is [0,sMaximumCloneDepth]

The following example shows how to perform multiple calls to AddDependents() to collect several
subgraphs to be cloned:
\code
        FbxObject* lRoot = ...           // initialized with the root of the graph to be cloned
        FbxCharacter* lCharacter = ...   // points to the FbxCharacter driving the character defined by "lRoot" graph

        FbxCloneManager                  cloneManager;
        FbxCloneManager::CloneSet        cloneSet;

        cloneManager.AddDependents(cloneSet, lRoot);
        cloneSet.Insert(lRoot, defaultCloneOptions); 

        cloneManager.AddDependents(cloneSet, lCharacter);
        cloneSet.Insert(lCharacter, defaultCloneOptions); 

\endcode
```

<a id="sym-1817631"></a>

## FbxCloneManager::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 262 · prototype

```
FbxObject * FbxCloneManager::Clone(const FbxObject * pObject,CloneSet * pSet,FbxObject * pContainer=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817632"></a>

## FbxCloneManager::ReAssignLayerElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 267 · prototype

```
bool FbxCloneManager::ReAssignLayerElements(FbxCloneManager::CloneSet::RecordType * pIterator,const FbxCloneManager::CloneSet & pSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817633"></a>

## FbxCloneManager::CloneConnections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 268 · prototype

```
bool FbxCloneManager::CloneConnections(CloneSet::RecordType * pIterator,const CloneSet & pSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817634"></a>

## FbxCloneManager::CheckIfCloneOnSameScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 269 · prototype

```
bool FbxCloneManager::CheckIfCloneOnSameScene(const FbxObject * pObject,FbxObject * pContainer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817635"></a>

## FbxCloneManager::LookForIndirectDependent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 271 · prototype

```
void FbxCloneManager::LookForIndirectDependent(const FbxObject * pObject,CloneSet & pSet,FbxArray<FbxObject * > & lIndirectDepend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817636"></a>

## FbxCloneManager::NeedToBeExcluded

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxclonemanager.h, строка 272 · prototype

```
bool FbxCloneManager::NeedToBeExcluded(FbxObject * lObj) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817637"></a>

## FbxDeformationsEvaluator::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxdeformationsevaluator.h, строка 37 · prototype

```
bool FbxDeformationsEvaluator::Init(const FbxNode * pNode,const FbxMesh * pMesh)
```

Комментарий исходника

```
Configure this object to process the given mesh.
\param pNode Node object owner of the mesh.
\param pMesh Processed object.
\return \c true if \e pMesh is connected to \e pNode and the internal data allocation succeeded.
```

<a id="sym-1817638"></a>

## FbxDeformationsEvaluator::ComputeShapeDeformation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxdeformationsevaluator.h, строка 44 · prototype

```
bool FbxDeformationsEvaluator::ComputeShapeDeformation(FbxVector4 * pVertexArray,const FbxTime & pTime)
```

Комментарий исходника

```
If this object is properly configured, evaluates the shape deformation of the mesh at the given time.
\param pVertexArray The result of the evaluation.
\param pTime        Current time of the evaluation.
\return \c true if the function completed successfully and \c false in case of errors.
\remarks \e pVertexArray must be allocated and be of size: \e mMesh->GetControlPointCount().
```

<a id="sym-1817639"></a>

## FbxDeformationsEvaluator::ComputeSkinDeformation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxdeformationsevaluator.h, строка 53 · prototype

```
bool FbxDeformationsEvaluator::ComputeSkinDeformation(FbxVector4 * pVertexArray,const FbxTime & pTime,FbxAMatrix * pGX=NULL,const FbxPose * pPose=NULL)
```

Комментарий исходника

```
If this object is properly configured, evaluates the skin deformation of the received mesh at the given time.
\param pVertexArray The result of the evaluation.
\param pTime        Current time of the evaluation.
\param pGX          Local to World matrix to express the returned vertices in World space.
\param pPose        If defined, use the pose to evaluate the current transform.
\return \c true if the function completed successfully and \c false in case of errors.
\remarks \e pVertexArray must be allocated and be of size: \e mMesh->GetControlPointCount().
```

<a id="sym-1817640"></a>

## FbxDeformationsEvaluator::FbxDeformationsEvaluator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxdeformationsevaluator.h, строка 59 · prototype

```
FbxDeformationsEvaluator::FbxDeformationsEvaluator()
```

Вхождение вызова · строки 59–59

```
59 В теле другой функции вызывается FbxDeformationsEvaluator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817641"></a>

## FbxDeformationsEvaluator::~FbxDeformationsEvaluator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxdeformationsevaluator.h, строка 60 · prototype

```
FbxDeformationsEvaluator::~FbxDeformationsEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817642"></a>

## FbxDeformationsEvaluator::ComputeClusterDeformation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxdeformationsevaluator.h, строка 63 · prototype

```
void FbxDeformationsEvaluator::ComputeClusterDeformation(FbxVector4 * pVertexArray,const FbxTime & pTime,const FbxAMatrix & pGX,FbxCluster * pCluster,FbxAMatrix & pVertexTransformMatrix,const FbxPose * pPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817643"></a>

## FbxDeformationsEvaluator::ComputeLinearDeformation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxdeformationsevaluator.h, строка 64 · prototype

```
void FbxDeformationsEvaluator::ComputeLinearDeformation(FbxVector4 * pVertexArray,const FbxTime & pTime,const FbxAMatrix & pGX,const FbxPose * pPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817644"></a>

## FbxDeformationsEvaluator::ComputeDualQuaternionDeformation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxdeformationsevaluator.h, строка 65 · prototype

```
void FbxDeformationsEvaluator::ComputeDualQuaternionDeformation(FbxVector4 * pVertexArray,const FbxTime & pTime,const FbxAMatrix & pGX,const FbxPose * pPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817645"></a>

## FbxDeformationsEvaluator::Cleanup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxdeformationsevaluator.h, строка 66 · prototype

```
void FbxDeformationsEvaluator::Cleanup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817646"></a>

## FbxEmbeddedFilesAccumulator::PropertyUrlIndex::PropertyUrlIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxembeddedfilesaccumulator.h, строка 43 · function

```
FbxEmbeddedFilesAccumulator::PropertyUrlIndex::PropertyUrlIndex()
```

AST · строки 43–45

```
43 Инициализирует — : mIndex(0)
44 Пустое тело функции.
```

<a id="sym-1817647"></a>

## FbxEmbeddedFilesAccumulator::PropertyUrlIndex::PropertyUrlIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxembeddedfilesaccumulator.h, строка 47 · function

```
FbxEmbeddedFilesAccumulator::PropertyUrlIndex::PropertyUrlIndex(const FbxString & pUrl,int pIndex)
```

AST · строки 47–51

```
48 Инициализирует — : mPropName(pUrl) , mIndex(pIndex)
50 Пустое тело функции.
```

<a id="sym-1817648"></a>

## FbxEmbeddedFilesAccumulator::FbxPropertyUrlIndexCompare::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxembeddedfilesaccumulator.h, строка 57 · function

```
int FbxEmbeddedFilesAccumulator::FbxPropertyUrlIndexCompare::operator ()(const PropertyUrlIndex & pKeyA,const PropertyUrlIndex & pKeyB) const
```

AST · строки 57–64

```
59 Если ( pKeyA.mPropName < pKeyB.mPropName )
59   Возвращает -1
60 Если ( pKeyB.mPropName < pKeyA.mPropName )
60   Возвращает 1
61 Если ( pKeyA.mIndex < pKeyB.mIndex )
61   Возвращает -1
62 Если ( pKeyB.mIndex < pKeyA.mIndex )
62   Возвращает 1
63 Возвращает 0
```

<a id="sym-1817649"></a>

## FbxEmbeddedFilesAccumulator::FbxEmbeddedFilesAccumulator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxembeddedfilesaccumulator.h, строка 100 · prototype

```
FbxEmbeddedFilesAccumulator::FbxEmbeddedFilesAccumulator(FbxManager & pManager,const char * pName,FbxSet<FbxString> & pPropertyFilter)
```

Комментарий исходника

```
Constructor.
The name is not important.
The property filter is a list of strings, property names, which are automatically ignored when
encountered. Property names must be the full hierarchical property name (ie: parent|child|child).

\param pManager           Reference to the SDK manager.
\param pName              Name of this object.
\param pPropertyFilter    Reference to the property filter.
```

<a id="sym-1817650"></a>

## FbxEmbeddedFilesAccumulator::~FbxEmbeddedFilesAccumulator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxembeddedfilesaccumulator.h, строка 101 · prototype

```
FbxEmbeddedFilesAccumulator::~FbxEmbeddedFilesAccumulator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817651"></a>

## FbxEmbeddedFilesAccumulator::internal_ProcessObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxembeddedfilesaccumulator.h, строка 108 · prototype

```
bool FbxEmbeddedFilesAccumulator::internal_ProcessObject(FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817652"></a>

## FbxGeometryConverter::Triangulate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 53 · prototype

```
bool FbxGeometryConverter::Triangulate(FbxScene * pScene,bool pReplace,bool pLegacy=false)
```

Комментарий исходника

```
Triangulate all node attributes in the scene that can be triangulated.
\param pScene The scene to iterate through to triangulate meshes.
\param pReplace If \c true, replace the original meshes with the new triangulated meshes on all the nodes, and delete the original meshes. Otherwise, original meshes are left untouched.
\param pLegacy If \c true, use legacy triangulation method that does not support holes in geometry. Provided for backward compatibility.
\return \c true if all node attributes that can be triangulated were triangulated successfully.
\remark The function will still iterate through all meshes regardless if one fails to triangulate, but will return false in that case. This function
currently only supports node attribute of type eMesh, ePatch, eNurbs or eNurbsSurface.
```

<a id="sym-1817653"></a>

## FbxGeometryConverter::Triangulate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 63 · prototype

```
FbxNodeAttribute * FbxGeometryConverter::Triangulate(FbxNodeAttribute * pNodeAttribute,bool pReplace,bool pLegacy=false)
```

Комментарий исходника

```
Triangulate a node attribute, if supported, and preserve the skins and shapes animation channels.
\param pNodeAttribute Pointer to the node containing the geometry to triangulate.
\param pReplace If \c true, replace the original geometry with the new triangulated geometry on the nodes, and delete the original geometry.
                Otherwise, the original geometry is left untouched, the new one is added to the nodes, and becomes the default one.
\param pLegacy If \c true, use legacy triangulation method that does not support holes in geometry. Provided for backward compatibility.
\return The newly created node attribute if successful, otherwise NULL. If node attribute type is not supported by triangulation, it returns the original node attribute.
\remark This function currently only supports node attribute of type eMesh, ePatch, eNurbs or eNurbsSurface. If the node attribute does not support triangulation,
or if it is already triangulated, this function will return pNodeAttribute.
```

<a id="sym-1817654"></a>

## FbxGeometryConverter::ComputeGeometryControlPointsWeightedMapping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 72 · prototype

```
bool FbxGeometryConverter::ComputeGeometryControlPointsWeightedMapping(FbxGeometry * pSrcGeom,FbxGeometry * pDstGeom,FbxWeightedMapping * pSrcToDstWeightedMapping,bool pSwapUV=false)
```

Комментарий исходника

```
Compute a "vertex-correspondence" table that helps passing from source to destination geometry.
\param pSrcGeom Pointer to the source geometry.
\param pDstGeom Pointer to the destination geometry.
\param pSrcToDstWeightedMapping Pointer to the weighted mapping table.
\param pSwapUV Set to \c true to swap UVs.
\return \c true on success, \c false if the function fails to compute the correspondence.
\remark Skins and shapes are also converted to fit the alternate geometry.
```

<a id="sym-1817655"></a>

## FbxGeometryConverter::ConvertPatchToNurbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 84 · prototype

```
FbxNurbs * FbxGeometryConverter::ConvertPatchToNurbs(FbxPatch * pPatch)
```

Комментарий исходника

```
Convert from patch to nurb.
\param pPatch     Pointer to the patch to convert.
\return           Created nurb or \c NULL if the conversion fails.
\remarks          The patch must be of type eBSpline, eBezier or eLinear.
```

<a id="sym-1817656"></a>

## FbxGeometryConverter::ConvertPatchToNurbsInPlace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 92 · prototype

```
bool FbxGeometryConverter::ConvertPatchToNurbsInPlace(FbxNode * pNode)
```

Комментарий исходника

```
Convert a patch contained in a node to a nurb. Use this function to preserve the patch's 
  skins and shapes animation channels.
\param pNode     Pointer to the node containing the patch.
\return          \c true on success, \c false if the node attribute is not a patch.
\remarks         The patch must be of type eBSpline, eBezier or eLinear.
```

<a id="sym-1817657"></a>

## FbxGeometryConverter::ConvertPatchToNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 99 · prototype

```
FbxNurbsSurface * FbxGeometryConverter::ConvertPatchToNurbsSurface(FbxPatch * pPatch)
```

Комментарий исходника

```
Convert a patch to nurb surface.
\param pPatch     Pointer to the patch to convert.
\return           Created nurb surface or \c NULL if conversion fails.
\remarks          The patch must be of type eBSpline, eBezier or eLinear.
```

<a id="sym-1817658"></a>

## FbxGeometryConverter::ConvertPatchToNurbsSurfaceInPlace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 107 · prototype

```
bool FbxGeometryConverter::ConvertPatchToNurbsSurfaceInPlace(FbxNode * pNode)
```

Комментарий исходника

```
Convert a patch contained in a node to a nurb surface. Use this function to preserve 
  the patch's skins and shapes animation channels.
\param pNode     Pointer to the node containing the patch.
\return          \c true on success, \c false if the node attribute is not a patch.
\remarks         The patch must be of type eBSpline, eBezier or eLinear.
```

<a id="sym-1817659"></a>

## FbxGeometryConverter::ConvertNurbsToNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 113 · prototype

```
FbxNurbsSurface * FbxGeometryConverter::ConvertNurbsToNurbsSurface(FbxNurbs * pNurbs)
```

Комментарий исходника

```
Convert a FbxNurbs to a FbxNurbsSurface
\param pNurbs    Pointer to the original nurb
\return          A FbxNurbsSurface that is equivalent to the original nurb.
```

<a id="sym-1817660"></a>

## FbxGeometryConverter::ConvertNurbsSurfaceToNurbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 119 · prototype

```
FbxNurbs * FbxGeometryConverter::ConvertNurbsSurfaceToNurbs(FbxNurbsSurface * pNurbs)
```

Комментарий исходника

```
Convert a FbxNurbsSurface to a FbxNurbs
\param pNurbs    Pointer to the original nurbs surface
\return          A FbxNurbs that is equivalent to the original nurbs surface.
```

<a id="sym-1817661"></a>

## FbxGeometryConverter::ConvertNurbsToNurbsSurfaceInPlace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 126 · prototype

```
bool FbxGeometryConverter::ConvertNurbsToNurbsSurfaceInPlace(FbxNode * pNode)
```

Комментарий исходника

```
Convert a nurb, contained in a node, to a nurbs surface. Use this function to preserve 
  the nurb's skins and shapes animation channels.
\param pNode     Pointer to the node containing the nurb.
\return          \c true on success, \c false otherwise
```

<a id="sym-1817662"></a>

## FbxGeometryConverter::ConvertNurbsSurfaceToNurbsInPlace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 133 · prototype

```
bool FbxGeometryConverter::ConvertNurbsSurfaceToNurbsInPlace(FbxNode * pNode)
```

Комментарий исходника

```
Convert a nurb contained in a node to a nurbs surface. Use this function to preserve 
  the nurb's skins and shapes animation channels.
\param pNode     Pointer to the node containing the nurbs surface.
\return          \c true on success, \c false otherwise
```

<a id="sym-1817663"></a>

## FbxGeometryConverter::FlipNurbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 146 · prototype

```
FbxNurbs * FbxGeometryConverter::FlipNurbs(FbxNurbs * pNurbs,bool pSwapUV,bool pSwapClusters)
```

Комментарий исходника

```
Flip UV and/or skin clusters of a nurb.
\param pNurbs            Pointer to the Source nurb.
\param pSwapUV           Set to \c true to swap the UVs.
\param pSwapClusters     Set to \c true to swap the control point indices of clusters.
\return                  A flipped FbxNurbs, or \c NULL if the function fails.
```

<a id="sym-1817664"></a>

## FbxGeometryConverter::FlipNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 154 · prototype

```
FbxNurbsSurface * FbxGeometryConverter::FlipNurbsSurface(FbxNurbsSurface * pNurbs,bool pSwapUV,bool pSwapClusters)
```

Комментарий исходника

```
Flip UV and/or skin clusters of a nurb surface.
\param pNurbs            Pointer to the Source nurb surface.
\param pSwapUV           Set to \c true to swap the UVs.
\param pSwapClusters     Set to \c true to swap the control point indices of clusters.
\return                  A flipped FbxNurbsSurface, or \c NULL if the function fails.
```

<a id="sym-1817665"></a>

## FbxGeometryConverter::EmulateNormalsByPolygonVertex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 174 · prototype

```
bool FbxGeometryConverter::EmulateNormalsByPolygonVertex(FbxMesh * pMesh)
```

Комментарий исходника

```
Emulate normals by polygon vertex mode for a mesh.
\param pMesh     Pointer to the mesh object.
\return          \c true on success, \c false if the number of normals in the 
                 mesh and in its associated shapes don't match the number of polygon
                 vertices.
\remarks         For applications that only supports normals by control points, 
                 this function duplicates control points to equal the 
                 number of polygon vertices. skins and shapes are also converted.\n
                 As preconditions:\n
                      -# polygons must have been created\n
                      -# the number of normals in the mesh and in its associated shapes must match the 
                         number of polygon vertices.
```

<a id="sym-1817666"></a>

## FbxGeometryConverter::ComputeEdgeSmoothingFromNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 185 · prototype

```
bool FbxGeometryConverter::ComputeEdgeSmoothingFromNormals(FbxMesh * pMesh) const
```

Комментарий исходника

```
Create edge smoothing information from polygon-vertex mapped normals.
Existing smoothing information is removed and edge data is created if
none exists on the mesh.
\param pMesh     The mesh used to generate edge smoothing.
\return          \c true on success, \c false otherwise.
\remarks         The edge smoothing data is placed on Layer 0 of the mesh.\n
                 Normals do not need to be on Layer 0, since the first layer with
                 per polygon vertex normals is used.
```

<a id="sym-1817667"></a>

## FbxGeometryConverter::ComputePolygonSmoothingFromEdgeSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 196 · prototype

```
bool FbxGeometryConverter::ComputePolygonSmoothingFromEdgeSmoothing(FbxMesh * pMesh,int pIndex=0) const
```

Комментарий исходника

```
Convert edge smoothing to polygon smoothing group.
Existing smoothing information is replaced.

\param pMesh     The mesh that contains the smoothing to be converted.
\param pIndex    The index of the layer smoothing to be converted.
\return          \c true on success, \c false otherwise.
\remarks         The smoothing group is bitwise.  Each bit of the integer represents
                 one smoothing group.  Therefore, there is a maximum of 32 smoothing groups.
```

<a id="sym-1817668"></a>

## FbxGeometryConverter::ComputeEdgeSmoothingFromPolygonSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 205 · prototype

```
bool FbxGeometryConverter::ComputeEdgeSmoothingFromPolygonSmoothing(FbxMesh * pMesh,int pIndex=0) const
```

Комментарий исходника

```
Convert polygon smoothing group to edge smoothing.
Existing smoothing information is replaced.

\param pMesh     The mesh that contains the smoothing to be converted.
\param pIndex    The index of the layer smoothing to be converted
\return          \c true on success, \c false otherwise.
```

<a id="sym-1817669"></a>

## FbxGeometryConverter::SplitMeshesPerMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 215 · prototype

```
bool FbxGeometryConverter::SplitMeshesPerMaterial(FbxScene * pScene,bool pReplace)
```

Комментарий исходника

```
Split all the mesh in the scene per material.
\param pScene The scene to iterate through to split meshes.
\param pReplace If \c true, replace the original mesh with new ones and delete the original meshes, but *only* if they got split into multiple meshes, otherwise they are left untouched.
\return \c true if all splitable mesh were successfully split, \c false otherwise.
\remark The function will still iterate through all meshes regardless if one fails to split, but will return false in that case.
```

<a id="sym-1817670"></a>

## FbxGeometryConverter::SplitMeshPerMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 225 · prototype

```
bool FbxGeometryConverter::SplitMeshPerMaterial(FbxMesh * pMesh,bool pReplace)
```

Комментарий исходника

```
Split mesh per material.
\param pMesh The mesh that will be split if it has multiple materials assigned.
\param pReplace If \c true, replace the original mesh with new one and delete the original mesh, but *only* if they got split into multiple meshes, otherwise left untouched.
\return \c true on success, \c false otherwise.
\remark The function will fail if the mapped material is not per face (FbxLayerElement::eByPolygon) or if a material is multi-layered. It will create as many meshes as
there are materials applied to it. If one mesh have some polygons with material A, some polygons with material B, and some polygons with NO material, 3 distinct meshes
will be created. The newly created meshes will be automatically attached to the same FbxNode that holds the original FbxMesh. If the original mesh have tangents, they will
be regenerated on the new meshes.
```

<a id="sym-1817671"></a>

## FbxGeometryConverter::RecenterSceneToWorldCenter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 234 · prototype

```
bool FbxGeometryConverter::RecenterSceneToWorldCenter(FbxScene * pScene,FbxDouble pThreshold)
```

Комментарий исходника

```
Re-parent nodes at root node level under a new node to re-center them at world center.
Basically, this function calculates the scene bounding box in world coordinates, and test if the center of that bounding box distance from the
world center is larger or equal than the threshold. If true, a new node with the proper negative offset position will become the new parent of all nodes at root node level.
\param pScene The scene to process.
\param pThreshold Threshold at which all nodes will be re-centered.
\return \c true if any nodes were re-centered, otherwise \c false.
```

<a id="sym-1817672"></a>

## FbxGeometryConverter::MergeMeshes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 260 · prototype

```
FbxNode * FbxGeometryConverter::MergeMeshes(FbxArray<FbxNode * > & pMeshNodes,const char * pNodeName,FbxScene * pScene)
```

Комментарий исходника

```
Merge multiple meshes to one mesh.
The method will merge:\n 
\n
a) mesh vertex;\n
b) mesh polygon;\n
c) mesh edge;\n
d) mesh elements; only the layer 0 elements are merged with some restrictions.\n
e) if there are skins for old mesh, merge these skins. The new skin clusters link to old skeletons.\n
\n
 
\param pMeshNodes FBX nodes that hold multiple meshes. These meshes will be merged.
\param pNodeName  Name of new mesh node.
\param pScene     The scene that will contain the new mesh node.
\return           The new mesh node if merge successfully, otherwise NULL is returned.
\remarks          This method creates a new mesh, leaving the source mesh unchanged.\n
                  The transform of new mesh node is: translate (0, 0, 0), rotation (0, 0, 0), scale (1, 1, 1).\n
                  For layer element material, normal, smoothing, UV set, vertex color, binormal, tangent and polygon group,
                  if any mesh misses these element, the merge for this kind of element is skipped.\n
                  For layer element crease, hole, visibility, if any mesh has such element, the kind of element
                  will be merged. The missing element will be filled with default values.\n
                  For meshes with skin binding, if the pose of frame 0 is different with bind pose, the new mesh will be distorted.\n
                  UserData layer elements are merged only if they have identical layouts (same mapping mode, same DataTypes and same DataNames arrays).
```

<a id="sym-1817673"></a>

## FbxGeometryConverter::RemoveBadPolygonsFromMeshes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 268 · prototype

```
void FbxGeometryConverter::RemoveBadPolygonsFromMeshes(FbxScene * pScene,FbxArray<FbxNode * > * pAffectedNodes=NULL)
```

Комментарий исходника

```
Cleanup or remove degenerated meshes.
\param pScene The scene to process.
\param pAffectedNodes The list of nodes that have been affected by this operation.
\remarks  If the cleaned-up mesh becomes invalid, it is removed entirely.
```

<a id="sym-1817674"></a>

## FbxGeometryConverter::FbxGeometryConverter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 274 · prototype

```
FbxGeometryConverter::FbxGeometryConverter(FbxManager * pManager)
```

Вхождение вызова · строки 274–274

```
274 В теле другой функции вызывается FbxGeometryConverter(FbxManager* pManager). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817675"></a>

## FbxGeometryConverter::~FbxGeometryConverter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 275 · prototype

```
FbxGeometryConverter::~FbxGeometryConverter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817676"></a>

## FbxGeometryConverter::TriangulateMeshInternal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 278 · prototype

```
FbxMesh * FbxGeometryConverter::TriangulateMeshInternal(const FbxMesh * pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817677"></a>

## FbxGeometryConverter::TriangulateMeshInternalLegacy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 279 · prototype

```
FbxMesh * FbxGeometryConverter::TriangulateMeshInternalLegacy(const FbxMesh * pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817678"></a>

## FbxGeometryConverter::TriangulatePatchInternal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 280 · prototype

```
FbxMesh * FbxGeometryConverter::TriangulatePatchInternal(const FbxPatch * pPatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817679"></a>

## FbxGeometryConverter::TriangulateNurbsInternal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 281 · prototype

```
FbxMesh * FbxGeometryConverter::TriangulateNurbsInternal(const FbxNurbs * pNurbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817680"></a>

## FbxGeometryConverter::AddAlternateGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 283 · prototype

```
bool FbxGeometryConverter::AddAlternateGeometry(FbxNode * pNode,FbxGeometry * pSrcGeom,FbxGeometry * pAltGeom,FbxWeightedMapping * pSrcToAltWeightedMapping,bool pConvertDeformations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817681"></a>

## FbxGeometryConverter::ConvertGeometryAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 284 · prototype

```
bool FbxGeometryConverter::ConvertGeometryAnimation(FbxNode * pNode,FbxGeometry * pSrcGeom,FbxGeometry * pDstGeom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817682"></a>

## FbxGeometryConverter::ReplaceNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 285 · prototype

```
void FbxGeometryConverter::ReplaceNodeAttribute(FbxNode * pNode,FbxNodeAttribute * pNewNodeAttr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817683"></a>

## FbxGeometryConverter::AddTriangulatedMeshGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 286 · prototype

```
bool FbxGeometryConverter::AddTriangulatedMeshGeometry(FbxNode * pNode,int pUVStepCoeff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817684"></a>

## FbxGeometryConverter::CreateAndCopyLayerElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 287 · prototype

```
bool FbxGeometryConverter::CreateAndCopyLayerElement(FbxMesh * pNewMesh,FbxMesh * pRefMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817685"></a>

## FbxGeometryConverter::SetLayerElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 288 · prototype

```
bool FbxGeometryConverter::SetLayerElements(FbxMesh * pNewMesh,FbxMesh * pMesh,int pPolygonIndex,int pPolyPointIndex,int pLoopIndex,bool pIsSearched,bool pIsEndPolygon)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817686"></a>

## FbxGeometryConverter::FbxTriangulation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 307 · prototype

```
void FbxGeometryConverter::FbxTriangulation(int * Index,int pNumSide)
```

Комментарий исходника

```
FbxTriangulation
\param Index Output array of triangle indices
\param pNumSide Input number of sides of the polygon to triangulate
-- Triangulation algorithm is strip, Sorting vertex index for strip in clockwise.

         2           3         4
          0----------0---------0
         /                      `
        /                        `  5
     1 /                          0 
      0                          /
       `                        /
         `                     /
        0 0-----0-------------0 6
                7
 The result of this one will be [{0,1,2},{2,3,0},{0,3,7},{3,4,7},{7,4,6},{4,5,6}]
```

<a id="sym-1817687"></a>

## FbxGeometryConverter::ComputePatchToMeshControlPointsWeightedMapping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 309 · prototype

```
bool FbxGeometryConverter::ComputePatchToMeshControlPointsWeightedMapping(FbxPatch * pSrcPatch,FbxMesh * pDstMesh,FbxWeightedMapping * pMapping,bool pSwapUV=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817688"></a>

## FbxGeometryConverter::ComputeNurbsToMeshControlPointsWeightedMapping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 310 · prototype

```
bool FbxGeometryConverter::ComputeNurbsToMeshControlPointsWeightedMapping(FbxNurbsSurface * pSrcNurbs,FbxMesh * pDstMesh,FbxWeightedMapping * pMapping,bool pRescaleUVs=false,bool pSwapUV=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817689"></a>

## FbxGeometryConverter::InitializeWeightInControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 312 · prototype

```
void FbxGeometryConverter::InitializeWeightInControlPoints(FbxGeometryBase * pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817690"></a>

## FbxGeometryConverter::InitializeWeightInNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 313 · prototype

```
void FbxGeometryConverter::InitializeWeightInNormals(FbxLayerContainer * pLayerContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817691"></a>

## FbxGeometryConverter::TriangulateContinuousSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 314 · prototype

```
void FbxGeometryConverter::TriangulateContinuousSurface(FbxMesh * pMesh,FbxSurfaceEvaluator * pSurface,FbxUInt pPointCountX,FbxUInt pPointCountY,bool ClockWise=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817692"></a>

## FbxGeometryConverter::CheckForZeroWeightInShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 315 · prototype

```
void FbxGeometryConverter::CheckForZeroWeightInShape(FbxGeometry * pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817693"></a>

## FbxGeometryConverter::CreateMeshFromParametricSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 316 · prototype

```
FbxMesh * FbxGeometryConverter::CreateMeshFromParametricSurface(const FbxGeometry * pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817694"></a>

## FbxGeometryConverter::CreateNurbsFromPatch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 317 · prototype

```
FbxNurbs * FbxGeometryConverter::CreateNurbsFromPatch(FbxPatch * pPatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817695"></a>

## FbxGeometryConverter::CreateNurbsSurfaceFromPatch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 318 · prototype

```
FbxNurbsSurface * FbxGeometryConverter::CreateNurbsSurfaceFromPatch(FbxPatch * pPatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817696"></a>

## FbxGeometryConverter::ConvertShapes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 320 · prototype

```
void FbxGeometryConverter::ConvertShapes(const FbxGeometry * pSource,FbxGeometry * pDestination,FbxSurfaceEvaluator * pEvaluator,int pUCount,int pVCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817697"></a>

## FbxGeometryConverter::ConvertShapes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 321 · prototype

```
void FbxGeometryConverter::ConvertShapes(const FbxGeometry * pSource,FbxGeometry * pDestination,FbxWeightedMapping * pSourceToDestinationMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817698"></a>

## FbxGeometryConverter::ConvertClusters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 322 · prototype

```
void FbxGeometryConverter::ConvertClusters(const FbxGeometry * pSource,FbxGeometry * pDestination,FbxWeightedMapping * pSourceToDestinationMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817699"></a>

## FbxGeometryConverter::ConvertClusters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 323 · prototype

```
void FbxGeometryConverter::ConvertClusters(FbxArray<FbxCluster * > const & pSourceClusters,int pSourceControlPointsCount,FbxArray<FbxCluster * > & pDestinationClusters,int pDestinationControlPointsCount,FbxWeightedMapping * pSourceToDestinationMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817700"></a>

## FbxGeometryConverter::BuildClusterToSourceMapping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 324 · prototype

```
void FbxGeometryConverter::BuildClusterToSourceMapping(FbxArray<FbxCluster * > const & pSourceClusters,FbxWeightedMapping * pClusterToSourceMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817701"></a>

## FbxGeometryConverter::CheckClusterToSourceMapping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 325 · prototype

```
void FbxGeometryConverter::CheckClusterToSourceMapping(FbxWeightedMapping * pClusterToSourceMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817702"></a>

## FbxGeometryConverter::ConvertCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 326 · prototype

```
void FbxGeometryConverter::ConvertCluster(int pSourceClusterIndex,FbxWeightedMapping * pClusterToSourceMapping,FbxWeightedMapping * pSourceToDestinationMapping,FbxCluster * pDestinationCluster)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817703"></a>

## FbxGeometryConverter::DuplicateControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 327 · prototype

```
void FbxGeometryConverter::DuplicateControlPoints(FbxArray<FbxVector4> & pControlPoints,FbxArray<int> & pPolygonVertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817704"></a>

## FbxGeometryConverter::UpdatePolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 328 · prototype

```
void FbxGeometryConverter::UpdatePolygon(FbxMesh * pNewMesh,FbxMesh const * pRefMesh,int pPolygonIndex,int * pNewIndex,int & pVerticeIndexMeshTriangulated,int & pPolygonIndexMeshTriangulated)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817705"></a>

## FbxGeometryConverter::UpdatePolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 329 · prototype

```
void FbxGeometryConverter::UpdatePolygon(FbxMesh * pNewMesh,FbxMesh const * pRefMesh,int pPolygonIndex,int * pNewIndex,int & pVerticeIndexMeshTriangulated,int & pPolygonIndexMeshTriangulated,int pTriangleNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817706"></a>

## FbxGeometryConverter::ResizePolygon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 330 · prototype

```
void FbxGeometryConverter::ResizePolygon(FbxMesh * pNewMesh,int pNewCountVertices=0,int pNewCountPolygons=0,bool pClearFlag=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817707"></a>

## FbxGeometryConverter::ConvertNurbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 332 · prototype

```
void FbxGeometryConverter::ConvertNurbs(T1 * pNewNurbs,T2 * pOldNurb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817708"></a>

## FbxGeometryConverter::CopyAnimationCurves

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 334 · prototype

```
bool FbxGeometryConverter::CopyAnimationCurves(FbxNode * pNode,FbxGeometry * pNewGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817709"></a>

## FbxGeometryConverter::FlipNurbsCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 335 · prototype

```
bool FbxGeometryConverter::FlipNurbsCurve(FbxNurbsCurve * pCurve) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817710"></a>

## FbxGeometryConverter::FlipControlPoints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 336 · prototype

```
void FbxGeometryConverter::FlipControlPoints(FbxGeometryBase * pPoints,int pUCount,int pVCount) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817711"></a>

## FbxGeometryConverter::ConvertMaterialReferenceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 337 · prototype

```
bool FbxGeometryConverter::ConvertMaterialReferenceMode(FbxMesh * pMeshRef) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817712"></a>

## FbxGeometryConverter::RevertMaterialReferenceModeConversion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxgeometryconverter.h, строка 338 · prototype

```
void FbxGeometryConverter::RevertMaterialReferenceModeConversion(FbxMesh * pMeshRef) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817713"></a>

## FbxCameraManipulator::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 32 · prototype

```
FbxCameraManipulator::FBXSDK_OBJECT_DECLARE(FbxCameraManipulator,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817714"></a>

## FbxCameraManipulator::Begin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 49 · prototype

```
void FbxCameraManipulator::Begin(EAction pAction,float pX,float pY)
```

Комментарий исходника

```
Begin manipulation of the camera.
\param pAction The action performed for this manipulation scope.
\param pX Begin horizontal position of the manipulation, in pixels.
\param pY Begin vertical position of the manipulation, in pixels.
```

<a id="sym-1817715"></a>

## FbxCameraManipulator::Notify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 56 · prototype

```
void FbxCameraManipulator::Notify(float pX,float pY,float pScale=0)
```

Комментарий исходника

```
Notify manipulation of latest input.
\param pTimeDelta Elapsed time since the last notify. Only used if Smoothing is enabled.
\param pX Horizontal position of the manipulation, in pixels.
\param pY Vertical position of the manipulation, in pixels.
\param pScale Scaling value of the manipulation. Only used by eFreePan action.
```

<a id="sym-1817716"></a>

## FbxCameraManipulator::End

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 59 · prototype

```
void FbxCameraManipulator::End()
```

Комментарий исходника

```
! End current manipulation.
```

<a id="sym-1817717"></a>

## FbxCameraManipulator::Update

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 64 · prototype

```
void FbxCameraManipulator::Update(const FbxTime & pTimeDelta=FBXSDK_TIME_ZERO)
```

Комментарий исходника

```
Update the camera position. This must be called periodically in order for the camera to update its position.
\param pTimeDelta Elapsed time since the last update. If Smooth is disabled, you can leave this value to zero.
\remark Begin, Notify and End will not change the current camera position.
```

<a id="sym-1817718"></a>

## FbxCameraManipulator::Action

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 71 · prototype

```
void FbxCameraManipulator::Action(EAction pAction,float pX,float pY,float pScale=0)
```

Комментарий исходника

```
Do a complete manipulation action in a single operation. This is the equivalent of calling Begin, Notify and End successively.
\param pAction The action performed for this manipulation scope.
\param pX Horizontal position of the manipulation, in pixels.
\param pY Vertical position of the manipulation, in pixels.
\param pScale Scaling value of the manipulation. Only used by eFreePan action.
```

<a id="sym-1817719"></a>

## FbxCameraManipulator::GetCurrentAction

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 75 · prototype

```
EAction FbxCameraManipulator::GetCurrentAction() const
```

Комментарий исходника

```
Retrieve current manipulation action.
\return The action currently performed by the camera manipulator.
```

<a id="sym-1817720"></a>

## FbxCameraManipulator::FrameAll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 79 · prototype

```
void FbxCameraManipulator::FrameAll(const FbxTime & pTime=FBXSDK_TIME_INFINITE)
```

Комментарий исходника

```
Change camera position and LookAt node to frame all objects.
\param pTime Time to use to evaluate mesh deformations. Leave at default value to cancel mesh evaluation.
```

<a id="sym-1817721"></a>

## FbxCameraManipulator::FrameSelected

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 83 · prototype

```
void FbxCameraManipulator::FrameSelected(const FbxTime & pTime=FBXSDK_TIME_INFINITE)
```

Комментарий исходника

```
Change camera position and LookAt to frame all selected objects.
\param pTime Time to use to evaluate mesh deformations. Leave at default value to cancel mesh evaluation.
```

<a id="sym-1817722"></a>

## FbxCameraManipulator::FrameScreenPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 91 · prototype

```
void FbxCameraManipulator::FrameScreenPosition(float pX,float pY,bool pCulling=false,const FbxTime & pTime=FBXSDK_TIME_INFINITE)
```

Комментарий исходника

```
Change camera position and LookAt to frame the selected position on screen. The LookAt will be placed
at first closest intersecting geometry, and the distance between camera and LookAt will be preserved.
\param pX The horizontal screen coordinate.
\param pY The vertical screen coordinate.
\param pCulling If \c true, only test triangles that are front-facing, otherwise test both sides.
\param pTime Time to use to evaluate mesh deformations. Leave at default value to cancel mesh evaluation.
```

<a id="sym-1817723"></a>

## FbxCameraManipulator::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 124 · prototype

```
void FbxCameraManipulator::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817724"></a>

## FbxCameraManipulator::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 125 · prototype

```
void FbxCameraManipulator::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817725"></a>

## FbxCameraManipulator::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 126 · prototype

```
void FbxCameraManipulator::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817726"></a>

## FbxCameraManipulator::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 127 · prototype

```
bool FbxCameraManipulator::ConnectNotify(const FbxConnectEvent & pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817727"></a>

## FbxCameraManipulator::PropertyNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 128 · prototype

```
bool FbxCameraManipulator::PropertyNotify(EPropertyNotifyType pType,FbxProperty & pProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817728"></a>

## FbxCameraManipulator::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 131 · prototype

```
void FbxCameraManipulator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817729"></a>

## FbxCameraManipulator::GetCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 132 · prototype

```
FbxCamera * FbxCameraManipulator::GetCamera() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817730"></a>

## FbxCameraManipulator::GetCameraNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 133 · prototype

```
FbxNode * FbxCameraManipulator::GetCameraNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817731"></a>

## FbxCameraManipulator::GetCameraLookAtNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 134 · prototype

```
FbxNode * FbxCameraManipulator::GetCameraLookAtNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817732"></a>

## FbxCameraManipulator::GetCameraTargetUpNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 135 · prototype

```
FbxNode * FbxCameraManipulator::GetCameraTargetUpNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817733"></a>

## FbxCameraManipulator::GetCameraPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 136 · prototype

```
FbxVector4 FbxCameraManipulator::GetCameraPosition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817734"></a>

## FbxCameraManipulator::SetCameraPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 137 · prototype

```
void FbxCameraManipulator::SetCameraPosition(const FbxVector4 & pPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817735"></a>

## FbxCameraManipulator::GetCameraRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 138 · prototype

```
FbxVector4 FbxCameraManipulator::GetCameraRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817736"></a>

## FbxCameraManipulator::SetCameraRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 139 · prototype

```
void FbxCameraManipulator::SetCameraRotation(const FbxVector4 & pRotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817737"></a>

## FbxCameraManipulator::GetCameraLookAtPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 140 · prototype

```
FbxVector4 FbxCameraManipulator::GetCameraLookAtPosition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817738"></a>

## FbxCameraManipulator::SetCameraLookAtPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 141 · prototype

```
void FbxCameraManipulator::SetCameraLookAtPosition(const FbxVector4 & pPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817739"></a>

## FbxCameraManipulator::GetCameraTargetUpPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 142 · prototype

```
FbxVector4 FbxCameraManipulator::GetCameraTargetUpPosition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817740"></a>

## FbxCameraManipulator::SetCameraTargetUpPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 143 · prototype

```
void FbxCameraManipulator::SetCameraTargetUpPosition(const FbxVector4 & pPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817741"></a>

## FbxCameraManipulator::GetCameraRotationMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 144 · prototype

```
FbxAMatrix FbxCameraManipulator::GetCameraRotationMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817742"></a>

## FbxCameraManipulator::SetCameraRotationMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 145 · prototype

```
void FbxCameraManipulator::SetCameraRotationMatrix(const FbxAMatrix & pRM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817743"></a>

## FbxCameraManipulator::ComputeRotationAxis

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 147 · prototype

```
double FbxCameraManipulator::ComputeRotationAxis(FbxVector4 & pFront,FbxVector4 & pUp,FbxVector4 & pRight,const FbxVector4 & pEye,const FbxVector4 & pLookAt,const FbxVector4 & pUpVector) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817744"></a>

## FbxCameraManipulator::ComputeRotationMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 148 · prototype

```
void FbxCameraManipulator::ComputeRotationMatrix(FbxAMatrix & pRM,const FbxVector4 & pEye,const FbxVector4 & pLookAt,const FbxVector4 & pUpVector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817745"></a>

## FbxCameraManipulator::UpdateCameraRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 149 · prototype

```
void FbxCameraManipulator::UpdateCameraRotation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817746"></a>

## FbxCameraManipulator::FrameObjects

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 151 · prototype

```
bool FbxCameraManipulator::FrameObjects(bool pSelected,const FbxTime & pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817747"></a>

## FbxCameraManipulator::ComputePositionToFitBBoxInFrustum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmanipulators.h, строка 152 · prototype

```
FbxVector4 FbxCameraManipulator::ComputePositionToFitBBoxInFrustum(const FbxVector4 & pBBoxMin,const FbxVector4 & pBBoxMax,const FbxVector4 & pBBoxCenter,const FbxVector4 & pCameraPosition,const FbxAMatrix & pCameraRM,const FbxTime & pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817748"></a>

## FbxMaterialConverter::FbxMaterialConverter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 34 · prototype

```
FbxMaterialConverter::FbxMaterialConverter(FbxManager & mManager,FbxSurfaceMaterial * pDefaultMaterial=NULL)
```

Вхождение вызова · строки 34–34

```
34 В теле другой функции вызывается FbxMaterialConverter( FbxManager& mManager, FbxSurfaceMaterial* pDefaultMaterial = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817749"></a>

## FbxMaterialConverter::~FbxMaterialConverter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 35 · prototype

```
FbxMaterialConverter::~FbxMaterialConverter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817750"></a>

## FbxMaterialConverter::ConnectTexturesToMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 43 · prototype

```
bool FbxMaterialConverter::ConnectTexturesToMaterials(FbxScene & pScene)
```

Комментарий исходника

```
Moves textures in texture layer elements to connections
on the corresponding material's color properties, for all geometries
in the scene.(Convert scene from FBX v5 material system to v6-and-up)
\param pScene The scene whose geometries should be converted.
\return true on success, false otherwise
```

<a id="sym-1817751"></a>

## FbxMaterialConverter::ConnectTexturesToMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 51 · prototype

```
bool FbxMaterialConverter::ConnectTexturesToMaterials(FbxNode * pNode)
```

Комментарий исходника

```
Moves textures in texture layer elements to connections
on the corresponding material's color properties, for the given geometry
in the scene.(Convert scene from FBX v5 material system to v6-and-up)
\param pNode The geometry node to be converted.
\return true on success, false otherwise
```

<a id="sym-1817752"></a>

## FbxMaterialConverter::AssignTexturesToLayerElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 60 · prototype

```
bool FbxMaterialConverter::AssignTexturesToLayerElements(FbxScene & pScene)
```

Комментарий исходника

```
This is the reverse operation of ConnectTexturesToMaterials()
Textures connected to Materials' color properties are stored
in layer elements, and their connections to the color properties
are broken.(Convert scene from FBX v6-and-up material system to v5)
\param pScene The scene whose geometries should be converted.
\return true if all geometries were converted, false otherwise
```

<a id="sym-1817753"></a>

## FbxMaterialConverter::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 69 · prototype

```
FbxMaterialConverter & FbxMaterialConverter::operator =(const FbxMaterialConverter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817754"></a>

## FbxMaterialConverter::GetTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 76 · prototype

```
void FbxMaterialConverter::GetTextures(int pComponent,FbxLayer * pLayer,LayerConfig & pLayerConfig) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817755"></a>

## FbxMaterialConverter::GetMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 77 · prototype

```
FbxSurfaceMaterial * FbxMaterialConverter::GetMaterial(int pComponent,FbxLayer * pLayer,FbxNode * pNode,bool pLookOnNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817756"></a>

## FbxMaterialConverter::GetMaterialOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 78 · prototype

```
int FbxMaterialConverter::GetMaterialOrder(int pComponent,FbxLayer * pLayer,FbxNode * pNode,bool pLookOnNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817757"></a>

## FbxMaterialConverter::HasGoodMappingModes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 80 · prototype

```
bool FbxMaterialConverter::HasGoodMappingModes(FbxNode * pNode,FbxGeometry * pGeom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817758"></a>

## FbxMaterialConverter::ConnectTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 81 · prototype

```
void FbxMaterialConverter::ConnectTextures(FbxSurfaceMaterial * pMat,FbxObject * pTexture,int pTextureType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817759"></a>

## FbxMaterialConverter::HasPerFaceMaterialMapping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 82 · prototype

```
bool FbxMaterialConverter::HasPerFaceMaterialMapping(FbxGeometry * pGeom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817760"></a>

## FbxMaterialConverter::SetTextureUVSets

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 83 · prototype

```
void FbxMaterialConverter::SetTextureUVSets(FbxGeometry * pGeom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817761"></a>

## FbxMaterialConverter::HasTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 84 · prototype

```
bool FbxMaterialConverter::HasTextures(FbxGeometry * pGeom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817762"></a>

## FbxMaterialConverter::GetTextureList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 86 · prototype

```
void FbxMaterialConverter::GetTextureList(FbxArray<TexData> & pTextures,FbxLayeredTexture * pTex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817763"></a>

## FbxMaterialConverter::FindLayerForTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 88 · prototype

```
FbxLayer * FbxMaterialConverter::FindLayerForTexture(FbxTexture * pTex,FbxLayerElement::EType pTexType,FbxLayerElementTexture::EBlendMode pTexBlendMode,FbxGeometry * pGeom,int lComponentIndex,int lStartIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817764"></a>

## FbxMaterialConverter::InitTextureElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 95 · prototype

```
void FbxMaterialConverter::InitTextureElement(FbxLayerElementTexture * pTexElm,int pComponentCount,FbxLayerElementTexture::EBlendMode pMode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817765"></a>

## FbxMaterialConverter::AssignTexturesToLayerElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 98 · prototype

```
bool FbxMaterialConverter::AssignTexturesToLayerElements(FbxNode * pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817766"></a>

## FbxMaterialConverter::HasTextureLayerElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 100 · prototype

```
bool FbxMaterialConverter::HasTextureLayerElements(FbxGeometry & pGeom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817767"></a>

## FbxMaterialConverter::ConvertToPerFaceMapping

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxmaterialconverter.h, строка 102 · prototype

```
void FbxMaterialConverter::ConvertToPerFaceMapping(FbxMesh * pGeom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817768"></a>

## FbxNameHandler::FbxNameHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 41 · prototype

```
FbxNameHandler::FbxNameHandler(const char * pInitialName="")
```

Комментарий исходника

```
Constructor.
\param pInitialName Name string used to initialize both members (initialName and currentName)
of this class.
```

<a id="sym-1817769"></a>

## FbxNameHandler::FbxNameHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 46 · prototype

```
FbxNameHandler::FbxNameHandler(FbxNameHandler const & pName)
```

Комментарий исходника

```
Copy constructor.
\param pName A FbxNameHandler copied to this one.
```

<a id="sym-1817770"></a>

## FbxNameHandler::~FbxNameHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 49 · prototype

```
FbxNameHandler::~FbxNameHandler()
```

Комментарий исходника

```
!Destructor
```

<a id="sym-1817771"></a>

## FbxNameHandler::SetInitialName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 55 · prototype

```
void FbxNameHandler::SetInitialName(const char * pInitialName)
```

Комментарий исходника

```
Set the initial name.
\param pInitialName New string for the initial name.
\remarks The current name will also be changed to this value.
```

<a id="sym-1817772"></a>

## FbxNameHandler::GetInitialName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 60 · prototype

```
const char * FbxNameHandler::GetInitialName() const
```

Комментарий исходника

```
Get the initial name.
\return Pointer to the InitialName string buffer.
```

<a id="sym-1817773"></a>

## FbxNameHandler::SetCurrentName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 66 · prototype

```
void FbxNameHandler::SetCurrentName(const char * pNewName)
```

Комментарий исходника

```
Set the current name.
\param pNewName New string for the current name.
\remarks The initial name is not affected.
```

<a id="sym-1817774"></a>

## FbxNameHandler::GetCurrentName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 71 · prototype

```
const char * FbxNameHandler::GetCurrentName() const
```

Комментарий исходника

```
Get the current name.
\return Pointer to the CurrentName string buffer.
```

<a id="sym-1817775"></a>

## FbxNameHandler::SetNameSpace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 77 · prototype

```
void FbxNameHandler::SetNameSpace(const char * pNameSpace)
```

Комментарий исходника

```
Set the namespace.
\param pNameSpace New string for the namespace.
\remarks The initial name is not affected.
```

<a id="sym-1817776"></a>

## FbxNameHandler::GetNameSpace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 82 · prototype

```
const char * FbxNameHandler::GetNameSpace() const
```

Комментарий исходника

```
Get the namespace.
\return Pointer to the namespace string buffer.
```

<a id="sym-1817777"></a>

## FbxNameHandler::IsRenamed

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 87 · prototype

```
bool FbxNameHandler::IsRenamed() const
```

Комментарий исходника

```
Check if the current name and initial name match.
\return \c true if the current name isn't identical to the initial name.
```

<a id="sym-1817778"></a>

## FbxNameHandler::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 92 · prototype

```
FbxNameHandler & FbxNameHandler::operator =(FbxNameHandler const & pName)
```

Комментарий исходника

```
Assignment operator
\param pName FbxNameHandler assigned to this one.
```

<a id="sym-1817779"></a>

## FbxNameHandler::SetParentName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 115 · prototype

```
void FbxNameHandler::SetParentName(const char * pParentName)
```

Комментарий исходника

```
Set the parent name.
\param pParentName New string for the parent name.
\remarks The parent name here could combine several hierarchy name.
The full name should be "ParentName + CurrentName".
  A
  |_B
    |_C
For the above hierarchy, the parent name of C is "AB".
The full name of C is "ABC".
```

<a id="sym-1817780"></a>

## FbxNameHandler::GetParentName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 120 · prototype

```
const char * FbxNameHandler::GetParentName() const
```

Комментарий исходника

```
Get the parent name.
\return Pointer to the ParentName string buffer.
```

<a id="sym-1817781"></a>

## FbxNameHandler::GetNameSpaceArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxnamehandler.h, строка 129 · prototype

```
FbxArray<FbxString * > FbxNameHandler::GetNameSpaceArray(char identifier)
```

Комментарий исходника

```
Get the namespaces in a string pointer array format.
\return FbxArray<FbxString*> .
\remarks The array is filled in reverse order. For example, with a namespace string defined as:
         a:b:c:d, the filled array is: array[0]=d, array[1]=c, array[2]=b and array[3]=a
```

<a id="sym-1817782"></a>

## FbxProcessor::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessor.h, строка 29 · prototype

```
FbxProcessor::FBXSDK_OBJECT_DECLARE(FbxProcessor,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817783"></a>

## FbxProcessor::ProcessCollection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessor.h, строка 39 · prototype

```
bool FbxProcessor::ProcessCollection(FbxCollection * pCollection=0)
```

Комментарий исходника

```
Process the specified collection.
\param pCollection
```

<a id="sym-1817784"></a>

## FbxProcessor::ProcessObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessor.h, строка 44 · prototype

```
bool FbxProcessor::ProcessObject(FbxObject * pCollection=0)
```

Комментарий исходника

```
Process the specified object.
\param pCollection FbxObject to process
```

<a id="sym-1817785"></a>

## FbxProcessor::internal_ProcessCollectionBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessor.h, строка 52 · prototype

```
bool FbxProcessor::internal_ProcessCollectionBegin(FbxCollection * pCollection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817786"></a>

## FbxProcessor::internal_ProcessCollectionEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessor.h, строка 53 · prototype

```
bool FbxProcessor::internal_ProcessCollectionEnd(FbxCollection * pCollection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817787"></a>

## FbxProcessor::internal_ProcessObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessor.h, строка 54 · prototype

```
bool FbxProcessor::internal_ProcessObject(FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817788"></a>

## FbxProcessor::internal_ProcessCollection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessor.h, строка 55 · prototype

```
bool FbxProcessor::internal_ProcessCollection(FbxCollection * pCollection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817789"></a>

## FbxProcessorShaderDependency::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 29 · prototype

```
FbxProcessorShaderDependency::FBXSDK_OBJECT_DECLARE(FbxProcessorShaderDependency,FbxProcessor)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817790"></a>

## FbxProcessorShaderDependency::ClearProcessedFiles

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 38 · prototype

```
void FbxProcessorShaderDependency::ClearProcessedFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817791"></a>

## FbxProcessorShaderDependency::internal_ProcessObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 44 · prototype

```
bool FbxProcessorShaderDependency::internal_ProcessObject(FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817792"></a>

## FbxProcessorShaderDependency::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 53 · prototype

```
void FbxProcessorShaderDependency::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817793"></a>

## FbxProcessorShaderDependency::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 54 · prototype

```
void FbxProcessorShaderDependency::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817794"></a>

## FbxProcessorShaderDependency::StringHash::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 61 · function

```
unsigned int FbxProcessorShaderDependency::StringHash::operator ()(const FbxString & pValue) const
```

AST · строки 61–80

```
66 Объявляет — size_t lLen = pValue.GetLen();
67 Объявляет — unsigned int lHashValue = 0;
68 Объявляет — const char* lData = pValue.Buffer();
69 Цикл — for( size_t i = 0; i < lLen; ++i )
71   Обновляет lHashValue операцией += с lData[i]
72   Обновляет lHashValue операцией += с (lHashValue << 10)
73   Обновляет lHashValue операцией ^= с (lHashValue >> 16)
75 Обновляет lHashValue операцией += с (lHashValue << 3)
76 Обновляет lHashValue операцией ^= с (lHashValue >> 11)
77 Обновляет lHashValue операцией += с (lHashValue << 15)
79 Возвращает lHashValue
```

<a id="sym-1817795"></a>

## FbxProcessorShaderDependency::FileDeleter::FileDeleter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 88 · function

```
FbxProcessorShaderDependency::FileDeleter::FileDeleter(const char * pFileUrl)
```

AST · строки 88–88

```
88 Инициализирует — : mFileUrl( pFileUrl)
88 Пустое тело функции.
```

<a id="sym-1817796"></a>

## FbxProcessorShaderDependency::FileDeleter::~FileDeleter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 89 · function

```
FbxProcessorShaderDependency::FileDeleter::~FileDeleter()
```

AST · строки 89–95

```
91 Если ( !mFileUrl.IsEmpty() )
93   Вызывает remove( mFileUrl )
```

<a id="sym-1817797"></a>

## FbxProcessorShaderDependency::FileDeleter::Release

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 97 · function

```
void FbxProcessorShaderDependency::FileDeleter::Release()
```

AST · строки 97–97

```
97 Записывает в mFileUrl значение ""
```

<a id="sym-1817798"></a>

## FbxProcessorShaderDependency::GetIncludePaths

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 114 · prototype

```
bool FbxProcessorShaderDependency::GetIncludePaths(FbxString & pFile,FilePathList & pPaths,FbxXRefManager & pManager) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817799"></a>

## FbxProcessorShaderDependency::ReplaceUrls

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 115 · prototype

```
bool FbxProcessorShaderDependency::ReplaceUrls(const FbxString & pFileUrl,const FbxString & pNewFileUrl,const FilePathList & pPaths) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817800"></a>

## FbxProcessorShaderDependency::ParseDependencies

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 137 · prototype

```
bool FbxProcessorShaderDependency::ParseDependencies(const FbxBindingTable & pTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817801"></a>

## FbxProcessorShaderDependency::AddDependency

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 138 · prototype

```
bool FbxProcessorShaderDependency::AddDependency(FbxString & pFileUrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817802"></a>

## FbxProcessorShaderDependency::AddSystemPaths

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorshaderdependency.h, строка 139 · prototype

```
bool FbxProcessorShaderDependency::AddSystemPaths()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817803"></a>

## FbxProcessorXRefCopy::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 28 · prototype

```
FbxProcessorXRefCopy::FBXSDK_OBJECT_DECLARE(FbxProcessorXRefCopy,FbxProcessor)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817804"></a>

## FbxProcessorXRefCopy::MissingUrlHandler::~MissingUrlHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 34 · prototype

```
FbxProcessorXRefCopy::MissingUrlHandler::~MissingUrlHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817805"></a>

## FbxProcessorXRefCopy::MissingUrlHandler::MissingUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 35 · prototype

```
void FbxProcessorXRefCopy::MissingUrlHandler::MissingUrl(const FbxString & pUrl,const FbxProperty &)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817806"></a>

## FbxProcessorXRefCopy::PropertyUpdate::PropertyUpdate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 84 · function

```
FbxProcessorXRefCopy::PropertyUpdate::PropertyUpdate()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1817807"></a>

## FbxProcessorXRefCopy::PropertyUpdate::PropertyUpdate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 85 · function

```
FbxProcessorXRefCopy::PropertyUpdate::PropertyUpdate(const FbxProperty & pProp,const FbxString & pVal)
```

AST · строки 85–86

```
85 Инициализирует — : mProperty(pProp), mOriginalValue(pVal)
86 Пустое тело функции.
```

<a id="sym-1817808"></a>

## FbxProcessorXRefCopy::PropertyUpdate::operator <

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 88 · function

```
bool FbxProcessorXRefCopy::PropertyUpdate::operator <(const PropertyUpdate & pOther) const
```

AST · строки 88–91

```
90 Возвращает strcmp(mProperty.GetName(), pOther.mProperty.GetName()) < 0
```

<a id="sym-1817809"></a>

## FbxProcessorXRefCopy::GetUpdatedProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 101 · prototype

```
PropertyUpdateMap & FbxProcessorXRefCopy::GetUpdatedProperties()
```

Комментарий исходника

```
All properties that were updated, with their original value.
Will always be empty if TrackUpdatedProperties
was not set before calling ProcessCollection/ProcessObject.
NOT cleared before each processing run.
```

<a id="sym-1817810"></a>

## FbxProcessorXRefCopy::RevertPropertyChanges

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 106 · prototype

```
void FbxProcessorXRefCopy::RevertPropertyChanges()
```

Комментарий исходника

```
If property tracking was enabled, goes through and reverts all changes
to the properties.  Does not un-copy the files, naturally.
```

<a id="sym-1817811"></a>

## FbxProcessorXRefCopy::AutoRevertPropertyChanges::AutoRevertPropertyChanges

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 113 · function

```
FbxProcessorXRefCopy::AutoRevertPropertyChanges::AutoRevertPropertyChanges(FbxProcessorXRefCopy * pCopy)
```

AST · строки 113–113

```
113 Инициализирует — : mXRefCopy(pCopy)
113 Пустое тело функции.
```

<a id="sym-1817812"></a>

## FbxProcessorXRefCopy::AutoRevertPropertyChanges::~AutoRevertPropertyChanges

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 114 · function

```
FbxProcessorXRefCopy::AutoRevertPropertyChanges::~AutoRevertPropertyChanges()
```

AST · строки 114–118

```
116 Если ( mXRefCopy )
117   Вызывает mXRefCopy->RevertPropertyChanges()
```

<a id="sym-1817813"></a>

## FbxProcessorXRefCopy::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 128 · prototype

```
void FbxProcessorXRefCopy::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817814"></a>

## FbxProcessorXRefCopy::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 129 · prototype

```
void FbxProcessorXRefCopy::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817815"></a>

## FbxProcessorXRefCopy::ShouldCopyFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 135 · prototype

```
bool FbxProcessorXRefCopy::ShouldCopyFile(const FbxString & pTarget,const FbxString & pSource) const
```

Комментарий исходника

```
Implements the rules specified for the ForceCopy property.
Also checks the ForceCopy property.
```

<a id="sym-1817816"></a>

## FbxProcessorXRefCopy::internal_ProcessCollectionBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 137 · prototype

```
bool FbxProcessorXRefCopy::internal_ProcessCollectionBegin(FbxCollection * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817817"></a>

## FbxProcessorXRefCopy::internal_ProcessCollectionEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 138 · prototype

```
bool FbxProcessorXRefCopy::internal_ProcessCollectionEnd(FbxCollection * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817818"></a>

## FbxProcessorXRefCopy::internal_ProcessObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 139 · prototype

```
bool FbxProcessorXRefCopy::internal_ProcessObject(FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817819"></a>

## FbxProcessorXRefCopy::ProcessPathProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 140 · prototype

```
bool FbxProcessorXRefCopy::ProcessPathProperty(FbxProperty & pProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817820"></a>

## FbxProcessorXRefCopy::ValidPropertyForXRefCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxref.h, строка 141 · prototype

```
bool FbxProcessorXRefCopy::ValidPropertyForXRefCopy(FbxObject * pObject,FbxProperty & lProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817821"></a>

## FbxProcessorXRefCopyUserLibrary::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxrefuserlib.h, строка 27 · prototype

```
FbxProcessorXRefCopyUserLibrary::FBXSDK_OBJECT_DECLARE(FbxProcessorXRefCopyUserLibrary,FbxProcessorXRefCopy)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1817822"></a>

## FbxProcessorXRefCopyUserLibrary::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxrefuserlib.h, строка 57 · prototype

```
void FbxProcessorXRefCopyUserLibrary::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817823"></a>

## FbxProcessorXRefCopyUserLibrary::ValidPropertyForXRefCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxprocessorxrefuserlib.h, строка 58 · prototype

```
bool FbxProcessorXRefCopyUserLibrary::ValidPropertyForXRefCopy(FbxObject * pObject,FbxProperty & lProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1817824"></a>

## FbxRenamingStrategyInterface::FbxRenamingStrategyInterface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 38 · prototype

```
FbxRenamingStrategyInterface::FbxRenamingStrategyInterface()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1817825"></a>

## FbxRenamingStrategyInterface::~FbxRenamingStrategyInterface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 41 · prototype

```
FbxRenamingStrategyInterface::~FbxRenamingStrategyInterface()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817826"></a>

## FbxRenamingStrategyInterface::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 44 · prototype

```
void FbxRenamingStrategyInterface::Clear()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817827"></a>

## FbxRenamingStrategyInterface::Rename

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 50 · prototype

```
bool FbxRenamingStrategyInterface::Rename(FbxNameHandler & pName)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817828"></a>

## FbxRenamingStrategyInterface::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 55 · prototype

```
FbxRenamingStrategyInterface * FbxRenamingStrategyInterface::Clone()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817829"></a>

## FbxRenamingStrategyNumber::FbxRenamingStrategyNumber

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 68 · prototype

```
FbxRenamingStrategyNumber::FbxRenamingStrategyNumber()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1817830"></a>

## FbxRenamingStrategyNumber::~FbxRenamingStrategyNumber

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 71 · prototype

```
FbxRenamingStrategyNumber::~FbxRenamingStrategyNumber()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817831"></a>

## FbxRenamingStrategyNumber::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 74 · prototype

```
void FbxRenamingStrategyNumber::Clear()
```

Комментарий исходника

```
! Resets internal state regarding assigned names.
```

<a id="sym-1817832"></a>

## FbxRenamingStrategyNumber::Rename

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 80 · prototype

```
bool FbxRenamingStrategyNumber::Rename(FbxNameHandler & pName)
```

Комментарий исходника

```
Rename a name if necessary to avoid name-clash issues.
\param pName The name to be renamed.
\return Return \c true on success, \c false otherwise.
```

<a id="sym-1817833"></a>

## FbxRenamingStrategyNumber::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 85 · prototype

```
FbxRenamingStrategyInterface * FbxRenamingStrategyNumber::Clone()
```

Комментарий исходника

```
Create a dynamic renaming strategy instance of the same type as the child class.
\return New instance.
```

<a id="sym-1817834"></a>

## FbxRenamingStrategyNumber::NameCell::NameCell

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 94 · function

```
FbxRenamingStrategyNumber::NameCell::NameCell(const char * pName)
```

AST · строки 94–98

```
94 Инициализирует — : mName(pName), mInstanceCount(0)
97 Пустое тело функции.
```

<a id="sym-1817835"></a>

## FbxRenamingStrategy::FbxRenamingStrategy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 134 · prototype

```
FbxRenamingStrategy::FbxRenamingStrategy(EDirection pMod,bool pOnCreationRun=false)
```

Комментарий исходника

```
Constructor.
\param pMod The mode describing the convention direction, from FBX format or to FBX format.
\param pOnCreationRun
```

<a id="sym-1817836"></a>

## FbxRenamingStrategy::~FbxRenamingStrategy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 137 · prototype

```
FbxRenamingStrategy::~FbxRenamingStrategy()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817837"></a>

## FbxRenamingStrategy::Rename

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 143 · prototype

```
bool FbxRenamingStrategy::Rename(FbxNameHandler & pName)
```

Комментарий исходника

```
Rename a name if necessary.
\param pName The name to be renamed.
\return Return \c true on success, \c false otherwise.
```

<a id="sym-1817838"></a>

## FbxRenamingStrategy::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 146 · prototype

```
void FbxRenamingStrategy::Clear()
```

Комментарий исходника

```
! Resets internal state regarding assigned names.
```

<a id="sym-1817839"></a>

## FbxRenamingStrategy::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 151 · prototype

```
FbxRenamingStrategyInterface * FbxRenamingStrategy::Clone()
```

Комментарий исходника

```
Create a dynamic renaming strategy instance of the same type as the child class.
\return New instance.
```

<a id="sym-1817840"></a>

## FbxRenamingStrategy::SetClashSolverType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 168 · prototype

```
void FbxRenamingStrategy::SetClashSolverType(EClashType pType)
```

Комментарий исходника

```
Setup the strategy to perform this algorithm
\param pType
```

<a id="sym-1817841"></a>

## FbxRenamingStrategy::GetNameSpace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 173 · function

```
char * FbxRenamingStrategy::GetNameSpace()
```

Возвращает результат mNameSpace.Buffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает mNameSpace.Buffer()
```

<a id="sym-1817842"></a>

## FbxRenamingStrategy::SetInNameSpaceSymbol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 178 · function

```
void FbxRenamingStrategy::SetInNameSpaceSymbol(FbxString pNameSpaceSymbol)
```

Выполняет присваивание mInNameSpaceSymbol из pNameSpaceSymbol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–178

```
178 Записывает в mInNameSpaceSymbol значение pNameSpaceSymbol
```

<a id="sym-1817843"></a>

## FbxRenamingStrategy::SetOutNameSpaceSymbol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 183 · function

```
void FbxRenamingStrategy::SetOutNameSpaceSymbol(FbxString pNameSpaceSymbol)
```

Выполняет присваивание mOutNameSpaceSymbol из pNameSpaceSymbol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–183

```
183 Записывает в mOutNameSpaceSymbol значение pNameSpaceSymbol
```

<a id="sym-1817844"></a>

## FbxRenamingStrategy::SetCaseSensibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 188 · function

```
void FbxRenamingStrategy::SetCaseSensibility(bool pIsCaseSensitive)
```

Выполняет присваивание mCaseSensitive из pIsCaseSensitive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в mCaseSensitive значение pIsCaseSensitive
```

<a id="sym-1817845"></a>

## FbxRenamingStrategy::SetReplaceNonAlphaNum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 193 · function

```
void FbxRenamingStrategy::SetReplaceNonAlphaNum(bool pReplaceNonAlphaNum)
```

Выполняет присваивание mReplaceNonAlphaNum из pReplaceNonAlphaNum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–193

```
193 Записывает в mReplaceNonAlphaNum значение pReplaceNonAlphaNum
```

<a id="sym-1817846"></a>

## FbxRenamingStrategy::SetFirstNotNum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 198 · function

```
void FbxRenamingStrategy::SetFirstNotNum(bool pFirstNotNum)
```

Выполняет присваивание mFirstNotNum из pFirstNotNum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–198

```
198 Записывает в mFirstNotNum значение pFirstNotNum
```

<a id="sym-1817847"></a>

## FbxRenamingStrategy::RenameUnparentNameSpace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 206 · prototype

```
bool FbxRenamingStrategy::RenameUnparentNameSpace(FbxNode * pNode,bool pIsRoot=false)
```

Комментарий исходника

```
Recursively renames all the unparented namespaced objects (Prefix mode) starting from this node.
\param pNode       Parent node.
\param pIsRoot     The root node.
\return            \c true if the "_NSclash" have been added to one or more node.
\remarks           This function adds "_NSclash" when it encounters an unparented namespaced object.
```

<a id="sym-1817848"></a>

## FbxRenamingStrategy::RemoveImportNameSpaceClash

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 213 · prototype

```
bool FbxRenamingStrategy::RemoveImportNameSpaceClash(FbxNode * pNode)
```

Комментарий исходника

```
Recursively removes all the unparented namespaced "key" starting from this node.
\param pNode     Parent node.
\return          \c true if successfully removed the "_NSclash" from one or more nodes.
\remarks         This function removes "_NSclash" when encountered. This is the opposite from RenameUnparentNameSpace.
```

<a id="sym-1817849"></a>

## FbxRenamingStrategy::GetParentsNameSpaceList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 219 · prototype

```
void FbxRenamingStrategy::GetParentsNameSpaceList(FbxNode * pNode,FbxArray<FbxString * > & pNameSpaceList)
```

Комментарий исходника

```
Recursively get all the namespace starting from this node's parent.
\param pNode                 Parent node.
\param pNameSpaceList        output the namespace list from pNode's parent to the root node.
```

<a id="sym-1817850"></a>

## FbxRenamingStrategy::PropagateNameSpaceChange

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 228 · prototype

```
bool FbxRenamingStrategy::PropagateNameSpaceChange(FbxNode * pNode,FbxString OldNS,FbxString NewNS)
```

Комментарий исходника

```
Recursively replace the namespace starting from this node to its children.
\param pNode        Current node.
\param OldNS        The old namespace to be replaced with the NewNs.
\param NewNS        The new namespace to replace OldNs.
\return             \c true if successfull
\remarks            This function only replaces the first occurence of OldNS with NewNS.
```

<a id="sym-1817851"></a>

## FbxRenamingStrategy::RenameToFBX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 235 · prototype

```
bool FbxRenamingStrategy::RenameToFBX(FbxNameHandler & pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817852"></a>

## FbxRenamingStrategy::RenameFromFBX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 236 · prototype

```
bool FbxRenamingStrategy::RenameFromFBX(FbxNameHandler & pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817853"></a>

## FbxRenamingStrategy::ReplaceNonAlphaNum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 237 · prototype

```
FbxString & FbxRenamingStrategy::ReplaceNonAlphaNum(FbxString & pName,const char * pReplace,bool pIgnoreNameSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817854"></a>

## FbxRenamingStrategy::NameCell::NameCell

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 244 · function

```
FbxRenamingStrategy::NameCell::NameCell(const char * pName)
```

AST · строки 244–248

```
244 Инициализирует — : mName(pName), mInstanceCount(0)
247 Пустое тело функции.
```

<a id="sym-1817855"></a>

## FbxSceneRenamer::FbxSceneRenamer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 285 · function

```
FbxSceneRenamer::FbxSceneRenamer(FbxScene * pScene)
```

Выполняет присваивание mScene из pScene. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–285

```
285 Записывает в mScene значение pScene
```

<a id="sym-1817856"></a>

## FbxSceneRenamer::~FbxSceneRenamer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 288 · function

```
FbxSceneRenamer::~FbxSceneRenamer()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1817857"></a>

## FbxSceneRenamer::RenameFor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 335 · prototype

```
void FbxSceneRenamer::RenameFor(ERenamingMode pMode)
```

Комментарий исходника

```
Rename the objects of the scene according the specific mode.
\param pMode A mode describing from which format to which format.
```

<a id="sym-1817858"></a>

## FbxSceneRenamer::ResolveNameClashing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategy.h, строка 342 · prototype

```
void FbxSceneRenamer::ResolveNameClashing(bool pFromFbx,bool pIgnoreNS,bool pIsCaseSensitive,bool pReplaceNonAlphaNum,bool pFirstNotNum,FbxString pInNameSpaceSymbol,FbxString pOutNameSpaceSymbol,bool pNoUnparentNS,bool pRemoveNameSpaceClash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817859"></a>

## FbxRenamingStrategyBase::FbxRenamingStrategyBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategybase.h, строка 31 · prototype

```
FbxRenamingStrategyBase::FbxRenamingStrategyBase()
```

Комментарий исходника

```
! Default constructor
```

<a id="sym-1817860"></a>

## FbxRenamingStrategyBase::FbxRenamingStrategyBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategybase.h, строка 36 · prototype

```
FbxRenamingStrategyBase::FbxRenamingStrategyBase(char pNameSpaceSymbol)
```

Комментарий исходника

```
Constructor.
\param pNameSpaceSymbol
```

<a id="sym-1817861"></a>

## FbxRenamingStrategyBase::~FbxRenamingStrategyBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategybase.h, строка 39 · prototype

```
FbxRenamingStrategyBase::~FbxRenamingStrategyBase()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817862"></a>

## FbxRenamingStrategyBase::DecodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategybase.h, строка 45 · prototype

```
bool FbxRenamingStrategyBase::DecodeScene(FbxScene * pScene)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817863"></a>

## FbxRenamingStrategyBase::EncodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategybase.h, строка 51 · prototype

```
bool FbxRenamingStrategyBase::EncodeScene(FbxScene * pScene)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817864"></a>

## FbxRenamingStrategyBase::DecodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategybase.h, строка 57 · prototype

```
bool FbxRenamingStrategyBase::DecodeString(FbxNameHandler & pString)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817865"></a>

## FbxRenamingStrategyBase::EncodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategybase.h, строка 64 · prototype

```
bool FbxRenamingStrategyBase::EncodeString(FbxNameHandler & pString,bool pIsPropertyName=false)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1817866"></a>

## FbxRenamingStrategyBase::CleanUp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategybase.h, строка 67 · prototype

```
void FbxRenamingStrategyBase::CleanUp()
```

Комментарий исходника

```
! clean up the name cells.
```

<a id="sym-1817867"></a>

## FbxRenamingStrategyBase::NameCell::NameCell

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategybase.h, строка 75 · function

```
FbxRenamingStrategyBase::NameCell::NameCell(const char * pName)
```

AST · строки 75–79

```
75 Инициализирует — : mName(pName), mInstanceCount(0)
78 Пустое тело функции.
```

<a id="sym-1817868"></a>

## FbxRenamingStrategyFbx5::FbxRenamingStrategyFbx5

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx5.h, строка 30 · prototype

```
FbxRenamingStrategyFbx5::FbxRenamingStrategyFbx5()
```

Комментарий исходника

```
! Default constructor
```

<a id="sym-1817869"></a>

## FbxRenamingStrategyFbx5::~FbxRenamingStrategyFbx5

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx5.h, строка 33 · prototype

```
FbxRenamingStrategyFbx5::~FbxRenamingStrategyFbx5()
```

Комментарий исходника

```
! Destructor
```

<a id="sym-1817870"></a>

## FbxRenamingStrategyFbx5::DecodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx5.h, строка 39 · prototype

```
bool FbxRenamingStrategyFbx5::DecodeScene(FbxScene * pScene)
```

Комментарий исходника

```
This method put all the names in the scene back to the original values
\param pScene
\return Returns true if some names have been modified.
```

<a id="sym-1817871"></a>

## FbxRenamingStrategyFbx5::EncodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx5.h, строка 45 · prototype

```
bool FbxRenamingStrategyFbx5::EncodeScene(FbxScene * pScene)
```

Комментарий исходника

```
This method renames all the names in the scene
\param pScene
\return Returns true if some names have been modified.
```

<a id="sym-1817872"></a>

## FbxRenamingStrategyFbx5::DecodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx5.h, строка 51 · prototype

```
bool FbxRenamingStrategyFbx5::DecodeString(FbxNameHandler & pName)
```

Комментарий исходника

```
This method find the original name of a given string
\param pName
\return Returns true if the name has been modified.
```

<a id="sym-1817873"></a>

## FbxRenamingStrategyFbx5::EncodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx5.h, строка 58 · prototype

```
bool FbxRenamingStrategyFbx5::EncodeString(FbxNameHandler & pName,bool pIsPropertyName=false)
```

Комментарий исходника

```
This method find the renaming name of a given string
\param pName
\param pIsPropertyName
\return Returns true if the name has been modified.
```

<a id="sym-1817874"></a>

## FbxRenamingStrategyFbx5::CleanUp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx5.h, строка 61 · prototype

```
void FbxRenamingStrategyFbx5::CleanUp()
```

Комментарий исходника

```
! clean up the name cells.
```

<a id="sym-1817875"></a>

## FbxRenamingStrategyFbx6::FbxRenamingStrategyFbx6

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx6.h, строка 30 · prototype

```
FbxRenamingStrategyFbx6::FbxRenamingStrategyFbx6()
```

Комментарий исходника

```
! Default constructor
```

<a id="sym-1817876"></a>

## FbxRenamingStrategyFbx6::~FbxRenamingStrategyFbx6

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx6.h, строка 33 · prototype

```
FbxRenamingStrategyFbx6::~FbxRenamingStrategyFbx6()
```

Комментарий исходника

```
! Destructor
```

<a id="sym-1817877"></a>

## FbxRenamingStrategyFbx6::DecodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx6.h, строка 39 · prototype

```
bool FbxRenamingStrategyFbx6::DecodeScene(FbxScene * pScene)
```

Комментарий исходника

```
This method put all the names in the scene back to the original values
\param pScene
\return Returns true if some names have been modified.
```

<a id="sym-1817878"></a>

## FbxRenamingStrategyFbx6::EncodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx6.h, строка 45 · prototype

```
bool FbxRenamingStrategyFbx6::EncodeScene(FbxScene * pScene)
```

Комментарий исходника

```
This method renames all the names in the scene
\param pScene
\return Returns true if some names have been modified.
```

<a id="sym-1817879"></a>

## FbxRenamingStrategyFbx6::DecodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx6.h, строка 51 · prototype

```
bool FbxRenamingStrategyFbx6::DecodeString(FbxNameHandler & pName)
```

Комментарий исходника

```
This method find the original name of a given string
\param pName
\return Returns true if the name has been modified.
```

<a id="sym-1817880"></a>

## FbxRenamingStrategyFbx6::EncodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx6.h, строка 58 · prototype

```
bool FbxRenamingStrategyFbx6::EncodeString(FbxNameHandler & pName,bool pIsPropertyName=false)
```

Комментарий исходника

```
This method find the renaming name of a given string
\param pName
\param pIsPropertyName
\return Returns true if the name has been modified.
```

<a id="sym-1817881"></a>

## FbxRenamingStrategyFbx6::CleanUp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx6.h, строка 61 · prototype

```
void FbxRenamingStrategyFbx6::CleanUp()
```

Комментарий исходника

```
! clean up the name cells.
```

<a id="sym-1817882"></a>

## FbxRenamingStrategyFbx7::FbxRenamingStrategyFbx7

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx7.h, строка 25 · prototype

```
FbxRenamingStrategyFbx7::FbxRenamingStrategyFbx7()
```

Вхождение вызова · строки 25–25

```
25 В теле другой функции вызывается FbxRenamingStrategyFbx7(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817883"></a>

## FbxRenamingStrategyFbx7::~FbxRenamingStrategyFbx7

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx7.h, строка 26 · prototype

```
FbxRenamingStrategyFbx7::~FbxRenamingStrategyFbx7()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817884"></a>

## FbxRenamingStrategyFbx7::CleanUp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx7.h, строка 28 · prototype

```
void FbxRenamingStrategyFbx7::CleanUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817885"></a>

## FbxRenamingStrategyFbx7::DecodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx7.h, строка 29 · prototype

```
bool FbxRenamingStrategyFbx7::DecodeScene(FbxScene * pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817886"></a>

## FbxRenamingStrategyFbx7::EncodeScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx7.h, строка 30 · prototype

```
bool FbxRenamingStrategyFbx7::EncodeScene(FbxScene * pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817887"></a>

## FbxRenamingStrategyFbx7::DecodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx7.h, строка 31 · prototype

```
bool FbxRenamingStrategyFbx7::DecodeString(FbxNameHandler & pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817888"></a>

## FbxRenamingStrategyFbx7::EncodeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyfbx7.h, строка 32 · prototype

```
bool FbxRenamingStrategyFbx7::EncodeString(FbxNameHandler & pName,bool pIsPropertyName=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817889"></a>

## FbxRenamingStrategyUtils::EncodeNonAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyutilities.h, строка 53 · prototype

```
bool FbxRenamingStrategyUtils::EncodeNonAlpha(FbxString & pString,bool pFirstCharMustBeAlphaOnly=false,FbxString pPermittedChars="",bool p8bitCharsOnly=true)
```

Комментарий исходника

```
Check if the string has non alphanumeric characters and replace them with a special string containing a prefix and 
the character code. 
\param pString  String to be processed. The result of the conversion is also returned in this string.
\param pFirstCharMustBeAlphaOnly  This flag tells whether the first char of the string must be alpha only. Its default
                                  value is \c false.
\param pPermittedChars   List of non alphanumeric characters that do not require to be converted because already 
                         supported by the destination application. When encountered, these characters are simply 
                         skipped and left as is.
\param p8bitCharsOnly When \c true, this flag tells the routine that only 8 bit coded characters can be 
                      represented by the encoding format (see note below). If set to \c false, the range of supported
                      character is increased and the memory usage may be less. But the routine will perform slower 
                      because of the internal conversions required.
\return Returns \c true if at least one character in \c pString has been encoded.
\note   The encoding string depends on the value of \c p8bitCharsOnly argument. When this parameter value is \c true, 
        each non-alphanumeric character is replaced with FBXASC### (where ### is the decimal code of the character). 
        Inversely, when the value is \c false, each non-alphanumeric characters is replaced with FBXCHR##### (where 
        ##### is the hexadecimal representation of the character code).
```

<a id="sym-1817890"></a>

## FbxRenamingStrategyUtils::DecodeNonAlpha

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyutilities.h, строка 59 · prototype

```
bool FbxRenamingStrategyUtils::DecodeNonAlpha(FbxString & pString)
```

Комментарий исходника

```
Take a string that has been encoded by EncodeNonAlpha and re-extract the non-alphanumeric values.
\param pString String to be processed. The result of the conversion is also returned in this string.
\return Returns \c true if the \c pString argument has been decoded.
```

<a id="sym-1817891"></a>

## FbxRenamingStrategyUtils::EncodeDuplicate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyutilities.h, строка 67 · prototype

```
bool FbxRenamingStrategyUtils::EncodeDuplicate(FbxString & pString,int pInstanceNumber=0)
```

Комментарий исходника

```
This method will add the _ncl1_ with the provided pInstanceNumber to the string
\param pString
\param pInstanceNumber  Its default value is 0.
\return Always returns true.
\remarks please ALWAYS call Encode Duplicate BEFORE Encode Case Insensitive.
```

<a id="sym-1817892"></a>

## FbxRenamingStrategyUtils::DecodeDuplicate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyutilities.h, строка 73 · prototype

```
bool FbxRenamingStrategyUtils::DecodeDuplicate(FbxString & pString)
```

Комментарий исходника

```
This method will remove the _ncl1_xxx from the given string
\param pString
\return Returns true if the pString has been modified
```

<a id="sym-1817893"></a>

## FbxRenamingStrategyUtils::EncodeCaseInsensitive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyutilities.h, строка 81 · prototype

```
bool FbxRenamingStrategyUtils::EncodeCaseInsensitive(FbxString & pString,const FbxString pString2)
```

Комментарий исходника

```
This method will compare pString and pString2, set pString to pString2 and append the ncl2 suffix to it
\param pString
\param pString2
\return Returns true if the pString has been modified
\remarks pString and pString2 must be identical except for casing.
```

<a id="sym-1817894"></a>

## FbxRenamingStrategyUtils::DecodeCaseInsensitive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyutilities.h, строка 87 · prototype

```
bool FbxRenamingStrategyUtils::DecodeCaseInsensitive(FbxString & pString)
```

Комментарий исходника

```
This method will decode a string that has a ncl2 to it
\param pString
\return Returns true if the pString has been modified
```

<a id="sym-1817895"></a>

## FbxRenamingStrategyUtils::NoPrefixName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyutilities.h, строка 93 · prototype

```
FbxString FbxRenamingStrategyUtils::NoPrefixName(const char * pName)
```

Комментарий исходника

```
Returns a name with its prefix removed.
\param pName    A name containing a prefix.
\return         The part of pName following the "::"
```

<a id="sym-1817896"></a>

## FbxRenamingStrategyUtils::NoPrefixName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrenamingstrategyutilities.h, строка 99 · prototype

```
FbxString FbxRenamingStrategyUtils::NoPrefixName(FbxString & pName)
```

Комментарий исходника

```
Returns a name with its prefix removed.
\param pName    A name containing a prefix.
\return         The part of pName following the "::"
```

<a id="sym-1817897"></a>

## FbxRootNodeUtility::RemoveAllFbxRoots

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrootnodeutility.h, строка 44 · prototype

```
bool FbxRootNodeUtility::RemoveAllFbxRoots(FbxScene * pScene)
```

Комментарий исходника

```
This method strips the scene of all Fbx_Root nodes.
\param pScene     The scene to convert
\return           \c true if successful, \c false otherwise.
\remarks          Converts the children of any Fbx_Roots to the orientation
                  and units that the Fbx_Root transformation represented.
                  The scene should look unchanged.
```

<a id="sym-1817898"></a>

## FbxRootNodeUtility::InsertFbxRoot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrootnodeutility.h, строка 54 · prototype

```
bool FbxRootNodeUtility::InsertFbxRoot(FbxScene * pScene,const FbxAxisSystem & pDstAxis,const FbxSystemUnit & pDstUnit,const FbxSystemUnit::ConversionOptions & pUnitOptions=FbxSystemUnit::DefaultConversionOptions)
```

Комментарий исходника

```
Inserts an Fbx_Root node into the scene to orient the 
scene from its axis and unit systems to the specified ones.
\param pScene            The scene to convert
\param pDstAxis          Destination axis.
\param pDstUnit          Destination unit
\param pUnitOptions      Unit conversion options
```

<a id="sym-1817899"></a>

## FbxRootNodeUtility::IsFbxRootNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrootnodeutility.h, строка 63 · prototype

```
bool FbxRootNodeUtility::IsFbxRootNode(FbxNode * pNode)
```

Комментарий исходника

```
Check if a node is an Fbx_Root node
\param pNode     The node to query
\return          \c true if pNode is a Fbx_Root node, false otherwise
```

<a id="sym-1817900"></a>

## FbxRootNodeUtility::FbxRootNodeUtility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrootnodeutility.h, строка 70 · prototype

```
FbxRootNodeUtility::FbxRootNodeUtility()
```

Вхождение вызова · строки 70–70

```
70 В теле другой функции вызывается FbxRootNodeUtility(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817901"></a>

## FbxRootNodeUtility::FbxRootNodeUtility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrootnodeutility.h, строка 71 · prototype

```
FbxRootNodeUtility::FbxRootNodeUtility(const FbxRootNodeUtility & pOther)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817902"></a>

## FbxRootNodeUtility::~FbxRootNodeUtility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxrootnodeutility.h, строка 72 · prototype

```
FbxRootNodeUtility::~FbxRootNodeUtility()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817903"></a>

## FbxSceneCheckUtility::FbxSceneCheckUtility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 55 · prototype

```
FbxSceneCheckUtility::FbxSceneCheckUtility(const FbxScene * pScene,FbxStatus * pStatus=NULL,FbxArray<FbxString * > * pDetails=NULL)
```

Комментарий исходника

```
Construct the object
\param pScene  Input scene to check
\param pStatus FbxStatus object to set error codes in (optional)
\param pDetails Details messages of issues found (optional)

\remark The Details array and its content must be cleared by the caller
```

<a id="sym-1817904"></a>

## FbxSceneCheckUtility::~FbxSceneCheckUtility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 56 · prototype

```
FbxSceneCheckUtility::~FbxSceneCheckUtility()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817905"></a>

## FbxSceneCheckUtility::Validate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 67 · prototype

```
bool FbxSceneCheckUtility::Validate(ECheckMode pCheckMode=eCheckCycles,bool pTryToRemoveBadData=false)
```

Комментарий исходника

```
Check for issues in the scene
\param pCheckMode Identify what kind of checks to perform
\param pTryToRemoveBadData If set, this class will try to destroy the objects that contains bad data
       as specified by the check mode flags.
\return	\false if any issue is found in the scene
\remark  Depending on the check mode settings, the processing time can increase dramatically.
\remark  If a status and/or details object is provided, the error code is set and, details info is
logged.
```

<a id="sym-1817906"></a>

## FbxSceneCheckUtility::Validate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 73 · prototype

```
bool FbxSceneCheckUtility::Validate(FbxGeometry * pGeom,int pCheckMode=eCheckGeometryData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817907"></a>

## FbxSceneCheckUtility::ValidateArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 76 · prototype

```
bool FbxSceneCheckUtility::ValidateArray(T * pData,int pNbItems,T pMinVal,T pMaxVal,T * pFixVal=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817908"></a>

## FbxSceneCheckUtility::ValidateMappingMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 79 · prototype

```
bool FbxSceneCheckUtility::ValidateMappingMode(FbxLayerElement::EMappingMode pMappingMode)
```

Комментарий исходника

```
Check functions return true if valid, false otherwise
```

<a id="sym-1817909"></a>

## FbxSceneCheckUtility::ValidateReferenceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 80 · prototype

```
bool FbxSceneCheckUtility::ValidateReferenceMode(FbxLayerElement::EReferenceMode pReferenceMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817910"></a>

## FbxSceneCheckUtility::ValidateSurfaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 81 · prototype

```
bool FbxSceneCheckUtility::ValidateSurfaceMode(FbxGeometry::ESurfaceMode pSurfaceMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817911"></a>

## FbxSceneCheckUtility::ExpectedNbItems

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 84 · prototype

```
int FbxSceneCheckUtility::ExpectedNbItems(const FbxGeometryBase * pGeom,FbxLayerElement::EMappingMode pMappingMode)
```

Комментарий исходника

```
Return 0 if an error is detected or the expected size of the reference array based on the mapping & reference modes
```

<a id="sym-1817912"></a>

## FbxSceneCheckUtility::ValidateObjectData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 90 · prototype

```
bool FbxSceneCheckUtility::ValidateObjectData(const FbxNurbs * pNurbs)
```

Комментарий исходника

```
Validate that the data in the given structure is within acceptable ranges
return \false if any issue is found
```

<a id="sym-1817913"></a>

## FbxSceneCheckUtility::ValidateObjectData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 91 · prototype

```
bool FbxSceneCheckUtility::ValidateObjectData(const FbxNurbsCurve * pNurbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817914"></a>

## FbxSceneCheckUtility::ValidateObjectData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 92 · prototype

```
bool FbxSceneCheckUtility::ValidateObjectData(const FbxNurbsSurface * pNurbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817915"></a>

## FbxSceneCheckUtility::HaveCycles

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 95 · prototype

```
bool FbxSceneCheckUtility::HaveCycles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817916"></a>

## FbxSceneCheckUtility::HaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 96 · prototype

```
bool FbxSceneCheckUtility::HaveInvalidData(int pCheckMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817917"></a>

## FbxSceneCheckUtility::FbxSceneCheckUtility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 99 · prototype

```
FbxSceneCheckUtility::FbxSceneCheckUtility()
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается FbxSceneCheckUtility(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1817918"></a>

## FbxSceneCheckUtility::FbxSceneCheckUtility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 100 · prototype

```
FbxSceneCheckUtility::FbxSceneCheckUtility(const FbxSceneCheckUtility & pOther)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817919"></a>

## FbxSceneCheckUtility::CheckMappingMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 102 · prototype

```
bool FbxSceneCheckUtility::CheckMappingMode(FbxLayerElement::EMappingMode pMappingMode,const FbxString & pPrefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817920"></a>

## FbxSceneCheckUtility::CheckReferenceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 103 · prototype

```
bool FbxSceneCheckUtility::CheckReferenceMode(FbxLayerElement::EReferenceMode pReferenceMode,const FbxString & pPrefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817921"></a>

## FbxSceneCheckUtility::CheckSurfaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 104 · prototype

```
bool FbxSceneCheckUtility::CheckSurfaceMode(FbxGeometry::ESurfaceMode pSurfaceMode,const FbxString & pPrefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817922"></a>

## FbxSceneCheckUtility::CheckSurfaceType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 107 · prototype

```
bool FbxSceneCheckUtility::CheckSurfaceType(T pSurfaceType,const FbxString & pPrefix,const char * pDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817923"></a>

## FbxSceneCheckUtility::ResetLayerElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 116 · prototype

```
bool FbxSceneCheckUtility::ResetLayerElement(FbxLayerElementTemplate<T> * pLET,FbxString & pMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817924"></a>

## FbxSceneCheckUtility::CheckLayerElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 119 · prototype

```
bool FbxSceneCheckUtility::CheckLayerElement(FbxLayerElementTemplate<T> * pLET,int pMaxCount,const char * pId,const FbxString & pPrefix,int pRestriction=eNoRestriction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817925"></a>

## FbxSceneCheckUtility::MeshHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 125 · prototype

```
bool FbxSceneCheckUtility::MeshHaveInvalidData(int pCheckMode,FbxGeometry * pGeom,const FbxString & pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817926"></a>

## FbxSceneCheckUtility::NurbsHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 126 · prototype

```
bool FbxSceneCheckUtility::NurbsHaveInvalidData(int pCheckMode,FbxGeometry * pGeom,const FbxString & pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817927"></a>

## FbxSceneCheckUtility::LineHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 127 · prototype

```
bool FbxSceneCheckUtility::LineHaveInvalidData(int pCheckMode,FbxGeometry * pGeom,const FbxString & pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817928"></a>

## FbxSceneCheckUtility::GeometryHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 128 · prototype

```
bool FbxSceneCheckUtility::GeometryHaveInvalidData(int pCheckMode,FbxGeometry * pGeom,const FbxString & pBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817929"></a>

## FbxSceneCheckUtility::LayersHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 130 · prototype

```
bool FbxSceneCheckUtility::LayersHaveInvalidData(FbxGeometryBase * pGeom,const FbxString & pBase,int pNbConnectedMaterials=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817930"></a>

## FbxSceneCheckUtility::ClusterHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 131 · prototype

```
bool FbxSceneCheckUtility::ClusterHaveInvalidData(FbxCluster * pCluster,const FbxString & pBase,int lMaxValue=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817931"></a>

## FbxSceneCheckUtility::ShapeHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 133 · prototype

```
bool FbxSceneCheckUtility::ShapeHaveInvalidData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817932"></a>

## FbxSceneCheckUtility::SelectionNodeHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 134 · prototype

```
bool FbxSceneCheckUtility::SelectionNodeHaveInvalidData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817933"></a>

## FbxSceneCheckUtility::GlobalSettingsHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 135 · prototype

```
bool FbxSceneCheckUtility::GlobalSettingsHaveInvalidData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817934"></a>

## FbxSceneCheckUtility::AnimationHaveInvalidData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 137 · prototype

```
bool FbxSceneCheckUtility::AnimationHaveInvalidData(int pCheckMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817935"></a>

## FbxSceneCheckUtility::AnimationHaveEmptyLayers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 138 · prototype

```
bool FbxSceneCheckUtility::AnimationHaveEmptyLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817936"></a>

## FbxSceneCheckUtility::AnimationHaveInvalidCurveData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxscenecheckutility.h, строка 139 · prototype

```
bool FbxSceneCheckUtility::AnimationHaveInvalidCurveData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817937"></a>

## FbxAccumulatorEntry::FbxAccumulatorEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 58 · prototype

```
FbxAccumulatorEntry::FbxAccumulatorEntry(EClass pAEClass,const FbxString & pName,const FbxString & pDescr,FbxString pDetail="",bool pMuteState=true)
```

Комментарий исходника

```
Constructor.
\param pAEClass     Specify the category for this entry.
\param pName        Identifies this entry (more than one object can have the same name).
\param pDescr       The description of the entry. This is the common message. The details
                       are added separately by the FbxUserNotification classes.
\param pDetail      A list of detail string that will be copied into the local array.
\param pMuteState   Whether this entry is muted.
\remarks            By default the object is muted so it does not get processed by the low level
                    output routines of the UserNotification accumulator. The entry gets activated 
                    (unmuted) by the calls to AddDetail() in the accumulator.
```

<a id="sym-1817938"></a>

## FbxAccumulatorEntry::FbxAccumulatorEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 65 · prototype

```
FbxAccumulatorEntry::FbxAccumulatorEntry(const FbxAccumulatorEntry & pAE,bool pSkipDetails)
```

Комментарий исходника

```
Copy Constructor.
\param pAE Another FbxAccumulatorEntry object to be copied.
\param pSkipDetails Flag to skip details.
```

<a id="sym-1817939"></a>

## FbxAccumulatorEntry::~FbxAccumulatorEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 68 · prototype

```
FbxAccumulatorEntry::~FbxAccumulatorEntry()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817940"></a>

## FbxAccumulatorEntry::GetClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 71 · prototype

```
EClass FbxAccumulatorEntry::GetClass() const
```

Комментарий исходника

```
! Returns the category class of this entry.
```

<a id="sym-1817941"></a>

## FbxAccumulatorEntry::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 74 · prototype

```
FbxString FbxAccumulatorEntry::GetName() const
```

Комментарий исходника

```
! Returns the name of this entry.
```

<a id="sym-1817942"></a>

## FbxAccumulatorEntry::GetDescription

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 77 · prototype

```
FbxString FbxAccumulatorEntry::GetDescription() const
```

Комментарий исходника

```
! Returns the description of this entry.
```

<a id="sym-1817943"></a>

## FbxAccumulatorEntry::GetDetailsCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 80 · prototype

```
int FbxAccumulatorEntry::GetDetailsCount() const
```

Комментарий исходника

```
! Returns the number of details stored.
```

<a id="sym-1817944"></a>

## FbxAccumulatorEntry::GetDetail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 88 · prototype

```
const FbxString * FbxAccumulatorEntry::GetDetail(int id) const
```

Комментарий исходника

```
Returns a pointer to one specific detail string (or NULL if the id is invalid).
Detail string is dynamic. One entry can have multiple detail strings to hold extra information.
For example, if one entry message is related to many FBX nodes, user can add these nodes' name as details.
\param id  The detail id.
\return Pointer to the specific detail.
```

<a id="sym-1817945"></a>

## FbxAccumulatorEntry::IsMuted

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 91 · prototype

```
bool FbxAccumulatorEntry::IsMuted() const
```

Комментарий исходника

```
! Returns True if this entry is muted.
```

<a id="sym-1817946"></a>

## FbxAccumulatorEntry::GetDetails

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 94 · prototype

```
FbxArray<FbxString * > & FbxAccumulatorEntry::GetDetails()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817947"></a>

## FbxAccumulatorEntry::Mute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 95 · prototype

```
void FbxAccumulatorEntry::Mute(bool pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1817948"></a>

## FbxUserNotification::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 125 · prototype

```
FbxUserNotification * FbxUserNotification::Create(FbxManager * pManager,const FbxString & pLogFileName,const FbxString & pSessionDescription)
```

Комментарий исходника

```
Create and initialize user notification object for the SDK manager.
One SDK manager has one global user notification object.
If the SDK manager already has global user notification object, the function will do nothing.

\param pManager
\param pLogFileName            Name of the log file that will be open in the directory 
                               defined by the GetLogFilePath method.
\param pSessionDescription     This string is used to separate session logs in the file.
\return    the global user notification object owned by the SDK manager.
```

<a id="sym-1817949"></a>

## FbxUserNotification::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 132 · prototype

```
void FbxUserNotification::Destroy(FbxManager * pManager)
```

Комментарий исходника

```
Destroy the global user notification object owned by the SDK manager.
```

<a id="sym-1817950"></a>

## FbxUserNotification::FbxUserNotification

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 149 · prototype

```
FbxUserNotification::FbxUserNotification(FbxManager * pManager,FbxString const & pLogFileName,FbxString const & pSessionDescription)
```

Комментарий исходника

```
Instantiate a FbxUserNotification but leave it uninitialized. The caller must
explicitly call InitAccumulator to initialize it and ClearAccumulator when finished
using it.
\param pManager
\param pLogFileName            Name of the log file that will be open in the directory 
                               defined by the GetLogFilePath method.
\remarks                       If pLogFileName is an empty string the log file does not get created and any
                               output sent to it is lost.
\param pSessionDescription     This string is used to separate session logs in the file.
\remarks                       If the specified log file already exists, messages are appended to it. This
                               class never deletes the log file. Derived classes may delete the log file 
                               before opening (it must be done in the constructor because the log file is 
                               opened in the InitAccumulator) or at the end of the processing in the 
                               PostTerminate method.
```

<a id="sym-1817951"></a>

## FbxUserNotification::~FbxUserNotification

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 154 · prototype

```
FbxUserNotification::~FbxUserNotification()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1817952"></a>

## FbxUserNotification::InitAccumulator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 162 · prototype

```
void FbxUserNotification::InitAccumulator()
```

Комментарий исходника

```
Accumulator is to hold the notification entries. User can add entries to it.
This method must be called before using the Accumulator. It opens the log file and
calls AccumulatorInit followed by OpenExtraDevices. Failing to call this method
will prevent other actions except ClearAccumulator, GetLogFileName and GetLogFilePath.
```

<a id="sym-1817953"></a>

## FbxUserNotification::ClearAccumulator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 167 · prototype

```
void FbxUserNotification::ClearAccumulator()
```

Комментарий исходника

```
This method must be called when the Accumulator is no longer needed. It calls 
CloseExtraDevices, followed by the AccumulatorClear, and then closes the log file.
```

<a id="sym-1817954"></a>

## FbxUserNotification::AddEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 197 · prototype

```
int FbxUserNotification::AddEntry(const int pID,const FbxString & pName,const FbxString & pDescr,FbxAccumulatorEntry::EClass pClass=FbxAccumulatorEntry::eWarning)
```

Комментарий исходника

```
Adds one entry into the accumulator.
\param pID          This entry unique ID.
\param pName        This entry name.
\param pDescr       The description of this entry.
\param pClass       The category of this entry.
\return             The ID of the newly allocated entry. This ID is pEntryId.
```

<a id="sym-1817955"></a>

## FbxUserNotification::AddDetail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 207 · prototype

```
int FbxUserNotification::AddDetail(int pEntryId)
```

Комментарий исходника

```
Completes the accumulator entry (there can be more that one detail for each entry) and implicitly defines
the sequence of events. Each call to this method is internally recorded, making it possible to output each
notification in the order they have been defined. Also, when a detail is added to an entry, it is automatically unmuted
so it can be sent to the devices (muted FbxAccumulatorEntry objects are not processed).
\param pEntryId     The entry index (as returned by AddEntry).
\return             The id of the detail in the recorded sequence of events. This Id should be used when the call to
                    Output has the eSequencedDetails set as a source. If an error occurs, the returned value is -1
```

<a id="sym-1817956"></a>

## FbxUserNotification::AddDetail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 218 · prototype

```
int FbxUserNotification::AddDetail(int pEntryId,FbxString pString)
```

Комментарий исходника

```
Completes the accumulator entry (there can be more that one detail for each entry) and implicitly defines
the sequence of events. Each call to this method is internally recorded, making it possible to output each
notification in the order they have been defined. Also, when a detail is added to an entry, it is automatically unmuted
so it can be sent to the devices (muted FbxAccumulatorEntry objects are not processed).
\param pEntryId     The entry index (as returned by AddEntry).
\param pString      The detail string to add to the entry.
\return             The id of the detail in the recorded sequence of events. This Id should be used when the call to
                    Output has the eSequencedDetails set as a source. If an error occurs, the returned value is -1
```

<a id="sym-1817957"></a>

## FbxUserNotification::AddDetail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 229 · prototype

```
int FbxUserNotification::AddDetail(int pEntryId,FbxNode * pNode)
```

Комментарий исходника

```
Completes the accumulator entry (there can be more that one detail for each entry) and implicitly defines
the sequence of events. Each call to this method is internally recorded, making it possible to output each
notification in the order they have been defined. Also, when a detail is added to an entry, it is automatically unmuted
so it can be sent to the devices (muted FbxAccumulatorEntry objects are not processed).
\param pEntryId     The entry index (as returned by AddEntry).
\param pNode        The node to add to the entry.
\return             The id of the detail in the recorded sequence of events. This Id should be used when the call to
                    Output has the eSequencedDetails set as a source. If an error occurs, the returned value is -1
```

<a id="sym-1817958"></a>

## FbxUserNotification::GetNbEntries

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 232 · prototype

```
int FbxUserNotification::GetNbEntries() const
```

Комментарий исходника

```
! Returns the number of AccumulatorEntries currently stored in this accumulator.
```

<a id="sym-1817959"></a>

## FbxUserNotification::GetEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 239 · prototype

```
const FbxAccumulatorEntry * FbxUserNotification::GetEntry(int pEntryId)
```

Комментарий исходника

```
Get the specified FbxAccumulatorEntry.
\param pEntryId     ID of the entry to retrieve.
\return             Pointer to the specified entry, otherwise \c NULL if either the id is invalid or the Accumulator
                    is not properly initialized.
```

<a id="sym-1817960"></a>

## FbxUserNotification::GetEntryAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 246 · prototype

```
const FbxAccumulatorEntry * FbxUserNotification::GetEntryAt(int pEntryIndex) const
```

Комментарий исходника

```
Get the FbxAccumulatorEntry at the specified index.
\param pEntryIndex     index of the entry to retrieve.
\return                Pointer to the specified entry, otherwise \c NULL if either the index is invalid or the Accumulator
                       is not properly initialized..
```

<a id="sym-1817961"></a>

## FbxUserNotification::GetNbDetails

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 249 · prototype

```
int FbxUserNotification::GetNbDetails() const
```

Комментарий исходника

```
! Returns the number of Details recorded so far in this accumulator.
```

<a id="sym-1817962"></a>

## FbxUserNotification::GetDetail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 260 · prototype

```
int FbxUserNotification::GetDetail(int pDetailId,const FbxAccumulatorEntry * & pAE) const
```

Комментарий исходника

```
Get the specified detail.
\param pDetailId     Index of the detail. This is the id-th detail of type pClass as inserted
                     when the AddDetail 
\param pAE           Pointer to the FbxAccumulatorEntry object that contains the requested detail.
                     The returned valued can be NULL if an error occurred.
\return              The index of the detail to be used when calling the GetDetail of the FbxAccumulatorEntry.
\remarks             A value of -1 is acceptable and means that the FbxAccumulatorEntry has no details. However,
                     if pAE is NULL, the return value is meaningless.
```

<a id="sym-1817963"></a>

## FbxUserNotification::Output

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 287 · prototype

```
bool FbxUserNotification::Output(EOutputSource pOutSrc=eAccumulatorEntry,int pIndex=-1,bool pExtraDevicesOnly=false)
```

Комментарий исходника

```
Send the accumulator entries to the output devices.
This method needs to be explicitly called by the program that uses this
class. 
\param pOutSrc               Specify which data has to be sent to the output devices. Set to SEQUENCED_DETAILS
                             to send the Details in the recorded order. Set to ACCUMULATOR_ENTRY to send
                             each entry with its details regardless of the order in which the events occurred.
\param pIndex                If this parameter >= 0, only send the specified entry/detail index to the output devices.
                             Otherwise send all of them.
\param pExtraDevicesOnly     If this parameter is True, the output is not sent to the log file.
\remarks                     The pExtraDevicesOnly parameter is ignored if the log file has been disabled.
```

<a id="sym-1817964"></a>

## FbxUserNotification::OutputById

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 297 · prototype

```
bool FbxUserNotification::OutputById(EEntryID pId,EOutputSource pOutSrc=eAccumulatorEntry,bool pExtraDevicesOnly=false)
```

Комментарий исходника

```
Send the accumulator entry to the output devices.
\param pId                     Send the entry/detail that matching pIdx to the output devices,
                             otherwise send all of them.
\param pOutSrc               Specify which data has to be sent to the output devices. Set to SEQUENCED_DETAILS
                             to send the Details in the recorded order. Set to ACCUMULATOR_ENTRY to send
                             each entry with its details regardless of the order in which the events occurred..
\param pExtraDevicesOnly     If this parameter is True, the output is not sent to the log file.
```

<a id="sym-1817965"></a>

## FbxUserNotification::Output

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 308 · prototype

```
bool FbxUserNotification::Output(const FbxString & pName,const FbxString & pDescr,FbxAccumulatorEntry::EClass pClass,bool pExtraDevicesOnly=false)
```

Комментарий исходника

```
Send an immediate entry to the output devices.
This method bypasses the accumulator by sending the entry directly to the output devices
and discarding it right after. The internal accumulator lists are left unchanged by this call.
   \param pName                 This entry name.
   \param pDescr                The description of this entry.
\param pClass                The category of this entry.
\param pExtraDevicesOnly     If this parameter is True, the output is not sent to the log file.
\remarks                     The pExtraDevicesOnly parameter is ignored if the log file has been disabled.
```

<a id="sym-1817966"></a>

## FbxUserNotification::Output

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 317 · prototype

```
bool FbxUserNotification::Output(FbxUserNotificationFilteredIterator & pAEFIter,bool pExtraDevicesOnly=false)
```

Комментарий исходника

```
Sends the content of the iterator to the output devices.
This method bypasses the accumulator by sending each entry in the iterator directly to 
the output devices. The internal accumulator lists are left unchanged by this call.
   \param pAEFIter              The Filtered FbxAccumulatorEntry iterator object.
\param pExtraDevicesOnly     If this parameter is True, the output is not sent to the log file.
\remarks                     The pExtraDevicesOnly parameter is ignored if the log file has been disabled.
```

<a id="sym-1817967"></a>

## FbxUserNotification::SetLogMessageEmitter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 322 · prototype

```
void FbxUserNotification::SetLogMessageEmitter(FbxMessageEmitter * pLogMessageEmitter)
```

Комментарий исходника

```
Set log message emitter.
 \param pLogMessageEmitter   The new log message emitter.
```

<a id="sym-1817968"></a>

## FbxUserNotification::GetLogFilePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 332 · prototype

```
void FbxUserNotification::GetLogFilePath(FbxString & pPath)
```

Комментарий исходника

```
Returns the absolute path to the log file. If this method is not overridden in a derived class, it
 returns the TEMP directory.
\param pPath     The returned path.
```

<a id="sym-1817969"></a>

## FbxUserNotification::GetLogFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 335 · function

```
FbxString FbxUserNotification::GetLogFileName()
```

AST · строки 335–335

```
335 Возвращает mLogFileName
```

<a id="sym-1817970"></a>

## FbxUserNotification::AESequence::AESequence

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 345 · function

```
FbxUserNotification::AESequence::AESequence(FbxAccumulatorEntry * pAE,int pDetailId)
```

AST · строки 345–349

```
345 Инициализирует — : mAE(pAE), mDetailId(pDetailId)
348 Пустое тело функции.
```

<a id="sym-1817971"></a>

## FbxUserNotification::AESequence::AE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 352 · function

```
FbxAccumulatorEntry * FbxUserNotification::AESequence::AE()
```

AST · строки 352–352

```
352 Возвращает mAE
```

<a id="sym-1817972"></a>

## FbxUserNotification::AESequence::DetailId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 354 · function

```
int FbxUserNotification::AESequence::DetailId()
```

AST · строки 354–354

```
354 Возвращает mDetailId
```

<a id="sym-1817973"></a>

## FbxUserNotification::PostTerminate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 367 · prototype

```
bool FbxUserNotification::PostTerminate()
```

Комментарий исходника

```
Allow a derived class to finalize processing AFTER the log file handle has been
deleted. This may be required if the log file needs to be moved or shown.
\returns     True if the object is properly cleaned.
```

<a id="sym-1817974"></a>

## FbxUserNotification::AccumulatorInit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 372 · prototype

```
void FbxUserNotification::AccumulatorInit()
```

Комментарий исходника

```
Allow the implementation class to perform accumulator initializations before 
the Extra devices are opened. By default this method does nothing.
```

<a id="sym-1817975"></a>

## FbxUserNotification::AccumulatorClear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 377 · prototype

```
void FbxUserNotification::AccumulatorClear()
```

Комментарий исходника

```
Allow the implementation class to perform accumulator clear after the Extra devices are
closed. By default this method does nothing.
```

<a id="sym-1817976"></a>

## FbxUserNotification::OpenExtraDevices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 382 · prototype

```
void FbxUserNotification::OpenExtraDevices()
```

Комментарий исходника

```
Allow the implementation class to opens its output devices (called by InitAccumulator).
By default this method does nothing.
```

<a id="sym-1817977"></a>

## FbxUserNotification::SendToExtraDevices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 391 · prototype

```
bool FbxUserNotification::SendToExtraDevices(bool pOutputNow,FbxArray<FbxAccumulatorEntry * > & pEntries)
```

Комментарий исходника

```
Allow the implementation class to send all the accumulator entries to the devices.
By default this method loop trough all the elements of the received array and
call the SendToExtraDevices method with the appropriate FbxAccumulatorEntry element and id.
\param pOutputNow Flag indicates whether to output now.
\param pEntries Accumulator entries to output.
\return     \c true if successful, \c false otherwise.
```

<a id="sym-1817978"></a>

## FbxUserNotification::SendToExtraDevices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 400 · prototype

```
bool FbxUserNotification::SendToExtraDevices(bool pOutputNow,FbxArray<AESequence * > & pAESequence)
```

Комментарий исходника

```
Allow the implementation class to send all the accumulator entries to the devices.
By default this method loop trough all the elements of the received array and
call the SendToExtraDevices method with the appropriate FbxAccumulatorEntry element and id.
\param pOutputNow Flag indicates whether to output now.
\param pAESequence Accumulator entries to output.
\return     \c true if successful, \c false otherwise.
```

<a id="sym-1817979"></a>

## FbxUserNotification::SendToExtraDevices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 411 · prototype

```
bool FbxUserNotification::SendToExtraDevices(bool pOutputNow,const FbxAccumulatorEntry * pAccEntry,int pDetailId=-1)
```

Комментарий исходника

```
Allow the implementation class to send one accumulator entry to the devices.
By default this method does nothing. 
\param pOutputNow Flag indicates whether to output now.
\param pAccEntry Accumulator entry to output.
\param pDetailId Detail id. 
\return      \c true if successful, \c false otherwise.
\remarks     Derived methods should check for the IsMuted() state to decide if the accumulator
             entry should get through or get discarded. See AddDetail for more details.
```

<a id="sym-1817980"></a>

## FbxUserNotification::CloseExtraDevices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 417 · prototype

```
void FbxUserNotification::CloseExtraDevices()
```

Комментарий исходника

```
Allow the implementation class to close it's output devices (called in the ClearAccumulator)
By default this method does nothing.
```

<a id="sym-1817981"></a>

## FbxUserNotification::ResetAccumulator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 420 · prototype

```
void FbxUserNotification::ResetAccumulator()
```

Комментарий исходника

```
! Clears the Accumulator list, remove all user notification entries..
```

<a id="sym-1817982"></a>

## FbxUserNotification::ResetSequence

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 423 · prototype

```
void FbxUserNotification::ResetSequence()
```

Комментарий исходника

```
! Clears the Sequence list.
```

<a id="sym-1817983"></a>

## FbxUserNotification::SendToLog

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 429 · prototype

```
void FbxUserNotification::SendToLog(EOutputSource pOutSrc,int pId)
```

Комментарий исходника

```
Send the pIdth element of the accumulator or sequence list to the log file.
\param pOutSrc The output source, accumulator or sequence list.
\param pId Element id.
```

<a id="sym-1817984"></a>

## FbxUserNotification::SendToLog

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 435 · prototype

```
void FbxUserNotification::SendToLog(const FbxAccumulatorEntry * pAccEntry,int pDetailId=-1)
```

Комментарий исходника

```
Send the accumulator entry to the log file.
\param pAccEntry The accumulator entry.
\param pDetailId Detail id.
```

<a id="sym-1817985"></a>

## FbxUserNotificationFilteredIterator::FbxUserNotificationFilteredIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 474 · prototype

```
FbxUserNotificationFilteredIterator::FbxUserNotificationFilteredIterator(FbxUserNotification & pAccumulator,int pFilterClass,FbxUserNotification::EOutputSource pSrc=FbxUserNotification::eSequencedDetails,bool pNoDetail=true)
```

Комментарий исходника

```
Constructor. 
\param pAccumulator     This reference is only used during construction for retrieving
                        the data required to fill the iterator.
\param pFilterClass     The bitwise combination of the EClass identifiers. An FbxAccumulatorEntry
                        element is copied from the accumulator if its Class matches one of the
                           bits of this flag.
\param pSrc                Specify which data format is extracted from the accumulator.
\param pNoDetail        This parameter is used ONLY if pSrc == eAccumulatorEntry and, if set to
                        false, the details of the FbxAccumulatorEntry are also sent to the output
                           devices. If left to its default value, only the description of the
                           FbxAccumulatorEntry is sent.
```

<a id="sym-1817986"></a>

## FbxUserNotificationFilteredIterator::~FbxUserNotificationFilteredIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 479 · prototype

```
FbxUserNotificationFilteredIterator::~FbxUserNotificationFilteredIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1817987"></a>

## FbxUserNotificationFilteredIterator::GetNbItems

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 482 · prototype

```
int FbxUserNotificationFilteredIterator::GetNbItems() const
```

Комментарий исходника

```
! Returns the number of elements contained in this iterator.
```

<a id="sym-1817988"></a>

## FbxUserNotificationFilteredIterator::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 485 · prototype

```
void FbxUserNotificationFilteredIterator::Reset()
```

Комментарий исходника

```
! Put the iterator in its reset state.
```

<a id="sym-1817989"></a>

## FbxUserNotificationFilteredIterator::First

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 490 · prototype

```
FbxAccumulatorEntry * FbxUserNotificationFilteredIterator::First()
```

Комментарий исходника

```
Get this iterator's first item. 
\return     NULL if the iterator is empty.
```

<a id="sym-1817990"></a>

## FbxUserNotificationFilteredIterator::Previous

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 499 · prototype

```
FbxAccumulatorEntry * FbxUserNotificationFilteredIterator::Previous()
```

Комментарий исходника

```
Get this iterator's previous item.
\return     NULL if the iterator reached the beginning (or is empty).
\remarks    This method will also return NULL if it is called before
            or immediately after a call to First() and reset the iterator to
            its reset state (meaning that a call to First() is mandatory
            to be able to iterate again).
```

<a id="sym-1817991"></a>

## FbxUserNotificationFilteredIterator::Next

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 508 · prototype

```
FbxAccumulatorEntry * FbxUserNotificationFilteredIterator::Next()
```

Комментарий исходника

```
Get this iterator's next item.
\return     NULL if the iterator reached the end (or is empty).
\remarks    This method will also return NULL if it is called while 
            the iterator is in its reset state (called before
            First() or after a preceding call to Previous() reached 
            beyond the beginning).
```

<a id="sym-1817992"></a>

## FbxUserNotificationFilteredIterator::BuildFilteredList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/utils/fbxusernotification.h, строка 512 · prototype

```
void FbxUserNotificationFilteredIterator::BuildFilteredList(FbxUserNotification & pAccumulator)
```

Комментарий исходника

```
Called in the constructor.
```

<a id="sym-1817993"></a>

## Forsyth::OptimizeFaces

Source/ThirdParty/ForsythTriOO/Src/forsythtriangleorderoptimizer.h, строка 39 · prototype

```
void Forsyth::OptimizeFaces(const uint32_t * indexList,uint32_t indexCount,uint32_t vertexCount,uint32_t * newIndexList,uint16_t lruCacheSize)
```

Комментарий исходника

```
-----------------------------------------------------------------------------
OptimizeFaces
-----------------------------------------------------------------------------
Parameters:
indexList
input index list
indexCount
the number of indices in the list
vertexCount
the largest index value in indexList
newIndexList
a pointer to a preallocated buffer the same size as indexList to
hold the optimized index list
lruCacheSize
the size of the simulated post-transform cache (max:64)
-----------------------------------------------------------------------------
```

<a id="sym-1817994"></a>

## FI_STRUCT

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 122 · function

```
FI_STRUCT(FIBITMAP)
```

AST · строки 122–122

```
122 Объявляет — void *data;
```

<a id="sym-1817995"></a>

## FI_STRUCT

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 123 · function

```
FI_STRUCT(FIMULTIBITMAP)
```

AST · строки 123–123

```
123 Объявляет — void *data;
```

<a id="sym-1817996"></a>

## FI_STRUCT

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 375 · function

```
FI_STRUCT(FIICCPROFILE)
```

AST · строки 375–379

```
376 Объявляет — WORD flags;
377 Объявляет — DWORD size;
378 Объявляет — void *data;
```

<a id="sym-1817997"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 385 · function

```
FI_ENUM(FREE_IMAGE_FORMAT)
```

Текст тела в диапазоне Ctags · строки 385–425

```
386 Строка реализации — FIF_UNKNOWN = -1,
387 Строка реализации — FIF_BMP		= 0,
388 Строка реализации — FIF_ICO		= 1,
389 Строка реализации — FIF_JPEG	= 2,
390 Строка реализации — FIF_JNG		= 3,
391 Строка реализации — FIF_KOALA	= 4,
392 Строка реализации — FIF_LBM		= 5,
393 Строка реализации — FIF_IFF = FIF_LBM,
394 Строка реализации — FIF_MNG		= 6,
395 Строка реализации — FIF_PBM		= 7,
396 Строка реализации — FIF_PBMRAW	= 8,
397 Строка реализации — FIF_PCD		= 9,
398 Строка реализации — FIF_PCX		= 10,
399 Строка реализации — FIF_PGM		= 11,
400 Строка реализации — FIF_PGMRAW	= 12,
401 Строка реализации — FIF_PNG		= 13,
402 Строка реализации — FIF_PPM		= 14,
403 Строка реализации — FIF_PPMRAW	= 15,
404 Строка реализации — FIF_RAS		= 16,
405 Строка реализации — FIF_TARGA	= 17,
406 Строка реализации — FIF_TIFF	= 18,
407 Строка реализации — FIF_WBMP	= 19,
408 Строка реализации — FIF_PSD		= 20,
409 Строка реализации — FIF_CUT		= 21,
410 Строка реализации — FIF_XBM		= 22,
411 Строка реализации — FIF_XPM		= 23,
412 Строка реализации — FIF_DDS		= 24,
413 Строка реализации — FIF_GIF     = 25,
414 Строка реализации — FIF_HDR		= 26,
415 Строка реализации — FIF_FAXG3	= 27,
416 Строка реализации — FIF_SGI		= 28,
417 Строка реализации — FIF_EXR		= 29,
418 Строка реализации — FIF_J2K		= 30,
419 Строка реализации — FIF_JP2		= 31,
420 Строка реализации — FIF_PFM		= 32,
421 Строка реализации — FIF_PICT	= 33,
422 Строка реализации — FIF_RAW		= 34,
423 Строка реализации — FIF_WEBP	= 35,
424 Строка реализации — FIF_JXR		= 36
```

<a id="sym-1817998"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 429 · function

```
FI_ENUM(FREE_IMAGE_TYPE)
```

Текст тела в диапазоне Ctags · строки 429–443

```
430 Строка реализации — FIT_UNKNOWN = 0,	//! unknown type
431 Строка реализации — FIT_BITMAP  = 1,	//! standard image			: 1-, 4-, 8-, 16-, 24-, 32-bit
432 Строка реализации — FIT_UINT16	= 2,	//! array of unsigned short	: unsigned 16-bit
433 Строка реализации — FIT_INT16	= 3,	//! array of short			: signed 16-bit
434 Строка реализации — FIT_UINT32	= 4,	//! array of unsigned long	: unsigned 32-bit
435 Строка реализации — FIT_INT32	= 5,	//! array of long			: signed 32-bit
436 Строка реализации — FIT_FLOAT	= 6,	//! array of float			: 32-bit IEEE floating point
437 Строка реализации — FIT_DOUBLE	= 7,	//! array of double			: 64-bit IEEE floating point
438 Строка реализации — FIT_COMPLEX	= 8,	//! array of FICOMPLEX		: 2 x 64-bit IEEE floating point
439 Строка реализации — FIT_RGB16	= 9,	//! 48-bit RGB image			: 3 x 16-bit
440 Строка реализации — FIT_RGBA16	= 10,	//! 64-bit RGBA image		: 4 x 16-bit
441 Строка реализации — FIT_RGBF	= 11,	//! 96-bit RGB float image	: 3 x 32-bit IEEE floating point
442 Строка реализации — FIT_RGBAF	= 12	//! 128-bit RGBA float image	: 4 x 32-bit IEEE floating point
```

<a id="sym-1817999"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 447 · function

```
FI_ENUM(FREE_IMAGE_COLOR_TYPE)
```

Текст тела в диапазоне Ctags · строки 447–454

```
448 Строка реализации — FIC_MINISWHITE = 0,		//! min value is white
449 Строка реализации — FIC_MINISBLACK = 1,		//! min value is black
450 Строка реализации — FIC_RGB        = 2,		//! RGB color model
451 Строка реализации — FIC_PALETTE    = 3,		//! color map indexed
452 Строка реализации — FIC_RGBALPHA   = 4,		//! RGB color model with alpha channel
453 Строка реализации — FIC_CMYK       = 5		//! CMYK color model
```

<a id="sym-1818000"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 459 · function

```
FI_ENUM(FREE_IMAGE_QUANTIZE)
```

Текст тела в диапазоне Ctags · строки 459–463

```
460 Строка реализации — FIQ_WUQUANT = 0,		//! Xiaolin Wu color quantization algorithm
461 Строка реализации — FIQ_NNQUANT = 1,		//! NeuQuant neural-net quantization algorithm by Anthony Dekker
462 Строка реализации — FIQ_LFPQUANT = 2		//! Lossless Fast Pseudo-Quantization Algorithm by Carsten Klein
```

