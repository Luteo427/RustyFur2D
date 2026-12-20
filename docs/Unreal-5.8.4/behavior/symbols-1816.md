# Записи 1815001–1816000

[По модулям](README.md) · [Предыдущий том](symbols-1815.md) · [Следующий том](symbols-1817.md)

<a id="sym-1815001"></a>

## FbxAnimCurveFilterConstantKeyReducer::GetKeepFirstAndLastKeys

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 308 · prototype

```
bool FbxAnimCurveFilterConstantKeyReducer::GetKeepFirstAndLastKeys() const
```

Комментарий исходника

```
Get the state of the KeepFirstAndLastKeys flag.
\return      \c true if the filter keeps the first and last keys.
```

<a id="sym-1815002"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetKeepFirstAndLastKeys

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 313 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetKeepFirstAndLastKeys(bool pKeepFirstAndLastKeys)
```

Комментарий исходника

```
Set the state of the KeepFirstAndLastKeys flag.
\param pKeepFirstAndLastKeys     Set to \c true if you want the filter to keep the first and last keys.
```

<a id="sym-1815003"></a>

## FbxAnimCurveFilterConstantKeyReducer::GetKeepOneKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 320 · prototype

```
bool FbxAnimCurveFilterConstantKeyReducer::GetKeepOneKey() const
```

Комментарий исходника

```
Get the state of the KeepOneKey flag.
If all the keys are constant and this flag is c\ true, the filter will keep the first key.  
If all the keys are constant and this flag is c\ false, the filter will delete all the keys. 
\return     \c true if the filter keeps the first key when all keys are constant.
```

<a id="sym-1815004"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetKeepOneKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 327 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetKeepOneKey(bool pKeepOneKey)
```

Комментарий исходника

```
Set the state of the KeepOneKey flag.
If all the keys are constant and this flag is c\ true, the filter will keep the first key.  
If all the keys are constant and this flag is c\ false, the filter will delete all the keys. 
\param pKeepOneKey     Set to \c true if you want the filter to keep the first key when all keys are constant.
```

<a id="sym-1815005"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetKeepNotPureAutoKeys

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 332 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetKeepNotPureAutoKeys(bool pKeep)
```

Комментарий исходника

```
Tell the filter to keep CUBIC curve keys which are not pure AUTO.
\param pKeep KeepNotPureAutoKeys flag.
```

<a id="sym-1815006"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetTranslationThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 342 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetTranslationThreshold(double pTranslationThreshold)
```

Комментарий исходника

```

If ValueTolerance is default, we use the thresholds here, otherwise
it is the ValueTolerance that is used. (Mainly for backward compatibility)
```

<a id="sym-1815007"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetRotationThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 343 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetRotationThreshold(double pRotationThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815008"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetScalingThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 344 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetScalingThreshold(double pScalingThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815009"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetDefaultThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 345 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetDefaultThreshold(double pDefaultThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815010"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetModes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 347 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetModes(bool pExporting,FbxIOSettings & pIOS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815011"></a>

## FbxAnimCurveFilterConstantKeyReducer::IsKeyConstant

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 362 · prototype

```
bool FbxAnimCurveFilterConstantKeyReducer::IsKeyConstant(FbxAnimCurve & pCurve,int pIndex,int pFirstIndex,int pLastIndex,double pMinValue,double pMaxValue,bool pOnlyCheckAutoKeys)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815012"></a>

## FbxAnimCurveFilterScaleCompensate::FbxAnimCurveFilterScaleCompensate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 377 · prototype

```
FbxAnimCurveFilterScaleCompensate::FbxAnimCurveFilterScaleCompensate()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815013"></a>

## FbxAnimCurveFilterScaleCompensate::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 379 · prototype

```
const char * FbxAnimCurveFilterScaleCompensate::GetName() const
```

Комментарий исходника

```
! Return name of the filter.
```

<a id="sym-1815014"></a>

## FbxAnimCurveFilterScaleCompensate::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 385 · function

```
bool FbxAnimCurveFilterScaleCompensate::Apply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает FbxAnimCurveFilter::Apply(pAnimStack, pStatus)
```

<a id="sym-1815015"></a>

## FbxAnimCurveFilterScaleCompensate::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 386 · function

```
bool FbxAnimCurveFilterScaleCompensate::Apply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pObj, pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает FbxAnimCurveFilter::Apply(pObj, pAnimStack, pStatus)
```

<a id="sym-1815016"></a>

## FbxAnimCurveFilterScaleCompensate::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 387 · function

```
bool FbxAnimCurveFilterScaleCompensate::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurveNode, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает FbxAnimCurveFilter::Apply(pCurveNode, pStatus)
```

<a id="sym-1815017"></a>

## FbxAnimCurveFilterScaleCompensate::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 388 · function

```
bool FbxAnimCurveFilterScaleCompensate::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurve, pCount, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–388

```
388 Возвращает FbxAnimCurveFilter::Apply(pCurve, pCount, pStatus)
```

<a id="sym-1815018"></a>

## FbxAnimCurveFilterScaleCompensate::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 399 · prototype

```
bool FbxAnimCurveFilterScaleCompensate::Apply(FbxAnimCurve ** pCurve,int pCount,FbxIOSettings & pIOS,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Compensate parent's scale to children's scale. 
\param pCurve    In pCurve, index 0 is the curve to be filtered. index 1 is the parent curve.
\param pCount    Need to be 2.
\param pIOS      IO setting object.   
\param pStatus   The FbxStatus object to hold error codes.
\return       \c true if the curve filtering operation was successful, \c false otherwise.
\remarks      This filter will re-sample the animation curves.
```

<a id="sym-1815019"></a>

## FbxAnimCurveFilterScaleCompensate::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 402 · prototype

```
bool FbxAnimCurveFilterScaleCompensate::Apply(FbxAnimCurve & pCurve,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Always fail because this filter needs 2 curves.
```

<a id="sym-1815020"></a>

## FbxAnimCurveFilterGimbleKiller::FbxAnimCurveFilterGimbleKiller

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 416 · prototype

```
FbxAnimCurveFilterGimbleKiller::FbxAnimCurveFilterGimbleKiller()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815021"></a>

## FbxAnimCurveFilterGimbleKiller::~FbxAnimCurveFilterGimbleKiller

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 419 · prototype

```
FbxAnimCurveFilterGimbleKiller::~FbxAnimCurveFilterGimbleKiller()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1815022"></a>

## FbxAnimCurveFilterGimbleKiller::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 424 · prototype

```
const char * FbxAnimCurveFilterGimbleKiller::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to name.
```

<a id="sym-1815023"></a>

## FbxAnimCurveFilterGimbleKiller::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 432 · function

```
bool FbxAnimCurveFilterGimbleKiller::NeedApply(FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 432–432

```
432 Вызывает FBX_UNUSED(pStatus)
432 Возвращает false
```

<a id="sym-1815024"></a>

## FbxAnimCurveFilterGimbleKiller::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 441 · function

```
bool FbxAnimCurveFilterGimbleKiller::NeedApply(FbxObject *,FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 441–441

```
441 Вызывает FBX_UNUSED(pStatus)
441 Возвращает false
```

<a id="sym-1815025"></a>

## FbxAnimCurveFilterGimbleKiller::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 451 · prototype

```
bool FbxAnimCurveFilterGimbleKiller::NeedApply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if the animation curve node needs an application of the filter.
\param pCurveNode     Curve node to test.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the animation curve node needs an application of the filter, \c false otherwise.
\remarks              This method checks that the \e pCurveNode is representing an Euler rotation. 
                      It will validate that 3 animation curves are defined. 
                      If the condition is not met, the method will return \c false.
```

<a id="sym-1815026"></a>

## FbxAnimCurveFilterGimbleKiller::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 462 · prototype

```
bool FbxAnimCurveFilterGimbleKiller::NeedApply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if the given animation curve need an application of the filter.
\param pCurve         Array of curves to test if they need the and application of the filter.
\param pCount         Number of curves in array.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if at least one animation curve in the array needs an application of the filter.
\remarks              Because this method only receives an array of interdependent curves, this filter assumes 
                      that they are all coming from an Euler rotation anim curve node. Therefore, it expects 
                      \e pCount to be equal to 3.
```

<a id="sym-1815027"></a>

## FbxAnimCurveFilterGimbleKiller::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 467 · function

```
bool FbxAnimCurveFilterGimbleKiller::NeedApply(FbxAnimCurve &,FbxStatus * pStatus=NULL)
```

AST · строки 467–467

```
467 Вызывает FBX_UNUSED(pStatus)
467 Возвращает false
```

<a id="sym-1815028"></a>

## FbxAnimCurveFilterGimbleKiller::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 475 · function

```
bool FbxAnimCurveFilterGimbleKiller::Apply(FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 475–475

```
475 Вызывает FBX_UNUSED(pStatus)
475 Возвращает false
```

<a id="sym-1815029"></a>

## FbxAnimCurveFilterGimbleKiller::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 484 · function

```
bool FbxAnimCurveFilterGimbleKiller::Apply(FbxObject *,FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 484–484

```
484 Вызывает FBX_UNUSED(pStatus)
484 Возвращает false
```

<a id="sym-1815030"></a>

## FbxAnimCurveFilterGimbleKiller::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 493 · prototype

```
bool FbxAnimCurveFilterGimbleKiller::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on all the curves of an animation curve node.
\param pCurveNode     Curve node to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              This method collects all the FbxAnimCurve objects connected to the curve node
                      and calls Apply(FbxAnimCurve**, int)
```

<a id="sym-1815031"></a>

## FbxAnimCurveFilterGimbleKiller::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 504 · prototype

```
bool FbxAnimCurveFilterGimbleKiller::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on the given animation curve.
\param pCurve         Array of curve to which the filter is applied.
\param pCount         Number of curves in array.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              Because this method only receives an array of interdependent curves, this filter assumes 
                      that they are all coming from an Euler rotation anim curve node. Therefore, it expects 
                      \e pCount to be equal to 3.
```

<a id="sym-1815032"></a>

## FbxAnimCurveFilterGimbleKiller::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 509 · function

```
bool FbxAnimCurveFilterGimbleKiller::Apply(FbxAnimCurve &,FbxStatus * pStatus=NULL)
```

AST · строки 509–509

```
509 Вызывает FBX_UNUSED(pStatus)
509 Возвращает false
```

<a id="sym-1815033"></a>

## FbxAnimCurveFilterGimbleKiller::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 513 · prototype

```
void FbxAnimCurveFilterGimbleKiller::Reset()
```

Комментарий исходника

```
Reset the filter to its default parameters.
```

<a id="sym-1815034"></a>

## FbxAnimCurveFilterGimbleKiller::GetApplyKeySyncFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 516 · prototype

```
bool FbxAnimCurveFilterGimbleKiller::GetApplyKeySyncFilter() const
```

Комментарий исходника

```
! Return \c true if key sync filter is enabled.
```

<a id="sym-1815035"></a>

## FbxAnimCurveFilterGimbleKiller::SetApplyKeySyncFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 521 · prototype

```
void FbxAnimCurveFilterGimbleKiller::SetApplyKeySyncFilter(bool pFlag)
```

Комментарий исходника

```
Set to \c true to enable key sync filter.
\param pFlag Key sync filter flag.
```

<a id="sym-1815036"></a>

## FbxAnimCurveFilterKeyReducer::FbxAnimCurveFilterKeyReducer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 544 · prototype

```
FbxAnimCurveFilterKeyReducer::FbxAnimCurveFilterKeyReducer()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815037"></a>

## FbxAnimCurveFilterKeyReducer::~FbxAnimCurveFilterKeyReducer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 547 · function

```
FbxAnimCurveFilterKeyReducer::~FbxAnimCurveFilterKeyReducer()
```

AST · строки 547–547

```
547 Пустое тело функции.
```

<a id="sym-1815038"></a>

## FbxAnimCurveFilterKeyReducer::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 552 · prototype

```
const char * FbxAnimCurveFilterKeyReducer::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to name.
```

<a id="sym-1815039"></a>

## FbxAnimCurveFilterKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 558 · function

```
bool FbxAnimCurveFilterKeyReducer::Apply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–558

```
558 Возвращает FbxAnimCurveFilter::Apply(pAnimStack, pStatus)
```

<a id="sym-1815040"></a>

## FbxAnimCurveFilterKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 559 · function

```
bool FbxAnimCurveFilterKeyReducer::Apply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pObj, pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–559

```
559 Возвращает FbxAnimCurveFilter::Apply(pObj, pAnimStack, pStatus)
```

<a id="sym-1815041"></a>

## FbxAnimCurveFilterKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 560 · function

```
bool FbxAnimCurveFilterKeyReducer::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurveNode, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–560

```
560 Возвращает FbxAnimCurveFilter::Apply(pCurveNode, pStatus)
```

<a id="sym-1815042"></a>

## FbxAnimCurveFilterKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 569 · prototype

```
bool FbxAnimCurveFilterKeyReducer::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on the given animation curve.
\param pCurve         Array of curve to which the filter is applied.
\param pCount         Number of curves in array.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1815043"></a>

## FbxAnimCurveFilterKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 576 · prototype

```
bool FbxAnimCurveFilterKeyReducer::Apply(FbxAnimCurve & pCurve,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on an animation curve.
\param pCurve         Curve to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1815044"></a>

## FbxAnimCurveFilterKeyReducer::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 580 · prototype

```
void FbxAnimCurveFilterKeyReducer::Reset()
```

Комментарий исходника

```
Reset the filter to its default parameters.
```

<a id="sym-1815045"></a>

## FbxAnimCurveFilterKeyReducer::GetPrecision

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 583 · prototype

```
double FbxAnimCurveFilterKeyReducer::GetPrecision() const
```

Комментарий исходника

```
!	Get precision.
```

<a id="sym-1815046"></a>

## FbxAnimCurveFilterKeyReducer::SetPrecision

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 588 · prototype

```
void FbxAnimCurveFilterKeyReducer::SetPrecision(double pPrecision)
```

Комментарий исходника

```
Set precision.
\param pPrecision The precision to set.
```

<a id="sym-1815047"></a>

## FbxAnimCurveFilterKeyReducer::GetKeySync

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 591 · prototype

```
bool FbxAnimCurveFilterKeyReducer::GetKeySync() const
```

Комментарий исходника

```
!	Return \c true key sync is applied at the end.
```

<a id="sym-1815048"></a>

## FbxAnimCurveFilterKeyReducer::SetKeySync

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 596 · prototype

```
void FbxAnimCurveFilterKeyReducer::SetKeySync(bool pKeySync)
```

Комментарий исходника

```
Set to \c true to apply key sync at the end.
\param pKeySync Key sync flag.
```

<a id="sym-1815049"></a>

## FbxAnimCurveFilterKeyReducer::KeyReducer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 603 · prototype

```
bool FbxAnimCurveFilterKeyReducer::KeyReducer(FbxAnimCurve & pSCurve,FbxAnimCurve & pTCurve,FbxTime pStart,FbxTime pStop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815050"></a>

## FbxAnimCurveFilterKeyReducer::Subdivise

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 604 · prototype

```
bool FbxAnimCurveFilterKeyReducer::Subdivise(FbxAnimCurve & pSCurve,FbxAnimCurve & pTCurve,int pLeft,int pRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815051"></a>

## FbxAnimCurveFilterKeyReducer::FindMaxError

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 605 · prototype

```
double FbxAnimCurveFilterKeyReducer::FindMaxError(FbxAnimCurve & pSCurve,FbxAnimCurve & pTCurve,int pLeft,int pRight,int & pSplit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815052"></a>

## FbxAnimCurveFilterKeySync::FbxAnimCurveFilterKeySync

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 623 · prototype

```
FbxAnimCurveFilterKeySync::FbxAnimCurveFilterKeySync()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815053"></a>

## FbxAnimCurveFilterKeySync::~FbxAnimCurveFilterKeySync

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 626 · function

```
FbxAnimCurveFilterKeySync::~FbxAnimCurveFilterKeySync()
```

AST · строки 626–626

```
626 Пустое тело функции.
```

<a id="sym-1815054"></a>

## FbxAnimCurveFilterKeySync::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 631 · prototype

```
const char * FbxAnimCurveFilterKeySync::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to name.
```

<a id="sym-1815055"></a>

## FbxAnimCurveFilterKeySync::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 637 · function

```
bool FbxAnimCurveFilterKeySync::NeedApply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::NeedApply с аргументами pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–637

```
637 Возвращает FbxAnimCurveFilter::NeedApply(pAnimStack, pStatus)
```

<a id="sym-1815056"></a>

## FbxAnimCurveFilterKeySync::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 638 · function

```
bool FbxAnimCurveFilterKeySync::NeedApply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::NeedApply с аргументами pObj, pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–638

```
638 Возвращает FbxAnimCurveFilter::NeedApply(pObj, pAnimStack, pStatus)
```

<a id="sym-1815057"></a>

## FbxAnimCurveFilterKeySync::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 639 · function

```
bool FbxAnimCurveFilterKeySync::NeedApply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::NeedApply с аргументами pCurveNode, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–639

```
639 Возвращает FbxAnimCurveFilter::NeedApply(pCurveNode, pStatus)
```

<a id="sym-1815058"></a>

## FbxAnimCurveFilterKeySync::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 640 · function

```
bool FbxAnimCurveFilterKeySync::Apply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–640

```
640 Возвращает FbxAnimCurveFilter::Apply(pAnimStack, pStatus)
```

<a id="sym-1815059"></a>

## FbxAnimCurveFilterKeySync::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 641 · function

```
bool FbxAnimCurveFilterKeySync::Apply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pObj, pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–641

```
641 Возвращает FbxAnimCurveFilter::Apply(pObj, pAnimStack, pStatus)
```

<a id="sym-1815060"></a>

## FbxAnimCurveFilterKeySync::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 642 · function

```
bool FbxAnimCurveFilterKeySync::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurveNode, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–642

```
642 Возвращает FbxAnimCurveFilter::Apply(pCurveNode, pStatus)
```

<a id="sym-1815061"></a>

## FbxAnimCurveFilterKeySync::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 651 · prototype

```
bool FbxAnimCurveFilterKeySync::NeedApply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if the given animation curve need an application of the filter.
\param pCurve         Array of curves to test if they need the and application of the filter.
\param pCount         Number of curves in array.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if at least one animation curve in the array needs an application of the filter.
```

<a id="sym-1815062"></a>

## FbxAnimCurveFilterKeySync::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 658 · function

```
bool FbxAnimCurveFilterKeySync::NeedApply(FbxAnimCurve &,FbxStatus * pStatus=NULL)
```

AST · строки 658–658

```
658 Вызывает FBX_UNUSED(pStatus)
658 Возвращает false
```

<a id="sym-1815063"></a>

## FbxAnimCurveFilterKeySync::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 666 · prototype

```
bool FbxAnimCurveFilterKeySync::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on the given animation curve.
\param pCurve         Array of curve to which the filter is applied.
\param pCount         Number of curves in array.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1815064"></a>

## FbxAnimCurveFilterKeySync::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 674 · function

```
bool FbxAnimCurveFilterKeySync::Apply(FbxAnimCurve &,FbxStatus * pStatus=NULL)
```

AST · строки 674–674

```
674 Вызывает FBX_UNUSED(pStatus)
674 Возвращает true
```

<a id="sym-1815065"></a>

## FbxAnimCurveFilterResample::FbxAnimCurveFilterResample

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 686 · prototype

```
FbxAnimCurveFilterResample::FbxAnimCurveFilterResample()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815066"></a>

## FbxAnimCurveFilterResample::~FbxAnimCurveFilterResample

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 689 · function

```
FbxAnimCurveFilterResample::~FbxAnimCurveFilterResample()
```

AST · строки 689–689

```
689 Пустое тело функции.
```

<a id="sym-1815067"></a>

## FbxAnimCurveFilterResample::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 694 · prototype

```
const char * FbxAnimCurveFilterResample::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to name.
```

<a id="sym-1815068"></a>

## FbxAnimCurveFilterResample::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 700 · function

```
bool FbxAnimCurveFilterResample::Apply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–700

```
700 Возвращает FbxAnimCurveFilter::Apply(pAnimStack, pStatus)
```

<a id="sym-1815069"></a>

## FbxAnimCurveFilterResample::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 701 · function

```
bool FbxAnimCurveFilterResample::Apply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pObj, pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–701

```
701 Возвращает FbxAnimCurveFilter::Apply(pObj, pAnimStack, pStatus)
```

<a id="sym-1815070"></a>

## FbxAnimCurveFilterResample::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 702 · function

```
bool FbxAnimCurveFilterResample::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurveNode, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–702

```
702 Возвращает FbxAnimCurveFilter::Apply(pCurveNode, pStatus)
```

<a id="sym-1815071"></a>

## FbxAnimCurveFilterResample::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 703 · function

```
bool FbxAnimCurveFilterResample::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurve, pCount, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–703

```
703 Возвращает FbxAnimCurveFilter::Apply(pCurve, pCount, pStatus)
```

<a id="sym-1815072"></a>

## FbxAnimCurveFilterResample::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 711 · prototype

```
bool FbxAnimCurveFilterResample::Apply(FbxAnimCurve & pCurve,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply the filter on an animation curve.
\param pCurve         Curve to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1815073"></a>

## FbxAnimCurveFilterResample::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 715 · prototype

```
void FbxAnimCurveFilterResample::Reset()
```

Комментарий исходника

```
Reset the filter to its default parameters.
```

<a id="sym-1815074"></a>

## FbxAnimCurveFilterResample::SetKeysOnFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 720 · prototype

```
void FbxAnimCurveFilterResample::SetKeysOnFrame(bool pKeysOnFrame)
```

Комментарий исходника

```
Set if the keys are on frame.
\param pKeysOnFrame     value if keys are set on frame multiples.
```

<a id="sym-1815075"></a>

## FbxAnimCurveFilterResample::GetKeysOnFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 725 · prototype

```
bool FbxAnimCurveFilterResample::GetKeysOnFrame() const
```

Комментарий исходника

```
Get if the keys are on frame.
\return     Value if keys are on frame multiples.
```

<a id="sym-1815076"></a>

## FbxAnimCurveFilterResample::GetPeriodTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 730 · prototype

```
FbxTime FbxAnimCurveFilterResample::GetPeriodTime() const
```

Комментарий исходника

```
Get the re-sampling period
\return     The re-sampling period.
```

<a id="sym-1815077"></a>

## FbxAnimCurveFilterResample::SetPeriodTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 735 · prototype

```
void FbxAnimCurveFilterResample::SetPeriodTime(FbxTime & pPeriod)
```

Комментарий исходника

```
Set the re-sampling period
\param pPeriod     The re-sampling period to be set.
```

<a id="sym-1815078"></a>

## FbxAnimCurveFilterResample::GetIntelligentMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 745 · prototype

```
bool FbxAnimCurveFilterResample::GetIntelligentMode() const
```

Комментарий исходника

```
Get the mode that determines how the re-sample filter will set the interpolation and tangent of each key.
\return     \c true if the intelligent mode is on, \c false otherwise.
\remarks If intelligent mode is on, interpolation type and tangent mode of each created curve key 
         are set equal to the interpolation type and tangent mode of the closest curve key encountered.
         If intelligent mode is off, the interpolation type of each created curve key 
         will always be set to CUBIC, and tangent mode will always be set to AUTO.
```

<a id="sym-1815079"></a>

## FbxAnimCurveFilterResample::SetIntelligentMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 753 · prototype

```
void FbxAnimCurveFilterResample::SetIntelligentMode(bool pIntelligent)
```

Комментарий исходника

```
Set the mode that determines how the re-sample filter will set the interpolation and tangent of each key.
\param pIntelligent     \c true, set interpolation type and tangent mode of each created curve key equal to
                        the interpolation type and tangent mode of the closest curve key encountered.
                        \c false, always set the interpolation type of each created curve key to CUBIC,
                        and always set the tangent mode to AUTO.
```

<a id="sym-1815080"></a>

## FbxAnimCurveFilterScale::FbxAnimCurveFilterScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 775 · prototype

```
FbxAnimCurveFilterScale::FbxAnimCurveFilterScale()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815081"></a>

## FbxAnimCurveFilterScale::~FbxAnimCurveFilterScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 778 · function

```
FbxAnimCurveFilterScale::~FbxAnimCurveFilterScale()
```

AST · строки 778–778

```
778 Пустое тело функции.
```

<a id="sym-1815082"></a>

## FbxAnimCurveFilterScale::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 783 · prototype

```
const char * FbxAnimCurveFilterScale::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to name.
```

<a id="sym-1815083"></a>

## FbxAnimCurveFilterScale::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 789 · function

```
bool FbxAnimCurveFilterScale::Apply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–789

```
789 Возвращает FbxAnimCurveFilter::Apply(pAnimStack, pStatus)
```

<a id="sym-1815084"></a>

## FbxAnimCurveFilterScale::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 790 · function

```
bool FbxAnimCurveFilterScale::Apply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pObj, pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 790–790

```
790 Возвращает FbxAnimCurveFilter::Apply(pObj, pAnimStack, pStatus)
```

<a id="sym-1815085"></a>

## FbxAnimCurveFilterScale::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 791 · function

```
bool FbxAnimCurveFilterScale::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurve, pCount, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–791

```
791 Возвращает FbxAnimCurveFilter::Apply(pCurve, pCount, pStatus)
```

<a id="sym-1815086"></a>

## FbxAnimCurveFilterScale::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 801 · prototype

```
bool FbxAnimCurveFilterScale::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on all the curves of an animation curve node.
\param pCurveNode     Curve node to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              This method collects all the FbxAnimCurve objects connected to the curve node
                      and calls Apply(FbxAnimCurve**, int)
```

<a id="sym-1815087"></a>

## FbxAnimCurveFilterScale::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 808 · prototype

```
bool FbxAnimCurveFilterScale::Apply(FbxAnimCurve & pCurve,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on an animation curve.
\param pCurve         Curve to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1815088"></a>

## FbxAnimCurveFilterScale::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 812 · prototype

```
void FbxAnimCurveFilterScale::Reset()
```

Комментарий исходника

```
Reset the filter to its default parameters.
```

<a id="sym-1815089"></a>

## FbxAnimCurveFilterScale::GetScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 817 · prototype

```
double FbxAnimCurveFilterScale::GetScale() const
```

Комментарий исходника

```
Get the scale factor.
\return The current scale factor.
```

<a id="sym-1815090"></a>

## FbxAnimCurveFilterScale::SetScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 822 · prototype

```
void FbxAnimCurveFilterScale::SetScale(double pScale)
```

Комментарий исходника

```
Set the scale factor.
\param pScale The new scale factor to set.
```

<a id="sym-1815091"></a>

## FbxAnimCurveFilterScaleByCurve::FbxAnimCurveFilterScaleByCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 843 · prototype

```
FbxAnimCurveFilterScaleByCurve::FbxAnimCurveFilterScaleByCurve()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815092"></a>

## FbxAnimCurveFilterScaleByCurve::~FbxAnimCurveFilterScaleByCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 846 · function

```
FbxAnimCurveFilterScaleByCurve::~FbxAnimCurveFilterScaleByCurve()
```

AST · строки 846–846

```
846 Пустое тело функции.
```

<a id="sym-1815093"></a>

## FbxAnimCurveFilterScaleByCurve::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 851 · prototype

```
const char * FbxAnimCurveFilterScaleByCurve::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to name.
```

<a id="sym-1815094"></a>

## FbxAnimCurveFilterScaleByCurve::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 857 · function

```
bool FbxAnimCurveFilterScaleByCurve::Apply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–857

```
857 Возвращает FbxAnimCurveFilter::Apply(pAnimStack, pStatus)
```

<a id="sym-1815095"></a>

## FbxAnimCurveFilterScaleByCurve::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 858 · function

```
bool FbxAnimCurveFilterScaleByCurve::Apply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pObj, pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–858

```
858 Возвращает FbxAnimCurveFilter::Apply(pObj, pAnimStack, pStatus)
```

<a id="sym-1815096"></a>

## FbxAnimCurveFilterScaleByCurve::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 859 · function

```
bool FbxAnimCurveFilterScaleByCurve::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurve, pCount, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–859

```
859 Возвращает FbxAnimCurveFilter::Apply(pCurve, pCount, pStatus)
```

<a id="sym-1815097"></a>

## FbxAnimCurveFilterScaleByCurve::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 869 · prototype

```
bool FbxAnimCurveFilterScaleByCurve::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on all the curves of an animation curve node.
\param pCurveNode     Curve node to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              This method collects all the FbxAnimCurve objects connected to the curve node
                      and calls Apply(FbxAnimCurve**, int)
```

<a id="sym-1815098"></a>

## FbxAnimCurveFilterScaleByCurve::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 876 · prototype

```
bool FbxAnimCurveFilterScaleByCurve::Apply(FbxAnimCurve & pCurve,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on an animation curve.
\param pCurve         Curve to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1815099"></a>

## FbxAnimCurveFilterScaleByCurve::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 880 · prototype

```
void FbxAnimCurveFilterScaleByCurve::Reset()
```

Комментарий исходника

```
Reset the filter to its default parameters. (null curve)
```

<a id="sym-1815100"></a>

## FbxAnimCurveFilterScaleByCurve::GetScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 885 · prototype

```
FbxAnimCurve * FbxAnimCurveFilterScaleByCurve::GetScale() const
```

Комментарий исходника

```
Get the scale factor.
\return The current scale factor.
```

<a id="sym-1815101"></a>

## FbxAnimCurveFilterScaleByCurve::SetScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 890 · prototype

```
void FbxAnimCurveFilterScaleByCurve::SetScale(FbxAnimCurve * pScale)
```

Комментарий исходника

```
Set the scale factor.
\param pScale The new scale factor to set.
```

<a id="sym-1815102"></a>

## FbxAnimCurveFilterTSS::FbxAnimCurveFilterTSS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 909 · prototype

```
FbxAnimCurveFilterTSS::FbxAnimCurveFilterTSS()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815103"></a>

## FbxAnimCurveFilterTSS::~FbxAnimCurveFilterTSS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 912 · function

```
FbxAnimCurveFilterTSS::~FbxAnimCurveFilterTSS()
```

AST · строки 912–912

```
912 Пустое тело функции.
```

<a id="sym-1815104"></a>

## FbxAnimCurveFilterTSS::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 917 · prototype

```
const char * FbxAnimCurveFilterTSS::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to name.
```

<a id="sym-1815105"></a>

## FbxAnimCurveFilterTSS::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 923 · function

```
bool FbxAnimCurveFilterTSS::Apply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

AST · строки 923–923

```
923 Вызывает FBX_UNUSED(pStatus)
923 Возвращает FbxAnimCurveFilter::Apply(pAnimStack)
```

<a id="sym-1815106"></a>

## FbxAnimCurveFilterTSS::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 924 · function

```
bool FbxAnimCurveFilterTSS::Apply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

AST · строки 924–924

```
924 Вызывает FBX_UNUSED(pStatus)
924 Возвращает FbxAnimCurveFilter::Apply(pObj, pAnimStack)
```

<a id="sym-1815107"></a>

## FbxAnimCurveFilterTSS::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 925 · function

```
bool FbxAnimCurveFilterTSS::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

AST · строки 925–925

```
925 Вызывает FBX_UNUSED(pStatus)
925 Возвращает FbxAnimCurveFilter::Apply(pCurveNode)
```

<a id="sym-1815108"></a>

## FbxAnimCurveFilterTSS::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 926 · function

```
bool FbxAnimCurveFilterTSS::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

AST · строки 926–926

```
926 Вызывает FBX_UNUSED(pStatus)
926 Возвращает FbxAnimCurveFilter::Apply(pCurve, pCount)
```

<a id="sym-1815109"></a>

## FbxAnimCurveFilterTSS::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 934 · prototype

```
bool FbxAnimCurveFilterTSS::Apply(FbxAnimCurve & pCurve,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on an animation curve.
\param pCurve         Curve to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1815110"></a>

## FbxAnimCurveFilterTSS::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 938 · prototype

```
void FbxAnimCurveFilterTSS::Reset()
```

Комментарий исходника

```
Reset the filter to its default parameters.
```

<a id="sym-1815111"></a>

## FbxAnimCurveFilterTSS::GetShift

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 943 · prototype

```
FbxTime FbxAnimCurveFilterTSS::GetShift() const
```

Комментарий исходника

```
Get the time shift value.
\return     The time value used for the shift.
```

<a id="sym-1815112"></a>

## FbxAnimCurveFilterTSS::SetShift

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 948 · prototype

```
void FbxAnimCurveFilterTSS::SetShift(FbxTime & pShift)
```

Комментарий исходника

```
Set the time shift value.
\param pShift     The time value used for the shift.
```

<a id="sym-1815113"></a>

## FbxAnimCurveFilterTSS::GetScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 953 · prototype

```
double FbxAnimCurveFilterTSS::GetScale() const
```

Комментарий исходника

```
Get the scale factor.
\return     The current scale factor.
```

<a id="sym-1815114"></a>

## FbxAnimCurveFilterTSS::SetScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 958 · prototype

```
void FbxAnimCurveFilterTSS::SetScale(double pScale)
```

Комментарий исходника

```
Set the scale factor.
\param pScale     The new scale factor to set.
```

<a id="sym-1815115"></a>

## FbxAnimCurveFilterUnroll::FbxAnimCurveFilterUnroll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 989 · prototype

```
FbxAnimCurveFilterUnroll::FbxAnimCurveFilterUnroll()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815116"></a>

## FbxAnimCurveFilterUnroll::~FbxAnimCurveFilterUnroll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 992 · function

```
FbxAnimCurveFilterUnroll::~FbxAnimCurveFilterUnroll()
```

AST · строки 992–992

```
992 Пустое тело функции.
```

<a id="sym-1815117"></a>

## FbxAnimCurveFilterUnroll::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 997 · prototype

```
const char * FbxAnimCurveFilterUnroll::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to the name.
```

<a id="sym-1815118"></a>

## FbxAnimCurveFilterUnroll::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1005 · function

```
bool FbxAnimCurveFilterUnroll::NeedApply(FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 1005–1005

```
1005 Вызывает FBX_UNUSED(pStatus)
1005 Возвращает false
```

<a id="sym-1815119"></a>

## FbxAnimCurveFilterUnroll::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1014 · function

```
bool FbxAnimCurveFilterUnroll::NeedApply(FbxObject *,FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 1014–1014

```
1014 Вызывает FBX_UNUSED(pStatus)
1014 Возвращает false
```

<a id="sym-1815120"></a>

## FbxAnimCurveFilterUnroll::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1024 · prototype

```
bool FbxAnimCurveFilterUnroll::NeedApply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if the animation curve node needs an application of the filter.
\param pCurveNode     Curve node to test.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the animation curve node needs an application of the filter, \c false otherwise.
\remarks              This method checks that the \e pCurveNode is representing an Euler rotation. 
                      It will validate that 3 animation curves are defined. 
                      If the condition is not met, the method will return \c false.
```

<a id="sym-1815121"></a>

## FbxAnimCurveFilterUnroll::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1036 · prototype

```
bool FbxAnimCurveFilterUnroll::NeedApply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if the given animation curve needs an application of the filter.
\param pCurve         Array of curves to test if they need an application of the filter.
\param pCount         Number of curves in array.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if at least one animation curve in the array needs an application of the filter, 
                      \c false otherwise.
\remarks              Because this method only receives an array of interdependent curves, this filter assumes 
                      that they are all coming from an Euler rotation anim curve node. Therefore, it expects 
                      \e pCount to be equal to 3.
```

<a id="sym-1815122"></a>

## FbxAnimCurveFilterUnroll::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1041 · function

```
bool FbxAnimCurveFilterUnroll::NeedApply(FbxAnimCurve &,FbxStatus * pStatus=NULL)
```

AST · строки 1041–1041

```
1041 Вызывает FBX_UNUSED(pStatus)
1041 Возвращает false
```

<a id="sym-1815123"></a>

## FbxAnimCurveFilterUnroll::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1049 · function

```
bool FbxAnimCurveFilterUnroll::Apply(FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 1049–1049

```
1049 Вызывает FBX_UNUSED(pStatus)
1049 Возвращает false
```

<a id="sym-1815124"></a>

## FbxAnimCurveFilterUnroll::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1058 · function

```
bool FbxAnimCurveFilterUnroll::Apply(FbxObject *,FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 1058–1058

```
1058 Вызывает FBX_UNUSED(pStatus)
1058 Возвращает false
```

<a id="sym-1815125"></a>

## FbxAnimCurveFilterUnroll::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1066 · prototype

```
bool FbxAnimCurveFilterUnroll::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on all the curves of an animation curve node.
\param pCurveNode     Curve node to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              This filter expects a Euler rotation curve node with three curves.
```

<a id="sym-1815126"></a>

## FbxAnimCurveFilterUnroll::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1077 · prototype

```
bool FbxAnimCurveFilterUnroll::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on the given animation curve.
\param pCurve         Array of curve to which the filter is applied.
\param pCount         Number of curves in array.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              Because this method only receives an array of interdependent curves, this filter assumes 
                      that they are all coming from an Euler rotation anim curve node. Therefore, it expects 
                      \e pCount to be equal to 3.
```

<a id="sym-1815127"></a>

## FbxAnimCurveFilterUnroll::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1082 · function

```
bool FbxAnimCurveFilterUnroll::Apply(FbxAnimCurve &,FbxStatus * pStatus=NULL)
```

AST · строки 1082–1082

```
1082 Вызывает FBX_UNUSED(pStatus)
1082 Возвращает false
```

<a id="sym-1815128"></a>

## FbxAnimCurveFilterUnroll::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1086 · prototype

```
void FbxAnimCurveFilterUnroll::Reset()
```

Комментарий исходника

```
Reset the filter to its default parameters.
```

<a id="sym-1815129"></a>

## FbxAnimCurveFilterUnroll::GetQualityTolerance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1092 · prototype

```
double FbxAnimCurveFilterUnroll::GetQualityTolerance() const
```

Комментарий исходника

```
Get the unroll quality tolerance.
\return     The current unroll quality tolerance.
\remarks    This value is only used when SetTestForPath() is set to true.
```

<a id="sym-1815130"></a>

## FbxAnimCurveFilterUnroll::SetQualityTolerance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1098 · prototype

```
void FbxAnimCurveFilterUnroll::SetQualityTolerance(double pQualityTolerance)
```

Комментарий исходника

```
Set the unroll quality tolerance.
\param pQualityTolerance     The unroll quality tolerance to set.
\remarks                     This value is only used when SetTestForPath() is set to true.
```

<a id="sym-1815131"></a>

## FbxAnimCurveFilterUnroll::GetTestForPath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1110 · prototype

```
bool FbxAnimCurveFilterUnroll::GetTestForPath() const
```

Комментарий исходника

```
Get if the test path is enabled.
\return     \c true if test for path is enabled.
\remarks The unroll filter takes a key as a reference key and updates the following keys accordingly to try to keep
         the continuity between this reference key and its following keys.
         If the test path is enabled, the filter can use the same key as reference key to update the following keys
         until the difference of continuity between the newly updated key and the reference key exceeds the 
         quality tolerance, then the reference key will be updated as the newly updated key.
         If the test path is not enabled, the filter will always use the newly updated key as reference to update the next key.
         The quality tolerance can be set and queried by SetQualityTolerance() and GetQualityTolerance().
```

<a id="sym-1815132"></a>

## FbxAnimCurveFilterUnroll::SetTestForPath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1122 · prototype

```
void FbxAnimCurveFilterUnroll::SetTestForPath(bool pTestForPath)
```

Комментарий исходника

```
Set if the test path is enabled.
\param pTestForPath     Value to set if test for path is to be enabled.
\remarks The unroll filter takes a key as a reference key and updates the following keys accordingly to try to keep
         the continuity between this reference key and its following keys.
         If the test path is enabled, the filter can use the same key as reference key to update the following keys
         until the difference of continuity between the newly updated key and the reference key exceeds the 
         quality tolerance, then the reference key will be updated as the newly updated key.
         If the test path is not enabled, the filter will always use the newly updated key as reference to update the next key.
         The quality tolerance can be set and queried by SetQualityTolerance() and GetQualityTolerance().
```

<a id="sym-1815133"></a>

## FbxAnimCurveFilterUnroll::GetForceAutoTangents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1130 · prototype

```
bool FbxAnimCurveFilterUnroll::GetForceAutoTangents() const
```

Комментарий исходника

```
Get the current state of the ForceAutoTangents flag.
\return     \c true if forcing AUTO tangents is enabled.
\remarks This flag is considered only on curves using the CUBIC interpolation and
         keys with the USER or BREAK tangents. For any other type of interpolations
         or tangents, this flag is ignored.
```

<a id="sym-1815134"></a>

## FbxAnimCurveFilterUnroll::SetForceAutoTangents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1138 · prototype

```
void FbxAnimCurveFilterUnroll::SetForceAutoTangents(bool pForceAutoTangents)
```

Комментарий исходника

```
Set the new state of the ForceAutoTangents flag.
\param pForceAutoTangents     New value of the flag.
\remarks This flag is considered only on curves using the CUBIC interpolation and
         keys with the USER or BREAK tangents. For any other type of interpolations
         or tangents, this flag is ignored.
```

<a id="sym-1815135"></a>

## FbxAnimCurveFilterUnroll::SetRotationOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1144 · prototype

```
void FbxAnimCurveFilterUnroll::SetRotationOrder(FbxEuler::EOrder pOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815136"></a>

## FbxAnimCurveFilterUnroll::InterpolationQualityFactor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1147 · prototype

```
double FbxAnimCurveFilterUnroll::InterpolationQualityFactor(FbxVector4 & lV1,FbxVector4 & lV2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815137"></a>

## FbxAnimCurveFilterMatrixConverter::FbxAnimCurveFilterMatrixConverter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1169 · prototype

```
FbxAnimCurveFilterMatrixConverter::FbxAnimCurveFilterMatrixConverter()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1815138"></a>

## FbxAnimCurveFilterMatrixConverter::~FbxAnimCurveFilterMatrixConverter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1172 · prototype

```
FbxAnimCurveFilterMatrixConverter::~FbxAnimCurveFilterMatrixConverter()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1815139"></a>

## FbxAnimCurveFilterMatrixConverter::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1177 · prototype

```
const char * FbxAnimCurveFilterMatrixConverter::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to name.
```

<a id="sym-1815140"></a>

## FbxAnimCurveFilterMatrixConverter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1183 · function

```
bool FbxAnimCurveFilterMatrixConverter::NeedApply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::NeedApply с аргументами pCurve, pCount,pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1183–1183

```
1183 Возвращает FbxAnimCurveFilter::NeedApply(pCurve, pCount,pStatus)
```

<a id="sym-1815141"></a>

## FbxAnimCurveFilterMatrixConverter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1184 · function

```
bool FbxAnimCurveFilterMatrixConverter::NeedApply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::NeedApply с аргументами pCurveNode, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1184–1184

```
1184 Возвращает FbxAnimCurveFilter::NeedApply(pCurveNode, pStatus)
```

<a id="sym-1815142"></a>

## FbxAnimCurveFilterMatrixConverter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1185 · function

```
bool FbxAnimCurveFilterMatrixConverter::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurveNode, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1185–1185

```
1185 Возвращает FbxAnimCurveFilter::Apply(pCurveNode, pStatus)
```

<a id="sym-1815143"></a>

## FbxAnimCurveFilterMatrixConverter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1194 · function

```
bool FbxAnimCurveFilterMatrixConverter::NeedApply(FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 1194–1194

```
1194 Вызывает FBX_UNUSED(pStatus)
1194 Возвращает false
```

<a id="sym-1815144"></a>

## FbxAnimCurveFilterMatrixConverter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1203 · function

```
bool FbxAnimCurveFilterMatrixConverter::NeedApply(FbxObject *,FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 1203–1203

```
1203 Вызывает FBX_UNUSED(pStatus)
1203 Возвращает false
```

<a id="sym-1815145"></a>

## FbxAnimCurveFilterMatrixConverter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1214 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::NeedApply(FbxAnimCurveNode * pCurveNode[3],FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if the animation curve nodes need an application of the filter.
\param pCurveNode     Curves to test if they need an application of the filter.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the animation curve nodes need an application of the filter and 
                      \c false if they don't or an incompatible configuration is detected.
\remarks              This method assumes that \e pCurveNode[0] holds the translation curve,
                      \e pCurveNode[1] holds the rotation curves and \e pCurveNode[2] holds the
                      scaling curves.
```

<a id="sym-1815146"></a>

## FbxAnimCurveFilterMatrixConverter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1219 · function

```
bool FbxAnimCurveFilterMatrixConverter::NeedApply(FbxAnimCurve &,FbxStatus * pStatus=NULL)
```

AST · строки 1219–1219

```
1219 Вызывает FBX_UNUSED(pStatus)
1219 Возвращает false
```

<a id="sym-1815147"></a>

## FbxAnimCurveFilterMatrixConverter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1227 · function

```
bool FbxAnimCurveFilterMatrixConverter::Apply(FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 1227–1227

```
1227 Вызывает FBX_UNUSED(pStatus)
1227 Возвращает false
```

<a id="sym-1815148"></a>

## FbxAnimCurveFilterMatrixConverter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1236 · function

```
bool FbxAnimCurveFilterMatrixConverter::Apply(FbxObject *,FbxAnimStack *,FbxStatus * pStatus=NULL)
```

AST · строки 1236–1236

```
1236 Вызывает FBX_UNUSED(pStatus)
1236 Возвращает false
```

<a id="sym-1815149"></a>

## FbxAnimCurveFilterMatrixConverter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1246 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::Apply(FbxAnimCurveNode * pCurveNode[3],FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on all the curves of the animation curve nodes.
\param pCurveNode     Curve nodes to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              This method assumes that \e pCurveNode[0] holds the translation curve,
                      \e pCurveNode[1] holds the rotation curves and \e pCurveNode[2] holds the
                      scaling curves.
```

<a id="sym-1815150"></a>

## FbxAnimCurveFilterMatrixConverter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1261 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on the given animation curves.
\param pCurve         Array of curve to which the filter is applied.
\param pCount         Number of curves in array.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              \e pCount must be equal to 9
\remarks              Because this method only manipulates FbxAnimCurve objects, it cannot set/get
                      the channels value. If the calling application wishes to use this flavor of the
                      Apply() method, it is strongly suggested to use the method: 
                      FbxAnimCurveFilterMatrixConverter::Apply(FbxAnimCurve** pCurve, double& pVals[9]);
                      The Apply(FbxAnimCurveNode*) method is not affected by this limitation since
                      the channel values can be accessed via the animation curve node.
```

<a id="sym-1815151"></a>

## FbxAnimCurveFilterMatrixConverter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1274 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::Apply(FbxAnimCurve ** pCurve,double * pVals,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on the given animation curves.
\param pCurve         Array of curve to which the filter is applied.
\param pVals          Array of channel values (same size as \e pCurve).
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              This method assumes that \e pCurve contains exactly 9 curves.
\remarks              \e pVals must be correctly initialized with the channels values and, if the
                      method calculates new values, they will be returned in this array.
\remarks              The curves are assumed to represent: Translation X,Y and Z, Rotation X,Y and Z and
                      Scaling X,Y and Z in this order.
```

<a id="sym-1815152"></a>

## FbxAnimCurveFilterMatrixConverter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1279 · function

```
bool FbxAnimCurveFilterMatrixConverter::Apply(FbxAnimCurve &,FbxStatus * pStatus=NULL)
```

AST · строки 1279–1279

```
1279 Вызывает FBX_UNUSED(pStatus)
1279 Возвращает false
```

<a id="sym-1815153"></a>

## FbxAnimCurveFilterMatrixConverter::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1283 · prototype

```
void FbxAnimCurveFilterMatrixConverter::Reset()
```

Комментарий исходника

```
Reset the filter to its default parameters.
```

<a id="sym-1815154"></a>

## FbxAnimCurveFilterMatrixConverter::GetSourceMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1321 · prototype

```
void FbxAnimCurveFilterMatrixConverter::GetSourceMatrix(EMatrixIndex pIndex,FbxAMatrix & pMatrix) const
```

Комментарий исходника

```
Get the Translation Rotation Scaling source matrix
\param pIndex      The matrix ID.
\param pMatrix     The matrix used to receive the source matrix.
```

<a id="sym-1815155"></a>

## FbxAnimCurveFilterMatrixConverter::SetSourceMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1327 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetSourceMatrix(EMatrixIndex pIndex,FbxAMatrix & pMatrix)
```

Комментарий исходника

```
Set the Translation Rotation Scaling source matrix.
\param pIndex      The matrix ID.
\param pMatrix     The matrix used to set the source matrix.
```

<a id="sym-1815156"></a>

## FbxAnimCurveFilterMatrixConverter::GetDestMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1333 · prototype

```
void FbxAnimCurveFilterMatrixConverter::GetDestMatrix(EMatrixIndex pIndex,FbxAMatrix & pMatrix) const
```

Комментарий исходника

```
Get the Translation Rotation Scaling destination matrix.
\param pIndex      The matrix ID.
\param pMatrix     The matrix used to receive the destination matrix.
```

<a id="sym-1815157"></a>

## FbxAnimCurveFilterMatrixConverter::SetDestMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1339 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetDestMatrix(EMatrixIndex pIndex,FbxAMatrix & pMatrix)
```

Комментарий исходника

```
Set the Translation Rotation Scaling destination matrix.
\param pIndex      The matrix ID.
\param pMatrix     The matrix used to set the destination matrix.
```

<a id="sym-1815158"></a>

## FbxAnimCurveFilterMatrixConverter::GetResamplingPeriod

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1344 · prototype

```
FbxTime FbxAnimCurveFilterMatrixConverter::GetResamplingPeriod() const
```

Комментарий исходника

```
Get the re-sampling period.
\return     the re-sampling period.
```

<a id="sym-1815159"></a>

## FbxAnimCurveFilterMatrixConverter::SetResamplingPeriod

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1349 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetResamplingPeriod(FbxTime & pResamplingPeriod)
```

Комментарий исходника

```
Set the re-sampling period.
\param pResamplingPeriod     The re-sampling period to be set.
```

<a id="sym-1815160"></a>

## FbxAnimCurveFilterMatrixConverter::GetGenerateLastKeyExactlyAtEndTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1355 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::GetGenerateLastKeyExactlyAtEndTime() const
```

Комментарий исходника

```
Get the current state of the flag which determines if the last key should be generated exactly at the end time or not.
This filter handles 9 animation curves, each of them has a stop time, the latest one is defined as the end time.
\return     \c true if last key is set exactly at end time, \c false otherwise.
```

<a id="sym-1815161"></a>

## FbxAnimCurveFilterMatrixConverter::SetGenerateLastKeyExactlyAtEndTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1361 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetGenerateLastKeyExactlyAtEndTime(bool pFlag)
```

Комментарий исходника

```
Set the flag to determine if the last key will be generated exactly at the end time or not.
This filter handles 9 animation curves, each of them has a stop time, the latest one is defined as the end time.
\param pFlag    Set to \c true to generate the last key exactly at the end time, \c false otherwise.
```

<a id="sym-1815162"></a>

## FbxAnimCurveFilterMatrixConverter::GetResamplingOnFrameRateMultiple

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1366 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::GetResamplingOnFrameRateMultiple() const
```

Комментарий исходника

```
Check if re-sampling is on frame rate multiple.
\return     \c true if re-sampling is on a frame rate multiple.
```

<a id="sym-1815163"></a>

## FbxAnimCurveFilterMatrixConverter::SetResamplingOnFrameRateMultiple

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1376 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetResamplingOnFrameRateMultiple(bool pFlag)
```

Комментарий исходника

```
Set the re-sample on a frame rate multiple.
\param pFlag     The value to be set.
\remarks         It might be necessary that the starting time of the converted
                 animation starts at an multiple of frame period starting from time 0.
                 Most softwares play their animation at a definite frame rate, starting
                 from time 0.  As re-sampling occurs when we can't guarantee interpolation,
                 keys must match with the moment when the curve is evaluated.
```

<a id="sym-1815164"></a>

## FbxAnimCurveFilterMatrixConverter::GetApplyUnroll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1383 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::GetApplyUnroll() const
```

Комментарий исходника

```
Get the current state of the ApplyUnroll flag.
\return     \c true if the internal unroll filter is applied, \c false otherwise.
\remarks    Enable the internal unroll filter to get continuous rotation animation curves.
\see        FbxAnimCurveFilterUnroll.
```

<a id="sym-1815165"></a>

## FbxAnimCurveFilterMatrixConverter::SetApplyUnroll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1389 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetApplyUnroll(bool pFlag)
```

Комментарий исходника

```
Set the state of the ApplyUnroll flag.
\param pFlag     Set to \c true to apply an unroll filter to the rotation curves internally, 
\                set to \c false otherwise.
```

<a id="sym-1815166"></a>

## FbxAnimCurveFilterMatrixConverter::GetApplyConstantKeyReducer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1394 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::GetApplyConstantKeyReducer() const
```

Комментарий исходника

```
Get the current state of the flag that determines if constant key reducer is used or not.
\return     \c true if constant key reducer is applied, \c false otherwise.
```

<a id="sym-1815167"></a>

## FbxAnimCurveFilterMatrixConverter::SetApplyConstantKeyReducer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1400 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetApplyConstantKeyReducer(bool pFlag)
```

Комментарий исходника

```
Set the state of the flag that determines if constant key reducer is used or not.
\param pFlag     Set to \c true to apply the constant key reducer,
\                Set to \c false otherwise.
```

<a id="sym-1815168"></a>

## FbxAnimCurveFilterMatrixConverter::GetResampleTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1407 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::GetResampleTranslation() const
```

Комментарий исходника

```
Get the current state of the flag that determines if the translation data should be re-sampled or not.
\return      \c true if translation data is re-sampled upon conversion, \c false otherwise.
\remarks     If this flag is \c false, translation data must be calculated
             after the conversion process, overriding the re-sampling process.
```

<a id="sym-1815169"></a>

## FbxAnimCurveFilterMatrixConverter::SetResampleTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1414 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetResampleTranslation(bool pFlag)
```

Комментарий исходника

```
Set the state of the flag that determines if the translation data should be re-sampled or not.
\param pFlag     Set to \c true to re-sample the translation data, set to \c false otherwise.
\remarks         If this flag is set to \c false, translation data must be calculated
                 after the conversion process, overriding the re-sampling process.
```

<a id="sym-1815170"></a>

## FbxAnimCurveFilterMatrixConverter::SetSrcRotateOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1419 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetSrcRotateOrder(FbxEuler::EOrder pOrder)
```

Комментарий исходника

```
Set the rotation order of the source matrix.
\param pOrder     The rotation order to be set.
```

<a id="sym-1815171"></a>

## FbxAnimCurveFilterMatrixConverter::SetDestRotateOrder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1424 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetDestRotateOrder(FbxEuler::EOrder pOrder)
```

Комментарий исходника

```
Set the rotation order of the destination matrix.
\param pOrder     The rotation order to be set.
```

<a id="sym-1815172"></a>

## FbxAnimCurveFilterMatrixConverter::SetForceApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1429 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetForceApply(bool pVal)
```

Комментарий исходника

```
Set the state of the flag to force usage of the filter even if source and destination matrices are equivalent.
\param pVal     Set to \c true to force usage of the filter, set to \c false otherwise.
```

<a id="sym-1815173"></a>

## FbxAnimCurveFilterMatrixConverter::GetForceApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1434 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::GetForceApply() const
```

Комментарий исходника

```
Get the current state of the flag to force usage of the filter even if source and destination matrices are equivalent.
\return     \c true to force usage of the filter, \c false otherwise.
```

<a id="sym-1815174"></a>

## FbxAnimCurveFilterMatrixConverter::SetTranslationLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1439 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetTranslationLimits(FbxLimits & limit)
```

Комментарий исходника

```
Set the Translation limits to be applied during conversion. Only active limits are applied.
\param limit     The rotation limit to be set.
```

<a id="sym-1815175"></a>

## FbxAnimCurveFilterMatrixConverter::SetRotationLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1444 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetRotationLimits(FbxLimits & limit)
```

Комментарий исходника

```
Set the rotation limits to be applied during conversion. Only active limits are applied.
\param limit     The rotation limit to be set.
```

<a id="sym-1815176"></a>

## FbxAnimCurveFilterMatrixConverter::SetScalingLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1449 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetScalingLimits(FbxLimits & limit)
```

Комментарий исходника

```
Set the scaling limits to be applied during conversion. Only active limits are applied.
\param limit     The scaling limit to be set.
```

<a id="sym-1815177"></a>

## FbxAnimCurveFilterMatrixConverter::MatricesEquivalence

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1462 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::MatricesEquivalence(FbxAMatrix pMatArrayA[eMatrixIndexCount],FbxAMatrix pMatArrayB[eMatrixIndexCount]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815178"></a>

## FbxAnimCurveFilterMatrixConverter::DoConvert

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1464 · prototype

```
bool FbxAnimCurveFilterMatrixConverter::DoConvert(FbxAnimCurve ** pCurve,double pT[eAxisCount],double pR[eAxisCount],double pS[eAxisCount],FbxStatus * pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815179"></a>

## FbxAnimCurveFilterMatrixConverter::FindTimeInterval

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1470 · prototype

```
void FbxAnimCurveFilterMatrixConverter::FindTimeInterval(FbxTime & pStart,FbxTime & pEnd,FbxAnimCurve * pTFCurve[eAxisCount],FbxAnimCurve * pRFCurve[eAxisCount],FbxAnimCurve * pSFCurve[eAxisCount])
```

Реализация для этой записи пока не установлена.

<a id="sym-1815180"></a>

## FbxAnimCurveFilterMatrixConverter::ComputeTotalMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1479 · prototype

```
void FbxAnimCurveFilterMatrixConverter::ComputeTotalMatrix(FbxAMatrix & pGlobal,Cell & pCell,FbxAMatrix & pTranslate,FbxAMatrix & pRotate,FbxAMatrix & pScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815181"></a>

## FbxAnimCurveFilterMatrixConverter::ExtractTransforms

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1488 · prototype

```
void FbxAnimCurveFilterMatrixConverter::ExtractTransforms(FbxVector4 & pScaleVector,FbxVector4 & pRotateVector,FbxVector4 & pTranslateVector,FbxAMatrix & pGlobal,Cell & pDest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815182"></a>

## FbxAnimCurveFilterMatrixConverter::SetDestFCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1497 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetDestFCurve(FbxAnimCurve * pCurve[eAxisCount],int pIndex,FbxTime pTime,FbxVector4 pVector,FbxAnimCurveDef::EInterpolationType pInterpMode[eAxisCount],FbxAnimCurveDef::ETangentMode pTangentMode[eAxisCount])
```

Реализация для этой записи пока не установлена.

<a id="sym-1815183"></a>

## FbxAnimCurveFilterMatrixConverter::FillInterpAndTangeant

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1504 · prototype

```
void FbxAnimCurveFilterMatrixConverter::FillInterpAndTangeant(FbxTime & pTime,FbxAnimCurve * pSourceCurve[eAxisCount],FbxAnimCurveDef::EInterpolationType * pInterp,FbxAnimCurveDef::ETangentMode * pTangeant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815184"></a>

## FbxAnimCurveFilterMatrixConverter::SetDestFCurveTangeant

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 1509 · prototype

```
void FbxAnimCurveFilterMatrixConverter::SetDestFCurveTangeant(FbxAnimCurve * pCurve[eAxisCount],int pIndex,FbxAnimCurveDef::ETangentMode pTangentMode[eAxisCount],FbxVector4 pKeyValue,FbxVector4 pNextKeyValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815185"></a>

## FbxAnimCurveNode::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 57 · prototype

```
FbxAnimCurveNode::FBXSDK_OBJECT_DECLARE(FbxAnimCurveNode,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815186"></a>

## FbxAnimCurveNode::IsAnimated

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 73 · prototype

```
bool FbxAnimCurveNode::IsAnimated(bool pRecurse=false) const
```

Комментарий исходника

```
Check if the animation curve node contains any animation key.
\param pRecurse \c true to descend to the children if the animation curve node is composite.
\return \c true if at least one animation curve that contains one or more animation keys is found, 
        \c false otherwise.
\remarks This method only considers the first animation curve connected to each channel.
         To check multiple animation curves that are connected to the same channel, it is the caller's 
         responsibility to write a new version of this method, and GetCurveCount() will be useful in this case.
```

<a id="sym-1815187"></a>

## FbxAnimCurveNode::GetAnimationInterval

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 84 · prototype

```
bool FbxAnimCurveNode::GetAnimationInterval(FbxTimeSpan & pTimeInterval) const
```

Комментарий исходника

```
Find out start and end time of the animation.
This function retrieves the including time span for all animation curves of this animation curve node.
\param pTimeInterval Reference to receive start time and end time.
\return \c true on success, \c false otherwise.
\remarks \c false is also returned if this animation curve node has no animation.
\remarks This method only considers the first animation curve connected to each channel.
         To find time interval of multiple animation curves that are connected to the same channel, it is the caller's 
         responsibility to write a new version of this method, and GetCurveCount() will be useful in this case.
```

<a id="sym-1815188"></a>

## FbxAnimCurveNode::IsComposite

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 91 · prototype

```
bool FbxAnimCurveNode::IsComposite() const
```

Комментарий исходника

```
Test this object to see if it is a composite FbxAnimCurveNode or a "leaf".
A composite FbxAnimCurveNode is a FbxAnimCurveNode whose all source connections are FbxAnimCurveNode
and its property channels is totally empty. It is just a container to take other FbxAnimCurveNode.
\return \c true if this object is a composite, \c false otherwise.
```

<a id="sym-1815189"></a>

## FbxAnimCurveNode::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 98 · prototype

```
FbxAnimCurveNode * FbxAnimCurveNode::Find(const char * pName)
```

Комментарий исходника

```
Recursively look for the FbxAnimCurveNode matching the passed named argument.
\param pName Name of the FbxAnimCurveNode we are looking for.
\return The found anim curve node or NULL.
\remarks If pName is an empty string, this function automatically return NULL.
```

<a id="sym-1815190"></a>

## FbxAnimCurveNode::CreateTypedCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 110 · prototype

```
FbxAnimCurveNode * FbxAnimCurveNode::CreateTypedCurveNode(FbxProperty & pProperty,FbxScene * pScene)
```

Комментарий исходника

```
Create a FbxAnimCurveNode compatible with the specified property data type.
\param pProperty The property that needs a FbxAnimCurveNode.
\param pScene The scene the created FbxAnimCurveNode will belong to.
\return The pointer to the newly created FbxAnimCurveNode. Returns NULL if an error occurred. 
\remarks This function does not connect the newly created FbxAnimCurveNode to the property.
\remarks This function detects FbxDouble3, FbxDouble4 and FbxDouble4x4 properties DataTypes and
        automatically adds the required channels properties. Any other DataType is not 
        specifically processed and the channels properties are left empty and need to be filled
        using the AddChannel() function.
```

<a id="sym-1815191"></a>

## FbxAnimCurveNode::GetChannelsCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 116 · prototype

```
unsigned int FbxAnimCurveNode::GetChannelsCount() const
```

Комментарий исходника

```
Get the total number of property channels defined in this animation curve node.
For composite animation curve nodes, since they do not contain any channels, this function will always return 0.
\return The number of property channels.
```

<a id="sym-1815192"></a>

## FbxAnimCurveNode::GetChannelIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 122 · prototype

```
int FbxAnimCurveNode::GetChannelIndex(const char * pChannelName) const
```

Комментарий исходника

```
Get the index of the named channel.
\param pChannelName Name of the channel for which we want the index.
\return the index of the named channel or -1 if no channel with this name is found.
```

<a id="sym-1815193"></a>

## FbxAnimCurveNode::GetChannelName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 128 · prototype

```
FbxString FbxAnimCurveNode::GetChannelName(int pChannelId) const
```

Комментарий исходника

```
Get the name of the channel.
\param pChannelId Index of the channel for which we want the name.
\return the name of the indexed channel or "" if the index is invalid.
```

<a id="sym-1815194"></a>

## FbxAnimCurveNode::ResetChannels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 135 · prototype

```
void FbxAnimCurveNode::ResetChannels()
```

Комментарий исходника

```
Empties the property channels of this animation curve node.
\remarks This function will remove all the channels added with the AddChannel() method
         regardless of their use and/or connections.
         But it can not remove the channels that are added by the call to CreateTypedCurveNode().
```

<a id="sym-1815195"></a>

## FbxAnimCurveNode::AddChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 143 · function

```
bool FbxAnimCurveNode::AddChannel(const char * pChnlName,T const & pValue)
```

AST · строки 143–158

```
145 Если (!pChnlName || strlen(pChnlName)==0)
145   Возвращает false
146 Объявляет — FbxProperty c = GetChannel(pChnlName);
147 Если (c.IsValid())
149   Возвращает false
152 Вызывает mChannels.BeginCreateOrFindProperty()
153 Объявляет — FbxDataType dt = FbxGetDataTypeFromEnum(FbxTypeOf(pValue));
154 Записывает в c значение FbxProperty::Create(mChannels, dt, pChnlName)
155 Вызывает c.Set(pValue)
156 Вызывает mChannels.EndCreateOrFindProperty()
157 Возвращает true
```

<a id="sym-1815196"></a>

## FbxAnimCurveNode::SetChannelValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 164 · function

```
void FbxAnimCurveNode::SetChannelValue(const char * pChnlName,T pValue)
```

AST · строки 164–168

```
166 Объявляет — FbxProperty c = GetChannel(pChnlName);
167 Если ( c.IsValid() )
167   Вызывает c.Set(pValue)
```

<a id="sym-1815197"></a>

## FbxAnimCurveNode::SetChannelValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 174 · function

```
void FbxAnimCurveNode::SetChannelValue(unsigned int pChnlId,T pValue)
```

AST · строки 174–178

```
176 Объявляет — FbxProperty c = GetChannel(pChnlId);
177 Если ( c.IsValid() )
177   Вызывает c.Set(pValue)
```

<a id="sym-1815198"></a>

## FbxAnimCurveNode::GetChannelValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 185 · function

```
T FbxAnimCurveNode::GetChannelValue(const char * pChnlName,T pInitVal)
```

AST · строки 185–191

```
187 Объявляет — T v = pInitVal;
188 Объявляет — FbxProperty c = GetChannel(pChnlName);
189 Если ( c.IsValid() )
189   Записывает в v значение c.Get<T>()
190 Возвращает v
```

<a id="sym-1815199"></a>

## FbxAnimCurveNode::GetChannelValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 198 · function

```
T FbxAnimCurveNode::GetChannelValue(unsigned int pChnlId,T pInitVal)
```

AST · строки 198–204

```
200 Объявляет — T v = pInitVal;
201 Объявляет — FbxProperty c = GetChannel(pChnlId);
202 Если ( c.IsValid() )
202   Записывает в v значение c.Get<T>()
203 Возвращает v
```

<a id="sym-1815200"></a>

## FbxAnimCurveNode::DisconnectFromChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 217 · prototype

```
bool FbxAnimCurveNode::DisconnectFromChannel(FbxAnimCurve * pCurve,unsigned int pChnlId)
```

Комментарий исходника

```
Disconnect the animation curve from the channel.
\param pCurve       The curve to disconnect from the channel.
\param pChnlId      The channel index.
\return \c true if the disconnection was made, \c false if an error occurred.
```

<a id="sym-1815201"></a>

## FbxAnimCurveNode::ConnectToChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 226 · prototype

```
bool FbxAnimCurveNode::ConnectToChannel(FbxAnimCurve * pCurve,const char * pChnl,bool pInFront=false)
```

Комментарий исходника

```
Connects the given animation curve to the specified channel.
\param pCurve   The curve to connect to the channel.
\param pChnl    The name of the channel the curve is to be connected to.
\param pInFront When \c true, all the current connections are moved after this one,
                making this one the first. By default, the connection is the last one.
\return \c true if the connection was made, \c false if an error occurred.
```

<a id="sym-1815202"></a>

## FbxAnimCurveNode::ConnectToChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 236 · prototype

```
bool FbxAnimCurveNode::ConnectToChannel(FbxAnimCurve * pCurve,unsigned int pChnlId,bool pInFront=false)
```

Комментарий исходника

```
Connects the given animation curve to the specified channel.
\param pCurve   The curve to connect to the channel.
\param pChnlId  Index of the channel the curve is to be connected to.
\param pInFront When \c true, all the current connections are moved after this one.
                making this one the first. By default, the connection is the last one.
\return \c true if the connection was made, \c false if an error occurred.
\remarks The index is 0 based.
```

<a id="sym-1815203"></a>

## FbxAnimCurveNode::CreateCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 247 · prototype

```
FbxAnimCurve * FbxAnimCurveNode::CreateCurve(const char * pCurveNodeName,const char * pChannel)
```

Комментарий исходника

```
Creates a new curve and connects it to the specified channel of the animation curve node named pCurveNodeName.
If this animation curve node is composite, this function will try to search all children animation curve nodes
recursively for the one named pCurveNodeName.
\param pCurveNodeName Name of the FbxAnimCurveNode we are looking for.
\param pChannel Channel identifier.
\return Pointer to the FbxAnimCurve or NULL if an error occurred.
\remarks pCurveNodeName cannot be empty.
\remarks If the pChannel identifier is left NULL, the first valid channel will be used to create curve.
```

<a id="sym-1815204"></a>

## FbxAnimCurveNode::CreateCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 258 · prototype

```
FbxAnimCurve * FbxAnimCurveNode::CreateCurve(const char * pCurveNodeName,unsigned int pChannelId=0)
```

Комментарий исходника

```
Creates a new curve and connects it to the specified channel of the animation curve node named pCurveNodeName.
If this animation curve node is composite, this function will try to search all children animation curve nodes
recursively for the one named pCurveNodeName.
\param pCurveNodeName Name of the FbxAnimCurveNode we are looking for.
\param pChannelId Channel index.
\return Pointer to the FbxAnimCurve or NULL if an error occurred.
\remarks pCurveNodeName cannot be empty.
         If the pChannelId is not assigned, the first valid channel will be used to create curve.
```

<a id="sym-1815205"></a>

## FbxAnimCurveNode::GetCurveCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 273 · prototype

```
int FbxAnimCurveNode::GetCurveCount(unsigned int pChannelId,const char * pCurveNodeName=NULL)
```

Комментарий исходника

```
Get the number of FbxAnimCurve connected to the specified channel.
If this animation curve node is composite, this function will try to search all children animation curve nodes
recursively for the one named pCurveNodeName.
\param pChannelId Channel index.
\param pCurveNodeName Name of the FbxAnimCurveNode we are looking for.
\return The number of animation curves on the specified channel or 0 if an error occurred.
\remarks This method fails if the FbxAnimCurveNode with name pCurveNodeName does not exist and return 0.
         If the specified channel cannot be found on the FbxAnimCurveNode with name pCurveNodeName, return 0.
\remarks If this animation curve node is composite, this function will try to search all 
         children animation curve nodes recursively for the one named pCurveNodeName.
         If the pCurveNodeName is left NULL, then only look for the curves on this animation curve node 
         even if it is composite.
```

<a id="sym-1815206"></a>

## FbxAnimCurveNode::GetCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 287 · prototype

```
FbxAnimCurve * FbxAnimCurveNode::GetCurve(unsigned int pChannelId,unsigned int pId=0,const char * pCurveNodeName=NULL)
```

Комментарий исходника

```
Get the FbxAnimCurve of the specified channel.
If this animation curve node is composite, this function will try to search all children animation curve nodes
recursively for the one named pCurveNodeName.
\param pChannelId Channel index.
\param pId The index of the desired anim curve (in case there is more than one).
\param pCurveNodeName Name of the FbxAnimCurveNode we are looking for (if this object is a composite).
\return Pointer to the FbxAnimCurve that matches the criteria.
\remarks This method fails if the FbxAnimCurveNode with name pCurveNodeName does not exist and return NULL.
         If the specified channel cannot be found in the FbxAnimCurveNode with name pCurveNodeName, return NULL.
\remarks If the pCurveNodeName is left NULL, then only search in the curves on this animation curve node 
         even if it is composite.
```

<a id="sym-1815207"></a>

## FbxAnimCurveNode::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 295 · prototype

```
FbxObject & FbxAnimCurveNode::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815208"></a>

## FbxAnimCurveNode::CurveNodeNameFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 297 · prototype

```
const char * FbxAnimCurveNode::CurveNodeNameFrom(const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815209"></a>

## FbxAnimCurveNode::EvaluateChannels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 298 · prototype

```
bool FbxAnimCurveNode::EvaluateChannels(FbxAnimCurveNode * pCurveNode,double * pData,unsigned int pCount,FbxTime pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815210"></a>

## FbxAnimCurveNode::ReleaseKFCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 300 · prototype

```
void FbxAnimCurveNode::ReleaseKFCurveNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815211"></a>

## FbxAnimCurveNode::SyncChannelsWithKFCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 301 · prototype

```
void FbxAnimCurveNode::SyncChannelsWithKFCurve()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815212"></a>

## FbxAnimCurveNode::UseQuaternionInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 303 · function

```
bool FbxAnimCurveNode::UseQuaternionInterpolation()
```

Результат определяет оператор != для левого операнда mQuaternionInterpolation и правого операнда 0.

AST · строки 303–303

```
303 Возвращает mQuaternionInterpolation != 0
```

<a id="sym-1815213"></a>

## FbxAnimCurveNode::SetQuaternionInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 304 · prototype

```
bool FbxAnimCurveNode::SetQuaternionInterpolation(unsigned short pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815214"></a>

## FbxAnimCurveNode::GetQuaternionInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 305 · function

```
unsigned short FbxAnimCurveNode::GetQuaternionInterpolation()
```

AST · строки 305–305

```
305 Возвращает mQuaternionInterpolation
```

<a id="sym-1815215"></a>

## FbxAnimCurveNode::SetKFCurveNodeLayerType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 306 · prototype

```
void FbxAnimCurveNode::SetKFCurveNodeLayerType(FbxProperty & pProp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815216"></a>

## FbxAnimCurveNode::GetKFCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 307 · prototype

```
KFCurveNode * FbxAnimCurveNode::GetKFCurveNode(bool pNoCreate=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815217"></a>

## FbxAnimCurveNode::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 312 · prototype

```
void FbxAnimCurveNode::Evaluate(double * pData,FbxTime pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815218"></a>

## FbxAnimCurveNode::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 315 · prototype

```
void FbxAnimCurveNode::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815219"></a>

## FbxAnimCurveNode::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 316 · prototype

```
void FbxAnimCurveNode::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815220"></a>

## FbxAnimCurveNode::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 317 · prototype

```
void FbxAnimCurveNode::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815221"></a>

## FbxAnimCurveNode::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 318 · prototype

```
bool FbxAnimCurveNode::ConnectNotify(const FbxConnectEvent & pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815222"></a>

## FbxAnimCurveNode::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 320 · prototype

```
FbxAnimCurveNode * FbxAnimCurveNode::Find(FbxAnimCurveNode * pRoot,const FbxString & pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815223"></a>

## FbxAnimCurveNode::GetChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 323 · prototype

```
FbxProperty FbxAnimCurveNode::GetChannel(const char * pChnl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815224"></a>

## FbxAnimCurveNode::GetChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 324 · prototype

```
FbxProperty FbxAnimCurveNode::GetChannel(unsigned int pChnlId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815225"></a>

## FbxAnimCurveNode::GetCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 338 · prototype

```
FbxAnimCurve * FbxAnimCurveNode::GetCurve(unsigned int pChannelId,unsigned int pId,FbxAnimCurveNode * pCurveNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815226"></a>

## FbxAnimCurveNode::ConnectToChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 339 · prototype

```
bool FbxAnimCurveNode::ConnectToChannel(FbxProperty & p,FbxAnimCurve * pCurve,bool pInFront)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815227"></a>

## FbxAnimCurveNode::ResetKFCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 340 · prototype

```
void FbxAnimCurveNode::ResetKFCurveNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815228"></a>

## FbxAnimCurveNode::SyncKFCurveValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 341 · prototype

```
void FbxAnimCurveNode::SyncKFCurveValue(FbxAnimCurve * pCurve,double pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815229"></a>

## FbxAnimCurveNode::ReleaseOwnershipOfKFCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 342 · prototype

```
void FbxAnimCurveNode::ReleaseOwnershipOfKFCurve(int pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815230"></a>

## FbxAnimCurveNode::CreateCurveGeneral

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 344 · prototype

```
FbxAnimCurve * FbxAnimCurveNode::CreateCurveGeneral(const char * pCurveNodeName,T pChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815231"></a>

## GetAllAnimCurves

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 348 · prototype

```
FBXSDK_DLL void GetAllAnimCurves(FbxAnimStack * pAnimStack,FbxArray<FbxAnimCurve * > & pCurves)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815232"></a>

## GetAllAnimCurves

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvenode.h, строка 349 · prototype

```
FBXSDK_DLL void GetAllAnimCurves(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxArray<FbxAnimCurve * > & pCurves)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815233"></a>

## FbxAnimEvalClassic::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 34 · prototype

```
FbxAnimEvalClassic::FBXSDK_OBJECT_DECLARE(FbxAnimEvalClassic,FbxAnimEvaluator)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815234"></a>

## FbxAnimEvalClassic::ComputeTRSLocal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 48 · prototype

```
void FbxAnimEvalClassic::ComputeTRSLocal(FbxNodeEvalState * pResult,FbxNode * pNode,const FbxTime & pTime,FbxAnimStack * pStack)
```

Комментарий исходника

```
Calculate values of properties LclTranslation, LclRotation, LclScaling of a node at the specified time 
  and update the mLT, mLR, mLT fields of the node's NodeEvalState.
\param pResult The NodeEvalState to update.
\param pNode The node to evaluate.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pStack The current animation stack used by the evaluator.
\remarks Values of properties LclTranslation, LclRotation, LclScaling will be updated to pResult->mLT, pResult->mLR, pResult->mLS. 
 The translation, rotation and scaling limits are taken into consideration.
 Only LclTranslation, LclRotation and LclScaling are taken into accounts, no other transform, such as pivot, offset are calculated here.
```

<a id="sym-1815235"></a>

## FbxAnimEvalClassic::ComputeGlobalTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 63 · prototype

```
void FbxAnimEvalClassic::ComputeGlobalTransform(FbxNodeEvalState * pResult,FbxNode * pNode,const FbxTime & pTime,FbxAnimStack * pStack,FbxNode::EPivotSet pPivotSet,bool pApplyTarget)
```

Комментарий исходника

```
Calculate global transform of a node at the specified time and update the mGX field of the node's NodeEvalState.
\param pResult The NodeEvalState to update.
\param pNode The node to evaluate.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pStack The current animation stack used by the evaluator.
\param pPivotSet The pivot set to take into account.
\param pApplyTarget Applies the necessary transform to align into the target node
\remarks 	Calculated global transform will be updated to pResult->mGX.
ComputeGlobalTransform must be called after the call to ComputeTRSLocal, there is a dependency.
All transforms are taken into account, including:
Transform = Translation * RotationOffset* RotationPivot* PreRotation * LocalRotation* PostRotation * RotationPivotInverse* ScalingOffset* ScalingPivot* LocalScaling* ScalingPivotInverse
Also,the translation, rotation and scaling limits are taken into consideration.
```

<a id="sym-1815236"></a>

## FbxAnimEvalClassic::ComputeLocalTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 78 · prototype

```
void FbxAnimEvalClassic::ComputeLocalTransform(FbxNodeEvalState * pResult,FbxNode * pNode,const FbxTime & pTime,FbxAnimStack * pStack,FbxNode::EPivotSet pPivotSet,bool pApplyTarget)
```

Комментарий исходника

```
Calculate local transform of a node at the specified time and update the mLX field of the node's NodeEvalState.
\param pResult The NodeEvalState to update.
\param pNode The node to evaluate.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pStack The current animation stack used by the evaluator.
\param pPivotSet The pivot set to take into account.
\param pApplyTarget Applies the necessary transform to align into the target node
\remarks 	Calculated local transform will be updated to pResult->mLX.
ComputeLocalTransform must be called after the call to ComputeGlobalTransform, there is a dependency.
The local transform matrix is calculated in this way: ParentGlobal.Inverse() * Global, all transforms such as pre/post rotation are taken into consideration.
To get values of properties LclTranslation, LclRotaion and LclScaling at the specified time, please use ComputeTRSLocal.
Also,the translation, rotation and scaling limits are taken into consideration.
```

<a id="sym-1815237"></a>

## FbxAnimEvalClassic::HasAnimationCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 85 · prototype

```
bool FbxAnimEvalClassic::HasAnimationCurveNode(FbxProperty & pProperty,FbxAnimLayer * pAnimLayer)
```

Комментарий исходника

```
Check if the property has corresponding animation curve node on the specified animation layer.
\param pProperty  The property to check.
\param pAnimLayer The animation layer to check on.
\return           \c true if pProperty has corresponding animation curve node on pAnimLayer, \c false otherwise.
```

<a id="sym-1815238"></a>

## FbxAnimEvalClassic::ComputeTRSAnimationLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 100 · prototype

```
void FbxAnimEvalClassic::ComputeTRSAnimationLayer(FbxNodeEvalState * pResult,FbxNode * pNode,FbxVector4 & pLT,FbxVector4 & pLR,FbxVector4 & pLS,const FbxTime & pTime,FbxAnimLayer * pLayer,bool pBlend)
```

Комментарий исходника

```
Calculate values of properties LclTranslation, LclRotation, LclScaling of a node at the specified time on certain animation layer.
\param pResult The NodeEvalState to update.
\param pNode The node to evaluate.
\param pLT To take the calculated value of LclTranslation.
\param pLR To take the calculated value of LclRotation.
\param pLS To take the calculated value of LclScaling.
\param pTime The time used for evaluate. 
\param pLayer The current animation layer used to do the calculation.
\param pBlend if \c false, only animation on current layer will be taken into account, and pResult->mCurveNode will be updated accordingly.
if \c true, the value on this animation layer will be blended with current value of pLT, pLR and pLS.
\remarks The usual usage of this function is to call it on the first animation layer with out blending, then call it repeatedly on other 
 animation layers with blending to get the blended value of pLT, pLR and pLS of all animation layers.
```

<a id="sym-1815239"></a>

## FbxAnimEvalClassic::BlendPropertyEvalWithLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 112 · prototype

```
void FbxAnimEvalClassic::BlendPropertyEvalWithLayer(double * pResult,int pResultSize,FbxProperty & pProperty,FbxNodeEvalState * pEvalState,const FbxTime & pTime,FbxAnimLayer * pLayer,EBlendType pType)
```

Комментарий исходника

```
Blend value of a property on certain animation layer to pResult.
\param pResult The blended value of the property.
\param pResultSize The elements number of the property value.
\param pProperty  The property to be blended.
\param pEvalState An auxiliary parameter, the NodeEvalState to get rotation order for eRotation type blending.
\param pTime The time used for evaluate. 
\param pLayer The current animation layer used to do the calculation.
\param pType There are three blend types, eSimple, eRotation, eScaling
\remarks The blended value will be kept in pResult.
```

<a id="sym-1815240"></a>

## FbxAnimEvalClassic::BlendSimple

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 124 · prototype

```
void FbxAnimEvalClassic::BlendSimple(double * pResult,int pResultSize,double * pApply,int pApplySize,double pWeight,FbxAnimLayer::EBlendMode pBlendMode)
```

Комментарий исходника

```
Blends two arrays of values in a simple weighted linear blending way.
\param pResult The first array of values to be blended.
\param pResultSize The number of elements of the first value to be blended.
\param pApply  The second array of values to be blended.
\param pApplySize The number of elements of the second value to be blended.
\param pWeight The weight used to blend. 
\param pBlendMode The blend mode to use.
\see BlendMode
\remarks The blended value will be kept in pResult.
```

<a id="sym-1815241"></a>

## FbxAnimEvalClassic::BlendRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 138 · prototype

```
void FbxAnimEvalClassic::BlendRotation(double * pResult,int pResultSize,double * pApply,int pApplySize,double pWeight,FbxAnimLayer::EBlendMode pBlendMode,FbxAnimLayer::ERotationAccumulationMode pRotAccuMode,int pRotationOrder)
```

Комментарий исходника

```
Blends two arrays of values representing rotations.
\param pResult The first array of values to be blended.
\param pResultSize The number of elements of the first value to be blended.
\param pApply  The second array of values to be blended.
\param pApplySize The number of elements of the second value to be blended.
\param pWeight The weight used to blend. 
\param pBlendMode The blend mode to use.
\param pRotAccuMode The rotation accumulation mode.
\param pRotationOrder The rotation order to be used for blending.
\remarks The blended value will be kept in pResult. And this blend should not be used with anything other than rotations.
\see BlendMode, RotationAccumulationMode
```

<a id="sym-1815242"></a>

## FbxAnimEvalClassic::BlendScaling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 151 · prototype

```
void FbxAnimEvalClassic::BlendScaling(double * pResult,int pResultSize,double * pApply,int pApplySize,double pWeight,FbxAnimLayer::EBlendMode pBlendMode,FbxAnimLayer::EScaleAccumulationMode pScaleAccuMode)
```

Комментарий исходника

```
Blends two arrays of values representing scaling transforms.
\param pResult The first array of values to be blended.
\param pResultSize The number of elements of the first value to be blended.
\param pApply  The second array of values to be blended.
\param pApplySize The number of elements of the second value to be blended.
\param pWeight The weight used to blend. 
\param pBlendMode The blend mode to use.
\param pScaleAccuMode The scaling accumulation mode.
\remarks The blended value will be kept in pResult.And this blend should not be used with anything other than scaling transform.
\see BlendMode, ScaleAccumulationMode.
```

<a id="sym-1815243"></a>

## FbxAnimEvalClassic::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 158 · prototype

```
void FbxAnimEvalClassic::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815244"></a>

## FbxAnimEvalClassic::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 159 · prototype

```
void FbxAnimEvalClassic::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815245"></a>

## FbxAnimEvalClassic::EvaluateNodeTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 161 · prototype

```
void FbxAnimEvalClassic::EvaluateNodeTransform(FbxNodeEvalState * pResult,FbxNode * pNode,const FbxTime & pTime,FbxNode::EPivotSet pPivotSet,bool pApplyTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815246"></a>

## FbxAnimEvalClassic::EvaluatePropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalclassic.h, строка 162 · prototype

```
void FbxAnimEvalClassic::EvaluatePropertyValue(FbxPropertyEvalState * pResult,FbxProperty & pProperty,const FbxTime & pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815247"></a>

## FbxAnimEvalState::GetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 46 · prototype

```
FbxTime FbxAnimEvalState::GetTime() const
```

Комментарий исходника

```
Get the time associated with this evaluation state.
\return The time associated with this evaluation state.
```

<a id="sym-1815248"></a>

## FbxAnimEvalState::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 49 · prototype

```
void FbxAnimEvalState::Reset()
```

Комментарий исходника

```
Reset an evaluation state by deleting the cache it contains. This will remove all entries in the cache.
```

<a id="sym-1815249"></a>

## FbxAnimEvalState::Begin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 54 · prototype

```
void FbxAnimEvalState::Begin(const FbxTime & pTime)
```

Комментарий исходника

```
Start a new evaluation state frame by zeroing the cache it contains, and changing its associated time. All
node and property entries will remain in the list, but their evaluation state will not be up-to-date.
\param pTime The time at which the evaluation state should be set after the invalidation.
```

<a id="sym-1815250"></a>

## FbxAnimEvalState::Flush

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 58 · prototype

```
void FbxAnimEvalState::Flush(FbxNode * pNode)
```

Комментарий исходника

```
Invalidate a node evaluation state to force update on next evaluation.
\param pNode The node that needs to be updated on next evaluation.
```

<a id="sym-1815251"></a>

## FbxAnimEvalState::Flush

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 62 · prototype

```
void FbxAnimEvalState::Flush(FbxProperty & pProperty)
```

Комментарий исходника

```
Invalidate a property evaluation state to force update on next evaluation.
\param pProperty The property that needs to be updated on next evaluation.
```

<a id="sym-1815252"></a>

## FbxAnimEvalState::GetNodeEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 67 · prototype

```
FbxNodeEvalState * FbxAnimEvalState::GetNodeEvalState(FbxNode * pNode)
```

Комментарий исходника

```
Get node transform evaluation result from the evaluation state.
\param pNode The node for which the value was stored.
\return The global or local matrix transform for the specified node.
```

<a id="sym-1815253"></a>

## FbxAnimEvalState::GetPropertyEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 72 · prototype

```
FbxPropertyEvalState * FbxAnimEvalState::GetPropertyEvalState(FbxProperty & pProperty)
```

Комментарий исходника

```
Get a property evaluation result from the evaluation state.
\param pProperty The property for which the value was stored.
\return The result value that was stored.
```

<a id="sym-1815254"></a>

## FbxAnimEvalState::GetPropertyCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 78 · prototype

```
FbxAnimCurveNode * FbxAnimEvalState::GetPropertyCurveNode(FbxProperty & pProperty,FbxAnimLayer * pAnimLayer)
```

Комментарий исходника

```
Get a property curve node from the evaluation state for quick access.
\param pProperty The property to search for its animation curve node.
\param pAnimLayer The animation layer on which the animation curve node must be searched.
\remark This function uses a map to store animation curve node search results. If animation curve nodes are replaced, the evaluation state must be reset.
```

<a id="sym-1815255"></a>

## FbxAnimEvalState::FbxAnimEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 84 · prototype

```
FbxAnimEvalState::FbxAnimEvalState()
```

Вхождение вызова · строки 84–84

```
84 В теле другой функции вызывается FbxAnimEvalState(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1815256"></a>

## FbxAnimEvalState::~FbxAnimEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 85 · prototype

```
FbxAnimEvalState::~FbxAnimEvalState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815257"></a>

## FbxEvalState::FbxEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 99 · function

```
FbxEvalState::FbxEvalState()
```

AST · строки 99–99

```
99 Инициализирует — : mUpToDate(false)
99 Пустое тело функции.
```

<a id="sym-1815258"></a>

## FbxNodeEvalState::FbxNodeEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 107 · prototype

```
FbxNodeEvalState::FbxNodeEvalState(FbxNode * pNode)
```

Вхождение вызова · строки 107–107

```
107 В теле другой функции вызывается FbxNodeEvalState(FbxNode* pNode). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1815259"></a>

## FbxPropertyEvalState::FbxPropertyEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 125 · prototype

```
FbxPropertyEvalState::FbxPropertyEvalState(FbxProperty & pProperty)
```

Вхождение вызова · строки 125–125

```
125 В теле другой функции вызывается FbxPropertyEvalState(FbxProperty& pProperty). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1815260"></a>

## FbxPropertyEvalState::~FbxPropertyEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 126 · prototype

```
FbxPropertyEvalState::~FbxPropertyEvalState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815261"></a>

## FbxPropertyEvalState::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 128 · function

```
T FbxPropertyEvalState::Get() const
```

AST · строки 128–128

```
128 Объявляет — T lValue;
128 Вызывает mValue->Get(&lValue, FbxTypeOf(lValue))
128 Возвращает lValue
```

<a id="sym-1815262"></a>

## FbxPropertyEvalState::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevalstate.h, строка 129 · function

```
bool FbxPropertyEvalState::Set(const T & pValue)
```

AST · строки 129–129

```
129 Возвращает mValue->Set(&pValue, FbxTypeOf(pValue))
```

<a id="sym-1815263"></a>

## FbxAnimEvaluator::FBXSDK_ABSTRACT_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 63 · prototype

```
FbxAnimEvaluator::FBXSDK_ABSTRACT_OBJECT_DECLARE(FbxAnimEvaluator,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-536)

<a id="sym-1815264"></a>

## FbxAnimEvaluator::GetNodeGlobalTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 73 · prototype

```
FbxAMatrix & FbxAnimEvaluator::GetNodeGlobalTransform(FbxNode * pNode,const FbxTime & pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns a node's global transformation matrix at the specified time. The node's translation, rotation and scaling limits are taken into consideration.
\param pNode The node to evaluate.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting global transform of the specified node at the specified time.
```

<a id="sym-1815265"></a>

## FbxAnimEvaluator::GetNodeLocalTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 85 · prototype

```
FbxAMatrix & FbxAnimEvaluator::GetNodeLocalTransform(FbxNode * pNode,const FbxTime & pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns a node's local transformation matrix at the specified time. The node's translation, rotation and scaling limits are taken into consideration.
\param pNode The node to evaluate.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting local transform of the specified node for the specified time.
\remarks The local transform matrix is calculated in this way: ParentGlobal.Inverse * Global, all transforms such as pre/post rotation are taken into consideration.
This will return a different value than LclTranslation, LclRotation and LclScaling at the specified time. To evaluate these properties separately
without taking pre/post rotation, pivots and offsets into consideration, please use GetNodeLocalTranslation(), GetNodeLocalRotation() and GetNodeLocalScaling().
```

<a id="sym-1815266"></a>

## FbxAnimEvaluator::GetNodeLocalTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 95 · prototype

```
FbxVector4 & FbxAnimEvaluator::GetNodeLocalTranslation(FbxNode * pNode,const FbxTime & pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns the value of a node's LclTranslation property at the specified time. 
No pivot, offsets, or any other transform is taken into consideration. The translation limit is applied.
\param pNode The transform node to evaluate.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting value of LclTranslation property of the specified node at the specified time.
```

<a id="sym-1815267"></a>

## FbxAnimEvaluator::GetNodeLocalRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 105 · prototype

```
FbxVector4 & FbxAnimEvaluator::GetNodeLocalRotation(FbxNode * pNode,const FbxTime & pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns the value of a node's LclRotation property at the specified time. 
No pre/post rotation, rotation pivot, rotation offset or any other transform is taken into consideration. The rotation limit is applied.
\param pNode The transform node to evaluate.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting value of LclRotation property of the specified node at the specified time.
```

<a id="sym-1815268"></a>

## FbxAnimEvaluator::GetNodeLocalScaling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 115 · prototype

```
FbxVector4 & FbxAnimEvaluator::GetNodeLocalScaling(FbxNode * pNode,const FbxTime & pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Returns the value of a node's LclScaling property at the specified time. 
No scaling pivot, scaling offset or any other transform is taken into consideration. The scaling limit is applied.
\param pNode The transform node to evaluate.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account
\param pApplyTarget Applies the necessary transform to align into the target node
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The resulting value of LclScaling property of the specified node at the specified time.
```

<a id="sym-1815269"></a>

## FbxAnimEvaluator::GetPropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 124 · function

```
T FbxAnimEvaluator::GetPropertyValue(FbxProperty & pProperty,const FbxTime & pTime,bool pForceEval=false)
```

AST · строки 124–124

```
124 Объявляет — FbxPropertyEvalState* s = GetPropertyEvalState(pProperty, pTime, pForceEval);
124 Возвращает s->Get<T>()
```

<a id="sym-1815270"></a>

## FbxAnimEvaluator::GetPropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 126 · function

```
T FbxAnimEvaluator::GetPropertyValue(FbxProperty & pProperty,const FbxTime & pTime,bool pForceEval=false)
```

AST · строки 126–126

```
126 Возвращает GetPropertyEvalState(pProperty, pTime, pForceEval)->Get<T>()
```

<a id="sym-1815271"></a>

## FbxAnimEvaluator::GetPropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 134 · prototype

```
FbxPropertyValue & FbxAnimEvaluator::GetPropertyValue(FbxProperty & pProperty,const FbxTime & pTime,bool pForceEval=false)
```

Комментарий исходника

```
Get a property's value at the specified time.
\param pProperty The property to evaluate.
\param pTime The time used for evaluate.
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The property value at the specified time. Use FbxPropertyValue::Get() to retrieve the value into a pointer location of your choice.
```

<a id="sym-1815272"></a>

## FbxAnimEvaluator::GetPropertyCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 140 · prototype

```
FbxAnimCurveNode * FbxAnimEvaluator::GetPropertyCurveNode(FbxProperty & pProperty,FbxAnimLayer * pAnimLayer)
```

Комментарий исходника

```
Get a property curve node from the evaluation state for quick access.
\param pProperty The property to search for its animation curve node.
\param pAnimLayer The animation layer on which the animation curve node must be searched.
\remark This function uses a map to store animation curve node search results. If animation curve nodes are replaced, the evaluation state must be reset.
```

<a id="sym-1815273"></a>

## FbxAnimEvaluator::ValidateTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 146 · prototype

```
FbxTime FbxAnimEvaluator::ValidateTime(const FbxTime & pTime)
```

Комментарий исходника

```
Validate if the given time value is within animation stack time span range.
\param pTime The time value to validate.
\return The new validated time, clamped by the animation stack time span range.
\remarks If no animation stack are found, time zero is returned. This function is not used by the evaluator itself.
```

<a id="sym-1815274"></a>

## FbxAnimEvaluator::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 149 · prototype

```
void FbxAnimEvaluator::Reset()
```

Комментарий исходника

```
Completely reset the evaluation state cache by deleting all entries. This reset automatically happens when changing the current context.
```

<a id="sym-1815275"></a>

## FbxAnimEvaluator::Flush

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 153 · prototype

```
void FbxAnimEvaluator::Flush(FbxNode * pNode)
```

Комментарий исходника

```
Clears the specified node evaluation state cache, so the next time the evaluation is called for this node it get refreshed.
\param pNode The node that needs to be re-evaluated in next evaluation.
```

<a id="sym-1815276"></a>

## FbxAnimEvaluator::Flush

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 157 · prototype

```
void FbxAnimEvaluator::Flush(FbxProperty & pProperty)
```

Комментарий исходника

```
Clears the specified property evaluation state cache, so the next time the evaluation is called for this property it get refreshed.
\param pProperty The property that needs to be re-evaluated in next evaluation.
```

<a id="sym-1815277"></a>

## FbxAnimEvaluator::ComputeLocalTRSFromGlobal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 169 · prototype

```
void FbxAnimEvaluator::ComputeLocalTRSFromGlobal(FbxVector4 & pRetLT,FbxVector4 & pRetLR,FbxVector4 & pRetLS,FbxNode * pNode,FbxAMatrix & pGX,const FbxTime & pTime=FBXSDK_TIME_INFINITE,FbxNode::EPivotSet pPivotSet=FbxNode::eSourcePivot,bool pApplyTarget=false,bool pForceEval=false)
```

Комментарий исходника

```
Compute node local TRS from global transform. Doesn't change cached state for current time.
\param[out] pRetLT Computed local translation.
\param[out] pRetLR Computed local rotation.
\param[out] pRetLS Computed local scaling.
\param pNode The transform node to evaluate.
\param pGX Global transformation state.
\param pTime The time used for evaluate.If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pPivotSet The pivot set to take into account.
\param pApplyTarget Applies the necessary transform to align into the target node.
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
```

<a id="sym-1815278"></a>

## FbxAnimEvaluator::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 176 · prototype

```
void FbxAnimEvaluator::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815279"></a>

## FbxAnimEvaluator::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 177 · prototype

```
void FbxAnimEvaluator::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815280"></a>

## FbxAnimEvaluator::EvaluateNodeTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 179 · prototype

```
void FbxAnimEvaluator::EvaluateNodeTransform(FbxNodeEvalState * pResult,FbxNode * pNode,const FbxTime & pTime,FbxNode::EPivotSet pPivotSet,bool pApplyTarget)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1815281"></a>

## FbxAnimEvaluator::EvaluatePropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 180 · prototype

```
void FbxAnimEvaluator::EvaluatePropertyValue(FbxPropertyEvalState * pResult,FbxProperty & pProperty,const FbxTime & pTime)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1815282"></a>

## FbxAnimEvaluator::GetDefaultEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 182 · prototype

```
FbxAnimEvalState * FbxAnimEvaluator::GetDefaultEvalState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815283"></a>

## FbxAnimEvaluator::GetEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 183 · prototype

```
FbxAnimEvalState * FbxAnimEvaluator::GetEvalState(const FbxTime & pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815284"></a>

## FbxAnimEvaluator::GetNodeEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 184 · prototype

```
FbxNodeEvalState * FbxAnimEvaluator::GetNodeEvalState(FbxNode * pNode,const FbxTime & pTime,FbxNode::EPivotSet pPivotSet,bool pApplyTarget,bool pForceEval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815285"></a>

## FbxAnimEvaluator::GetPropertyEvalState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 185 · prototype

```
FbxPropertyEvalState * FbxAnimEvaluator::GetPropertyEvalState(FbxProperty & pProperty,const FbxTime & pTime,bool pForceEval)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 126](symbols-1816.md#sym-1815270)

<a id="sym-1815286"></a>

## EvaluatePropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimevaluator.h, строка 198 · function

```
T EvaluatePropertyValue(FbxProperty & pProperty,const FbxTime & pTime,bool pForceEval)
```

AST · строки 198–201

```
200 Возвращает pProperty.GetAnimationEvaluator()-> template GetPropertyValue<T>(pProperty, pTime, pForceEval)
```

<a id="sym-1815287"></a>

## FbxAnimLayer::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimlayer.h, строка 32 · prototype

```
FbxAnimLayer::FBXSDK_OBJECT_DECLARE(FbxAnimLayer,FbxCollection)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815288"></a>

## FbxAnimLayer::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimlayer.h, строка 108 · prototype

```
void FbxAnimLayer::Reset()
```

Комментарий исходника

```
! Reset this object properties to their default value.
```

<a id="sym-1815289"></a>

## FbxAnimLayer::SetBlendModeBypass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimlayer.h, строка 125 · prototype

```
void FbxAnimLayer::SetBlendModeBypass(EFbxType pType,bool pState)
```

Комментарий исходника

```
Set the bypass flag for the given data type.
\param pType The fbxType identifier.
\param pState The new state of the bypass flag.
\remarks If pType is eFbxTypeCount, then pState is applied to all the data types.
```

<a id="sym-1815290"></a>

## FbxAnimLayer::GetBlendModeBypass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimlayer.h, строка 131 · prototype

```
bool FbxAnimLayer::GetBlendModeBypass(EFbxType pType)
```

Комментарий исходника

```
Get the current state of the bypass flag for the given data type.
\param pType The fbxType identifier.
\return The current state of the flag for a valid pType value and \c false in any other case.
```

<a id="sym-1815291"></a>

## FbxAnimLayer::CreateCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimlayer.h, строка 179 · prototype

```
FbxAnimCurveNode * FbxAnimLayer::CreateCurveNode(FbxProperty & pProperty)
```

Комментарий исходника

```
Create a FbxAnimCurveNode based on the property data type.
\param pProperty The property that the created FbxAnimCurveNode will be connected to.
\return Pointer to the created FbxAnimCurveNode, or NULL if an error occurred.
\remarks This function will fail if the property FbxPropertyFlags::eAnimatable flag is not set.
\remarks This function sets the eAnimated flag of the property.
\remarks The newly created FbxAnimCurveNode is automatically connected to both
        this object and the property.
```

<a id="sym-1815292"></a>

## FbxAnimLayer::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimlayer.h, строка 187 · prototype

```
void FbxAnimLayer::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815293"></a>

## FbxAnimLayer::GetAnimLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimlayer.h, строка 188 · prototype

```
FbxAnimLayer * FbxAnimLayer::GetAnimLayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815294"></a>

## FbxAnimStack::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimstack.h, строка 39 · prototype

```
FbxAnimStack::FBXSDK_OBJECT_DECLARE(FbxAnimStack,FbxCollection)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815295"></a>

## FbxAnimStack::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimstack.h, строка 94 · prototype

```
void FbxAnimStack::Reset(const FbxTakeInfo * pTakeInfo=NULL)
```

Комментарий исходника

```
Reset the object time spans either to their default values or from the pTakeInfo structure, if provided.
\param pTakeInfo The take info to be used during reset.
```

<a id="sym-1815296"></a>

## FbxAnimStack::GetLocalTimeSpan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimstack.h, строка 104 · prototype

```
FbxTimeSpan FbxAnimStack::GetLocalTimeSpan() const
```

Комментарий исходника

```
Get the LocalStart and LocalStop time properties as a FbxTimeSpan.
\return The current local time span.
```

<a id="sym-1815297"></a>

## FbxAnimStack::SetLocalTimeSpan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimstack.h, строка 109 · prototype

```
void FbxAnimStack::SetLocalTimeSpan(FbxTimeSpan & pTimeSpan)
```

Комментарий исходника

```
Set the LocalStart and LocalStop time properties from a FbxTimeSpan.
\param pTimeSpan The new local time span.
```

<a id="sym-1815298"></a>

## FbxAnimStack::GetReferenceTimeSpan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimstack.h, строка 114 · prototype

```
FbxTimeSpan FbxAnimStack::GetReferenceTimeSpan() const
```

Комментарий исходника

```
Get the ReferenceStart and ReferenceStop time properties as a FbxTimeSpan.
\return The current reference time span.
```

<a id="sym-1815299"></a>

## FbxAnimStack::SetReferenceTimeSpan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimstack.h, строка 119 · prototype

```
void FbxAnimStack::SetReferenceTimeSpan(FbxTimeSpan & pTimeSpan)
```

Комментарий исходника

```
Set the ReferenceStart and ReferenceStop time properties from a FbxTimeSpan.
\param pTimeSpan The new reference time span.
```

<a id="sym-1815300"></a>

## FbxAnimStack::BakeLayers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimstack.h, строка 135 · prototype

```
bool FbxAnimStack::BakeLayers(FbxAnimEvaluator * pEvaluator,FbxTime pStart,FbxTime pStop,FbxTime pPeriod)
```

Комментарий исходника

```
Bake all the animation layers on the base layer.
This function will process all the properties on every animation layer and generate a re-sampled set of
animation keys (representing the layers' evaluated result) on the base layer. Once this operation is completed
successfully, all the layers (except the base one) are destroyed. Properties that are only defined on the base 
layer will remain unaffected by the re-sampling. The stack local timespan is updated with the overall animation range.

\param pEvaluator The layer evaluator. This is the engine that evaluates the overall result of any given
                  property according to the layers flags.
\param pStart   The start time of the re-sampling range.
\param pStop    The stop time of the re-sampling range.
\param pPeriod  The time increment for the re-sampling.
\return \c true if the operation was successful and \c false in case of errors.
\remarks If this AnimStack contains only one AnimLayer, the function will return false and do nothing.
```

<a id="sym-1815301"></a>

## FbxAnimStack::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimstack.h, строка 143 · prototype

```
void FbxAnimStack::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815302"></a>

## FbxAnimStack::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimstack.h, строка 144 · prototype

```
void FbxAnimStack::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815303"></a>

## FbxAnimUtilities::IsAnimated

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 43 · prototype

```
bool FbxAnimUtilities::IsAnimated(FbxObject * pObj)
```

Комментарий исходника

```
Inspects all the properties of the given object for animation curves.
\param pObj Pointer to the object to query.
\return     \c true if at least one property is animated and \c false otherwise.
\remarks    A property is animated if it contains at least one FbxAnimCurve with keys.
```

<a id="sym-1815304"></a>

## FbxAnimUtilities::IsChannelAnimated

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 52 · prototype

```
bool FbxAnimUtilities::IsChannelAnimated(FbxObject * pObj,const char * pPropertyName,const char * pChannelName=NULL)
```

Комментарий исходника

```
Inspects the specified property of the given object for animation curves.
\param pObj             Pointer to the object to query.
\param pPropertyName    Name of the inspected property.
\param pChannelName     Name of the specific channel of the inspected property.
\return                 \c true if the specified channel is animated and \c false otherwise.
\remarks                A property is animated if it contains at least one FbxAnimCurve with keys.
```

<a id="sym-1815305"></a>

## FbxAnimUtilities::FbxAnimSplitDef::FbxAnimSplitDef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 61 · function

```
FbxAnimUtilities::FbxAnimSplitDef::FbxAnimSplitDef()
```

AST · строки 61–66

```
63 Записывает в mName значение "unnamed"
64 Записывает в mStart значение 0
65 Записывает в mEnd значение 0
```

<a id="sym-1815306"></a>

## FbxAnimUtilities::FbxAnimSplitDef::FbxAnimSplitDef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 68 · function

```
FbxAnimUtilities::FbxAnimSplitDef::FbxAnimSplitDef(const FbxString & pName,FbxTime & pStart,FbxTime & pEnd)
```

AST · строки 68–73

```
70 Записывает в mName значение pName
71 Записывает в mStart значение pStart
72 Записывает в mEnd значение pEnd
```

<a id="sym-1815307"></a>

## FbxAnimUtilities::FbxAnimSplitDef::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 75 · function

```
FbxAnimSplitDef & FbxAnimUtilities::FbxAnimSplitDef::operator =(const FbxAnimSplitDef & pRhs)
```

Границы Ctags · строки 75–81

```
77 Записывает в mName значение pRhs.mName
78 Записывает в mStart значение pRhs.mStart
79 Записывает в mEnd значение pRhs.mEnd
80 Возвращает *this
```

<a id="sym-1815308"></a>

## FbxAnimUtilities::CurveNodeIntfce::CurveNodeIntfce

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 88 · prototype

```
FbxAnimUtilities::CurveNodeIntfce::CurveNodeIntfce(void * pData)
```

Комментарий исходника

```
pData is a pointer to the private KFCurveNode
```

<a id="sym-1815309"></a>

## FbxAnimUtilities::CurveNodeIntfce::~CurveNodeIntfce

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 89 · prototype

```
FbxAnimUtilities::CurveNodeIntfce::~CurveNodeIntfce()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815310"></a>

## FbxAnimUtilities::CurveNodeIntfce::GetHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 91 · prototype

```
FbxHandle FbxAnimUtilities::CurveNodeIntfce::GetHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815311"></a>

## FbxAnimUtilities::CurveNodeIntfce::GetTimeWarpName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 93 · prototype

```
char * FbxAnimUtilities::CurveNodeIntfce::GetTimeWarpName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815312"></a>

## FbxAnimUtilities::CurveNodeIntfce::GetTimeWarp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 94 · prototype

```
CurveNodeIntfce FbxAnimUtilities::CurveNodeIntfce::GetTimeWarp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815313"></a>

## FbxAnimUtilities::CurveNodeIntfce::GetLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 96 · prototype

```
CurveNodeIntfce FbxAnimUtilities::CurveNodeIntfce::GetLayer(int pId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815314"></a>

## FbxAnimUtilities::CurveNodeIntfce::GetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 98 · prototype

```
int FbxAnimUtilities::CurveNodeIntfce::GetCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815315"></a>

## FbxAnimUtilities::CurveNodeIntfce::GetHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 99 · prototype

```
void * FbxAnimUtilities::CurveNodeIntfce::GetHandle(unsigned int pId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815316"></a>

## FbxAnimUtilities::CurveNodeIntfce::GetCurveHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 100 · prototype

```
void * FbxAnimUtilities::CurveNodeIntfce::GetCurveHandle(int pId=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815317"></a>

## FbxAnimUtilities::CurveNodeIntfce::SetCurveHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 101 · prototype

```
void FbxAnimUtilities::CurveNodeIntfce::SetCurveHandle(void * pCurveHandle,int pId=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815318"></a>

## FbxAnimUtilities::CurveNodeIntfce::FindRecursive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 102 · prototype

```
CurveNodeIntfce FbxAnimUtilities::CurveNodeIntfce::FindRecursive(const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815319"></a>

## FbxAnimUtilities::CurveNodeIntfce::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 104 · function

```
bool FbxAnimUtilities::CurveNodeIntfce::IsValid()
```

Результат определяет оператор != для левого операнда mImp и правого операнда NULL.

AST · строки 104–104

```
104 Возвращает mImp != NULL
```

<a id="sym-1815320"></a>

## FbxAnimUtilities::CurveNodeIntfce::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 105 · function

```
CurveNodeIntfce & FbxAnimUtilities::CurveNodeIntfce::operator =(CurveNodeIntfce & lRhs)
```

Границы Ctags · строки 105–109

```
107 Записывает в mImp значение lRhs.mImp
108 Возвращает *this
```

<a id="sym-1815321"></a>

## FbxAnimUtilities::CurveNodeIntfce::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 111 · function

```
bool FbxAnimUtilities::CurveNodeIntfce::operator ==(CurveNodeIntfce & lRhs)
```

AST · строки 111–114

```
113 Возвращает (mImp == lRhs.mImp)
```

<a id="sym-1815322"></a>

## FbxAnimUtilities::CurveIntfce::CurveIntfce

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 125 · prototype

```
FbxAnimUtilities::CurveIntfce::CurveIntfce(void * pData)
```

Комментарий исходника

```
pData is a pointer to the private KFCurve
```

<a id="sym-1815323"></a>

## FbxAnimUtilities::CurveIntfce::CurveIntfce

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 126 · prototype

```
FbxAnimUtilities::CurveIntfce::CurveIntfce(FbxAnimCurve * pAnimCurve)
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается CurveIntfce(FbxAnimCurve* pAnimCurve). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1815324"></a>

## FbxAnimUtilities::CurveIntfce::~CurveIntfce

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 127 · prototype

```
FbxAnimUtilities::CurveIntfce::~CurveIntfce()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815325"></a>

## FbxAnimUtilities::CurveIntfce::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 129 · prototype

```
float FbxAnimUtilities::CurveIntfce::GetValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815326"></a>

## FbxAnimUtilities::CurveIntfce::SetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 130 · prototype

```
void FbxAnimUtilities::CurveIntfce::SetValue(float pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815327"></a>

## FbxAnimUtilities::CurveIntfce::KeyGetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 131 · prototype

```
int FbxAnimUtilities::CurveIntfce::KeyGetCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815328"></a>

## FbxAnimUtilities::CurveIntfce::GetCurveHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 133 · prototype

```
void * FbxAnimUtilities::CurveIntfce::GetCurveHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815329"></a>

## FbxAnimUtilities::CurveIntfce::SetCurveHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 134 · prototype

```
void FbxAnimUtilities::CurveIntfce::SetCurveHandle(void * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815330"></a>

## FbxAnimUtilities::CurveIntfce::GetPreExtrapolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 136 · prototype

```
int FbxAnimUtilities::CurveIntfce::GetPreExtrapolation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815331"></a>

## FbxAnimUtilities::CurveIntfce::GetPreExtrapolationCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 137 · prototype

```
int FbxAnimUtilities::CurveIntfce::GetPreExtrapolationCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815332"></a>

## FbxAnimUtilities::CurveIntfce::GetPostExtrapolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 138 · prototype

```
int FbxAnimUtilities::CurveIntfce::GetPostExtrapolation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815333"></a>

## FbxAnimUtilities::CurveIntfce::GetPostExtrapolationCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 139 · prototype

```
int FbxAnimUtilities::CurveIntfce::GetPostExtrapolationCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815334"></a>

## FbxAnimUtilities::CurveIntfce::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 142 · function

```
bool FbxAnimUtilities::CurveIntfce::IsValid()
```

Результат определяет оператор != для левого операнда mImp и правого операнда NULL.

AST · строки 142–142

```
142 Возвращает mImp != NULL
```

<a id="sym-1815335"></a>

## FbxAnimUtilities::CurveIntfce::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 143 · function

```
CurveIntfce & FbxAnimUtilities::CurveIntfce::operator =(CurveIntfce & lRhs)
```

Границы Ctags · строки 143–148

```
145 Записывает в mImp значение lRhs.mImp
146 Записывает в mIsAnimCurveImp значение lRhs.mIsAnimCurveImp
147 Возвращает *this
```

<a id="sym-1815336"></a>

## FbxAnimUtilities::CurveIntfce::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 150 · function

```
bool FbxAnimUtilities::CurveIntfce::operator ==(CurveIntfce & lRhs)
```

AST · строки 150–153

```
152 Возвращает (mImp == lRhs.mImp)
```

<a id="sym-1815337"></a>

## FbxAnimUtilities::SplitAnimationIntoMultipleStacks

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 162 · prototype

```
int FbxAnimUtilities::SplitAnimationIntoMultipleStacks(FbxScene * pScene,const FbxArray<FbxAnimSplitDef * > & pAnimSplitDefinitions,const FbxAnimStack * pSrcAnimStack,FbxArray<FbxAnimStack * > & pDstStacks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815338"></a>

## FbxAnimUtilities::ShareAnimCurves

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 163 · prototype

```
void FbxAnimUtilities::ShareAnimCurves(FbxProperty & pDstProperty,FbxProperty & pSrcProperty,FbxScene * pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815339"></a>

## FbxAnimUtilities::SetTimeWarpSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 166 · prototype

```
void FbxAnimUtilities::SetTimeWarpSet(FbxMultiMap * pTWset)
```

Комментарий исходника

```
Encapsulate use of private animation data
```

<a id="sym-1815340"></a>

## FbxAnimUtilities::CreateCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 168 · prototype

```
CurveNodeIntfce FbxAnimUtilities::CreateCurveNode(const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815341"></a>

## FbxAnimUtilities::CreateCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 169 · prototype

```
CurveNodeIntfce FbxAnimUtilities::CreateCurveNode(FbxIO * pFileObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815342"></a>

## FbxAnimUtilities::CreateCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 170 · prototype

```
CurveNodeIntfce FbxAnimUtilities::CreateCurveNode(FbxIO * pFileObject,CurveNodeIntfce & pParent,bool pOnlyDefaults=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815343"></a>

## FbxAnimUtilities::CreateTimeWarpNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 171 · prototype

```
CurveNodeIntfce FbxAnimUtilities::CreateTimeWarpNode(FbxAnimCurve * pAnimCurve,const char * pFalloffName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815344"></a>

## FbxAnimUtilities::GrabCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 173 · prototype

```
CurveNodeIntfce FbxAnimUtilities::GrabCurveNode(FbxAnimCurveNode * pCN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815345"></a>

## FbxAnimUtilities::RestrieveCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 174 · prototype

```
void FbxAnimUtilities::RestrieveCurveNode(CurveNodeIntfce & pData,FbxIO * mFileObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815346"></a>

## FbxAnimUtilities::StoreCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 175 · prototype

```
void FbxAnimUtilities::StoreCurveNode(CurveNodeIntfce & pData,FbxIO * mFileObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815347"></a>

## FbxAnimUtilities::ReleaseCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 176 · prototype

```
void FbxAnimUtilities::ReleaseCurveNode(FbxAnimCurveNode * pCurveNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815348"></a>

## FbxAnimUtilities::DestroyCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 177 · prototype

```
void FbxAnimUtilities::DestroyCurveNode(CurveNodeIntfce & pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815349"></a>

## FbxAnimUtilities::DestroyCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 178 · prototype

```
void FbxAnimUtilities::DestroyCurve(CurveIntfce & pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815350"></a>

## FbxAnimUtilities::ConnectTimeWarp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 180 · prototype

```
void FbxAnimUtilities::ConnectTimeWarp(FbxAnimCurveNode * pCurveNode,CurveNodeIntfce & pData,FbxMultiMap & pTimeWarpsKFCurveNodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815351"></a>

## FbxAnimUtilities::MergeLayerAndTimeWarp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 181 · prototype

```
void FbxAnimUtilities::MergeLayerAndTimeWarp(FbxObject * pObj,FbxAnimLayer * pAnimLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815352"></a>

## FbxAnimUtilities::CopyFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 183 · prototype

```
void FbxAnimUtilities::CopyFrom(FbxAnimCurve * pAC,CurveIntfce & pFC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815353"></a>

## FbxAnimUtilities::CompareCurves

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 184 · prototype

```
bool FbxAnimUtilities::CompareCurves(FbxAnimCurve * pAC1,FbxAnimCurve * pAC2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815354"></a>

## FbxAnimUtilities::Resample

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 186 · prototype

```
void FbxAnimUtilities::Resample(FbxAnimCurve & pSourceCurve,FbxAnimCurve & pTargetCurve,FbxTime & pStart,FbxTime & pStop,FbxTime & pPeriod,FbxAnimCurveDef::EInterpolationType pInterpolation,FbxAnimCurveDef::ETangentMode pTangentMode,bool pAddStopKey=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815355"></a>

## FbxAnimUtilities::Resample

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 187 · prototype

```
void FbxAnimUtilities::Resample(FbxAnimCurve & pSourceCurve,FbxAnimCurve & pTargetCurve,FbxTime & pStart,FbxTime & pStop,FbxTime & pPeriod,bool pAddStopKey=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815356"></a>

## FbxAnimUtilities::Resample

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimutilities.h, строка 188 · prototype

```
void FbxAnimUtilities::Resample(FbxAnimCurve & pCurve,FbxTime pPeriod,FbxTime pStart=FBXSDK_TIME_MINUS_INFINITE,FbxTime pStop=FBXSDK_TIME_INFINITE,bool pKeysOnFrame=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815357"></a>

## FbxCharacterLink::FbxCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 43 · prototype

```
FbxCharacterLink::FbxCharacterLink()
```

Комментарий исходника

```
Default Constructor.
```

<a id="sym-1815358"></a>

## FbxCharacterLink::FbxCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 46 · prototype

```
FbxCharacterLink::FbxCharacterLink(const FbxCharacterLink & pCharacterLink)
```

Комментарий исходника

```
Copy Constructor.
```

<a id="sym-1815359"></a>

## FbxCharacterLink::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 51 · prototype

```
FbxCharacterLink & FbxCharacterLink::operator =(const FbxCharacterLink & pCharacterLink)
```

Комментарий исходника

```
Assignment operation
\param pCharacterLink Another FbxCharacterLink object assigned to this one.
```

<a id="sym-1815360"></a>

## FbxCharacterLink::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 54 · prototype

```
void FbxCharacterLink::Reset()
```

Комментарий исходника

```
Reset to default values.
```

<a id="sym-1815361"></a>

## FbxCharacter::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 93 · prototype

```
FbxCharacter::FBXSDK_OBJECT_DECLARE(FbxCharacter,FbxConstraint)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815362"></a>

## FbxCharacter::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 479 · prototype

```
void FbxCharacter::Reset()
```

Комментарий исходника

```
Reset to default values. 
    - Input type will be set to eInputStancePose.
    - Input object will be set to NULL.
    - Each Character link will be reset.
    - The control set will be reset.
```

<a id="sym-1815363"></a>

## FbxCharacter::SetInput

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 485 · prototype

```
void FbxCharacter::SetInput(EInputType pInputType,FbxObject * pInputObject=NULL)
```

Комментарий исходника

```
Set input type and index.
\param pInputType       Input type.
\param pInputObject     Pointer to input character if input type equals eInputCharacter, otherwise \c NULL.
```

<a id="sym-1815364"></a>

## FbxCharacter::GetInputType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 488 · prototype

```
EInputType FbxCharacter::GetInputType() const
```

Комментарий исходника

```
! Get input type.
```

<a id="sym-1815365"></a>

## FbxCharacter::GetInputObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 495 · prototype

```
FbxObject * FbxCharacter::GetInputObject() const
```

Комментарий исходника

```
Get input actor or character.
\return     Pointer or \c Null, depending on the input type.
                 - If the input type is set to eInputCharacter. The returned pointer can be casted to a pointer of type FbxCharacter.
                 - \c Null pointer if the input object has not been set, or if the input type is not set to eInputCharacter.
```

<a id="sym-1815366"></a>

## FbxCharacter::SetCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 504 · prototype

```
bool FbxCharacter::SetCharacterLink(ENodeId pCharacterNodeId,const FbxCharacterLink & pCharacterLink,bool pUpdateObjectList=true)
```

Комментарий исходника

```
Associate a character link to a given character node ID. If a character link already exists for this character node ID,
the character link will be removed.
\param pCharacterNodeId      Character node ID.
\param pCharacterLink        Character link.
\param pUpdateObjectList     Set to \c true to update the object list (default value).
\return                      \c true if successful, \c false otherwise.
```

<a id="sym-1815367"></a>

## FbxCharacter::GetCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 511 · prototype

```
bool FbxCharacter::GetCharacterLink(ENodeId pCharacterNodeId,FbxCharacterLink * pCharacterLink=NULL) const
```

Комментарий исходника

```
Get a character link associated with a given character node ID.
\param pCharacterNodeId     ID of character node requested.
\param pCharacterLink       Optional pointer to receive the character link if function succeeds.
\return                     \c true if successful, \c false otherwise.
```

<a id="sym-1815368"></a>

## FbxCharacter::GetControlSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 516 · prototype

```
FbxControlSet & FbxCharacter::GetControlSet() const
```

Комментарий исходника

```
Get control set associated with the character.
\return     Return the control set associated with the character.
```

<a id="sym-1815369"></a>

## FbxCharacter::GetCharacterGroupCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 522 · prototype

```
int FbxCharacter::GetCharacterGroupCount(EGroupId pCharacterGroupId)
```

Комментарий исходника

```
Get number of elements in a given character group.
\param pCharacterGroupId     Character group ID.
\return                      The number of elements in the pCharacterGroupId character group.
```

<a id="sym-1815370"></a>

## FbxCharacter::GetCharacterGroupElementByIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 529 · prototype

```
ENodeId FbxCharacter::GetCharacterGroupElementByIndex(EGroupId pCharacterGroupId,int pIndex)
```

Комментарий исходника

```
Get character node ID of an element in a given character group.
\param pCharacterGroupId     Character group ID.
\param pIndex                Character index ID.
\return                      Character node ID.
```

<a id="sym-1815371"></a>

## FbxCharacter::GetCharacterGroupNameByIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 537 · prototype

```
char * FbxCharacter::GetCharacterGroupNameByIndex(EGroupId pCharacterGroupId,int pIndex)
```

Комментарий исходника

```
Get character node name of an element in a given character group.
\param pCharacterGroupId     Character group ID.
\param pIndex                Character index ID.
\return                      Character node name.
```

<a id="sym-1815372"></a>

## FbxCharacter::GetCharacterGroupVersionByIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 544 · prototype

```
int FbxCharacter::GetCharacterGroupVersionByIndex(EGroupId pCharacterGroupId,int pIndex)
```

Комментарий исходника

```
Get character node version of an element in a given character group.
\param pCharacterGroupId     Character group ID.
\param pIndex                Character index ID.
\return                      Character node version.
```

<a id="sym-1815373"></a>

## FbxCharacter::FindCharacterGroupIndexByName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 553 · prototype

```
bool FbxCharacter::FindCharacterGroupIndexByName(const char * pName,bool pForceGroupId,EGroupId & pCharacterGroupId,int & pIndex)
```

Комментарий исходника

```
Find the character group index associated with a given character node name.
\param pName                 Character node name.
\param pForceGroupId         Set to \c true to force the character group ID.
\param pCharacterGroupId     Receives character group ID.
\param pIndex                Receives character index ID.
\return                      \c true if successful, otherwise \c false.
```

<a id="sym-1815374"></a>

## FbxCharacter::GetCharacterGroupIndexByElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 562 · prototype

```
bool FbxCharacter::GetCharacterGroupIndexByElement(ENodeId pCharacterNodeId,EGroupId & pCharacterGroupId,int & pIndex)
```

Комментарий исходника

```
Get character node group and index of a given character node ID.
\param pCharacterNodeId     Character node ID.
\param pCharacterGroupId    if the Character node ID is found, the method returns the group ID through this parameter
\param pIndex               if the Character node ID is found, the method returns the index through this parameter
\remarks                    Only works for a character node ID that is part of a group.
\return                     \c true if successful, \c false otherwise.
```

<a id="sym-1815375"></a>

## FbxCharacter::GetCharacterGroupVersionByElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 570 · prototype

```
bool FbxCharacter::GetCharacterGroupVersionByElement(ENodeId pCharacterNodeId,int & pVersion)
```

Комментарий исходника

```
Get character node version of a given character node ID.
\param pCharacterNodeId     Character node ID to get version.
\param pVersion             if the node ID is found, the method returns the version through this parameter
\remarks                    Only works for a character node ID is part of a group.
\return                     \c true if successful, \c false otherwise.
```

<a id="sym-1815376"></a>

## FbxCharacter::GetCharacterNodeNameFromNodeId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 579 · prototype

```
bool FbxCharacter::GetCharacterNodeNameFromNodeId(ENodeId pCharacterNodeId,char * & pName)
```

Комментарий исходника

```
Get character node name associated with a given character node ID.
\param pCharacterNodeId     Character node ID to get name.
\param pName                if the node ID is found, the method returns the node name through this parameter
                            Since the Pointer points to internal data, it is not necessary to allocate a string buffer 
                            before calling this function.
\return                     \c true if a name exists for the given node ID.
```

<a id="sym-1815377"></a>

## FbxCharacter::GetCharacterNodeIdFromNodeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 586 · prototype

```
bool FbxCharacter::GetCharacterNodeIdFromNodeName(const char * pName,ENodeId & pCharacterNodeId)
```

Комментарий исходника

```
Get the character node ID associated with a given character node name.
\param pName                Character node name to get node ID.
\param pCharacterNodeId     if the node name is found, this method returns the node ID through this parameter
\return                     \c true if a node ID exists for the given node name.
```

<a id="sym-1815378"></a>

## FbxCharacter::SetVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 922 · function

```
void FbxCharacter::SetVersion(int pVersion)
```

Выполняет присваивание mCharacterVersion из pVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 922–922

```
922 Записывает в mCharacterVersion значение pVersion
```

<a id="sym-1815379"></a>

## FbxCharacter::Version

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 923 · function

```
int FbxCharacter::Version()
```

AST · строки 923–923

```
923 Возвращает mCharacterVersion
```

<a id="sym-1815380"></a>

## FbxCharacter::SetValuesFromLegacyLoad

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 924 · prototype

```
void FbxCharacter::SetValuesFromLegacyLoad()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815381"></a>

## FbxCharacter::SetValuesForLegacySave

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 925 · prototype

```
void FbxCharacter::SetValuesForLegacySave(int pVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815382"></a>

## FbxCharacter::RestoreValuesFromLegacySave

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 926 · prototype

```
void FbxCharacter::RestoreValuesFromLegacySave()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815383"></a>

## FbxCharacter::IsLegacy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 927 · prototype

```
bool FbxCharacter::IsLegacy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815384"></a>

## FbxCharacter::GetPropertyInfoCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 929 · prototype

```
int FbxCharacter::GetPropertyInfoCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815385"></a>

## FbxCharacter::GetPropertyInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 930 · prototype

```
void FbxCharacter::GetPropertyInfo(char * & pCharacterPropertyName,char * & pCharacterPropertyModeName,EPropertyUnit & pUnit,int & pPropertyIndex,char * & pHIKPropertyName,char * & pHIKPropertyModeName,int pIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815386"></a>

## FbxCharacter::GetFbxCharacterPropertyFromHIKProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 931 · prototype

```
void FbxCharacter::GetFbxCharacterPropertyFromHIKProperty(char * & pCharacterPropertyName,char * & pCharacterPropertyModeName,EPropertyUnit & pUnit,int & pPropertyIndex,const char * pHIKPropertyName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815387"></a>

## FbxCharacter::GetCharacterLinkPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 933 · prototype

```
FbxCharacterLink * FbxCharacter::GetCharacterLinkPtr(ENodeId pCharacterNodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815388"></a>

## FbxCharacter::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 935 · prototype

```
FbxObject * FbxCharacter::Clone(FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815389"></a>

## FbxCharacter::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 938 · prototype

```
void FbxCharacter::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815390"></a>

## FbxCharacter::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 939 · prototype

```
void FbxCharacter::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815391"></a>

## FbxCharacter::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 940 · prototype

```
void FbxCharacter::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815392"></a>

## FbxCharacter::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 942 · prototype

```
FbxObject & FbxCharacter::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815393"></a>

## FbxCharacter::GetConstraintType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 943 · prototype

```
EType FbxCharacter::GetConstraintType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815394"></a>

## FbxCharacter::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 944 · prototype

```
FbxStringList FbxCharacter::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815395"></a>

## FbxCharacter::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 945 · prototype

```
bool FbxCharacter::ConnectNotify(FbxConnectEvent const & pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815396"></a>

## FbxCharacter::InverseProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 948 · prototype

```
bool FbxCharacter::InverseProperty(FbxProperty & pProp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815397"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 958 · function

```
EFbxType FbxTypeOf(const FbxCharacter::EOffAutoUser &)
```

AST · строки 958–958

```
958 Возвращает eFbxEnum
```

<a id="sym-1815398"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 959 · function

```
EFbxType FbxTypeOf(const FbxCharacter::EAutoUser &)
```

AST · строки 959–959

```
959 Возвращает eFbxEnum
```

<a id="sym-1815399"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 960 · function

```
EFbxType FbxTypeOf(const FbxCharacter::EPostureMode &)
```

AST · строки 960–960

```
960 Возвращает eFbxEnum
```

<a id="sym-1815400"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 961 · function

```
EFbxType FbxTypeOf(const FbxCharacter::EFloorPivot &)
```

AST · строки 961–961

```
961 Возвращает eFbxEnum
```

<a id="sym-1815401"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 962 · function

```
EFbxType FbxTypeOf(const FbxCharacter::ERollExtractionMode &)
```

AST · строки 962–962

```
962 Возвращает eFbxEnum
```

<a id="sym-1815402"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 963 · function

```
EFbxType FbxTypeOf(const FbxCharacter::EHipsTranslationMode &)
```

AST · строки 963–963

```
963 Возвращает eFbxEnum
```

<a id="sym-1815403"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 964 · function

```
EFbxType FbxTypeOf(const FbxCharacter::EFootContactType &)
```

AST · строки 964–964

```
964 Возвращает eFbxEnum
```

<a id="sym-1815404"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 965 · function

```
EFbxType FbxTypeOf(const FbxCharacter::EHandContactType &)
```

AST · строки 965–965

```
965 Возвращает eFbxEnum
```

<a id="sym-1815405"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 966 · function

```
EFbxType FbxTypeOf(const FbxCharacter::EFingerContactMode &)
```

AST · строки 966–966

```
966 Возвращает eFbxEnum
```

<a id="sym-1815406"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacter.h, строка 967 · function

```
EFbxType FbxTypeOf(const FbxCharacter::EContactBehaviour &)
```

AST · строки 967–967

```
967 Возвращает eFbxEnum
```

<a id="sym-1815407"></a>

## FbxCharacterPose::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 50 · prototype

```
FbxCharacterPose::FBXSDK_OBJECT_DECLARE(FbxCharacterPose,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815408"></a>

## FbxCharacterPose::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 54 · prototype

```
void FbxCharacterPose::Reset()
```

Комментарий исходника

```
! Reset to an empty character pose.
```

<a id="sym-1815409"></a>

## FbxCharacterPose::GetRootNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 59 · prototype

```
FbxNode * FbxCharacterPose::GetRootNode() const
```

Комментарий исходника

```
Get the root node.
\return     Pointer to the root node.
```

<a id="sym-1815410"></a>

## FbxCharacterPose::GetCharacter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 64 · prototype

```
FbxCharacter * FbxCharacterPose::GetCharacter() const
```

Комментарий исходника

```
Get the character.
\return     Pointer to the character.
```

<a id="sym-1815411"></a>

## FbxCharacterPose::GetOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 71 · prototype

```
bool FbxCharacterPose::GetOffset(FbxCharacter::ENodeId pCharacterNodeId,FbxAMatrix & pOffset) const
```

Комментарий исходника

```
Get offset matrix for a given character node.
\param pCharacterNodeId     Character Node ID.
\param pOffset              Receives offset matrix.
\return                     \c true if successful, \c false otherwise.
```

<a id="sym-1815412"></a>

## FbxCharacterPose::GetLocalPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 80 · prototype

```
bool FbxCharacterPose::GetLocalPosition(FbxCharacter::ENodeId pCharacterNodeId,FbxVector4 & pLocalT,FbxVector4 & pLocalR,FbxVector4 & pLocalS) const
```

Комментарий исходника

```
Get local position for a given character node.
\param pCharacterNodeId     Character Node ID.
\param pLocalT              Receives local translation vector.
\param pLocalR              Receives local rotation vector.
\param pLocalS              Receives local scaling vector.
\return                     \c true if successful, \c false otherwise.
```

<a id="sym-1815413"></a>

## FbxCharacterPose::GetGlobalPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 87 · prototype

```
bool FbxCharacterPose::GetGlobalPosition(FbxCharacter::ENodeId pCharacterNodeId,FbxAMatrix & pGlobalPosition) const
```

Комментарий исходника

```
Get global position for a given character node.
\param pCharacterNodeId     Character Node ID.
\param pGlobalPosition      Receives global position.
\return                     \c true if successful, \c false otherwise.
```

<a id="sym-1815414"></a>

## FbxCharacterPose::GetPoseScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 91 · prototype

```
FbxScene * FbxCharacterPose::GetPoseScene() const
```

Комментарий исходника

```
Retrieve the pose scene used by this character pose
\return The pose's scene (this is a different scene than the scene the character pose is in).
```

<a id="sym-1815415"></a>

## FbxCharacterPose::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 97 · prototype

```
FbxObject & FbxCharacterPose::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815416"></a>

## FbxCharacterPose::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 98 · prototype

```
FbxObject * FbxCharacterPose::Clone(FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815417"></a>

## FbxCharacterPose::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 99 · prototype

```
void FbxCharacterPose::Clone(FbxScene * pPoseScene,FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815418"></a>

## FbxCharacterPose::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 102 · prototype

```
void FbxCharacterPose::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815419"></a>

## FbxCharacterPose::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcharacterpose.h, строка 103 · prototype

```
void FbxCharacterPose::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815420"></a>

## FbxConstraint::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 29 · prototype

```
FbxConstraint::FBXSDK_OBJECT_DECLARE(FbxConstraint,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815421"></a>

## FbxConstraint::GetConstraintType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 76 · function

```
EType FbxConstraint::GetConstraintType() const
```

AST · строки 76–76

```
76 Возвращает eUnknown
```

<a id="sym-1815422"></a>

## FbxConstraint::GetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 81 · function

```
FbxObject * FbxConstraint::GetConstrainedObject() const
```

AST · строки 81–81

```
81 Возвращает NULL
```

<a id="sym-1815423"></a>

## FbxConstraint::GetConstraintSourceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 86 · function

```
int FbxConstraint::GetConstraintSourceCount() const
```

AST · строки 86–86

```
86 Возвращает 0
```

<a id="sym-1815424"></a>

## FbxConstraint::GetConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 92 · function

```
FbxObject * FbxConstraint::GetConstraintSource(int) const
```

AST · строки 92–92

```
92 Возвращает NULL
```

<a id="sym-1815425"></a>

## FbxConstraint::GetSourceWeight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 98 · prototype

```
double FbxConstraint::GetSourceWeight(const FbxObject * pObject) const
```

Комментарий исходника

```
Get the weight associated with a constraint source.
\param pObject The given constraint source.
\return The weight of the constraint source.
```

<a id="sym-1815426"></a>

## FbxConstraint::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 105 · prototype

```
void FbxConstraint::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815427"></a>

## FbxConstraint::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 106 · prototype

```
void FbxConstraint::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815428"></a>

## GetWeightPropertyName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 116 · prototype

```
const FbxString GetWeightPropertyName(const FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815429"></a>

## CreateWeightPropertyForSourceObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraint.h, строка 117 · prototype

```
void CreateWeightPropertyForSourceObject(FbxObject * pConstraint,const FbxObject * pSourceObject,double pWeightValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815430"></a>

## FbxConstraintAim::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 28 · prototype

```
FbxConstraintAim::FBXSDK_OBJECT_DECLARE(FbxConstraintAim,FbxConstraint)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815431"></a>

## FbxConstraintAim::AddConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 110 · prototype

```
void FbxConstraintAim::AddConstraintSource(FbxObject * pObject,double pWeight=100)
```

Комментарий исходника

```
Add a source to the constraint.
\param pObject New source object.
\param pWeight Weight of the source object.
```

<a id="sym-1815432"></a>

## FbxConstraintAim::GetConstraintSourceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 115 · prototype

```
int FbxConstraintAim::GetConstraintSourceCount() const
```

Комментарий исходника

```
Retrieve the constraint source count.
\return Current constraint source count.
```

<a id="sym-1815433"></a>

## FbxConstraintAim::GetConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 121 · prototype

```
FbxObject * FbxConstraintAim::GetConstraintSource(int pIndex) const
```

Комментарий исходника

```
Retrieve a constraint source object.
\param pIndex The specified index.
\return Current source at the specified index.
```

<a id="sym-1815434"></a>

## FbxConstraintAim::SetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 126 · prototype

```
void FbxConstraintAim::SetConstrainedObject(FbxObject * pObject)
```

Комментарий исходника

```
Set the constrained object.
\param pObject The constrained object.
```

<a id="sym-1815435"></a>

## FbxConstraintAim::GetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 131 · prototype

```
FbxObject * FbxConstraintAim::GetConstrainedObject() const
```

Комментарий исходника

```
Retrieve the constrained object.
\return Current constrained object.
```

<a id="sym-1815436"></a>

## FbxConstraintAim::SetWorldUpObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 136 · prototype

```
void FbxConstraintAim::SetWorldUpObject(FbxObject * pObject)
```

Комментарий исходника

```
Set the world up object.
\param pObject The new world up object.
```

<a id="sym-1815437"></a>

## FbxConstraintAim::GetWorldUpObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 141 · prototype

```
FbxObject * FbxConstraintAim::GetWorldUpObject() const
```

Комментарий исходника

```
Retrieve the world up object.
\return The current world up object.
```

<a id="sym-1815438"></a>

## FbxConstraintAim::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 148 · prototype

```
void FbxConstraintAim::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815439"></a>

## FbxConstraintAim::GetConstraintType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 150 · prototype

```
EType FbxConstraintAim::GetConstraintType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815440"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintaim.h, строка 154 · function

```
EFbxType FbxTypeOf(const FbxConstraintAim::EWorldUp &)
```

AST · строки 154–154

```
154 Возвращает eFbxEnum
```

<a id="sym-1815441"></a>

## FbxConstraintCustom::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintcustom.h, строка 27 · prototype

```
FbxConstraintCustom::FBXSDK_OBJECT_DECLARE(FbxConstraintCustom,FbxConstraint)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815442"></a>

## FbxConstraintCustom::GetConstraintType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintcustom.h, строка 34 · prototype

```
EType FbxConstraintCustom::GetConstraintType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815443"></a>

## FbxConstraintParent::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 29 · prototype

```
FbxConstraintParent::FBXSDK_OBJECT_DECLARE(FbxConstraintParent,FbxConstraint)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815444"></a>

## FbxConstraintParent::SetTranslationOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 105 · prototype

```
void FbxConstraintParent::SetTranslationOffset(FbxObject * pObject,FbxVector4 pTranslation)
```

Комментарий исходника

```
Set the translation offset of the specified constraint source.
\param pObject The specified constraint source.
\param pTranslation The new offset vector.
```

<a id="sym-1815445"></a>

## FbxConstraintParent::GetTranslationOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 111 · prototype

```
FbxVector4 FbxConstraintParent::GetTranslationOffset(const FbxObject * pObject) const
```

Комментарий исходника

```
Retrieve the translation offset of the specified constraint source.
\param pObject The specified constraint source.
\return The current translation offset.
```

<a id="sym-1815446"></a>

## FbxConstraintParent::GetTranslationOffsetProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 117 · prototype

```
FbxProperty FbxConstraintParent::GetTranslationOffsetProperty(const FbxObject * pObject) const
```

Комментарий исходника

```
Retrieve the translation offset FbxProperty of the specified constraint source.
\param pObject The specified constraint source
\return The current translation offset property.
```

<a id="sym-1815447"></a>

## FbxConstraintParent::SetRotationOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 123 · prototype

```
void FbxConstraintParent::SetRotationOffset(const FbxObject * pObject,FbxVector4 pRotation)
```

Комментарий исходника

```
Set the rotation offset of the specified constraint source.
\param pObject The specified constraint source.
\param pRotation The new offset vector.
```

<a id="sym-1815448"></a>

## FbxConstraintParent::GetRotationOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 129 · prototype

```
FbxVector4 FbxConstraintParent::GetRotationOffset(const FbxObject * pObject) const
```

Комментарий исходника

```
Retrieve the rotation offset of the specified constraint source.
\param pObject The specified constraint source.
\return The current rotation offset.
```

<a id="sym-1815449"></a>

## FbxConstraintParent::GetRotationOffsetProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 135 · prototype

```
FbxProperty FbxConstraintParent::GetRotationOffsetProperty(const FbxObject * pObject) const
```

Комментарий исходника

```
Retrieve the rotation offset FbxProperty of the specified constraint source.
\param pObject The specified constraint source
\return The current rotation offset property.
```

<a id="sym-1815450"></a>

## FbxConstraintParent::AddConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 141 · prototype

```
void FbxConstraintParent::AddConstraintSource(FbxObject * pObject,double pWeight=100)
```

Комментарий исходника

```
Add a constraint source to the constraint.
\param pObject New constraint source.
\param pWeight Weight of the constraint source.
```

<a id="sym-1815451"></a>

## FbxConstraintParent::GetConstraintSourceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 146 · prototype

```
int FbxConstraintParent::GetConstraintSourceCount() const
```

Комментарий исходника

```
Retrieve the constraint source count.
\return Current constraint source count.
```

<a id="sym-1815452"></a>

## FbxConstraintParent::GetConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 152 · prototype

```
FbxObject * FbxConstraintParent::GetConstraintSource(int pIndex) const
```

Комментарий исходника

```
Retrieve a constraint source object.
\param pIndex Index of the constraint source.
\return The constraint source at the specified index.
```

<a id="sym-1815453"></a>

## FbxConstraintParent::SetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 157 · prototype

```
void FbxConstraintParent::SetConstrainedObject(FbxObject * pObject)
```

Комментарий исходника

```
Set the constrained object.
\param pObject The constrained object.
```

<a id="sym-1815454"></a>

## FbxConstraintParent::GetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 162 · prototype

```
FbxObject * FbxConstraintParent::GetConstrainedObject() const
```

Комментарий исходника

```
Retrieve the constrained object.
\return Current constrained object.
```

<a id="sym-1815455"></a>

## FbxConstraintParent::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 169 · prototype

```
void FbxConstraintParent::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815456"></a>

## FbxConstraintParent::GetConstraintType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintparent.h, строка 170 · prototype

```
EType FbxConstraintParent::GetConstraintType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815457"></a>

## FbxConstraintPosition::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintposition.h, строка 28 · prototype

```
FbxConstraintPosition::FBXSDK_OBJECT_DECLARE(FbxConstraintPosition,FbxConstraint)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815458"></a>

## FbxConstraintPosition::AddConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintposition.h, строка 73 · prototype

```
void FbxConstraintPosition::AddConstraintSource(FbxObject * pObject,double pWeight=100)
```

Комментарий исходника

```
Add a source to the constraint.
\param pObject New source object.
\param pWeight Weight of the source object.
```

<a id="sym-1815459"></a>

## FbxConstraintPosition::RemoveConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintposition.h, строка 78 · prototype

```
bool FbxConstraintPosition::RemoveConstraintSource(FbxObject * pObject)
```

Комментарий исходника

```
Remove a source from the constraint.
\param pObject Source object to remove.
```

<a id="sym-1815460"></a>

## FbxConstraintPosition::GetConstraintSourceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintposition.h, строка 83 · prototype

```
int FbxConstraintPosition::GetConstraintSourceCount() const
```

Комментарий исходника

```
Retrieve the constraint source count.
\return Current constraint source count.
```

<a id="sym-1815461"></a>

## FbxConstraintPosition::GetConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintposition.h, строка 89 · prototype

```
FbxObject * FbxConstraintPosition::GetConstraintSource(int pIndex) const
```

Комментарий исходника

```
Retrieve a constraint source object.
\param pIndex Index of the source
\return Current source at the specified index.
```

<a id="sym-1815462"></a>

## FbxConstraintPosition::SetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintposition.h, строка 94 · prototype

```
void FbxConstraintPosition::SetConstrainedObject(FbxObject * pObject)
```

Комментарий исходника

```
Set the constrained object.
\param pObject The constrained object.
```

<a id="sym-1815463"></a>

## FbxConstraintPosition::GetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintposition.h, строка 99 · prototype

```
FbxObject * FbxConstraintPosition::GetConstrainedObject() const
```

Комментарий исходника

```
Retrieve the constrained object.
\return Current constrained object.
```

<a id="sym-1815464"></a>

## FbxConstraintPosition::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintposition.h, строка 106 · prototype

```
void FbxConstraintPosition::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815465"></a>

## FbxConstraintPosition::GetConstraintType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintposition.h, строка 107 · prototype

```
EType FbxConstraintPosition::GetConstraintType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815466"></a>

## FbxConstraintRotation::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintrotation.h, строка 28 · prototype

```
FbxConstraintRotation::FBXSDK_OBJECT_DECLARE(FbxConstraintRotation,FbxConstraint)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815467"></a>

## FbxConstraintRotation::AddConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintrotation.h, строка 67 · prototype

```
void FbxConstraintRotation::AddConstraintSource(FbxObject * pObject,double pWeight=100)
```

Комментарий исходника

```
Add a source to the constraint.
\param pObject New source object.
\param pWeight Weight of the source object.
```

<a id="sym-1815468"></a>

## FbxConstraintRotation::GetConstraintSourceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintrotation.h, строка 72 · prototype

```
int FbxConstraintRotation::GetConstraintSourceCount() const
```

Комментарий исходника

```
Retrieve the constraint source count.
\return Current constraint source count.
```

<a id="sym-1815469"></a>

## FbxConstraintRotation::GetConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintrotation.h, строка 78 · prototype

```
FbxObject * FbxConstraintRotation::GetConstraintSource(int pIndex) const
```

Комментарий исходника

```
Retrieve a constraint source object.
\param pIndex Index of the source object
\return Current source at the specified index.
```

<a id="sym-1815470"></a>

## FbxConstraintRotation::SetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintrotation.h, строка 83 · prototype

```
void FbxConstraintRotation::SetConstrainedObject(FbxObject * pObject)
```

Комментарий исходника

```
Set the constrained object.
\param pObject The constrained object.
```

<a id="sym-1815471"></a>

## FbxConstraintRotation::GetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintrotation.h, строка 88 · prototype

```
FbxObject * FbxConstraintRotation::GetConstrainedObject() const
```

Комментарий исходника

```
Retrieve the constrained object.
\return Current constrained object.
```

<a id="sym-1815472"></a>

## FbxConstraintRotation::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintrotation.h, строка 95 · prototype

```
void FbxConstraintRotation::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815473"></a>

## FbxConstraintRotation::GetConstraintType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintrotation.h, строка 96 · prototype

```
EType FbxConstraintRotation::GetConstraintType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815474"></a>

## FbxConstraintScale::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintscale.h, строка 28 · prototype

```
FbxConstraintScale::FBXSDK_OBJECT_DECLARE(FbxConstraintScale,FbxConstraint)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815475"></a>

## FbxConstraintScale::AddConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintscale.h, строка 68 · prototype

```
void FbxConstraintScale::AddConstraintSource(FbxObject * pObject,double pWeight=100)
```

Комментарий исходника

```
Add a source to the constraint.
\param pObject New source object.
\param pWeight Weight of the source object.
```

<a id="sym-1815476"></a>

## FbxConstraintScale::GetConstraintSourceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintscale.h, строка 73 · prototype

```
int FbxConstraintScale::GetConstraintSourceCount() const
```

Комментарий исходника

```
Retrieve the constraint source count.
\return Current constraint source count.
```

<a id="sym-1815477"></a>

## FbxConstraintScale::GetConstraintSource

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintscale.h, строка 79 · prototype

```
FbxObject * FbxConstraintScale::GetConstraintSource(int pIndex) const
```

Комментарий исходника

```
Retrieve a constraint source object.
\param pIndex Index of the source
\return Current source at the specified index.
```

<a id="sym-1815478"></a>

## FbxConstraintScale::SetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintscale.h, строка 84 · prototype

```
void FbxConstraintScale::SetConstrainedObject(FbxObject * pObject)
```

Комментарий исходника

```
Set the constrained object.
\param pObject The constrained object.
```

<a id="sym-1815479"></a>

## FbxConstraintScale::GetConstrainedObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintscale.h, строка 89 · prototype

```
FbxObject * FbxConstraintScale::GetConstrainedObject() const
```

Комментарий исходника

```
Retrieve the constrained object.
\return Current constrained object.
```

<a id="sym-1815480"></a>

## FbxConstraintScale::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintscale.h, строка 96 · prototype

```
void FbxConstraintScale::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815481"></a>

## FbxConstraintScale::GetConstraintType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintscale.h, строка 97 · prototype

```
EType FbxConstraintScale::GetConstraintType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815482"></a>

## FbxConstraintSingleChainIK::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 27 · prototype

```
FbxConstraintSingleChainIK::FBXSDK_OBJECT_DECLARE(FbxConstraintSingleChainIK,FbxConstraint)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815483"></a>

## FbxConstraintSingleChainIK::GetPoleVectorObjectWeight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 103 · prototype

```
double FbxConstraintSingleChainIK::GetPoleVectorObjectWeight(const FbxObject * pObject) const
```

Комментарий исходника

```
Get the weight of a source.
\param pObject     Source object that we want the weight.
```

<a id="sym-1815484"></a>

## FbxConstraintSingleChainIK::AddPoleVectorObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 110 · prototype

```
void FbxConstraintSingleChainIK::AddPoleVectorObject(FbxObject * pObject,double pWeight=100)
```

Комментарий исходника

```
Add a source to the constraint.
\param pObject     New source object.
\param pWeight     Weight value of the source object expressed as a percentage.
\remarks           pWeight value is 100 percent by default.
```

<a id="sym-1815485"></a>

## FbxConstraintSingleChainIK::GetConstraintPoleVectorCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 115 · prototype

```
int FbxConstraintSingleChainIK::GetConstraintPoleVectorCount() const
```

Комментарий исходника

```
Retrieve the constraint source count.
\return     Current constraint source count.
```

<a id="sym-1815486"></a>

## FbxConstraintSingleChainIK::GetPoleVectorObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 121 · prototype

```
FbxObject * FbxConstraintSingleChainIK::GetPoleVectorObject(int pIndex) const
```

Комментарий исходника

```
Retrieve a constraint source object.
\param pIndex     Index of constraint source object.
\return           Current source at the specified index.
```

<a id="sym-1815487"></a>

## FbxConstraintSingleChainIK::SetFirstJointObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 126 · prototype

```
void FbxConstraintSingleChainIK::SetFirstJointObject(FbxObject * pObject)
```

Комментарий исходника

```
Set the first joint object.
\param pObject     The first joint object.
```

<a id="sym-1815488"></a>

## FbxConstraintSingleChainIK::GetFirstJointObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 131 · prototype

```
FbxObject * FbxConstraintSingleChainIK::GetFirstJointObject() const
```

Комментарий исходника

```
Retrieve the first joint object.
\return Current first joint object.
```

<a id="sym-1815489"></a>

## FbxConstraintSingleChainIK::SetEndJointObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 136 · prototype

```
void FbxConstraintSingleChainIK::SetEndJointObject(FbxObject * pObject)
```

Комментарий исходника

```
Set the end joint object.
\param pObject     The end joint object.
```

<a id="sym-1815490"></a>

## FbxConstraintSingleChainIK::GetEndJointObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 141 · prototype

```
FbxObject * FbxConstraintSingleChainIK::GetEndJointObject() const
```

Комментарий исходника

```
Retrieve the end joint object.
\return     Current end joint object.
```

<a id="sym-1815491"></a>

## FbxConstraintSingleChainIK::SetEffectorObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 146 · prototype

```
void FbxConstraintSingleChainIK::SetEffectorObject(FbxObject * pObject)
```

Комментарий исходника

```
Set the effector object.
\param pObject     The effector object.
```

<a id="sym-1815492"></a>

## FbxConstraintSingleChainIK::GetEffectorObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 151 · prototype

```
FbxObject * FbxConstraintSingleChainIK::GetEffectorObject() const
```

Комментарий исходника

```
Retrieve the effector object.
\return     Current effector object.
```

<a id="sym-1815493"></a>

## FbxConstraintSingleChainIK::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 158 · prototype

```
void FbxConstraintSingleChainIK::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815494"></a>

## FbxConstraintSingleChainIK::GetConstraintType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 159 · prototype

```
EType FbxConstraintSingleChainIK::GetConstraintType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815495"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 163 · function

```
EFbxType FbxTypeOf(const FbxConstraintSingleChainIK::EPoleVectorMode &)
```

AST · строки 163–163

```
163 Возвращает eFbxEnum
```

<a id="sym-1815496"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 164 · function

```
EFbxType FbxTypeOf(const FbxConstraintSingleChainIK::ESolverMode &)
```

AST · строки 164–164

```
164 Возвращает eFbxEnum
```

<a id="sym-1815497"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintsinglechainik.h, строка 165 · function

```
EFbxType FbxTypeOf(const FbxConstraintSingleChainIK::EEvaluationMode &)
```

AST · строки 165–165

```
165 Возвращает eFbxEnum
```

<a id="sym-1815498"></a>

## FbxConstraintUtils::IsNodeSingleChainIKEffector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxconstraintutils.h, строка 32 · prototype

```
bool FbxConstraintUtils::IsNodeSingleChainIKEffector(FbxNode * pNode)
```

Комментарий исходника

```
Test if the given node is Single Chain IK Effector.
\param pNode         The given node
\return             \c true if it is, \c false otherwise.
```

<a id="sym-1815499"></a>

## FbxControlSetLink::FbxControlSetLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 33 · prototype

```
FbxControlSetLink::FbxControlSetLink()
```

Комментарий исходника

```
! Default constructor.
```

<a id="sym-1815500"></a>

## FbxControlSetLink::FbxControlSetLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 38 · prototype

```
FbxControlSetLink::FbxControlSetLink(const FbxControlSetLink & pControlSetLink)
```

Комментарий исходника

```
Copy constructor.
\param pControlSetLink Given object.
```

<a id="sym-1815501"></a>

## FbxControlSetLink::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 43 · prototype

```
FbxControlSetLink & FbxControlSetLink::operator =(const FbxControlSetLink & pControlSetLink)
```

Комментарий исходника

```
Assignment operator.
\param pControlSetLink Another FbxControlSetLink object assigned to this one.
```

<a id="sym-1815502"></a>

## FbxControlSetLink::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 49 · prototype

```
void FbxControlSetLink::Reset()
```

Комментарий исходника

```
Reset to default values.

Member mNode is set to \c NULL and member mTemplateName is cleared.
```

<a id="sym-1815503"></a>

## FbxEffector::FbxEffector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 136 · prototype

```
FbxEffector::FbxEffector()
```

Комментарий исходника

```
! Default constructor with uninitialized character node.
```

<a id="sym-1815504"></a>

## FbxEffector::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 141 · prototype

```
FbxEffector & FbxEffector::operator =(const FbxEffector & pEffector)
```

Комментарий исходника

```
Assignment operator.
\param pEffector Another FbxEffector assigned to this one.
```

<a id="sym-1815505"></a>

## FbxEffector::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 147 · prototype

```
void FbxEffector::Reset()
```

Комментарий исходника

```
Reset to default values.
    - mNode is set to NULL.
    - mShow is set to true.
```

<a id="sym-1815506"></a>

## FbxControlSet::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 191 · prototype

```
void FbxControlSet::Reset()
```

Комментарий исходника

```
Reset to default values.
Reset all effector and control set links.
```

<a id="sym-1815507"></a>

## FbxControlSet::SetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 208 · prototype

```
void FbxControlSet::SetType(EType pType)
```

Комментарий исходника

```
Set type as given.
\param pType The given type.
```

<a id="sym-1815508"></a>

## FbxControlSet::GetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 213 · prototype

```
EType FbxControlSet::GetType() const
```

Комментарий исходника

```
Get type.
\return The gotten type.
```

<a id="sym-1815509"></a>

## FbxControlSet::SetUseAxis

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 218 · prototype

```
void FbxControlSet::SetUseAxis(bool pUseAxis)
```

Комментарий исходника

```
Set use axis flag as given.
\param pUseAxis The given use axis flag.
```

<a id="sym-1815510"></a>

## FbxControlSet::GetUseAxis

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 223 · prototype

```
bool FbxControlSet::GetUseAxis() const
```

Комментарий исходника

```
Get use axis flag.
\return The gotten use axis flag.
```

<a id="sym-1815511"></a>

## FbxControlSet::SetLockTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 228 · prototype

```
void FbxControlSet::SetLockTransform(bool pLockTransform)
```

Комментарий исходника

```
Set lock transform flag as given.
\param pLockTransform The given lock transform flag.
```

<a id="sym-1815512"></a>

## FbxControlSet::GetLockTransform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 233 · prototype

```
bool FbxControlSet::GetLockTransform() const
```

Комментарий исходника

```
Get lock transform flag.
\return The gotten lock transform flag.
```

<a id="sym-1815513"></a>

## FbxControlSet::SetLock3DPick

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 238 · prototype

```
void FbxControlSet::SetLock3DPick(bool pLock3DPick)
```

Комментарий исходника

```
Set lock 3D pick flag as given.
\param pLock3DPick The given lock 3D pick flag.
```

<a id="sym-1815514"></a>

## FbxControlSet::GetLock3DPick

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 243 · prototype

```
bool FbxControlSet::GetLock3DPick() const
```

Комментарий исходника

```
Get lock 3D pick flag.
\return The gotten lock 3D pick flag.
```

<a id="sym-1815515"></a>

## FbxControlSet::SetControlSetLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 254 · prototype

```
bool FbxControlSet::SetControlSetLink(FbxCharacter::ENodeId pCharacterNodeId,const FbxControlSetLink & pControlSetLink)
```

Комментарий исходника

```
Set a control set link for a character node ID.
\param pCharacterNodeId     Character node ID.
\param pControlSetLink      Control set link to be associated with the Character node ID.
\return                     \c true if successful, \c false otherwise.
\remarks                    You should avoid setting a control set link for
                            eCharacterLeftFloor, eCharacterRightFloor, eCharacterLeftHandFloor, eCharacterRightHandFloor,
                            eCharacterProps0, eCharacterProps1, eCharacterProps2, eCharacterProps3 or eCharacterProps4.
                            None of these nodes are part of a control set.
```

<a id="sym-1815516"></a>

## FbxControlSet::GetControlSetLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 265 · prototype

```
bool FbxControlSet::GetControlSetLink(FbxCharacter::ENodeId pCharacterNodeId,FbxControlSetLink * pControlSetLink=NULL) const
```

Комментарий исходника

```
Get the control set link associated with a character node ID.
\param pCharacterNodeId     Requested character node ID.
\param pControlSetLink      Optional pointer that returns the control set link if the function succeeds.
\return                     \c true if successful, \c false otherwise.
\remarks                    You should avoid getting a control set link for
                            eCharacterLeftFloor, eCharacterRightFloor, eCharacterLeftHandFloor, eCharacterRightHandFloor,
                            eCharacterProps0, eCharacterProps1, eCharacterProps2, eCharacterProps3 or eCharacterProps4.
                            None of these nodes are part of a control set.
```

<a id="sym-1815517"></a>

## FbxControlSet::SetEffector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 272 · prototype

```
bool FbxControlSet::SetEffector(FbxEffector::ENodeId pEffectorNodeId,FbxEffector pEffector)
```

Комментарий исходника

```
Set an effector node for an effector node ID.
\param pEffectorNodeId     Effector node ID.
\param pEffector           Effector to be associated with the effector node ID.
\return                    \c true if successful, \c false otherwise.
```

<a id="sym-1815518"></a>

## FbxControlSet::GetEffector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 279 · prototype

```
bool FbxControlSet::GetEffector(FbxEffector::ENodeId pEffectorNodeId,FbxEffector * pEffector=NULL)
```

Комментарий исходника

```
Get the effector associated with an effector node ID.
\param pEffectorNodeId     ID of requested effector node.
\param pEffector           Optional pointer that returns the effector if the function succeeds.
\return                    \c true if successful, \c false otherwise.
```

<a id="sym-1815519"></a>

## FbxControlSet::SetEffectorAux

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 287 · prototype

```
bool FbxControlSet::SetEffectorAux(FbxEffector::ENodeId pEffectorNodeId,FbxNode * pNode,FbxEffector::ESetId pEffectorSetId=FbxEffector::eAux1Set)
```

Комментарий исходника

```
Set an auxiliary effector node for an effector node ID.
\param pEffectorNodeId     Effector node ID.
\param pNode               Auxiliary effector node to be associated with the effector node ID.
\param pEffectorSetId      Effector set ID. Set to FbxEffector::eAux1Set by default.
\return                    \c true if successful, \c false otherwise.
```

<a id="sym-1815520"></a>

## FbxControlSet::GetEffectorAux

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 295 · prototype

```
bool FbxControlSet::GetEffectorAux(FbxEffector::ENodeId pEffectorNodeId,FbxNode ** pNode=NULL,FbxEffector::ESetId pEffectorSetId=FbxEffector::eAux1Set) const
```

Комментарий исходника

```
Get the auxiliary effector associated with an effector node ID.
\param pEffectorNodeId     ID of requested auxiliary effector node.
\param pNode               Optional pointer that returns the auxiliary effector node if the function succeeds.
\param pEffectorSetId      Effector set ID. Set to FbxEffector::eAux1Set by default.
\return                    \c true if successful, \c false otherwise.
```

<a id="sym-1815521"></a>

## FbxControlSet::GetEffectorNodeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 301 · prototype

```
char * FbxControlSet::GetEffectorNodeName(FbxEffector::ENodeId pEffectorNodeId)
```

Комментарий исходника

```
Get the name associated with an effector node ID.
\param pEffectorNodeId     Effector node ID.
\return                    Name associated with the effector node ID.
```

<a id="sym-1815522"></a>

## FbxControlSet::GetEffectorNodeId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 308 · prototype

```
FbxEffector::ENodeId FbxControlSet::GetEffectorNodeId(const char * pEffectorNodeName)
```

Комментарий исходника

```
Get ID associated with an effector node name.
\param pEffectorNodeName     Effector node name.
\return                      Effector node ID associated with the given effector node name, or FbxEffector::eNodeIdInvalid (-1) if
                             no effector node with pEffectorNodeName exists.
```

<a id="sym-1815523"></a>

## FbxControlSet::FromPlug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 314 · prototype

```
void FbxControlSet::FromPlug(FbxControlSetPlug * pPlug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815524"></a>

## FbxControlSet::ToPlug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 315 · prototype

```
void FbxControlSet::ToPlug(FbxControlSetPlug * pPlug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815525"></a>

## FbxControlSet::FbxControlSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 318 · prototype

```
FbxControlSet::FbxControlSet()
```

Вхождение вызова · строки 318–318

```
318 В теле другой функции вызывается FbxControlSet(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1815526"></a>

## FbxControlSet::~FbxControlSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 319 · prototype

```
FbxControlSet::~FbxControlSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815527"></a>

## FbxControlSet::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 330 · prototype

```
FbxControlSet::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1815528"></a>

## FbxControlSetPlug::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 341 · prototype

```
FbxControlSetPlug::FBXSDK_OBJECT_DECLARE(FbxControlSetPlug,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815529"></a>

## FbxControlSetPlug::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 354 · prototype

```
void FbxControlSetPlug::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815530"></a>

## FbxControlSetPlug::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 355 · prototype

```
void FbxControlSetPlug::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815531"></a>

## FbxControlSetPlug::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 356 · prototype

```
FbxStringList FbxControlSetPlug::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815532"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxcontrolset.h, строка 366 · function

```
EFbxType FbxTypeOf(const FbxControlSet::EType &)
```

AST · строки 366–366

```
366 Возвращает eFbxEnum
```

<a id="sym-1815533"></a>

## HIK2FbxCharacterPropertyBridge::GetAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxhik2fbxcharacter.h, строка 40 · function

```
const FbxCharacterPropertyInfo & HIK2FbxCharacterPropertyBridge::GetAt(int i)
```

Возвращает результат индексирования gHIK2FbxCharacterPropertyBridge значением i. Проверка допустимости индекса внутри оператора [] зависит от типа gHIK2FbxCharacterPropertyBridge.

Границы Ctags · строки 40–40

```
40 Возвращает gHIK2FbxCharacterPropertyBridge[i]
```

<a id="sym-1815534"></a>

## HIK2FbxCharacterPropertyBridge::GetPropertyInfoFromFbxCharacterProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxhik2fbxcharacter.h, строка 42 · function

```
const FbxCharacterPropertyInfo * HIK2FbxCharacterPropertyBridge::GetPropertyInfoFromFbxCharacterProperty(const char * pCharacterPropertyName)
```

AST · строки 42–52

```
44 Цикл — for (int lCounter = 0; lCounter < static_cast<int>(gHIK2FbxCharacterPropertyBridgeSize); lCounter++)
46   Если (GetAt(lCounter).mFbxCharacterPropertyName && !strcmp(GetAt(lCounter).mFbxCharacterPropertyName, pCharacterPropertyName))
48     Возвращает &GetAt(lCounter)
51 Возвращает NULL
```

<a id="sym-1815535"></a>

## HIK2FbxCharacterPropertyBridge::GetPropertyInfoFromHIKProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/constraint/fbxhik2fbxcharacter.h, строка 54 · function

```
const FbxCharacterPropertyInfo * HIK2FbxCharacterPropertyBridge::GetPropertyInfoFromHIKProperty(const char * pHIKPropertyName)
```

AST · строки 54–64

```
56 Цикл — for (int lCounter = 0; lCounter < static_cast<int>(gHIK2FbxCharacterPropertyBridgeSize); lCounter++)
58   Если (!strcmp(GetAt(lCounter).mHIKPropertyName, pHIKPropertyName))
60     Возвращает &GetAt(lCounter)
63 Возвращает NULL
```

<a id="sym-1815536"></a>

## FbxAudio::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudio.h, строка 27 · prototype

```
FbxAudio::FBXSDK_OBJECT_DECLARE(FbxAudio,FbxMediaClip)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815537"></a>

## FbxAudio::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudio.h, строка 40 · prototype

```
FbxAudio * FbxAudio::Create(FbxScene * pContainer,const char * pName)
```

Комментарий исходника

```
Create a FbxAnimCurve.
\param pContainer Scene to which the created audio clip belongs.
\param pName Name of the audio clip.
\return Newly created audio clip
```

<a id="sym-1815538"></a>

## FbxAudio::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudio.h, строка 47 · prototype

```
void FbxAudio::Reset()
```

Комментарий исходника

```
@{
! Reset the audio to default values.
```

<a id="sym-1815539"></a>

## FbxAudio::Volume

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudio.h, строка 82 · prototype

```
FbxProperty FbxAudio::Volume()
```

Комментарий исходника

```
Access the Volume child property of the AnimFX.
\return The volume property if it exists or an invalid property.
```

<a id="sym-1815540"></a>

## FbxAudio::InitializeAnimFX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudio.h, строка 89 · prototype

```
void FbxAudio::InitializeAnimFX()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815541"></a>

## FbxAudio::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudio.h, строка 92 · prototype

```
void FbxAudio::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815542"></a>

## FbxAudio::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudio.h, строка 93 · prototype

```
void FbxAudio::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815543"></a>

## FbxAudio::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudio.h, строка 96 · prototype

```
FbxObject & FbxAudio::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815544"></a>

## FbxAudioLayer::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudiolayer.h, строка 33 · prototype

```
FbxAudioLayer::FBXSDK_OBJECT_DECLARE(FbxAudioLayer,FbxCollection)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815545"></a>

## FbxAudioLayer::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudiolayer.h, строка 81 · prototype

```
void FbxAudioLayer::Reset()
```

Комментарий исходника

```
! Reset this object properties to their default value.
```

<a id="sym-1815546"></a>

## FbxAudioLayer::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaudiolayer.h, строка 88 · prototype

```
void FbxAudioLayer::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815547"></a>

## FbxAxisSystem::FbxAxisSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 152 · prototype

```
FbxAxisSystem::FbxAxisSystem()
```

Комментарий исходника

```
@{
```

<a id="sym-1815548"></a>

## FbxAxisSystem::FbxAxisSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 159 · prototype

```
FbxAxisSystem::FbxAxisSystem(EUpVector pUpVector,EFrontVector pFrontVector,ECoordSystem pCoorSystem)
```

Комментарий исходника

```
Constructor!
\param pUpVector Specify the up vector.
\param pFrontVector Specify the front vector.
\param pCoorSystem Specify RightHanded coordinate system or LeftHanded coordinate system.
```

<a id="sym-1815549"></a>

## FbxAxisSystem::FbxAxisSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 164 · prototype

```
FbxAxisSystem::FbxAxisSystem(const FbxAxisSystem & pAxisSystem)
```

Комментарий исходника

```
Copy constructor!
\param pAxisSystem Another FbxAxisSystem object copied to this one.
```

<a id="sym-1815550"></a>

## FbxAxisSystem::FbxAxisSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 169 · prototype

```
FbxAxisSystem::FbxAxisSystem(const EPreDefinedAxisSystem pAxisSystem)
```

Комментарий исходника

```
Constructor!
\param pAxisSystem Specify which predefined axis system to copy.
```

<a id="sym-1815551"></a>

## FbxAxisSystem::ParseAxisSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 193 · prototype

```
bool FbxAxisSystem::ParseAxisSystem(const char * pAxes,FbxAxisSystem & pOutput)
```

Комментарий исходника

```
Static method.

This function takes a string representation of the axis system. It parses the string and outputs by reference. If the parse fails, the output is unmodified and the function returns false.

The representation is three letters long, case-sensitive.

The first letter is the left-right axis, x, y or z. Lower-case means the axis is positive going to the right, upper-case means it is positive going left.

The second letter is the vertical axis, x, y or z. Lower-case means the axis is positive going to up, upper-case means it is positive going down.

The third letter is the forward axis, x, y or z. Lower-case means the axis is positive going into the screen, upper-case means it is positive going from the screen, towards the viewer.

Example: Maya Y-up is "xyZ" -- x points right, y points up, z points out of the screen.
Example: Max is "xzy" -- x points right, z points up, y points into the screen.

Note: It is possible to represent the same axis system in different ways with the same letters. For example, Maya Y-up can also be
      "Xyz" if turned 180 degrees. This is accounted for in the function and therefore "Xyz" and "xyZ" will yield the same resulting FbxAxisSystem.

\param pAxes String representation of the axis system, see the main description for format.
\param pOutput Result of parsing, if parsing succeeded. Otherwise \c pOutput is unmodified.
\return \c true if the parse succeeded, \c false otherwise.
```

<a id="sym-1815552"></a>

## FbxAxisSystem::~FbxAxisSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 196 · prototype

```
FbxAxisSystem::~FbxAxisSystem()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1815553"></a>

## FbxAxisSystem::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 208 · prototype

```
bool FbxAxisSystem::operator ==(const FbxAxisSystem & pAxisSystem) const
```

Комментарий исходника

```
Equivalence operator.
\param pAxisSystem The axis system to compare against this one.
\return \c true if these two axis systems are equal, \c false otherwise.
```

<a id="sym-1815554"></a>

## FbxAxisSystem::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 214 · prototype

```
bool FbxAxisSystem::operator !=(const FbxAxisSystem & pAxisSystem) const
```

Комментарий исходника

```
Non-equivalence operator.
\param pAxisSystem The axis system to compare against this one.
\return \c true if these two axis systems are unequal, \c false otherwise.
```

<a id="sym-1815555"></a>

## FbxAxisSystem::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 220 · prototype

```
FbxAxisSystem & FbxAxisSystem::operator =(const FbxAxisSystem & pAxisSystem)
```

Комментарий исходника

```
Assignment operation.
\param pAxisSystem Axis system assigned to this one.
```

<a id="sym-1815556"></a>

## FbxAxisSystem::DeepConvertScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 259 · prototype

```
void FbxAxisSystem::DeepConvertScene(FbxScene * pScene) const
```

Комментарий исходника

```
Convert a scene to this axis system. Sets the axis system of the scene to this axis system.

This is a deep conversion: it modifies transforms, vertex positions,
animation curves and so on throughout the hierarchy. Consequently, it
is able to accurately support handedness changes.

Custom properties will not be converted.
\param pScene     The scene to convert
```

<a id="sym-1815557"></a>

## FbxAxisSystem::ConvertScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 270 · prototype

```
void FbxAxisSystem::ConvertScene(FbxScene * pScene) const
```

Комментарий исходника

```
Convert a scene to this axis system. Sets the axis system of the scene to this axis system.

This conversion effects a rotation of the root nodes. Consequently, it
cannot represent changes in handedness (e.g. from right-handed to
left-handed).

Custom properties will not be converted.
\param pScene     The scene to convert
```

<a id="sym-1815558"></a>

## FbxAxisSystem::ConvertScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 278 · prototype

```
void FbxAxisSystem::ConvertScene(FbxScene * pScene,FbxNode * pFbxRoot) const
```

Комментарий исходника

```
Convert a scene to this axis system by using the specified
            node as an Fbx_Root. This is provided for backwards compatibility
            only and ConvertScene(FbxScene* pScene) should be used instead when possible.
\param pScene       The scene to convert
\param pFbxRoot     The Fbx_Root node that will be transformed.
```

<a id="sym-1815559"></a>

## FbxAxisSystem::GetFrontVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 284 · prototype

```
EFrontVector FbxAxisSystem::GetFrontVector(int & pSign) const
```

Комментарий исходника

```
Get the EFrontVector and its sign of this axis system.
\param pSign The sign of the axis, 1 for front, -1 for back (relative to observer).
\return The EFrontVector of this axis system.
```

<a id="sym-1815560"></a>

## FbxAxisSystem::GetUpVector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 290 · prototype

```
EUpVector FbxAxisSystem::GetUpVector(int & pSign) const
```

Комментарий исходника

```
Get the EUpVector and its sign of this axis system.
\param pSign The sign of the axis, 1 for up, -1 for down (relative to observer).
\return The EUpVector of this axis system.
```

<a id="sym-1815561"></a>

## FbxAxisSystem::GetCoorSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 295 · prototype

```
ECoordSystem FbxAxisSystem::GetCoorSystem() const
```

Комментарий исходника

```
Accessor to the ECoordSystem of this object.
\return The current coordinate axis system of this object.
```

<a id="sym-1815562"></a>

## FbxAxisSystem::GetMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 300 · prototype

```
void FbxAxisSystem::GetMatrix(FbxAMatrix & pMatrix)
```

Комментарий исходника

```
Represents the axis system as a 4x4 matrix
\return The equivalent matrix of this axis system
```

<a id="sym-1815563"></a>

## FbxAxisSystem::ConvertChildren

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 309 · prototype

```
void FbxAxisSystem::ConvertChildren(FbxNode * pRoot,const FbxAxisSystem & pSrcSystem) const
```

Комментарий исходника

```
Converts the children of the given node to this axis system.
            Unlike the ConvertScene() method, this method does not set the axis system 
            of the scene that the pRoot node belongs, nor does it adjust FbxPose
            as they are not stored under the scene, and not under a particular node.
\param pRoot The node whose children are converted.
\param pSrcSystem The source axis system.
```

<a id="sym-1815564"></a>

## FbxAxisSystem::AxisDef::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 320 · function

```
bool FbxAxisSystem::AxisDef::operator ==(const AxisDef & pAxis) const
```

AST · строки 320–320

```
320 Возвращает (mAxis == pAxis.mAxis) && (mSign == pAxis.mSign)
```

<a id="sym-1815565"></a>

## FbxAxisSystem::ConvertTProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 331 · prototype

```
void FbxAxisSystem::ConvertTProperty(FbxArray<FbxNode * > & pNodes,const FbxAxisSystem & pFrom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815566"></a>

## FbxAxisSystem::ConvertCurveNodes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 332 · prototype

```
void FbxAxisSystem::ConvertCurveNodes(FbxArray<FbxAnimCurveNode * > & pCurveNodes,const FbxAxisSystem & pFrom) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815567"></a>

## FbxAxisSystem::AdjustPreRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 333 · prototype

```
void FbxAxisSystem::AdjustPreRotation(FbxNode * pNode,const FbxMatrix & pConversionRM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815568"></a>

## FbxAxisSystem::AdjustPivots

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 334 · prototype

```
void FbxAxisSystem::AdjustPivots(FbxNode * pNode,const FbxMatrix & pConversionRM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815569"></a>

## FbxAxisSystem::GetConversionMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 335 · prototype

```
void FbxAxisSystem::GetConversionMatrix(const FbxAxisSystem & pFrom,FbxMatrix & pConversionRM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815570"></a>

## FbxAxisSystem::AdjustLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 336 · prototype

```
void FbxAxisSystem::AdjustLimits(FbxNode * pNode,const FbxMatrix & pConversionRM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815571"></a>

## FbxAxisSystem::AdjustPoses

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 337 · prototype

```
void FbxAxisSystem::AdjustPoses(FbxScene * pScene,const FbxMatrix & pConversionRM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815572"></a>

## FbxAxisSystem::AdjustCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 338 · prototype

```
void FbxAxisSystem::AdjustCamera(FbxNode * pNode,const FbxMatrix & pConversionRM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815573"></a>

## FbxAxisSystem::AdjustCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 339 · prototype

```
void FbxAxisSystem::AdjustCluster(FbxNode * pNode,const FbxMatrix & pConversionRM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815574"></a>

## FbxAxisSystem::ConvertChildren

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxaxissystem.h, строка 340 · prototype

```
void FbxAxisSystem::ConvertChildren(FbxNode * pRoot,const FbxAxisSystem & pSrcSystem,bool pSubChildrenOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815575"></a>

## FbxCollection::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 30 · prototype

```
FbxCollection::FBXSDK_OBJECT_DECLARE(FbxCollection,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815576"></a>

## FbxCollection::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 38 · prototype

```
void FbxCollection::Clear()
```

Комментарий исходника

```
@{
! Deletes all objects in the container.
```

<a id="sym-1815577"></a>

## FbxCollection::AddMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 43 · function

```
bool FbxCollection::AddMember(FbxObject * pMember)
```

Возвращает результат ConnectSrcObject с аргументами pMember. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает ConnectSrcObject(pMember)
```

<a id="sym-1815578"></a>

## FbxCollection::RemoveMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 48 · function

```
bool FbxCollection::RemoveMember(FbxObject * pMember)
```

Возвращает результат DisconnectSrcObject с аргументами pMember. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает DisconnectSrcObject(pMember)
```

<a id="sym-1815579"></a>

## FbxCollection::GetMemberCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 53 · function

```
int FbxCollection::GetMemberCount() const
```

Возвращает результат GetSrcObjectCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает GetSrcObjectCount()
```

<a id="sym-1815580"></a>

## FbxCollection::GetMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 59 · function

```
FbxObject * FbxCollection::GetMember(int pIndex=0) const
```

Возвращает результат GetSrcObject с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает GetSrcObject(pIndex)
```

<a id="sym-1815581"></a>

## FbxCollection::IsMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 65 · prototype

```
bool FbxCollection::IsMember(const FbxObject * pMember) const
```

Комментарий исходника

```
Judges whether an object is a part of the collection.
\param pMember The member to be judged.
\return \c True if it is a member of the collection, returns \c false if it is not a member.
```

<a id="sym-1815582"></a>

## FbxCollection::GetMemberCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 74 · function

```
int FbxCollection::GetMemberCount() const
```

AST · строки 74–74

```
74 Возвращает GetSrcObjectCount<T>()
```

<a id="sym-1815583"></a>

## FbxCollection::GetMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 79 · function

```
T * FbxCollection::GetMember(int pIndex=0) const
```

AST · строки 79–79

```
79 Возвращает GetSrcObject<T>(pIndex)
```

<a id="sym-1815584"></a>

## FbxCollection::FindMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 83 · function

```
T * FbxCollection::FindMember(const char * pName) const
```

AST · строки 83–83

```
83 Возвращает FindSrcObject<T>(pName)
```

<a id="sym-1815585"></a>

## FbxCollection::GetMemberCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 94 · function

```
int FbxCollection::GetMemberCount(const FbxCriteria & pCriteria) const
```

Возвращает результат GetSrcObjectCount с аргументами pCriteria. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает GetSrcObjectCount(pCriteria)
```

<a id="sym-1815586"></a>

## FbxCollection::GetMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 101 · function

```
FbxObject * FbxCollection::GetMember(const FbxCriteria & pCriteria,int pIndex=0) const
```

Возвращает результат GetSrcObject с аргументами pCriteria, pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает GetSrcObject(pCriteria, pIndex)
```

<a id="sym-1815587"></a>

## FbxCollection::FindMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 108 · function

```
FbxObject * FbxCollection::FindMember(const FbxCriteria & pCriteria,const char * pName) const
```

Возвращает результат FindSrcObject с аргументами pCriteria, pName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает FindSrcObject(pCriteria, pName)
```

<a id="sym-1815588"></a>

## FbxCollection::SetSelectedAll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollection.h, строка 118 · prototype

```
void FbxCollection::SetSelectedAll(bool pSelection)
```

Комментарий исходника

```
Selects/Deselects all the contained objects.
\param pSelection If \c true, all objects are selected, if \c false, all objects are deselected.
```

<a id="sym-1815589"></a>

## FbxCollectionExclusive::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollectionexclusive.h, строка 27 · prototype

```
FbxCollectionExclusive::FBXSDK_OBJECT_DECLARE(FbxCollectionExclusive,FbxCollection)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815590"></a>

## FbxCollectionExclusive::AddMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcollectionexclusive.h, строка 33 · prototype

```
bool FbxCollectionExclusive::AddMember(FbxObject * pMember)
```

Комментарий исходника

```
Add a member if it's not a member of any other FbxCollectionExclusive objects.
\param pMember Object to be added
```

<a id="sym-1815591"></a>

## FbxContainer::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainer.h, строка 28 · prototype

```
FbxContainer::FBXSDK_OBJECT_DECLARE(FbxContainer,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815592"></a>

## FbxContainer::CreateProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainer.h, строка 41 · prototype

```
FbxProperty FbxContainer::CreateProperty(FbxString pName,FbxDataType & pType,FbxString pLabel)
```

Комментарий исходника

```
Create a new property.
\param pName Name of the property
\param pType Type of the property
\param pLabel Label of the property
\return the newly created property
```

<a id="sym-1815593"></a>

## FbxContainer::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainer.h, строка 92 · prototype

```
void FbxContainer::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815594"></a>

## FbxContainer::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainer.h, строка 93 · prototype

```
void FbxContainer::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815595"></a>

## FbxContainerTemplate::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainertemplate.h, строка 34 · prototype

```
FbxContainerTemplate::FBXSDK_OBJECT_DECLARE(FbxContainerTemplate,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815596"></a>

## FbxContainerTemplate::ParseTemplateFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainertemplate.h, строка 42 · prototype

```
void FbxContainerTemplate::ParseTemplateFile(const char * pTemplateFilePath,FbxArray<FbxString * > & pExtendTemplateNames)
```

Комментарий исходника

```
Parse template file to get extend templates.
\param  pTemplateFilePath  The template file to be parsed.
\param  pExtendTemplateNames  Fill extend templates' names to this array.
\remark Call this function to get extend templates' names.
```

<a id="sym-1815597"></a>

## FbxContainerTemplate::AddExtendTemplatePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainertemplate.h, строка 47 · prototype

```
void FbxContainerTemplate::AddExtendTemplatePath(const char * pExtendTemplatePath)
```

Комментарий исходника

```
Add extend template path.
\param  pExtendTemplatePath  The template file path to be added.
```

<a id="sym-1815598"></a>

## FbxContainerTemplate::GetExtendTemplatePathAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainertemplate.h, строка 53 · prototype

```
char * FbxContainerTemplate::GetExtendTemplatePathAt(FbxUInt pIndex) const
```

Комментарий исходника

```
Get the (pIndex)th extend template path.
\param  pIndex  Index of the queried item.
\return The (pIndex)th extend template path.
```

<a id="sym-1815599"></a>

## FbxContainerTemplate::GetExtendTemplateCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainertemplate.h, строка 58 · prototype

```
FbxUInt FbxContainerTemplate::GetExtendTemplateCount() const
```

Комментарий исходника

```
Get the count of extend template path.
\return The count of extend template path.
```

<a id="sym-1815600"></a>

## FbxContainerTemplate::ClearExtendTemplatePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainertemplate.h, строка 62 · prototype

```
void FbxContainerTemplate::ClearExtendTemplatePath()
```

Комментарий исходника

```
Clear the extend template path.
```

<a id="sym-1815601"></a>

## FbxContainerTemplate::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainertemplate.h, строка 105 · prototype

```
void FbxContainerTemplate::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815602"></a>

## FbxContainerTemplate::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainertemplate.h, строка 106 · prototype

```
void FbxContainerTemplate::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815603"></a>

## FbxContainerTemplate::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxcontainertemplate.h, строка 107 · prototype

```
void FbxContainerTemplate::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815604"></a>

## FbxDisplayLayer::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdisplaylayer.h, строка 30 · prototype

```
FbxDisplayLayer::FBXSDK_OBJECT_DECLARE(FbxDisplayLayer,FbxCollectionExclusive)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815605"></a>

## FbxDisplayLayer::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdisplaylayer.h, строка 71 · prototype

```
void FbxDisplayLayer::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815606"></a>

## FbxDocument::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 48 · prototype

```
FbxDocument::FBXSDK_OBJECT_DECLARE(FbxDocument,FbxCollection)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815607"></a>

## FbxDocument::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 63 · prototype

```
void FbxDocument::Clear()
```

Комментарий исходника

```
@{
! Remove document members and restore default settings.
```

<a id="sym-1815608"></a>

## FbxDocument::AddRootMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 68 · function

```
void FbxDocument::AddRootMember(FbxObject * pMember)
```

AST · строки 68–68

```
68 Вызывает AddMember(pMember)
68 Вызывает Roots.ConnectSrcObject(pMember)
```

<a id="sym-1815609"></a>

## FbxDocument::RootRootRemoveMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 73 · function

```
void FbxDocument::RootRootRemoveMember(FbxObject * pMember)
```

AST · строки 73–73

```
73 Вызывает RemoveMember(pMember)
73 Вызывает Roots.DisconnectSrcObject(pMember)
```

<a id="sym-1815610"></a>

## FbxDocument::FindRootMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 77 · function

```
T * FbxDocument::FindRootMember(const char * pName)
```

AST · строки 77–77

```
77 Возвращает Roots.FindSrcObject<T>(pName)
```

<a id="sym-1815611"></a>

## FbxDocument::GetRootMemberCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 80 · function

```
int FbxDocument::GetRootMemberCount() const
```

Возвращает результат Roots.GetSrcObjectCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает Roots.GetSrcObjectCount()
```

<a id="sym-1815612"></a>

## FbxDocument::GetRootMemberCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 84 · function

```
int FbxDocument::GetRootMemberCount() const
```

AST · строки 84–84

```
84 Возвращает Roots.GetSrcObjectCount<T>()
```

<a id="sym-1815613"></a>

## FbxDocument::GetRootMemberCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 90 · prototype

```
int FbxDocument::GetRootMemberCount(FbxCriteria pCriteria) const
```

Комментарий исходника

```
Return the number of objects of the document that satisfy the given criteria.
\param pCriteria Criteria for selecting objects.
\return The number of objects satisfying the given criteria.
```

<a id="sym-1815614"></a>

## FbxDocument::GetRootMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 95 · function

```
FbxObject * FbxDocument::GetRootMember(int pIndex=0) const
```

Возвращает результат Roots.GetSrcObject с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает Roots.GetSrcObject(pIndex)
```

<a id="sym-1815615"></a>

## FbxDocument::GetRootMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 99 · function

```
T * FbxDocument::GetRootMember(int pIndex=0) const
```

AST · строки 99–99

```
99 Возвращает Roots.GetSrcObject<T>(pIndex)
```

<a id="sym-1815616"></a>

## FbxDocument::GetRootMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 105 · prototype

```
FbxObject * FbxDocument::GetRootMember(FbxCriteria pCriteria,int pIndex=0) const
```

Комментарий исходника

```
Return the document member which satisfies given criteria, for given index.
\param pCriteria Criteria for selecting objects.
\param pIndex Selection index.
```

<a id="sym-1815617"></a>

## FbxDocument::IsRootMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 111 · prototype

```
bool FbxDocument::IsRootMember(FbxObject * pMember) const
```

Комментарий исходника

```
Is an object part of the document.
\param pMember Queried object.
\return \c true if pMember is an object part of the document, \c false otherwise.
```

<a id="sym-1815618"></a>

## FbxDocument::GetDocumentInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 122 · prototype

```
FbxDocumentInfo * FbxDocument::GetDocumentInfo() const
```

Комментарий исходника

```
Get the document information.
\return Pointer to the document information object.
```

<a id="sym-1815619"></a>

## FbxDocument::SetDocumentInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 127 · prototype

```
void FbxDocument::SetDocumentInfo(FbxDocumentInfo * pSceneInfo)
```

Комментарий исходника

```
Set the document information.
\param pSceneInfo Pointer to the document information object.
```

<a id="sym-1815620"></a>

## FbxDocument::SetPeripheral

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 147 · prototype

```
void FbxDocument::SetPeripheral(FbxPeripheral * pPeripheral)
```

Комментарий исходника

```
Set the current peripheral to be used to load or unload objects from this document.
\param pPeripheral The peripheral to be set.
```

<a id="sym-1815621"></a>

## FbxDocument::GetPeripheral

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 152 · prototype

```
FbxPeripheral * FbxDocument::GetPeripheral()
```

Комментарий исходника

```
Retrieve the current peripheral of the document.
\return Current peripheral.
```

<a id="sym-1815622"></a>

## FbxDocument::UnloadContent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 158 · prototype

```
int FbxDocument::UnloadContent(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Unload all the unloadable objects contained in the document using the currently set peripheral. 
\param pStatus The FbxStatus object to hold error codes.
\return The number of objects that the document has been able to unload.
```

<a id="sym-1815623"></a>

## FbxDocument::LoadContent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 164 · prototype

```
int FbxDocument::LoadContent(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Load all the objects contained in the document with the data from the currently set peripheral.
\param pStatus The FbxStatus object to hold error codes.
\return The number of loaded objects.
```

<a id="sym-1815624"></a>

## FbxDocument::GetReferencingDocuments

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 179 · prototype

```
int FbxDocument::GetReferencingDocuments(FbxArray<FbxDocument * > & pReferencingDocuments) const
```

Комментарий исходника

```
Fills an array of pointers to documents that reference objects in this document.

\param pReferencingDocuments Array of pointers to documents.
\returns Number of documents that reference objects in this document.
```

<a id="sym-1815625"></a>

## FbxDocument::GetReferencingObjects

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 189 · prototype

```
int FbxDocument::GetReferencingObjects(const FbxDocument * pFromDoc,FbxArray<FbxObject * > & pReferencingObjects) const
```

Комментарий исходника

```
Fills an array of pointers to objects in a given document (pFromDoc)
that reference objects in this document.

\param pFromDoc Pointer to the document containing referencing objects.
\param pReferencingObjects Array of pointers to referencing objects.
\returns Number of objects that reference objects in this document.
```

<a id="sym-1815626"></a>

## FbxDocument::GetReferencedDocuments

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 197 · prototype

```
int FbxDocument::GetReferencedDocuments(FbxArray<FbxDocument * > & pReferencedDocuments) const
```

Комментарий исходника

```
Fills an array of pointers to documents that are referenced by objects in this document.

\param pReferencedDocuments Array of pointers to documents.
\returns Number of documents that are referenced by objects in this document.
```

<a id="sym-1815627"></a>

## FbxDocument::GetReferencedObjects

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 207 · prototype

```
int FbxDocument::GetReferencedObjects(const FbxDocument * pToDoc,FbxArray<FbxObject * > & pReferencedObjects) const
```

Комментарий исходника

```
Fills an array of pointers to objects in a given document (pToDoc)
that are referenced by objects in this document.

\param pToDoc Pointer to the document containing referenced objects.
\param pReferencedObjects Array of pointers to referenced objects.
\returns Number of objects that are referenced by objects in this document.
```

<a id="sym-1815628"></a>

## FbxDocument::GetPathToRootDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 213 · prototype

```
FbxString FbxDocument::GetPathToRootDocument(void) const
```

Комментарий исходника

```
Gets the path string to the root document, if the current document is contained in another document.
\returns Path to the root document.
```

<a id="sym-1815629"></a>

## FbxDocument::GetDocumentPathToRootDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 219 · prototype

```
void FbxDocument::GetDocumentPathToRootDocument(FbxArray<FbxDocument * > & pDocumentPath,bool pFirstCall=true) const
```

Комментарий исходника

```
Gets the document path to the root document as an array of documents, if the current document is contained in another document.
\param pDocumentPath Array of FbxDocument to store the document path.
\param pFirstCall Recursive flag: always use pFirstCall = \c true.
```

<a id="sym-1815630"></a>

## FbxDocument::IsARootDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 225 · function

```
bool FbxDocument::IsARootDocument(void)
```

AST · строки 225–225

```
225 Возвращает (NULL == GetDocument())
```

<a id="sym-1815631"></a>

## FbxDocument::CreateAnimStack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 246 · prototype

```
bool FbxDocument::CreateAnimStack(const char * pName,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Adds a new animation stack object to this document.
In case of error, FbxDocument::GetLastErrorID() will return
\c eTakeError.
\param pName Animation stack name.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if a new FbxAnimStack has been successfully created,
\c false if an error occurred or if the specified name defines
a FbxAnimStack that already exists in the document.
```

<a id="sym-1815632"></a>

## FbxDocument::RemoveAnimStack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 252 · prototype

```
bool FbxDocument::RemoveAnimStack(const char * pName)
```

Комментарий исходника

```
Destroy the animation stack object identified by pName from this document.
\param pName Name of the animation stack to be deleted.
\return \c true if the FbxAnimStack has been destroyed and \c false otherwise.
```

<a id="sym-1815633"></a>

## FbxDocument::FillAnimStackNameArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 258 · prototype

```
void FbxDocument::FillAnimStackNameArray(FbxArray<FbxString * > & pNameArray)
```

Комментарий исходника

```
Fill a string array with all existing animation stack names.
The array of string is cleared before it is used
\param pNameArray An array of string objects.
```

<a id="sym-1815634"></a>

## FbxDocument::SetTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 273 · prototype

```
bool FbxDocument::SetTakeInfo(const FbxTakeInfo & pTakeInfo)
```

Комментарий исходника

```
Set information about an animation stack.
\param pTakeInfo Animation stack information. Field FbxTakeInfo::mName specifies
the targeted animation stack.
\return \c true if animation stack is found with this name, and if information is set.
```

<a id="sym-1815635"></a>

## FbxDocument::GetTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 280 · prototype

```
FbxTakeInfo * FbxDocument::GetTakeInfo(const FbxString & pTakeName) const
```

Комментарий исходника

```
Get information about an animation stack.
\param pTakeName Name of the targeted animation stack.
\return Animation stack information, or \c NULL if animation stack isn't found or
has no information set for this document.
```

<a id="sym-1815636"></a>

## FbxDocument::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 288 · prototype

```
FbxObject & FbxDocument::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815637"></a>

## FbxDocument::Compact

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 289 · prototype

```
void FbxDocument::Compact()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815638"></a>

## FbxDocument::ConnectVideos

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 290 · prototype

```
void FbxDocument::ConnectVideos()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815639"></a>

## FbxDocument::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 293 · prototype

```
void FbxDocument::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815640"></a>

## FbxDocument::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 294 · prototype

```
void FbxDocument::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815641"></a>

## FbxDocument::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 295 · prototype

```
void FbxDocument::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815642"></a>

## FbxDocument::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 297 · prototype

```
bool FbxDocument::ConnectNotify(const FbxConnectEvent & pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815643"></a>

## FbxDocument::SetDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 298 · prototype

```
void FbxDocument::SetDocument(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815644"></a>

## FbxDocument::FindTakeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocument.h, строка 300 · prototype

```
bool FbxDocument::FindTakeName(const FbxString & pTakeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815645"></a>

## FbxDocumentInfo::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocumentinfo.h, строка 28 · prototype

```
FbxDocumentInfo::FBXSDK_OBJECT_DECLARE(FbxDocumentInfo,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815646"></a>

## FbxDocumentInfo::GetSceneThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocumentinfo.h, строка 181 · prototype

```
FbxThumbnail * FbxDocumentInfo::GetSceneThumbnail()
```

Комментарий исходника

```
Returns the thumbnail for the scene.
\return                 Pointer to the thumbnail.
```

<a id="sym-1815647"></a>

## FbxDocumentInfo::SetSceneThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocumentinfo.h, строка 186 · prototype

```
void FbxDocumentInfo::SetSceneThumbnail(FbxThumbnail * pSceneThumbnail)
```

Комментарий исходника

```
Sets the thumbnail for the scene.
\param pSceneThumbnail  Pointer to the thumbnail.
```

<a id="sym-1815648"></a>

## FbxDocumentInfo::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocumentinfo.h, строка 193 · prototype

```
void FbxDocumentInfo::Clear()
```

Комментарий исходника

```
Clears the content.
Resets all the strings to an empty string and clears 
the pointer to the thumbnail.
```

<a id="sym-1815649"></a>

## FbxDocumentInfo::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocumentinfo.h, строка 199 · prototype

```
FbxObject & FbxDocumentInfo::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815650"></a>

## FbxDocumentInfo::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocumentinfo.h, строка 202 · prototype

```
void FbxDocumentInfo::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815651"></a>

## FbxDocumentInfo::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxdocumentinfo.h, строка 203 · prototype

```
void FbxDocumentInfo::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815652"></a>

## FbxEnvironment::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxenvironment.h, строка 29 · prototype

```
FbxEnvironment::FBXSDK_OBJECT_DECLARE(FbxEnvironment,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815653"></a>

## FbxEnvironment::ProvidesLighting

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxenvironment.h, строка 36 · prototype

```
bool FbxEnvironment::ProvidesLighting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815654"></a>

## FbxLibrary::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 32 · prototype

```
FbxLibrary::FBXSDK_OBJECT_DECLARE(FbxLibrary,FbxDocument)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815655"></a>

## FbxLibrary::GetParentLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 36 · prototype

```
FbxLibrary * FbxLibrary::GetParentLibrary(void) const
```

Комментарий исходника

```
! Returns a pointer to the parent library if one exists.
```

<a id="sym-1815656"></a>

## FbxLibrary::SystemLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 41 · prototype

```
void FbxLibrary::SystemLibrary(bool pSystemLibrary)
```

Комментарий исходника

```
Sets whether not this library is a system library.
\param pSystemLibrary       A flag which indicates whether or not this library is a system library.
```

<a id="sym-1815657"></a>

## FbxLibrary::IsSystemLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 44 · prototype

```
bool FbxLibrary::IsSystemLibrary() const
```

Комментарий исходника

```
! Returns whether or not this library is a system library.
```

<a id="sym-1815658"></a>

## FbxLibrary::LocalizationBaseNamePrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 53 · prototype

```
void FbxLibrary::LocalizationBaseNamePrefix(const char * pPrefix)
```

Комментарий исходника

```
The prefix must not include the dash and language code, nor
can it contain the extension.  But if you want, it can contain 
a folder or sub-folder, such as: locales/mydocloc.
This is resolved using the XRef Manager, with priority
given to the library's ".fbm" folder, if one exists.
\param pPrefix              New prefix to be set.
```

<a id="sym-1815659"></a>

## FbxLibrary::LocalizationBaseNamePrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 56 · prototype

```
FbxString FbxLibrary::LocalizationBaseNamePrefix() const
```

Комментарий исходника

```
! Retrieves the localization prefix.
```

<a id="sym-1815660"></a>

## FbxLibrary::AddSubLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 68 · prototype

```
bool FbxLibrary::AddSubLibrary(FbxLibrary * pSubLibrary)
```

Комментарий исходника

```
Adds a sub-library
\param pSubLibrary          The sub-library to be added.
\return                     \c True if adding the sub-library is successful, returns \c false if not.
```

<a id="sym-1815661"></a>

## FbxLibrary::RemoveSubLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 74 · prototype

```
bool FbxLibrary::RemoveSubLibrary(FbxLibrary * pSubLibrary)
```

Комментарий исходника

```
Removes a sub-library
\param pSubLibrary          The sub-library to be removed.
\return                     \c True if the sub-library is removed, \c false if not.
```

<a id="sym-1815662"></a>

## FbxLibrary::GetSubLibraryCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 77 · prototype

```
int FbxLibrary::GetSubLibraryCount(void) const
```

Комментарий исходника

```
! Returns the total number of sub-libraries
```

<a id="sym-1815663"></a>

## FbxLibrary::GetSubLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 82 · prototype

```
FbxLibrary * FbxLibrary::GetSubLibrary(int pIndex) const
```

Комментарий исходника

```
Returns the sub-library at the specified index. 
\param pIndex               The sub-library index.
```

<a id="sym-1815664"></a>

## FbxLibrary::CloneAsset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 89 · prototype

```
FbxObject * FbxLibrary::CloneAsset(FbxObject * pToClone,FbxObject * pOptionalDestinationContainer=NULL) const
```

Комментарий исходника

```
Clones the specified asset. 
\param pToClone             The asset to be cloned.
\param pOptionalDestinationContainer    The container for the asset copy.
\remarks                    The asset and all its dependents are cloned.
```

<a id="sym-1815665"></a>

## FbxLibrary::GetAssetCriteriaFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 98 · prototype

```
FbxCriteria FbxLibrary::GetAssetCriteriaFilter()
```

Комментарий исходника

```
Returns a criteria filter which you can use to filter objects
when iterating items in the library. Only real 'assets' are returned,
rather than FBX support objects.  This currently includes
lights, environments, materials and textures (maps).
This is typically used to IMPORT from a library.
```

<a id="sym-1815666"></a>

## FbxLibrary::GetAssetDependentsFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 105 · prototype

```
FbxCriteria FbxLibrary::GetAssetDependentsFilter()
```

Комментарий исходника

```
Returns a filter which you should use when you clone / export objects. 
This filters out objects that should remain in the asset library.

Use this to EXPORT from a library (or CLONE from a library).
```

<a id="sym-1815667"></a>

## FbxLibrary::ImportAssets

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 131 · prototype

```
bool FbxLibrary::ImportAssets(FbxLibrary * pSrcLibrary)
```

Комментарий исходника

```
Transfers ownership from the source library to this library for any assets passing through the filter.
It is assumed that name conflicts and other details have been resolved beforehand.

External asset files required by the assets are copied (not moved). It's
up to the owner of the source library to clean up the files if the files are
not on a read-only transport. If this document hasn't been committed yet,
the assets will not be copied.

Returns true if no filtered assets were skipped.  If no assets pass through 
the filter, it returns true, because nothing has been skipped.

This may leave the source library in an invalid state. For example, the source library 
would be in an invalid state if you had decided to transfer texture objects to the library,
but materials were kept in the source library.

To safeguard against this, the transfer disconnects objects, and thus materials
are left without textures.

When you transfer an object, all its dependents come with it.  If you move
a material, it takes the associated textures as well. Although if you moved a texture, 
the material would not be transferred with it.
\param pSrcLibrary          The source library to be imported.
\return                     \c True if no filtered assets are skipped.
```

<a id="sym-1815668"></a>

## FbxLibrary::ImportAssets

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 158 · prototype

```
bool FbxLibrary::ImportAssets(FbxLibrary * pSrcLibrary,const FbxCriteria & pAssetFilter)
```

Комментарий исходника

```
Transfers ownership from the source library to this library for any assets passing through the filter.
It is assumed that name conflicts and other details have been resolved beforehand.

External asset files required by the assets are copied (not moved). It's
up to the owner of the source library to clean up the files if the files are
not on a read-only transport. If this document hasn't been committed yet,
the assets will not be copied.

Returns true if no filtered assets were skipped.  If no assets pass through 
the filter, it returns true, because nothing has been skipped.

This may leave the source library in an invalid state. For example, the source library 
would be in an invalid state if you had decided to transfer texture objects to the library,
but materials were kept in the source library.

To safeguard against this, the transfer disconnects objects, and thus materials
are left without textures.

When you transfer an object, all its dependents come with it.  If you move
a material, it takes the associated textures as well. Although if you moved a texture, 
the material would not be transferred with it.
\param pSrcLibrary          The source library to be imported.
\param pAssetFilter         The asset filter.
\return                     \c True if no filtered assets are skipped.
```

<a id="sym-1815669"></a>

## FbxLibrary::InstantiateMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 169 · prototype

```
T * FbxLibrary::InstantiateMember(const T * pFBX_TYPE,const FbxObjectFilter & pFilter,bool pRecurse=true,FbxObject * pOptContainer=NULL)
```

[Разбор связанной реализации](symbols-1816.md#sym-1815680)

Комментарий исходника

```
Returns a new instance of a library member.
This instantiates the first object found that matches the filter.
\param pFBX_TYPE            The type of member
\param pFilter              A user specified filter
\param pRecurse             A flag that indicates whether to check sub-libraries
\param pOptContainer        Optional container for the cloned asset
\return                     A new instance of the member. Note that the new member is not included with this library.
```

<a id="sym-1815670"></a>

## FbxLibrary::GetLocalizationManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 180 · prototype

```
FbxLocalizationManager & FbxLibrary::GetLocalizationManager() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815671"></a>

## FbxLibrary::Localize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 188 · prototype

```
const char * FbxLibrary::Localize(const char * pID,const char * pDefault=NULL) const
```

Комментарий исходника

```
Localization helper function. Calls the FBX SDK manager implementation.
Sub-classes that manage their own localization can over-ride this function.
\param pID                  The identifier for the text to localize.
\param pDefault             The default text. Uses pID if NULL.
\return                     The potentially localized text. May return the parameter passed in.
```

<a id="sym-1815672"></a>

## FbxLibrary::AddShadingObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 199 · prototype

```
bool FbxLibrary::AddShadingObject(FbxObject * pShadingObject)
```

Комментарий исходника

```
Adds a shading object.
\param pShadingObject       The shading object to be added.
```

<a id="sym-1815673"></a>

## FbxLibrary::RemoveShadingObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 204 · prototype

```
bool FbxLibrary::RemoveShadingObject(FbxObject * pShadingObject)
```

Комментарий исходника

```
Removes a shading object.
\param pShadingObject       The shading object to be removed.
```

<a id="sym-1815674"></a>

## FbxLibrary::GetShadingObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 207 · prototype

```
int FbxLibrary::GetShadingObjectCount(void) const
```

Комментарий исходника

```
! Returns the total number of shading objects
```

<a id="sym-1815675"></a>

## FbxLibrary::GetShadingObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 213 · prototype

```
FbxObject * FbxLibrary::GetShadingObject(int pIndex) const
```

Комментарий исходника

```
Returns the shading object at the specified index.
\param pIndex               Shading object index. 
\return                     The shading object located at the specified index.
```

<a id="sym-1815676"></a>

## FbxLibrary::GetShadingObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 220 · prototype

```
int FbxLibrary::GetShadingObjectCount(const FbxImplementationFilter & pCriteria) const
```

Комментарий исходника

```
Returns the number of shading objects according to their implementations.
\param pCriteria            Filtering criteria that identifies what kind of
                            implementations to consider.
\returns                    The number of shading objects corresponding to the filtering parameters
```

<a id="sym-1815677"></a>

## FbxLibrary::GetShadingObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 228 · prototype

```
FbxObject * FbxLibrary::GetShadingObject(int pIndex,const FbxImplementationFilter & pCriteria) const
```

Комментарий исходника

```
Returns a handle on the shading object at the specified index that corresponds to the given filtering parameters.
\param pIndex               Shading object index.
\param pCriteria            Filtering criteria that identifies what kind of
                            implementations to consider.
\returns                    A handle on the shading object at the specified index that corresponds to the given filtering parameters.
```

<a id="sym-1815678"></a>

## FbxLibrary::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 235 · prototype

```
void FbxLibrary::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815679"></a>

## FbxLibrary::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 236 · prototype

```
void FbxLibrary::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815680"></a>

## FbxLibrary::InstantiateMember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 247 · function

```
T * FbxLibrary::InstantiateMember(const T * pFBX_TYPE,const FbxObjectFilter & pFilter,bool pRecurse,FbxObject * pOptContainer)
```

AST · строки 247–270

```
250 Цикл — for( int i = 0; i < GetMemberCount<T>(); ++i )
252   Объявляет — T* lObject = GetMember<T>(i);
253   Если ( pFilter.Match(lObject) )
254     Возвращает FbxCast<T>(CloneAsset(lObject,pOptContainer))
257 Если ( pRecurse )
260   Цикл — for( int i = 0; i < GetMemberCount<FbxLibrary>(); ++i )
262     Объявляет — FbxLibrary* lLibrary = GetMember<FbxLibrary>(i);
263     Объявляет — T* lClonedObject = lLibrary->InstantiateMember(pFBX_TYPE, pFilter, pRecurse, pOptContainer);
264     Если ( lClonedObject )
265       Возвращает lClonedObject
269 Возвращает NULL
```

<a id="sym-1815681"></a>

## FbxEventPopulateSystemLibrary::FbxEventPopulateSystemLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 277 · function

```
FbxEventPopulateSystemLibrary::FbxEventPopulateSystemLibrary(FbxLibrary * pLibrary)
```

Выполняет присваивание mLibrary из pLibrary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–277

```
277 Записывает в mLibrary значение pLibrary
```

<a id="sym-1815682"></a>

## FbxEventPopulateSystemLibrary::GetLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 278 · function

```
FbxLibrary * FbxEventPopulateSystemLibrary::GetLibrary() const
```

AST · строки 278–278

```
278 Возвращает mLibrary
```

<a id="sym-1815683"></a>

## FbxEventUpdateSystemLibrary::FbxEventUpdateSystemLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 289 · function

```
FbxEventUpdateSystemLibrary::FbxEventUpdateSystemLibrary(FbxLibrary * pLibrary)
```

Выполняет присваивание mLibrary из pLibrary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 289–289

```
289 Записывает в mLibrary значение pLibrary
```

<a id="sym-1815684"></a>

## FbxEventUpdateSystemLibrary::GetLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 290 · function

```
FbxLibrary * FbxEventUpdateSystemLibrary::GetLibrary() const
```

AST · строки 290–290

```
290 Возвращает mLibrary
```

<a id="sym-1815685"></a>

## FbxEventWriteLocalization::FbxEventWriteLocalization

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 301 · function

```
FbxEventWriteLocalization::FbxEventWriteLocalization(FbxLibrary * pAssetLibrary)
```

Выполняет присваивание mAssetLibrary из pAssetLibrary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–301

```
301 Записывает в mAssetLibrary значение pAssetLibrary
```

<a id="sym-1815686"></a>

## FbxEventWriteLocalization::GetLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 302 · function

```
FbxLibrary * FbxEventWriteLocalization::GetLibrary() const
```

AST · строки 302–302

```
302 Возвращает mAssetLibrary
```

<a id="sym-1815687"></a>

## FbxEventMapAssetFileToAssetObject::FbxEventMapAssetFileToAssetObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 313 · function

```
FbxEventMapAssetFileToAssetObject::FbxEventMapAssetFileToAssetObject(const char * pFile)
```

AST · строки 313–317

```
313 Инициализирует — : mAsset(NULL), mFilePath( pFile )
316 Пустое тело функции.
```

<a id="sym-1815688"></a>

## FbxEventMapAssetFileToAssetObject::GetFilePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxlibrary.h, строка 319 · function

```
const char * FbxEventMapAssetFileToAssetObject::GetFilePath() const
```

AST · строки 319–319

```
319 Возвращает mFilePath
```

<a id="sym-1815689"></a>

## FbxMediaClip::FBXSDK_ABSTRACT_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 27 · prototype

```
FbxMediaClip::FBXSDK_ABSTRACT_OBJECT_DECLARE(FbxMediaClip,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-536)

<a id="sym-1815690"></a>

## FbxMediaClip::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 35 · prototype

```
void FbxMediaClip::Reset()
```

Комментарий исходника

```
@{
! Reset the clip to default values.
```

<a id="sym-1815691"></a>

## FbxMediaClip::SetFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 46 · prototype

```
bool FbxMediaClip::SetFileName(const char * pName)
```

Комментарий исходника

```
Specify the media full filename.
\param pName     media full filename.
\return          \c True,if update successfully, \c false otherwise.
```

<a id="sym-1815692"></a>

## FbxMediaClip::GetFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 51 · prototype

```
FbxString FbxMediaClip::GetFileName() const
```

Комментарий исходника

```
Retrieve the media full filename.
\return      Media full filename.
```

<a id="sym-1815693"></a>

## FbxMediaClip::SetRelativeFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 57 · prototype

```
bool FbxMediaClip::SetRelativeFileName(const char * pName)
```

Комментарий исходника

```
Specify the media relative filename.
\param pName     Media relative filename.
\return          \c True, if update successfully, \c false otherwise.
```

<a id="sym-1815694"></a>

## FbxMediaClip::GetRelativeFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 62 · prototype

```
FbxString FbxMediaClip::GetRelativeFileName() const
```

Комментарий исходника

```
Retrieve the media relative filename.
\return      Media relative filename.
```

<a id="sym-1815695"></a>

## FbxMediaClip::SetColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 69 · prototype

```
void FbxMediaClip::SetColor(FbxColor pColor)
```

Комментарий исходника

```
Set the clip color.
The color property can be used to display media clips on the user interface. It has no
impact on the data itself and only uses the RGB components.
\param pColor	New color of the clip.
```

<a id="sym-1815696"></a>

## FbxMediaClip::GetColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 74 · prototype

```
FbxColor FbxMediaClip::GetColor() const
```

Комментарий исходника

```
Retrieve the clip color.
return Clip color.
```

<a id="sym-1815697"></a>

## FbxMediaClip::SetPlaySpeed

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 81 · prototype

```
void FbxMediaClip::SetPlaySpeed(double pPlaySpeed)
```

Комментарий исходника

```
Set the play speed of the media clip.
\param pPlaySpeed    Playback speed of the clip.
\remarks             The parameter value is not checked. It is the responsibility
                     of the caller to deal with bad playback speed values.
```

<a id="sym-1815698"></a>

## FbxMediaClip::GetPlaySpeed

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 86 · prototype

```
double FbxMediaClip::GetPlaySpeed() const
```

Комментарий исходника

```
Retrieve the play speed of the media clip.
\return Playback speed.
```

<a id="sym-1815699"></a>

## FbxMediaClip::SetClipIn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 91 · prototype

```
void FbxMediaClip::SetClipIn(FbxTime pTime)
```

Комментарий исходника

```
Set the clip start time.
\param pTime	Start time of the media file.
```

<a id="sym-1815700"></a>

## FbxMediaClip::GetClipIn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 96 · prototype

```
FbxTime FbxMediaClip::GetClipIn() const
```

Комментарий исходника

```
Retrieve the clip start time.
\return		The current clip start time.
```

<a id="sym-1815701"></a>

## FbxMediaClip::SetClipOut

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 101 · prototype

```
void FbxMediaClip::SetClipOut(FbxTime pTime)
```

Комментарий исходника

```
Set the clip end time.
\param pTime	End time of the media file.
```

<a id="sym-1815702"></a>

## FbxMediaClip::GetClipOut

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 106 · prototype

```
FbxTime FbxMediaClip::GetClipOut() const
```

Комментарий исходника

```
Retrieve the clip start time.
\return		The current clip start time.
```

<a id="sym-1815703"></a>

## FbxMediaClip::SetOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 112 · prototype

```
void FbxMediaClip::SetOffset(FbxTime pTime)
```

Комментарий исходника

```
Set the time offset.
The offset can be used to shift the playback start time of the clip.
\param pTime     Time offset of the clip.
```

<a id="sym-1815704"></a>

## FbxMediaClip::GetOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 117 · prototype

```
FbxTime FbxMediaClip::GetOffset() const
```

Комментарий исходника

```
Retrieve the time offset.
\return     The current time shift.
```

<a id="sym-1815705"></a>

## FbxMediaClip::SetFreeRunning

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 124 · prototype

```
void FbxMediaClip::SetFreeRunning(bool pState)
```

Комментарий исходника

```
Set the Free Running state of the media clip.
The Free Running flag can be used by a client application to implement a
playback scheme that is independent of the main timeline.
\param pState     State of the Free running flag.
```

<a id="sym-1815706"></a>

## FbxMediaClip::GetFreeRunning

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 129 · prototype

```
bool FbxMediaClip::GetFreeRunning() const
```

Комментарий исходника

```
Retrieve the Free Running state.
\return     Current free running flag.
```

<a id="sym-1815707"></a>

## FbxMediaClip::SetLoop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 137 · prototype

```
void FbxMediaClip::SetLoop(bool pLoop)
```

Комментарий исходника

```
Set the Loop state of the media clip.
The Loop flag can be used by a client application to implement the loop
playback of the media clip.
\param pLoop     State of the loop flag.
```

<a id="sym-1815708"></a>

## FbxMediaClip::GetLoop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 142 · prototype

```
bool FbxMediaClip::GetLoop() const
```

Комментарий исходника

```
Retrieve the Loop state.
\return     Current loop flag.
```

<a id="sym-1815709"></a>

## FbxMediaClip::SetMute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 149 · prototype

```
void FbxMediaClip::SetMute(bool pMute)
```

Комментарий исходника

```
Set the Mute state of the media clip.
The Mute flag can be used by a client application to implement the muting
of the media clip.
\param pMute     State of the mute flag.
```

<a id="sym-1815710"></a>

## FbxMediaClip::GetMute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 154 · prototype

```
bool FbxMediaClip::GetMute() const
```

Комментарий исходника

```
Retrieve the Mute state.
\return     Current mute flag.
```

<a id="sym-1815711"></a>

## FbxMediaClip::SetAccessMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 168 · prototype

```
void FbxMediaClip::SetAccessMode(EAccessMode pAccessMode)
```

Комментарий исходника

```
Set the clip Access Mode.
\param pAccessMode     Clip access mode identifier.
```

<a id="sym-1815712"></a>

## FbxMediaClip::GetAccessMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 173 · prototype

```
EAccessMode FbxMediaClip::GetAccessMode() const
```

Комментарий исходника

```
Retrieve the clip Access Mode.
\return     Clip access mode identifier.
```

<a id="sym-1815713"></a>

## FbxMediaClip::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 181 · prototype

```
void FbxMediaClip::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815714"></a>

## FbxMediaClip::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 182 · prototype

```
void FbxMediaClip::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815715"></a>

## FbxMediaClip::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 185 · prototype

```
FbxObject & FbxMediaClip::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815716"></a>

## FbxMediaClip::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 187 · prototype

```
FbxStringList FbxMediaClip::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815717"></a>

## FbxMediaClip::SetOriginalFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 189 · prototype

```
void FbxMediaClip::SetOriginalFormat(bool pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815718"></a>

## FbxMediaClip::GetOriginalFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 190 · prototype

```
bool FbxMediaClip::GetOriginalFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815719"></a>

## FbxMediaClip::SetOriginalFilename

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 191 · prototype

```
void FbxMediaClip::SetOriginalFilename(const char * pOriginalFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815720"></a>

## FbxMediaClip::GetOriginalFilename

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 192 · prototype

```
const char * FbxMediaClip::GetOriginalFilename() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815721"></a>

## FbxMediaClip::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 205 · prototype

```
void FbxMediaClip::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815722"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxmediaclip.h, строка 215 · function

```
EFbxType FbxTypeOf(const FbxMediaClip::EAccessMode &)
```

AST · строки 215–215

```
215 Возвращает eFbxEnum
```

<a id="sym-1815723"></a>

## FbxObjectFilter::~FbxObjectFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectfilter.h, строка 29 · function

```
FbxObjectFilter::~FbxObjectFilter()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1815724"></a>

## FbxObjectFilter::Match

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectfilter.h, строка 34 · prototype

```
bool FbxObjectFilter::Match(const FbxObject * pObjectPtr) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1815725"></a>

## FbxObjectFilter::NotMatch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectfilter.h, строка 39 · function

```
bool FbxObjectFilter::NotMatch(const FbxObject * pObjectPtr) const
```

AST · строки 39–39

```
39 Возвращает !Match(pObjectPtr)
```

<a id="sym-1815726"></a>

## FbxNameFilter::FbxNameFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectfilter.h, строка 55 · function

```
FbxNameFilter::FbxNameFilter(const char * pTargetName)
```

AST · строки 55–55

```
55 Инициализирует — : mTargetName( pTargetName )
55 Пустое тело функции.
```

<a id="sym-1815727"></a>

## FbxNameFilter::~FbxNameFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectfilter.h, строка 58 · function

```
FbxNameFilter::~FbxNameFilter()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1815728"></a>

## FbxNameFilter::Match

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectfilter.h, строка 64 · function

```
bool FbxNameFilter::Match(const FbxObject * pObjectPtr) const
```

AST · строки 64–64

```
64 Возвращает pObjectPtr ? mTargetName == pObjectPtr->GetName() : false
```

<a id="sym-1815729"></a>

## FbxObjectMetaData::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectmetadata.h, строка 31 · prototype

```
FbxObjectMetaData::FBXSDK_OBJECT_DECLARE(FbxObjectMetaData,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815730"></a>

## FbxObjectsContainer::FbxObjectsContainer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectscontainer.h, строка 37 · function

```
FbxObjectsContainer::FbxObjectsContainer()
```

AST · строки 37–37

```
37 Инициализирует — : mStartNode(NULL)
37 Пустое тело функции.
```

<a id="sym-1815731"></a>

## FbxObjectsContainer::~FbxObjectsContainer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectscontainer.h, строка 38 · function

```
FbxObjectsContainer::~FbxObjectsContainer()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает Clear()
```

<a id="sym-1815732"></a>

## FbxObjectsContainer::ExtractSceneObjects

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectscontainer.h, строка 49 · prototype

```
void FbxObjectsContainer::ExtractSceneObjects(FbxScene * pScene,EDepth pDepth,const FbxAttributeFilters & pFilters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815733"></a>

## FbxObjectsContainer::ExtractSceneObjects

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectscontainer.h, строка 51 · prototype

```
void FbxObjectsContainer::ExtractSceneObjects(FbxNode * pRootNode,EDepth pDepth,const FbxAttributeFilters & pFilters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815734"></a>

## FbxObjectsContainer::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectscontainer.h, строка 53 · function

```
void FbxObjectsContainer::Clear()
```

AST · строки 53–53

```
53 Вызывает mFCurvesT.Clear()
53 Вызывает mFCurvesR.Clear()
53 Вызывает mFCurvesS.Clear()
53 Вызывает mNodes.Clear()
53 Записывает в mStartNode значение NULL
```

<a id="sym-1815735"></a>

## FbxObjectsContainer::ExtractNodesAnimCurveNodes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectscontainer.h, строка 57 · prototype

```
void FbxObjectsContainer::ExtractNodesAnimCurveNodes(FbxNode * pNode,EDepth pDepth,const FbxAttributeFilters & pFilters)
```

Комментарий исходника

```
Extract all node and fcurve from all take for this node.
```

<a id="sym-1815736"></a>

## FbxObjectsContainer::ExtractAnimCurveNodes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectscontainer.h, строка 58 · prototype

```
void FbxObjectsContainer::ExtractAnimCurveNodes(FbxNode * pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815737"></a>

## FbxObjectsContainer::InheritsScale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxobjectscontainer.h, строка 59 · prototype

```
bool FbxObjectsContainer::InheritsScale(FbxNode * pNode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815738"></a>

## FbxPose::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 98 · prototype

```
FbxPose::FBXSDK_OBJECT_DECLARE(FbxPose,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815739"></a>

## FbxPose::SetIsBindPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 104 · prototype

```
void FbxPose::SetIsBindPose(bool pIsBindPose)
```

Комментарий исходника

```
Set the type of pose.
\param pIsBindPose If true, type will be bind pose, else rest pose.
```

<a id="sym-1815740"></a>

## FbxPose::IsBindPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 109 · function

```
bool FbxPose::IsBindPose() const
```

AST · строки 109–109

```
109 Возвращает mType == 'b'
```

<a id="sym-1815741"></a>

## FbxPose::IsRestPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 114 · function

```
bool FbxPose::IsRestPose() const
```

AST · строки 114–114

```
114 Возвращает mType == 'r'
```

<a id="sym-1815742"></a>

## FbxPose::GetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 119 · function

```
int FbxPose::GetCount() const
```

Возвращает результат mPoseInfo.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает mPoseInfo.GetCount()
```

<a id="sym-1815743"></a>

## FbxPose::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 128 · prototype

```
int FbxPose::Add(FbxNode * pNode,const FbxMatrix & pMatrix,bool pLocalMatrix=false,bool pMultipleBindPose=true)
```

Комментарий исходника

```
Stores the pose transformation for the given node.
\param pNode pointer to the node for which the pose is stored.
\param pMatrix Pose transform of the node.
\param pLocalMatrix Flag to indicate if pMatrix is defined in Local or Global space.
\param pMultipleBindPose Flag to indicate if multiple bind pose exist. If this is false, all matrix for one node should be same in different bind pose.
\return -1 if the function failed or the index of the stored item.
```

<a id="sym-1815744"></a>

## FbxPose::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 133 · prototype

```
void FbxPose::Remove(int pIndex)
```

Комментарий исходника

```
Remove the pIndexth item from the Pose object.
\param pIndex Index of the item to be removed.
```

<a id="sym-1815745"></a>

## FbxPose::GetNodeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 140 · prototype

```
FbxNameHandler FbxPose::GetNodeName(int pIndex) const
```

Комментарий исходника

```
Get the node name.
\param pIndex Index of the queried item.
\return The node initial and current names.
\remarks If the index is invalid an empty FbxNameHandler is returned.
```

<a id="sym-1815746"></a>

## FbxPose::GetNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 148 · prototype

```
FbxNode * FbxPose::GetNode(int pIndex) const
```

Комментарий исходника

```
Get the node.
\param pIndex Index of the queried item.
\return A pointer to the node referenced.
\remarks If the index is invalid or no pointer to a node is set, returns NULL.
 The returned pointer will become undefined if the FbxPose object is destroyed.
```

<a id="sym-1815747"></a>

## FbxPose::GetMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 156 · prototype

```
const FbxMatrix & FbxPose::GetMatrix(int pIndex) const
```

Комментарий исходника

```
Get the transform matrix.
\param pIndex Index of the queried item.
\return A reference to the pose matrix.
\remarks If the index is invalid a reference to an identity matrix is returned.
 The reference will become undefined if the FbxPose object is destroyed.
```

<a id="sym-1815748"></a>

## FbxPose::IsLocalMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 163 · prototype

```
bool FbxPose::IsLocalMatrix(int pIndex) const
```

Комментарий исходника

```
Get the type of the matrix.
\param pIndex Index of the queried item.
\return \c true if the matrix is defined in the Local coordinate space and false otherwise.
\remarks If the FbxPose object is configured to hold BindPose data, this method will always return \c false.
```

<a id="sym-1815749"></a>

## FbxPose::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 184 · prototype

```
int FbxPose::Find(const FbxNameHandler & pNodeName,char pCompareWhat=eAllNameComponents) const
```

Комментарий исходника

```
Look in the FbxPose object for the given node name.
\param pNodeName Name of the node we are looking for.
\param pCompareWhat Bitwise or of the following flags: INTIALNAME_COMPONENT, eCurrentNameComponent
\return -1 if the node is not in the list. Otherwise, the index of the corresponding FbxPoseInfo element.
```

<a id="sym-1815750"></a>

## FbxPose::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 190 · prototype

```
int FbxPose::Find(const FbxNode * pNode) const
```

Комментарий исходника

```
Look in the FbxPose object for the given node.
\param pNode the node we are looking for.
\return -1 if the node is not in the list. Otherwise, the index of the corresponding FbxPoseInfo element.
```

<a id="sym-1815751"></a>

## FbxPose::GetPosesContaining

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 207 · prototype

```
bool FbxPose::GetPosesContaining(FbxManager & pManager,FbxNode * pNode,PoseList & pPoseList,FbxArray<int> & pIndex)
```

Комментарий исходника

```
Get the list of Poses objects that contain the node with name pNodeName.
This method will look in all the poses of all the scenes.
\param pManager    The manager owning the poses and scenes.
\param pNode       The node being explored.
\param pPoseList   List of BindPoses/RestPoses that have the node.
\param pIndex      List of indices of the nodes in the corresponding poses lists.
\return \c true if the node belongs to at least one Pose (either a BindPose or a RestPose).
\remarks The pPoseList and pIndex are filled by this method.
 The elements of the returned list must not be deleted since they still belong to the scene.
```

<a id="sym-1815752"></a>

## FbxPose::GetPosesContaining

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 218 · prototype

```
bool FbxPose::GetPosesContaining(FbxScene * pScene,FbxNode * pNode,PoseList & pPoseList,FbxArray<int> & pIndex)
```

Комментарий исходника

```
Get the list of Poses objects that contain the node with name pNodeName.
\param pScene     Scene owning the poses.
\param pNode      The node being explored.
\param pPoseList  List of BindPoses/RestPoses that have the node.
\param pIndex     List of indices of the nodes in the corresponding poses lists.
\return \c true if the node belongs to at least one Pose (either a BindPose or a RestPose).
\remarks The pPoseList and pIndex are filled by this method.
 The elements of the returned list must not be deleted since they still belong to the scene.
```

<a id="sym-1815753"></a>

## FbxPose::GetBindPoseContaining

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 230 · prototype

```
bool FbxPose::GetBindPoseContaining(FbxManager & pManager,FbxNode * pNode,PoseList & pPoseList,FbxArray<int> & pIndex)
```

Комментарий исходника

```
Get the list of BindPose objects that contain the node with name pNodeName.
This method will look in all the bind poses of all the scenes.
\param pManager     The manager owning the poses.
\param pNode        The node being explored.
\param pPoseList    List of BindPoses that have the node.
\param pIndex       List of indices of the nodes in the corresponding bind poses lists.
\return \c true if the node belongs to at least one BindPose.
\remarks The pPoseList and pIndex are filled by this method.
 The elements of the returned list must not be deleted since they still belong to the scene.
```

<a id="sym-1815754"></a>

## FbxPose::GetBindPoseContaining

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 241 · prototype

```
bool FbxPose::GetBindPoseContaining(FbxScene * pScene,FbxNode * pNode,PoseList & pPoseList,FbxArray<int> & pIndex)
```

Комментарий исходника

```
Get the list of BindPose objects that contain the node with name pNodeName.
\param pScene       The scene owning the poses.
\param pNode        The node being explored.
\param pPoseList    List of BindPoses that have the node.
\param pIndex       List of indices of the nodes in the corresponding bind poses lists.
\return \c true if the node belongs to at least one BindPose.
\remarks The pPoseList and pIndex are filled by this method.
 The elements of the returned list must not be deleted since they still belong to the scene.
```

<a id="sym-1815755"></a>

## FbxPose::GetRestPoseContaining

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 253 · prototype

```
bool FbxPose::GetRestPoseContaining(FbxManager & pManager,FbxNode * pNode,PoseList & pPoseList,FbxArray<int> & pIndex)
```

Комментарий исходника

```
Get the list of RestPose objects that contain the node with name pNodeName.
This method will look in all the bind poses of all the scenes.
\param pManager     The manager owning the poses.
\param pNode        The node being explored.
\param pPoseList    List of RestPoses that have the node.
\param pIndex       List of indices of the nodes in the corresponding rest poses lists.
\return \c true if the node belongs to at least one RestPose.
\remarks The pPoseList and pIndex are filled by this method.
 The elements of the returned list must not be deleted since they still belong to the scene.
```

<a id="sym-1815756"></a>

## FbxPose::GetRestPoseContaining

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 264 · prototype

```
bool FbxPose::GetRestPoseContaining(FbxScene * pScene,FbxNode * pNode,PoseList & pPoseList,FbxArray<int> & pIndex)
```

Комментарий исходника

```
Get the list of RestPose objects that contain the node with name pNodeName.
\param pScene       The scene owning the poses.
\param pNode        The node being explored.
\param pPoseList    List of RestPoses that have the node.
\param pIndex       List of indices of the nodes in the corresponding rest poses lists.
\return \c true if the node belongs to at least one RestPose.
\remarks The pPoseList and pIndex are filled by this method.
 The elements of the returned list must not be deleted since they still belong to the scene.
```

<a id="sym-1815757"></a>

## FbxPose::IsValidBindPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 287 · prototype

```
bool FbxPose::IsValidBindPose(FbxNode * pRoot,double pMatrixCmpTolerance=0.0001,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check this BindPose and report an error if all the conditions to a valid bind pose are not
met. The conditions are:

\li a) We are a BindPose.
\li b) For every node in the bind pose, all their parent node are part of the bind pose.
\li c) All the deforming nodes are part of the bind pose.
\li d) All the parents of the deforming nodes are part of the bind pose.
\li e) Each deformer relative matrix correspond to the deformer Inv(bindMatrix) * deformed Geometry bindMatrix.

\param pRoot This node is used as the stop point when visiting the parents (cannot be NULL).		           
\param pMatrixCmpTolerance Tolerance value when comparing the matrices.
\param pStatus The FbxStatus object to hold error codes.
\return true if all the above conditions are met and false otherwise.
\remarks 
a) If pRoot node is not defined in the BindPose it must not have a Geometry or Skeleton attribute and its
transform must be an Identity.
\remarks
b) If the returned value is false, querying for the error will return the reason of the failure.
As soon as one of the above conditions is not met, this method return ignoring any subsequent errors.
Run the IsBindPoseVerbose if more details are needed.
```

<a id="sym-1815758"></a>

## FbxPose::IsValidBindPoseVerbose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 303 · prototype

```
bool FbxPose::IsValidBindPoseVerbose(FbxNode * pRoot,NodeList & pMissingAncestors,NodeList & pMissingDeformers,NodeList & pMissingDeformersAncestors,NodeList & pWrongMatrices,double pMatrixCmpTolerance=0.0001,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Same as IsValidBindPose() but slower because it will not stop as soon as a failure occurs. Instead,
keeps running to accumulate the faulty nodes (stored in the appropriate array). It is then up to the
caller to fill the UserNotification if desired.

\param pRoot This node is used as the stop point when visiting the parents (cannot be NULL).
\param pMissingAncestors Each ancestor missing from the BindPose is added to this list.
\param pMissingDeformers Each deformer missing from the BindPose is added to this list.
\param pMissingDeformersAncestors Each deformer ancestors missing from the BindPose is added to this list.
\param pWrongMatrices Nodes that yield to a wrong matrix comparisons are added to this list.
\param pMatrixCmpTolerance Tolerance value when comparing the matrices.
\param pStatus The FbxStatus object to hold error codes.
\remarks If pRoot node is not defined in the BindPose it must not have a Geometry or Skeleton attribute and its
         transform must be an Identity.
```

<a id="sym-1815759"></a>

## FbxPose::IsValidBindPoseVerbose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 316 · prototype

```
bool FbxPose::IsValidBindPoseVerbose(FbxNode * pRoot,FbxUserNotification * pUserNotification,double pMatrixCmpTolerance=0.0001,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Same as IsValidBindPose() but slower because it will not stop as soon as a failure occurs. Instead,
keeps running to accumulate the faulty nodes and send them directly to the UserNotification.

\param pRoot This node is used as the stop point when visiting the parents (cannot be NULL).
\param pUserNotification Pointer to the user notification where the messages will be accumulated.
\param pMatrixCmpTolerance Tolerance value when comparing the matrices.
\param pStatus The FbxStatus object to hold error codes.
\remarks If the pUserNotification parameter is NULL, this method will call IsValidBindPose().
\remarks If pRoot node is not defined in the BindPose it must not have a Geometry or Skeleton attribute and its
         transform must be an Identity.
```

<a id="sym-1815760"></a>

## FbxPose::SetMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 324 · prototype

```
bool FbxPose::SetMatrix(int pIndex,const FbxMatrix & pMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815761"></a>

## FbxPose::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 327 · prototype

```
void FbxPose::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815762"></a>

## FbxPose::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 328 · prototype

```
void FbxPose::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815763"></a>

## FbxPose::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 329 · prototype

```
void FbxPose::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815764"></a>

## FbxPose::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 331 · prototype

```
FbxObject & FbxPose::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815765"></a>

## FbxPose::GetTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 332 · prototype

```
const char * FbxPose::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815766"></a>

## FbxPose::ValidateParams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 336 · prototype

```
bool FbxPose::ValidateParams(const FbxNode * pNode,const FbxMatrix & pMatrix,int & pPos)
```

Комментарий исходника

```
Returns false if pNode is already inserted in the list and the current matrix is different from the stored one. Also, if this pose is a rest pose, check if
pNode belongs to other BindPoses (accessed through the scene pointer). pPos will contains the index of the FbxPoseInfo if the parameters are already stored in this object.
```

<a id="sym-1815767"></a>

## FbxPose::LocalValidateParams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 338 · prototype

```
bool FbxPose::LocalValidateParams(const FbxNode * pNode,const FbxMatrix & pMatrix,int & pPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815768"></a>

## FbxPose::GetSpecificPoseContaining

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 339 · prototype

```
bool FbxPose::GetSpecificPoseContaining(int poseType,FbxScene * pScene,FbxNode * pNode,PoseList & pPoseList,FbxArray<int> & pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815769"></a>

## FbxPose::GetItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 342 · prototype

```
FbxPoseInfo * FbxPose::GetItem(int pIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815770"></a>

## FbxPose::UpdatePosInfoList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 343 · prototype

```
void FbxPose::UpdatePosInfoList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815771"></a>

## FbxPose::IsValidBindPoseCommon

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxpose.h, строка 344 · prototype

```
bool FbxPose::IsValidBindPoseCommon(FbxNode * pRoot,NodeList * pMissingAncestors,NodeList * pMissingDeformers,NodeList * pMissingDeformersAncestors,NodeList * pWrongMatrices,FbxStatus * pStatus,double pMatrixCmpTolerance=0.0001)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815772"></a>

## FbxSceneReference::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxreference.h, строка 27 · prototype

```
FbxSceneReference::FBXSDK_OBJECT_DECLARE(FbxSceneReference,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815773"></a>

## FbxSceneReference::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxreference.h, строка 67 · prototype

```
void FbxSceneReference::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815774"></a>

## FbxScene::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 63 · prototype

```
FbxScene::FBXSDK_OBJECT_DECLARE(FbxScene,FbxDocument)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815775"></a>

## FbxScene::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 69 · prototype

```
void FbxScene::Clear()
```

Комментарий исходника

```
! \name Scene Management
@{
! Clear the scene content by deleting the node tree below the root node and restoring default settings.
```

<a id="sym-1815776"></a>

## FbxScene::GetRootNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 74 · prototype

```
FbxNode * FbxScene::GetRootNode() const
```

Комментарий исходника

```
Get the root node of the scene.
\return Pointer to the root node.
\remarks This node is not saved. Do not use it to apply a global transformation to the node hierarchy. If a global transformation must be applied, insert a new node below this one.
```

<a id="sym-1815777"></a>

## FbxScene::FillTextureArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 81 · prototype

```
void FbxScene::FillTextureArray(FbxArray<FbxTexture * > & pTextureArray)
```

Комментарий исходника

```
Clear, then fill, a texture array with all existing textures included in the scene.
\param pTextureArray An array of texture pointers.
```

<a id="sym-1815778"></a>

## FbxScene::FillMaterialArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 85 · prototype

```
void FbxScene::FillMaterialArray(FbxArray<FbxSurfaceMaterial * > & pMaterialArray)
```

Комментарий исходника

```
Clear, then fill, a material array with all existing materials included in the scene.
\param pMaterialArray An array of material pointers.
```

<a id="sym-1815779"></a>

## FbxScene::GetGenericNodeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 92 · prototype

```
int FbxScene::GetGenericNodeCount() const
```

Комментарий исходника

```
Get number of generic nodes in the scene.
\return Number of Generic Nodes in this scene.
```

<a id="sym-1815780"></a>

## FbxScene::GetGenericNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 98 · prototype

```
FbxGenericNode * FbxScene::GetGenericNode(int pIndex)
```

Комментарий исходника

```
Get generic node at given index.
\param pIndex Position in the list of the generic nodes.
\return Pointer to the generic node or \c NULL if the index is out of bounds.
```

<a id="sym-1815781"></a>

## FbxScene::GetGenericNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 104 · prototype

```
FbxGenericNode * FbxScene::GetGenericNode(const char * pName)
```

Комментарий исходника

```
Access a generic node from its name.
  \param pName Name of the generic node.
  \return found generic node
```

<a id="sym-1815782"></a>

## FbxScene::AddGenericNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 109 · prototype

```
bool FbxScene::AddGenericNode(FbxGenericNode * pGenericNode)
```

Комментарий исходника

```
Add a generic node to this scene.
\param pGenericNode Pointer to the generic node to be added.
\return If the passed parameter is \c NULL, this method will return \c false, otherwise \c true.
```

<a id="sym-1815783"></a>

## FbxScene::RemoveGenericNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 115 · prototype

```
bool FbxScene::RemoveGenericNode(FbxGenericNode * pGenericNode)
```

Комментарий исходника

```
Remove the generic node from this scene.
\param pGenericNode Pointer to the generic node to be removed.
\return If the passed parameter is \c NULL, this method will return \c false, otherwise \c true.
\remarks The pointed object is not referenced by the scene anymore but is not deleted.
```

<a id="sym-1815784"></a>

## FbxScene::GetCharacterCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 123 · prototype

```
int FbxScene::GetCharacterCount() const
```

Комментарий исходника

```
Get number of characters.
\return Number of characters in this scene.
```

<a id="sym-1815785"></a>

## FbxScene::GetCharacter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 128 · prototype

```
FbxCharacter * FbxScene::GetCharacter(int pIndex)
```

Комментарий исходника

```
Get character at given index.
\param pIndex Position in the list of the characters.
\return Pointer to the character or \c NULL if index is out of bounds.
```

<a id="sym-1815786"></a>

## FbxScene::CreateCharacter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 133 · prototype

```
int FbxScene::CreateCharacter(const char * pName)
```

Комментарий исходника

```
Create a new character.
\param pName Name given to character.
\return Index of the created character.
```

<a id="sym-1815787"></a>

## FbxScene::DestroyCharacter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 137 · prototype

```
void FbxScene::DestroyCharacter(int pIndex)
```

Комментарий исходника

```
Destroy character.
\param pIndex Specify which character to destroy.
```

<a id="sym-1815788"></a>

## FbxScene::GetControlSetPlugCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 144 · prototype

```
int FbxScene::GetControlSetPlugCount() const
```

Комментарий исходника

```
Get number of ControlSetPlugs.
\return Number of ControlSet plugs in this scene.
```

<a id="sym-1815789"></a>

## FbxScene::GetControlSetPlug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 149 · prototype

```
FbxControlSetPlug * FbxScene::GetControlSetPlug(int pIndex)
```

Комментарий исходника

```
Get ControlSetPlug at given index.
\param pIndex Position in the list of the ControlSetPlug
\return Pointer to ControlSetPlug or \c NULL if index is out of bounds.
```

<a id="sym-1815790"></a>

## FbxScene::CreateControlSetPlug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 154 · prototype

```
int FbxScene::CreateControlSetPlug(const char * pName)
```

Комментарий исходника

```
Create a new ControlSetPlug.
\param pName Name given to ControlSetPlug.
\return Index of created ControlSetPlug.
```

<a id="sym-1815791"></a>

## FbxScene::DestroyControlSetPlug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 158 · prototype

```
void FbxScene::DestroyControlSetPlug(int pIndex)
```

Комментарий исходника

```
Destroy ControlSetPlug.
\param pIndex Specify which ControlSetPlug to destroy.
```

<a id="sym-1815792"></a>

## FbxScene::GetCharacterPoseCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 166 · prototype

```
int FbxScene::GetCharacterPoseCount() const
```

Комментарий исходника

```
Get number of character poses.
\return Number of character poses in this scene.
\remarks Character Poses and Poses are two distinct entities having their own lists.
```

<a id="sym-1815793"></a>

## FbxScene::GetCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 171 · prototype

```
FbxCharacterPose * FbxScene::GetCharacterPose(int pIndex)
```

Комментарий исходника

```
Get character pose at given index.
\param pIndex Position in the list of character poses.
\return Pointer to the character pose or \c NULL if index is out of bounds.
```

<a id="sym-1815794"></a>

## FbxScene::CreateCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 176 · prototype

```
int FbxScene::CreateCharacterPose(const char * pName)
```

Комментарий исходника

```
Create a new character pose.
\param pName Name given to character pose.
\return Index of created character pose.
```

<a id="sym-1815795"></a>

## FbxScene::DestroyCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 180 · prototype

```
void FbxScene::DestroyCharacterPose(int pIndex)
```

Комментарий исходника

```
Destroy character pose.
\param pIndex Specify which character pose to destroy.
```

<a id="sym-1815796"></a>

## FbxScene::GetPoseCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 188 · prototype

```
int FbxScene::GetPoseCount() const
```

Комментарий исходника

```
Get number of poses.
\return Number of poses in the scene.
\remarks Poses and Character Poses are two distinct entities having their own lists.
```

<a id="sym-1815797"></a>

## FbxScene::GetPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 193 · prototype

```
FbxPose * FbxScene::GetPose(int pIndex)
```

Комментарий исходника

```
Get pose at given index.
\param pIndex Position in the list of poses.
\return Pointer to the pose or \c NULL if index is out of bounds.
```

<a id="sym-1815798"></a>

## FbxScene::AddPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 198 · prototype

```
bool FbxScene::AddPose(FbxPose * pPose)
```

Комментарий исходника

```
Add a pose to this scene.
\param pPose The pose (for example: bind pose, rest pose) to be added to the scene.
\return If the pose is correctly added to the scene, return \c true. Otherwise, if the pose is already in the scene, return \c false.
```

<a id="sym-1815799"></a>

## FbxScene::RemovePose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 203 · prototype

```
bool FbxScene::RemovePose(FbxPose * pPose)
```

Комментарий исходника

```
Remove the specified pose from the scene.
\param pPose The pose (for example: bind pose, rest pose) to be removed from the scene.
\return If the pose was successfully removed from the scene, return \c true. Otherwise, if the pose could not be found return \c false.
```

<a id="sym-1815800"></a>

## FbxScene::RemovePose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 208 · prototype

```
bool FbxScene::RemovePose(int pIndex)
```

Комментарий исходника

```
Remove the pose at the given index from the scene.
\param pIndex Index of the pose to be removed.
\return If the pose was successfully removed from the scene, return \c true. Otherwise, if the pose could not be found return \c false.
```

<a id="sym-1815801"></a>

## FbxScene::GetSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 215 · function

```
FbxDocumentInfo * FbxScene::GetSceneInfo()
```

Возвращает результат GetDocumentInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает GetDocumentInfo()
```

<a id="sym-1815802"></a>

## FbxScene::SetSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 219 · function

```
void FbxScene::SetSceneInfo(FbxDocumentInfo * pSceneInfo)
```

Передаёт управление SetDocumentInfo с аргументами pSceneInfo. Сам вызов записан как отдельная инструкция.

AST · строки 219–219

```
219 Вызывает SetDocumentInfo(pSceneInfo)
```

<a id="sym-1815803"></a>

## FbxScene::GetGlobalSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 226 · prototype

```
FbxGlobalSettings & FbxScene::GetGlobalSettings()
```

Комментарий исходника

```
Access global settings.
\return Reference to the Global Settings.
```

<a id="sym-1815804"></a>

## FbxScene::GetGlobalSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 230 · prototype

```
const FbxGlobalSettings & FbxScene::GetGlobalSettings() const
```

Комментарий исходника

```
Const access to global settings.
\return Const reference to the Global Settings.
```

<a id="sym-1815805"></a>

## FbxScene::SetCurrentAnimationStack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 250 · prototype

```
void FbxScene::SetCurrentAnimationStack(FbxAnimStack * pAnimStack)
```

Комментарий исходника

```
Set the current animation stack context used by the animation evaluator.
\param pAnimStack The animation stack to set as current.
\remark Changing the current animation stack will also cause the animation evaluator to reset its state.
```

<a id="sym-1815806"></a>

## FbxScene::GetCurrentAnimationStack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 254 · prototype

```
FbxAnimStack * FbxScene::GetCurrentAnimationStack()
```

Комментарий исходника

```
Retrieve the current animation stack.
\return the current animation stack. If none were set previously, the default one will be returned if it exists.
```

<a id="sym-1815807"></a>

## FbxScene::SetAnimationEvaluator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 258 · prototype

```
void FbxScene::SetAnimationEvaluator(FbxAnimEvaluator * pEvaluator)
```

Комментарий исходника

```
Set the global evaluator used by this scene evaluation engine.
\param pEvaluator The evaluator to be used for evaluation processing of this scene.
```

<a id="sym-1815808"></a>

## FbxScene::GetAnimationEvaluator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 263 · prototype

```
FbxAnimEvaluator * FbxScene::GetAnimationEvaluator()
```

Комментарий исходника

```
Get the global evaluator used by this scene evaluation engine.
If no evaluator were previously set, this function will return either the first evaluator found attached to this scene, or a new default evaluator.
\return The evaluator to be used for evaluation processing of this scene.
```

<a id="sym-1815809"></a>

## FbxScene::FillPoseArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 268 · prototype

```
void FbxScene::FillPoseArray(FbxArray<FbxPose * > & pPoseArray)
```

Комментарий исходника

```
Clear then fill a pose array with all existing pose included in the scene.
\param pPoseArray An array of pose pointers.
```

<a id="sym-1815810"></a>

## FbxScene::GetMaterialCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 274 · prototype

```
int FbxScene::GetMaterialCount() const
```

Комментарий исходника

```
Get number of materials.
\return Number of materials in this scene.
```

<a id="sym-1815811"></a>

## FbxScene::GetMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 280 · prototype

```
FbxSurfaceMaterial * FbxScene::GetMaterial(int pIndex)
```

Комментарий исходника

```
Get the material at the given index.
\param pIndex Position in the list of materials.
\return Pointer to the material or \c NULL if the index is out of bounds.
\remarks pIndex must be between 0 and GetMaterialCount().
```

<a id="sym-1815812"></a>

## FbxScene::GetMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 285 · prototype

```
FbxSurfaceMaterial * FbxScene::GetMaterial(const char * pName)
```

Комментарий исходника

```
Get the material by its name.
\param pName Name of the material.
\return Pointer to the material or \c NULL if not found.
```

<a id="sym-1815813"></a>

## FbxScene::AddMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 290 · prototype

```
bool FbxScene::AddMaterial(FbxSurfaceMaterial * pMaterial)
```

Комментарий исходника

```
Add the material to this scene.
\param pMaterial Pointer to the material to be added.
\return true on successful addition.
```

<a id="sym-1815814"></a>

## FbxScene::RemoveMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 295 · prototype

```
bool FbxScene::RemoveMaterial(FbxSurfaceMaterial * pMaterial)
```

Комментарий исходника

```
Remove the material from this scene.
\param pMaterial Pointer to the material to be removed.
\return true on successful removal.
```

<a id="sym-1815815"></a>

## FbxScene::GetTextureCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 308 · prototype

```
int FbxScene::GetTextureCount() const
```

Комментарий исходника

```
Get number of textures (type FbxTexture).
\return Number of textures in this scene. Includes types FbxFileTexture, FbxLayeredTexture and FbxProceduralTexture.
\remarks To get the number of textures of a specific type, use GetSrcCount(). For example:
\code
int lNbFileTextures = lScene->GetSrcObjectCount<FbxFileTexture>();
int lNbLayeredTextures = lScene->GetSrcObjectCount<FbxLayeredTexture>();
int lNbProceduralTextures = lScene->GetSrcObjectCount<FbxProceduralTexture>();
\endcode
```

<a id="sym-1815816"></a>

## FbxScene::GetTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 319 · prototype

```
FbxTexture * FbxScene::GetTexture(int pIndex)
```

Комментарий исходника

```
Get the texture at the given index. pIndex must be between 0 and GetTextureCount().
\param pIndex Position in the list of textures.
\return Pointer to the texture or \c NULL if the index is out of bounds.
\remarks To get the texture of a specific texture type, use GetSrcObject(). For example:
\code
FbxFileTexture* lFileTexture = lScene->GetSrcObject<FbxFileTexture>(i);
FbxLayeredTexture* lLayeredTexture = lScene->GetSrcObject<FbxLayeredTexture>(i);
FbxProceduralTexture* lProceduralTexture = lScene->GetSrcObject<FbxProceduralTexture>(i);
\endcode
```

<a id="sym-1815817"></a>

## FbxScene::GetTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 324 · prototype

```
FbxTexture * FbxScene::GetTexture(const char * pName)
```

Комментарий исходника

```
Get the texture by its name.
\param pName Name of the texture.
\return Pointer to the texture or \c NULL if not found.
```

<a id="sym-1815818"></a>

## FbxScene::AddTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 329 · prototype

```
bool FbxScene::AddTexture(FbxTexture * pTexture)
```

Комментарий исходника

```
Add the texture to this scene.
\param pTexture Pointer to the texture to be added.
\return \c true on successful addition.
```

<a id="sym-1815819"></a>

## FbxScene::RemoveTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 334 · prototype

```
bool FbxScene::RemoveTexture(FbxTexture * pTexture)
```

Комментарий исходника

```
Remove the texture from this scene.
\param pTexture Pointer to the texture to be removed.
\return \c true on successful removal.
```

<a id="sym-1815820"></a>

## FbxScene::GetNodeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 341 · prototype

```
int FbxScene::GetNodeCount() const
```

Комментарий исходника

```
Get number of nodes.
\return Number of nodes in this scene.
```

<a id="sym-1815821"></a>

## FbxScene::GetNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 347 · prototype

```
FbxNode * FbxScene::GetNode(int pIndex)
```

Комментарий исходника

```
Get the node at the given index.
\param pIndex Position in the list of nodes.
\return Pointer to the node or \c NULL if the index is out of bounds.
\remarks pIndex must be between 0 and GetNodeCount().
```

<a id="sym-1815822"></a>

## FbxScene::AddNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 352 · prototype

```
bool FbxScene::AddNode(FbxNode * pNode)
```

Комментарий исходника

```
Add the node to this scene.
\param pNode Pointer to the node to be added.
\return true on successful addition.
```

<a id="sym-1815823"></a>

## FbxScene::RemoveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 357 · prototype

```
bool FbxScene::RemoveNode(FbxNode * pNode)
```

Комментарий исходника

```
Remove the node from this scene.
\param pNode Pointer to the node to be removed.
\return true on successful removal.
```

<a id="sym-1815824"></a>

## FbxScene::GetCurveOnSurfaceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 362 · prototype

```
int FbxScene::GetCurveOnSurfaceCount()
```

Комментарий исходника

```
Helper method for determining the number of nodes that have curves on surface attributes in the scene. Since the curve-on-surface
nodes are connected to nurbs geometry and not any FbxNode in the scene, they won't normally be picked up in a graph traversal.
\return The number of curve-on-surface nodes in the scene
```

<a id="sym-1815825"></a>

## FbxScene::FindNodeByName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 367 · prototype

```
FbxNode * FbxScene::FindNodeByName(const FbxString & pName)
```

Комментарий исходника

```
Get the first node with this name.
\param pName Name of the node.
\return Pointer to the node, or \c NULL if node is not found.
```

<a id="sym-1815826"></a>

## FbxScene::GetGeometryCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 374 · prototype

```
int FbxScene::GetGeometryCount() const
```

Комментарий исходника

```
Get number of geometries.
\return Number of geometries in this scene.
```

<a id="sym-1815827"></a>

## FbxScene::GetGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 380 · prototype

```
FbxGeometry * FbxScene::GetGeometry(int pIndex)
```

Комментарий исходника

```
Get the geometry at the given index.
\param pIndex Position in the list of geometries.
\return Pointer to the geometry or \c NULL if the index is out of bounds.
\remarks pIndex must be between 0 and GetGeometryCount().
```

<a id="sym-1815828"></a>

## FbxScene::AddGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 385 · prototype

```
bool FbxScene::AddGeometry(FbxGeometry * pGeometry)
```

Комментарий исходника

```
Add the geometry to this scene.
\param pGeometry Pointer to the geometry to be added.
\return true on successful addition.
```

<a id="sym-1815829"></a>

## FbxScene::RemoveGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 390 · prototype

```
bool FbxScene::RemoveGeometry(FbxGeometry * pGeometry)
```

Комментарий исходника

```
Remove the geometry from this scene.
\param pGeometry Pointer to the geometry to be removed.
\return true on successful removal.
```

<a id="sym-1815830"></a>

## FbxScene::GetVideoCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 397 · prototype

```
int FbxScene::GetVideoCount() const
```

Комментарий исходника

```
Get number of videos.
\return Number of videos in this scene.
```

<a id="sym-1815831"></a>

## FbxScene::GetVideo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 403 · prototype

```
FbxVideo * FbxScene::GetVideo(int pIndex)
```

Комментарий исходника

```
Get the video at the given index.
\param pIndex Position in the list of videos.
\return Pointer to the video or \c NULL if the index is out of bounds.
\remarks pIndex must be between 0 and GetVideoCount().
```

<a id="sym-1815832"></a>

## FbxScene::AddVideo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 408 · prototype

```
bool FbxScene::AddVideo(FbxVideo * pVideo)
```

Комментарий исходника

```
Add the video to this scene.
\param pVideo Pointer to the video to be added.
\return true on successful addition.
```

<a id="sym-1815833"></a>

## FbxScene::RemoveVideo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 413 · prototype

```
bool FbxScene::RemoveVideo(FbxVideo * pVideo)
```

Комментарий исходника

```
Remove the video from this scene.
\param pVideo Pointer to the video to be removed.
\return true on successful removal.
```

<a id="sym-1815834"></a>

## FbxScene::SyncShowPropertyForInstance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 423 · prototype

```
void FbxScene::SyncShowPropertyForInstance()
```

Комментарий исходника

```
Synchronize all the Show properties of node instances.
Walks all the node attributes defined in the scene and synchronize the Show property of all the nodes that reference the node attribute so that they all contain the same value.
This method should be called after the FBX scene is completely created, typically right after the calls to the FbxImporter::Import() or just before the calls to the FbxExporter::Export().
\remarks Applications only need to call this method if their interpretation of the Show property implies that setting the Show state on one instance affect all of them.
\see FbxNode::Visibility property, FbxNode::Show property
```

<a id="sym-1815835"></a>

## FbxScene::ComputeBoundingBoxMinMaxCenter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 433 · prototype

```
bool FbxScene::ComputeBoundingBoxMinMaxCenter(FbxVector4 & pBBoxMin,FbxVector4 & pBBoxMax,FbxVector4 & pBBoxCenter,bool pSelected=false,const FbxTime & pTime=FBXSDK_TIME_INFINITE)
```

Комментарий исходника

```
Compute the bounding box and its center for all (or selected) nodes.
\param pBBoxMin The minimum value of the bounding box upon successful return.
\param pBBoxMax The maximum value of the bounding box upon successful return.
\param pBBoxCenter The center value of the bounding box upon successful return.
\param pSelected If \c true, only take into account selected geometry, otherwise take all geometry into account.
\param pTime If different from FBXSDK_TIME_INFINITE, time used to compute the bounding box for deformed geometry.
\return \c true if successful, otherwise \c false.
\remark If geometry have been unloaded from memory, their bounding box cannot be calculated and will use any value set previously.
```

<a id="sym-1815836"></a>

## FbxScene::ConvertNurbsSurfaceToNurbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 440 · prototype

```
void FbxScene::ConvertNurbsSurfaceToNurbs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815837"></a>

## FbxScene::ConvertMeshNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 441 · prototype

```
void FbxScene::ConvertMeshNormals()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815838"></a>

## FbxScene::ConvertNurbsCurvesToNulls

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 442 · prototype

```
void FbxScene::ConvertNurbsCurvesToNulls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815839"></a>

## FbxScene::ConnectTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 443 · prototype

```
void FbxScene::ConnectTextures()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815840"></a>

## FbxScene::BuildTextureLayersDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 444 · prototype

```
void FbxScene::BuildTextureLayersDirectArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815841"></a>

## FbxScene::FixInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 445 · prototype

```
void FbxScene::FixInheritType(FbxNode * pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815842"></a>

## FbxScene::UpdateScaleCompensate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 447 · prototype

```
void FbxScene::UpdateScaleCompensate(FbxNode * pNode,FbxIOSettings & pIOS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815843"></a>

## FbxScene::ConvertAttributeTypeToClassID

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 449 · prototype

```
FbxClassId FbxScene::ConvertAttributeTypeToClassID(FbxNodeAttribute::EType pAttributeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815844"></a>

## FbxScene::GlobalLightSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 453 · function

```
FbxGlobalLightSettings & FbxScene::GlobalLightSettings()
```

Границы Ctags · строки 453–453

```
453 Возвращает *mGlobalLightSettings
```

<a id="sym-1815845"></a>

## FbxScene::GlobalCameraSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 454 · function

```
FbxGlobalCameraSettings & FbxScene::GlobalCameraSettings()
```

Границы Ctags · строки 454–454

```
454 Возвращает *mGlobalCameraSettings
```

<a id="sym-1815846"></a>

## FbxScene::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 457 · prototype

```
FbxObject * FbxScene::Clone(FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL) const
```

Комментарий исходника

```
Clone this scene object (and everything else it contains if clone type is eDeepClone)
```

<a id="sym-1815847"></a>

## FbxScene::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 458 · prototype

```
FbxObject & FbxScene::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815848"></a>

## FbxScene::ConnectMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 460 · prototype

```
void FbxScene::ConnectMaterials()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815849"></a>

## FbxScene::BuildMaterialLayersDirectArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 462 · prototype

```
void FbxScene::BuildMaterialLayersDirectArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815850"></a>

## FbxScene::ReindexMaterialConnections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 463 · prototype

```
void FbxScene::ReindexMaterialConnections()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815851"></a>

## FbxScene::AddTakeTimeWarpSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 465 · prototype

```
FbxMultiMap * FbxScene::AddTakeTimeWarpSet(const char * pTakeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815852"></a>

## FbxScene::GetTakeTimeWarpSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 466 · prototype

```
FbxMultiMap * FbxScene::GetTakeTimeWarpSet(const char * pTakeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815853"></a>

## FbxScene::ForceKill

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 471 · prototype

```
void FbxScene::ForceKill()
```

Комментарий исходника

```
This function will destroy the scene (and all the objects directly connected to it) without sending
the Connect notifications nor trying to disconnect the objects first. This is a bypass of the intended
workflow and should be used with care.
```

<a id="sym-1815854"></a>

## FbxScene::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 474 · prototype

```
void FbxScene::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815855"></a>

## FbxScene::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 475 · prototype

```
void FbxScene::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815856"></a>

## FbxScene::ConnectTextureLayerElement

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 477 · prototype

```
void FbxScene::ConnectTextureLayerElement(FbxLayerContainer * pLayerContainer,FbxLayerElement::EType pLayerType,FbxNode * pParentNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815857"></a>

## FbxScene::BuildTextureLayersDirectArrayForLayerType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxscene.h, строка 478 · prototype

```
void FbxScene::BuildTextureLayersDirectArrayForLayerType(FbxLayerContainer * pLayerContainer,FbxLayerElement::EType pLayerType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815858"></a>

## FbxSelectionNode::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionnode.h, строка 29 · prototype

```
FbxSelectionNode::FBXSDK_OBJECT_DECLARE(FbxSelectionNode,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815859"></a>

## FbxSelectionNode::SetSelectionObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionnode.h, строка 53 · prototype

```
bool FbxSelectionNode::SetSelectionObject(FbxObject * pObject)
```

Комментарий исходника

```
Set an object whose components or itself is contained in the SelectionNode.
\param pObject      The object whose components or itself is contained in the SelectionNode. 
\return \c true if the object is set successfully. \c false otherwise.
\remarks It is possible a SDK user will try to set multiple objects to one SelectionNode, but only the last one will be kept.
```

<a id="sym-1815860"></a>

## FbxSelectionNode::GetSelectionObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionnode.h, строка 58 · prototype

```
FbxObject * FbxSelectionNode::GetSelectionObject() const
```

Комментарий исходника

```
Get the object whose components or itself or both are contained in the SelectionNode.
\return The object whose components or itself or both are contained in the SelectionNode.
```

<a id="sym-1815861"></a>

## FbxSelectionNode::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionnode.h, строка 65 · prototype

```
bool FbxSelectionNode::IsValid() const
```

Комментарий исходника

```
To detect if the SelectionNode is valid.
 \return \c true if this is a valid SelectionNode. \c false otherwise.
 \remarks SelectionNode is valid if selection object is set.
  SelectionNode is not valid if no selection object is set.
```

<a id="sym-1815862"></a>

## FbxSelectionNode::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionnode.h, строка 92 · prototype

```
void FbxSelectionNode::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815863"></a>

## FbxSelectionNode::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionnode.h, строка 93 · prototype

```
bool FbxSelectionNode::ConnectNotify(FbxConnectEvent const & pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815864"></a>

## FbxSelectionSet::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionset.h, строка 32 · prototype

```
FbxSelectionSet::FBXSDK_OBJECT_DECLARE(FbxSelectionSet,FbxCollection)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815865"></a>

## FbxSelectionSet::GetFaceSelection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionset.h, строка 50 · prototype

```
void FbxSelectionSet::GetFaceSelection(FbxObject * pObj,FbxArray<int> & pPolygonIndexArray) const
```

Комментарий исходника

```
Get the selected faces of a specified object. 
   \param pObj                The specified object.
   \param pPolygonIndexArray  The array to take the indices of the selected faces.
   \remarks                   The indices of selected faces will be put in pPolygonIndexArray.
```

<a id="sym-1815866"></a>

## FbxSelectionSet::GetEdgeSelection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionset.h, строка 57 · prototype

```
void FbxSelectionSet::GetEdgeSelection(FbxObject * pObj,FbxArray<int> & pEdgeIndexArray) const
```

Комментарий исходника

```
Get the selected edges of a specified object. 
   \param pObj                The specified object.
   \param pEdgeIndexArray     The array to take the indices of the selected edges.
   \remarks                   The indices of selected face will be put in pEdgeIndexArray.
```

<a id="sym-1815867"></a>

## FbxSelectionSet::GetVertexSelection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionset.h, строка 64 · prototype

```
void FbxSelectionSet::GetVertexSelection(FbxObject * pObj,FbxArray<int> & pVertexIndexArray) const
```

Комментарий исходника

```
Get the selected vertices of a specified object. 
   \param pObj                The specified object.
   \param pVertexIndexArray   The array to take the indices of the selected vertices.
   \remarks                   The indices of selected face will be put in pVertexIndexArray.
```

<a id="sym-1815868"></a>

## FbxSelectionSet::GetSelectionNodesAndDirectObjects

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionset.h, строка 72 · prototype

```
void FbxSelectionSet::GetSelectionNodesAndDirectObjects(FbxArray<FbxSelectionNode * > & pSelectionNodeList,FbxArray<FbxObject * > & pDirectObjectList) const
```

Комментарий исходника

```
Get list of two types of member in the selection set: SelectionNodes and Directly contained objects.
   \param pSelectionNodeList  The array to take selection nodes of the selection set.
   \param pDirectObjectList   The array to take directly contained objects of the selection set.
   \remarks There might be two types members for a selection set: selection node and directly contained object.
   They will be listed in pSelectionNodeList and pDirectObjectList separately.
```

<a id="sym-1815869"></a>

## FbxSelectionSet::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxselectionset.h, строка 81 · prototype

```
void FbxSelectionSet::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815870"></a>

## FbxTakeInfo::FbxTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxtakeinfo.h, строка 62 · prototype

```
FbxTakeInfo::FbxTakeInfo()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1815871"></a>

## FbxTakeInfo::~FbxTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxtakeinfo.h, строка 66 · prototype

```
FbxTakeInfo::~FbxTakeInfo()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1815872"></a>

## FbxTakeInfo::FbxTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxtakeinfo.h, строка 71 · prototype

```
FbxTakeInfo::FbxTakeInfo(const FbxTakeInfo & pTakeInfo)
```

Комментарий исходника

```
Copy Constructor.
\param pTakeInfo        The take information to be copied.
```

<a id="sym-1815873"></a>

## FbxTakeInfo::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxtakeinfo.h, строка 76 · prototype

```
FbxTakeInfo & FbxTakeInfo::operator =(const FbxTakeInfo & pTakeInfo)
```

Комментарий исходника

```
Assignment operator.
\param pTakeInfo        The take information to be assigned. .
```

<a id="sym-1815874"></a>

## FbxTakeInfo::CopyLayers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxtakeinfo.h, строка 130 · prototype

```
void FbxTakeInfo::CopyLayers(const FbxTakeInfo & pTakeInfo)
```

Комментарий исходника

```
Copies the layer information from the take information.
\param pTakeInfo          The take information to be copied.
```

<a id="sym-1815875"></a>

## FbxThumbnail::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 29 · prototype

```
FbxThumbnail::FBXSDK_OBJECT_DECLARE(FbxThumbnail,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815876"></a>

## FbxThumbnail::SetDataFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 56 · prototype

```
void FbxThumbnail::SetDataFormat(EDataFormat pDataFormat)
```

Комментарий исходника

```
Set the data format.
\param pDataFormat Data format identifier.
```

<a id="sym-1815877"></a>

## FbxThumbnail::GetDataFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 61 · prototype

```
EDataFormat FbxThumbnail::GetDataFormat() const
```

Комментарий исходника

```
Get the data format.
\return Data format identifier for the thumbnail.
```

<a id="sym-1815878"></a>

## FbxThumbnail::SetSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 81 · prototype

```
void FbxThumbnail::SetSize(EImageSize pImageSize)
```

Комментарий исходника

```
Set the thumbnail dimensions.
\param pImageSize Image size identifier.
```

<a id="sym-1815879"></a>

## FbxThumbnail::GetSize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 86 · prototype

```
EImageSize FbxThumbnail::GetSize() const
```

Комментарий исходника

```
Get the thumbnail dimensions.
\return Image size identifier.
```

<a id="sym-1815880"></a>

## FbxThumbnail::GetSizeInBytes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 91 · prototype

```
unsigned long FbxThumbnail::GetSizeInBytes() const
```

Комментарий исходника

```
Get the thumbnail dimensions in bytes.
\return Thumbnail size in bytes.
```

<a id="sym-1815881"></a>

## FbxThumbnail::SetThumbnailImage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 115 · prototype

```
bool FbxThumbnail::SetThumbnailImage(const FbxUChar * pImage)
```

Комментарий исходника

```
Fill the thumbnail image.
\param pImage Pointer to the image data. A copy
of the image data will be made.
\remarks This pointer must point to a buffer region
that is at least Width * Height * Component count
bytes long. This pointer points to the upper left
corner of the image.
\remarks You must set the data format and the dimensions
before calling this function. If the image size is set to eCustomSize
the CustomHeight and CustomWidth properties must be set before calling
this function.
\return \c true if the thumbnail properties were set
before calling this function. \c false otherwise.
```

<a id="sym-1815882"></a>

## FbxThumbnail::GetThumbnailImage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 121 · prototype

```
FbxUChar * FbxThumbnail::GetThumbnailImage() const
```

Комментарий исходника

```
Get the thumbnail image.
\return Pointer to the image data, or \c NULL if the
thumbnail is empty.
```

<a id="sym-1815883"></a>

## FbxThumbnail::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 129 · prototype

```
FbxObject & FbxThumbnail::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815884"></a>

## FbxThumbnail::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 132 · prototype

```
void FbxThumbnail::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815885"></a>

## FbxThumbnail::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 133 · prototype

```
void FbxThumbnail::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815886"></a>

## FbxThumbnail::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxthumbnail.h, строка 134 · prototype

```
void FbxThumbnail::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815887"></a>

## FbxVideo::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 27 · prototype

```
FbxVideo::FBXSDK_OBJECT_DECLARE(FbxVideo,FbxMediaClip)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815888"></a>

## FbxVideo::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 35 · prototype

```
void FbxVideo::Reset()
```

Комментарий исходника

```
@{
! Reset the video to default values.
```

<a id="sym-1815889"></a>

## FbxVideo::ImageTextureSetMipMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 45 · prototype

```
void FbxVideo::ImageTextureSetMipMap(bool pUseMipMap)
```

Комментарий исходника

```
Set the use of MipMap on the video.
\param pUseMipMap If \c true, use MipMap on the video.
```

<a id="sym-1815890"></a>

## FbxVideo::ImageTextureGetMipMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 50 · prototype

```
bool FbxVideo::ImageTextureGetMipMap() const
```

Комментарий исходника

```
Retrieve use MipMap state.
\return          MipMap flag state.
```

<a id="sym-1815891"></a>

## FbxVideo::SetFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 57 · prototype

```
bool FbxVideo::SetFileName(const char * pName)
```

Комментарий исходника

```
Specify the Video full filename.
\param pName     Video full filename.
\return          \c True,if update successfully, \c false otherwise.
\remarks         Update the texture filename if the connection exists.
```

<a id="sym-1815892"></a>

## FbxVideo::SetRelativeFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 64 · prototype

```
bool FbxVideo::SetRelativeFileName(const char * pName)
```

Комментарий исходника

```
Specify the Video relative filename.
\param pName     Video relative filename.
\return          \c True, if update successfully, \c false otherwise.
\remarks         Update the texture filename if the connection exists.
```

<a id="sym-1815893"></a>

## FbxVideo::SetImageSequence

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 80 · prototype

```
void FbxVideo::SetImageSequence(bool pImageSequence)
```

Комментарий исходника

```
Specify if this video object is holding the starting point of an image sequence.
\param pImageSequence If \c true, this object is holding an image sequence.
\remarks When this object is used as image sequence, the FBX SDK
         will automatically exclude it from the embedding mechanism.
```

<a id="sym-1815894"></a>

## FbxVideo::GetImageSequence

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 85 · prototype

```
bool FbxVideo::GetImageSequence() const
```

Комментарий исходника

```
Get the current state of the ImageSequence property.
\return          ImageSequence property value.
```

<a id="sym-1815895"></a>

## FbxVideo::SetImageSequenceOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 90 · prototype

```
void FbxVideo::SetImageSequenceOffset(int pOffset)
```

Комментарий исходника

```
Specify the frame offset to be applied to the image sequence.
\param pOffset The frame offset value.
```

<a id="sym-1815896"></a>

## FbxVideo::GetImageSequenceOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 95 · prototype

```
int FbxVideo::GetImageSequenceOffset() const
```

Комментарий исходника

```
Get the current value of the ImageSequenceOffset property.
\return			ImageSequenceOffset property value.
```

<a id="sym-1815897"></a>

## FbxVideo::GetFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 101 · prototype

```
double FbxVideo::GetFrameRate() const
```

Комментарий исходника

```
Retrieve the Frame rate of the video clip.
\return        Frame rate.
```

<a id="sym-1815898"></a>

## FbxVideo::GetLastFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 106 · prototype

```
int FbxVideo::GetLastFrame() const
```

Комментарий исходника

```
Retrieve the last frame of the video clip.
\return       Last frame number.
```

<a id="sym-1815899"></a>

## FbxVideo::GetWidth

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 111 · prototype

```
int FbxVideo::GetWidth() const
```

Комментарий исходника

```
Retrieve the clip width.
\return      Video image width.
```

<a id="sym-1815900"></a>

## FbxVideo::GetHeight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 116 · prototype

```
int FbxVideo::GetHeight() const
```

Комментарий исходника

```
Retrieve the clip height.
\return      Video image height.
```

<a id="sym-1815901"></a>

## FbxVideo::SetStartFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 123 · prototype

```
void FbxVideo::SetStartFrame(int pStartFrame)
```

Комментарий исходника

```
Set the start frame of the video clip.
\param pStartFrame     Start frame number.
\remarks               The parameter value is not checked. It is the responsibility
                       of the caller to deal with bad frame numbers.
```

<a id="sym-1815902"></a>

## FbxVideo::GetStartFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 128 · prototype

```
int FbxVideo::GetStartFrame() const
```

Комментарий исходника

```
Retrieve the start frame of the video clip.
\return     Start frame number.
```

<a id="sym-1815903"></a>

## FbxVideo::SetStopFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 135 · prototype

```
void FbxVideo::SetStopFrame(int pStopFrame)
```

Комментарий исходника

```
Set the stop frame of the video clip.
\param pStopFrame     Stop frame number.
\remarks              The parameter value is not checked. It is the responsibility
                      of the caller to deal with bad frame numbers.
```

<a id="sym-1815904"></a>

## FbxVideo::GetStopFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 140 · prototype

```
int FbxVideo::GetStopFrame() const
```

Комментарий исходника

```
Retrieve the stop frame of the video clip.
\return     Stop frame number.
```

<a id="sym-1815905"></a>

## FbxVideo::SetInterlaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 159 · prototype

```
void FbxVideo::SetInterlaceMode(EInterlaceMode pInterlaceMode)
```

Комментарий исходника

```
Set the Interlace mode.
\param pInterlaceMode     Interlace mode identifier.
```

<a id="sym-1815906"></a>

## FbxVideo::GetInterlaceMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 164 · prototype

```
EInterlaceMode FbxVideo::GetInterlaceMode() const
```

Комментарий исходника

```
Retrieve the Interlace mode.
\return     Interlace mode identifier.
```

<a id="sym-1815907"></a>

## FbxVideo::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 173 · prototype

```
void FbxVideo::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815908"></a>

## FbxVideo::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 174 · prototype

```
void FbxVideo::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815909"></a>

## FbxVideo::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 175 · prototype

```
bool FbxVideo::ConnectNotify(FbxConnectEvent const & pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815910"></a>

## FbxVideo::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 178 · prototype

```
FbxObject & FbxVideo::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815911"></a>

## FbxVideo::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 191 · prototype

```
void FbxVideo::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1815912"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/fbxvideo.h, строка 198 · function

```
EFbxType FbxTypeOf(const FbxVideo::EInterlaceMode &)
```

AST · строки 198–198

```
198 Возвращает eFbxEnum
```

<a id="sym-1815913"></a>

## FbxBlendShape::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 41 · prototype

```
FbxBlendShape::FBXSDK_OBJECT_DECLARE(FbxBlendShape,FbxDeformer)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815914"></a>

## FbxBlendShape::SetGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 51 · prototype

```
bool FbxBlendShape::SetGeometry(FbxGeometry * pGeometry)
```

Комментарий исходника

```
Set the geometry affected by this blend shape deformer.
\param pGeometry    Pointer to the geometry object to set.
\return             \c true on success, \c false otherwise.
\remarks            One blend shape deformer can only be used on one base geometry. 
                    So when SetGeometry is called, the pGeometry will replace the
                    current base geometry connected to this blend shape deformer.
```

<a id="sym-1815915"></a>

## FbxBlendShape::GetGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 56 · prototype

```
FbxGeometry * FbxBlendShape::GetGeometry()
```

Комментарий исходника

```
Get the geometry affected by this blend shape deformer.
\return             A pointer to the geometry if it is set or \c NULL if not set yet.
```

<a id="sym-1815916"></a>

## FbxBlendShape::AddBlendShapeChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 62 · prototype

```
bool FbxBlendShape::AddBlendShapeChannel(FbxBlendShapeChannel * pBlendShapeChannel)
```

Комментарий исходника

```
Add a blend shape channel.
\param pBlendShapeChannel      Pointer to the blend shape channel object to add.
\return                        \c true on success, \c false otherwise.
```

<a id="sym-1815917"></a>

## FbxBlendShape::RemoveBlendShapeChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 68 · prototype

```
FbxBlendShapeChannel * FbxBlendShape::RemoveBlendShapeChannel(FbxBlendShapeChannel * pBlendShapeChannel)
```

Комментарий исходника

```
Remove the given blend shape.
\param pBlendShapeChannel      Pointer to the blend shape channel to remove from this blend shape deformer.
\return                        Pointer to the blend shape channel or \c NULL if pBlendShapeChannel is not owned by this blend shape deformer.
```

<a id="sym-1815918"></a>

## FbxBlendShape::GetBlendShapeChannelCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 73 · prototype

```
int FbxBlendShape::GetBlendShapeChannelCount() const
```

Комментарий исходника

```
Get the number of blend shape channels.
\return                        Number of blend shape channels that have been added to this object.
```

<a id="sym-1815919"></a>

## FbxBlendShape::GetBlendShapeChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 79 · prototype

```
FbxBlendShapeChannel * FbxBlendShape::GetBlendShapeChannel(int pIndex)
```

Комментарий исходника

```
Get blend shape channel at given index.
\param pIndex                  Index of the blend shape channel.
\return                        Pointer to the blend shape channel or \c NULL if index is out of range.
```

<a id="sym-1815920"></a>

## FbxBlendShape::GetBlendShapeChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 85 · prototype

```
const FbxBlendShapeChannel * FbxBlendShape::GetBlendShapeChannel(int pIndex) const
```

Комментарий исходника

```
Get the blend shape channel at given index.
\param pIndex                  Index of the blend shape channel.
\return                        Pointer to the blend shape channel or \c NULL if index is out of range.
```

<a id="sym-1815921"></a>

## FbxBlendShape::GetDeformerType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 90 · function

```
EDeformerType FbxBlendShape::GetDeformerType() const
```

AST · строки 90–90

```
90 Возвращает eBlendShape
```

<a id="sym-1815922"></a>

## FbxBlendShape::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 97 · prototype

```
void FbxBlendShape::Reset()
```

Комментарий исходника

```
Restore the blend shape deformer to the initial state.
Calling this function will do the following:
\li Clear the pointer to base geometry.
\li Remove all the blend shape channels.
```

<a id="sym-1815923"></a>

## FbxBlendShape::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 103 · prototype

```
FbxObject & FbxBlendShape::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815924"></a>

## FbxBlendShape::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 104 · prototype

```
FbxObject * FbxBlendShape::Clone(FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815925"></a>

## FbxBlendShape::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshape.h, строка 107 · prototype

```
FbxStringList FbxBlendShape::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815926"></a>

## FbxBlendShapeChannel::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 39 · prototype

```
FbxBlendShapeChannel::FBXSDK_OBJECT_DECLARE(FbxBlendShapeChannel,FbxSubDeformer)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815927"></a>

## FbxBlendShapeChannel::SetBlendShapeDeformer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 55 · prototype

```
bool FbxBlendShapeChannel::SetBlendShapeDeformer(FbxBlendShape * pBlendShape)
```

Комментарий исходника

```
Set the blend shape deformer that contains this blend shape channel.
\param pBlendShape             Pointer to the blend shape deformer to set.
\return                        \c true on success, \c false otherwise.
```

<a id="sym-1815928"></a>

## FbxBlendShapeChannel::GetBlendShapeDeformer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 60 · prototype

```
FbxBlendShape * FbxBlendShapeChannel::GetBlendShapeDeformer()
```

Комментарий исходника

```
Get the blend shape deformer that contains this blend shape channel.
\return                        A pointer to the blend shape deformer if set or NULL.
```

<a id="sym-1815929"></a>

## FbxBlendShapeChannel::AddTargetShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 67 · prototype

```
bool FbxBlendShapeChannel::AddTargetShape(FbxShape * pShape,double pFullDeformPercent=100)
```

Комментарий исходника

```
Add a target shape.
\param pShape                  Pointer to the target shape to add.
\param pFullDeformPercent      The full deform percentage for the target shape.
\return                        \c true on success, \c false otherwise.
```

<a id="sym-1815930"></a>

## FbxBlendShapeChannel::RemoveTargetShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 73 · prototype

```
FbxShape * FbxBlendShapeChannel::RemoveTargetShape(FbxShape * pShape)
```

Комментарий исходника

```
Remove the given target shape.
\param pShape                  Pointer to the target shape to remove from this blend shape channel.
\return                        Pointer to the target shape or \c NULL if pShape is not owned by this blend shape channel.
```

<a id="sym-1815931"></a>

## FbxBlendShapeChannel::GetTargetShapeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 78 · prototype

```
int FbxBlendShapeChannel::GetTargetShapeCount() const
```

Комментарий исходника

```
Get the number of target shapes.
\return                        Number of target shapes that have been added to this blend shape channel.
```

<a id="sym-1815932"></a>

## FbxBlendShapeChannel::GetTargetShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 84 · prototype

```
FbxShape * FbxBlendShapeChannel::GetTargetShape(int pIndex)
```

Комментарий исходника

```
Get the target shape at given index.
\param pIndex                  Index of the target shape.
\return                        Pointer to the target shape or \c NULL if index is out of range.
```

<a id="sym-1815933"></a>

## FbxBlendShapeChannel::GetTargetShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 90 · prototype

```
const FbxShape * FbxBlendShapeChannel::GetTargetShape(int pIndex) const
```

Комментарий исходника

```
Get the target shape at given index.
\param pIndex                  Index of the target shape.
\return                        Pointer to the target shape or \c NULL if index is out of range.
```

<a id="sym-1815934"></a>

## FbxBlendShapeChannel::GetTargetShapeIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 96 · prototype

```
int FbxBlendShapeChannel::GetTargetShapeIndex(FbxShape * pShape)
```

Комментарий исходника

```
Get the index of the given target shape.
\param pShape                  The given target shape to find index.
\return                        The index of the target shape.
```

<a id="sym-1815935"></a>

## FbxBlendShapeChannel::GetTargetShapeFullWeights

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 102 · prototype

```
double * FbxBlendShapeChannel::GetTargetShapeFullWeights()
```

Комментарий исходника

```
Get the full weight values of target shape.
To access each value iterate in the array up to GetTargetShapeCount().
\return                        The array of full weight values of target shape.
```

<a id="sym-1815936"></a>

## FbxBlendShapeChannel::SetFullWeightsCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 108 · prototype

```
void FbxBlendShapeChannel::SetFullWeightsCount(int pCount)
```

Комментарий исходника

```
Set the array size for the fully deform weights.
This functions pre-allocate the array to pCount size.
\param pCount The new array size to set.
```

<a id="sym-1815937"></a>

## FbxBlendShapeChannel::GetSubDeformerType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 117 · function

```
EType FbxBlendShapeChannel::GetSubDeformerType() const
```

AST · строки 117–117

```
117 Возвращает eBlendShapeChannel
```

<a id="sym-1815938"></a>

## FbxBlendShapeChannel::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 125 · prototype

```
void FbxBlendShapeChannel::Reset()
```

Комментарий исходника

```
Restore the blend shape channel to the initial state.
Calling this function will do the following:
\li Set the DeformPercent to 0.
\li Remove all target shapes.
\li Clear the array for fully deform weights of in-between target shapes.
```

<a id="sym-1815939"></a>

## FbxBlendShapeChannel::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 132 · prototype

```
FbxObject & FbxBlendShapeChannel::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815940"></a>

## FbxBlendShapeChannel::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 133 · prototype

```
FbxObject * FbxBlendShapeChannel::Clone(FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815941"></a>

## FbxBlendShapeChannel::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 136 · prototype

```
void FbxBlendShapeChannel::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815942"></a>

## FbxBlendShapeChannel::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 137 · prototype

```
void FbxBlendShapeChannel::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815943"></a>

## FbxBlendShapeChannel::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxblendshapechannel.h, строка 139 · prototype

```
FbxStringList FbxBlendShapeChannel::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1815944"></a>

## FbxCache::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 35 · prototype

```
FbxCache::FBXSDK_OBJECT_DECLARE(FbxCache,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1815945"></a>

## FbxCache::SetCacheFileFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 52 · prototype

```
void FbxCache::SetCacheFileFormat(EFileFormat pFileFormat,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Set the cache file format.
\param pFileFormat Valid values are \e eMaxPointCacheV2 or \e eMayaCache.
\param pStatus The FbxStatus object to hold error codes.
```

<a id="sym-1815946"></a>

## FbxCache::GetCacheFileFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 56 · prototype

```
EFileFormat FbxCache::GetCacheFileFormat() const
```

Комментарий исходника

```
Get the cache file format.
\return The current cache file format, or \e eUnknown if it is not set.
```

<a id="sym-1815947"></a>

## FbxCache::SetCacheFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 62 · prototype

```
void FbxCache::SetCacheFileName(const char * pRelativeFileName_UTF8,const char * pAbsoluteFileName_UTF8,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Set the cache file name.
\param pRelativeFileName_UTF8 The point cache file, relative to the FBX file name.
\param pAbsoluteFileName_UTF8 The point cache file absolute path.
\param pStatus The FbxStatus object to hold error codes.
```

<a id="sym-1815948"></a>

## FbxCache::GetCacheFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 67 · prototype

```
void FbxCache::GetCacheFileName(FbxString & pRelativeFileName_UTF8,FbxString & pAbsoluteFileName_UTF8) const
```

Комментарий исходника

```
Get the cache file name.
\param pRelativeFileName_UTF8 Return the point cache file name, relative to the FBX File name.
\param pAbsoluteFileName_UTF8 Return the point cache file absolute path.
```

<a id="sym-1815949"></a>

## FbxCache::OpenFileForRead

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 72 · prototype

```
bool FbxCache::OpenFileForRead(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Open the cache file for reading.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if the file is successfully opened, \c false otherwise.
```

<a id="sym-1815950"></a>

## FbxCache::IsOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 77 · prototype

```
bool FbxCache::IsOpen(FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Get the open state of the cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if the cache file is currently open, \c false otherwise.
```

<a id="sym-1815951"></a>

## FbxCache::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 86 · prototype

```
bool FbxCache::Read(float ** pBuffer,unsigned int & pBufferLength,const FbxTime & pTime,unsigned int pChannel=0)
```

Комментарий исходника

```
Read data from the cache file.
\param pBuffer The buffer containing the data from the cache file. This parameter can be NULL if interested to get buffer length only.
\param pBufferLength The length of the buffer (NOT in bytes).
\param pTime The time at which the data should be read.
\param pChannel The cache file channel to read, when multiple channels are available.
\return \c True if the cache data was successfully read, \c false otherwise.
\remark The buffer will be allocated by FbxCache and will be returned if read successful. The buffer will be freed by FbxCache upon its destruction.
```

<a id="sym-1815952"></a>

## FbxCache::CloseFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 91 · prototype

```
bool FbxCache::CloseFile(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Close the cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if the cache file is closed successfully, \c false otherwise.
```

<a id="sym-1815953"></a>

## FbxCache::GetSamplingFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 96 · prototype

```
double FbxCache::GetSamplingFrameRate(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the sampling frame rate of the cache file.
\param pStatus The FbxStatus object to hold error codes.
\return The sampling frame rate of the cache file, in frames per second.
```

<a id="sym-1815954"></a>

## FbxCache::GetCacheTimePerFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 101 · prototype

```
FbxTime FbxCache::GetCacheTimePerFrame(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the sampling frame rate of the cache file, as a FbxTime object.
\param pStatus The FbxStatus object to hold error codes.
\return The sampling frame rate of the cache file.
```

<a id="sym-1815955"></a>

## FbxCache::GetChannelCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 106 · prototype

```
int FbxCache::GetChannelCount(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the number of channels in the cache file.
\param pStatus The FbxStatus object to hold error codes.
\return The number of animation channels in the cache file.
```

<a id="sym-1815956"></a>

## FbxCache::GetChannelName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 113 · prototype

```
bool FbxCache::GetChannelName(int pChannelIndex,FbxString & pChannelName,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the channel name for a specific channel index.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pChannelName Returns the name of the requested channel.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815957"></a>

## FbxCache::OpenFileForWrite

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 159 · prototype

```
bool FbxCache::OpenFileForWrite(EMCFileCount pFileCount,double pSamplingFrameRate,const char * pChannelName,EMCBinaryFormat pBinaryFormat,EMCDataType pMCDataType=eDoubleVectorArray,const char * pInterpretation="Points",FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Open a cache file for writing.
\param pFileCount Create one file for each frame of animation, or one file for all the frames.
\param pSamplingFrameRate Number of frames per second.
\param pChannelName The name of the channel of animation to create.
\param pBinaryFormat Binary format type (32 bit=eMCC or 64bit=eMCX)
\param pMCDataType The data type of the MC cache file.
\param pInterpretation A piece of meta data to help users of the cache understand how to interpret the data.
\param pStatus The FbxStatus object to hold error codes.
```

<a id="sym-1815958"></a>

## FbxCache::AddChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 170 · prototype

```
bool FbxCache::AddChannel(const char * pChannelName,EMCDataType pMCDataType,const char * pInterpretation,unsigned int & pChannelIndex,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Creates a new channel in the cache.
\param pChannelName The name of the channel of animation to create.
\param pMCDataType The MC DataType of the cache.
\param pInterpretation A piece of meta data to help users of the cache understand how to interpret the data.
\param pChannelIndex The index of the new animation channel.
\param pStatus The FbxStatus object to hold error codes.
\remark \b pChannelName must be unique within the cache.
\remark \b pChannelName and \b pInterpretation cannot be NULL pointers.
\remark This method must be called before adding any data to the cache but after the OpenFileForWrite.
```

<a id="sym-1815959"></a>

## FbxCache::GetChannelDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 177 · prototype

```
bool FbxCache::GetChannelDataType(int pChannelIndex,EMCDataType & pChannelType,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the data type of the specified channel.
\param pChannelIndex The index of the channel.
\param pChannelType The channel's data type.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815960"></a>

## FbxCache::GetChannelIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 183 · prototype

```
int FbxCache::GetChannelIndex(const char * pChannelName,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the index of the specified channel.
\param pChannelName The name of the channel.
\param pStatus The FbxStatus object to hold error codes.
\return The index of the channel in the cache file, or -1 if an error occurred.
```

<a id="sym-1815961"></a>

## FbxCache::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 192 · prototype

```
bool FbxCache::Read(int pChannelIndex,FbxTime & pTime,double * pBuffer,unsigned int pPointCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Read a sample at a given time.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pTime Time at which the point animation must be evaluated.
\param pBuffer The place where the point value will be copied. If the channel's data type is DoubleVectorArray this buffer must be of size 3*pPointCount.
\param pPointCount The number of points to read from the point cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815962"></a>

## FbxCache::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 201 · prototype

```
bool FbxCache::Read(int pChannelIndex,FbxTime & pTime,float * pBuffer,unsigned int pPointCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Read a sample at a given time.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pTime Time at which the point animation must be evaluated.
\param pBuffer The place where the point value will be copied. If the channel's data type is FloatVectorArray this buffer must be of size 3*pPointCount.
\param pPointCount The number of points to read from the point cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815963"></a>

## FbxCache::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 210 · prototype

```
bool FbxCache::Read(int pChannelIndex,FbxTime & pTime,int * pBuffer,unsigned int pPointCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Read a sample at a given time.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pTime Time at which the point animation must be evaluated.
\param pBuffer The place where the point value will be copied. This buffer must be of size pPointCount.
\param pPointCount The number of points to read from the point cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815964"></a>

## FbxCache::BeginWriteAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 216 · prototype

```
bool FbxCache::BeginWriteAt(FbxTime & pTime,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Instruct the cache system that data is about to be written to it. This call must appear before any calls to the Write() methods on any channel and terminated by a call to EndWriteAt().
\param pTime Time at which the point animation must be inserted.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815965"></a>

## FbxCache::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 228 · prototype

```
bool FbxCache::Write(int pChannelIndex,FbxTime & pTime,double * pBuffer,unsigned int pPointCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Write a sample at a given time.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pTime Time at which the point animation must be inserted.
\param pBuffer Point to the values to be copied. If the channel's data type is DoubleVectorArray this buffer must be of size 3*pPointCount.
\param pPointCount The number of points to write in the point cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
\remark This method will fail if the time \e pTime is different from the time set using the call BeginWriteAt().
\remark For backward compatibility reasons you can still call this method without the prior call to BeginWriteAt()
only if this cachedsystem has been defined with one channel. Any other configuration will result in a failure.
```

<a id="sym-1815966"></a>

## FbxCache::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 240 · prototype

```
bool FbxCache::Write(int pChannelIndex,FbxTime & pTime,float * pBuffer,unsigned int pPointCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Write a sample at a given time.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pTime Time at which the point animation must be inserted.
\param pBuffer Point to the values to be copied. If the channel's data type is FloatVectorArray this buffer must be of size 3*pPointCount.
\param pPointCount The number of points to write in the point cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
\remark This method will fail if the time \e pTime is different from the time set using the call BeginWriteAt().
\remark For backward compatibility reasons you can still call this method without the prior call to BeginWriteAt()
only if this cached system has been defined with one channel. Any other configuration will result in a failure.
```

<a id="sym-1815967"></a>

## FbxCache::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 252 · prototype

```
bool FbxCache::Write(int pChannelIndex,FbxTime & pTime,int * pBuffer,unsigned int pPointCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Write a sample at a given time.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pTime Time at which the point animation must be inserted.
\param pBuffer Point to the values to be copied. This buffer must be of size pPointCount.
\param pPointCount The number of points to write in the point cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
\remark This method will fail if the time \e pTime is different from the time set using the call BeginWriteAt().
\remark For backward compatibility reasons you can still call this method without the prior call to BeginWriteAt()
only if this cached system has been defined with one channel. Any other configuration will result in a failure.
```

<a id="sym-1815968"></a>

## FbxCache::EndWriteAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 258 · prototype

```
bool FbxCache::EndWriteAt(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Instruct the cache system that all the data on all the channels has been written to it for the given time (specified
by the BeginWriteAt() call). The call to this method must be made after all the Write() for every channel defined.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815969"></a>

## FbxCache::GetAnimationRange

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 266 · prototype

```
bool FbxCache::GetAnimationRange(int pChannelIndex,FbxTime & pTimeStart,FbxTime & pTimeEnd,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the Animation Range of the specified channel.
\param pChannelIndex The index of the channel.
\param pTimeStart The start time of the channel's animation.
\param pTimeEnd The end time of the channel's animation.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815970"></a>

## FbxCache::GetCacheType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 272 · prototype

```
bool FbxCache::GetCacheType(EMCFileCount & pFileCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the cache type.
\param pFileCount The cache type.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815971"></a>

## FbxCache::GetChannelInterpretation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 279 · prototype

```
bool FbxCache::GetChannelInterpretation(int pChannelIndex,FbxString & pInterpretation,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the cache channel interpretation.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pInterpretation The channel interpretation, user-defined.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815972"></a>

## FbxCache::GetChannelSamplingType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 286 · prototype

```
bool FbxCache::GetChannelSamplingType(int pChannelIndex,EMCSamplingType & pSamplingType,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the cache channel sampling type.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pSamplingType The sampling type of the channel.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815973"></a>

## FbxCache::GetChannelSamplingRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 293 · prototype

```
bool FbxCache::GetChannelSamplingRate(int pChannelIndex,FbxTime & pSamplingRate,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the cache channel sampling rate, in frames per second.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pSamplingRate The sampling rate of the channel.  The channel must have a regular sampling type.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815974"></a>

## FbxCache::GetChannelSampleCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 300 · prototype

```
bool FbxCache::GetChannelSampleCount(int pChannelIndex,unsigned int & pSampleCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the number of data points for a channel.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pSampleCount Number of available samples.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815975"></a>

## FbxCache::GetChannelPointCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 308 · prototype

```
bool FbxCache::GetChannelPointCount(int pChannelIndex,FbxTime pTime,unsigned int & pPointCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the number of points animated in the cache file, for a channel, for a given time.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pTime Reference time; must be within the boundaries of the animation.
\param pPointCount Number of available points.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815976"></a>

## FbxCache::GetCacheDataFileCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 313 · prototype

```
int FbxCache::GetCacheDataFileCount(FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Returns the number of cache data files.
\param pStatus The FbxStatus object to hold error codes.
\return The count returned does not include the main cache file, and depends on the cache type.  Will return -1 if point cache support is not enabled.
```

<a id="sym-1815977"></a>

## FbxCache::GetCacheDataFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 321 · prototype

```
bool FbxCache::GetCacheDataFileName(int pIndex,FbxString & pRelativeFileName,FbxString & pAbsoluteFileName,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the nth cache file name.
\param pIndex Index of the cache file to return; index is zero-based, and must be less than GetCacheDataFileCount().
\param pRelativeFileName Return the point cache file name, relative to the FBX File name.
\param pAbsoluteFileName Return the point cache file absolute path.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise. See the error management functions for error details.
```

<a id="sym-1815978"></a>

## FbxCache::EnableMultiChannelFetching

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 328 · prototype

```
bool FbxCache::EnableMultiChannelFetching(bool pMultiChannelFetching,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Enable multi-channel fetching.
\param pMultiChannelFetching Enable/disable multi-channel fetching. When multi-channel is enabled, any load of data on a channel at a specific
time will pre-fetch data from all channels, for that specific time. This can reduce disk access, and increase performance (but requires more memory).
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815979"></a>

## FbxCache::GetNextTimeWithData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 336 · prototype

```
bool FbxCache::GetNextTimeWithData(FbxTime pCurTime,FbxTime & pNextTime,int pChannelIndex=-1,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the next time where data is stored.
\param pCurTime Current time; must be within the boundaries of the animation time.
\param pNextTime Next time (filled if the function is successful).
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount(). If pChannel is left at -1, get the next time for any channel.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815980"></a>

## FbxCache::GetDataCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 342 · prototype

```
int FbxCache::GetDataCount(int pChannelIndex,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the number of data points the channel contains.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pStatus The FbxStatus object to hold error codes.
\return The number of the channel's data points.
```

<a id="sym-1815981"></a>

## FbxCache::GetDataTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 350 · prototype

```
bool FbxCache::GetDataTime(int pChannelIndex,unsigned int pDataIndex,FbxTime & pTime,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the time of the specified data point.
\param pChannelIndex The index of the animation channel, between 0 and GetChannelCount().
\param pDataIndex Index of the data point.
\param pTime Time of the data point (filled if the function is successful).
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815982"></a>

## FbxCache::OpenFileForWrite

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 362 · prototype

```
bool FbxCache::OpenFileForWrite(double pFrameStartOffset,double pSamplingFrameRate,unsigned int pSampleCount,unsigned int pPointCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Open a cache file for writing.
\param pFrameStartOffset Start time of the animation, in frames.
\param pSamplingFrameRate Number of frames per second.
\param pSampleCount The number of samples to write to the file.
\param pPointCount The number of points to write in the point cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise. See the error management functions for error details.
```

<a id="sym-1815983"></a>

## FbxCache::GetSampleCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 368 · prototype

```
unsigned int FbxCache::GetSampleCount(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the number of frames of animation found in the point cache file.
\param pStatus  The FbxStatus object to hold error codes.
\return         The number of frames of animation.
```

<a id="sym-1815984"></a>

## FbxCache::GetPointCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 374 · prototype

```
unsigned int FbxCache::GetPointCount(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the number of points animated in the cache file.
\param pStatus The FbxStatus object to hold error codes.
\return        The number of points.
```

<a id="sym-1815985"></a>

## FbxCache::GetFrameStartOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 379 · prototype

```
double FbxCache::GetFrameStartOffset(FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Get the start time of the animation
\param pStatus The FbxStatus object to hold error codes.
\return The start time of the animation, in frames.
```

<a id="sym-1815986"></a>

## FbxCache::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 387 · prototype

```
bool FbxCache::Read(unsigned int pFrameIndex,double * pBuffer,unsigned int pPointCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Read a sample at a given frame index.
\param pFrameIndex The index of the animation frame, between 0 and GetSampleCount().
\param pBuffer The place where the point value will be copied. This buffer must be of size 3 * pPointCount.
\param pPointCount The number of points to read from the point cache file.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
```

<a id="sym-1815987"></a>

## FbxCache::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 395 · prototype

```
bool FbxCache::Write(unsigned int pFrameIndex,double * pBuffer,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Write a sample at a given frame index.
\param pFrameIndex The index of the animation frame.
\param pBuffer Point to the values to be copied. This buffer must be of size 3 * pPointCount, as passed to the function OpenFileForWrite().
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
\remark Successive calls to Write() must use successive index.
```

<a id="sym-1815988"></a>

## FbxCache::ConvertFromPC2ToMC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 407 · prototype

```
bool FbxCache::ConvertFromPC2ToMC(EMCFileCount pFileCount,double pSamplingFrameRate,EMCBinaryFormat pBinaryFormat,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Create an MC cache file from an PC2 cache file.
\param pFileCount Create one file for each frame of animation, or one file for all the frames.
\param pSamplingFrameRate Number of frames per second used to re-sample the point animation.
\param pBinaryFormat Binary format type (32 bit=eMCC or 64bit=eMCX)
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
\remark The created point cache file will be located in the _fpc folder associate with the FBX file.
```

<a id="sym-1815989"></a>

## FbxCache::ConvertFromMCToPC2

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 415 · prototype

```
bool FbxCache::ConvertFromMCToPC2(double pSamplingFrameRate,unsigned int pChannelIndex,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Create a PC2 cache file from an MC cache file.
\param pSamplingFrameRate Number of frames per second to re-sample the point animation.
\param pChannelIndex Index of the channel of animation to read from.
\param pStatus The FbxStatus object to hold error codes.
\return \c true if successful, \c false otherwise.
\remark The created point cache file will be located in the _fpc folder associate with the FBX file.
```

<a id="sym-1815990"></a>

## FbxCache::OpenFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 429 · prototype

```
bool FbxCache::OpenFile(EOpenFlag pFlag,EMCFileCount pFileCount,double pSamplingFrameRate,const char * pChannelName,const char * pInterpretation,unsigned int pSampleCount,unsigned int pPointCount,double pFrameStartOffset,FbxStatus * pStatus,EMCDataType pMCDataType=eDoubleVectorArray,EMCBinaryFormat pBinaryFormat=eMCX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815991"></a>

## FbxCache::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 431 · prototype

```
void FbxCache::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815992"></a>

## FbxCache::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 432 · prototype

```
void FbxCache::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815993"></a>

## FbxCache::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 433 · prototype

```
void FbxCache::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815994"></a>

## FbxCache::AllocateReadBuffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 438 · prototype

```
bool FbxCache::AllocateReadBuffer(unsigned int pTypeSize,unsigned int pTypeLength,unsigned int pLength,bool pAllocateConvertBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815995"></a>

## FbxCache::ReadMayaCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 439 · prototype

```
bool FbxCache::ReadMayaCache(float ** pBuffer,unsigned int & pBufferLength,const FbxTime & pTime,unsigned int pChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815996"></a>

## FbxCache::ReadMaxCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 440 · prototype

```
bool FbxCache::ReadMaxCache(float ** pBuffer,unsigned int & pBufferLength,const FbxTime & pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815997"></a>

## FbxCache::ReadAlembicCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 441 · prototype

```
bool FbxCache::ReadAlembicCache(float ** pBuffer,unsigned int & pBufferLength,const FbxTime & pTime,unsigned int pChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1815998"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcache.h, строка 457 · function

```
EFbxType FbxTypeOf(const FbxCache::EFileFormat &)
```

AST · строки 457–457

```
457 Возвращает eFbxEnum
```

<a id="sym-1815999"></a>

## FbxCachedEffect::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 30 · prototype

```
FbxCachedEffect::FBXSDK_OBJECT_DECLARE(FbxCachedEffect,FbxNodeAttribute)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1816000"></a>

## FbxCachedEffect::GetAttributeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/geometry/fbxcachedeffect.h, строка 34 · prototype

```
FbxNodeAttribute::EType FbxCachedEffect::GetAttributeType() const
```

Комментарий исходника

```
! Returns the FbxNodeAttribute::EType::eCachedEffect attribute type.
```

