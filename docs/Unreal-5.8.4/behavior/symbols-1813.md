# Записи 1812001–1813000

[По модулям](README.md) · [Предыдущий том](symbols-1812.md) · [Следующий том](symbols-1814.md)

<a id="sym-1812001"></a>

## FbxPropertyInfo::SetMinMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 166 · function

```
bool FbxPropertyInfo::SetMinMax(EValueIndex pId,const void * pValue,EFbxType pValueType)
```

AST · строки 166–178

```
168 Если (!mMinMaxValue[pId])
169   Объявляет — size_t lSize = FbxTypeSizeOf(GetType());
170   Если (lSize)
171     Записывает в mMinMaxValue[pId] значение FbxMalloc(lSize)
174 Если (mMinMaxValue[pId])
175   Возвращает FbxTypeCopy(mMinMaxValue[pId], GetType(), pValue, pValueType)
177 Возвращает false
```

<a id="sym-1812002"></a>

## FbxPropertyInfo::FbxPropertyInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 181 · function

```
FbxPropertyInfo::FbxPropertyInfo(const char * pName,FbxPropertyPage * pTypeInfo)
```

AST · строки 181–193

```
182 Инициализирует — : mRef(0) , mName(pName) , mType(eFbxUndefined) , mTypeInfo(pTypeInfo) , mUserTag(0) , mUserData(0) , mFilter(0)
190 Цикл — for (int i=0; i<eValueCount; i++)
191   Записывает в mMinMaxValue[i] значение 0
```

<a id="sym-1812003"></a>

## FbxPropertyInfo::FbxPropertyInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 195 · function

```
FbxPropertyInfo::FbxPropertyInfo(FbxStringSymbol pName,FbxPropertyPage * pTypeInfo)
```

AST · строки 195–207

```
196 Инициализирует — : mRef(0) , mName(pName) , mType(eFbxUndefined) , mTypeInfo(pTypeInfo) , mUserTag(0) , mUserData(0) , mFilter(0)
204 Цикл — for (int i=0; i<eValueCount; i++)
205   Записывает в mMinMaxValue[i] значение 0
```

<a id="sym-1812004"></a>

## FbxPropertyInfo::FbxPropertyInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 209 · function

```
FbxPropertyInfo::FbxPropertyInfo(const char * pName,EFbxType pType)
```

AST · строки 209–221

```
210 Инициализирует — : mRef(0) , mName(pName) , mType(pType) , mTypeInfo(0) , mUserTag(0) , mUserData(0) , mFilter(0)
218 Цикл — for (int i=0; i<eValueCount; i++)
219   Записывает в mMinMaxValue[i] значение 0
```

<a id="sym-1812005"></a>

## FbxPropertyInfo::~FbxPropertyInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 222 · function

```
FbxPropertyInfo::~FbxPropertyInfo()
```

AST · строки 222–227

```
224 Цикл — for (int i=eValueMin; i<eValueCount; i++)
225   Вызывает FbxFree(mMinMaxValue[i])
```

<a id="sym-1812006"></a>

## FbxPropertyConnect::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 249 · prototype

```
FbxPropertyConnect::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812007"></a>

## FbxPropertyConnect::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 250 · function

```
FbxPropertyConnect * FbxPropertyConnect::Create(FbxPropertyPage * pPage,FbxInt pId)
```

AST · строки 250–250

```
250 Возвращает FbxNew< FbxPropertyConnect >(pPage,pId)
```

<a id="sym-1812008"></a>

## FbxPropertyConnect::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 251 · function

```
void FbxPropertyConnect::Destroy()
```

Передаёт управление FbxDelete с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 251–251

```
251 Вызывает FbxDelete(this)
```

<a id="sym-1812009"></a>

## FbxPropertyConnect::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 252 · function

```
FbxPropertyConnect * FbxPropertyConnect::Clone(FbxPropertyPage * pPage)
```

AST · строки 252–255

```
254 Возвращает FbxNew< FbxPropertyConnect >(pPage,mId)
```

<a id="sym-1812010"></a>

## FbxPropertyConnect::IncRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 257 · function

```
void FbxPropertyConnect::IncRef()
```

AST · строки 257–257

```
257 Операция — mRef++
```

<a id="sym-1812011"></a>

## FbxPropertyConnect::DecRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 258 · function

```
void FbxPropertyConnect::DecRef()
```

AST · строки 258–258

```
258 Операция — mRef--
258 Если (mRef==0)
258   Вызывает FbxDelete(this)
```

<a id="sym-1812012"></a>

## FbxPropertyConnect::GetRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 259 · function

```
int FbxPropertyConnect::GetRef()
```

AST · строки 259–259

```
259 Возвращает mRef
```

<a id="sym-1812013"></a>

## FbxPropertyConnect::GetPage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 262 · function

```
FbxPropertyPage * FbxPropertyConnect::GetPage()
```

AST · строки 262–262

```
262 Возвращает mPage
```

<a id="sym-1812014"></a>

## FbxPropertyConnect::GetPropertyId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 263 · function

```
FbxInt FbxPropertyConnect::GetPropertyId()
```

AST · строки 263–263

```
263 Возвращает mId
```

<a id="sym-1812015"></a>

## FbxPropertyConnect::ClearConnectCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 267 · function

```
void FbxPropertyConnect::ClearConnectCache()
```

Передаёт управление mConnectionPoint.SubConnectRemoveAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает mConnectionPoint.SubConnectRemoveAll()
```

<a id="sym-1812016"></a>

## FbxPropertyConnect::WipeAllConnections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 273 · function

```
void FbxPropertyConnect::WipeAllConnections()
```

Передаёт управление mConnectionPoint.WipeConnectionList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает mConnectionPoint.WipeConnectionList()
```

<a id="sym-1812017"></a>

## FbxPropertyConnect::ConnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 279 · function

```
bool FbxPropertyConnect::ConnectSrc(FbxPropertyConnect * pSrc,FbxConnection::EType pType)
```

Возвращает результат mConnectionPoint.ConnectSrc с аргументами &pSrc->mConnectionPoint,pType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает mConnectionPoint.ConnectSrc(&pSrc->mConnectionPoint,pType)
```

<a id="sym-1812018"></a>

## FbxPropertyConnect::DisconnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 283 · function

```
bool FbxPropertyConnect::DisconnectSrc(FbxPropertyConnect * pSrc)
```

Возвращает результат mConnectionPoint.DisconnectSrc с аргументами &pSrc->mConnectionPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает mConnectionPoint.DisconnectSrc(&pSrc->mConnectionPoint)
```

<a id="sym-1812019"></a>

## FbxPropertyConnect::IsConnectedSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 287 · function

```
bool FbxPropertyConnect::IsConnectedSrc(FbxPropertyConnect * pSrc)
```

Возвращает результат mConnectionPoint.IsConnectedSrc с аргументами &pSrc->mConnectionPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает mConnectionPoint.IsConnectedSrc(&pSrc->mConnectionPoint)
```

<a id="sym-1812020"></a>

## FbxPropertyConnect::GetSrcCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 291 · function

```
int FbxPropertyConnect::GetSrcCount(FbxConnectionPointFilter * pFilter)
```

Возвращает результат mConnectionPoint.GetSrcCount с аргументами pFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает mConnectionPoint.GetSrcCount(pFilter)
```

<a id="sym-1812021"></a>

## FbxPropertyConnect::GetSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 295 · function

```
FbxPropertyConnect * FbxPropertyConnect::GetSrc(FbxConnectionPointFilter * pFilter,int pIndex)
```

AST · строки 295–299

```
297 Объявляет — FbxConnectionPoint *lCP = mConnectionPoint.GetSrc(pIndex,pFilter);
298 Возвращает lCP ? (FbxPropertyConnect * )lCP->GetData() : 0
```

<a id="sym-1812022"></a>

## FbxPropertyConnect::ConnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 300 · function

```
bool FbxPropertyConnect::ConnectDst(FbxPropertyConnect * pDst,FbxConnection::EType pType)
```

Возвращает результат mConnectionPoint.ConnectDst с аргументами &pDst->mConnectionPoint,pType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает mConnectionPoint.ConnectDst(&pDst->mConnectionPoint,pType)
```

<a id="sym-1812023"></a>

## FbxPropertyConnect::IsConnectedDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 304 · function

```
bool FbxPropertyConnect::IsConnectedDst(FbxPropertyConnect * pSrc)
```

Возвращает результат mConnectionPoint.IsConnectedSrc с аргументами &pSrc->mConnectionPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает mConnectionPoint.IsConnectedSrc(&pSrc->mConnectionPoint)
```

<a id="sym-1812024"></a>

## FbxPropertyConnect::DisconnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 308 · function

```
bool FbxPropertyConnect::DisconnectDst(FbxPropertyConnect * pDst)
```

Возвращает результат mConnectionPoint.DisconnectDst с аргументами &pDst->mConnectionPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает mConnectionPoint.DisconnectDst(&pDst->mConnectionPoint)
```

<a id="sym-1812025"></a>

## FbxPropertyConnect::GetDstCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 312 · function

```
int FbxPropertyConnect::GetDstCount(FbxConnectionPointFilter * pFilter)
```

Возвращает результат mConnectionPoint.GetDstCount с аргументами pFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает mConnectionPoint.GetDstCount(pFilter)
```

<a id="sym-1812026"></a>

## FbxPropertyConnect::GetDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 316 · function

```
FbxPropertyConnect * FbxPropertyConnect::GetDst(FbxConnectionPointFilter * pFilter,int pIndex)
```

AST · строки 316–320

```
318 Объявляет — FbxConnectionPoint *lCP = mConnectionPoint.GetDst(pIndex,pFilter);
319 Возвращает lCP ? (FbxPropertyConnect * )lCP->GetData() : 0
```

<a id="sym-1812027"></a>

## FbxPropertyConnect::FbxPropertyConnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 328 · function

```
FbxPropertyConnect::FbxPropertyConnect(FbxPropertyPage * pPage,FbxInt pId)
```

AST · строки 328–334

```
328 Инициализирует — : mRef(0), mConnectionPoint(this), mPage(pPage), mId(pId)
333 Пустое тело функции.
```

<a id="sym-1812028"></a>

## FbxPropertyConnect::~FbxPropertyConnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 336 · function

```
FbxPropertyConnect::~FbxPropertyConnect()
```

AST · строки 336–336

```
336 Если ( FbxObject::GetWipeMode() )
336   Вызывает mConnectionPoint.WipeConnectionList()
```

<a id="sym-1812029"></a>

## FbxPropertyEntry::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 346 · function

```
FbxPropertyEntry * FbxPropertyEntry::Create(FbxInt pParentId,FbxPropertyInfo * pInfo,FbxPropertyValue * pValue,FbxPropertyConnect * pConnect)
```

AST · строки 346–346

```
346 Возвращает FbxNew<FbxPropertyEntry>(pParentId, pInfo, pValue, pConnect)
```

<a id="sym-1812030"></a>

## FbxPropertyEntry::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 348 · function

```
void FbxPropertyEntry::Destroy()
```

Передаёт управление FbxDelete с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 348–348

```
348 Вызывает FbxDelete(this)
```

<a id="sym-1812031"></a>

## FbxPropertyEntry::GetParentId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 350 · function

```
FbxInt FbxPropertyEntry::GetParentId()
```

AST · строки 350–350

```
350 Возвращает mParentId
```

<a id="sym-1812032"></a>

## FbxPropertyEntry::IsEmpty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 351 · function

```
bool FbxPropertyEntry::IsEmpty()
```

AST · строки 351–351

```
351 Возвращает (mInfo || mValue || mConnect || mFlags.GetMask() != 0) ? false : true
```

<a id="sym-1812033"></a>

## FbxPropertyEntry::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 353 · function

```
FbxPropertyInfo * FbxPropertyEntry::Get(const FbxPropertyInfo *)
```

AST · строки 353–353

```
353 Возвращает mInfo
```

<a id="sym-1812034"></a>

## FbxPropertyEntry::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 355 · function

```
void FbxPropertyEntry::Set(FbxPropertyInfo * pInfo)
```

AST · строки 355–361

```
357 Объявляет — FbxPropertyInfo* lInfo = mInfo;
358 Если ( pInfo )
358   Вызывает pInfo->IncRef()
359 Записывает в mInfo значение pInfo
360 Если ( lInfo )
360   Вызывает lInfo->DecRef()
```

<a id="sym-1812035"></a>

## FbxPropertyEntry::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 363 · function

```
FbxPropertyValue * FbxPropertyEntry::Get(const FbxPropertyValue *)
```

AST · строки 363–363

```
363 Возвращает mValue
```

<a id="sym-1812036"></a>

## FbxPropertyEntry::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 365 · function

```
void FbxPropertyEntry::Set(FbxPropertyValue * pValue)
```

AST · строки 365–371

```
367 Объявляет — FbxPropertyValue* lValue = mValue;
368 Если ( pValue )
368   Вызывает pValue->IncRef()
369 Записывает в mValue значение pValue
370 Если ( lValue )
370   Вызывает lValue->DecRef()
```

<a id="sym-1812037"></a>

## FbxPropertyEntry::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 373 · function

```
FbxPropertyConnect * FbxPropertyEntry::Get(const FbxPropertyConnect *)
```

AST · строки 373–373

```
373 Возвращает mConnect
```

<a id="sym-1812038"></a>

## FbxPropertyEntry::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 375 · function

```
void FbxPropertyEntry::Set(FbxPropertyConnect * pConnect)
```

AST · строки 375–381

```
377 Объявляет — FbxPropertyConnect* lConnect = mConnect;
378 Если ( pConnect )
378   Вызывает pConnect->IncRef()
379 Записывает в mConnect значение pConnect
380 Если ( lConnect )
380   Вызывает lConnect->DecRef()
```

<a id="sym-1812039"></a>

## FbxPropertyEntry::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 383 · function

```
FbxPropertyFlags * FbxPropertyEntry::Get(const FbxPropertyFlags *)
```

Применяет унарный оператор & к mFlags и возвращает результат.

AST · строки 383–383

```
383 Возвращает &mFlags
```

<a id="sym-1812040"></a>

## FbxPropertyEntry::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 384 · function

```
void FbxPropertyEntry::Set(FbxPropertyFlags pType)
```

Выполняет присваивание mFlags из pType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–384

```
384 Записывает в mFlags значение pType
```

<a id="sym-1812041"></a>

## FbxPropertyEntry::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 385 · function

```
void FbxPropertyEntry::Set(FbxPropertyFlags * pType)
```

AST · строки 385–385

```
385 Записывает в mFlags значение pType ? *pType : FbxPropertyFlags(FbxPropertyFlags::eNone)
```

<a id="sym-1812042"></a>

## FbxPropertyEntry::FbxPropertyEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 388 · function

```
FbxPropertyEntry::FbxPropertyEntry(FbxInt pParentId,FbxPropertyInfo * pInfo,FbxPropertyValue * pValue,FbxPropertyConnect * pConnect)
```

AST · строки 388–398

```
388 Инициализирует — : mInfo(pInfo), mValue(pValue), mConnect(pConnect), mParentId(pParentId), mFlags(FbxPropertyFlags::eNone)
395 Если ( mInfo )
395   Вызывает mInfo->IncRef()
396 Если ( mValue )
396   Вызывает mValue->IncRef()
397 Если ( mConnect )
397   Вызывает mConnect->IncRef()
```

<a id="sym-1812043"></a>

## FbxPropertyEntry::~FbxPropertyEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 400 · function

```
FbxPropertyEntry::~FbxPropertyEntry()
```

AST · строки 400–405

```
402 Если ( mInfo )
402   Вызывает mInfo->DecRef()
403 Если ( mValue )
403   Вызывает mValue->DecRef()
404 Если ( mConnect )
404   Вызывает mConnect->DecRef()
```

<a id="sym-1812044"></a>

## FbxPropertyEntry::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 413 · prototype

```
FbxPropertyEntry::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812045"></a>

## FbxPropertyIdGenerator::FbxPropertyIdGenerator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 420 · function

```
FbxPropertyIdGenerator::FbxPropertyIdGenerator()
```

AST · строки 420–420

```
420 Инициализирует — : mRef(0), mNextId(0)
420 Пустое тело функции.
```

<a id="sym-1812046"></a>

## FbxPropertyIdGenerator::GetNextId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 422 · function

```
FbxInt FbxPropertyIdGenerator::GetNextId() const
```

AST · строки 422–422

```
422 Возвращает mNextId
```

<a id="sym-1812047"></a>

## FbxPropertyIdGenerator::GetNextIdAndInc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 423 · function

```
FbxInt FbxPropertyIdGenerator::GetNextIdAndInc()
```

AST · строки 423–423

```
423 Возвращает mNextId++
```

<a id="sym-1812048"></a>

## FbxPropertyIdGenerator::IncRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 425 · function

```
void FbxPropertyIdGenerator::IncRef()
```

AST · строки 425–425

```
425 Операция — mRef++
```

<a id="sym-1812049"></a>

## FbxPropertyIdGenerator::DecRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 426 · function

```
void FbxPropertyIdGenerator::DecRef()
```

AST · строки 426–426

```
426 Операция — mRef--
426 Если ( mRef == 0 )
426   Вызывает FbxDelete(this)
```

<a id="sym-1812050"></a>

## FbxPropertyPage::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 436 · prototype

```
FbxPropertyPage::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812051"></a>

## FbxPropertyPage::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 437 · function

```
FbxPropertyPage * FbxPropertyPage::Create(FbxPropertyPage * pInstanceOf=0)
```

AST · строки 437–437

```
437 Возвращает FbxNew< FbxPropertyPage >(pInstanceOf)
```

<a id="sym-1812052"></a>

## FbxPropertyPage::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 438 · function

```
FbxPropertyPage * FbxPropertyPage::Create(const char * pName,FbxPropertyPage * pTypeInfo)
```

AST · строки 438–438

```
438 Возвращает FbxNew< FbxPropertyPage >(pName,pTypeInfo)
```

<a id="sym-1812053"></a>

## FbxPropertyPage::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 439 · function

```
FbxPropertyPage * FbxPropertyPage::Create(const char * pName,EFbxType pType=eFbxUndefined)
```

AST · строки 439–439

```
439 Возвращает FbxNew< FbxPropertyPage >(pName,pType)
```

<a id="sym-1812054"></a>

## FbxPropertyPage::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 440 · function

```
void FbxPropertyPage::Destroy()
```

Передаёт управление FbxDelete с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 440–440

```
440 Вызывает FbxDelete(this)
```

<a id="sym-1812055"></a>

## FbxPropertyPage::GetPropertyItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 442 · function

```
T * FbxPropertyPage::GetPropertyItem(const T * pItemType,FbxInt pIndex,FbxPropertyPage ** pFoundIn=0) const
```

AST · строки 442–457

```
444 Объявляет — FbxPropertyPage* lReferencePage = 0;
445 Объявляет — FbxPropertyEntry* lReferenceEntry = GetPropertyEntry(pIndex,&lReferencePage);
446 Если (pFoundIn)
446   Записывает в *pFoundIn значение 0
447 Если (lReferenceEntry)
448   Объявляет — T* lItem = lReferenceEntry->Get( FBX_TYPE(T) );
449   Если (lItem)
450     Если (pFoundIn)
450       Записывает в *pFoundIn значение lReferencePage
451     Возвращает lItem
452   Иначе
453     Возвращает lReferencePage->mInstanceOf ? lReferencePage->mInstanceOf->GetPropertyItem(pItemType,pIndex,pFoundIn) : 0
456 Возвращает 0
```

<a id="sym-1812056"></a>

## FbxPropertyPage::ChangePropertyItemState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 459 · function

```
T * FbxPropertyPage::ChangePropertyItemState(const T * pItemType,FbxInt pIndex,FbxPropertyFlags::EInheritType pInheritType)
```

AST · строки 459–494

```
461 Объявляет — FbxPropertyPage* lReferencePage = NULL;
462 Объявляет — T* lItem = GetPropertyItem(pItemType, pIndex, &lReferencePage);
463 Если ( pInheritType == FbxPropertyFlags::eOverride )
465   Если ( lReferencePage == this )
467     Возвращает lItem
469   Иначе
469     Если ( lItem )
471       Объявляет — FbxPropertyEntry* lEntry = ChangePropertyEntryState(pIndex, FbxPropertyFlags::eOverride);
472       Вызывает lEntry->Set(lItem->Clone(this))
473       Возвращает lEntry->Get(FBX_TYPE(T))
476 Иначе
479   Объявляет — bool lOwnEntry = !mInstanceOf || (mInstanceOf->GetPropertyItem(pItemType, pIndex) == NULL);
480   Если ( lOwnEntry && FbxPropertyFlags::eInherit == pInheritType)
480     Возвращает 0
482   Если ( lItem && (lReferencePage == this) )
484     Объявляет — FbxPropertyEntry* lEntry = GetPropertyEntry(pIndex);
485     Вызывает lEntry->Set((T*)0)
486     Если ( lEntry->IsEmpty() )
488       Вызывает ChangePropertyEntryState(pIndex, FbxPropertyFlags::eInherit)
491   Возвращает 0
493 Возвращает 0
```

<a id="sym-1812057"></a>

## FbxPropertyPage::GetFirstPropertyItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 496 · function

```
FbxPropertyPage * FbxPropertyPage::GetFirstPropertyItem(FbxInt pId,const T * pItem) const
```

AST · строки 496–506

```
498 Объявляет — FbxPropertyPage* lReferencePage = NULL;
499 Вызывает GetPropertyItem(FBX_TYPE(T), pId, &lReferencePage)
500 Если ( lReferencePage && lReferencePage->mInstanceOf )
502   Объявляет — FbxPropertyPage* lReferencePage2 = lReferencePage->mInstanceOf->GetFirstPropertyItem(pId, pItem);
503   Возвращает lReferencePage2 ? lReferencePage2 : lReferencePage
505 Возвращает lReferencePage
```

<a id="sym-1812058"></a>

## FbxPropertyPage::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 508 · function

```
const char * FbxPropertyPage::GetName(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT)
```

AST · строки 508–512

```
510 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
511 Возвращает lPropertyInfo ? ((const char*)lPropertyInfo->GetName()) : ""
```

<a id="sym-1812059"></a>

## FbxPropertyPage::GetLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 514 · function

```
const char * FbxPropertyPage::GetLabel(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT)
```

AST · строки 514–518

```
516 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
517 Возвращает lPropertyInfo ? ((const char*)lPropertyInfo->GetLabel()) : ""
```

<a id="sym-1812060"></a>

## FbxPropertyPage::SetLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 520 · function

```
bool FbxPropertyPage::SetLabel(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT,const char * pLabel="")
```

AST · строки 520–530

```
522 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
524 Если (lPropertyInfo)
525   Вызывает lPropertyInfo->SetLabel(pLabel)
526   Возвращает true
527 Иначе
528   Возвращает false
```

<a id="sym-1812061"></a>

## FbxPropertyPage::GetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 532 · function

```
void * FbxPropertyPage::GetUserData(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT)
```

AST · строки 532–536

```
534 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
535 Возвращает lPropertyInfo ? lPropertyInfo->GetUserData() : 0
```

<a id="sym-1812062"></a>

## FbxPropertyPage::SetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 538 · function

```
bool FbxPropertyPage::SetUserData(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT,const void * pUserData=0)
```

AST · строки 538–548

```
540 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
542 Если (lPropertyInfo)
543   Вызывает lPropertyInfo->SetUserData(pUserData)
544   Возвращает true
545 Иначе
546   Возвращает false
```

<a id="sym-1812063"></a>

## FbxPropertyPage::GetUserTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 550 · function

```
int FbxPropertyPage::GetUserTag(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT)
```

AST · строки 550–554

```
552 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
553 Возвращает lPropertyInfo ? lPropertyInfo->GetUserTag() : 0
```

<a id="sym-1812064"></a>

## FbxPropertyPage::SetUserTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 556 · function

```
bool FbxPropertyPage::SetUserTag(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT,int pUserTag=0)
```

AST · строки 556–566

```
558 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
560 Если (lPropertyInfo)
561   Вызывает lPropertyInfo->SetUserTag(pUserTag)
562   Возвращает true
563 Иначе
564   Возвращает false
```

<a id="sym-1812065"></a>

## FbxPropertyPage::GetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 568 · function

```
EFbxType FbxPropertyPage::GetType(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT) const
```

AST · строки 568–572

```
570 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
571 Возвращает lPropertyInfo ? lPropertyInfo->GetType() : eFbxUndefined
```

<a id="sym-1812066"></a>

## FbxPropertyPage::GetParent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 574 · function

```
FbxInt FbxPropertyPage::GetParent(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT) const
```

AST · строки 574–578

```
576 Объявляет — FbxPropertyEntry* lPropertyEntry = GetPropertyEntry( pId );
577 Возвращает lPropertyEntry ? lPropertyEntry->GetParentId() : FBXSDK_PROPERTY_ID_NULL
```

<a id="sym-1812067"></a>

## FbxPropertyPage::GetTypeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 580 · function

```
FbxPropertyPage * FbxPropertyPage::GetTypeInfo(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT)
```

AST · строки 580–584

```
582 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
583 Возвращает lPropertyInfo ? lPropertyInfo->GetTypeInfo() : 0
```

<a id="sym-1812068"></a>

## FbxPropertyPage::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 585 · function

```
FbxInt FbxPropertyPage::Add(FbxInt pParentId,const char * pName,EFbxType pType)
```

AST · строки 585–588

```
587 Возвращает Add(pParentId,FbxPropertyInfo::Create(pName,pType),FbxPropertyValue::Create(0,pType),0)
```

<a id="sym-1812069"></a>

## FbxPropertyPage::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 589 · function

```
FbxInt FbxPropertyPage::Add(FbxInt pParentId,const char * pName,FbxPropertyPage * pTypeInfo)
```

AST · строки 589–592

```
591 Возвращает Add(pParentId,FbxPropertyInfo::Create(pName,pTypeInfo),FbxPropertyValue::Create(0,pTypeInfo->GetType()),0)
```

<a id="sym-1812070"></a>

## FbxPropertyPage::Reparent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 594 · function

```
bool FbxPropertyPage::Reparent(FbxInt,FbxInt)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 594–609

```
608 Возвращает false
```

<a id="sym-1812071"></a>

## FbxPropertyPage::IsChildOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 611 · function

```
bool FbxPropertyPage::IsChildOf(FbxInt pId,FbxInt pParentId) const
```

AST · строки 611–615

```
613 Возвращает GetParent(pId)==pParentId
```

<a id="sym-1812072"></a>

## FbxPropertyPage::IsDescendentOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 617 · function

```
bool FbxPropertyPage::IsDescendentOf(FbxInt pId,FbxInt pAncestorId) const
```

AST · строки 617–632

```
619 Если (pAncestorId>0)
620   Объявляет — FbxInt lParentId = GetParent(pId);
621   Цикл с условием — while (lParentId != FBXSDK_PROPERTY_ID_NULL )
622     Если (lParentId==pAncestorId)
623       Возвращает true
625     Записывает в lParentId значение GetParent(lParentId)
627   Возвращает false
628 Иначе
629   Возвращает true
```

<a id="sym-1812073"></a>

## FbxPropertyPage::GetChild

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 640 · function

```
FbxInt FbxPropertyPage::GetChild(FbxInt pParentId=FBXSDK_PROPERTY_ID_ROOT) const
```

AST · строки 640–670

```
642 Ветка препроцессора — #ifdef PROPERTY_PAGE_SANITY_CHECK
643   Объявляет — FbxInt ret0 = FBXSDK_PROPERTY_ID_NULL;
644   Если (pParentId!=FBXSDK_PROPERTY_ID_NULL)
645     Объявляет — FbxInt lId = GetMinimumPropertyId(pParentId);
646     Объявляет — FbxInt lParentId = GetParent(lId);
647     Объявляет — const FbxInt lLastId = GetPropertyEntryCount();
649     Цикл с условием — while (lId<lLastId && lParentId!=pParentId)
649       Записывает в lParentId значение GetParent(++lId)
650     Записывает в ret0 значение lId<lLastId ? lId : FBXSDK_PROPERTY_ID_NULL
651   Иначе
652     Записывает в ret0 значение FBXSDK_PROPERTY_ID_NULL
655 Объявляет — FbxInt ret1 = FBXSDK_PROPERTY_ID_NULL;
656 Если (pParentId != FBXSDK_PROPERTY_ID_NULL)
658   Объявляет — FbxPropertyEntry* lEntry;
659   Объявляет — FbxInt lId = pParentId;
660   Тело цикла — do
662     Записывает в lId значение GetMinimumPropertyIdAndEntry(lId, &lEntry)
660   Условие продолжения — (lId != FBXSDK_PROPERTY_ID_NULL && lEntry->GetParentId() != pParentId)
664   Записывает в ret1 значение lId
666 Ветка препроцессора — #ifdef PROPERTY_PAGE_SANITY_CHECK
667   Вызывает FBX_ASSERT(ret0==ret1)
669 Возвращает ret1
```

<a id="sym-1812074"></a>

## FbxPropertyPage::GetSibling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 676 · function

```
FbxInt FbxPropertyPage::GetSibling(FbxInt pId) const
```

AST · строки 676–715

```
678 Ветка препроцессора — #ifdef PROPERTY_PAGE_SANITY_CHECK
679   Объявляет — FbxInt pIdBackup = pId;
680   Объявляет — FbxInt ret0 = FBXSDK_PROPERTY_ID_NULL;
681   Если (pId!=FBXSDK_PROPERTY_ID_NULL)
682     Объявляет — FbxInt lReferenceParentId = GetParent(pId);
683     Объявляет — FbxInt lParentId = GetParent(++pId);
684     Объявляет — const FbxInt lLastId = GetPropertyEntryCount();
686     Цикл с условием — while (pId<lLastId && lReferenceParentId!=FBXSDK_PROPERTY_ID_NULL && lParentId!=lReferenceParentId)
687       Записывает в lParentId значение GetParent(++pId)
688     Записывает в ret0 значение pId<lLastId ? pId : FBXSDK_PROPERTY_ID_NULL
689   Иначе
690     Записывает в ret0 значение FBXSDK_PROPERTY_ID_NULL
692   Записывает в pId значение pIdBackup
694 Объявляет — FbxInt ret1 = FBXSDK_PROPERTY_ID_NULL;
695 Если (pId != FBXSDK_PROPERTY_ID_NULL)
697   Объявляет — FbxInt lReferenceParentId = GetParent(pId);
699   Если (lReferenceParentId != FBXSDK_PROPERTY_ID_NULL)
701     Объявляет — FbxPropertyEntry *lEntry;
702     Тело цикла — do
704       Записывает в pId значение GetMinimumPropertyIdAndEntry(pId, &lEntry)
702     Условие продолжения — (pId != FBXSDK_PROPERTY_ID_NULL && lEntry->GetParentId() != lReferenceParentId)
707     Записывает в ret1 значение pId
711 Ветка препроцессора — #ifdef PROPERTY_PAGE_SANITY_CHECK
712   Вызывает FBX_ASSERT(ret0==ret1)
714 Возвращает ret1
```

<a id="sym-1812075"></a>

## FbxPropertyPage::GetFirstDescendent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 721 · function

```
FbxInt FbxPropertyPage::GetFirstDescendent(FbxInt pAnscestorId=FBXSDK_PROPERTY_ID_ROOT) const
```

AST · строки 721–762

```
723 Ветка препроцессора — #ifdef PROPERTY_PAGE_SANITY_CHECK
724   Объявляет — FbxInt ret0 = FBXSDK_PROPERTY_ID_NULL;
725   Если (pAnscestorId!=FBXSDK_PROPERTY_ID_NULL)
726     Объявляет — FbxInt lId = GetMinimumPropertyId(pAnscestorId);
727     Объявляет — FbxInt lParentId = GetParent(lId);
728     Объявляет — const FbxInt lLastId = GetPropertyEntryCount();
730     Цикл с условием — while (lId<lLastId)
731       Если ( lParentId!=FBXSDK_PROPERTY_ID_NULL && IsDescendentOf(lId,pAnscestorId) )
733         Записывает в ret0 значение lId
734         Выходит из ближайшего цикла или switch — break;
736       Записывает в lParentId значение GetParent(++lId)
740 Объявляет — FbxInt ret1 = FBXSDK_PROPERTY_ID_NULL;
741 Объявляет — FbxInt lId = pAnscestorId;
742 Объявляет — FbxPropertyEntry* lEntry;
743 Если (pAnscestorId != FBXSDK_PROPERTY_ID_NULL)
745   Цикл — for(;;)
747     Записывает в lId значение GetMinimumPropertyIdAndEntry(lId, &lEntry)
748     Если (lId == FBXSDK_PROPERTY_ID_NULL)
749       Выходит из ближайшего цикла или switch — break;
750     Если (lEntry->GetParentId() != FBXSDK_PROPERTY_ID_NULL && IsDescendentOf(lId, pAnscestorId))
752       Записывает в ret1 значение lId
753       Выходит из ближайшего цикла или switch — break;
758 Ветка препроцессора — #ifdef PROPERTY_PAGE_SANITY_CHECK
759   Вызывает FBX_ASSERT(ret0==ret1)
761 Возвращает ret1
```

<a id="sym-1812076"></a>

## FbxPropertyPage::GetNextDescendent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 769 · function

```
FbxInt FbxPropertyPage::GetNextDescendent(FbxInt pAnscestorId,FbxInt pId) const
```

AST · строки 769–815

```
771 Ветка препроцессора — #ifdef PROPERTY_PAGE_SANITY_CHECK
772   Объявляет — FbxInt pIdBackup = pId;
773   Объявляет — FbxInt ret0 = FBXSDK_PROPERTY_ID_NULL;
774   Если (pId!=FBXSDK_PROPERTY_ID_NULL)
775     Объявляет — FbxInt lParentId = GetParent(++pId);
776     Объявляет — const FbxInt lLastId = GetPropertyEntryCount();
778     Цикл с условием — while (pId<lLastId)
781       Если ( lParentId != FBXSDK_PROPERTY_ID_NULL && IsDescendentOf(pId, pAnscestorId) )
783         Записывает в ret0 значение pId
784         Выходит из ближайшего цикла или switch — break;
787       Записывает в lParentId значение GetParent(++pId)
791   Записывает в pId значение pIdBackup
793 Объявляет — FbxInt ret1 = FBXSDK_PROPERTY_ID_NULL;
794 Если (pId != FBXSDK_PROPERTY_ID_NULL)
796   Объявляет — FbxPropertyEntry* lEntry;
797   Цикл — for(;;)
799     Записывает в pId значение GetMinimumPropertyIdAndEntry(pId, &lEntry)
800     Если (pId == FBXSDK_PROPERTY_ID_NULL)
801       Выходит из ближайшего цикла или switch — break;
802     Если (lEntry->GetParentId() != FBXSDK_PROPERTY_ID_NULL && IsDescendentOf(pId, pAnscestorId) )
804       Записывает в ret1 значение pId
805       Выходит из ближайшего цикла или switch — break;
810 Ветка препроцессора — #ifdef PROPERTY_PAGE_SANITY_CHECK
811   Вызывает FBX_ASSERT(ret0==ret1)
813 Возвращает ret1
```

<a id="sym-1812077"></a>

## FbxPropertyPage::FastFind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 817 · function

```
FbxInt FbxPropertyPage::FastFind(FbxInt pId,const char * pName,FbxPropertyPage * pTypeInfo,bool pCaseSensitive)
```

AST · строки 817–872

```
819 Объявляет — FbxInt lId = FBXSDK_PROPERTY_ID_NULL;
821 Объявляет — bool lSlowQuery = true;
822 Если ( mNameMap.mSecond.GetSize() > 0 )
824   Записывает в lSlowQuery значение false
826   Объявляет — NameMap::RecordType* lIterator = mNameMap.mSecond.Find( FbxNameMapKey( pId, pName ) );
827   Если ( !lIterator )
829     Записывает в lId значение FBXSDK_PROPERTY_ID_NULL
831   Иначе
833     Записывает в lId значение lIterator->GetValue()
834     Если (lId != FBXSDK_PROPERTY_ID_NULL && pTypeInfo)
836       Записывает в lSlowQuery значение true
841       Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo), lId );
842       Если (lPropertyInfo)
844         Объявляет — FbxPropertyPage* lTypeInfo2 = lPropertyInfo->GetTypeInfo();
845         Если ( lTypeInfo2 && lTypeInfo2->Is(pTypeInfo) )
847           Записывает в lSlowQuery значение false
854 Если (!lSlowQuery)
855   Возвращает lId
859 Записывает в lId значение GetChild(pId)
860 Объявляет — FbxStringSymbol lSearchSymbol( pName );
861 Цикл с условием — while( lId != FBXSDK_PROPERTY_ID_NULL )
862   Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo), lId );
863   Если ( (!pTypeInfo || lPropertyInfo->GetTypeInfo()->Is(pTypeInfo)) && ((!pCaseSensitive && FBXSDK_stricmp(lPropertyInfo->GetName(),pName)==0) || (pCaseSensitive && lPropertyInfo->GetName() == lSearchSymbol)) )
866     Возвращает lId
868   Записывает в lId значение GetSibling(lId)
871 Возвращает FBXSDK_PROPERTY_ID_NULL
```

<a id="sym-1812078"></a>

## FbxPropertyPage::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 874 · function

```
FbxInt FbxPropertyPage::Find(FbxInt pId,const char * pName,FbxPropertyPage * pTypeInfo,bool pCaseSensitive,const char * pChildrenSeparators)
```

AST · строки 874–894

```
876 Если (pChildrenSeparators)
878   Объявляет — FbxInt lId;
879   Объявляет — size_t lFoundIndex = strcspn(pName,pChildrenSeparators);
882   Если (lFoundIndex<strlen(pName))
884     Объявляет — FbxString pRootName;
885     Вызывает pRootName.Append(pName,lFoundIndex)
886     Записывает в lId значение FastFind(pId,pRootName.Buffer(),NULL,pCaseSensitive)
887     Возвращает lId != FBXSDK_PROPERTY_ID_NULL ? Find(lId,pName+lFoundIndex+1,pTypeInfo,pCaseSensitive,pChildrenSeparators) : lId
888   Иначе
889     Возвращает FastFind(pId,pName,pTypeInfo,pCaseSensitive)
891 Иначе
892   Возвращает FastFind(pId,pName,pTypeInfo,pCaseSensitive)
```

<a id="sym-1812079"></a>

## FbxPropertyPage::AddEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 897 · function

```
int FbxPropertyPage::AddEnumValue(FbxInt pId,const char * pStringValue)
```

AST · строки 897–902

```
899 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
901 Возвращает lPropertyInfo ? lPropertyInfo->AddEnumValue(pStringValue) : - 1
```

<a id="sym-1812080"></a>

## FbxPropertyPage::InsertEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 904 · function

```
void FbxPropertyPage::InsertEnumValue(FbxInt pId,int pIndex,const char * pStringValue)
```

AST · строки 904–909

```
906 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
908 Если (lPropertyInfo)
908   Вызывает lPropertyInfo->InsertEnumValue(pIndex,pStringValue)
```

<a id="sym-1812081"></a>

## FbxPropertyPage::GetEnumCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 911 · function

```
int FbxPropertyPage::GetEnumCount(FbxInt pId)
```

AST · строки 911–916

```
913 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
915 Возвращает lPropertyInfo ? lPropertyInfo->GetEnumCount() : 0
```

<a id="sym-1812082"></a>

## FbxPropertyPage::SetEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 918 · function

```
void FbxPropertyPage::SetEnumValue(FbxInt pId,int pIndex,const char * pStringValue)
```

AST · строки 918–923

```
920 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
922 Если (lPropertyInfo)
922   Вызывает lPropertyInfo->SetEnumValue(pIndex,pStringValue)
```

<a id="sym-1812083"></a>

## FbxPropertyPage::RemoveEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 925 · function

```
void FbxPropertyPage::RemoveEnumValue(FbxInt pId,int pIndex)
```

AST · строки 925–930

```
927 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
929 Если (lPropertyInfo)
929   Вызывает lPropertyInfo->RemoveEnumValue(pIndex)
```

<a id="sym-1812084"></a>

## FbxPropertyPage::GetEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 932 · function

```
char * FbxPropertyPage::GetEnumValue(FbxInt pId,int pIndex)
```

AST · строки 932–936

```
934 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
935 Возвращает lPropertyInfo ? lPropertyInfo->GetEnumValue(pIndex) : (char*)""
```

<a id="sym-1812085"></a>

## FbxPropertyPage::ClearConnectCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 940 · function

```
void FbxPropertyPage::ClearConnectCache(FbxInt pId)
```

AST · строки 940–950

```
942 Объявляет — FbxPropertyPage* lReferencePage = 0;
943 Объявляет — FbxPropertyConnect* lPropertyConnect = GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pId,&lReferencePage );
947 Если (lPropertyConnect)
948   Вызывает lPropertyConnect->ClearConnectCache()
```

<a id="sym-1812086"></a>

## FbxPropertyPage::WipeAllConnections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 952 · function

```
void FbxPropertyPage::WipeAllConnections(FbxInt pId)
```

AST · строки 952–960

```
954 Объявляет — FbxPropertyPage* lReferencePage = 0;
955 Объявляет — FbxPropertyConnect* lPropertyConnect = GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pId,&lReferencePage );
957 Если (lPropertyConnect)
958   Вызывает lPropertyConnect->WipeAllConnections()
```

<a id="sym-1812087"></a>

## FbxPropertyPage::ConnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 962 · function

```
bool FbxPropertyPage::ConnectSrc(FbxInt pDstId,FbxPropertyPage * pSrcPage,FbxInt pSrcId,FbxConnection::EType pType)
```

AST · строки 962–982

```
964 Объявляет — FbxPropertyEntry* lDstEntry = ChangePropertyEntryState(pDstId,FbxPropertyFlags::eOverride);
965 Объявляет — FbxPropertyEntry* lSrcEntry = pSrcPage->ChangePropertyEntryState(pSrcId,FbxPropertyFlags::eOverride);
966 Объявляет — FbxPropertyConnect* lDstConnect= lDstEntry->Get( FBX_TYPE(FbxPropertyConnect) );
967 Объявляет — FbxPropertyConnect* lSrcConnect= lSrcEntry->Get( FBX_TYPE(FbxPropertyConnect) );
970 Если (!lDstConnect)
971   Записывает в lDstConnect значение FbxPropertyConnect::Create( this,pDstId )
972   Вызывает lDstEntry->Set( lDstConnect )
974 Если (!lSrcConnect)
975   Записывает в lSrcConnect значение FbxPropertyConnect::Create( pSrcPage,pSrcId )
976   Вызывает lSrcEntry->Set( lSrcConnect )
980 Возвращает lDstConnect->ConnectSrc(lSrcConnect,pType)
```

<a id="sym-1812088"></a>

## FbxPropertyPage::DisconnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 984 · function

```
bool FbxPropertyPage::DisconnectSrc(FbxInt pDstId,FbxPropertyPage * pSrcPage,FbxInt pSrcId)
```

AST · строки 984–997

```
986 Объявляет — FbxPropertyPage* lDstReferencePage = 0;
987 Объявляет — FbxPropertyConnect* lDstConnect = GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pDstId,&lDstReferencePage );
988 Объявляет — FbxPropertyPage* lSrcReferencePage = 0;
989 Объявляет — FbxPropertyConnect* lSrcConnect = pSrcPage->GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pSrcId,&lSrcReferencePage );
992 Если (lDstConnect && lSrcConnect && lDstReferencePage==this && lSrcReferencePage==pSrcPage)
994   Возвращает lDstConnect->DisconnectSrc(lSrcConnect)
996 Возвращает false
```

<a id="sym-1812089"></a>

## FbxPropertyPage::IsConnectedSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 999 · function

```
bool FbxPropertyPage::IsConnectedSrc(FbxInt pDstId,FbxPropertyPage * pSrcPage,FbxInt pSrcId)
```

AST · строки 999–1012

```
1001 Объявляет — FbxPropertyPage* lDstReferencePage = 0;
1002 Объявляет — FbxPropertyConnect* lDstConnect = GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pDstId,&lDstReferencePage );
1003 Объявляет — FbxPropertyPage* lSrcReferencePage = 0;
1004 Объявляет — FbxPropertyConnect* lSrcConnect = pSrcPage->GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pSrcId,&lSrcReferencePage );
1007 Если (lDstConnect && lSrcConnect && lDstReferencePage==this && lSrcReferencePage==pSrcPage)
1009   Возвращает lDstConnect->IsConnectedSrc(lSrcConnect)
1011 Возвращает false
```

<a id="sym-1812090"></a>

## FbxPropertyPage::GetSrcCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1014 · function

```
int FbxPropertyPage::GetSrcCount(FbxInt pId,FbxConnectionPointFilter * pFilter)
```

AST · строки 1014–1022

```
1016 Объявляет — FbxPropertyPage* lReferencePage = 0;
1017 Объявляет — FbxPropertyConnect* lPropertyConnect = GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pId,&lReferencePage );
1021 Возвращает (lPropertyConnect && lReferencePage==this) ? lPropertyConnect->GetSrcCount(pFilter) : 0
```

<a id="sym-1812091"></a>

## FbxPropertyPage::GetSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1024 · function

```
bool FbxPropertyPage::GetSrc(FbxInt pId,int pIndex,FbxConnectionPointFilter * pFilter,FbxPropertyPage ** pSrcPage,FbxInt * pSrcId)
```

AST · строки 1024–1042

```
1026 Объявляет — FbxPropertyPage* lReferencePage = 0;
1027 Объявляет — FbxPropertyConnect* lPropertyConnect = GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pId,&lReferencePage );
1031 Если (lPropertyConnect && lReferencePage==this)
1033   Объявляет — FbxPropertyConnect* lSrc = lPropertyConnect->GetSrc(pFilter,pIndex);
1034   Если (lSrc)
1036     Если (pSrcPage)
1036       Записывает в *pSrcPage значение lSrc->GetPage()
1037     Если (pSrcId)
1037       Записывает в *pSrcId значение lSrc->GetPropertyId()
1038     Возвращает true
1041 Возвращает false
```

<a id="sym-1812092"></a>

## FbxPropertyPage::ConnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1044 · function

```
bool FbxPropertyPage::ConnectDst(FbxInt pSrcId,FbxPropertyPage * pDstPage,FbxInt pDstId,FbxConnection::EType pType)
```

Возвращает результат pDstPage->ConnectSrc с аргументами pDstId,this,pSrcId,pType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1044–1047

```
1046 Возвращает pDstPage->ConnectSrc(pDstId,this,pSrcId,pType)
```

<a id="sym-1812093"></a>

## FbxPropertyPage::DisconnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1049 · function

```
bool FbxPropertyPage::DisconnectDst(FbxInt pSrcId,FbxPropertyPage * pDstPage,FbxInt pDstId)
```

Возвращает результат pDstPage->DisconnectSrc с аргументами pDstId,this,pSrcId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1049–1052

```
1051 Возвращает pDstPage->DisconnectSrc(pDstId,this,pSrcId)
```

<a id="sym-1812094"></a>

## FbxPropertyPage::IsConnectedDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1054 · function

```
bool FbxPropertyPage::IsConnectedDst(FbxInt pSrcId,FbxPropertyPage * pDstPage,FbxInt pDstId)
```

Возвращает результат pDstPage->IsConnectedSrc с аргументами pDstId,this,pSrcId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает pDstPage->IsConnectedSrc(pDstId,this,pSrcId)
```

<a id="sym-1812095"></a>

## FbxPropertyPage::GetDstCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1059 · function

```
int FbxPropertyPage::GetDstCount(FbxInt pId,FbxConnectionPointFilter * pFilter)
```

AST · строки 1059–1067

```
1061 Объявляет — FbxPropertyPage* lReferencePage = 0;
1062 Объявляет — FbxPropertyConnect* lPropertyConnect = GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pId,&lReferencePage );
1066 Возвращает (lPropertyConnect && lReferencePage==this) ? lPropertyConnect->GetDstCount(pFilter) : 0
```

<a id="sym-1812096"></a>

## FbxPropertyPage::GetDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1069 · function

```
bool FbxPropertyPage::GetDst(FbxInt pId,int pIndex,FbxConnectionPointFilter * pFilter,FbxPropertyPage ** pDstPage,FbxInt * pDstId)
```

AST · строки 1069–1087

```
1071 Объявляет — FbxPropertyPage* lReferencePage = 0;
1072 Объявляет — FbxPropertyConnect* lPropertyConnect = GetPropertyItem( FBX_TYPE(FbxPropertyConnect),pId,&lReferencePage );
1076 Если (lPropertyConnect && lReferencePage==this)
1078   Объявляет — FbxPropertyConnect* lDst = lPropertyConnect->GetDst(pFilter,pIndex);
1079   Если (lDst)
1081     Если (pDstPage)
1081       Записывает в *pDstPage значение lDst->GetPage()
1082     Если (pDstId)
1082       Записывает в *pDstId значение lDst->GetPropertyId()
1083     Возвращает true
1086 Возвращает false
```

<a id="sym-1812097"></a>

## FbxPropertyPage::HasMinMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1093 · function

```
bool FbxPropertyPage::HasMinMax(FbxInt pId,FbxPropertyInfo::EValueIndex pValueId) const
```

AST · строки 1093–1098

```
1095 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
1097 Возвращает lPropertyInfo ? lPropertyInfo->HasMinMax(pValueId) : false
```

<a id="sym-1812098"></a>

## FbxPropertyPage::GetMinMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1100 · function

```
bool FbxPropertyPage::GetMinMax(FbxInt pId,FbxPropertyInfo::EValueIndex pValueId,void * pValue,EFbxType pValueType)
```

AST · строки 1100–1105

```
1102 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
1104 Возвращает lPropertyInfo ? lPropertyInfo->GetMinMax(pValueId,pValue,pValueType) : false
```

<a id="sym-1812099"></a>

## FbxPropertyPage::SetMinMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1107 · function

```
bool FbxPropertyPage::SetMinMax(FbxInt pId,FbxPropertyInfo::EValueIndex pValueId,const void * pValue,EFbxType pValueType)
```

AST · строки 1107–1112

```
1109 Объявляет — FbxPropertyInfo* lPropertyInfo = GetPropertyItem( FBX_TYPE(FbxPropertyInfo),pId );
1111 Возвращает lPropertyInfo ? lPropertyInfo->SetMinMax(pValueId,pValue,pValueType) : false
```

<a id="sym-1812100"></a>

## FbxPropertyPage::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1116 · function

```
bool FbxPropertyPage::Get(FbxInt pId,void * pValue,EFbxType pValueType)
```

AST · строки 1116–1120

```
1118 Объявляет — FbxPropertyValue* lPropertyValue = GetPropertyItem( FBX_TYPE(FbxPropertyValue),pId );
1119 Возвращает lPropertyValue ? lPropertyValue->Get(pValue,pValueType) : 0
```

<a id="sym-1812101"></a>

## FbxPropertyPage::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1122 · function

```
bool FbxPropertyPage::Set(FbxInt pId,const void * pValue,EFbxType pValueType,bool pCheckValueEquality)
```

AST · строки 1122–1174

```
1124 Если ( pCheckValueEquality )
1126   Объявляет — FbxPropertyPage* lReferencePage = NULL;
1127   Объявляет — FbxPropertyValue* lPropertyValue = GetPropertyItem( FBX_TYPE(FbxPropertyValue),pId,&lReferencePage );
1128   Операция — union { void* lCurrentValue; char buffer[sizeof(FbxDouble4x4)]; }
1132   Вызывает FBX_ASSERT(sizeof(buffer) >= FbxTypeSizeOf(pValueType))
1133   Объявляет — bool lValuesEqual = false;
1134   Объявляет — bool lValueChanged = false;
1135   Если ( lReferencePage && lReferencePage != this )
1138     Если ( lPropertyValue )
1140       Вызывает FbxTypeAllocate(pValueType, lCurrentValue, sizeof(buffer))
1141       Вызывает lPropertyValue->Get( &lCurrentValue, pValueType )
1142       Записывает в lValuesEqual значение FbxTypeCompare( pValue, &lCurrentValue, pValueType )
1143       Вызывает FbxTypeDeallocate(pValueType, lCurrentValue, sizeof(buffer))
1146   Иначе
1148     Объявляет — FbxPropertyPage* lReferencePage2 = NULL;
1149     Объявляет — FbxPropertyValue* lPropertyValue2 = mInstanceOf ? mInstanceOf->GetPropertyItem( FBX_TYPE(FbxPropertyValue),pId,&lReferencePage2 ) : NULL;
1150     Если ( lReferencePage2 && lPropertyValue2 )
1152       Вызывает FbxTypeAllocate(pValueType, lCurrentValue, sizeof(buffer))
1154       Вызывает lPropertyValue2->Get( &lCurrentValue, pValueType )
1155       Записывает в lValuesEqual значение FbxTypeCompare( pValue, &lCurrentValue, pValueType )
1156       Вызывает FbxTypeDeallocate(pValueType, lCurrentValue, sizeof(buffer))
1158       Если ( lValuesEqual )
1160         Вызывает ChangePropertyItemState( FBX_TYPE(FbxPropertyValue), pId, FbxPropertyFlags::eInherit )
1161         Записывает в lValueChanged значение true
1168   Если ( lValuesEqual )
1169     Возвращает lValueChanged
1172 Объявляет — FbxPropertyValue* lPropertyValue = ChangePropertyItemState( FBX_TYPE(FbxPropertyValue),pId,FbxPropertyFlags::eOverride );
1173 Возвращает lPropertyValue ? lPropertyValue->Set(pValue,pValueType) : false
```

<a id="sym-1812102"></a>

## FbxPropertyPage::GetValueInherit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1176 · function

```
FbxPropertyFlags::EInheritType FbxPropertyPage::GetValueInherit(FbxInt pId,bool pCheckInstanceOf) const
```

AST · строки 1176–1200

```
1178 Объявляет — FbxPropertyPage* lReferencePage = NULL;
1179 Вызывает GetPropertyItem(FBX_TYPE(FbxPropertyValue), pId, &lReferencePage)
1182 Если ( !pCheckInstanceOf )
1184   Возвращает lReferencePage == this ? FbxPropertyFlags::eOverride : FbxPropertyFlags::eInherit
1186 Иначе
1188   Если ( lReferencePage == this )
1188     Возвращает FbxPropertyFlags::eOverride
1189   Иначе
1189     Если ( !lReferencePage->mInstanceOf )
1189       Возвращает FbxPropertyFlags::eInherit
1192   Объявляет — FbxPropertyValue* lPropertyValue = lReferencePage->mInstanceOf->GetPropertyItem( FBX_TYPE(FbxPropertyValue), pId );
1198   Возвращает lPropertyValue ? FbxPropertyFlags::eOverride : FbxPropertyFlags::eInherit
```

<a id="sym-1812103"></a>

## FbxPropertyPage::SetValueInherit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1202 · function

```
bool FbxPropertyPage::SetValueInherit(FbxInt pId,FbxPropertyFlags::EInheritType pType)
```

AST · строки 1202–1212

```
1205 Если ( FbxPropertyFlags::eDeleted == pType )
1206   Возвращает false
1208 Вызывает ChangePropertyItemState( FBX_TYPE(FbxPropertyValue), pId, pType )
1211 Возвращает GetValueInherit(pId, false) == pType
```

<a id="sym-1812104"></a>

## FbxPropertyPage::GetDefaultValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1214 · function

```
bool FbxPropertyPage::GetDefaultValue(FbxInt pId,void * pValue,EFbxType pValueType) const
```

AST · строки 1214–1220

```
1216 Объявляет — FbxPropertyPage* lReferencePage = GetFirstPropertyItem( pId, FBX_TYPE(FbxPropertyValue) );
1217 Объявляет — FbxPropertyValue* lPropertyValue = lReferencePage ? lReferencePage->GetPropertyItem( FBX_TYPE(FbxPropertyValue), pId ) : NULL;
1219 Возвращает lPropertyValue ? lPropertyValue->Get( pValue, pValueType ) : false
```

<a id="sym-1812105"></a>

## FbxPropertyPage::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1224 · function

```
bool FbxPropertyPage::Set(FbxInt pId,const T & pValue)
```

AST · строки 1224–1224

```
1224 Возвращает Set( pId,&pValue,FbxTypeOf(pValue),true )
```

<a id="sym-1812106"></a>

## FbxPropertyPage::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1225 · function

```
T FbxPropertyPage::Get(FbxInt pId,const T * pFBX_TYPE)
```

AST · строки 1225–1225

```
1225 Объявляет — T lValue;
1225 Вызывает Get( pId,&lValue,FbxTypeOf(lValue) )
1225 Возвращает lValue
```

<a id="sym-1812107"></a>

## FbxPropertyPage::SetDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1228 · function

```
void FbxPropertyPage::SetDataPtr(void * pDataPtr)
```

Выполняет присваивание mDataPtr из pDataPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1228–1228

```
1228 Записывает в mDataPtr значение pDataPtr
```

<a id="sym-1812108"></a>

## FbxPropertyPage::GetDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1229 · function

```
void * FbxPropertyPage::GetDataPtr() const
```

AST · строки 1229–1229

```
1229 Возвращает mDataPtr
```

<a id="sym-1812109"></a>

## FbxPropertyPage::PushPropertiesToParentInstance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1233 · function

```
void FbxPropertyPage::PushPropertiesToParentInstance()
```

AST · строки 1233–1285

```
1235 Если (mInstanceOf)
1236   Объявляет — const int lCount = GetPropertyEntryCount();
1239   Цикл — for( int i = 0; i < lCount; ++i )
1241     Объявляет — FbxPropertyEntry* lParentEntry = mInstanceOf->ChangePropertyEntryState( (FbxInt)i,FbxPropertyFlags::eOverride );
1242     Объявляет — FbxPropertyEntry* lEntry = GetPropertyEntry( (FbxInt)i );
1244     Если ( !lParentEntry )
1246       Записывает в lParentEntry значение FbxPropertyEntry::Create( lEntry->GetParentId(), 0, 0, 0 )
1247       Вызывает mInstanceOf->mEntryMap.Insert( i, lParentEntry )
1253     Вызывает FBX_ASSERT( lParentEntry )
1258     Если (lParentEntry)
1259       Вызывает lParentEntry->Set( lEntry->Get(FBX_TYPE(FbxPropertyInfo)) )
1260       Вызывает lParentEntry->Set( lEntry->Get(FBX_TYPE(FbxPropertyValue)) )
1261       Вызывает lParentEntry->Set( lEntry->Get(FBX_TYPE(FbxPropertyFlags)) )
1280     Вызывает ChangePropertyItemState(FBX_TYPE(FbxPropertyInfo), i,FbxPropertyFlags::eInherit)
1281     Вызывает ChangePropertyItemState(FBX_TYPE(FbxPropertyValue), i,FbxPropertyFlags::eInherit)
1282     Вызывает ChangePropertyItemState(FBX_TYPE(FbxPropertyFlags), i,FbxPropertyFlags::eInherit)
```

<a id="sym-1812110"></a>

## FbxPropertyPage::GetInstanceOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1287 · function

```
const FbxPropertyPage * FbxPropertyPage::GetInstanceOf() const
```

AST · строки 1287–1287

```
1287 Возвращает mInstanceOf
```

<a id="sym-1812111"></a>

## FbxPropertyPage::GetInstanceOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1288 · function

```
FbxPropertyPage * FbxPropertyPage::GetInstanceOf()
```

AST · строки 1288–1288

```
1288 Возвращает mInstanceOf
```

<a id="sym-1812112"></a>

## FbxPropertyPage::GetInstances

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1290 · function

```
const FbxArray<FbxPropertyPage * > & FbxPropertyPage::GetInstances() const
```

Границы Ctags · строки 1290–1290

```
1290 Возвращает mInstances
```

<a id="sym-1812113"></a>

## FbxPropertyPage::GetInstances

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1291 · function

```
FbxArray<FbxPropertyPage * > & FbxPropertyPage::GetInstances()
```

Границы Ctags · строки 1291–1291

```
1291 Возвращает mInstances
```

<a id="sym-1812114"></a>

## FbxPropertyPage::GetFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1296 · function

```
FbxPropertyFlags::EFlags FbxPropertyPage::GetFlags(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT) const
```

AST · строки 1296–1313

```
1298 Объявляет — FbxPropertyPage* lFoundIn = NULL;
1299 Объявляет — FbxPropertyFlags* lPropertyFlags = GetPropertyItem( FBX_TYPE(FbxPropertyFlags), pId, &lFoundIn );
1300 Объявляет — FbxPropertyFlags::EFlags lFlags = FbxPropertyFlags::eNone;
1302 Если ( lPropertyFlags )
1304   Если ( !mInstanceOf )
1305     Записывает в lFlags значение lPropertyFlags->GetFlags()
1306   Иначе
1308     Записывает в lFlags значение mInstanceOf->GetFlags(pId)
1309     Записывает в lFlags значение lPropertyFlags->GetMergedFlags(lFlags)
1312 Возвращает lFlags
```

<a id="sym-1812115"></a>

## FbxPropertyPage::ModifyFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1315 · function

```
bool FbxPropertyPage::ModifyFlags(FbxInt pId=FBXSDK_PROPERTY_ID_ROOT,FbxPropertyFlags::EFlags pFlags=FbxPropertyFlags::eNone,bool pValue=true,bool pCheckFlagEquality=true)
```

AST · строки 1315–1353

```
1317 Если ( pCheckFlagEquality )
1319   Объявляет — FbxPropertyPage* lFoundIn = NULL;
1320   Объявляет — FbxPropertyFlags* lFlag = GetPropertyItem( FBX_TYPE(FbxPropertyFlags), pId, &lFoundIn );
1322   Если ( lFlag )
1324     Если ( lFoundIn == this )
1327       Вызывает lFlag->ModifyFlags( pFlags, pValue )
1330       Объявляет — FbxPropertyFlags* lInheritedFlags = mInstanceOf ? mInstanceOf->GetPropertyItem( FBX_TYPE(FbxPropertyFlags), pId ) : NULL;
1331       Если ( lInheritedFlags && lInheritedFlags->Equal( *lFlag, pFlags ) )
1333         Вызывает lFlag->UnsetMask( pFlags )
1335         Если ( lFlag->GetMask() == 0 )
1336           Вызывает ChangePropertyItemState( FBX_TYPE(FbxPropertyFlags), pId, FbxPropertyFlags::eInherit )
1338         Возвращает true
1341     Иначе
1344       Объявляет — FbxPropertyFlags lNewValues( pFlags );
1345       Если ( lFlag->Equal( lNewValues, pFlags ) )
1346         Возвращает true
1351 Объявляет — FbxPropertyFlags* lPropertyFlags = ChangePropertyItemState(FBX_TYPE(FbxPropertyFlags), pId, FbxPropertyFlags::eOverride);
1352 Возвращает lPropertyFlags ? lPropertyFlags->ModifyFlags( pFlags, pValue ) : false
```

<a id="sym-1812116"></a>

## FbxPropertyPage::GetFlagsInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1355 · function

```
FbxPropertyFlags::EInheritType FbxPropertyPage::GetFlagsInheritType(FbxPropertyFlags::EFlags pFlags,bool pCheckInstanceOf,FbxInt pId=FBXSDK_PROPERTY_ID_ROOT) const
```

AST · строки 1355–1389

```
1357 Объявляет — FbxPropertyPage* lFoundIn = NULL;
1358 Объявляет — FbxPropertyFlags* lPropertyFlags = GetPropertyItem( FBX_TYPE(FbxPropertyFlags), pId, &lFoundIn );
1360 Если ( !pCheckInstanceOf )
1361   Возвращает lFoundIn != this ? FbxPropertyFlags::eInherit : ( lPropertyFlags ? lPropertyFlags->GetFlagsInheritType(pFlags) : FbxPropertyFlags::eInherit )
1362 Иначе
1368   Объявляет — FbxPropertyPage* lRefPage = lFoundIn;
1369   Объявляет — bool lFoundOverride = false;
1370   Цикл с условием — while( lRefPage )
1372     Записывает в lPropertyFlags значение lRefPage->GetPropertyItem( FBX_TYPE(FbxPropertyFlags), pId )
1374     Если ( !lPropertyFlags )
1375       Выходит из ближайшего цикла или switch — break;
1377     Если ( lPropertyFlags->GetFlagsInheritType( pFlags ) == FbxPropertyFlags::eOverride )
1379       Если ( this == lRefPage || lFoundOverride )
1380         Возвращает FbxPropertyFlags::eOverride
1381       Иначе
1382         Записывает в lFoundOverride значение true
1384     Записывает в lRefPage значение lRefPage->mInstanceOf
1387   Возвращает FbxPropertyFlags::eInherit
```

<a id="sym-1812117"></a>

## FbxPropertyPage::SetFlagsInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1391 · function

```
bool FbxPropertyPage::SetFlagsInheritType(FbxPropertyFlags::EInheritType pInheritType,FbxPropertyFlags::EFlags pFlags,FbxInt pId=FBXSDK_PROPERTY_ID_ROOT)
```

AST · строки 1391–1423

```
1393 Объявляет — FbxPropertyPage* lFoundIn = NULL;
1394 Объявляет — FbxPropertyFlags* lPropertyFlags = NULL;
1396 Если ( FbxPropertyFlags::eOverride == pInheritType )
1398   Записывает в lPropertyFlags значение ChangePropertyItemState( FBX_TYPE(FbxPropertyFlags), pId, FbxPropertyFlags::eOverride )
1401   Объявляет — FbxPropertyFlags* lParentFlags = mInstanceOf ? mInstanceOf->GetPropertyItem( FBX_TYPE(FbxPropertyFlags), pId ) : NULL;
1402   Если ( lParentFlags && lPropertyFlags )
1404     Объявляет — FbxPropertyFlags::EFlags lParentValues = lParentFlags->GetFlags();
1405     Вызывает lPropertyFlags->SetFlags( pFlags, lParentValues )
1406     Возвращает lPropertyFlags->SetMask( pFlags )
1409   Возвращает false
1411 Иначе
1411   Если ( FbxPropertyFlags::eInherit == pInheritType )
1413     Записывает в lPropertyFlags значение GetPropertyItem(FBX_TYPE(FbxPropertyFlags), pId, &lFoundIn)
1414     Если ( !lPropertyFlags )
1414       Возвращает false
1415     Если ( lFoundIn != this )
1415       Возвращает true
1416     Вызывает lPropertyFlags->UnsetMask( pFlags )
1417     Если ( lPropertyFlags->GetMask() == 0 )
1418       Вызывает ChangePropertyItemState( FBX_TYPE(FbxPropertyFlags), pId, FbxPropertyFlags::eInherit )
1420     Возвращает true
1422 Возвращает false
```

<a id="sym-1812118"></a>

## FbxPropertyPage::BeginCreateOrFindProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1425 · function

```
void FbxPropertyPage::BeginCreateOrFindProperty()
```

AST · строки 1425–1446

```
1427 Если ( 0 == mNameMap.mFirst )
1429   Вызывает mNameMap.mSecond.Reserve(20)
1432   Объявляет — FbxInt lFoundId = FBXSDK_PROPERTY_ID_ROOT;
1433   Объявляет — FbxPropertyEntry* lEntry = GetPropertyEntry(lFoundId);
1434   Цикл с условием — while(lFoundId != FBXSDK_PROPERTY_ID_NULL)
1436     Объявляет — FbxPropertyInfo* lInfo = lEntry->Get(FBX_TYPE(FbxPropertyInfo));
1438     Если (lInfo)
1440       Вызывает mNameMap.mSecond.Insert(FbxNameMapKey(lEntry->GetParentId(), lInfo->GetName()), lFoundId)
1442     Записывает в lFoundId значение GetMinimumPropertyIdAndEntry(lFoundId, &lEntry)
1444   Операция — mNameMap.mFirst++
```

<a id="sym-1812119"></a>

## FbxPropertyPage::EndCreateOrFindProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1448 · function

```
void FbxPropertyPage::EndCreateOrFindProperty()
```

AST · строки 1448–1455

```
1450 Если ( mNameMap.mFirst > 0 )
1452   Если ( --(mNameMap.mFirst) == 0 )
1453     Вызывает mNameMap.mSecond.Clear()
```

<a id="sym-1812120"></a>

## FbxPropertyPage::FbxPropertyPage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1458 · function

```
FbxPropertyPage::FbxPropertyPage(FbxPropertyPage * pInstanceOf=0)
```

AST · строки 1458–1485

```
1459 Инициализирует — : mInstanceOf(0) , mDataPtr(0) , mPropNextId(0)
1463 Вызывает mEntryMap.Reserve(32)
1464 Записывает в mNameMap.mFirst значение 0
1467 Если ( !pInstanceOf )
1469   Записывает в mPropNextId значение FbxNew< FbxPropertyIdGenerator >()
1470   Вызывает mPropNextId->IncRef()
1473   Вызывает Add(FBXSDK_PROPERTY_ID_NULL,"",eFbxUndefined)
1478 Записывает в mInstanceOf значение pInstanceOf
1479 Если (mInstanceOf)
1480   Вызывает mInstanceOf->mInstances.Add(this)
1482   Записывает в mPropNextId значение mInstanceOf->mPropNextId
1483   Вызывает mPropNextId->IncRef()
```

<a id="sym-1812121"></a>

## FbxPropertyPage::FbxPropertyPage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1486 · function

```
FbxPropertyPage::FbxPropertyPage(const char * pName,EFbxType pType)
```

AST · строки 1486–1499

```
1487 Инициализирует — : mInstanceOf(0) , mDataPtr(0) , mPropNextId(0)
1491 Вызывает mEntryMap.Reserve(32)
1492 Записывает в mNameMap.mFirst значение 0
1494 Записывает в mPropNextId значение FbxNew< FbxPropertyIdGenerator >()
1495 Вызывает mPropNextId->IncRef()
1498 Вызывает Add(FBXSDK_PROPERTY_ID_NULL,pName,pType)
```

<a id="sym-1812122"></a>

## FbxPropertyPage::FbxPropertyPage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1500 · function

```
FbxPropertyPage::FbxPropertyPage(const char * pName,FbxPropertyPage * pTypeInfo)
```

AST · строки 1500–1513

```
1501 Инициализирует — : mInstanceOf(0) , mDataPtr(0) , mPropNextId(0)
1505 Вызывает mEntryMap.Reserve(32)
1506 Записывает в mNameMap.mFirst значение 0
1508 Записывает в mPropNextId значение FbxNew< FbxPropertyIdGenerator >()
1509 Вызывает mPropNextId->IncRef()
1512 Вызывает Add(FBXSDK_PROPERTY_ID_NULL,pName,pTypeInfo)
```

<a id="sym-1812123"></a>

## FbxPropertyPage::~FbxPropertyPage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1514 · function

```
FbxPropertyPage::~FbxPropertyPage()
```

AST · строки 1514–1555

```
1517 Объявляет — int i = 0, j = 0;
1518 Цикл — for( i = 0; i < mInstances.GetCount(); ++i )
1520   Цикл — for( j = 0; j < GetPropertyEntryCount(); ++j )
1522     Если ( mInstances[i]->ChangePropertyEntryState((FbxInt)j, FbxPropertyFlags::eOverride) )
1526       Вызывает mInstances[i]->ChangePropertyItemState( FBX_TYPE(FbxPropertyInfo), (FbxInt)j, FbxPropertyFlags::eOverride )
1527       Вызывает mInstances[i]->ChangePropertyItemState( FBX_TYPE(FbxPropertyValue), (FbxInt)j, FbxPropertyFlags::eOverride )
1530       Вызывает mInstances[i]->SetFlagsInheritType(FbxPropertyFlags::eOverride, FbxPropertyFlags::eAllFlags, (FbxInt)j )
1535   Записывает в mInstances[i]->mInstanceOf значение NULL
1538 Вызывает FbxMapDestroy(mEntryMap)
1540 Если (mInstanceOf)
1541   Объявляет — int lIndex = mInstanceOf->mInstances.Find(this);
1542   Объявляет — int lLastItem = mInstanceOf->mInstances.GetCount() - 1;
1543   Если (lIndex != lLastItem)
1544     Вызывает mInstanceOf->mInstances.SetAt(lIndex, mInstanceOf->mInstances[lLastItem])
1545   Вызывает mInstanceOf->mInstances.RemoveAt(lLastItem)
1550 Вызывает mPropNextId->DecRef()
1551 Записывает в mPropNextId значение NULL
1553 Записывает в mInstanceOf значение NULL
1554 Вызывает mInstances.Clear()
```

<a id="sym-1812124"></a>

## FbxPropertyPage::Is

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1557 · function

```
bool FbxPropertyPage::Is(FbxPropertyPage * pPage)
```

Результат определяет оператор == для левого операнда this и правого операнда pPage.

AST · строки 1557–1561

```
1560 Возвращает this==pPage
```

<a id="sym-1812125"></a>

## FbxPropertyPage::GetMinimumPropertyId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1571 · function

```
FbxInt FbxPropertyPage::GetMinimumPropertyId(FbxInt pId,bool pIncrementIfNone=true) const
```

AST · строки 1571–1593

```
1573 Если ( pId == FBXSDK_PROPERTY_ID_NULL )
1574   Записывает в pId значение FBXSDK_PROPERTY_ID_ROOT
1576 Объявляет — FbxInt lMin = FBXSDK_PROPERTY_ID_NULL;
1577 Объявляет — const EntryMap::RecordType* lElement = mEntryMap.UpperBound(pId);
1578 Если (NULL != lElement)
1580   Записывает в lMin значение lElement->GetKey()
1583 Объявляет — FbxInt lParentMin = mInstanceOf ? mInstanceOf->GetMinimumPropertyId(pId,false) : FBXSDK_PROPERTY_ID_NULL;
1585 Объявляет — bool lParentNull = lParentMin == FBXSDK_PROPERTY_ID_NULL;
1586 Объявляет — bool lMinNull = lMin == FBXSDK_PROPERTY_ID_NULL;
1588 Если ( lParentNull && lMinNull )
1588   Возвращает pIncrementIfNone ? pId+1 : FBXSDK_PROPERTY_ID_NULL
1589 Иначе
1589   Если ( lMinNull )
1589     Записывает в lMin значение lParentMin
1590   Иначе
1590     Если ( !lParentNull )
1590       Записывает в lMin значение lMin < lParentMin ? lMin : lParentMin
1592 Возвращает lMin
```

<a id="sym-1812126"></a>

## FbxPropertyPage::GetMinimumPropertyIdAndEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1600 · function

```
FbxInt FbxPropertyPage::GetMinimumPropertyIdAndEntry(FbxInt pId,FbxPropertyEntry ** pEntry) const
```

AST · строки 1600–1634

```
1602 Объявляет — FbxInt lFoundId = FBXSDK_PROPERTY_ID_NULL;
1603 Объявляет — FbxPropertyEntry* lFoundEntry = NULL;
1604 Если ( pId == FBXSDK_PROPERTY_ID_NULL )
1605   Записывает в pId значение FBXSDK_PROPERTY_ID_ROOT
1607 Объявляет — const EntryMap::RecordType* lElement = mEntryMap.UpperBound(pId);
1608 Если (NULL != lElement)
1610   Записывает в lFoundId значение lElement->GetKey()
1611   Записывает в lFoundEntry значение lElement->GetValue()
1614 Объявляет — FbxPropertyEntry* lParentEntry = NULL;
1615 Объявляет — FbxInt lParentMin = mInstanceOf ? mInstanceOf->GetMinimumPropertyIdAndEntry(pId, &lParentEntry) : FBXSDK_PROPERTY_ID_NULL;
1617 Объявляет — bool lParentNull = lParentMin == FBXSDK_PROPERTY_ID_NULL;
1618 Объявляет — bool lMinNull = lFoundId == FBXSDK_PROPERTY_ID_NULL;
1620 Если ( lMinNull && !lParentNull )
1622   Записывает в lFoundId значение lParentMin
1623   Записывает в lFoundEntry значение lParentEntry
1625 Иначе
1625   Если ( !lMinNull && !lParentNull )
1627     Записывает в lFoundId значение lFoundId < lParentMin ? lFoundId : lParentMin
1628     Записывает в lFoundEntry значение lFoundId < lParentMin ? lFoundEntry : lParentEntry
1631 Если (pEntry)
1632   Записывает в *pEntry значение lFoundEntry
1633 Возвращает lFoundId
```

<a id="sym-1812127"></a>

## FbxPropertyPage::GetPropertyEntryCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1636 · function

```
int FbxPropertyPage::GetPropertyEntryCount() const
```

AST · строки 1636–1648

```
1638 Объявляет — int lCount = 0;
1639 Объявляет — const EntryMap::RecordType* lElement = mEntryMap.Maximum();
1641 Если (NULL != lElement)
1643   Записывает в lCount значение lElement->GetKey() + 1
1646 Объявляет — int lParentCount = mInstanceOf ? mInstanceOf->GetPropertyEntryCount() : 0;
1647 Возвращает lParentCount > lCount ? lParentCount : lCount
```

<a id="sym-1812128"></a>

## FbxPropertyPage::GetPropertyEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1650 · function

```
FbxPropertyEntry * FbxPropertyPage::GetPropertyEntry(FbxInt pIndex,FbxPropertyPage ** pFoundIn=0) const
```

AST · строки 1650–1668

```
1652 Объявляет — const EntryMap::RecordType* lElement = mEntryMap.Find(pIndex);
1653 Если (NULL != lElement)
1655   Если ( pFoundIn )
1657     Записывает в *pFoundIn значение const_cast<FbxPropertyPage*>(this)
1659   Возвращает lElement->GetValue()
1662 Если ( pFoundIn )
1664   Записывает в *pFoundIn значение 0
1667 Возвращает mInstanceOf ? mInstanceOf->GetPropertyEntry(pIndex,pFoundIn) : 0
```

<a id="sym-1812129"></a>

## FbxPropertyPage::ChangePropertyEntryState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1670 · function

```
FbxPropertyEntry * FbxPropertyPage::ChangePropertyEntryState(FbxInt pIndex,FbxPropertyFlags::EInheritType pInheritType)
```

AST · строки 1670–1692

```
1672 Объявляет — FbxPropertyPage* lReferencePage = 0;
1673 Объявляет — FbxPropertyEntry* lReferenceEntry = GetPropertyEntry(pIndex,&lReferencePage);
1675 Если (pInheritType==FbxPropertyFlags::eOverride)
1676   Если (lReferencePage==this)
1677     Возвращает lReferenceEntry
1678   Иначе
1678     Если (lReferenceEntry)
1680       Объявляет — FbxPropertyEntry* lEntry = FbxPropertyEntry::Create(lReferenceEntry->GetParentId(),0,0,0);
1681       Вызывает mEntryMap.Insert( pIndex, lEntry )
1683       Возвращает lEntry
1685 Иначе
1686   Если (lReferenceEntry && (lReferencePage==this))
1687     Вызывает mEntryMap.Remove(pIndex)
1688     Вызывает lReferenceEntry->Destroy()
1691 Возвращает 0
```

<a id="sym-1812130"></a>

## FbxPropertyPage::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 1694 · function

```
FbxInt FbxPropertyPage::Add(FbxInt pParentId,FbxPropertyInfo * pInfo,FbxPropertyValue * pValue,FbxPropertyConnect * pConnect,bool pRecursive=true)
```

AST · строки 1694–1730

```
1696 Объявляет — FbxInt lId = mPropNextId->GetNextIdAndInc();
1697 Объявляет — FbxPropertyEntry* lEntry = FbxPropertyEntry::Create(pParentId,pInfo,pValue,pConnect);
1701 Объявляет — FbxPropertyFlags* lFlags = lEntry->Get( FBX_TYPE(FbxPropertyFlags) );
1702 Если ( lFlags )
1702   Вызывает lFlags->ModifyFlags( FbxPropertyFlags::eAllFlags, false )
1704 Вызывает mEntryMap.Insert( lId, lEntry )
1708 Если ( mNameMap.mSecond.GetSize() > 0 )
1709   Вызывает mNameMap.mSecond.Insert( FbxNameMapKey( pParentId, pInfo->GetName()), lId )
1713 Если (pRecursive)
1714   Объявляет — FbxPropertyPage* lTypeInfo = pInfo->GetTypeInfo();
1715   Если (lTypeInfo)
1716     Объявляет — FbxInt lChildId;
1717     Записывает в lChildId значение lTypeInfo->GetChild()
1718     Цикл с условием — while (lChildId!=FBXSDK_PROPERTY_ID_NULL)
1719       Объявляет — FbxPropertyInfo* lPropertyInfo = lTypeInfo->GetPropertyItem( FBX_TYPE(FbxPropertyInfo),lChildId );
1720       Объявляет — FbxPropertyValue* lPropertyValue = lTypeInfo->GetPropertyItem( FBX_TYPE(FbxPropertyValue),lChildId );
1721       Объявляет — FbxPropertyConnect* lPropertyConnect = lTypeInfo->GetPropertyItem( FBX_TYPE(FbxPropertyConnect),lChildId );
1723       Вызывает Add ( lId, lPropertyInfo ? lPropertyInfo->Clone(this) : 0 , lPropertyValue ? lPropertyValue->Clone(this) : 0, lPropertyConnect ? lPropertyConnect->Clone(this) : 0 )
1725       Записывает в lChildId значение lTypeInfo->GetSibling(lChildId )
1729 Возвращает lId
```

<a id="sym-1812131"></a>

## FbxColor::FbxColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 65 · prototype

```
FbxColor::FbxColor()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1812132"></a>

## FbxColor::FbxColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 73 · prototype

```
FbxColor::FbxColor(const double pRed,const double pGreen,const double pBlue,const double pAlpha=1.0)
```

Комментарий исходника

```
Constructor.
\param pRed       The Red component value.
\param pGreen     The Green component value.
\param pBlue      The Blue component value.
\param pAlpha     The alpha value of the color.
```

<a id="sym-1812133"></a>

## FbxColor::FbxColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 74 · prototype

```
FbxColor::FbxColor(const FbxDouble3 & pRGB,const double pAlpha=1.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812134"></a>

## FbxColor::FbxColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 75 · prototype

```
FbxColor::FbxColor(const FbxDouble4 & pRGBA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812135"></a>

## FbxColor::~FbxColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 78 · prototype

```
FbxColor::~FbxColor()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1812136"></a>

## FbxColor::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 86 · prototype

```
void FbxColor::Set(const double pRed,const double pGreen,const double pBlue,const double pAlpha=1.0)
```

Комментарий исходника

```
Re-initialize the color object with their new values.
\param pRed       The Red component value.
\param pGreen     The Green component value.
\param pBlue      The Blue component value.
\param pAlpha     The alpha value of the color.
```

<a id="sym-1812137"></a>

## FbxColor::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 91 · prototype

```
bool FbxColor::IsValid() const
```

Комментарий исходника

```
Indicate if all the members in the color objects are within their valid range.
\return     \c true if all the members are within their valid range.
```

<a id="sym-1812138"></a>

## FbxColor::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 98 · prototype

```
double & FbxColor::operator [](int pIndex)
```

Комментарий исходника

```
Accessors.
\param pIndex The index of the component to access.
\return The reference to the indexed component.
\remarks The pIndex parameter is not checked for values out of bounds.
```

<a id="sym-1812139"></a>

## FbxColor::operator []

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 105 · prototype

```
const double & FbxColor::operator [](int pIndex) const
```

Комментарий исходника

```
Accessors.
\param pIndex The index of the component to access.
\return The reference to the indexed component.
\remarks The pIndex parameter is not checked for values out of bounds.
```

<a id="sym-1812140"></a>

## FbxColor::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 114 · prototype

```
FbxColor & FbxColor::operator =(const FbxColor & pColor)
```

Комментарий исходника

```
Assignment operator.
\param pColor FbxColor to be copied.
```

<a id="sym-1812141"></a>

## FbxColor::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 115 · prototype

```
FbxColor & FbxColor::operator =(const FbxDouble3 & pColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812142"></a>

## FbxColor::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 116 · prototype

```
FbxColor & FbxColor::operator =(const FbxDouble4 & pColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812143"></a>

## FbxColor::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 122 · prototype

```
bool FbxColor::operator ==(const FbxColor & pColor) const
```

Комментарий исходника

```
Equality operator.
\param pColor FbxColor compared with this one.
\return \c true if equal, \c false if unequal.
```

<a id="sym-1812144"></a>

## FbxColor::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 128 · prototype

```
bool FbxColor::operator !=(const FbxColor & pColor) const
```

Комментарий исходника

```
Inequality operator.
\param pColor FbxColor compared with this one.
\return \c true if unequal, \c false if equal.
```

<a id="sym-1812145"></a>

## FbxHalfFloat::FbxHalfFloat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 163 · prototype

```
FbxHalfFloat::FbxHalfFloat()
```

Комментарий исходника

```
@{
```

<a id="sym-1812146"></a>

## FbxHalfFloat::FbxHalfFloat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 164 · prototype

```
FbxHalfFloat::FbxHalfFloat(float pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812147"></a>

## FbxHalfFloat::FbxHalfFloat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 165 · prototype

```
FbxHalfFloat::FbxHalfFloat(const FbxHalfFloat & pVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812148"></a>

## FbxHalfFloat::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 172 · prototype

```
FbxHalfFloat & FbxHalfFloat::operator =(const FbxHalfFloat & pValue)
```

Комментарий исходника

```
Assign operator
\param pValue       The half-float to be assigned to this instance.
\return             This half-float.
```

<a id="sym-1812149"></a>

## FbxHalfFloat::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 182 · prototype

```
bool FbxHalfFloat::operator ==(const FbxHalfFloat & pRHS) const
```

Комментарий исходника

```
Equivalence operator.
\param pRHS          The half-float to be compared with this one.
\return              \c True, if the two values are equal, \c false otherwise.
```

<a id="sym-1812150"></a>

## FbxHalfFloat::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 188 · prototype

```
bool FbxHalfFloat::operator !=(const FbxHalfFloat & pRHS) const
```

Комментарий исходника

```
Non-equivalence operator.
\param pRHS          The half-float to be compared with this one
\return              \c True, if the two values are unequal, \c false otherwise.
```

<a id="sym-1812151"></a>

## FbxHalfFloat::value

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 197 · prototype

```
float FbxHalfFloat::value() const
```

Комментарий исходника

```
Retrieve the value as a float.
```

<a id="sym-1812152"></a>

## FbxHalfFloat::internal_value

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 201 · prototype

```
unsigned short FbxHalfFloat::internal_value() const
```

Комментарий исходника

```
Retrieve the value as it is stored.
```

<a id="sym-1812153"></a>

## FbxHalfFloat::FtoHF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 224 · prototype

```
half FbxHalfFloat::FtoHF(float * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812154"></a>

## FbxHalfFloat::HFtoF

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 225 · prototype

```
float FbxHalfFloat::HFtoF(half h) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812155"></a>

## FbxBlob::FbxBlob

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 241 · prototype

```
FbxBlob::FbxBlob()
```

Комментарий исходника

```
@{
! Constructor.  Set attributes to 0.
```

<a id="sym-1812156"></a>

## FbxBlob::FbxBlob

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 246 · prototype

```
FbxBlob::FbxBlob(int pSize)
```

Комментарий исходника

```
Constructor.  Construct a buffer with uninitialized data of a specified size, to be filled by the user.
\param pSize                Buffer size.
```

<a id="sym-1812157"></a>

## FbxBlob::FbxBlob

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 251 · prototype

```
FbxBlob::FbxBlob(const FbxBlob & pRHS)
```

Комментарий исходника

```
Copy constructor.
\param pRHS                 The blob to be copied to this blob.
```

<a id="sym-1812158"></a>

## FbxBlob::FbxBlob

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 257 · prototype

```
FbxBlob::FbxBlob(const void * pData,int pSize)
```

Комментарий исходника

```
Constructor.
\param pData                The data to be filled in the buffer.
\param pSize                Buffer size.
```

<a id="sym-1812159"></a>

## FbxBlob::~FbxBlob

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 260 · prototype

```
FbxBlob::~FbxBlob()
```

Комментарий исходника

```
! Destructor
```

<a id="sym-1812160"></a>

## FbxBlob::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 271 · prototype

```
FbxBlob & FbxBlob::operator =(const FbxBlob & pValue)
```

Комментарий исходника

```
Share the buffer of the specified blob with this blob. 
\param pValue               The blob whose buffer is shared with this blob.
\return                     This blob.
```

<a id="sym-1812161"></a>

## FbxBlob::Assign

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 277 · prototype

```
void FbxBlob::Assign(const void * pData,int pSize)
```

Комментарий исходника

```
Copy the data in the buffer.
\param pData                 The buffer to be copied data from.
\param pSize                 Buffer size.
```

<a id="sym-1812162"></a>

## FbxBlob::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 288 · prototype

```
bool FbxBlob::operator ==(const FbxBlob & pRHS) const
```

Комментарий исходника

```
Equality operator.
\param pRHS                  The blob to be compared with this blob.
\return                      \c True, if the two blobs are equal, \c false otherwise.
```

<a id="sym-1812163"></a>

## FbxBlob::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 294 · prototype

```
bool FbxBlob::operator !=(const FbxBlob & pRHS) const
```

Комментарий исходника

```
Inequality operator.
\param pRHS                  The blob to be compared with this blob.
\return                      \c True, if the two blobs are unequal, otherwise false.
```

<a id="sym-1812164"></a>

## FbxBlob::Modify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 298 · prototype

```
void * FbxBlob::Modify()
```

Комментарий исходника

```
!Make a copy if the reference count > 1 (i.e. if the buffer is shared).
```

<a id="sym-1812165"></a>

## FbxBlob::Access

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 308 · prototype

```
const void * FbxBlob::Access() const
```

Комментарий исходника

```
Retrieve the buffer pointer.
\return                      The buffer pointer.
```

<a id="sym-1812166"></a>

## FbxBlob::Size

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 313 · prototype

```
int FbxBlob::Size() const
```

Комментарий исходника

```
Retrieve the buffer size
\return                       The buffer size.
```

<a id="sym-1812167"></a>

## FbxBlob::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 317 · prototype

```
void FbxBlob::Clear()
```

Комментарий исходника

```
! Free the memory if this blob is the last one to hold it.
```

<a id="sym-1812168"></a>

## FbxDateTime::FbxDateTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 340 · prototype

```
FbxDateTime::FbxDateTime()
```

Комментарий исходника

```
@{
! Default constructor. Set attributes to 0.
```

<a id="sym-1812169"></a>

## FbxDateTime::FbxDateTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 352 · prototype

```
FbxDateTime::FbxDateTime(int pDay,int pMonth,int pYear,int pHour,int pMin,int pSec,int pMillisecond=0)
```

Комментарий исходника

```
Constructor.
\param pDay           Day
\param pMonth         Month
\param pYear          Year
\param pHour          Hour
\param pMin           Minute
\param pSec           Second
\param pMillisecond   Millisecond
\remark If one or more argument is invalid, the object is reset to 0.
```

<a id="sym-1812170"></a>

## FbxDateTime::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 363 · prototype

```
bool FbxDateTime::operator ==(const FbxDateTime & pRHS) const
```

Комментарий исходника

```
Equivalence operator.
\param pRHS              The date&time to be compared with this date&time.
\return              \c True, if the two date&time are equal, \c false otherwise.
```

<a id="sym-1812171"></a>

## FbxDateTime::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 369 · prototype

```
bool FbxDateTime::operator !=(const FbxDateTime & pRHS) const
```

Комментарий исходника

```
Non-equivalence operator
\param pRHS         The date&time to be compared with this date&time.
\return             \c True, if the two date&time are not equal, \c false otherwise.
```

<a id="sym-1812172"></a>

## FbxDateTime::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 373 · prototype

```
void FbxDateTime::Clear()
```

Комментарий исходника

```
! Set the attributes to 0.
```

<a id="sym-1812173"></a>

## FbxDateTime::isValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 378 · prototype

```
bool FbxDateTime::isValid() const
```

Комментарий исходника

```
Validates each field is within a normal range (month is 1-12, etc).
\return               \c True, if each field is within a normal range, \c false otherwise.
```

<a id="sym-1812174"></a>

## FbxDateTime::setDate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 390 · prototype

```
void FbxDateTime::setDate(int pDay,int pMonth,int pYear)
```

Комментарий исходника

```
Set the date.
\param pDay          Day to be set.
\param pMonth        Month to be set.
\param pYear         Year to be set.
\remark If one or more argument is invalid, the object is reset to 0.
```

<a id="sym-1812175"></a>

## FbxDateTime::setTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 399 · prototype

```
void FbxDateTime::setTime(int pHour,int pMin,int pSec,int pMillisecond=0)
```

Комментарий исходника

```
Set the time. 
\param pHour         Hour to be set.
\param pMin          Minute to be set.
\param pSec          Second to be set.
\param pMillisecond  Millisecond to be set.
\remark If one or more argument is invalid, the object is reset to 0.
```

<a id="sym-1812176"></a>

## FbxDateTime::toString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 409 · prototype

```
FbxString FbxDateTime::toString() const
```

Комментарий исходника

```
Get the string format from this date&time.
\return              The string format got from this date&time.
```

<a id="sym-1812177"></a>

## FbxDateTime::fromString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 417 · prototype

```
bool FbxDateTime::fromString(const char *)
```

Комментарий исходника

```
Get date&time from the string format.
\return             \c True, if get date&time from the string format successfully, \c false otherwise.
\remarks            ! This will only work with the format returned by toString(); if the format
                    is not the same will return 'false' and the content of this object will
                    remain unchanged.
```

<a id="sym-1812178"></a>

## FbxDateTime::currentDateTimeGMT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 423 · prototype

```
FbxDateTime FbxDateTime::currentDateTimeGMT()
```

Комментарий исходника

```
Get date&time from current date&time of GMT.
\return             The date&time equal to current date&time of GMT.
```

<a id="sym-1812179"></a>

## FbxDistance::FbxDistance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 447 · prototype

```
FbxDistance::FbxDistance()
```

Комментарий исходника

```
@{
! Default constructor.
```

<a id="sym-1812180"></a>

## FbxDistance::FbxDistance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 453 · prototype

```
FbxDistance::FbxDistance(float pValue,FbxSystemUnit pUnit)
```

Комментарий исходника

```
Constructor with default values.
\param pValue      Value of distance using the measurement unit.
\param pUnit       Unit of measurement.
```

<a id="sym-1812181"></a>

## FbxDistance::FbxDistance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 460 · prototype

```
FbxDistance::FbxDistance(float pValue,const char * pUnit)
```

Комментарий исходника

```
Constructor.    
\param pValue      Value of distance using the measurement unit.
\param pUnit       Unit of measurement.
\remarks           This constructor will convert string to FbxSystemUnit.
```

<a id="sym-1812182"></a>

## FbxDistance::~FbxDistance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 463 · prototype

```
FbxDistance::~FbxDistance()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1812183"></a>

## FbxDistance::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 470 · prototype

```
FbxDistance & FbxDistance::operator =(const FbxDistance & pValue)
```

Комментарий исходника

```
Assign operator
\param pValue       The distance to be assigned to this distance.
\return             This distance.
```

<a id="sym-1812184"></a>

## FbxDistance::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 480 · prototype

```
bool FbxDistance::operator ==(const FbxDistance & pRHS) const
```

Комментарий исходника

```
Equivalence operator.
\param pRHS          The distance to be compared with this distance.
\return              \c True, if the two distances are equal, \c false otherwise.
```

<a id="sym-1812185"></a>

## FbxDistance::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 486 · prototype

```
bool FbxDistance::operator !=(const FbxDistance & pRHS) const
```

Комментарий исходника

```
Non-equivalence operator.
\param pRHS          The distance to be compared with this distance.
\return              \c True, if the two distances are unequal, \c false otherwise.
```

<a id="sym-1812186"></a>

## FbxDistance::unitName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 489 · prototype

```
const FbxString FbxDistance::unitName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812187"></a>

## FbxDistance::unit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 498 · prototype

```
const FbxSystemUnit FbxDistance::unit() const
```

Комментарий исходника

```
Retrieve the measurement unit
\return             The measure unit of the distance.
```

<a id="sym-1812188"></a>

## FbxDistance::value

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 503 · prototype

```
float FbxDistance::value() const
```

Комментарий исходника

```
Retrieve the distance value 
\return             The value of the distance in the defined measurement unit.
```

<a id="sym-1812189"></a>

## FbxDistance::internalValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 509 · prototype

```
float FbxDistance::internalValue() const
```

Комментарий исходника

```
Get the value of distance when converting this measurement unit to inch.
\return             The value of distance when converting this measurement unit to inch.
```

<a id="sym-1812190"></a>

## FbxDistance::valueAs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 515 · prototype

```
float FbxDistance::valueAs(const FbxSystemUnit & pUnit) const
```

Комментарий исходника

```
Get the value of distance when converting this measurement unit to the specified measurement unit.
\param pUnit       The measurement unit to be converted to.
\return            The value of distance when using the specified measurement unit.
```

<a id="sym-1812191"></a>

## FbxTypeSizeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 525 · prototype

```
FBXSDK_DLL size_t FbxTypeSizeOf(const EFbxType pType)
```

Комментарий исходника

```
Retrieve a type enumeration memory footprint size
\param pType The type enumeration
\return The size of this type in memory
```

<a id="sym-1812192"></a>

## FbxTypeComponentCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 530 · prototype

```
FBXSDK_DLL size_t FbxTypeComponentCount(const EFbxType pType)
```

Комментарий исходника

```
Retrieve a type enumeration component count
\param pType The type enumeration
\return The number of component used by this type
```

<a id="sym-1812193"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 533 · function

```
EFbxType FbxTypeOf(const FbxChar &)
```

AST · строки 533–533

```
533 Возвращает eFbxChar
```

<a id="sym-1812194"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 534 · function

```
EFbxType FbxTypeOf(const FbxUChar &)
```

AST · строки 534–534

```
534 Возвращает eFbxUChar
```

<a id="sym-1812195"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 535 · function

```
EFbxType FbxTypeOf(const FbxShort &)
```

AST · строки 535–535

```
535 Возвращает eFbxShort
```

<a id="sym-1812196"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 536 · function

```
EFbxType FbxTypeOf(const FbxUShort &)
```

AST · строки 536–536

```
536 Возвращает eFbxUShort
```

<a id="sym-1812197"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 537 · function

```
EFbxType FbxTypeOf(const FbxUInt &)
```

AST · строки 537–537

```
537 Возвращает eFbxUInt
```

<a id="sym-1812198"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 538 · function

```
EFbxType FbxTypeOf(const FbxLongLong &)
```

AST · строки 538–538

```
538 Возвращает eFbxLongLong
```

<a id="sym-1812199"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 539 · function

```
EFbxType FbxTypeOf(const FbxULongLong &)
```

AST · строки 539–539

```
539 Возвращает eFbxULongLong
```

<a id="sym-1812200"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 540 · function

```
EFbxType FbxTypeOf(const FbxHalfFloat &)
```

AST · строки 540–540

```
540 Возвращает eFbxHalfFloat
```

<a id="sym-1812201"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 541 · function

```
EFbxType FbxTypeOf(const FbxBool &)
```

AST · строки 541–541

```
541 Возвращает eFbxBool
```

<a id="sym-1812202"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 542 · function

```
EFbxType FbxTypeOf(const FbxInt &)
```

AST · строки 542–542

```
542 Возвращает eFbxInt
```

<a id="sym-1812203"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 543 · function

```
EFbxType FbxTypeOf(const FbxFloat &)
```

AST · строки 543–543

```
543 Возвращает eFbxFloat
```

<a id="sym-1812204"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 544 · function

```
EFbxType FbxTypeOf(const FbxDouble &)
```

AST · строки 544–544

```
544 Возвращает eFbxDouble
```

<a id="sym-1812205"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 545 · function

```
EFbxType FbxTypeOf(const FbxDouble2 &)
```

AST · строки 545–545

```
545 Возвращает eFbxDouble2
```

<a id="sym-1812206"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 546 · function

```
EFbxType FbxTypeOf(const FbxDouble3 &)
```

AST · строки 546–546

```
546 Возвращает eFbxDouble3
```

<a id="sym-1812207"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 547 · function

```
EFbxType FbxTypeOf(const FbxDouble4 &)
```

AST · строки 547–547

```
547 Возвращает eFbxDouble4
```

<a id="sym-1812208"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 548 · function

```
EFbxType FbxTypeOf(const FbxDouble4x4 &)
```

AST · строки 548–548

```
548 Возвращает eFbxDouble4x4
```

<a id="sym-1812209"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 549 · function

```
EFbxType FbxTypeOf(const FbxVector2 &)
```

AST · строки 549–549

```
549 Возвращает eFbxDouble2
```

<a id="sym-1812210"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 550 · function

```
EFbxType FbxTypeOf(const FbxVector4 &)
```

AST · строки 550–550

```
550 Возвращает eFbxDouble4
```

<a id="sym-1812211"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 551 · function

```
EFbxType FbxTypeOf(const FbxQuaternion &)
```

AST · строки 551–551

```
551 Возвращает eFbxDouble4
```

<a id="sym-1812212"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 552 · function

```
EFbxType FbxTypeOf(const FbxMatrix &)
```

AST · строки 552–552

```
552 Возвращает eFbxDouble4x4
```

<a id="sym-1812213"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 553 · function

```
EFbxType FbxTypeOf(const FbxAMatrix &)
```

AST · строки 553–553

```
553 Возвращает eFbxDouble4x4
```

<a id="sym-1812214"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 554 · function

```
EFbxType FbxTypeOf(const FbxString &)
```

AST · строки 554–554

```
554 Возвращает eFbxString
```

<a id="sym-1812215"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 555 · function

```
EFbxType FbxTypeOf(const FbxTime &)
```

AST · строки 555–555

```
555 Возвращает eFbxTime
```

<a id="sym-1812216"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 556 · function

```
EFbxType FbxTypeOf(const FbxReference &)
```

AST · строки 556–556

```
556 Возвращает eFbxReference
```

<a id="sym-1812217"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 557 · function

```
EFbxType FbxTypeOf(const FbxBlob &)
```

AST · строки 557–557

```
557 Возвращает eFbxBlob
```

<a id="sym-1812218"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 558 · function

```
EFbxType FbxTypeOf(const FbxColor &)
```

AST · строки 558–558

```
558 Возвращает eFbxDouble4
```

<a id="sym-1812219"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 559 · function

```
EFbxType FbxTypeOf(const FbxDistance &)
```

AST · строки 559–559

```
559 Возвращает eFbxDistance
```

<a id="sym-1812220"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 560 · function

```
EFbxType FbxTypeOf(const FbxDateTime &)
```

AST · строки 560–560

```
560 Возвращает eFbxDateTime
```

<a id="sym-1812221"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 562 · function

```
EFbxType FbxTypeOf(const T &)
```

AST · строки 562–562

```
562 Вызывает FBX_ASSERT_NOW("Unknown type!")
562 Возвращает eFbxUndefined
```

<a id="sym-1812222"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 564 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxDouble & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812223"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 565 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxBool & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812224"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 566 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxInt & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812225"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 567 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxChar & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812226"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 568 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxUChar & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812227"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 569 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxShort & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812228"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 570 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxUShort & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812229"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 571 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxUInt & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812230"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 572 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxLongLong & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812231"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 573 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxULongLong & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812232"></a>

## FbxTypeCopyStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 574 · prototype

```
bool FBXSDK_DLL FbxTypeCopyStr(FbxHalfFloat & pDst,const FbxString & pSrc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 619](symbols-1813.md#sym-1812271) · [строка 642](symbols-1813.md#sym-1812292) · [строка 665](symbols-1813.md#sym-1812313) · [строка 688](symbols-1813.md#sym-1812334)

<a id="sym-1812233"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 577 · function

```
bool FbxTypeCopy(T1 &,const T2 &)
```

AST · строки 577–577

```
577 Вызывает FBX_ASSERT_NOW("Incompatible type assignment!" )
577 Возвращает false
```

<a id="sym-1812234"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 580 · function

```
bool FbxTypeCopy(FbxChar & pDst,const FbxChar & pSrc)
```

AST · строки 580–580

```
580 Записывает в pDst значение pSrc
580 Возвращает true
```

<a id="sym-1812235"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 581 · function

```
bool FbxTypeCopy(FbxUChar & pDst,const FbxUChar & pSrc)
```

AST · строки 581–581

```
581 Записывает в pDst значение pSrc
581 Возвращает true
```

<a id="sym-1812236"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 582 · function

```
bool FbxTypeCopy(FbxShort & pDst,const FbxShort & pSrc)
```

AST · строки 582–582

```
582 Записывает в pDst значение pSrc
582 Возвращает true
```

<a id="sym-1812237"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 583 · function

```
bool FbxTypeCopy(FbxUShort & pDst,const FbxUShort & pSrc)
```

AST · строки 583–583

```
583 Записывает в pDst значение pSrc
583 Возвращает true
```

<a id="sym-1812238"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 584 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxUInt & pSrc)
```

AST · строки 584–584

```
584 Записывает в pDst значение pSrc
584 Возвращает true
```

<a id="sym-1812239"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 585 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxLongLong & pSrc)
```

AST · строки 585–585

```
585 Записывает в pDst значение pSrc
585 Возвращает true
```

<a id="sym-1812240"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 586 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxULongLong & pSrc)
```

AST · строки 586–586

```
586 Записывает в pDst значение pSrc
586 Возвращает true
```

<a id="sym-1812241"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 587 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxHalfFloat & pSrc)
```

AST · строки 587–587

```
587 Записывает в pDst значение pSrc
587 Возвращает true
```

<a id="sym-1812242"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 588 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxBool & pSrc)
```

AST · строки 588–588

```
588 Записывает в pDst значение pSrc
588 Возвращает true
```

<a id="sym-1812243"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 589 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxInt & pSrc)
```

AST · строки 589–589

```
589 Записывает в pDst значение pSrc
589 Возвращает true
```

<a id="sym-1812244"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 590 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxFloat & pSrc)
```

AST · строки 590–590

```
590 Записывает в pDst значение pSrc
590 Возвращает true
```

<a id="sym-1812245"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 591 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxDouble & pSrc)
```

AST · строки 591–591

```
591 Записывает в pDst значение pSrc
591 Возвращает true
```

<a id="sym-1812246"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 592 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxDouble2 & pSrc)
```

AST · строки 592–592

```
592 Записывает в pDst значение pSrc
592 Возвращает true
```

<a id="sym-1812247"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 593 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxDouble3 & pSrc)
```

AST · строки 593–593

```
593 Записывает в pDst значение pSrc
593 Возвращает true
```

<a id="sym-1812248"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 594 · function

```
bool FbxTypeCopy(FbxDouble4 & pDst,const FbxDouble4 & pSrc)
```

AST · строки 594–594

```
594 Записывает в pDst значение pSrc
594 Возвращает true
```

<a id="sym-1812249"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 595 · function

```
bool FbxTypeCopy(FbxDouble4x4 & pDst,const FbxDouble4x4 & pSrc)
```

AST · строки 595–595

```
595 Записывает в pDst значение pSrc
595 Возвращает true
```

<a id="sym-1812250"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 596 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxString & pSrc)
```

AST · строки 596–596

```
596 Записывает в pDst значение pSrc
596 Возвращает true
```

<a id="sym-1812251"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 597 · function

```
bool FbxTypeCopy(FbxTime & pDst,const FbxTime & pSrc)
```

AST · строки 597–597

```
597 Записывает в pDst значение pSrc
597 Возвращает true
```

<a id="sym-1812252"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 598 · function

```
bool FbxTypeCopy(FbxReference & pDst,const FbxReference & pSrc)
```

AST · строки 598–598

```
598 Записывает в pDst значение pSrc
598 Возвращает true
```

<a id="sym-1812253"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 599 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxBlob & pSrc)
```

AST · строки 599–599

```
599 Записывает в pDst значение pSrc
599 Возвращает true
```

<a id="sym-1812254"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 600 · function

```
bool FbxTypeCopy(FbxDistance & pDst,const FbxDistance & pSrc)
```

AST · строки 600–600

```
600 Записывает в pDst значение pSrc
600 Возвращает true
```

<a id="sym-1812255"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 601 · function

```
bool FbxTypeCopy(FbxDateTime & pDst,const FbxDateTime & pSrc)
```

AST · строки 601–601

```
601 Записывает в pDst значение pSrc
601 Возвращает true
```

<a id="sym-1812256"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 604 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxChar & pSrc)
```

AST · строки 604–604

```
604 Записывает в pDst значение pSrc == 0 ? false : true
604 Возвращает true
```

<a id="sym-1812257"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 605 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxUChar & pSrc)
```

AST · строки 605–605

```
605 Записывает в pDst значение pSrc == 0 ? false : true
605 Возвращает true
```

<a id="sym-1812258"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 606 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxShort & pSrc)
```

AST · строки 606–606

```
606 Записывает в pDst значение pSrc == 0 ? false : true
606 Возвращает true
```

<a id="sym-1812259"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 607 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxUShort & pSrc)
```

AST · строки 607–607

```
607 Записывает в pDst значение pSrc == 0 ? false : true
607 Возвращает true
```

<a id="sym-1812260"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 608 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxUInt & pSrc)
```

AST · строки 608–608

```
608 Записывает в pDst значение pSrc == 0 ? false : true
608 Возвращает true
```

<a id="sym-1812261"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 609 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxLongLong & pSrc)
```

AST · строки 609–609

```
609 Записывает в pDst значение pSrc == 0 ? false : true
609 Возвращает true
```

<a id="sym-1812262"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 610 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxULongLong & pSrc)
```

AST · строки 610–610

```
610 Записывает в pDst значение pSrc == 0 ? false : true
610 Возвращает true
```

<a id="sym-1812263"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 611 · function

```
bool FbxTypeCopy(FbxBool &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 611–611

```
611 Возвращает false
```

<a id="sym-1812264"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 612 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxInt & pSrc)
```

AST · строки 612–612

```
612 Записывает в pDst значение pSrc == 0 ? false : true
612 Возвращает true
```

<a id="sym-1812265"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 613 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxFloat & pSrc)
```

AST · строки 613–613

```
613 Записывает в pDst значение pSrc == 0.f ? false : true
613 Возвращает true
```

<a id="sym-1812266"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 614 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxDouble & pSrc)
```

AST · строки 614–614

```
614 Записывает в pDst значение pSrc == 0. ? false : true
614 Возвращает true
```

<a id="sym-1812267"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 615 · function

```
bool FbxTypeCopy(FbxBool &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 615–615

```
615 Возвращает false
```

<a id="sym-1812268"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 616 · function

```
bool FbxTypeCopy(FbxBool &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 616–616

```
616 Возвращает false
```

<a id="sym-1812269"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 617 · function

```
bool FbxTypeCopy(FbxBool &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 617–617

```
617 Возвращает false
```

<a id="sym-1812270"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 618 · function

```
bool FbxTypeCopy(FbxBool &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 618–618

```
618 Возвращает false
```

<a id="sym-1812271"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 619 · function

```
bool FbxTypeCopy(FbxBool & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–619

```
619 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812272"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 620 · function

```
bool FbxTypeCopy(FbxBool &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 620–620

```
620 Возвращает false
```

<a id="sym-1812273"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 621 · function

```
bool FbxTypeCopy(FbxBool &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 621–621

```
621 Возвращает false
```

<a id="sym-1812274"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 622 · function

```
bool FbxTypeCopy(FbxBool &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 622–622

```
622 Возвращает false
```

<a id="sym-1812275"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 623 · function

```
bool FbxTypeCopy(FbxBool &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 623–623

```
623 Возвращает false
```

<a id="sym-1812276"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 624 · function

```
bool FbxTypeCopy(FbxBool &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 624–624

```
624 Возвращает false
```

<a id="sym-1812277"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 627 · function

```
bool FbxTypeCopy(FbxChar & pDst,const FbxUChar & pSrc)
```

AST · строки 627–627

```
627 Записывает в pDst значение (FbxChar)pSrc
627 Возвращает true
```

<a id="sym-1812278"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 628 · function

```
bool FbxTypeCopy(FbxChar &,const FbxShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 628–628

```
628 Возвращает false
```

<a id="sym-1812279"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 629 · function

```
bool FbxTypeCopy(FbxChar &,const FbxUShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 629–629

```
629 Возвращает false
```

<a id="sym-1812280"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 630 · function

```
bool FbxTypeCopy(FbxChar &,const FbxUInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 630–630

```
630 Возвращает false
```

<a id="sym-1812281"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 631 · function

```
bool FbxTypeCopy(FbxChar &,const FbxLongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 631–631

```
631 Возвращает false
```

<a id="sym-1812282"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 632 · function

```
bool FbxTypeCopy(FbxChar &,const FbxULongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 632–632

```
632 Возвращает false
```

<a id="sym-1812283"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 633 · function

```
bool FbxTypeCopy(FbxChar &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 633–633

```
633 Возвращает false
```

<a id="sym-1812284"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 634 · function

```
bool FbxTypeCopy(FbxChar & pDst,const FbxBool & pSrc)
```

AST · строки 634–634

```
634 Записывает в pDst значение (FbxChar)pSrc
634 Возвращает true
```

<a id="sym-1812285"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 635 · function

```
bool FbxTypeCopy(FbxChar & pDst,const FbxInt & pSrc)
```

AST · строки 635–635

```
635 Записывает в pDst значение (FbxChar)pSrc
635 Возвращает true
```

<a id="sym-1812286"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 636 · function

```
bool FbxTypeCopy(FbxChar & pDst,const FbxFloat & pSrc)
```

AST · строки 636–636

```
636 Записывает в pDst значение (FbxChar)pSrc
636 Возвращает true
```

<a id="sym-1812287"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 637 · function

```
bool FbxTypeCopy(FbxChar & pDst,const FbxDouble & pSrc)
```

AST · строки 637–637

```
637 Записывает в pDst значение (FbxChar)pSrc
637 Возвращает true
```

<a id="sym-1812288"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 638 · function

```
bool FbxTypeCopy(FbxChar &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 638–638

```
638 Возвращает false
```

<a id="sym-1812289"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 639 · function

```
bool FbxTypeCopy(FbxChar &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 639–639

```
639 Возвращает false
```

<a id="sym-1812290"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 640 · function

```
bool FbxTypeCopy(FbxChar &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 640–640

```
640 Возвращает false
```

<a id="sym-1812291"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 641 · function

```
bool FbxTypeCopy(FbxChar &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 641–641

```
641 Возвращает false
```

<a id="sym-1812292"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 642 · function

```
bool FbxTypeCopy(FbxChar & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–642

```
642 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812293"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 643 · function

```
bool FbxTypeCopy(FbxChar &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 643–643

```
643 Возвращает false
```

<a id="sym-1812294"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 644 · function

```
bool FbxTypeCopy(FbxChar &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 644–644

```
644 Возвращает false
```

<a id="sym-1812295"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 645 · function

```
bool FbxTypeCopy(FbxChar &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 645–645

```
645 Возвращает false
```

<a id="sym-1812296"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 646 · function

```
bool FbxTypeCopy(FbxChar &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 646–646

```
646 Возвращает false
```

<a id="sym-1812297"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 647 · function

```
bool FbxTypeCopy(FbxChar &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 647–647

```
647 Возвращает false
```

<a id="sym-1812298"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 650 · function

```
bool FbxTypeCopy(FbxUChar & pDst,const FbxChar & pSrc)
```

AST · строки 650–650

```
650 Записывает в pDst значение (FbxUChar)pSrc
650 Возвращает true
```

<a id="sym-1812299"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 651 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 651–651

```
651 Возвращает false
```

<a id="sym-1812300"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 652 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxUShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 652–652

```
652 Возвращает false
```

<a id="sym-1812301"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 653 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxUInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 653–653

```
653 Возвращает false
```

<a id="sym-1812302"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 654 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxLongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 654–654

```
654 Возвращает false
```

<a id="sym-1812303"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 655 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxULongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 655–655

```
655 Возвращает false
```

<a id="sym-1812304"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 656 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 656–656

```
656 Возвращает false
```

<a id="sym-1812305"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 657 · function

```
bool FbxTypeCopy(FbxUChar & pDst,const FbxBool & pSrc)
```

AST · строки 657–657

```
657 Записывает в pDst значение (FbxUChar)pSrc
657 Возвращает true
```

<a id="sym-1812306"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 658 · function

```
bool FbxTypeCopy(FbxUChar & pDst,const FbxInt & pSrc)
```

AST · строки 658–658

```
658 Записывает в pDst значение (FbxUChar)pSrc
658 Возвращает true
```

<a id="sym-1812307"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 659 · function

```
bool FbxTypeCopy(FbxUChar & pDst,const FbxFloat & pSrc)
```

AST · строки 659–659

```
659 Записывает в pDst значение (FbxUChar)pSrc
659 Возвращает true
```

<a id="sym-1812308"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 660 · function

```
bool FbxTypeCopy(FbxUChar & pDst,const FbxDouble & pSrc)
```

AST · строки 660–660

```
660 Записывает в pDst значение (FbxUChar)pSrc
660 Возвращает true
```

<a id="sym-1812309"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 661 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 661–661

```
661 Возвращает false
```

<a id="sym-1812310"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 662 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 662–662

```
662 Возвращает false
```

<a id="sym-1812311"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 663 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 663–663

```
663 Возвращает false
```

<a id="sym-1812312"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 664 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 664–664

```
664 Возвращает false
```

<a id="sym-1812313"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 665 · function

```
bool FbxTypeCopy(FbxUChar & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–665

```
665 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812314"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 666 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 666–666

```
666 Возвращает false
```

<a id="sym-1812315"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 667 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 667–667

```
667 Возвращает false
```

<a id="sym-1812316"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 668 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 668–668

```
668 Возвращает false
```

<a id="sym-1812317"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 669 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 669–669

```
669 Возвращает false
```

<a id="sym-1812318"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 670 · function

```
bool FbxTypeCopy(FbxUChar &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 670–670

```
670 Возвращает false
```

<a id="sym-1812319"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 673 · function

```
bool FbxTypeCopy(FbxShort & pDst,const FbxChar & pSrc)
```

AST · строки 673–673

```
673 Записывает в pDst значение (FbxShort)pSrc
673 Возвращает true
```

<a id="sym-1812320"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 674 · function

```
bool FbxTypeCopy(FbxShort & pDst,const FbxUChar & pSrc)
```

AST · строки 674–674

```
674 Записывает в pDst значение (FbxShort)pSrc
674 Возвращает true
```

<a id="sym-1812321"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 675 · function

```
bool FbxTypeCopy(FbxShort &,const FbxUShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 675–675

```
675 Возвращает false
```

<a id="sym-1812322"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 676 · function

```
bool FbxTypeCopy(FbxShort &,const FbxUInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 676–676

```
676 Возвращает false
```

<a id="sym-1812323"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 677 · function

```
bool FbxTypeCopy(FbxShort &,const FbxLongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 677–677

```
677 Возвращает false
```

<a id="sym-1812324"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 678 · function

```
bool FbxTypeCopy(FbxShort &,const FbxULongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 678–678

```
678 Возвращает false
```

<a id="sym-1812325"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 679 · function

```
bool FbxTypeCopy(FbxShort &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 679–679

```
679 Возвращает false
```

<a id="sym-1812326"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 680 · function

```
bool FbxTypeCopy(FbxShort & pDst,const FbxBool & pSrc)
```

AST · строки 680–680

```
680 Записывает в pDst значение (FbxShort)pSrc
680 Возвращает true
```

<a id="sym-1812327"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 681 · function

```
bool FbxTypeCopy(FbxShort & pDst,const FbxInt & pSrc)
```

AST · строки 681–681

```
681 Записывает в pDst значение (FbxShort)pSrc
681 Возвращает true
```

<a id="sym-1812328"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 682 · function

```
bool FbxTypeCopy(FbxShort & pDst,const FbxFloat & pSrc)
```

AST · строки 682–682

```
682 Записывает в pDst значение (FbxShort)pSrc
682 Возвращает true
```

<a id="sym-1812329"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 683 · function

```
bool FbxTypeCopy(FbxShort & pDst,const FbxDouble & pSrc)
```

AST · строки 683–683

```
683 Записывает в pDst значение (FbxShort)pSrc
683 Возвращает true
```

<a id="sym-1812330"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 684 · function

```
bool FbxTypeCopy(FbxShort &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 684–684

```
684 Возвращает false
```

<a id="sym-1812331"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 685 · function

```
bool FbxTypeCopy(FbxShort &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 685–685

```
685 Возвращает false
```

<a id="sym-1812332"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 686 · function

```
bool FbxTypeCopy(FbxShort &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 686–686

```
686 Возвращает false
```

<a id="sym-1812333"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 687 · function

```
bool FbxTypeCopy(FbxShort &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 687–687

```
687 Возвращает false
```

<a id="sym-1812334"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 688 · function

```
bool FbxTypeCopy(FbxShort & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–688

```
688 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812335"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 689 · function

```
bool FbxTypeCopy(FbxShort &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 689–689

```
689 Возвращает false
```

<a id="sym-1812336"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 690 · function

```
bool FbxTypeCopy(FbxShort &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 690–690

```
690 Возвращает false
```

<a id="sym-1812337"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 691 · function

```
bool FbxTypeCopy(FbxShort &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 691–691

```
691 Возвращает false
```

<a id="sym-1812338"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 692 · function

```
bool FbxTypeCopy(FbxShort &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 692–692

```
692 Возвращает false
```

<a id="sym-1812339"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 693 · function

```
bool FbxTypeCopy(FbxShort &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 693–693

```
693 Возвращает false
```

<a id="sym-1812340"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 696 · function

```
bool FbxTypeCopy(FbxUShort & pDst,const FbxChar & pSrc)
```

AST · строки 696–696

```
696 Записывает в pDst значение (FbxUShort)pSrc
696 Возвращает true
```

<a id="sym-1812341"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 697 · function

```
bool FbxTypeCopy(FbxUShort & pDst,const FbxUChar & pSrc)
```

AST · строки 697–697

```
697 Записывает в pDst значение (FbxUShort)pSrc
697 Возвращает true
```

<a id="sym-1812342"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 698 · function

```
bool FbxTypeCopy(FbxUShort & pDst,const FbxShort & pSrc)
```

AST · строки 698–698

```
698 Записывает в pDst значение (FbxUShort)pSrc
698 Возвращает true
```

<a id="sym-1812343"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 699 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxUInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 699–699

```
699 Возвращает false
```

<a id="sym-1812344"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 700 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxLongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 700–700

```
700 Возвращает false
```

<a id="sym-1812345"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 701 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxULongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 701–701

```
701 Возвращает false
```

<a id="sym-1812346"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 702 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 702–702

```
702 Возвращает false
```

<a id="sym-1812347"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 703 · function

```
bool FbxTypeCopy(FbxUShort & pDst,const FbxBool & pSrc)
```

AST · строки 703–703

```
703 Записывает в pDst значение (FbxUShort)pSrc
703 Возвращает true
```

<a id="sym-1812348"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 704 · function

```
bool FbxTypeCopy(FbxUShort & pDst,const FbxInt & pSrc)
```

AST · строки 704–704

```
704 Записывает в pDst значение (FbxUShort)pSrc
704 Возвращает true
```

<a id="sym-1812349"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 705 · function

```
bool FbxTypeCopy(FbxUShort & pDst,const FbxFloat & pSrc)
```

AST · строки 705–705

```
705 Записывает в pDst значение (FbxUShort)pSrc
705 Возвращает true
```

<a id="sym-1812350"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 706 · function

```
bool FbxTypeCopy(FbxUShort & pDst,const FbxDouble & pSrc)
```

AST · строки 706–706

```
706 Записывает в pDst значение (FbxUShort)pSrc
706 Возвращает true
```

<a id="sym-1812351"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 707 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 707–707

```
707 Возвращает false
```

<a id="sym-1812352"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 708 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 708–708

```
708 Возвращает false
```

<a id="sym-1812353"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 709 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 709–709

```
709 Возвращает false
```

<a id="sym-1812354"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 710 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 710–710

```
710 Возвращает false
```

<a id="sym-1812355"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 711 · function

```
bool FbxTypeCopy(FbxUShort & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–711

```
711 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812356"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 712 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 712–712

```
712 Возвращает false
```

<a id="sym-1812357"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 713 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 713–713

```
713 Возвращает false
```

<a id="sym-1812358"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 714 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 714–714

```
714 Возвращает false
```

<a id="sym-1812359"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 715 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 715–715

```
715 Возвращает false
```

<a id="sym-1812360"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 716 · function

```
bool FbxTypeCopy(FbxUShort &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 716–716

```
716 Возвращает false
```

<a id="sym-1812361"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 719 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxChar & pSrc)
```

AST · строки 719–719

```
719 Записывает в pDst значение (FbxInt)pSrc
719 Возвращает true
```

<a id="sym-1812362"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 720 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxUChar & pSrc)
```

AST · строки 720–720

```
720 Записывает в pDst значение (FbxInt)pSrc
720 Возвращает true
```

<a id="sym-1812363"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 721 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxShort & pSrc)
```

AST · строки 721–721

```
721 Записывает в pDst значение (FbxInt)pSrc
721 Возвращает true
```

<a id="sym-1812364"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 722 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxUShort & pSrc)
```

AST · строки 722–722

```
722 Записывает в pDst значение (FbxInt)pSrc
722 Возвращает true
```

<a id="sym-1812365"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 723 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxUInt & pSrc)
```

AST · строки 723–723

```
723 Записывает в pDst значение (FbxInt)pSrc
723 Возвращает true
```

<a id="sym-1812366"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 724 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxLongLong & pSrc)
```

AST · строки 724–724

```
724 Записывает в pDst значение (FbxInt)pSrc
724 Возвращает true
```

<a id="sym-1812367"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 725 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxULongLong & pSrc)
```

AST · строки 725–725

```
725 Записывает в pDst значение (FbxInt)pSrc
725 Возвращает true
```

<a id="sym-1812368"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 726 · function

```
bool FbxTypeCopy(FbxInt &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 726–726

```
726 Возвращает false
```

<a id="sym-1812369"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 727 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxBool & pSrc)
```

AST · строки 727–727

```
727 Записывает в pDst значение (FbxInt)pSrc
727 Возвращает true
```

<a id="sym-1812370"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 728 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxFloat & pSrc)
```

AST · строки 728–728

```
728 Записывает в pDst значение (FbxInt)pSrc
728 Возвращает true
```

<a id="sym-1812371"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 729 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxDouble & pSrc)
```

AST · строки 729–729

```
729 Записывает в pDst значение (FbxInt)pSrc
729 Возвращает true
```

<a id="sym-1812372"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 730 · function

```
bool FbxTypeCopy(FbxInt &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 730–730

```
730 Возвращает false
```

<a id="sym-1812373"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 731 · function

```
bool FbxTypeCopy(FbxInt &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 731–731

```
731 Возвращает false
```

<a id="sym-1812374"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 732 · function

```
bool FbxTypeCopy(FbxInt &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 732–732

```
732 Возвращает false
```

<a id="sym-1812375"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 733 · function

```
bool FbxTypeCopy(FbxInt &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 733–733

```
733 Возвращает false
```

<a id="sym-1812376"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 734 · function

```
bool FbxTypeCopy(FbxInt & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–734

```
734 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812377"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 735 · function

```
bool FbxTypeCopy(FbxInt &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 735–735

```
735 Возвращает false
```

<a id="sym-1812378"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 736 · function

```
bool FbxTypeCopy(FbxInt &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 736–736

```
736 Возвращает false
```

<a id="sym-1812379"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 737 · function

```
bool FbxTypeCopy(FbxInt &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 737–737

```
737 Возвращает false
```

<a id="sym-1812380"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 738 · function

```
bool FbxTypeCopy(FbxInt &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 738–738

```
738 Возвращает false
```

<a id="sym-1812381"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 739 · function

```
bool FbxTypeCopy(FbxInt &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 739–739

```
739 Возвращает false
```

<a id="sym-1812382"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 742 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxChar & pSrc)
```

AST · строки 742–742

```
742 Записывает в pDst значение (FbxUInt)pSrc
742 Возвращает true
```

<a id="sym-1812383"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 743 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxUChar & pSrc)
```

AST · строки 743–743

```
743 Записывает в pDst значение (FbxUInt)pSrc
743 Возвращает true
```

<a id="sym-1812384"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 744 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxShort & pSrc)
```

AST · строки 744–744

```
744 Записывает в pDst значение (FbxUInt)pSrc
744 Возвращает true
```

<a id="sym-1812385"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 745 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxUShort & pSrc)
```

AST · строки 745–745

```
745 Записывает в pDst значение (FbxUInt)pSrc
745 Возвращает true
```

<a id="sym-1812386"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 746 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxLongLong & pSrc)
```

AST · строки 746–746

```
746 Записывает в pDst значение (FbxUInt)pSrc
746 Возвращает true
```

<a id="sym-1812387"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 747 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxULongLong & pSrc)
```

AST · строки 747–747

```
747 Записывает в pDst значение (FbxUInt)pSrc
747 Возвращает true
```

<a id="sym-1812388"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 748 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 748–748

```
748 Возвращает false
```

<a id="sym-1812389"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 749 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxBool & pSrc)
```

AST · строки 749–749

```
749 Записывает в pDst значение (FbxUInt)pSrc
749 Возвращает true
```

<a id="sym-1812390"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 750 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxInt & pSrc)
```

AST · строки 750–750

```
750 Записывает в pDst значение (FbxUInt)pSrc
750 Возвращает true
```

<a id="sym-1812391"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 751 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxFloat & pSrc)
```

AST · строки 751–751

```
751 Записывает в pDst значение (FbxUInt)pSrc
751 Возвращает true
```

<a id="sym-1812392"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 752 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxDouble & pSrc)
```

AST · строки 752–752

```
752 Записывает в pDst значение (FbxUInt)pSrc
752 Возвращает true
```

<a id="sym-1812393"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 753 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 753–753

```
753 Возвращает false
```

<a id="sym-1812394"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 754 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 754–754

```
754 Возвращает false
```

<a id="sym-1812395"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 755 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 755–755

```
755 Возвращает false
```

<a id="sym-1812396"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 756 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 756–756

```
756 Возвращает false
```

<a id="sym-1812397"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 757 · function

```
bool FbxTypeCopy(FbxUInt & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–757

```
757 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812398"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 758 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 758–758

```
758 Возвращает false
```

<a id="sym-1812399"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 759 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 759–759

```
759 Возвращает false
```

<a id="sym-1812400"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 760 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 760–760

```
760 Возвращает false
```

<a id="sym-1812401"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 761 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 761–761

```
761 Возвращает false
```

<a id="sym-1812402"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 762 · function

```
bool FbxTypeCopy(FbxUInt &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 762–762

```
762 Возвращает false
```

<a id="sym-1812403"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 765 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxChar & pSrc)
```

AST · строки 765–765

```
765 Записывает в pDst значение (FbxLongLong)pSrc
765 Возвращает true
```

<a id="sym-1812404"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 766 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxUChar & pSrc)
```

AST · строки 766–766

```
766 Записывает в pDst значение (FbxLongLong)pSrc
766 Возвращает true
```

<a id="sym-1812405"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 767 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxShort & pSrc)
```

AST · строки 767–767

```
767 Записывает в pDst значение (FbxLongLong)pSrc
767 Возвращает true
```

<a id="sym-1812406"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 768 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxUShort & pSrc)
```

AST · строки 768–768

```
768 Записывает в pDst значение (FbxLongLong)pSrc
768 Возвращает true
```

<a id="sym-1812407"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 769 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxUInt & pSrc)
```

AST · строки 769–769

```
769 Записывает в pDst значение (FbxLongLong)pSrc
769 Возвращает true
```

<a id="sym-1812408"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 770 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxULongLong & pSrc)
```

AST · строки 770–770

```
770 Записывает в pDst значение (FbxLongLong)pSrc
770 Возвращает true
```

<a id="sym-1812409"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 771 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 771–771

```
771 Возвращает false
```

<a id="sym-1812410"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 772 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxBool & pSrc)
```

AST · строки 772–772

```
772 Записывает в pDst значение (FbxLongLong)pSrc
772 Возвращает true
```

<a id="sym-1812411"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 773 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxInt & pSrc)
```

AST · строки 773–773

```
773 Записывает в pDst значение (FbxLongLong)pSrc
773 Возвращает true
```

<a id="sym-1812412"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 774 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxFloat & pSrc)
```

AST · строки 774–774

```
774 Записывает в pDst значение (FbxLongLong)pSrc
774 Возвращает true
```

<a id="sym-1812413"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 775 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxDouble & pSrc)
```

AST · строки 775–775

```
775 Записывает в pDst значение (FbxLongLong)pSrc
775 Возвращает true
```

<a id="sym-1812414"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 776 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 776–776

```
776 Возвращает false
```

<a id="sym-1812415"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 777 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 777–777

```
777 Возвращает false
```

<a id="sym-1812416"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 778 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 778–778

```
778 Возвращает false
```

<a id="sym-1812417"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 779 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 779–779

```
779 Возвращает false
```

<a id="sym-1812418"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 780 · function

```
bool FbxTypeCopy(FbxLongLong & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–780

```
780 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812419"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 781 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 781–781

```
781 Возвращает false
```

<a id="sym-1812420"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 782 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 782–782

```
782 Возвращает false
```

<a id="sym-1812421"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 783 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 783–783

```
783 Возвращает false
```

<a id="sym-1812422"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 784 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 784–784

```
784 Возвращает false
```

<a id="sym-1812423"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 785 · function

```
bool FbxTypeCopy(FbxLongLong &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 785–785

```
785 Возвращает false
```

<a id="sym-1812424"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 788 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxChar & pSrc)
```

AST · строки 788–788

```
788 Записывает в pDst значение (FbxULongLong)pSrc
788 Возвращает true
```

<a id="sym-1812425"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 789 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxUChar & pSrc)
```

AST · строки 789–789

```
789 Записывает в pDst значение (FbxULongLong)pSrc
789 Возвращает true
```

<a id="sym-1812426"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 790 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxShort & pSrc)
```

AST · строки 790–790

```
790 Записывает в pDst значение (FbxULongLong)pSrc
790 Возвращает true
```

<a id="sym-1812427"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 791 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxUShort & pSrc)
```

AST · строки 791–791

```
791 Записывает в pDst значение (FbxULongLong)pSrc
791 Возвращает true
```

<a id="sym-1812428"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 792 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxUInt & pSrc)
```

AST · строки 792–792

```
792 Записывает в pDst значение (FbxULongLong)pSrc
792 Возвращает true
```

<a id="sym-1812429"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 793 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxLongLong & pSrc)
```

AST · строки 793–793

```
793 Записывает в pDst значение (FbxULongLong)pSrc
793 Возвращает true
```

<a id="sym-1812430"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 794 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 794–794

```
794 Возвращает false
```

<a id="sym-1812431"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 795 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxBool & pSrc)
```

AST · строки 795–795

```
795 Записывает в pDst значение (FbxULongLong)pSrc
795 Возвращает true
```

<a id="sym-1812432"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 796 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxInt & pSrc)
```

AST · строки 796–796

```
796 Записывает в pDst значение (FbxULongLong)pSrc
796 Возвращает true
```

<a id="sym-1812433"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 797 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxFloat & pSrc)
```

AST · строки 797–797

```
797 Записывает в pDst значение (FbxULongLong)pSrc
797 Возвращает true
```

<a id="sym-1812434"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 798 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxDouble & pSrc)
```

AST · строки 798–798

```
798 Записывает в pDst значение (FbxULongLong)pSrc
798 Возвращает true
```

<a id="sym-1812435"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 799 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 799–799

```
799 Возвращает false
```

<a id="sym-1812436"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 800 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 800–800

```
800 Возвращает false
```

<a id="sym-1812437"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 801 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 801–801

```
801 Возвращает false
```

<a id="sym-1812438"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 802 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 802–802

```
802 Возвращает false
```

<a id="sym-1812439"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 803 · function

```
bool FbxTypeCopy(FbxULongLong & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–803

```
803 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812440"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 804 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 804–804

```
804 Возвращает false
```

<a id="sym-1812441"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 805 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 805–805

```
805 Возвращает false
```

<a id="sym-1812442"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 806 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 806–806

```
806 Возвращает false
```

<a id="sym-1812443"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 807 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 807–807

```
807 Возвращает false
```

<a id="sym-1812444"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 808 · function

```
bool FbxTypeCopy(FbxULongLong &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 808–808

```
808 Возвращает false
```

<a id="sym-1812445"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 811 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxChar & pSrc)
```

AST · строки 811–811

```
811 Объявляет — FbxHalfFloat hf((float)pSrc);
811 Записывает в pDst значение hf
811 Возвращает true
```

<a id="sym-1812446"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 812 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxUChar & pSrc)
```

AST · строки 812–812

```
812 Объявляет — FbxHalfFloat hf((float)pSrc);
812 Записывает в pDst значение hf
812 Возвращает true
```

<a id="sym-1812447"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 813 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxShort & pSrc)
```

AST · строки 813–813

```
813 Объявляет — FbxHalfFloat hf((float)pSrc);
813 Записывает в pDst значение hf
813 Возвращает true
```

<a id="sym-1812448"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 814 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxUShort & pSrc)
```

AST · строки 814–814

```
814 Объявляет — FbxHalfFloat hf((float)pSrc);
814 Записывает в pDst значение hf
814 Возвращает true
```

<a id="sym-1812449"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 815 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxUInt & pSrc)
```

AST · строки 815–815

```
815 Объявляет — FbxHalfFloat hf((float)pSrc);
815 Записывает в pDst значение hf
815 Возвращает true
```

<a id="sym-1812450"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 816 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxLongLong & pSrc)
```

AST · строки 816–816

```
816 Объявляет — FbxHalfFloat hf((float)pSrc);
816 Записывает в pDst значение hf
816 Возвращает true
```

<a id="sym-1812451"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 817 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxULongLong & pSrc)
```

AST · строки 817–817

```
817 Объявляет — FbxHalfFloat hf((float)pSrc);
817 Записывает в pDst значение hf
817 Возвращает true
```

<a id="sym-1812452"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 818 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxBool & pSrc)
```

AST · строки 818–818

```
818 Объявляет — FbxHalfFloat hf((float)pSrc);
818 Записывает в pDst значение hf
818 Возвращает true
```

<a id="sym-1812453"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 819 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxInt & pSrc)
```

AST · строки 819–819

```
819 Объявляет — FbxHalfFloat hf((float)pSrc);
819 Записывает в pDst значение hf
819 Возвращает true
```

<a id="sym-1812454"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 820 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxFloat & pSrc)
```

AST · строки 820–820

```
820 Объявляет — FbxHalfFloat hf((float)pSrc);
820 Записывает в pDst значение hf
820 Возвращает true
```

<a id="sym-1812455"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 821 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxDouble & pSrc)
```

AST · строки 821–821

```
821 Объявляет — FbxHalfFloat hf((float)pSrc);
821 Записывает в pDst значение hf
821 Возвращает true
```

<a id="sym-1812456"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 822 · function

```
bool FbxTypeCopy(FbxHalfFloat &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 822–822

```
822 Возвращает false
```

<a id="sym-1812457"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 823 · function

```
bool FbxTypeCopy(FbxHalfFloat &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 823–823

```
823 Возвращает false
```

<a id="sym-1812458"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 824 · function

```
bool FbxTypeCopy(FbxHalfFloat &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 824–824

```
824 Возвращает false
```

<a id="sym-1812459"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 825 · function

```
bool FbxTypeCopy(FbxHalfFloat &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 825–825

```
825 Возвращает false
```

<a id="sym-1812460"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 826 · function

```
bool FbxTypeCopy(FbxHalfFloat &,const FbxString &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 826–826

```
826 Возвращает false
```

<a id="sym-1812461"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 827 · function

```
bool FbxTypeCopy(FbxHalfFloat &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 827–827

```
827 Возвращает false
```

<a id="sym-1812462"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 828 · function

```
bool FbxTypeCopy(FbxHalfFloat &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 828–828

```
828 Возвращает false
```

<a id="sym-1812463"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 829 · function

```
bool FbxTypeCopy(FbxHalfFloat &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 829–829

```
829 Возвращает false
```

<a id="sym-1812464"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 830 · function

```
bool FbxTypeCopy(FbxHalfFloat & pDst,const FbxDistance & pSrc)
```

AST · строки 830–830

```
830 Объявляет — FbxHalfFloat hf(pSrc.internalValue());
830 Записывает в pDst значение hf
830 Возвращает true
```

<a id="sym-1812465"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 831 · function

```
bool FbxTypeCopy(FbxHalfFloat &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 831–831

```
831 Возвращает false
```

<a id="sym-1812466"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 834 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxChar & pSrc)
```

AST · строки 834–834

```
834 Записывает в pDst значение (FbxFloat)pSrc
834 Возвращает true
```

<a id="sym-1812467"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 835 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxUChar & pSrc)
```

AST · строки 835–835

```
835 Записывает в pDst значение (FbxFloat)pSrc
835 Возвращает true
```

<a id="sym-1812468"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 836 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxShort & pSrc)
```

AST · строки 836–836

```
836 Записывает в pDst значение (FbxFloat)pSrc
836 Возвращает true
```

<a id="sym-1812469"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 837 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxUShort & pSrc)
```

AST · строки 837–837

```
837 Записывает в pDst значение (FbxFloat)pSrc
837 Возвращает true
```

<a id="sym-1812470"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 838 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxUInt & pSrc)
```

AST · строки 838–838

```
838 Записывает в pDst значение (FbxFloat)pSrc
838 Возвращает true
```

<a id="sym-1812471"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 839 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxLongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 839–839

```
839 Возвращает false
```

<a id="sym-1812472"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 840 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxULongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 840–840

```
840 Возвращает false
```

<a id="sym-1812473"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 841 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxHalfFloat & pSrc)
```

AST · строки 841–841

```
841 Записывает в pDst значение pSrc.value()
841 Возвращает true
```

<a id="sym-1812474"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 842 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxBool & pSrc)
```

AST · строки 842–842

```
842 Записывает в pDst значение (FbxFloat)pSrc
842 Возвращает true
```

<a id="sym-1812475"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 843 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxInt & pSrc)
```

AST · строки 843–843

```
843 Записывает в pDst значение (FbxFloat)pSrc
843 Возвращает true
```

<a id="sym-1812476"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 844 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxDouble & pSrc)
```

AST · строки 844–844

```
844 Записывает в pDst значение (FbxFloat)pSrc
844 Возвращает true
```

<a id="sym-1812477"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 845 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 845–845

```
845 Возвращает false
```

<a id="sym-1812478"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 846 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 846–846

```
846 Возвращает false
```

<a id="sym-1812479"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 847 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 847–847

```
847 Возвращает false
```

<a id="sym-1812480"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 848 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 848–848

```
848 Возвращает false
```

<a id="sym-1812481"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 849 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxString &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 849–849

```
849 Возвращает false
```

<a id="sym-1812482"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 850 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 850–850

```
850 Возвращает false
```

<a id="sym-1812483"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 851 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 851–851

```
851 Возвращает false
```

<a id="sym-1812484"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 852 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 852–852

```
852 Возвращает false
```

<a id="sym-1812485"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 853 · function

```
bool FbxTypeCopy(FbxFloat & pDst,const FbxDistance & pSrc)
```

AST · строки 853–853

```
853 Записывает в pDst значение pSrc.internalValue()
853 Возвращает true
```

<a id="sym-1812486"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 854 · function

```
bool FbxTypeCopy(FbxFloat &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 854–854

```
854 Возвращает false
```

<a id="sym-1812487"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 857 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxChar & pSrc)
```

AST · строки 857–857

```
857 Записывает в pDst значение (FbxDouble)pSrc
857 Возвращает true
```

<a id="sym-1812488"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 858 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxUChar & pSrc)
```

AST · строки 858–858

```
858 Записывает в pDst значение (FbxDouble)pSrc
858 Возвращает true
```

<a id="sym-1812489"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 859 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxShort & pSrc)
```

AST · строки 859–859

```
859 Записывает в pDst значение (FbxDouble)pSrc
859 Возвращает true
```

<a id="sym-1812490"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 860 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxUShort & pSrc)
```

AST · строки 860–860

```
860 Записывает в pDst значение (FbxDouble)pSrc
860 Возвращает true
```

<a id="sym-1812491"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 861 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxUInt & pSrc)
```

AST · строки 861–861

```
861 Записывает в pDst значение (FbxDouble)pSrc
861 Возвращает true
```

<a id="sym-1812492"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 862 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxLongLong & pSrc)
```

AST · строки 862–862

```
862 Записывает в pDst значение (FbxDouble)pSrc
862 Возвращает true
```

<a id="sym-1812493"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 863 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxULongLong & pSrc)
```

AST · строки 863–863

```
863 Записывает в pDst значение (FbxDouble)pSrc
863 Возвращает true
```

<a id="sym-1812494"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 864 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxHalfFloat & pSrc)
```

AST · строки 864–864

```
864 Записывает в pDst значение (FbxDouble)pSrc.value()
864 Возвращает true
```

<a id="sym-1812495"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 865 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxBool & pSrc)
```

AST · строки 865–865

```
865 Записывает в pDst значение (FbxDouble)pSrc
865 Возвращает true
```

<a id="sym-1812496"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 866 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxInt & pSrc)
```

AST · строки 866–866

```
866 Записывает в pDst значение (FbxDouble)pSrc
866 Возвращает true
```

<a id="sym-1812497"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 867 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxFloat & pSrc)
```

AST · строки 867–867

```
867 Записывает в pDst значение (FbxDouble)pSrc
867 Возвращает true
```

<a id="sym-1812498"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 868 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxDouble2 & pSrc)
```

AST · строки 868–868

```
868 Записывает в pDst значение (FbxDouble)pSrc[0]
868 Возвращает true
```

<a id="sym-1812499"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 869 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxDouble3 & pSrc)
```

AST · строки 869–869

```
869 Записывает в pDst значение (FbxDouble)pSrc[0]
869 Возвращает true
```

<a id="sym-1812500"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 870 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxDouble4 & pSrc)
```

AST · строки 870–870

```
870 Записывает в pDst значение (FbxDouble)pSrc[0]
870 Возвращает true
```

<a id="sym-1812501"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 871 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxDouble4x4 & pSrc)
```

AST · строки 871–871

```
871 Записывает в pDst значение (FbxDouble)pSrc[0][0]
871 Возвращает true
```

<a id="sym-1812502"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 872 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxString & pSrc)
```

Возвращает результат FbxTypeCopyStr с аргументами pDst, pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–872

```
872 Возвращает FbxTypeCopyStr(pDst, pSrc)
```

<a id="sym-1812503"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 873 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxTime & pSrc)
```

AST · строки 873–873

```
873 Записывает в pDst значение (FbxDouble)pSrc.GetSecondDouble()
873 Возвращает true
```

<a id="sym-1812504"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 874 · function

```
bool FbxTypeCopy(FbxDouble & pDst,const FbxDistance & pSrc)
```

AST · строки 874–874

```
874 Записывает в pDst значение pSrc.internalValue()
874 Возвращает true
```

<a id="sym-1812505"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 877 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxChar & pSrc)
```

AST · строки 877–877

```
877 Записывает в pDst значение (FbxDouble)pSrc
877 Возвращает true
```

<a id="sym-1812506"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 878 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxUChar & pSrc)
```

AST · строки 878–878

```
878 Записывает в pDst значение (FbxDouble)pSrc
878 Возвращает true
```

<a id="sym-1812507"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 879 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxShort & pSrc)
```

AST · строки 879–879

```
879 Записывает в pDst значение (FbxDouble)pSrc
879 Возвращает true
```

<a id="sym-1812508"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 880 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxUShort & pSrc)
```

AST · строки 880–880

```
880 Записывает в pDst значение (FbxDouble)pSrc
880 Возвращает true
```

<a id="sym-1812509"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 881 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxUInt & pSrc)
```

AST · строки 881–881

```
881 Записывает в pDst значение (FbxDouble)pSrc
881 Возвращает true
```

<a id="sym-1812510"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 882 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxLongLong & pSrc)
```

AST · строки 882–882

```
882 Записывает в pDst значение (FbxDouble)pSrc
882 Возвращает true
```

<a id="sym-1812511"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 883 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxULongLong & pSrc)
```

AST · строки 883–883

```
883 Записывает в pDst значение (FbxDouble)pSrc
883 Возвращает true
```

<a id="sym-1812512"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 884 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxHalfFloat & pSrc)
```

AST · строки 884–884

```
884 Записывает в pDst значение (FbxDouble)pSrc.value()
884 Возвращает true
```

<a id="sym-1812513"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 885 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxBool & pSrc)
```

AST · строки 885–885

```
885 Записывает в pDst значение (FbxDouble)pSrc
885 Возвращает true
```

<a id="sym-1812514"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 886 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxInt & pSrc)
```

AST · строки 886–886

```
886 Записывает в pDst значение (FbxDouble)pSrc
886 Возвращает true
```

<a id="sym-1812515"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 887 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxFloat & pSrc)
```

AST · строки 887–887

```
887 Записывает в pDst значение (FbxDouble)pSrc
887 Возвращает true
```

<a id="sym-1812516"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 888 · function

```
bool FbxTypeCopy(FbxDouble2 & pDst,const FbxDouble & pSrc)
```

AST · строки 888–888

```
888 Записывает в pDst значение (FbxDouble)pSrc
888 Возвращает true
```

<a id="sym-1812517"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 891 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxChar & pSrc)
```

AST · строки 891–891

```
891 Записывает в pDst значение (FbxDouble)pSrc
891 Возвращает true
```

<a id="sym-1812518"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 892 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxUChar & pSrc)
```

AST · строки 892–892

```
892 Записывает в pDst значение (FbxDouble)pSrc
892 Возвращает true
```

<a id="sym-1812519"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 893 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxShort & pSrc)
```

AST · строки 893–893

```
893 Записывает в pDst значение (FbxDouble)pSrc
893 Возвращает true
```

<a id="sym-1812520"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 894 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxUShort & pSrc)
```

AST · строки 894–894

```
894 Записывает в pDst значение (FbxDouble)pSrc
894 Возвращает true
```

<a id="sym-1812521"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 895 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxUInt & pSrc)
```

AST · строки 895–895

```
895 Записывает в pDst значение (FbxDouble)pSrc
895 Возвращает true
```

<a id="sym-1812522"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 896 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxLongLong & pSrc)
```

AST · строки 896–896

```
896 Записывает в pDst значение (FbxDouble)pSrc
896 Возвращает true
```

<a id="sym-1812523"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 897 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxULongLong & pSrc)
```

AST · строки 897–897

```
897 Записывает в pDst значение (FbxDouble)pSrc
897 Возвращает true
```

<a id="sym-1812524"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 898 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxHalfFloat & pSrc)
```

AST · строки 898–898

```
898 Записывает в pDst значение (FbxDouble)pSrc.value()
898 Возвращает true
```

<a id="sym-1812525"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 899 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxBool & pSrc)
```

AST · строки 899–899

```
899 Записывает в pDst значение (FbxDouble)pSrc
899 Возвращает true
```

<a id="sym-1812526"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 900 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxInt & pSrc)
```

AST · строки 900–900

```
900 Записывает в pDst значение (FbxDouble)pSrc
900 Возвращает true
```

<a id="sym-1812527"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 901 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxFloat & pSrc)
```

AST · строки 901–901

```
901 Записывает в pDst значение (FbxDouble)pSrc
901 Возвращает true
```

<a id="sym-1812528"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 902 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxDouble & pSrc)
```

AST · строки 902–902

```
902 Записывает в pDst значение (FbxDouble)pSrc
902 Возвращает true
```

<a id="sym-1812529"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 903 · function

```
bool FbxTypeCopy(FbxDouble3 &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 903–903

```
903 Возвращает false
```

<a id="sym-1812530"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 904 · function

```
bool FbxTypeCopy(FbxDouble3 & pDst,const FbxDouble4 & pSrc)
```

AST · строки 904–904

```
904 Записывает в pDst значение pSrc
904 Возвращает true
```

<a id="sym-1812531"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 905 · function

```
bool FbxTypeCopy(FbxDouble3 &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 905–905

```
905 Возвращает false
```

<a id="sym-1812532"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 906 · function

```
bool FbxTypeCopy(FbxDouble3 &,const FbxString &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 906–906

```
906 Возвращает false
```

<a id="sym-1812533"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 907 · function

```
bool FbxTypeCopy(FbxDouble3 &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 907–907

```
907 Возвращает false
```

<a id="sym-1812534"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 908 · function

```
bool FbxTypeCopy(FbxDouble3 &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 908–908

```
908 Возвращает false
```

<a id="sym-1812535"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 909 · function

```
bool FbxTypeCopy(FbxDouble3 &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 909–909

```
909 Возвращает false
```

<a id="sym-1812536"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 910 · function

```
bool FbxTypeCopy(FbxDouble3 &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 910–910

```
910 Возвращает false
```

<a id="sym-1812537"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 911 · function

```
bool FbxTypeCopy(FbxDouble3 &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 911–911

```
911 Возвращает false
```

<a id="sym-1812538"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 914 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxChar &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 914–914

```
914 Возвращает false
```

<a id="sym-1812539"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 915 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxUChar &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 915–915

```
915 Возвращает false
```

<a id="sym-1812540"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 916 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 916–916

```
916 Возвращает false
```

<a id="sym-1812541"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 917 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxUShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 917–917

```
917 Возвращает false
```

<a id="sym-1812542"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 918 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxUInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 918–918

```
918 Возвращает false
```

<a id="sym-1812543"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 919 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxLongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 919–919

```
919 Возвращает false
```

<a id="sym-1812544"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 920 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxULongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 920–920

```
920 Возвращает false
```

<a id="sym-1812545"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 921 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 921–921

```
921 Возвращает false
```

<a id="sym-1812546"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 922 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxBool &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 922–922

```
922 Возвращает false
```

<a id="sym-1812547"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 923 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 923–923

```
923 Возвращает false
```

<a id="sym-1812548"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 924 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 924–924

```
924 Возвращает false
```

<a id="sym-1812549"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 925 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxDouble &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 925–925

```
925 Возвращает false
```

<a id="sym-1812550"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 926 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 926–926

```
926 Возвращает false
```

<a id="sym-1812551"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 927 · function

```
bool FbxTypeCopy(FbxDouble4 & pDst,const FbxDouble3 & pSrc)
```

AST · строки 927–927

```
927 Записывает в pDst значение pSrc
927 Возвращает true
```

<a id="sym-1812552"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 928 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 928–928

```
928 Возвращает false
```

<a id="sym-1812553"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 929 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxString &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 929–929

```
929 Возвращает false
```

<a id="sym-1812554"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 930 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 930–930

```
930 Возвращает false
```

<a id="sym-1812555"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 931 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 931–931

```
931 Возвращает false
```

<a id="sym-1812556"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 932 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 932–932

```
932 Возвращает false
```

<a id="sym-1812557"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 933 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 933–933

```
933 Возвращает false
```

<a id="sym-1812558"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 934 · function

```
bool FbxTypeCopy(FbxDouble4 &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 934–934

```
934 Возвращает false
```

<a id="sym-1812559"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 937 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxChar & pSrc)
```

AST · строки 937–937

```
937 Записывает в pDst значение FbxString((int)pSrc)
937 Возвращает true
```

<a id="sym-1812560"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 938 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxUChar & pSrc)
```

AST · строки 938–938

```
938 Записывает в pDst значение FbxString((int)pSrc)
938 Возвращает true
```

<a id="sym-1812561"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 939 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxShort & pSrc)
```

AST · строки 939–939

```
939 Записывает в pDst значение FbxString((int)pSrc)
939 Возвращает true
```

<a id="sym-1812562"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 940 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxUShort & pSrc)
```

AST · строки 940–940

```
940 Записывает в pDst значение FbxString((int)pSrc)
940 Возвращает true
```

<a id="sym-1812563"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 941 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxUInt & pSrc)
```

AST · строки 941–941

```
941 Записывает в pDst значение FbxString((int)pSrc)
941 Возвращает true
```

<a id="sym-1812564"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 942 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxLongLong & pSrc)
```

AST · строки 942–942

```
942 Записывает в pDst значение FbxString((int)pSrc)
942 Возвращает true
```

<a id="sym-1812565"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 943 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxULongLong & pSrc)
```

AST · строки 943–943

```
943 Записывает в pDst значение FbxString((int)pSrc)
943 Возвращает true
```

<a id="sym-1812566"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 944 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxHalfFloat & pSrc)
```

AST · строки 944–944

```
944 Записывает в pDst значение FbxString((float)pSrc.value())
944 Возвращает true
```

<a id="sym-1812567"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 945 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxBool & pSrc)
```

AST · строки 945–945

```
945 Записывает в pDst значение pSrc ? "true" : "false"
945 Возвращает true
```

<a id="sym-1812568"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 946 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxInt & pSrc)
```

AST · строки 946–946

```
946 Записывает в pDst значение FbxString((int)pSrc)
946 Возвращает true
```

<a id="sym-1812569"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 947 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxFloat & pSrc)
```

AST · строки 947–947

```
947 Записывает в pDst значение FbxString(pSrc)
947 Возвращает true
```

<a id="sym-1812570"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 948 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxDouble & pSrc)
```

AST · строки 948–948

```
948 Записывает в pDst значение FbxString(pSrc)
948 Возвращает true
```

<a id="sym-1812571"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 949 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxDouble2 & pSrc)
```

AST · строки 949–949

```
949 Записывает в pDst значение FbxString(pSrc[0])+","+FbxString(pSrc[1])
949 Возвращает true
```

<a id="sym-1812572"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 950 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxDouble3 & pSrc)
```

AST · строки 950–950

```
950 Записывает в pDst значение FbxString(pSrc[0])+","+FbxString(pSrc[1])+","+FbxString(pSrc[2])
950 Возвращает true
```

<a id="sym-1812573"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 951 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxDouble4 & pSrc)
```

AST · строки 951–951

```
951 Записывает в pDst значение FbxString(pSrc[0])+","+FbxString(pSrc[1])+","+FbxString(pSrc[2])+","+FbxString(pSrc[3])
951 Возвращает true
```

<a id="sym-1812574"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 952 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxDouble4x4 & pSrc)
```

AST · строки 952–952

```
952 Записывает в pDst значение FbxString(pSrc[0][0])+","+FbxString(pSrc[0][1])+","+FbxString(pSrc[0][2])+","+FbxString(pSrc[0][3])
952 Возвращает true
```

<a id="sym-1812575"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 953 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxTime & pSrc)
```

AST · строки 953–953

```
953 Объявляет — char lTimeStr[128];
953 Вызывает pSrc.GetTimeString(lTimeStr, FbxUShort(128))
953 Записывает в pDst значение lTimeStr
953 Возвращает true
```

<a id="sym-1812576"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 954 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxReference &)
```

AST · строки 954–954

```
954 Записывает в pDst значение "<reference>"
954 Возвращает true
```

<a id="sym-1812577"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 955 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxBlob &)
```

AST · строки 955–955

```
955 Записывает в pDst значение "<blob>"
955 Возвращает true
```

<a id="sym-1812578"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 956 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxDistance & pSrc)
```

AST · строки 956–956

```
956 Записывает в pDst значение FbxString(pSrc.value()) + " " +pSrc.unitName()
956 Возвращает true
```

<a id="sym-1812579"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 957 · function

```
bool FbxTypeCopy(FbxString & pDst,const FbxDateTime & pSrc)
```

AST · строки 957–957

```
957 Записывает в pDst значение pSrc.toString()
957 Возвращает true
```

<a id="sym-1812580"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 960 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxChar & pSrc)
```

AST · строки 960–960

```
960 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
960 Возвращает true
```

<a id="sym-1812581"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 961 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxUChar & pSrc)
```

AST · строки 961–961

```
961 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
961 Возвращает true
```

<a id="sym-1812582"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 962 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxShort & pSrc)
```

AST · строки 962–962

```
962 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
962 Возвращает true
```

<a id="sym-1812583"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 963 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxUShort & pSrc)
```

AST · строки 963–963

```
963 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
963 Возвращает true
```

<a id="sym-1812584"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 964 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxUInt & pSrc)
```

AST · строки 964–964

```
964 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
964 Возвращает true
```

<a id="sym-1812585"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 965 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxLongLong & pSrc)
```

AST · строки 965–965

```
965 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
965 Возвращает true
```

<a id="sym-1812586"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 966 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxULongLong & pSrc)
```

AST · строки 966–966

```
966 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
966 Возвращает true
```

<a id="sym-1812587"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 967 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxHalfFloat & pSrc)
```

AST · строки 967–967

```
967 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
967 Возвращает true
```

<a id="sym-1812588"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 968 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxBool & pSrc)
```

AST · строки 968–968

```
968 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
968 Возвращает true
```

<a id="sym-1812589"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 969 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxInt & pSrc)
```

AST · строки 969–969

```
969 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
969 Возвращает true
```

<a id="sym-1812590"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 970 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxFloat & pSrc)
```

AST · строки 970–970

```
970 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
970 Возвращает true
```

<a id="sym-1812591"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 971 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxDouble & pSrc)
```

AST · строки 971–971

```
971 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
971 Возвращает true
```

<a id="sym-1812592"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 972 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxDouble2 & pSrc)
```

AST · строки 972–972

```
972 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
972 Возвращает true
```

<a id="sym-1812593"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 973 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxDouble3 & pSrc)
```

AST · строки 973–973

```
973 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
973 Возвращает true
```

<a id="sym-1812594"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 974 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxDouble4 & pSrc)
```

AST · строки 974–974

```
974 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
974 Возвращает true
```

<a id="sym-1812595"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 975 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxDouble4x4 & pSrc)
```

AST · строки 975–975

```
975 Вызывает pDst.Assign(&pSrc, sizeof(pSrc))
975 Возвращает true
```

<a id="sym-1812596"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 976 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxString & pSrc)
```

AST · строки 976–983

```
978 Объявляет — bool lCastable = pSrc.GetLen() == pSrc.GetLen();
979 Вызывает FBX_ASSERT( lCastable )
980 Если ( lCastable )
981   Вызывает pDst.Assign(pSrc.Buffer(), (int)pSrc.GetLen())
982 Возвращает lCastable
```

<a id="sym-1812597"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 984 · function

```
bool FbxTypeCopy(FbxBlob & pDst,const FbxTime & pSrc)
```

AST · строки 984–984

```
984 Объявляет — FbxLongLong t = pSrc.Get();
984 Вызывает pDst.Assign( &t, sizeof(t))
984 Возвращает true
```

<a id="sym-1812598"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 985 · function

```
bool FbxTypeCopy(FbxBlob &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 985–985

```
985 Возвращает false
```

<a id="sym-1812599"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 986 · function

```
bool FbxTypeCopy(FbxBlob &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 986–986

```
986 Возвращает false
```

<a id="sym-1812600"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 987 · function

```
bool FbxTypeCopy(FbxBlob &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 987–987

```
987 Возвращает false
```

<a id="sym-1812601"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 990 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxChar &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 990–990

```
990 Возвращает false
```

<a id="sym-1812602"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 991 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxUChar &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 991–991

```
991 Возвращает false
```

<a id="sym-1812603"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 992 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 992–992

```
992 Возвращает false
```

<a id="sym-1812604"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 993 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxUShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 993–993

```
993 Возвращает false
```

<a id="sym-1812605"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 994 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxUInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 994–994

```
994 Возвращает false
```

<a id="sym-1812606"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 995 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxLongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 995–995

```
995 Возвращает false
```

<a id="sym-1812607"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 996 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxULongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 996–996

```
996 Возвращает false
```

<a id="sym-1812608"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 997 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 997–997

```
997 Возвращает false
```

<a id="sym-1812609"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 998 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxBool &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 998–998

```
998 Возвращает false
```

<a id="sym-1812610"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 999 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 999–999

```
999 Возвращает false
```

<a id="sym-1812611"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1000 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1000–1000

```
1000 Возвращает false
```

<a id="sym-1812612"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1001 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxDouble &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1001–1001

```
1001 Возвращает false
```

<a id="sym-1812613"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1002 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1002–1002

```
1002 Возвращает false
```

<a id="sym-1812614"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1003 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1003–1003

```
1003 Возвращает false
```

<a id="sym-1812615"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1004 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1004–1004

```
1004 Возвращает false
```

<a id="sym-1812616"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1005 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1005–1005

```
1005 Возвращает false
```

<a id="sym-1812617"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1006 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxString &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1006–1006

```
1006 Возвращает false
```

<a id="sym-1812618"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1007 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1007–1007

```
1007 Возвращает false
```

<a id="sym-1812619"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1008 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1008–1008

```
1008 Возвращает false
```

<a id="sym-1812620"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1009 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1009–1009

```
1009 Возвращает false
```

<a id="sym-1812621"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1010 · function

```
bool FbxTypeCopy(FbxDistance &,const FbxDateTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1010–1010

```
1010 Возвращает false
```

<a id="sym-1812622"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1013 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxChar &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1013–1013

```
1013 Возвращает false
```

<a id="sym-1812623"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1014 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxUChar &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1014–1014

```
1014 Возвращает false
```

<a id="sym-1812624"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1015 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1015–1015

```
1015 Возвращает false
```

<a id="sym-1812625"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1016 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxUShort &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1016–1016

```
1016 Возвращает false
```

<a id="sym-1812626"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1017 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxUInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1017–1017

```
1017 Возвращает false
```

<a id="sym-1812627"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1018 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxLongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1018–1018

```
1018 Возвращает false
```

<a id="sym-1812628"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1019 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxULongLong &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1019–1019

```
1019 Возвращает false
```

<a id="sym-1812629"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1020 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxHalfFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1020–1020

```
1020 Возвращает false
```

<a id="sym-1812630"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1021 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxBool &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1021–1021

```
1021 Возвращает false
```

<a id="sym-1812631"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1022 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxInt &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1022–1022

```
1022 Возвращает false
```

<a id="sym-1812632"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1023 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxFloat &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1023–1023

```
1023 Возвращает false
```

<a id="sym-1812633"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1024 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxDouble &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1024–1024

```
1024 Возвращает false
```

<a id="sym-1812634"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1025 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxDouble2 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1025–1025

```
1025 Возвращает false
```

<a id="sym-1812635"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1026 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxDouble3 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1026–1026

```
1026 Возвращает false
```

<a id="sym-1812636"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1027 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxDouble4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1027–1027

```
1027 Возвращает false
```

<a id="sym-1812637"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1028 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxDouble4x4 &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1028–1028

```
1028 Возвращает false
```

<a id="sym-1812638"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1029 · function

```
bool FbxTypeCopy(FbxDateTime & pDst,const FbxString & pSrc)
```

Возвращает результат pDst.fromString с аргументами pSrc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1029–1029

```
1029 Возвращает pDst.fromString(pSrc)
```

<a id="sym-1812639"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1030 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxTime &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1030–1030

```
1030 Возвращает false
```

<a id="sym-1812640"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1031 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxReference &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1031–1031

```
1031 Возвращает false
```

<a id="sym-1812641"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1032 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxBlob &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1032–1032

```
1032 Возвращает false
```

<a id="sym-1812642"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1033 · function

```
bool FbxTypeCopy(FbxDateTime &,const FbxDistance &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1033–1033

```
1033 Возвращает false
```

<a id="sym-1812643"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1035 · function

```
bool FbxTypeCopy(T & pDst,const void * pSrc,EFbxType pSrcType)
```

AST · строки 1035–1072

```
1037 Выбор ветви — switch( pSrcType )
1039   Ветка eFbxChar
1039     Возвращает FbxTypeCopy(pDst, *(FbxChar*)pSrc)
1040   Ветка eFbxUChar
1040     Возвращает FbxTypeCopy(pDst, *(FbxUChar*)pSrc)
1041   Ветка eFbxShort
1041     Возвращает FbxTypeCopy(pDst, *(FbxShort*)pSrc)
1042   Ветка eFbxUShort
1042     Возвращает FbxTypeCopy(pDst, *(FbxUShort*)pSrc)
1043   Ветка eFbxUInt
1043     Возвращает FbxTypeCopy(pDst, *(FbxUInt*)pSrc)
1044   Ветка eFbxLongLong
1044     Возвращает FbxTypeCopy(pDst, *(FbxLongLong*)pSrc)
1045   Ветка eFbxULongLong
1045     Возвращает FbxTypeCopy(pDst, *(FbxULongLong*)pSrc)
1046   Ветка eFbxHalfFloat
1046     Возвращает FbxTypeCopy(pDst, *(FbxHalfFloat*)pSrc)
1047   Ветка eFbxBool
1047     Возвращает FbxTypeCopy(pDst, *(FbxBool*)pSrc)
1048   Ветка eFbxInt
1048     Возвращает FbxTypeCopy(pDst, *(FbxInt*)pSrc)
1049   Ветка eFbxFloat
1049     Возвращает FbxTypeCopy(pDst, *(FbxFloat*)pSrc)
1050   Ветка eFbxDouble
1050     Возвращает FbxTypeCopy(pDst, *(FbxDouble*)pSrc)
1051   Ветка eFbxDouble2
1051     Возвращает FbxTypeCopy(pDst, *(FbxDouble2*)pSrc)
1052   Ветка eFbxDouble3
1052     Возвращает FbxTypeCopy(pDst, *(FbxDouble3*)pSrc)
1053   Ветка eFbxDouble4
1053     Возвращает FbxTypeCopy(pDst, *(FbxDouble4*)pSrc)
1054   Ветка eFbxDouble4x4
1054     Возвращает FbxTypeCopy(pDst, *(FbxDouble4x4*)pSrc)
1055   Ветка eFbxEnumM
1056   Ветка eFbxEnum
1056     Возвращает FbxTypeCopy(pDst, *(FbxEnum*)pSrc)
1057   Ветка eFbxString
1057     Возвращает FbxTypeCopy(pDst, *(FbxString*)pSrc)
1058   Ветка eFbxTime
1058     Возвращает FbxTypeCopy(pDst, *(FbxTime*)pSrc)
1059   Ветка eFbxBlob
1059     Возвращает FbxTypeCopy(pDst, *(FbxBlob*)pSrc)
1060   Ветка eFbxDistance
1060     Возвращает FbxTypeCopy(pDst, *(FbxDistance*)pSrc)
1061   Ветка eFbxDateTime
1061     Возвращает FbxTypeCopy(pDst, *(FbxDateTime*)pSrc)
1063   Ветка eFbxReference
1064     Вызывает FBX_ASSERT_NOW("Trying to set value on a void Reference type" )
1065     Выходит из ближайшего цикла или switch — break;
1067   Ветка default
1068     Вызывает FBX_ASSERT_NOW("Trying to assign an unknown type" )
1069     Выходит из ближайшего цикла или switch — break;
1071 Возвращает false
```

<a id="sym-1812644"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1074 · function

```
bool FbxTypeCopy(void * pDst,EFbxType pDstType,const T & pSrc)
```

AST · строки 1074–1111

```
1076 Выбор ветви — switch( pDstType )
1078   Ветка eFbxChar
1078     Возвращает FbxTypeCopy(*(FbxChar*)pDst, pSrc)
1079   Ветка eFbxUChar
1079     Возвращает FbxTypeCopy(*(FbxUChar*)pDst, pSrc)
1080   Ветка eFbxShort
1080     Возвращает FbxTypeCopy(*(FbxShort*)pDst, pSrc)
1081   Ветка eFbxUShort
1081     Возвращает FbxTypeCopy(*(FbxUShort*)pDst, pSrc)
1082   Ветка eFbxUInt
1082     Возвращает FbxTypeCopy(*(FbxUInt*)pDst, pSrc)
1083   Ветка eFbxLongLong
1083     Возвращает FbxTypeCopy(*(FbxLongLong*)pDst, pSrc)
1084   Ветка eFbxULongLong
1084     Возвращает FbxTypeCopy(*(FbxULongLong*)pDst, pSrc)
1085   Ветка eFbxHalfFloat
1085     Возвращает FbxTypeCopy(*(FbxHalfFloat*)pDst, pSrc)
1086   Ветка eFbxBool
1086     Возвращает FbxTypeCopy(*(FbxBool*)pDst, pSrc)
1087   Ветка eFbxInt
1087     Возвращает FbxTypeCopy(*(FbxInt*)pDst, pSrc)
1088   Ветка eFbxFloat
1088     Возвращает FbxTypeCopy(*(FbxFloat*)pDst, pSrc)
1089   Ветка eFbxDouble
1089     Возвращает FbxTypeCopy(*(FbxDouble*)pDst, pSrc)
1090   Ветка eFbxDouble2
1090     Возвращает FbxTypeCopy(*(FbxDouble2*)pDst, pSrc)
1091   Ветка eFbxDouble3
1091     Возвращает FbxTypeCopy(*(FbxDouble3*)pDst, pSrc)
1092   Ветка eFbxDouble4
1092     Возвращает FbxTypeCopy(*(FbxDouble4*)pDst, pSrc)
1093   Ветка eFbxDouble4x4
1093     Возвращает FbxTypeCopy(*(FbxDouble4x4*)pDst, pSrc)
1094   Ветка eFbxEnumM
1095   Ветка eFbxEnum
1095     Возвращает FbxTypeCopy(*(FbxEnum*)pDst, pSrc)
1096   Ветка eFbxString
1096     Возвращает FbxTypeCopy(*(FbxString*)pDst, pSrc)
1097   Ветка eFbxTime
1097     Возвращает FbxTypeCopy(*(FbxTime*)pDst, pSrc)
1098   Ветка eFbxBlob
1098     Возвращает FbxTypeCopy(*(FbxBlob*)pDst, pSrc)
1099   Ветка eFbxDistance
1099     Возвращает FbxTypeCopy(*(FbxDistance*)pDst, pSrc)
1100   Ветка eFbxDateTime
1100     Возвращает FbxTypeCopy(*(FbxDateTime*)pDst, pSrc)
1102   Ветка eFbxReference
1103     Вызывает FBX_ASSERT_NOW("Trying to set value on a void Reference type" )
1104     Выходит из ближайшего цикла или switch — break;
1106   Ветка default
1107     Вызывает FBX_ASSERT_NOW("Trying to assign an unknown type" )
1108     Выходит из ближайшего цикла или switch — break;
1110 Возвращает false
```

<a id="sym-1812645"></a>

## FbxTypeCopy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1113 · function

```
bool FbxTypeCopy(void * pDst,EFbxType pDstType,const void * pSrc,EFbxType pSrcType)
```

AST · строки 1113–1150

```
1115 Выбор ветви — switch( pSrcType )
1117   Ветка eFbxChar
1117     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxChar*)pSrc)
1118   Ветка eFbxUChar
1118     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxUChar*)pSrc)
1119   Ветка eFbxShort
1119     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxShort*)pSrc)
1120   Ветка eFbxUShort
1120     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxUShort*)pSrc)
1121   Ветка eFbxUInt
1121     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxUInt*)pSrc)
1122   Ветка eFbxLongLong
1122     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxLongLong*)pSrc)
1123   Ветка eFbxULongLong
1123     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxULongLong*)pSrc)
1124   Ветка eFbxHalfFloat
1124     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxHalfFloat*)pSrc)
1125   Ветка eFbxBool
1125     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxBool*)pSrc)
1126   Ветка eFbxInt
1126     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxInt*)pSrc)
1127   Ветка eFbxFloat
1127     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxFloat*)pSrc)
1128   Ветка eFbxDouble
1128     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxDouble*)pSrc)
1129   Ветка eFbxDouble2
1129     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxDouble2*)pSrc)
1130   Ветка eFbxDouble3
1130     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxDouble3*)pSrc)
1131   Ветка eFbxDouble4
1131     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxDouble4*)pSrc)
1132   Ветка eFbxDouble4x4
1132     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxDouble4x4*)pSrc)
1133   Ветка eFbxEnumM
1134   Ветка eFbxEnum
1134     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxEnum*)pSrc)
1135   Ветка eFbxString
1135     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxString*)pSrc)
1136   Ветка eFbxTime
1136     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxTime*)pSrc)
1137   Ветка eFbxBlob
1137     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxBlob*)pSrc)
1138   Ветка eFbxDistance
1138     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxDistance*)pSrc)
1139   Ветка eFbxDateTime
1139     Возвращает FbxTypeCopy(pDst, pDstType, *(FbxDateTime*)pSrc)
1141   Ветка eFbxReference
1142     Вызывает FBX_ASSERT_NOW("Trying to set value on a void Reference type" )
1143     Выходит из ближайшего цикла или switch — break;
1145   Ветка default
1146     Вызывает FBX_ASSERT_NOW("Trying to assign an unknown type" )
1147     Выходит из ближайшего цикла или switch — break;
1149 Возвращает false
```

<a id="sym-1812646"></a>

## FbxTypeAllocate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1157 · prototype

```
FBXSDK_DLL void * FbxTypeAllocate(const EFbxType pType)
```

Комментарий исходника

```
Creates a fbx primitive type and initializes its memory.
\param pType The type of object to create.
\return A pointer to the new primitive object. Note that the caller owns the returned object.
        The pointer returned is NULL if pType is eFbxUndefined or an unknown type.
```

<a id="sym-1812647"></a>

## FbxTypeAllocate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1165 · prototype

```
FBXSDK_DLL bool FbxTypeAllocate(const EFbxType pType,void * & pData,size_t pDataSize)
```

Комментарий исходника

```
Creates a fbx primitive type and initializes its memory; in place if possible.
\param pType The type of object to create.
\param pData Pointer to the object being created.
\param pDataSize Data size at pData.
\return true if allocation was successful. if the size of pType is larger than pDataSize pData is allocated otherwise inplace constructor is called.
```

<a id="sym-1812648"></a>

## FbxTypeDeallocate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1174 · prototype

```
FBXSDK_DLL bool FbxTypeDeallocate(const EFbxType pType,void * pData)
```

Комментарий исходника

```
Destroys an fbx primitive type. If the return value is true
the memory pointed to by pData has been deleted and should
no longer be accessed.
\param pType The type of object being deleted
\param pData Pointer to the object being deleted.
\return true if the object was destroyed, false otherwise.
```

<a id="sym-1812649"></a>

## FbxTypeDeallocate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1184 · prototype

```
FBXSDK_DLL bool FbxTypeDeallocate(const EFbxType pType,void * & pData,size_t pDataSize)
```

Комментарий исходника

```
Destroys an fbx primitive type. If the return value is true
the memory pointed to by pData has been deleted and should
no longer be accessed.
\param pType The type of object being deleted
\param pData Pointer to the object being deleted.
\param pDataSize Data size at pData.
\return true if the object was destroyed, false otherwise.
```

<a id="sym-1812650"></a>

## FbxTypeCompare

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertytypes.h, строка 1192 · prototype

```
FBXSDK_DLL bool FbxTypeCompare(const void * pA,const void * pB,const EFbxType pType)
```

Комментарий исходника

```
Compare two values of the same type
\param pA first value
\param pB second value
\param pType The data type of both values
\return \c true if equal, \c false otherwise
```

<a id="sym-1812651"></a>

## FbxQuery::GetUniqueId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 36 · function

```
FbxInt FbxQuery::GetUniqueId() const
```

AST · строки 36–36

```
36 Возвращает FBXSDK_QUERY_UNIQUE_ID
```

<a id="sym-1812652"></a>

## FbxQuery::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 41 · prototype

```
bool FbxQuery::IsValid(const FbxProperty & pProperty) const
```

Комментарий исходника

```
Judge if the given property is valid.
\param pProperty The given property.
\return \c true always, not implemented.
```

<a id="sym-1812653"></a>

## FbxQuery::IsEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 45 · prototype

```
bool FbxQuery::IsEqual(FbxQuery * pOtherQuery) const
```

Комментарий исходника

```
This compares whether two FbxQuery are the same, NOT whether the query matches or not. It's strictly the equivalent of an operator==, but virtual.
\param pOtherQuery The given FbxQuery
```

<a id="sym-1812654"></a>

## FbxQuery::Ref

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 48 · prototype

```
void FbxQuery::Ref()
```

Комментарий исходника

```
! Add one to ref count.
```

<a id="sym-1812655"></a>

## FbxQuery::Unref

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 51 · prototype

```
void FbxQuery::Unref()
```

Комментарий исходника

```
! Minus one to ref count, if ref count is zero, delete this query object.
```

<a id="sym-1812656"></a>

## FbxQuery::FbxQuery

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 58 · prototype

```
FbxQuery::FbxQuery()
```

Вхождение вызова · строки 58–58

```
58 В теле другой функции вызывается FbxQuery(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1812657"></a>

## FbxQuery::~FbxQuery

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 59 · prototype

```
FbxQuery::~FbxQuery()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812658"></a>

## FbxQuery::InternalFilter::InternalFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 65 · prototype

```
FbxQuery::InternalFilter::InternalFilter(FbxQuery * pQuery)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812659"></a>

## FbxQuery::InternalFilter::~InternalFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 66 · prototype

```
FbxQuery::InternalFilter::~InternalFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812660"></a>

## FbxQuery::InternalFilter::Ref

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 69 · prototype

```
FbxConnectionPointFilter * FbxQuery::InternalFilter::Ref()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812661"></a>

## FbxQuery::InternalFilter::Unref

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 70 · prototype

```
void FbxQuery::InternalFilter::Unref()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812662"></a>

## FbxQuery::InternalFilter::GetUniqueId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 71 · function

```
FbxInt FbxQuery::InternalFilter::GetUniqueId() const
```

Возвращает результат mQuery->GetUniqueId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает mQuery->GetUniqueId()
```

<a id="sym-1812663"></a>

## FbxQuery::InternalFilter::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 72 · prototype

```
bool FbxQuery::InternalFilter::IsValid(FbxConnectionPoint * pConnect) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812664"></a>

## FbxQuery::InternalFilter::IsEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 73 · prototype

```
bool FbxQuery::InternalFilter::IsEqual(FbxConnectionPointFilter * pConnectFilter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812665"></a>

## FbxQuery::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 81 · prototype

```
FbxQuery::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812666"></a>

## FbxCriteria::ObjectType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 110 · prototype

```
FbxCriteria FbxCriteria::ObjectType(const FbxClassId & pClassId)
```

Комментарий исходника

```
Creates a new query criteria that only selects objects which have a specific
class ID or derive from a class with a specific class ID.
\param pClassId The base type class ID
```

<a id="sym-1812667"></a>

## FbxCriteria::ObjectTypeStrict

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 114 · prototype

```
FbxCriteria FbxCriteria::ObjectTypeStrict(const FbxClassId & pClassId)
```

Комментарий исходника

```
Creates a new query criteria that only selects objects which have a specific class ID.
\param pClassId The type class ID
```

<a id="sym-1812668"></a>

## FbxCriteria::IsProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 117 · prototype

```
FbxCriteria FbxCriteria::IsProperty()
```

Комментарий исходника

```
! Creates a new query criteria that only selects properties.
```

<a id="sym-1812669"></a>

## FbxCriteria::operator &&

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 121 · prototype

```
FbxCriteria FbxCriteria::operator &&(const FbxCriteria & pCriteria) const
```

Комментарий исходника

```
Gets a logical conjunction (and) criteria from this and the specified criteria.
\param pCriteria The specified criteria
```

<a id="sym-1812670"></a>

## FbxCriteria::operator ||

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 125 · prototype

```
FbxCriteria FbxCriteria::operator ||(const FbxCriteria & pCriteria) const
```

Комментарий исходника

```
Gets a logical disjunction (or) criteria from this and the specified criteria.
\param pCriteria The specified criteria
```

<a id="sym-1812671"></a>

## FbxCriteria::operator !

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 128 · prototype

```
FbxCriteria FbxCriteria::operator !() const
```

Комментарий исходника

```
! Returns a negated version of the criteria.
```

<a id="sym-1812672"></a>

## FbxCriteria::GetQuery

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 132 · prototype

```
FbxQuery * FbxCriteria::GetQuery() const
```

Комментарий исходника

```
Retrieves the query.
\return The query of this criteria
```

<a id="sym-1812673"></a>

## FbxCriteria::FbxCriteria

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 138 · prototype

```
FbxCriteria::FbxCriteria()
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается FbxCriteria(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1812674"></a>

## FbxCriteria::FbxCriteria

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 139 · prototype

```
FbxCriteria::FbxCriteria(const FbxCriteria & pCriteria)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812675"></a>

## FbxCriteria::FbxCriteria

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 140 · prototype

```
FbxCriteria::FbxCriteria(FbxQuery * pQuery)
```

Вхождение вызова · строки 140–140

```
140 В теле другой функции вызывается FbxCriteria(FbxQuery* pQuery). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1812676"></a>

## FbxCriteria::~FbxCriteria

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 141 · prototype

```
FbxCriteria::~FbxCriteria()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812677"></a>

## FbxCriteria::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 143 · prototype

```
FbxCriteria & FbxCriteria::operator =(const FbxCriteria & pCriteria)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812678"></a>

## FbxCriteria::FreeGlobalCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 148 · prototype

```
void FbxCriteria::FreeGlobalCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812679"></a>

## FbxCriteria::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 150 · prototype

```
FbxCriteria::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812680"></a>

## FbxCriteriaCompare::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 158 · function

```
int FbxCriteriaCompare::operator ()(const FbxCriteria & pKeyA,const FbxCriteria & pKeyB) const
```

AST · строки 158–163

```
160 Объявляет — const FbxQuery* lKeyA = pKeyA.GetQuery();
161 Объявляет — const FbxQuery* lKeyB = pKeyB.GetQuery();
162 Возвращает lKeyA < lKeyB ? -1 : (lKeyA > lKeyB ? 1 : 0)
```

<a id="sym-1812681"></a>

## FbxQueryOperator::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 173 · prototype

```
FbxQueryOperator::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812682"></a>

## FbxQueryOperator::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 177 · prototype

```
FbxQueryOperator * FbxQueryOperator::Create(FbxQuery * pA,EType pOperator,FbxQuery * pB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812683"></a>

## FbxQueryOperator::GetUniqueId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 178 · function

```
FbxInt FbxQueryOperator::GetUniqueId() const
```

AST · строки 178–178

```
178 Возвращает FBXSDK_QUERY_UNIQUE_ID+1
```

<a id="sym-1812684"></a>

## FbxQueryOperator::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 179 · prototype

```
bool FbxQueryOperator::IsValid(const FbxProperty & pProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812685"></a>

## FbxQueryOperator::IsEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 180 · prototype

```
bool FbxQueryOperator::IsEqual(FbxQuery * pOtherQuery) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812686"></a>

## FbxQueryOperator::FbxQueryOperator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 183 · prototype

```
FbxQueryOperator::FbxQueryOperator(FbxQuery * pA,EType pOperator,FbxQuery * pB)
```

Вхождение вызова · строки 183–183

```
183 В теле другой функции вызывается FbxQueryOperator(FbxQuery* pA, EType pOperator, FbxQuery* pB). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1812687"></a>

## FbxQueryOperator::~FbxQueryOperator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 184 · prototype

```
FbxQueryOperator::~FbxQueryOperator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812688"></a>

## FbxQueryOperatorUnary::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 194 · prototype

```
FbxQueryOperatorUnary::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812689"></a>

## FbxQueryOperatorUnary::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 196 · prototype

```
FbxQueryOperatorUnary * FbxQueryOperatorUnary::Create(FbxQuery * pA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812690"></a>

## FbxQueryOperatorUnary::GetUniqueId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 197 · function

```
FbxInt FbxQueryOperatorUnary::GetUniqueId() const
```

AST · строки 197–197

```
197 Возвращает FBXSDK_QUERY_UNIQUE_ID+2
```

<a id="sym-1812691"></a>

## FbxQueryOperatorUnary::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 198 · prototype

```
bool FbxQueryOperatorUnary::IsValid(const FbxProperty & pProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812692"></a>

## FbxQueryOperatorUnary::IsEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 199 · prototype

```
bool FbxQueryOperatorUnary::IsEqual(FbxQuery * pOtherQuery) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812693"></a>

## FbxQueryOperatorUnary::FbxQueryOperatorUnary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 202 · prototype

```
FbxQueryOperatorUnary::FbxQueryOperatorUnary(FbxQuery * pA)
```

Вхождение вызова · строки 202–202

```
202 В теле другой функции вызывается FbxQueryOperatorUnary(FbxQuery* pA). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1812694"></a>

## FbxQueryOperatorUnary::~FbxQueryOperatorUnary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 203 · prototype

```
FbxQueryOperatorUnary::~FbxQueryOperatorUnary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812695"></a>

## FbxQueryClassId::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 212 · prototype

```
FbxQueryClassId::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812696"></a>

## FbxQueryClassId::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 214 · prototype

```
FbxQueryClassId * FbxQueryClassId::Create(const FbxClassId & pClassId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812697"></a>

## FbxQueryClassId::GetUniqueId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 215 · function

```
FbxInt FbxQueryClassId::GetUniqueId() const
```

AST · строки 215–215

```
215 Возвращает FBXSDK_QUERY_UNIQUE_ID+3
```

<a id="sym-1812698"></a>

## FbxQueryClassId::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 216 · prototype

```
bool FbxQueryClassId::IsValid(const FbxProperty & pProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812699"></a>

## FbxQueryClassId::IsEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 217 · prototype

```
bool FbxQueryClassId::IsEqual(FbxQuery * pOtherQuery) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812700"></a>

## FbxQueryClassId::FbxQueryClassId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 220 · prototype

```
FbxQueryClassId::FbxQueryClassId(const FbxClassId & pClassId)
```

Вхождение вызова · строки 220–220

```
220 В теле другой функции вызывается FbxQueryClassId(const FbxClassId& pClassId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1812701"></a>

## FbxQueryIsA::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 229 · prototype

```
FbxQueryIsA::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812702"></a>

## FbxQueryIsA::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 231 · prototype

```
FbxQueryIsA * FbxQueryIsA::Create(const FbxClassId & pClassId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812703"></a>

## FbxQueryIsA::GetUniqueId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 232 · function

```
FbxInt FbxQueryIsA::GetUniqueId() const
```

AST · строки 232–232

```
232 Возвращает FBXSDK_QUERY_UNIQUE_ID+4
```

<a id="sym-1812704"></a>

## FbxQueryIsA::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 233 · prototype

```
bool FbxQueryIsA::IsValid(const FbxProperty & pProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812705"></a>

## FbxQueryIsA::IsEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 234 · prototype

```
bool FbxQueryIsA::IsEqual(FbxQuery * pOtherQuery) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812706"></a>

## FbxQueryIsA::FbxQueryIsA

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 237 · prototype

```
FbxQueryIsA::FbxQueryIsA(const FbxClassId & pClassId)
```

Вхождение вызова · строки 237–237

```
237 В теле другой функции вызывается FbxQueryIsA(const FbxClassId& pClassId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1812707"></a>

## FbxQueryIsProperty::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 246 · prototype

```
FbxQueryIsProperty::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1812708"></a>

## FbxQueryIsProperty::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 248 · prototype

```
FbxQueryIsProperty * FbxQueryIsProperty::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812709"></a>

## FbxQueryIsProperty::GetUniqueId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 249 · function

```
FbxInt FbxQueryIsProperty::GetUniqueId() const
```

AST · строки 249–249

```
249 Возвращает FBXSDK_QUERY_UNIQUE_ID+5
```

<a id="sym-1812710"></a>

## FbxQueryIsProperty::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 250 · prototype

```
bool FbxQueryIsProperty::IsValid(const FbxProperty & pProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812711"></a>

## FbxQueryIsProperty::IsEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 251 · prototype

```
bool FbxQueryIsProperty::IsEqual(FbxQuery * pOtherQuery) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812712"></a>

## FbxQueryIsProperty::FbxQueryIsProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxquery.h, строка 254 · prototype

```
FbxQueryIsProperty::FbxQueryIsProperty()
```

Вхождение вызова · строки 254–254

```
254 В теле другой функции вызывается FbxQueryIsProperty(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1812713"></a>

## FbxQueryEvent::FbxQueryEvent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxqueryevent.h, строка 37 · function

```
FbxQueryEvent::FbxQueryEvent(QueryT * pData)
```

AST · строки 37–37

```
37 Инициализирует — :mData(pData)
37 Пустое тело функции.
```

<a id="sym-1812714"></a>

## FbxQueryEvent::GetData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxqueryevent.h, строка 43 · function

```
QueryT & FbxQueryEvent::GetData() const
```

Границы Ctags · строки 43–43

```
43 Возвращает *mData
```

<a id="sym-1812715"></a>

## FbxQueryEvent::GetEventName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxqueryevent.h, строка 50 · function

```
const char * FbxQueryEvent::GetEventName() const
```

AST · строки 50–50

```
50 Вызывает FBX_ASSERT(false)
50 Возвращает ""
```

<a id="sym-1812716"></a>

## FbxQueryEvent::FbxEventName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxqueryevent.h, строка 51 · function

```
const char * FbxQueryEvent::FbxEventName()
```

AST · строки 51–51

```
51 Вызывает FBX_ASSERT(false)
51 Возвращает ""
```

<a id="sym-1812717"></a>

## FbxScopedLoadingDirectory::FbxScopedLoadingDirectory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxscopedloadingdirectory.h, строка 34 · prototype

```
FbxScopedLoadingDirectory::FbxScopedLoadingDirectory(const char * pDirectoryPath,const char * pPluginExtension)
```

Комментарий исходника

```
Constructor, which also load plug-ins in the folder specified.
\param pDirectoryPath The directory path.
\param pPluginExtension The plug-in extension.
```

<a id="sym-1812718"></a>

## FbxScopedLoadingDirectory::~FbxScopedLoadingDirectory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxscopedloadingdirectory.h, строка 37 · prototype

```
FbxScopedLoadingDirectory::~FbxScopedLoadingDirectory()
```

Комментарий исходника

```
Destructor. Unload plug-ins.
```

<a id="sym-1812719"></a>

## FbxScopedLoadingDirectory::SpecificLoad

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxscopedloadingdirectory.h, строка 44 · prototype

```
bool FbxScopedLoadingDirectory::SpecificLoad(FbxPluginData & pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812720"></a>

## FbxScopedLoadingDirectory::SpecificUnload

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxscopedloadingdirectory.h, строка 45 · prototype

```
void FbxScopedLoadingDirectory::SpecificUnload(FbxPluginData & pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812721"></a>

## FbxScopedLoadingFileName::FbxScopedLoadingFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxscopedloadingfilename.h, строка 39 · prototype

```
FbxScopedLoadingFileName::FbxScopedLoadingFileName(const char * pPath)
```

Комментарий исходника

```
Constructor.
Load plug-in.
\param pPath The file path.
```

<a id="sym-1812722"></a>

## FbxScopedLoadingFileName::~FbxScopedLoadingFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxscopedloadingfilename.h, строка 44 · prototype

```
FbxScopedLoadingFileName::~FbxScopedLoadingFileName()
```

Комментарий исходника

```
Destructor.
Unload plug-in.
```

<a id="sym-1812723"></a>

## FbxScopedLoadingFileName::SpecificLoad

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxscopedloadingfilename.h, строка 52 · prototype

```
bool FbxScopedLoadingFileName::SpecificLoad(FbxPluginData & pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812724"></a>

## FbxScopedLoadingFileName::SpecificUnload

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxscopedloadingfilename.h, строка 53 · prototype

```
void FbxScopedLoadingFileName::SpecificUnload(FbxPluginData & pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812725"></a>

## FbxStream::GetState

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 38 · prototype

```
EState FbxStream::GetState()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812726"></a>

## FbxStream::Open

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 43 · prototype

```
bool FbxStream::Open(void * pStreamData)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812727"></a>

## FbxStream::Close

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 48 · prototype

```
bool FbxStream::Close()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812728"></a>

## FbxStream::Flush

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 52 · prototype

```
bool FbxStream::Flush()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812729"></a>

## FbxStream::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 58 · prototype

```
int FbxStream::Write(const void *,int)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812730"></a>

## FbxStream::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 64 · prototype

```
int FbxStream::Read(void *,int) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812731"></a>

## FbxStream::ReadString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 75 · prototype

```
char * FbxStream::ReadString(char * pBuffer,int pMaxSize,bool pStopAtFirstWhiteSpace=false)
```

Комментарий исходника

```
Read a string from the stream.
The default implementation is written in terms of Read() but does not cope with DOS line endings.
Subclasses may need to override this if DOS line endings are to be supported.
\param pBuffer Pointer to the memory block where the read bytes are stored.
\param pMaxSize Maximum number of bytes to be read from the stream.
\param pStopAtFirstWhiteSpace Stop reading when any whitespace is encountered. Otherwise read to end of line (like fgets()).
\return pBuffer, if successful, else NULL.
\remark The default implementation terminates the \e pBuffer with a null character and assumes there is enough room for it.
For example, a call with \e pMaxSize = 1 will fill \e pBuffer with the null character only.
```

<a id="sym-1812732"></a>

## FbxStream::GetReaderID

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 81 · prototype

```
int FbxStream::GetReaderID() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812733"></a>

## FbxStream::GetWriterID

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 87 · prototype

```
int FbxStream::GetWriterID() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812734"></a>

## FbxStream::Seek

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 92 · prototype

```
void FbxStream::Seek(const FbxInt64 & pOffset,const FbxFile::ESeekPos & pSeekPos)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812735"></a>

## FbxStream::GetPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 96 · prototype

```
long FbxStream::GetPosition() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812736"></a>

## FbxStream::SetPosition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 100 · prototype

```
void FbxStream::SetPosition(long pPosition)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812737"></a>

## FbxStream::GetError

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 105 · prototype

```
int FbxStream::GetError() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812738"></a>

## FbxStream::ClearError

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 108 · prototype

```
void FbxStream::ClearError()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1812739"></a>

## FbxStream::FbxStream

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 114 · function

```
FbxStream::FbxStream()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1812740"></a>

## FbxStream::~FbxStream

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 115 · function

```
FbxStream::~FbxStream()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1812741"></a>

## FbxStream::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 117 · function

```
int FbxStream::Write(const char * pData,int pSize)
```

AST · строки 117–117

```
117 Возвращает Write((void*)pData, pSize)
```

<a id="sym-1812742"></a>

## FbxStream::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 118 · function

```
int FbxStream::Write(const int * pData,int pSize)
```

AST · строки 118–118

```
118 Возвращает Write((void*)pData, pSize)
```

<a id="sym-1812743"></a>

## FbxStream::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 119 · function

```
int FbxStream::Read(char * pData,int pSize) const
```

AST · строки 119–119

```
119 Возвращает Read((void*)pData, pSize)
```

<a id="sym-1812744"></a>

## FbxStream::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxstream.h, строка 120 · function

```
int FbxStream::Read(int * pData,int pSize) const
```

AST · строки 120–120

```
120 Возвращает Read((void*)pData, pSize)
```

<a id="sym-1812745"></a>

## FbxSymbol::FbxSymbol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 38 · prototype

```
FbxSymbol::FbxSymbol(const char * pName,const char * pRealm)
```

Комментарий исходника

```
Constructor.
Construct a symbol and add it to global symbol table.
\param pName Symbol name.
\param pRealm The real value for this symbol.
```

<a id="sym-1812746"></a>

## FbxSymbol::~FbxSymbol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 41 · prototype

```
FbxSymbol::~FbxSymbol()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1812747"></a>

## FbxSymbol::GetID

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 52 · prototype

```
unsigned int FbxSymbol::GetID() const
```

Комментарий исходника

```
Get ID in global symbol table.
\return Symbol ID in global symbol table.
```

<a id="sym-1812748"></a>

## FbxSymbol::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 62 · prototype

```
bool FbxSymbol::operator ==(FbxSymbol const & pSymbol) const
```

Комментарий исходника

```
Equality operator.
\param pSymbol The symbol to be compared.
```

<a id="sym-1812749"></a>

## FbxSymbol::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 67 · prototype

```
bool FbxSymbol::operator !=(FbxSymbol const & pSymbol) const
```

Комментарий исходника

```
Inequality operator.
\param pSymbol The symbol to be compared.
```

<a id="sym-1812750"></a>

## FbxStringSymbol::FbxStringSymbol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 90 · prototype

```
FbxStringSymbol::FbxStringSymbol()
```

Комментарий исходника

```
! Default constructor.
```

<a id="sym-1812751"></a>

## FbxStringSymbol::FbxStringSymbol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 96 · prototype

```
FbxStringSymbol::FbxStringSymbol(const char * pName)
```

Комментарий исходника

```
Constructor.
Construct a symbol and add it to global symbol table.
\param pName Symbol name.
```

<a id="sym-1812752"></a>

## FbxStringSymbol::FbxStringSymbol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 99 · prototype

```
FbxStringSymbol::FbxStringSymbol(const FbxStringSymbol & pOther)
```

Комментарий исходника

```
! Copy constructor.
```

<a id="sym-1812753"></a>

## FbxStringSymbol::~FbxStringSymbol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 102 · prototype

```
FbxStringSymbol::~FbxStringSymbol()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1812754"></a>

## FbxStringSymbol::operator const char*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 106 · function

```
FbxStringSymbol::operator const char*() const
```

Границы Ctags · строки 106–106

```
106 Возвращает mItem ? ((const char*) mItem->GetKey()) : NULL
```

<a id="sym-1812755"></a>

## FbxStringSymbol::IsEmpty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 112 · function

```
bool FbxStringSymbol::IsEmpty() const
```

AST · строки 112–115

```
114 Возвращает !mItem || mItem->GetKey().IsEmpty()
```

<a id="sym-1812756"></a>

## FbxStringSymbol::AllocateGlobalStringSymbolMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 118 · prototype

```
void FbxStringSymbol::AllocateGlobalStringSymbolMap()
```

Комментарий исходника

```
! Static function to allocate global string symbol map.
```

<a id="sym-1812757"></a>

## FbxStringSymbol::FreeGlobalStringSymbolMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 121 · prototype

```
void FbxStringSymbol::FreeGlobalStringSymbolMap()
```

Комментарий исходника

```
! Static function to deallocate global string symbol map.
```

<a id="sym-1812758"></a>

## FbxStringSymbol::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsymbol.h, строка 127 · prototype

```
FbxStringSymbol & FbxStringSymbol::operator =(const char * pName)
```

Комментарий исходника

```
Assignment operator.
\param pName  The symbol value. 
\return       The self after assignment.
```

<a id="sym-1812759"></a>

## FbxSystemUnit::FbxSystemUnit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 68 · prototype

```
FbxSystemUnit::FbxSystemUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1812760"></a>

## FbxSystemUnit::FbxSystemUnit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 75 · prototype

```
FbxSystemUnit::FbxSystemUnit(double pScaleFactor,double pMultiplier=1.0)
```

Комментарий исходника

```
Constructor.
\param pScaleFactor The equivalent number of centimeters in the new system unit. 
                    For example, an inch unit uses a scale factor of 2.54.
\param pMultiplier  A multiplier factor of pScaleFactor.
```

<a id="sym-1812761"></a>

## FbxSystemUnit::~FbxSystemUnit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 79 · prototype

```
FbxSystemUnit::~FbxSystemUnit()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1812762"></a>

## FbxSystemUnit::ConvertScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 120 · prototype

```
void FbxSystemUnit::ConvertScene(FbxScene * pScene,const ConversionOptions & pOptions=DefaultConversionOptions) const
```

Комментарий исходника

```
Converts a scene from its system units to this system unit.
\param pScene The scene to convert.
\param pOptions Conversion options, see:FbxSystemUnit::ConversionOptions.
```

<a id="sym-1812763"></a>

## FbxSystemUnit::ConvertChildren

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 130 · prototype

```
void FbxSystemUnit::ConvertChildren(FbxNode * pRoot,const FbxSystemUnit & pSrcUnit,const ConversionOptions & pOptions=DefaultConversionOptions) const
```

Комментарий исходника

```
Converts the child (or children) of the given node from the system unit to this system unit.
Unlike the ConvertScene() method, this method does not set the axis system 
of the scene to which the pRoot node belongs. It also does not adjust FbxPose
as they are not stored under the scene, and not under a particular node.
\param pRoot The given node.
\param pSrcUnit The source system unit.
\param pOptions Conversion options, see:FbxSystemUnit::ConversionOptions.
```

<a id="sym-1812764"></a>

## FbxSystemUnit::ConvertScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 139 · prototype

```
void FbxSystemUnit::ConvertScene(FbxScene * pScene,FbxNode * pFbxRoot,const ConversionOptions & pOptions=DefaultConversionOptions) const
```

Комментарий исходника

```
Converts a scene from its system unit to this system unit, using the specified 
Fbx_Root node. This method is provided for backwards compatibility only
and instead you should use ConvertScene( FbxScene* , const ConversionOptions&  ) whenever possible.
\param pScene The scene to convert.
\param pFbxRoot The Fbx_Root node to use for conversion.
\param pOptions Conversion options, see:FbxSystemUnit::ConversionOptions
```

<a id="sym-1812765"></a>

## FbxSystemUnit::GetScaleFactor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 146 · prototype

```
double FbxSystemUnit::GetScaleFactor() const
```

Комментарий исходника

```
Returns the system unit's scale factor, relative to centimeters.
This factor scales system unit values to centimeters. If you want to scale values to centimeters, use this value.
Ignore the "multiplier" (returned by GetMultiplier()) value. 
\return The the system unit's scale factor, relative to centimeters.
```

<a id="sym-1812766"></a>

## FbxSystemUnit::GetScaleFactorAsString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 152 · prototype

```
FbxString FbxSystemUnit::GetScaleFactorAsString(bool pAbbreviated=true) const
```

Комментарий исходника

```
Returns a unit label for the current scale factor.
\param pAbbreviated If \c true, returns abbreviated string. 
\return The unit label for the current scale factor.
```

<a id="sym-1812767"></a>

## FbxSystemUnit::GetScaleFactorAsString_Plurial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 158 · prototype

```
FbxString FbxSystemUnit::GetScaleFactorAsString_Plurial() const
```

Комментарий исходника

```
Returns a unit label for the current scale factor. 
The first letter of the label is in upper case and the label should be pluralized. 
\return The unit label for the current scale factor.
```

<a id="sym-1812768"></a>

## FbxSystemUnit::GetMultiplier

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 162 · prototype

```
double FbxSystemUnit::GetMultiplier() const
```

Комментарий исходника

```
Returns the multiplier factor of the system unit.
```

<a id="sym-1812769"></a>

## FbxSystemUnit::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 168 · prototype

```
bool FbxSystemUnit::operator ==(const FbxSystemUnit & pOther) const
```

Комментарий исходника

```
Equivalence operator.
\param pOther Another system unit compared with this system unit.
\return \c True if equal, \c false otherwise.
```

<a id="sym-1812770"></a>

## FbxSystemUnit::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 174 · prototype

```
bool FbxSystemUnit::operator !=(const FbxSystemUnit & pOther) const
```

Комментарий исходника

```
Non-equivalence operator.
\param pOther Another system unit compared with this system unit.
\return \c True if unequal, \c false otherwise.
```

<a id="sym-1812771"></a>

## FbxSystemUnit::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 179 · prototype

```
FbxSystemUnit & FbxSystemUnit::operator =(const FbxSystemUnit & pSystemUnit)
```

Комментарий исходника

```
Assignment operation.
\param pSystemUnit Unit system assigned to this one.
```

<a id="sym-1812772"></a>

## FbxSystemUnit::GetConversionFactorTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 184 · prototype

```
double FbxSystemUnit::GetConversionFactorTo(const FbxSystemUnit & pTarget) const
```

Комментарий исходника

```
Returns the conversion factor from this system unit to the target system unit, excluding the multiplier factor.
\param pTarget The target system unit.
```

<a id="sym-1812773"></a>

## FbxSystemUnit::GetConversionFactorFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 189 · prototype

```
double FbxSystemUnit::GetConversionFactorFrom(const FbxSystemUnit & pSource) const
```

Комментарий исходника

```
Returns the conversion factor from the source system unit to this system unit, excluding the multiplier factor.
\param pSource The source system unit.
```

<a id="sym-1812774"></a>

## FbxSystemUnit::ApplyMultiplier

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 196 · prototype

```
void FbxSystemUnit::ApplyMultiplier(FbxNode * pRoot,bool pSubChildrenOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812775"></a>

## FbxSystemUnit::ConvertSTProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 197 · prototype

```
void FbxSystemUnit::ConvertSTProperties(FbxArray<FbxNode * > & pNodes,double pConversionFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812776"></a>

## FbxSystemUnit::ConvertSProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 198 · prototype

```
void FbxSystemUnit::ConvertSProperty(FbxArray<FbxNode * > & pNodes,double pConversionFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812777"></a>

## FbxSystemUnit::ConvertAnimCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 199 · prototype

```
void FbxSystemUnit::ConvertAnimCurveNode(FbxArray<FbxAnimCurveNode * > & pFCurves,double pConversionFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812778"></a>

## FbxSystemUnit::GetConversionFactor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 200 · prototype

```
double FbxSystemUnit::GetConversionFactor(double pTargetScaleFactor,double pSourceScaleFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812779"></a>

## FbxSystemUnit::AdjustPivots

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 201 · prototype

```
void FbxSystemUnit::AdjustPivots(FbxNode * pNode,double pConversionFactor,FbxAMatrix & pOriginalGlobalM) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812780"></a>

## FbxSystemUnit::AdjustLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 202 · prototype

```
void FbxSystemUnit::AdjustLimits(FbxNode * pNode,double pConversionFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812781"></a>

## FbxSystemUnit::AdjustPoses

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 203 · prototype

```
void FbxSystemUnit::AdjustPoses(FbxScene * pScene,double pConversionFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812782"></a>

## FbxSystemUnit::AdjustCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 204 · prototype

```
void FbxSystemUnit::AdjustCluster(FbxNode * pNode,double pConversionFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812783"></a>

## FbxSystemUnit::AdjustLightIntensity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 205 · prototype

```
void FbxSystemUnit::AdjustLightIntensity(FbxNode * pNode,const double pConversionFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812784"></a>

## FbxSystemUnit::AdjustPhotometricLightProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 206 · prototype

```
void FbxSystemUnit::AdjustPhotometricLightProperties(FbxNode * pNode,const double pConversionFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812785"></a>

## FbxSystemUnit::AdjustCameraClipPlanes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 207 · prototype

```
void FbxSystemUnit::AdjustCameraClipPlanes(FbxNode * pNode,const double pConversionFactor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812786"></a>

## FbxSystemUnit::ConvertChildren

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxsystemunit.h, строка 208 · prototype

```
void FbxSystemUnit::ConvertChildren(FbxNode * pRoot,const FbxSystemUnit & pSrcUnit,bool pSubChildrenOnly,const ConversionOptions & pOptions) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812787"></a>

## FbxXRefManager::FbxXRefManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 34 · prototype

```
FbxXRefManager::FbxXRefManager()
```

Комментарий исходника

```
! Default constructor.
```

<a id="sym-1812788"></a>

## FbxXRefManager::~FbxXRefManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 37 · prototype

```
FbxXRefManager::~FbxXRefManager()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1812789"></a>

## FbxXRefManager::GetUrlCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 74 · prototype

```
int FbxXRefManager::GetUrlCount(FbxProperty const & pProperty)
```

Комментарий исходника

```
Returns the number of URLs that are stored in a property.
\param pProperty                The property. 
\return                         The URL count.
```

<a id="sym-1812790"></a>

## FbxXRefManager::GetUrlCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 81 · prototype

```
int FbxXRefManager::GetUrlCount(FbxString const & pUrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812791"></a>

## FbxXRefManager::IsRelativeUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 88 · prototype

```
bool FbxXRefManager::IsRelativeUrl(FbxProperty const & pProperty,int pIndex)
```

Комментарий исходника

```
Checks whether the URL at the given index stored in the property is relative or not.
\param pProperty                The property.
\param pIndex                   The URL index.
\return                         \c True if the URL is relative, \c false if the URL is not relative.
```

<a id="sym-1812792"></a>

## FbxXRefManager::GetUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 95 · prototype

```
FbxString FbxXRefManager::GetUrl(FbxProperty const & pProperty,int pIndex)
```

Комментарий исходника

```
Returns the URL stored in the property at the given index.
\param pProperty                The property.
\param pIndex                   The URL index.
\return The URL
```

<a id="sym-1812793"></a>

## FbxXRefManager::GetResolvedUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 103 · prototype

```
bool FbxXRefManager::GetResolvedUrl(FbxProperty const & pProperty,int pIndex,FbxString & pResolvedPath) const
```

Комментарий исходника

```
Tries to resolve the URL stored in the property at the given index.
\param pProperty                The property.
\param pIndex                   The URL index.
\param pResolvedPath            Filled with the resolved path.
\return                         \c True if the URL is resolved, return \c false if the URL is not resolved.
```

<a id="sym-1812794"></a>

## FbxXRefManager::GetResolvedUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 111 · prototype

```
bool FbxXRefManager::GetResolvedUrl(const char * pUrl,FbxDocument * pDoc,FbxString & pResolvedPath) const
```

Комментарий исходника

```
Tries to resolve the specified URL.
\param pUrl                     The specified URL.
\param pDoc                     The document whose ".fbm" folder is used to resolve the URL.
\param pResolvedPath            Filled with the resolved path.
\return                         \c True if the URL is resolved, return \c false if the URL is not resolved.
```

<a id="sym-1812795"></a>

## FbxXRefManager::GetFirstMatchingUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 131 · prototype

```
bool FbxXRefManager::GetFirstMatchingUrl(const char * pPrefix,const char * pOptExt,const FbxDocument * pDoc,FbxString & pResolvedPath) const
```

Комментарий исходника

```
Looks for the first file that matches a specified "pattern",
which is built as:

if pOptExt is given:         prefix*.ext
If pOptExt is NULL:          prefix*
if pOptExt is "" or ".":     prefix*.

Returns the URL of the first matching files. This function cannot be
used to resolve folders, only files.

If a document is given, we start by looking at the document's ".fbm" folder.
\param pPrefix                  The prefix of the pattern.
\param pOptExt                  The extension of the pattern.
\param pDoc                     The given document.
\param pResolvedPath            Filled with the first matching URL.
\return                         \c True if one matching file is found, returns \c false if no matching file is found.
```

<a id="sym-1812796"></a>

## FbxXRefManager::AddXRefProject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 145 · prototype

```
bool FbxXRefManager::AddXRefProject(const char * pName,const char * pUrl)
```

Комментарий исходника

```
Adds an XRef Project.
Note:Only one URL is associated with a project. Calling 
this on an existing project replaces the project's existing URL.
\param pName                    The name of the project
\param pUrl                     The URL to be associated with the project.
\return                         \c True if the project is added successfully, \c false if no project is added.
```

<a id="sym-1812797"></a>

## FbxXRefManager::AddXRefProject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 155 · prototype

```
bool FbxXRefManager::AddXRefProject(const char * pName,const char * pExtension,const char * pUrl)
```

Комментарий исходника

```
Adds an XRef Project.
Note:Only one URL is associated with a project. Calling 
this on an existing project replaces the project's existing URL.
\param pName                    The name of the project
\param pExtension               The extension of the project.
\param pUrl                     The URL to be associated with the project.
\return                         \c True if the project is added successfully, returns \c false if no project is added.
```

<a id="sym-1812798"></a>

## FbxXRefManager::AddXRefProject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 163 · prototype

```
bool FbxXRefManager::AddXRefProject(FbxDocument * pDoc)
```

Комментарий исходника

```
Adds an XRef project based on the document's EmbeddedUrl 
property if set, if EmbeddedUrl is not set, based on its current URL property. 
\param pDoc                     The document used to name the project and to specify the URL.
\return                         \c True if the project is added successfully, returns \c false if no project is added.
\remarks                        The project name is set as the document name and the URL is set as EmbeddedUrl or URL of the document.
```

<a id="sym-1812799"></a>

## FbxXRefManager::RemoveXRefProject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 169 · prototype

```
bool FbxXRefManager::RemoveXRefProject(const char * pName)
```

Комментарий исходника

```
Removes an XRef Projects.
\param pName                    The name of the project to be removed.
\return                         \c True if the project is removed successfully, returns \c false if the project with the name does not exist.
```

<a id="sym-1812800"></a>

## FbxXRefManager::RemoveAllXRefProjects

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 174 · prototype

```
bool FbxXRefManager::RemoveAllXRefProjects()
```

Комментарий исходника

```
Removes all XRef Projects. 
\return                         \c True always.
```

<a id="sym-1812801"></a>

## FbxXRefManager::GetXRefProjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 179 · prototype

```
int FbxXRefManager::GetXRefProjectCount() const
```

Комментарий исходника

```
Returns the number of XRef Projects.
\return                         The number of XRef Projects.
```

<a id="sym-1812802"></a>

## FbxXRefManager::GetXRefProjectName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 185 · prototype

```
const char * FbxXRefManager::GetXRefProjectName(int pIndex) const
```

Комментарий исходника

```
Returns the name of the XRef project at the specified index.
\param pIndex                   The XRef project index.
\return                         The XRef project name.
```

<a id="sym-1812803"></a>

## FbxXRefManager::GetXRefProjectUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 191 · prototype

```
const char * FbxXRefManager::GetXRefProjectUrl(const char * pName)
```

Комментарий исходника

```
Returns the base URL for the given project.
\param pName                    The name of the given project
\return                         The base URL of the project or returns NULL if the project with the name is not found.
```

<a id="sym-1812804"></a>

## FbxXRefManager::GetXRefProjectUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 197 · prototype

```
const char * FbxXRefManager::GetXRefProjectUrl(const char * pName) const
```

Комментарий исходника

```
Returns the base URL for the given project.
\param pName                    The name of the given project
\return                         The base URL of the project or returns NULL if the project with the name is not found.
```

<a id="sym-1812805"></a>

## FbxXRefManager::GetXRefProjectUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 203 · prototype

```
const char * FbxXRefManager::GetXRefProjectUrl(int pIndex) const
```

Комментарий исходника

```
Returns the base URL for the given project.
\param pIndex                   The index of the project.
\return                         The base URL of the project or NULL if the index is out of bounds.
```

<a id="sym-1812806"></a>

## FbxXRefManager::HasXRefProject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 209 · function

```
bool FbxXRefManager::HasXRefProject(const char * pName)
```

AST · строки 209–209

```
209 Возвращает GetXRefProjectUrl(pName) != NULL
```

<a id="sym-1812807"></a>

## FbxXRefManager::GetResolvedUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 216 · prototype

```
bool FbxXRefManager::GetResolvedUrl(const char * pUrl,FbxString & pResolvePath) const
```

Комментарий исходника

```
Tries to resolve an relative URL
\param pUrl                     The relative URL to be resolved.
\param pResolvePath             Filled with the resolved path.
\return                         \c True if the URL is resolved, returns \c false if the URL is not resolved.
```

<a id="sym-1812808"></a>

## FbxXRefManager::UrlExist

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxxref.h, строка 222 · prototype

```
bool FbxXRefManager::UrlExist(const char * pUrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812809"></a>

## FbxAMatrix::FbxAMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 39 · prototype

```
FbxAMatrix::FbxAMatrix()
```

Комментарий исходника

```
@{
! Constructor.
```

<a id="sym-1812810"></a>

## FbxAMatrix::FbxAMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 44 · prototype

```
FbxAMatrix::FbxAMatrix(const FbxAMatrix & pOther)
```

Комментарий исходника

```
Copy constructor.
\param pOther FbxAMatrix copied to this one.
```

<a id="sym-1812811"></a>

## FbxAMatrix::FbxAMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 51 · prototype

```
FbxAMatrix::FbxAMatrix(const FbxVector4 & pT,const FbxVector4 & pR,const FbxVector4 & pS)
```

Комментарий исходника

```
Constructor.
\param pT     Translation vector.
\param pR     Euler rotation vector.
\param pS     Scale vector.
```

<a id="sym-1812812"></a>

## FbxAMatrix::~FbxAMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 54 · prototype

```
FbxAMatrix::~FbxAMatrix()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1812813"></a>

## FbxAMatrix::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 66 · prototype

```
double FbxAMatrix::Get(int pY,int pX) const
```

Комментарий исходника

```
Retrieve matrix element.
\param pY     Row index.
\param pX     Column index.
\return       Cell [ pX, pY ] value.
```

<a id="sym-1812814"></a>

## FbxAMatrix::GetT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 71 · prototype

```
FbxVector4 FbxAMatrix::GetT() const
```

Комментарий исходника

```
Extract translation vector.
\return     Translation vector.
```

<a id="sym-1812815"></a>

## FbxAMatrix::GetR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 77 · prototype

```
FbxVector4 FbxAMatrix::GetR() const
```

Комментарий исходника

```
Extract rotation vector.
\return     Rotation vector.
\remarks    The returned rotation vector is in Euler angle and the rotation order is XYZ.
```

<a id="sym-1812816"></a>

## FbxAMatrix::GetQ

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 82 · prototype

```
FbxQuaternion FbxAMatrix::GetQ() const
```

Комментарий исходника

```
Extract quaternion vector.
\return     Quaternion vector.
```

<a id="sym-1812817"></a>

## FbxAMatrix::GetS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 87 · prototype

```
FbxVector4 FbxAMatrix::GetS() const
```

Комментарий исходника

```
Extract scale vector.
\return     Scale vector.
```

<a id="sym-1812818"></a>

## FbxAMatrix::GetRow

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 93 · prototype

```
FbxVector4 FbxAMatrix::GetRow(int pY) const
```

Комментарий исходника

```
Extract a row vector.
\param pY     Row index.
\return       The row vector.
```

<a id="sym-1812819"></a>

## FbxAMatrix::GetColumn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 99 · prototype

```
FbxVector4 FbxAMatrix::GetColumn(int pX) const
```

Комментарий исходника

```
Extract a column vector.
\param pX     Column index.
\return       The column vector.
```

<a id="sym-1812820"></a>

## FbxAMatrix::SetIdentity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 102 · prototype

```
void FbxAMatrix::SetIdentity()
```

Комментарий исходника

```
! Set matrix to identity.
```

<a id="sym-1812821"></a>

## FbxAMatrix::SetT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 107 · prototype

```
void FbxAMatrix::SetT(const FbxVector4 & pT)
```

Комментарий исходника

```
Set matrix's translation.
\param pT     Translation vector.
```

<a id="sym-1812822"></a>

## FbxAMatrix::SetR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 113 · prototype

```
void FbxAMatrix::SetR(const FbxVector4 & pR)
```

Комментарий исходника

```
Set matrix's Euler rotation.
\param pR     X, Y and Z rotation values expressed as a vector.
\remarks      The rotation transform is constructed in rotation order XYZ.
```

<a id="sym-1812823"></a>

## FbxAMatrix::SetQ

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 118 · prototype

```
void FbxAMatrix::SetQ(const FbxQuaternion & pQ)
```

Комментарий исходника

```
Set matrix's quaternion.
\param pQ     The new quaternion.
```

<a id="sym-1812824"></a>

## FbxAMatrix::SetS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 123 · prototype

```
void FbxAMatrix::SetS(const FbxVector4 & pS)
```

Комментарий исходника

```
Set matrix's scale.
\param pS     X, Y and Z scaling factors expressed as a vector.
```

<a id="sym-1812825"></a>

## FbxAMatrix::SetTRS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 130 · prototype

```
void FbxAMatrix::SetTRS(const FbxVector4 & pT,const FbxVector4 & pR,const FbxVector4 & pS)
```

Комментарий исходника

```
Set matrix.
\param pT     Translation vector.
\param pR     Rotation vector.
\param pS     Scale vector.
```

<a id="sym-1812826"></a>

## FbxAMatrix::SetTQS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 137 · prototype

```
void FbxAMatrix::SetTQS(const FbxVector4 & pT,const FbxQuaternion & pQ,const FbxVector4 & pS)
```

Комментарий исходника

```
Set matrix.
\param pT     Translation vector.
\param pQ     Quaternion vector.
\param pS     Scale vector.
```

<a id="sym-1812827"></a>

## FbxAMatrix::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 142 · prototype

```
FbxAMatrix & FbxAMatrix::operator =(const FbxAMatrix & pM)
```

Комментарий исходника

```
Assignment operator.
\param pM FbxAMatrix assigned to this one.
```

<a id="sym-1812828"></a>

## FbxAMatrix::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 157 · prototype

```
FbxAMatrix FbxAMatrix::operator *(double pValue) const
```

Комментарий исходника

```
Multiply matrix by a scalar value.
\param pValue     Scalar value.
\return           The scaled matrix.
\remarks          The passed value is not checked. 
                  This operator operates on the first three rows and columns of the matrix. 
                  So only the rotation and scaling are scaled, not the translation part.
                  After operation, the translation vector will be set as (0,0,0,1);
```

<a id="sym-1812829"></a>

## FbxAMatrix::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 167 · prototype

```
FbxAMatrix FbxAMatrix::operator /(double pValue) const
```

Комментарий исходника

```
Divide matrix by a scalar value.
\param pValue     Scalar value.
\return           The divided matrix.
\remarks          The passed value is not checked.
                  This operator operates on the first three rows and columns of the matrix. 
                  So only the rotation and scaling are scaled, not the translation part. 
                  After operation, the translation vector will be set as (0,0,0,1);
```

<a id="sym-1812830"></a>

## FbxAMatrix::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 177 · prototype

```
FbxAMatrix & FbxAMatrix::operator *=(double pValue)
```

Комментарий исходника

```
Multiply matrix by a scalar value.
\param pValue     Scalar value.
\return           \e this updated with the result of the multiplication.
\remarks          The passed value is not checked.
                  This operator operates on the first three rows and columns of the matrix. 
                  So only the rotation and scaling are scaled, not the translation part. 
                  After operation, the translation vector will keep original value.
```

<a id="sym-1812831"></a>

## FbxAMatrix::operator /=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 187 · prototype

```
FbxAMatrix & FbxAMatrix::operator /=(double pValue)
```

Комментарий исходника

```
Divide matrix by a scalar value.
\param pValue     Scalar value.
\return           \e this updated with the result of the division.
\remarks          The passed value is not checked.
                  This operator operates on the first three rows and columns of the matrix. 
                  So only the rotation and scaling are scaled, not the translation part. 
                  After operation, the translation vector will keep original value.
```

<a id="sym-1812832"></a>

## FbxAMatrix::MultT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 198 · prototype

```
FbxVector4 FbxAMatrix::MultT(const FbxVector4 & pVector4) const
```

Комментарий исходника

```
Multiply matrix by a translation vector.
\param pVector4     Translation vector.
\return             t' = M * t
```

<a id="sym-1812833"></a>

## FbxAMatrix::MultR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 204 · prototype

```
FbxVector4 FbxAMatrix::MultR(const FbxVector4 & pVector4) const
```

Комментарий исходника

```
Multiply matrix by an Euler rotation vector.
\param pVector4     Euler Rotation vector.
\return             r' = M * r
```

<a id="sym-1812834"></a>

## FbxAMatrix::MultQ

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 210 · prototype

```
FbxQuaternion FbxAMatrix::MultQ(const FbxQuaternion & pQuaternion) const
```

Комментарий исходника

```
Multiply matrix by a quaternion.
\param pQuaternion     Rotation value.
\return                q' = M * q
```

<a id="sym-1812835"></a>

## FbxAMatrix::MultS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 216 · prototype

```
FbxVector4 FbxAMatrix::MultS(const FbxVector4 & pVector4) const
```

Комментарий исходника

```
Multiply matrix by a scale vector.
\param pVector4     Scaling vector.
\return             s' = M * s
```

<a id="sym-1812836"></a>

## FbxAMatrix::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 226 · prototype

```
FbxAMatrix FbxAMatrix::operator -() const
```

Комментарий исходника

```
Unary minus operator.
\return     A matrix where each element is multiplied by -1.
```

<a id="sym-1812837"></a>

## FbxAMatrix::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 252 · prototype

```
FbxAMatrix FbxAMatrix::operator *(const FbxAMatrix & pOther) const
```

Комментарий исходника

```
Multiply two matrices together.
\param pOther     A Matrix.
\return             this * pMatrix.
\remarks            Transformations are pre-multiplied.
 That means to scale, then rotate, and then translate a vector V, the transform should be T * R * S * V. \n
 Below is an example of code that shows how to construct rotation transform in XYZ rotation order.
 \code
 FbxAMatrix lRotateXM, lRotateYM, lRotateZM, lRotateXYZM, lRotateM;
 // Construct rotation matrix around X, Y and Z axises separately and then combine them.
 FbxVector4 lRotateX(10, 0, 0);
 FbxVector4 lRotateY(0, 10, 0);
 FbxVector4 lRotateZ(0, 0, 10);
 lRotateXM.SetR(lRotateX);
 lRotateYM.SetR(lRotateY);
 lRotateZM.SetR(lRotateZ);
 lRotateXYZM = lRotateZM * lRotateYM * lRotateXM;

 // Alternatively, we can use SetR() directly.
 // lRotateXYZM and lRotateM will be the same.
 FbxVector4 lRotateXYZ (10, 10, 10);
 lRotateM.SetR(lRotateXYZ);
 \endcode
\note                Please refer to the FBX SDK programmers guide for more details.
```

<a id="sym-1812838"></a>

## FbxAMatrix::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 258 · prototype

```
FbxAMatrix & FbxAMatrix::operator *=(const FbxAMatrix & pOther)
```

Комментарий исходника

```
Multiply two matrices together.
\param pOther     A Matrix.
\return             \e this updated with the result of the multiplication.
```

<a id="sym-1812839"></a>

## FbxAMatrix::Inverse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 263 · prototype

```
FbxAMatrix FbxAMatrix::Inverse() const
```

Комментарий исходника

```
Calculate the matrix inverse.
\return     The inverse matrix of \e this.
```

<a id="sym-1812840"></a>

## FbxAMatrix::Transpose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 268 · prototype

```
FbxAMatrix FbxAMatrix::Transpose() const
```

Комментарий исходника

```
Calculate the matrix transpose.
\return     The transposed matrix of \e this.
```

<a id="sym-1812841"></a>

## FbxAMatrix::Slerp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 274 · prototype

```
FbxAMatrix FbxAMatrix::Slerp(const FbxAMatrix & pOther,double pWeight) const
```

Комментарий исходника

```
Calculate a spherical linear interpolation matrix.
\param pOther The other rotation matrix to interpolate with.
\param pWeight A value between 0.0 and 1.0 to specify the interpolation amount.
\remark This matrix and other matrix should contain only rotations, otherwise result may be undefined.
```

<a id="sym-1812842"></a>

## FbxAMatrix::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 285 · prototype

```
bool FbxAMatrix::operator ==(const FbxAMatrix & pOther) const
```

Комментарий исходника

```
Equivalence operator.
\param pOther     The matrix to be compared to \e this.
\return             \c true if the two matrices are equal (each element is within a FBXSDK_TOLERANCE tolerance) and \c false otherwise.
```

<a id="sym-1812843"></a>

## FbxAMatrix::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 291 · prototype

```
bool FbxAMatrix::operator !=(const FbxAMatrix & pOther) const
```

Комментарий исходника

```
Non-equivalence operator.
\param pOther     The matrix to be compared to \e this.
\return            \c false if the two matrices are equal (each element is within a FBXSDK_TOLERANCE tolerance) and \c true otherwise.
```

<a id="sym-1812844"></a>

## FbxAMatrix::operator double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 299 · prototype

```
FbxAMatrix::operator double*()
```

Комментарий исходника

```
@{
! Cast the matrix in a double pointer.
```

<a id="sym-1812845"></a>

## FbxAMatrix::operator const double*

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 301 · prototype

```
FbxAMatrix::operator const double*() const
```

Комментарий исходника

```
! Cast the matrix in a const double pointer.
```

<a id="sym-1812846"></a>

## FbxAMatrix::Double44

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 305 · function

```
kDouble44 & FbxAMatrix::Double44() const
```

Границы Ctags · строки 305–305

```
305 Возвращает *((kDouble44 *)&mData[0][0])
```

<a id="sym-1812847"></a>

## FbxAMatrix::IsIdentity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 310 · prototype

```
bool FbxAMatrix::IsIdentity(const double pThreshold=FBXSDK_TOLERANCE)
```

Комментарий исходника

```
Find out if the matrix is equal to identity matrix.
\return \c true if the matrix is equal to identity matrix, \c false otherwise.
```

<a id="sym-1812848"></a>

## FbxAMatrix::FbxAMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 316 · prototype

```
FbxAMatrix::FbxAMatrix(const FbxVector4 & pT,const FbxQuaternion & pQ,const FbxVector4 & pS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812849"></a>

## FbxAMatrix::SetTRS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 318 · prototype

```
void FbxAMatrix::SetTRS(const FbxVector4 & pT,const FbxAMatrix & pRM,const FbxVector4 & pS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812850"></a>

## FbxAMatrix::SetRow

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 319 · prototype

```
void FbxAMatrix::SetRow(int pY,const FbxVector4 & pRow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812851"></a>

## FbxAMatrix::SetTOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 320 · prototype

```
void FbxAMatrix::SetTOnly(const FbxVector4 & pT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812852"></a>

## FbxAMatrix::SetROnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 321 · prototype

```
void FbxAMatrix::SetROnly(const FbxVector4 & pR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812853"></a>

## FbxAMatrix::SetQOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 322 · prototype

```
void FbxAMatrix::SetQOnly(const FbxQuaternion & pQ)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812854"></a>

## FbxAMatrix::GetROnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 323 · prototype

```
FbxVector4 FbxAMatrix::GetROnly() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812855"></a>

## FbxAMatrix::GetUnnormalizedQ

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 324 · prototype

```
FbxQuaternion FbxAMatrix::GetUnnormalizedQ() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812856"></a>

## FbxAMatrix::SetR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 327 · prototype

```
void FbxAMatrix::SetR(const FbxVector4 & pV,const int pOrd)
```

Комментарий исходника

```
pOrd is assumed to be an FbxEuler::EOrder (or its synonym EFbxRotationOrder)
```

<a id="sym-1812857"></a>

## FbxAMatrix::GetR

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 328 · prototype

```
FbxVector4 FbxAMatrix::GetR(const int pOrd) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812858"></a>

## FbxAMatrix::MultRM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 330 · prototype

```
void FbxAMatrix::MultRM(const FbxVector4 & pR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812859"></a>

## FbxAMatrix::MultSM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 331 · prototype

```
void FbxAMatrix::MultSM(const FbxVector4 & pS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812860"></a>

## FbxAMatrix::IsRightHand

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 332 · prototype

```
bool FbxAMatrix::IsRightHand() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812861"></a>

## FbxAMatrix::Determinant

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 333 · prototype

```
double FbxAMatrix::Determinant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812862"></a>

## FbxAMatrix::Compare

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxaffinematrix.h, строка 334 · prototype

```
int FbxAMatrix::Compare(const FbxAMatrix pM,const double pThreshold=FBXSDK_TOLERANCE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1812863"></a>

## FbxDualQuaternion::FbxDualQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 35 · prototype

```
FbxDualQuaternion::FbxDualQuaternion()
```

Комментарий исходника

```
@{
! Constructor.
```

<a id="sym-1812864"></a>

## FbxDualQuaternion::FbxDualQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 41 · prototype

```
FbxDualQuaternion::FbxDualQuaternion(const FbxQuaternion & pV1,const FbxQuaternion & pV2)
```

Комментарий исходника

```
Constructor.
\param pV1 FbxQuaternion object.
\param pV2 FbxQuaternion object.
```

<a id="sym-1812865"></a>

## FbxDualQuaternion::FbxDualQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 46 · prototype

```
FbxDualQuaternion::FbxDualQuaternion(const FbxDualQuaternion & pV)
```

Комментарий исходника

```
Copy constructor.
\param pV FbxQuaternion object copied to this one.
```

<a id="sym-1812866"></a>

## FbxDualQuaternion::FbxDualQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 52 · prototype

```
FbxDualQuaternion::FbxDualQuaternion(const FbxQuaternion & pRotation,const FbxVector4 & pTranslation)
```

Комментарий исходника

```
Constructor.
\param pRotation     The rotation the dual quaternion is going to represent.
\param pTranslation  The translation the dual quaternion is going to represent.
```

<a id="sym-1812867"></a>

## FbxDualQuaternion::FbxDualQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 64 · prototype

```
FbxDualQuaternion::FbxDualQuaternion(double pX1,double pY1,double pZ1,double pW1,double pX2,double pY2,double pZ2,double pW2)
```

Комментарий исходника

```
Constructor.
\param pX1     The X component of the first quaternion.
\param pY1     The Y component of the first quaternion.
\param pZ1     The Z component of the first quaternion.
\param pW1     The W component of the first quaternion.
\param pX2     The X component of the second quaternion.
\param pY2     The Y component of the second quaternion.
\param pZ2     The Z component of the second quaternion.
\param pW2     The W component of the second quaternion.
```

<a id="sym-1812868"></a>

## FbxDualQuaternion::~FbxDualQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 67 · prototype

```
FbxDualQuaternion::~FbxDualQuaternion()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1812869"></a>

## FbxDualQuaternion::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 77 · prototype

```
FbxDualQuaternion & FbxDualQuaternion::operator =(const FbxDualQuaternion & pDualQuaternion)
```

Комментарий исходника

```
Assignment operation.
\param pDualQuaternion FbxDualQuaternion object assigned to this one.
```

<a id="sym-1812870"></a>

## FbxDualQuaternion::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 89 · prototype

```
void FbxDualQuaternion::Set(double pX1,double pY1,double pZ1,double pW1,double pX2,double pY2,double pZ2,double pW2)
```

Комментарий исходника

```
Set vector.
\param pX1     The X component of the first quaternion.
\param pY1     The Y component of the first quaternion.
\param pZ1     The Z component of the first quaternion.
\param pW1     The W component of the first quaternion.
\param pX2     The X component of the second quaternion.
\param pY2     The Y component of the second quaternion.
\param pZ2     The Z component of the second quaternion.
\param pW2     The W component of the second quaternion.
```

<a id="sym-1812871"></a>

## FbxDualQuaternion::GetFirstQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 94 · prototype

```
FbxQuaternion & FbxDualQuaternion::GetFirstQuaternion()
```

Комментарий исходника

```
Get the first quaternion of the dual quaternion.
\return The first quaternion of the dual quaternion.
```

<a id="sym-1812872"></a>

## FbxDualQuaternion::GetSecondQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 99 · prototype

```
FbxQuaternion & FbxDualQuaternion::GetSecondQuaternion()
```

Комментарий исходника

```
Get the second quaternion of the dual quaternion.
\return The second quaternion of the dual quaternion.
```

<a id="sym-1812873"></a>

## FbxDualQuaternion::GetFirstQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 104 · prototype

```
const FbxQuaternion & FbxDualQuaternion::GetFirstQuaternion() const
```

Комментарий исходника

```
Get the first quaternion of the dual quaternion.
\return The first quaternion of the dual quaternion.
```

<a id="sym-1812874"></a>

## FbxDualQuaternion::GetSecondQuaternion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 109 · prototype

```
const FbxQuaternion & FbxDualQuaternion::GetSecondQuaternion() const
```

Комментарий исходника

```
Get the second quaternion of the dual quaternion.
\return The second quaternion of the dual quaternion.
```

<a id="sym-1812875"></a>

## FbxDualQuaternion::GetRotation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 114 · prototype

```
FbxQuaternion FbxDualQuaternion::GetRotation() const
```

Комментарий исходника

```
Get the rotation part from the dual quaternion.
\return FbxQuaternion object to represent rotation.
```

<a id="sym-1812876"></a>

## FbxDualQuaternion::GetTranslation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 121 · prototype

```
FbxVector4 FbxDualQuaternion::GetTranslation() const
```

Комментарий исходника

```
Get the translation part from the dual quaternion.
\return FbxVector4 object to represent translation.
\remarks A dual quaternion can represent rotation followed by translation, or translation followed by rotation.
This method assumes that the rotation is expressed first, followed by translation, as is done by most DCC tools.
```

<a id="sym-1812877"></a>

## FbxDualQuaternion::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 133 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator +(double pValue) const
```

Комментарий исходника

```
Add a value to all vector components.
\param pValue     The value to add to each component of the vector.
\return           New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1812878"></a>

## FbxDualQuaternion::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 140 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator -(double pValue) const
```

Комментарий исходника

```
Subtract a value from all vector components.
\param pValue     The value to subtract from each component of the vector.
\return           New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1812879"></a>

## FbxDualQuaternion::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 147 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator *(double pValue) const
```

Комментарий исходника

```
Multiply all vector components by a value.
\param pValue     The value multiplying each component of the vector.
\return           New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1812880"></a>

## FbxDualQuaternion::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 154 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator /(double pValue) const
```

Комментарий исходника

```
Divide all vector components by a value.
\param pValue     The value dividing each component of the vector.
\return           New vector.
\remarks          The passed value is not checked.
```

<a id="sym-1812881"></a>

## FbxDualQuaternion::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 161 · prototype

```
FbxDualQuaternion & FbxDualQuaternion::operator +=(double pValue)
```

Комментарий исходника

```
Add a value to all vector components.
\param pValue     The value to add to each component of the vector.
\return           The result of adding pValue to each component of the vector, replacing this dual quaternion.
\remarks          The passed value is not checked.
```

<a id="sym-1812882"></a>

## FbxDualQuaternion::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 168 · prototype

```
FbxDualQuaternion & FbxDualQuaternion::operator -=(double pValue)
```

Комментарий исходника

```
Subtract a value from all vector components.
\param pValue     The value to subtract from each component of the vector.
\return           The result of subtracting pValue from each component of the vector, replacing this dual quaternion.
\remarks          The passed value is not checked.
```

<a id="sym-1812883"></a>

## FbxDualQuaternion::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 175 · prototype

```
FbxDualQuaternion & FbxDualQuaternion::operator *=(double pValue)
```

Комментарий исходника

```
Multiply a value to all vector elements.
\param pValue     The value multiplying each component of the vector.
\return           The result of multiplying each component of the vector by pValue, replacing this dual quaternion.
\remarks          The passed value is not checked.
```

<a id="sym-1812884"></a>

## FbxDualQuaternion::operator /=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 182 · prototype

```
FbxDualQuaternion & FbxDualQuaternion::operator /=(double pValue)
```

Комментарий исходника

```
Divide all vector elements by a value.
\param pValue     The value dividing each component of the vector.
\return           The result of dividing each component of the vector by pValue, replacing this dual quaternion.
\remarks          The passed value is not checked.
```

<a id="sym-1812885"></a>

## FbxDualQuaternion::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 192 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator -() const
```

Комментарий исходника

```
Unary minus operator.
\return      A dual quaternion where each component is multiplied by -1.
```

<a id="sym-1812886"></a>

## FbxDualQuaternion::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 199 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator +(const FbxDualQuaternion & pDualQuaternion) const
```

Комментарий исходника

```
Add two vectors together.
\param pDualQuaternion     Dual quaternion to add.
\return                The dual quaternion v' = this + pDualQuaternion.
\remarks               The values in pDualQuaternion are not checked.
```

<a id="sym-1812887"></a>

## FbxDualQuaternion::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 206 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator -(const FbxDualQuaternion & pDualQuaternion) const
```

Комментарий исходника

```
Subtract a quaternion from another quaternion.
\param pDualQuaternion     Dual quaternion to subtract.
\return                The dual quaternion v' = this - pDualQuaternion.
\remarks               The values in pDualQuaternion are not checked.
```

<a id="sym-1812888"></a>

## FbxDualQuaternion::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 213 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator *(const FbxDualQuaternion & pDualQuaternion) const
```

Комментарий исходника

```
Memberwise multiplication of two vectors.
\param pDualQuaternion     Multiplying dual quaternion.
\return                The dual quaternion v' = this * pQuaternion.
\remarks               The values in pDualQuaternion are not checked.
```

<a id="sym-1812889"></a>

## FbxDualQuaternion::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 220 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator /(const FbxDualQuaternion & pDualQuaternion) const
```

Комментарий исходника

```
Memberwise division of a dual quaternion with another dual quaternion.
\param pDualQuaternion     Dividing dual quaternion.
\return                The dual quaternion v' = this / pQuaternion.
\remarks               The values in pDualQuaternion are not checked.
```

<a id="sym-1812890"></a>

## FbxDualQuaternion::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 227 · prototype

```
FbxDualQuaternion & FbxDualQuaternion::operator +=(const FbxDualQuaternion & pDualQuaternion)
```

Комментарий исходника

```
Add two quaternions together.
\param pDualQuaternion     Dual quaternion to add.
\return                The dual quaternion v' = this + pQuaternion, replacing this dual quaternion.
\remarks               The values in pDualQuaternion are not checked.
```

<a id="sym-1812891"></a>

## FbxDualQuaternion::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 234 · prototype

```
FbxDualQuaternion & FbxDualQuaternion::operator -=(const FbxDualQuaternion & pDualQuaternion)
```

Комментарий исходника

```
Subtract a dual quaternion from another vector.
\param pDualQuaternion     Dual quaternion to subtract.
\return                The dual quaternion v' = this - pQuaternion, replacing this dual quaternion.
\remarks               The values in pDualQuaternion are not checked.
```

<a id="sym-1812892"></a>

## FbxDualQuaternion::operator *=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 241 · prototype

```
FbxDualQuaternion & FbxDualQuaternion::operator *=(const FbxDualQuaternion & pDualQuaternion)
```

Комментарий исходника

```
Memberwise multiplication of two quaternions.
\param pDualQuaternion     Multiplying dual quaternion.
\return                The dual quaternion v' = this * pQuaternion, replacing this dual quaternion.
\remarks               The values in pDualQuaternion are not checked.
```

<a id="sym-1812893"></a>

## FbxDualQuaternion::operator /=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 248 · prototype

```
FbxDualQuaternion & FbxDualQuaternion::operator /=(const FbxDualQuaternion & pDualQuaternion)
```

Комментарий исходника

```
Memberwise division of a dual quaternion by another dual quaternion.
\param pDualQuaternion     Dividing dual quaternion.
\return                The dual quaternion v' = this / pQuaternion, replacing this dual quaternion.
\remarks               The values in pDualQuaternion are not checked.
```

<a id="sym-1812894"></a>

## FbxDualQuaternion::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 255 · prototype

```
FbxDualQuaternion FbxDualQuaternion::operator *(const FbxVector4 pVector) const
```

Комментарий исходника

```
Multiplication of a dual quaternion by a FbxVector4.
\param pVector     The FbxVector4 to multiply with.
\return            The dual quaternion v' = FbxDualQuaternion(mQ1, (mQ1 * pVector) + mQ2).
\remarks           The values in pDualQuaternion are not checked.
```

<a id="sym-1812895"></a>

## FbxDualQuaternion::Product

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 261 · prototype

```
FbxDualQuaternion FbxDualQuaternion::Product(const FbxDualQuaternion & pDualQuaternion) const
```

Комментарий исходника

```
Return dual quaternion product.
\param pDualQuaternion	Product dual quaternion.
\return					The dual quaternion that is the product of this and pDualQuaternion.
```

<a id="sym-1812896"></a>

## FbxDualQuaternion::Normalize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 265 · prototype

```
void FbxDualQuaternion::Normalize()
```

Комментарий исходника

```
Normalize the dual quaternion, length set to 1.
```

<a id="sym-1812897"></a>

## FbxDualQuaternion::Inverse

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 270 · prototype

```
void FbxDualQuaternion::Inverse()
```

Комментарий исходника

```
Calculate the dual quaternion's inverse.
\return      The inverse of this dual quaternion.
```

<a id="sym-1812898"></a>

## FbxDualQuaternion::Deform

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 275 · prototype

```
FbxVector4 FbxDualQuaternion::Deform(FbxVector4 & pPoint)
```

Комментарий исходника

```
Deform a point by this dual quaternion.
\return      The inverse of this quaternion.
```

<a id="sym-1812899"></a>

## FbxDualQuaternion::Conjugate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 285 · prototype

```
void FbxDualQuaternion::Conjugate()
```

Комментарий исходника

```
Conjugate both quaternions of this dual quaternion.
```

<a id="sym-1812900"></a>

## FbxDualQuaternion::Dual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 289 · prototype

```
void FbxDualQuaternion::Dual()
```

Комментарий исходника

```
Conjugate in dual space.
```

<a id="sym-1812901"></a>

## FbxDualQuaternion::DualConjugate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 293 · prototype

```
void FbxDualQuaternion::DualConjugate()
```

Комментарий исходника

```
Conjugate both quaternions of this dual quaternion in dual space.
```

<a id="sym-1812902"></a>

## FbxDualQuaternion::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 304 · prototype

```
bool FbxDualQuaternion::operator ==(const FbxDualQuaternion & pV) const
```

Комментарий исходника

```
Equivalence operator.
\param pV     The quaternion to be compared to this quaternion.
\return       \c true  if the two quaternions are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c false  otherwise.
```

<a id="sym-1812903"></a>

## FbxDualQuaternion::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxdualquaternion.h, строка 310 · prototype

```
bool FbxDualQuaternion::operator !=(const FbxDualQuaternion & pV) const
```

Комментарий исходника

```
Non equivalence operator.
\param pV     The quaternion to be compared to \e this.
\return       \c  false if the two quaternions are equal (each element is within a FBXSDK_TOLERANCE tolerance), \c true  otherwise.
```

<a id="sym-1812904"></a>

## FbxEuler::IsParityOdd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 71 · prototype

```
bool FbxEuler::IsParityOdd(EOrder pOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812905"></a>

## FbxEuler::IsRepeat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 72 · prototype

```
bool FbxEuler::IsRepeat(EOrder pOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812906"></a>

## FbxEuler::SetDegenerateThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 82 · prototype

```
void FbxEuler::SetDegenerateThreshold(double pThreshold=16.0* FBXSDK_FLOAT_EPSILON)
```

Комментарий исходника

```
Used to detect Euler gimbal locks when extracting the rotation vector from
the FbxAMatrix. This value should only be changed when the user system stores
single floating point values into the FbxAMatrix with a very low precision.
In this case, the default threshold value would be too small for a proper detection
and the extracted values can quickly become off target by a huge amount.
```

<a id="sym-1812907"></a>

## FbxEuler::DegenerateThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 83 · function

```
double FbxEuler::DegenerateThreshold()
```

AST · строки 83–83

```
83 Возвращает FbxEuler::mDegenerateThreshold
```

<a id="sym-1812908"></a>

## FbxFloor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 119 · function

```
float FbxFloor(const float x)
```

AST · строки 119–122

```
121 Возвращает float(floor(x))
```

<a id="sym-1812909"></a>

## FbxFloor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 124 · function

```
double FbxFloor(const double x)
```

Возвращает результат floor с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает floor(x)
```

<a id="sym-1812910"></a>

## FbxCeil

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 129 · function

```
float FbxCeil(const float x)
```

AST · строки 129–132

```
131 Возвращает float(ceil(x))
```

<a id="sym-1812911"></a>

## FbxCeil

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 134 · function

```
double FbxCeil(const double x)
```

Возвращает результат ceil с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает ceil(x)
```

<a id="sym-1812912"></a>

## FbxSign

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 139 · function

```
T FbxSign(const T x)
```

AST · строки 139–142

```
141 Возвращает (x < 0) ? T(-1) : T(1)
```

<a id="sym-1812913"></a>

## FbxRound

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 144 · function

```
T FbxRound(const T x)
```

AST · строки 144–148

```
146 Объявляет — T y = FbxFloor(x);
147 Возвращает (x - y < T(0.5)) ? y : y + T(1)
```

<a id="sym-1812914"></a>

## FbxAbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 150 · function

```
FbxUChar FbxAbs(const FbxUChar x)
```

AST · строки 150–153

```
152 Возвращает x
```

<a id="sym-1812915"></a>

## FbxAbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 155 · function

```
FbxUShort FbxAbs(const FbxUShort x)
```

AST · строки 155–158

```
157 Возвращает x
```

<a id="sym-1812916"></a>

## FbxAbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 160 · function

```
FbxUInt FbxAbs(const FbxUInt x)
```

AST · строки 160–163

```
162 Возвращает x
```

<a id="sym-1812917"></a>

## FbxAbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 166 · function

```
FbxULong FbxAbs(const FbxULong x)
```

AST · строки 166–169

```
168 Возвращает x
```

<a id="sym-1812918"></a>

## FbxAbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 172 · function

```
FbxULongLong FbxAbs(const FbxULongLong x)
```

AST · строки 172–175

```
174 Возвращает x
```

<a id="sym-1812919"></a>

## FbxAbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 177 · function

```
FbxFloat FbxAbs(const FbxFloat x)
```

AST · строки 177–180

```
179 Возвращает (FbxFloat)fabs(x)
```

<a id="sym-1812920"></a>

## FbxAbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 182 · function

```
FbxDouble FbxAbs(const FbxDouble x)
```

Возвращает результат fabs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает fabs(x)
```

<a id="sym-1812921"></a>

## FbxAbs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 187 · function

```
T FbxAbs(const T x)
```

AST · строки 187–190

```
189 Возвращает (x >= 0) ? x : ((x > FbxMin(x)) ? -x : FbxMax(x))
```

<a id="sym-1812922"></a>

## FbxClamp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 192 · function

```
T FbxClamp(const T value,const T min,const T max)
```

AST · строки 192–195

```
194 Возвращает (value < min) ? min : ((value > max) ? max : value)
```

<a id="sym-1812923"></a>

## FbxEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 197 · function

```
bool FbxEqual(const T x,const T y,const T e=(T)FBXSDK_TOLERANCE)
```

AST · строки 197–200

```
199 Возвращает FbxAbs(x - y) <= e
```

<a id="sym-1812924"></a>

## FbxEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 202 · function

```
bool FbxEqual(const FbxDouble2 & x,const FbxDouble2 & y,const double e=FBXSDK_TOLERANCE)
```

AST · строки 202–205

```
204 Возвращает ( FbxEqual(x.mData[0], y.mData[0], e) && FbxEqual(x.mData[1], y.mData[1], e) )
```

<a id="sym-1812925"></a>

## FbxEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 207 · function

```
bool FbxEqual(const FbxDouble3 & x,const FbxDouble3 & y,const double e=FBXSDK_TOLERANCE)
```

AST · строки 207–210

```
209 Возвращает ( FbxEqual(x.mData[0], y.mData[0], e) && FbxEqual(x.mData[1], y.mData[1], e) && FbxEqual(x.mData[2], y.mData[2], e) )
```

<a id="sym-1812926"></a>

## FbxEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 212 · function

```
bool FbxEqual(const FbxDouble4 & x,const FbxDouble4 & y,const double e=FBXSDK_TOLERANCE)
```

AST · строки 212–215

```
214 Возвращает ( FbxEqual(x.mData[0], y.mData[0], e) && FbxEqual(x.mData[1], y.mData[1], e) && FbxEqual(x.mData[2], y.mData[2], e) && FbxEqual(x.mData[3], y.mData[3], e) )
```

<a id="sym-1812927"></a>

## FbxEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 217 · function

```
bool FbxEqual(const FbxDouble4x4 & x,const FbxDouble4x4 & y,const double e=FBXSDK_TOLERANCE)
```

AST · строки 217–220

```
219 Возвращает ( FbxEqual(x[0], y[0], e) && FbxEqual(x[1], y[1], e) && FbxEqual(x[2], y[2], e) && FbxEqual(x[3], y[3], e) )
```

<a id="sym-1812928"></a>

## FbxEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 222 · function

```
bool FbxEqual(const FbxVector2 & x,const FbxVector2 & y,const double e=FBXSDK_TOLERANCE)
```

AST · строки 222–225

```
224 Возвращает ( FbxEqual(x.mData[0], y.mData[0], e) && FbxEqual(x.mData[1], y.mData[1], e) )
```

<a id="sym-1812929"></a>

## FbxEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 227 · function

```
bool FbxEqual(const FbxVector4 & x,const FbxVector4 & y,const double e=FBXSDK_TOLERANCE)
```

AST · строки 227–230

```
229 Возвращает ( FbxEqual(x.mData[0], y.mData[0], e) && FbxEqual(x.mData[1], y.mData[1], e) && FbxEqual(x.mData[2], y.mData[2], e) && FbxEqual(x.mData[3], y.mData[3], e) )
```

<a id="sym-1812930"></a>

## FbxEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 232 · function

```
bool FbxEqual(const FbxMatrix & x,const FbxMatrix & y,const double e=FBXSDK_TOLERANCE)
```

AST · строки 232–235

```
234 Возвращает ( FbxEqual(x[0], y[0], e) && FbxEqual(x[1], y[1], e) && FbxEqual(x[2], y[2], e) && FbxEqual(x[3], y[3], e) )
```

<a id="sym-1812931"></a>

## FbxEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 237 · function

```
bool FbxEqual(const FbxAMatrix & x,const FbxAMatrix & y,const double e=FBXSDK_TOLERANCE)
```

AST · строки 237–240

```
239 Возвращает ( FbxEqual(x[0], y[0], e) && FbxEqual(x[1], y[1], e) && FbxEqual(x[2], y[2], e) && FbxEqual(x[3], y[3], e) )
```

<a id="sym-1812932"></a>

## FbxMod

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 242 · function

```
FbxDouble FbxMod(const FbxFloat x,FbxFloat & i)
```

Возвращает результат modff с аргументами x, &i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает modff(x, &i)
```

<a id="sym-1812933"></a>

## FbxMod

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 247 · function

```
FbxDouble FbxMod(const FbxDouble x,FbxDouble & i)
```

Возвращает результат modf с аргументами x, &i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает modf(x, &i)
```

<a id="sym-1812934"></a>

## FbxMod

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 252 · function

```
FbxDouble FbxMod(const FbxFloat x)
```

AST · строки 252–256

```
254 Объявляет — FbxFloat i;
255 Возвращает modff(x, &i)
```

<a id="sym-1812935"></a>

## FbxMod

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 258 · function

```
FbxDouble FbxMod(const FbxDouble x)
```

AST · строки 258–262

```
260 Объявляет — FbxDouble i;
261 Возвращает modf(x, &i)
```

<a id="sym-1812936"></a>

## FbxReciprocal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 264 · function

```
T FbxReciprocal(const T x)
```

AST · строки 264–267

```
266 Возвращает T(1) / x
```

<a id="sym-1812937"></a>

## FbxSqrt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 269 · function

```
double FbxSqrt(const double x)
```

Возвращает результат sqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает sqrt(x)
```

<a id="sym-1812938"></a>

## FbxSqrt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 274 · function

```
float FbxSqrt(const float x)
```

Возвращает результат sqrtf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает sqrtf(x)
```

<a id="sym-1812939"></a>

## FbxSqrt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 279 · function

```
T FbxSqrt(const T x)
```

AST · строки 279–297

```
281 Если ( x > 1 )
283   Объявляет — T z, y = x >> 1;
284   Тело цикла — do
286     Записывает в z значение y
287     Записывает в y значение (y + (x / y)) >> 1
284   Условие продолжения — (y < z)
291   Возвращает z
293 Иначе
295   Возвращает x
```

<a id="sym-1812940"></a>

## FbxExp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 299 · function

```
float FbxExp(const float x)
```

Возвращает результат expf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает expf(x)
```

<a id="sym-1812941"></a>

## FbxExp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 304 · function

```
double FbxExp(const double x)
```

Возвращает результат exp с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает exp(x)
```

<a id="sym-1812942"></a>

## FbxLog

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 309 · function

```
float FbxLog(const float x)
```

AST · строки 309–312

```
311 Возвращает float(log(x))
```

<a id="sym-1812943"></a>

## FbxLog

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 314 · function

```
double FbxLog(const double x)
```

Возвращает результат log с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает log(x)
```

<a id="sym-1812944"></a>

## FbxPow

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 319 · function

```
T FbxPow(const T x,const T y)
```

AST · строки 319–322

```
321 Возвращает (T)FbxExp(y * FbxLog((double)x))
```

<a id="sym-1812945"></a>

## FbxLog2

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 324 · function

```
T FbxLog2(const T x)
```

AST · строки 324–327

```
326 Возвращает (T)(FbxLog(x) * FBXSDK_1_DIV_LN2)
```

<a id="sym-1812946"></a>

## FbxSin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 329 · function

```
float FbxSin(const float x)
```

Возвращает результат sinf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает sinf(x)
```

<a id="sym-1812947"></a>

## FbxSin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 334 · function

```
double FbxSin(const double x)
```

Возвращает результат sin с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает sin(x)
```

<a id="sym-1812948"></a>

## FbxCos

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 339 · function

```
float FbxCos(const float x)
```

Возвращает результат cosf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает cosf(x)
```

<a id="sym-1812949"></a>

## FbxCos

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 344 · function

```
double FbxCos(const double x)
```

Возвращает результат cos с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает cos(x)
```

<a id="sym-1812950"></a>

## FbxTan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 349 · function

```
float FbxTan(const float x)
```

Возвращает результат tanf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает tanf(x)
```

<a id="sym-1812951"></a>

## FbxTan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 354 · function

```
double FbxTan(const double x)
```

Возвращает результат tan с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает tan(x)
```

<a id="sym-1812952"></a>

## FbxSinCos

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 360 · function

```
T FbxSinCos(const T x,T * y)
```

AST · строки 360–363

```
362 Возвращает *y = FbxCos(x), FbxSin(x)
```

<a id="sym-1812953"></a>

## FbxSinCosd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 366 · function

```
T FbxSinCosd(const T x,T * y)
```

AST · строки 366–369

```
368 Возвращает FbxSinCos(T(x * FBXSDK_PI_DIV_180), y)
```

<a id="sym-1812954"></a>

## FbxASin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 371 · function

```
float FbxASin(const float x)
```

Возвращает результат asinf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает asinf(x)
```

<a id="sym-1812955"></a>

## FbxASin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 376 · function

```
double FbxASin(const double x)
```

Возвращает результат asin с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает asin(x)
```

<a id="sym-1812956"></a>

## FbxASind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 381 · function

```
T FbxASind(const T x)
```

AST · строки 381–384

```
383 Возвращает (T)(FbxASin((double)x) * FBXSDK_180_DIV_PI)
```

<a id="sym-1812957"></a>

## FbxACos

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 386 · function

```
float FbxACos(const float x)
```

Возвращает результат acosf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает acosf(x)
```

<a id="sym-1812958"></a>

## FbxACos

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 391 · function

```
double FbxACos(const double x)
```

Возвращает результат acos с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает acos(x)
```

<a id="sym-1812959"></a>

## FbxACosd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 396 · function

```
T FbxACosd(const T x)
```

AST · строки 396–399

```
398 Возвращает (T)(FbxACos(x) * FBXSDK_180_DIV_PI)
```

<a id="sym-1812960"></a>

## FbxATan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 401 · function

```
float FbxATan(const float x)
```

Возвращает результат atanf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает atanf(x)
```

<a id="sym-1812961"></a>

## FbxATan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 406 · function

```
double FbxATan(const double x)
```

Возвращает результат atan с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает atan(x)
```

<a id="sym-1812962"></a>

## FbxATand

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 411 · function

```
T FbxATand(const T x)
```

AST · строки 411–414

```
413 Возвращает (T)(FbxATan(x) * FBXSDK_180_DIV_PI)
```

<a id="sym-1812963"></a>

## FbxATan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 416 · function

```
float FbxATan(const float y,const float x)
```

Возвращает результат atan2f с аргументами y, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает atan2f(y, x)
```

<a id="sym-1812964"></a>

## FbxATan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 421 · function

```
double FbxATan(const double y,const double x)
```

Возвращает результат atan2 с аргументами y, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает atan2(y, x)
```

<a id="sym-1812965"></a>

## FbxATand

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 426 · function

```
T FbxATand(const T y,const T x)
```

AST · строки 426–429

```
428 Возвращает (T)(FbxATan(y, x) * FBXSDK_180_DIV_PI)
```

<a id="sym-1812966"></a>

## FbxNorm

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 431 · function

```
T FbxNorm(const T x,const T y)
```

Возвращает результат FbxSqrt с аргументами x * x + y * y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает FbxSqrt(x * x + y * y)
```

<a id="sym-1812967"></a>

## FbxNorm

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 436 · function

```
T FbxNorm(const T x,const T y,const T z)
```

Возвращает результат FbxSqrt с аргументами x * x + y * y + z * z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает FbxSqrt(x * x + y * y + z * z)
```

<a id="sym-1812968"></a>

## FbxNorm

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 441 · function

```
T FbxNorm(const T w,const T x,const T y,const T z)
```

Возвращает результат FbxSqrt с аргументами w * w + x * x + y * y + z * z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает FbxSqrt(w * w + x * x + y * y + z * z)
```

<a id="sym-1812969"></a>

## FbxHypot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 446 · function

```
T FbxHypot(const T x,const T y)
```

Возвращает результат FbxSqrt с аргументами x * x + y * y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает FbxSqrt(x * x + y * y)
```

<a id="sym-1812970"></a>

## FbxHypot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 451 · function

```
T FbxHypot(const T x,const T y,const T z)
```

Возвращает результат FbxSqrt с аргументами x * x + y * y + z * z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает FbxSqrt(x * x + y * y + z * z)
```

<a id="sym-1812971"></a>

## FbxHypot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 456 · function

```
T FbxHypot(const T w,const T x,const T y,const T z)
```

Возвращает результат FbxSqrt с аргументами w * w + x * x + y * y + z * z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает FbxSqrt(w * w + x * x + y * y + z * z)
```

<a id="sym-1812972"></a>

## FbxRejection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 461 · function

```
FbxVector4 FbxRejection(const FbxVector4 & a,const FbxVector4 & b)
```

AST · строки 461–464

```
463 Возвращает a - b * (a.DotProduct(b) / b.DotProduct(b))
```

<a id="sym-1812973"></a>

## FbxBitCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 466 · function

```
int FbxBitCount(const T x)
```

AST · строки 466–476

```
468 Объявляет — int n = 0;
469 Объявляет — T c = x;
470 Цикл с условием — while( c )
472   Обновляет n операцией += с int(c & 1)
473   Записывает в c значение (c >> 1)
475 Возвращает n
```

<a id="sym-1812974"></a>

## FbxFixInfinite

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 478 · function

```
void FbxFixInfinite(T & x)
```

AST · строки 478–484

```
480 Если ( x != x || x > FbxMax(x) || x < -FbxMax(x) )
482   Записывает в x значение T(0)
```

<a id="sym-1812975"></a>

## FbxExp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 486 · prototype

```
T FbxExp(const T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812976"></a>

## FbxLog

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 487 · prototype

```
T FbxLog(const T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812977"></a>

## FbxSin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 488 · prototype

```
T FbxSin(const T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812978"></a>

## FbxCos

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 489 · prototype

```
T FbxCos(const T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812979"></a>

## FbxASin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 490 · prototype

```
T FbxASin(const T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812980"></a>

## FbxACos

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 491 · prototype

```
T FbxACos(const T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812981"></a>

## FbxATan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 492 · prototype

```
T FbxATan(const T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812982"></a>

## FbxATan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmath.h, строка 493 · prototype

```
T FbxATan(const T y,const T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1812983"></a>

## FbxMatrix::FbxMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 33 · prototype

```
FbxMatrix::FbxMatrix()
```

Комментарий исходника

```
! \name Constructors and Destructor
@{
! Constructor (initialize to an identity matrix)
```

<a id="sym-1812984"></a>

## FbxMatrix::FbxMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 37 · prototype

```
FbxMatrix::FbxMatrix(const FbxMatrix & pM)
```

Комментарий исходника

```
Copy constructor.
\param pM Another FbxMatrix object copied to this one.
```

<a id="sym-1812985"></a>

## FbxMatrix::FbxMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 41 · prototype

```
FbxMatrix::FbxMatrix(const FbxAMatrix & pM)
```

Комментарий исходника

```
Copy constructor for affine matrix.
\param pM Affine matrix
```

<a id="sym-1812986"></a>

## FbxMatrix::FbxMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 47 · prototype

```
FbxMatrix::FbxMatrix(const FbxVector4 & pT,const FbxVector4 & pR,const FbxVector4 & pS)
```

Комментарий исходника

```
TRS Constructor.
\param pT Translation vector.
\param pR Euler rotation vector.
\param pS Scale vector.
```

<a id="sym-1812987"></a>

## FbxMatrix::FbxMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 53 · prototype

```
FbxMatrix::FbxMatrix(const FbxVector4 & pT,const FbxQuaternion & pQ,const FbxVector4 & pS)
```

Комментарий исходника

```
TQS Constructor.
\param pT Translation vector.
\param pQ Quaternion.
\param pS Scale vector.
```

<a id="sym-1812988"></a>

## FbxMatrix::FbxMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 72 · prototype

```
FbxMatrix::FbxMatrix(const double p00,const double p10,const double p20,const double p30,const double p01,const double p11,const double p21,const double p31,const double p02,const double p12,const double p22,const double p32,const double p03,const double p13,const double p23,const double p33)
```

Комментарий исходника

```
16 double constructor.
\param p00 Value at column 0 row 0.
\param p10 Value at column 1 row 0.
\param p20 Value at column 2 row 0.
\param p30 Value at column 3 row 0.
\param p01 Value at column 0 row 1.
\param p11 Value at column 1 row 1.
\param p21 Value at column 2 row 1.
\param p31 Value at column 3 row 1.
\param p02 Value at column 0 row 2.
\param p12 Value at column 1 row 2.
\param p22 Value at column 2 row 2.
\param p32 Value at column 3 row 2.
\param p03 Value at column 0 row 3.
\param p13 Value at column 1 row 3.
\param p23 Value at column 2 row 3.
\param p33 Value at column 3 row 3.
```

<a id="sym-1812989"></a>

## FbxMatrix::~FbxMatrix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 78 · prototype

```
FbxMatrix::~FbxMatrix()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1812990"></a>

## FbxMatrix::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 87 · prototype

```
double FbxMatrix::Get(int pY,int pX) const
```

Комментарий исходника

```
Retrieve matrix element.
\param pY Row index.
\param pX Column index.
\return Value at element [ pX, pY ] of the matrix.
```

<a id="sym-1812991"></a>

## FbxMatrix::GetRow

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 92 · prototype

```
FbxVector4 FbxMatrix::GetRow(int pY) const
```

Комментарий исходника

```
Extract a row vector.
\param pY Row index.
\return The row vector.
```

<a id="sym-1812992"></a>

## FbxMatrix::GetColumn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 97 · prototype

```
FbxVector4 FbxMatrix::GetColumn(int pX) const
```

Комментарий исходника

```
Extract a column vector.
\param pX Column index.
\return The column vector.
```

<a id="sym-1812993"></a>

## FbxMatrix::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 103 · prototype

```
void FbxMatrix::Set(int pY,int pX,double pValue)
```

Комментарий исходника

```
Set matrix element.
\param pY Row index.
\param pX Column index.
\param pValue New component value.
```

<a id="sym-1812994"></a>

## FbxMatrix::SetTRS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 109 · prototype

```
void FbxMatrix::SetTRS(const FbxVector4 & pT,const FbxVector4 & pR,const FbxVector4 & pS)
```

Комментарий исходника

```
Set matrix.
\param pT Translation vector.
\param pR Euler rotation vector.
\param pS Scale vector.
```

<a id="sym-1812995"></a>

## FbxMatrix::SetTQS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 115 · prototype

```
void FbxMatrix::SetTQS(const FbxVector4 & pT,const FbxQuaternion & pQ,const FbxVector4 & pS)
```

Комментарий исходника

```
Set matrix.
\param pT Translation vector.
\param pQ Quaternion.
\param pS Scale vector.
```

<a id="sym-1812996"></a>

## FbxMatrix::SetRow

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 120 · prototype

```
void FbxMatrix::SetRow(int pY,const FbxVector4 & pRow)
```

Комментарий исходника

```
Set a matrix row.
\param pY Row index.
\param pRow Row vector.
```

<a id="sym-1812997"></a>

## FbxMatrix::SetColumn

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 125 · prototype

```
void FbxMatrix::SetColumn(int pX,const FbxVector4 & pColumn)
```

Комментарий исходника

```
Set a matrix column.
\param pX Column index.
\param pColumn Column vector.
```

<a id="sym-1812998"></a>

## FbxMatrix::GetElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 133 · prototype

```
void FbxMatrix::GetElements(FbxVector4 & pTranslation,FbxQuaternion & pRotation,FbxVector4 & pShearing,FbxVector4 & pScaling,double & pSign) const
```

Комментарий исходника

```
Decompose the affine matrix into elements of translation, rotation, shearing, scaling and sign of determinant.
\param pTranslation Translation element.
\param pRotation Rotation element.
\param pShearing Shearing element.
\param pScaling Scaling element.
\param pSign Sign of determinant.
```

<a id="sym-1812999"></a>

## FbxMatrix::GetElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 141 · prototype

```
void FbxMatrix::GetElements(FbxVector4 & pTranslation,FbxVector4 & pRotation,FbxVector4 & pShearing,FbxVector4 & pScaling,double & pSign) const
```

Комментарий исходника

```
Decompose the affine matrix into elements of translation, rotation, shearing, scaling and sign of determinant.
\param pTranslation Translation element.
\param pRotation Rotation element.
\param pShearing Shearing element.
\param pScaling Scaling element.
\param pSign Sign of determinant.
```

<a id="sym-1813000"></a>

## FbxMatrix::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/math/fbxmatrix.h, строка 148 · prototype

```
FbxMatrix & FbxMatrix::operator =(const FbxMatrix & pMatrix)
```

Комментарий исходника

```
Assignment operator.
\param pMatrix Source matrix.
```

