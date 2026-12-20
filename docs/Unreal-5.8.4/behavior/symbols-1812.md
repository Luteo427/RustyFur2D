# Записи 1811001–1812000

[По модулям](README.md) · [Предыдущий том](symbols-1811.md) · [Следующий том](symbols-1813.md)

<a id="sym-1811001"></a>

## FbxStringListT::GetStringAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 116 · function

```
char * FbxStringListT::GetStringAt(int pIndex) const
```

AST · строки 116–116

```
116 Если (pIndex<mList.GetCount())
116   Возвращает mList[pIndex]->mString.Buffer()
116 Иначе
116   Возвращает NULL
```

<a id="sym-1811002"></a>

## FbxStringListT::SetStringAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 119 · function

```
bool FbxStringListT::SetStringAt(int pIndex,const char * pString)
```

AST · строки 119–126

```
121 Если (pIndex<mList.GetCount())
123   Записывает в mList[pIndex]->mString значение pString
124   Возвращает true
125 Иначе
125   Возвращает false
```

<a id="sym-1811003"></a>

## FbxStringListT::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 132 · function

```
int FbxStringListT::Find(Type & pItem) const
```

AST · строки 132–140

```
134 Цикл — for (int Count=0; Count<mList.GetCount(); Count++)
135   Если (mList[Count]==&pItem)
136     Возвращает Count
139 Возвращает -1
```

<a id="sym-1811004"></a>

## FbxStringListT::FindIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 146 · function

```
int FbxStringListT::FindIndex(FbxHandle pReference) const
```

AST · строки 146–154

```
148 Цикл — for (int Count=0; Count<mList.GetCount(); Count++)
149   Если (mList[Count]->mReference==pReference)
150     Возвращает Count
153 Возвращает -1
```

<a id="sym-1811005"></a>

## FbxStringListT::FindIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 160 · function

```
int FbxStringListT::FindIndex(const char * pString) const
```

AST · строки 160–168

```
162 Цикл — for (int lCount=0; lCount<mList.GetCount(); lCount++)
163   Если (mList[lCount]->mString==pString)
164     Возвращает lCount
167 Возвращает -1
```

<a id="sym-1811006"></a>

## FbxStringListT::FindReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 175 · function

```
FbxHandle FbxStringListT::FindReference(const char * pString) const
```

AST · строки 175–182

```
177 Объявляет — int lIndex = FindIndex( pString );
178 Если (lIndex!=-1)
179   Возвращает mList[lIndex]->mReference
181 Возвращает 0
```

<a id="sym-1811007"></a>

## FbxStringListT::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 185 · function

```
bool FbxStringListT::Remove(Type & pItem)
```

AST · строки 185–193

```
187 Объявляет — int lIndex = Find( pItem );
188 Если (lIndex>=0)
189   Вызывает RemoveAt( lIndex )
190   Возвращает true
192 Возвращает false
```

<a id="sym-1811008"></a>

## FbxStringListT::Remove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 196 · function

```
bool FbxStringListT::Remove(const char * pString)
```

AST · строки 196–204

```
198 Объявляет — int lIndex = FindIndex( pString );
199 Если (lIndex>=0)
200   Вызывает RemoveAt( lIndex )
201   Возвращает true
203 Возвращает false
```

<a id="sym-1811009"></a>

## FbxStringListT::RemoveIt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 207 · function

```
bool FbxStringListT::RemoveIt(Type & pItem)
```

AST · строки 207–215

```
209 Объявляет — int lIndex = Find( pItem );
210 Если (lIndex>=0)
211   Вызывает RemoveAt( lIndex )
212   Возвращает true
214 Возвращает false
```

<a id="sym-1811010"></a>

## FbxStringListT::Sort

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 218 · function

```
void FbxStringListT::Sort()
```

AST · строки 218–221

```
220 Вызывает qsort( &(mList.GetArray()[0]),mList.GetCount(),sizeof(FbxStringListItem*),FbxCompareStringListSort )
```

<a id="sym-1811011"></a>

## FbxStringListT::FindEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 228 · function

```
void * FbxStringListT::FindEqual(const char * pString) const
```

AST · строки 228–240

```
230 Объявляет — FbxStringListItem Key(pString);
232 Если (mList.GetCount() != 0)
234   Возвращает bsearch ( &Key, &(mList.GetArray()[0]),mList.GetCount(),sizeof(FbxStringListItem*),FbxCompareStringListFindEqual )
236 Иначе
238   Возвращает NULL
```

<a id="sym-1811012"></a>

## FbxStringListT::FindCaseSensitive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 247 · function

```
void * FbxStringListT::FindCaseSensitive(const char * pString) const
```

AST · строки 247–260

```
249 Объявляет — FbxStringListItem Key(pString);
251 Если (mList.GetCount() != 0)
253   Возвращает bsearch ( &Key, &(mList.GetArray()[0]),mList.GetCount(),sizeof(FbxStringListItem*), FbxCompareCaseSensitiveStringList)
255 Иначе
257   Возвращает NULL
```

<a id="sym-1811013"></a>

## FbxStringListT::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 264 · function

```
int FbxStringListT::Add(const char * pString,FbxHandle pItem=0)
```

AST · строки 264–267

```
266 Возвращает InsertAt( mList.GetCount(),pString,pItem )
```

<a id="sym-1811014"></a>

## FbxStringListT::InsertAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 269 · function

```
int FbxStringListT::InsertAt(int pIndex,const char * pString,FbxHandle pItem=0)
```

AST · строки 269–272

```
271 Возвращает mList.InsertAt( pIndex,FbxNew< Type >( pString,(FbxHandle)pItem ))
```

<a id="sym-1811015"></a>

## FbxStringListT::RemoveAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 280 · function

```
void FbxStringListT::RemoveAt(int pIndex)
```

AST · строки 280–283

```
282 Вызывает FbxDelete(mList.RemoveAt(pIndex))
```

<a id="sym-1811016"></a>

## FbxStringListT::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 286 · function

```
void FbxStringListT::Clear()
```

Передаёт управление FbxArrayDelete с аргументами mList. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает FbxArrayDelete(mList)
```

<a id="sym-1811017"></a>

## FbxStringListT::GetText

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 294 · function

```
void FbxStringListT::GetText(FbxString & pText) const
```

AST · строки 294–305

```
296 Объявляет — int lCount;
297 Цикл — for (lCount=0; lCount<mList.GetCount(); lCount++)
299   Обновляет pText операцией += с mList[lCount]->mString
300   Если (lCount<mList.GetCount()-1)
302     Обновляет pText операцией += с "~"
```

<a id="sym-1811018"></a>

## FbxStringListT::SetText

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 313 · function

```
int FbxStringListT::SetText(const char * pList)
```

AST · строки 313–333

```
315 Объявляет — int lPos=0, lOldPos = 0;
316 Объявляет — int lLastIndex=0;
317 Объявляет — FbxString lName=pList;
319 Вызывает Clear()
320 Цикл — for (lPos=0; lName.Buffer()[lPos]!=0; lPos++)
321   Если (lName.Buffer()[lPos]=='~')
322     Записывает в lName.Buffer()[lPos] значение 0
323     Записывает в lLastIndex значение Add(lName.Buffer()+lOldPos)
324     Записывает в lOldPos значение lPos+1
328 Если (lOldPos != lPos)
330   Записывает в lLastIndex значение Add(lName.Buffer()+lOldPos)
332 Возвращает lLastIndex
```

<a id="sym-1811019"></a>

## FbxStringList::FbxStringList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 348 · prototype

```
FbxStringList::FbxStringList()
```

Комментарий исходника

```
@{
! Default constructor.
```

<a id="sym-1811020"></a>

## FbxStringList::FbxStringList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 351 · prototype

```
FbxStringList::FbxStringList(const FbxStringList & pOriginal)
```

Комментарий исходника

```
! Copy constructor.
```

<a id="sym-1811021"></a>

## FbxStringList::CopyFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 359 · prototype

```
void FbxStringList::CopyFrom(const FbxStringList * pOriginal)
```

Комментарий исходника

```
@{
! FbxStringList assignment function.
```

<a id="sym-1811022"></a>

## FbxStringList::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxstringlist.h, строка 362 · prototype

```
FbxStringList & FbxStringList::operator =(const FbxStringList & pOriginal)
```

Комментарий исходника

```
! FbxStringList assignment operator.
```

<a id="sym-1811023"></a>

## FbxTime::FbxTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 50 · function

```
FbxTime::FbxTime(const FbxLongLong pTime=0)
```

Выполняет присваивание mTime из pTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в mTime значение pTime
```

<a id="sym-1811024"></a>

## FbxTime::SetGlobalTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 127 · prototype

```
void FbxTime::SetGlobalTimeMode(EMode pTimeMode,double pFrameRate=0.0)
```

Комментарий исходника

```
Set default time mode.
\param pTimeMode  Time mode identifier.
\param pFrameRate Custom framerate, only have effect in case of pTimeMode = FbxTime::eCustom
\remarks It is meaningless to set default time mode to \c eDefaultMode.
```

<a id="sym-1811025"></a>

## FbxTime::GetGlobalTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 133 · prototype

```
EMode FbxTime::GetGlobalTimeMode()
```

Комментарий исходника

```
Get default time mode.
\return Currently set time mode identifier.
\remarks Default time mode initial value is eFrames30.
```

<a id="sym-1811026"></a>

## FbxTime::SetGlobalTimeProtocol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 139 · prototype

```
void FbxTime::SetGlobalTimeProtocol(EProtocol pTimeProtocol)
```

Комментарий исходника

```
Set default time protocol.
\param pTimeProtocol Time protocol identifier.
\remarks It is meaningless to set default time protocol to \c eDefaultProtocol.
```

<a id="sym-1811027"></a>

## FbxTime::GetGlobalTimeProtocol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 145 · prototype

```
EProtocol FbxTime::GetGlobalTimeProtocol()
```

Комментарий исходника

```
Get default time protocol.
\return Currently set time protocol identifier.
\remarks Default time protocol initial value is eSMPTE.
```

<a id="sym-1811028"></a>

## FbxTime::GetFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 151 · prototype

```
double FbxTime::GetFrameRate(EMode pTimeMode)
```

Комментарий исходника

```
Get frame rate associated with time mode, in frames per second.
\param pTimeMode Time mode identifier.
\return Frame rate value.
```

<a id="sym-1811029"></a>

## FbxTime::ConvertFrameRateToTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 159 · prototype

```
EMode FbxTime::ConvertFrameRateToTimeMode(double pFrameRate,double pPrecision=0.00000001)
```

Комментарий исходника

```
Get time mode associated with frame rate.
\param pFrameRate The frame rate value.
\param pPrecision The tolerance value.
\return The corresponding time mode identifier or \c eDefaultMode if no time 
mode associated to the given frame rate is found.
```

<a id="sym-1811030"></a>

## FbxTime::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 169 · function

```
void FbxTime::Set(FbxLongLong pTime)
```

Выполняет присваивание mTime из pTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–169

```
169 Записывает в mTime значение pTime
```

<a id="sym-1811031"></a>

## FbxTime::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 174 · function

```
FbxLongLong FbxTime::Get() const
```

AST · строки 174–174

```
174 Возвращает mTime
```

<a id="sym-1811032"></a>

## FbxTime::SetMilliSeconds

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 179 · function

```
void FbxTime::SetMilliSeconds(FbxLongLong pMilliSeconds)
```

AST · строки 179–179

```
179 Записывает в mTime значение pMilliSeconds * FBXSDK_TC_MILLISECOND
```

<a id="sym-1811033"></a>

## FbxTime::GetMilliSeconds

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 184 · function

```
FbxLongLong FbxTime::GetMilliSeconds() const
```

AST · строки 184–184

```
184 Возвращает mTime / FBXSDK_TC_MILLISECOND
```

<a id="sym-1811034"></a>

## FbxTime::SetSecondDouble

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 189 · prototype

```
void FbxTime::SetSecondDouble(double pTime)
```

Комментарий исходника

```
Set time in seconds.
\param pTime Time value to set.
```

<a id="sym-1811035"></a>

## FbxTime::GetSecondDouble

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 194 · prototype

```
double FbxTime::GetSecondDouble() const
```

Комментарий исходника

```
Get time in seconds.
\return Time value.
```

<a id="sym-1811036"></a>

## FbxTime::SetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 207 · prototype

```
void FbxTime::SetTime(int pHour,int pMinute,int pSecond,int pFrame=0,int pField=0,EMode pTimeMode=eDefaultMode)
```

Комментарий исходника

```
Set time in hour/minute/second/frame/field format.
\param pHour The hours value.
\param pMinute    The minutes value.
\param pSecond    The seconds value.
\param pFrame     The frames values.
\param pField     The field value.
\param pTimeMode  Time mode identifier.
\remarks Parameters pHour, pMinute, pSecond, pFrame and pField are summed together.
For example, it is possible to set the time to 83 seconds in the following
ways: SetTime(0,1,23) or SetTime(0,0,83).
```

<a id="sym-1811037"></a>

## FbxTime::SetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 226 · prototype

```
void FbxTime::SetTime(int pHour,int pMinute,int pSecond,int pFrame,int pField,int pResidual,EMode pTimeMode)
```

Комментарий исходника

```
Set time in hour/minute/second/frame/field/residual format.
\param pHour The hours value.
\param pMinute       The minutes value.
\param pSecond       The seconds value.
\param pFrame        The frames values.
\param pField        The field value.
\param pResidual     The hundredths of frame value.
\param pTimeMode     Time mode identifier.
\remarks Parameters pHour, pMinute, pSecond, pFrame, pField and pResidual 
are summed together, just like above.
pResidual represents hundredths of frame, and won't necessarily
correspond to an exact internal value.

\remarks The time mode can't have a default value, because
        otherwise SetTime(int, int, int, int, int, int)
        would be ambiguous. Please specify DEFAULT_MODE.
```

<a id="sym-1811038"></a>

## FbxTime::GetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 239 · prototype

```
bool FbxTime::GetTime(int & pHour,int & pMinute,int & pSecond,int & pFrame,int & pField,int & pResidual,EMode pTimeMode=eDefaultMode) const
```

Комментарий исходника

```
Get time in hour/minute/second/frame/field/residual format.
\param pHour       The returned hours value.
\param pMinute     The returned minutes value.
\param pSecond     The returned seconds value.
\param pFrame      The returned frames values.
\param pField      The returned field value.
\param pResidual   The returned hundredths of frame value.
\param pTimeMode   The time mode identifier which will dictate the extraction algorithm.
\return \c true if the pTimeMode parameter is a valid identifier and thus the extraction
succeeded. If the function returns \c false, all the values are set to 0.
```

<a id="sym-1811039"></a>

## FbxTime::GetFramedTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 245 · prototype

```
FbxTime FbxTime::GetFramedTime(bool pRound=true) const
```

Комментарий исходника

```
Snaps a time value to the time value associated with the nearest frame.
\param pRound  If \c true the return value is rounded to the nearest integer.
\return        The snapped time value.
```

<a id="sym-1811040"></a>

## FbxTime::SetFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 251 · prototype

```
void FbxTime::SetFrame(FbxLongLong pFrames,EMode pTimeMode=eDefaultMode)
```

Комментарий исходника

```
Set time in frame format.
\param pFrames The number of frames.
\param pTimeMode The time mode identifier which will dictate the extraction algorithm.
```

<a id="sym-1811041"></a>

## FbxTime::SetFramePrecise

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 257 · prototype

```
void FbxTime::SetFramePrecise(FbxDouble pFrames,EMode pTimeMode=eDefaultMode)
```

Комментарий исходника

```
Set time in frame format, including fractions.
\param pFrames The number of frames in decimal value.
\param pTimeMode The time mode identifier which will dictate the extraction algorithm.
```

<a id="sym-1811042"></a>

## FbxTime::GetHourCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 262 · prototype

```
int FbxTime::GetHourCount() const
```

Комментарий исходника

```
Get number of hours in time.
\return Hours value.
```

<a id="sym-1811043"></a>

## FbxTime::GetMinuteCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 267 · prototype

```
int FbxTime::GetMinuteCount() const
```

Комментарий исходника

```
Get number of minutes in time.
\return Minutes value.
```

<a id="sym-1811044"></a>

## FbxTime::GetSecondCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 272 · prototype

```
int FbxTime::GetSecondCount() const
```

Комментарий исходника

```
Get number of seconds in time.
\return Seconds value.
```

<a id="sym-1811045"></a>

## FbxTime::GetFrameCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 278 · prototype

```
FbxLongLong FbxTime::GetFrameCount(EMode pTimeMode=eDefaultMode) const
```

Комментарий исходника

```
Get number of frames in time.
\param pTimeMode Time mode identifier.
\return Integer value representing the frame count.
```

<a id="sym-1811046"></a>

## FbxTime::GetFrameCountPrecise

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 284 · prototype

```
FbxDouble FbxTime::GetFrameCountPrecise(EMode pTimeMode=eDefaultMode) const
```

Комментарий исходника

```
Get precise number of frames in time, including fractions.
\param pTimeMode Time mode identifier.
\return Decimal value representing the frame count, including fractions.
```

<a id="sym-1811047"></a>

## FbxTime::GetFieldCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 290 · prototype

```
FbxLongLong FbxTime::GetFieldCount(EMode pTimeMode=eDefaultMode) const
```

Комментарий исходника

```
Get number of fields in time.
\param pTimeMode Time mode identifier.
\return Fields value.
```

<a id="sym-1811048"></a>

## FbxTime::GetResidual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 296 · prototype

```
int FbxTime::GetResidual(EMode pTimeMode=eDefaultMode) const
```

Комментарий исходника

```
Get residual time exceeding last full field.
\param pTimeMode Time mode identifier.
\return Residual value.
```

<a id="sym-1811049"></a>

## FbxTime::IsDropFrame

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 302 · prototype

```
bool FbxTime::IsDropFrame(EMode pTimeMode=eDefaultMode)
```

Комментарий исходника

```
Test for Drop Frame mode
\param pTimeMode Time mode identifier.
\return True if the pTimeMode is a Drop Frame mode.
```

<a id="sym-1811050"></a>

## FbxTime::GetFrameSeparator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 308 · prototype

```
char FbxTime::GetFrameSeparator(EMode pTimeMode=eDefaultMode) const
```

Комментарий исходника

```
Separator char between second and frame.
\param pTimeMode Time mode identifier.
\return ';' is returned if pTimeMode is a DropFrame mode otherwise ':'.
```

<a id="sym-1811051"></a>

## FbxTime::GetTimeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 325 · prototype

```
char * FbxTime::GetTimeString(char * pTimeString,const FbxUShort & pTimeStringSize,int pInfo=5,EMode pTimeMode=eDefaultMode,EProtocol pTimeFormat=eDefaultProtocol) const
```

Комментарий исходника

```
Get time in a human readable format.
\param pTimeString An array large enough to contain a minimum of 19 characters.
\param pTimeStringSize Size of the pTimeString buffer used with secure functions.
\param pInfo The amount of information if time protocol is \c eSMPTE:
<ul><li>1 means hours only
    <li>2 means hours and minutes
    <li>3 means hours, minutes and seconds
    <li>4 means hours, minutes, seconds and frames
    <li>5 means hours, minutes, seconds, frames and field
    <li>6 means hours, minutes, seconds, frames, field and residual value</ul>
\param pTimeMode Requested time mode.
\param pTimeFormat Requested time protocol.
\return pTimeString parameter filled with a time value or set to a empty string
if parameter pInfo is not valid.
```

<a id="sym-1811052"></a>

## FbxTime::GetTimeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 335 · prototype

```
FbxString FbxTime::GetTimeString(EElement pStart=eHours,EElement pEnd=eResidual,EMode pTimeMode=eDefaultMode,EProtocol pTimeFormat=eDefaultProtocol) const
```

Комментарий исходника

```
Get the time in a human readable format.
\param pStart The starting element type used to format the time string.
\param pEnd The last element type used to format the time string.
\param pTimeMode The time mode requested.
\param pTimeFormat The time format requested.
\return The human readable time string.
```

<a id="sym-1811053"></a>

## FbxTime::SetTimeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 349 · prototype

```
bool FbxTime::SetTimeString(const char * pTime,EMode pTimeMode=eDefaultMode,EProtocol pTimeFormat=eDefaultProtocol)
```

Комментарий исходника

```
Set time in a human readable format.
\param pTime An array of a maximum of 18 characters.
If time protocol is \c eSMPTE, pTimeString must be formatted this way:
"[hours:]minutes[:seconds[.frames[.fields]]]". Hours, minutes, seconds, 
frames and fields are parsed as integers and brackets indicate optional 
parts. 
If time protocol is \c eFRAME, pTimeString must be formatted this way:
"frames". Frames is parsed as a 64 bits integer.
\param pTimeMode   Given time mode.
\param pTimeFormat Given time protocol.
\return True if the set time string succeed, otherwise return false.
```

<a id="sym-1811054"></a>

## FbxTime::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 360 · function

```
bool FbxTime::operator ==(const FbxTime & pTime) const
```

Результат определяет оператор == для левого операнда mTime и правого операнда pTime.mTime.

AST · строки 360–360

```
360 Возвращает mTime == pTime.mTime
```

<a id="sym-1811055"></a>

## FbxTime::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 366 · function

```
bool FbxTime::operator !=(const FbxTime & pTime) const
```

Результат определяет оператор != для левого операнда mTime и правого операнда pTime.mTime.

AST · строки 366–366

```
366 Возвращает mTime != pTime.mTime
```

<a id="sym-1811056"></a>

## FbxTime::operator >=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 372 · function

```
bool FbxTime::operator >=(const FbxTime & pTime) const
```

Результат определяет оператор >= для левого операнда mTime и правого операнда pTime.mTime.

AST · строки 372–372

```
372 Возвращает mTime >= pTime.mTime
```

<a id="sym-1811057"></a>

## FbxTime::operator <=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 378 · function

```
bool FbxTime::operator <=(const FbxTime & pTime) const
```

Результат определяет оператор <= для левого операнда mTime и правого операнда pTime.mTime.

AST · строки 378–378

```
378 Возвращает mTime <= pTime.mTime
```

<a id="sym-1811058"></a>

## FbxTime::operator >

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 384 · function

```
bool FbxTime::operator >(const FbxTime & pTime) const
```

Результат определяет оператор > для левого операнда mTime и правого операнда pTime.mTime.

AST · строки 384–384

```
384 Возвращает mTime > pTime.mTime
```

<a id="sym-1811059"></a>

## FbxTime::operator <

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 390 · function

```
bool FbxTime::operator <(const FbxTime & pTime) const
```

Результат определяет оператор < для левого операнда mTime и правого операнда pTime.mTime.

AST · строки 390–390

```
390 Возвращает mTime < pTime.mTime
```

<a id="sym-1811060"></a>

## FbxTime::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 395 · function

```
FbxTime & FbxTime::operator =(const FbxTime & pTime)
```

Границы Ctags · строки 395–395

```
395 Записывает в mTime значение pTime.mTime
395 Возвращает *this
```

<a id="sym-1811061"></a>

## FbxTime::operator +=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 401 · function

```
FbxTime & FbxTime::operator +=(const FbxTime & pTime)
```

Границы Ctags · строки 401–401

```
401 Обновляет mTime операцией += с pTime.mTime
401 Возвращает *this
```

<a id="sym-1811062"></a>

## FbxTime::operator -=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 407 · function

```
FbxTime & FbxTime::operator -=(const FbxTime & pTime)
```

Границы Ctags · строки 407–407

```
407 Обновляет mTime операцией -= с pTime.mTime
407 Возвращает *this
```

<a id="sym-1811063"></a>

## FbxTime::operator +

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 413 · prototype

```
FbxTime FbxTime::operator +(const FbxTime & pTime) const
```

Комментарий исходника

```
Addition operator.
\param pTime The FbxTime to be added.
\return A temporary FbxTime after addition.
```

<a id="sym-1811064"></a>

## FbxTime::operator -

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 419 · prototype

```
FbxTime FbxTime::operator -(const FbxTime & pTime) const
```

Комментарий исходника

```
Subtraction operator.
\param pTime The FbxTime to be subtracted.
\return A temporary FbxTime after subtraction.
```

<a id="sym-1811065"></a>

## FbxTime::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 425 · prototype

```
FbxTime FbxTime::operator *(const int Mult) const
```

Комментарий исходника

```
Multiplication operator.
\param Mult Multiply this FbxTime by int Mult.
\return A temporary FbxTime after multiplication.
```

<a id="sym-1811066"></a>

## FbxTime::operator /

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 431 · prototype

```
FbxTime FbxTime::operator /(const FbxTime & pTime) const
```

Комментарий исходника

```
Division operator.
\param pTime Divide this FbxTime by pTime.
\return A temporary FbxTime after division.
```

<a id="sym-1811067"></a>

## FbxTime::operator *

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 437 · prototype

```
FbxTime FbxTime::operator *(const FbxTime & pTime) const
```

Комментарий исходника

```
Multiplication operator.
\param pTime Multiply this FbxTime by pTime.
\return A temporary FbxTime after multiplication.
```

<a id="sym-1811068"></a>

## FbxTime::GetOneFrameValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 456 · prototype

```
FbxLongLong FbxTime::GetOneFrameValue(EMode pTimeMode=eDefaultMode)
```

Комментарий исходника

```
One frame value for a specified time mode.
\param pTimeMode Time mode identifier.
\return the time code of a one frame.
```

<a id="sym-1811069"></a>

## FbxTime::InternalSetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 486 · prototype

```
void FbxTime::InternalSetTime(int pHour,int pMinute,int pSecond,FbxLongLong pFrame,int pField,EMode pTimeMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811070"></a>

## FbxTimeSeconds

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 499 · function

```
FBXSDK_DLL FbxTime FbxTimeSeconds(const FbxDouble & pTime=0.0)
```

AST · строки 499–504

```
501 Объявляет — FbxTime lTime;
502 Вызывает lTime.SetSecondDouble(pTime)
503 Возвращает lTime
```

<a id="sym-1811071"></a>

## FbxTimeSpan::FbxTimeSpan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 514 · function

```
FbxTimeSpan::FbxTimeSpan()
```

AST · строки 514–514

```
514 Пустое тело функции.
```

<a id="sym-1811072"></a>

## FbxTimeSpan::FbxTimeSpan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 520 · function

```
FbxTimeSpan::FbxTimeSpan(FbxTime pStart,FbxTime pStop)
```

AST · строки 520–520

```
520 Записывает в mStart значение pStart
520 Записывает в mStop значение pStop
```

<a id="sym-1811073"></a>

## FbxTimeSpan::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 526 · function

```
void FbxTimeSpan::Set(FbxTime pStart,FbxTime pStop)
```

AST · строки 526–526

```
526 Записывает в mStart значение pStart
526 Записывает в mStop значение pStop
```

<a id="sym-1811074"></a>

## FbxTimeSpan::SetStart

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 531 · function

```
void FbxTimeSpan::SetStart(FbxTime pStart)
```

Выполняет присваивание mStart из pStart. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–531

```
531 Записывает в mStart значение pStart
```

<a id="sym-1811075"></a>

## FbxTimeSpan::SetStop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 536 · function

```
void FbxTimeSpan::SetStop(FbxTime pStop)
```

Выполняет присваивание mStop из pStop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 536–536

```
536 Записывает в mStop значение pStop
```

<a id="sym-1811076"></a>

## FbxTimeSpan::GetStart

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 541 · function

```
FbxTime FbxTimeSpan::GetStart() const
```

AST · строки 541–541

```
541 Возвращает mStart
```

<a id="sym-1811077"></a>

## FbxTimeSpan::GetStop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 546 · function

```
FbxTime FbxTimeSpan::GetStop() const
```

AST · строки 546–546

```
546 Возвращает mStop
```

<a id="sym-1811078"></a>

## FbxTimeSpan::GetDuration

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 551 · function

```
FbxTime FbxTimeSpan::GetDuration() const
```

AST · строки 551–551

```
551 Если ( mStop > mStart )
551   Возвращает mStop - mStart
551 Иначе
551   Возвращает mStart - mStop
```

<a id="sym-1811079"></a>

## FbxTimeSpan::GetSignedDuration

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 556 · function

```
FbxTime FbxTimeSpan::GetSignedDuration() const
```

AST · строки 556–556

```
556 Возвращает mStop - mStart
```

<a id="sym-1811080"></a>

## FbxTimeSpan::GetDirection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 561 · function

```
int FbxTimeSpan::GetDirection() const
```

AST · строки 561–561

```
561 Если ( mStop >= mStart )
561   Возвращает FBXSDK_TIME_FORWARD
561 Иначе
561   Возвращает FBXSDK_TIME_BACKWARD
```

<a id="sym-1811081"></a>

## FbxTimeSpan::IsInside

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 567 · prototype

```
bool FbxTimeSpan::IsInside(FbxTime pTime) const
```

Комментарий исходника

```
Return \c true if the time is inside the timespan.
\param pTime Judge whether pTime is inside the timespan.
\return \c True if is, \c false otherwise.
```

<a id="sym-1811082"></a>

## FbxTimeSpan::Intersect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 573 · prototype

```
FbxTimeSpan FbxTimeSpan::Intersect(const FbxTimeSpan & pTime) const
```

Комментарий исходника

```
Return the intersection of the two time spans.
\param pTime 
\return The intersection of pTime and this FbxTimeSpan.
```

<a id="sym-1811083"></a>

## FbxTimeSpan::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 579 · prototype

```
bool FbxTimeSpan::operator !=(const FbxTimeSpan & pTime) const
```

Комментарий исходника

```
Inequality operator.
\param pTime FbxTimeSpan compared with this one.
\return \c True if unequal, \c false otherwise.
```

<a id="sym-1811084"></a>

## FbxTimeSpan::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 585 · prototype

```
bool FbxTimeSpan::operator ==(const FbxTimeSpan & pTime) const
```

Комментарий исходника

```
Equality operator.
\param pTime FbxTimeSpan compared with this one.
\return \c True if equal, \c false otherwise.
```

<a id="sym-1811085"></a>

## FbxTimeSpan::UnionAssignment

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 594 · prototype

```
void FbxTimeSpan::UnionAssignment(const FbxTimeSpan & pSpan,int pDirection=FBXSDK_TIME_FORWARD)
```

Комментарий исходника

```
Unite with another FbxTimeSpan
\param pSpan The FbxTimeSpan
\param pDirection FBXSDK_TIME_FORWARD or FBXSDK_TIME_BACKWARD
\remarks This function assumes both of the FbxTimeSpan objects are in the same direction.
Use FBXSDK_TIME_FORWARD when start < stop in both timespan
Use FBXSDK_TIME_BACKWARD when start > stop in both timespan
```

<a id="sym-1811086"></a>

## FbxLocalTime::FbxLocalTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 609 · prototype

```
FbxLocalTime::FbxLocalTime()
```

Вхождение вызова · строки 609–609

```
609 В теле другой функции вызывается FbxLocalTime(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1811087"></a>

## FbxGetCurrentLocalTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 620 · prototype

```
FBXSDK_DLL void FbxGetCurrentLocalTime(FbxLocalTime & pLocalTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811088"></a>

## FbxGetGlobalTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 622 · prototype

```
FBXSDK_DLL FbxTime::EMode FbxGetGlobalTimeMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811089"></a>

## FbxGetGlobalTimeModeObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 623 · prototype

```
FBXSDK_DLL FbxTimeModeObject * FbxGetGlobalTimeModeObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811090"></a>

## FbxGetGlobalTimeFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 624 · prototype

```
FBXSDK_DLL FbxTime::EProtocol FbxGetGlobalTimeFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811091"></a>

## FbxSetGlobalTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 625 · prototype

```
FBXSDK_DLL void FbxSetGlobalTimeMode(FbxTime::EMode pTimeMode,double pFrameRate=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811092"></a>

## FbxSetGlobalTimeFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 626 · prototype

```
FBXSDK_DLL void FbxSetGlobalTimeFormat(FbxTime::EProtocol pTimeFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811093"></a>

## FbxGetOldTimeModeCorrespondance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 629 · prototype

```
FBXSDK_DLL FbxTime::EOldMode FbxGetOldTimeModeCorrespondance(FbxTime::EMode pMode)
```

Комментарий исходника

```
Use those functions to keep the compatibility with old time mode since we added new time mode.
```

<a id="sym-1811094"></a>

## FbxGetTimeModeFromOldValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 630 · prototype

```
FBXSDK_DLL FbxTime::EMode FbxGetTimeModeFromOldValue(FbxTime::EOldMode pOldMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811095"></a>

## FbxGetTimeModeFromFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 633 · prototype

```
FBXSDK_DLL FbxTime::EMode FbxGetTimeModeFromFrameRate(char * pFrameRate)
```

Комментарий исходника

```
We now store the framerate instead of the time mode.
```

<a id="sym-1811096"></a>

## FbxGetControlStringList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 634 · prototype

```
FBXSDK_DLL void FbxGetControlStringList(char * pControlString,FbxTime::EProtocol pTimeFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811097"></a>

## FbxGetGlobalFrameRateString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 635 · prototype

```
FBXSDK_DLL const char * FbxGetGlobalFrameRateString(FbxTime::EMode pTimeMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811098"></a>

## FbxGetGlobalTimeModeString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 636 · prototype

```
FBXSDK_DLL const char * FbxGetGlobalTimeModeString(FbxTime::EMode pTimeMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811099"></a>

## FbxGetFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 637 · prototype

```
FBXSDK_DLL double FbxGetFrameRate(FbxTime::EMode pTimeMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811100"></a>

## FbxSelectionToTimeFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 640 · prototype

```
FBXSDK_DLL FbxTime::EProtocol FbxSelectionToTimeFormat(int pSelection)
```

Комментарий исходника

```
Time format
```

<a id="sym-1811101"></a>

## FbxSelectionToTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 641 · prototype

```
FBXSDK_DLL FbxTime::EMode FbxSelectionToTimeMode(int pSelection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811102"></a>

## FbxTimeToSelection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 642 · prototype

```
FBXSDK_DLL int FbxTimeToSelection(FbxTime::EMode pTimeMode=FbxTime::eDefaultMode,int pTimeFormat=FbxTime::eDefaultProtocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811103"></a>

## FbxGetTimeModeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 643 · prototype

```
FBXSDK_DLL const char * FbxGetTimeModeName(FbxTime::EMode pTimeMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811104"></a>

## FbxGetFrameRateStringListIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 644 · prototype

```
FBXSDK_DLL int FbxGetFrameRateStringListIndex(FbxTime::EMode pTimeMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811105"></a>

## FbxIsValidCustomFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 645 · prototype

```
FBXSDK_DLL bool FbxIsValidCustomFrameRate(double pFramerate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811106"></a>

## FbxGetNearestCustomFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtime.h, строка 646 · prototype

```
FBXSDK_DLL bool FbxGetNearestCustomFrameRate(double pFramerate,double & pNearestRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811107"></a>

## FbxTCSeconds

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 80 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSeconds(FbxLongLong pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811108"></a>

## FbxTCMinutes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 81 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCMinutes(FbxLongLong pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811109"></a>

## FbxTCHours

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 82 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCHours(FbxLongLong pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811110"></a>

## FbxTCSetRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 83 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSetRate(int pHour,int pMinute,int pSecond,FbxLongLong pFrame,FbxLongLong pPeriod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811111"></a>

## FbxTCGetRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 84 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCGetRate(FbxLongLong pTime,int & pHour,int & pMinute,int & pSecond,int & pFrame,FbxLongLong pPeriod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811112"></a>

## FbxTCSetNTSC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 85 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSetNTSC(int pHour,int pMinute,int pSecond,FbxLongLong pFrame,int pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811113"></a>

## FbxTCGetNTSC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 86 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCGetNTSC(FbxLongLong pTime,int & pHour,int & pMinute,int & pSecond,int & pFrame,int & pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811114"></a>

## FbxTCSetMNTSCnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 87 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSetMNTSCnd(int pHour,int pMinute,int pSecond,FbxLongLong pFrame,int pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811115"></a>

## FbxTCGetMNTSCnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 88 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCGetMNTSCnd(FbxLongLong pTime,int & pHour,int & pMinute,int & pSecond,int & pFrame,int & pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811116"></a>

## FbxTCSetMNTSC_2Xnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 89 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSetMNTSC_2Xnd(int pHour,int pMinute,int pSecond,FbxLongLong pFrame,int pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811117"></a>

## FbxTCGetMNTSC_2Xnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 90 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCGetMNTSC_2Xnd(FbxLongLong pTime,int & pHour,int & pMinute,int & pSecond,int & pFrame,int & pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811118"></a>

## FbxTCSetMNTSC_4Xnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 91 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSetMNTSC_4Xnd(int pHour,int pMinute,int pSecond,FbxLongLong pFrame,int pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811119"></a>

## FbxTCGetMNTSC_4Xnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 92 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCGetMNTSC_4Xnd(FbxLongLong pTime,int & pHour,int & pMinute,int & pSecond,int & pFrame,int & pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811120"></a>

## FbxTCSetMNTSC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 93 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSetMNTSC(int pHour,int pMinute,int pSecond,FbxLongLong pFrame,int pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811121"></a>

## FbxTCGetMNTSC

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 94 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCGetMNTSC(FbxLongLong pTime,int & pHour,int & pMinute,int & pSecond,int & pFrame,int & pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811122"></a>

## FbxTCSetPAL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 95 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSetPAL(int pHour,int pMinute,int pSecond,FbxLongLong pFrame,int pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811123"></a>

## FbxTCGetPAL

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 96 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCGetPAL(FbxLongLong pTime,int & pHour,int & pMinute,int & pSecond,int & pFrame,int & pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811124"></a>

## FbxTCSetFILM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 97 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSetFILM(int pHour,int pMinute,int pSecond,FbxLongLong pFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811125"></a>

## FbxTCGetFILM

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 98 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCGetFILM(FbxLongLong pTime,int & pHour,int & pMinute,int & pSecond,int & pFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811126"></a>

## FbxTCSetFILMND

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 99 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCSetFILMND(int pHour,int pMinute,int pSecond,FbxLongLong pFrame,int pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811127"></a>

## FbxTCGetFILMND

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 100 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCGetFILMND(FbxLongLong pTime,int & pHour,int & pMinute,int & pSecond,int & pFrame,int & pField)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811128"></a>

## FbxTCFromLegacy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 102 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCFromLegacy(FbxLongLong pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811129"></a>

## FbxTCToLegacy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 103 · prototype

```
FBXSDK_DLL FbxLongLong FbxTCToLegacy(FbxLongLong pTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811130"></a>

## FbxTCSetDefinition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 110 · prototype

```
FBXSDK_DLL void FbxTCSetDefinition(int pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811131"></a>

## FbxTCGetDefinition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxtimecode.h, строка 111 · prototype

```
FBXSDK_DLL int FbxTCGetDefinition()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811132"></a>

## FbxGetEnv

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 26 · prototype

```
FBXSDK_DLL FbxString FbxGetEnv(const char * pEnvVar)
```

Комментарий исходника

```
Retrieve the environment variable value.
\return A new string containing the environment variable value.
```

<a id="sym-1811133"></a>

## FbxGetApplicationDirectory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 30 · prototype

```
FBXSDK_DLL FbxString FbxGetApplicationDirectory()
```

Комментарий исходника

```
Get the application directory
\return The application directory.
```

<a id="sym-1811134"></a>

## FbxGetSystemTempPath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 35 · prototype

```
FBXSDK_DLL FbxString FbxGetSystemTempPath()
```

Комментарий исходника

```
Retrieve the system temporary folder path name.
\return A new string containing the system temporary folder path name.
```

<a id="sym-1811135"></a>

## FbxSetSystemTempPath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 43 · prototype

```
FBXSDK_DLL bool FbxSetSystemTempPath(const char * pPathUTF8)
```

Комментарий исходника

```
Override the system temporary folder path name.
\param pPathUTF8 The system temporary folder to use for override.
\return True if the system temporary folder path has been set and False otherwise.
\remark The system temporary folder is limited to _MAX_PATH characters. Trying to set
a longer value will fail and the current system temporary folder path is left unchanged.
```

<a id="sym-1811136"></a>

## FbxGetCurrentWorkPath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 47 · prototype

```
FBXSDK_DLL FbxString FbxGetCurrentWorkPath()
```

Комментарий исходника

```
Retrieve the working directory of the system in UTF8 format.
\return A string that contain the current working directory of the system.
```

<a id="sym-1811137"></a>

## FbxSetCurrentWorkPath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 50 · prototype

```
FBXSDK_DLL void FbxSetCurrentWorkPath(const char * pPath_UTF8)
```

Комментарий исходника

```
Change the working directory of the system.
```

<a id="sym-1811138"></a>

## FbxPathUtils::Bind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 62 · prototype

```
FbxString FbxPathUtils::Bind(const char * pRootPath,const char * pFilePath,bool pCleanPath=true)
```

Комментарий исходника

```
Bind together a root path with a file path.
\param pRootPath The root path that will get binded to the file path.
\param pFilePath The file path to bind to the root path.
\param pCleanPath If true, the resulting path will be cleaned via FbxPathUtils::Clean().
\return Both paths binded together forming a new file path.
\remark If the file path is already a full valid path, pFilePath is returned.
```

<a id="sym-1811139"></a>

## FbxPathUtils::GetFolderName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 68 · prototype

```
FbxString FbxPathUtils::GetFolderName(const char * pFilePath)
```

Комментарий исходника

```
Extract the folder name from the given file path.
\param pFilePath The given file path.
\return The folder name. If there isn't any '\\' or '/' in  the given file path, it will return pFilePath.
```

<a id="sym-1811140"></a>

## FbxPathUtils::GetFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 76 · prototype

```
FbxString FbxPathUtils::GetFileName(const char * pFilePath,bool pWithExtension=true)
```

Комментарий исходника

```
Extract file name from the given file path.
\param pFilePath The given file path.
\param pWithExtension Decide the file name with extension or without extension.
If it is true, return the file name with extension;
if it is false, return the file name without extension.
```

<a id="sym-1811141"></a>

## FbxPathUtils::GetExtensionName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 83 · prototype

```
FbxString FbxPathUtils::GetExtensionName(const char * pFilePath)
```

Комментарий исходника

```
Extract the file extension in the given file path.
\param pFilePath The file path to extract the extension.
\return The file extension without the '.' character.
\remark Return empty string if the file path doesn't contain a valid extension.
```

<a id="sym-1811142"></a>

## FbxPathUtils::ChangeExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 91 · prototype

```
FbxString FbxPathUtils::ChangeExtension(const char * pFilePath,const char * pExtension)
```

Комментарий исходника

```
Change or append a file extension to the specified file path.
\param pFilePath The file path to change the file extension
\param pExtension The extension to change or append to the file path.
\return The file path with the file extension changed/added.
\remark If the file path doesn't end with a valid file name, pFilePath is returned.
```

<a id="sym-1811143"></a>

## FbxPathUtils::IsRelative

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 94 · prototype

```
bool FbxPathUtils::IsRelative(const char * pPath)
```

Комментарий исходника

```
! Test if the given path is relative path, if it is return true.
```

<a id="sym-1811144"></a>

## FbxPathUtils::GetRelativePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 102 · prototype

```
FbxString FbxPathUtils::GetRelativePath(const char * pRootPath,const char * pNewPath)
```

Комментарий исходника

```
Get the given new path's relative path to the given root path.
\param pRootPath The given root path
\param pNewPath The given new path. If it is only file name, the default directory is work directory.
\return The relative path.
\remarks If the given two paths have the same drive, the function will turn  '\\' in the relative path to  '/'.
```

<a id="sym-1811145"></a>

## FbxPathUtils::GetRelativeFilePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 105 · prototype

```
FbxString FbxPathUtils::GetRelativeFilePath(const char * pRootPath,const char * pNewFilePath)
```

Комментарий исходника

```
! Get the given new path's relative path to the given root path.
```

<a id="sym-1811146"></a>

## FbxPathUtils::Resolve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 110 · prototype

```
FbxString FbxPathUtils::Resolve(const char * pRelPath)
```

Комментарий исходника

```
Get the full path of given path (if the given path is relative path,
it will take current directory as default root path.)
```

<a id="sym-1811147"></a>

## FbxPathUtils::Clean

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 113 · prototype

```
FbxString FbxPathUtils::Clean(const char * pPath)
```

Комментарий исходника

```
! Clean the redundant and useless denotations in given path name.
```

<a id="sym-1811148"></a>

## FbxPathUtils::GenerateFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 120 · prototype

```
FbxString FbxPathUtils::GenerateFileName(const char * pFolder,const char * pPrefix)
```

Комментарий исходника

```
Generate full safe file path name you can use to create new file.
\param pFolder The folder where the file name should be attempted to be created.
\param pPrefix The prefix of generated file name.
\return A valid file path that can safely be used to create a new file.
```

<a id="sym-1811149"></a>

## FbxPathUtils::Exist

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 126 · prototype

```
bool FbxPathUtils::Exist(const char * pFolderPathUTF8)
```

Комментарий исходника

```
Verify if the specified folder path exist.
\param pFolderPathUTF8 The folder path to test its existance.
\return True if the folder path exist, false otherwise.
\remark This function work for relative paths. It will search from the current work path.
```

<a id="sym-1811150"></a>

## FbxPathUtils::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 132 · prototype

```
bool FbxPathUtils::Create(const char * pFolderPathUTF8)
```

Комментарий исходника

```
Create the specified folder path if it doesn't exist.
\param pFolderPathUTF8 The folder path to create, in UTF8 encoding.
\return True if folder path already exist, or if it was successfully created, false otherwise.
\remark This function will create multiple folders if needed, and it also work for relative paths.
```

<a id="sym-1811151"></a>

## FbxPathUtils::Delete

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 138 · prototype

```
bool FbxPathUtils::Delete(const char * pFolderPathUTF8)
```

Комментарий исходника

```
Delete the specified folder path and all its content recursively.
\param pFolderPathUTF8 The folder path to delete, in UTF8 encoding.
\return True if folder path was successfully deleted, false otherwise.
\remark This function work for relative paths. It will search from the current work path.
```

<a id="sym-1811152"></a>

## FbxPathUtils::IsEmpty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 144 · prototype

```
bool FbxPathUtils::IsEmpty(const char * pFolderPath_UTF8)
```

Комментарий исходника

```
Verify if the folder contains items or not.
\param pFolderPath_UTF8 The folder path to test if it contains items.
\return True if the folder contain any kind of entry type.
```

<a id="sym-1811153"></a>

## FbxStatusGlobal::GetRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 153 · function

```
FbxStatus & FbxStatusGlobal::GetRef()
```

Границы Ctags · строки 153–160

```
155 Если ( !mStatusPtr )
157   Записывает в mStatusPtr значение FbxNew<FbxStatus>()
159 Возвращает *mStatusPtr
```

<a id="sym-1811154"></a>

## FbxStatusGlobal::FbxStatusGlobal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 163 · function

```
FbxStatusGlobal::FbxStatusGlobal()
```

Выполняет присваивание mStatusPtr из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в mStatusPtr значение NULL
```

<a id="sym-1811155"></a>

## FbxStatusGlobal::~FbxStatusGlobal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/base/fbxutils.h, строка 164 · function

```
FbxStatusGlobal::~FbxStatusGlobal()
```

AST · строки 164–164

```
164 Вызывает FbxDelete<FbxStatus>(mStatusPtr)
```

<a id="sym-1811156"></a>

## FbxClassId::FbxClassId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 43 · prototype

```
FbxClassId::FbxClassId()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1811157"></a>

## FbxClassId::FbxClassId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 51 · prototype

```
FbxClassId::FbxClassId(const char * pClassName,const FbxClassId & pParentClassId,FbxObjectCreateProc pConstructor=0,const char * pFBXType=NULL,const char * pFBXSubType=NULL)
```

Комментарий исходника

```
Advanced constructor were we can specify the general parameters for this ClassId.
\param pClassName The name of the class represented.
\param pParentClassId The parent ClassId of this class.
\param pConstructor A function pointer to a construction method for this ClassId.
\param pFBXType The FBX file Object Type string associated to this class.
\param pFBXSubType The FBX file Object Sub Type string associated to this class.
```

<a id="sym-1811158"></a>

## FbxClassId::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 54 · prototype

```
void FbxClassId::Destroy()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1811159"></a>

## FbxClassId::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 58 · prototype

```
const char * FbxClassId::GetName() const
```

Комментарий исходника

```
Retrieve the class name.
\return The class identification string name.
```

<a id="sym-1811160"></a>

## FbxClassId::GetParent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 62 · prototype

```
FbxClassId FbxClassId::GetParent() const
```

Комментарий исходника

```
Retrieve the parent ClassId.
\return The parent ClassId.
```

<a id="sym-1811161"></a>

## FbxClassId::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 69 · prototype

```
FbxObject * FbxClassId::Create(FbxManager & pManager,const char * pName,const FbxObject * pFrom)
```

Комментарий исходника

```
Create an instance of this class.
\param pManager The FBX SDK Manager to be used to instantiate this object. This allow the object to use the same memory manager as the provided manager.
\param pName The name to assign to this new object instance.
\param pFrom An object to clone if it matches the same ClassId. This is an optional parameter.
\return The newly created instance of this class.
```

<a id="sym-1811162"></a>

## FbxClassId::Override

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 74 · prototype

```
bool FbxClassId::Override(FbxObjectCreateProc pConstructor)
```

Комментарий исходника

```
Override the function pointer method to construct this object.
\param pConstructor A newly defined function pointer to a construction method to replace the existing one.
\return True if the operation was successful.
```

<a id="sym-1811163"></a>

## FbxClassId::Is

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 80 · prototype

```
bool FbxClassId::Is(const FbxClassId & pId) const
```

Комментарий исходника

```
Test if this class is a hierarchical children of the specified class type. This is the standard method to differentiate object classes.
\param pId The class type to test against self.
\return True if the object is a hierarchical children of the type specified.
\remark This function will perform a complete search until it reaches the top level class, but it will stop as soon as one ClassId matches the test.
```

<a id="sym-1811164"></a>

## FbxClassId::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 86 · prototype

```
bool FbxClassId::operator ==(const FbxClassId & pClassId) const
```

Комментарий исходника

```
Equivalence operator.
\param pClassId The class type to test against self.
\return \c true if the ClassId is exactly the same, \c false otherwise.
\remark This function only perform direct equality test, and doesn't test hierarchic children.
```

<a id="sym-1811165"></a>

## FbxClassId::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 92 · prototype

```
bool FbxClassId::operator !=(const FbxClassId & pClassId) const
```

Комментарий исходника

```
Inequivalence operator.
\param pClassId The class type to test against self.
\return \c true if the ClassId is not the same, \c false otherwise.
\remark This function only perform direct inequality test, and doesn't test hierarchic children.
```

<a id="sym-1811166"></a>

## FbxClassId::GetFbxFileTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 97 · prototype

```
const char * FbxClassId::GetFbxFileTypeName(bool pAskParent=false) const
```

Комментарий исходника

```
Retrieve the FBX file Object Type string associated to this class.
\param pAskParent If \c true, retrieve the parent ClassId, but only if self ClassId is not valid.
\return The FBX file Object Type string associated to this class.
```

<a id="sym-1811167"></a>

## FbxClassId::GetFbxFileSubTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 101 · prototype

```
const char * FbxClassId::GetFbxFileSubTypeName() const
```

Комментарий исходника

```
Retrieve the FBX file Object Sub Type string associated to this class.
\return The FBX file Object Sub Type string associated to this class.
```

<a id="sym-1811168"></a>

## FbxClassId::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 105 · function

```
bool FbxClassId::IsValid() const
```

Выбирает возвращаемое выражение по условию mClassInfo. При истинном условии вычисляется true, при ложном — false.

AST · строки 105–105

```
105 Возвращает mClassInfo ? true : false
```

<a id="sym-1811169"></a>

## FbxClassId::SetObjectTypePrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 111 · prototype

```
void FbxClassId::SetObjectTypePrefix(const char * pObjectTypePrefix)
```

Комментарий исходника

```
Set the Object Type Prefix string associated to this class. This will change the "ObjectTypePrefix::" found in front
of object name in the FBX file. This is useful to differentiate objects by their name without using the Object Type or
Sub Type strings in the file.
\param pObjectTypePrefix The Object Type prefix string.
```

<a id="sym-1811170"></a>

## FbxClassId::GetObjectTypePrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 115 · prototype

```
const char * FbxClassId::GetObjectTypePrefix()
```

Комментарий исходника

```
Retrieve the Object Type Prefix string associated to this class.
\return The Object Type Prefix string.
```

<a id="sym-1811171"></a>

## FbxClassId::GetRootClassDefaultPropertyHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 120 · prototype

```
FbxPropertyHandle * FbxClassId::GetRootClassDefaultPropertyHandle()
```

Комментарий исходника

```
Retrieve the root property handle of this class. This is useful to access the default property hierarchy for this
class. This allow users to retrieve information such as the default value for all properties of this class.
\return The root property handle for this class.
```

<a id="sym-1811172"></a>

## FbxClassId::ClassInstanceIncRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 124 · prototype

```
int FbxClassId::ClassInstanceIncRef()
```

Комментарий исходника

```
Increase the instance reference count for this class type.
\return the new count of reference to this class after increment.
```

<a id="sym-1811173"></a>

## FbxClassId::ClassInstanceDecRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 128 · prototype

```
int FbxClassId::ClassInstanceDecRef()
```

Комментарий исходника

```
Decrease the instance reference count for this class type.
\return the new count of reference to this class after decrement.
```

<a id="sym-1811174"></a>

## FbxClassId::GetInstanceRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 132 · prototype

```
int FbxClassId::GetInstanceRef()
```

Комментарий исходника

```
Retrieve the instance reference count for this class type.
\return The reference count of this class type.
```

<a id="sym-1811175"></a>

## FbxClassId::GetClassIdInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 138 · function

```
FbxClassIdInfo * FbxClassId::GetClassIdInfo()
```

AST · строки 138–138

```
138 Возвращает mClassInfo
```

<a id="sym-1811176"></a>

## FbxClassId::GetClassIdInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 139 · function

```
const FbxClassIdInfo * FbxClassId::GetClassIdInfo() const
```

AST · строки 139–139

```
139 Возвращает mClassInfo
```

<a id="sym-1811177"></a>

## FbxClassId::FbxClassId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 142 · prototype

```
FbxClassId::FbxClassId(FbxClassIdInfo * mClassInfo)
```

Вхождение вызова · строки 142–142

```
142 В теле другой функции вызывается FbxClassId(FbxClassIdInfo* mClassInfo). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1811178"></a>

## FbxClassId::SetFbxFileTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 144 · prototype

```
bool FbxClassId::SetFbxFileTypeName(const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811179"></a>

## FbxClassId::SetFbxFileSubTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 145 · prototype

```
bool FbxClassId::SetFbxFileSubTypeName(const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811180"></a>

## FbxClassIdCompare::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxclassid.h, строка 156 · function

```
int FbxClassIdCompare::operator ()(const FbxClassId & pKeyA,const FbxClassId & pKeyB) const
```

AST · строки 156–161

```
158 Объявляет — const FbxClassIdInfo* lKeyA = pKeyA.GetClassIdInfo();
159 Объявляет — const FbxClassIdInfo* lKeyB = pKeyB.GetClassIdInfo();
160 Возвращает lKeyA < lKeyB ? -1 : (lKeyA > lKeyB ? 1 : 0)
```

<a id="sym-1811181"></a>

## FbxConnectionPoint::FbxConnectionPoint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 105 · prototype

```
FbxConnectionPoint::FbxConnectionPoint(void * pData=0)
```

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1811182"></a>

## FbxConnectionPoint::~FbxConnectionPoint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 106 · prototype

```
FbxConnectionPoint::~FbxConnectionPoint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811183"></a>

## FbxConnectionPoint::SetFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 108 · prototype

```
void FbxConnectionPoint::SetFilter(FbxConnectionPointFilter * pConnectFilter,EType pType=eStandard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811184"></a>

## FbxConnectionPoint::InternalClear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 109 · prototype

```
void FbxConnectionPoint::InternalClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811185"></a>

## FbxConnectionPoint::WipeConnectionList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 112 · prototype

```
void FbxConnectionPoint::WipeConnectionList()
```

Комментарий исходника

```
! Clear the ConnectList without any regards to what is connected
```

<a id="sym-1811186"></a>

## FbxConnectionPoint::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 113 · prototype

```
void FbxConnectionPoint::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811187"></a>

## FbxConnectionPoint::SubConnectRemoveAll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 114 · prototype

```
void FbxConnectionPoint::SubConnectRemoveAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811188"></a>

## FbxConnectionPoint::GetSubOwnerConnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 116 · function

```
FbxConnectionPoint * FbxConnectionPoint::GetSubOwnerConnect()
```

AST · строки 116–116

```
116 Возвращает GetConnectType() == eSubConnection ? mOwner : NULL
```

<a id="sym-1811189"></a>

## FbxConnectionPoint::GetFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 117 · function

```
FbxConnectionPointFilter * FbxConnectionPoint::GetFilter()
```

AST · строки 117–117

```
117 Возвращает mFilter
```

<a id="sym-1811190"></a>

## FbxConnectionPoint::IsInReplace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 119 · prototype

```
bool FbxConnectionPoint::IsInReplace(FbxConnectionPoint * p1,FbxConnectionPoint * p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811191"></a>

## FbxConnectionPoint::SetConnectType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 121 · function

```
void FbxConnectionPoint::SetConnectType(EType pType)
```

AST · строки 121–121

```
121 Записывает в mFlags значение (mFlags & ~eTypeMask) | pType
```

<a id="sym-1811192"></a>

## FbxConnectionPoint::GetConnectType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 122 · function

```
EType FbxConnectionPoint::GetConnectType()
```

Возвращает результат EType с аргументами mFlags & eTypeMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает EType(mFlags & eTypeMask)
```

<a id="sym-1811193"></a>

## FbxConnectionPoint::SetDirection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 123 · function

```
void FbxConnectionPoint::SetDirection(int pDirections)
```

AST · строки 123–123

```
123 Записывает в mFlags значение (mFlags & ~eDirMask) | pDirections
```

<a id="sym-1811194"></a>

## FbxConnectionPoint::GetDirection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 124 · function

```
EDirection FbxConnectionPoint::GetDirection()
```

Возвращает результат EDirection с аргументами mFlags & eDirMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает EDirection(mFlags & eDirMask)
```

<a id="sym-1811195"></a>

## FbxConnectionPoint::SetAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 125 · function

```
void FbxConnectionPoint::SetAttribute(int pAttributes)
```

AST · строки 125–125

```
125 Записывает в mFlags значение (mFlags & ~eAttributeMask) | pAttributes
```

<a id="sym-1811196"></a>

## FbxConnectionPoint::GetAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 126 · function

```
EAttribute FbxConnectionPoint::GetAttribute()
```

Возвращает результат EAttribute с аргументами mFlags & eAttributeMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает EAttribute(mFlags & eAttributeMask)
```

<a id="sym-1811197"></a>

## FbxConnectionPoint::SetAllocatedFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 127 · function

```
void FbxConnectionPoint::SetAllocatedFlag(bool pBool)
```

AST · строки 127–127

```
127 Записывает в mFlags значение ( pBool ) ? mFlags | eAllocated : mFlags & ~eAllocFlagMask
```

<a id="sym-1811198"></a>

## FbxConnectionPoint::GetAllocatedFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 128 · function

```
bool FbxConnectionPoint::GetAllocatedFlag()
```

AST · строки 128–128

```
128 Возвращает ( mFlags & eAllocFlagMask ) ? true : false
```

<a id="sym-1811199"></a>

## FbxConnectionPoint::SetCleanedFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 129 · function

```
void FbxConnectionPoint::SetCleanedFlag(bool pBool)
```

AST · строки 129–129

```
129 Записывает в mFlags значение ( pBool ) ? mFlags | eCleaned : mFlags & ~eCleanedFlagMask
```

<a id="sym-1811200"></a>

## FbxConnectionPoint::GetCleanedFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 130 · function

```
bool FbxConnectionPoint::GetCleanedFlag()
```

AST · строки 130–130

```
130 Возвращает ( mFlags & eCleanedFlagMask ) ? true : false
```

<a id="sym-1811201"></a>

## FbxConnectionPoint::IsValidSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 132 · prototype

```
bool FbxConnectionPoint::IsValidSrc(FbxConnectionPoint * pConnect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811202"></a>

## FbxConnectionPoint::IsValidDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 133 · prototype

```
bool FbxConnectionPoint::IsValidDst(FbxConnectionPoint * pConnect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811203"></a>

## FbxConnectionPoint::IsValidSrcConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 134 · prototype

```
bool FbxConnectionPoint::IsValidSrcConnection(FbxConnectionPoint * pConnect,FbxConnection::EType pConnectionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811204"></a>

## FbxConnectionPoint::IsValidDstConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 135 · prototype

```
bool FbxConnectionPoint::IsValidDstConnection(FbxConnectionPoint * pConnect,FbxConnection::EType pConnectionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811205"></a>

## FbxConnectionPoint::RequestValidSrcConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 136 · prototype

```
bool FbxConnectionPoint::RequestValidSrcConnection(FbxConnectionPoint * pConnect,FbxConnection::EType pConnectionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811206"></a>

## FbxConnectionPoint::RequestValidDstConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 137 · prototype

```
bool FbxConnectionPoint::RequestValidDstConnection(FbxConnectionPoint * pConnect,FbxConnection::EType pConnectionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811207"></a>

## FbxConnectionPoint::ConnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 139 · prototype

```
bool FbxConnectionPoint::ConnectSrc(FbxConnectionPoint * pSrc,FbxConnection::EType pConnectionType=FbxConnection::eNone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811208"></a>

## FbxConnectionPoint::ConnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 140 · prototype

```
bool FbxConnectionPoint::ConnectDst(FbxConnectionPoint * pDst,FbxConnection::EType pConnectionType=FbxConnection::eNone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811209"></a>

## FbxConnectionPoint::ConnectSrcAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 141 · prototype

```
bool FbxConnectionPoint::ConnectSrcAt(int pDst_SrcIndex,FbxConnectionPoint * pSrc,FbxConnection::EType pConnectionType=FbxConnection::eNone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811210"></a>

## FbxConnectionPoint::ConnectDstAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 142 · prototype

```
bool FbxConnectionPoint::ConnectDstAt(int pSrc_DstIndex,FbxConnectionPoint * pDst,FbxConnection::EType pConnectionType=FbxConnection::eNone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811211"></a>

## FbxConnectionPoint::ConnectConnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 143 · prototype

```
bool FbxConnectionPoint::ConnectConnect(FbxConnectionPoint * pSrc,FbxConnectionPoint * pDst,FbxConnection::EType pConnectionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811212"></a>

## FbxConnectionPoint::ConnectAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 144 · prototype

```
bool FbxConnectionPoint::ConnectAt(FbxConnectionPoint * pSrc,int pSrc_DstIndex,FbxConnectionPoint * pDst,int pDst_SrcIndex,FbxConnection::EType pConnectionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811213"></a>

## FbxConnectionPoint::DisconnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 146 · prototype

```
bool FbxConnectionPoint::DisconnectDst(FbxConnectionPoint * pSrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811214"></a>

## FbxConnectionPoint::DisconnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 147 · prototype

```
bool FbxConnectionPoint::DisconnectSrc(FbxConnectionPoint * pSrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811215"></a>

## FbxConnectionPoint::DisconnectAllSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 148 · prototype

```
void FbxConnectionPoint::DisconnectAllSrc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811216"></a>

## FbxConnectionPoint::DisconnectAllDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 149 · prototype

```
void FbxConnectionPoint::DisconnectAllDst()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811217"></a>

## FbxConnectionPoint::DisconnectConnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 150 · prototype

```
bool FbxConnectionPoint::DisconnectConnect(FbxConnectionPoint * pSrc,FbxConnectionPoint * pDst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811218"></a>

## FbxConnectionPoint::DisconnectDstAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 151 · prototype

```
bool FbxConnectionPoint::DisconnectDstAt(int pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811219"></a>

## FbxConnectionPoint::DisconnectSrcAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 152 · prototype

```
bool FbxConnectionPoint::DisconnectSrcAt(int pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811220"></a>

## FbxConnectionPoint::ReplaceInDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 154 · prototype

```
bool FbxConnectionPoint::ReplaceInDst(FbxConnectionPoint * pDstOld,FbxConnectionPoint * pDstNew,int pIndexInNew)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811221"></a>

## FbxConnectionPoint::ReplaceInSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 155 · prototype

```
bool FbxConnectionPoint::ReplaceInSrc(FbxConnectionPoint * pSrcOld,FbxConnectionPoint * pSrcNew,int pIndexInNew)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811222"></a>

## FbxConnectionPoint::ReplaceDstAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 156 · prototype

```
bool FbxConnectionPoint::ReplaceDstAt(int pIndex,FbxConnectionPoint * pDst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811223"></a>

## FbxConnectionPoint::ReplaceSrcAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 157 · prototype

```
bool FbxConnectionPoint::ReplaceSrcAt(int pIndex,FbxConnectionPoint * pSrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811224"></a>

## FbxConnectionPoint::SwapSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 158 · prototype

```
bool FbxConnectionPoint::SwapSrc(int pIndexA,int pIndexB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811225"></a>

## FbxConnectionPoint::MoveSrcAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 166 · prototype

```
bool FbxConnectionPoint::MoveSrcAt(int pIndex,int pAtIndex)
```

Комментарий исходника

```
Change the position of a source Connect.
\param pIndex	Position of the Connect to move.
\param pAtIndex	Position where to move the Connect.
\return			\c True if the Connect was moved.
\remarks After the move, the Connect will be precisely at position pAtIndex.
```

<a id="sym-1811226"></a>

## FbxConnectionPoint::MoveSrcAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 174 · prototype

```
bool FbxConnectionPoint::MoveSrcAt(FbxConnectionPoint * pSrc,FbxConnectionPoint * pAtSrc)
```

Комментарий исходника

```
Change the position of a source Connect.
\param pSrc		Connect to move.
\param pAtSrc	Connect at which position to move.
\return			\c True if the Connect was moved.
\remarks After the move, the Connect will be precisely at the position where pAtSrc was before the move.
```

<a id="sym-1811227"></a>

## FbxConnectionPoint::IsConnectedSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 177 · prototype

```
bool FbxConnectionPoint::IsConnectedSrc(FbxConnectionPoint *)
```

Комментарий исходника

```
Access services
```

<a id="sym-1811228"></a>

## FbxConnectionPoint::IsConnectedDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 178 · prototype

```
bool FbxConnectionPoint::IsConnectedDst(FbxConnectionPoint *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811229"></a>

## FbxConnectionPoint::IsConnected

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 179 · function

```
bool FbxConnectionPoint::IsConnected(FbxConnectionPoint * pConnect)
```

AST · строки 179–179

```
179 Возвращает IsConnectedSrc(pConnect) || IsConnectedDst(pConnect)
```

<a id="sym-1811230"></a>

## FbxConnectionPoint::GetSrcCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 181 · function

```
int FbxConnectionPoint::GetSrcCount() const
```

Возвращает результат mConnectionList.GetSrcCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает mConnectionList.GetSrcCount()
```

<a id="sym-1811231"></a>

## FbxConnectionPoint::GetSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 182 · function

```
FbxConnectionPoint * FbxConnectionPoint::GetSrc(int pIndex) const
```

Возвращает результат mConnectionList.GetSrc с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает mConnectionList.GetSrc(pIndex)
```

<a id="sym-1811232"></a>

## FbxConnectionPoint::GetSrcType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 183 · function

```
FbxConnection::EType FbxConnectionPoint::GetSrcType(int pIndex) const
```

Возвращает результат mConnectionList.GetSrcType с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает mConnectionList.GetSrcType(pIndex)
```

<a id="sym-1811233"></a>

## FbxConnectionPoint::GetDstCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 184 · function

```
int FbxConnectionPoint::GetDstCount() const
```

Возвращает результат mConnectionList.GetDstCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает mConnectionList.GetDstCount()
```

<a id="sym-1811234"></a>

## FbxConnectionPoint::GetDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 185 · function

```
FbxConnectionPoint * FbxConnectionPoint::GetDst(int pIndex) const
```

Возвращает результат mConnectionList.GetDst с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает mConnectionList.GetDst(pIndex)
```

<a id="sym-1811235"></a>

## FbxConnectionPoint::GetDstType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 186 · function

```
FbxConnection::EType FbxConnectionPoint::GetDstType(int pIndex) const
```

Возвращает результат mConnectionList.GetDstType с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает mConnectionList.GetDstType(pIndex)
```

<a id="sym-1811236"></a>

## FbxConnectionPoint::FindSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 188 · function

```
int FbxConnectionPoint::FindSrc(FbxConnectionPoint * pConnect)
```

Возвращает результат mConnectionList.FindSrc с аргументами pConnect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает mConnectionList.FindSrc(pConnect)
```

<a id="sym-1811237"></a>

## FbxConnectionPoint::FindDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 189 · function

```
int FbxConnectionPoint::FindDst(FbxConnectionPoint * pConnect)
```

Возвращает результат mConnectionList.FindDst с аргументами pConnect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает mConnectionList.FindDst(pConnect)
```

<a id="sym-1811238"></a>

## FbxConnectionPoint::GetSrcCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 192 · function

```
int FbxConnectionPoint::GetSrcCount(FbxConnectionPointFilter * pFilter)
```

AST · строки 192–192

```
192 Возвращает (pFilter) ? SubConnectGetOrCreate(pFilter)->GetSrcCount() : GetSrcCount()
```

<a id="sym-1811239"></a>

## FbxConnectionPoint::GetSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 193 · function

```
FbxConnectionPoint * FbxConnectionPoint::GetSrc(int pIndex,FbxConnectionPointFilter * pFilter)
```

AST · строки 193–193

```
193 Возвращает (pFilter) ? SubConnectGetOrCreate(pFilter)->GetSrc(pIndex) : GetSrc(pIndex)
```

<a id="sym-1811240"></a>

## FbxConnectionPoint::GetSrcType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 194 · function

```
FbxConnection::EType FbxConnectionPoint::GetSrcType(int pIndex,FbxConnectionPointFilter * pFilter)
```

AST · строки 194–194

```
194 Возвращает (pFilter) ? SubConnectGetOrCreate(pFilter)->GetSrcType(pIndex) : GetSrcType(pIndex)
```

<a id="sym-1811241"></a>

## FbxConnectionPoint::GetDstCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 195 · function

```
int FbxConnectionPoint::GetDstCount(FbxConnectionPointFilter * pFilter)
```

AST · строки 195–195

```
195 Возвращает (pFilter) ? SubConnectGetOrCreate(pFilter)->GetDstCount() : GetDstCount()
```

<a id="sym-1811242"></a>

## FbxConnectionPoint::GetDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 196 · function

```
FbxConnectionPoint * FbxConnectionPoint::GetDst(int pIndex,FbxConnectionPointFilter * pFilter)
```

AST · строки 196–196

```
196 Возвращает (pFilter) ? SubConnectGetOrCreate(pFilter)->GetDst(pIndex): GetDst(pIndex)
```

<a id="sym-1811243"></a>

## FbxConnectionPoint::GetDstType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 197 · function

```
FbxConnection::EType FbxConnectionPoint::GetDstType(int pIndex,FbxConnectionPointFilter * pFilter)
```

AST · строки 197–197

```
197 Возвращает (pFilter) ? SubConnectGetOrCreate(pFilter)->GetDstType(pIndex) : GetDstType(pIndex)
```

<a id="sym-1811244"></a>

## FbxConnectionPoint::GetData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 199 · function

```
void * FbxConnectionPoint::GetData()
```

AST · строки 199–199

```
199 Возвращает mData
```

<a id="sym-1811245"></a>

## FbxConnectionPoint::ConnectionList::ConnectionList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 209 · prototype

```
FbxConnectionPoint::ConnectionList::ConnectionList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811246"></a>

## FbxConnectionPoint::ConnectionList::~ConnectionList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 210 · prototype

```
FbxConnectionPoint::ConnectionList::~ConnectionList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811247"></a>

## FbxConnectionPoint::ConnectionList::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 212 · prototype

```
void FbxConnectionPoint::ConnectionList::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811248"></a>

## FbxConnectionPoint::ConnectionList::InsertSrcAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 214 · prototype

```
void FbxConnectionPoint::ConnectionList::InsertSrcAt(int pIndex,FbxConnectionPoint * pConnect,FbxConnection::EType pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811249"></a>

## FbxConnectionPoint::ConnectionList::AddSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 215 · prototype

```
void FbxConnectionPoint::ConnectionList::AddSrc(FbxConnectionPoint * pConnect,FbxConnection::EType pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811250"></a>

## FbxConnectionPoint::ConnectionList::RemoveSrcAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 216 · prototype

```
void FbxConnectionPoint::ConnectionList::RemoveSrcAt(int pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811251"></a>

## FbxConnectionPoint::ConnectionList::FindSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 217 · prototype

```
int FbxConnectionPoint::ConnectionList::FindSrc(FbxConnectionPoint * pConnect) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811252"></a>

## FbxConnectionPoint::ConnectionList::GetSrcCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 218 · prototype

```
int FbxConnectionPoint::ConnectionList::GetSrcCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811253"></a>

## FbxConnectionPoint::ConnectionList::GetSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 219 · prototype

```
FbxConnectionPoint * FbxConnectionPoint::ConnectionList::GetSrc(int pIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811254"></a>

## FbxConnectionPoint::ConnectionList::GetSrcType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 220 · prototype

```
FbxConnection::EType FbxConnectionPoint::ConnectionList::GetSrcType(int pIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811255"></a>

## FbxConnectionPoint::ConnectionList::InsertDstAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 222 · prototype

```
void FbxConnectionPoint::ConnectionList::InsertDstAt(int pIndex,FbxConnectionPoint * pConnect,FbxConnection::EType pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811256"></a>

## FbxConnectionPoint::ConnectionList::AddDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 223 · prototype

```
void FbxConnectionPoint::ConnectionList::AddDst(FbxConnectionPoint * pConnect,FbxConnection::EType pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811257"></a>

## FbxConnectionPoint::ConnectionList::RemoveDstAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 224 · prototype

```
void FbxConnectionPoint::ConnectionList::RemoveDstAt(int pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811258"></a>

## FbxConnectionPoint::ConnectionList::FindDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 225 · prototype

```
int FbxConnectionPoint::ConnectionList::FindDst(FbxConnectionPoint * pConnect) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811259"></a>

## FbxConnectionPoint::ConnectionList::GetDstCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 226 · prototype

```
int FbxConnectionPoint::ConnectionList::GetDstCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811260"></a>

## FbxConnectionPoint::ConnectionList::GetDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 227 · prototype

```
FbxConnectionPoint * FbxConnectionPoint::ConnectionList::GetDst(int pIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811261"></a>

## FbxConnectionPoint::ConnectionList::GetDstType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 228 · prototype

```
FbxConnection::EType FbxConnectionPoint::ConnectionList::GetDstType(int pIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811262"></a>

## FbxConnectionPoint::ConnectionList::Connection::Connection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 232 · function

```
FbxConnectionPoint::ConnectionList::Connection::Connection(FbxConnectionPoint * pPoint,FbxConnection::EType pType)
```

AST · строки 232–232

```
232 Инициализирует — : mPoint(pPoint), mType(pType)
232 Пустое тело функции.
```

<a id="sym-1811263"></a>

## FbxConnectionPoint::SubConnectAdd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 239 · prototype

```
void FbxConnectionPoint::SubConnectAdd(FbxConnectionPoint * pConnect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811264"></a>

## FbxConnectionPoint::SubConnectRemove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 240 · prototype

```
void FbxConnectionPoint::SubConnectRemove(FbxConnectionPoint * pConnect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811265"></a>

## FbxConnectionPoint::SubConnectFind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 241 · prototype

```
FbxConnectionPoint * FbxConnectionPoint::SubConnectFind(FbxConnectionPointFilter * pFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811266"></a>

## FbxConnectionPoint::SubConnectGetOrCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 242 · prototype

```
FbxConnectionPoint * FbxConnectionPoint::SubConnectGetOrCreate(FbxConnectionPointFilter * pFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811267"></a>

## FbxConnectionPoint::SubConnectFill

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 243 · prototype

```
void FbxConnectionPoint::SubConnectFill(FbxConnectionPoint * pConnect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811268"></a>

## FbxConnectionPoint::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 245 · prototype

```
bool FbxConnectionPoint::ConnectNotify(EEvent pAction,FbxConnectionPoint * pThis,int pIndex,FbxConnectionPoint * pConnect=NULL,FbxConnection::EType pConnectionType=FbxConnection::eNone,FbxConnectionPoint * pNewConnect=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811269"></a>

## FbxConnectionPoint::ConnectCleanUp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 246 · prototype

```
void FbxConnectionPoint::ConnectCleanUp(FbxConnectionPoint * pThis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811270"></a>

## FbxConnectionPoint::FindSrcIndexFromOwnerConnectIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 248 · prototype

```
int FbxConnectionPoint::FindSrcIndexFromOwnerConnectIndex(FbxConnectionPoint * pOwner,int pOwnerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811271"></a>

## FbxConnectionPoint::FindDstIndexFromOwnerConnectIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 249 · prototype

```
int FbxConnectionPoint::FindDstIndexFromOwnerConnectIndex(FbxConnectionPoint * pOwner,int pOwnerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811272"></a>

## FbxConnectionPoint::InternalMoveSrcBefore

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 251 · prototype

```
bool FbxConnectionPoint::InternalMoveSrcBefore(int pIndex,int pBeforeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811273"></a>

## FbxConnectionPoint::InsertSrcAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 254 · function

```
void FbxConnectionPoint::InsertSrcAt(int pIndex,FbxConnectionPoint * pConnect,FbxConnection::EType pConnectionType)
```

Передаёт управление mConnectionList.InsertSrcAt с аргументами pIndex, pConnect, pConnectionType. Сам вызов записан как отдельная инструкция.

AST · строки 254–254

```
254 Вызывает mConnectionList.InsertSrcAt(pIndex, pConnect, pConnectionType)
```

<a id="sym-1811274"></a>

## FbxConnectionPoint::InsertDstAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 255 · function

```
void FbxConnectionPoint::InsertDstAt(int pIndex,FbxConnectionPoint * pConnect,FbxConnection::EType pConnectionType)
```

Передаёт управление mConnectionList.InsertDstAt с аргументами pIndex, pConnect, pConnectionType. Сам вызов записан как отдельная инструкция.

AST · строки 255–255

```
255 Вызывает mConnectionList.InsertDstAt(pIndex, pConnect, pConnectionType)
```

<a id="sym-1811275"></a>

## FbxConnectionPoint::RemoveSrcAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 256 · function

```
void FbxConnectionPoint::RemoveSrcAt(int pIndex)
```

Передаёт управление mConnectionList.RemoveSrcAt с аргументами pIndex. Сам вызов записан как отдельная инструкция.

AST · строки 256–256

```
256 Вызывает mConnectionList.RemoveSrcAt(pIndex)
```

<a id="sym-1811276"></a>

## FbxConnectionPoint::RemoveDstAt

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 257 · function

```
void FbxConnectionPoint::RemoveDstAt(int pIndex)
```

Передаёт управление mConnectionList.RemoveDstAt с аргументами pIndex. Сам вызов записан как отдельная инструкция.

AST · строки 257–257

```
257 Вызывает mConnectionList.RemoveDstAt(pIndex)
```

<a id="sym-1811277"></a>

## FbxConnectionPoint::InternalConnectBefore

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 259 · prototype

```
bool FbxConnectionPoint::InternalConnectBefore(FbxConnectionPoint * pSrc,FbxConnectionPoint * pSrc_BeforeDst,FbxConnectionPoint * pDst,FbxConnectionPoint * pDst_BeforeSrc,FbxConnection::EType pConnectionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811278"></a>

## FbxConnectionPoint::UserConnectBefore

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 260 · prototype

```
bool FbxConnectionPoint::UserConnectBefore(FbxConnectionPoint * pSrc,FbxConnectionPoint * pSrc_BeforeDst,FbxConnectionPoint * pDst,FbxConnectionPoint * pDst_BeforeSrc,FbxConnection::EType pConnectionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811279"></a>

## FbxConnectionPoint::EmitReplaceNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 261 · prototype

```
bool FbxConnectionPoint::EmitReplaceNotify(FbxConnectionPoint * pDstOwner,FbxConnectionPoint * pSrcOwner,FbxConnectionPoint * pDst,FbxConnectionPoint * pSrc,EEvent pConnectAction,FbxConnectionPoint * pNew)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811280"></a>

## FbxConnectionPoint::SetOwnerConnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 263 · prototype

```
bool FbxConnectionPoint::SetOwnerConnect(FbxConnectionPoint * pConnect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811281"></a>

## FbxConnectionPoint::GetOwnerConnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 264 · function

```
FbxConnectionPoint * FbxConnectionPoint::GetOwnerConnect()
```

AST · строки 264–264

```
264 Возвращает mOwner
```

<a id="sym-1811282"></a>

## FbxConnectionPoint::ConnectOwnedConnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 265 · prototype

```
bool FbxConnectionPoint::ConnectOwnedConnect(FbxConnectionPoint * pConnect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811283"></a>

## FbxConnectionPoint::DisconnectOwnedConnect

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 266 · prototype

```
bool FbxConnectionPoint::DisconnectOwnedConnect(FbxConnectionPoint * pConnect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811284"></a>

## FbxConnectionPointFilter::~FbxConnectionPointFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 282 · function

```
FbxConnectionPointFilter::~FbxConnectionPointFilter()
```

AST · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-1811285"></a>

## FbxConnectionPointFilter::Ref

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 285 · prototype

```
FbxConnectionPointFilter * FbxConnectionPointFilter::Ref()
```

Комментарий исходника

```
! Return reference ConnectionPoint filter.
```

<a id="sym-1811286"></a>

## FbxConnectionPointFilter::Unref

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 288 · prototype

```
void FbxConnectionPointFilter::Unref()
```

Комментарий исходника

```
! Cancel reference
```

<a id="sym-1811287"></a>

## FbxConnectionPointFilter::GetUniqueId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 291 · function

```
FbxInt FbxConnectionPointFilter::GetUniqueId() const
```

AST · строки 291–291

```
291 Возвращает 0
```

<a id="sym-1811288"></a>

## FbxConnectionPointFilter::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 296 · prototype

```
bool FbxConnectionPointFilter::IsValid(FbxConnectionPoint * pConnect) const
```

Комментарий исходника

```
Judge if the given Connection Point is valid
\param pConnect The given Connection Point.
\return \c True if valid, \c false if not valid.
```

<a id="sym-1811289"></a>

## FbxConnectionPointFilter::IsValidConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 302 · prototype

```
bool FbxConnectionPointFilter::IsValidConnection(FbxConnectionPoint * pConnect,FbxConnection::EType pType) const
```

Комментарий исходника

```
Judge if the given Connection Point is a valid connection
\param pConnect The given Connection Point.
\param pType Connection type.
\return \c True if valid, \c false if not valid.
```

<a id="sym-1811290"></a>

## FbxConnectionPointFilter::IsEqual

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxconnectionpoint.h, строка 307 · prototype

```
bool FbxConnectionPointFilter::IsEqual(FbxConnectionPointFilter * pConnectFilter) const
```

Комментарий исходника

```
Judge if it is equal with the given  ConnectionPoint filter.
\param pConnectFilter The given  ConnectionPoint filter.
\return \c True if equal, \c false if unequal.
```

<a id="sym-1811291"></a>

## FbxDataType::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 29 · prototype

```
FbxDataType FbxDataType::Create(const char * pName,const EFbxType pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811292"></a>

## FbxDataType::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 30 · prototype

```
FbxDataType FbxDataType::Create(const char * pName,const FbxDataType & pDataType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811293"></a>

## FbxDataType::FbxDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 37 · prototype

```
FbxDataType::FbxDataType()
```

Комментарий исходника

```
@{
! Constructor.
```

<a id="sym-1811294"></a>

## FbxDataType::FbxDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 42 · prototype

```
FbxDataType::FbxDataType(const FbxDataType & pDataType)
```

Комментарий исходника

```
Copy constructor.
\param pDataType Another FbxDataType object copied to this one.
```

<a id="sym-1811295"></a>

## FbxDataType::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 45 · prototype

```
void FbxDataType::Destroy()
```

Комментарий исходника

```
! Destroy this datatype.
```

<a id="sym-1811296"></a>

## FbxDataType::FbxDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 50 · prototype

```
FbxDataType::FbxDataType(const FbxPropertyHandle & pTypeInfoHandle)
```

Комментарий исходника

```
Constructor.
\param pTypeInfoHandle Type information handle
```

<a id="sym-1811297"></a>

## FbxDataType::~FbxDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 53 · prototype

```
FbxDataType::~FbxDataType()
```

Комментарий исходника

```
! Destructor.
```

<a id="sym-1811298"></a>

## FbxDataType::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 60 · function

```
FbxDataType & FbxDataType::operator =(const FbxDataType & pDataType)
```

Границы Ctags · строки 60–60

```
60 Записывает в mTypeInfoHandle значение pDataType.mTypeInfoHandle
60 Возвращает *this
```

<a id="sym-1811299"></a>

## FbxDataType::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 70 · function

```
bool FbxDataType::operator ==(const FbxDataType & pDataType) const
```

Результат определяет оператор == для левого операнда mTypeInfoHandle и правого операнда pDataType.mTypeInfoHandle.

AST · строки 70–70

```
70 Возвращает mTypeInfoHandle==pDataType.mTypeInfoHandle
```

<a id="sym-1811300"></a>

## FbxDataType::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 76 · function

```
bool FbxDataType::operator !=(const FbxDataType & pDataType) const
```

Результат определяет оператор != для левого операнда mTypeInfoHandle и правого операнда pDataType.mTypeInfoHandle.

AST · строки 76–76

```
76 Возвращает mTypeInfoHandle!=pDataType.mTypeInfoHandle
```

<a id="sym-1811301"></a>

## FbxDataType::Valid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 82 · function

```
bool FbxDataType::Valid() const
```

Возвращает результат mTypeInfoHandle.Valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает mTypeInfoHandle.Valid()
```

<a id="sym-1811302"></a>

## FbxDataType::Is

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 88 · function

```
bool FbxDataType::Is(const FbxDataType & pDataType) const
```

Возвращает результат mTypeInfoHandle.Is с аргументами pDataType.mTypeInfoHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает mTypeInfoHandle.Is(pDataType.mTypeInfoHandle)
```

<a id="sym-1811303"></a>

## FbxDataType::GetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 93 · prototype

```
EFbxType FbxDataType::GetType() const
```

Комментарий исходника

```
Retrieve this data type.
\return This data type.
```

<a id="sym-1811304"></a>

## FbxDataType::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 98 · prototype

```
const char * FbxDataType::GetName() const
```

Комментарий исходника

```
Retrieve data type name.
\return Data type name.
```

<a id="sym-1811305"></a>

## FbxDataType::GetTypeInfoHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 103 · function

```
const FbxPropertyHandle & FbxDataType::GetTypeInfoHandle() const
```

Границы Ctags · строки 103–103

```
103 Возвращает mTypeInfoHandle
```

<a id="sym-1811306"></a>

## FbxGetDataTypeFromEnum

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 114 · prototype

```
FBXSDK_DLL const FbxDataType & FbxGetDataTypeFromEnum(const EFbxType pType)
```

Комментарий исходника

```
Retrieve data type from type enumeration index
\param pType The type enumeration index
\return The corresponding data type
```

<a id="sym-1811307"></a>

## FbxGetDataTypeNameForIO

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxdatatypes.h, строка 122 · prototype

```
FBXSDK_DLL const char * FbxGetDataTypeNameForIO(const FbxDataType & pDataType)
```

Комментарий исходника

```
Retrieve data type name string used by I/O operations
\param pDataType The data type instance to retrieve its I/O name string
\return The data type name string
\remark This function is only used during I/O operations. It is not equal
        to the actual data type name.
```

<a id="sym-1811308"></a>

## FbxEmitter::AddListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxemitter.h, строка 54 · prototype

```
void FbxEmitter::AddListener(FbxEventHandler & pHandler)
```

Комментарий исходника

```
Add the specified event handler to current emitter list.
\param pHandler The event handler will be added to the handlers list of current emitter.
```

<a id="sym-1811309"></a>

## FbxEmitter::RemoveListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxemitter.h, строка 58 · prototype

```
void FbxEmitter::RemoveListener(FbxEventHandler & pHandler)
```

Комментарий исходника

```
Remove the specified event handler from current emitter list.
\param pHandler The event handler will be removed from the handlers list of current emitter.
```

<a id="sym-1811310"></a>

## FbxEmitter::Emit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxemitter.h, строка 64 · function

```
void FbxEmitter::Emit(const EventType & pEvent) const
```

AST · строки 64–76

```
66 Если ( !mData )
66   Завершает вызов без значения
67 Объявляет — EventHandlerList::iterator itBegin = mData->mEventHandlerList.Begin();
68 Объявляет — EventHandlerList::iterator itEnd = mData->mEventHandlerList.End();
69 Цикл — for( EventHandlerList::iterator it = itBegin; it != itEnd; ++it )
71   Если ((*it).GetHandlerEventType() == pEvent.GetTypeId())
73     Вызывает (*it).FunctionCall(pEvent)
```

<a id="sym-1811311"></a>

## FbxEmitter::FbxEmitter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxemitter.h, строка 82 · prototype

```
FbxEmitter::FbxEmitter()
```

Вхождение вызова · строки 82–82

```
82 В теле другой функции вызывается FbxEmitter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1811312"></a>

## FbxEmitter::~FbxEmitter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxemitter.h, строка 83 · prototype

```
FbxEmitter::~FbxEmitter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811313"></a>

## FbxEventBase::~FbxEventBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxevent.h, строка 48 · prototype

```
FbxEventBase::~FbxEventBase()
```

Комментарий исходника

```
@{
!Destructor
```

<a id="sym-1811314"></a>

## FbxEventBase::GetTypeId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxevent.h, строка 54 · prototype

```
int FbxEventBase::GetTypeId() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811315"></a>

## FbxEventBase::GetEventName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxevent.h, строка 59 · prototype

```
const char * FbxEventBase::GetEventName() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811316"></a>

## FbxEventBase::GetStaticTypeId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxevent.h, строка 62 · prototype

```
int FbxEventBase::GetStaticTypeId(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811317"></a>

## FbxEvent::~FbxEvent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxevent.h, строка 138 · function

```
FbxEvent::~FbxEvent()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1811318"></a>

## FbxEvent::ForceTypeId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxevent.h, строка 143 · function

```
void FbxEvent::ForceTypeId(int pTypeId)
```

Выполняет присваивание smTypeId из pTypeId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–149

```
148 Записывает в smTypeId значение pTypeId
```

<a id="sym-1811319"></a>

## FbxEvent::GetTypeId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxevent.h, строка 155 · function

```
int FbxEvent::GetTypeId() const
```

Возвращает результат GetStaticTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает GetStaticTypeId()
```

<a id="sym-1811320"></a>

## FbxEvent::GetStaticTypeId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxevent.h, строка 163 · function

```
int FbxEvent::GetStaticTypeId()
```

AST · строки 163–176

```
165 Если ( !smTypeId )
167   Если ( !smTypeId )
171     Записывает в smTypeId значение FbxEventBase::GetStaticTypeId(T::FbxEventName())
175 Возвращает smTypeId
```

<a id="sym-1811321"></a>

## FbxEventHandler::GetHandlerEventType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 54 · prototype

```
int FbxEventHandler::GetHandlerEventType()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811322"></a>

## FbxEventHandler::FunctionCall

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 59 · prototype

```
void FbxEventHandler::FunctionCall(const FbxEventBase & pEvent)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811323"></a>

## FbxEventHandler::GetListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 63 · prototype

```
FbxListener * FbxEventHandler::GetListener()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811324"></a>

## FbxEventHandler::FbxEventHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 69 · function

```
FbxEventHandler::FbxEventHandler()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1811325"></a>

## FbxEventHandler::~FbxEventHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 70 · function

```
FbxEventHandler::~FbxEventHandler()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1811326"></a>

## FbxEventHandler::FBXSDK_INTRUSIVE_LIST_NODE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 72 · prototype

```
FbxEventHandler::FBXSDK_INTRUSIVE_LIST_NODE(FbxEventHandler,eCount)
```

[Одноимённые определения макроса](macros.md#macro-543)

<a id="sym-1811327"></a>

## FbxMemberFuncEventHandler::FbxMemberFuncEventHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 86 · function

```
FbxMemberFuncEventHandler::FbxMemberFuncEventHandler(ListenerType * pListenerInstance,CallbackFnc pFunction)
```

AST · строки 86–86

```
86 Инициализирует — : mListener(pListenerInstance), mFunction(pFunction)
86 Пустое тело функции.
```

<a id="sym-1811328"></a>

## FbxMemberFuncEventHandler::GetHandlerEventType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 87 · function

```
int FbxMemberFuncEventHandler::GetHandlerEventType()
```

Возвращает результат EventType::GetStaticTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает EventType::GetStaticTypeId()
```

<a id="sym-1811329"></a>

## FbxMemberFuncEventHandler::FunctionCall

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 88 · function

```
void FbxMemberFuncEventHandler::FunctionCall(const FbxEventBase & pEvent)
```

AST · строки 88–88

```
88 Вызывает (*mListener.*mFunction)(reinterpret_cast<const EventType*>(&pEvent))
```

<a id="sym-1811330"></a>

## FbxMemberFuncEventHandler::GetListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 89 · function

```
FbxListener * FbxMemberFuncEventHandler::GetListener()
```

AST · строки 89–89

```
89 Возвращает mListener
```

<a id="sym-1811331"></a>

## FbxConstMemberFuncEventHandler::FbxConstMemberFuncEventHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 101 · function

```
FbxConstMemberFuncEventHandler::FbxConstMemberFuncEventHandler(ListenerType * pListenerInstance,CallbackFnc pFunction)
```

AST · строки 101–101

```
101 Инициализирует — : mListener(pListenerInstance), mFunction(pFunction)
101 Пустое тело функции.
```

<a id="sym-1811332"></a>

## FbxConstMemberFuncEventHandler::GetHandlerEventType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 102 · function

```
int FbxConstMemberFuncEventHandler::GetHandlerEventType()
```

Возвращает результат EventType::GetStaticTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает EventType::GetStaticTypeId()
```

<a id="sym-1811333"></a>

## FbxConstMemberFuncEventHandler::FunctionCall

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 103 · function

```
void FbxConstMemberFuncEventHandler::FunctionCall(const FbxEventBase & pEvent)
```

AST · строки 103–103

```
103 Вызывает (*mListener.*mFunction)(reinterpret_cast<const EventType*>(&pEvent))
```

<a id="sym-1811334"></a>

## FbxConstMemberFuncEventHandler::GetListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 104 · function

```
FbxListener * FbxConstMemberFuncEventHandler::GetListener()
```

AST · строки 104–104

```
104 Возвращает mListener
```

<a id="sym-1811335"></a>

## FbxFuncEventHandler::FbxFuncEventHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 116 · function

```
FbxFuncEventHandler::FbxFuncEventHandler(FbxListener * pListener,CallbackFnc pFunction)
```

AST · строки 116–116

```
116 Инициализирует — : mListener(pListener), mFunction(pFunction)
116 Пустое тело функции.
```

<a id="sym-1811336"></a>

## FbxFuncEventHandler::GetHandlerEventType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 117 · function

```
int FbxFuncEventHandler::GetHandlerEventType()
```

Возвращает результат EventType::GetStaticTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает EventType::GetStaticTypeId()
```

<a id="sym-1811337"></a>

## FbxFuncEventHandler::FunctionCall

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 118 · function

```
void FbxFuncEventHandler::FunctionCall(const FbxEventBase & pEvent)
```

AST · строки 118–118

```
118 Вызывает (*mFunction)(reinterpret_cast<const EventType*>(&pEvent), mListener)
```

<a id="sym-1811338"></a>

## FbxFuncEventHandler::GetListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxeventhandler.h, строка 119 · function

```
FbxListener * FbxFuncEventHandler::GetListener()
```

AST · строки 119–119

```
119 Возвращает mListener
```

<a id="sym-1811339"></a>

## FbxListener::~FbxListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxlistener.h, строка 49 · prototype

```
FbxListener::~FbxListener()
```

Комментарий исходника

```
@{
!Destructor.
```

<a id="sym-1811340"></a>

## FbxListener::FbxListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxlistener.h, строка 51 · function

```
FbxListener::FbxListener()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1811341"></a>

## FbxListener::Bind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxlistener.h, строка 67 · function

```
FbxEventHandler * FbxListener::Bind(FbxEmitter & pEmitter,void (ListenerType::* pFunc)(const EventType *))
```

AST · строки 67–74

```
69 Объявляет — FbxMemberFuncEventHandler<EventType,ListenerType>* eventHandler = FbxNew< FbxMemberFuncEventHandler<EventType,ListenerType> >(static_cast<ListenerType*>(this),pFunc);
71 Вызывает pEmitter.AddListener(*eventHandler)
72 Вызывает mEventHandler.PushBack(*eventHandler)
73 Возвращает eventHandler
```

<a id="sym-1811342"></a>

## FbxListener::Bind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxlistener.h, строка 83 · function

```
FbxEventHandler * FbxListener::Bind(FbxEmitter & pEmitter,void (ListenerType::* pFunc)(const EventType *)const)
```

AST · строки 83–90

```
85 Объявляет — FbxConstMemberFuncEventHandler<EventType,ListenerType>* eventHandler = FbxNew< FbxConstMemberFuncEventHandler<EventType,ListenerType> >(static_cast<ListenerType*>(this),pFunc);
87 Вызывает pEmitter.AddListener(*eventHandler)
88 Вызывает mEventHandler.PushBack(*eventHandler)
89 Возвращает eventHandler
```

<a id="sym-1811343"></a>

## FbxListener::Bind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxlistener.h, строка 99 · function

```
FbxEventHandler * FbxListener::Bind(FbxEmitter & pEmitter,void (* pFunc)(const EventType *,FbxListener *))
```

AST · строки 99–106

```
101 Объявляет — FbxFuncEventHandler<EventType>* eventHandler = FbxNew< FbxFuncEventHandler<EventType> >(this, pFunc);
103 Вызывает pEmitter.AddListener(*eventHandler)
104 Вызывает mEventHandler.PushBack(*eventHandler)
105 Возвращает eventHandler
```

<a id="sym-1811344"></a>

## FbxListener::Unbind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxlistener.h, строка 111 · prototype

```
void FbxListener::Unbind(const FbxEventHandler * aBindId)
```

Комментарий исходника

```
Unbind an event handler. The specified event handler will be removed from the handlers list of current listener. 
\param aBindId       The event handler to unbind.
```

<a id="sym-1811345"></a>

## FbxLoadingStrategy::Load

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxloadingstrategy.h, строка 52 · prototype

```
EState FbxLoadingStrategy::Load(FbxPluginData & pData)
```

Комментарий исходника

```
Execute the operation of loading the plug-in(s). The way it is executed is determined by the specific implementations.
\param pData  Plug in data that can be access inside the plug-ins.
\return The state of the loading action.
```

<a id="sym-1811346"></a>

## FbxLoadingStrategy::Unload

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxloadingstrategy.h, строка 56 · prototype

```
void FbxLoadingStrategy::Unload()
```

Комментарий исходника

```
Execute the operation of unloading the plug-in(s). The way it is executed is determined by the specific implementations.
```

<a id="sym-1811347"></a>

## FbxLoadingStrategy::SpecificLoad

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxloadingstrategy.h, строка 68 · prototype

```
bool FbxLoadingStrategy::SpecificLoad(FbxPluginData & pData)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811348"></a>

## FbxLoadingStrategy::SpecificUnload

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxloadingstrategy.h, строка 72 · prototype

```
void FbxLoadingStrategy::SpecificUnload(FbxPluginData & pData)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811349"></a>

## FbxManager::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 67 · prototype

```
FbxManager * FbxManager::Create()
```

Комментарий исходника

```
SDK manager allocation method.
\return A pointer to the SDK manager or \c NULL if this is an
evaluation copy of the FBX SDK and it is expired.
```

<a id="sym-1811350"></a>

## FbxManager::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 72 · prototype

```
void FbxManager::Destroy()
```

Комментарий исходника

```
Destructor.
Deallocates all object previously created by the SDK manager.
```

<a id="sym-1811351"></a>

## FbxManager::GetVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 83 · prototype

```
const char * FbxManager::GetVersion(bool pFull=true)
```

Комментарий исходника

```
Get FBX SDK version string.
\param pFull	If true, the complete version string including revision number and release date will be returned,
				otherwise only the version numbering is returned.
```

<a id="sym-1811352"></a>

## FbxManager::GetFileFormatVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 90 · prototype

```
void FbxManager::GetFileFormatVersion(int & pMajor,int & pMinor,int & pRevision)
```

Комментарий исходника

```
Get the current default FBX file format version number for this version of the FBX SDK.
\param pMajor        Version major number.
\param pMinor        Version minor number.
\param pRevision     Version revision number.
```

<a id="sym-1811353"></a>

## FbxManager::RegisterFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 108 · function

```
FbxClassId FbxManager::RegisterFbxClass(const char * pName,const T1 *,const T2 *,const char * pFbxFileTypeName=0,const char * pFbxFileSubTypeName=0)
```

AST · строки 108–112

```
110 Записывает в T1::ClassId значение Internal_RegisterFbxClass(pName, T2::ClassId, (FbxObjectCreateProc)T1::Allocate, pFbxFileTypeName, pFbxFileSubTypeName)
111 Возвращает T1::ClassId
```

<a id="sym-1811354"></a>

## FbxManager::RegisterRuntimeFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 123 · function

```
FbxClassId FbxManager::RegisterRuntimeFbxClass(const char * pName,const T *,const char * pFbxFileTypeName=0,const char * pFbxFileSubTypeName=0)
```

AST · строки 123–126

```
125 Возвращает Internal_RegisterFbxClass(pName, T::ClassId, (FbxObjectCreateProc)T::Allocate, pFbxFileTypeName, pFbxFileSubTypeName)
```

<a id="sym-1811355"></a>

## FbxManager::UnregisterRuntimeFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 131 · function

```
void FbxManager::UnregisterRuntimeFbxClass(const char * pName)
```

AST · строки 131–138

```
133 Объявляет — FbxClassId lClassId = FindClass(pName);
134 Если ( !(lClassId == FbxClassId()) )
136   Вызывает Internal_UnregisterFbxClass(lClassId)
```

<a id="sym-1811356"></a>

## FbxManager::OverrideFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 145 · function

```
FbxClassId FbxManager::OverrideFbxClass(const T1 * pFBX_TYPE_Class,const T2 * pFBX_TYPE_OverridenClass)
```

AST · строки 145–149

```
147 Записывает в T1::ClassId значение Internal_OverrideFbxClass(T2::ClassId,(FbxObjectCreateProc)T1::Allocate )
148 Возвращает T1::ClassId
```

<a id="sym-1811357"></a>

## FbxManager::CreateNewObjectFromClassId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 161 · prototype

```
FbxObject * FbxManager::CreateNewObjectFromClassId(FbxClassId pClassId,const char * pName,FbxObject * pContainer=NULL,const FbxObject * pCloneFrom=NULL)
```

Комментарий исходника

```
Create a new object of the specified ClassId.
\param pClassId		The ClassId of the object to be created.
\param pName		The name given to the newly created object.
\param pContainer	An optional parameter to specify which object will "contain" the new object. By contain, we mean
					the new object will become a source to the container, connection-wise.
\param pCloneFrom	A valid object pointer to use as the reference for cloning the object upon construction.
\return				If not null, a new instance of the specified class.
\remark				This function will return NULL if the ClassId used is invalid. New ClassId can be registered using
					the function RegisterFbxClass().
```

<a id="sym-1811358"></a>

## FbxManager::FindClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 166 · prototype

```
FbxClassId FbxManager::FindClass(const char * pClassName) const
```

Комментарий исходника

```
Find class by the specified name.
\param pClassName Class Name to find.
```

<a id="sym-1811359"></a>

## FbxManager::FindFbxFileClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 172 · prototype

```
FbxClassId FbxManager::FindFbxFileClass(const char * pFbxFileTypeName,const char * pFbxFileSubTypeName) const
```

Комментарий исходника

```
Find file class.
\param pFbxFileTypeName     Specify the type name in FBX file to find.
\param pFbxFileSubTypeName  Specify by The sub type name in FBX file to find.
```

<a id="sym-1811360"></a>

## FbxManager::UnregisterFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 177 · function

```
void FbxManager::UnregisterFbxClass(const T *)
```

AST · строки 177–181

```
179 Вызывает Internal_UnregisterFbxClass(T::ClassId)
180 Записывает в T::ClassId значение FbxClassId()
```

<a id="sym-1811361"></a>

## FbxManager::CreateDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 193 · prototype

```
FbxDataType FbxManager::CreateDataType(const char * pName,const EFbxType pType)
```

Комментарий исходника

```
Register a new data type to the manager
 \param pName The type name.
 \param pType The data type.
 \return The newly created FbxDataType
```

<a id="sym-1811362"></a>

## FbxManager::GetDataTypeCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 198 · prototype

```
int FbxManager::GetDataTypeCount() const
```

Комментарий исходника

```
List the data types
 \return the number of registered datatypes
```

<a id="sym-1811363"></a>

## FbxManager::GetDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 204 · prototype

```
FbxDataType & FbxManager::GetDataType(const int pIndex) const
```

Комментарий исходника

```
Find a data types at pIndex.
 \param pIndex The data type index.
 \return the found datatype. return null if not found
```

<a id="sym-1811364"></a>

## FbxManager::GetDataTypeFromName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 210 · prototype

```
FbxDataType & FbxManager::GetDataTypeFromName(const char * pDataType) const
```

Комментарий исходника

```
Find a data type from the type name.
 \param pDataType The type name.
 \return the found datatype. return null if not found
```

<a id="sym-1811365"></a>

## FbxManager::GetUserNotification

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 221 · prototype

```
FbxUserNotification * FbxManager::GetUserNotification() const
```

Комментарий исходника

```
Access to the unique UserNotification object.
\return The pointer to the user notification or \c NULL \c if the object
has not been allocated.
```

<a id="sym-1811366"></a>

## FbxManager::SetUserNotification

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 226 · prototype

```
void FbxManager::SetUserNotification(FbxUserNotification * pUN)
```

Комментарий исходника

```
Set the user notification
\param pUN
```

<a id="sym-1811367"></a>

## FbxManager::GetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 237 · prototype

```
FbxIOSettings * FbxManager::GetIOSettings() const
```

Комментарий исходника

```
Access to a IOSettings object.
\return The pointer to IOSettings or \c NULL \c if the object
has not been allocated.
```

<a id="sym-1811368"></a>

## FbxManager::SetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 242 · prototype

```
void FbxManager::SetIOSettings(FbxIOSettings * pIOSettings)
```

Комментарий исходника

```
Set the IOSettings pointer
\param pIOSettings
```

<a id="sym-1811369"></a>

## FbxManager::GetMessageEmitter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 253 · prototype

```
FbxMessageEmitter & FbxManager::GetMessageEmitter()
```

Комментарий исходника

```
Access to the unique FbxMessageEmitter object.
\return The pointer to the message emitter.
```

<a id="sym-1811370"></a>

## FbxManager::SetMessageEmitter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 258 · prototype

```
bool FbxManager::SetMessageEmitter(FbxMessageEmitter * pMessageEmitter)
```

Комментарий исходника

```
Sets to the unique FbxMessageEmitter object.
\param pMessageEmitter the emitter to use, passing NULL will reset to the default emitter.
The object will be deleted when the SDK manager is destroyed, thus ownership is transfered.
```

<a id="sym-1811371"></a>

## FbxManager::AddLocalization

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 269 · prototype

```
void FbxManager::AddLocalization(FbxLocalizationManager * pLocManager)
```

Комментарий исходника

```
Add a localization object to the known localization providers.
\param pLocManager the localization object to register.
```

<a id="sym-1811372"></a>

## FbxManager::RemoveLocalization

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 274 · prototype

```
void FbxManager::RemoveLocalization(FbxLocalizationManager * pLocManager)
```

Комментарий исходника

```
Remove a localization object from the known localization providers.
\param pLocManager the localization object to remove.
```

<a id="sym-1811373"></a>

## FbxManager::SetLocale

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 279 · prototype

```
bool FbxManager::SetLocale(const char * pLocale)
```

Комментарий исходника

```
Select the current locale for localization.
\param pLocale the locale name, for example "fr" or "en-US".
```

<a id="sym-1811374"></a>

## FbxManager::Localize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 287 · prototype

```
const char * FbxManager::Localize(const char * pID,const char * pDefault=NULL) const
```

Комментарий исходника

```
Localization helper function. Calls each registered localization manager
until one can localizes the text.
\param pID the identifier for the text to localize.
\param pDefault the default text. Uses pID if NULL.
\return the potentially localized text. May return the parameter passed in.
```

<a id="sym-1811375"></a>

## FbxManager::GetXRefManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 297 · prototype

```
FbxXRefManager & FbxManager::GetXRefManager()
```

Комментарий исходника

```
Retrieve the manager responsible for managing object XRef resolution.
\return The XRef manager for this SDK manager.
```

<a id="sym-1811376"></a>

## FbxManager::GetRootLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 307 · prototype

```
FbxLibrary * FbxManager::GetRootLibrary() const
```

Комментарий исходника

```
Retrieve the main object Libraries
\return The Root library
```

<a id="sym-1811377"></a>

## FbxManager::GetSystemLibraries

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 308 · prototype

```
FbxLibrary * FbxManager::GetSystemLibraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811378"></a>

## FbxManager::GetUserLibraries

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 309 · prototype

```
FbxLibrary * FbxManager::GetUserLibraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811379"></a>

## FbxManager::GetIOPluginRegistry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 319 · prototype

```
FbxIOPluginRegistry * FbxManager::GetIOPluginRegistry() const
```

Комментарий исходника

```
Access to the unique FbxIOPluginRegistry object.
\return The pointer to the user FbxIOPluginRegistry
```

<a id="sym-1811380"></a>

## FbxManager::LoadPluginsDirectory

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 332 · prototype

```
bool FbxManager::LoadPluginsDirectory(const char * pFilename,const char * pExtensions=NULL)
```

Комментарий исходника

```
Load plug-ins directory
\param pFilename The directory path.
\param pExtensions The plug in extension.
\return \c True
```

<a id="sym-1811381"></a>

## FbxManager::LoadPlugin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 338 · prototype

```
bool FbxManager::LoadPlugin(const char * pFilename)
```

Комментарий исходника

```
Load plug-in
\param pFilename The file name
\return \c True
```

<a id="sym-1811382"></a>

## FbxManager::UnloadPlugins

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 342 · prototype

```
bool FbxManager::UnloadPlugins()
```

Комментарий исходника

```
Unload all plug-ins
```

<a id="sym-1811383"></a>

## FbxManager::EmitPluginsEvent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 347 · prototype

```
bool FbxManager::EmitPluginsEvent(const FbxEventBase & pEvent)
```

Комментарий исходника

```
Emit plugins event.
\param pEvent The event to be emitted.
```

<a id="sym-1811384"></a>

## FbxManager::GetPlugins

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 350 · prototype

```
FbxArray<const FbxPlugin * > FbxManager::GetPlugins() const
```

Комментарий исходника

```
!Get plugins.
```

<a id="sym-1811385"></a>

## FbxManager::GetPluginCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 355 · prototype

```
int FbxManager::GetPluginCount() const
```

Комментарий исходника

```
get plugins count
\return The number of plugins.
```

<a id="sym-1811386"></a>

## FbxManager::FindPlugin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 362 · prototype

```
FbxPlugin * FbxManager::FindPlugin(const char * pName,const char * pVersion) const
```

Комментарий исходника

```
Find plug in.
\param pName The plug in name.
\param pVersion The plug in version.
\return The plugin, \c null if not found.
```

<a id="sym-1811387"></a>

## FbxManager::FillIOSettingsForReadersRegistered

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 376 · prototype

```
void FbxManager::FillIOSettingsForReadersRegistered(FbxIOSettings & pIOS)
```

Комментарий исходника

```
Fill IO Settings for registered readers. 
\param pIOS The properties hierarchies to fill.
```

<a id="sym-1811388"></a>

## FbxManager::FillIOSettingsForWritersRegistered

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 381 · prototype

```
void FbxManager::FillIOSettingsForWritersRegistered(FbxIOSettings & pIOS)
```

Комментарий исходника

```
Fill IO Settings for registered writers. 
\param pIOS The properties hierarchies to fill.
```

<a id="sym-1811389"></a>

## FbxManager::FillCommonIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 387 · prototype

```
void FbxManager::FillCommonIOSettings(FbxIOSettings & pIOS,bool pImport)
```

Комментарий исходника

```
Fill common IO Settings 
\param pIOS The properties hierarchies to fill.
\param pImport If \c true, import properties are set, otherwise export properties are set.
```

<a id="sym-1811390"></a>

## FbxManager::RegisterObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 399 · prototype

```
void FbxManager::RegisterObject(FbxObject * pObject)
```

Комментарий исходника

```
Register object with the manager.
\internal
\param pObject The object to be registered.
\anchor GlobalObjectManagement
```

<a id="sym-1811391"></a>

## FbxManager::UnregisterObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 405 · prototype

```
void FbxManager::UnregisterObject(FbxObject * pObject)
```

Комментарий исходника

```
Unregister object with the manager.
\internal
\param pObject The object to be unregistered.
```

<a id="sym-1811392"></a>

## FbxManager::RegisterObjects

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 411 · prototype

```
void FbxManager::RegisterObjects(const FbxArray<FbxObject * > & pArray)
```

Комментарий исходника

```
Register a list of objects with the manager.
\internal
\param pArray The list of object to be registered.
```

<a id="sym-1811393"></a>

## FbxManager::UnregisterObjects

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 417 · prototype

```
void FbxManager::UnregisterObjects(const FbxArray<FbxObject * > & pArray)
```

Комментарий исходника

```
Unregister a list of objects with the manager.
\internal
\param pArray The list of object to be unregistered.
```

<a id="sym-1811394"></a>

## FbxManager::IncreaseDestroyingSceneFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 422 · prototype

```
void FbxManager::IncreaseDestroyingSceneFlag()
```

Комментарий исходника

```
Increment the scene destroying counter. 
\remarks Call this function before the destroying list is changed.
```

<a id="sym-1811395"></a>

## FbxManager::DecreaseDestroyingSceneFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 427 · prototype

```
void FbxManager::DecreaseDestroyingSceneFlag()
```

Комментарий исходника

```
Shrink the object list and decrements the scene destroying counter.
\remarks Call this function after the destroying is changed.
Use IncreasDestroyingSceneFlag() and DecreaseDestroyingSceneFlag() in pairs.
```

<a id="sym-1811396"></a>

## FbxManager::GetReferenceCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 435 · prototype

```
int FbxManager::GetReferenceCount() const
```

Комментарий исходника

```
Get number of references.
\return Number of references.
```

<a id="sym-1811397"></a>

## FbxManager::GetReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 441 · prototype

```
FbxSceneReference * FbxManager::GetReference(int pIndex) const
```

Комментарий исходника

```
Get reference at given index.
\param pIndex Position in the list of references.
\return Pointer to the reference or \c NULL if index is out of bounds.
```

<a id="sym-1811398"></a>

## FbxManager::AddReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 448 · prototype

```
int FbxManager::AddReference(FbxSceneReference * pReference)
```

Комментарий исходника

```
Add a reference.
\param pReference The reference to be added.
\return If the reference is correctly added to the scene, return \c true otherwise, if the reference is
 already there, returns \c false.
```

<a id="sym-1811399"></a>

## FbxManager::RemoveReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 455 · prototype

```
bool FbxManager::RemoveReference(FbxSceneReference * pReference)
```

Комментарий исходника

```
Remove the specified reference from reference list.
\param pReference The reference to be removed.
\return If the reference was successfully removed, return \c true otherwise, if the
 reference could not be found returns \c false.
```

<a id="sym-1811400"></a>

## FbxManager::ClearReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 462 · prototype

```
bool FbxManager::ClearReference(FbxSceneReference * pReference)
```

Комментарий исходника

```
Clear the specified reference from the SDK manager.
\param pReference The reference to be removed.
\return If the reference was successfully cleared from the SDK manager, return \c true otherwise, if the
 reference could not be found returns \c false.
```

<a id="sym-1811401"></a>

## FbxManager::PrefixName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 474 · prototype

```
FbxString FbxManager::PrefixName(const char * pPrefix,const char * pName)
```

Комментарий исходника

```
Add a prefix to a name.
\param pPrefix The prefix to be added to the \c pName. This
string must contain the "::" characters in order to be considered
as a prefix.
\param pName The name to be prefix.
\return The prefixed string
\remarks If a prefix already exists, it is removed before
adding \c pPrefix.
```

<a id="sym-1811402"></a>

## FbxManager::GetDocumentCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 479 · prototype

```
int FbxManager::GetDocumentCount()
```

Комментарий исходника

```
Get the count of document available in this manager
\return The count of document owned by this manager.
```

<a id="sym-1811403"></a>

## FbxManager::GetDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 485 · prototype

```
FbxDocument * FbxManager::GetDocument(int pIndex)
```

Комментарий исходника

```
Get the document at pIndex in the manager's list.
\param pIndex The index of the document to retrieve.
\return The document at the specified index. Will return NULL if index is invalid.
```

<a id="sym-1811404"></a>

## FbxManager::GetDefaultManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 491 · prototype

```
FbxManager * FbxManager::GetDefaultManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811405"></a>

## FbxManager::CreateMissingBindPoses

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 492 · prototype

```
void FbxManager::CreateMissingBindPoses(FbxScene * pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811406"></a>

## FbxManager::GetBindPoseCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 493 · prototype

```
int FbxManager::GetBindPoseCount(FbxScene * pScene) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811407"></a>

## FbxManager::GetFbxClassCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 494 · prototype

```
int FbxManager::GetFbxClassCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811408"></a>

## FbxManager::GetNextFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 495 · prototype

```
FbxClassId FbxManager::GetNextFbxClass(FbxClassId pClassId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811409"></a>

## FbxManager::FbxManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 498 · prototype

```
FbxManager::FbxManager()
```

Вхождение вызова · строки 498–498

```
498 В теле другой функции вызывается FbxManager(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1811410"></a>

## FbxManager::~FbxManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 499 · prototype

```
FbxManager::~FbxManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811411"></a>

## FbxManager::Clear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 501 · prototype

```
void FbxManager::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811412"></a>

## FbxManager::ClassInit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 502 · prototype

```
void FbxManager::ClassInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811413"></a>

## FbxManager::ClassRelease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 503 · prototype

```
void FbxManager::ClassRelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811414"></a>

## FbxManager::DataTypeInit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 504 · prototype

```
void FbxManager::DataTypeInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811415"></a>

## FbxManager::DataTypeRelease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 505 · prototype

```
void FbxManager::DataTypeRelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811416"></a>

## FbxManager::CanAutoDestroySrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 508 · prototype

```
bool FbxManager::CanAutoDestroySrcObject(FbxObject * pObject,FbxObject * pSrcObject,bool pRecursive) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811417"></a>

## FbxManager::Create_Common_Import_IOSettings_Groups

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 510 · prototype

```
void FbxManager::Create_Common_Import_IOSettings_Groups(FbxIOSettings & pIOS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811418"></a>

## FbxManager::Create_Common_Export_IOSettings_Groups

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 511 · prototype

```
void FbxManager::Create_Common_Export_IOSettings_Groups(FbxIOSettings & pIOS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811419"></a>

## FbxManager::Add_Common_Import_IOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 512 · prototype

```
void FbxManager::Add_Common_Import_IOSettings(FbxIOSettings & pIOS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811420"></a>

## FbxManager::Add_Common_Export_IOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 513 · prototype

```
void FbxManager::Add_Common_Export_IOSettings(FbxIOSettings & pIOS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811421"></a>

## FbxManager::Add_Common_RW_Import_IOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 514 · prototype

```
void FbxManager::Add_Common_RW_Import_IOSettings(FbxIOSettings & pIOS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811422"></a>

## FbxManager::Add_Common_RW_Export_IOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 515 · prototype

```
void FbxManager::Add_Common_RW_Export_IOSettings(FbxIOSettings & pIOS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811423"></a>

## FbxManager::Internal_RegisterFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 517 · prototype

```
FbxClassId FbxManager::Internal_RegisterFbxClass(const char * pClassName,FbxClassId pParentClassId,FbxObjectCreateProc=0,const char * pFbxFileTypeName=0,const char * pFbxFileSubTypeName=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 125](symbols-1812.md#sym-1811354)

<a id="sym-1811424"></a>

## FbxManager::Internal_RegisterFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 518 · prototype

```
bool FbxManager::Internal_RegisterFbxClass(FbxClassId pClassId)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 125](symbols-1812.md#sym-1811354)

<a id="sym-1811425"></a>

## FbxManager::Internal_OverrideFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 519 · prototype

```
FbxClassId FbxManager::Internal_OverrideFbxClass(FbxClassId pClassId,FbxObjectCreateProc=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811426"></a>

## FbxManager::Internal_UnregisterFbxClass

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 520 · prototype

```
void FbxManager::Internal_UnregisterFbxClass(FbxClassId pClassId)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-1812.md#sym-1811355) · [строка 179](symbols-1812.md#sym-1811360)

<a id="sym-1811427"></a>

## FbxManager::RemoveObjectsOfType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 522 · prototype

```
void FbxManager::RemoveObjectsOfType(const FbxClassId & pClassId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811428"></a>

## FbxManager::GetDefaultAnimationEvaluator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 524 · prototype

```
FbxAnimEvaluator * FbxManager::GetDefaultAnimationEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811429"></a>

## FbxManager::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmanager.h, строка 544 · prototype

```
FbxManager::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1811430"></a>

## FbxModuleLoad

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmodule.h, строка 29 · prototype

```
FBXSDK_DLL FbxModule FbxModuleLoad(const char * pFilePath)
```

Комментарий исходника

```
Loads the specified module into the address space of the calling process.
\param pFilePath The full file path name of the module to load.
\return The module handle if it successfully loaded, otherwise NULL.
\remark The specified module may cause other modules to be loaded.
```

<a id="sym-1811431"></a>

## FbxModuleGetProc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmodule.h, строка 36 · prototype

```
FBXSDK_DLL void * FbxModuleGetProc(FbxModule pModuleHandle,const char * pProcName)
```

Комментарий исходника

```
Retrieves the address of an exported function or variable from the specified module.
\param pModuleHandle A valid module handle.
\param pProcName The procedure name to search.
\return The procedure handle if valid, otherwise NULL.
```

<a id="sym-1811432"></a>

## FbxModuleFree

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxmodule.h, строка 43 · prototype

```
FBXSDK_DLL bool FbxModuleFree(FbxModule pModuleHandle)
```

Комментарий исходника

```
Frees the loaded module and, if necessary, decrements its reference count.
\param pModuleHandle A valid module handle.
\return \c true on success, \c false otherwise.
\remark When the reference count reaches zero, the module is unloaded from the address space of the calling process and the handle is no longer valid.
```

<a id="sym-1811433"></a>

## FbxObject::FBXSDK_FBXOBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 159 · prototype

```
FbxObject::FBXSDK_FBXOBJECT_DECLARE(FbxObject,FbxEmitter,const)
```

[Одноимённые определения макроса](macros.md#macro-539)

<a id="sym-1811434"></a>

## FbxObject::Is

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 167 · function

```
bool FbxObject::Is() const
```

AST · строки 167–167

```
167 Возвращает GetClassId().Is(T::ClassId)
```

<a id="sym-1811435"></a>

## FbxObject::GetFbxManager

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 171 · prototype

```
FbxManager * FbxObject::GetFbxManager() const
```

Комментарий исходника

```
Retrieve the FbxManager this object belongs to.
\return A pointer to the manager that this object belongs to.
```

<a id="sym-1811436"></a>

## FbxObject::GetDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 175 · prototype

```
FbxDocument * FbxObject::GetDocument() const
```

Комментарий исходника

```
Returns a const pointer to the document that contains this object.
\return A const pointer to the document that contains this object or \c NULL if the object does not belong to any document.
```

<a id="sym-1811437"></a>

## FbxObject::GetRootDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 180 · prototype

```
FbxDocument * FbxObject::GetRootDocument() const
```

Комментарий исходника

```
Returns a const pointer to the root document that contains this object.
\return A const pointer to the root document that contains this object or \c NULL if the object does not belong to any document.
\remarks It returns this pointer if this object is a document object and does not belong to any document. That means this object is the root document.
```

<a id="sym-1811438"></a>

## FbxObject::GetScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 184 · prototype

```
FbxScene * FbxObject::GetScene() const
```

Комментарий исходника

```
Returns a const pointer to the scene that contains this object.
\return A pointer to the scene that contains this object or \c NULL if the object does not belong to any scene.
```

<a id="sym-1811439"></a>

## FbxObject::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 188 · prototype

```
void FbxObject::Destroy(bool pRecursive=false)
```

Комментарий исходника

```
Unregister and delete this object from memory. This will also breaks all connections as well as removing all the instance of all the properties of this object with the object's class.
\param pRecursive If true, all children (source) objects will also be unregistered and deleted.
```

<a id="sym-1811440"></a>

## FbxObject::ResetProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 191 · prototype

```
void FbxObject::ResetProperties()
```

Комментарий исходника

```
Reset all the properties of this object to their default values.
```

<a id="sym-1811441"></a>

## FbxObject::SetObjectFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 213 · prototype

```
void FbxObject::SetObjectFlags(EObjectFlag pFlags,bool pValue)
```

Комментарий исходника

```
Set the state of object flags.
\param pFlags Bit flags which value is going to be changed.
\param pValue If \c true, bit flags will be set, otherwise bits will be un-set.
```

<a id="sym-1811442"></a>

## FbxObject::GetObjectFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 218 · prototype

```
bool FbxObject::GetObjectFlags(EObjectFlag pFlags) const
```

Комментарий исходника

```
Get the state of object flags.
\param pFlags Bit flags to query.
\return \c true if the specified bit flags are all set.
```

<a id="sym-1811443"></a>

## FbxObject::SetAllObjectFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 223 · prototype

```
void FbxObject::SetAllObjectFlags(FbxUInt pFlags)
```

Комментарий исходника

```
Override all object flags at once.
\param pFlags The bit flags to set all the object flags to.
\remark This function will override all flags; unspecified bit flags will be un-set.
```

<a id="sym-1811444"></a>

## FbxObject::GetAllObjectFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 227 · prototype

```
FbxUInt FbxObject::GetAllObjectFlags() const
```

Комментарий исходника

```
Get all object flags at once.
\return All bit flags at once.
```

<a id="sym-1811445"></a>

## FbxObject::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 236 · prototype

```
FbxObject & FbxObject::Copy(const FbxObject & pObject)
```

Комментарий исходника

```
Copy an object content into this object.
\param pObject	The source object to copy data from.
\return			Returns the destination object being modified by the source.
\remark			This function replace the assignment operator (operator=). It will copy all property values and the name. Connections are NOT copied.
```

<a id="sym-1811446"></a>

## FbxObject::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 261 · prototype

```
FbxObject * FbxObject::Clone(FbxObject::ECloneType pCloneType=eDeepClone,FbxObject * pContainer=NULL,void * pSet=NULL) const
```

Комментарий исходника

```
Creates a clone of this object.
By default, the connections are NOT cloned. If the desired effect is to clone the connections as well, you must clone using the FbxCloneManager 
(refer to this class documentation for further details).

\param pCloneType	    The type of clone to be created. By default, the clone type is eDeepClone.
\param pContainer	    An optional parameter to specify which object will "contain" the new object. By contain, we mean the new object
				    will become a source to the container, connection-wise.
\param pSet           See remark section.
\return			    The new clone, or NULL (if the specified clone type is not supported).
\remark			    When doing either a "deep" or "reference" clone type, the clone will always get its properties values set from
				    the source object properties values. 
\remark               Since this is a virtual function, some classes might do additional tasks.
\remark               The \e pSet argument is not used in the default implementation of this method. Specialized implementations should
                      cast this pointer to FbxCloneManager::CloneSet to have access to the cloned objects so far. Typically, this
                      pointer is set by the clone manager.
```

<a id="sym-1811447"></a>

## FbxObject::IsAReferenceTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 265 · prototype

```
bool FbxObject::IsAReferenceTo() const
```

Комментарий исходника

```
Checks if this object is a reference clone of another object.
\return \c True if this object is a clone of another object, \c false otherwise
```

<a id="sym-1811448"></a>

## FbxObject::GetReferenceTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 269 · prototype

```
FbxObject * FbxObject::GetReferenceTo() const
```

Комментарий исходника

```
If this object is a reference clone, returns the original object (from which the clone originates).
\return The original object, or NULL (if this object is not a reference clone).
```

<a id="sym-1811449"></a>

## FbxObject::IsReferencedBy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 273 · prototype

```
bool FbxObject::IsReferencedBy() const
```

Комментарий исходника

```
Checks if any objects are reference cloned from this object.
\return \c True if there are objects reference cloned from this object, \c false otherwise.
```

<a id="sym-1811450"></a>

## FbxObject::GetReferencedByCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 277 · prototype

```
int FbxObject::GetReferencedByCount() const
```

Комментарий исходника

```
Returns the number of objects that are reference clones of this object.
\return The number of objects that are reference clones of this object.
```

<a id="sym-1811451"></a>

## FbxObject::GetReferencedBy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 282 · prototype

```
FbxObject * FbxObject::GetReferencedBy(int pIndex) const
```

Комментарий исходника

```
Returns a reference clone of this object at the specified index.
\param pIndex	The specified index, valid values are [0, GetReferencedByCount())
\return		The reference clone, or NULL (if pIndex is out of range).
```

<a id="sym-1811452"></a>

## FbxObject::SetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 292 · prototype

```
void FbxObject::SetName(const char * pName)
```

Комментарий исходника

```
Sets the name of this object.
\param pName The object name as a \c NULL terminated string.
```

<a id="sym-1811453"></a>

## FbxObject::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 297 · prototype

```
const char * FbxObject::GetName() const
```

Комментарий исходника

```
Returns the full name of this object.
\return The full name as a \c NULL terminated string.
```

<a id="sym-1811454"></a>

## FbxObject::GetNameWithoutNameSpacePrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 302 · prototype

```
FbxString FbxObject::GetNameWithoutNameSpacePrefix() const
```

Комментарий исходника

```
Returns the name of the object without the namespace qualifier.
\return The object name without the namespace qualifier.
```

<a id="sym-1811455"></a>

## FbxObject::GetNameWithNameSpacePrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 307 · prototype

```
FbxString FbxObject::GetNameWithNameSpacePrefix() const
```

Комментарий исходника

```
Returns the name of the object with the namespace qualifier.
\return The object name with the namespace qualifier.
```

<a id="sym-1811456"></a>

## FbxObject::SetInitialName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 312 · prototype

```
void FbxObject::SetInitialName(const char * pName)
```

Комментарий исходника

```
Sets the initial name of the object.
\param pName The object's initial name as a \c NULL terminated string.
```

<a id="sym-1811457"></a>

## FbxObject::GetInitialName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 317 · prototype

```
const char * FbxObject::GetInitialName() const
```

Комментарий исходника

```
Returns the initial name of the object.
\return The object's initial name as a \c NULL terminated string.
```

<a id="sym-1811458"></a>

## FbxObject::GetNameSpaceOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 322 · prototype

```
FbxString FbxObject::GetNameSpaceOnly()
```

Комментарий исходника

```
Returns the namespace of the object.
\return The object's namespace as a \c NULL terminated string.
```

<a id="sym-1811459"></a>

## FbxObject::SetNameSpace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 327 · prototype

```
void FbxObject::SetNameSpace(FbxString pNameSpace)
```

Комментарий исходника

```
Sets the namespace of the object.
\param pNameSpace The object's namespace as a \c NULL terminated string.
```

<a id="sym-1811460"></a>

## FbxObject::GetNameSpaceArray

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 333 · prototype

```
FbxArray<FbxString * > FbxObject::GetNameSpaceArray(char identifier)
```

Комментарий исходника

```
Returns an array of all the namespaces for this object
\param identifier The identifier of the namespaces.
\return The array of all namespaces.
```

<a id="sym-1811461"></a>

## FbxObject::GetNameOnly

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 338 · prototype

```
FbxString FbxObject::GetNameOnly() const
```

Комментарий исходника

```
Returns only the name (no namespace or prefix) of the object.
\return The name only as a \c NULL terminated string.
```

<a id="sym-1811462"></a>

## FbxObject::GetNameSpacePrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 343 · prototype

```
FbxString FbxObject::GetNameSpacePrefix() const
```

Комментарий исходника

```
Returns the namespace qualifier.
\return The namespace qualifier.
```

<a id="sym-1811463"></a>

## FbxObject::RemovePrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 349 · prototype

```
FbxString FbxObject::RemovePrefix(const char * pName)
```

Комментарий исходника

```
Removes the prefix of pName
\param pName Whose prefix is removed.
\return A temporary string without prefix.
```

<a id="sym-1811464"></a>

## FbxObject::StripPrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 355 · prototype

```
FbxString FbxObject::StripPrefix(FbxString & lName)
```

Комментарий исходника

```
Strips the prefix of pName
\param lName Whose prefix is stripped.
\return lName stripped of its prefix.
```

<a id="sym-1811465"></a>

## FbxObject::StripPrefix

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 361 · prototype

```
FbxString FbxObject::StripPrefix(const char * pName)
```

Комментарий исходника

```
Strips the prefix of pName
\param pName Whose prefix is stripped.
\return A temporary string stripped of its prefix.
```

<a id="sym-1811466"></a>

## FbxObject::GetUniqueID

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 364 · prototype

```
const FbxUInt64 & FbxObject::GetUniqueID() const
```

Комментарий исходника

```
!Returns the unique ID of this object.
```

<a id="sym-1811467"></a>

## FbxObject::GetSelected

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 374 · prototype

```
bool FbxObject::GetSelected()
```

Комментарий исходника

```
Returns if this object is currently in a selected state.
\return \c True if this object is selected, \c false otherwise.
```

<a id="sym-1811468"></a>

## FbxObject::SetSelected

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 379 · prototype

```
void FbxObject::SetSelected(bool pSelected)
```

Комментарий исходника

```
Sets whether this object is currently selected.
\param pSelected The selection flag.
```

<a id="sym-1811469"></a>

## FbxObject::SetUserDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 392 · prototype

```
void FbxObject::SetUserDataPtr(const FbxUInt64 & pUserID,void * pUserData)
```

Комментарий исходника

```
Sets the data pointer for an user data record whose ID is pUserID.
\param pUserID The ID of the user data record. 
\param pUserData The data pointer of the user data record. 
\remarks An user data record is composed of an ID and a data pointer.
If the user data record identified by pUserID does not exist, a new user data record is created and its data pointer is set as pUserData.
```

<a id="sym-1811470"></a>

## FbxObject::GetUserDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 398 · prototype

```
void * FbxObject::GetUserDataPtr(const FbxUInt64 & pUserID) const
```

Комментарий исходника

```
Returns the data pointer of an user data record whose ID is pUserID.
\param pUserID The ID of the user data record.
\return The data pointer of the user data record, \c NULL if the user data record is not found.
```

<a id="sym-1811471"></a>

## FbxObject::SetUserDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 405 · function

```
void FbxObject::SetUserDataPtr(void * pUserData)
```

AST · строки 405–405

```
405 Вызывает SetUserDataPtr(GetUniqueID(), pUserData)
```

<a id="sym-1811472"></a>

## FbxObject::GetUserDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 410 · function

```
void * FbxObject::GetUserDataPtr() const
```

AST · строки 410–410

```
410 Возвращает GetUserDataPtr(GetUniqueID())
```

<a id="sym-1811473"></a>

## FbxObject::ConnectSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 422 · function

```
bool FbxObject::ConnectSrcObject(FbxObject * pObject,FbxConnection::EType pType=FbxConnection::eNone)
```

Возвращает результат RootProperty.ConnectSrcObject с аргументами pObject,pType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает RootProperty.ConnectSrcObject(pObject,pType)
```

<a id="sym-1811474"></a>

## FbxObject::IsConnectedSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 428 · function

```
bool FbxObject::IsConnectedSrcObject(const FbxObject * pObject) const
```

Возвращает результат RootProperty.IsConnectedSrcObject с аргументами pObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает RootProperty.IsConnectedSrcObject(pObject)
```

<a id="sym-1811475"></a>

## FbxObject::DisconnectSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 434 · function

```
bool FbxObject::DisconnectSrcObject(FbxObject * pObject)
```

Возвращает результат RootProperty.DisconnectSrcObject с аргументами pObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает RootProperty.DisconnectSrcObject(pObject)
```

<a id="sym-1811476"></a>

## FbxObject::DisconnectAllSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 439 · function

```
bool FbxObject::DisconnectAllSrcObject()
```

Возвращает результат RootProperty.DisconnectAllSrcObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–439

```
439 Возвращает RootProperty.DisconnectAllSrcObject()
```

<a id="sym-1811477"></a>

## FbxObject::DisconnectAllSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 445 · function

```
bool FbxObject::DisconnectAllSrcObject(const FbxCriteria & pCriteria)
```

Возвращает результат RootProperty.DisconnectAllSrcObject с аргументами pCriteria. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–445

```
445 Возвращает RootProperty.DisconnectAllSrcObject(pCriteria)
```

<a id="sym-1811478"></a>

## FbxObject::GetSrcObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 450 · function

```
int FbxObject::GetSrcObjectCount() const
```

Возвращает результат RootProperty.GetSrcObjectCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–450

```
450 Возвращает RootProperty.GetSrcObjectCount()
```

<a id="sym-1811479"></a>

## FbxObject::GetSrcObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 456 · function

```
int FbxObject::GetSrcObjectCount(const FbxCriteria & pCriteria) const
```

Возвращает результат RootProperty.GetSrcObjectCount с аргументами pCriteria. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–456

```
456 Возвращает RootProperty.GetSrcObjectCount(pCriteria)
```

<a id="sym-1811480"></a>

## FbxObject::GetSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 462 · function

```
FbxObject * FbxObject::GetSrcObject(int pIndex=0) const
```

Возвращает результат RootProperty.GetSrcObject с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает RootProperty.GetSrcObject(pIndex)
```

<a id="sym-1811481"></a>

## FbxObject::GetSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 469 · function

```
FbxObject * FbxObject::GetSrcObject(const FbxCriteria & pCriteria,int pIndex=0) const
```

Возвращает результат RootProperty.GetSrcObject с аргументами pCriteria,pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–469

```
469 Возвращает RootProperty.GetSrcObject(pCriteria,pIndex)
```

<a id="sym-1811482"></a>

## FbxObject::FindSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 476 · function

```
FbxObject * FbxObject::FindSrcObject(const char * pName,int pStartIndex=0) const
```

Возвращает результат RootProperty.FindSrcObject с аргументами pName,pStartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–476

```
476 Возвращает RootProperty.FindSrcObject(pName,pStartIndex)
```

<a id="sym-1811483"></a>

## FbxObject::FindSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 484 · function

```
FbxObject * FbxObject::FindSrcObject(const FbxCriteria & pCriteria,const char * pName,int pStartIndex=0) const
```

Возвращает результат RootProperty.FindSrcObject с аргументами pCriteria,pName,pStartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–484

```
484 Возвращает RootProperty.FindSrcObject(pCriteria,pName,pStartIndex)
```

<a id="sym-1811484"></a>

## FbxObject::DisconnectAllSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 488 · function

```
bool FbxObject::DisconnectAllSrcObject()
```

AST · строки 488–488

```
488 Возвращает RootProperty.DisconnectAllSrcObject(FbxCriteria::ObjectType(T::ClassId))
```

<a id="sym-1811485"></a>

## FbxObject::DisconnectAllSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 493 · function

```
bool FbxObject::DisconnectAllSrcObject(const FbxCriteria & pCriteria)
```

AST · строки 493–493

```
493 Возвращает RootProperty.DisconnectAllSrcObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria)
```

<a id="sym-1811486"></a>

## FbxObject::GetSrcObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 497 · function

```
int FbxObject::GetSrcObjectCount() const
```

AST · строки 497–497

```
497 Возвращает RootProperty.GetSrcObjectCount(FbxCriteria::ObjectType(T::ClassId))
```

<a id="sym-1811487"></a>

## FbxObject::GetSrcObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 502 · function

```
int FbxObject::GetSrcObjectCount(const FbxCriteria & pCriteria) const
```

AST · строки 502–502

```
502 Возвращает RootProperty.GetSrcObjectCount(FbxCriteria::ObjectType(T::ClassId) && pCriteria)
```

<a id="sym-1811488"></a>

## FbxObject::GetSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 507 · function

```
T * FbxObject::GetSrcObject(int pIndex=0) const
```

AST · строки 507–507

```
507 Возвращает (T*)RootProperty.GetSrcObject(FbxCriteria::ObjectType(T::ClassId), pIndex)
```

<a id="sym-1811489"></a>

## FbxObject::GetSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 513 · function

```
T * FbxObject::GetSrcObject(const FbxCriteria & pCriteria,int pIndex=0) const
```

AST · строки 513–513

```
513 Возвращает (T*)RootProperty.GetSrcObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria, pIndex)
```

<a id="sym-1811490"></a>

## FbxObject::FindSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 519 · function

```
T * FbxObject::FindSrcObject(const char * pName,int pStartIndex=0) const
```

AST · строки 519–519

```
519 Возвращает (T*)RootProperty.FindSrcObject(FbxCriteria::ObjectType(T::ClassId), pName, pStartIndex)
```

<a id="sym-1811491"></a>

## FbxObject::FindSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 526 · function

```
T * FbxObject::FindSrcObject(const FbxCriteria & pCriteria,const char * pName,int pStartIndex=0) const
```

AST · строки 526–526

```
526 Возвращает (T*)RootProperty.FindSrcObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria, pName, pStartIndex)
```

<a id="sym-1811492"></a>

## FbxObject::ConnectDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 533 · function

```
bool FbxObject::ConnectDstObject(FbxObject * pObject,FbxConnection::EType pType=FbxConnection::eNone)
```

Возвращает результат RootProperty.ConnectDstObject с аргументами pObject,pType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–533

```
533 Возвращает RootProperty.ConnectDstObject(pObject,pType)
```

<a id="sym-1811493"></a>

## FbxObject::IsConnectedDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 539 · function

```
bool FbxObject::IsConnectedDstObject(const FbxObject * pObject) const
```

Возвращает результат RootProperty.IsConnectedDstObject с аргументами pObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–539

```
539 Возвращает RootProperty.IsConnectedDstObject(pObject)
```

<a id="sym-1811494"></a>

## FbxObject::DisconnectDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 545 · function

```
bool FbxObject::DisconnectDstObject(FbxObject * pObject)
```

Возвращает результат RootProperty.DisconnectDstObject с аргументами pObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–545

```
545 Возвращает RootProperty.DisconnectDstObject(pObject)
```

<a id="sym-1811495"></a>

## FbxObject::DisconnectAllDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 550 · function

```
bool FbxObject::DisconnectAllDstObject()
```

Возвращает результат RootProperty.DisconnectAllDstObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–550

```
550 Возвращает RootProperty.DisconnectAllDstObject()
```

<a id="sym-1811496"></a>

## FbxObject::DisconnectAllDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 556 · function

```
bool FbxObject::DisconnectAllDstObject(const FbxCriteria & pCriteria)
```

Возвращает результат RootProperty.DisconnectAllDstObject с аргументами pCriteria. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–556

```
556 Возвращает RootProperty.DisconnectAllDstObject(pCriteria)
```

<a id="sym-1811497"></a>

## FbxObject::GetDstObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 561 · function

```
int FbxObject::GetDstObjectCount() const
```

Возвращает результат RootProperty.GetDstObjectCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–561

```
561 Возвращает RootProperty.GetDstObjectCount()
```

<a id="sym-1811498"></a>

## FbxObject::GetDstObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 567 · function

```
int FbxObject::GetDstObjectCount(const FbxCriteria & pCriteria) const
```

Возвращает результат RootProperty.GetDstObjectCount с аргументами pCriteria. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–567

```
567 Возвращает RootProperty.GetDstObjectCount(pCriteria)
```

<a id="sym-1811499"></a>

## FbxObject::GetDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 573 · function

```
FbxObject * FbxObject::GetDstObject(int pIndex=0) const
```

Возвращает результат RootProperty.GetDstObject с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–573

```
573 Возвращает RootProperty.GetDstObject(pIndex)
```

<a id="sym-1811500"></a>

## FbxObject::GetDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 580 · function

```
FbxObject * FbxObject::GetDstObject(const FbxCriteria & pCriteria,int pIndex=0) const
```

Возвращает результат RootProperty.GetDstObject с аргументами pCriteria,pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–580

```
580 Возвращает RootProperty.GetDstObject(pCriteria,pIndex)
```

<a id="sym-1811501"></a>

## FbxObject::FindDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 587 · function

```
FbxObject * FbxObject::FindDstObject(const char * pName,int pStartIndex=0) const
```

Возвращает результат RootProperty.FindDstObject с аргументами pName,pStartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–587

```
587 Возвращает RootProperty.FindDstObject(pName,pStartIndex)
```

<a id="sym-1811502"></a>

## FbxObject::FindDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 595 · function

```
FbxObject * FbxObject::FindDstObject(const FbxCriteria & pCriteria,const char * pName,int pStartIndex=0) const
```

Возвращает результат RootProperty.FindDstObject с аргументами pCriteria,pName,pStartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–595

```
595 Возвращает RootProperty.FindDstObject(pCriteria,pName,pStartIndex)
```

<a id="sym-1811503"></a>

## FbxObject::DisconnectAllDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 599 · function

```
bool FbxObject::DisconnectAllDstObject()
```

AST · строки 599–599

```
599 Возвращает RootProperty.DisconnectAllDstObject(FbxCriteria::ObjectType(T::ClassId))
```

<a id="sym-1811504"></a>

## FbxObject::DisconnectAllDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 604 · function

```
bool FbxObject::DisconnectAllDstObject(const FbxCriteria & pCriteria)
```

AST · строки 604–604

```
604 Возвращает RootProperty.DisconnectAllDstObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria)
```

<a id="sym-1811505"></a>

## FbxObject::GetDstObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 608 · function

```
int FbxObject::GetDstObjectCount() const
```

AST · строки 608–608

```
608 Возвращает RootProperty.GetDstObjectCount(FbxCriteria::ObjectType(T::ClassId))
```

<a id="sym-1811506"></a>

## FbxObject::GetDstObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 613 · function

```
int FbxObject::GetDstObjectCount(const FbxCriteria & pCriteria) const
```

AST · строки 613–613

```
613 Возвращает RootProperty.GetDstObjectCount(FbxCriteria::ObjectType(T::ClassId) && pCriteria)
```

<a id="sym-1811507"></a>

## FbxObject::GetDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 618 · function

```
T * FbxObject::GetDstObject(int pIndex=0) const
```

AST · строки 618–618

```
618 Возвращает (T*)RootProperty.GetDstObject(FbxCriteria::ObjectType(T::ClassId), pIndex)
```

<a id="sym-1811508"></a>

## FbxObject::GetDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 624 · function

```
T * FbxObject::GetDstObject(const FbxCriteria & pCriteria,int pIndex=0) const
```

AST · строки 624–624

```
624 Возвращает (T*)RootProperty.GetDstObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria, pIndex)
```

<a id="sym-1811509"></a>

## FbxObject::FindDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 630 · function

```
T * FbxObject::FindDstObject(const char * pName,int pStartIndex=0) const
```

AST · строки 630–630

```
630 Возвращает (T*)RootProperty.FindDstObject(FbxCriteria::ObjectType(T::ClassId), pName, pStartIndex)
```

<a id="sym-1811510"></a>

## FbxObject::FindDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 637 · function

```
T * FbxObject::FindDstObject(const FbxCriteria & pCriteria,const char * pName,int pStartIndex=0) const
```

AST · строки 637–637

```
637 Возвращает (T*)RootProperty.FindDstObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria, pName, pStartIndex)
```

<a id="sym-1811511"></a>

## FbxObject::GetFirstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 647 · function

```
FbxProperty FbxObject::GetFirstProperty() const
```

Возвращает результат RootProperty.GetFirstDescendent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает RootProperty.GetFirstDescendent()
```

<a id="sym-1811512"></a>

## FbxObject::GetNextProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 656 · function

```
FbxProperty FbxObject::GetNextProperty(const FbxProperty & pProperty) const
```

Возвращает результат RootProperty.GetNextDescendent с аргументами pProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает RootProperty.GetNextDescendent(pProperty)
```

<a id="sym-1811513"></a>

## FbxObject::FindProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 666 · function

```
FbxProperty FbxObject::FindProperty(const char * pName,bool pCaseSensitive=true) const
```

Возвращает результат RootProperty.Find с аргументами pName, pCaseSensitive . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает RootProperty.Find(pName, pCaseSensitive )
```

<a id="sym-1811514"></a>

## FbxObject::FindProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 677 · function

```
FbxProperty FbxObject::FindProperty(const char * pName,const FbxDataType & pDataType,bool pCaseSensitive=true) const
```

Возвращает результат RootProperty.Find с аргументами pName, pDataType, pCaseSensitive . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает RootProperty.Find(pName, pDataType, pCaseSensitive )
```

<a id="sym-1811515"></a>

## FbxObject::FindPropertyHierarchical

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 688 · function

```
FbxProperty FbxObject::FindPropertyHierarchical(const char * pName,bool pCaseSensitive=true) const
```

Возвращает результат RootProperty.FindHierarchical с аргументами pName, pCaseSensitive . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает RootProperty.FindHierarchical(pName, pCaseSensitive )
```

<a id="sym-1811516"></a>

## FbxObject::FindPropertyHierarchical

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 700 · function

```
FbxProperty FbxObject::FindPropertyHierarchical(const char * pName,const FbxDataType & pDataType,bool pCaseSensitive=true) const
```

Возвращает результат RootProperty.FindHierarchical с аргументами pName, pDataType, pCaseSensitive . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–703

```
702 Возвращает RootProperty.FindHierarchical(pName, pDataType, pCaseSensitive )
```

<a id="sym-1811517"></a>

## FbxObject::GetClassRootProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 709 · prototype

```
FbxProperty FbxObject::GetClassRootProperty()
```

Комментарий исходника

```
Returns the class root property.
\return The class root property if it exists, else an invalid FbxProperty. See FbxProperty::IsValid().
\remarks Class FbxObject and its sub-classes all have a class root property. This class root property contains basic information about the class type, such as the class name.
```

<a id="sym-1811518"></a>

## FbxObject::ConnectSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 715 · function

```
bool FbxObject::ConnectSrcProperty(const FbxProperty & pProperty)
```

Возвращает результат RootProperty.ConnectSrcProperty с аргументами pProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–715

```
715 Возвращает RootProperty.ConnectSrcProperty(pProperty)
```

<a id="sym-1811519"></a>

## FbxObject::IsConnectedSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 721 · function

```
bool FbxObject::IsConnectedSrcProperty(const FbxProperty & pProperty)
```

Возвращает результат RootProperty.IsConnectedSrcProperty с аргументами pProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–721

```
721 Возвращает RootProperty.IsConnectedSrcProperty(pProperty)
```

<a id="sym-1811520"></a>

## FbxObject::DisconnectSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 727 · function

```
bool FbxObject::DisconnectSrcProperty(const FbxProperty & pProperty)
```

Возвращает результат RootProperty.DisconnectSrcProperty с аргументами pProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает RootProperty.DisconnectSrcProperty(pProperty)
```

<a id="sym-1811521"></a>

## FbxObject::GetSrcPropertyCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 732 · function

```
int FbxObject::GetSrcPropertyCount() const
```

Возвращает результат RootProperty.GetSrcPropertyCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–732

```
732 Возвращает RootProperty.GetSrcPropertyCount()
```

<a id="sym-1811522"></a>

## FbxObject::GetSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 738 · function

```
FbxProperty FbxObject::GetSrcProperty(int pIndex=0) const
```

Возвращает результат RootProperty.GetSrcProperty с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–738

```
738 Возвращает RootProperty.GetSrcProperty(pIndex)
```

<a id="sym-1811523"></a>

## FbxObject::FindSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 745 · function

```
FbxProperty FbxObject::FindSrcProperty(const char * pName,int pStartIndex=0) const
```

Возвращает результат RootProperty.FindSrcProperty с аргументами pName,pStartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–745

```
745 Возвращает RootProperty.FindSrcProperty(pName,pStartIndex)
```

<a id="sym-1811524"></a>

## FbxObject::ConnectDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 751 · function

```
bool FbxObject::ConnectDstProperty(const FbxProperty & pProperty)
```

Возвращает результат RootProperty.ConnectDstProperty с аргументами pProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–751

```
751 Возвращает RootProperty.ConnectDstProperty(pProperty)
```

<a id="sym-1811525"></a>

## FbxObject::IsConnectedDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 757 · function

```
bool FbxObject::IsConnectedDstProperty(const FbxProperty & pProperty)
```

Возвращает результат RootProperty.IsConnectedDstProperty с аргументами pProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–757

```
757 Возвращает RootProperty.IsConnectedDstProperty(pProperty)
```

<a id="sym-1811526"></a>

## FbxObject::DisconnectDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 763 · function

```
bool FbxObject::DisconnectDstProperty(const FbxProperty & pProperty)
```

Возвращает результат RootProperty.DisconnectDstProperty с аргументами pProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–763

```
763 Возвращает RootProperty.DisconnectDstProperty(pProperty)
```

<a id="sym-1811527"></a>

## FbxObject::GetDstPropertyCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 768 · function

```
int FbxObject::GetDstPropertyCount() const
```

Возвращает результат RootProperty.GetDstPropertyCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–768

```
768 Возвращает RootProperty.GetDstPropertyCount()
```

<a id="sym-1811528"></a>

## FbxObject::GetDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 774 · function

```
FbxProperty FbxObject::GetDstProperty(int pIndex=0) const
```

Возвращает результат RootProperty.GetDstProperty с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–774

```
774 Возвращает RootProperty.GetDstProperty(pIndex)
```

<a id="sym-1811529"></a>

## FbxObject::FindDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 781 · function

```
FbxProperty FbxObject::FindDstProperty(const char * pName,int pStartIndex=0) const
```

Возвращает результат RootProperty.FindDstProperty с аргументами pName,pStartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–781

```
781 Возвращает RootProperty.FindDstProperty(pName,pStartIndex)
```

<a id="sym-1811530"></a>

## FbxObject::ContentUnload

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 800 · prototype

```
int FbxObject::ContentUnload()
```

Комментарий исходника

```
Unloads this object's content using the offload peripheral that is currently set in the document
then flushes it from memory.
\return 2 if the object's content is already unloaded or 1 if
        this object's content has been successfully unloaded to the current
        peripheral.

\remarks If the content is locked more than once, or the peripheral cannot handle
        this object's unloading, or if an error occurs, this method returns 0 and does not flush the content.
```

<a id="sym-1811531"></a>

## FbxObject::ContentLoad

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 808 · prototype

```
int FbxObject::ContentLoad()
```

Комментарий исходника

```
Loads this object's content using the offload peripheral that is currently set in the document.
\return 1 if this object's content has been successfully loaded from the current
        peripheral, 2 if the content is already loaded, and 0 if an error occurs or
        the object's content is locked.
\remarks On a successful Load attempt, the object content is locked.
```

<a id="sym-1811532"></a>

## FbxObject::ContentIsLoaded

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 815 · prototype

```
bool FbxObject::ContentIsLoaded() const
```

Комментарий исходника

```
Judges if this object's content is loaded.
\return \c True if this object's content is loaded, \c false otherwise.
\remarks An object that has not been filled yet must be considered
unloaded.
```

<a id="sym-1811533"></a>

## FbxObject::ContentDecrementLockCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 820 · prototype

```
void FbxObject::ContentDecrementLockCount()
```

Комментарий исходника

```
Decreases the content lock count of an object. If the content lock count of an object
is greater than 0, the content of the object is considered locked.
```

<a id="sym-1811534"></a>

## FbxObject::ContentIncrementLockCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 825 · prototype

```
void FbxObject::ContentIncrementLockCount()
```

Комментарий исходника

```
Increases the content lock count of an object. If the content lock count of an object
is greater than 0, the content of the object is considered locked.
```

<a id="sym-1811535"></a>

## FbxObject::ContentIsLocked

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 833 · prototype

```
bool FbxObject::ContentIsLocked() const
```

Комментарий исходника

```
Judges if this object's content is locked. The content is considered locked if the content lock count
is greater than 0
\return \c True if this object's content is locked, \c false otherwise.
\remarks A locked state prevents the object content from being unloaded from memory but
does not block the loading.
```

<a id="sym-1811536"></a>

## FbxObject::ContentWriteTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 840 · prototype

```
bool FbxObject::ContentWriteTo(FbxStream & pStream) const
```

Комментарий исходника

```
Writes the content of the object to the given stream.
\param pStream The destination stream.
\return \c True if the content is successfully processed
by the receiving stream, \c false otherwise.
```

<a id="sym-1811537"></a>

## FbxObject::ContentReadFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 847 · prototype

```
bool FbxObject::ContentReadFrom(const FbxStream & pStream)
```

Комментарий исходника

```
Reads the content of the object from the given stream.
\param pStream The source stream.
\return \c True if the object fills itself with the received data
from the stream successfully, \c false otherwise.
```

<a id="sym-1811538"></a>

## FbxObject::EmitMessage

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 858 · prototype

```
void FbxObject::EmitMessage(FbxMessage * pMessage) const
```

Комментарий исходника

```
Emits a message in all available message emitters in the document or SDK manager.
\param pMessage The message to emit. 
\remarks The ownership of the message is transferred, don't delete it.
```

<a id="sym-1811539"></a>

## FbxObject::Localize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 871 · prototype

```
const char * FbxObject::Localize(const char * pID,const char * pDefault=NULL) const
```

Комментарий исходника

```
Localization helper function, it calls the implementation of FBX SDK manager.
Sub-classes that manage their own localization could over-ride this function.
\param pID The identifier of the text to be localized.
\param pDefault The default text. Uses pID as the default text if pDefault is NULL.
\return The localized text or the default text if the text can't be localized, .
```

<a id="sym-1811540"></a>

## FbxObject::GetParentLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 881 · prototype

```
FbxLibrary * FbxObject::GetParentLibrary() const
```

Комментарий исходника

```
Returns a handle on the parent library of this object.
\return The parent library of this object, or \c NULL if the parent library doesn't exist.
```

<a id="sym-1811541"></a>

## FbxObject::AddImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 888 · prototype

```
bool FbxObject::AddImplementation(FbxImplementation * pImplementation)
```

Комментарий исходника

```
Adds an implementation.
\param pImplementation The implementation to be added.
\return \c True on success, \c false otherwise.
\remarks To succeed this function must be called with an implementation that has not already been added to this node.
```

<a id="sym-1811542"></a>

## FbxObject::RemoveImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 895 · prototype

```
bool FbxObject::RemoveImplementation(FbxImplementation * pImplementation)
```

Комментарий исходника

```
Removes an implementation.
\param pImplementation The implementation to be removed.
\return \c True on success, \c false otherwise.
\remarks To succeed this function must be called with an implementation that has already been added to this node.
```

<a id="sym-1811543"></a>

## FbxObject::HasDefaultImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 900 · prototype

```
bool FbxObject::HasDefaultImplementation(void) const
```

Комментарий исходника

```
Determines if this shading node has a default implementation.
\return \c True if this shading node has a default implementation, \c false otherwise.
```

<a id="sym-1811544"></a>

## FbxObject::GetDefaultImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 905 · prototype

```
FbxImplementation * FbxObject::GetDefaultImplementation(void) const
```

Комментарий исходника

```
Returns the default implementation of this shading node.
\return The default implementation of this shading node.
```

<a id="sym-1811545"></a>

## FbxObject::SetDefaultImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 913 · prototype

```
bool FbxObject::SetDefaultImplementation(FbxImplementation * pImplementation)
```

Комментарий исходника

```
Sets the default implementation of this shading node.
\param pImplementation The implementation to be set.
\return \c True on success, \c false otherwise.
\remarks To succeed this function must be called with an implementation that has already been added to this node.
Only the implementation which has already been added can be set as the default implementation.
```

<a id="sym-1811546"></a>

## FbxObject::GetImplementationCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 919 · prototype

```
int FbxObject::GetImplementationCount(const FbxImplementationFilter * pCriteria=NULL) const
```

Комментарий исходника

```
Returns the number of implementations that satisfy a given criteria.
\param pCriteria The given criteria.
\returns The number of implementations.
```

<a id="sym-1811547"></a>

## FbxObject::GetImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 926 · prototype

```
FbxImplementation * FbxObject::GetImplementation(int pIndex,const FbxImplementationFilter * pCriteria=NULL) const
```

Комментарий исходника

```
Returns the implementation at the specified index that satisfies the given criteria.
\param pIndex The specified index.
\param pCriteria The given criteria.
\return The implementation at the specified index, NULL if not found.
```

<a id="sym-1811548"></a>

## FbxObject::GetUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 937 · prototype

```
FbxString FbxObject::GetUrl() const
```

Комментарий исходника

```
Returns the URL of this object.
\return The URL of this object.
\remarks The URL indicates where the object is stored.
```

<a id="sym-1811549"></a>

## FbxObject::SetUrl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 944 · prototype

```
bool FbxObject::SetUrl(const char * pUrl)
```

Комментарий исходника

```
Sets the URL of this object.
\param pUrl The URL to be set.
\return \c True on success, \c false otherwise.
\remarks The URL indicates where the object is stored.
```

<a id="sym-1811550"></a>

## FbxObject::SetRuntimeClassId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 951 · prototype

```
void FbxObject::SetRuntimeClassId(const FbxClassId & pClassId)
```

Комментарий исходника

```
Set the run-time ClassId for this class. In most contexts, users do not have to change the run-time ClassId, they are automatically generated when registered a new class during run-time.
\param pClassId	The ClassId to set as the run-time ClassId for this object.
```

<a id="sym-1811551"></a>

## FbxObject::GetRuntimeClassId

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 955 · prototype

```
FbxClassId FbxObject::GetRuntimeClassId() const
```

Комментарий исходника

```
Retrieve the run-time ClassId for this object.
\return The run-time ClassId for this object.
```

<a id="sym-1811552"></a>

## FbxObject::IsRuntime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 961 · prototype

```
bool FbxObject::IsRuntime(const FbxClassId & pClassId) const
```

Комментарий исходника

```
Test if this class is a hierarchical children of the specified class type. This test will be performed on the run-time class registered with the FBX SDK Manager rather than the static ClassId generated at compile time.
\param pClassId	The class type to test against self.
\return			True if the object is a hierarchical children of the type specified.
\remarks			This function will perform a complete search until it reaches the top level class, but it will stop as soon as one ClassId matches the test.
```

<a id="sym-1811553"></a>

## FbxObject::IsRuntimePlug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 965 · prototype

```
bool FbxObject::IsRuntimePlug() const
```

Комментарий исходника

```
Find out if the ClassId was registered during run-time rather than at compile time.
\return True if the run-time ClassId is inequal to the ClassId.
```

<a id="sym-1811554"></a>

## FbxObject::Compact

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 970 · prototype

```
void FbxObject::Compact()
```

Комментарий исходника

```
Compact the memory used by this object.
\remark Note that this function might not result in saved memory because it depends if the sub-class implements it, or if any memory can actually be saved.
```

<a id="sym-1811555"></a>

## FbxObject::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 979 · prototype

```
void FbxObject::Construct(const FbxObject * pFrom)
```

Комментарий исходника

```
Optional constructor override, automatically called by default constructor.
\param pFrom	If not null, the function must take it into account like a copy constructor.
\remark		In case it is decided to override this function, do not forget to call ParentClass::Construct(pFrom) at the beginning.
```

<a id="sym-1811556"></a>

## FbxObject::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 984 · prototype

```
void FbxObject::ConstructProperties(bool pForceSet)
```

Комментарий исходника

```
Optional property constructor override, automatically called by default constructor.
\param pForceSet	If the property value must be set regardless of default value.
\remark			If your object have properties, they must be initialized in this function.
```

<a id="sym-1811557"></a>

## FbxObject::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 989 · prototype

```
void FbxObject::Destruct(bool pRecursive)
```

Комментарий исходника

```
Optional destructor override, automatically called by default destructor.
\param pRecursive	If true, children objects should be destroyed as well.
\remark			In case it is decided to override this function, do not forget to call ParentClass::Destruct(pResursive) at the end.
```

<a id="sym-1811558"></a>

## FbxObject::ContentClear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 993 · prototype

```
void FbxObject::ContentClear()
```

Комментарий исходника

```
Clears this object's content from memory. This method must be overridden in the derived classes.
\remark This method is called by ContentUnload() if the object content's unloading is successful.
```

<a id="sym-1811559"></a>

## FbxObject::GetPeripheral

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 998 · prototype

```
FbxPeripheral * FbxObject::GetPeripheral()
```

Комментарий исходника

```
Retrieves the peripheral of that object.
\return	The current peripheral for that object
\remark	A peripheral manipulates the content of an object. For instance, a peripheral can load the connections of an object on demand.
```

<a id="sym-1811560"></a>

## FbxObject::Compare

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1005 · prototype

```
bool FbxObject::Compare(FbxObject * pOtherObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811561"></a>

## FbxObject::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1010 · prototype

```
bool FbxObject::operator ==(const FbxObject & pObject)
```

Комментарий исходника

```
Basic comparison operator implementation. It simply compare property values between source and target.
NOTE: If a property cannot be found on one of the object, the comparison fails (return false).
Different classid will fail comparison as well as different property count. Reference properties are not compared.
```

<a id="sym-1811562"></a>

## FbxObject::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1011 · prototype

```
bool FbxObject::operator !=(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811563"></a>

## FbxObject::SetDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1013 · prototype

```
void FbxObject::SetDocument(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811564"></a>

## FbxObject::GetPropertyHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1015 · function

```
FbxPropertyHandle & FbxObject::GetPropertyHandle()
```

Границы Ctags · строки 1015–1015

```
1015 Возвращает RootProperty.mPropertyHandle
```

<a id="sym-1811565"></a>

## FbxObject::GetTypeName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1020 · prototype

```
const char * FbxObject::GetTypeName() const
```

Комментарий исходника

```
Important note: If this function is not implemented, the pFileSubTypeName string used when registering your
class via FbxManager::RegisterFbxClass will be used instead. This makes it useless to re-implement this
function if you do not intend to return a different string for the same class.
```

<a id="sym-1811566"></a>

## FbxObject::GetTypeFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1021 · prototype

```
FbxStringList FbxObject::GetTypeFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811567"></a>

## FbxObject::WipeAllConnections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1026 · prototype

```
void FbxObject::WipeAllConnections()
```

Комментарий исходника

```
This function will go as deep as possible to clear the Connection list without sending
notifications to the connections to give them the chance to Disconnect themselves.
This is a bypass of the intended workflow and should be used with care.
```

<a id="sym-1811568"></a>

## FbxObject::SetWipeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1029 · prototype

```
void FbxObject::SetWipeMode(bool pState)
```

Комментарий исходника

```
Used as global flag to modify the behavior of FbxObject::Destruct() during a ForceKill() on the scene. This is for internal use.
```

<a id="sym-1811569"></a>

## FbxObject::GetWipeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1030 · prototype

```
bool FbxObject::GetWipeMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811570"></a>

## FbxObject::FbxObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1033 · prototype

```
FbxObject::FbxObject(FbxManager & pManager,const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811571"></a>

## FbxObject::ConnectNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1042 · prototype

```
bool FbxObject::ConnectNotify(const FbxConnectEvent & pEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811572"></a>

## FbxObject::PropertyNotify

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1043 · prototype

```
bool FbxObject::PropertyNotify(EPropertyNotifyType pType,FbxProperty & pProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811573"></a>

## FbxObject::Copyable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1044 · prototype

```
bool FbxObject::Copyable(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811574"></a>

## FbxObject::CopyPropertiesFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1047 · prototype

```
void FbxObject::CopyPropertiesFrom(const FbxObject & pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811575"></a>

## FbxObject::SetClassRootProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1048 · prototype

```
void FbxObject::SetClassRootProperty(FbxProperty & lProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811576"></a>

## FbxObject::GetFlatPropertyCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1049 · prototype

```
int FbxObject::GetFlatPropertyCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811577"></a>

## FbxIterator::FbxIterator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1075 · function

```
FbxIterator::FbxIterator(const FbxObject * pObject)
```

AST · строки 1075–1075

```
1075 Инициализирует — : mObject(pObject)
1075 Пустое тело функции.
```

<a id="sym-1811578"></a>

## FbxIterator::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1080 · function

```
const FbxProperty & FbxIterator::GetFirst()
```

Границы Ctags · строки 1080–1080

```
1080 Записывает в mProperty значение mObject->GetFirstProperty()
1080 Возвращает mProperty
```

<a id="sym-1811579"></a>

## FbxIterator::GetNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1085 · function

```
const FbxProperty & FbxIterator::GetNext()
```

Границы Ctags · строки 1085–1085

```
1085 Записывает в mProperty значение mObject->GetNextProperty(mProperty)
1085 Возвращает mProperty
```

<a id="sym-1811580"></a>

## FbxIteratorSrcBase::FbxIteratorSrcBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1103 · function

```
FbxIteratorSrcBase::FbxIteratorSrcBase(FbxProperty & pProperty,FbxClassId pClassId)
```

AST · строки 1103–1110

```
1103 Инициализирует — : mProperty(pProperty), mClassId(pClassId), mSize(0), mIndex(-1)
1109 Вызывает ResetToBegin()
```

<a id="sym-1811581"></a>

## FbxIteratorSrcBase::FbxIteratorSrcBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1117 · function

```
FbxIteratorSrcBase::FbxIteratorSrcBase(FbxObject * pObject,FbxClassId pClassId)
```

AST · строки 1117–1124

```
1117 Инициализирует — : mProperty(pObject->RootProperty), mClassId(pClassId), mSize(0), mIndex(-1)
1123 Вызывает ResetToBegin()
```

<a id="sym-1811582"></a>

## FbxIteratorSrcBase::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1130 · function

```
FbxObject * FbxIteratorSrcBase::GetFirst()
```

AST · строки 1130–1134

```
1132 Вызывает ResetToBegin()
1133 Возвращает GetNext()
```

<a id="sym-1811583"></a>

## FbxIteratorSrcBase::GetNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1140 · function

```
FbxObject * FbxIteratorSrcBase::GetNext()
```

AST · строки 1140–1144

```
1142 Операция — mIndex++
1143 Возвращает ((mIndex>=0) && (mIndex<mSize)) ? mProperty.GetSrcObject(FbxCriteria::ObjectType(mClassId), mIndex) : NULL
```

<a id="sym-1811584"></a>

## FbxIteratorSrcBase::GetSafeNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1151 · function

```
FbxObject * FbxIteratorSrcBase::GetSafeNext()
```

AST · строки 1151–1155

```
1153 Записывает в mSize значение mProperty.GetSrcObjectCount(FbxCriteria::ObjectType(mClassId))
1154 Возвращает GetNext()
```

<a id="sym-1811585"></a>

## FbxIteratorSrcBase::GetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1161 · function

```
FbxObject * FbxIteratorSrcBase::GetLast()
```

AST · строки 1161–1165

```
1163 Вызывает ResetToEnd()
1164 Возвращает GetPrevious()
```

<a id="sym-1811586"></a>

## FbxIteratorSrcBase::GetPrevious

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1171 · function

```
FbxObject * FbxIteratorSrcBase::GetPrevious()
```

AST · строки 1171–1175

```
1173 Операция — mIndex--
1174 Возвращает ((mIndex>=0) && (mIndex<mSize)) ? mProperty.GetSrcObject(FbxCriteria::ObjectType(mClassId), mIndex) : NULL
```

<a id="sym-1811587"></a>

## FbxIteratorSrcBase::GetSafePrevious

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1183 · function

```
FbxObject * FbxIteratorSrcBase::GetSafePrevious()
```

AST · строки 1183–1188

```
1185 Записывает в mSize значение mProperty.GetSrcObjectCount(FbxCriteria::ObjectType(mClassId))
1186 Цикл с условием — while (mIndex>mSize)
1186   Операция — mIndex--
1187 Возвращает GetPrevious()
```

<a id="sym-1811588"></a>

## FbxIteratorSrcBase::ResetToBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1194 · function

```
void FbxIteratorSrcBase::ResetToBegin()
```

AST · строки 1194–1198

```
1196 Записывает в mSize значение mProperty.GetSrcObjectCount(FbxCriteria::ObjectType(mClassId))
1197 Записывает в mIndex значение -1
```

<a id="sym-1811589"></a>

## FbxIteratorSrcBase::ResetToEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1203 · function

```
void FbxIteratorSrcBase::ResetToEnd()
```

AST · строки 1203–1207

```
1205 Записывает в mSize значение mProperty.GetSrcObjectCount(FbxCriteria::ObjectType(mClassId))
1206 Записывает в mIndex значение mSize
```

<a id="sym-1811590"></a>

## FbxIteratorSrc::FbxIteratorSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1227 · function

```
FbxIteratorSrc::FbxIteratorSrc(FbxObject * pObject)
```

AST · строки 1227–1227

```
1227 Инициализирует — : FbxIteratorSrcBase(pObject,Type::ClassId)
1227 Пустое тело функции.
```

<a id="sym-1811591"></a>

## FbxIteratorSrc::FbxIteratorSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1233 · function

```
FbxIteratorSrc::FbxIteratorSrc(FbxProperty & pProperty)
```

AST · строки 1233–1233

```
1233 Инициализирует — : FbxIteratorSrcBase(pProperty,Type::ClassId)
1233 Пустое тело функции.
```

<a id="sym-1811592"></a>

## FbxIteratorSrc::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1239 · function

```
Type * FbxIteratorSrc::GetFirst()
```

AST · строки 1239–1239

```
1239 Возвращает (Type*)FbxIteratorSrcBase::GetFirst()
```

<a id="sym-1811593"></a>

## FbxIteratorSrc::GetNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1245 · function

```
Type * FbxIteratorSrc::GetNext()
```

AST · строки 1245–1245

```
1245 Возвращает (Type*)FbxIteratorSrcBase::GetNext()
```

<a id="sym-1811594"></a>

## FbxIteratorSrc::GetSafeNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1252 · function

```
Type * FbxIteratorSrc::GetSafeNext()
```

AST · строки 1252–1252

```
1252 Возвращает (Type*)FbxIteratorSrcBase::GetSafeNext()
```

<a id="sym-1811595"></a>

## FbxIteratorSrc::GetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1258 · function

```
Type * FbxIteratorSrc::GetLast()
```

AST · строки 1258–1258

```
1258 Возвращает (Type*)FbxIteratorSrcBase::GetLast()
```

<a id="sym-1811596"></a>

## FbxIteratorSrc::GetPrevious

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1265 · function

```
Type * FbxIteratorSrc::GetPrevious()
```

AST · строки 1265–1265

```
1265 Возвращает (Type*)FbxIteratorSrcBase::GetPrevious()
```

<a id="sym-1811597"></a>

## FbxIteratorSrc::GetSafePrevious

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1273 · function

```
Type * FbxIteratorSrc::GetSafePrevious()
```

AST · строки 1273–1273

```
1273 Возвращает (Type*)FbxIteratorSrcBase::GetSafePrevious()
```

<a id="sym-1811598"></a>

## FbxIteratorDstBase::FbxIteratorDstBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1297 · function

```
FbxIteratorDstBase::FbxIteratorDstBase(FbxProperty & pProperty,FbxClassId pClassId)
```

AST · строки 1297–1304

```
1297 Инициализирует — : mProperty(pProperty), mClassId(pClassId), mSize(0), mIndex(-1)
1303 Вызывает ResetToBegin()
```

<a id="sym-1811599"></a>

## FbxIteratorDstBase::FbxIteratorDstBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1311 · function

```
FbxIteratorDstBase::FbxIteratorDstBase(FbxObject * pObject,FbxClassId pClassId)
```

AST · строки 1311–1318

```
1311 Инициализирует — : mProperty(pObject->RootProperty), mClassId(pClassId), mSize(0), mIndex(-1)
1317 Вызывает ResetToBegin()
```

<a id="sym-1811600"></a>

## FbxIteratorDstBase::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1324 · function

```
FbxObject * FbxIteratorDstBase::GetFirst()
```

AST · строки 1324–1328

```
1326 Вызывает ResetToBegin()
1327 Возвращает GetNext()
```

<a id="sym-1811601"></a>

## FbxIteratorDstBase::GetNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1334 · function

```
FbxObject * FbxIteratorDstBase::GetNext()
```

AST · строки 1334–1338

```
1336 Операция — mIndex++
1337 Возвращает ((mIndex>=0) && (mIndex<mSize)) ? mProperty.GetDstObject(FbxCriteria::ObjectType(mClassId), mIndex) : NULL
```

<a id="sym-1811602"></a>

## FbxIteratorDstBase::GetSafeNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1345 · function

```
FbxObject * FbxIteratorDstBase::GetSafeNext()
```

AST · строки 1345–1349

```
1347 Записывает в mSize значение mProperty.GetDstObjectCount(FbxCriteria::ObjectType(mClassId))
1348 Возвращает GetNext()
```

<a id="sym-1811603"></a>

## FbxIteratorDstBase::GetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1355 · function

```
FbxObject * FbxIteratorDstBase::GetLast()
```

AST · строки 1355–1359

```
1357 Вызывает ResetToEnd()
1358 Возвращает GetPrevious()
```

<a id="sym-1811604"></a>

## FbxIteratorDstBase::GetPrevious

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1365 · function

```
FbxObject * FbxIteratorDstBase::GetPrevious()
```

AST · строки 1365–1369

```
1367 Операция — mIndex--
1368 Возвращает ((mIndex>=0) && (mIndex<mSize)) ? mProperty.GetDstObject(FbxCriteria::ObjectType(mClassId), mIndex) : NULL
```

<a id="sym-1811605"></a>

## FbxIteratorDstBase::GetSafePrevious

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1377 · function

```
FbxObject * FbxIteratorDstBase::GetSafePrevious()
```

AST · строки 1377–1382

```
1379 Записывает в mSize значение mProperty.GetDstObjectCount(FbxCriteria::ObjectType(mClassId))
1380 Цикл с условием — while (mIndex>mSize)
1380   Операция — mIndex--
1381 Возвращает GetPrevious()
```

<a id="sym-1811606"></a>

## FbxIteratorDstBase::ResetToBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1388 · function

```
void FbxIteratorDstBase::ResetToBegin()
```

AST · строки 1388–1392

```
1390 Записывает в mSize значение mProperty.GetDstObjectCount(FbxCriteria::ObjectType(mClassId))
1391 Записывает в mIndex значение -1
```

<a id="sym-1811607"></a>

## FbxIteratorDstBase::ResetToEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1397 · function

```
void FbxIteratorDstBase::ResetToEnd()
```

AST · строки 1397–1401

```
1399 Записывает в mSize значение mProperty.GetDstObjectCount(FbxCriteria::ObjectType(mClassId))
1400 Записывает в mIndex значение mSize
```

<a id="sym-1811608"></a>

## FbxIteratorDst::FbxIteratorDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1416 · function

```
FbxIteratorDst::FbxIteratorDst(FbxObject * pObject)
```

AST · строки 1416–1416

```
1416 Инициализирует — : FbxIteratorDstBase(pObject,Type::ClassId)
1416 Пустое тело функции.
```

<a id="sym-1811609"></a>

## FbxIteratorDst::FbxIteratorDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1422 · function

```
FbxIteratorDst::FbxIteratorDst(FbxProperty & pProperty)
```

AST · строки 1422–1422

```
1422 Инициализирует — : FbxIteratorDstBase(pProperty,Type::ClassId)
1422 Пустое тело функции.
```

<a id="sym-1811610"></a>

## FbxIteratorDst::GetFirst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1428 · function

```
Type * FbxIteratorDst::GetFirst()
```

AST · строки 1428–1428

```
1428 Возвращает (Type*)FbxIteratorDstBase::GetFirst()
```

<a id="sym-1811611"></a>

## FbxIteratorDst::GetNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1434 · function

```
Type * FbxIteratorDst::GetNext()
```

AST · строки 1434–1434

```
1434 Возвращает (Type*)FbxIteratorDstBase::GetNext()
```

<a id="sym-1811612"></a>

## FbxIteratorDst::GetSafeNext

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1441 · function

```
Type * FbxIteratorDst::GetSafeNext()
```

AST · строки 1441–1441

```
1441 Возвращает (Type*)FbxIteratorDstBase::GetSafeNext()
```

<a id="sym-1811613"></a>

## FbxIteratorDst::GetLast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1447 · function

```
Type * FbxIteratorDst::GetLast()
```

AST · строки 1447–1447

```
1447 Возвращает (Type*)FbxIteratorDstBase::GetLast()
```

<a id="sym-1811614"></a>

## FbxIteratorDst::GetPrevious

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1453 · function

```
Type * FbxIteratorDst::GetPrevious()
```

AST · строки 1453–1453

```
1453 Возвращает (Type*)FbxIteratorDstBase::GetPrevious()
```

<a id="sym-1811615"></a>

## FbxIteratorDst::GetSafePrevious

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1461 · function

```
Type * FbxIteratorDst::GetSafePrevious()
```

AST · строки 1461–1461

```
1461 Возвращает (Type*)FbxIteratorDstBase::GetSafePrevious()
```

<a id="sym-1811616"></a>

## FbxCast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1479 · function

```
T * FbxCast(FbxObject * pObject)
```

AST · строки 1479–1482

```
1481 Возвращает pObject && pObject->Is<T>() ? (T*)pObject : 0
```

<a id="sym-1811617"></a>

## FbxCast

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1490 · function

```
const T * FbxCast(const FbxObject * pObject)
```

AST · строки 1490–1493

```
1492 Возвращает pObject && pObject->Is<T>() ? (const T*)pObject : 0
```

<a id="sym-1811618"></a>

## FbxConnectEvent::FbxConnectEvent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1524 · function

```
FbxConnectEvent::FbxConnectEvent(EType pType,EDirection pDir,FbxProperty * pSrc,FbxProperty * pDst)
```

AST · строки 1524–1530

```
1524 Инициализирует — : mType(pType), mDirection(pDir), mSrc(pSrc), mDst(pDst)
1529 Пустое тело функции.
```

<a id="sym-1811619"></a>

## FbxConnectEvent::GetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1531 · function

```
EType FbxConnectEvent::GetType() const
```

AST · строки 1531–1531

```
1531 Возвращает mType
```

<a id="sym-1811620"></a>

## FbxConnectEvent::GetDirection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1532 · function

```
EDirection FbxConnectEvent::GetDirection() const
```

AST · строки 1532–1532

```
1532 Возвращает mDirection
```

<a id="sym-1811621"></a>

## FbxConnectEvent::GetSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1533 · function

```
FbxProperty & FbxConnectEvent::GetSrc() const
```

Границы Ctags · строки 1533–1533

```
1533 Возвращает *mSrc
```

<a id="sym-1811622"></a>

## FbxConnectEvent::GetDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1534 · function

```
FbxProperty & FbxConnectEvent::GetDst() const
```

Границы Ctags · строки 1534–1534

```
1534 Возвращает *mDst
```

<a id="sym-1811623"></a>

## FbxConnectEvent::GetSrcIfObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1535 · function

```
T * FbxConnectEvent::GetSrcIfObject() const
```

AST · строки 1535–1535

```
1535 Возвращает mSrc->IsRoot() ? FbxCast<T>(mSrc->GetFbxObject()) : (T*)0
```

<a id="sym-1811624"></a>

## FbxConnectEvent::GetDstIfObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1536 · function

```
T * FbxConnectEvent::GetDstIfObject() const
```

AST · строки 1536–1536

```
1536 Возвращает mDst->IsRoot() ? FbxCast<T>(mDst->GetFbxObject()) : (T*)0
```

<a id="sym-1811625"></a>

## FbxObjectPropertyChanged::FBXSDK_EVENT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1547 · prototype

```
FbxObjectPropertyChanged::FBXSDK_EVENT_DECLARE(FbxObjectPropertyChanged)
```

[Одноимённые определения макроса](macros.md#macro-538)

<a id="sym-1811626"></a>

## FbxObjectPropertyChanged::FbxObjectPropertyChanged

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxobject.h, строка 1550 · function

```
FbxObjectPropertyChanged::FbxObjectPropertyChanged(FbxProperty pProp)
```

AST · строки 1550–1550

```
1550 Инициализирует — : mProp(pProp)
1550 Пустое тело функции.
```

<a id="sym-1811627"></a>

## FbxPeripheral::FbxPeripheral

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxperipheral.h, строка 40 · prototype

```
FbxPeripheral::FbxPeripheral()
```

Комментарий исходника

```
!Constructor.
```

<a id="sym-1811628"></a>

## FbxPeripheral::~FbxPeripheral

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxperipheral.h, строка 43 · prototype

```
FbxPeripheral::~FbxPeripheral()
```

Комментарий исходника

```
!Destructor.
```

<a id="sym-1811629"></a>

## FbxPeripheral::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxperipheral.h, строка 48 · prototype

```
void FbxPeripheral::Reset()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811630"></a>

## FbxPeripheral::UnloadContentOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxperipheral.h, строка 56 · prototype

```
bool FbxPeripheral::UnloadContentOf(FbxObject * pObject)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811631"></a>

## FbxPeripheral::LoadContentOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxperipheral.h, строка 64 · prototype

```
bool FbxPeripheral::LoadContentOf(FbxObject * pObject)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811632"></a>

## FbxPeripheral::CanUnloadContentOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxperipheral.h, строка 71 · prototype

```
bool FbxPeripheral::CanUnloadContentOf(FbxObject * pObject)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811633"></a>

## FbxPeripheral::CanLoadContentOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxperipheral.h, строка 78 · prototype

```
bool FbxPeripheral::CanLoadContentOf(FbxObject * pObject)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811634"></a>

## FbxPeripheral::InitializeConnectionsOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxperipheral.h, строка 83 · prototype

```
void FbxPeripheral::InitializeConnectionsOf(FbxObject * pObject)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811635"></a>

## FbxPeripheral::UninitializeConnectionsOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxperipheral.h, строка 88 · prototype

```
void FbxPeripheral::UninitializeConnectionsOf(FbxObject * pObject)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811636"></a>

## FbxPluginDef::FbxPluginDef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 50 · function

```
FbxPluginDef::FbxPluginDef()
```

AST · строки 50–54

```
50 Инициализирует — : mName("Unknown Name"), mVersion("Unknown Version")
53 Пустое тело функции.
```

<a id="sym-1811637"></a>

## FbxPluginData::FbxPluginData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 65 · function

```
FbxPluginData::FbxPluginData()
```

AST · строки 65–70

```
65 Инициализирует — : mQueryEmitter(NULL), mSDKManager(NULL), mPluginContainer(NULL)
69 Пустое тело функции.
```

<a id="sym-1811638"></a>

## FbxPluginData::FbxPluginData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 73 · function

```
FbxPluginData::FbxPluginData(const FbxPluginData & pOther)
```

AST · строки 73–78

```
73 Инициализирует — : mQueryEmitter(pOther.mQueryEmitter), mSDKManager(pOther.mSDKManager), mPluginContainer(pOther.mPluginContainer)
77 Пустое тело функции.
```

<a id="sym-1811639"></a>

## FbxPlugin::SpecificInitialize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 156 · prototype

```
bool FbxPlugin::SpecificInitialize()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811640"></a>

## FbxPlugin::SpecificTerminate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 161 · prototype

```
bool FbxPlugin::SpecificTerminate()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811641"></a>

## FbxPlugin::WriteBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 167 · prototype

```
void FbxPlugin::WriteBegin(FbxScene & pScene)
```

Комментарий исходника

```
Virtual function called once when the FBX SDK is about to write an FBX file. Users can re-implement it in their plug-in if they need
to perform tasks at that moment. The scene provided in parameter can be altered. If not re-implemented, this function does nothing.
\param pScene The scene that is about to be written in the FBX file.
```

<a id="sym-1811642"></a>

## FbxPlugin::WriteParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 174 · prototype

```
void FbxPlugin::WriteParameters(FbxObject & pParams)
```

Комментарий исходника

```
Virtual function called once when the FBX SDK is about to write plug-in's parameters. Users can re-implement it in their plug-in if they need
to store properties in the FBX file for their own usage. The object in parameter is used to store those properties.
If not re-implemented, this function does nothing.
\param pParams An abstract object that can be used as a property container, to allow the plug-in to store properties about the plug-in.
```

<a id="sym-1811643"></a>

## FbxPlugin::WriteEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 181 · prototype

```
void FbxPlugin::WriteEnd(FbxScene & pScene)
```

Комментарий исходника

```
Virtual function called once after the FBX SDK wrote an FBX file. Users can re-implement it in their plug-in if they need
to perform tasks at that moment. The scene provided in parameter can be altered, but the changes will not appear in the FBX file.
If not re-implemented, this function does nothing.
\param pScene The scene that was written in the FBX file.
```

<a id="sym-1811644"></a>

## FbxPlugin::ReadBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 187 · prototype

```
void FbxPlugin::ReadBegin(FbxScene & pScene)
```

Комментарий исходника

```
Virtual function called once when the FBX SDK is about to read an FBX file. Users can re-implement it in their plug-in if they need
to perform tasks at that moment. The scene provided in parameter can be altered. If not re-implemented, this function does nothing.
\param pScene The scene that is about to be read in the FBX file.
```

<a id="sym-1811645"></a>

## FbxPlugin::ReadParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 194 · prototype

```
void FbxPlugin::ReadParameters(FbxObject & pParams)
```

Комментарий исходника

```
Virtual function called once after the FBX SDK reads the plug-in's parameters. Users can re-implement it in their plug-in if they need
to retrieve properties for their own usage. The object in parameter is used to retrieve those properties.
If not re-implemented, this function does nothing.
\param pParams An abstract object that can be used as a property container, to allow the plug-in to read properties about the plug-in.
```

<a id="sym-1811646"></a>

## FbxPlugin::ReadEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 200 · prototype

```
void FbxPlugin::ReadEnd(FbxScene & pScene)
```

Комментарий исходника

```
Virtual function called once after the FBX SDK read an FBX file. Users can re-implement it in their plug-in if they need
to perform tasks at that moment. The scene provided in parameter can be altered. If not re-implemented, this function does nothing.
\param pScene The scene that was read in the FBX file.
```

<a id="sym-1811647"></a>

## FbxPlugin::GetDefinition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 206 · prototype

```
const FbxPluginDef & FbxPlugin::GetDefinition() const
```

Комментарий исходника

```
Accessor to the plug-in definition structure that contains basic information on the plug-in like its name or version. This is
the only method available to differentiate plug-ins.
\return The definition structure for this plug-in.
```

<a id="sym-1811648"></a>

## FbxPlugin::GetModuleHdl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 211 · prototype

```
FbxModule FbxPlugin::GetModuleHdl()
```

Комментарий исходника

```
Retrieve the module address pointer for this plug-in. With this module instance handle, for example someone can query procedures addresses,
allowing more complex interactions, as well as other operating system module specific functions.
```

<a id="sym-1811649"></a>

## FbxPlugin::FbxPlugin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 218 · prototype

```
FbxPlugin::FbxPlugin(const FbxPluginDef & pDefinition,FbxModule pModuleHandle)
```

Комментарий исходника

```
Use the Create() and Destroy() methods declared and implemented in the FBXSDK_PLUGIN_DECLARE and FBXSDK_PLUGIN_IMPLEMENT macros to construct and destroy FbxPlugin objects.
\param pDefinition The definition associated with this plug-in. Each plug-in must have its own definition to differentiate it with other plug-ins.
\param pModuleHandle A pointer to the plug-in module address.
```

<a id="sym-1811650"></a>

## FbxPlugin::GetData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 223 · prototype

```
FbxPluginData & FbxPlugin::GetData()
```

Комментарий исходника

```
Accessor to the plug-in private data.
\return The data for the current plug-in.
```

<a id="sym-1811651"></a>

## FbxPlugin::GetData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 228 · prototype

```
const FbxPluginData & FbxPlugin::GetData() const
```

Комментарий исходника

```
Const accessor to the plug-in private data.
\return The const data for the current plug-in.
```

<a id="sym-1811652"></a>

## FbxPlugin::GetPluginSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 235 · function

```
FbxObject & FbxPlugin::GetPluginSettings()
```

Границы Ctags · строки 235–235

```
235 Возвращает *mPluginSettings
```

<a id="sym-1811653"></a>

## FbxPlugin::GetPluginSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 236 · function

```
const FbxObject & FbxPlugin::GetPluginSettings() const
```

Границы Ctags · строки 236–236

```
236 Возвращает *mPluginSettings
```

<a id="sym-1811654"></a>

## FbxPlugin::Bind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 237 · function

```
FbxEventHandler * FbxPlugin::Bind(void (ListernerType::* pFunc)(const EventType *))
```

AST · строки 237–240

```
239 Возвращает FbxListener::Bind<EventType,ListernerType>(*(GetData().mQueryEmitter), pFunc )
```

<a id="sym-1811655"></a>

## FbxPlugin::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 241 · prototype

```
void FbxPlugin::Destroy()
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1811656"></a>

## FbxPlugin::~FbxPlugin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 244 · prototype

```
FbxPlugin::~FbxPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811657"></a>

## FbxPlugin::Initialize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 247 · prototype

```
bool FbxPlugin::Initialize(const FbxPluginData & pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811658"></a>

## FbxPlugin::Terminate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugin.h, строка 248 · prototype

```
bool FbxPlugin::Terminate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811659"></a>

## FbxPluginContainer::Register

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugincontainer.h, строка 43 · prototype

```
void FbxPluginContainer::Register(FbxPlugin & pPlugin)
```

Комментарий исходника

```
The registration function that must be called when the module containing the plug-in is loaded.
\param pPlugin The plug-in to register.
```

<a id="sym-1811660"></a>

## FbxPluginContainer::Unregister

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugincontainer.h, строка 48 · prototype

```
void FbxPluginContainer::Unregister(FbxPlugin & pPlugin)
```

Комментарий исходника

```
The unregistration function that must be called when the module containing the plug-in is unloaded.
\param pPlugin The plug-in to unregister.
```

<a id="sym-1811661"></a>

## FbxPluginContainer::GetPlugins

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugincontainer.h, строка 53 · prototype

```
const PluginList & FbxPluginContainer::GetPlugins() const
```

Комментарий исходника

```
Const accessor to the list of plug-ins owned by the container.
\return A list of plug-in registered to this container.
```

<a id="sym-1811662"></a>

## FbxPluginContainer::GetPlugins

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugincontainer.h, строка 58 · prototype

```
PluginList & FbxPluginContainer::GetPlugins()
```

Комментарий исходника

```
Accessor to the list of plug-ins owned by the container.
\return A list of plug-in registered to this container.
```

<a id="sym-1811663"></a>

## FbxPluginContainer::~FbxPluginContainer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxplugincontainer.h, строка 65 · prototype

```
FbxPluginContainer::~FbxPluginContainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811664"></a>

## EvaluatePropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 34 · prototype

```
T EvaluatePropertyValue(FbxProperty & pProperty,const FbxTime & pTime,bool pForceEval=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811665"></a>

## FbxProperty::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 54 · prototype

```
FbxProperty FbxProperty::Create(const FbxProperty & pCompoundProperty,const FbxDataType & pDataType,const char * pName,const char * pLabel="",bool pCheckForDup=true,bool * pWasFound=NULL)
```

Комментарий исходника

```
Creates a runtime property on the specified property.
\param pCompoundProperty	The parent property of this property.
\param pDataType			The data type of this property.
\param pName				The property name. 
\param pLabel				The label of this property.
\param pCheckForDup			If \c true, parent property checks if it has a child property already with pName, if \c false, the new property is created. 
\param pWasFound			If pCheckForDup is \c true, this flag is set to indicate whether the pCompoundProperty already has a child property with pName.
```

<a id="sym-1811666"></a>

## FbxProperty::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 64 · prototype

```
FbxProperty FbxProperty::Create(FbxObject * pObject,const FbxDataType & pDataType,const char * pName,const char * pLabel="",bool pCheckForDup=true,bool * pWasFound=NULL)
```

Комментарий исходника

```
Creates a runtime property on the specified object.
\param pObject		The object on which the property will be created.
\param pDataType	The data type of this property.
\param pName		The property name.
\param pLabel		The label of this property.
\param pCheckForDup	If \c true, pObject checks whether it already has a property with pName, if \c false, a new property is created.
\param pWasFound	If pCheckForDup is \c true, this flag is set to indicate whether the pObject already has a child property with pName.
```

<a id="sym-1811667"></a>

## FbxProperty::CreateFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 72 · prototype

```
FbxProperty FbxProperty::CreateFrom(const FbxProperty & pCompoundProperty,FbxProperty & pFromProperty,bool pCheckForDup=true)
```

Комментарий исходника

```
Creates a dynamic property from another property on the specified property.
\param pCompoundProperty	The parent property of this property.
\param pFromProperty		The property copied by this property. 
\param pCheckForDup			If \c true, parent property checks if it already has a child property that has the name of pFromProperty, if \c false, a new property is created. 
\remark						Only the property name, label, min/max, enums and flags are copied.
```

<a id="sym-1811668"></a>

## FbxProperty::CreateFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 80 · prototype

```
FbxProperty FbxProperty::CreateFrom(FbxObject * pObject,FbxProperty & pFromProperty,bool pCheckForDup=true)
```

Комментарий исходника

```
Creates a dynamic property from another property on the specified object.
\param pObject			The object that contains this property.
\param pFromProperty	The property copied by this property. 
\param pCheckForDup		If \c true, pObject checks if it already has a property that has the name of pFromProperty, if \c false, a new property is created. 
\remark					Only the property name, label, min/max, enums and flags are copied.
```

<a id="sym-1811669"></a>

## FbxProperty::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 84 · prototype

```
void FbxProperty::Destroy()
```

Комментарий исходника

```
Destroys a dynamic property.
```

<a id="sym-1811670"></a>

## FbxProperty::DestroyRecursively

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 89 · prototype

```
void FbxProperty::DestroyRecursively()
```

Комментарий исходника

```
Destroys a dynamic property and its children
\remarks Destroy all children of current property, and current property will also be destroyed.
```

<a id="sym-1811671"></a>

## FbxProperty::DestroyChildren

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 94 · prototype

```
void FbxProperty::DestroyChildren()
```

Комментарий исходника

```
Destroys children of a dynamic property.
\remarks Destroy all children of current property, and current property will not be destroyed.
```

<a id="sym-1811672"></a>

## FbxProperty::FbxProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 98 · prototype

```
FbxProperty::FbxProperty()
```

Употребления имени в той же области · [строка 487](symbols-1812.md#sym-1811726) · [строка 492](symbols-1812.md#sym-1811727) · [строка 497](symbols-1812.md#sym-1811728) · [строка 502](symbols-1812.md#sym-1811729)

Комментарий исходника

```
Static property constructor.
```

<a id="sym-1811673"></a>

## FbxProperty::FbxProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 103 · prototype

```
FbxProperty::FbxProperty(const FbxProperty & pProperty)
```

Употребления имени в той же области · [строка 487](symbols-1812.md#sym-1811726) · [строка 492](symbols-1812.md#sym-1811727) · [строка 497](symbols-1812.md#sym-1811728) · [строка 502](symbols-1812.md#sym-1811729)

Комментарий исходника

```
Copy constructor for properties.
\param pProperty The property copied to this one.
```

<a id="sym-1811674"></a>

## FbxProperty::FbxProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 108 · prototype

```
FbxProperty::FbxProperty(const FbxPropertyHandle & pPropertyHandle)
```

Употребления имени в той же области · [строка 487](symbols-1812.md#sym-1811726) · [строка 492](symbols-1812.md#sym-1811727) · [строка 497](symbols-1812.md#sym-1811728) · [строка 502](symbols-1812.md#sym-1811729)

Комментарий исходника

```
Copy constructor for properties.
\param pPropertyHandle The property handle copied to this property handle.
```

<a id="sym-1811675"></a>

## FbxProperty::~FbxProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 112 · prototype

```
FbxProperty::~FbxProperty()
```

Комментарий исходника

```
Static property destructor.
```

<a id="sym-1811676"></a>

## FbxProperty::GetPropertyDataType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 122 · prototype

```
FbxDataType FbxProperty::GetPropertyDataType() const
```

Комментарий исходника

```
Returns the property data type. 
\return The property data type.
```

<a id="sym-1811677"></a>

## FbxProperty::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 127 · prototype

```
FbxString FbxProperty::GetName() const
```

Комментарий исходника

```
Returns the internal name of the property. 
\return Property internal name string.
```

<a id="sym-1811678"></a>

## FbxProperty::GetNameAsCStr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 132 · prototype

```
const char * FbxProperty::GetNameAsCStr() const
```

Комментарий исходника

```
Returns the internal name of the property. 
\return Property internal name string.
```

<a id="sym-1811679"></a>

## FbxProperty::GetHierarchicalName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 137 · prototype

```
FbxString FbxProperty::GetHierarchicalName() const
```

Комментарий исходника

```
Returns the hierarchical name of the property.
\return Property hierarchical name string.
```

<a id="sym-1811680"></a>

## FbxProperty::GetLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 148 · prototype

```
FbxString FbxProperty::GetLabel(bool pReturnNameIfEmpty=true) const
```

Комментарий исходника

```
Returns the property label.
\param pReturnNameIfEmpty If \c true, lets this method return the internal name if the label is empty. 
\return The property label if set, or the property internal name if the pReturnNameIfEmpty
        flag is set to \c true and the label has not been defined.
\remarks Some applications may ignore the label field and work uniquely with the
         internal name. Therefore, it should not be taken for granted that a label exists. Also, remember
         that the label does not get saved in the FBX file. It only exists while the property object is
         in memory.
```

<a id="sym-1811681"></a>

## FbxProperty::SetLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 154 · prototype

```
void FbxProperty::SetLabel(const FbxString & pLabel)
```

Комментарий исходника

```
Sets a label for the property.
\param pLabel Label string.
```

<a id="sym-1811682"></a>

## FbxProperty::GetFbxObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 159 · prototype

```
FbxObject * FbxProperty::GetFbxObject() const
```

Комментарий исходника

```
Returns the object that contains the property.
\return The property object owner (or null if the property is an orphan).
```

<a id="sym-1811683"></a>

## FbxProperty::SetUserTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 169 · prototype

```
void FbxProperty::SetUserTag(int pTag)
```

Комментарий исходника

```
Sets the user tag.
\param pTag The user tag to be set.
```

<a id="sym-1811684"></a>

## FbxProperty::GetUserTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 172 · prototype

```
int FbxProperty::GetUserTag()
```

Комментарий исходника

```
! Gets the user tag.
```

<a id="sym-1811685"></a>

## FbxProperty::SetUserDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 177 · prototype

```
void FbxProperty::SetUserDataPtr(void * pUserData)
```

Комментарий исходника

```
Sets the user data pointer.
\param pUserData The user data pointer.
```

<a id="sym-1811686"></a>

## FbxProperty::GetUserDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 182 · prototype

```
void * FbxProperty::GetUserDataPtr()
```

Комментарий исходника

```
Gets the user data pointer.
\return The user data pointer.
```

<a id="sym-1811687"></a>

## FbxProperty::ModifyFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 193 · prototype

```
void FbxProperty::ModifyFlag(FbxPropertyFlags::EFlags pFlag,bool pValue)
```

Комментарий исходника

```
Changes the property attribute.
\param pFlag Property attribute identifier.
\param pValue New state of pFlag.
```

<a id="sym-1811688"></a>

## FbxProperty::GetFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 199 · prototype

```
bool FbxProperty::GetFlag(FbxPropertyFlags::EFlags pFlag) const
```

Комментарий исходника

```
Returns the state of the property attribute. 
\param pFlag Property attribute identifier.
\return The state of the property attribute(pFlag).
```

<a id="sym-1811689"></a>

## FbxProperty::GetFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 204 · prototype

```
FbxPropertyFlags::EFlags FbxProperty::GetFlags() const
```

Комментарий исходника

```
Returns the state of all of the property attributes.
\return The state of the property attributes(pFlags).
```

<a id="sym-1811690"></a>

## FbxProperty::GetFlagInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 210 · prototype

```
FbxPropertyFlags::EInheritType FbxProperty::GetFlagInheritType(FbxPropertyFlags::EFlags pFlag) const
```

Комментарий исходника

```
Returns the inheritance type of the given flag, similar to GetValueInheritType().
\param pFlag The flag to be queried.
\return The inheritance type of the specific flag.
```

<a id="sym-1811691"></a>

## FbxProperty::SetFlagInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 217 · prototype

```
bool FbxProperty::SetFlagInheritType(FbxPropertyFlags::EFlags pFlag,FbxPropertyFlags::EInheritType pType)
```

Комментарий исходника

```
Sets the inheritance type for the specific flag, similar to SetValueInheritType().
\param pFlag The flag to be set.
\param pType The inheritance type to be set.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811692"></a>

## FbxProperty::ModifiedFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 223 · prototype

```
bool FbxProperty::ModifiedFlag(FbxPropertyFlags::EFlags pFlag) const
```

Комментарий исходника

```
Checks if the property flag has been modified from its default value.
\param pFlag The flag to be queried.
\return \c True if the value of this property has changed, \c false otherwise
```

<a id="sym-1811693"></a>

## FbxProperty::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 234 · prototype

```
FbxProperty & FbxProperty::operator =(const FbxProperty & pProperty)
```

Комментарий исходника

```
Assignment operator.
\param pProperty The property assigned to this property.
\return This property.
```

<a id="sym-1811694"></a>

## FbxProperty::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 240 · prototype

```
bool FbxProperty::operator ==(const FbxProperty & pProperty) const
```

Комментарий исходника

```
Equivalence operator.
\param pProperty The property compared to this property.
\return \c True if equal, \c false otherwise.
```

<a id="sym-1811695"></a>

## FbxProperty::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 246 · prototype

```
bool FbxProperty::operator !=(const FbxProperty & pProperty) const
```

Комментарий исходника

```
Non-equivalence operator.
\param pProperty The property compared to this property.
\return \c True if unequal, \c false otherwise.
```

<a id="sym-1811696"></a>

## FbxProperty::operator <

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 251 · prototype

```
bool FbxProperty::operator <(const FbxProperty & pProperty) const
```

Комментарий исходника

```
Lesser operator, used to sort property in map.
\param pProperty The property compared to this property.
\return \c true if less, \c false otherwise.
```

<a id="sym-1811697"></a>

## FbxProperty::operator >

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 256 · prototype

```
bool FbxProperty::operator >(const FbxProperty & pProperty) const
```

Комментарий исходника

```
Greater operator, used to sort property in map.
\param pProperty The property compared to this property.
\return \c true if greater, \c false otherwise.
```

<a id="sym-1811698"></a>

## FbxProperty::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 262 · function

```
bool FbxProperty::operator ==(int pValue) const
```

AST · строки 262–262

```
262 Возвращает (pValue == 0) ? !IsValid() : IsValid()
```

<a id="sym-1811699"></a>

## FbxProperty::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 268 · function

```
bool FbxProperty::operator !=(int pValue) const
```

AST · строки 268–268

```
268 Возвращает (pValue != 0) ? !IsValid() : IsValid()
```

<a id="sym-1811700"></a>

## FbxProperty::CompareValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 274 · prototype

```
bool FbxProperty::CompareValue(const FbxProperty & pProperty) const
```

Комментарий исходника

```
Compares this property's value to another property's value.
\param pProperty The property whose value is compared with this property's value.
\return \c True if equal, \c false otherwise.
```

<a id="sym-1811701"></a>

## FbxProperty::CopyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 281 · prototype

```
bool FbxProperty::CopyValue(const FbxProperty & pProperty)
```

Комментарий исходника

```
Copies the value of a property.
\param pProperty The property from which to derive the value.
\return \c True if value has been copied successfully, \c false otherwise.
```

<a id="sym-1811702"></a>

## FbxProperty::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 291 · function

```
T FbxProperty::Get() const
```

AST · строки 291–291

```
291 Объявляет — T lValue;
291 Вызывает Get(&lValue, FbxTypeOf(lValue))
291 Возвращает lValue
```

<a id="sym-1811703"></a>

## FbxProperty::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 297 · function

```
bool FbxProperty::Set(const T & pValue)
```

AST · строки 297–297

```
297 Возвращает Set(&pValue, FbxTypeOf(pValue))
```

<a id="sym-1811704"></a>

## FbxProperty::IsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 302 · prototype

```
bool FbxProperty::IsValid() const
```

Комментарий исходника

```
Judges the property's validity.
\return \c True if this property is valid, \c false otherwise.
```

<a id="sym-1811705"></a>

## FbxProperty::HasDefaultValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 312 · prototype

```
bool FbxProperty::HasDefaultValue(FbxProperty & pProperty)
```

Комментарий исходника

```
Checks if the specified property's value has changed from its default value.
\param pProperty Property that is tested.
\return \c True if the property value is still the default, \c false otherwise.
\remarks If the inheritance type of pProperty's value is eOverride, pProperty's value should
         have been modified, so pProperty doesn't have the default value.
         If the inheritance type of pProperty's value is eInherit, that means pProperty's value inherits
         the referenced object's property value, so pProperty has the default value.
```

<a id="sym-1811706"></a>

## FbxProperty::GetValueInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 319 · prototype

```
FbxPropertyFlags::EInheritType FbxProperty::GetValueInheritType() const
```

Комментарий исходника

```
Queries the inheritance type of the property.
Use this method to determine if this property's value is overridden from the default
value, or from the referenced object, if this object is a clone.
\return The inheritance type of the property.
```

<a id="sym-1811707"></a>

## FbxProperty::SetValueInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 331 · prototype

```
bool FbxProperty::SetValueInheritType(FbxPropertyFlags::EInheritType pType)
```

Комментарий исходника

```
Sets the inheritance type of the property.
Use the method to explicitly override the default value of the property,
or the referenced object's property value, if this object is a clone.

You can also use this to explicitly inherit the default value of the property,
or the referenced object's property value, if this object is a clone.

\param pType The new inheritance type.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811708"></a>

## FbxProperty::Modified

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 340 · prototype

```
bool FbxProperty::Modified() const
```

Комментарий исходника

```
Checks if the property's value has been modified from its default value.
\return \c True if the value of the property has changed, \c false otherwise.
\remarks If the inheritance type of the property's value is eOverride, the property's value should
         have been modified, it returns \c true.
         If the inheritance type of the property's value is eInherit, that means the property's value inherits
         the referenced object's property value, so the property's value is not modified and it returns \c false.
```

<a id="sym-1811709"></a>

## FbxProperty::SupportSetLimitAsDouble

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 363 · prototype

```
bool FbxProperty::SupportSetLimitAsDouble() const
```

Комментарий исходника

```
Returns whether setting limits as a double number on this property type is allowed. 
\return \c True if allowed, \c false otherwise.
```

<a id="sym-1811710"></a>

## FbxProperty::SetMinLimit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 369 · prototype

```
bool FbxProperty::SetMinLimit(double pMin)
```

Комментарий исходника

```
Sets a minimum property value limit.
\param pMin Minimum value allowed.
\return \c True if the limit has been set, \c false otherwise.
```

<a id="sym-1811711"></a>

## FbxProperty::HasMinLimit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 375 · prototype

```
bool FbxProperty::HasMinLimit() const
```

Комментарий исходника

```
Returns whether a minimum limit exists, if it returns false, 
calling GetMinLimit() produces undefined behavior.
\return \c True when a minimum limit exists, \c false otherwise.
```

<a id="sym-1811712"></a>

## FbxProperty::GetMinLimit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 380 · prototype

```
double FbxProperty::GetMinLimit() const
```

Комментарий исходника

```
Returns the minimum property value limit.
\return The minimum value limit.
```

<a id="sym-1811713"></a>

## FbxProperty::HasMaxLimit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 386 · prototype

```
bool FbxProperty::HasMaxLimit() const
```

Комментарий исходника

```
Returns whether a maximum limit exists, if it returns false, 
calling GetMaxLimit() produces undefined behavior.
\return \c True when a maximum limit exists, \c false otherwise.
```

<a id="sym-1811714"></a>

## FbxProperty::SetMaxLimit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 392 · prototype

```
bool FbxProperty::SetMaxLimit(double pMax)
```

Комментарий исходника

```
Sets a maximum property value limit.
\param pMax Maximum value allowed.
\return \c True if the limit has been set, \c false otherwise.
```

<a id="sym-1811715"></a>

## FbxProperty::GetMaxLimit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 397 · prototype

```
double FbxProperty::GetMaxLimit() const
```

Комментарий исходника

```
Returns the maximum property value.
\return The maximum value limit.
```

<a id="sym-1811716"></a>

## FbxProperty::SetLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 404 · prototype

```
bool FbxProperty::SetLimits(double pMin,double pMax)
```

Комментарий исходника

```
Sets the minimum and maximum value limit of the property. 
\param pMin Minimum value allowed.
\param pMax Maximum value allowed.
\return \c True if both the min and max limit have been set, \c false otherwise.
```

<a id="sym-1811717"></a>

## FbxProperty::AddEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 419 · prototype

```
int FbxProperty::AddEnumValue(const char * pStringValue)
```

Комментарий исходника

```
Adds a string value at the end of the enumeration list.
\param pStringValue The string value to be added.
\return The index in the list where the string is added or -1 if the action failed.
\remarks This function is only valid if the property type is eFbxEnum or eFbxEnumM.
\remarks If the property is of type eFbxEnum, trying to add a value that is already
in the enumeration list will fail. 
Empty strings are not allowed.
```

<a id="sym-1811718"></a>

## FbxProperty::InsertEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 430 · prototype

```
void FbxProperty::InsertEnumValue(int pIndex,const char * pStringValue)
```

Комментарий исходника

```
Inserts a string value at the specific index.
\param pIndex Zero bound index.
\param pStringValue The string value to be inserted.
\remarks This function is only valid if the property type is eFbxEnum or eFbxEnumM.
\remarks If the property is of type eFbxEnum, trying to insert a value that is already
in the enumeration list will fail. 
pIndex must be in the range [0, ListValueGetCount()].
Empty strings are not allowed.
```

<a id="sym-1811719"></a>

## FbxProperty::GetEnumCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 436 · prototype

```
int FbxProperty::GetEnumCount() const
```

Комментарий исходника

```
Returns the number of elements in the enumeration list.
\return The number of elements in the enumeration list.
\remarks This function returns 0 if the property type is not eFbxEnum or eFbxEnumM.
```

<a id="sym-1811720"></a>

## FbxProperty::SetEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 448 · prototype

```
void FbxProperty::SetEnumValue(int pIndex,const char * pStringValue)
```

Комментарий исходника

```
Sets a string value at the specific index.
\param pIndex Zero bound index.
\param pStringValue The string value at the specific index.
\remarks This function is only valid if the property type is eFbxEnum or eFbxEnumM.
\remarks If the property is of type eFbxEnum, trying to set a value that is already
in the enumeration list will fail. 
The function assigns the string value to the specific index.
A string value must exist at the specific index in order to be changed.
Empty strings are not allowed.
```

<a id="sym-1811721"></a>

## FbxProperty::RemoveEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 454 · prototype

```
void FbxProperty::RemoveEnumValue(int pIndex)
```

Комментарий исходника

```
Removes the string value at the specified index.
\param pIndex Index of the string value to be removed.
\remarks This function is only valid if the property type is eFbxEnum or eFbxEnuM.
```

<a id="sym-1811722"></a>

## FbxProperty::GetEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 460 · prototype

```
const char * FbxProperty::GetEnumValue(int pIndex) const
```

Комментарий исходника

```
Returns a string value at the specified index
\param pIndex Zero bound index.
\remarks This function is only valid if the property type is eFbxEnum or eFbxEnumM.
```

<a id="sym-1811723"></a>

## FbxProperty::IsRoot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 470 · function

```
bool FbxProperty::IsRoot() const
```

Возвращает результат mPropertyHandle.IsRoot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает mPropertyHandle.IsRoot()
```

<a id="sym-1811724"></a>

## FbxProperty::IsChildOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 476 · function

```
bool FbxProperty::IsChildOf(const FbxProperty & pParent) const
```

Возвращает результат mPropertyHandle.IsChildOf с аргументами pParent.mPropertyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–476

```
476 Возвращает mPropertyHandle.IsChildOf(pParent.mPropertyHandle)
```

<a id="sym-1811725"></a>

## FbxProperty::IsDescendentOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 482 · function

```
bool FbxProperty::IsDescendentOf(const FbxProperty & pAncestor) const
```

Возвращает результат mPropertyHandle.IsDescendentOf с аргументами pAncestor.mPropertyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–482

```
482 Возвращает mPropertyHandle.IsDescendentOf(pAncestor.mPropertyHandle)
```

<a id="sym-1811726"></a>

## FbxProperty::GetParent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 487 · function

```
FbxProperty FbxProperty::GetParent() const
```

AST · строки 487–487

```
487 Возвращает FbxProperty(mPropertyHandle.GetParent())
```

<a id="sym-1811727"></a>

## FbxProperty::GetChild

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 492 · function

```
FbxProperty FbxProperty::GetChild() const
```

AST · строки 492–492

```
492 Возвращает FbxProperty(mPropertyHandle.GetChild())
```

<a id="sym-1811728"></a>

## FbxProperty::GetSibling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 497 · function

```
FbxProperty FbxProperty::GetSibling() const
```

AST · строки 497–497

```
497 Возвращает FbxProperty(mPropertyHandle.GetSibling())
```

<a id="sym-1811729"></a>

## FbxProperty::GetFirstDescendent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 502 · function

```
FbxProperty FbxProperty::GetFirstDescendent() const
```

AST · строки 502–502

```
502 Возвращает FbxProperty(mPropertyHandle.GetFirstDescendent())
```

<a id="sym-1811730"></a>

## FbxProperty::GetNextDescendent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 508 · function

```
FbxProperty FbxProperty::GetNextDescendent(const FbxProperty & pProperty) const
```

AST · строки 508–508

```
508 Возвращает FbxProperty(mPropertyHandle.GetNextDescendent(pProperty.mPropertyHandle))
```

<a id="sym-1811731"></a>

## FbxProperty::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 516 · function

```
FbxProperty FbxProperty::Find(const char * pName,bool pCaseSensitive=true) const
```

AST · строки 516–516

```
516 Возвращает FbxProperty(mPropertyHandle.Find(pName,pCaseSensitive))
```

<a id="sym-1811732"></a>

## FbxProperty::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 525 · function

```
FbxProperty FbxProperty::Find(const char * pName,const FbxDataType & pDataType,bool pCaseSensitive=true) const
```

AST · строки 525–525

```
525 Возвращает FbxProperty(mPropertyHandle.Find(pName,pDataType.GetTypeInfoHandle(),pCaseSensitive))
```

<a id="sym-1811733"></a>

## FbxProperty::FindHierarchical

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 533 · function

```
FbxProperty FbxProperty::FindHierarchical(const char * pName,bool pCaseSensitive=true) const
```

AST · строки 533–533

```
533 Возвращает FbxProperty(mPropertyHandle.Find(pName,sHierarchicalSeparator,pCaseSensitive))
```

<a id="sym-1811734"></a>

## FbxProperty::FindHierarchical

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 542 · function

```
FbxProperty FbxProperty::FindHierarchical(const char * pName,const FbxDataType & pDataType,bool pCaseSensitive=true) const
```

AST · строки 542–542

```
542 Возвращает FbxProperty(mPropertyHandle.Find(pName,sHierarchicalSeparator,pDataType.GetTypeInfoHandle(),pCaseSensitive))
```

<a id="sym-1811735"></a>

## FbxProperty::BeginCreateOrFindProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 550 · function

```
void FbxProperty::BeginCreateOrFindProperty()
```

Передаёт управление mPropertyHandle.BeginCreateOrFindProperty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 550–550

```
550 Вызывает mPropertyHandle.BeginCreateOrFindProperty()
```

<a id="sym-1811736"></a>

## FbxProperty::EndCreateOrFindProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 553 · function

```
void FbxProperty::EndCreateOrFindProperty()
```

Передаёт управление mPropertyHandle.EndCreateOrFindProperty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 553–553

```
553 Вызывает mPropertyHandle.EndCreateOrFindProperty()
```

<a id="sym-1811737"></a>

## FbxProperty::FbxPropertyNameCache::FbxPropertyNameCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 562 · function

```
FbxProperty::FbxPropertyNameCache::FbxPropertyNameCache(const FbxProperty & prop)
```

AST · строки 562–562

```
562 Инициализирует — : mProp(const_cast<FbxProperty&>(prop))
562 Вызывает mProp.BeginCreateOrFindProperty()
```

<a id="sym-1811738"></a>

## FbxProperty::FbxPropertyNameCache::~FbxPropertyNameCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 565 · function

```
FbxProperty::FbxPropertyNameCache::~FbxPropertyNameCache()
```

Передаёт управление mProp.EndCreateOrFindProperty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 565–565

```
565 Вызывает mProp.EndCreateOrFindProperty()
```

<a id="sym-1811739"></a>

## FbxProperty::FbxPropertyNameCache::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 569 · function

```
FbxPropertyNameCache & FbxProperty::FbxPropertyNameCache::operator =(const FbxPropertyNameCache & pOther)
```

Границы Ctags · строки 569–569

```
569 Записывает в mProp значение pOther.mProp
569 Вызывает mProp.BeginCreateOrFindProperty()
569 Возвращает *this
```

<a id="sym-1811740"></a>

## FbxProperty::GetAnimationEvaluator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 579 · prototype

```
FbxAnimEvaluator * FbxProperty::GetAnimationEvaluator() const
```

Комментарий исходника

```
Retrieve the proper animation evaluator to use for this property.
\return If the object has no scene, returns the default evaluator, otherwise the object's scene evaluator.
```

<a id="sym-1811741"></a>

## FbxProperty::IsAnimated

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 584 · prototype

```
bool FbxProperty::IsAnimated(FbxAnimLayer * pAnimLayer=NULL) const
```

Комментарий исходника

```
Find out if the property is animated: has a curve node with curves.
\param pAnimLayer The animation layer to test for curve presence. Set to NULL if you want to use the default animation layer of the default animation stack.
\return \c true if the property is animated.
```

<a id="sym-1811742"></a>

## FbxProperty::EvaluateValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 591 · prototype

```
T FbxProperty::EvaluateValue(const FbxTime & pTime=FBXSDK_TIME_INFINITE,bool pForceEval=false)
```

Комментарий исходника

```
Evaluate the value of a property if it has animation and return the result as the template type.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The property value at the specified time converted to the template type provided, if possible.
\remark If the property type versus the template cannot be converted, the result is unknown.
```

<a id="sym-1811743"></a>

## FbxProperty::EvaluateValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 597 · prototype

```
FbxPropertyValue & FbxProperty::EvaluateValue(const FbxTime & pTime=FBXSDK_TIME_INFINITE,bool pForceEval=false)
```

Комментарий исходника

```
Evaluate the value of a property if it has animation and return the result.
\param pTime The time used for evaluate. If FBXSDK_TIME_INFINITE is used, this returns the default value, without animation curves evaluation.
\param pForceEval Force the evaluator to refresh the evaluation state cache even if its already up-to-date.
\return The property value at the specified time.
```

<a id="sym-1811744"></a>

## FbxProperty::CreateCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 606 · prototype

```
FbxAnimCurveNode * FbxProperty::CreateCurveNode(FbxAnimLayer * pAnimLayer)
```

Комментарий исходника

```
Creates a FbxAnimCurveNode on the specified layer.
\param pAnimLayer The animation layer the FbxAnimCurveNode object is attached to.
\return Pointer to the created FbxAnimCurveNode.
\remarks This function check the property FbxPropertyFlags::eAnimatable flag and fails to execute if it is not set.
\remarks If created, the FbxAnimCurveNode is automatically connected to the property and the animation layer.
\remarks The created FbxAnimCurveNode does not automatically allocate anim curves.
\remarks On the successful execution of this function, the property eAnimated flag is set to \c true.
```

<a id="sym-1811745"></a>

## FbxProperty::GetCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 612 · prototype

```
FbxAnimCurveNode * FbxProperty::GetCurveNode(bool pCreate=false)
```

Комментарий исходника

```
Get the property's animation curve node on the default animation stack and base layer.
\param pCreate If \c true, create the animation curve node and return it if none were found.
\return The animation curve node of this property, if found or created, otherwise NULL.
\remark If the property flag FbxPropertyFlags::eAnimatable is not set, creating the curve node will fail.
```

<a id="sym-1811746"></a>

## FbxProperty::GetCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 620 · prototype

```
FbxAnimCurveNode * FbxProperty::GetCurveNode(FbxAnimStack * pAnimStack,bool pCreate=false)
```

Комментарий исходника

```
Get the property's animation curve node on the specified animation stack, using its base layer.
\param pAnimStack The animation stack to use to get or create the property's animation curve node.
                  \c NULL can be passed to automatically specify the default animation stack.
\param pCreate If \c true, create the animation curve node and return it if none were found.
\return The animation curve node of this property, if found or created, otherwise NULL.
\remark If the property flag FbxPropertyFlags::eAnimatable is not set, creating the curve node will fail.
```

<a id="sym-1811747"></a>

## FbxProperty::GetCurveNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 627 · prototype

```
FbxAnimCurveNode * FbxProperty::GetCurveNode(FbxAnimLayer * pAnimLayer,bool pCreate=false)
```

Комментарий исходника

```
Get the property's animation curve node on the specified animation layer.
\param pAnimLayer The animation layer to use to get or create the property's animation curve node. Cannot be NULL.
\param pCreate If \c true, create the animation curve node and return it if none were found.
\return The animation curve node of this property, if found or created, otherwise NULL.
\remark If the property flag FbxPropertyFlags::eAnimatable is not set, creating the curve node will fail.
```

<a id="sym-1811748"></a>

## FbxProperty::GetCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 638 · function

```
FbxAnimCurve * FbxProperty::GetCurve(FbxAnimLayer * pAnimLayer,bool pCreate=false)
```

AST · строки 638–641

```
640 Возвращает GetCurve(pAnimLayer, GetName(), NULL, pCreate)
```

<a id="sym-1811749"></a>

## FbxProperty::GetCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 653 · function

```
FbxAnimCurve * FbxProperty::GetCurve(FbxAnimLayer * pAnimLayer,const char * pChannel,bool pCreate=false)
```

AST · строки 653–656

```
655 Возвращает GetCurve(pAnimLayer, GetName(), pChannel, pCreate)
```

<a id="sym-1811750"></a>

## FbxProperty::GetCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 671 · prototype

```
FbxAnimCurve * FbxProperty::GetCurve(FbxAnimLayer * pAnimLayer,const char * pName,const char * pChannel,bool pCreate)
```

Комментарий исходника

```
Get the FbxAnimCurve of the specified channel from the specified animation layer.
This function looks for the FbxAnimCurveNode named pName and the channel pChannel. It
will retrieves the FbxAnimCurve from it.
\param pAnimLayer The searched animation layer.
\param pName Name of the curve node. It is an error to leave this field empty.
\param pChannel Name of the channel we are looking for the animation curve. If NULL
        use the first defined channel.
\param pCreate Create a FbxAnimCurve if not found.
\return Pointer to the FbxAnimCurve. Returns NULL in case of errors or pCreate is \c false and the curve is not found.
\remark If the FbxAnimCurveNode does not exists but the property has the FbxPropertyFlags::eAnimatable flag set and
        pCreate is true, then this function will first create the FbxAnimCurveNode object and then the FbxAnimCurve.
\remark If more than one FbxAnimCurveNode matching the name criteria are connected, the first one is returned.
\remark If pChannel is NULL, this function is the equivalent of GetCurve(FbxAnimLayer*, bool).
```

<a id="sym-1811751"></a>

## FbxProperty::ConnectSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 683 · prototype

```
bool FbxProperty::ConnectSrcObject(FbxObject * pObject,FbxConnection::EType pType=FbxConnection::eNone)
```

Комментарий исходника

```
Connects this property to one source object.
\param pObject The source object to which this property connects.
\param pType The connection type between the property and the object.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811752"></a>

## FbxProperty::IsConnectedSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 689 · prototype

```
bool FbxProperty::IsConnectedSrcObject(const FbxObject * pObject) const
```

Комментарий исходника

```
Judges whether this property connects with the source object.
\param pObject The source object.
\return \c True if this property connects with the source object, \c false otherwise.
```

<a id="sym-1811753"></a>

## FbxProperty::DisconnectSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 695 · prototype

```
bool FbxProperty::DisconnectSrcObject(FbxObject * pObject)
```

Комментарий исходника

```
Disconnects this property from one source object.
\param pObject The source object from which this property will be disconnected.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811754"></a>

## FbxProperty::DisconnectAllSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 700 · prototype

```
bool FbxProperty::DisconnectAllSrcObject()
```

[Разбор связанной реализации](symbols-1812.md#sym-1811762)

Комментарий исходника

```
Disconnects this property from all the source objects.
\return \c True if it disconnects all the source objects successfully, \c false otherwise.
```

<a id="sym-1811755"></a>

## FbxProperty::DisconnectAllSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 706 · prototype

```
bool FbxProperty::DisconnectAllSrcObject(const FbxCriteria & pCriteria)
```

[Разбор связанной реализации](symbols-1812.md#sym-1811763)

Комментарий исходника

```
Disconnects this property from all source objects that satisfy a given criteria. 
\param pCriteria The given criteria.
\return \c True if it disconnects all the source objects successfully, \c false otherwise.
```

<a id="sym-1811756"></a>

## FbxProperty::GetSrcObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 711 · prototype

```
int FbxProperty::GetSrcObjectCount() const
```

[Разбор связанной реализации](symbols-1812.md#sym-1811764)

Комментарий исходника

```
Returns the number of source objects with which this property connects.
\return The number of source objects with which this property connects.
```

<a id="sym-1811757"></a>

## FbxProperty::GetSrcObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 717 · prototype

```
int FbxProperty::GetSrcObjectCount(const FbxCriteria & pCriteria) const
```

[Разбор связанной реализации](symbols-1812.md#sym-1811765)

Комментарий исходника

```
Returns the number of source objects that satisfy the given criteria with which this property connects.
\param pCriteria The given criteria.
\return The number of source objects that satisfy the given criteria with which this property connects.
```

<a id="sym-1811758"></a>

## FbxProperty::GetSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 723 · prototype

```
FbxObject * FbxProperty::GetSrcObject(const int pIndex=0) const
```

Комментарий исходника

```
Returns the source object at the specified index with which this property connects.
\param pIndex The specified index whose default value is 0.
\return The source object at the specified index, NULL if not found.
```

<a id="sym-1811759"></a>

## FbxProperty::GetSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 730 · prototype

```
FbxObject * FbxProperty::GetSrcObject(const FbxCriteria & pCriteria,const int pIndex=0) const
```

Комментарий исходника

```
Returns the source object that satisfies the criteria at the specified index with which this property connects.
\param pCriteria The given criteria.
\param pIndex The specified index whose default value is 0.
\return The source object that satisfies the given criteria at the specified index, NULL if not found.
```

<a id="sym-1811760"></a>

## FbxProperty::FindSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 737 · prototype

```
FbxObject * FbxProperty::FindSrcObject(const char * pName,const int pStartIndex=0) const
```

Комментарий исходника

```
Searches the source object with the specified name, starting with the specified index.
\param pName The object name.
\param pStartIndex The start index.
\return The source object with the name, NULL if not found.
```

<a id="sym-1811761"></a>

## FbxProperty::FindSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 745 · prototype

```
FbxObject * FbxProperty::FindSrcObject(const FbxCriteria & pCriteria,const char * pName,const int pStartIndex=0) const
```

Комментарий исходника

```
Searches the source object with the specified name which satisfies the given criteria, starting with the specified index.
\param pCriteria The given criteria.
\param pName The object name.
\param pStartIndex The start index.
\return The source object with the name, NULL if not found.
```

<a id="sym-1811762"></a>

## FbxProperty::DisconnectAllSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 751 · function

```
bool FbxProperty::DisconnectAllSrcObject()
```

AST · строки 751–751

```
751 Возвращает DisconnectAllSrcObject(FbxCriteria::ObjectType(T::ClassId))
```

<a id="sym-1811763"></a>

## FbxProperty::DisconnectAllSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 758 · function

```
bool FbxProperty::DisconnectAllSrcObject(const FbxCriteria & pCriteria)
```

AST · строки 758–758

```
758 Возвращает DisconnectAllSrcObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria)
```

<a id="sym-1811764"></a>

## FbxProperty::GetSrcObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 764 · function

```
int FbxProperty::GetSrcObjectCount() const
```

AST · строки 764–764

```
764 Возвращает GetSrcObjectCount(FbxCriteria::ObjectType(T::ClassId))
```

<a id="sym-1811765"></a>

## FbxProperty::GetSrcObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 771 · function

```
int FbxProperty::GetSrcObjectCount(const FbxCriteria & pCriteria) const
```

AST · строки 771–771

```
771 Возвращает GetSrcObjectCount(FbxCriteria::ObjectType(T::ClassId) && pCriteria)
```

<a id="sym-1811766"></a>

## FbxProperty::GetSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 778 · function

```
T * FbxProperty::GetSrcObject(const int pIndex=0) const
```

AST · строки 778–778

```
778 Возвращает (T*)GetSrcObject(FbxCriteria::ObjectType(T::ClassId), pIndex)
```

<a id="sym-1811767"></a>

## FbxProperty::GetSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 786 · function

```
T * FbxProperty::GetSrcObject(const FbxCriteria & pCriteria,const int pIndex=0) const
```

AST · строки 786–786

```
786 Возвращает (T*)GetSrcObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria, pIndex)
```

<a id="sym-1811768"></a>

## FbxProperty::FindSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 794 · function

```
T * FbxProperty::FindSrcObject(const char * pName,const int pStartIndex=0) const
```

AST · строки 794–794

```
794 Возвращает (T*)FindSrcObject(FbxCriteria::ObjectType(T::ClassId), pName, pStartIndex)
```

<a id="sym-1811769"></a>

## FbxProperty::FindSrcObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 803 · function

```
T * FbxProperty::FindSrcObject(const FbxCriteria & pCriteria,const char * pName,const int pStartIndex=0) const
```

AST · строки 803–803

```
803 Возвращает (T*)FindSrcObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria, pName, pStartIndex)
```

<a id="sym-1811770"></a>

## FbxProperty::ConnectDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 810 · prototype

```
bool FbxProperty::ConnectDstObject(FbxObject * pObject,FbxConnection::EType pType=FbxConnection::eNone)
```

Комментарий исходника

```
Connects this property to one destination object.
\param pObject The destination object with which this property connects.
\param pType The connection type between this property and the object.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811771"></a>

## FbxProperty::IsConnectedDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 816 · prototype

```
bool FbxProperty::IsConnectedDstObject(const FbxObject * pObject) const
```

Комментарий исходника

```
Judges whether this property connects with the destination object.
\param pObject The destination object.
\return \c True if this property connects with the destination object, \c false otherwise.
```

<a id="sym-1811772"></a>

## FbxProperty::DisconnectDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 822 · prototype

```
bool FbxProperty::DisconnectDstObject(FbxObject * pObject)
```

Комментарий исходника

```
Disconnects this property from the destination object.
\param pObject The destination object from which this property disconnects from.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811773"></a>

## FbxProperty::DisconnectAllDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 827 · prototype

```
bool FbxProperty::DisconnectAllDstObject()
```

[Разбор связанной реализации](symbols-1812.md#sym-1811781)

Комментарий исходника

```
Disconnects this property from all the destination objects.
\return \c True if it disconnects all the destination objects successfully, \c false otherwise.
```

<a id="sym-1811774"></a>

## FbxProperty::DisconnectAllDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 833 · prototype

```
bool FbxProperty::DisconnectAllDstObject(const FbxCriteria & pCriteria)
```

[Разбор связанной реализации](symbols-1812.md#sym-1811782)

Комментарий исходника

```
Disconnects this property from all the destination objects that satisfy given criteria.
\param pCriteria The given criteria.
\return \c True if it disconnects all the destination objects successfully, \c false otherwise.
```

<a id="sym-1811775"></a>

## FbxProperty::GetDstObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 838 · prototype

```
int FbxProperty::GetDstObjectCount() const
```

[Разбор связанной реализации](symbols-1812.md#sym-1811783)

Комментарий исходника

```
Returns the number of destination objects with which this property connects. 
\return The number of destination objects with which this property connects.
```

<a id="sym-1811776"></a>

## FbxProperty::GetDstObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 844 · prototype

```
int FbxProperty::GetDstObjectCount(const FbxCriteria & pCriteria) const
```

[Разбор связанной реализации](symbols-1812.md#sym-1811784)

Комментарий исходника

```
Returns the number of destination objects that satisfy the given criteria with which this property connects. 
\param pCriteria The given criteria.
\return The number of destination objects that satisfy given criteria with which this property connects.
```

<a id="sym-1811777"></a>

## FbxProperty::GetDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 850 · prototype

```
FbxObject * FbxProperty::GetDstObject(const int pIndex=0) const
```

Комментарий исходника

```
Returns the destination object at the specified index with which this property connects.
\param pIndex The specified index whose default value is 0.
\return The destination object at the specified index, NULL if not found.
```

<a id="sym-1811778"></a>

## FbxProperty::GetDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 857 · prototype

```
FbxObject * FbxProperty::GetDstObject(const FbxCriteria & pCriteria,const int pIndex=0) const
```

Комментарий исходника

```
Returns the destination object that satisfies given criteria at the specified index with which this property connects.
\param pCriteria The given criteria.
\param pIndex The specified index whose default value is 0.
\return The destination object that satisfies given criteria at the specified index, NULL if not found.
```

<a id="sym-1811779"></a>

## FbxProperty::FindDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 864 · prototype

```
FbxObject * FbxProperty::FindDstObject(const char * pName,const int pStartIndex=0) const
```

Комментарий исходника

```
Searches the destination object with the specified name, starting with the specified index.
\param pName The object name.
\param pStartIndex The start index.
\return The destination object with the name, NULL if not found.
```

<a id="sym-1811780"></a>

## FbxProperty::FindDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 872 · prototype

```
FbxObject * FbxProperty::FindDstObject(const FbxCriteria & pCriteria,const char * pName,const int pStartIndex=0) const
```

Комментарий исходника

```
Searches the destination object with the specified name which satisfies the given criteria, starting with the specified index.
\param pCriteria The given criteria.
\param pName The object name.
\param pStartIndex The start index.
\return The destination object with the name, NULL if not found.
```

<a id="sym-1811781"></a>

## FbxProperty::DisconnectAllDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 878 · function

```
bool FbxProperty::DisconnectAllDstObject()
```

AST · строки 878–878

```
878 Возвращает DisconnectAllDstObject(FbxCriteria::ObjectType(T::ClassId))
```

<a id="sym-1811782"></a>

## FbxProperty::DisconnectAllDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 885 · function

```
bool FbxProperty::DisconnectAllDstObject(const FbxCriteria & pCriteria)
```

AST · строки 885–885

```
885 Возвращает DisconnectAllDstObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria)
```

<a id="sym-1811783"></a>

## FbxProperty::GetDstObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 891 · function

```
int FbxProperty::GetDstObjectCount() const
```

AST · строки 891–891

```
891 Возвращает GetDstObjectCount(FbxCriteria::ObjectType(T::ClassId))
```

<a id="sym-1811784"></a>

## FbxProperty::GetDstObjectCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 898 · function

```
int FbxProperty::GetDstObjectCount(const FbxCriteria & pCriteria) const
```

AST · строки 898–898

```
898 Возвращает GetDstObjectCount(FbxCriteria::ObjectType(T::ClassId) && pCriteria)
```

<a id="sym-1811785"></a>

## FbxProperty::GetDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 905 · function

```
T * FbxProperty::GetDstObject(const int pIndex=0) const
```

AST · строки 905–905

```
905 Возвращает (T*)GetDstObject(FbxCriteria::ObjectType(T::ClassId), pIndex)
```

<a id="sym-1811786"></a>

## FbxProperty::GetDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 913 · function

```
T * FbxProperty::GetDstObject(const FbxCriteria & pCriteria,const int pIndex=0) const
```

AST · строки 913–913

```
913 Возвращает (T*)GetDstObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria, pIndex)
```

<a id="sym-1811787"></a>

## FbxProperty::FindDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 921 · function

```
T * FbxProperty::FindDstObject(const char * pName,const int pStartIndex=0) const
```

AST · строки 921–921

```
921 Возвращает (T*)FindDstObject(FbxCriteria::ObjectType(T::ClassId), pName, pStartIndex)
```

<a id="sym-1811788"></a>

## FbxProperty::FindDstObject

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 930 · function

```
T * FbxProperty::FindDstObject(const FbxCriteria & pCriteria,const char * pName,const int pStartIndex=0) const
```

AST · строки 930–930

```
930 Возвращает (T*)FindDstObject(FbxCriteria::ObjectType(T::ClassId) && pCriteria, pName, pStartIndex)
```

<a id="sym-1811789"></a>

## FbxProperty::ConnectSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 942 · prototype

```
bool FbxProperty::ConnectSrcProperty(const FbxProperty & pProperty)
```

Комментарий исходника

```
Connects this property to a source property.
\param pProperty The source property with which this property connects.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811790"></a>

## FbxProperty::IsConnectedSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 948 · prototype

```
bool FbxProperty::IsConnectedSrcProperty(const FbxProperty & pProperty)
```

Комментарий исходника

```
Judges whether this property connects with the specified source property.
\param pProperty The specified source property.
\return \c True if this property connects with the specified source property, \c false otherwise.
```

<a id="sym-1811791"></a>

## FbxProperty::DisconnectSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 954 · prototype

```
bool FbxProperty::DisconnectSrcProperty(const FbxProperty & pProperty)
```

Комментарий исходника

```
Disconnects this property from the specified source property.
\param pProperty The specified source property.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811792"></a>

## FbxProperty::GetSrcPropertyCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 959 · prototype

```
int FbxProperty::GetSrcPropertyCount() const
```

Комментарий исходника

```
Returns the number of source properties with which this property connects. 
\return The number of source properties with which this property connects.
```

<a id="sym-1811793"></a>

## FbxProperty::ConnectDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 965 · prototype

```
bool FbxProperty::ConnectDstProperty(const FbxProperty & pProperty)
```

Комментарий исходника

```
Connects this property to a destination property.
\param pProperty The destination property with which this property connects.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811794"></a>

## FbxProperty::IsConnectedDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 971 · prototype

```
bool FbxProperty::IsConnectedDstProperty(const FbxProperty & pProperty)
```

Комментарий исходника

```
Judges if this property connects with the specified destination property.
\param pProperty The specified destination property.
\return \c True if this property connects with the specified destination property, \c false otherwise.
```

<a id="sym-1811795"></a>

## FbxProperty::DisconnectDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 977 · prototype

```
bool FbxProperty::DisconnectDstProperty(const FbxProperty & pProperty)
```

Комментарий исходника

```
Disconnects this property from the specified destination property.
\param pProperty The specified destination property.
\return \c True on success, \c false otherwise.
```

<a id="sym-1811796"></a>

## FbxProperty::GetDstPropertyCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 982 · prototype

```
int FbxProperty::GetDstPropertyCount() const
```

Комментарий исходника

```
Returns the number of destination properties with which this property connects. 
\return The number of destination properties with which this property connects.
```

<a id="sym-1811797"></a>

## FbxProperty::ClearConnectCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 985 · prototype

```
void FbxProperty::ClearConnectCache()
```

Комментарий исходника

```
!Clears the connection cache of this property, this cache is used to store the connections that satisfy the given criteria.
```

<a id="sym-1811798"></a>

## FbxProperty::GetSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 991 · prototype

```
FbxProperty FbxProperty::GetSrcProperty(const int pIndex=0) const
```

Комментарий исходника

```
Returns the source property at the specified index with which this property connects. 
\param pIndex The specified index.
\return The source property at the specified index.
```

<a id="sym-1811799"></a>

## FbxProperty::FindSrcProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 998 · prototype

```
FbxProperty FbxProperty::FindSrcProperty(const char * pName,const int pStartIndex=0) const
```

Комментарий исходника

```
Searches the source property with the specified name, starting with the specified index with which this property connects. 
\param pName The specified property name.
\param pStartIndex The start index.
\return The source property with the specified name.
```

<a id="sym-1811800"></a>

## FbxProperty::GetDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1004 · prototype

```
FbxProperty FbxProperty::GetDstProperty(const int pIndex=0) const
```

Комментарий исходника

```
Returns the destination property at the specified index with which this property connects. 
\param pIndex The specified index.
\return The destination property at the specified index.
```

<a id="sym-1811801"></a>

## FbxProperty::FindDstProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1011 · prototype

```
FbxProperty FbxProperty::FindDstProperty(const char * pName,const int pStartIndex=0) const
```

Комментарий исходника

```
Searches the destination property with the specified name, starting with the specified index with which this property connects. 
\param pName The specified property name.
\param pStartIndex The start index.
\return The destination property with the specified name.
```

<a id="sym-1811802"></a>

## FbxProperty::FbxProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1022 · prototype

```
FbxProperty::FbxProperty(FbxObject * pObject,const char * pName,const FbxDataType & pDataType=FbxDataType (),const char * pLabel="")
```

Вхождение вызова · строки 1022–1022

```
1022 В теле другой функции вызывается FbxProperty(FbxObject* pObject, const char* pName, const FbxDataType& pDataType=FbxDataType(), const char* pLabel=""). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1811803"></a>

## FbxProperty::FbxProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1023 · prototype

```
FbxProperty::FbxProperty(const FbxProperty & pParent,const char * pName,const FbxDataType & pDataType,const char * pLabel)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 487](symbols-1812.md#sym-1811726) · [строка 492](symbols-1812.md#sym-1811727) · [строка 497](symbols-1812.md#sym-1811728) · [строка 502](symbols-1812.md#sym-1811729)

<a id="sym-1811804"></a>

## FbxProperty::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1025 · prototype

```
bool FbxProperty::Set(const void * pValue,const EFbxType & pValueType,bool pCheckForValueEquality=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1109](symbols-1812.md#sym-1811832) · [строка 1130](symbols-1812.md#sym-1811833) · [строка 1142](symbols-1812.md#sym-1811834)

<a id="sym-1811805"></a>

## FbxProperty::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1026 · prototype

```
bool FbxProperty::Get(void * pValue,const EFbxType & pValueType) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1146](symbols-1812.md#sym-1811835)

<a id="sym-1811806"></a>

## FbxProperty::NotifySetRequest

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1028 · prototype

```
bool FbxProperty::NotifySetRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811807"></a>

## FbxProperty::NotifySet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1029 · prototype

```
bool FbxProperty::NotifySet()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1223](symbols-1812.md#sym-1811848)

<a id="sym-1811808"></a>

## FbxProperty::NotifyGet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1030 · prototype

```
bool FbxProperty::NotifyGet() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1211](symbols-1812.md#sym-1811847)

<a id="sym-1811809"></a>

## FbxProperty::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1033 · function

```
void * FbxProperty::Get() const
```

AST · строки 1033–1033

```
1033 Вызывает FBX_ASSERT_NOW("Cannot get property value as void!")
1033 Возвращает NULL
```

<a id="sym-1811810"></a>

## FbxProperty::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1034 · function

```
bool FbxProperty::Set(const void * &)
```

AST · строки 1034–1034

```
1034 Вызывает FBX_ASSERT_NOW("Cannot set property value as void!")
1034 Возвращает false
```

<a id="sym-1811811"></a>

## FbxProperty::ConnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1036 · prototype

```
bool FbxProperty::ConnectSrc(const FbxProperty & pProperty,FbxConnection::EType pType=FbxConnection::eNone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811812"></a>

## FbxProperty::DisconnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1037 · prototype

```
bool FbxProperty::DisconnectSrc(const FbxProperty & pProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811813"></a>

## FbxProperty::DisconnectAllSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1038 · prototype

```
bool FbxProperty::DisconnectAllSrc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811814"></a>

## FbxProperty::DisconnectAllSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1039 · prototype

```
bool FbxProperty::DisconnectAllSrc(const FbxCriteria & pCriteria)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811815"></a>

## FbxProperty::IsConnectedSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1040 · prototype

```
bool FbxProperty::IsConnectedSrc(const FbxProperty & pProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811816"></a>

## FbxProperty::GetSrcCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1041 · prototype

```
int FbxProperty::GetSrcCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811817"></a>

## FbxProperty::GetSrcCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1042 · prototype

```
int FbxProperty::GetSrcCount(const FbxCriteria & pCriteria) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811818"></a>

## FbxProperty::GetSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1043 · prototype

```
FbxProperty FbxProperty::GetSrc(int pIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811819"></a>

## FbxProperty::GetSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1044 · prototype

```
FbxProperty FbxProperty::GetSrc(const FbxCriteria & pCriteria,int pIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811820"></a>

## FbxProperty::FindSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1045 · prototype

```
FbxProperty FbxProperty::FindSrc(const FbxCriteria & pCriteria,const char * pName,int pStartIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811821"></a>

## FbxProperty::ConnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1047 · prototype

```
bool FbxProperty::ConnectDst(const FbxProperty & pProperty,FbxConnection::EType pType=FbxConnection::eNone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811822"></a>

## FbxProperty::DisconnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1048 · prototype

```
bool FbxProperty::DisconnectDst(const FbxProperty & pProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811823"></a>

## FbxProperty::DisconnectAllDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1049 · prototype

```
bool FbxProperty::DisconnectAllDst()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811824"></a>

## FbxProperty::DisconnectAllDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1050 · prototype

```
bool FbxProperty::DisconnectAllDst(const FbxCriteria & pCriteria)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811825"></a>

## FbxProperty::IsConnectedDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1051 · prototype

```
bool FbxProperty::IsConnectedDst(const FbxProperty & pProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811826"></a>

## FbxProperty::GetDstCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1052 · prototype

```
int FbxProperty::GetDstCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811827"></a>

## FbxProperty::GetDstCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1053 · prototype

```
int FbxProperty::GetDstCount(const FbxCriteria & pCriteria) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811828"></a>

## FbxProperty::GetDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1054 · prototype

```
FbxProperty FbxProperty::GetDst(int pIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811829"></a>

## FbxProperty::GetDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1055 · prototype

```
FbxProperty FbxProperty::GetDst(const FbxCriteria & pCriteria,int pIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811830"></a>

## FbxProperty::FindDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1056 · prototype

```
FbxProperty FbxProperty::FindDst(const FbxCriteria & pCriteria,const char * pName,int pStartIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811831"></a>

## FbxPropertyT::StaticInit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1089 · function

```
FbxProperty & FbxPropertyT::StaticInit(FbxObject * pObject,const char * pName,const T & pValue,bool pForceSet,FbxPropertyFlags::EFlags pFlags=FbxPropertyFlags::eNone)
```

Границы Ctags · строки 1089–1092

```
1091 Возвращает StaticInit(pObject, pName, FbxGetDataTypeFromEnum(FbxTypeOf(pValue)), pValue, pForceSet, pFlags)
```

<a id="sym-1811832"></a>

## FbxPropertyT::StaticInit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1102 · function

```
FbxProperty & FbxPropertyT::StaticInit(FbxObject * pObject,const char * pName,const FbxDataType & pDataType,const T & pValue,bool pForceSet,FbxPropertyFlags::EFlags pFlags=FbxPropertyFlags::eNone)
```

Границы Ctags · строки 1102–1113

```
1104 Объявляет — bool lWasFound = false;
1105 Записывает в *this значение Create(pObject, pDataType, pName, "", true, &lWasFound)
1106 Если ( pForceSet || !lWasFound )
1108   Вызывает ModifyFlag(pFlags, true)
1109   Вызывает FbxProperty::Set(&pValue, FbxTypeOf(pValue), false)
1111 Вызывает ModifyFlag(FbxPropertyFlags::eStatic, true)
1112 Возвращает *this
```

<a id="sym-1811833"></a>

## FbxPropertyT::StaticInit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1123 · function

```
FbxProperty & FbxPropertyT::StaticInit(FbxProperty pCompound,const char * pName,const FbxDataType & pDataType,const T & pValue,bool pForceSet=true,FbxPropertyFlags::EFlags pFlags=FbxPropertyFlags::eNone)
```

Границы Ctags · строки 1123–1134

```
1125 Объявляет — bool lWasFound = false;
1126 Записывает в *this значение Create(pCompound, pDataType, pName, "", true, &lWasFound)
1127 Если ( pForceSet || !lWasFound )
1129   Вызывает ModifyFlag(pFlags, true)
1130   Вызывает FbxProperty::Set(&pValue, FbxTypeOf(pValue), false)
1132 Вызывает ModifyFlag(FbxPropertyFlags::eStatic, true)
1133 Возвращает *this
```

<a id="sym-1811834"></a>

## FbxPropertyT::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1142 · function

```
FbxPropertyT & FbxPropertyT::Set(const T & pValue)
```

Границы Ctags · строки 1142–1142

```
1142 Вызывает FbxProperty::Set(&pValue, FbxTypeOf(pValue))
1142 Возвращает *this
```

<a id="sym-1811835"></a>

## FbxPropertyT::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1146 · function

```
T FbxPropertyT::Get() const
```

AST · строки 1146–1146

```
1146 Объявляет — T lValue;
1146 Вызывает FbxProperty::Get(&lValue, FbxTypeOf(lValue))
1146 Возвращает lValue
```

<a id="sym-1811836"></a>

## FbxPropertyT::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1151 · function

```
FbxPropertyT & FbxPropertyT::operator =(const T & pValue)
```

Возвращает результат Set с аргументами pValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1151–1151

```
1151 Возвращает Set(pValue)
```

<a id="sym-1811837"></a>

## FbxPropertyT::operator T

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1155 · function

```
FbxPropertyT::operator T() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1155–1155

```
1155 Возвращает Get()
```

<a id="sym-1811838"></a>

## FbxPropertyT::EvaluateValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1164 · function

```
T FbxPropertyT::EvaluateValue(const FbxTime & pTime=FBXSDK_TIME_INFINITE,bool pForceEval=false)
```

AST · строки 1164–1167

```
1166 Возвращает EvaluatePropertyValue<T>(*this, pTime, pForceEval)
```

<a id="sym-1811839"></a>

## FbxPropertyT::FbxPropertyT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1174 · function

```
FbxPropertyT::FbxPropertyT()
```

AST · строки 1174–1174

```
1174 Инициализирует — : FbxProperty()
1174 Пустое тело функции.
```

<a id="sym-1811840"></a>

## FbxPropertyT::FbxPropertyT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1175 · function

```
FbxPropertyT::FbxPropertyT(const FbxProperty & pProperty)
```

AST · строки 1175–1175

```
1175 Инициализирует — : FbxProperty(pProperty)
1175 Пустое тело функции.
```

<a id="sym-1811841"></a>

## FbxPropertyT::~FbxPropertyT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1176 · function

```
FbxPropertyT::~FbxPropertyT()
```

AST · строки 1176–1176

```
1176 Пустое тело функции.
```

<a id="sym-1811842"></a>

## FbxPropertyT::FbxPropertyT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1187 · function

```
FbxPropertyT::FbxPropertyT()
```

AST · строки 1187–1187

```
1187 Инициализирует — : FbxProperty()
1187 Пустое тело функции.
```

<a id="sym-1811843"></a>

## FbxPropertyT::FbxPropertyT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1188 · function

```
FbxPropertyT::FbxPropertyT(const FbxProperty & pProperty)
```

AST · строки 1188–1188

```
1188 Инициализирует — : FbxProperty(pProperty)
1188 Пустое тело функции.
```

<a id="sym-1811844"></a>

## FbxPropertyT::~FbxPropertyT

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1189 · function

```
FbxPropertyT::~FbxPropertyT()
```

AST · строки 1189–1189

```
1189 Пустое тело функции.
```

<a id="sym-1811845"></a>

## FbxPropertyT::StaticInit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1191 · function

```
const FbxProperty & FbxPropertyT::StaticInit(FbxObject * pObject,const char * pName,const FbxReference & pValue,bool pForceSet,FbxPropertyFlags::EFlags pFlags=FbxPropertyFlags::eNone)
```

Границы Ctags · строки 1191–1194

```
1193 Возвращает StaticInit(pObject, pName, FbxGetDataTypeFromEnum(eFbxReference), pValue, pForceSet, pFlags)
```

<a id="sym-1811846"></a>

## FbxPropertyT::StaticInit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1196 · function

```
const FbxProperty & FbxPropertyT::StaticInit(FbxObject * pObject,const char * pName,const FbxDataType & pDataType,const FbxReference & pValue,bool pForceSet,FbxPropertyFlags::EFlags pFlags=FbxPropertyFlags::eNone)
```

Границы Ctags · строки 1196–1207

```
1198 Объявляет — bool lWasFound = false;
1199 Записывает в *this значение Create(pObject, pDataType, pName, "", true, &lWasFound)
1200 Если ( pForceSet || !lWasFound )
1202   Вызывает ModifyFlag(pFlags, true)
1203   Вызывает Set(pValue)
1205 Вызывает ModifyFlag(FbxPropertyFlags::eStatic, true)
1206 Возвращает *this
```

<a id="sym-1811847"></a>

## FbxPropertyT::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1209 · function

```
FbxReference FbxPropertyT::Get() const
```

AST · строки 1209–1213

```
1211 Вызывает FbxProperty::NotifyGet()
1212 Возвращает GetSrcObject()
```

<a id="sym-1811848"></a>

## FbxPropertyT::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1215 · function

```
FbxPropertyT & FbxPropertyT::Set(const FbxReference & pValue)
```

Границы Ctags · строки 1215–1227

```
1217 Если ( FbxProperty::NotifySetRequest() )
1219   Вызывает DisconnectAllSrcObject()
1220   Если ( ConnectSrcObject(pValue) )
1222     Вызывает FbxProperty::SetValueInheritType(FbxPropertyFlags::eOverride)
1223     Вызывает FbxProperty::NotifySet()
1226 Возвращает *this
```

<a id="sym-1811849"></a>

## FbxPropertyT::operator FbxReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1229 · function

```
FbxPropertyT::operator FbxReference() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1229–1232

```
1231 Возвращает Get()
```

<a id="sym-1811850"></a>

## FbxPropertyT::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxproperty.h, строка 1234 · function

```
FbxPropertyT & FbxPropertyT::operator =(const FbxReference & pValue)
```

Возвращает результат Set с аргументами pValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1234–1237

```
1236 Возвращает Set(pValue)
```

<a id="sym-1811851"></a>

## FbxPropertyFlags::SetFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 78 · prototype

```
bool FbxPropertyFlags::SetFlags(FbxPropertyFlags::EFlags pMask,FbxPropertyFlags::EFlags pFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811852"></a>

## FbxPropertyFlags::GetFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 79 · prototype

```
FbxPropertyFlags::EFlags FbxPropertyFlags::GetFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811853"></a>

## FbxPropertyFlags::GetMergedFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 80 · prototype

```
FbxPropertyFlags::EFlags FbxPropertyFlags::GetMergedFlags(FbxPropertyFlags::EFlags pFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811854"></a>

## FbxPropertyFlags::ModifyFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 81 · prototype

```
bool FbxPropertyFlags::ModifyFlags(FbxPropertyFlags::EFlags pFlags,bool pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811855"></a>

## FbxPropertyFlags::GetFlagsInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 82 · prototype

```
FbxPropertyFlags::EInheritType FbxPropertyFlags::GetFlagsInheritType(FbxPropertyFlags::EFlags pFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811856"></a>

## FbxPropertyFlags::SetMask

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 84 · prototype

```
bool FbxPropertyFlags::SetMask(FbxPropertyFlags::EFlags pFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811857"></a>

## FbxPropertyFlags::UnsetMask

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 85 · prototype

```
bool FbxPropertyFlags::UnsetMask(FbxPropertyFlags::EFlags pFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811858"></a>

## FbxPropertyFlags::GetMask

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 86 · prototype

```
FbxPropertyFlags::EFlags FbxPropertyFlags::GetMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811859"></a>

## FbxPropertyFlags::Equal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 88 · prototype

```
bool FbxPropertyFlags::Equal(const FbxPropertyFlags & pOther,FbxPropertyFlags::EFlags pFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811860"></a>

## FbxPropertyFlags::FbxPropertyFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 94 · prototype

```
FbxPropertyFlags::FbxPropertyFlags()
```

Вхождение вызова · строки 94–94

```
94 В теле другой функции вызывается FbxPropertyFlags(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1811861"></a>

## FbxPropertyFlags::FbxPropertyFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 95 · prototype

```
FbxPropertyFlags::FbxPropertyFlags(FbxPropertyFlags::EFlags pFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811862"></a>

## FbxPropertyFlags::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 96 · prototype

```
FbxPropertyFlags FbxPropertyFlags::Clone(FbxPropertyPage * pPage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811863"></a>

## FbxPropertyValue::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 113 · prototype

```
FbxPropertyValue * FbxPropertyValue::Create(void * pData,EFbxType pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811864"></a>

## FbxPropertyValue::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 114 · prototype

```
void FbxPropertyValue::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811865"></a>

## FbxPropertyValue::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 115 · prototype

```
FbxPropertyValue * FbxPropertyValue::Clone(FbxPropertyPage *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811866"></a>

## FbxPropertyValue::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 117 · prototype

```
bool FbxPropertyValue::Get(void * pValue,EFbxType pValueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811867"></a>

## FbxPropertyValue::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 118 · prototype

```
bool FbxPropertyValue::Set(const void * pValue,EFbxType pValueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1811868"></a>

## FbxPropertyValue::GetSizeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 119 · prototype

```
size_t FbxPropertyValue::GetSizeOf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811869"></a>

## FbxPropertyValue::GetComponentCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 120 · prototype

```
size_t FbxPropertyValue::GetComponentCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811870"></a>

## FbxPropertyValue::IncRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 122 · prototype

```
void FbxPropertyValue::IncRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811871"></a>

## FbxPropertyValue::DecRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 123 · prototype

```
void FbxPropertyValue::DecRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811872"></a>

## FbxPropertyValue::GetRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 124 · prototype

```
int FbxPropertyValue::GetRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811873"></a>

## FbxPropertyValue::FbxPropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 130 · prototype

```
FbxPropertyValue::FbxPropertyValue()
```

Вхождение вызова · строки 130–130

```
130 В теле другой функции вызывается FbxPropertyValue(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1811874"></a>

## FbxPropertyValue::FbxPropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 133 · prototype

```
FbxPropertyValue::FbxPropertyValue(void * pValue,EFbxType pType)
```

Вхождение вызова · строки 133–133

```
133 В теле другой функции вызывается FbxPropertyValue(void* pValue, EFbxType pType). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1811875"></a>

## FbxPropertyValue::~FbxPropertyValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 134 · prototype

```
FbxPropertyValue::~FbxPropertyValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1811876"></a>

## FbxPropertyValue::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertydef.h, строка 140 · prototype

```
FbxPropertyValue::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1811877"></a>

## FbxPropertyHandle::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 37 · prototype

```
FbxPropertyHandle FbxPropertyHandle::Create()
```

Комментарий исходника

```
@{
! Create an instance
```

<a id="sym-1811878"></a>

## FbxPropertyHandle::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 41 · prototype

```
FbxPropertyHandle FbxPropertyHandle::Create(const FbxPropertyHandle & pInstanceOf)
```

Комментарий исходника

```
Create an instance with given instance.
\param pInstanceOf The given instance.
```

<a id="sym-1811879"></a>

## FbxPropertyHandle::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 46 · prototype

```
FbxPropertyHandle FbxPropertyHandle::Create(const char * pName,EFbxType pType=eFbxUndefined)
```

Комментарий исходника

```
Create an instance with given name and type.
\param pName Property name.
\param pType Property type.
```

<a id="sym-1811880"></a>

## FbxPropertyHandle::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 51 · prototype

```
FbxPropertyHandle FbxPropertyHandle::Create(const char * pName,FbxPropertyHandle pTypeInfo)
```

Комментарий исходника

```
Create an instance with given name and type info.
\param pName
\param pTypeInfo
```

<a id="sym-1811881"></a>

## FbxPropertyHandle::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 55 · prototype

```
bool FbxPropertyHandle::Destroy()
```

Комментарий исходника

```
If this property is root property, delete the property page, otherwise delete the property.
\return  If succeed, return true.
```

<a id="sym-1811882"></a>

## FbxPropertyHandle::FbxPropertyHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 58 · prototype

```
FbxPropertyHandle::FbxPropertyHandle()
```

Комментарий исходника

```
! Default constructor.
```

<a id="sym-1811883"></a>

## FbxPropertyHandle::FbxPropertyHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 62 · prototype

```
FbxPropertyHandle::FbxPropertyHandle(const FbxPropertyHandle & pAddress)
```

Комментарий исходника

```
Copy constructor.
\param pAddress FbxPropertyHandle copied to this one.
```

<a id="sym-1811884"></a>

## FbxPropertyHandle::~FbxPropertyHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 65 · prototype

```
FbxPropertyHandle::~FbxPropertyHandle()
```

Комментарий исходника

```
! Destructor
```

<a id="sym-1811885"></a>

## FbxPropertyHandle::FbxPropertyHandle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 70 · prototype

```
FbxPropertyHandle::FbxPropertyHandle(FbxPropertyPage * pPage,FbxInt pId=FBXSDK_PROPERTY_ID_ROOT)
```

Комментарий исходника

```
Character constructor.
\param pPage
\param pId
```

<a id="sym-1811886"></a>

## FbxPropertyHandle::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 79 · prototype

```
FbxPropertyHandle & FbxPropertyHandle::operator =(const FbxPropertyHandle & pHandle)
```

Комментарий исходника

```
FbxPropertyHandle assignment operator.
\param pHandle FbxPropertyHandle assigned to this one.
```

<a id="sym-1811887"></a>

## FbxPropertyHandle::operator ==

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 84 · prototype

```
bool FbxPropertyHandle::operator ==(const FbxPropertyHandle & pHandle) const
```

Комментарий исходника

```
Equality operator.
\param pHandle FbxPropertyHandle compared with this one.
\return \c True if equal, \c false otherwise.
```

<a id="sym-1811888"></a>

## FbxPropertyHandle::operator !=

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 89 · prototype

```
bool FbxPropertyHandle::operator !=(const FbxPropertyHandle & pHandle) const
```

Комментарий исходника

```
Inequality operator.
\param pHandle FbxPropertyHandle compared with this one.
\return \c True if unequal, \c false otherwise.
```

<a id="sym-1811889"></a>

## FbxPropertyHandle::operator <

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 94 · prototype

```
bool FbxPropertyHandle::operator <(const FbxPropertyHandle & pHandle) const
```

Комментарий исходника

```
Lesser operator, used to sort property handle in map.
\param pHandle The property handle compared to this property handle.
\return \c true if less, \c false otherwise.
```

<a id="sym-1811890"></a>

## FbxPropertyHandle::operator >

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 99 · prototype

```
bool FbxPropertyHandle::operator >(const FbxPropertyHandle & pHandle) const
```

Комментарий исходника

```
Greater operator, used to sort property handle in map.
\param pProperty The property handle compared to this property handle.
\return \c true if greater, \c false otherwise.
```

<a id="sym-1811891"></a>

## FbxPropertyHandle::Is

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 104 · prototype

```
bool FbxPropertyHandle::Is(const FbxPropertyHandle & pHandle) const
```

Комментарий исходника

```
Compare type info together
\param pHandle FbxPropertyHandle compared with this one.   
\return \c True if equal, \c false otherwise.
```

<a id="sym-1811892"></a>

## FbxPropertyHandle::Valid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 107 · prototype

```
bool FbxPropertyHandle::Valid() const
```

Комментарий исходника

```
! Judge validity
```

<a id="sym-1811893"></a>

## FbxPropertyHandle::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 110 · prototype

```
const char * FbxPropertyHandle::GetName() const
```

Комментарий исходника

```
! Get the property name
```

<a id="sym-1811894"></a>

## FbxPropertyHandle::GetLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 113 · prototype

```
const char * FbxPropertyHandle::GetLabel() const
```

Комментарий исходника

```
! Get the property label
```

<a id="sym-1811895"></a>

## FbxPropertyHandle::SetLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 118 · prototype

```
bool FbxPropertyHandle::SetLabel(const char * pLabel)
```

Комментарий исходника

```
Set a label to the property
\param pLabel The given label string
\return \c true if successful.
```

<a id="sym-1811896"></a>

## FbxPropertyHandle::GetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 121 · prototype

```
EFbxType FbxPropertyHandle::GetType() const
```

Комментарий исходника

```
! Get the property type
```

<a id="sym-1811897"></a>

## FbxPropertyHandle::GetTypeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 124 · prototype

```
FbxPropertyHandle FbxPropertyHandle::GetTypeInfo() const
```

Комментарий исходника

```
! Get the property type info
```

<a id="sym-1811898"></a>

## FbxPropertyHandle::GetFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 127 · prototype

```
FbxPropertyFlags::EFlags FbxPropertyHandle::GetFlags() const
```

Комментарий исходника

```
! Get the property attribute state
```

<a id="sym-1811899"></a>

## FbxPropertyHandle::GetFlagsInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 133 · prototype

```
FbxPropertyFlags::EInheritType FbxPropertyHandle::GetFlagsInheritType(FbxPropertyFlags::EFlags pFlags,bool pCheckReferences) const
```

Комментарий исходника

```
Gets the inheritance type for the given flag. 
\param pFlags The flag to query
\param pCheckReferences Decide whether check instance. If it is true, check instance.
\return The inheritance type
```

<a id="sym-1811900"></a>

## FbxPropertyHandle::ModifyFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 139 · prototype

```
bool FbxPropertyHandle::ModifyFlags(FbxPropertyFlags::EFlags pFlags,bool pValue)
```

Комментарий исходника

```
According the given parameter Change the attributes of the property.
\param pFlags The given flags used as mask.
\param pValue If pValue is true, set mask with given flags, otherwise unset mask with given flags.
\return  If succeed, return true.
```

<a id="sym-1811901"></a>

## FbxPropertyHandle::SetFlagsInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 145 · prototype

```
bool FbxPropertyHandle::SetFlagsInheritType(FbxPropertyFlags::EFlags pFlags,FbxPropertyFlags::EInheritType pType)
```

Комментарий исходника

```
Sets the inheritance type for the given flag
\param pFlags The flag to set 
\param pType The inheritance type to set 
\return  If succeed, return true.
```

<a id="sym-1811902"></a>

## FbxPropertyHandle::GetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 148 · prototype

```
void * FbxPropertyHandle::GetUserData() const
```

Комментарий исходника

```
! Get the property user data.
```

<a id="sym-1811903"></a>

## FbxPropertyHandle::SetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 153 · prototype

```
bool FbxPropertyHandle::SetUserData(const void * pUserData)
```

Комментарий исходника

```
Set user data to the property
\param pUserData The given user data
\return  If succeed, return true.
```

<a id="sym-1811904"></a>

## FbxPropertyHandle::GetUserTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 156 · prototype

```
int FbxPropertyHandle::GetUserTag() const
```

Комментарий исходника

```
! Get the property user tag
```

<a id="sym-1811905"></a>

## FbxPropertyHandle::SetUserTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 161 · prototype

```
bool FbxPropertyHandle::SetUserTag(int pUserData)
```

Комментарий исходника

```
Set user tag to the property
\param pUserData The given user tag
\return  If succeed, return true.
```

<a id="sym-1811906"></a>

## FbxPropertyHandle::AddEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 171 · prototype

```
int FbxPropertyHandle::AddEnumValue(const char * pStringValue)
```

Комментарий исходника

```
Add new value at the end of the enum list in the property.
\param pStringValue The given new value
\return  The index of the value.
```

<a id="sym-1811907"></a>

## FbxPropertyHandle::InsertEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 176 · prototype

```
void FbxPropertyHandle::InsertEnumValue(int pIndex,const char * pStringValue)
```

Комментарий исходника

```
Insert new value at the given index of the enum list in property.
\param pIndex The given index
\param pStringValue The given new value
```

<a id="sym-1811908"></a>

## FbxPropertyHandle::GetEnumCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 180 · prototype

```
int FbxPropertyHandle::GetEnumCount()
```

Комментарий исходника

```
Get the enum count of enum list in property
\return The enum count of enum list in property
```

<a id="sym-1811909"></a>

## FbxPropertyHandle::SetEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 185 · prototype

```
void FbxPropertyHandle::SetEnumValue(int pIndex,const char * pStringValue)
```

Комментарий исходника

```
Set value at the given index of the enum list in the property.
\param pIndex  The given index
\param pStringValue The given new value used to instead the old value.
```

<a id="sym-1811910"></a>

## FbxPropertyHandle::RemoveEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 189 · prototype

```
void FbxPropertyHandle::RemoveEnumValue(int pIndex)
```

Комментарий исходника

```
Remove the value at the index of the enum list in the property.
\param pIndex The given index
```

<a id="sym-1811911"></a>

## FbxPropertyHandle::GetEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 194 · prototype

```
char * FbxPropertyHandle::GetEnumValue(int pIndex)
```

Комментарий исходника

```
Get the value at the index of enum list in the property.
\param pIndex    The given index
\return The value at the given index
```

<a id="sym-1811912"></a>

## FbxPropertyHandle::BeginCreateOrFindProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 202 · prototype

```
void FbxPropertyHandle::BeginCreateOrFindProperty()
```

Комментарий исходника

```
@{
! Create the map for find property in the property page
```

<a id="sym-1811913"></a>

## FbxPropertyHandle::EndCreateOrFindProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 205 · prototype

```
void FbxPropertyHandle::EndCreateOrFindProperty()
```

Комментарий исходника

```
! Clear the map which created for find property.
```

<a id="sym-1811914"></a>

## FbxPropertyHandle::IsRoot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 209 · function

```
bool FbxPropertyHandle::IsRoot() const
```

AST · строки 209–209

```
209 Возвращает ( mPage && mId == 0 ) ? true : false
```

<a id="sym-1811915"></a>

## FbxPropertyHandle::IsChildOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 214 · prototype

```
bool FbxPropertyHandle::IsChildOf(const FbxPropertyHandle & pParent) const
```

Комментарий исходника

```
Judge if the property is the child property of the given parent property.
\param pParent The given parent property handle
\return Return true if this property is child of given property.
```

<a id="sym-1811916"></a>

## FbxPropertyHandle::IsDescendentOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 219 · prototype

```
bool FbxPropertyHandle::IsDescendentOf(const FbxPropertyHandle & pParent) const
```

Комментарий исходника

```
Judge if the property is descendent property of the given property.
\param pParent The given parent property handle
\return Return true if this property is descendant of given property.
```

<a id="sym-1811917"></a>

## FbxPropertyHandle::SetParent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 224 · prototype

```
bool FbxPropertyHandle::SetParent(const FbxPropertyHandle & pOther)
```

Комментарий исходника

```
Set parent property handle.No matter what enters,the result is always false.
\param pOther
\return False
```

<a id="sym-1811918"></a>

## FbxPropertyHandle::Add

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 230 · prototype

```
FbxPropertyHandle FbxPropertyHandle::Add(const char * pName,const FbxPropertyHandle & pTypeInfo)
```

Комментарий исходника

```
Add a property to the property page.
\param pName The name of property.
\param pTypeInfo The added property's type info.
\return The handle of the new added property
```

<a id="sym-1811919"></a>

## FbxPropertyHandle::GetParent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 234 · prototype

```
FbxPropertyHandle FbxPropertyHandle::GetParent() const
```

Комментарий исходника

```
Get parent property
\return If the parent property exists, return the property handle,otherwise return -1.
```

<a id="sym-1811920"></a>

## FbxPropertyHandle::GetChild

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 238 · prototype

```
FbxPropertyHandle FbxPropertyHandle::GetChild() const
```

Комментарий исходника

```
Get child property 
\return  If the child property is exist, return the property handle,otherwise return -1.
```

<a id="sym-1811921"></a>

## FbxPropertyHandle::GetSibling

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 242 · prototype

```
FbxPropertyHandle FbxPropertyHandle::GetSibling() const
```

Комментарий исходника

```
Get sibling property  
\return If the sibling property is exist, return the property handle,otherwise return -1.
```

<a id="sym-1811922"></a>

## FbxPropertyHandle::GetFirstDescendent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 246 · prototype

```
FbxPropertyHandle FbxPropertyHandle::GetFirstDescendent() const
```

Комментарий исходника

```
Get first descendent property 
\return If the descendent property is exist, return the first descendent property handle,otherwise return -1.
```

<a id="sym-1811923"></a>

## FbxPropertyHandle::GetNextDescendent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 252 · prototype

```
FbxPropertyHandle FbxPropertyHandle::GetNextDescendent(const FbxPropertyHandle & pHandle) const
```

Комментарий исходника

```
Get first descendent property which after the given property 
\param pHandle The given property handle
\return If the descendent property can be found after the given property, 
return the first found property handle,otherwise return -1.
```

<a id="sym-1811924"></a>

## FbxPropertyHandle::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 258 · prototype

```
FbxPropertyHandle FbxPropertyHandle::Find(const char * pName,bool pCaseSensitive) const
```

Комментарий исходника

```
Find the property with given name 
\param pName The given property name
\param pCaseSensitive Decide if the given property name is case sensitive
\return  Return a property handle which be created with the found property.
```

<a id="sym-1811925"></a>

## FbxPropertyHandle::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 265 · prototype

```
FbxPropertyHandle FbxPropertyHandle::Find(const char * pName,const FbxPropertyHandle & pTypeInfo,bool pCaseSensitive) const
```

Комментарий исходника

```
Find the property with given name and type info.
\param pName The given property name
\param pTypeInfo The given property type info
\param pCaseSensitive Decide if the given property name is case sensitive
\return  Return a property handle which be created with the found property.
```

<a id="sym-1811926"></a>

## FbxPropertyHandle::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 274 · prototype

```
FbxPropertyHandle FbxPropertyHandle::Find(const char * pName,const char * pChildrenSeparator,bool pCaseSensitive) const
```

Комментарий исходника

```
Separate the given name by  children separator string and then find the property.The step is  
 strip the first part of the name and search, if the property can be found, strip the second part  
 of the name and continue search, until no property be found,then return the last found property.
\param pName The given property name
\param pChildrenSeparator The given children separator string 
\param pCaseSensitive Decide if the given property name is case sensitive
\return  Return a property handle which be created with the found property.
```

<a id="sym-1811927"></a>

## FbxPropertyHandle::Find

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 284 · prototype

```
FbxPropertyHandle FbxPropertyHandle::Find(const char * pName,const char * pChildrenSeparator,const FbxPropertyHandle & pTypeInfo,bool pCaseSensitive) const
```

Комментарий исходника

```
Separate the given name by  children separator string and then find the property.The step is  
 strip the first part of the name and search, if the property can be found, strip the second part  
 of the name and continue search, until no property be found,then return the last found property.
\param pName The given property name
\param pChildrenSeparator The given children separator string 
\param pTypeInfo The given property type info
\param pCaseSensitive Decide if the given property name is case sensitive
\return  Return a property handle which be created with the found property.
```

<a id="sym-1811928"></a>

## FbxPropertyHandle::ConnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 295 · prototype

```
bool FbxPropertyHandle::ConnectSrc(const FbxPropertyHandle & pSrc,const FbxConnection::EType pType=FbxConnection::eDefault)
```

Комментарий исходника

```
Connect source property.
\param pSrc    The given source property
\param pType    The given property type
\return If connect successfully, return true,otherwise, return false.
```

<a id="sym-1811929"></a>

## FbxPropertyHandle::GetSrcCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 301 · prototype

```
int FbxPropertyHandle::GetSrcCount(FbxConnectionPointFilter * pFilter=0) const
```

Комментарий исходника

```
Get source properties' count.
\param pFilter    The filter used to get sub connection point. If it is not zero, return the source count of the sub connection point.
Otherwise, return the src count of this property.
\return The count of source properties
```

<a id="sym-1811930"></a>

## FbxPropertyHandle::GetSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 308 · prototype

```
FbxPropertyHandle FbxPropertyHandle::GetSrc(FbxConnectionPointFilter * pFilter=0,int pIndex=0) const
```

Комментарий исходника

```
Get source property with the given index.
\param pFilter    The filter used to get sub connection point. If it is not zero, return the source property of the sub connection point.
Otherwise, return the source property of this property.
\param pIndex    The given index
\return The source property handle.
```

<a id="sym-1811931"></a>

## FbxPropertyHandle::DisconnectSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 313 · prototype

```
bool FbxPropertyHandle::DisconnectSrc(const FbxPropertyHandle & pSrc)
```

Комментарий исходника

```
Disconnect source property.
\param pSrc    The given source property
\return If disconnect successfully, return true, otherwise return false.
```

<a id="sym-1811932"></a>

## FbxPropertyHandle::IsConnectedSrc

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 318 · prototype

```
bool FbxPropertyHandle::IsConnectedSrc(const FbxPropertyHandle & pSrc)
```

Комментарий исходника

```
Judge if it is connected with the given source property.
\param pSrc    The given source property
\return If it is connected, return true, otherwise return false.
```

<a id="sym-1811933"></a>

## FbxPropertyHandle::ConnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 324 · prototype

```
bool FbxPropertyHandle::ConnectDst(const FbxPropertyHandle & pDst,const FbxConnection::EType pType=FbxConnection::eDefault)
```

Комментарий исходника

```
Connect destination property.
\param pDst    The given destination property
\param pType    The given property type
\return If connect successfully, return true,otherwise, return false.
```

<a id="sym-1811934"></a>

## FbxPropertyHandle::GetDstCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 330 · prototype

```
int FbxPropertyHandle::GetDstCount(FbxConnectionPointFilter * pFilter=0) const
```

Комментарий исходника

```
Get destination properties' count.
\param pFilter    The filter used to get sub connection point.If it is not zero,return the destination count of the sub connection point.
Otherwise, return the destination count of this property.
\return The count of destination properties
```

<a id="sym-1811935"></a>

## FbxPropertyHandle::GetDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 337 · prototype

```
FbxPropertyHandle FbxPropertyHandle::GetDst(FbxConnectionPointFilter * pFilter=0,int pIndex=0) const
```

Комментарий исходника

```
Get destination property with the given index.
\param pFilter    The filter used to get sub connection point.If it is not zero,return the destination property of the sub connection point.
Otherwise, return the destination property of this property.
\param pIndex    The given index
\return The destination property handle.
```

<a id="sym-1811936"></a>

## FbxPropertyHandle::DisconnectDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 342 · prototype

```
bool FbxPropertyHandle::DisconnectDst(const FbxPropertyHandle & pDst)
```

Комментарий исходника

```
Disconnect destination property.
\param pDst    The given destination property
\return If disconnect successfully, return true,otherwise, return false.
```

<a id="sym-1811937"></a>

## FbxPropertyHandle::IsConnectedDst

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 347 · prototype

```
bool FbxPropertyHandle::IsConnectedDst(const FbxPropertyHandle & pDst)
```

Комментарий исходника

```
Judge if it is connected with the given destination property.
\param pDst    The given destination property
\return If it is connected, return true,otherwise, return false.
```

<a id="sym-1811938"></a>

## FbxPropertyHandle::ClearConnectCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 350 · prototype

```
void FbxPropertyHandle::ClearConnectCache()
```

Комментарий исходника

```
! Clear connect cache
```

<a id="sym-1811939"></a>

## FbxPropertyHandle::WipeAllConnections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 353 · prototype

```
void FbxPropertyHandle::WipeAllConnections()
```

Комментарий исходника

```
! Clear all connect without sending any notification (Internal use ONLY)
```

<a id="sym-1811940"></a>

## FbxPropertyHandle::HasMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 368 · prototype

```
bool FbxPropertyHandle::HasMin() const
```

Комментарий исходника

```
Judge if this property has a minimum value.
\return If the minimum value exist, return true,otherwise, return false.
```

<a id="sym-1811941"></a>

## FbxPropertyHandle::GetMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 374 · prototype

```
bool FbxPropertyHandle::GetMin(void * pValue,EFbxType pValueType) const
```

Комментарий исходника

```
Get the minimum value and value type of this property.
\param pValue    The minimum value of this property.
\param pValueType The value type of this property.
\return If the minimum value exist, return true,otherwise, return false.
```

<a id="sym-1811942"></a>

## FbxPropertyHandle::SetMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 380 · prototype

```
bool FbxPropertyHandle::SetMin(const void * pValue,EFbxType pValueType)
```

Комментарий исходника

```
Set the minimum value and value type for this property.
\param pValue    The given minimum value .
\param pValueType The given value type .
\return If it be set successfully, return true,otherwise, return false.
```

<a id="sym-1811943"></a>

## FbxPropertyHandle::SetMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 386 · function

```
bool FbxPropertyHandle::SetMin(const T & pValue)
```

AST · строки 386–386

```
386 Возвращает SetMin(&pValue, FbxTypeOf(pValue))
```

<a id="sym-1811944"></a>

## FbxPropertyHandle::GetMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 392 · function

```
T FbxPropertyHandle::GetMin(const T * pFBX_TYPE) const
```

AST · строки 392–392

```
392 Объявляет — T lValue;
392 Вызывает GetMin(&lValue, FbxTypeOf(lValue))
392 Возвращает lValue
```

<a id="sym-1811945"></a>

## FbxPropertyHandle::HasSoftMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 396 · prototype

```
bool FbxPropertyHandle::HasSoftMin() const
```

Комментарий исходника

```
Judge if this property has soft minimum value.
\return If the soft minimum value exist, return true,otherwise, return false.
```

<a id="sym-1811946"></a>

## FbxPropertyHandle::GetSoftMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 402 · prototype

```
bool FbxPropertyHandle::GetSoftMin(void * pValue,EFbxType pValueType) const
```

Комментарий исходника

```
Get the soft minimum value and value type of this property.
\param pValue    The soft minimum value of this property.
\param pValueType The value type of this property.
\return If the soft minimum value exist, return true,otherwise, return false.
```

<a id="sym-1811947"></a>

## FbxPropertyHandle::SetSoftMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 408 · prototype

```
bool FbxPropertyHandle::SetSoftMin(const void * pValue,EFbxType pValueType)
```

Комментарий исходника

```
Set the soft minimum value and value type for this property.
\param pValue    The given soft minimum value .
\param pValueType The given value type .
\return If it be set successfully, return true,otherwise, return false.
```

<a id="sym-1811948"></a>

## FbxPropertyHandle::SetSoftMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 413 · function

```
bool FbxPropertyHandle::SetSoftMin(const T & pValue)
```

AST · строки 413–413

```
413 Возвращает SetSoftMin(&pValue, FbxTypeOf(pValue))
```

<a id="sym-1811949"></a>

## FbxPropertyHandle::GetSoftMin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 419 · function

```
T FbxPropertyHandle::GetSoftMin(const T * pFBX_TYPE) const
```

AST · строки 419–419

```
419 Объявляет — T lValue;
419 Вызывает GetSoftMin(&lValue, FbxTypeOf(lValue))
419 Возвращает lValue
```

<a id="sym-1811950"></a>

## FbxPropertyHandle::HasMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 423 · prototype

```
bool FbxPropertyHandle::HasMax() const
```

Комментарий исходника

```
Judge if this property has maximum value.
\return If the maximum value exist, return true,otherwise, return false.
```

<a id="sym-1811951"></a>

## FbxPropertyHandle::GetMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 429 · prototype

```
bool FbxPropertyHandle::GetMax(void * pValue,EFbxType pValueType) const
```

Комментарий исходника

```
Get the maximum value and value type of this property.
\param pValue    The maximum value of this property.
\param pValueType The value type of this property.
\return If the maximum value exist, return true,otherwise, return false.
```

<a id="sym-1811952"></a>

## FbxPropertyHandle::SetMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 435 · prototype

```
bool FbxPropertyHandle::SetMax(const void * pValue,EFbxType pValueType)
```

Комментарий исходника

```
Set the maximum value and value type for this property.
\param pValue    The given maximum value .
\param pValueType The given value type .
\return If it be set successfully, return true,otherwise, return false.
```

<a id="sym-1811953"></a>

## FbxPropertyHandle::SetMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 440 · function

```
bool FbxPropertyHandle::SetMax(const T & pValue)
```

AST · строки 440–440

```
440 Возвращает SetMax(&pValue, FbxTypeOf(pValue))
```

<a id="sym-1811954"></a>

## FbxPropertyHandle::GetMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 446 · function

```
T FbxPropertyHandle::GetMax(const T * pFBX_TYPE) const
```

AST · строки 446–446

```
446 Объявляет — T lValue;
446 Вызывает GetMax(&lValue, FbxTypeOf(lValue))
446 Возвращает lValue
```

<a id="sym-1811955"></a>

## FbxPropertyHandle::HasSoftMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 450 · prototype

```
bool FbxPropertyHandle::HasSoftMax() const
```

Комментарий исходника

```
Judge if this property has soft maximum value.
\return If the soft maximum value exist, return true,otherwise, return false.
```

<a id="sym-1811956"></a>

## FbxPropertyHandle::GetSoftMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 456 · prototype

```
bool FbxPropertyHandle::GetSoftMax(void * pValue,EFbxType pValueType) const
```

Комментарий исходника

```
Get the soft maximum value and value type of this property.
\param pValue    The soft maximum value of this property.
\param pValueType The value type of this property.
\return If the soft maximum value exist, return true,otherwise, return false.
```

<a id="sym-1811957"></a>

## FbxPropertyHandle::SetSoftMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 462 · prototype

```
bool FbxPropertyHandle::SetSoftMax(const void * pValue,EFbxType pValueType)
```

Комментарий исходника

```
Set the soft maximum value and value type for this property.
\param pValue    The given soft maximum value .
\param pValueType The given value type .
\return If it be set successfully, return true,otherwise, return false.
```

<a id="sym-1811958"></a>

## FbxPropertyHandle::SetSoftMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 467 · function

```
bool FbxPropertyHandle::SetSoftMax(const T & pValue)
```

AST · строки 467–467

```
467 Возвращает SetSoftMax(&pValue, FbxTypeOf(pValue))
```

<a id="sym-1811959"></a>

## FbxPropertyHandle::GetSoftMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 473 · function

```
T FbxPropertyHandle::GetSoftMax(const T * pFBX_TYPE) const
```

AST · строки 473–473

```
473 Объявляет — T lValue;
473 Вызывает GetSoftMax(&lValue, FbxTypeOf(lValue))
473 Возвращает lValue
```

<a id="sym-1811960"></a>

## FbxPropertyHandle::GetValueInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 483 · prototype

```
FbxPropertyFlags::EInheritType FbxPropertyHandle::GetValueInheritType(bool pCheckReferences) const
```

Комментарий исходника

```
Get value inherit type of this property.
\param pCheckReferences   If it is true,check instance of this property page,otherwise,only check this page.
\return The value inherit type of this property
```

<a id="sym-1811961"></a>

## FbxPropertyHandle::SetValueInheritType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 488 · prototype

```
bool FbxPropertyHandle::SetValueInheritType(FbxPropertyFlags::EInheritType pType)
```

Комментарий исходника

```
Set value inherit type for this property .
\param pType  The given value inherit type.
\return If set successfully, return true,otherwise, return false.
```

<a id="sym-1811962"></a>

## FbxPropertyHandle::GetDefaultValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 494 · prototype

```
bool FbxPropertyHandle::GetDefaultValue(void * pValue,EFbxType pValueType) const
```

Комментарий исходника

```
Get default value and value type of this property .
\param pValue  The gotten default value of this property.
\param pValueType The gotten default value type of this property.
\return If default value be gotten successfully, return true,otherwise, return false.
```

<a id="sym-1811963"></a>

## FbxPropertyHandle::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 500 · prototype

```
bool FbxPropertyHandle::Get(void * pValue,EFbxType pValueType) const
```

Комментарий исходника

```
Get value and value type of this property .
\param pValue  The gotten value of this property.
\param pValueType The gotten value type of this property.
\return If value be gotten successfully, return true,otherwise, return false.
```

<a id="sym-1811964"></a>

## FbxPropertyHandle::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 508 · prototype

```
bool FbxPropertyHandle::Set(const void * pValue,EFbxType pValueType,bool pCheckValueEquality)
```

Комментарий исходника

```
Set property value and value type for this property.
\param pValue    The given property value .
\param pValueType The given property value type 
\param pCheckValueEquality If it is true, when the given value is equal with
the property value, the property value will not be set.
\return If the property value be set successfully, return true,otherwise, return false.
```

<a id="sym-1811965"></a>

## FbxPropertyHandle::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 513 · function

```
bool FbxPropertyHandle::Set(const T & pValue)
```

AST · строки 513–513

```
513 Возвращает Set(&pValue, FbxTypeOf(pValue))
```

<a id="sym-1811966"></a>

## FbxPropertyHandle::Get

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 518 · function

```
T FbxPropertyHandle::Get(const T * pFBX_TYPE) const
```

AST · строки 518–518

```
518 Объявляет — T lValue;
518 Вызывает Get(&lValue, FbxTypeOf(lValue))
518 Возвращает lValue
```

<a id="sym-1811967"></a>

## FbxPropertyHandle::SetPageDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 527 · prototype

```
void FbxPropertyHandle::SetPageDataPtr(void * pData)
```

Комментарий исходника

```
Set the property page data pointer.
\param pData  The given page data pointer.
```

<a id="sym-1811968"></a>

## FbxPropertyHandle::GetPageDataPtr

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 531 · prototype

```
void * FbxPropertyHandle::GetPageDataPtr() const
```

Комментарий исходника

```
Get property page data pointer.
\return The gotten property page data pointer.
```

<a id="sym-1811969"></a>

## FbxPropertyHandle::PushPropertiesToParentInstance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 540 · prototype

```
bool FbxPropertyHandle::PushPropertiesToParentInstance()
```

Комментарий исходника

```
Push properties to parent instance.
\return If push successful return true,otherwise,return false.
```

<a id="sym-1811970"></a>

## FbxPropertyHandle::IsAReferenceTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 549 · prototype

```
bool FbxPropertyHandle::IsAReferenceTo(void) const
```

Комментарий исходника

```
Judge if this property page is a instance of other page.
\return If this property page is a instance of other page, return true,otherwise,return false.
```

<a id="sym-1811971"></a>

## FbxPropertyHandle::GetReferenceTo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 553 · prototype

```
void * FbxPropertyHandle::GetReferenceTo(void) const
```

Комментарий исходника

```
Get the property page which this property page make reference to
\return The property page which this property page make reference to
```

<a id="sym-1811972"></a>

## FbxPropertyHandle::IsReferencedBy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 557 · prototype

```
bool FbxPropertyHandle::IsReferencedBy(void) const
```

Комментарий исходника

```
Judge if this property page is referenced by other pages.
\return If this property page is referenced by other pages, return true,otherwise,return false.
```

<a id="sym-1811973"></a>

## FbxPropertyHandle::GetReferencedByCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 561 · prototype

```
int FbxPropertyHandle::GetReferencedByCount(void) const
```

Комментарий исходника

```
Get the count of property pages which make reference to this property page.
\return The count of property pages which make reference to this property page.
```

<a id="sym-1811974"></a>

## FbxPropertyHandle::GetReferencedBy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertyhandle.h, строка 566 · prototype

```
void * FbxPropertyHandle::GetReferencedBy(int pIndex) const
```

Комментарий исходника

```
According the given index,get the property page which make reference to this property page.
\param pIndex The given index
\return The pointer to the property page which reference to this property page and be found by index.
```

<a id="sym-1811975"></a>

## FbxNameMapCompare::operator ()

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 29 · function

```
int FbxNameMapCompare::operator ()(const FbxNameMapKey & pKeyA,const FbxNameMapKey & pKeyB) const
```

AST · строки 29–34

```
31 Если ( pKeyA.mFirst < pKeyB.mFirst )
31   Возвращает -1
32 Иначе
32   Если ( pKeyA.mFirst > pKeyB.mFirst )
32     Возвращает 1
33 Возвращает strcmp(pKeyA.mSecond, pKeyB.mSecond)
```

<a id="sym-1811976"></a>

## FbxPropertyInfo::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 40 · prototype

```
FbxPropertyInfo::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1811977"></a>

## FbxPropertyInfo::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 41 · function

```
FbxPropertyInfo * FbxPropertyInfo::Create(const char * pName,FbxPropertyPage * pTypeInfo)
```

AST · строки 41–41

```
41 Возвращает FbxNew< FbxPropertyInfo >(pName,pTypeInfo)
```

<a id="sym-1811978"></a>

## FbxPropertyInfo::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 42 · function

```
FbxPropertyInfo * FbxPropertyInfo::Create(const char * pName,EFbxType pType=eFbxUndefined)
```

AST · строки 42–42

```
42 Возвращает FbxNew< FbxPropertyInfo >(pName,pType)
```

<a id="sym-1811979"></a>

## FbxPropertyInfo::Destroy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 43 · function

```
void FbxPropertyInfo::Destroy()
```

Передаёт управление FbxDelete с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает FbxDelete(this)
```

<a id="sym-1811980"></a>

## FbxPropertyInfo::Clone

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 44 · function

```
FbxPropertyInfo * FbxPropertyInfo::Clone(FbxPropertyPage *)
```

AST · строки 44–56

```
48 Если (mTypeInfo)
50   Возвращает FbxNew< FbxPropertyInfo >(mName,mTypeInfo)
52 Иначе
54   Возвращает FbxNew< FbxPropertyInfo >(mName,mType)
```

<a id="sym-1811981"></a>

## FbxPropertyInfo::IncRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 58 · function

```
void FbxPropertyInfo::IncRef()
```

AST · строки 58–58

```
58 Операция — mRef++
```

<a id="sym-1811982"></a>

## FbxPropertyInfo::DecRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 59 · function

```
void FbxPropertyInfo::DecRef()
```

AST · строки 59–59

```
59 Операция — mRef--
59 Если (mRef==0)
59   Вызывает FbxDelete(this)
```

<a id="sym-1811983"></a>

## FbxPropertyInfo::GetRef

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 60 · function

```
int FbxPropertyInfo::GetRef()
```

AST · строки 60–60

```
60 Возвращает mRef
```

<a id="sym-1811984"></a>

## FbxPropertyInfo::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 64 · function

```
FbxStringSymbol FbxPropertyInfo::GetName() const
```

AST · строки 64–64

```
64 Возвращает mName
```

<a id="sym-1811985"></a>

## FbxPropertyInfo::GetType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 65 · prototype

```
EFbxType FbxPropertyInfo::GetType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1811986"></a>

## FbxPropertyInfo::GetTypeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 66 · function

```
FbxPropertyPage * FbxPropertyInfo::GetTypeInfo() const
```

AST · строки 66–66

```
66 Возвращает mTypeInfo
```

<a id="sym-1811987"></a>

## FbxPropertyInfo::SetLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 68 · function

```
void FbxPropertyInfo::SetLabel(const char * pLabel)
```

Выполняет присваивание mLabel из pLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в mLabel значение pLabel
```

<a id="sym-1811988"></a>

## FbxPropertyInfo::GetLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 69 · function

```
const char * FbxPropertyInfo::GetLabel() const
```

AST · строки 69–69

```
69 Возвращает mLabel.IsEmpty() ? "" : ((const char*)mLabel)
```

<a id="sym-1811989"></a>

## FbxPropertyInfo::SetUserTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 71 · function

```
void FbxPropertyInfo::SetUserTag(int pUserTag)
```

Выполняет присваивание mUserTag из pUserTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в mUserTag значение pUserTag
```

<a id="sym-1811990"></a>

## FbxPropertyInfo::GetUserTag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 72 · function

```
int FbxPropertyInfo::GetUserTag() const
```

AST · строки 72–72

```
72 Возвращает mUserTag
```

<a id="sym-1811991"></a>

## FbxPropertyInfo::SetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 74 · function

```
void FbxPropertyInfo::SetUserData(const void * pUserData)
```

AST · строки 74–74

```
74 Записывает в mUserData значение (void*)pUserData
```

<a id="sym-1811992"></a>

## FbxPropertyInfo::GetUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 75 · function

```
void * FbxPropertyInfo::GetUserData() const
```

AST · строки 75–75

```
75 Возвращает mUserData
```

<a id="sym-1811993"></a>

## FbxPropertyInfo::AddEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 78 · function

```
int FbxPropertyInfo::AddEnumValue(const char * pStringValue)
```

AST · строки 78–91

```
80 Объявляет — EFbxType lType = GetType();
81 Если (lType == eFbxEnum || lType == eFbxEnumM)
83   Если (!mEnumList)
84     Вызывает mEnumList.Reset(FbxNew< FbxStringList >())
86   Объявляет — bool lCanAdd = (lType == eFbxEnumM || mEnumList->FindIndex( pStringValue ) == -1);
87   Если ( lCanAdd )
88     Возвращает mEnumList->Add((char*)pStringValue)
90 Возвращает -1
```

<a id="sym-1811994"></a>

## FbxPropertyInfo::InsertEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 93 · function

```
void FbxPropertyInfo::InsertEnumValue(int pIndex,const char * pStringValue)
```

AST · строки 93–105

```
95 Объявляет — EFbxType lType = GetType();
96 Если (lType == eFbxEnum || lType == eFbxEnumM)
98   Если (!mEnumList)
99     Вызывает mEnumList.Reset(FbxNew< FbxStringList >())
101   Объявляет — bool lCanAdd = (lType == eFbxEnumM || mEnumList->FindIndex( pStringValue ) == -1);
102   Если ( lCanAdd )
103     Вызывает mEnumList->InsertAt(pIndex,(char*)pStringValue)
```

<a id="sym-1811995"></a>

## FbxPropertyInfo::GetEnumCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 107 · function

```
int FbxPropertyInfo::GetEnumCount()
```

AST · строки 107–110

```
109 Возвращает mEnumList ? mEnumList->GetCount() : 0
```

<a id="sym-1811996"></a>

## FbxPropertyInfo::SetEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 112 · function

```
void FbxPropertyInfo::SetEnumValue(int pIndex,const char * pStringValue)
```

AST · строки 112–124

```
114 Объявляет — EFbxType lType = GetType();
115 Если (lType == eFbxEnum || lType == eFbxEnumM)
117   Если (!mEnumList)
118     Вызывает mEnumList.Reset(FbxNew< FbxStringList >())
120   Объявляет — bool lCanAdd = (lType == eFbxEnumM || mEnumList->FindIndex( pStringValue ) == -1);
121   Если (lCanAdd)
122     Вызывает mEnumList->SetStringAt(pIndex,(char*)pStringValue)
```

<a id="sym-1811997"></a>

## FbxPropertyInfo::RemoveEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 126 · function

```
void FbxPropertyInfo::RemoveEnumValue(int pIndex)
```

AST · строки 126–136

```
128 Объявляет — EFbxType lType = GetType();
129 Если (lType == eFbxEnum || lType == eFbxEnumM)
131   Если (!mEnumList)
132     Вызывает mEnumList.Reset(FbxNew< FbxStringList >())
134   Вызывает mEnumList->RemoveAt(pIndex)
```

<a id="sym-1811998"></a>

## FbxPropertyInfo::GetEnumValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 138 · function

```
char * FbxPropertyInfo::GetEnumValue(int pIndex)
```

AST · строки 138–147

```
140 Объявляет — char* lValue = NULL;
141 Объявляет — EFbxType lType = GetType();
142 Если (lType == eFbxEnum || lType == eFbxEnumM)
144   Записывает в lValue значение mEnumList ? mEnumList->GetStringAt(pIndex) : 0
146 Возвращает lValue
```

<a id="sym-1811999"></a>

## FbxPropertyInfo::HasMinMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 153 · function

```
bool FbxPropertyInfo::HasMinMax(EValueIndex pId) const
```

AST · строки 153–156

```
155 Возвращает mMinMaxValue[pId] != NULL
```

<a id="sym-1812000"></a>

## FbxPropertyInfo::GetMinMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/core/fbxpropertypage.h, строка 158 · function

```
bool FbxPropertyInfo::GetMinMax(EValueIndex pId,void * pValue,EFbxType pValueType) const
```

AST · строки 158–164

```
160 Если (mMinMaxValue[pId])
161   Возвращает FbxTypeCopy(pValue, pValueType, mMinMaxValue[pId], GetType())
163 Возвращает false
```

