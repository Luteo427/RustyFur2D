# Записи 426001–427000

[По модулям](README.md) · [Предыдущий том](symbols-0426.md) · [Следующий том](symbols-0428.md)

<a id="sym-426001"></a>

## AJATimeCode::AJATimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 33 · prototype

```
AJATimeCode::AJATimeCode(const std::string & str,const AJATimeBase & timeBase,bool bDropFrame,bool bStdTcForHfr=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426002"></a>

## AJATimeCode::AJATimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 34 · prototype

```
AJATimeCode::AJATimeCode(const std::string & str,const AJATimeBase & timeBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-426003"></a>

## AJATimeCode::AJATimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 35 · prototype

```
AJATimeCode::AJATimeCode(const AJATimeCode & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-426004"></a>

## AJATimeCode::~AJATimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 37 · prototype

```
AJATimeCode::~AJATimeCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-426005"></a>

## AJATimeCode::CalcFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 52 · prototype

```
uint32_t AJATimeCode::CalcFrame(uint32_t h,uint32_t m,uint32_t s,uint32_t f,const AJATimeBase & timeBase,bool bDropFrame,bool bStdTcForHfr,uint32_t addFrame)
```

Комментарий исходника

```
Calculate frame count given hmsf presentation.

@param[in]  h				specifies the hours value.
@param[in]  m				specifies the minutes value.
@param[in]  s				specifies the seconds value.
@param[in]  f				specifies the frames value.
@param[in]	timeBase		frame rate from which to calculate string.
@param[in]  bDropFrame		true if using drop frame calculation.
@param[in]	bStdTcForHfr	true to use standard (LFR) frame values (1/2 frame values for framerates above 30 fps, 1/4 for rates above 60)
@param[in]	addFrame		number of frames to add when bStdTcForHfr=true (e.g given 60 fps, h=m=s=0 f=29 addFrame=1 -> return=59).
@return Return calculated frame count based on input values
```

<a id="sym-426006"></a>

## AJATimeCode::CalcHmsf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 67 · prototype

```
uint32_t AJATimeCode::CalcHmsf(uint32_t & h,uint32_t & m,uint32_t & s,uint32_t & f,uint32_t frame,const AJATimeBase & timeBase,bool bDropFrame,bool bStdTcForHfr)
```

Комментарий исходника

```
Calculate hmsf values given frame count. Return add-frame remainder when using std timecode presentation

@param[out]  h				specifies the hours value.
@param[out]  m				specifies the minutes value.
@param[out]  s				specifies the seconds value.
@param[out]  f				specifies the frames value.
@param[in]   frame			frame count.
@param[in]   timeBase		frame rate from which to calculate hmsf values.
@param[in]   bDropFrame		true to use drop frame calculation.
@param[in]	 bStdTcForHfr	true to use standard (LFR) frame values (1/2 frame values for framerates above 30 fps, 1/4 for rates above 60 fps)
@return Return remaining uncounted frame with bStdTcForHfr=true (e.g given 60 fps, frame=59 => h=m=s=0 f=29 return=1)
```

<a id="sym-426007"></a>

## AJATimeCode::QueryString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 80 · prototype

```
void AJATimeCode::QueryString(std::string & str,const AJATimeBase & timeBase,bool bDropFrame,bool bStdTcForHfr,AJATimecodeNotation notation=AJA_TIMECODE_LEGACY)
```

Комментарий исходника

```
Query string showing timecode for current frame count given the passed parameters.

@param[out] str				string in which to place timecode.
@param[in]	timeBase		frame rate from which to calculate string.
@param[in]	bDropFrame		drop frame value for string.
@param[in]	bStdTcForHfr	true to use standard (LFR) frame values (1/2 frame values for framerates above 30 fps, 1/4 for rates above 60)
@param[in]  notation		specifies ::AJATimecodeNotation for timecode delimiters
@see		\ref anctimecodedisplay
```

<a id="sym-426008"></a>

## AJATimeCode::QueryString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 91 · prototype

```
void AJATimeCode::QueryString(std::string & str,const AJATimeBase & timeBase,bool bDropFrame,AJATimecodeNotation notation=AJA_TIMECODE_LEGACY)
```

Комментарий исходника

```
Query string showing timecode for current frame count given the passed parameters.

@param[out] str				string in which to place timecode.
@param[in]	timeBase		frame rate from which to calculate string.
@param[in]	bDropFrame		drop frame value for string.
@param[in]  notation		specifies ::AJATimecodeNotation for timecode delimiters
@see		\ref anctimecodedisplay
```

<a id="sym-426009"></a>

## AJATimeCode::QuerySMPTEString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 100 · prototype

```
void AJATimeCode::QuerySMPTEString(char * pString,const AJATimeBase & timeBase,bool bDropFrame)
```

Комментарий исходника

```
Query SMPTE string showing timecode for current frame count given the passed parameters.

@param[out] pString			buffer in which to place string.
@param[in]	timeBase		frame rate from which to calculate string.
@param[in]	bDropFrame		drop frame value for string.
```

<a id="sym-426010"></a>

## AJATimeCode::QuerySMPTEStringSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 107 · prototype

```
int AJATimeCode::QuerySMPTEStringSize(void)
```

Комментарий исходника

```
Query SMPTE string byte count.

@return		number of bytes in SMPTE timecode string.
```

<a id="sym-426011"></a>

## AJATimeCode::QueryFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 114 · prototype

```
uint32_t AJATimeCode::QueryFrame(void) const
```

Комментарий исходника

```
Query frame number.

@return		frame number.
```

<a id="sym-426012"></a>

## AJATimeCode::QueryStdTimecodeForHfr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 122 · function

```
bool AJATimeCode::QueryStdTimecodeForHfr()
```

AST · строки 122–122

```
122 Возвращает m_stdTcForHfr
```

<a id="sym-426013"></a>

## AJATimeCode::QueryHmsf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 134 · prototype

```
void AJATimeCode::QueryHmsf(uint32_t & h,uint32_t & m,uint32_t & s,uint32_t & f,const AJATimeBase & timeBase,bool bDropFrame) const
```

Комментарий исходника

```
Query hmsf values showing timecode for current frame count given the passed parameters.

@param[out] h				specifies the hours value.
@param[out] m				specifies the minutes value.
@param[out] s				specifies the seconds value.
@param[out] f				specifies the frames value.
@param[in]	timeBase		frame rate from which to calculate string.
@param[in]	bDropFrame		drop frame value for string.
```

<a id="sym-426014"></a>

## AJATimeCode::Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 141 · prototype

```
void AJATimeCode::Set(uint32_t frame)
```

Комментарий исходника

```
Set current frame number.

@param[in]	frame						new frame number.
```

<a id="sym-426015"></a>

## AJATimeCode::Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 149 · prototype

```
void AJATimeCode::Set(const std::string & str,const AJATimeBase & timeBase)
```

Комментарий исходника

```
Set current frame number.

@param[in]	str				xx:xx:xx:xx style string representing new frame number.
@param[in]	timeBase		frame rate associated with pString.
```

<a id="sym-426016"></a>

## AJATimeCode::SetWithCleanup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 158 · prototype

```
void AJATimeCode::SetWithCleanup(const std::string & str,const AJATimeBase & timeBase,bool bDrop)
```

Комментарий исходника

```
Set current frame number.  A variant which may have junk in the string.

@param[in]	str				xx:xx:xx:xx style string representing new frame number.
@param[in]	timeBase		frame rate associated with pString.
@param[in]	bDrop			true if drop frame
```

<a id="sym-426017"></a>

## AJATimeCode::Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 167 · prototype

```
void AJATimeCode::Set(const std::string & str,const AJATimeBase & timeBase,bool bDropFrame)
```

Комментарий исходника

```
Set current frame number.

@param[in]	str				xx:xx:xx:xx style string representing new frame number.
@param[in]	timeBase		frame rate associated with pString.
@param[in]	bDropFrame		true if forcing dropframe, false otherwise.
```

<a id="sym-426018"></a>

## AJATimeCode::SetHmsf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 181 · prototype

```
void AJATimeCode::SetHmsf(uint32_t h,uint32_t m,uint32_t s,uint32_t f,const AJATimeBase & timeBase,bool bDropFrame,bool bStdTcForHfr,uint32_t addFrame)
```

Комментарий исходника

```
Set current frame number.

@param[in]	h				specifies the hours value.
@param[in]	m				specifies the minutes value.
@param[in]	s				specifies the seconds value.
@param[in]	f				specifies the frames value.
@param[in]	timeBase		frame rate associated with hmsf.
@param[in]	bDropFrame		true if forcing dropframe, false otherwise.
@param[in]	bStdTcForHfr	true to use standard (LFR) frame values (1/2 frame values for framerates above 30 fps, 1/4 for rates above 60)
@param[in]	addFrame		number of frames to add when using std TC presentation (e.g given 60 fps, 00:00:00.29 addFrame=0 => set:frame=58 .. 00:00:00:29 addFrame=1 => set:frame=59).
```

<a id="sym-426019"></a>

## AJATimeCode::SetHmsf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 182 · prototype

```
void AJATimeCode::SetHmsf(uint32_t h,uint32_t m,uint32_t s,uint32_t f,const AJATimeBase & timeBase,bool bDropFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-426020"></a>

## AJATimeCode::SetSMPTEString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 190 · prototype

```
void AJATimeCode::SetSMPTEString(const char * pBufr,const AJATimeBase & timeBase)
```

Комментарий исходника

```
Set timecode via a SMPTE string.

@param[in]	pBufr			pointer to string.
@param[in]	timeBase		time base associated with string.
```

<a id="sym-426021"></a>

## AJATimeCode::SetRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 200 · prototype

```
void AJATimeCode::SetRP188(const uint32_t inDBB,const uint32_t inLo,const uint32_t inHi,const AJATimeBase & inTimeBase)
```

Комментарий исходника

```
Set timecode via RP188 bytes.

@param[in]	inDBB		Specifies the DBB bits of the RP188 struct.
@param[in]	inLo		Specifies the lo-order 32-bit word of the RP188 struct.
@param[in]	inHi		Specifies the hi-order 32-bit word of the RP188 struct.
@param[in]	inTimeBase	Specifies the time base to use.
```

<a id="sym-426022"></a>

## AJATimeCode::QueryRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 213 · prototype

```
void AJATimeCode::QueryRP188(uint32_t & outDBB,uint32_t & outLo,uint32_t & outHi,const AJATimeBase & timeBase,const bool bDrop)
```

Комментарий исходника

```
Get RP188 register values using the given timebase, and drop frame.

@param[out] outDBB		Receives the DBB component.
@param[out] outLo		Receives the low byte component.
@param[out] outHi		Receives the high byte component.
@param[in]	timeBase	Specifies the AJATimeBase to use.
@param[in]	bDrop		Specify true if forcing drop-frame;	 otherwise false.
@bug		Unimplemented.
@todo		Needs to be implemented.
```

<a id="sym-426023"></a>

## AJATimeCode::SetStdTimecodeForHfr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 220 · function

```
void AJATimeCode::SetStdTimecodeForHfr(bool bStdTc)
```

Выполняет присваивание m_stdTcForHfr из bStdTc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–220

```
220 Записывает в m_stdTcForHfr значение bStdTc
```

<a id="sym-426024"></a>

## AJATimeCode::QueryIsDropFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 228 · prototype

```
bool AJATimeCode::QueryIsDropFrame(const std::string & str)
```

Комментарий исходника

```
Query string showing timecode for current frame count given the passed parameters.

@param[in]	str						string with timecode
```

<a id="sym-426025"></a>

## AJATimeCode::QueryStringSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 231 · prototype

```
int AJATimeCode::QueryStringSize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426026"></a>

## AJATimeCode::QueryIsRP188DropFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 240 · prototype

```
bool AJATimeCode::QueryIsRP188DropFrame(const uint32_t inDBB,const uint32_t inLo,const uint32_t inHi)
```

Комментарий исходника

```
Query if rp188 data is drop frame or not

@param[in]	inDBB	Specifies the DBB bits of the RP188 struct.
@param[in]	inLo	Specifies the lo-order 32-bit word of the RP188 struct.
@param[in]	inHi	Specifies the hi-order 32-bit word of the RP188 struct.
```

<a id="sym-426027"></a>

## AJATimeCode::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 242 · prototype

```
AJATimeCode & AJATimeCode::operator =(const AJATimeCode & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-426028"></a>

## AJATimeCode::operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 243 · prototype

```
AJATimeCode & AJATimeCode::operator +=(const AJATimeCode & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-426029"></a>

## AJATimeCode::operator -=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 244 · prototype

```
AJATimeCode & AJATimeCode::operator -=(const AJATimeCode & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-426030"></a>

## AJATimeCode::operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 245 · prototype

```
AJATimeCode & AJATimeCode::operator +=(const int32_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-426031"></a>

## AJATimeCode::operator -=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 246 · prototype

```
AJATimeCode & AJATimeCode::operator -=(const int32_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-426032"></a>

## AJATimeCode::operator +

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 247 · prototype

```
const AJATimeCode AJATimeCode::operator +(const AJATimeCode & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426033"></a>

## AJATimeCode::operator +

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 248 · prototype

```
const AJATimeCode AJATimeCode::operator +(const int32_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426034"></a>

## AJATimeCode::operator -

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 249 · prototype

```
const AJATimeCode AJATimeCode::operator -(const AJATimeCode & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426035"></a>

## AJATimeCode::operator -

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 250 · prototype

```
const AJATimeCode AJATimeCode::operator -(const int32_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426036"></a>

## AJATimeCode::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 251 · prototype

```
bool AJATimeCode::operator ==(const AJATimeCode & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426037"></a>

## AJATimeCode::operator <

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 252 · prototype

```
bool AJATimeCode::operator <(const AJATimeCode & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426038"></a>

## AJATimeCode::operator <

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 253 · prototype

```
bool AJATimeCode::operator <(const int32_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426039"></a>

## AJATimeCode::operator >

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 254 · prototype

```
bool AJATimeCode::operator >(const AJATimeCode & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426040"></a>

## AJATimeCode::operator >

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 255 · prototype

```
bool AJATimeCode::operator >(const int32_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426041"></a>

## AJATimeCode::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 256 · prototype

```
bool AJATimeCode::operator !=(const AJATimeCode & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426042"></a>

## AJATimeCode::QueryString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 259 · prototype

```
void AJATimeCode::QueryString(char * pStr,const AJATimeBase & tb,bool df,AJATimecodeNotation notation=AJA_TIMECODE_LEGACY)
```

Реализация для этой записи пока не установлена.

<a id="sym-426043"></a>

## AJATimeCode::QueryRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 260 · prototype

```
void AJATimeCode::QueryRP188(uint32_t * pDbb,uint32_t * pLo,uint32_t * pHi,const AJATimeBase & tb,bool drop)
```

Реализация для этой записи пока не установлена.

<a id="sym-426044"></a>

## AJATimeCodeBurn::AJATimeCodeBurn

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecodeburn.h, строка 22 · prototype

```
AJA_EXPORT AJATimeCodeBurn::AJATimeCodeBurn(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426045"></a>

## AJATimeCodeBurn::~AJATimeCodeBurn

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecodeburn.h, строка 23 · prototype

```
AJA_EXPORT AJATimeCodeBurn::~AJATimeCodeBurn(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426046"></a>

## AJATimeCodeBurn::RenderTimeCodeFont

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecodeburn.h, строка 32 · prototype

```
AJA_EXPORT bool AJATimeCodeBurn::RenderTimeCodeFont(AJA_PixelFormat pixelFormat,uint32_t numPixels,uint32_t numLines)
```

Комментарий исходника

```
Render a small set of characters for timecode ahead of time...This needs to be called before
BurnTimeCode or BurnTimeCode will fail.

@param[in]	pixelFormat		Specifies the pixel format of the rendering buffer.
@param[in]	numPixels		Specifies the raster bitmap width.
@param[in]	numLines		Specifies the raster bitmap height.
```

<a id="sym-426047"></a>

## AJATimeCodeBurn::BurnTimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecodeburn.h, строка 43 · prototype

```
AJA_EXPORT bool AJATimeCodeBurn::BurnTimeCode(void * pBaseVideoAddress,const std::string & inTimeCodeStr,const uint32_t inYPercent)
```

Комментарий исходника

```
Burns a timecode in with simple font 00:00:00;00.


@param[in]	pBaseVideoAddress	Base address of Raster
@param[in]	inTimeCodeStr		A string containing something like "00:00:00:00"
@param[in]	inYPercent			Percent down the screen. If 0, will make it 80.
@returns	True if successful;	 otherwise false.
```

<a id="sym-426048"></a>

## AJATimeCodeBurn::BurnTimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecodeburn.h, строка 48 · prototype

```
AJA_EXPORT bool AJATimeCodeBurn::BurnTimeCode(char * pBaseVideoAddress,const char * pTimeCodeString,const uint32_t percentY)
```

Комментарий исходника

```
DEPRECATED: Use std::string version of this function.
```

<a id="sym-426049"></a>

## AJATimeCodeBurn::CopyDigit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecodeburn.h, строка 52 · prototype

```
void AJATimeCodeBurn::CopyDigit(int digitOffset,char * pFrameBuff)
```

Реализация для этой записи пока не установлена.

<a id="sym-426050"></a>

## AJATimeCodeBurn::writeV210Pixel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecodeburn.h, строка 53 · prototype

```
void AJATimeCodeBurn::writeV210Pixel(char ** pBytePtr,int x,int c,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-426051"></a>

## AJATimeCodeBurn::writeYCbCr10PackedPlanerPixel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecodeburn.h, строка 54 · prototype

```
void AJATimeCodeBurn::writeYCbCr10PackedPlanerPixel(char ** pBytePtr,int x,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-426052"></a>

## AJATimer::AJATimer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 28 · prototype

```
AJATimer::AJATimer(const AJATimerPrecision precision=AJATimerPrecisionMilliseconds)
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается AJATimer (const AJATimerPrecision precision = AJATimerPrecisionMilliseconds). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426053"></a>

## AJATimer::~AJATimer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 29 · function

```
AJATimer::~AJATimer()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-426054"></a>

## AJATimer::Start

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 34 · prototype

```
void AJATimer::Start(void)
```

Комментарий исходника

```
Starts me. If already running, re-starts me.
```

<a id="sym-426055"></a>

## AJATimer::Stop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 39 · prototype

```
void AJATimer::Stop(void)
```

Комментарий исходника

```
Stops me. If already stopped, re-stops me.
```

<a id="sym-426056"></a>

## AJATimer::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 44 · prototype

```
void AJATimer::Reset(void)
```

Комментарий исходника

```
Resets me to a stopped state with no elapsed time, without changing my precision.
```

<a id="sym-426057"></a>

## AJATimer::ElapsedTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 54 · prototype

```
uint32_t AJATimer::ElapsedTime(void) const
```

Комментарий исходника

```
Get the elapsed time.

If the timer is running, return the elapsed time since Start() was called.	If Stop() 
has been called, return the time between Start() and Stop().

@return		The elapsed time in selected timer precision units
```

<a id="sym-426058"></a>

## AJATimer::ETSecs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 64 · function

```
double AJATimer::ETSecs(void) const
```

AST · строки 64–64

```
64 Возвращает double(ElapsedTime()) * PrecisionSecs(Precision())
```

<a id="sym-426059"></a>

## AJATimer::Timeout

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 74 · function

```
bool AJATimer::Timeout(const uint32_t interval) const
```

AST · строки 74–74

```
74 Возвращает (ElapsedTime() >= interval)
```

<a id="sym-426060"></a>

## AJATimer::IsRunning

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 81 · function

```
bool AJATimer::IsRunning(void) const
```

AST · строки 81–81

```
81 Возвращает mRun
```

<a id="sym-426061"></a>

## AJATimer::Precision

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 88 · function

```
AJATimerPrecision AJATimer::Precision(void) const
```

AST · строки 88–88

```
88 Возвращает mPrecision
```

<a id="sym-426062"></a>

## AJATimer::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 97 · prototype

```
std::ostream & AJATimer::Print(std::ostream & oss) const
```

Комментарий исходника

```
Prints my elapsed time into the given output stream.

@param		oss		the output stream to use
@return				the output stream being used
```

<a id="sym-426063"></a>

## AJATimer::PrecisionName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 107 · prototype

```
std::string AJATimer::PrecisionName(const AJATimerPrecision precision,const bool longName=true)
```

Комментарий исходника

```
Return the display string for the given timer precision enum.

@param	precision	The precision enum to get the display string for.
@param	longName	If true the string is set to a long description, otherwise an abbreviation.
@return				string description
```

<a id="sym-426064"></a>

## AJATimer::PrecisionSecs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 115 · prototype

```
double AJATimer::PrecisionSecs(const AJATimerPrecision precision)
```

Комментарий исходника

```
Return the fraction of a second as a double-precision floating point value for the given timer precision.

@param	precision	The precision enum to get the display string for.
@return				double-precision value
```

<a id="sym-426065"></a>

## AJATimer::SetStopTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 124 · function

```
void AJATimer::SetStopTime(const uint64_t inIncr)
```

Границы Ctags · строки 124–124

```
124 Записывает в mStartTime значение 0
124 Записывает в mStopTime значение inIncr
```

<a id="sym-426066"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timer.h, строка 128 · function

```
AJA_EXPORT std::ostream & operator <<(std::ostream & oss,const AJATimer & inObj)
```

Возвращает результат inObj.Print с аргументами oss. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 128–128

```
128 Возвращает inObj.Print(oss)
```

<a id="sym-426067"></a>

## wcstoupper

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/types.h, строка 219 · function

```
wchar_t wcstoupper(wchar_t c)
```

AST · строки 219–228

```
222 Объявляет — wchar_t newChar = c;
224 Если (c >= (wchar_t)L'a' && c <= (wchar_t)L'z')
225   Записывает в newChar значение c - (L'a' - L'A')
227 Возвращает newChar
```

<a id="sym-426068"></a>

## wcscasecmp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/types.h, строка 230 · function

```
int wcscasecmp(const wchar_t * string1,const wchar_t * string2)
```

AST · строки 230–257

```
232 Объявляет — int retVal = 0;
234 Объявляет — int str1Len = (int)wcslen(string1);
235 Объявляет — int str2Len = (int)wcslen(string2);
237 Если (str1Len > str2Len)
238   Записывает в retVal значение 1
239 Иначе
239   Если (str1Len < str2Len)
240     Записывает в retVal значение -1
241   Иначе
243     Объявляет — bool match = true;
244     Цикл — for(int i=0;i<str1Len;i++)
246       Если (wcstoupper(string1[i]) != wcstoupper(string2[i]))
248         Записывает в match значение false
249         Выходит из ближайшего цикла или switch — break;
253     Если (!match)
254       Записывает в retVal значение -1
256 Возвращает retVal
```

<a id="sym-426069"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 40 · prototype

```
AJAVariant::AJAVariant(const AJAVariantType type=AJA_VARIANT_INT32)
```

Реализация для этой записи пока не установлена.

<a id="sym-426070"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 41 · function

```
AJAVariant::AJAVariant(const bool value)
```

AST · строки 41–41

```
41 Записывает в mType значение AJA_VARIANT_BOOL
41 Записывает в mUnion.mBooleanValue значение value
```

<a id="sym-426071"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 42 · function

```
AJAVariant::AJAVariant(const float value)
```

AST · строки 42–42

```
42 Записывает в mType значение AJA_VARIANT_FLOAT
42 Записывает в mUnion.mFloatValue значение value
```

<a id="sym-426072"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 43 · function

```
AJAVariant::AJAVariant(const double value)
```

AST · строки 43–43

```
43 Записывает в mType значение AJA_VARIANT_DOUBLE
43 Записывает в mUnion.mDoubleValue значение value
```

<a id="sym-426073"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 44 · function

```
AJAVariant::AJAVariant(const int8_t value)
```

AST · строки 44–44

```
44 Записывает в mType значение AJA_VARIANT_INT8
44 Записывает в mUnion.mInt8Value значение value
```

<a id="sym-426074"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 45 · function

```
AJAVariant::AJAVariant(const uint8_t value)
```

AST · строки 45–45

```
45 Записывает в mType значение AJA_VARIANT_UINT8
45 Записывает в mUnion.mUInt8Value значение value
```

<a id="sym-426075"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 46 · function

```
AJAVariant::AJAVariant(const int16_t value)
```

AST · строки 46–46

```
46 Записывает в mType значение AJA_VARIANT_INT16
46 Записывает в mUnion.mInt16Value значение value
```

<a id="sym-426076"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 47 · function

```
AJAVariant::AJAVariant(const uint16_t value)
```

AST · строки 47–47

```
47 Записывает в mType значение AJA_VARIANT_UINT16
47 Записывает в mUnion.mUInt16Value значение value
```

<a id="sym-426077"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 48 · function

```
AJAVariant::AJAVariant(const int32_t value)
```

AST · строки 48–48

```
48 Записывает в mType значение AJA_VARIANT_INT32
48 Записывает в mUnion.mInt32Value значение value
```

<a id="sym-426078"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 49 · function

```
AJAVariant::AJAVariant(const uint32_t value)
```

AST · строки 49–49

```
49 Записывает в mType значение AJA_VARIANT_UINT32
49 Записывает в mUnion.mUInt32Value значение value
```

<a id="sym-426079"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 50 · function

```
AJAVariant::AJAVariant(const int64_t value)
```

AST · строки 50–50

```
50 Записывает в mType значение AJA_VARIANT_INT64
50 Записывает в mUnion.mInt64Value значение value
```

<a id="sym-426080"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 51 · function

```
AJAVariant::AJAVariant(const uint64_t value)
```

AST · строки 51–51

```
51 Записывает в mType значение AJA_VARIANT_UINT64
51 Записывает в mUnion.mUInt64Value значение value
```

<a id="sym-426081"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 52 · function

```
AJAVariant::AJAVariant(const char * pStr)
```

AST · строки 52–52

```
52 Записывает в mType значение AJA_VARIANT_STRING
52 Записывает в mStringValue значение pStr
```

<a id="sym-426082"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 53 · function

```
AJAVariant::AJAVariant(const char * pStr,size_t len)
```

AST · строки 53–53

```
53 Инициализирует — : mType(AJA_VARIANT_STRING), mStringValue(pStr, len)
53 Пустое тело функции.
```

<a id="sym-426083"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 54 · function

```
AJAVariant::AJAVariant(const std::string & value)
```

AST · строки 54–54

```
54 Инициализирует — : mType(AJA_VARIANT_STRING), mStringValue(value)
54 Пустое тело функции.
```

<a id="sym-426084"></a>

## AJAVariant::AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 56 · function

```
AJAVariant::AJAVariant(const AJAVariant & other)
```

AST с фрагментами · строки 56–56

```
56 Фрагмент с неоднозначным синтаксисом — operator=(other)
56 Операция — ;
```

<a id="sym-426085"></a>

## AJAVariant::~AJAVariant

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 58 · function

```
AJAVariant::~AJAVariant()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-426086"></a>

## AJAVariant::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 65 · prototype

```
AJAVariant & AJAVariant::operator =(const AJAVariant & other)
```

Комментарий исходника

```
Assigns the value and type of another AJAVariant to me.
@param[in]	other	The AJAVariant to assign to me.
@return	A non-const reference to me.
```

<a id="sym-426087"></a>

## AJAVariant::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 72 · function

```
AJAVariant & AJAVariant::operator =(const T inRHS)
```

Границы Ctags · строки 72–79

```
74 Объявляет — const AJAVariant v(inRHS);
75 Записывает в mType значение v.mType
76 Записывает в mUnion значение v.mUnion
77 Записывает в mStringValue значение v.mStringValue
78 Возвращает *this
```

<a id="sym-426088"></a>

## AJAVariant::operator bool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 82 · function

```
AJAVariant::operator bool() const
```

Возвращает результат AsBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает AsBool()
```

<a id="sym-426089"></a>

## AJAVariant::operator float

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 83 · function

```
AJAVariant::operator float() const
```

Возвращает результат AsFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–83

```
83 Возвращает AsFloat()
```

<a id="sym-426090"></a>

## AJAVariant::operator double

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 84 · function

```
AJAVariant::operator double() const
```

Возвращает результат AsDouble без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84–84

```
84 Возвращает AsDouble()
```

<a id="sym-426091"></a>

## AJAVariant::operator int8_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 85 · function

```
AJAVariant::operator int8_t() const
```

Возвращает результат AsInt8 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает AsInt8()
```

<a id="sym-426092"></a>

## AJAVariant::operator uint8_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 86 · function

```
AJAVariant::operator uint8_t() const
```

Возвращает результат AsUInt8 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–86

```
86 Возвращает AsUInt8()
```

<a id="sym-426093"></a>

## AJAVariant::operator int16_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 87 · function

```
AJAVariant::operator int16_t() const
```

Возвращает результат AsInt16 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–87

```
87 Возвращает AsInt16()
```

<a id="sym-426094"></a>

## AJAVariant::operator uint16_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 88 · function

```
AJAVariant::operator uint16_t() const
```

Возвращает результат AsUInt16 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88–88

```
88 Возвращает AsUInt16()
```

<a id="sym-426095"></a>

## AJAVariant::operator int32_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 89 · function

```
AJAVariant::operator int32_t() const
```

Возвращает результат AsInt32 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89–89

```
89 Возвращает AsInt32()
```

<a id="sym-426096"></a>

## AJAVariant::operator uint32_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 90 · function

```
AJAVariant::operator uint32_t() const
```

Возвращает результат AsUInt32 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–90

```
90 Возвращает AsUInt32()
```

<a id="sym-426097"></a>

## AJAVariant::operator int64_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 91 · function

```
AJAVariant::operator int64_t() const
```

Возвращает результат AsInt64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–91

```
91 Возвращает AsInt64()
```

<a id="sym-426098"></a>

## AJAVariant::operator uint64_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 92 · function

```
AJAVariant::operator uint64_t() const
```

Возвращает результат AsUInt64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–92

```
92 Возвращает AsUInt64()
```

<a id="sym-426099"></a>

## AJAVariant::operator std::string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 93 · function

```
AJAVariant::operator std::string() const
```

Возвращает результат AsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–93

```
93 Возвращает AsString()
```

<a id="sym-426100"></a>

## AJAVariant::GetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 95 · function

```
AJAVariantType AJAVariant::GetType() const
```

AST · строки 95–95

```
95 Возвращает mType
```

<a id="sym-426101"></a>

## AJAVariant::IsNumeric

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 97 · prototype

```
bool AJAVariant::IsNumeric() const
```

Реализация для этой записи пока не установлена.

<a id="sym-426102"></a>

## AJAVariant::IsUnsigned

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 98 · prototype

```
bool AJAVariant::IsUnsigned() const
```

Реализация для этой записи пока не установлена.

<a id="sym-426103"></a>

## AJAVariant::IsSigned

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 99 · prototype

```
bool AJAVariant::IsSigned() const
```

Реализация для этой записи пока не установлена.

<a id="sym-426104"></a>

## AJAVariant::GetBool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 105 · function

```
bool AJAVariant::GetBool() const
```

AST · строки 105–105

```
105 Возвращает mUnion.mBooleanValue
```

<a id="sym-426105"></a>

## AJAVariant::GetFloat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 111 · function

```
float AJAVariant::GetFloat() const
```

AST · строки 111–111

```
111 Возвращает mUnion.mFloatValue
```

<a id="sym-426106"></a>

## AJAVariant::GetDouble

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 117 · function

```
double AJAVariant::GetDouble() const
```

AST · строки 117–117

```
117 Возвращает mUnion.mDoubleValue
```

<a id="sym-426107"></a>

## AJAVariant::GetInt8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 123 · function

```
int8_t AJAVariant::GetInt8() const
```

AST · строки 123–123

```
123 Возвращает mUnion.mInt8Value
```

<a id="sym-426108"></a>

## AJAVariant::GetUInt8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 129 · function

```
uint8_t AJAVariant::GetUInt8() const
```

AST · строки 129–129

```
129 Возвращает mUnion.mUInt8Value
```

<a id="sym-426109"></a>

## AJAVariant::GetInt16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 135 · function

```
int16_t AJAVariant::GetInt16() const
```

AST · строки 135–135

```
135 Возвращает mUnion.mInt16Value
```

<a id="sym-426110"></a>

## AJAVariant::GetUInt16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 141 · function

```
uint16_t AJAVariant::GetUInt16() const
```

AST · строки 141–141

```
141 Возвращает mUnion.mUInt16Value
```

<a id="sym-426111"></a>

## AJAVariant::GetInt32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 147 · function

```
int32_t AJAVariant::GetInt32() const
```

AST · строки 147–147

```
147 Возвращает mUnion.mInt32Value
```

<a id="sym-426112"></a>

## AJAVariant::GetUInt32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 153 · function

```
uint32_t AJAVariant::GetUInt32() const
```

AST · строки 153–153

```
153 Возвращает mUnion.mUInt32Value
```

<a id="sym-426113"></a>

## AJAVariant::GetInt64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 159 · function

```
int64_t AJAVariant::GetInt64() const
```

AST · строки 159–159

```
159 Возвращает mUnion.mInt64Value
```

<a id="sym-426114"></a>

## AJAVariant::GetUInt64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 165 · function

```
uint64_t AJAVariant::GetUInt64() const
```

AST · строки 165–165

```
165 Возвращает mUnion.mUInt64Value
```

<a id="sym-426115"></a>

## AJAVariant::GetString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 171 · function

```
const std::string & AJAVariant::GetString() const
```

Границы Ctags · строки 171–171

```
171 Возвращает mStringValue
```

<a id="sym-426116"></a>

## AJAVariant::SetBool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 177 · function

```
void AJAVariant::SetBool(bool value)
```

AST · строки 177–177

```
177 Записывает в mUnion.mBooleanValue значение value
177 Записывает в mType значение AJA_VARIANT_BOOL
```

<a id="sym-426117"></a>

## AJAVariant::SetFloat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 182 · function

```
void AJAVariant::SetFloat(float value)
```

AST · строки 182–182

```
182 Записывает в mUnion.mFloatValue значение value
182 Записывает в mType значение AJA_VARIANT_FLOAT
```

<a id="sym-426118"></a>

## AJAVariant::SetDouble

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 187 · function

```
void AJAVariant::SetDouble(double value)
```

AST · строки 187–187

```
187 Записывает в mUnion.mDoubleValue значение value
187 Записывает в mType значение AJA_VARIANT_DOUBLE
```

<a id="sym-426119"></a>

## AJAVariant::SetInt8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 192 · function

```
void AJAVariant::SetInt8(int8_t value)
```

AST · строки 192–192

```
192 Записывает в mUnion.mInt8Value значение value
192 Записывает в mType значение AJA_VARIANT_INT8
```

<a id="sym-426120"></a>

## AJAVariant::SetUInt8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 197 · function

```
void AJAVariant::SetUInt8(uint8_t value)
```

AST · строки 197–197

```
197 Записывает в mUnion.mUInt8Value значение value
197 Записывает в mType значение AJA_VARIANT_UINT8
```

<a id="sym-426121"></a>

## AJAVariant::SetInt16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 202 · function

```
void AJAVariant::SetInt16(int16_t value)
```

AST · строки 202–202

```
202 Записывает в mUnion.mInt16Value значение value
202 Записывает в mType значение AJA_VARIANT_INT16
```

<a id="sym-426122"></a>

## AJAVariant::SetUInt16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 207 · function

```
void AJAVariant::SetUInt16(uint16_t value)
```

AST · строки 207–207

```
207 Записывает в mUnion.mUInt16Value значение value
207 Записывает в mType значение AJA_VARIANT_UINT16
```

<a id="sym-426123"></a>

## AJAVariant::SetInt32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 212 · function

```
void AJAVariant::SetInt32(int32_t value)
```

AST · строки 212–212

```
212 Записывает в mUnion.mInt32Value значение value
212 Записывает в mType значение AJA_VARIANT_INT32
```

<a id="sym-426124"></a>

## AJAVariant::SetUInt32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 217 · function

```
void AJAVariant::SetUInt32(uint32_t value)
```

AST · строки 217–217

```
217 Записывает в mUnion.mUInt32Value значение value
217 Записывает в mType значение AJA_VARIANT_UINT32
```

<a id="sym-426125"></a>

## AJAVariant::SetInt64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 222 · function

```
void AJAVariant::SetInt64(int64_t value)
```

AST · строки 222–222

```
222 Записывает в mUnion.mInt64Value значение value
222 Записывает в mType значение AJA_VARIANT_INT64
```

<a id="sym-426126"></a>

## AJAVariant::SetUInt64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 227 · function

```
void AJAVariant::SetUInt64(uint64_t value)
```

AST · строки 227–227

```
227 Записывает в mUnion.mUInt64Value значение value
227 Записывает в mType значение AJA_VARIANT_UINT64
```

<a id="sym-426127"></a>

## AJAVariant::SetString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 232 · function

```
void AJAVariant::SetString(const char * value)
```

AST · строки 232–232

```
232 Записывает в mStringValue значение std::string(value)
232 Записывает в mType значение AJA_VARIANT_STRING
```

<a id="sym-426128"></a>

## AJAVariant::SetString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 238 · function

```
void AJAVariant::SetString(const char * pStr,const size_t len)
```

AST · строки 238–238

```
238 Записывает в mStringValue значение std::string(pStr, len)
238 Записывает в mType значение AJA_VARIANT_STRING
```

<a id="sym-426129"></a>

## AJAVariant::SetString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 243 · function

```
void AJAVariant::SetString(const std::string & value)
```

AST · строки 243–243

```
243 Записывает в mStringValue значение value
243 Записывает в mType значение AJA_VARIANT_STRING
```

<a id="sym-426130"></a>

## AJAVariant::AsBool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 250 · prototype

```
bool AJAVariant::AsBool() const
```

Комментарий исходника

```
Get the value of this variant as bool.
@return	The bool value of this variant, if the type is AJA_VARIANT_BOOL, otherwise type-convert and return the current type as bool.
```

<a id="sym-426131"></a>

## AJAVariant::AsFloat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 255 · prototype

```
float AJAVariant::AsFloat() const
```

Комментарий исходника

```
Get the value of this variant as float.
@return	The float value of this variant, if the type is AJA_VARIANT_FLOAT, otherwise type-convert and return the current type as float.
```

<a id="sym-426132"></a>

## AJAVariant::AsDouble

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 260 · prototype

```
double AJAVariant::AsDouble() const
```

Комментарий исходника

```
Get the value of this variant as double.
@return	The double value of this variant, if the type is AJA_VARIANT_DOUBLE, otherwise type-convert and return the current type as double.
```

<a id="sym-426133"></a>

## AJAVariant::AsInt8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 265 · prototype

```
int8_t AJAVariant::AsInt8() const
```

Комментарий исходника

```
Get the value of this variant as int8_t.
@return	The int8_t value of this variant, if the type is AJA_VARIANT_INT8, otherwise type-convert and return the current type as int8_t.
```

<a id="sym-426134"></a>

## AJAVariant::AsUInt8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 270 · prototype

```
uint8_t AJAVariant::AsUInt8() const
```

Комментарий исходника

```
Get the value of this variant as uint8_t.
@return	The uint8_t value of this variant, if the type is AJA_VARIANT_UINT8, otherwise type-convert and return the current type as uint8_t.
```

<a id="sym-426135"></a>

## AJAVariant::AsInt16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 275 · prototype

```
int16_t AJAVariant::AsInt16() const
```

Комментарий исходника

```
Get the value of this variant as int16_t.
@return	The int16_t value of this variant, if the type is AJA_VARIANT_INT16, otherwise type-convert and return the current type as int16_t.
```

<a id="sym-426136"></a>

## AJAVariant::AsUInt16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 280 · prototype

```
uint16_t AJAVariant::AsUInt16() const
```

Комментарий исходника

```
Get the value of this variant as uint16_t.
@return	The uint16_t value of this variant, if the type is AJA_VARIANT_UINT16, otherwise type-convert and return the current type as uint16_t.
```

<a id="sym-426137"></a>

## AJAVariant::AsInt32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 285 · prototype

```
int32_t AJAVariant::AsInt32() const
```

Комментарий исходника

```
Get the value of this variant as int32_t.
@return	The int32_t value of this variant, if the type is AJA_VARIANT_INT32, otherwise type-convert and return the current type as int32_t.
```

<a id="sym-426138"></a>

## AJAVariant::AsUInt32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 290 · prototype

```
uint32_t AJAVariant::AsUInt32() const
```

Комментарий исходника

```
Get the value of this variant as uint32_t.
@return	The uint32_t value of this variant, if the type is AJA_VARIANT_UINT32, otherwise type-convert and return the current type as uint32_t.
```

<a id="sym-426139"></a>

## AJAVariant::AsInt64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 295 · prototype

```
int64_t AJAVariant::AsInt64() const
```

Комментарий исходника

```
Get the value of this variant as int64_t.
@return	The int64_t value of this variant, if the type is AJA_VARIANT_INT64, otherwise type-convert and return the current type as int64_t.
```

<a id="sym-426140"></a>

## AJAVariant::AsUInt64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 300 · prototype

```
uint64_t AJAVariant::AsUInt64() const
```

Комментарий исходника

```
Get the value of this variant as uint64_t.
@return	The uint64_t value of this variant, if the type is AJA_VARIANT_UINT64, otherwise type-convert and return the current type as uint64_t.
```

<a id="sym-426141"></a>

## AJAVariant::AsString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 305 · prototype

```
std::string AJAVariant::AsString() const
```

Комментарий исходника

```
Get the value of this variant as std::string.
@return	The std::string value of this variant, if the type is AJA_VARIANT_STRING, otherwise type-convert and return the current type as std::string.
```

<a id="sym-426142"></a>

## AJAVariant::initialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/variant.h, строка 308 · prototype

```
void AJAVariant::initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-426143"></a>

## createVideoFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 111 · prototype

```
void AJA_EXPORT createVideoFrame(uint32_t * buffer,uint64_t frameNumber,AJA_PixelFormat pixFmt,uint32_t lines,uint32_t pixels,uint32_t linepitch,uint16_t y,uint16_t cb,uint16_t cr)
```

Реализация для этой записи пока не установлена.

<a id="sym-426144"></a>

## AJA_CalcRowBytesForFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 112 · prototype

```
uint32_t AJA_EXPORT AJA_CalcRowBytesForFormat(AJA_PixelFormat format,uint32_t width)
```

Реализация для этой записи пока не установлена.

<a id="sym-426145"></a>

## AJA_UnPack10BitYCbCrBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 113 · prototype

```
void AJA_EXPORT AJA_UnPack10BitYCbCrBuffer(uint32_t * packedBuffer,uint16_t * ycbcrBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426146"></a>

## AJA_PackTo10BitYCbCrBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 114 · prototype

```
void AJA_EXPORT AJA_PackTo10BitYCbCrBuffer(uint16_t * ycbcrBuffer,uint32_t * packedBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426147"></a>

## AJA_PackTo10BitYCbCrDPXBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 115 · prototype

```
void AJA_EXPORT AJA_PackTo10BitYCbCrDPXBuffer(uint16_t * ycbcrBuffer,uint32_t * packedBuffer,uint32_t numPixels,bool bigEndian=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426148"></a>

## AJA_PackRGB10BitFor10BitRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 116 · prototype

```
void AJA_EXPORT AJA_PackRGB10BitFor10BitRGB(AJA_RGBAlpha10BitPixel * rgba10BitBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426149"></a>

## AJA_PackRGB10BitFor10BitRGBPacked

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 117 · prototype

```
void AJA_EXPORT AJA_PackRGB10BitFor10BitRGBPacked(AJA_RGBAlpha10BitPixel * rgba10BitBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426150"></a>

## AJA_PackRGB10BitFor10BitDPX

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 118 · prototype

```
void AJA_EXPORT AJA_PackRGB10BitFor10BitDPX(AJA_RGBAlpha10BitPixel * rgba10BitBuffer,uint32_t numPixels,bool bigEndian=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426151"></a>

## AJA_UnPack10BitDPXtoRGBAlpha10BitPixel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 119 · prototype

```
void AJA_EXPORT AJA_UnPack10BitDPXtoRGBAlpha10BitPixel(AJA_RGBAlpha10BitPixel * rgba10BitBuffer,uint32_t * DPXLinebuffer,uint32_t numPixels,bool bigEndian=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426152"></a>

## AJA_UnPack10BitDPXtoRGBAlphaBitPixel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 120 · prototype

```
void AJA_EXPORT AJA_UnPack10BitDPXtoRGBAlphaBitPixel(uint8_t * rgbaBuffer,uint32_t * DPXLinebuffer,uint32_t numPixels,bool bigEndian=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426153"></a>

## AJA_RePackLineDataForYCbCrDPX

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 121 · prototype

```
void AJA_EXPORT AJA_RePackLineDataForYCbCrDPX(uint32_t * packedycbcrLine,uint32_t numULWords)
```

Реализация для этой записи пока не установлена.

<a id="sym-426154"></a>

## AJA_MakeUnPacked8BitYCbCrBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 122 · prototype

```
void AJA_EXPORT AJA_MakeUnPacked8BitYCbCrBuffer(uint8_t * buffer,uint8_t Y,uint8_t Cb,uint8_t Cr,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426155"></a>

## AJA_MakeUnPacked10BitYCbCrBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 123 · prototype

```
void AJA_EXPORT AJA_MakeUnPacked10BitYCbCrBuffer(uint16_t * buffer,uint16_t Y,uint16_t Cb,uint16_t Cr,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426156"></a>

## AJA_ConvertLineto8BitYCbCr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 124 · prototype

```
void AJA_EXPORT AJA_ConvertLineto8BitYCbCr(uint16_t * ycbcr10BitBuffer,uint8_t * ycbcr8BitBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426157"></a>

## AJA_ConvertLineToYCbCr422

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 125 · prototype

```
void AJA_EXPORT AJA_ConvertLineToYCbCr422(AJA_RGBAlphaPixel * RGBLine,uint16_t * YCbCrLine,int32_t numPixels,int32_t startPixel,bool fUseSDMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-426158"></a>

## AJA_ConvertLineto10BitRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 126 · prototype

```
void AJA_EXPORT AJA_ConvertLineto10BitRGB(uint16_t * ycbcrBuffer,AJA_RGBAlpha10BitPixel * rgbaBuffer,uint32_t numPixels,bool fUseSDMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-426159"></a>

## AJA_ConvertLinetoRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 127 · prototype

```
void AJA_EXPORT AJA_ConvertLinetoRGB(uint8_t * ycbcrBuffer,AJA_RGBAlphaPixel * rgbaBuffer,uint32_t numPixels,bool fUseSDMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-426160"></a>

## AJA_ConvertLinetoRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 128 · prototype

```
void AJA_EXPORT AJA_ConvertLinetoRGB(uint16_t * ycbcrBuffer,AJA_RGBAlphaPixel * rgbaBuffer,uint32_t numPixels,bool fUseSDMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-426161"></a>

## AJA_ConvertLineto16BitRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 129 · prototype

```
void AJA_EXPORT AJA_ConvertLineto16BitRGB(uint16_t * ycbcrBuffer,AJA_RGBAlpha16BitPixel * rgbaBuffer,uint32_t numPixels,bool fUseSDMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-426162"></a>

## AJA_Convert16BitRGBtoBayer10BitDPXLJ

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 130 · prototype

```
void AJA_EXPORT AJA_Convert16BitRGBtoBayer10BitDPXLJ(AJA_RGBAlpha16BitPixel * rgbaBuffer,uint32_t * bayerBuffer,uint32_t numPixels,uint32_t line,AJA_BayerColorPhase phase=AJA_BayerColorPhase_RedGreen)
```

Реализация для этой записи пока не установлена.

<a id="sym-426163"></a>

## AJA_Convert16BitRGBtoBayer12BitDPXLJ

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 132 · prototype

```
void AJA_EXPORT AJA_Convert16BitRGBtoBayer12BitDPXLJ(AJA_RGBAlpha16BitPixel * rgbaBuffer,uint32_t * bayerBuffer,uint32_t numPixels,uint32_t line,AJA_BayerColorPhase phase=AJA_BayerColorPhase_RedGreen)
```

Реализация для этой записи пока не установлена.

<a id="sym-426164"></a>

## AJA_Convert16BitRGBtoBayer10BitDPXPacked

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 134 · prototype

```
void AJA_EXPORT AJA_Convert16BitRGBtoBayer10BitDPXPacked(AJA_RGBAlpha16BitPixel * rgbaBuffer,uint8_t * bayerBuffer,uint32_t numPixels,uint32_t line,AJA_BayerColorPhase phase=AJA_BayerColorPhase_RedGreen)
```

Реализация для этой записи пока не установлена.

<a id="sym-426165"></a>

## AJA_Convert16BitRGBtoBayer12BitDPXPacked

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 136 · prototype

```
void AJA_EXPORT AJA_Convert16BitRGBtoBayer12BitDPXPacked(AJA_RGBAlpha16BitPixel * rgbaBuffer,uint8_t * bayerBuffer,uint32_t numPixels,uint32_t line,AJA_BayerColorPhase phase=AJA_BayerColorPhase_RedGreen)
```

Реализация для этой записи пока не установлена.

<a id="sym-426166"></a>

## AJA_ConvertARGBToRGBA

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 138 · prototype

```
void AJA_EXPORT AJA_ConvertARGBToRGBA(uint8_t * rgbaBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426167"></a>

## AJA_ConvertARGBToABGR

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 139 · prototype

```
void AJA_EXPORT AJA_ConvertARGBToABGR(uint8_t * rgbaBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426168"></a>

## AJA_ConvertARGBToRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 140 · prototype

```
void AJA_EXPORT AJA_ConvertARGBToRGB(uint8_t * rgbaBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426169"></a>

## AJA_ConvertARGBToBGR

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 141 · prototype

```
void AJA_EXPORT AJA_ConvertARGBToBGR(uint8_t * rgbaBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426170"></a>

## AJA_Convert16BitARGBTo16BitRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 142 · prototype

```
void AJA_EXPORT AJA_Convert16BitARGBTo16BitRGB(AJA_RGBAlpha16BitPixel * rgbaLineBuffer,uint16_t * rgbLineBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426171"></a>

## AJA_Convert16BitARGBTo12BitRGBPacked

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 143 · prototype

```
void AJA_EXPORT AJA_Convert16BitARGBTo12BitRGBPacked(AJA_RGBAlpha16BitPixel * rgbaLineBuffer,uint8_t * rgbLineBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426172"></a>

## AJA_Convert8BitYCbCrToYUY2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 144 · prototype

```
void AJA_EXPORT AJA_Convert8BitYCbCrToYUY2(uint8_t * ycbcrBuffer,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426173"></a>

## AJA_ConvertUnpacked10BitYCbCrToPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 145 · prototype

```
void AJA_EXPORT AJA_ConvertUnpacked10BitYCbCrToPixelFormat(uint16_t * unPackedBuffer,uint32_t * packedBuffer,uint32_t numPixels,AJA_PixelFormat pixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-426174"></a>

## AJA_ConvertPixelFormatToRGBA

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 146 · prototype

```
void AJA_EXPORT AJA_ConvertPixelFormatToRGBA(uint32_t * buffer,AJA_RGBAlphaPixel * rgbBuffer,uint32_t numPixels,AJA_PixelFormat pixelFormat,bool bIsSD=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-426175"></a>

## AJA_MaskUnPacked10BitYCbCrBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 147 · prototype

```
void AJA_EXPORT AJA_MaskUnPacked10BitYCbCrBuffer(uint16_t * ycbcrUnPackedBuffer,uint16_t signalMask,uint32_t numPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426176"></a>

## AJA_ReSampleLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 149 · prototype

```
void AJA_EXPORT AJA_ReSampleLine(AJA_RGBAlphaPixel * Input,AJA_RGBAlphaPixel * Output,uint16_t startPixel,uint16_t endPixel,int32_t numInputPixels,int32_t numOutputPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426177"></a>

## AJA_ReSampleLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 150 · prototype

```
void AJA_EXPORT AJA_ReSampleLine(int16_t * Input,int16_t * Output,uint16_t startPixel,uint16_t endPixel,int32_t numInputPixels,int32_t numOutputPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426178"></a>

## AJA_ReSampleYCbCrSampleLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 151 · prototype

```
void AJA_EXPORT AJA_ReSampleYCbCrSampleLine(int16_t * Input,int16_t * Output,int32_t numInputPixels,int32_t numOutputPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-426179"></a>

## AJA_ReSampleAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 152 · prototype

```
void AJA_EXPORT AJA_ReSampleAudio(int16_t * Input,int16_t * Output,uint16_t startPixel,uint16_t endPixel,int32_t numInputPixels,int32_t numOutputPixels,int16_t channelInterleaveMulitplier=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-426180"></a>

## WriteLineToBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 154 · prototype

```
void AJA_EXPORT WriteLineToBuffer(AJA_PixelFormat pixelFormat,uint32_t currentLine,uint32_t numPixels,uint32_t linePitch,uint8_t * pOutputBuffer,uint32_t * pPackedLineBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-426181"></a>

## WriteLineToBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 156 · prototype

```
void AJA_EXPORT WriteLineToBuffer(AJA_PixelFormat pixelFormat,AJA_BayerColorPhase bayerPhase,uint32_t currentLine,uint32_t numPixels,uint32_t linePitch,uint8_t * pOutputBuffer,uint32_t * pPackedLineBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-426182"></a>

## AJA_ConvertRGBAlpha10LineToYCbCr422

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 159 · prototype

```
void AJA_EXPORT AJA_ConvertRGBAlpha10LineToYCbCr422(AJA_RGBAlpha10BitPixel * RGBLine,uint16_t * YCbCrLine,int32_t numPixels,int32_t startPixel,bool fUseRGBFullRange=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-426183"></a>

## AJA_FixedRound

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 165 · function

```
int16_t AJA_FixedRound(int32_t inFix)
```

AST · строки 165–178

```
167 Объявляет — int16_t retValue;
169 Если ( inFix < 0 )
171   Записывает в retValue значение (int16_t)(-((-inFix+0x8000)>>16))
173 Иначе
175   Записывает в retValue значение (int16_t)((inFix + 0x8000)>>16)
177 Возвращает retValue
```

<a id="sym-426184"></a>

## AJA_SDConvert10BitYCbCrto10BitRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 180 · function

```
void AJA_SDConvert10BitYCbCrto10BitRGB(AJA_YCbCr10BitAlphaPixel * pSource,AJA_RGBAlpha10BitPixel * pTarget)
```

AST · строки 180–205

```
183 Объявляет — int32_t Red,Green,Blue;
184 Объявляет — int32_t ConvertedY;
186 Записывает в ConvertedY значение 0x12A15*((int32_t)pSource->y - CCIR601_10BIT_BLACK)
188 Записывает в Red значение AJA_FixedRound(ConvertedY + 0x19895*((int32_t)(pSource->cr-CCIR601_10BIT_CHROMAOFFSET)))
191 Записывает в pTarget->Red значение (uint16_t)ClipRGB_10BIT(Red)
193 Записывает в Blue значение AJA_FixedRound(ConvertedY + 0x20469*((int32_t)(pSource->cb-CCIR601_10BIT_CHROMAOFFSET) ))
196 Записывает в pTarget->Blue значение (uint16_t)ClipRGB_10BIT(Blue)
198 Записывает в Green значение AJA_FixedRound(ConvertedY - 0x644A*((int32_t)(pSource->cb-CCIR601_10BIT_CHROMAOFFSET) ) - 0xD01F*((int32_t)(pSource->cr-CCIR601_10BIT_CHROMAOFFSET) ))
202 Записывает в pTarget->Green значение (uint16_t)ClipRGB_10BIT(Green)
204 Записывает в pTarget->Alpha значение pSource->Alpha
```

<a id="sym-426185"></a>

## AJA_HDConvert10BitYCbCrto10BitRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 207 · function

```
void AJA_HDConvert10BitYCbCrto10BitRGB(AJA_YCbCr10BitAlphaPixel * pSource,AJA_RGBAlpha10BitPixel * pTarget)
```

AST · строки 207–232

```
210 Объявляет — int32_t Red,Green,Blue;
211 Объявляет — int32_t ConvertedY;
213 Записывает в ConvertedY значение 0x12ACF*((int32_t)pSource->y - CCIR601_10BIT_BLACK)
215 Записывает в Red значение AJA_FixedRound(ConvertedY + 0x1DF71*((int32_t)(pSource->cr-CCIR601_10BIT_CHROMAOFFSET)))
218 Записывает в pTarget->Red значение (uint16_t)ClipRGB_10BIT(Red)
220 Записывает в Blue значение AJA_FixedRound(ConvertedY + 0x22A86*((int32_t)(pSource->cb-CCIR601_10BIT_CHROMAOFFSET) ))
223 Записывает в pTarget->Blue значение (uint16_t)ClipRGB_10BIT(Blue)
225 Записывает в Green значение AJA_FixedRound(ConvertedY - 0x3806*((int32_t)(pSource->cb-CCIR601_10BIT_CHROMAOFFSET) ) - 0x8C32*((int32_t)(pSource->cr-CCIR601_10BIT_CHROMAOFFSET) ))
229 Записывает в pTarget->Green значение (uint16_t)ClipRGB_10BIT(Green)
231 Записывает в pTarget->Alpha значение pSource->Alpha
```

<a id="sym-426186"></a>

## AJA_SDConvert10BitYCbCrtoRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 234 · function

```
void AJA_SDConvert10BitYCbCrtoRGB(AJA_YCbCr10BitAlphaPixel * pSource,AJA_RGBAlphaPixel * pTarget)
```

AST · строки 234–259

```
237 Объявляет — int32_t Red,Green,Blue;
238 Объявляет — int32_t ConvertedY;
240 Записывает в ConvertedY значение 0x4A86*((int32_t)pSource->y - CCIR601_10BIT_BLACK)
242 Записывает в Red значение AJA_FixedRound(ConvertedY + 0x6626*((int32_t)(pSource->cr-CCIR601_10BIT_CHROMAOFFSET)))
245 Записывает в pTarget->Red значение (uint8_t)ClipRGB_8BIT(Red)
247 Записывает в Blue значение AJA_FixedRound(ConvertedY + 0x811B*((int32_t)(pSource->cb-CCIR601_10BIT_CHROMAOFFSET) ))
250 Записывает в pTarget->Blue значение (uint8_t)ClipRGB_8BIT(Blue)
252 Записывает в Green значение AJA_FixedRound(ConvertedY - 0x1913*((int32_t)(pSource->cb-CCIR601_10BIT_CHROMAOFFSET) ) - 0x3408*((int32_t)(pSource->cr-CCIR601_10BIT_CHROMAOFFSET) ))
256 Записывает в pTarget->Green значение (uint8_t)ClipRGB_8BIT(Green)
258 Записывает в pTarget->Alpha значение (uint8_t)pSource->Alpha
```

<a id="sym-426187"></a>

## AJA_HDConvert10BitYCbCrtoRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 261 · function

```
void AJA_HDConvert10BitYCbCrtoRGB(AJA_YCbCr10BitAlphaPixel * pSource,AJA_RGBAlphaPixel * pTarget)
```

AST · строки 261–286

```
264 Объявляет — int32_t Red,Green,Blue;
265 Объявляет — int32_t ConvertedY;
267 Записывает в ConvertedY значение (0x12ACF>>2)*((int32_t)pSource->y - CCIR601_10BIT_BLACK)
269 Записывает в Red значение AJA_FixedRound(ConvertedY + (0x1DF71>>2)*((int32_t)(pSource->cr-CCIR601_10BIT_CHROMAOFFSET)))
272 Записывает в pTarget->Red значение (uint8_t)ClipRGB_8BIT(Red)
274 Записывает в Blue значение AJA_FixedRound(ConvertedY + (0x22A86>>2)*((int32_t)(pSource->cb-CCIR601_10BIT_CHROMAOFFSET) ))
277 Записывает в pTarget->Blue значение (uint8_t)ClipRGB_8BIT(Blue)
279 Записывает в Green значение AJA_FixedRound(ConvertedY - (0x3806>>2)*((int32_t)(pSource->cb-CCIR601_10BIT_CHROMAOFFSET) ) - (0x8C32>>2)*((int32_t)(pSource->cr-CCIR601_10BIT_CHROMAOFFSET) ))
283 Записывает в pTarget->Green значение (uint8_t)ClipRGB_8BIT(Green)
285 Записывает в pTarget->Alpha значение (uint8_t)pSource->Alpha
```

<a id="sym-426188"></a>

## AJA_SDConvertRGBAlphatoYCbCr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 290 · function

```
void AJA_SDConvertRGBAlphatoYCbCr(AJA_RGBAlphaPixel * pSource,AJA_YCbCr10BitPixel * pTarget)
```

AST · строки 290–310

```
292 Объявляет — int32_t Y,Cb,Cr;
294 Записывает в Y значение CCIR601_10BIT_BLACK + (((int32_t)0x41BC*pSource->Red + (int32_t)0x810F*pSource->Green + (int32_t)0x1910*pSource->Blue )>>14)
297 Записывает в pTarget->y значение (uint16_t)Y
299 Записывает в Cb значение CCIR601_10BIT_CHROMAOFFSET + (((int32_t)-0x25F1*pSource->Red - (int32_t)0x4A7E*pSource->Green + (int32_t)0x7070*pSource->Blue )>>14)
303 Записывает в pTarget->cb значение uint16_t(Cb&0x3FF)
305 Записывает в Cr значение CCIR601_10BIT_CHROMAOFFSET + (((int32_t)0x7070*pSource->Red - (int32_t)0x5E27*pSource->Green - (int32_t)0x1249*pSource->Blue )>>14)
309 Записывает в pTarget->cr значение uint16_t(Cr&0x3FF)
```

<a id="sym-426189"></a>

## AJA_HDConvertRGBAlphatoYCbCr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 312 · function

```
void AJA_HDConvertRGBAlphatoYCbCr(AJA_RGBAlphaPixel * pSource,AJA_YCbCr10BitPixel * pTarget)
```

AST · строки 312–332

```
314 Объявляет — int32_t Y,Cb,Cr;
316 Записывает в Y значение CCIR601_10BIT_BLACK + (((int32_t)0x2E8A*pSource->Red + (int32_t)0x9C9F*pSource->Green + (int32_t)0x0FD2*pSource->Blue )>>14)
319 Записывает в pTarget->y значение (uint16_t)Y
321 Записывает в Cb значение CCIR601_10BIT_CHROMAOFFSET + (((int32_t)-0x18F4*pSource->Red - (int32_t)0x545B*pSource->Green + (int32_t)0x6DA9*pSource->Blue )>>14)
325 Записывает в pTarget->cb значение uint16_t(Cb&0x3FF)
327 Записывает в Cr значение CCIR601_10BIT_CHROMAOFFSET + (((int32_t)0x6D71*pSource->Red - (int32_t)0x6305*pSource->Green - (int32_t)0x0A06*pSource->Blue )>>14)
331 Записывает в pTarget->cr значение uint16_t(Cr&0x3FF)
```

<a id="sym-426190"></a>

## AJA_HDConvertRGBAlpha10toYCbCr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/videoutilities.h, строка 334 · function

```
void AJA_HDConvertRGBAlpha10toYCbCr(AJA_RGBAlpha10BitPixel * pSource,AJA_YCbCr10BitPixel * pTarget,bool rgbFullRange)
```

AST · строки 334–379

```
336 Объявляет — double dY,dCb,dCr;
337 Объявляет — int32_t Y,Cb,Cr;
338 Если ( rgbFullRange)
340   Записывает в dY значение (double(pSource->Red ) * 0.182068) + (double(pSource->Green) * 0.612427) + (double(pSource->Blue ) * 0.061829)
343   Записывает в Y значение CCIR601_10BIT_BLACK + int32_t(dY)
344   Записывает в pTarget->y значение uint16_t(Y&0x3FF)
346   Записывает в dCb значение (double(pSource->Red ) * (-0.100342)) + (double(pSource->Green) * (-0.337585)) + (double(pSource->Blue ) * (0.437927))
349   Записывает в Cb значение CCIR601_10BIT_CHROMAOFFSET + int32_t(dCb)
350   Записывает в pTarget->cb значение uint16_t(Cb&0x3FF)
352   Записывает в dCr значение (double(pSource->Red ) * (0.437927)) + (double(pSource->Green) * (-0.397766)) + (double(pSource->Blue ) * (-0.040161))
355   Записывает в Cr значение CCIR601_10BIT_CHROMAOFFSET + int32_t(dCr)
356   Записывает в pTarget->cr значение uint16_t(Cr&0x3FF)
359 Иначе
361   Записывает в dY значение (double(pSource->Red ) * 0.212585) + (double(pSource->Green) * 0.715210) + (double(pSource->Blue ) * 0.072205)
364   Записывает в Y значение int32_t(dY)
365   Записывает в pTarget->y значение uint16_t(Y&0x3FF)
367   Записывает в dCb значение (double(pSource->Red ) * (-0.117188)) + (double(pSource->Green) * (-0.394226)) + (double(pSource->Blue ) * (0.511414))
370   Записывает в Cb значение CCIR601_10BIT_CHROMAOFFSET + int32_t(dCb)
371   Записывает в pTarget->cb значение uint16_t(Cb&0x3FF)
373   Записывает в dCr значение (double(pSource->Red ) * (0.511414)) + (double(pSource->Green) * (-0.464508)) + (double(pSource->Blue ) * (-0.046906))
376   Записывает в Cr значение CCIR601_10BIT_CHROMAOFFSET + int32_t(dCr)
377   Записывает в pTarget->cr значение uint16_t(Cr&0x3FF)
```

<a id="sym-426191"></a>

## AJAWavWriterAudioFormat::AJAWavWriterAudioFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 18 · function

```
AJAWavWriterAudioFormat::AJAWavWriterAudioFormat(const int inChannelCount=2,const int inSampleRate=48000,const int inSampleSizeBits=16)
```

AST · строки 18–23

```
19 Инициализирует — : channelCount (inChannelCount), sampleRate (inSampleRate), sampleSize (inSampleSizeBits)
22 Пустое тело функции.
```

<a id="sym-426192"></a>

## AJAWavWriterVideoFormat::AJAWavWriterVideoFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 33 · function

```
AJAWavWriterVideoFormat::AJAWavWriterVideoFormat()
```

AST · строки 33–33

```
33 Записывает в rateDuration значение 30000
33 Записывает в rateScale значение 1001
```

<a id="sym-426193"></a>

## AJAWavWriter::AJAWavWriter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 50 · prototype

```
AJAWavWriter::AJAWavWriter(const std::string & name,const AJAWavWriterAudioFormat & audioFormat=AJAWavWriterAudioFormat (),const AJAWavWriterVideoFormat & videoFormat=AJAWavWriterVideoFormat (),const std::string & startTimecode="00:00:00;00",AJAWavWriterChunkFlag flags=AJAWavWriterChunkFlagStandard,bool useFloatNotPCM=false)
```

Вхождение вызова · строки 50–54

```
50 В теле другой функции вызывается AJAWavWriter(const std::string & name, const AJAWavWriterAudioFormat & audioFormat = AJAWavWriterAudioFormat(), const AJAWavWriterVideoFormat & videoFormat = AJAWavWriterVideoFormat(), const std::string & startTimecode = "00:00:00;00", AJAWavWriterChunkFlag flags = AJAWavWriterChunkFlagStandard, bool useFloatNotPCM = false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426194"></a>

## AJAWavWriter::open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 55 · prototype

```
bool AJAWavWriter::open()
```

Реализация для этой записи пока не установлена.

<a id="sym-426195"></a>

## AJAWavWriter::close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 56 · prototype

```
void AJAWavWriter::close()
```

Реализация для этой записи пока не установлена.

<a id="sym-426196"></a>

## AJAWavWriter::write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 58 · prototype

```
uint32_t AJAWavWriter::write(const char * data,uint32_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-426197"></a>

## AJAWavWriter::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 61 · prototype

```
AJAStatus AJAWavWriter::Open(const std::string & fileName,int flags,AJAFileProperties properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-426198"></a>

## AJAWavWriter::Close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 62 · prototype

```
AJAStatus AJAWavWriter::Close(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426199"></a>

## AJAWavWriter::writeRawData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 65 · prototype

```
uint32_t AJAWavWriter::writeRawData(const char * data,uint32_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-426200"></a>

## AJAWavWriter::writeRawData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 66 · prototype

```
uint32_t AJAWavWriter::writeRawData(char * data,uint32_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-426201"></a>

## AJAWavWriter::writeRaw_uint8_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 67 · prototype

```
uint32_t AJAWavWriter::writeRaw_uint8_t(uint8_t value,uint32_t count=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-426202"></a>

## AJAWavWriter::writeRaw_uint16_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 68 · prototype

```
uint32_t AJAWavWriter::writeRaw_uint16_t(uint16_t value,uint32_t count=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-426203"></a>

## AJAWavWriter::writeRaw_uint32_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 69 · prototype

```
uint32_t AJAWavWriter::writeRaw_uint32_t(uint32_t value,uint32_t count=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-426204"></a>

## AJAWavWriter::writeHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/wavewriter.h, строка 71 · prototype

```
void AJAWavWriter::writeHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-426205"></a>

## AJAIPSocket::AJAIPSocket

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 49 · prototype

```
AJAIPSocket::AJAIPSocket(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426206"></a>

## AJAIPSocket::~AJAIPSocket

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 50 · prototype

```
AJAIPSocket::~AJAIPSocket(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426207"></a>

## AJAIPSocket::Initialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 52 · prototype

```
bool AJAIPSocket::Initialize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426208"></a>

## AJAIPSocket::Deinitialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 53 · prototype

```
bool AJAIPSocket::Deinitialize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426209"></a>

## AJAIPSocket::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 55 · prototype

```
AJAStatus AJAIPSocket::Open(const std::string & ipAddress,uint16_t port)
```

Реализация для этой записи пока не установлена.

<a id="sym-426210"></a>

## AJAIPSocket::IsOpen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 56 · prototype

```
bool AJAIPSocket::IsOpen(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426211"></a>

## AJAIPSocket::Shutdown

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 58 · prototype

```
bool AJAIPSocket::Shutdown(int how)
```

Реализация для этой записи пока не установлена.

<a id="sym-426212"></a>

## AJAIPSocket::Close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 59 · prototype

```
bool AJAIPSocket::Close(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426213"></a>

## AJAIPSocket::SetSocketOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 60 · prototype

```
bool AJAIPSocket::SetSocketOption(int option,const void * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-426214"></a>

## AJAIPSocket::GetHostIPAddresses

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 62 · prototype

```
bool AJAIPSocket::GetHostIPAddresses(IPAddressContainerType & ipv4AddressContainer,IPAddressContainerType & ipv6AddressContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-426215"></a>

## AJAIPSocket::Poll

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 66 · prototype

```
uint32_t AJAIPSocket::Poll(uint8_t * pData,uint32_t dataLength,struct sockaddr_in & client,int timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-426216"></a>

## AJAIPSocket::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 71 · prototype

```
uint32_t AJAIPSocket::Read(uint8_t * pData,uint32_t dataLength,struct sockaddr_in & client)
```

Реализация для этой записи пока не установлена.

<a id="sym-426217"></a>

## AJAIPSocket::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 75 · prototype

```
uint32_t AJAIPSocket::Write(const uint8_t * pData,uint32_t dataLength,struct sockaddr_in & targetAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-426218"></a>

## AJAIPSocket::IsInstantiated

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/ip_socket.h, строка 86 · prototype

```
bool AJAIPSocket::IsInstantiated(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426219"></a>

## AJATCPSocket::AJATCPSocket

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 23 · prototype

```
AJATCPSocket::AJATCPSocket(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426220"></a>

## AJATCPSocket::~AJATCPSocket

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 24 · prototype

```
AJATCPSocket::~AJATCPSocket(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426221"></a>

## AJATCPSocket::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 26 · prototype

```
AJAStatus AJATCPSocket::Open(const std::string & ipAddress,uint16_t port)
```

Реализация для этой записи пока не установлена.

<a id="sym-426222"></a>

## AJATCPSocket::Connect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 28 · prototype

```
AJAStatus AJATCPSocket::Connect(const std::string & ipAddress,uint16_t port)
```

Реализация для этой записи пока не установлена.

<a id="sym-426223"></a>

## AJATCPSocket::Listen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 29 · prototype

```
AJAStatus AJATCPSocket::Listen(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426224"></a>

## AJATCPSocket::Accept

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 30 · prototype

```
int AJATCPSocket::Accept(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426225"></a>

## AJATCPSocket::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 32 · prototype

```
uint32_t AJATCPSocket::Read(uint8_t * pData,uint32_t dataLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-426226"></a>

## AJATCPSocket::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 33 · prototype

```
uint32_t AJATCPSocket::Write(const uint8_t * pData,uint32_t dataLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-426227"></a>

## AJATCPSocket::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 36 · prototype

```
uint32_t AJATCPSocket::Read(uint8_t * pData,uint32_t dataLength,struct sockaddr_in & client)
```

Реализация для этой записи пока не установлена.

<a id="sym-426228"></a>

## AJATCPSocket::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/tcp_socket.h, строка 37 · prototype

```
uint32_t AJATCPSocket::Write(const uint8_t * pData,uint32_t dataLength,struct sockaddr_in & targetAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-426229"></a>

## AJAUDPSocket::AJAUDPSocket

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/udp_socket.h, строка 23 · prototype

```
AJAUDPSocket::AJAUDPSocket(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426230"></a>

## AJAUDPSocket::~AJAUDPSocket

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/udp_socket.h, строка 24 · prototype

```
AJAUDPSocket::~AJAUDPSocket(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426231"></a>

## AJAUDPSocket::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/udp_socket.h, строка 26 · prototype

```
AJAStatus AJAUDPSocket::Open(const std::string & ipAddress,uint16_t port)
```

Реализация для этой записи пока не установлена.

<a id="sym-426232"></a>

## AJAUDPSocket::Poll

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/udp_socket.h, строка 28 · prototype

```
uint32_t AJAUDPSocket::Poll(uint8_t * pData,uint32_t dataLength,struct sockaddr_in & client,int timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-426233"></a>

## AJAUDPSocket::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/udp_socket.h, строка 33 · prototype

```
uint32_t AJAUDPSocket::Read(uint8_t * pData,uint32_t dataLength,struct sockaddr_in & client)
```

Реализация для этой записи пока не установлена.

<a id="sym-426234"></a>

## AJAUDPSocket::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/network/udp_socket.h, строка 34 · prototype

```
uint32_t AJAUDPSocket::Write(const uint8_t * pData,uint32_t dataLength,struct sockaddr_in & targetAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-426235"></a>

## AJAPersistence::AJAPersistence

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 39 · prototype

```
AJAPersistence::AJAPersistence()
```

Реализация для этой записи пока не установлена.

<a id="sym-426236"></a>

## AJAPersistence::AJAPersistence

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 40 · prototype

```
AJAPersistence::AJAPersistence(const std::string & appID,const std::string & deviceType="",const std::string & deviceNumber="",bool bSharePrefFile=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-426237"></a>

## AJAPersistence::~AJAPersistence

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 41 · prototype

```
AJAPersistence::~AJAPersistence()
```

Реализация для этой записи пока не установлена.

<a id="sym-426238"></a>

## AJAPersistence::SetParams

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 43 · prototype

```
void AJAPersistence::SetParams(const std::string & appID="",const std::string & deviceType="",const std::string & deviceNumber="",bool bSharePrefFile=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-426239"></a>

## AJAPersistence::GetParams

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 44 · prototype

```
void AJAPersistence::GetParams(std::string & appID,std::string & deviceType,std::string & deviceNumber,bool & bSharePrefFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-426240"></a>

## AJAPersistence::SetValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 46 · prototype

```
bool AJAPersistence::SetValue(const std::string & key,const void * value,AJAPersistenceType type,size_t blobBytes=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-426241"></a>

## AJAPersistence::GetValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 47 · prototype

```
bool AJAPersistence::GetValue(const std::string & key,void * value,AJAPersistenceType type,size_t blobBytes=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-426242"></a>

## AJAPersistence::FileExists

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 48 · prototype

```
bool AJAPersistence::FileExists()
```

Реализация для этой записи пока не установлена.

<a id="sym-426243"></a>

## AJAPersistence::ClearPrefFile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 49 · prototype

```
bool AJAPersistence::ClearPrefFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-426244"></a>

## AJAPersistence::DeletePrefFile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 50 · prototype

```
bool AJAPersistence::DeletePrefFile(bool makeBackup=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-426245"></a>

## AJAPersistence::StorageHealthCheck

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 51 · prototype

```
bool AJAPersistence::StorageHealthCheck(int & errCode,std::string & errMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-426246"></a>

## AJAPersistence::GetValuesInt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 53 · prototype

```
bool AJAPersistence::GetValuesInt(const std::string & keyQuery,std::vector<std::string> & keys,std::vector<int> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-426247"></a>

## AJAPersistence::GetValuesBool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 54 · prototype

```
bool AJAPersistence::GetValuesBool(const std::string & keyQuery,std::vector<std::string> & keys,std::vector<bool> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-426248"></a>

## AJAPersistence::GetValuesDouble

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 55 · prototype

```
bool AJAPersistence::GetValuesDouble(const std::string & keyQuery,std::vector<std::string> & keys,std::vector<double> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-426249"></a>

## AJAPersistence::GetValuesString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 56 · prototype

```
bool AJAPersistence::GetValuesString(const std::string & keyQuery,std::vector<std::string> & keys,std::vector<std::string> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-426250"></a>

## AJAPersistence::PathToPrefFile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 58 · prototype

```
void AJAPersistence::PathToPrefFile(std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-426251"></a>

## AJAPersistence::DebugLogAddKey

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 62 · prototype

```
bool AJAPersistence::DebugLogAddKey(const std::string & inKey)
```

Комментарий исходника

```
Use these functions to focus read/write logging on specific keys
```

<a id="sym-426252"></a>

## AJAPersistence::DebugLogHasKeys

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 63 · prototype

```
bool AJAPersistence::DebugLogHasKeys(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426253"></a>

## AJAPersistence::DebugLogHasKey

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 64 · prototype

```
bool AJAPersistence::DebugLogHasKey(const std::string & inKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-426254"></a>

## AJAPersistence::DebugLogRemoveKey

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 65 · prototype

```
bool AJAPersistence::DebugLogRemoveKey(const std::string & inKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-426255"></a>

## AJAPersistence::DebugLogRemoveAll

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/persistence.h, строка 66 · prototype

```
bool AJAPersistence::DebugLogRemoveAll(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426256"></a>

## sqlite3_libversion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 163 · prototype

```
SQLITE_API const char * sqlite3_libversion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426257"></a>

## sqlite3_sourceid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 164 · prototype

```
SQLITE_API const char * sqlite3_sourceid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426258"></a>

## sqlite3_libversion_number

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 165 · prototype

```
SQLITE_API int sqlite3_libversion_number(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426259"></a>

## sqlite3_compileoption_used

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 190 · prototype

```
SQLITE_API int sqlite3_compileoption_used(const char * zOptName)
```

[Одноимённые определения макроса](macros.md#macro-2350)

<a id="sym-426260"></a>

## sqlite3_compileoption_get

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 191 · prototype

```
SQLITE_API const char * sqlite3_compileoption_get(int N)
```

[Одноимённые определения макроса](macros.md#macro-2349)

<a id="sym-426261"></a>

## sqlite3_threadsafe

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 230 · prototype

```
SQLITE_API int sqlite3_threadsafe(void)
```

Комментарий исходника

```
* CAPI3REF: Test To See If The Library Is Threadsafe
*
* ^The sqlite3_threadsafe() function returns zero if and only if
* SQLite was compiled with mutexing code omitted due to the
* [SQLITE_THREADSAFE] compile-time option being set to 0.
*
* SQLite can be compiled with or without mutexes.  When
* the [SQLITE_THREADSAFE] C preprocessor macro is 1 or 2, mutexes
* are enabled and SQLite is threadsafe.  When the
* [SQLITE_THREADSAFE] macro is 0, 
* the mutexes are omitted.  Without the mutexes, it is not safe
* to use SQLite concurrently from more than one thread.
*
* Enabling mutexes incurs a measurable performance penalty.
* So if speed is of utmost importance, it makes sense to disable
* the mutexes.  But for maximum safety, mutexes should be enabled.
* ^The default behavior is for mutexes to be enabled.
*
* This interface can be used by an application to make sure that the
* version of SQLite that it is linking against was compiled with
* the desired setting of the [SQLITE_THREADSAFE] macro.
*
* This interface only reports on the compile-time mutex setting
* of the [SQLITE_THREADSAFE] flag.  If SQLite is compiled with
* SQLITE_THREADSAFE=1 or =2 then mutexes are enabled by default but
* can be fully or partially disabled using a call to [sqlite3_config()]
* with the verbs [SQLITE_CONFIG_SINGLETHREAD], [SQLITE_CONFIG_MULTITHREAD],
* or [SQLITE_CONFIG_SERIALIZED].  ^(The return value of the
* sqlite3_threadsafe() function shows only the compile-time setting of
* thread safety, not any run-time changes to that setting made by
* sqlite3_config(). In other words, the return value from sqlite3_threadsafe()
* is unchanged by calls to sqlite3_config().)^
*
* See the [threading mode] documentation for additional information.
```

<a id="sym-426262"></a>

## sqlite3_close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 331 · prototype

```
SQLITE_API int sqlite3_close(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Closing A Database Connection
* DESTRUCTOR: sqlite3
*
* ^The sqlite3_close() and sqlite3_close_v2() routines are destructors
* for the [sqlite3] object.
* ^Calls to sqlite3_close() and sqlite3_close_v2() return [SQLITE_OK] if
* the [sqlite3] object is successfully destroyed and all associated
* resources are deallocated.
*
* ^If the database connection is associated with unfinalized prepared
* statements or unfinished sqlite3_backup objects then sqlite3_close()
* will leave the database connection open and return [SQLITE_BUSY].
* ^If sqlite3_close_v2() is called with unfinalized prepared statements
* and/or unfinished sqlite3_backups, then the database connection becomes
* an unusable "zombie" which will automatically be deallocated when the
* last prepared statement is finalized or the last sqlite3_backup is
* finished.  The sqlite3_close_v2() interface is intended for use with
* host languages that are garbage collected, and where the order in which
* destructors are called is arbitrary.
*
* Applications should [sqlite3_finalize | finalize] all [prepared statements],
* [sqlite3_blob_close | close] all [BLOB handles], and 
* [sqlite3_backup_finish | finish] all [sqlite3_backup] objects associated
* with the [sqlite3] object prior to attempting to close the object.  ^If
* sqlite3_close_v2() is called on a [database connection] that still has
* outstanding [prepared statements], [BLOB handles], and/or
* [sqlite3_backup] objects then it returns [SQLITE_OK] and the deallocation
* of resources is deferred until all [prepared statements], [BLOB handles],
* and [sqlite3_backup] objects are also destroyed.
*
* ^If an [sqlite3] object is destroyed while a transaction is open,
* the transaction is automatically rolled back.
*
* The C parameter to [sqlite3_close(C)] and [sqlite3_close_v2(C)]
* must be either a NULL
* pointer or an [sqlite3] object pointer obtained
* from [sqlite3_open()], [sqlite3_open16()], or
* [sqlite3_open_v2()], and not previously closed.
* ^Calling sqlite3_close() or sqlite3_close_v2() with a NULL pointer
* argument is a harmless no-op.
```

<a id="sym-426263"></a>

## sqlite3_close_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 332 · prototype

```
SQLITE_API int sqlite3_close_v2(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426264"></a>

## sqlite3_exec

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 403 · prototype

```
SQLITE_API int sqlite3_exec(sqlite3 *,const char * sql,int (* callback)(void *,int,char **,char **),void *,char ** errmsg)
```

Комментарий исходника

```
* CAPI3REF: One-Step Query Execution Interface
* METHOD: sqlite3
*
* The sqlite3_exec() interface is a convenience wrapper around
* [sqlite3_prepare_v2()], [sqlite3_step()], and [sqlite3_finalize()],
* that allows an application to run multiple statements of SQL
* without having to use a lot of C code. 
*
* ^The sqlite3_exec() interface runs zero or more UTF-8 encoded,
* semicolon-separate SQL statements passed into its 2nd argument,
* in the context of the [database connection] passed in as its 1st
* argument.  ^If the callback function of the 3rd argument to
* sqlite3_exec() is not NULL, then it is invoked for each result row
* coming out of the evaluated SQL statements.  ^The 4th argument to
* sqlite3_exec() is relayed through to the 1st argument of each
* callback invocation.  ^If the callback pointer to sqlite3_exec()
* is NULL, then no callback is ever invoked and result rows are
* ignored.
*
* ^If an error occurs while evaluating the SQL statements passed into
* sqlite3_exec(), then execution of the current statement stops and
* subsequent statements are skipped.  ^If the 5th parameter to sqlite3_exec()
* is not NULL then any error message is written into memory obtained
* from [sqlite3_malloc()] and passed back through the 5th parameter.
* To avoid memory leaks, the application should invoke [sqlite3_free()]
* on error message strings returned through the 5th parameter of
* sqlite3_exec() after the error message string is no longer needed.
* ^If the 5th parameter to sqlite3_exec() is not NULL and no errors
* occur, then sqlite3_exec() sets the pointer in its 5th parameter to
* NULL before returning.
*
* ^If an sqlite3_exec() callback returns non-zero, the sqlite3_exec()
* routine returns SQLITE_ABORT without invoking the callback again and
* without running any subsequent SQL statements.
*
* ^The 2nd argument to the sqlite3_exec() callback function is the
* number of columns in the result.  ^The 3rd argument to the sqlite3_exec()
* callback is an array of pointers to strings obtained as if from
* [sqlite3_column_text()], one for each column.  ^If an element of a
* result row is NULL then the corresponding string pointer for the
* sqlite3_exec() callback is a NULL pointer.  ^The 4th argument to the
* sqlite3_exec() callback is an array of pointers to strings where each
* entry represents the name of corresponding result column as obtained
* from [sqlite3_column_name()].
*
* ^If the 2nd parameter to sqlite3_exec() is a NULL pointer, a pointer
* to an empty string, or a pointer that contains only whitespace and/or 
* SQL comments, then no SQL statements are evaluated and the database
* is not changed.
*
* Restrictions:
*
* <ul>
* <li> The application must ensure that the 1st parameter to sqlite3_exec()
*      is a valid and open [database connection].
* <li> The application must not close the [database connection] specified by
*      the 1st parameter to sqlite3_exec() while sqlite3_exec() is running.
* <li> The application must not modify the SQL statement text passed into
*      the 2nd parameter of sqlite3_exec() while sqlite3_exec() is running.
* </ul>
```

<a id="sym-426265"></a>

## sqlite3_initialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 1480 · prototype

```
SQLITE_API int sqlite3_initialize(void)
```

Комментарий исходника

```
* CAPI3REF: Initialize The SQLite Library
*
* ^The sqlite3_initialize() routine initializes the
* SQLite library.  ^The sqlite3_shutdown() routine
* deallocates any resources that were allocated by sqlite3_initialize().
* These routines are designed to aid in process initialization and
* shutdown on embedded systems.  Workstation applications using
* SQLite normally do not need to invoke either of these routines.
*
* A call to sqlite3_initialize() is an "effective" call if it is
* the first time sqlite3_initialize() is invoked during the lifetime of
* the process, or if it is the first time sqlite3_initialize() is invoked
* following a call to sqlite3_shutdown().  ^(Only an effective call
* of sqlite3_initialize() does any initialization.  All other calls
* are harmless no-ops.)^
*
* A call to sqlite3_shutdown() is an "effective" call if it is the first
* call to sqlite3_shutdown() since the last sqlite3_initialize().  ^(Only
* an effective call to sqlite3_shutdown() does any deinitialization.
* All other valid calls to sqlite3_shutdown() are harmless no-ops.)^
*
* The sqlite3_initialize() interface is threadsafe, but sqlite3_shutdown()
* is not.  The sqlite3_shutdown() interface must only be called from a
* single thread.  All open [database connections] must be closed and all
* other SQLite resources must be deallocated prior to invoking
* sqlite3_shutdown().
*
* Among other things, ^sqlite3_initialize() will invoke
* sqlite3_os_init().  Similarly, ^sqlite3_shutdown()
* will invoke sqlite3_os_end().
*
* ^The sqlite3_initialize() routine returns [SQLITE_OK] on success.
* ^If for some reason, sqlite3_initialize() is unable to initialize
* the library (perhaps it is unable to allocate a needed resource such
* as a mutex) it returns an [error code] other than [SQLITE_OK].
*
* ^The sqlite3_initialize() routine is called internally by many other
* SQLite interfaces so that an application usually does not need to
* invoke sqlite3_initialize() directly.  For example, [sqlite3_open()]
* calls sqlite3_initialize() so the SQLite library will be automatically
* initialized when [sqlite3_open()] is called if it has not be initialized
* already.  ^However, if SQLite is compiled with the [SQLITE_OMIT_AUTOINIT]
* compile-time option, then the automatic calls to sqlite3_initialize()
* are omitted and the application must call sqlite3_initialize() directly
* prior to using any other SQLite interface.  For maximum portability,
* it is recommended that applications always invoke sqlite3_initialize()
* directly prior to using any other SQLite interface.  Future releases
* of SQLite may require this.  In other words, the behavior exhibited
* when SQLite is compiled with [SQLITE_OMIT_AUTOINIT] might become the
* default behavior in some future release of SQLite.
*
* The sqlite3_os_init() routine does operating-system specific
* initialization of the SQLite library.  The sqlite3_os_end()
* routine undoes the effect of sqlite3_os_init().  Typical tasks
* performed by these routines include allocation or deallocation
* of static resources, initialization of global variables,
* setting up a default [sqlite3_vfs] module, or setting up
* a default configuration using [sqlite3_config()].
*
* The application should never invoke either sqlite3_os_init()
* or sqlite3_os_end() directly.  The application should only invoke
* sqlite3_initialize() and sqlite3_shutdown().  The sqlite3_os_init()
* interface is called automatically by sqlite3_initialize() and
* sqlite3_os_end() is called by sqlite3_shutdown().  Appropriate
* implementations for sqlite3_os_init() and sqlite3_os_end()
* are built into SQLite when it is compiled for Unix, Windows, or OS/2.
* When [custom builds | built for other platforms]
* (using the [SQLITE_OS_OTHER=1] compile-time
* option) the application must supply a suitable implementation for
* sqlite3_os_init() and sqlite3_os_end().  An application-supplied
* implementation of sqlite3_os_init() or sqlite3_os_end()
* must return [SQLITE_OK] on success and some other [error code] upon
* failure.
```

<a id="sym-426266"></a>

## sqlite3_shutdown

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 1481 · prototype

```
SQLITE_API int sqlite3_shutdown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426267"></a>

## sqlite3_os_init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 1482 · prototype

```
SQLITE_API int sqlite3_os_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426268"></a>

## sqlite3_os_end

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 1483 · prototype

```
SQLITE_API int sqlite3_os_end(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426269"></a>

## sqlite3_config

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 1516 · prototype

```
SQLITE_API int sqlite3_config(int,...)
```

Комментарий исходника

```
* CAPI3REF: Configuring The SQLite Library
*
* The sqlite3_config() interface is used to make global configuration
* changes to SQLite in order to tune SQLite to the specific needs of
* the application.  The default configuration is recommended for most
* applications and so this routine is usually not necessary.  It is
* provided to support rare applications with unusual needs.
*
* <b>The sqlite3_config() interface is not threadsafe. The application
* must ensure that no other SQLite interfaces are invoked by other
* threads while sqlite3_config() is running.</b>
*
* The sqlite3_config() interface
* may only be invoked prior to library initialization using
* [sqlite3_initialize()] or after shutdown by [sqlite3_shutdown()].
* ^If sqlite3_config() is called after [sqlite3_initialize()] and before
* [sqlite3_shutdown()] then it will return SQLITE_MISUSE.
* Note, however, that ^sqlite3_config() can be called as part of the
* implementation of an application-defined [sqlite3_os_init()].
*
* The first argument to sqlite3_config() is an integer
* [configuration option] that determines
* what property of SQLite is to be configured.  Subsequent arguments
* vary depending on the [configuration option]
* in the first argument.
*
* ^When a configuration option is set, sqlite3_config() returns [SQLITE_OK].
* ^If the option is unknown or SQLite is unable to set the option
* then this routine returns a non-zero [error code].
```

<a id="sym-426270"></a>

## sqlite3_db_config

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 1535 · prototype

```
SQLITE_API int sqlite3_db_config(sqlite3 *,int op,...)
```

Комментарий исходника

```
* CAPI3REF: Configure database connections
* METHOD: sqlite3
*
* The sqlite3_db_config() interface is used to make configuration
* changes to a [database connection].  The interface is similar to
* [sqlite3_config()] except that the changes apply to a single
* [database connection] (specified in the first argument).
*
* The second argument to sqlite3_db_config(D,V,...)  is the
* [SQLITE_DBCONFIG_LOOKASIDE | configuration verb] - an integer code 
* that indicates what aspect of the [database connection] is being configured.
* Subsequent arguments vary depending on the configuration verb.
*
* ^Calls to sqlite3_db_config() return SQLITE_OK if and only if
* the call is considered successful.
```

<a id="sym-426271"></a>

## sqlite3_extended_result_codes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2154 · prototype

```
SQLITE_API int sqlite3_extended_result_codes(sqlite3 *,int onoff)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extended Result Codes
* METHOD: sqlite3
*
* ^The sqlite3_extended_result_codes() routine enables or disables the
* [extended result codes] feature of SQLite. ^The extended result
* codes are disabled by default for historical compatibility.
```

<a id="sym-426272"></a>

## sqlite3_last_insert_rowid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2216 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_last_insert_rowid(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Last Insert Rowid
* METHOD: sqlite3
*
* ^Each entry in most SQLite tables (except for [WITHOUT ROWID] tables)
* has a unique 64-bit signed
* integer key called the [ROWID | "rowid"]. ^The rowid is always available
* as an undeclared column named ROWID, OID, or _ROWID_ as long as those
* names are not also used by explicitly declared columns. ^If
* the table has a column of type [INTEGER PRIMARY KEY] then that column
* is another alias for the rowid.
*
* ^The sqlite3_last_insert_rowid(D) interface usually returns the [rowid] of
* the most recent successful [INSERT] into a rowid table or [virtual table]
* on database connection D. ^Inserts into [WITHOUT ROWID] tables are not
* recorded. ^If no successful [INSERT]s into rowid tables have ever occurred 
* on the database connection D, then sqlite3_last_insert_rowid(D) returns 
* zero.
*
* As well as being set automatically as rows are inserted into database
* tables, the value returned by this function may be set explicitly by
* [sqlite3_set_last_insert_rowid()]
*
* Some virtual table implementations may INSERT rows into rowid tables as
* part of committing a transaction (e.g. to flush data accumulated in memory
* to disk). In this case subsequent calls to this function return the rowid
* associated with these internal INSERT operations, which leads to 
* unintuitive results. Virtual table implementations that do write to rowid
* tables in this way can avoid this problem by restoring the original 
* rowid value using [sqlite3_set_last_insert_rowid()] before returning 
* control to the user.
*
* ^(If an [INSERT] occurs within a trigger then this routine will 
* return the [rowid] of the inserted row as long as the trigger is 
* running. Once the trigger program ends, the value returned 
* by this routine reverts to what it was before the trigger was fired.)^
*
* ^An [INSERT] that fails due to a constraint violation is not a
* successful [INSERT] and does not change the value returned by this
* routine.  ^Thus INSERT OR FAIL, INSERT OR IGNORE, INSERT OR ROLLBACK,
* and INSERT OR ABORT make no changes to the return value of this
* routine when their insertion fails.  ^(When INSERT OR REPLACE
* encounters a constraint violation, it does not fail.  The
* INSERT continues to completion after deleting rows that caused
* the constraint problem so INSERT OR REPLACE will always change
* the return value of this interface.)^
*
* ^For the purposes of this routine, an [INSERT] is considered to
* be successful even if it is subsequently rolled back.
*
* This function is accessible to SQL statements via the
* [last_insert_rowid() SQL function].
*
* If a separate thread performs a new [INSERT] on the same
* database connection while the [sqlite3_last_insert_rowid()]
* function is running and thus changes the last insert [rowid],
* then the value returned by [sqlite3_last_insert_rowid()] is
* unpredictable and might not equal either the old or the new
* last insert [rowid].
```

<a id="sym-426273"></a>

## sqlite3_set_last_insert_rowid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2226 · prototype

```
SQLITE_API void sqlite3_set_last_insert_rowid(sqlite3 *,sqlite3_int64)
```

Комментарий исходника

```
* CAPI3REF: Set the Last Insert Rowid value.
* METHOD: sqlite3
*
* The sqlite3_set_last_insert_rowid(D, R) method allows the application to
* set the value returned by calling sqlite3_last_insert_rowid(D) to R 
* without inserting a row into the database.
```

<a id="sym-426274"></a>

## sqlite3_changes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2279 · prototype

```
SQLITE_API int sqlite3_changes(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Count The Number Of Rows Modified
* METHOD: sqlite3
*
* ^This function returns the number of rows modified, inserted or
* deleted by the most recently completed INSERT, UPDATE or DELETE
* statement on the database connection specified by the only parameter.
* ^Executing any other type of SQL statement does not modify the value
* returned by this function.
*
* ^Only changes made directly by the INSERT, UPDATE or DELETE statement are
* considered - auxiliary changes caused by [CREATE TRIGGER | triggers], 
* [foreign key actions] or [REPLACE] constraint resolution are not counted.
* 
* Changes to a view that are intercepted by 
* [INSTEAD OF trigger | INSTEAD OF triggers] are not counted. ^The value 
* returned by sqlite3_changes() immediately after an INSERT, UPDATE or 
* DELETE statement run on a view is always zero. Only changes made to real 
* tables are counted.
*
* Things are more complicated if the sqlite3_changes() function is
* executed while a trigger program is running. This may happen if the
* program uses the [changes() SQL function], or if some other callback
* function invokes sqlite3_changes() directly. Essentially:
* 
* <ul>
*   <li> ^(Before entering a trigger program the value returned by
*        sqlite3_changes() function is saved. After the trigger program 
*        has finished, the original value is restored.)^
* 
*   <li> ^(Within a trigger program each INSERT, UPDATE and DELETE 
*        statement sets the value returned by sqlite3_changes() 
*        upon completion as normal. Of course, this value will not include 
*        any changes performed by sub-triggers, as the sqlite3_changes() 
*        value will be saved and restored after each sub-trigger has run.)^
* </ul>
* 
* ^This means that if the changes() SQL function (or similar) is used
* by the first INSERT, UPDATE or DELETE statement within a trigger, it 
* returns the value as set when the calling statement began executing.
* ^If it is used by the second or subsequent such statement within a trigger 
* program, the value returned reflects the number of rows modified by the 
* previous INSERT, UPDATE or DELETE statement within the same trigger.
*
* See also the [sqlite3_total_changes()] interface, the
* [count_changes pragma], and the [changes() SQL function].
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_changes()] is running then the value returned
* is unpredictable and not meaningful.
```

<a id="sym-426275"></a>

## sqlite3_total_changes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2303 · prototype

```
SQLITE_API int sqlite3_total_changes(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Total Number Of Rows Modified
* METHOD: sqlite3
*
* ^This function returns the total number of rows inserted, modified or
* deleted by all [INSERT], [UPDATE] or [DELETE] statements completed
* since the database connection was opened, including those executed as
* part of trigger programs. ^Executing any other type of SQL statement
* does not affect the value returned by sqlite3_total_changes().
* 
* ^Changes made as part of [foreign key actions] are included in the
* count, but those made as part of REPLACE constraint resolution are
* not. ^Changes to a view that are intercepted by INSTEAD OF triggers 
* are not counted.
* 
* See also the [sqlite3_changes()] interface, the
* [count_changes pragma], and the [total_changes() SQL function].
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_total_changes()] is running then the value
* returned is unpredictable and not meaningful.
```

<a id="sym-426276"></a>

## sqlite3_interrupt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2340 · prototype

```
SQLITE_API void sqlite3_interrupt(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Interrupt A Long-Running Query
* METHOD: sqlite3
*
* ^This function causes any pending database operation to abort and
* return at its earliest opportunity. This routine is typically
* called in response to a user action such as pressing "Cancel"
* or Ctrl-C where the user wants a long query operation to halt
* immediately.
*
* ^It is safe to call this routine from a thread different from the
* thread that is currently running the database operation.  But it
* is not safe to call this routine with a [database connection] that
* is closed or might close before sqlite3_interrupt() returns.
*
* ^If an SQL operation is very nearly finished at the time when
* sqlite3_interrupt() is called, then it might not have an opportunity
* to be interrupted and might continue to completion.
*
* ^An SQL operation that is interrupted will return [SQLITE_INTERRUPT].
* ^If the interrupted SQL operation is an INSERT, UPDATE, or DELETE
* that is inside an explicit transaction, then the entire transaction
* will be rolled back automatically.
*
* ^The sqlite3_interrupt(D) call is in effect until all currently running
* SQL statements on [database connection] D complete.  ^Any new SQL statements
* that are started after the sqlite3_interrupt() call and before the 
* running statements reaches zero are interrupted as if they had been
* running prior to the sqlite3_interrupt() call.  ^New SQL statements
* that are started after the running statement count reaches zero are
* not effected by the sqlite3_interrupt().
* ^A call to sqlite3_interrupt(D) that occurs when there are no running
* SQL statements is a no-op and has no effect on SQL statements
* that are started after the sqlite3_interrupt() call returns.
```

<a id="sym-426277"></a>

## sqlite3_complete

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2375 · prototype

```
SQLITE_API int sqlite3_complete(const char * sql)
```

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Is Complete
*
* These routines are useful during command-line input to determine if the
* currently entered text seems to form a complete SQL statement or
* if additional input is needed before sending the text into
* SQLite for parsing.  ^These routines return 1 if the input string
* appears to be a complete SQL statement.  ^A statement is judged to be
* complete if it ends with a semicolon token and is not a prefix of a
* well-formed CREATE TRIGGER statement.  ^Semicolons that are embedded within
* string literals or quoted identifier names or comments are not
* independent tokens (they are part of the token in which they are
* embedded) and thus do not count as a statement terminator.  ^Whitespace
* and comments that follow the final semicolon are ignored.
*
* ^These routines return 0 if the statement is incomplete.  ^If a
* memory allocation fails, then SQLITE_NOMEM is returned.
*
* ^These routines do not parse the SQL statements thus
* will not detect syntactically incorrect SQL.
*
* ^(If SQLite has not been initialized using [sqlite3_initialize()] prior 
* to invoking sqlite3_complete16() then sqlite3_initialize() is invoked
* automatically by sqlite3_complete16().  If that initialization fails,
* then the return value from sqlite3_complete16() will be non-zero
* regardless of whether or not the input SQL is complete.)^
*
* The input to [sqlite3_complete()] must be a zero-terminated
* UTF-8 string.
*
* The input to [sqlite3_complete16()] must be a zero-terminated
* UTF-16 string in native byte order.
```

<a id="sym-426278"></a>

## sqlite3_complete16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2376 · prototype

```
SQLITE_API int sqlite3_complete16(const void * sql)
```

Реализация для этой записи пока не установлена.

<a id="sym-426279"></a>

## sqlite3_busy_handler

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2437 · prototype

```
SQLITE_API int sqlite3_busy_handler(sqlite3 *,int (*)(void *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Register A Callback To Handle SQLITE_BUSY Errors
* KEYWORDS: {busy-handler callback} {busy handler}
* METHOD: sqlite3
*
* ^The sqlite3_busy_handler(D,X,P) routine sets a callback function X
* that might be invoked with argument P whenever
* an attempt is made to access a database table associated with
* [database connection] D when another thread
* or process has the table locked.
* The sqlite3_busy_handler() interface is used to implement
* [sqlite3_busy_timeout()] and [PRAGMA busy_timeout].
*
* ^If the busy callback is NULL, then [SQLITE_BUSY]
* is returned immediately upon encountering the lock.  ^If the busy callback
* is not NULL, then the callback might be invoked with two arguments.
*
* ^The first argument to the busy handler is a copy of the void* pointer which
* is the third argument to sqlite3_busy_handler().  ^The second argument to
* the busy handler callback is the number of times that the busy handler has
* been invoked previously for the same locking event.  ^If the
* busy callback returns 0, then no additional attempts are made to
* access the database and [SQLITE_BUSY] is returned
* to the application.
* ^If the callback returns non-zero, then another attempt
* is made to access the database and the cycle repeats.
*
* The presence of a busy handler does not guarantee that it will be invoked
* when there is lock contention. ^If SQLite determines that invoking the busy
* handler could result in a deadlock, it will go ahead and return [SQLITE_BUSY]
* to the application instead of invoking the 
* busy handler.
* Consider a scenario where one process is holding a read lock that
* it is trying to promote to a reserved lock and
* a second process is holding a reserved lock that it is trying
* to promote to an exclusive lock.  The first process cannot proceed
* because it is blocked by the second and the second process cannot
* proceed because it is blocked by the first.  If both processes
* invoke the busy handlers, neither will make any progress.  Therefore,
* SQLite returns [SQLITE_BUSY] for the first process, hoping that this
* will induce the first process to release its read lock and allow
* the second process to proceed.
*
* ^The default busy callback is NULL.
*
* ^(There can only be a single busy handler defined for each
* [database connection].  Setting a new busy handler clears any
* previously set handler.)^  ^Note that calling [sqlite3_busy_timeout()]
* or evaluating [PRAGMA busy_timeout=N] will change the
* busy handler and thus clear any previously set busy handler.
*
* The busy callback should not take any actions which modify the
* database connection that invoked the busy handler.  In other words,
* the busy handler is not reentrant.  Any such actions
* result in undefined behavior.
* 
* A busy handler must not close the database connection
* or [prepared statement] that invoked the busy handler.
```

<a id="sym-426280"></a>

## sqlite3_busy_timeout

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2460 · prototype

```
SQLITE_API int sqlite3_busy_timeout(sqlite3 *,int ms)
```

Комментарий исходника

```
* CAPI3REF: Set A Busy Timeout
* METHOD: sqlite3
*
* ^This routine sets a [sqlite3_busy_handler | busy handler] that sleeps
* for a specified amount of time when a table is locked.  ^The handler
* will sleep multiple times until at least "ms" milliseconds of sleeping
* have accumulated.  ^After at least "ms" milliseconds of sleeping,
* the handler returns 0 which causes [sqlite3_step()] to return
* [SQLITE_BUSY].
*
* ^Calling this routine with an argument less than or equal to zero
* turns off all busy handlers.
*
* ^(There can only be a single busy handler for a particular
* [database connection] at any given moment.  If another busy handler
* was defined  (using [sqlite3_busy_handler()]) prior to calling
* this routine, that other busy handler is cleared.)^
*
* See also:  [PRAGMA busy_timeout]
```

<a id="sym-426281"></a>

## sqlite3_get_table

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2535 · prototype

```
SQLITE_API int sqlite3_get_table(sqlite3 * db,const char * zSql,char *** pazResult,int * pnRow,int * pnColumn,char ** pzErrmsg)
```

Комментарий исходника

```
* CAPI3REF: Convenience Routines For Running Queries
* METHOD: sqlite3
*
* This is a legacy interface that is preserved for backwards compatibility.
* Use of this interface is not recommended.
*
* Definition: A <b>result table</b> is memory data structure created by the
* [sqlite3_get_table()] interface.  A result table records the
* complete query results from one or more queries.
*
* The table conceptually has a number of rows and columns.  But
* these numbers are not part of the result table itself.  These
* numbers are obtained separately.  Let N be the number of rows
* and M be the number of columns.
*
* A result table is an array of pointers to zero-terminated UTF-8 strings.
* There are (N+1)*M elements in the array.  The first M pointers point
* to zero-terminated strings that  contain the names of the columns.
* The remaining entries all point to query results.  NULL values result
* in NULL pointers.  All other values are in their UTF-8 zero-terminated
* string representation as returned by [sqlite3_column_text()].
*
* A result table might consist of one or more memory allocations.
* It is not safe to pass a result table directly to [sqlite3_free()].
* A result table should be deallocated using [sqlite3_free_table()].
*
* ^(As an example of the result table format, suppose a query result
* is as follows:
*
* <blockquote><pre>
*        Name        | Age
*        -----------------------
*        Alice       | 43
*        Bob         | 28
*        Cindy       | 21
* </pre></blockquote>
*
* There are two column (M==2) and three rows (N==3).  Thus the
* result table has 8 entries.  Suppose the result table is stored
* in an array names azResult.  Then azResult holds this content:
*
* <blockquote><pre>
*        azResult&#91;0] = "Name";
*        azResult&#91;1] = "Age";
*        azResult&#91;2] = "Alice";
*        azResult&#91;3] = "43";
*        azResult&#91;4] = "Bob";
*        azResult&#91;5] = "28";
*        azResult&#91;6] = "Cindy";
*        azResult&#91;7] = "21";
* </pre></blockquote>)^
*
* ^The sqlite3_get_table() function evaluates one or more
* semicolon-separated SQL statements in the zero-terminated UTF-8
* string of its 2nd parameter and returns a result table to the
* pointer given in its 3rd parameter.
*
* After the application has finished with the result from sqlite3_get_table(),
* it must pass the result table pointer to sqlite3_free_table() in order to
* release the memory that was malloced.  Because of the way the
* [sqlite3_malloc()] happens within sqlite3_get_table(), the calling
* function must not try to call [sqlite3_free()] directly.  Only
* [sqlite3_free_table()] is able to release the memory properly and safely.
*
* The sqlite3_get_table() interface is implemented as a wrapper around
* [sqlite3_exec()].  The sqlite3_get_table() routine does not have access
* to any internal data structures of SQLite.  It uses only the public
* interface defined here.  As a consequence, errors that occur in the
* wrapper layer outside of the internal [sqlite3_exec()] call are not
* reflected in subsequent calls to [sqlite3_errcode()] or
* [sqlite3_errmsg()].
```

<a id="sym-426282"></a>

## sqlite3_free_table

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2543 · prototype

```
SQLITE_API void sqlite3_free_table(char ** result)
```

Реализация для этой записи пока не установлена.

<a id="sym-426283"></a>

## sqlite3_mprintf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2585 · prototype

```
SQLITE_API char * sqlite3_mprintf(const char *,...)
```

Комментарий исходника

```
* CAPI3REF: Formatted String Printing Functions
*
* These routines are work-alikes of the "printf()" family of functions
* from the standard C library.
* These routines understand most of the common formatting options from
* the standard library printf() 
* plus some additional non-standard formats ([%q], [%Q], [%w], and [%z]).
* See the [built-in printf()] documentation for details.
*
* ^The sqlite3_mprintf() and sqlite3_vmprintf() routines write their
* results into memory obtained from [sqlite3_malloc64()].
* The strings returned by these two routines should be
* released by [sqlite3_free()].  ^Both routines return a
* NULL pointer if [sqlite3_malloc64()] is unable to allocate enough
* memory to hold the resulting string.
*
* ^(The sqlite3_snprintf() routine is similar to "snprintf()" from
* the standard C library.  The result is written into the
* buffer supplied as the second parameter whose size is given by
* the first parameter. Note that the order of the
* first two parameters is reversed from snprintf().)^  This is an
* historical accident that cannot be fixed without breaking
* backwards compatibility.  ^(Note also that sqlite3_snprintf()
* returns a pointer to its buffer instead of the number of
* characters actually written into the buffer.)^  We admit that
* the number of characters written would be a more useful return
* value but we cannot change the implementation of sqlite3_snprintf()
* now without breaking compatibility.
*
* ^As long as the buffer size is greater than zero, sqlite3_snprintf()
* guarantees that the buffer is always zero-terminated.  ^The first
* parameter "n" is the total size of the buffer, including space for
* the zero terminator.  So the longest string that can be completely
* written will be n-1 characters.
*
* ^The sqlite3_vsnprintf() routine is a varargs version of sqlite3_snprintf().
*
* See also:  [built-in printf()], [printf() SQL function]
```

<a id="sym-426284"></a>

## sqlite3_vmprintf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2586 · prototype

```
SQLITE_API char * sqlite3_vmprintf(const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-426285"></a>

## sqlite3_snprintf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2587 · prototype

```
SQLITE_API char * sqlite3_snprintf(int,char *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-426286"></a>

## sqlite3_vsnprintf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2588 · prototype

```
SQLITE_API char * sqlite3_vsnprintf(int,char *,const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-426287"></a>

## sqlite3_malloc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2678 · prototype

```
SQLITE_API void * sqlite3_malloc(int)
```

Комментарий исходника

```
* CAPI3REF: Memory Allocation Subsystem
*
* The SQLite core uses these three routines for all of its own
* internal memory allocation needs. "Core" in the previous sentence
* does not include operating-system specific VFS implementation.  The
* Windows VFS uses native malloc() and free() for some operations.
*
* ^The sqlite3_malloc() routine returns a pointer to a block
* of memory at least N bytes in length, where N is the parameter.
* ^If sqlite3_malloc() is unable to obtain sufficient free
* memory, it returns a NULL pointer.  ^If the parameter N to
* sqlite3_malloc() is zero or negative then sqlite3_malloc() returns
* a NULL pointer.
*
* ^The sqlite3_malloc64(N) routine works just like
* sqlite3_malloc(N) except that N is an unsigned 64-bit integer instead
* of a signed 32-bit integer.
*
* ^Calling sqlite3_free() with a pointer previously returned
* by sqlite3_malloc() or sqlite3_realloc() releases that memory so
* that it might be reused.  ^The sqlite3_free() routine is
* a no-op if is called with a NULL pointer.  Passing a NULL pointer
* to sqlite3_free() is harmless.  After being freed, memory
* should neither be read nor written.  Even reading previously freed
* memory might result in a segmentation fault or other severe error.
* Memory corruption, a segmentation fault, or other severe error
* might result if sqlite3_free() is called with a non-NULL pointer that
* was not obtained from sqlite3_malloc() or sqlite3_realloc().
*
* ^The sqlite3_realloc(X,N) interface attempts to resize a
* prior memory allocation X to be at least N bytes.
* ^If the X parameter to sqlite3_realloc(X,N)
* is a NULL pointer then its behavior is identical to calling
* sqlite3_malloc(N).
* ^If the N parameter to sqlite3_realloc(X,N) is zero or
* negative then the behavior is exactly the same as calling
* sqlite3_free(X).
* ^sqlite3_realloc(X,N) returns a pointer to a memory allocation
* of at least N bytes in size or NULL if insufficient memory is available.
* ^If M is the size of the prior allocation, then min(N,M) bytes
* of the prior allocation are copied into the beginning of buffer returned
* by sqlite3_realloc(X,N) and the prior allocation is freed.
* ^If sqlite3_realloc(X,N) returns NULL and N is positive, then the
* prior allocation is not freed.
*
* ^The sqlite3_realloc64(X,N) interfaces works the same as
* sqlite3_realloc(X,N) except that N is a 64-bit unsigned integer instead
* of a 32-bit signed integer.
*
* ^If X is a memory allocation previously obtained from sqlite3_malloc(),
* sqlite3_malloc64(), sqlite3_realloc(), or sqlite3_realloc64(), then
* sqlite3_msize(X) returns the size of that memory allocation in bytes.
* ^The value returned by sqlite3_msize(X) might be larger than the number
* of bytes requested when X was allocated.  ^If X is a NULL pointer then
* sqlite3_msize(X) returns zero.  If X points to something that is not
* the beginning of memory allocation, or if it points to a formerly
* valid memory allocation that has now been freed, then the behavior
* of sqlite3_msize(X) is undefined and possibly harmful.
*
* ^The memory returned by sqlite3_malloc(), sqlite3_realloc(),
* sqlite3_malloc64(), and sqlite3_realloc64()
* is always aligned to at least an 8 byte boundary, or to a
* 4 byte boundary if the [SQLITE_4_BYTE_ALIGNED_MALLOC] compile-time
* option is used.
*
* In SQLite version 3.5.0 and 3.5.1, it was possible to define
* the SQLITE_OMIT_MEMORY_ALLOCATION which would cause the built-in
* implementation of these routines to be omitted.  That capability
* is no longer provided.  Only built-in memory allocators can be used.
*
* Prior to SQLite version 3.7.10, the Windows OS interface layer called
* the system malloc() and free() directly when converting
* filenames between the UTF-8 encoding used by SQLite
* and whatever filename encoding is used by the particular Windows
* installation.  Memory allocation errors were detected, but
* they were reported back as [SQLITE_CANTOPEN] or
* [SQLITE_IOERR] rather than [SQLITE_NOMEM].
*
* The pointer arguments to [sqlite3_free()] and [sqlite3_realloc()]
* must be either NULL or else pointers obtained from a prior
* invocation of [sqlite3_malloc()] or [sqlite3_realloc()] that have
* not yet been released.
*
* The application must not read or write any part of
* a block of memory after it has been released using
* [sqlite3_free()] or [sqlite3_realloc()].
```

<a id="sym-426288"></a>

## sqlite3_malloc64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2679 · prototype

```
SQLITE_API void * sqlite3_malloc64(sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-426289"></a>

## sqlite3_realloc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2680 · prototype

```
SQLITE_API void * sqlite3_realloc(void *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426290"></a>

## sqlite3_realloc64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2681 · prototype

```
SQLITE_API void * sqlite3_realloc64(void *,sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-426291"></a>

## sqlite3_free

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2682 · prototype

```
SQLITE_API void sqlite3_free(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426292"></a>

## sqlite3_msize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2683 · prototype

```
SQLITE_API sqlite3_uint64 sqlite3_msize(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426293"></a>

## sqlite3_memory_used

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2708 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_used(void)
```

Комментарий исходника

```
* CAPI3REF: Memory Allocator Statistics
*
* SQLite provides these two interfaces for reporting on the status
* of the [sqlite3_malloc()], [sqlite3_free()], and [sqlite3_realloc()]
* routines, which form the built-in memory allocation subsystem.
*
* ^The [sqlite3_memory_used()] routine returns the number of bytes
* of memory currently outstanding (malloced but not freed).
* ^The [sqlite3_memory_highwater()] routine returns the maximum
* value of [sqlite3_memory_used()] since the high-water mark
* was last reset.  ^The values returned by [sqlite3_memory_used()] and
* [sqlite3_memory_highwater()] include any overhead
* added by SQLite in its implementation of [sqlite3_malloc()],
* but not overhead added by the any underlying system library
* routines that [sqlite3_malloc()] may call.
*
* ^The memory high-water mark is reset to the current value of
* [sqlite3_memory_used()] if and only if the parameter to
* [sqlite3_memory_highwater()] is true.  ^The value returned
* by [sqlite3_memory_highwater(1)] is the high-water mark
* prior to the reset.
```

<a id="sym-426294"></a>

## sqlite3_memory_highwater

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2709 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_highwater(int resetFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-426295"></a>

## sqlite3_randomness

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2732 · prototype

```
SQLITE_API void sqlite3_randomness(int N,void * P)
```

Комментарий исходника

```
* CAPI3REF: Pseudo-Random Number Generator
*
* SQLite contains a high-quality pseudo-random number generator (PRNG) used to
* select random [ROWID | ROWIDs] when inserting new records into a table that
* already uses the largest possible [ROWID].  The PRNG is also used for
* the build-in random() and randomblob() SQL functions.  This interface allows
* applications to access the same PRNG for other purposes.
*
* ^A call to this routine stores N bytes of randomness into buffer P.
* ^The P parameter can be a NULL pointer.
*
* ^If this routine has not been previously called or if the previous
* call had N less than one or a NULL pointer for P, then the PRNG is
* seeded using randomness obtained from the xRandomness method of
* the default [sqlite3_vfs] object.
* ^If the previous call to this routine had an N of 1 or more and a
* non-NULL P then the pseudo-randomness is generated
* internally and without recourse to the [sqlite3_vfs] xRandomness
* method.
```

<a id="sym-426296"></a>

## sqlite3_set_authorizer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2823 · prototype

```
SQLITE_API int sqlite3_set_authorizer(sqlite3 *,int (* xAuth)(void *,int,const char *,const char *,const char *,const char *),void * pUserData)
```

Комментарий исходника

```
* CAPI3REF: Compile-Time Authorization Callbacks
* METHOD: sqlite3
* KEYWORDS: {authorizer callback}
*
* ^This routine registers an authorizer callback with a particular
* [database connection], supplied in the first argument.
* ^The authorizer callback is invoked as SQL statements are being compiled
* by [sqlite3_prepare()] or its variants [sqlite3_prepare_v2()],
* [sqlite3_prepare_v3()], [sqlite3_prepare16()], [sqlite3_prepare16_v2()],
* and [sqlite3_prepare16_v3()].  ^At various
* points during the compilation process, as logic is being created
* to perform various actions, the authorizer callback is invoked to
* see if those actions are allowed.  ^The authorizer callback should
* return [SQLITE_OK] to allow the action, [SQLITE_IGNORE] to disallow the
* specific action but allow the SQL statement to continue to be
* compiled, or [SQLITE_DENY] to cause the entire SQL statement to be
* rejected with an error.  ^If the authorizer callback returns
* any value other than [SQLITE_IGNORE], [SQLITE_OK], or [SQLITE_DENY]
* then the [sqlite3_prepare_v2()] or equivalent call that triggered
* the authorizer will fail with an error message.
*
* When the callback returns [SQLITE_OK], that means the operation
* requested is ok.  ^When the callback returns [SQLITE_DENY], the
* [sqlite3_prepare_v2()] or equivalent call that triggered the
* authorizer will fail with an error message explaining that
* access is denied. 
*
* ^The first parameter to the authorizer callback is a copy of the third
* parameter to the sqlite3_set_authorizer() interface. ^The second parameter
* to the callback is an integer [SQLITE_COPY | action code] that specifies
* the particular action to be authorized. ^The third through sixth parameters
* to the callback are either NULL pointers or zero-terminated strings
* that contain additional details about the action to be authorized.
* Applications must always be prepared to encounter a NULL pointer in any
* of the third through the sixth parameters of the authorization callback.
*
* ^If the action code is [SQLITE_READ]
* and the callback returns [SQLITE_IGNORE] then the
* [prepared statement] statement is constructed to substitute
* a NULL value in place of the table column that would have
* been read if [SQLITE_OK] had been returned.  The [SQLITE_IGNORE]
* return can be used to deny an untrusted user access to individual
* columns of a table.
* ^When a table is referenced by a [SELECT] but no column values are
* extracted from that table (for example in a query like
* "SELECT count(*) FROM tab") then the [SQLITE_READ] authorizer callback
* is invoked once for that table with a column name that is an empty string.
* ^If the action code is [SQLITE_DELETE] and the callback returns
* [SQLITE_IGNORE] then the [DELETE] operation proceeds but the
* [truncate optimization] is disabled and all rows are deleted individually.
*
* An authorizer is used when [sqlite3_prepare | preparing]
* SQL statements from an untrusted source, to ensure that the SQL statements
* do not try to access data they are not allowed to see, or that they do not
* try to execute malicious statements that damage the database.  For
* example, an application may allow a user to enter arbitrary
* SQL queries for evaluation by a database.  But the application does
* not want the user to be able to make arbitrary changes to the
* database.  An authorizer could then be put in place while the
* user-entered SQL is being [sqlite3_prepare | prepared] that
* disallows everything except [SELECT] statements.
*
* Applications that need to process SQL from untrusted sources
* might also consider lowering resource limits using [sqlite3_limit()]
* and limiting database size using the [max_page_count] [PRAGMA]
* in addition to using an authorizer.
*
* ^(Only a single authorizer can be in place on a database connection
* at a time.  Each call to sqlite3_set_authorizer overrides the
* previous call.)^  ^Disable the authorizer by installing a NULL callback.
* The authorizer is disabled by default.
*
* The authorizer callback must not do anything that will modify
* the database connection that invoked the authorizer callback.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^When [sqlite3_prepare_v2()] is used to prepare a statement, the
* statement might be re-prepared during [sqlite3_step()] due to a 
* schema change.  Hence, the application should ensure that the
* correct authorizer callback remains in place during the [sqlite3_step()].
*
* ^Note that the authorizer callback is invoked only during
* [sqlite3_prepare()] or its variants.  Authorization is not
* performed during statement evaluation in [sqlite3_step()], unless
* as stated in the previous paragraph, sqlite3_step() invokes
* sqlite3_prepare_v2() to reprepare a statement after a schema change.
```

<a id="sym-426297"></a>

## sqlite3_trace

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2931 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_trace(sqlite3 *,void (* xTrace)(void *,const char *),void *)
```

Комментарий исходника

```
* CAPI3REF: Tracing And Profiling Functions
* METHOD: sqlite3
*
* These routines are deprecated. Use the [sqlite3_trace_v2()] interface
* instead of the routines described here.
*
* These routines register callback functions that can be used for
* tracing and profiling the execution of SQL statements.
*
* ^The callback function registered by sqlite3_trace() is invoked at
* various times when an SQL statement is being run by [sqlite3_step()].
* ^The sqlite3_trace() callback is invoked with a UTF-8 rendering of the
* SQL statement text as the statement first begins executing.
* ^(Additional sqlite3_trace() callbacks might occur
* as each triggered subprogram is entered.  The callbacks for triggers
* contain a UTF-8 SQL comment that identifies the trigger.)^
*
* The [SQLITE_TRACE_SIZE_LIMIT] compile-time option can be used to limit
* the length of [bound parameter] expansion in the output of sqlite3_trace().
*
* ^The callback function registered by sqlite3_profile() is invoked
* as each SQL statement finishes.  ^The profile callback contains
* the original statement text and an estimate of wall-clock time
* of how long that statement took to run.  ^The profile callback
* time is in units of nanoseconds, however the current implementation
* is only capable of millisecond resolution so the six least significant
* digits in the time are meaningless.  Future versions of SQLite
* might provide greater resolution on the profiler callback.  The
* sqlite3_profile() function is considered experimental and is
* subject to change in future versions of SQLite.
```

<a id="sym-426298"></a>

## sqlite3_profile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 2933 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_profile(sqlite3 *,void (* xProfile)(void *,const char *,sqlite3_uint64),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426299"></a>

## sqlite3_trace_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3022 · prototype

```
SQLITE_API int sqlite3_trace_v2(sqlite3 *,unsigned uMask,int (* xCallback)(unsigned,void *,void *,void *),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: SQL Trace Hook
* METHOD: sqlite3
*
* ^The sqlite3_trace_v2(D,M,X,P) interface registers a trace callback
* function X against [database connection] D, using property mask M
* and context pointer P.  ^If the X callback is
* NULL or if the M mask is zero, then tracing is disabled.  The
* M argument should be the bitwise OR-ed combination of
* zero or more [SQLITE_TRACE] constants.
*
* ^Each call to either sqlite3_trace() or sqlite3_trace_v2() overrides 
* (cancels) any prior calls to sqlite3_trace() or sqlite3_trace_v2().
*
* ^The X callback is invoked whenever any of the events identified by 
* mask M occur.  ^The integer return value from the callback is currently
* ignored, though this may change in future releases.  Callback
* implementations should return zero to ensure future compatibility.
*
* ^A trace callback is invoked with four arguments: callback(T,C,P,X).
* ^The T argument is one of the [SQLITE_TRACE]
* constants to indicate why the callback was invoked.
* ^The C argument is a copy of the context pointer.
* The P and X arguments are pointers whose meanings depend on T.
*
* The sqlite3_trace_v2() interface is intended to replace the legacy
* interfaces [sqlite3_trace()] and [sqlite3_profile()], both of which
* are deprecated.
```

<a id="sym-426300"></a>

## sqlite3_progress_handler

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3061 · prototype

```
SQLITE_API void sqlite3_progress_handler(sqlite3 *,int,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Query Progress Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_progress_handler(D,N,X,P) interface causes the callback
* function X to be invoked periodically during long running calls to
* [sqlite3_exec()], [sqlite3_step()] and [sqlite3_get_table()] for
* database connection D.  An example use for this
* interface is to keep a GUI updated during a large query.
*
* ^The parameter P is passed through as the only parameter to the 
* callback function X.  ^The parameter N is the approximate number of 
* [virtual machine instructions] that are evaluated between successive
* invocations of the callback X.  ^If N is less than one then the progress
* handler is disabled.
*
* ^Only a single progress handler may be defined at one time per
* [database connection]; setting a new progress handler cancels the
* old one.  ^Setting parameter X to NULL disables the progress handler.
* ^The progress handler is also disabled by setting N to a value less
* than 1.
*
* ^If the progress callback returns non-zero, the operation is
* interrupted.  This feature can be used to implement a
* "Cancel" button on a GUI progress dialog box.
*
* The progress handler callback must not do anything that will modify
* the database connection that invoked the progress handler.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
```

<a id="sym-426301"></a>

## sqlite3_open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3290 · prototype

```
SQLITE_API int sqlite3_open(const char * filename,sqlite3 ** ppDb)
```

Комментарий исходника

```
** </dl>
**
** If the 3rd parameter to sqlite3_open_v2() is not one of the
** combinations shown above optionally combined with other
** [SQLITE_OPEN_READONLY | SQLITE_OPEN_* bits]
** then the behavior is undefined.
**
** ^If the [SQLITE_OPEN_NOMUTEX] flag is set, then the database connection
** opens in the multi-thread [threading mode] as long as the single-thread
** mode has not been set at compile-time or start-time.  ^If the
** [SQLITE_OPEN_FULLMUTEX] flag is set then the database connection opens
** in the serialized [threading mode] unless single-thread was
** previously selected at compile-time or start-time.
** ^The [SQLITE_OPEN_SHAREDCACHE] flag causes the database connection to be
** eligible to use [shared cache mode], regardless of whether or not shared
** cache is enabled using [sqlite3_enable_shared_cache()].  ^The
** [SQLITE_OPEN_PRIVATECACHE] flag causes the database connection to not
** participate in [shared cache mode] even if it is enabled.
**
** ^The fourth parameter to sqlite3_open_v2() is the name of the
** [sqlite3_vfs] object that defines the operating system interface that
** the new database connection should use.  ^If the fourth parameter is
** a NULL pointer then the default [sqlite3_vfs] object is used.
**
** ^If the filename is ":memory:", then a private, temporary in-memory database
** is created for the connection.  ^This in-memory database will vanish when
** the database connection is closed.  Future versions of SQLite might
** make use of additional special filenames that begin with the ":" character.
** It is recommended that when a database filename actually does begin with
** a ":" character you should prefix the filename with a pathname such as
** "./" to avoid ambiguity.
**
** ^If the filename is an empty string, then a private, temporary
** on-disk database will be created.  ^This private database will be
** automatically deleted as soon as the database connection is closed.
**
** [[URI filenames in sqlite3_open()]] <h3>URI Filenames</h3>
**
** ^If [URI filename] interpretation is enabled, and the filename argument
** begins with "file:", then the filename is interpreted as a URI. ^URI
** filename interpretation is enabled if the [SQLITE_OPEN_URI] flag is
** set in the third argument to sqlite3_open_v2(), or if it has
** been enabled globally using the [SQLITE_CONFIG_URI] option with the
** [sqlite3_config()] method or by the [SQLITE_USE_URI] compile-time option.
** URI filename interpretation is turned off
** by default, but future releases of SQLite might enable URI filename
** interpretation by default.  See "[URI filenames]" for additional
** information.
**
** URI filenames are parsed according to RFC 3986. ^If the URI contains an
** authority, then it must be either an empty string or the string
** "localhost". ^If the authority is not an empty string or "localhost", an
** error is returned to the caller. ^The fragment component of a URI, if
** present, is ignored.
**
** ^SQLite uses the path component of the URI as the name of the disk file
** which contains the database. ^If the path begins with a '/' character,
** then it is interpreted as an absolute path. ^If the path does not begin
** with a '/' (meaning that the authority section is omitted from the URI)
** then the path is interpreted as a relative path.
** ^(On windows, the first component of an absolute path
** is a drive specification (e.g. "C:").)^
**
** [[core URI query parameters]]
** The query component of a URI may contain parameters that are interpreted
** either by SQLite itself, or by a [VFS | custom VFS implementation].
** SQLite and its built-in [VFSes] interpret the
** following query parameters:
**
** <ul>
**   <li> <b>vfs</b>: ^The "vfs" parameter may be used to specify the name of
**     a VFS object that provides the operating system interface that should
**     be used to access the database file on disk. ^If this option is set to
**     an empty string the default VFS object is used. ^Specifying an unknown
**     VFS is an error. ^If sqlite3_open_v2() is used and the vfs option is
**     present, then the VFS specified by the option takes precedence over
**     the value passed as the fourth parameter to sqlite3_open_v2().
**
**   <li> <b>mode</b>: ^(The mode parameter may be set to either "ro", "rw",
**     "rwc", or "memory". Attempting to set it to any other value is
**     an error)^.
**     ^If "ro" is specified, then the database is opened for read-only
**     access, just as if the [SQLITE_OPEN_READONLY] flag had been set in the
**     third argument to sqlite3_open_v2(). ^If the mode option is set to
**     "rw", then the database is opened for read-write (but not create)
**     access, as if SQLITE_OPEN_READWRITE (but not SQLITE_OPEN_CREATE) had
**     been set. ^Value "rwc" is equivalent to setting both
**     SQLITE_OPEN_READWRITE and SQLITE_OPEN_CREATE.  ^If the mode option is
**     set to "memory" then a pure [in-memory database] that never reads
**     or writes from disk is used. ^It is an error to specify a value for
**     the mode parameter that is less restrictive than that specified by
**     the flags passed in the third parameter to sqlite3_open_v2().
**
**   <li> <b>cache</b>: ^The cache parameter may be set to either "shared" or
**     "private". ^Setting it to "shared" is equivalent to setting the
**     SQLITE_OPEN_SHAREDCACHE bit in the flags argument passed to
**     sqlite3_open_v2(). ^Setting the cache parameter to "private" is
**     equivalent to setting the SQLITE_OPEN_PRIVATECACHE bit.
**     ^If sqlite3_open_v2() is used and the "cache" parameter is present in
**     a URI filename, its value overrides any behavior requested by setting
**     SQLITE_OPEN_PRIVATECACHE or SQLITE_OPEN_SHAREDCACHE flag.
**
**  <li> <b>psow</b>: ^The psow parameter indicates whether or not the
**     [powersafe overwrite] property does or does not apply to the
**     storage media on which the database file resides.
**
**  <li> <b>nolock</b>: ^The nolock parameter is a boolean query parameter
**     which if set disables file locking in rollback journal modes.  This
**     is useful for accessing a database on a filesystem that does not
**     support locking.  Caution:  Database corruption might result if two
**     or more processes write to the same database and any one of those
**     processes uses nolock=1.
**
**  <li> <b>immutable</b>: ^The immutable parameter is a boolean query
**     parameter that indicates that the database file is stored on
**     read-only media.  ^When immutable is set, SQLite assumes that the
**     database file cannot be changed, even by a process with higher
**     privilege, and so the database is opened read-only and all locking
**     and change detection is disabled.  Caution: Setting the immutable
**     property on a database file that does in fact change can result
**     in incorrect query results and/or [SQLITE_CORRUPT] errors.
**     See also: [SQLITE_IOCAP_IMMUTABLE].
**
** </ul>
**
** ^Specifying an unknown parameter in the query component of a URI is not an
** error.  Future versions of SQLite might understand additional query
** parameters.  See "[query parameters with special meaning to SQLite]" for
** additional information.
**
** [[URI filename examples]] <h3>URI filename examples</h3>
**
** <table border="1" align=center cellpadding=5>
** <tr><th> URI filenames <th> Results
** <tr><td> file:data.db <td>
**          Open the file "data.db" in the current directory.
** <tr><td> file:/home/fred/data.db<br>
**          file:///home/fred/data.db <br>
**          file://localhost/home/fred/data.db <br> <td>
**          Open the database file "/home/fred/data.db".
** <tr><td> file://darkstar/home/fred/data.db <td>
**          An error. "darkstar" is not a recognized authority.
** <tr><td style="white-space:nowrap">
**          file:///C:/Documents%20and%20Settings/fred/Desktop/data.db
**     <td> Windows only: Open the file "data.db" on fred's desktop on drive
**          C:. Note that the %20 escaping in this example is not strictly
**          necessary - space characters can be used literally
**          in URI filenames.
** <tr><td> file:data.db?mode=ro&cache=private <td>
**          Open file "data.db" in the current directory for read-only access.
**          Regardless of whether or not shared-cache mode is enabled by
**          default, use a private cache.
** <tr><td> file:/home/fred/data.db?vfs=unix-dotfile <td>
**          Open file "/home/fred/data.db". Use the special VFS "unix-dotfile"
**          that uses dot-files in place of posix advisory locking.
** <tr><td> file:data.db?mode=readonly <td>
**          An error. "readonly" is not a valid option for the "mode" parameter.
** </table>
**
** ^URI hexadecimal escape sequences (%HH) are supported within the path and
** query components of a URI. A hexadecimal escape sequence consists of a
** percent sign - "%" - followed by exactly two hexadecimal digits
** specifying an octet value. ^Before the path or query components of a
** URI filename are interpreted, they are encoded using UTF-8 and all
** hexadecimal escape sequences replaced by a single byte containing the
** corresponding octet. If this process generates an invalid UTF-8 encoding,
** the results are undefined.
**
** <b>Note to Windows users:</b>  The encoding used for the filename argument
** of sqlite3_open() and sqlite3_open_v2() must be UTF-8, not whatever
** codepage is currently defined.  Filenames containing international
** characters must be converted to UTF-8 prior to passing them into
** sqlite3_open() or sqlite3_open_v2().
**
** <b>Note to Windows Runtime users:</b>  The temporary directory must be set
** prior to calling sqlite3_open() or sqlite3_open_v2().  Otherwise, various
** features that require the use of temporary files may fail.
**
** See also: [sqlite3_temp_directory]
*/
```

<a id="sym-426302"></a>

## sqlite3_open16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3294 · prototype

```
SQLITE_API int sqlite3_open16(const void * filename,sqlite3 ** ppDb)
```

Реализация для этой записи пока не установлена.

<a id="sym-426303"></a>

## sqlite3_open_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3298 · prototype

```
SQLITE_API int sqlite3_open_v2(const char * filename,sqlite3 ** ppDb,int flags,const char * zVfs)
```

Реализация для этой записи пока не установлена.

<a id="sym-426304"></a>

## sqlite3_uri_parameter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3344 · prototype

```
SQLITE_API const char * sqlite3_uri_parameter(const char * zFilename,const char * zParam)
```

Комментарий исходника

```
* CAPI3REF: Obtain Values For URI Parameters
*
* These are utility routines, useful to VFS implementations, that check
* to see if a database file was a URI that contained a specific query 
* parameter, and if so obtains the value of that query parameter.
*
* If F is the database filename pointer passed into the xOpen() method of 
* a VFS implementation when the flags parameter to xOpen() has one or 
* more of the [SQLITE_OPEN_URI] or [SQLITE_OPEN_MAIN_DB] bits set and
* P is the name of the query parameter, then
* sqlite3_uri_parameter(F,P) returns the value of the P
* parameter if it exists or a NULL pointer if P does not appear as a 
* query parameter on F.  If P is a query parameter of F
* has no explicit value, then sqlite3_uri_parameter(F,P) returns
* a pointer to an empty string.
*
* The sqlite3_uri_boolean(F,P,B) routine assumes that P is a boolean
* parameter and returns true (1) or false (0) according to the value
* of P.  The sqlite3_uri_boolean(F,P,B) routine returns true (1) if the
* value of query parameter P is one of "yes", "true", or "on" in any
* case or if the value begins with a non-zero number.  The 
* sqlite3_uri_boolean(F,P,B) routines returns false (0) if the value of
* query parameter P is one of "no", "false", or "off" in any case or
* if the value begins with a numeric zero.  If P is not a query
* parameter on F or if the value of P is does not match any of the
* above, then sqlite3_uri_boolean(F,P,B) returns (B!=0).
*
* The sqlite3_uri_int64(F,P,D) routine converts the value of P into a
* 64-bit signed integer and returns that integer, or D if P does not
* exist.  If the value of P is something other than an integer, then
* zero is returned.
* 
* If F is a NULL pointer, then sqlite3_uri_parameter(F,P) returns NULL and
* sqlite3_uri_boolean(F,P,B) returns B.  If F is not a NULL pointer and
* is not a database file pathname pointer that SQLite passed into the xOpen
* VFS method, then the behavior of this routine is undefined and probably
* undesirable.
```

<a id="sym-426305"></a>

## sqlite3_uri_boolean

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3345 · prototype

```
SQLITE_API int sqlite3_uri_boolean(const char * zFile,const char * zParam,int bDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-426306"></a>

## sqlite3_uri_int64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3346 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_uri_int64(const char *,const char *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-426307"></a>

## sqlite3_errcode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3390 · prototype

```
SQLITE_API int sqlite3_errcode(sqlite3 * db)
```

Комментарий исходника

```
* CAPI3REF: Error Codes And Messages
* METHOD: sqlite3
*
* ^If the most recent sqlite3_* API call associated with 
* [database connection] D failed, then the sqlite3_errcode(D) interface
* returns the numeric [result code] or [extended result code] for that
* API call.
* If the most recent API call was successful,
* then the return value from sqlite3_errcode() is undefined.
* ^The sqlite3_extended_errcode()
* interface is the same except that it always returns the 
* [extended result code] even when extended result codes are
* disabled.
*
* ^The sqlite3_errmsg() and sqlite3_errmsg16() return English-language
* text that describes the error, as either UTF-8 or UTF-16 respectively.
* ^(Memory to hold the error message string is managed internally.
* The application does not need to worry about freeing the result.
* However, the error string might be overwritten or deallocated by
* subsequent calls to other SQLite interface functions.)^
*
* ^The sqlite3_errstr() interface returns the English-language text
* that describes the [result code], as UTF-8.
* ^(Memory to hold the error message string is managed internally
* and must not be freed by the application)^.
*
* When the serialized [threading mode] is in use, it might be the
* case that a second error occurs on a separate thread in between
* the time of the first error and the call to these interfaces.
* When that happens, the second error will be reported since these
* interfaces always report the most recent result.  To avoid
* this, each thread can obtain exclusive use of the [database connection] D
* by invoking [sqlite3_mutex_enter]([sqlite3_db_mutex](D)) before beginning
* to use D and invoking [sqlite3_mutex_leave]([sqlite3_db_mutex](D)) after
* all calls to the interfaces listed here are completed.
*
* If an interface fails with SQLITE_MISUSE, that means the interface
* was invoked incorrectly by the application.  In that case, the
* error code and message may or may not be set.
```

<a id="sym-426308"></a>

## sqlite3_extended_errcode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3391 · prototype

```
SQLITE_API int sqlite3_extended_errcode(sqlite3 * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-426309"></a>

## sqlite3_errmsg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3392 · prototype

```
SQLITE_API const char * sqlite3_errmsg(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426310"></a>

## sqlite3_errmsg16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3393 · prototype

```
SQLITE_API const void * sqlite3_errmsg16(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426311"></a>

## sqlite3_errstr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3394 · prototype

```
SQLITE_API const char * sqlite3_errstr(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426312"></a>

## sqlite3_limit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3462 · prototype

```
SQLITE_API int sqlite3_limit(sqlite3 *,int id,int newVal)
```

Комментарий исходника

```
* CAPI3REF: Run-time Limits
* METHOD: sqlite3
*
* ^(This interface allows the size of various constructs to be limited
* on a connection by connection basis.  The first parameter is the
* [database connection] whose limit is to be set or queried.  The
* second parameter is one of the [limit categories] that define a
* class of constructs to be size limited.  The third parameter is the
* new limit for that construct.)^
*
* ^If the new limit is a negative number, the limit is unchanged.
* ^(For each limit category SQLITE_LIMIT_<i>NAME</i> there is a 
* [limits | hard upper bound]
* set at compile-time by a C preprocessor macro called
* [limits | SQLITE_MAX_<i>NAME</i>].
* (The "_LIMIT_" in the name is changed to "_MAX_".))^
* ^Attempts to increase a limit above its hard upper bound are
* silently truncated to the hard upper bound.
*
* ^Regardless of whether or not the limit was changed, the 
* [sqlite3_limit()] interface returns the prior value of the limit.
* ^Hence, to find the current value of a limit without changing it,
* simply invoke this interface with the third parameter set to -1.
*
* Run-time limits are intended for use in applications that manage
* both their own internal database and also databases that are controlled
* by untrusted external sources.  An example application might be a
* web browser that has its own databases for storing history and
* separate databases controlled by JavaScript applications downloaded
* off the Internet.  The internal databases can be given the
* large, default limits.  Databases managed by external sources can
* be given much smaller limits designed to prevent a denial of service
* attack.  Developers might also want to use the [sqlite3_set_authorizer()]
* interface to further control untrusted SQL.  The size of the database
* created by an untrusted script can be contained using the
* [max_page_count] [PRAGMA].
*
* New run-time limit categories may be added in future releases.
```

<a id="sym-426313"></a>

## sqlite3_prepare

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3657 · prototype

```
SQLITE_API int sqlite3_prepare(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Комментарий исходника

```
* CAPI3REF: Compiling An SQL Statement
* KEYWORDS: {SQL statement compiler}
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_stmt
*
* To execute an SQL statement, it must first be compiled into a byte-code
* program using one of these routines.  Or, in other words, these routines
* are constructors for the [prepared statement] object.
*
* The preferred routine to use is [sqlite3_prepare_v2()].  The
* [sqlite3_prepare()] interface is legacy and should be avoided.
* [sqlite3_prepare_v3()] has an extra "prepFlags" option that is used
* for special purposes.
*
* The use of the UTF-8 interfaces is preferred, as SQLite currently
* does all parsing using UTF-8.  The UTF-16 interfaces are provided
* as a convenience.  The UTF-16 interfaces work by converting the
* input text into UTF-8, then invoking the corresponding UTF-8 interface.
*
* The first argument, "db", is a [database connection] obtained from a
* prior successful call to [sqlite3_open()], [sqlite3_open_v2()] or
* [sqlite3_open16()].  The database connection must not have been closed.
*
* The second argument, "zSql", is the statement to be compiled, encoded
* as either UTF-8 or UTF-16.  The sqlite3_prepare(), sqlite3_prepare_v2(),
* and sqlite3_prepare_v3()
* interfaces use UTF-8, and sqlite3_prepare16(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() use UTF-16.
*
* ^If the nByte argument is negative, then zSql is read up to the
* first zero terminator. ^If nByte is positive, then it is the
* number of bytes read from zSql.  ^If nByte is zero, then no prepared
* statement is generated.
* If the caller knows that the supplied string is nul-terminated, then
* there is a small performance advantage to passing an nByte parameter that
* is the number of bytes in the input string <i>including</i>
* the nul-terminator.
*
* ^If pzTail is not NULL then *pzTail is made to point to the first byte
* past the end of the first SQL statement in zSql.  These routines only
* compile the first statement in zSql, so *pzTail is left pointing to
* what remains uncompiled.
*
* ^*ppStmt is left pointing to a compiled [prepared statement] that can be
* executed using [sqlite3_step()].  ^If there is an error, *ppStmt is set
* to NULL.  ^If the input text contains no SQL (if the input is an empty
* string or a comment) then *ppStmt is set to NULL.
* The calling procedure is responsible for deleting the compiled
* SQL statement using [sqlite3_finalize()] after it has finished with it.
* ppStmt may not be NULL.
*
* ^On success, the sqlite3_prepare() family of routines return [SQLITE_OK];
* otherwise an [error code] is returned.
*
* The sqlite3_prepare_v2(), sqlite3_prepare_v3(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() interfaces are recommended for all new programs.
* The older interfaces (sqlite3_prepare() and sqlite3_prepare16())
* are retained for backwards compatibility, but their use is discouraged.
* ^In the "vX" interfaces, the prepared statement
* that is returned (the [sqlite3_stmt] object) contains a copy of the
* original SQL text. This causes the [sqlite3_step()] interface to
* behave differently in three ways:
*
* <ol>
* <li>
* ^If the database schema changes, instead of returning [SQLITE_SCHEMA] as it
* always used to do, [sqlite3_step()] will automatically recompile the SQL
* statement and try to run it again. As many as [SQLITE_MAX_SCHEMA_RETRY]
* retries will occur before sqlite3_step() gives up and returns an error.
* </li>
*
* <li>
* ^When an error occurs, [sqlite3_step()] will return one of the detailed
* [error codes] or [extended error codes].  ^The legacy behavior was that
* [sqlite3_step()] would only return a generic [SQLITE_ERROR] result code
* and the application would have to make a second call to [sqlite3_reset()]
* in order to find the underlying cause of the problem. With the "v2" prepare
* interfaces, the underlying reason for the error is returned immediately.
* </li>
*
* <li>
* ^If the specific value bound to [parameter | host parameter] in the 
* WHERE clause might influence the choice of query plan for a statement,
* then the statement will be automatically recompiled, as if there had been 
* a schema change, on the first  [sqlite3_step()] call following any change
* to the [sqlite3_bind_text | bindings] of that [parameter]. 
* ^The specific value of WHERE-clause [parameter] might influence the 
* choice of query plan if the parameter is the left-hand side of a [LIKE]
* or [GLOB] operator or if the parameter is compared to an indexed column
* and the [SQLITE_ENABLE_STAT3] compile-time option is enabled.
* </li>
* </ol>
*
* <p>^sqlite3_prepare_v3() differs from sqlite3_prepare_v2() only in having
* the extra prepFlags parameter, which is a bit array consisting of zero or
* more of the [SQLITE_PREPARE_PERSISTENT|SQLITE_PREPARE_*] flags.  ^The
* sqlite3_prepare_v2() interface works exactly the same as
* sqlite3_prepare_v3() with a zero prepFlags parameter.
```

<a id="sym-426314"></a>

## sqlite3_prepare_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3664 · prototype

```
SQLITE_API int sqlite3_prepare_v2(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-426315"></a>

## sqlite3_prepare_v3

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3671 · prototype

```
SQLITE_API int sqlite3_prepare_v3(sqlite3 * db,const char * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-426316"></a>

## sqlite3_prepare16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3679 · prototype

```
SQLITE_API int sqlite3_prepare16(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-426317"></a>

## sqlite3_prepare16_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3686 · prototype

```
SQLITE_API int sqlite3_prepare16_v2(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-426318"></a>

## sqlite3_prepare16_v3

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3693 · prototype

```
SQLITE_API int sqlite3_prepare16_v3(sqlite3 * db,const void * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-426319"></a>

## sqlite3_sql

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3734 · prototype

```
SQLITE_API const char * sqlite3_sql(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Retrieving Statement SQL
* METHOD: sqlite3_stmt
*
* ^The sqlite3_sql(P) interface returns a pointer to a copy of the UTF-8
* SQL text used to create [prepared statement] P if P was
* created by [sqlite3_prepare_v2()], [sqlite3_prepare_v3()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
* ^The sqlite3_expanded_sql(P) interface returns a pointer to a UTF-8
* string containing the SQL text of prepared statement P with
* [bound parameters] expanded.
*
* ^(For example, if a prepared statement is created using the SQL
* text "SELECT $abc,:xyz" and if parameter $abc is bound to integer 2345
* and parameter :xyz is unbound, then sqlite3_sql() will return
* the original string, "SELECT $abc,:xyz" but sqlite3_expanded_sql()
* will return "SELECT 2345,NULL".)^
*
* ^The sqlite3_expanded_sql() interface returns NULL if insufficient memory
* is available to hold the result, or if the result would exceed the
* the maximum string length determined by the [SQLITE_LIMIT_LENGTH].
*
* ^The [SQLITE_TRACE_SIZE_LIMIT] compile-time option limits the size of
* bound parameter expansions.  ^The [SQLITE_OMIT_TRACE] compile-time
* option causes sqlite3_expanded_sql() to always return NULL.
*
* ^The string returned by sqlite3_sql(P) is managed by SQLite and is
* automatically freed when the prepared statement is finalized.
* ^The string returned by sqlite3_expanded_sql(P), on the other hand,
* is obtained from [sqlite3_malloc()] and must be free by the application
* by passing it to [sqlite3_free()].
```

<a id="sym-426320"></a>

## sqlite3_expanded_sql

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3735 · prototype

```
SQLITE_API char * sqlite3_expanded_sql(sqlite3_stmt * pStmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-426321"></a>

## sqlite3_stmt_readonly

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3771 · prototype

```
SQLITE_API int sqlite3_stmt_readonly(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Writes The Database
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_readonly(X) interface returns true (non-zero) if
* and only if the [prepared statement] X makes no direct changes to
* the content of the database file.
*
* Note that [application-defined SQL functions] or
* [virtual tables] might change the database indirectly as a side effect.  
* ^(For example, if an application defines a function "eval()" that 
* calls [sqlite3_exec()], then the following SQL statement would
* change the database file through side-effects:
*
* <blockquote><pre>
*    SELECT eval('DELETE FROM t1') FROM t2;
* </pre></blockquote>
*
* But because the [SELECT] statement does not change the database file
* directly, sqlite3_stmt_readonly() would still return true.)^
*
* ^Transaction control statements such as [BEGIN], [COMMIT], [ROLLBACK],
* [SAVEPOINT], and [RELEASE] cause sqlite3_stmt_readonly() to return true,
* since the statements themselves do not actually modify the database but
* rather they control the timing of when other statements modify the 
* database.  ^The [ATTACH] and [DETACH] statements also cause
* sqlite3_stmt_readonly() to return true since, while those statements
* change the configuration of a database connection, they do not make 
* changes to the content of the database files on disk.
* ^The sqlite3_stmt_readonly() interface returns true for [BEGIN] since
* [BEGIN] merely sets internal flags, but the [BEGIN|BEGIN IMMEDIATE] and
* [BEGIN|BEGIN EXCLUSIVE] commands do touch the database and so
* sqlite3_stmt_readonly() returns false for those commands.
```

<a id="sym-426322"></a>

## sqlite3_stmt_busy

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3792 · prototype

```
SQLITE_API int sqlite3_stmt_busy(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Determine If A Prepared Statement Has Been Reset
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_busy(S) interface returns true (non-zero) if the
* [prepared statement] S has been stepped at least once using 
* [sqlite3_step(S)] but has neither run to completion (returned
* [SQLITE_DONE] from [sqlite3_step(S)]) nor
* been reset using [sqlite3_reset(S)].  ^The sqlite3_stmt_busy(S)
* interface returns false if S is a NULL pointer.  If S is not a 
* NULL pointer and is not a pointer to a valid [prepared statement]
* object, then the behavior is undefined and probably undesirable.
*
* This interface can be used in combination [sqlite3_next_stmt()]
* to locate all prepared statements associated with a database 
* connection that are in need of being reset.  This can be used,
* for example, in diagnostic routines to search for prepared 
* statements that are holding a transaction open.
```

<a id="sym-426323"></a>

## sqlite3_bind_blob

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3966 · prototype

```
SQLITE_API int sqlite3_bind_blob(sqlite3_stmt *,int,const void *,int n,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Binding Values To Prepared Statements
* KEYWORDS: {host parameter} {host parameters} {host parameter name}
* KEYWORDS: {SQL parameter} {SQL parameters} {parameter binding}
* METHOD: sqlite3_stmt
*
* ^(In the SQL statement text input to [sqlite3_prepare_v2()] and its variants,
* literals may be replaced by a [parameter] that matches one of following
* templates:
*
* <ul>
* <li>  ?
* <li>  ?NNN
* <li>  :VVV
* <li>  @VVV
* <li>  $VVV
* </ul>
*
* In the templates above, NNN represents an integer literal,
* and VVV represents an alphanumeric identifier.)^  ^The values of these
* parameters (also called "host parameter names" or "SQL parameters")
* can be set using the sqlite3_bind_*() routines defined here.
*
* ^The first argument to the sqlite3_bind_*() routines is always
* a pointer to the [sqlite3_stmt] object returned from
* [sqlite3_prepare_v2()] or its variants.
*
* ^The second argument is the index of the SQL parameter to be set.
* ^The leftmost SQL parameter has an index of 1.  ^When the same named
* SQL parameter is used more than once, second and subsequent
* occurrences have the same index as the first occurrence.
* ^The index for named parameters can be looked up using the
* [sqlite3_bind_parameter_index()] API if desired.  ^The index
* for "?NNN" parameters is the value of NNN.
* ^The NNN value must be between 1 and the [sqlite3_limit()]
* parameter [SQLITE_LIMIT_VARIABLE_NUMBER] (default value: 999).
*
* ^The third argument is the value to bind to the parameter.
* ^If the third parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* or sqlite3_bind_blob() is a NULL pointer then the fourth parameter
* is ignored and the end result is the same as sqlite3_bind_null().
*
* ^(In those routines that have a fourth argument, its value is the
* number of bytes in the parameter.  To be clear: the value is the
* number of <u>bytes</u> in the value, not the number of characters.)^
* ^If the fourth parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* is negative, then the length of the string is
* the number of bytes up to the first zero terminator.
* If the fourth parameter to sqlite3_bind_blob() is negative, then
* the behavior is undefined.
* If a non-negative fourth parameter is provided to sqlite3_bind_text()
* or sqlite3_bind_text16() or sqlite3_bind_text64() then
* that parameter must be the byte offset
* where the NUL terminator would occur assuming the string were NUL
* terminated.  If any NUL characters occur at byte offsets less than 
* the value of the fourth parameter then the resulting string value will
* contain embedded NULs.  The result of expressions involving strings
* with embedded NULs is undefined.
*
* ^The fifth argument to the BLOB and string binding interfaces
* is a destructor used to dispose of the BLOB or
* string after SQLite has finished with it.  ^The destructor is called
* to dispose of the BLOB or string even if the call to bind API fails.
* ^If the fifth argument is
* the special value [SQLITE_STATIC], then SQLite assumes that the
* information is in static, unmanaged space and does not need to be freed.
* ^If the fifth argument has the value [SQLITE_TRANSIENT], then
* SQLite makes its own private copy of the data immediately, before
* the sqlite3_bind_*() routine returns.
*
* ^The sixth argument to sqlite3_bind_text64() must be one of
* [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE]
* to specify the encoding of the text in the third parameter.  If
* the sixth argument to sqlite3_bind_text64() is not one of the
* allowed values shown above, or if the text encoding is different
* from the encoding specified by the sixth parameter, then the behavior
* is undefined.
*
* ^The sqlite3_bind_zeroblob() routine binds a BLOB of length N that
* is filled with zeroes.  ^A zeroblob uses a fixed amount of memory
* (just an integer to hold its size) while it is being processed.
* Zeroblobs are intended to serve as placeholders for BLOBs whose
* content is later written using
* [sqlite3_blob_open | incremental BLOB I/O] routines.
* ^A negative value for the zeroblob results in a zero-length BLOB.
*
* ^The sqlite3_bind_pointer(S,I,P,T,D) routine causes the I-th parameter in
* [prepared statement] S to have an SQL value of NULL, but to also be
* associated with the pointer P of type T.  ^D is either a NULL pointer or
* a pointer to a destructor function for P. ^SQLite will invoke the
* destructor D with a single argument of P when it is finished using
* P.  The T parameter should be a static string, preferably a string
* literal. The sqlite3_bind_pointer() routine is part of the
* [pointer passing interface] added for SQLite 3.20.0.
*
* ^If any of the sqlite3_bind_*() routines are called with a NULL pointer
* for the [prepared statement] or with a prepared statement for which
* [sqlite3_step()] has been called more recently than [sqlite3_reset()],
* then the call will return [SQLITE_MISUSE].  If any sqlite3_bind_()
* routine is passed a [prepared statement] that has been finalized, the
* result is undefined and probably harmful.
*
* ^Bindings are not cleared by the [sqlite3_reset()] routine.
* ^Unbound parameters are interpreted as NULL.
*
* ^The sqlite3_bind_* routines return [SQLITE_OK] on success or an
* [error code] if anything goes wrong.
* ^[SQLITE_TOOBIG] might be returned if the size of a string or BLOB
* exceeds limits imposed by [sqlite3_limit]([SQLITE_LIMIT_LENGTH]) or
* [SQLITE_MAX_LENGTH].
* ^[SQLITE_RANGE] is returned if the parameter
* index is out of range.  ^[SQLITE_NOMEM] is returned if malloc() fails.
*
* See also: [sqlite3_bind_parameter_count()],
* [sqlite3_bind_parameter_name()], and [sqlite3_bind_parameter_index()].
```

<a id="sym-426324"></a>

## sqlite3_bind_blob64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3967 · prototype

```
SQLITE_API int sqlite3_bind_blob64(sqlite3_stmt *,int,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426325"></a>

## sqlite3_bind_double

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3969 · prototype

```
SQLITE_API int sqlite3_bind_double(sqlite3_stmt *,int,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-426326"></a>

## sqlite3_bind_int

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3970 · prototype

```
SQLITE_API int sqlite3_bind_int(sqlite3_stmt *,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426327"></a>

## sqlite3_bind_int64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3971 · prototype

```
SQLITE_API int sqlite3_bind_int64(sqlite3_stmt *,int,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-426328"></a>

## sqlite3_bind_null

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3972 · prototype

```
SQLITE_API int sqlite3_bind_null(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426329"></a>

## sqlite3_bind_text

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3973 · prototype

```
SQLITE_API int sqlite3_bind_text(sqlite3_stmt *,int,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426330"></a>

## sqlite3_bind_text16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3974 · prototype

```
SQLITE_API int sqlite3_bind_text16(sqlite3_stmt *,int,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426331"></a>

## sqlite3_bind_text64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3975 · prototype

```
SQLITE_API int sqlite3_bind_text64(sqlite3_stmt *,int,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-426332"></a>

## sqlite3_bind_value

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3977 · prototype

```
SQLITE_API int sqlite3_bind_value(sqlite3_stmt *,int,const sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426333"></a>

## sqlite3_bind_pointer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3978 · prototype

```
SQLITE_API int sqlite3_bind_pointer(sqlite3_stmt *,int,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426334"></a>

## sqlite3_bind_zeroblob

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3979 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob(sqlite3_stmt *,int,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-426335"></a>

## sqlite3_bind_zeroblob64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 3980 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob64(sqlite3_stmt *,int,sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-426336"></a>

## sqlite3_bind_parameter_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4001 · prototype

```
SQLITE_API int sqlite3_bind_parameter_count(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Number Of SQL Parameters
* METHOD: sqlite3_stmt
*
* ^This routine can be used to find the number of [SQL parameters]
* in a [prepared statement].  SQL parameters are tokens of the
* form "?", "?NNN", ":AAA", "$AAA", or "@AAA" that serve as
* placeholders for values that are [sqlite3_bind_blob | bound]
* to the parameters at a later time.
*
* ^(This routine actually returns the index of the largest (rightmost)
* parameter. For all forms except ?NNN, this will correspond to the
* number of unique parameters.  If parameters of the ?NNN form are used,
* there may be gaps in the list.)^
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_name()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-426337"></a>

## sqlite3_bind_parameter_name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4029 · prototype

```
SQLITE_API const char * sqlite3_bind_parameter_name(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Name Of A Host Parameter
* METHOD: sqlite3_stmt
*
* ^The sqlite3_bind_parameter_name(P,N) interface returns
* the name of the N-th [SQL parameter] in the [prepared statement] P.
* ^(SQL parameters of the form "?NNN" or ":AAA" or "@AAA" or "$AAA"
* have a name which is the string "?NNN" or ":AAA" or "@AAA" or "$AAA"
* respectively.
* In other words, the initial ":" or "$" or "@" or "?"
* is included as part of the name.)^
* ^Parameters of the form "?" without a following integer have no name
* and are referred to as "nameless" or "anonymous parameters".
*
* ^The first host parameter has an index of 1, not 0.
*
* ^If the value N is out of range or if the N-th parameter is
* nameless, then NULL is returned.  ^The returned string is
* always in UTF-8 encoding even if the named parameter was
* originally specified as UTF-16 in [sqlite3_prepare16()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-426338"></a>

## sqlite3_bind_parameter_index

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4047 · prototype

```
SQLITE_API int sqlite3_bind_parameter_index(sqlite3_stmt *,const char * zName)
```

Комментарий исходника

```
* CAPI3REF: Index Of A Parameter With A Given Name
* METHOD: sqlite3_stmt
*
* ^Return the index of an SQL parameter given its name.  ^The
* index value returned is suitable for use as the second
* parameter to [sqlite3_bind_blob|sqlite3_bind()].  ^A zero
* is returned if no matching parameter is found.  ^The parameter
* name must be given in UTF-8 even if the original statement
* was prepared from UTF-16 text using [sqlite3_prepare16_v2()] or
* [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_name()].
```

<a id="sym-426339"></a>

## sqlite3_clear_bindings

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4057 · prototype

```
SQLITE_API int sqlite3_clear_bindings(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Reset All Bindings On A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^Contrary to the intuition of many, [sqlite3_reset()] does not reset
* the [sqlite3_bind_blob | bindings] on a [prepared statement].
* ^Use this routine to reset all host parameters to NULL.
```

<a id="sym-426340"></a>

## sqlite3_column_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4073 · prototype

```
SQLITE_API int sqlite3_column_count(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Number Of Columns In A Result Set
* METHOD: sqlite3_stmt
*
* ^Return the number of columns in the result set returned by the
* [prepared statement]. ^If this routine returns 0, that means the 
* [prepared statement] returns no data (for example an [UPDATE]).
* ^However, just because this routine returns a positive number does not
* mean that one or more rows of data will be returned.  ^A SELECT statement
* will always have a positive sqlite3_column_count() but depending on the
* WHERE clause constraints and the table content, it might return no rows.
*
* See also: [sqlite3_data_count()]
```

<a id="sym-426341"></a>

## sqlite3_column_name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4102 · prototype

```
SQLITE_API const char * sqlite3_column_name(sqlite3_stmt *,int N)
```

Комментарий исходника

```
* CAPI3REF: Column Names In A Result Set
* METHOD: sqlite3_stmt
*
* ^These routines return the name assigned to a particular column
* in the result set of a [SELECT] statement.  ^The sqlite3_column_name()
* interface returns a pointer to a zero-terminated UTF-8 string
* and sqlite3_column_name16() returns a pointer to a zero-terminated
* UTF-16 string.  ^The first parameter is the [prepared statement]
* that implements the [SELECT] statement. ^The second parameter is the
* column number.  ^The leftmost column is number 0.
*
* ^The returned string pointer is valid until either the [prepared statement]
* is destroyed by [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the next call to
* sqlite3_column_name() or sqlite3_column_name16() on the same column.
*
* ^If sqlite3_malloc() fails during the processing of either routine
* (for example during a conversion from UTF-8 to UTF-16) then a
* NULL pointer is returned.
*
* ^The name of a result column is the value of the "AS" clause for
* that column, if there is an AS clause.  If there is no AS clause
* then the name of the column is unspecified and may change from
* one release of SQLite to the next.
```

<a id="sym-426342"></a>

## sqlite3_column_name16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4103 · prototype

```
SQLITE_API const void * sqlite3_column_name16(sqlite3_stmt *,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-426343"></a>

## sqlite3_column_database_name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4151 · prototype

```
SQLITE_API const char * sqlite3_column_database_name(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Source Of Data In A Query Result
* METHOD: sqlite3_stmt
*
* ^These routines provide a means to determine the database, table, and
* table column that is the origin of a particular result column in
* [SELECT] statement.
* ^The name of the database or table or column can be returned as
* either a UTF-8 or UTF-16 string.  ^The _database_ routines return
* the database name, the _table_ routines return the table name, and
* the origin_ routines return the column name.
* ^The returned string is valid until the [prepared statement] is destroyed
* using [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the same information is requested
* again in a different encoding.
*
* ^The names returned are the original un-aliased names of the
* database, table, and column.
*
* ^The first argument to these interfaces is a [prepared statement].
* ^These functions return information about the Nth result column returned by
* the statement, where N is the second function argument.
* ^The left-most column is column 0 for these routines.
*
* ^If the Nth column returned by the statement is an expression or
* subquery and is not a column value, then all of these functions return
* NULL.  ^These routine might also return NULL if a memory allocation error
* occurs.  ^Otherwise, they return the name of the attached database, table,
* or column that query result column was extracted from.
*
* ^As with all other SQLite APIs, those whose names end with "16" return
* UTF-16 encoded strings and the other functions return UTF-8.
*
* ^These APIs are only available if the library was compiled with the
* [SQLITE_ENABLE_COLUMN_METADATA] C-preprocessor symbol.
*
* If two or more threads call one or more of these routines against the same
* prepared statement and column at the same time then the results are
* undefined.
*
* If two or more threads call one or more
* [sqlite3_column_database_name | column metadata interfaces]
* for the same [prepared statement] and result column
* at the same time then the results are undefined.
```

<a id="sym-426344"></a>

## sqlite3_column_database_name16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4152 · prototype

```
SQLITE_API const void * sqlite3_column_database_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426345"></a>

## sqlite3_column_table_name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4153 · prototype

```
SQLITE_API const char * sqlite3_column_table_name(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426346"></a>

## sqlite3_column_table_name16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4154 · prototype

```
SQLITE_API const void * sqlite3_column_table_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426347"></a>

## sqlite3_column_origin_name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4155 · prototype

```
SQLITE_API const char * sqlite3_column_origin_name(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426348"></a>

## sqlite3_column_origin_name16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4156 · prototype

```
SQLITE_API const void * sqlite3_column_origin_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426349"></a>

## sqlite3_column_decltype

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4188 · prototype

```
SQLITE_API const char * sqlite3_column_decltype(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Declared Datatype Of A Query Result
* METHOD: sqlite3_stmt
*
* ^(The first parameter is a [prepared statement].
* If this statement is a [SELECT] statement and the Nth column of the
* returned result set of that [SELECT] is a table column (not an
* expression or subquery) then the declared type of the table
* column is returned.)^  ^If the Nth column of the result set is an
* expression or subquery, then a NULL pointer is returned.
* ^The returned string is always UTF-8 encoded.
*
* ^(For example, given the database schema:
*
* CREATE TABLE t1(c1 VARIANT);
*
* and the following statement to be compiled:
*
* SELECT c1 + 1, c1 FROM t1;
*
* this routine would return the string "VARIANT" for the second result
* column (i==1), and a NULL pointer for the first result column (i==0).)^
*
* ^SQLite uses dynamic run-time typing.  ^So just because a column
* is declared to contain a particular type does not mean that the
* data stored in that column is of the declared type.  SQLite is
* strongly typed, but the typing is dynamic not static.  ^Type
* is associated with individual values, not with the containers
* used to hold those values.
```

<a id="sym-426350"></a>

## sqlite3_column_decltype16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4189 · prototype

```
SQLITE_API const void * sqlite3_column_decltype16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426351"></a>

## sqlite3_step

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4273 · prototype

```
SQLITE_API int sqlite3_step(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Evaluate An SQL Statement
* METHOD: sqlite3_stmt
*
* After a [prepared statement] has been prepared using any of
* [sqlite3_prepare_v2()], [sqlite3_prepare_v3()], [sqlite3_prepare16_v2()],
* or [sqlite3_prepare16_v3()] or one of the legacy
* interfaces [sqlite3_prepare()] or [sqlite3_prepare16()], this function
* must be called one or more times to evaluate the statement.
*
* The details of the behavior of the sqlite3_step() interface depend
* on whether the statement was prepared using the newer "vX" interfaces
* [sqlite3_prepare_v3()], [sqlite3_prepare_v2()], [sqlite3_prepare16_v3()],
* [sqlite3_prepare16_v2()] or the older legacy
* interfaces [sqlite3_prepare()] and [sqlite3_prepare16()].  The use of the
* new "vX" interface is recommended for new applications but the legacy
* interface will continue to be supported.
*
* ^In the legacy interface, the return value will be either [SQLITE_BUSY],
* [SQLITE_DONE], [SQLITE_ROW], [SQLITE_ERROR], or [SQLITE_MISUSE].
* ^With the "v2" interface, any of the other [result codes] or
* [extended result codes] might be returned as well.
*
* ^[SQLITE_BUSY] means that the database engine was unable to acquire the
* database locks it needs to do its job.  ^If the statement is a [COMMIT]
* or occurs outside of an explicit transaction, then you can retry the
* statement.  If the statement is not a [COMMIT] and occurs within an
* explicit transaction then you should rollback the transaction before
* continuing.
*
* ^[SQLITE_DONE] means that the statement has finished executing
* successfully.  sqlite3_step() should not be called again on this virtual
* machine without first calling [sqlite3_reset()] to reset the virtual
* machine back to its initial state.
*
* ^If the SQL statement being executed returns any data, then [SQLITE_ROW]
* is returned each time a new row of data is ready for processing by the
* caller. The values may be accessed using the [column access functions].
* sqlite3_step() is called again to retrieve the next row of data.
*
* ^[SQLITE_ERROR] means that a run-time error (such as a constraint
* violation) has occurred.  sqlite3_step() should not be called again on
* the VM. More information may be found by calling [sqlite3_errmsg()].
* ^With the legacy interface, a more specific error code (for example,
* [SQLITE_INTERRUPT], [SQLITE_SCHEMA], [SQLITE_CORRUPT], and so forth)
* can be obtained by calling [sqlite3_reset()] on the
* [prepared statement].  ^In the "v2" interface,
* the more specific error code is returned directly by sqlite3_step().
*
* [SQLITE_MISUSE] means that the this routine was called inappropriately.
* Perhaps it was called on a [prepared statement] that has
* already been [sqlite3_finalize | finalized] or on one that had
* previously returned [SQLITE_ERROR] or [SQLITE_DONE].  Or it could
* be the case that the same database connection is being used by two or
* more threads at the same moment in time.
*
* For all versions of SQLite up to and including 3.6.23.1, a call to
* [sqlite3_reset()] was required after sqlite3_step() returned anything
* other than [SQLITE_ROW] before any subsequent invocation of
* sqlite3_step().  Failure to reset the prepared statement using 
* [sqlite3_reset()] would result in an [SQLITE_MISUSE] return from
* sqlite3_step().  But after [version 3.6.23.1] ([dateof:3.6.23.1],
* sqlite3_step() began
* calling [sqlite3_reset()] automatically in this circumstance rather
* than returning [SQLITE_MISUSE].  This is not considered a compatibility
* break because any application that ever receives an SQLITE_MISUSE error
* is broken by definition.  The [SQLITE_OMIT_AUTORESET] compile-time option
* can be used to restore the legacy behavior.
*
* <b>Goofy Interface Alert:</b> In the legacy interface, the sqlite3_step()
* API always returns a generic error code, [SQLITE_ERROR], following any
* error other than [SQLITE_BUSY] and [SQLITE_MISUSE].  You must call
* [sqlite3_reset()] or [sqlite3_finalize()] in order to find one of the
* specific [error codes] that better describes the error.
* We admit that this is a goofy design.  The problem has been fixed
* with the "v2" interface.  If you prepare all of your SQL statements
* using [sqlite3_prepare_v3()] or [sqlite3_prepare_v2()]
* or [sqlite3_prepare16_v2()] or [sqlite3_prepare16_v3()] instead
* of the legacy [sqlite3_prepare()] and [sqlite3_prepare16()] interfaces,
* then the more specific [error codes] are returned directly
* by sqlite3_step().  The use of the "vX" interfaces is recommended.
```

<a id="sym-426352"></a>

## sqlite3_data_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4294 · prototype

```
SQLITE_API int sqlite3_data_count(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Number of columns in a result set
* METHOD: sqlite3_stmt
*
* ^The sqlite3_data_count(P) interface returns the number of columns in the
* current row of the result set of [prepared statement] P.
* ^If prepared statement P does not have results ready to return
* (via calls to the [sqlite3_column_int | sqlite3_column_*()] of
* interfaces) then sqlite3_data_count(P) returns 0.
* ^The sqlite3_data_count(P) routine also returns 0 if P is a NULL pointer.
* ^The sqlite3_data_count(P) routine returns 0 if the previous call to
* [sqlite3_step](P) returned [SQLITE_DONE].  ^The sqlite3_data_count(P)
* will return non-zero if previous call to [sqlite3_step](P) returned
* [SQLITE_ROW], except in the case of the [PRAGMA incremental_vacuum]
* where it always returns zero since each step of that multi-step
* pragma returns 0 columns of data.
*
* See also: [sqlite3_column_count()]
```

<a id="sym-426353"></a>

## sqlite3_column_blob

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4523 · prototype

```
SQLITE_API const void * sqlite3_column_blob(sqlite3_stmt *,int iCol)
```

Комментарий исходника

```
** <tr><td>&nbsp;<td>&nbsp;<td>&nbsp;
** <tr><td><b>sqlite3_column_bytes</b><td>&rarr;<td>Size of a BLOB
** or a UTF-8 TEXT result in bytes
** <tr><td><b>sqlite3_column_bytes16&nbsp;&nbsp;</b>
** <td>&rarr;&nbsp;&nbsp;<td>Size of UTF-16
** TEXT in bytes
** <tr><td><b>sqlite3_column_type</b><td>&rarr;<td>Default
** datatype of the result
** </table></blockquote>
**
** <b>Details:</b>
**
** ^These routines return information about a single column of the current
** result row of a query.  ^In every case the first argument is a pointer
** to the [prepared statement] that is being evaluated (the [sqlite3_stmt*]
** that was returned from [sqlite3_prepare_v2()] or one of its variants)
** and the second argument is the index of the column for which information
** should be returned. ^The leftmost column of the result set has the index 0.
** ^The number of columns in the result can be determined using
** [sqlite3_column_count()].
**
** If the SQL statement does not currently point to a valid row, or if the
** column index is out of range, the result is undefined.
** These routines may only be called when the most recent call to
** [sqlite3_step()] has returned [SQLITE_ROW] and neither
** [sqlite3_reset()] nor [sqlite3_finalize()] have been called subsequently.
** If any of these routines are called after [sqlite3_reset()] or
** [sqlite3_finalize()] or after [sqlite3_step()] has returned
** something other than [SQLITE_ROW], the results are undefined.
** If [sqlite3_step()] or [sqlite3_reset()] or [sqlite3_finalize()]
** are called from a different thread while any of these routines
** are pending, then the results are undefined.
**
** The first six interfaces (_blob, _double, _int, _int64, _text, and _text16)
** each return the value of a result column in a specific data format.  If
** the result column is not initially in the requested format (for example,
** if the query returns an integer but the sqlite3_column_text() interface
** is used to extract the value) then an automatic type conversion is performed.
**
** ^The sqlite3_column_type() routine returns the
** [SQLITE_INTEGER | datatype code] for the initial data type
** of the result column.  ^The returned value is one of [SQLITE_INTEGER],
** [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].
** The return value of sqlite3_column_type() can be used to decide which
** of the first six interface should be used to extract the column value.
** The value returned by sqlite3_column_type() is only meaningful if no
** automatic type conversions have occurred for the value in question.
** After a type conversion, the result of calling sqlite3_column_type()
** is undefined, though harmless.  Future
** versions of SQLite may change the behavior of sqlite3_column_type()
** following a type conversion.
**
** If the result is a BLOB or a TEXT string, then the sqlite3_column_bytes()
** or sqlite3_column_bytes16() interfaces can be used to determine the size
** of that BLOB or string.
**
** ^If the result is a BLOB or UTF-8 string then the sqlite3_column_bytes()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-16 string, then sqlite3_column_bytes() converts
** the string to UTF-8 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes() uses
** [sqlite3_snprintf()] to convert that value to a UTF-8 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes() returns zero.
**
** ^If the result is a BLOB or UTF-16 string then the sqlite3_column_bytes16()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-8 string, then sqlite3_column_bytes16() converts
** the string to UTF-16 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes16() uses
** [sqlite3_snprintf()] to convert that value to a UTF-16 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes16() returns zero.
**
** ^The values returned by [sqlite3_column_bytes()] and
** [sqlite3_column_bytes16()] do not include the zero terminators at the end
** of the string.  ^For clarity: the values returned by
** [sqlite3_column_bytes()] and [sqlite3_column_bytes16()] are the number of
** bytes in the string, not the number of characters.
**
** ^Strings returned by sqlite3_column_text() and sqlite3_column_text16(),
** even empty strings, are always zero-terminated.  ^The return
** value from sqlite3_column_blob() for a zero-length BLOB is a NULL pointer.
**
** <b>Warning:</b> ^The object returned by [sqlite3_column_value()] is an
** [unprotected sqlite3_value] object.  In a multithreaded environment,
** an unprotected sqlite3_value object may only be used safely with
** [sqlite3_bind_value()] and [sqlite3_result_value()].
** If the [unprotected sqlite3_value] object returned by
** [sqlite3_column_value()] is used in any other way, including calls
** to routines like [sqlite3_value_int()], [sqlite3_value_text()],
** or [sqlite3_value_bytes()], the behavior is not threadsafe.
** Hence, the sqlite3_column_value() interface
** is normally only useful within the implementation of
** [application-defined SQL functions] or [virtual tables], not within
** top-level application code.
**
** The these routines may attempt to convert the datatype of the result.
** ^For example, if the internal representation is FLOAT and a text result
** is requested, [sqlite3_snprintf()] is used internally to perform the
** conversion automatically.  ^(The following table details the conversions
** that are applied:
**
** <blockquote>
** <table border="1">
** <tr><th> Internal<br>Type <th> Requested<br>Type <th>  Conversion
**
** <tr><td>  NULL    <td> INTEGER   <td> Result is 0
** <tr><td>  NULL    <td>  FLOAT    <td> Result is 0.0
** <tr><td>  NULL    <td>   TEXT    <td> Result is a NULL pointer
** <tr><td>  NULL    <td>   BLOB    <td> Result is a NULL pointer
** <tr><td> INTEGER  <td>  FLOAT    <td> Convert from integer to float
** <tr><td> INTEGER  <td>   TEXT    <td> ASCII rendering of the integer
** <tr><td> INTEGER  <td>   BLOB    <td> Same as INTEGER->TEXT
** <tr><td>  FLOAT   <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  FLOAT   <td>   TEXT    <td> ASCII rendering of the float
** <tr><td>  FLOAT   <td>   BLOB    <td> [CAST] to BLOB
** <tr><td>  TEXT    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  TEXT    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  TEXT    <td>   BLOB    <td> No change
** <tr><td>  BLOB    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  BLOB    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  BLOB    <td>   TEXT    <td> Add a zero terminator if needed
** </table>
** </blockquote>)^
**
** Note that when type conversions occur, pointers returned by prior
** calls to sqlite3_column_blob(), sqlite3_column_text(), and/or
** sqlite3_column_text16() may be invalidated.
** Type conversions and pointer invalidations might occur
** in the following cases:
**
** <ul>
** <li> The initial content is a BLOB and sqlite3_column_text() or
**      sqlite3_column_text16() is called.  A zero-terminator might
**      need to be added to the string.</li>
** <li> The initial content is UTF-8 text and sqlite3_column_bytes16() or
**      sqlite3_column_text16() is called.  The content must be converted
**      to UTF-16.</li>
** <li> The initial content is UTF-16 text and sqlite3_column_bytes() or
**      sqlite3_column_text() is called.  The content must be converted
**      to UTF-8.</li>
** </ul>
**
** ^Conversions between UTF-16be and UTF-16le are always done in place and do
** not invalidate a prior pointer, though of course the content of the buffer
** that the prior pointer references will have been modified.  Other kinds
** of conversion are done in place when it is possible, but sometimes they
** are not possible and in those cases prior pointers are invalidated.
**
** The safest policy is to invoke these routines
** in one of the following ways:
**
** <ul>
**  <li>sqlite3_column_text() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_blob() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_text16() followed by sqlite3_column_bytes16()</li>
** </ul>
**
** In other words, you should call sqlite3_column_text(),
** sqlite3_column_blob(), or sqlite3_column_text16() first to force the result
** into the desired format, then invoke sqlite3_column_bytes() or
** sqlite3_column_bytes16() to find the size of the result.  Do not mix calls
** to sqlite3_column_text() or sqlite3_column_blob() with calls to
** sqlite3_column_bytes16(), and do not mix calls to sqlite3_column_text16()
** with calls to sqlite3_column_bytes().
**
** ^The pointers returned are valid until a type conversion occurs as
** described above, or until [sqlite3_step()] or [sqlite3_reset()] or
** [sqlite3_finalize()] is called.  ^The memory space used to hold strings
** and BLOBs is freed automatically.  Do not pass the pointers returned
** from [sqlite3_column_blob()], [sqlite3_column_text()], etc. into
** [sqlite3_free()].
**
** ^(If a memory allocation error occurs during the evaluation of any
** of these routines, a default value is returned.  The default value
** is either the integer 0, the floating point number 0.0, or a NULL
** pointer.  Subsequent calls to [sqlite3_errcode()] will return
** [SQLITE_NOMEM].)^
*/
```

<a id="sym-426354"></a>

## sqlite3_column_double

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4524 · prototype

```
SQLITE_API double sqlite3_column_double(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-426355"></a>

## sqlite3_column_int

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4525 · prototype

```
SQLITE_API int sqlite3_column_int(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-426356"></a>

## sqlite3_column_int64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4526 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_column_int64(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-426357"></a>

## sqlite3_column_text

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4527 · prototype

```
SQLITE_API const unsigned char * sqlite3_column_text(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-426358"></a>

## sqlite3_column_text16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4528 · prototype

```
SQLITE_API const void * sqlite3_column_text16(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-426359"></a>

## sqlite3_column_value

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4529 · prototype

```
SQLITE_API sqlite3_value * sqlite3_column_value(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-426360"></a>

## sqlite3_column_bytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4530 · prototype

```
SQLITE_API int sqlite3_column_bytes(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-426361"></a>

## sqlite3_column_bytes16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4531 · prototype

```
SQLITE_API int sqlite3_column_bytes16(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-426362"></a>

## sqlite3_column_type

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4532 · prototype

```
SQLITE_API int sqlite3_column_type(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-426363"></a>

## sqlite3_finalize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4560 · prototype

```
SQLITE_API int sqlite3_finalize(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Destroy A Prepared Statement Object
* DESTRUCTOR: sqlite3_stmt
*
* ^The sqlite3_finalize() function is called to delete a [prepared statement].
* ^If the most recent evaluation of the statement encountered no errors
* or if the statement is never been evaluated, then sqlite3_finalize() returns
* SQLITE_OK.  ^If the most recent evaluation of statement S failed, then
* sqlite3_finalize(S) returns the appropriate [error code] or
* [extended error code].
*
* ^The sqlite3_finalize(S) routine can be called at any point during
* the life cycle of [prepared statement] S:
* before statement S is ever evaluated, after
* one or more calls to [sqlite3_reset()], or after any call
* to [sqlite3_step()] regardless of whether or not the statement has
* completed execution.
*
* ^Invoking sqlite3_finalize() on a NULL pointer is a harmless no-op.
*
* The application must finalize every [prepared statement] in order to avoid
* resource leaks.  It is a grievous error for the application to try to use
* a prepared statement after it has been finalized.  Any use of a prepared
* statement after it has been finalized can result in undefined and
* undesirable behavior such as segfaults and heap corruption.
```

<a id="sym-426364"></a>

## sqlite3_reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4587 · prototype

```
SQLITE_API int sqlite3_reset(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Reset A Prepared Statement Object
* METHOD: sqlite3_stmt
*
* The sqlite3_reset() function is called to reset a [prepared statement]
* object back to its initial state, ready to be re-executed.
* ^Any SQL statement variables that had values bound to them using
* the [sqlite3_bind_blob | sqlite3_bind_*() API] retain their values.
* Use [sqlite3_clear_bindings()] to reset the bindings.
*
* ^The [sqlite3_reset(S)] interface resets the [prepared statement] S
* back to the beginning of its program.
*
* ^If the most recent call to [sqlite3_step(S)] for the
* [prepared statement] S returned [SQLITE_ROW] or [SQLITE_DONE],
* or if [sqlite3_step(S)] has never before been called on S,
* then [sqlite3_reset(S)] returns [SQLITE_OK].
*
* ^If the most recent call to [sqlite3_step(S)] for the
* [prepared statement] S indicated an error, then
* [sqlite3_reset(S)] returns an appropriate [error code].
*
* ^The [sqlite3_reset(S)] interface does not change the values
* of any [sqlite3_bind_blob|bindings] on the [prepared statement] S.
```

<a id="sym-426365"></a>

## sqlite3_create_function

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4687 · prototype

```
SQLITE_API int sqlite3_create_function(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Комментарий исходника

```
* CAPI3REF: Create Or Redefine SQL Functions
* KEYWORDS: {function creation routines}
* KEYWORDS: {application-defined SQL function}
* KEYWORDS: {application-defined SQL functions}
* METHOD: sqlite3
*
* ^These functions (collectively known as "function creation routines")
* are used to add SQL functions or aggregates or to redefine the behavior
* of existing SQL functions or aggregates.  The only differences between
* these routines are the text encoding expected for
* the second parameter (the name of the function being created)
* and the presence or absence of a destructor callback for
* the application data pointer.
*
* ^The first parameter is the [database connection] to which the SQL
* function is to be added.  ^If an application uses more than one database
* connection then application-defined SQL functions must be added
* to each database connection separately.
*
* ^The second parameter is the name of the SQL function to be created or
* redefined.  ^The length of the name is limited to 255 bytes in a UTF-8
* representation, exclusive of the zero-terminator.  ^Note that the name
* length limit is in UTF-8 bytes, not characters nor UTF-16 bytes.  
* ^Any attempt to create a function with a longer name
* will result in [SQLITE_MISUSE] being returned.
*
* ^The third parameter (nArg)
* is the number of arguments that the SQL function or
* aggregate takes. ^If this parameter is -1, then the SQL function or
* aggregate may take any number of arguments between 0 and the limit
* set by [sqlite3_limit]([SQLITE_LIMIT_FUNCTION_ARG]).  If the third
* parameter is less than -1 or greater than 127 then the behavior is
* undefined.
*
* ^The fourth parameter, eTextRep, specifies what
* [SQLITE_UTF8 | text encoding] this SQL function prefers for
* its parameters.  The application should set this parameter to
* [SQLITE_UTF16LE] if the function implementation invokes 
* [sqlite3_value_text16le()] on an input, or [SQLITE_UTF16BE] if the
* implementation invokes [sqlite3_value_text16be()] on an input, or
* [SQLITE_UTF16] if [sqlite3_value_text16()] is used, or [SQLITE_UTF8]
* otherwise.  ^The same SQL function may be registered multiple times using
* different preferred text encodings, with different implementations for
* each encoding.
* ^When multiple implementations of the same function are available, SQLite
* will pick the one that involves the least amount of data conversion.
*
* ^The fourth parameter may optionally be ORed with [SQLITE_DETERMINISTIC]
* to signal that the function will always return the same result given
* the same inputs within a single SQL statement.  Most SQL functions are
* deterministic.  The built-in [random()] SQL function is an example of a
* function that is not deterministic.  The SQLite query planner is able to
* perform additional optimizations on deterministic functions, so use
* of the [SQLITE_DETERMINISTIC] flag is recommended where possible.
*
* ^(The fifth parameter is an arbitrary pointer.  The implementation of the
* function can gain access to this pointer using [sqlite3_user_data()].)^
*
* ^The sixth, seventh and eighth parameters, xFunc, xStep and xFinal, are
* pointers to C-language functions that implement the SQL function or
* aggregate. ^A scalar SQL function requires an implementation of the xFunc
* callback only; NULL pointers must be passed as the xStep and xFinal
* parameters. ^An aggregate SQL function requires an implementation of xStep
* and xFinal and NULL pointer must be passed for xFunc. ^To delete an existing
* SQL function or aggregate, pass NULL pointers for all three function
* callbacks.
*
* ^(If the ninth parameter to sqlite3_create_function_v2() is not NULL,
* then it is destructor for the application data pointer. 
* The destructor is invoked when the function is deleted, either by being
* overloaded or when the database connection closes.)^
* ^The destructor is also invoked if the call to
* sqlite3_create_function_v2() fails.
* ^When the destructor callback of the tenth parameter is invoked, it
* is passed a single argument which is a copy of the application data 
* pointer which was the fifth parameter to sqlite3_create_function_v2().
*
* ^It is permitted to register multiple implementations of the same
* functions with the same name but with either differing numbers of
* arguments or differing preferred text encodings.  ^SQLite will use
* the implementation that most closely matches the way in which the
* SQL function is used.  ^A function implementation with a non-negative
* nArg parameter is a better match than a function implementation with
* a negative nArg.  ^A function where the preferred text encoding
* matches the database encoding is a better
* match than a function where the encoding is different.  
* ^A function where the encoding difference is between UTF16le and UTF16be
* is a closer match than a function where the encoding difference is
* between UTF8 and UTF16.
*
* ^Built-in functions may be overloaded by new application-defined functions.
*
* ^An application-defined function is permitted to call other
* SQLite interfaces.  However, such calls must not
* close the database connection nor finalize or reset the prepared
* statement in which the function is running.
```

<a id="sym-426366"></a>

## sqlite3_create_function16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4697 · prototype

```
SQLITE_API int sqlite3_create_function16(sqlite3 * db,const void * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426367"></a>

## sqlite3_create_function_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4707 · prototype

```
SQLITE_API int sqlite3_create_function_v2(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426368"></a>

## sqlite3_aggregate_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4753 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_aggregate_count(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426369"></a>

## sqlite3_expired

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4754 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_expired(sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426370"></a>

## sqlite3_transfer_bindings

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4755 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_transfer_bindings(sqlite3_stmt *,sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426371"></a>

## sqlite3_global_recover

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4756 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_global_recover(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426372"></a>

## sqlite3_thread_cleanup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4757 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_thread_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426373"></a>

## sqlite3_memory_alarm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4758 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_memory_alarm(void (*)(void *,sqlite3_int64,int),void *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-426374"></a>

## sqlite3_value_blob

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4861 · prototype

```
SQLITE_API const void * sqlite3_value_blob(sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Obtaining SQL Values
* METHOD: sqlite3_value
*
* <b>Summary:</b>
* <blockquote><table border=0 cellpadding=0 cellspacing=0>
* <tr><td><b>sqlite3_value_blob</b><td>&rarr;<td>BLOB value
* <tr><td><b>sqlite3_value_double</b><td>&rarr;<td>REAL value
* <tr><td><b>sqlite3_value_int</b><td>&rarr;<td>32-bit INTEGER value
* <tr><td><b>sqlite3_value_int64</b><td>&rarr;<td>64-bit INTEGER value
* <tr><td><b>sqlite3_value_pointer</b><td>&rarr;<td>Pointer value
* <tr><td><b>sqlite3_value_text</b><td>&rarr;<td>UTF-8 TEXT value
* <tr><td><b>sqlite3_value_text16</b><td>&rarr;<td>UTF-16 TEXT value in
* the native byteorder
* <tr><td><b>sqlite3_value_text16be</b><td>&rarr;<td>UTF-16be TEXT value
* <tr><td><b>sqlite3_value_text16le</b><td>&rarr;<td>UTF-16le TEXT value
* <tr><td>&nbsp;<td>&nbsp;<td>&nbsp;
* <tr><td><b>sqlite3_value_bytes</b><td>&rarr;<td>Size of a BLOB
* or a UTF-8 TEXT in bytes
* <tr><td><b>sqlite3_value_bytes16&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Size of UTF-16
* TEXT in bytes
* <tr><td><b>sqlite3_value_type</b><td>&rarr;<td>Default
* datatype of the value
* <tr><td><b>sqlite3_value_numeric_type&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Best numeric datatype of the value
* <tr><td><b>sqlite3_value_nochange&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>True if the column is unchanged in an UPDATE
* against a virtual table.
* </table></blockquote>
*
* <b>Details:</b>
*
* These routines extract type, size, and content information from
* [protected sqlite3_value] objects.  Protected sqlite3_value objects
* are used to pass parameter information into implementation of
* [application-defined SQL functions] and [virtual tables].
*
* These routines work only with [protected sqlite3_value] objects.
* Any attempt to use these routines on an [unprotected sqlite3_value]
* is not threadsafe.
*
* ^These routines work just like the corresponding [column access functions]
* except that these routines take a single [protected sqlite3_value] object
* pointer instead of a [sqlite3_stmt*] pointer and an integer column number.
*
* ^The sqlite3_value_text16() interface extracts a UTF-16 string
* in the native byte-order of the host machine.  ^The
* sqlite3_value_text16be() and sqlite3_value_text16le() interfaces
* extract UTF-16 strings as big-endian and little-endian respectively.
*
* ^If [sqlite3_value] object V was initialized 
* using [sqlite3_bind_pointer(S,I,P,X,D)] or [sqlite3_result_pointer(C,P,X,D)]
* and if X and Y are strings that compare equal according to strcmp(X,Y),
* then sqlite3_value_pointer(V,Y) will return the pointer P.  ^Otherwise,
* sqlite3_value_pointer(V,Y) returns a NULL. The sqlite3_bind_pointer() 
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* ^(The sqlite3_value_type(V) interface returns the
* [SQLITE_INTEGER | datatype code] for the initial datatype of the
* [sqlite3_value] object V. The returned value is one of [SQLITE_INTEGER],
* [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].)^
* Other interfaces might change the datatype for an sqlite3_value object.
* For example, if the datatype is initially SQLITE_INTEGER and
* sqlite3_value_text(V) is called to extract a text value for that
* integer, then subsequent calls to sqlite3_value_type(V) might return
* SQLITE_TEXT.  Whether or not a persistent internal datatype conversion
* occurs is undefined and may change from one release of SQLite to the next.
*
* ^(The sqlite3_value_numeric_type() interface attempts to apply
* numeric affinity to the value.  This means that an attempt is
* made to convert the value to an integer or floating point.  If
* such a conversion is possible without loss of information (in other
* words, if the value is a string that looks like a number)
* then the conversion is performed.  Otherwise no conversion occurs.
* The [SQLITE_INTEGER | datatype] after conversion is returned.)^
*
* ^Within the [xUpdate] method of a [virtual table], the
* sqlite3_value_nochange(X) interface returns true if and only if
* the column corresponding to X is unchanged by the UPDATE operation
* that the xUpdate method call was invoked to implement and if
* and the prior [xColumn] method call that was invoked to extracted
* the value for that column returned without setting a result (probably
* because it queried [sqlite3_vtab_nochange()] and found that the column
* was unchanging).  ^Within an [xUpdate] method, any value for which
* sqlite3_value_nochange(X) is true will in all other respects appear
* to be a NULL value.  If sqlite3_value_nochange(X) is invoked anywhere other
* than within an [xUpdate] method call for an UPDATE statement, then
* the return value is arbitrary and meaningless.
*
* Please pay particular attention to the fact that the pointer returned
* from [sqlite3_value_blob()], [sqlite3_value_text()], or
* [sqlite3_value_text16()] can be invalidated by a subsequent call to
* [sqlite3_value_bytes()], [sqlite3_value_bytes16()], [sqlite3_value_text()],
* or [sqlite3_value_text16()].
*
* These routines must be called from the same thread as
* the SQL function that supplied the [sqlite3_value*] parameters.
```

<a id="sym-426375"></a>

## sqlite3_value_double

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4862 · prototype

```
SQLITE_API double sqlite3_value_double(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426376"></a>

## sqlite3_value_int

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4863 · prototype

```
SQLITE_API int sqlite3_value_int(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426377"></a>

## sqlite3_value_int64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4864 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_value_int64(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426378"></a>

## sqlite3_value_pointer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4865 · prototype

```
SQLITE_API void * sqlite3_value_pointer(sqlite3_value *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426379"></a>

## sqlite3_value_text

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4866 · prototype

```
SQLITE_API const unsigned char * sqlite3_value_text(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426380"></a>

## sqlite3_value_text16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4867 · prototype

```
SQLITE_API const void * sqlite3_value_text16(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426381"></a>

## sqlite3_value_text16le

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4868 · prototype

```
SQLITE_API const void * sqlite3_value_text16le(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426382"></a>

## sqlite3_value_text16be

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4869 · prototype

```
SQLITE_API const void * sqlite3_value_text16be(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426383"></a>

## sqlite3_value_bytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4870 · prototype

```
SQLITE_API int sqlite3_value_bytes(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426384"></a>

## sqlite3_value_bytes16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4871 · prototype

```
SQLITE_API int sqlite3_value_bytes16(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426385"></a>

## sqlite3_value_type

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4872 · prototype

```
SQLITE_API int sqlite3_value_type(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426386"></a>

## sqlite3_value_numeric_type

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4873 · prototype

```
SQLITE_API int sqlite3_value_numeric_type(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426387"></a>

## sqlite3_value_nochange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4874 · prototype

```
SQLITE_API int sqlite3_value_nochange(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426388"></a>

## sqlite3_value_subtype

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4886 · prototype

```
SQLITE_API unsigned int sqlite3_value_subtype(sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Finding The Subtype Of SQL Values
* METHOD: sqlite3_value
*
* The sqlite3_value_subtype(V) function returns the subtype for
* an [application-defined SQL function] argument V.  The subtype
* information can be used to pass a limited amount of context from
* one SQL function to another.  Use the [sqlite3_result_subtype()]
* routine to set the subtype for the return value of an SQL function.
```

<a id="sym-426389"></a>

## sqlite3_value_dup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4902 · prototype

```
SQLITE_API sqlite3_value * sqlite3_value_dup(const sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Copy And Free SQL Values
* METHOD: sqlite3_value
*
* ^The sqlite3_value_dup(V) interface makes a copy of the [sqlite3_value]
* object D and returns a pointer to that copy.  ^The [sqlite3_value] returned
* is a [protected sqlite3_value] object even if the input is not.
* ^The sqlite3_value_dup(V) interface returns NULL if V is NULL or if a
* memory allocation fails.
*
* ^The sqlite3_value_free(V) interface frees an [sqlite3_value] object
* previously obtained from [sqlite3_value_dup()].  ^If V is a NULL pointer
* then sqlite3_value_free(V) is a harmless no-op.
```

<a id="sym-426390"></a>

## sqlite3_value_free

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4903 · prototype

```
SQLITE_API void sqlite3_value_free(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426391"></a>

## sqlite3_aggregate_context

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4948 · prototype

```
SQLITE_API void * sqlite3_aggregate_context(sqlite3_context *,int nBytes)
```

Комментарий исходника

```
* CAPI3REF: Obtain Aggregate Function Context
* METHOD: sqlite3_context
*
* Implementations of aggregate SQL functions use this
* routine to allocate memory for storing their state.
*
* ^The first time the sqlite3_aggregate_context(C,N) routine is called 
* for a particular aggregate function, SQLite
* allocates N of memory, zeroes out that memory, and returns a pointer
* to the new memory. ^On second and subsequent calls to
* sqlite3_aggregate_context() for the same aggregate function instance,
* the same buffer is returned.  Sqlite3_aggregate_context() is normally
* called once for each invocation of the xStep callback and then one
* last time when the xFinal callback is invoked.  ^(When no rows match
* an aggregate query, the xStep() callback of the aggregate function
* implementation is never called and xFinal() is called exactly once.
* In those cases, sqlite3_aggregate_context() might be called for the
* first time from within xFinal().)^
*
* ^The sqlite3_aggregate_context(C,N) routine returns a NULL pointer 
* when first called if N is less than or equal to zero or if a memory
* allocate error occurs.
*
* ^(The amount of space allocated by sqlite3_aggregate_context(C,N) is
* determined by the N parameter on first successful call.  Changing the
* value of N in subsequent call to sqlite3_aggregate_context() within
* the same aggregate function instance will not resize the memory
* allocation.)^  Within the xFinal callback, it is customary to set
* N=0 in calls to sqlite3_aggregate_context(C,N) so that no 
* pointless memory allocations occur.
*
* ^SQLite automatically frees the memory allocated by 
* sqlite3_aggregate_context() when the aggregate query concludes.
*
* The first parameter must be a copy of the
* [sqlite3_context | SQL function context] that is the first parameter
* to the xStep or xFinal callback routine that implements the aggregate
* function.
*
* This routine must be called from the same thread in which
* the aggregate SQL function is running.
```

<a id="sym-426392"></a>

## sqlite3_user_data

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4963 · prototype

```
SQLITE_API void * sqlite3_user_data(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: User Data For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_user_data() interface returns a copy of
* the pointer that was the pUserData parameter (the 5th parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
*
* This routine must be called from the same thread in which
* the application-defined function is running.
```

<a id="sym-426393"></a>

## sqlite3_context_db_handle

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 4975 · prototype

```
SQLITE_API sqlite3 * sqlite3_context_db_handle(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: Database Connection For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_context_db_handle() interface returns a copy of
* the pointer to the [database connection] (the 1st parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
```

<a id="sym-426394"></a>

## sqlite3_get_auxdata

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5034 · prototype

```
SQLITE_API void * sqlite3_get_auxdata(sqlite3_context *,int N)
```

Комментарий исходника

```
* CAPI3REF: Function Auxiliary Data
* METHOD: sqlite3_context
*
* These functions may be used by (non-aggregate) SQL functions to
* associate metadata with argument values. If the same value is passed to
* multiple invocations of the same SQL function during query execution, under
* some circumstances the associated metadata may be preserved.  An example
* of where this might be useful is in a regular-expression matching
* function. The compiled version of the regular expression can be stored as
* metadata associated with the pattern string.  
* Then as long as the pattern string remains the same,
* the compiled regular expression can be reused on multiple
* invocations of the same function.
*
* ^The sqlite3_get_auxdata(C,N) interface returns a pointer to the metadata
* associated by the sqlite3_set_auxdata(C,N,P,X) function with the Nth argument
* value to the application-defined function.  ^N is zero for the left-most
* function argument.  ^If there is no metadata
* associated with the function argument, the sqlite3_get_auxdata(C,N) interface
* returns a NULL pointer.
*
* ^The sqlite3_set_auxdata(C,N,P,X) interface saves P as metadata for the N-th
* argument of the application-defined function.  ^Subsequent
* calls to sqlite3_get_auxdata(C,N) return P from the most recent
* sqlite3_set_auxdata(C,N,P,X) call if the metadata is still valid or
* NULL if the metadata has been discarded.
* ^After each call to sqlite3_set_auxdata(C,N,P,X) where X is not NULL,
* SQLite will invoke the destructor function X with parameter P exactly
* once, when the metadata is discarded.
* SQLite is free to discard the metadata at any time, including: <ul>
* <li> ^(when the corresponding function parameter changes)^, or
* <li> ^(when [sqlite3_reset()] or [sqlite3_finalize()] is called for the
*      SQL statement)^, or
* <li> ^(when sqlite3_set_auxdata() is invoked again on the same
*       parameter)^, or
* <li> ^(during the original sqlite3_set_auxdata() call when a memory 
*      allocation error occurs.)^ </ul>
*
* Note the last bullet in particular.  The destructor X in 
* sqlite3_set_auxdata(C,N,P,X) might be called immediately, before the
* sqlite3_set_auxdata() interface even returns.  Hence sqlite3_set_auxdata()
* should be called near the end of the function implementation and the
* function implementation should not make any use of P after
* sqlite3_set_auxdata() has been called.
*
* ^(In practice, metadata is preserved between function calls for
* function parameters that are compile-time constants, including literal
* values and [parameters] and expressions composed from the same.)^
*
* The value of the N parameter to these interfaces should be non-negative.
* Future enhancements may make use of negative N values to define new
* kinds of function caching behavior.
*
* These routines must be called from the same thread in which
* the SQL function is running.
```

<a id="sym-426395"></a>

## sqlite3_set_auxdata

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5035 · prototype

```
SQLITE_API void sqlite3_set_auxdata(sqlite3_context *,int N,void *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426396"></a>

## sqlite3_result_blob

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5182 · prototype

```
SQLITE_API void sqlite3_result_blob(sqlite3_context *,const void *,int,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Setting The Result Of An SQL Function
* METHOD: sqlite3_context
*
* These routines are used by the xFunc or xFinal callbacks that
* implement SQL functions and aggregates.  See
* [sqlite3_create_function()] and [sqlite3_create_function16()]
* for additional information.
*
* These functions work very much like the [parameter binding] family of
* functions used to bind values to host parameters in prepared statements.
* Refer to the [SQL parameter] documentation for additional information.
*
* ^The sqlite3_result_blob() interface sets the result from
* an application-defined function to be the BLOB whose content is pointed
* to by the second parameter and which is N bytes long where N is the
* third parameter.
*
* ^The sqlite3_result_zeroblob(C,N) and sqlite3_result_zeroblob64(C,N)
* interfaces set the result of the application-defined function to be
* a BLOB containing all zero bytes and N bytes in size.
*
* ^The sqlite3_result_double() interface sets the result from
* an application-defined function to be a floating point value specified
* by its 2nd argument.
*
* ^The sqlite3_result_error() and sqlite3_result_error16() functions
* cause the implemented SQL function to throw an exception.
* ^SQLite uses the string pointed to by the
* 2nd parameter of sqlite3_result_error() or sqlite3_result_error16()
* as the text of an error message.  ^SQLite interprets the error
* message string from sqlite3_result_error() as UTF-8. ^SQLite
* interprets the string from sqlite3_result_error16() as UTF-16 in native
* byte order.  ^If the third parameter to sqlite3_result_error()
* or sqlite3_result_error16() is negative then SQLite takes as the error
* message all text up through the first zero character.
* ^If the third parameter to sqlite3_result_error() or
* sqlite3_result_error16() is non-negative then SQLite takes that many
* bytes (not characters) from the 2nd parameter as the error message.
* ^The sqlite3_result_error() and sqlite3_result_error16()
* routines make a private copy of the error message text before
* they return.  Hence, the calling function can deallocate or
* modify the text after they return without harm.
* ^The sqlite3_result_error_code() function changes the error code
* returned by SQLite as a result of an error in a function.  ^By default,
* the error code is SQLITE_ERROR.  ^A subsequent call to sqlite3_result_error()
* or sqlite3_result_error16() resets the error code to SQLITE_ERROR.
*
* ^The sqlite3_result_error_toobig() interface causes SQLite to throw an
* error indicating that a string or BLOB is too long to represent.
*
* ^The sqlite3_result_error_nomem() interface causes SQLite to throw an
* error indicating that a memory allocation failed.
*
* ^The sqlite3_result_int() interface sets the return value
* of the application-defined function to be the 32-bit signed integer
* value given in the 2nd argument.
* ^The sqlite3_result_int64() interface sets the return value
* of the application-defined function to be the 64-bit signed integer
* value given in the 2nd argument.
*
* ^The sqlite3_result_null() interface sets the return value
* of the application-defined function to be NULL.
*
* ^The sqlite3_result_text(), sqlite3_result_text16(),
* sqlite3_result_text16le(), and sqlite3_result_text16be() interfaces
* set the return value of the application-defined function to be
* a text string which is represented as UTF-8, UTF-16 native byte order,
* UTF-16 little endian, or UTF-16 big endian, respectively.
* ^The sqlite3_result_text64() interface sets the return value of an
* application-defined function to be a text string in an encoding
* specified by the fifth (and last) parameter, which must be one
* of [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE].
* ^SQLite takes the text result from the application from
* the 2nd parameter of the sqlite3_result_text* interfaces.
* ^If the 3rd parameter to the sqlite3_result_text* interfaces
* is negative, then SQLite takes result text from the 2nd parameter
* through the first zero character.
* ^If the 3rd parameter to the sqlite3_result_text* interfaces
* is non-negative, then as many bytes (not characters) of the text
* pointed to by the 2nd parameter are taken as the application-defined
* function result.  If the 3rd parameter is non-negative, then it
* must be the byte offset into the string where the NUL terminator would
* appear if the string where NUL terminated.  If any NUL characters occur
* in the string at a byte offset that is less than the value of the 3rd
* parameter, then the resulting string will contain embedded NULs and the
* result of expressions operating on strings with embedded NULs is undefined.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is a non-NULL pointer, then SQLite calls that
* function as the destructor on the text or BLOB result when it has
* finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces or to
* sqlite3_result_blob is the special constant SQLITE_STATIC, then SQLite
* assumes that the text or BLOB result is in constant space and does not
* copy the content of the parameter nor call a destructor on the content
* when it has finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is the special constant SQLITE_TRANSIENT
* then SQLite makes a copy of the result into space obtained
* from [sqlite3_malloc()] before it returns.
*
* ^The sqlite3_result_value() interface sets the result of
* the application-defined function to be a copy of the
* [unprotected sqlite3_value] object specified by the 2nd parameter.  ^The
* sqlite3_result_value() interface makes a copy of the [sqlite3_value]
* so that the [sqlite3_value] specified in the parameter may change or
* be deallocated after sqlite3_result_value() returns without harm.
* ^A [protected sqlite3_value] object may always be used where an
* [unprotected sqlite3_value] object is required, so either
* kind of [sqlite3_value] object can be used with this interface.
*
* ^The sqlite3_result_pointer(C,P,T,D) interface sets the result to an
* SQL NULL value, just like [sqlite3_result_null(C)], except that it
* also associates the host-language pointer P or type T with that 
* NULL value such that the pointer can be retrieved within an
* [application-defined SQL function] using [sqlite3_value_pointer()].
* ^If the D parameter is not NULL, then it is a pointer to a destructor
* for the P parameter.  ^SQLite invokes D with P as its only argument
* when SQLite is finished with P.  The T parameter should be a static
* string and preferably a string literal. The sqlite3_result_pointer()
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* If these routines are called from within the different thread
* than the one containing the application-defined function that received
* the [sqlite3_context] pointer, the results are undefined.
```

<a id="sym-426397"></a>

## sqlite3_result_blob64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5183 · prototype

```
SQLITE_API void sqlite3_result_blob64(sqlite3_context *,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426398"></a>

## sqlite3_result_double

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5185 · prototype

```
SQLITE_API void sqlite3_result_double(sqlite3_context *,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-426399"></a>

## sqlite3_result_error

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5186 · prototype

```
SQLITE_API void sqlite3_result_error(sqlite3_context *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426400"></a>

## sqlite3_result_error16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5187 · prototype

```
SQLITE_API void sqlite3_result_error16(sqlite3_context *,const void *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426401"></a>

## sqlite3_result_error_toobig

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5188 · prototype

```
SQLITE_API void sqlite3_result_error_toobig(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426402"></a>

## sqlite3_result_error_nomem

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5189 · prototype

```
SQLITE_API void sqlite3_result_error_nomem(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426403"></a>

## sqlite3_result_error_code

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5190 · prototype

```
SQLITE_API void sqlite3_result_error_code(sqlite3_context *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426404"></a>

## sqlite3_result_int

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5191 · prototype

```
SQLITE_API void sqlite3_result_int(sqlite3_context *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426405"></a>

## sqlite3_result_int64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5192 · prototype

```
SQLITE_API void sqlite3_result_int64(sqlite3_context *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-426406"></a>

## sqlite3_result_null

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5193 · prototype

```
SQLITE_API void sqlite3_result_null(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426407"></a>

## sqlite3_result_text

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5194 · prototype

```
SQLITE_API void sqlite3_result_text(sqlite3_context *,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426408"></a>

## sqlite3_result_text64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5195 · prototype

```
SQLITE_API void sqlite3_result_text64(sqlite3_context *,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-426409"></a>

## sqlite3_result_text16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5197 · prototype

```
SQLITE_API void sqlite3_result_text16(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426410"></a>

## sqlite3_result_text16le

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5198 · prototype

```
SQLITE_API void sqlite3_result_text16le(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426411"></a>

## sqlite3_result_text16be

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5199 · prototype

```
SQLITE_API void sqlite3_result_text16be(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426412"></a>

## sqlite3_result_value

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5200 · prototype

```
SQLITE_API void sqlite3_result_value(sqlite3_context *,sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426413"></a>

## sqlite3_result_pointer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5201 · prototype

```
SQLITE_API void sqlite3_result_pointer(sqlite3_context *,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426414"></a>

## sqlite3_result_zeroblob

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5202 · prototype

```
SQLITE_API void sqlite3_result_zeroblob(sqlite3_context *,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-426415"></a>

## sqlite3_result_zeroblob64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5203 · prototype

```
SQLITE_API int sqlite3_result_zeroblob64(sqlite3_context *,sqlite3_uint64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-426416"></a>

## sqlite3_result_subtype

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5218 · prototype

```
SQLITE_API void sqlite3_result_subtype(sqlite3_context *,unsigned int)
```

Комментарий исходника

```
* CAPI3REF: Setting The Subtype Of An SQL Function
* METHOD: sqlite3_context
*
* The sqlite3_result_subtype(C,T) function causes the subtype of
* the result from the [application-defined SQL function] with 
* [sqlite3_context] C to be the value T.  Only the lower 8 bits 
* of the subtype T are preserved in current versions of SQLite;
* higher order bits are discarded.
* The number of subtype bytes preserved by SQLite might increase
* in future releases of SQLite.
```

<a id="sym-426417"></a>

## sqlite3_create_collation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5300 · prototype

```
SQLITE_API int sqlite3_create_collation(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

Комментарий исходника

```
* CAPI3REF: Define New Collating Sequences
* METHOD: sqlite3
*
* ^These functions add, remove, or modify a [collation] associated
* with the [database connection] specified as the first argument.
*
* ^The name of the collation is a UTF-8 string
* for sqlite3_create_collation() and sqlite3_create_collation_v2()
* and a UTF-16 string in native byte order for sqlite3_create_collation16().
* ^Collation names that compare equal according to [sqlite3_strnicmp()] are
* considered to be the same name.
*
* ^(The third argument (eTextRep) must be one of the constants:
* <ul>
* <li> [SQLITE_UTF8],
* <li> [SQLITE_UTF16LE],
* <li> [SQLITE_UTF16BE],
* <li> [SQLITE_UTF16], or
* <li> [SQLITE_UTF16_ALIGNED].
* </ul>)^
* ^The eTextRep argument determines the encoding of strings passed
* to the collating function callback, xCallback.
* ^The [SQLITE_UTF16] and [SQLITE_UTF16_ALIGNED] values for eTextRep
* force strings to be UTF16 with native byte order.
* ^The [SQLITE_UTF16_ALIGNED] value for eTextRep forces strings to begin
* on an even byte address.
*
* ^The fourth argument, pArg, is an application data pointer that is passed
* through as the first argument to the collating function callback.
*
* ^The fifth argument, xCallback, is a pointer to the collating function.
* ^Multiple collating functions can be registered using the same name but
* with different eTextRep parameters and SQLite will use whichever
* function requires the least amount of data transformation.
* ^If the xCallback argument is NULL then the collating function is
* deleted.  ^When all collating functions having the same name are deleted,
* that collation is no longer usable.
*
* ^The collating function callback is invoked with a copy of the pArg 
* application data pointer and with two strings in the encoding specified
* by the eTextRep argument.  The collating function must return an
* integer that is negative, zero, or positive
* if the first string is less than, equal to, or greater than the second,
* respectively.  A collating function must always return the same answer
* given the same inputs.  If two or more collating functions are registered
* to the same collation name (using different eTextRep values) then all
* must give an equivalent answer when invoked with equivalent strings.
* The collating function must obey the following properties for all
* strings A, B, and C:
*
* <ol>
* <li> If A==B then B==A.
* <li> If A==B and B==C then A==C.
* <li> If A&lt;B THEN B&gt;A.
* <li> If A&lt;B and B&lt;C then A&lt;C.
* </ol>
*
* If a collating function fails any of the above constraints and that
* collating function is  registered and used, then the behavior of SQLite
* is undefined.
*
* ^The sqlite3_create_collation_v2() works like sqlite3_create_collation()
* with the addition that the xDestroy callback is invoked on pArg when
* the collating function is deleted.
* ^Collating functions are deleted when they are overridden by later
* calls to the collation creation functions or when the
* [database connection] is closed using [sqlite3_close()].
*
* ^The xDestroy callback is <u>not</u> called if the 
* sqlite3_create_collation_v2() function fails.  Applications that invoke
* sqlite3_create_collation_v2() with a non-NULL xDestroy argument should 
* check the return code and dispose of the application data pointer
* themselves rather than expecting SQLite to deal with it for them.
* This is different from every other SQLite interface.  The inconsistency 
* is unfortunate but cannot be changed without breaking backwards 
* compatibility.
*
* See also:  [sqlite3_collation_needed()] and [sqlite3_collation_needed16()].
```

<a id="sym-426418"></a>

## sqlite3_create_collation_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5307 · prototype

```
SQLITE_API int sqlite3_create_collation_v2(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426419"></a>

## sqlite3_create_collation16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5315 · prototype

```
SQLITE_API int sqlite3_create_collation16(sqlite3 *,const void * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426420"></a>

## sqlite3_collation_needed

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5350 · prototype

```
SQLITE_API int sqlite3_collation_needed(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const char *))
```

Комментарий исходника

```
* CAPI3REF: Collation Needed Callbacks
* METHOD: sqlite3
*
* ^To avoid having to register all collation sequences before a database
* can be used, a single callback function may be registered with the
* [database connection] to be invoked whenever an undefined collation
* sequence is required.
*
* ^If the function is registered using the sqlite3_collation_needed() API,
* then it is passed the names of undefined collation sequences as strings
* encoded in UTF-8. ^If sqlite3_collation_needed16() is used,
* the names are passed as UTF-16 in machine native byte order.
* ^A call to either function replaces the existing collation-needed callback.
*
* ^(When the callback is invoked, the first argument passed is a copy
* of the second argument to sqlite3_collation_needed() or
* sqlite3_collation_needed16().  The second argument is the database
* connection.  The third argument is one of [SQLITE_UTF8], [SQLITE_UTF16BE],
* or [SQLITE_UTF16LE], indicating the most desirable form of the collation
* sequence function required.  The fourth parameter is the name of the
* required collation sequence.)^
*
* The callback function should register the desired collation using
* [sqlite3_create_collation()], [sqlite3_create_collation16()], or
* [sqlite3_create_collation_v2()].
```

<a id="sym-426421"></a>

## sqlite3_collation_needed16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5355 · prototype

```
SQLITE_API int sqlite3_collation_needed16(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426422"></a>

## sqlite3_key

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5369 · prototype

```
SQLITE_API int sqlite3_key(sqlite3 * db,const void * pKey,int nKey)
```

Комментарий исходника

```
* Specify the key for an encrypted database.  This routine should be
* called right after sqlite3_open().
*
* The code to implement this API is not available in the public release
* of SQLite.
```

<a id="sym-426423"></a>

## sqlite3_key_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5373 · prototype

```
SQLITE_API int sqlite3_key_v2(sqlite3 * db,const char * zDbName,const void * pKey,int nKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-426424"></a>

## sqlite3_rekey

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5387 · prototype

```
SQLITE_API int sqlite3_rekey(sqlite3 * db,const void * pKey,int nKey)
```

Комментарий исходника

```
* Change the key on an open database.  If the current database is not
* encrypted, this routine will encrypt it.  If pNew==0 or nNew==0, the
* database is decrypted.
*
* The code to implement this API is not available in the public release
* of SQLite.
```

<a id="sym-426425"></a>

## sqlite3_rekey_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5391 · prototype

```
SQLITE_API int sqlite3_rekey_v2(sqlite3 * db,const char * zDbName,const void * pKey,int nKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-426426"></a>

## sqlite3_activate_see

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5401 · prototype

```
SQLITE_API void sqlite3_activate_see(const char * zPassPhrase)
```

Комментарий исходника

```
* Specify the activation key for a SEE database.  Unless 
* activated, none of the SEE routines will work.
```

<a id="sym-426427"></a>

## sqlite3_activate_cerod

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5411 · prototype

```
SQLITE_API void sqlite3_activate_cerod(const char * zPassPhrase)
```

Комментарий исходника

```
* Specify the activation key for a CEROD database.  Unless 
* activated, none of the CEROD routines will work.
```

<a id="sym-426428"></a>

## sqlite3_sleep

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5433 · prototype

```
SQLITE_API int sqlite3_sleep(int)
```

Комментарий исходника

```
* CAPI3REF: Suspend Execution For A Short Time
*
* The sqlite3_sleep() function causes the current thread to suspend execution
* for at least a number of milliseconds specified in its parameter.
*
* If the operating system does not support sleep requests with
* millisecond time resolution, then the time will be rounded up to
* the nearest second. The number of milliseconds of sleep actually
* requested from the operating system is returned.
*
* ^SQLite implements this interface by calling the xSleep()
* method of the default [sqlite3_vfs] object.  If the xSleep() method
* of the default VFS is not implemented correctly, or not implemented at
* all, then the behavior of sqlite3_sleep() may deviate from the description
* in the previous paragraphs.
```

<a id="sym-426429"></a>

## sqlite3_win32_set_directory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5549 · prototype

```
SQLITE_API int sqlite3_win32_set_directory(unsigned long type,void * zValue)
```

Комментарий исходника

```
* CAPI3REF: Win32 Specific Interface
*
* These interfaces are available only on Windows.  The
* [sqlite3_win32_set_directory] interface is used to set the value associated
* with the [sqlite3_temp_directory] or [sqlite3_data_directory] variable, to
* zValue, depending on the value of the type parameter.  The zValue parameter
* should be NULL to cause the previous value to be freed via [sqlite3_free];
* a non-NULL value will be copied into memory obtained from [sqlite3_malloc]
* prior to being used.  The [sqlite3_win32_set_directory] interface returns
* [SQLITE_OK] to indicate success, [SQLITE_ERROR] if the type is unsupported,
* or [SQLITE_NOMEM] if memory could not be allocated.  The value of the
* [sqlite3_data_directory] variable is intended to act as a replacement for
* the current directory on the sub-platforms of Win32 where that concept is
* not present, e.g. WinRT and UWP.  The [sqlite3_win32_set_directory8] and
* [sqlite3_win32_set_directory16] interfaces behave exactly the same as the
* sqlite3_win32_set_directory interface except the string parameter must be
* UTF-8 or UTF-16, respectively.
```

<a id="sym-426430"></a>

## sqlite3_win32_set_directory8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5553 · prototype

```
SQLITE_API int sqlite3_win32_set_directory8(unsigned long type,const char * zValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-426431"></a>

## sqlite3_win32_set_directory16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5554 · prototype

```
SQLITE_API int sqlite3_win32_set_directory16(unsigned long type,const void * zValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-426432"></a>

## sqlite3_get_autocommit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5587 · prototype

```
SQLITE_API int sqlite3_get_autocommit(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Test For Auto-Commit Mode
* KEYWORDS: {autocommit mode}
* METHOD: sqlite3
*
* ^The sqlite3_get_autocommit() interface returns non-zero or
* zero if the given database connection is or is not in autocommit mode,
* respectively.  ^Autocommit mode is on by default.
* ^Autocommit mode is disabled by a [BEGIN] statement.
* ^Autocommit mode is re-enabled by a [COMMIT] or [ROLLBACK].
*
* If certain kinds of errors occur on a statement within a multi-statement
* transaction (errors including [SQLITE_FULL], [SQLITE_IOERR],
* [SQLITE_NOMEM], [SQLITE_BUSY], and [SQLITE_INTERRUPT]) then the
* transaction might be rolled back automatically.  The only way to
* find out whether SQLite automatically rolled back the transaction after
* an error is to use this function.
*
* If another thread changes the autocommit status of the database
* connection while this routine is running, then the return value
* is undefined.
```

<a id="sym-426433"></a>

## sqlite3_db_handle

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5600 · prototype

```
SQLITE_API sqlite3 * sqlite3_db_handle(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Find The Database Handle Of A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^The sqlite3_db_handle interface returns the [database connection] handle
* to which a [prepared statement] belongs.  ^The [database connection]
* returned by sqlite3_db_handle is the same [database connection]
* that was the first argument
* to the [sqlite3_prepare_v2()] call (or its variants) that was used to
* create the statement in the first place.
```

<a id="sym-426434"></a>

## sqlite3_db_filename

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5617 · prototype

```
SQLITE_API const char * sqlite3_db_filename(sqlite3 * db,const char * zDbName)
```

Комментарий исходника

```
* CAPI3REF: Return The Filename For A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_filename(D,N) interface returns a pointer to a filename
* associated with database N of connection D.  ^The main database file
* has the name "main".  If there is no attached database N on the database
* connection D, or if database N is a temporary or in-memory database, then
* a NULL pointer is returned.
*
* ^The filename returned by this function is the output of the
* xFullPathname method of the [VFS].  ^In other words, the filename
* will be an absolute pathname, even if the filename used
* to open the database originally was a URI or relative pathname.
```

<a id="sym-426435"></a>

## sqlite3_db_readonly

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5627 · prototype

```
SQLITE_API int sqlite3_db_readonly(sqlite3 * db,const char * zDbName)
```

Комментарий исходника

```
* CAPI3REF: Determine if a database is read-only
* METHOD: sqlite3
*
* ^The sqlite3_db_readonly(D,N) interface returns 1 if the database N
* of connection D is read-only, 0 if it is read/write, or -1 if N is not
* the name of a database on connection D.
```

<a id="sym-426436"></a>

## sqlite3_next_stmt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5643 · prototype

```
SQLITE_API sqlite3_stmt * sqlite3_next_stmt(sqlite3 * pDb,sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Find the next prepared statement
* METHOD: sqlite3
*
* ^This interface returns a pointer to the next [prepared statement] after
* pStmt associated with the [database connection] pDb.  ^If pStmt is NULL
* then this interface returns a pointer to the first prepared statement
* associated with the database connection pDb.  ^If no prepared statement
* satisfies the conditions of this routine, it returns NULL.
*
* The [database connection] pointer D in a call to
* [sqlite3_next_stmt(D,S)] must refer to an open database
* connection and in particular must not be a NULL pointer.
```

<a id="sym-426437"></a>

## sqlite3_commit_hook

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5692 · prototype

```
SQLITE_API void * sqlite3_commit_hook(sqlite3 *,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Commit And Rollback Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_commit_hook() interface registers a callback
* function to be invoked whenever a transaction is [COMMIT | committed].
* ^Any callback set by a previous call to sqlite3_commit_hook()
* for the same database connection is overridden.
* ^The sqlite3_rollback_hook() interface registers a callback
* function to be invoked whenever a transaction is [ROLLBACK | rolled back].
* ^Any callback set by a previous call to sqlite3_rollback_hook()
* for the same database connection is overridden.
* ^The pArg argument is passed through to the callback.
* ^If the callback on a commit hook function returns non-zero,
* then the commit is converted into a rollback.
*
* ^The sqlite3_commit_hook(D,C,P) and sqlite3_rollback_hook(D,C,P) functions
* return the P argument from the previous call of the same function
* on the same [database connection] D, or NULL for
* the first call for each function on D.
*
* The commit and rollback hook callbacks are not reentrant.
* The callback implementation must not do anything that will modify
* the database connection that invoked the callback.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the commit
* or rollback hook in the first place.
* Note that running any other SQL statements, including SELECT statements,
* or merely calling [sqlite3_prepare_v2()] and [sqlite3_step()] will modify
* the database connections for the meaning of "modify" in this paragraph.
*
* ^Registering a NULL function disables the callback.
*
* ^When the commit hook callback routine returns zero, the [COMMIT]
* operation is allowed to continue normally.  ^If the commit hook
* returns non-zero, then the [COMMIT] is converted into a [ROLLBACK].
* ^The rollback hook is invoked on a rollback that results from a commit
* hook returning non-zero, just as it would be with any other rollback.
*
* ^For the purposes of this API, a transaction is said to have been
* rolled back if an explicit "ROLLBACK" statement is executed, or
* an error or constraint causes an implicit rollback to occur.
* ^The rollback callback is not invoked if a transaction is
* automatically rolled back because the database connection is closed.
*
* See also the [sqlite3_update_hook()] interface.
```

<a id="sym-426438"></a>

## sqlite3_rollback_hook

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5693 · prototype

```
SQLITE_API void * sqlite3_rollback_hook(sqlite3 *,void (*)(void *),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426439"></a>

## sqlite3_update_hook

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5744 · prototype

```
SQLITE_API void * sqlite3_update_hook(sqlite3 *,void (*)(void *,int,char const *,char const *,sqlite3_int64),void *)
```

Комментарий исходника

```
* CAPI3REF: Data Change Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_update_hook() interface registers a callback function
* with the [database connection] identified by the first argument
* to be invoked whenever a row is updated, inserted or deleted in
* a [rowid table].
* ^Any callback set by a previous call to this function
* for the same database connection is overridden.
*
* ^The second argument is a pointer to the function to invoke when a
* row is updated, inserted or deleted in a rowid table.
* ^The first argument to the callback is a copy of the third argument
* to sqlite3_update_hook().
* ^The second callback argument is one of [SQLITE_INSERT], [SQLITE_DELETE],
* or [SQLITE_UPDATE], depending on the operation that caused the callback
* to be invoked.
* ^The third and fourth arguments to the callback contain pointers to the
* database and table name containing the affected row.
* ^The final callback parameter is the [rowid] of the row.
* ^In the case of an update, this is the [rowid] after the update takes place.
*
* ^(The update hook is not invoked when internal system tables are
* modified (i.e. sqlite_master and sqlite_sequence).)^
* ^The update hook is not invoked when [WITHOUT ROWID] tables are modified.
*
* ^In the current implementation, the update hook
* is not invoked when conflicting rows are deleted because of an
* [ON CONFLICT | ON CONFLICT REPLACE] clause.  ^Nor is the update hook
* invoked when rows are deleted using the [truncate optimization].
* The exceptions defined in this paragraph might change in a future
* release of SQLite.
*
* The update hook implementation must not do anything that will modify
* the database connection that invoked the update hook.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the update hook.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^The sqlite3_update_hook(D,C,P) function
* returns the P argument from the previous call
* on the same [database connection] D, or NULL for
* the first call on D.
*
* See also the [sqlite3_commit_hook()], [sqlite3_rollback_hook()],
* and [sqlite3_preupdate_hook()] interfaces.
```

<a id="sym-426440"></a>

## sqlite3_enable_shared_cache

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5785 · prototype

```
SQLITE_API int sqlite3_enable_shared_cache(int)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Shared Pager Cache
*
* ^(This routine enables or disables the sharing of the database cache
* and schema data structures between [database connection | connections]
* to the same database. Sharing is enabled if the argument is true
* and disabled if the argument is false.)^
*
* ^Cache sharing is enabled and disabled for an entire process.
* This is a change as of SQLite [version 3.5.0] ([dateof:3.5.0]). 
* In prior versions of SQLite,
* sharing was enabled or disabled for each thread separately.
*
* ^(The cache sharing mode set by this interface effects all subsequent
* calls to [sqlite3_open()], [sqlite3_open_v2()], and [sqlite3_open16()].
* Existing database connections continue use the sharing mode
* that was in effect at the time they were opened.)^
*
* ^(This routine returns [SQLITE_OK] if shared cache was enabled or disabled
* successfully.  An [error code] is returned otherwise.)^
*
* ^Shared cache is disabled by default. But this might change in
* future releases of SQLite.  Applications that care about shared
* cache setting should set it explicitly.
*
* Note: This method is disabled on MacOS X 10.7 and iOS version 5.0
* and will always return SQLITE_MISUSE. On those systems, 
* shared cache mode should be enabled per-database connection via 
* [sqlite3_open_v2()] with [SQLITE_OPEN_SHAREDCACHE].
*
* This interface is threadsafe on processors where writing a
* 32-bit integer is atomic.
*
* See Also:  [SQLite Shared-Cache Mode]
```

<a id="sym-426441"></a>

## sqlite3_release_memory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5801 · prototype

```
SQLITE_API int sqlite3_release_memory(int)
```

Комментарий исходника

```
* CAPI3REF: Attempt To Free Heap Memory
*
* ^The sqlite3_release_memory() interface attempts to free N bytes
* of heap memory by deallocating non-essential memory allocations
* held by the database library.   Memory used to cache database
* pages to improve performance is an example of non-essential memory.
* ^sqlite3_release_memory() returns the number of bytes actually freed,
* which might be more or less than the amount requested.
* ^The sqlite3_release_memory() routine is a no-op returning zero
* if SQLite is not compiled with [SQLITE_ENABLE_MEMORY_MANAGEMENT].
*
* See also: [sqlite3_db_release_memory()]
```

<a id="sym-426442"></a>

## sqlite3_db_release_memory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5815 · prototype

```
SQLITE_API int sqlite3_db_release_memory(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Free Memory Used By A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_release_memory(D) interface attempts to free as much heap
* memory as possible from database connection D. Unlike the
* [sqlite3_release_memory()] interface, this interface is in effect even
* when the [SQLITE_ENABLE_MEMORY_MANAGEMENT] compile-time option is
* omitted.
*
* See also: [sqlite3_release_memory()]
```

<a id="sym-426443"></a>

## sqlite3_soft_heap_limit64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5868 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_soft_heap_limit64(sqlite3_int64 N)
```

Комментарий исходника

```
* CAPI3REF: Impose A Limit On Heap Size
*
* ^The sqlite3_soft_heap_limit64() interface sets and/or queries the
* soft limit on the amount of heap memory that may be allocated by SQLite.
* ^SQLite strives to keep heap memory utilization below the soft heap
* limit by reducing the number of pages held in the page cache
* as heap memory usages approaches the limit.
* ^The soft heap limit is "soft" because even though SQLite strives to stay
* below the limit, it will exceed the limit rather than generate
* an [SQLITE_NOMEM] error.  In other words, the soft heap limit 
* is advisory only.
*
* ^The return value from sqlite3_soft_heap_limit64() is the size of
* the soft heap limit prior to the call, or negative in the case of an
* error.  ^If the argument N is negative
* then no change is made to the soft heap limit.  Hence, the current
* size of the soft heap limit can be determined by invoking
* sqlite3_soft_heap_limit64() with a negative argument.
*
* ^If the argument N is zero then the soft heap limit is disabled.
*
* ^(The soft heap limit is not enforced in the current implementation
* if one or more of following conditions are true:
*
* <ul>
* <li> The soft heap limit is set to zero.
* <li> Memory accounting is disabled using a combination of the
*      [sqlite3_config]([SQLITE_CONFIG_MEMSTATUS],...) start-time option and
*      the [SQLITE_DEFAULT_MEMSTATUS] compile-time option.
* <li> An alternative page cache implementation is specified using
*      [sqlite3_config]([SQLITE_CONFIG_PCACHE2],...).
* <li> The page cache allocates from its own memory pool supplied
*      by [sqlite3_config]([SQLITE_CONFIG_PAGECACHE],...) rather than
*      from the heap.
* </ul>)^
*
* Beginning with SQLite [version 3.7.3] ([dateof:3.7.3]), 
* the soft heap limit is enforced
* regardless of whether or not the [SQLITE_ENABLE_MEMORY_MANAGEMENT]
* compile-time option is invoked.  With [SQLITE_ENABLE_MEMORY_MANAGEMENT],
* the soft heap limit is enforced on every memory allocation.  Without
* [SQLITE_ENABLE_MEMORY_MANAGEMENT], the soft heap limit is only enforced
* when memory is allocated by the page cache.  Testing suggests that because
* the page cache is the predominate memory user in SQLite, most
* applications will achieve adequate soft heap limit enforcement without
* the use of [SQLITE_ENABLE_MEMORY_MANAGEMENT].
*
* The circumstances under which SQLite will enforce the soft heap limit may
* changes in future releases of SQLite.
```

<a id="sym-426444"></a>

## sqlite3_soft_heap_limit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5879 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_soft_heap_limit(int N)
```

Комментарий исходника

```
* CAPI3REF: Deprecated Soft Heap Limit Interface
* DEPRECATED
*
* This is a deprecated version of the [sqlite3_soft_heap_limit64()]
* interface.  This routine is provided for historical compatibility
* only.  All new applications should use the
* [sqlite3_soft_heap_limit64()] interface rather than this one.
```

<a id="sym-426445"></a>

## sqlite3_table_column_metadata

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 5951 · prototype

```
SQLITE_API int sqlite3_table_column_metadata(sqlite3 * db,const char * zDbName,const char * zTableName,const char * zColumnName,char const ** pzDataType,char const ** pzCollSeq,int * pNotNull,int * pPrimaryKey,int * pAutoinc)
```

Комментарий исходника

```
* CAPI3REF: Extract Metadata About A Column Of A Table
* METHOD: sqlite3
*
* ^(The sqlite3_table_column_metadata(X,D,T,C,....) routine returns
* information about column C of table T in database D
* on [database connection] X.)^  ^The sqlite3_table_column_metadata()
* interface returns SQLITE_OK and fills in the non-NULL pointers in
* the final five arguments with appropriate values if the specified
* column exists.  ^The sqlite3_table_column_metadata() interface returns
* SQLITE_ERROR and if the specified column does not exist.
* ^If the column-name parameter to sqlite3_table_column_metadata() is a
* NULL pointer, then this routine simply checks for the existence of the
* table and returns SQLITE_OK if the table exists and SQLITE_ERROR if it
* does not.  If the table name parameter T in a call to
* sqlite3_table_column_metadata(X,D,T,C,...) is NULL then the result is
* undefined behavior.
*
* ^The column is identified by the second, third and fourth parameters to
* this function. ^(The second parameter is either the name of the database
* (i.e. "main", "temp", or an attached database) containing the specified
* table or NULL.)^ ^If it is NULL, then all attached databases are searched
* for the table using the same algorithm used by the database engine to
* resolve unqualified table references.
*
* ^The third and fourth parameters to this function are the table and column
* name of the desired column, respectively.
*
* ^Metadata is returned by writing to the memory locations passed as the 5th
* and subsequent parameters to this function. ^Any of these arguments may be
* NULL, in which case the corresponding element of metadata is omitted.
*
* ^(<blockquote>
* <table border="1">
* <tr><th> Parameter <th> Output<br>Type <th>  Description
*
* <tr><td> 5th <td> const char* <td> Data type
* <tr><td> 6th <td> const char* <td> Name of default collation sequence
* <tr><td> 7th <td> int         <td> True if column has a NOT NULL constraint
* <tr><td> 8th <td> int         <td> True if column is part of the PRIMARY KEY
* <tr><td> 9th <td> int         <td> True if column is [AUTOINCREMENT]
* </table>
* </blockquote>)^
*
* ^The memory pointed to by the character pointers returned for the
* declaration type and collation sequence is valid until the next
* call to any SQLite API function.
*
* ^If the specified table is actually a view, an [error code] is returned.
*
* ^If the specified column is "rowid", "oid" or "_rowid_" and the table 
* is not a [WITHOUT ROWID] table and an
* [INTEGER PRIMARY KEY] column has been explicitly declared, then the output
* parameters are set for the explicitly declared column. ^(If there is no
* [INTEGER PRIMARY KEY] column, then the outputs
* for the [rowid] are set as follows:
*
* <pre>
*     data type: "INTEGER"
*     collation sequence: "BINARY"
*     not null: 0
*     primary key: 1
*     auto increment: 0
* </pre>)^
*
* ^This function causes all database schemas to be read from disk and
* parsed, if that has not already been done, and returns an error if
* any errors are encountered while loading the schema.
```

<a id="sym-426446"></a>

## sqlite3_load_extension

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6007 · prototype

```
SQLITE_API int sqlite3_load_extension(sqlite3 * db,const char * zFile,const char * zProc,char ** pzErrMsg)
```

Комментарий исходника

```
* CAPI3REF: Load An Extension
* METHOD: sqlite3
*
* ^This interface loads an SQLite extension library from the named file.
*
* ^The sqlite3_load_extension() interface attempts to load an
* [SQLite extension] library contained in the file zFile.  If
* the file cannot be loaded directly, attempts are made to load
* with various operating-system specific extensions added.
* So for example, if "samplelib" cannot be loaded, then names like
* "samplelib.so" or "samplelib.dylib" or "samplelib.dll" might
* be tried also.
*
* ^The entry point is zProc.
* ^(zProc may be 0, in which case SQLite will try to come up with an
* entry point name on its own.  It first tries "sqlite3_extension_init".
* If that does not work, it constructs a name "sqlite3_X_init" where the
* X is consists of the lower-case equivalent of all ASCII alphabetic
* characters in the filename from the last "/" to the first following
* "." and omitting any initial "lib".)^
* ^The sqlite3_load_extension() interface returns
* [SQLITE_OK] on success and [SQLITE_ERROR] if something goes wrong.
* ^If an error occurs and pzErrMsg is not 0, then the
* [sqlite3_load_extension()] interface shall attempt to
* fill *pzErrMsg with error message text stored in memory
* obtained from [sqlite3_malloc()]. The calling function
* should free this memory by calling [sqlite3_free()].
*
* ^Extension loading must be enabled using
* [sqlite3_enable_load_extension()] or
* [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],1,NULL)
* prior to calling this API,
* otherwise an error will be returned.
*
* <b>Security warning:</b> It is recommended that the 
* [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method be used to enable only this
* interface.  The use of the [sqlite3_enable_load_extension()] interface
* should be avoided.  This will keep the SQL function [load_extension()]
* disabled and prevent SQL injections from giving attackers
* access to extension loading capabilities.
*
* See also the [load_extension() SQL function].
```

<a id="sym-426447"></a>

## sqlite3_enable_load_extension

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6039 · prototype

```
SQLITE_API int sqlite3_enable_load_extension(sqlite3 * db,int onoff)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extension Loading
* METHOD: sqlite3
*
* ^So as not to open security holes in older applications that are
* unprepared to deal with [extension loading], and as a means of disabling
* [extension loading] while evaluating user-entered SQL, the following API
* is provided to turn the [sqlite3_load_extension()] mechanism on and off.
*
* ^Extension loading is off by default.
* ^Call the sqlite3_enable_load_extension() routine with onoff==1
* to turn extension loading on and call it with onoff==0 to turn
* it back off again.
*
* ^This interface enables or disables both the C-API
* [sqlite3_load_extension()] and the SQL function [load_extension()].
* ^(Use [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],..)
* to enable or disable only the C-API.)^
*
* <b>Security warning:</b> It is recommended that extension loading
* be disabled using the [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method
* rather than this interface, so the [load_extension()] SQL function
* remains disabled. This will prevent SQL injections from giving attackers
* access to extension loading capabilities.
```

<a id="sym-426448"></a>

## sqlite3_auto_extension

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6077 · prototype

```
SQLITE_API int sqlite3_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Automatically Load Statically Linked Extensions
*
* ^This interface causes the xEntryPoint() function to be invoked for
* each new [database connection] that is created.  The idea here is that
* xEntryPoint() is the entry point for a statically linked [SQLite extension]
* that is to be automatically loaded into all new database connections.
*
* ^(Even though the function prototype shows that xEntryPoint() takes
* no arguments and returns void, SQLite invokes xEntryPoint() with three
* arguments and expects an integer result as if the signature of the
* entry point where as follows:
*
* <blockquote><pre>
* &nbsp;  int xEntryPoint(
* &nbsp;    sqlite3 *db,
* &nbsp;    const char **pzErrMsg,
* &nbsp;    const struct sqlite3_api_routines *pThunk
* &nbsp;  );
* </pre></blockquote>)^
*
* If the xEntryPoint routine encounters an error, it should make *pzErrMsg
* point to an appropriate error message (obtained from [sqlite3_mprintf()])
* and return an appropriate [error code].  ^SQLite ensures that *pzErrMsg
* is NULL before calling the xEntryPoint().  ^SQLite will invoke
* [sqlite3_free()] on *pzErrMsg after xEntryPoint() returns.  ^If any
* xEntryPoint() returns an error, the [sqlite3_open()], [sqlite3_open16()],
* or [sqlite3_open_v2()] call that provoked the xEntryPoint() will fail.
*
* ^Calling sqlite3_auto_extension(X) with an entry point X that is already
* on the list of automatic extensions is a harmless no-op. ^No entry point
* will be called more than once for each database connection that is opened.
*
* See also: [sqlite3_reset_auto_extension()]
* and [sqlite3_cancel_auto_extension()]
```

<a id="sym-426449"></a>

## sqlite3_cancel_auto_extension

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6089 · prototype

```
SQLITE_API int sqlite3_cancel_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Cancel Automatic Extension Loading
*
* ^The [sqlite3_cancel_auto_extension(X)] interface unregisters the
* initialization routine X that was registered using a prior call to
* [sqlite3_auto_extension(X)].  ^The [sqlite3_cancel_auto_extension(X)]
* routine returns 1 if initialization routine X was successfully 
* unregistered and it returns 0 if X was not on the list of initialization
* routines.
```

<a id="sym-426450"></a>

## sqlite3_reset_auto_extension

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6097 · prototype

```
SQLITE_API void sqlite3_reset_auto_extension(void)
```

Комментарий исходника

```
* CAPI3REF: Reset Automatic Extension Loading
*
* ^This interface disables all automatic extensions previously
* registered using [sqlite3_auto_extension()].
```

<a id="sym-426451"></a>

## sqlite3_create_module

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6353 · prototype

```
SQLITE_API int sqlite3_create_module(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData)
```

Комментарий исходника

```
* CAPI3REF: Register A Virtual Table Implementation
* METHOD: sqlite3
*
* ^These routines are used to register a new [virtual table module] name.
* ^Module names must be registered before
* creating a new [virtual table] using the module and before using a
* preexisting [virtual table] for the module.
*
* ^The module name is registered on the [database connection] specified
* by the first parameter.  ^The name of the module is given by the 
* second parameter.  ^The third parameter is a pointer to
* the implementation of the [virtual table module].   ^The fourth
* parameter is an arbitrary client data pointer that is passed through
* into the [xCreate] and [xConnect] methods of the virtual table module
* when a new virtual table is be being created or reinitialized.
*
* ^The sqlite3_create_module_v2() interface has a fifth parameter which
* is a pointer to a destructor for the pClientData.  ^SQLite will
* invoke the destructor function (if it is not NULL) when SQLite
* no longer needs the pClientData pointer.  ^The destructor will also
* be invoked if the call to sqlite3_create_module_v2() fails.
* ^The sqlite3_create_module()
* interface is equivalent to sqlite3_create_module_v2() with a NULL
* destructor.
```

<a id="sym-426452"></a>

## sqlite3_create_module_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6359 · prototype

```
SQLITE_API int sqlite3_create_module_v2(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData,void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-426453"></a>

## sqlite3_declare_vtab

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6422 · prototype

```
SQLITE_API int sqlite3_declare_vtab(sqlite3 *,const char * zSQL)
```

Комментарий исходника

```
* CAPI3REF: Declare The Schema Of A Virtual Table
*
* ^The [xCreate] and [xConnect] methods of a
* [virtual table module] call this interface
* to declare the format (the names and datatypes of the columns) of
* the virtual tables they implement.
```

<a id="sym-426454"></a>

## sqlite3_overload_function

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6441 · prototype

```
SQLITE_API int sqlite3_overload_function(sqlite3 *,const char * zFuncName,int nArg)
```

Комментарий исходника

```
* CAPI3REF: Overload A Function For A Virtual Table
* METHOD: sqlite3
*
* ^(Virtual tables can provide alternative implementations of functions
* using the [xFindFunction] method of the [virtual table module].  
* But global versions of those functions
* must exist in order to be overloaded.)^
*
* ^(This API makes sure a global version of a function with a particular
* name and number of parameters exists.  If no such function exists
* before this API is called, a new function is created.)^  ^The implementation
* of the new function always causes an exception to be thrown.  So
* the new function is not good for anything by itself.  Its only
* purpose is to be a placeholder function that can be overloaded
* by a [virtual table].
```

<a id="sym-426455"></a>

## sqlite3_blob_open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6550 · prototype

```
SQLITE_API int sqlite3_blob_open(sqlite3 *,const char * zDb,const char * zTable,const char * zColumn,sqlite3_int64 iRow,int flags,sqlite3_blob ** ppBlob)
```

Комментарий исходника

```
* CAPI3REF: Open A BLOB For Incremental I/O
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_blob
*
* ^(This interfaces opens a [BLOB handle | handle] to the BLOB located
* in row iRow, column zColumn, table zTable in database zDb;
* in other words, the same BLOB that would be selected by:
*
* <pre>
*     SELECT zColumn FROM zDb.zTable WHERE [rowid] = iRow;
* </pre>)^
*
* ^(Parameter zDb is not the filename that contains the database, but 
* rather the symbolic name of the database. For attached databases, this is
* the name that appears after the AS keyword in the [ATTACH] statement.
* For the main database file, the database name is "main". For TEMP
* tables, the database name is "temp".)^
*
* ^If the flags parameter is non-zero, then the BLOB is opened for read
* and write access. ^If the flags parameter is zero, the BLOB is opened for
* read-only access.
*
* ^(On success, [SQLITE_OK] is returned and the new [BLOB handle] is stored
* in *ppBlob. Otherwise an [error code] is returned and, unless the error
* code is SQLITE_MISUSE, *ppBlob is set to NULL.)^ ^This means that, provided
* the API is not misused, it is always safe to call [sqlite3_blob_close()] 
* on *ppBlob after this function it returns.
*
* This function fails with SQLITE_ERROR if any of the following are true:
* <ul>
*   <li> ^(Database zDb does not exist)^, 
*   <li> ^(Table zTable does not exist within database zDb)^, 
*   <li> ^(Table zTable is a WITHOUT ROWID table)^, 
*   <li> ^(Column zColumn does not exist)^,
*   <li> ^(Row iRow is not present in the table)^,
*   <li> ^(The specified column of row iRow contains a value that is not
*         a TEXT or BLOB value)^,
*   <li> ^(Column zColumn is part of an index, PRIMARY KEY or UNIQUE 
*         constraint and the blob is being opened for read/write access)^,
*   <li> ^([foreign key constraints | Foreign key constraints] are enabled, 
*         column zColumn is part of a [child key] definition and the blob is
*         being opened for read/write access)^.
* </ul>
*
* ^Unless it returns SQLITE_MISUSE, this function sets the 
* [database connection] error code and message accessible via 
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions. 
*
* A BLOB referenced by sqlite3_blob_open() may be read using the
* [sqlite3_blob_read()] interface and modified by using
* [sqlite3_blob_write()].  The [BLOB handle] can be moved to a
* different row of the same table using the [sqlite3_blob_reopen()]
* interface.  However, the column, table, or database of a [BLOB handle]
* cannot be changed after the [BLOB handle] is opened.
*
* ^(If the row that a BLOB handle points to is modified by an
* [UPDATE], [DELETE], or by [ON CONFLICT] side-effects
* then the BLOB handle is marked as "expired".
* This is true if any column of the row is changed, even a column
* other than the one the BLOB handle is open on.)^
* ^Calls to [sqlite3_blob_read()] and [sqlite3_blob_write()] for
* an expired BLOB handle fail with a return code of [SQLITE_ABORT].
* ^(Changes written into a BLOB prior to the BLOB expiring are not
* rolled back by the expiration of the BLOB.  Such changes will eventually
* commit if the transaction continues to completion.)^
*
* ^Use the [sqlite3_blob_bytes()] interface to determine the size of
* the opened blob.  ^The size of a blob may not be changed by this
* interface.  Use the [UPDATE] SQL command to change the size of a
* blob.
*
* ^The [sqlite3_bind_zeroblob()] and [sqlite3_result_zeroblob()] interfaces
* and the built-in [zeroblob] SQL function may be used to create a 
* zero-filled blob to read or write using the incremental-blob interface.
*
* To avoid a resource leak, every open [BLOB handle] should eventually
* be released by a call to [sqlite3_blob_close()].
*
* See also: [sqlite3_blob_close()],
* [sqlite3_blob_reopen()], [sqlite3_blob_read()],
* [sqlite3_blob_bytes()], [sqlite3_blob_write()].
```

<a id="sym-426456"></a>

## sqlite3_blob_reopen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6583 · prototype

```
SQLITE_API int sqlite3_blob_reopen(sqlite3_blob *,sqlite3_int64)
```

Комментарий исходника

```
* CAPI3REF: Move a BLOB Handle to a New Row
* METHOD: sqlite3_blob
*
* ^This function is used to move an existing [BLOB handle] so that it points
* to a different row of the same database table. ^The new row is identified
* by the rowid value passed as the second argument. Only the row can be
* changed. ^The database, table and column on which the blob handle is open
* remain the same. Moving an existing [BLOB handle] to a new row is
* faster than closing the existing handle and opening a new one.
*
* ^(The new row must meet the same criteria as for [sqlite3_blob_open()] -
* it must exist and there must be either a blob or text value stored in
* the nominated column.)^ ^If the new row is not present in the table, or if
* it does not contain a blob or text value, or if another error occurs, an
* SQLite error code is returned and the blob handle is considered aborted.
* ^All subsequent calls to [sqlite3_blob_read()], [sqlite3_blob_write()] or
* [sqlite3_blob_reopen()] on an aborted blob handle immediately return
* SQLITE_ABORT. ^Calling [sqlite3_blob_bytes()] on an aborted blob handle
* always returns zero.
*
* ^This function sets the database handle error code and message.
```

<a id="sym-426457"></a>

## sqlite3_blob_close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6606 · prototype

```
SQLITE_API int sqlite3_blob_close(sqlite3_blob *)
```

Комментарий исходника

```
* CAPI3REF: Close A BLOB Handle
* DESTRUCTOR: sqlite3_blob
*
* ^This function closes an open [BLOB handle]. ^(The BLOB handle is closed
* unconditionally.  Even if this routine returns an error code, the 
* handle is still closed.)^
*
* ^If the blob handle being closed was opened for read-write access, and if
* the database is in auto-commit mode and there are no other open read-write
* blob handles or active write statements, the current transaction is
* committed. ^If an error occurs while committing the transaction, an error
* code is returned and the transaction rolled back.
*
* Calling this function with an argument that is not a NULL pointer or an
* open blob handle results in undefined behaviour. ^Calling this routine 
* with a null pointer (such as would be returned by a failed call to 
* [sqlite3_blob_open()]) is a harmless no-op. ^Otherwise, if this function
* is passed a valid open blob handle, the values returned by the 
* sqlite3_errcode() and sqlite3_errmsg() functions are set before returning.
```

<a id="sym-426458"></a>

## sqlite3_blob_bytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6622 · prototype

```
SQLITE_API int sqlite3_blob_bytes(sqlite3_blob *)
```

Комментарий исходника

```
* CAPI3REF: Return The Size Of An Open BLOB
* METHOD: sqlite3_blob
*
* ^Returns the size in bytes of the BLOB accessible via the 
* successfully opened [BLOB handle] in its only argument.  ^The
* incremental blob I/O routines can only read or overwriting existing
* blob content; they cannot change the size of a blob.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
```

<a id="sym-426459"></a>

## sqlite3_blob_read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6651 · prototype

```
SQLITE_API int sqlite3_blob_read(sqlite3_blob *,void * Z,int N,int iOffset)
```

Комментарий исходника

```
* CAPI3REF: Read Data From A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to read data from an open [BLOB handle] into a
* caller-supplied buffer. N bytes of data are copied into buffer Z
* from the open BLOB, starting at offset iOffset.)^
*
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is read.  ^If N or iOffset is
* less than zero, [SQLITE_ERROR] is returned and no data is read.
* ^The size of the blob (and hence the maximum value of N+iOffset)
* can be determined using the [sqlite3_blob_bytes()] interface.
*
* ^An attempt to read from an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].
*
* ^(On success, sqlite3_blob_read() returns SQLITE_OK.
* Otherwise, an [error code] or an [extended error code] is returned.)^
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_write()].
```

<a id="sym-426460"></a>

## sqlite3_blob_write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6693 · prototype

```
SQLITE_API int sqlite3_blob_write(sqlite3_blob *,const void * z,int n,int iOffset)
```

Комментарий исходника

```
* CAPI3REF: Write Data Into A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to write data into an open [BLOB handle] from a
* caller-supplied buffer. N bytes of data are copied from the buffer Z
* into the open BLOB, starting at offset iOffset.)^
*
* ^(On success, sqlite3_blob_write() returns SQLITE_OK.
* Otherwise, an  [error code] or an [extended error code] is returned.)^
* ^Unless SQLITE_MISUSE is returned, this function sets the 
* [database connection] error code and message accessible via 
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions. 
*
* ^If the [BLOB handle] passed as the first argument was not opened for
* writing (the flags parameter to [sqlite3_blob_open()] was zero),
* this function returns [SQLITE_READONLY].
*
* This function may only modify the contents of the BLOB; it is
* not possible to increase the size of a BLOB using this API.
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is written. The size of the 
* BLOB (and hence the maximum value of N+iOffset) can be determined 
* using the [sqlite3_blob_bytes()] interface. ^If N or iOffset are less 
* than zero [SQLITE_ERROR] is returned and no data is written.
*
* ^An attempt to write to an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].  ^Writes to the BLOB that occurred
* before the [BLOB handle] expired are not rolled back by the
* expiration of the handle, though of course those changes might
* have been overwritten by the statement that expired the BLOB handle
* or by other independent statements.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_read()].
```

<a id="sym-426461"></a>

## sqlite3_vfs_find

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6724 · prototype

```
SQLITE_API sqlite3_vfs * sqlite3_vfs_find(const char * zVfsName)
```

Комментарий исходника

```
* CAPI3REF: Virtual File System Objects
*
* A virtual filesystem (VFS) is an [sqlite3_vfs] object
* that SQLite uses to interact
* with the underlying operating system.  Most SQLite builds come with a
* single default VFS that is appropriate for the host computer.
* New VFSes can be registered and existing VFSes can be unregistered.
* The following interfaces are provided.
*
* ^The sqlite3_vfs_find() interface returns a pointer to a VFS given its name.
* ^Names are case sensitive.
* ^Names are zero-terminated UTF-8 strings.
* ^If there is no match, a NULL pointer is returned.
* ^If zVfsName is NULL then the default VFS is returned.
*
* ^New VFSes are registered with sqlite3_vfs_register().
* ^Each new VFS becomes the default VFS if the makeDflt flag is set.
* ^The same VFS can be registered multiple times without injury.
* ^To make an existing VFS into the default VFS, register it again
* with the makeDflt flag set.  If two different VFSes with the
* same name are registered, the behavior is undefined.  If a
* VFS is registered with a name that is NULL or an empty string,
* then the behavior is undefined.
*
* ^Unregister a VFS with the sqlite3_vfs_unregister() interface.
* ^(If the default VFS is unregistered, another VFS is chosen as
* the default.  The choice for the new VFS is arbitrary.)^
```

<a id="sym-426462"></a>

## sqlite3_vfs_register

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6725 · prototype

```
SQLITE_API int sqlite3_vfs_register(sqlite3_vfs *,int makeDflt)
```

Реализация для этой записи пока не установлена.

<a id="sym-426463"></a>

## sqlite3_vfs_unregister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6726 · prototype

```
SQLITE_API int sqlite3_vfs_unregister(sqlite3_vfs *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426464"></a>

## sqlite3_mutex_alloc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6842 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_mutex_alloc(int)
```

[Одноимённые определения макроса](macros.md#macro-2351)

Комментарий исходника

```
* CAPI3REF: Mutexes
*
* The SQLite core uses these routines for thread
* synchronization. Though they are intended for internal
* use by SQLite, code that links against SQLite is
* permitted to use any of these routines.
*
* The SQLite source code contains multiple implementations
* of these mutex routines.  An appropriate implementation
* is selected automatically at compile-time.  The following
* implementations are available in the SQLite core:
*
* <ul>
* <li>   SQLITE_MUTEX_PTHREADS
* <li>   SQLITE_MUTEX_W32
* <li>   SQLITE_MUTEX_NOOP
* </ul>
*
* The SQLITE_MUTEX_NOOP implementation is a set of routines
* that does no real locking and is appropriate for use in
* a single-threaded application.  The SQLITE_MUTEX_PTHREADS and
* SQLITE_MUTEX_W32 implementations are appropriate for use on Unix
* and Windows.
*
* If SQLite is compiled with the SQLITE_MUTEX_APPDEF preprocessor
* macro defined (with "-DSQLITE_MUTEX_APPDEF=1"), then no mutex
* implementation is included with the library. In this case the
* application must supply a custom mutex implementation using the
* [SQLITE_CONFIG_MUTEX] option of the sqlite3_config() function
* before calling sqlite3_initialize() or any other public sqlite3_
* function that calls sqlite3_initialize().
*
* ^The sqlite3_mutex_alloc() routine allocates a new
* mutex and returns a pointer to it. ^The sqlite3_mutex_alloc()
* routine returns NULL if it is unable to allocate the requested
* mutex.  The argument to sqlite3_mutex_alloc() must one of these
* integer constants:
*
* <ul>
* <li>  SQLITE_MUTEX_FAST
* <li>  SQLITE_MUTEX_RECURSIVE
* <li>  SQLITE_MUTEX_STATIC_MASTER
* <li>  SQLITE_MUTEX_STATIC_MEM
* <li>  SQLITE_MUTEX_STATIC_OPEN
* <li>  SQLITE_MUTEX_STATIC_PRNG
* <li>  SQLITE_MUTEX_STATIC_LRU
* <li>  SQLITE_MUTEX_STATIC_PMEM
* <li>  SQLITE_MUTEX_STATIC_APP1
* <li>  SQLITE_MUTEX_STATIC_APP2
* <li>  SQLITE_MUTEX_STATIC_APP3
* <li>  SQLITE_MUTEX_STATIC_VFS1
* <li>  SQLITE_MUTEX_STATIC_VFS2
* <li>  SQLITE_MUTEX_STATIC_VFS3
* </ul>
*
* ^The first two constants (SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE)
* cause sqlite3_mutex_alloc() to create
* a new mutex.  ^The new mutex is recursive when SQLITE_MUTEX_RECURSIVE
* is used but not necessarily so when SQLITE_MUTEX_FAST is used.
* The mutex implementation does not need to make a distinction
* between SQLITE_MUTEX_RECURSIVE and SQLITE_MUTEX_FAST if it does
* not want to.  SQLite will only request a recursive mutex in
* cases where it really needs one.  If a faster non-recursive mutex
* implementation is available on the host platform, the mutex subsystem
* might return such a mutex in response to SQLITE_MUTEX_FAST.
*
* ^The other allowed parameters to sqlite3_mutex_alloc() (anything other
* than SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE) each return
* a pointer to a static preexisting mutex.  ^Nine static mutexes are
* used by the current version of SQLite.  Future versions of SQLite
* may add additional static mutexes.  Static mutexes are for internal
* use by SQLite only.  Applications that use SQLite mutexes should
* use only the dynamic mutexes returned by SQLITE_MUTEX_FAST or
* SQLITE_MUTEX_RECURSIVE.
*
* ^Note that if one of the dynamic mutex parameters (SQLITE_MUTEX_FAST
* or SQLITE_MUTEX_RECURSIVE) is used then sqlite3_mutex_alloc()
* returns a different mutex on every call.  ^For the static
* mutex types, the same mutex is returned on every call that has
* the same type number.
*
* ^The sqlite3_mutex_free() routine deallocates a previously
* allocated dynamic mutex.  Attempting to deallocate a static
* mutex results in undefined behavior.
*
* ^The sqlite3_mutex_enter() and sqlite3_mutex_try() routines attempt
* to enter a mutex.  ^If another thread is already within the mutex,
* sqlite3_mutex_enter() will block and sqlite3_mutex_try() will return
* SQLITE_BUSY.  ^The sqlite3_mutex_try() interface returns [SQLITE_OK]
* upon successful entry.  ^(Mutexes created using
* SQLITE_MUTEX_RECURSIVE can be entered multiple times by the same thread.
* In such cases, the
* mutex must be exited an equal number of times before another thread
* can enter.)^  If the same thread tries to enter any mutex other
* than an SQLITE_MUTEX_RECURSIVE more than once, the behavior is undefined.
*
* ^(Some systems (for example, Windows 95) do not support the operation
* implemented by sqlite3_mutex_try().  On those systems, sqlite3_mutex_try()
* will always return SQLITE_BUSY. The SQLite core only ever uses
* sqlite3_mutex_try() as an optimization so this is acceptable 
* behavior.)^
*
* ^The sqlite3_mutex_leave() routine exits a mutex that was
* previously entered by the same thread.   The behavior
* is undefined if the mutex is not currently entered by the
* calling thread or is not currently allocated.
*
* ^If the argument to sqlite3_mutex_enter(), sqlite3_mutex_try(), or
* sqlite3_mutex_leave() is a NULL pointer, then all three routines
* behave as no-ops.
*
* See also: [sqlite3_mutex_held()] and [sqlite3_mutex_notheld()].
```

<a id="sym-426465"></a>

## sqlite3_mutex_free

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6843 · prototype

```
SQLITE_API void sqlite3_mutex_free(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2353)

<a id="sym-426466"></a>

## sqlite3_mutex_enter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6844 · prototype

```
SQLITE_API void sqlite3_mutex_enter(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2352)

<a id="sym-426467"></a>

## sqlite3_mutex_try

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6845 · prototype

```
SQLITE_API int sqlite3_mutex_try(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2357)

<a id="sym-426468"></a>

## sqlite3_mutex_leave

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6846 · prototype

```
SQLITE_API void sqlite3_mutex_leave(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2355)

<a id="sym-426469"></a>

## sqlite3_mutex_held

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6956 · prototype

```
SQLITE_API int sqlite3_mutex_held(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2354)

<a id="sym-426470"></a>

## sqlite3_mutex_notheld

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6957 · prototype

```
SQLITE_API int sqlite3_mutex_notheld(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2356)

<a id="sym-426471"></a>

## sqlite3_db_mutex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 6997 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_db_mutex(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Retrieve the mutex for a database connection
* METHOD: sqlite3
*
* ^This interface returns a pointer the [sqlite3_mutex] object that 
* serializes access to the [database connection] given in the argument
* when the [threading mode] is Serialized.
* ^If the [threading mode] is Single-thread or Multi-thread then this
* routine returns a NULL pointer.
```

<a id="sym-426472"></a>

## sqlite3_file_control

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7032 · prototype

```
SQLITE_API int sqlite3_file_control(sqlite3 *,const char * zDbName,int op,void *)
```

Комментарий исходника

```
* CAPI3REF: Low-Level Control Of Database Files
* METHOD: sqlite3
*
* ^The [sqlite3_file_control()] interface makes a direct call to the
* xFileControl method for the [sqlite3_io_methods] object associated
* with a particular database identified by the second argument. ^The
* name of the database is "main" for the main database or "temp" for the
* TEMP database, or the name that appears after the AS keyword for
* databases that are added using the [ATTACH] SQL command.
* ^A NULL pointer can be used in place of "main" to refer to the
* main database file.
* ^The third and fourth parameters to this routine
* are passed directly through to the second and third parameters of
* the xFileControl method.  ^The return value of the xFileControl
* method becomes the return value of this routine.
*
* ^The [SQLITE_FCNTL_FILE_POINTER] value for the op parameter causes
* a pointer to the underlying [sqlite3_file] object to be written into
* the space pointed to by the 4th parameter.  ^The [SQLITE_FCNTL_FILE_POINTER]
* case is a short-circuit path which does not actually invoke the
* underlying sqlite3_io_methods.xFileControl method.
*
* ^If the second parameter (zDbName) does not match the name of any
* open database file, then SQLITE_ERROR is returned.  ^This error
* code is not remembered and will not be recalled by [sqlite3_errcode()]
* or [sqlite3_errmsg()].  The underlying xFileControl method might
* also return SQLITE_ERROR.  There is no way to distinguish between
* an incorrect zDbName and an SQLITE_ERROR return from the underlying
* xFileControl method.
*
* See also: [file control opcodes]
```

<a id="sym-426473"></a>

## sqlite3_test_control

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7051 · prototype

```
SQLITE_API int sqlite3_test_control(int op,...)
```

Комментарий исходника

```
* CAPI3REF: Testing Interface
*
* ^The sqlite3_test_control() interface is used to read out internal
* state of SQLite and to inject faults into SQLite for testing
* purposes.  ^The first parameter is an operation code that determines
* the number, meaning, and operation of all subsequent parameters.
*
* This interface is not for use by applications.  It exists solely
* for verifying the correct operation of the SQLite library.  Depending
* on how the SQLite library is compiled, this interface might not exist.
*
* The details of the operation codes, their meanings, the parameters
* they take, and what they do are all subject to change without notice.
* Unlike most of the SQLite API, this function is not guaranteed to
* operate consistently from one release to the next.
```

<a id="sym-426474"></a>

## sqlite3_keyword_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7137 · prototype

```
SQLITE_API int sqlite3_keyword_count(void)
```

Комментарий исходника

```
* CAPI3REF: SQL Keyword Checking
*
* These routines provide access to the set of SQL language keywords 
* recognized by SQLite.  Applications can uses these routines to determine
* whether or not a specific identifier needs to be escaped (for example,
* by enclosing in double-quotes) so as not to confuse the parser.
*
* The sqlite3_keyword_count() interface returns the number of distinct
* keywords understood by SQLite.
*
* The sqlite3_keyword_name(N,Z,L) interface finds the N-th keyword and
* makes *Z point to that keyword expressed as UTF8 and writes the number
* of bytes in the keyword into *L.  The string that *Z points to is not
* zero-terminated.  The sqlite3_keyword_name(N,Z,L) routine returns
* SQLITE_OK if N is within bounds and SQLITE_ERROR if not. If either Z
* or L are NULL or invalid pointers then calls to
* sqlite3_keyword_name(N,Z,L) result in undefined behavior.
*
* The sqlite3_keyword_check(Z,L) interface checks to see whether or not
* the L-byte UTF8 identifier that Z points to is a keyword, returning non-zero
* if it is and zero if not.
*
* The parser used by SQLite is forgiving.  It is often possible to use
* a keyword as an identifier as long as such use does not result in a
* parsing ambiguity.  For example, the statement
* "CREATE TABLE BEGIN(REPLACE,PRAGMA,END);" is accepted by SQLite, and
* creates a new table named "BEGIN" with three columns named
* "REPLACE", "PRAGMA", and "END".  Nevertheless, best practice is to avoid
* using keywords as identifiers.  Common techniques used to avoid keyword
* name collisions include:
* <ul>
* <li> Put all identifier names inside double-quotes.  This is the official
*      SQL way to escape identifier names.
* <li> Put identifier names inside &#91;...&#93;.  This is not standard SQL,
*      but it is what SQL Server does and so lots of programmers use this
*      technique.
* <li> Begin every identifier with the letter "Z" as no SQL keywords start
*      with "Z".
* <li> Include a digit somewhere in every identifier name.
* </ul>
*
* Note that the number of keywords understood by SQLite can depend on
* compile-time options.  For example, "VACUUM" is not a keyword if
* SQLite is compiled with the [-DSQLITE_OMIT_VACUUM] option.  Also,
* new keywords may be added to future releases of SQLite.
```

<a id="sym-426475"></a>

## sqlite3_keyword_name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7138 · prototype

```
SQLITE_API int sqlite3_keyword_name(int,const char **,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426476"></a>

## sqlite3_keyword_check

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7139 · prototype

```
SQLITE_API int sqlite3_keyword_check(const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426477"></a>

## sqlite3_str_new

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7184 · prototype

```
SQLITE_API sqlite3_str * sqlite3_str_new(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Create A New Dynamic String Object
* CONSTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_new(D)] interface allocates and initializes
* a new [sqlite3_str] object.  To avoid memory leaks, the object returned by
* [sqlite3_str_new()] must be freed by a subsequent call to 
* [sqlite3_str_finish(X)].
*
* ^The [sqlite3_str_new(D)] interface always returns a pointer to a
* valid [sqlite3_str] object, though in the event of an out-of-memory
* error the returned object might be a special singleton that will
* silently reject new text, always return SQLITE_NOMEM from 
* [sqlite3_str_errcode()], always return 0 for 
* [sqlite3_str_length()], and always return NULL from
* [sqlite3_str_finish(X)].  It is always safe to use the value
* returned by [sqlite3_str_new(D)] as the sqlite3_str parameter
* to any of the other [sqlite3_str] methods.
*
* The D parameter to [sqlite3_str_new(D)] may be NULL.  If the
* D parameter in [sqlite3_str_new(D)] is not NULL, then the maximum
* length of the string contained in the [sqlite3_str] object will be
* the value set for [sqlite3_limit](D,[SQLITE_LIMIT_LENGTH]) instead
* of [SQLITE_MAX_LENGTH].
```

<a id="sym-426478"></a>

## sqlite3_str_finish

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7199 · prototype

```
SQLITE_API char * sqlite3_str_finish(sqlite3_str *)
```

Комментарий исходника

```
* CAPI3REF: Finalize A Dynamic String
* DESTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_finish(X)] interface destroys the sqlite3_str object X
* and returns a pointer to a memory buffer obtained from [sqlite3_malloc64()]
* that contains the constructed string.  The calling application should
* pass the returned value to [sqlite3_free()] to avoid a memory leak.
* ^The [sqlite3_str_finish(X)] interface may return a NULL pointer if any
* errors were encountered during construction of the string.  ^The
* [sqlite3_str_finish(X)] interface will also return a NULL pointer if the
* string in [sqlite3_str] object X is zero bytes long.
```

<a id="sym-426479"></a>

## sqlite3_str_appendf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7233 · prototype

```
SQLITE_API void sqlite3_str_appendf(sqlite3_str *,const char * zFormat,...)
```

Комментарий исходника

```
* CAPI3REF: Add Content To A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces add content to an sqlite3_str object previously obtained
* from [sqlite3_str_new()].
*
* ^The [sqlite3_str_appendf(X,F,...)] and 
* [sqlite3_str_vappendf(X,F,V)] interfaces uses the [built-in printf]
* functionality of SQLite to append formatted text onto the end of 
* [sqlite3_str] object X.
*
* ^The [sqlite3_str_append(X,S,N)] method appends exactly N bytes from string S
* onto the end of the [sqlite3_str] object X.  N must be non-negative.
* S must contain at least N non-zero bytes of content.  To append a
* zero-terminated string in its entirety, use the [sqlite3_str_appendall()]
* method instead.
*
* ^The [sqlite3_str_appendall(X,S)] method appends the complete content of
* zero-terminated string S onto the end of [sqlite3_str] object X.
*
* ^The [sqlite3_str_appendchar(X,N,C)] method appends N copies of the
* single-byte character C onto the end of [sqlite3_str] object X.
* ^This method can be used, for example, to add whitespace indentation.
*
* ^The [sqlite3_str_reset(X)] method resets the string under construction
* inside [sqlite3_str] object X back to zero bytes in length.  
*
* These methods do not return a result code.  ^If an error occurs, that fact
* is recorded in the [sqlite3_str] object and can be recovered by a
* subsequent call to [sqlite3_str_errcode(X)].
```

<a id="sym-426480"></a>

## sqlite3_str_vappendf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7234 · prototype

```
SQLITE_API void sqlite3_str_vappendf(sqlite3_str *,const char * zFormat,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-426481"></a>

## sqlite3_str_append

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7235 · prototype

```
SQLITE_API void sqlite3_str_append(sqlite3_str *,const char * zIn,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-426482"></a>

## sqlite3_str_appendall

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7236 · prototype

```
SQLITE_API void sqlite3_str_appendall(sqlite3_str *,const char * zIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-426483"></a>

## sqlite3_str_appendchar

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7237 · prototype

```
SQLITE_API void sqlite3_str_appendchar(sqlite3_str *,int N,char C)
```

Реализация для этой записи пока не установлена.

<a id="sym-426484"></a>

## sqlite3_str_reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7238 · prototype

```
SQLITE_API void sqlite3_str_reset(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426485"></a>

## sqlite3_str_errcode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7269 · prototype

```
SQLITE_API int sqlite3_str_errcode(sqlite3_str *)
```

Комментарий исходника

```
* CAPI3REF: Status Of A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces return the current status of an [sqlite3_str] object.
*
* ^If any prior errors have occurred while constructing the dynamic string
* in sqlite3_str X, then the [sqlite3_str_errcode(X)] method will return
* an appropriate error code.  ^The [sqlite3_str_errcode(X)] method returns
* [SQLITE_NOMEM] following any out-of-memory error, or
* [SQLITE_TOOBIG] if the size of the dynamic string exceeds
* [SQLITE_MAX_LENGTH], or [SQLITE_OK] if there have been no errors.
*
* ^The [sqlite3_str_length(X)] method returns the current length, in bytes,
* of the dynamic string under construction in [sqlite3_str] object X.
* ^The length returned by [sqlite3_str_length(X)] does not include the
* zero-termination byte.
*
* ^The [sqlite3_str_value(X)] method returns a pointer to the current
* content of the dynamic string under construction in X.  The value
* returned by [sqlite3_str_value(X)] is managed by the sqlite3_str object X
* and might be freed or altered by any subsequent method on the same
* [sqlite3_str] object.  Applications must not used the pointer returned
* [sqlite3_str_value(X)] after any subsequent method call on the same
* object.  ^Applications may change the content of the string returned
* by [sqlite3_str_value(X)] as long as they do not write into any bytes
* outside the range of 0 to [sqlite3_str_length(X)] and do not read or
* write any byte after any subsequent sqlite3_str method call.
```

<a id="sym-426486"></a>

## sqlite3_str_length

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7270 · prototype

```
SQLITE_API int sqlite3_str_length(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426487"></a>

## sqlite3_str_value

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7271 · prototype

```
SQLITE_API char * sqlite3_str_value(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426488"></a>

## sqlite3_status

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7299 · prototype

```
SQLITE_API int sqlite3_status(int op,int * pCurrent,int * pHighwater,int resetFlag)
```

Комментарий исходника

```
* CAPI3REF: SQLite Runtime Status
*
* ^These interfaces are used to retrieve runtime status information
* about the performance of SQLite, and optionally to reset various
* highwater marks.  ^The first argument is an integer code for
* the specific parameter to measure.  ^(Recognized integer codes
* are of the form [status parameters | SQLITE_STATUS_...].)^
* ^The current value of the parameter is returned into *pCurrent.
* ^The highest recorded value is returned in *pHighwater.  ^If the
* resetFlag is true, then the highest record value is reset after
* *pHighwater is written.  ^(Some parameters do not record the highest
* value.  For those parameters
* nothing is written into *pHighwater and the resetFlag is ignored.)^
* ^(Other parameters record only the highwater mark and not the current
* value.  For these latter parameters nothing is written into *pCurrent.)^
*
* ^The sqlite3_status() and sqlite3_status64() routines return
* SQLITE_OK on success and a non-zero [error code] on failure.
*
* If either the current value or the highwater mark is too large to
* be represented by a 32-bit integer, then the values returned by
* sqlite3_status() are undefined.
*
* See also: [sqlite3_db_status()]
```

<a id="sym-426489"></a>

## sqlite3_status64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7300 · prototype

```
SQLITE_API int sqlite3_status64(int op,sqlite3_int64 * pCurrent,sqlite3_int64 * pHighwater,int resetFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-426490"></a>

## sqlite3_db_status

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7409 · prototype

```
SQLITE_API int sqlite3_db_status(sqlite3 *,int op,int * pCur,int * pHiwtr,int resetFlg)
```

Комментарий исходника

```
* CAPI3REF: Database Connection Status
* METHOD: sqlite3
*
* ^This interface is used to retrieve runtime status information 
* about a single [database connection].  ^The first argument is the
* database connection object to be interrogated.  ^The second argument
* is an integer constant, taken from the set of
* [SQLITE_DBSTATUS options], that
* determines the parameter to interrogate.  The set of 
* [SQLITE_DBSTATUS options] is likely
* to grow in future releases of SQLite.
*
* ^The current value of the requested parameter is written into *pCur
* and the highest instantaneous value is written into *pHiwtr.  ^If
* the resetFlg is true, then the highest instantaneous value is
* reset back down to the current value.
*
* ^The sqlite3_db_status() routine returns SQLITE_OK on success and a
* non-zero [error code] on failure.
*
* See also: [sqlite3_status()] and [sqlite3_stmt_status()].
```

<a id="sym-426491"></a>

## sqlite3_stmt_status

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 7562 · prototype

```
SQLITE_API int sqlite3_stmt_status(sqlite3_stmt *,int op,int resetFlg)
```

Комментарий исходника

```
* CAPI3REF: Prepared Statement Status
* METHOD: sqlite3_stmt
*
* ^(Each prepared statement maintains various
* [SQLITE_STMTSTATUS counters] that measure the number
* of times it has performed specific operations.)^  These counters can
* be used to monitor the performance characteristics of the prepared
* statements.  For example, if the number of table steps greatly exceeds
* the number of table searches or result rows, that would tend to indicate
* that the prepared statement is using a full table scan rather than
* an index.  
*
* ^(This interface is used to retrieve and reset counter values from
* a [prepared statement].  The first argument is the prepared statement
* object to be interrogated.  The second argument
* is an integer code for a specific [SQLITE_STMTSTATUS counter]
* to be interrogated.)^
* ^The current value of the requested counter is returned.
* ^If the resetFlg is true, then the counter is reset to zero after this
* interface call returns.
*
* See also: [sqlite3_status()] and [sqlite3_db_status()].
```

<a id="sym-426492"></a>

## sqlite3_backup_init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8052 · prototype

```
SQLITE_API sqlite3_backup * sqlite3_backup_init(sqlite3 * pDest,const char * zDestName,sqlite3 * pSource,const char * zSourceName)
```

Комментарий исходника

```
**
** See Also: [Using the SQLite Online Backup API]
**
** ^SQLite holds a write transaction open on the destination database file
** for the duration of the backup operation.
** ^The source database is read-locked only while it is being read;
** it is not locked continuously for the entire backup operation.
** ^Thus, the backup may be performed on a live source database without
** preventing other database connections from
** reading or writing to the source database while the backup is underway.
**
** ^(To perform a backup operation:
**   <ol>
**     <li><b>sqlite3_backup_init()</b> is called once to initialize the
**         backup,
**     <li><b>sqlite3_backup_step()</b> is called one or more times to transfer
**         the data between the two databases, and finally
**     <li><b>sqlite3_backup_finish()</b> is called to release all resources
**         associated with the backup operation.
**   </ol>)^
** There should be exactly one call to sqlite3_backup_finish() for each
** successful call to sqlite3_backup_init().
**
** [[sqlite3_backup_init()]] <b>sqlite3_backup_init()</b>
**
** ^The D and N arguments to sqlite3_backup_init(D,N,S,M) are the
** [database connection] associated with the destination database
** and the database name, respectively.
** ^The database name is "main" for the main database, "temp" for the
** temporary database, or the name specified after the AS keyword in
** an [ATTACH] statement for an attached database.
** ^The S and M arguments passed to
** sqlite3_backup_init(D,N,S,M) identify the [database connection]
** and database name of the source database, respectively.
** ^The source and destination [database connections] (parameters S and D)
** must be different or else sqlite3_backup_init(D,N,S,M) will fail with
** an error.
**
** ^A call to sqlite3_backup_init() will fail, returning NULL, if
** there is already a read or read-write transaction open on the
** destination database.
**
** ^If an error occurs within sqlite3_backup_init(D,N,S,M), then NULL is
** returned and an error code and error message are stored in the
** destination [database connection] D.
** ^The error code and message for the failed call to sqlite3_backup_init()
** can be retrieved using the [sqlite3_errcode()], [sqlite3_errmsg()], and/or
** [sqlite3_errmsg16()] functions.
** ^A successful call to sqlite3_backup_init() returns a pointer to an
** [sqlite3_backup] object.
** ^The [sqlite3_backup] object may be used with the sqlite3_backup_step() and
** sqlite3_backup_finish() functions to perform the specified backup
** operation.
**
** [[sqlite3_backup_step()]] <b>sqlite3_backup_step()</b>
**
** ^Function sqlite3_backup_step(B,N) will copy up to N pages between
** the source and destination databases specified by [sqlite3_backup] object B.
** ^If N is negative, all remaining source pages are copied.
** ^If sqlite3_backup_step(B,N) successfully copies N pages and there
** are still more pages to be copied, then the function returns [SQLITE_OK].
** ^If sqlite3_backup_step(B,N) successfully finishes copying all pages
** from source to destination, then it returns [SQLITE_DONE].
** ^If an error occurs while running sqlite3_backup_step(B,N),
** then an [error code] is returned. ^As well as [SQLITE_OK] and
** [SQLITE_DONE], a call to sqlite3_backup_step() may return [SQLITE_READONLY],
** [SQLITE_NOMEM], [SQLITE_BUSY], [SQLITE_LOCKED], or an
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX] extended error code.
**
** ^(The sqlite3_backup_step() might return [SQLITE_READONLY] if
** <ol>
** <li> the destination database was opened read-only, or
** <li> the destination database is using write-ahead-log journaling
** and the destination and source page sizes differ, or
** <li> the destination database is an in-memory database and the
** destination and source page sizes differ.
** </ol>)^
**
** ^If sqlite3_backup_step() cannot obtain a required file-system lock, then
** the [sqlite3_busy_handler | busy-handler function]
** is invoked (if one is specified). ^If the
** busy-handler returns non-zero before the lock is available, then
** [SQLITE_BUSY] is returned to the caller. ^In this case the call to
** sqlite3_backup_step() can be retried later. ^If the source
** [database connection]
** is being used to write to the source database when sqlite3_backup_step()
** is called, then [SQLITE_LOCKED] is returned immediately. ^Again, in this
** case the call to sqlite3_backup_step() can be retried later on. ^(If
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX], [SQLITE_NOMEM], or
** [SQLITE_READONLY] is returned, then
** there is no point in retrying the call to sqlite3_backup_step(). These
** errors are considered fatal.)^  The application must accept
** that the backup operation has failed and pass the backup operation handle
** to the sqlite3_backup_finish() to release associated resources.
**
** ^The first call to sqlite3_backup_step() obtains an exclusive lock
** on the destination file. ^The exclusive lock is not released until either
** sqlite3_backup_finish() is called or the backup operation is complete
** and sqlite3_backup_step() returns [SQLITE_DONE].  ^Every call to
** sqlite3_backup_step() obtains a [shared lock] on the source database that
** lasts for the duration of the sqlite3_backup_step() call.
** ^Because the source database is not locked between calls to
** sqlite3_backup_step(), the source database may be modified mid-way
** through the backup process.  ^If the source database is modified by an
** external process or via a database connection other than the one being
** used by the backup operation, then the backup will be automatically
** restarted by the next call to sqlite3_backup_step(). ^If the source
** database is modified by the using the same database connection as is used
** by the backup operation, then the backup database is automatically
** updated at the same time.
**
** [[sqlite3_backup_finish()]] <b>sqlite3_backup_finish()</b>
**
** When sqlite3_backup_step() has returned [SQLITE_DONE], or when the
** application wishes to abandon the backup operation, the application
** should destroy the [sqlite3_backup] by passing it to sqlite3_backup_finish().
** ^The sqlite3_backup_finish() interfaces releases all
** resources associated with the [sqlite3_backup] object.
** ^If sqlite3_backup_step() has not yet returned [SQLITE_DONE], then any
** active write-transaction on the destination database is rolled back.
** The [sqlite3_backup] object is invalid
** and may not be used following a call to sqlite3_backup_finish().
**
** ^The value returned by sqlite3_backup_finish is [SQLITE_OK] if no
** sqlite3_backup_step() errors occurred, regardless or whether or not
** sqlite3_backup_step() completed.
** ^If an out-of-memory condition or IO error occurred during any prior
** sqlite3_backup_step() call on the same [sqlite3_backup] object, then
** sqlite3_backup_finish() returns the corresponding [error code].
**
** ^A return of [SQLITE_BUSY] or [SQLITE_LOCKED] from sqlite3_backup_step()
** is not a permanent error and does not affect the return value of
** sqlite3_backup_finish().
**
** [[sqlite3_backup_remaining()]] [[sqlite3_backup_pagecount()]]
** <b>sqlite3_backup_remaining() and sqlite3_backup_pagecount()</b>
**
** ^The sqlite3_backup_remaining() routine returns the number of pages still
** to be backed up at the conclusion of the most recent sqlite3_backup_step().
** ^The sqlite3_backup_pagecount() routine returns the total number of pages
** in the source database at the conclusion of the most recent
** sqlite3_backup_step().
** ^(The values returned by these functions are only updated by
** sqlite3_backup_step(). If the source database is modified in a way that
** changes the size of the source database or the number of pages remaining,
** those changes are not reflected in the output of sqlite3_backup_pagecount()
** and sqlite3_backup_remaining() until after the next
** sqlite3_backup_step().)^
**
** <b>Concurrent Usage of Database Handles</b>
**
** ^The source [database connection] may be used by the application for other
** purposes while a backup operation is underway or being initialized.
** ^If SQLite is compiled and configured to support threadsafe database
** connections, then the source database connection may be used concurrently
** from within other threads.
**
** However, the application must guarantee that the destination
** [database connection] is not passed to any other API (by any thread) after
** sqlite3_backup_init() is called and before the corresponding call to
** sqlite3_backup_finish().  SQLite does not currently check to see
** if the application incorrectly accesses the destination [database connection]
** and so no error code is reported, but the operations may malfunction
** nevertheless.  Use of the destination database connection while a
** backup is in progress might also also cause a mutex deadlock.
**
** If running in [shared cache mode], the application must
** guarantee that the shared cache used by the destination database
** is not accessed while the backup is running. In practice this means
** that the application must guarantee that the disk file being
** backed up to is not accessed by any connection within the process,
** not just the specific connection that was passed to sqlite3_backup_init().
**
** The [sqlite3_backup] object itself is partially threadsafe. Multiple
** threads may safely make multiple concurrent calls to sqlite3_backup_step().
** However, the sqlite3_backup_remaining() and sqlite3_backup_pagecount()
** APIs are not strictly speaking threadsafe. If they are invoked at the
** same time as another thread is invoking sqlite3_backup_step() it is
** possible that they return invalid values.
*/
```

<a id="sym-426493"></a>

## sqlite3_backup_step

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8058 · prototype

```
SQLITE_API int sqlite3_backup_step(sqlite3_backup * p,int nPage)
```

Реализация для этой записи пока не установлена.

<a id="sym-426494"></a>

## sqlite3_backup_finish

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8059 · prototype

```
SQLITE_API int sqlite3_backup_finish(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-426495"></a>

## sqlite3_backup_remaining

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8060 · prototype

```
SQLITE_API int sqlite3_backup_remaining(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-426496"></a>

## sqlite3_backup_pagecount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8061 · prototype

```
SQLITE_API int sqlite3_backup_pagecount(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-426497"></a>

## sqlite3_unlock_notify

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8178 · prototype

```
SQLITE_API int sqlite3_unlock_notify(sqlite3 * pBlocked,void (* xNotify)(void ** apArg,int nArg),void * pNotifyArg)
```

Комментарий исходника

```
* CAPI3REF: Unlock Notification
* METHOD: sqlite3
*
* ^When running in shared-cache mode, a database operation may fail with
* an [SQLITE_LOCKED] error if the required locks on the shared-cache or
* individual tables within the shared-cache cannot be obtained. See
* [SQLite Shared-Cache Mode] for a description of shared-cache locking. 
* ^This API may be used to register a callback that SQLite will invoke 
* when the connection currently holding the required lock relinquishes it.
* ^This API is only available if the library was compiled with the
* [SQLITE_ENABLE_UNLOCK_NOTIFY] C-preprocessor symbol defined.
*
* See Also: [Using the SQLite Unlock Notification Feature].
*
* ^Shared-cache locks are released when a database connection concludes
* its current transaction, either by committing it or rolling it back. 
*
* ^When a connection (known as the blocked connection) fails to obtain a
* shared-cache lock and SQLITE_LOCKED is returned to the caller, the
* identity of the database connection (the blocking connection) that
* has locked the required resource is stored internally. ^After an 
* application receives an SQLITE_LOCKED error, it may call the
* sqlite3_unlock_notify() method with the blocked connection handle as 
* the first argument to register for a callback that will be invoked
* when the blocking connections current transaction is concluded. ^The
* callback is invoked from within the [sqlite3_step] or [sqlite3_close]
* call that concludes the blocking connections transaction.
*
* ^(If sqlite3_unlock_notify() is called in a multi-threaded application,
* there is a chance that the blocking connection will have already
* concluded its transaction by the time sqlite3_unlock_notify() is invoked.
* If this happens, then the specified callback is invoked immediately,
* from within the call to sqlite3_unlock_notify().)^
*
* ^If the blocked connection is attempting to obtain a write-lock on a
* shared-cache table, and more than one other connection currently holds
* a read-lock on the same table, then SQLite arbitrarily selects one of 
* the other connections to use as the blocking connection.
*
* ^(There may be at most one unlock-notify callback registered by a 
* blocked connection. If sqlite3_unlock_notify() is called when the
* blocked connection already has a registered unlock-notify callback,
* then the new callback replaces the old.)^ ^If sqlite3_unlock_notify() is
* called with a NULL pointer as its second argument, then any existing
* unlock-notify callback is canceled. ^The blocked connections 
* unlock-notify callback may also be canceled by closing the blocked
* connection using [sqlite3_close()].
*
* The unlock-notify callback is not reentrant. If an application invokes
* any sqlite3_xxx API functions from within an unlock-notify callback, a
* crash or deadlock may be the result.
*
* ^Unless deadlock is detected (see below), sqlite3_unlock_notify() always
* returns SQLITE_OK.
*
* <b>Callback Invocation Details</b>
*
* When an unlock-notify callback is registered, the application provides a 
* single void* pointer that is passed to the callback when it is invoked.
* However, the signature of the callback function allows SQLite to pass
* it an array of void* context pointers. The first argument passed to
* an unlock-notify callback is a pointer to an array of void* pointers,
* and the second is the number of entries in the array.
*
* When a blocking connections transaction is concluded, there may be
* more than one blocked connection that has registered for an unlock-notify
* callback. ^If two or more such blocked connections have specified the
* same callback function, then instead of invoking the callback function
* multiple times, it is invoked once with the set of void* context pointers
* specified by the blocked connections bundled together into an array.
* This gives the application an opportunity to prioritize any actions 
* related to the set of unblocked database connections.
*
* <b>Deadlock Detection</b>
*
* Assuming that after registering for an unlock-notify callback a 
* database waits for the callback to be issued before taking any further
* action (a reasonable assumption), then using this API may cause the
* application to deadlock. For example, if connection X is waiting for
* connection Y's transaction to be concluded, and similarly connection
* Y is waiting on connection X's transaction, then neither connection
* will proceed and the system may remain deadlocked indefinitely.
*
* To avoid this scenario, the sqlite3_unlock_notify() performs deadlock
* detection. ^If a given call to sqlite3_unlock_notify() would put the
* system in a deadlocked state, then SQLITE_LOCKED is returned and no
* unlock-notify callback is registered. The system is said to be in
* a deadlocked state if connection A has registered for an unlock-notify
* callback on the conclusion of connection B's transaction, and connection
* B has itself registered for an unlock-notify callback when connection
* A's transaction is concluded. ^Indirect deadlock is also detected, so
* the system is also considered to be deadlocked if connection B has
* registered for an unlock-notify callback on the conclusion of connection
* C's transaction, where connection C is waiting on connection A. ^Any
* number of levels of indirection are allowed.
*
* <b>The "DROP TABLE" Exception</b>
*
* When a call to [sqlite3_step()] returns SQLITE_LOCKED, it is almost 
* always appropriate to call sqlite3_unlock_notify(). There is however,
* one exception. When executing a "DROP TABLE" or "DROP INDEX" statement,
* SQLite checks if there are any currently executing SELECT statements
* that belong to the same connection. If there are, SQLITE_LOCKED is
* returned. In this case there is no "blocking connection", so invoking
* sqlite3_unlock_notify() results in the unlock-notify callback being
* invoked immediately. If the application then re-attempts the "DROP TABLE"
* or "DROP INDEX" query, an infinite loop might be the result.
*
* One way around this problem is to check the extended error code returned
* by an sqlite3_step() call. ^(If there is a blocking connection, then the
* extended error code is set to SQLITE_LOCKED_SHAREDCACHE. Otherwise, in
* the special "DROP TABLE/INDEX" case, the extended error code is just 
* SQLITE_LOCKED.)^
```

<a id="sym-426498"></a>

## sqlite3_stricmp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8193 · prototype

```
SQLITE_API int sqlite3_stricmp(const char *,const char *)
```

Комментарий исходника

```
* CAPI3REF: String Comparison
*
* ^The [sqlite3_stricmp()] and [sqlite3_strnicmp()] APIs allow applications
* and extensions to compare the contents of two buffers containing UTF-8
* strings in a case-independent fashion, using the same definition of "case
* independence" that SQLite uses internally when comparing identifiers.
```

<a id="sym-426499"></a>

## sqlite3_strnicmp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8194 · prototype

```
SQLITE_API int sqlite3_strnicmp(const char *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-426500"></a>

## sqlite3_strglob

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8211 · prototype

```
SQLITE_API int sqlite3_strglob(const char * zGlob,const char * zStr)
```

Комментарий исходника

```
* CAPI3REF: String Globbing

* ^The [sqlite3_strglob(P,X)] interface returns zero if and only if
* string X matches the [GLOB] pattern P.
* ^The definition of [GLOB] pattern matching used in
* [sqlite3_strglob(P,X)] is the same as for the "X GLOB P" operator in the
* SQL dialect understood by SQLite.  ^The [sqlite3_strglob(P,X)] function
* is case sensitive.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strlike()].
```

<a id="sym-426501"></a>

## sqlite3_strlike

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8234 · prototype

```
SQLITE_API int sqlite3_strlike(const char * zGlob,const char * zStr,unsigned int cEsc)
```

Комментарий исходника

```
* CAPI3REF: String LIKE Matching

* ^The [sqlite3_strlike(P,X,E)] interface returns zero if and only if
* string X matches the [LIKE] pattern P with escape character E.
* ^The definition of [LIKE] pattern matching used in
* [sqlite3_strlike(P,X,E)] is the same as for the "X LIKE P ESCAPE E"
* operator in the SQL dialect understood by SQLite.  ^For "X LIKE P" without
* the ESCAPE clause, set the E parameter of [sqlite3_strlike(P,X,E)] to 0.
* ^As with the LIKE operator, the [sqlite3_strlike(P,X,E)] function is case
* insensitive - equivalent upper and lower case ASCII characters match
* one another.
*
* ^The [sqlite3_strlike(P,X,E)] function matches Unicode characters, though
* only ASCII characters are case folded.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strglob()].
```

<a id="sym-426502"></a>

## sqlite3_log

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8257 · prototype

```
SQLITE_API void sqlite3_log(int iErrCode,const char * zFormat,...)
```

Комментарий исходника

```
* CAPI3REF: Error Logging Interface
*
* ^The [sqlite3_log()] interface writes a message into the [error log]
* established by the [SQLITE_CONFIG_LOG] option to [sqlite3_config()].
* ^If logging is enabled, the zFormat string and subsequent arguments are
* used with [sqlite3_snprintf()] to generate the final output string.
*
* The sqlite3_log() interface is intended for use by extensions such as
* virtual tables, collating functions, and SQL functions.  While there is
* nothing to prevent an application from calling sqlite3_log(), doing so
* is considered bad form.
*
* The zFormat string must not be NULL.
*
* To avoid deadlocks and other threading problems, the sqlite3_log() routine
* will not use dynamically allocated memory.  The log message is stored in
* a fixed-length buffer on the stack.  If the log message is longer than
* a few hundred characters, it will be truncated to the length of the
* buffer.
```

<a id="sym-426503"></a>

## sqlite3_wal_hook

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8293 · prototype

```
SQLITE_API void * sqlite3_wal_hook(sqlite3 *,int (*)(void *,sqlite3 *,const char *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Write-Ahead Log Commit Hook
* METHOD: sqlite3
*
* ^The [sqlite3_wal_hook()] function is used to register a callback that
* is invoked each time data is committed to a database in wal mode.
*
* ^(The callback is invoked by SQLite after the commit has taken place and 
* the associated write-lock on the database released)^, so the implementation 
* may read, write or [checkpoint] the database as required.
*
* ^The first parameter passed to the callback function when it is invoked
* is a copy of the third parameter passed to sqlite3_wal_hook() when
* registering the callback. ^The second is a copy of the database handle.
* ^The third parameter is the name of the database that was written to -
* either "main" or the name of an [ATTACH]-ed database. ^The fourth parameter
* is the number of pages currently in the write-ahead log file,
* including those that were just committed.
*
* The callback function should normally return [SQLITE_OK].  ^If an error
* code is returned, that error will propagate back up through the
* SQLite code base to cause the statement that provoked the callback
* to report an error, though the commit will have still occurred. If the
* callback returns [SQLITE_ROW] or [SQLITE_DONE], or if it returns a value
* that does not correspond to any valid SQLite error code, the results
* are undefined.
*
* A single database handle may have at most a single write-ahead log callback 
* registered at one time. ^Calling [sqlite3_wal_hook()] replaces any
* previously registered write-ahead log callback. ^Note that the
* [sqlite3_wal_autocheckpoint()] interface and the
* [wal_autocheckpoint pragma] both invoke [sqlite3_wal_hook()] and will
* overwrite any prior [sqlite3_wal_hook()] settings.
```

<a id="sym-426504"></a>

## sqlite3_wal_autocheckpoint

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8328 · prototype

```
SQLITE_API int sqlite3_wal_autocheckpoint(sqlite3 * db,int N)
```

Комментарий исходника

```
* CAPI3REF: Configure an auto-checkpoint
* METHOD: sqlite3
*
* ^The [sqlite3_wal_autocheckpoint(D,N)] is a wrapper around
* [sqlite3_wal_hook()] that causes any database on [database connection] D
* to automatically [checkpoint]
* after committing a transaction if there are N or
* more frames in the [write-ahead log] file.  ^Passing zero or 
* a negative value as the nFrame parameter disables automatic
* checkpoints entirely.
*
* ^The callback registered by this function replaces any existing callback
* registered using [sqlite3_wal_hook()].  ^Likewise, registering a callback
* using [sqlite3_wal_hook()] disables the automatic checkpoint mechanism
* configured by this function.
*
* ^The [wal_autocheckpoint pragma] can be used to invoke this interface
* from SQL.
*
* ^Checkpoints initiated by this mechanism are
* [sqlite3_wal_checkpoint_v2|PASSIVE].
*
* ^Every new [database connection] defaults to having the auto-checkpoint
* enabled with a threshold of 1000 or [SQLITE_DEFAULT_WAL_AUTOCHECKPOINT]
* pages.  The use of this interface
* is only necessary if the default setting is found to be suboptimal
* for a particular application.
```

<a id="sym-426505"></a>

## sqlite3_wal_checkpoint

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8350 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint(sqlite3 * db,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint(D,X) is equivalent to
* [sqlite3_wal_checkpoint_v2](D,X,[SQLITE_CHECKPOINT_PASSIVE],0,0).)^
*
* In brief, sqlite3_wal_checkpoint(D,X) causes the content in the 
* [write-ahead log] for database X on [database connection] D to be
* transferred into the database file and for the write-ahead log to
* be reset.  See the [checkpointing] documentation for addition
* information.
*
* This interface used to be the only way to cause a checkpoint to
* occur.  But then the newer and more powerful [sqlite3_wal_checkpoint_v2()]
* interface was added.  This interface is retained for backwards
* compatibility and as a convenience for applications that need to manually
* start a callback but which do not need the full power (and corresponding
* complication) of [sqlite3_wal_checkpoint_v2()].
```

<a id="sym-426506"></a>

## sqlite3_wal_checkpoint_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8444 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint_v2(sqlite3 * db,const char * zDb,int eMode,int * pnLog,int * pnCkpt)
```

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint_v2(D,X,M,L,C) interface runs a checkpoint
* operation on database X of [database connection] D in mode M.  Status
* information is written back into integers pointed to by L and C.)^
* ^(The M parameter must be a valid [checkpoint mode]:)^
*
* <dl>
* <dt>SQLITE_CHECKPOINT_PASSIVE<dd>
*   ^Checkpoint as many frames as possible without waiting for any database 
*   readers or writers to finish, then sync the database file if all frames 
*   in the log were checkpointed. ^The [busy-handler callback]
*   is never invoked in the SQLITE_CHECKPOINT_PASSIVE mode.  
*   ^On the other hand, passive mode might leave the checkpoint unfinished
*   if there are concurrent readers or writers.
*
* <dt>SQLITE_CHECKPOINT_FULL<dd>
*   ^This mode blocks (it invokes the
*   [sqlite3_busy_handler|busy-handler callback]) until there is no
*   database writer and all readers are reading from the most recent database
*   snapshot. ^It then checkpoints all frames in the log file and syncs the
*   database file. ^This mode blocks new database writers while it is pending,
*   but new database readers are allowed to continue unimpeded.
*
* <dt>SQLITE_CHECKPOINT_RESTART<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_FULL with the addition
*   that after checkpointing the log file it blocks (calls the 
*   [busy-handler callback])
*   until all readers are reading from the database file only. ^This ensures 
*   that the next writer will restart the log file from the beginning.
*   ^Like SQLITE_CHECKPOINT_FULL, this mode blocks new
*   database writer attempts while it is pending, but does not impede readers.
*
* <dt>SQLITE_CHECKPOINT_TRUNCATE<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_RESTART with the
*   addition that it also truncates the log file to zero bytes just prior
*   to a successful return.
* </dl>
*
* ^If pnLog is not NULL, then *pnLog is set to the total number of frames in
* the log file or to -1 if the checkpoint could not run because
* of an error or because the database is not in [WAL mode]. ^If pnCkpt is not
* NULL,then *pnCkpt is set to the total number of checkpointed frames in the
* log file (including any that were already checkpointed before the function
* was called) or to -1 if the checkpoint could not run due to an error or
* because the database is not in WAL mode. ^Note that upon successful
* completion of an SQLITE_CHECKPOINT_TRUNCATE, the log file will have been
* truncated to zero bytes and so both *pnLog and *pnCkpt will be set to zero.
*
* ^All calls obtain an exclusive "checkpoint" lock on the database file. ^If
* any other process is running a checkpoint operation at the same time, the 
* lock cannot be obtained and SQLITE_BUSY is returned. ^Even if there is a 
* busy-handler configured, it will not be invoked in this case.
*
* ^The SQLITE_CHECKPOINT_FULL, RESTART and TRUNCATE modes also obtain the 
* exclusive "writer" lock on the database file. ^If the writer lock cannot be
* obtained immediately, and a busy-handler is configured, it is invoked and
* the writer lock retried until either the busy-handler returns 0 or the lock
* is successfully obtained. ^The busy-handler is also invoked while waiting for
* database readers as described above. ^If the busy-handler returns 0 before
* the writer lock is obtained or while waiting for database readers, the
* checkpoint operation proceeds from that point in the same way as 
* SQLITE_CHECKPOINT_PASSIVE - checkpointing as many frames as possible 
* without blocking any further. ^SQLITE_BUSY is returned in this case.
*
* ^If parameter zDb is NULL or points to a zero length string, then the
* specified operation is attempted on all WAL databases [attached] to 
* [database connection] db.  In this case the
* values written to output parameters *pnLog and *pnCkpt are undefined. ^If 
* an SQLITE_BUSY error is encountered when processing one or more of the 
* attached WAL databases, the operation is still attempted on any remaining 
* attached databases and SQLITE_BUSY is returned at the end. ^If any other 
* error occurs while processing an attached database, processing is abandoned 
* and the error code is returned to the caller immediately. ^If no error 
* (SQLITE_BUSY or otherwise) is encountered while processing the attached 
* databases, SQLITE_OK is returned.
*
* ^If database zDb is the name of an attached database that is not in WAL
* mode, SQLITE_OK is returned and both *pnLog and *pnCkpt set to -1. ^If
* zDb is not NULL (or a zero length string) and is not the name of any
* attached database, SQLITE_ERROR is returned to the caller.
*
* ^Unless it returns SQLITE_MISUSE,
* the sqlite3_wal_checkpoint_v2() interface
* sets the error information that is queried by
* [sqlite3_errcode()] and [sqlite3_errmsg()].
*
* ^The [PRAGMA wal_checkpoint] command can be used to invoke this interface
* from SQL.
```

<a id="sym-426507"></a>

## sqlite3_vtab_config

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8480 · prototype

```
SQLITE_API int sqlite3_vtab_config(sqlite3 *,int op,...)
```

Комментарий исходника

```
* CAPI3REF: Virtual Table Interface Configuration
*
* This function may be called by either the [xConnect] or [xCreate] method
* of a [virtual table] implementation to configure
* various facets of the virtual table interface.
*
* If this interface is invoked outside the context of an xConnect or
* xCreate virtual table method then the behavior is undefined.
*
* At present, there is only one option that may be configured using
* this function. (See [SQLITE_VTAB_CONSTRAINT_SUPPORT].)  Further options
* may be added in the future.
```

<a id="sym-426508"></a>

## sqlite3_vtab_on_conflict

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8533 · prototype

```
SQLITE_API int sqlite3_vtab_on_conflict(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Determine The Virtual Table Conflict Policy
*
* This function may only be called from within a call to the [xUpdate] method
* of a [virtual table] implementation for an INSERT or UPDATE operation. ^The
* value returned is one of [SQLITE_ROLLBACK], [SQLITE_IGNORE], [SQLITE_FAIL],
* [SQLITE_ABORT], or [SQLITE_REPLACE], according to the [ON CONFLICT] mode
* of the SQL statement that triggered the call to the [xUpdate] method of the
* [virtual table].
```

<a id="sym-426509"></a>

## sqlite3_vtab_nochange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8552 · prototype

```
SQLITE_API int sqlite3_vtab_nochange(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: Determine If Virtual Table Column Access Is For UPDATE
*
* If the sqlite3_vtab_nochange(X) routine is called within the [xColumn]
* method of a [virtual table], then it returns true if and only if the
* column is being fetched as part of an UPDATE operation during which the
* column value will not change.  Applications might use this to substitute
* a return value that is less expensive to compute and that the corresponding
* [xUpdate] method understands as a "no-change" value.
*
* If the [xColumn] method calls sqlite3_vtab_nochange() and finds that
* the column is not changed by the UPDATE statement, then the xColumn
* method can optionally return without setting a result, without calling
* any of the [sqlite3_result_int|sqlite3_result_xxxxx() interfaces].
* In that case, [sqlite3_value_nochange(X)] will return true for the
* same column in the [xUpdate] method.
```

<a id="sym-426510"></a>

## sqlite3_vtab_collation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8567 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL const char * sqlite3_vtab_collation(sqlite3_index_info *,int)
```

Комментарий исходника

```
* CAPI3REF: Determine The Collation For a Virtual Table Constraint
*
* This function may only be called from within a call to the [xBestIndex]
* method of a [virtual table]. 
*
* The first argument must be the sqlite3_index_info object that is the
* first parameter to the xBestIndex() method. The second argument must be
* an index into the aConstraint[] array belonging to the sqlite3_index_info
* structure passed to xBestIndex. This function returns a pointer to a buffer 
* containing the name of the collation sequence for the corresponding
* constraint.
```

<a id="sym-426511"></a>

## sqlite3_stmt_scanstatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8672 · prototype

```
SQLITE_API int sqlite3_stmt_scanstatus(sqlite3_stmt * pStmt,int idx,int iScanStatusOp,void * pOut)
```

Комментарий исходника

```
* CAPI3REF: Prepared Statement Scan Status
* METHOD: sqlite3_stmt
*
* This interface returns information about the predicted and measured
* performance for pStmt.  Advanced applications can use this
* interface to compare the predicted and the measured performance and
* issue warnings and/or rerun [ANALYZE] if discrepancies are found.
*
* Since this interface is expected to be rarely used, it is only
* available if SQLite is compiled using the [SQLITE_ENABLE_STMT_SCANSTATUS]
* compile-time option.
*
* The "iScanStatusOp" parameter determines which status information to return.
* The "iScanStatusOp" must be one of the [scanstatus options] or the behavior
* of this interface is undefined.
* ^The requested measurement is written into a variable pointed to by
* the "pOut" parameter.
* Parameter "idx" identifies the specific loop to retrieve statistics for.
* Loops are numbered starting from zero. ^If idx is out of range - less than
* zero or greater than or equal to the total number of loops used to implement
* the statement - a non-zero value is returned and the variable that pOut
* points to is unchanged.
*
* ^Statistics might not be available for all loops in all statements. ^In cases
* where there exist loops with no available statistics, this function behaves
* as if the loop did not exist - it returns non-zero and leave the variable
* that pOut points to unchanged.
*
* See also: [sqlite3_stmt_scanstatus_reset()]
```

<a id="sym-426512"></a>

## sqlite3_stmt_scanstatus_reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8688 · prototype

```
SQLITE_API void sqlite3_stmt_scanstatus_reset(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Zero Scan-Status Counters
* METHOD: sqlite3_stmt
*
* ^Zero all [sqlite3_stmt_scanstatus()] related event counters.
*
* This API is only available if the library is built with pre-processor
* symbol [SQLITE_ENABLE_STMT_SCANSTATUS] defined.
```

<a id="sym-426513"></a>

## sqlite3_db_cacheflush

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8720 · prototype

```
SQLITE_API int sqlite3_db_cacheflush(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Flush caches to disk mid-transaction
*
* ^If a write-transaction is open on [database connection] D when the
* [sqlite3_db_cacheflush(D)] interface invoked, any dirty
* pages in the pager-cache that are not currently in use are written out 
* to disk. A dirty page may be in use if a database cursor created by an
* active SQL statement is reading from it, or if it is page 1 of a database
* file (page 1 is always "in use").  ^The [sqlite3_db_cacheflush(D)]
* interface flushes caches for all schemas - "main", "temp", and
* any [attached] databases.
*
* ^If this function needs to obtain extra database locks before dirty pages 
* can be flushed to disk, it does so. ^If those locks cannot be obtained 
* immediately and there is a busy-handler callback configured, it is invoked
* in the usual manner. ^If the required lock still cannot be obtained, then
* the database is skipped and an attempt made to flush any dirty pages
* belonging to the next (if any) database. ^If any databases are skipped
* because locks cannot be obtained, but no other error occurs, this
* function returns SQLITE_BUSY.
*
* ^If any other error occurs while flushing dirty pages to disk (for
* example an IO error or out-of-memory condition), then processing is
* abandoned and an SQLite [error code] is returned to the caller immediately.
*
* ^Otherwise, if no error occurs, [sqlite3_db_cacheflush()] returns SQLITE_OK.
*
* ^This function does not set the database handle error code or message
* returned by the [sqlite3_errcode()] and [sqlite3_errmsg()] functions.
```

<a id="sym-426514"></a>

## sqlite3_preupdate_hook

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8805 · prototype

```
SQLITE_API void * sqlite3_preupdate_hook(sqlite3 * db,void (* xPreUpdate)(void * pCtx,sqlite3 * db,int op,char const * zDb,char const * zName,sqlite3_int64 iKey1,sqlite3_int64 iKey2),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426515"></a>

## sqlite3_preupdate_old

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8818 · prototype

```
SQLITE_API int sqlite3_preupdate_old(sqlite3 *,int,sqlite3_value **)
```

Реализация для этой записи пока не установлена.

<a id="sym-426516"></a>

## sqlite3_preupdate_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8819 · prototype

```
SQLITE_API int sqlite3_preupdate_count(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426517"></a>

## sqlite3_preupdate_depth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8820 · prototype

```
SQLITE_API int sqlite3_preupdate_depth(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-426518"></a>

## sqlite3_preupdate_new

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8821 · prototype

```
SQLITE_API int sqlite3_preupdate_new(sqlite3 *,int,sqlite3_value **)
```

Реализация для этой записи пока не установлена.

<a id="sym-426519"></a>

## sqlite3_system_errno

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8834 · prototype

```
SQLITE_API int sqlite3_system_errno(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Low-level system error code
*
* ^Attempt to return the underlying operating system error code or error
* number that caused the most recent I/O error or failure to open a file.
* The return value is OS-dependent.  For example, on unix systems, after
* [sqlite3_open_v2()] returns [SQLITE_CANTOPEN], this interface could be
* called to get back the underlying "errno" that caused the problem, such
* as ENOSPC, EAUTH, EISDIR, and so forth.
```

<a id="sym-426520"></a>

## sqlite3_snapshot_get

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8909 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_get(sqlite3 * db,const char * zSchema,sqlite3_snapshot ** ppSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Record A Database Snapshot
* EXPERIMENTAL
*
* ^The [sqlite3_snapshot_get(D,S,P)] interface attempts to make a
* new [sqlite3_snapshot] object that records the current state of
* schema S in database connection D.  ^On success, the
* [sqlite3_snapshot_get(D,S,P)] interface writes a pointer to the newly
* created [sqlite3_snapshot] object into *P and returns SQLITE_OK.
* If there is not already a read-transaction open on schema S when
* this function is called, one is opened automatically. 
*
* The following must be true for this function to succeed. If any of
* the following statements are false when sqlite3_snapshot_get() is
* called, SQLITE_ERROR is returned. The final value of *P is undefined
* in this case. 
*
* <ul>
*   <li> The database handle must be in [autocommit mode].
*
*   <li> Schema S of [database connection] D must be a [WAL mode] database.
*
*   <li> There must not be a write transaction open on schema S of database
*        connection D.
*
*   <li> One or more transactions must have been written to the current wal
*        file since it was created on disk (by any connection). This means
*        that a snapshot cannot be taken on a wal mode database with no wal 
*        file immediately after it is first opened. At least one transaction
*        must be written to it first.
* </ul>
*
* This function may also return SQLITE_NOMEM.  If it is called with the
* database handle in autocommit mode but fails for some other reason, 
* whether or not a read transaction is opened on schema S is undefined.
*
* The [sqlite3_snapshot] object returned from a successful call to
* [sqlite3_snapshot_get()] must be freed using [sqlite3_snapshot_free()]
* to avoid a memory leak.
*
* The [sqlite3_snapshot_get()] interface is only available when the
* SQLITE_ENABLE_SNAPSHOT compile-time option is used.
```

<a id="sym-426521"></a>

## sqlite3_snapshot_open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8947 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_open(sqlite3 * db,const char * zSchema,sqlite3_snapshot * pSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Start a read transaction on an historical snapshot
* EXPERIMENTAL
*
* ^The [sqlite3_snapshot_open(D,S,P)] interface starts a
* read transaction for schema S of
* [database connection] D such that the read transaction
* refers to historical [snapshot] P, rather than the most
* recent change to the database.
* ^The [sqlite3_snapshot_open()] interface returns SQLITE_OK on success
* or an appropriate [error code] if it fails.
*
* ^In order to succeed, a call to [sqlite3_snapshot_open(D,S,P)] must be
* the first operation following the [BEGIN] that takes the schema S
* out of [autocommit mode].
* ^In other words, schema S must not currently be in
* a transaction for [sqlite3_snapshot_open(D,S,P)] to work, but the
* database connection D must be out of [autocommit mode].
* ^A [snapshot] will fail to open if it has been overwritten by a
* [checkpoint].
* ^(A call to [sqlite3_snapshot_open(D,S,P)] will fail if the
* database connection D does not know that the database file for
* schema S is in [WAL mode].  A database connection might not know
* that the database file is in [WAL mode] if there has been no prior
* I/O on that database connection, or if the database entered [WAL mode] 
* after the most recent I/O on the database connection.)^
* (Hint: Run "[PRAGMA application_id]" against a newly opened
* database connection in order to make it ready to use snapshots.)
*
* The [sqlite3_snapshot_open()] interface is only available when the
* SQLITE_ENABLE_SNAPSHOT compile-time option is used.
```

<a id="sym-426522"></a>

## sqlite3_snapshot_free

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8964 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL void sqlite3_snapshot_free(sqlite3_snapshot *)
```

Комментарий исходника

```
* CAPI3REF: Destroy a snapshot
* EXPERIMENTAL
*
* ^The [sqlite3_snapshot_free(P)] interface destroys [sqlite3_snapshot] P.
* The application must eventually free every [sqlite3_snapshot] object
* using this routine to avoid a memory leak.
*
* The [sqlite3_snapshot_free()] interface is only available when the
* SQLITE_ENABLE_SNAPSHOT compile-time option is used.
```

<a id="sym-426523"></a>

## sqlite3_snapshot_cmp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 8988 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_cmp(sqlite3_snapshot * p1,sqlite3_snapshot * p2)
```

Комментарий исходника

```
* CAPI3REF: Compare the ages of two snapshot handles.
* EXPERIMENTAL
*
* The sqlite3_snapshot_cmp(P1, P2) interface is used to compare the ages
* of two valid snapshot handles. 
*
* If the two snapshot handles are not associated with the same database 
* file, the result of the comparison is undefined. 
*
* Additionally, the result of the comparison is only valid if both of the
* snapshot handles were obtained by calling sqlite3_snapshot_get() since the
* last time the wal file was deleted. The wal file is deleted when the
* database is changed back to rollback mode or when the number of database
* clients drops to zero. If either snapshot handle was obtained before the 
* wal file was last deleted, the value returned by this function 
* is undefined.
*
* Otherwise, this API returns a negative value if P1 refers to an older
* snapshot than P2, zero if the two handles refer to the same database
* snapshot, and a positive value if P1 is a newer snapshot than P2.
```

<a id="sym-426524"></a>

## sqlite3_snapshot_recover

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9013 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_recover(sqlite3 * db,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Recover snapshots from a wal file
* EXPERIMENTAL
*
* If all connections disconnect from a database file but do not perform
* a checkpoint, the existing wal file is opened along with the database
* file the next time the database is opened. At this point it is only
* possible to successfully call sqlite3_snapshot_open() to open the most
* recent snapshot of the database (the one at the head of the wal file),
* even though the wal file may contain other valid snapshots for which
* clients have sqlite3_snapshot handles.
*
* This function attempts to scan the wal file associated with database zDb
* of database handle db and make all valid snapshots available to
* sqlite3_snapshot_open(). It is an error if there is already a read
* transaction open on the database, or if the database is not a wal mode
* database.
*
* SQLITE_OK is returned if successful, or an SQLite error code otherwise.
```

<a id="sym-426525"></a>

## sqlite3_serialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9051 · prototype

```
SQLITE_API unsigned char * sqlite3_serialize(sqlite3 * db,const char * zSchema,sqlite3_int64 * piSize,unsigned int mFlags)
```

Комментарий исходника

```
* CAPI3REF: Serialize a database
*
* The sqlite3_serialize(D,S,P,F) interface returns a pointer to memory
* that is a serialization of the S database on [database connection] D.
* If P is not a NULL pointer, then the size of the database in bytes
* is written into *P.
*
* For an ordinary on-disk database file, the serialization is just a
* copy of the disk file.  For an in-memory database or a "TEMP" database,
* the serialization is the same sequence of bytes which would be written
* to disk if that database where backed up to disk.
*
* The usual case is that sqlite3_serialize() copies the serialization of
* the database into memory obtained from [sqlite3_malloc64()] and returns
* a pointer to that memory.  The caller is responsible for freeing the
* returned value to avoid a memory leak.  However, if the F argument
* contains the SQLITE_SERIALIZE_NOCOPY bit, then no memory allocations
* are made, and the sqlite3_serialize() function will return a pointer
* to the contiguous memory representation of the database that SQLite
* is currently using for that database, or NULL if the no such contiguous
* memory representation of the database exists.  A contiguous memory
* representation of the database will usually only exist if there has
* been a prior call to [sqlite3_deserialize(D,S,...)] with the same
* values of D and S.
* The size of the database is written into *P even if the 
* SQLITE_SERIALIZE_NOCOPY bit is set but no contiguous copy
* of the database exists.
*
* A call to sqlite3_serialize(D,S,P,F) might return NULL even if the
* SQLITE_SERIALIZE_NOCOPY bit is omitted from argument F if a memory
* allocation error occurs.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_DESERIALIZE] option.
```

<a id="sym-426526"></a>

## sqlite3_deserialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9103 · prototype

```
SQLITE_API int sqlite3_deserialize(sqlite3 * db,const char * zSchema,unsigned char * pData,sqlite3_int64 szDb,sqlite3_int64 szBuf,unsigned mFlags)
```

Комментарий исходника

```
* CAPI3REF: Deserialize a database
*
* The sqlite3_deserialize(D,S,P,N,M,F) interface causes the 
* [database connection] D to disconnect from database S and then
* reopen S as an in-memory database based on the serialization contained
* in P.  The serialized database P is N bytes in size.  M is the size of
* the buffer P, which might be larger than N.  If M is larger than N, and
* the SQLITE_DESERIALIZE_READONLY bit is not set in F, then SQLite is
* permitted to add content to the in-memory database as long as the total
* size does not exceed M bytes.
*
* If the SQLITE_DESERIALIZE_FREEONCLOSE bit is set in F, then SQLite will
* invoke sqlite3_free() on the serialization buffer when the database
* connection closes.  If the SQLITE_DESERIALIZE_RESIZEABLE bit is set, then
* SQLite will try to increase the buffer size using sqlite3_realloc64()
* if writes on the database cause it to grow larger than M bytes.
*
* The sqlite3_deserialize() interface will fail with SQLITE_BUSY if the
* database is currently in a read transaction or is involved in a backup
* operation.
*
* If sqlite3_deserialize(D,S,P,N,M,F) fails for any reason and if the 
* SQLITE_DESERIALIZE_FREEONCLOSE bit is set in argument F, then
* [sqlite3_free()] is invoked on argument P prior to returning.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_DESERIALIZE] option.
```

<a id="sym-426527"></a>

## sqlite3_rtree_geometry_callback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9190 · prototype

```
SQLITE_API int sqlite3_rtree_geometry_callback(sqlite3 * db,const char * zGeom,int (* xGeom)(sqlite3_rtree_geometry *,int,sqlite3_rtree_dbl *,int *),void * pContext)
```

Комментарий исходника

```
* Register a geometry callback named zGeom that can be used as part of an
* R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zGeom(... params ...)
```

<a id="sym-426528"></a>

## sqlite3_rtree_query_callback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9216 · prototype

```
SQLITE_API int sqlite3_rtree_query_callback(sqlite3 * db,const char * zQueryFunc,int (* xQueryFunc)(sqlite3_rtree_query_info *),void * pContext,void (* xDestructor)(void *))
```

Комментарий исходника

```
* Register a 2nd-generation geometry callback named zScore that can be 
* used as part of an R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zQueryFunc(... params ...)
```

<a id="sym-426529"></a>

## sqlite3session_create

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9329 · prototype

```
SQLITE_API int sqlite3session_create(sqlite3 * db,const char * zDb,sqlite3_session ** ppSession)
```

Комментарий исходника

```
* CAPI3REF: Create A New Session Object
* CONSTRUCTOR: sqlite3_session
*
* Create a new session object attached to database handle db. If successful,
* a pointer to the new object is written to *ppSession and SQLITE_OK is
* returned. If an error occurs, *ppSession is set to NULL and an SQLite
* error code (e.g. SQLITE_NOMEM) is returned.
*
* It is possible to create multiple session objects attached to a single
* database handle.
*
* Session objects created using this function should be deleted using the
* [sqlite3session_delete()] function before the database handle that they
* are attached to is itself closed. If the database handle is closed before
* the session object is deleted, then the results of calling any session
* module function, including [sqlite3session_delete()] on the session object
* are undefined.
*
* Because the session module uses the [sqlite3_preupdate_hook()] API, it
* is not possible for an application to register a pre-update hook on a
* database handle that has one or more session objects attached. Nor is
* it possible to create a session object attached to a database handle for
* which a pre-update hook is already defined. The results of attempting 
* either of these things are undefined.
*
* The session object will be used to create changesets for tables in
* database zDb, where zDb is either "main", or "temp", or the name of an
* attached database. It is not an error if database zDb is not attached
* to the database when the session object is created.
```

<a id="sym-426530"></a>

## sqlite3session_delete

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9348 · prototype

```
SQLITE_API void sqlite3session_delete(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Delete A Session Object
* DESTRUCTOR: sqlite3_session
*
* Delete a session object previously allocated using 
* [sqlite3session_create()]. Once a session object has been deleted, the
* results of attempting to use pSession with any other session module
* function are undefined.
*
* Session objects must be deleted before the database handle to which they
* are attached is closed. Refer to the documentation for 
* [sqlite3session_create()] for details.
```

<a id="sym-426531"></a>

## sqlite3session_enable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9369 · prototype

```
SQLITE_API int sqlite3session_enable(sqlite3_session * pSession,int bEnable)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable A Session Object
* METHOD: sqlite3_session
*
* Enable or disable the recording of changes by a session object. When
* enabled, a session object records changes made to the database. When
* disabled - it does not. A newly created session object is enabled.
* Refer to the documentation for [sqlite3session_changeset()] for further
* details regarding how enabling and disabling a session object affects
* the eventual changesets.
*
* Passing zero to this function disables the session. Passing a value
* greater than zero enables it. Passing a value less than zero is a 
* no-op, and may be used to query the current state of the session.
*
* The return value indicates the final state of the session object: 0 if 
* the session is disabled, or 1 if it is enabled.
```

<a id="sym-426532"></a>

## sqlite3session_indirect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9399 · prototype

```
SQLITE_API int sqlite3session_indirect(sqlite3_session * pSession,int bIndirect)
```

Комментарий исходника

```
* CAPI3REF: Set Or Clear the Indirect Change Flag
* METHOD: sqlite3_session
*
* Each change recorded by a session object is marked as either direct or
* indirect. A change is marked as indirect if either:
*
* <ul>
*   <li> The session object "indirect" flag is set when the change is
*        made, or
*   <li> The change is made by an SQL trigger or foreign key action 
*        instead of directly as a result of a users SQL statement.
* </ul>
*
* If a single row is affected by more than one operation within a session,
* then the change is considered indirect if all operations meet the criteria
* for an indirect change above, or direct otherwise.
*
* This function is used to set, clear or query the session object indirect
* flag.  If the second argument passed to this function is zero, then the
* indirect flag is cleared. If it is greater than zero, the indirect flag
* is set. Passing a value less than zero does not modify the current value
* of the indirect flag, and may be used to query the current state of the 
* indirect flag for the specified session object.
*
* The return value indicates the final state of the indirect flag: 0 if 
* it is clear, or 1 if it is set.
```

<a id="sym-426533"></a>

## sqlite3session_attach

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9459 · prototype

```
SQLITE_API int sqlite3session_attach(sqlite3_session * pSession,const char * zTab)
```

Комментарий исходника

```
* CAPI3REF: Attach A Table To A Session Object
* METHOD: sqlite3_session
*
* If argument zTab is not NULL, then it is the name of a table to attach
* to the session object passed as the first argument. All subsequent changes 
* made to the table while the session object is enabled will be recorded. See 
* documentation for [sqlite3session_changeset()] for further details.
*
* Or, if argument zTab is NULL, then changes are recorded for all tables
* in the database. If additional tables are added to the database (by 
* executing "CREATE TABLE" statements) after this call is made, changes for 
* the new tables are also recorded.
*
* Changes can only be recorded for tables that have a PRIMARY KEY explicitly
* defined as part of their CREATE TABLE statement. It does not matter if the 
* PRIMARY KEY is an "INTEGER PRIMARY KEY" (rowid alias) or not. The PRIMARY
* KEY may consist of a single column, or may be a composite key.
* 
* It is not an error if the named table does not exist in the database. Nor
* is it an error if the named table does not have a PRIMARY KEY. However,
* no changes will be recorded in either of these scenarios.
*
* Changes are not recorded for individual rows that have NULL values stored
* in one or more of their PRIMARY KEY columns.
*
* SQLITE_OK is returned if the call completes without error. Or, if an error 
* occurs, an SQLite error code (e.g. SQLITE_NOMEM) is returned.
*
* <h3>Special sqlite_stat1 Handling</h3>
*
* As of SQLite version 3.22.0, the "sqlite_stat1" table is an exception to 
* some of the rules above. In SQLite, the schema of sqlite_stat1 is:
*  <pre>
*  &nbsp;     CREATE TABLE sqlite_stat1(tbl,idx,stat)  
*  </pre>
*
* Even though sqlite_stat1 does not have a PRIMARY KEY, changes are 
* recorded for it as if the PRIMARY KEY is (tbl,idx). Additionally, changes 
* are recorded for rows for which (idx IS NULL) is true. However, for such
* rows a zero-length blob (SQL value X'') is stored in the changeset or
* patchset instead of a NULL value. This allows such changesets to be
* manipulated by legacy implementations of sqlite3changeset_invert(),
* concat() and similar.
*
* The sqlite3changeset_apply() function automatically converts the 
* zero-length blob back to a NULL value when updating the sqlite_stat1
* table. However, if the application calls sqlite3changeset_new(),
* sqlite3changeset_old() or sqlite3changeset_conflict on a changeset 
* iterator directly (including on a changeset iterator passed to a
* conflict-handler callback) then the X'' value is returned. The application
* must translate X'' to NULL itself if required.
*
* Legacy (older than 3.22.0) versions of the sessions module cannot capture
* changes made to the sqlite_stat1 table. Legacy versions of the
* sqlite3changeset_apply() function silently ignore any modifications to the
* sqlite_stat1 table that are part of a changeset or patchset.
```

<a id="sym-426534"></a>

## sqlite3session_table_filter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9474 · prototype

```
SQLITE_API void sqlite3session_table_filter(sqlite3_session * pSession,int (* xFilter)(void * pCtx,const char * zTab),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Set a table filter on a Session Object.
* METHOD: sqlite3_session
*
* The second argument (xFilter) is the "filter callback". For changes to rows 
* in tables that are not attached to the Session object, the filter is called
* to determine whether changes to the table's rows should be tracked or not. 
* If xFilter returns 0, changes is not tracked. Note that once a table is 
* attached, xFilter will not be called again.
```

<a id="sym-426535"></a>

## sqlite3session_changeset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9588 · prototype

```
SQLITE_API int sqlite3session_changeset(sqlite3_session * pSession,int * pnChangeset,void ** ppChangeset)
```

Комментарий исходника

```
* CAPI3REF: Generate A Changeset From A Session Object
* METHOD: sqlite3_session
*
* Obtain a changeset containing changes to the tables attached to the 
* session object passed as the first argument. If successful, 
* set *ppChangeset to point to a buffer containing the changeset 
* and *pnChangeset to the size of the changeset in bytes before returning
* SQLITE_OK. If an error occurs, set both *ppChangeset and *pnChangeset to
* zero and return an SQLite error code.
*
* A changeset consists of zero or more INSERT, UPDATE and/or DELETE changes,
* each representing a change to a single row of an attached table. An INSERT
* change contains the values of each field of a new database row. A DELETE
* contains the original values of each field of a deleted database row. An
* UPDATE change contains the original values of each field of an updated
* database row along with the updated values for each updated non-primary-key
* column. It is not possible for an UPDATE change to represent a change that
* modifies the values of primary key columns. If such a change is made, it
* is represented in a changeset as a DELETE followed by an INSERT.
*
* Changes are not recorded for rows that have NULL values stored in one or 
* more of their PRIMARY KEY columns. If such a row is inserted or deleted,
* no corresponding change is present in the changesets returned by this
* function. If an existing row with one or more NULL values stored in
* PRIMARY KEY columns is updated so that all PRIMARY KEY columns are non-NULL,
* only an INSERT is appears in the changeset. Similarly, if an existing row
* with non-NULL PRIMARY KEY values is updated so that one or more of its
* PRIMARY KEY columns are set to NULL, the resulting changeset contains a
* DELETE change only.
*
* The contents of a changeset may be traversed using an iterator created
* using the [sqlite3changeset_start()] API. A changeset may be applied to
* a database with a compatible schema using the [sqlite3changeset_apply()]
* API.
*
* Within a changeset generated by this function, all changes related to a
* single table are grouped together. In other words, when iterating through
* a changeset or when applying a changeset to a database, all changes related
* to a single table are processed before moving on to the next table. Tables
* are sorted in the same order in which they were attached (or auto-attached)
* to the sqlite3_session object. The order in which the changes related to
* a single table are stored is undefined.
*
* Following a successful call to this function, it is the responsibility of
* the caller to eventually free the buffer that *ppChangeset points to using
* [sqlite3_free()].
*
* <h3>Changeset Generation</h3>
*
* Once a table has been attached to a session object, the session object
* records the primary key values of all new rows inserted into the table.
* It also records the original primary key and other column values of any
* deleted or updated rows. For each unique primary key value, data is only
* recorded once - the first time a row with said primary key is inserted,
* updated or deleted in the lifetime of the session.
*
* There is one exception to the previous paragraph: when a row is inserted,
* updated or deleted, if one or more of its primary key columns contain a
* NULL value, no record of the change is made.
*
* The session object therefore accumulates two types of records - those
* that consist of primary key values only (created when the user inserts
* a new record) and those that consist of the primary key values and the
* original values of other table columns (created when the users deletes
* or updates a record).
*
* When this function is called, the requested changeset is created using
* both the accumulated records and the current contents of the database
* file. Specifically:
*
* <ul>
*   <li> For each record generated by an insert, the database is queried
*        for a row with a matching primary key. If one is found, an INSERT
*        change is added to the changeset. If no such row is found, no change 
*        is added to the changeset.
*
*   <li> For each record generated by an update or delete, the database is 
*        queried for a row with a matching primary key. If such a row is
*        found and one or more of the non-primary key fields have been
*        modified from their original values, an UPDATE change is added to 
*        the changeset. Or, if no such row is found in the table, a DELETE 
*        change is added to the changeset. If there is a row with a matching
*        primary key in the database, but all fields contain their original
*        values, no change is added to the changeset.
* </ul>
*
* This means, amongst other things, that if a row is inserted and then later
* deleted while a session object is active, neither the insert nor the delete
* will be present in the changeset. Or if a row is deleted and then later a 
* row with the same primary key values inserted while a session object is
* active, the resulting changeset will contain an UPDATE change instead of
* a DELETE and an INSERT.
*
* When a session object is disabled (see the [sqlite3session_enable()] API),
* it does not accumulate records when rows are inserted, updated or deleted.
* This may appear to have some counter-intuitive effects if a single row
* is written to more than once during a session. For example, if a row
* is inserted while a session object is enabled, then later deleted while 
* the same session object is disabled, no INSERT record will appear in the
* changeset, even though the delete took place while the session was disabled.
* Or, if one field of a row is updated while a session is disabled, and 
* another field of the same row is updated while the session is enabled, the
* resulting changeset will contain an UPDATE change that updates both fields.
```

<a id="sym-426536"></a>

## sqlite3session_diff

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9651 · prototype

```
SQLITE_API int sqlite3session_diff(sqlite3_session * pSession,const char * zFromDb,const char * zTbl,char ** pzErrMsg)
```

Комментарий исходника

```
* CAPI3REF: Load The Difference Between Tables Into A Session
* METHOD: sqlite3_session
*
* If it is not already attached to the session object passed as the first
* argument, this function attaches table zTbl in the same manner as the
* [sqlite3session_attach()] function. If zTbl does not exist, or if it
* does not have a primary key, this function is a no-op (but does not return
* an error).
*
* Argument zFromDb must be the name of a database ("main", "temp" etc.)
* attached to the same database handle as the session object that contains 
* a table compatible with the table attached to the session by this function.
* A table is considered compatible if it:
*
* <ul>
*   <li> Has the same name,
*   <li> Has the same set of columns declared in the same order, and
*   <li> Has the same PRIMARY KEY definition.
* </ul>
*
* If the tables are not compatible, SQLITE_SCHEMA is returned. If the tables
* are compatible but do not have any PRIMARY KEY columns, it is not an error
* but no changes are added to the session object. As with other session
* APIs, tables without PRIMARY KEYs are simply ignored.
*
* This function adds a set of changes to the session object that could be
* used to update the table in database zFrom (call this the "from-table") 
* so that its content is the same as the table attached to the session 
* object (call this the "to-table"). Specifically:
*
* <ul>
*   <li> For each row (primary key) that exists in the to-table but not in 
*     the from-table, an INSERT record is added to the session object.
*
*   <li> For each row (primary key) that exists in the to-table but not in 
*     the from-table, a DELETE record is added to the session object.
*
*   <li> For each row (primary key) that exists in both tables, but features 
*     different non-PK values in each, an UPDATE record is added to the
*     session.  
* </ul>
*
* To clarify, if this function is called and then a changeset constructed
* using [sqlite3session_changeset()], then after applying that changeset to 
* database zFrom the contents of the two compatible tables would be 
* identical.
*
* It an error if database zFrom does not exist or does not contain the
* required compatible table.
*
* If the operation successful, SQLITE_OK is returned. Otherwise, an SQLite
* error code. In this case, if argument pzErrMsg is not NULL, *pzErrMsg
* may be set to point to a buffer containing an English language error 
* message. It is the responsibility of the caller to free this buffer using
* sqlite3_free().
```

<a id="sym-426537"></a>

## sqlite3session_patchset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9688 · prototype

```
SQLITE_API int sqlite3session_patchset(sqlite3_session * pSession,int * pnPatchset,void ** ppPatchset)
```

Комментарий исходника

```
* CAPI3REF: Generate A Patchset From A Session Object
* METHOD: sqlite3_session
*
* The differences between a patchset and a changeset are that:
*
* <ul>
*   <li> DELETE records consist of the primary key fields only. The 
*        original values of other fields are omitted.
*   <li> The original values of any modified fields are omitted from 
*        UPDATE records.
* </ul>
*
* A patchset blob may be used with up to date versions of all 
* sqlite3changeset_xxx API functions except for sqlite3changeset_invert(), 
* which returns SQLITE_CORRUPT if it is passed a patchset. Similarly,
* attempting to use a patchset blob with old versions of the
* sqlite3changeset_xxx APIs also provokes an SQLITE_CORRUPT error. 
*
* Because the non-primary key "old.*" fields are omitted, no 
* SQLITE_CHANGESET_DATA conflicts can be detected or reported if a patchset
* is passed to the sqlite3changeset_apply() API. Other conflict types work
* in the same way as for changesets.
*
* Changes within a patchset are ordered in the same way as for changesets
* generated by the sqlite3session_changeset() function (i.e. all changes for
* a single table are grouped together, tables appear in the order in which
* they were attached to the session object).
```

<a id="sym-426538"></a>

## sqlite3session_isempty

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9709 · prototype

```
SQLITE_API int sqlite3session_isempty(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Test if a changeset has recorded any changes.
*
* Return non-zero if no changes to attached tables have been recorded by 
* the session object passed as the first argument. Otherwise, if one or 
* more changes have been recorded, return zero.
*
* Even if this function returns zero, it is possible that calling
* [sqlite3session_changeset()] on the session handle may still return a
* changeset that contains no changes. This can happen when a row in 
* an attached table is modified and then later on the original values 
* are restored. However, if this function returns non-zero, then it is
* guaranteed that a call to sqlite3session_changeset() will return a 
* changeset containing zero changes.
```

<a id="sym-426539"></a>

## sqlite3changeset_start

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9745 · prototype

```
SQLITE_API int sqlite3changeset_start(sqlite3_changeset_iter ** pp,int nChangeset,void * pChangeset)
```

Комментарий исходника

```
* CAPI3REF: Create An Iterator To Traverse A Changeset 
* CONSTRUCTOR: sqlite3_changeset_iter
*
* Create an iterator used to iterate through the contents of a changeset.
* If successful, *pp is set to point to the iterator handle and SQLITE_OK
* is returned. Otherwise, if an error occurs, *pp is set to zero and an
* SQLite error code is returned.
*
* The following functions can be used to advance and query a changeset 
* iterator created by this function:
*
* <ul>
*   <li> [sqlite3changeset_next()]
*   <li> [sqlite3changeset_op()]
*   <li> [sqlite3changeset_new()]
*   <li> [sqlite3changeset_old()]
* </ul>
*
* It is the responsibility of the caller to eventually destroy the iterator
* by passing it to [sqlite3changeset_finalize()]. The buffer containing the
* changeset (pChangeset) must remain valid until after the iterator is
* destroyed.
*
* Assuming the changeset blob was created by one of the
* [sqlite3session_changeset()], [sqlite3changeset_concat()] or
* [sqlite3changeset_invert()] functions, all changes within the changeset 
* that apply to a single table are grouped together. This means that when 
* an application iterates through a changeset using an iterator created by 
* this function, all changes that relate to a single table are visited 
* consecutively. There is no chance that the iterator will visit a change 
* the applies to table X, then one for table Y, and then later on visit 
* another change for table X.
```

<a id="sym-426540"></a>

## sqlite3changeset_next

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9775 · prototype

```
SQLITE_API int sqlite3changeset_next(sqlite3_changeset_iter * pIter)
```

Комментарий исходника

```
* CAPI3REF: Advance A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function may only be used with iterators created by function
* [sqlite3changeset_start()]. If it is called on an iterator passed to
* a conflict-handler callback by [sqlite3changeset_apply()], SQLITE_MISUSE
* is returned and the call has no effect.
*
* Immediately after an iterator is created by sqlite3changeset_start(), it
* does not point to any change in the changeset. Assuming the changeset
* is not empty, the first call to this function advances the iterator to
* point to the first change in the changeset. Each subsequent call advances
* the iterator to point to the next change in the changeset (if any). If
* no error occurs and the iterator points to a valid change after a call
* to sqlite3changeset_next() has advanced it, SQLITE_ROW is returned. 
* Otherwise, if all changes in the changeset have already been visited,
* SQLITE_DONE is returned.
*
* If an error occurs, an SQLite error code is returned. Possible error 
* codes include SQLITE_CORRUPT (if the changeset buffer is corrupt) or 
* SQLITE_NOMEM.
```

<a id="sym-426541"></a>

## sqlite3changeset_op

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9804 · prototype

```
SQLITE_API int sqlite3changeset_op(sqlite3_changeset_iter * pIter,const char ** pzTab,int * pnCol,int * pOp,int * pbIndirect)
```

Комментарий исходника

```
* CAPI3REF: Obtain The Current Operation From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned [SQLITE_ROW]. If this
* is not the case, this function returns [SQLITE_MISUSE].
*
* If argument pzTab is not NULL, then *pzTab is set to point to a
* nul-terminated utf-8 encoded string containing the name of the table
* affected by the current change. The buffer remains valid until either
* sqlite3changeset_next() is called on the iterator or until the 
* conflict-handler function returns. If pnCol is not NULL, then *pnCol is 
* set to the number of columns in the table affected by the change. If
* pbIncorrect is not NULL, then *pbIndirect is set to true (1) if the change
* is an indirect change, or false (0) otherwise. See the documentation for
* [sqlite3session_indirect()] for a description of direct and indirect
* changes. Finally, if pOp is not NULL, then *pOp is set to one of 
* [SQLITE_INSERT], [SQLITE_DELETE] or [SQLITE_UPDATE], depending on the 
* type of change that the iterator currently points to.
*
* If no error occurs, SQLITE_OK is returned. If an error does occur, an
* SQLite error code is returned. The values of the output variables may not
* be trusted in this case.
```

<a id="sym-426542"></a>

## sqlite3changeset_pk

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9838 · prototype

```
SQLITE_API int sqlite3changeset_pk(sqlite3_changeset_iter * pIter,unsigned char ** pabPK,int * pnCol)
```

Комментарий исходника

```
* CAPI3REF: Obtain The Primary Key Definition Of A Table
* METHOD: sqlite3_changeset_iter
*
* For each modified table, a changeset includes the following:
*
* <ul>
*   <li> The number of columns in the table, and
*   <li> Which of those columns make up the tables PRIMARY KEY.
* </ul>
*
* This function is used to find which columns comprise the PRIMARY KEY of
* the table modified by the change that iterator pIter currently points to.
* If successful, *pabPK is set to point to an array of nCol entries, where
* nCol is the number of columns in the table. Elements of *pabPK are set to
* 0x01 if the corresponding column is part of the tables primary key, or
* 0x00 if it is not.
*
* If argument pnCol is not NULL, then *pnCol is set to the number of columns
* in the table.
*
* If this function is called when the iterator does not point to a valid
* entry, SQLITE_MISUSE is returned and the output variables zeroed. Otherwise,
* SQLITE_OK is returned and the output variables populated as described
* above.
```

<a id="sym-426543"></a>

## sqlite3changeset_old

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9869 · prototype

```
SQLITE_API int sqlite3changeset_old(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain old.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW. 
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_DELETE] or [SQLITE_UPDATE]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of 
* original row values stored as part of the UPDATE or DELETE change and
* returns SQLITE_OK. The name of the function comes from the fact that this 
* is similar to the "old.*" columns available to update or delete triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-426544"></a>

## sqlite3changeset_new

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9903 · prototype

```
SQLITE_API int sqlite3changeset_new(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain new.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW. 
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_UPDATE] or [SQLITE_INSERT]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of 
* new row values stored as part of the UPDATE or INSERT change and
* returns SQLITE_OK. If the change is an UPDATE and does not include
* a new value for the requested column, *ppValue is set to NULL and 
* SQLITE_OK returned. The name of the function comes from the fact that 
* this is similar to the "new.*" columns available to update or delete 
* triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-426545"></a>

## sqlite3changeset_conflict

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9931 · prototype

```
SQLITE_API int sqlite3changeset_conflict(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain Conflicting Row Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function should only be used with iterator objects passed to a
* conflict-handler callback by [sqlite3changeset_apply()] with either
* [SQLITE_CHANGESET_DATA] or [SQLITE_CHANGESET_CONFLICT]. If this function
* is called on any other iterator, [SQLITE_MISUSE] is returned and *ppValue
* is set to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the 
* "conflicting row" associated with the current conflict-handler callback
* and returns SQLITE_OK.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-426546"></a>

## sqlite3changeset_fk_conflicts

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9948 · prototype

```
SQLITE_API int sqlite3changeset_fk_conflicts(sqlite3_changeset_iter * pIter,int * pnOut)
```

Комментарий исходника

```
* CAPI3REF: Determine The Number Of Foreign Key Constraint Violations
* METHOD: sqlite3_changeset_iter
*
* This function may only be called with an iterator passed to an
* SQLITE_CHANGESET_FOREIGN_KEY conflict handler callback. In this case
* it sets the output variable to the total number of known foreign key
* violations in the destination database and returns SQLITE_OK.
*
* In all other cases this function returns SQLITE_MISUSE.
```

<a id="sym-426547"></a>

## sqlite3changeset_finalize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 9984 · prototype

```
SQLITE_API int sqlite3changeset_finalize(sqlite3_changeset_iter * pIter)
```

Комментарий исходника

```
* CAPI3REF: Finalize A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function is used to finalize an iterator allocated with
* [sqlite3changeset_start()].
*
* This function should only be called on iterators created using the
* [sqlite3changeset_start()] function. If an application calls this
* function with an iterator passed to a conflict-handler by
* [sqlite3changeset_apply()], [SQLITE_MISUSE] is immediately returned and the
* call has no effect.
*
* If an error was encountered within a call to an sqlite3changeset_xxx()
* function (for example an [SQLITE_CORRUPT] in [sqlite3changeset_next()] or an 
* [SQLITE_NOMEM] in [sqlite3changeset_new()]) then an error code corresponding
* to that error is returned by this function. Otherwise, SQLITE_OK is
* returned. This is to allow the following pattern (pseudo-code):
*
* <pre>
*   sqlite3changeset_start();
*   while( SQLITE_ROW==sqlite3changeset_next() ){
*     // Do something with change.
*   }
*   rc = sqlite3changeset_finalize();
*   if( rc!=SQLITE_OK ){
*     // An error has occurred 
*   }
* </pre>
```

<a id="sym-426548"></a>

## sqlite3changeset_invert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10014 · prototype

```
SQLITE_API int sqlite3changeset_invert(int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Invert A Changeset
*
* This function is used to "invert" a changeset object. Applying an inverted
* changeset to a database reverses the effects of applying the uninverted
* changeset. Specifically:
*
* <ul>
*   <li> Each DELETE change is changed to an INSERT, and
*   <li> Each INSERT change is changed to a DELETE, and
*   <li> For each UPDATE change, the old.* and new.* values are exchanged.
* </ul>
*
* This function does not change the order in which changes appear within
* the changeset. It merely reverses the sense of each individual change.
*
* If successful, a pointer to a buffer containing the inverted changeset
* is stored in *ppOut, the size of the same buffer is stored in *pnOut, and
* SQLITE_OK is returned. If an error occurs, both *pnOut and *ppOut are
* zeroed and an SQLite error code returned.
*
* It is the responsibility of the caller to eventually call sqlite3_free()
* on the *ppOut pointer to free the buffer allocation following a successful 
* call to this function.
*
* WARNING/TODO: This function currently assumes that the input is a valid
* changeset. If it is not, the results are undefined.
```

<a id="sym-426549"></a>

## sqlite3changeset_concat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10045 · prototype

```
SQLITE_API int sqlite3changeset_concat(int nA,void * pA,int nB,void * pB,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Concatenate Two Changeset Objects
*
* This function is used to concatenate two changesets, A and B, into a 
* single changeset. The result is a changeset equivalent to applying
* changeset A followed by changeset B. 
*
* This function combines the two input changesets using an 
* sqlite3_changegroup object. Calling it produces similar results as the
* following code fragment:
*
* <pre>
*   sqlite3_changegroup *pGrp;
*   rc = sqlite3_changegroup_new(&pGrp);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nA, pA);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nB, pB);
*   if( rc==SQLITE_OK ){
*     rc = sqlite3changegroup_output(pGrp, pnOut, ppOut);
*   }else{
*     *ppOut = 0;
*     *pnOut = 0;
*   }
* </pre>
*
* Refer to the sqlite3_changegroup documentation below for details.
```

<a id="sym-426550"></a>

## sqlite3changegroup_new

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10099 · prototype

```
SQLITE_API int sqlite3changegroup_new(sqlite3_changegroup ** pp)
```

Комментарий исходника

```
* CAPI3REF: Create A New Changegroup Object
* CONSTRUCTOR: sqlite3_changegroup
*
* An sqlite3_changegroup object is used to combine two or more changesets
* (or patchsets) into a single changeset (or patchset). A single changegroup
* object may combine changesets or patchsets, but not both. The output is
* always in the same format as the input.
*
* If successful, this function returns SQLITE_OK and populates (*pp) with
* a pointer to a new sqlite3_changegroup object before returning. The caller
* should eventually free the returned object using a call to 
* sqlite3changegroup_delete(). If an error occurs, an SQLite error code
* (i.e. SQLITE_NOMEM) is returned and *pp is set to NULL.
*
* The usual usage pattern for an sqlite3_changegroup object is as follows:
*
* <ul>
*   <li> It is created using a call to sqlite3changegroup_new().
*
*   <li> Zero or more changesets (or patchsets) are added to the object
*        by calling sqlite3changegroup_add().
*
*   <li> The result of combining all input changesets together is obtained 
*        by the application via a call to sqlite3changegroup_output().
*
*   <li> The object is deleted using a call to sqlite3changegroup_delete().
* </ul>
*
* Any number of calls to add() and output() may be made between the calls to
* new() and delete(), and in any order.
*
* As well as the regular sqlite3changegroup_add() and 
* sqlite3changegroup_output() functions, also available are the streaming
* versions sqlite3changegroup_add_strm() and sqlite3changegroup_output_strm().
```

<a id="sym-426551"></a>

## sqlite3changegroup_add

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10177 · prototype

```
SQLITE_API int sqlite3changegroup_add(sqlite3_changegroup *,int nData,void * pData)
```

Комментарий исходника

```
* CAPI3REF: Add A Changeset To A Changegroup
* METHOD: sqlite3_changegroup
*
* Add all changes within the changeset (or patchset) in buffer pData (size
* nData bytes) to the changegroup. 
*
* If the buffer contains a patchset, then all prior calls to this function
* on the same changegroup object must also have specified patchsets. Or, if
* the buffer contains a changeset, so must have the earlier calls to this
* function. Otherwise, SQLITE_ERROR is returned and no changes are added
* to the changegroup.
*
* Rows within the changeset and changegroup are identified by the values in
* their PRIMARY KEY columns. A change in the changeset is considered to
* apply to the same row as a change already present in the changegroup if
* the two rows have the same primary key.
*
* Changes to rows that do not already appear in the changegroup are
* simply copied into it. Or, if both the new changeset and the changegroup
* contain changes that apply to a single row, the final contents of the
* changegroup depends on the type of each change, as follows:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th style="white-space:pre">Existing Change  </th>
*       <th style="white-space:pre">New Change       </th>
*       <th>Output Change
*   <tr><td>INSERT <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>INSERT <td>UPDATE <td>
*       The INSERT change remains in the changegroup. The values in the 
*       INSERT change are modified as if the row was inserted by the
*       existing change and then updated according to the new change.
*   <tr><td>INSERT <td>DELETE <td>
*       The existing INSERT is removed from the changegroup. The DELETE is
*       not added.
*   <tr><td>UPDATE <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>UPDATE <td>UPDATE <td>
*       The existing UPDATE remains within the changegroup. It is amended 
*       so that the accompanying values are as if the row was updated once 
*       by the existing change and then again by the new change.
*   <tr><td>UPDATE <td>DELETE <td>
*       The existing UPDATE is replaced by the new DELETE within the
*       changegroup.
*   <tr><td>DELETE <td>INSERT <td>
*       If one or more of the column values in the row inserted by the
*       new change differ from those in the row deleted by the existing 
*       change, the existing DELETE is replaced by an UPDATE within the
*       changegroup. Otherwise, if the inserted row is exactly the same 
*       as the deleted row, the existing DELETE is simply discarded.
*   <tr><td>DELETE <td>UPDATE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>DELETE <td>DELETE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
* </table>
*
* If the new changeset contains changes to a table that is already present
* in the changegroup, then the number of columns and the position of the
* primary key columns for the table must be consistent. If this is not the
* case, this function fails with SQLITE_SCHEMA. If the input changeset
* appears to be corrupt and the corruption is detected, SQLITE_CORRUPT is
* returned. Or, if an out-of-memory condition occurs during processing, this
* function returns SQLITE_NOMEM. In all cases, if an error occurs the
* final contents of the changegroup is undefined.
*
* If no error occurs, SQLITE_OK is returned.
```

<a id="sym-426552"></a>

## sqlite3changegroup_output

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10204 · prototype

```
SQLITE_API int sqlite3changegroup_output(sqlite3_changegroup *,int * pnData,void ** ppData)
```

Комментарий исходника

```
* CAPI3REF: Obtain A Composite Changeset From A Changegroup
* METHOD: sqlite3_changegroup
*
* Obtain a buffer containing a changeset (or patchset) representing the
* current contents of the changegroup. If the inputs to the changegroup
* were themselves changesets, the output is a changeset. Or, if the
* inputs were patchsets, the output is also a patchset.
*
* As with the output of the sqlite3session_changeset() and
* sqlite3session_patchset() functions, all changes related to a single
* table are grouped together in the output of this function. Tables appear
* in the same order as for the very first changeset added to the changegroup.
* If the second or subsequent changesets added to the changegroup contain
* changes for tables that do not appear in the first changeset, they are
* appended onto the end of the output changeset, again in the order in
* which they are first encountered.
*
* If an error occurs, an SQLite error code is returned and the output
* variables (*pnData) and (*ppData) are set to 0. Otherwise, SQLITE_OK
* is returned and the output variables are set to the size of and a 
* pointer to the output buffer, respectively. In this case it is the
* responsibility of the caller to eventually free the buffer using a
* call to sqlite3_free().
```

<a id="sym-426553"></a>

## sqlite3changegroup_delete

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10214 · prototype

```
SQLITE_API void sqlite3changegroup_delete(sqlite3_changegroup *)
```

Комментарий исходника

```
* CAPI3REF: Delete A Changegroup Object
* DESTRUCTOR: sqlite3_changegroup
```

<a id="sym-426554"></a>

## sqlite3changeset_apply

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10374 · prototype

```
SQLITE_API int sqlite3changeset_apply(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Apply A Changeset To A Database
*
* Apply a changeset or patchset to a database. These functions attempt to
* update the "main" database attached to handle db with the changes found in
* the changeset passed via the second and third arguments. 
*
* The fourth argument (xFilter) passed to these functions is the "filter
* callback". If it is not NULL, then for each table affected by at least one
* change in the changeset, the filter callback is invoked with
* the table name as the second argument, and a copy of the context pointer
* passed as the sixth argument as the first. If the "filter callback"
* returns zero, then no attempt is made to apply any changes to the table.
* Otherwise, if the return value is non-zero or the xFilter argument to
* is NULL, all changes related to the table are attempted.
*
* For each table that is not excluded by the filter callback, this function 
* tests that the target database contains a compatible table. A table is 
* considered compatible if all of the following are true:
*
* <ul>
*   <li> The table has the same name as the name recorded in the 
*        changeset, and
*   <li> The table has at least as many columns as recorded in the 
*        changeset, and
*   <li> The table has primary key columns in the same position as 
*        recorded in the changeset.
* </ul>
*
* If there is no compatible table, it is not an error, but none of the
* changes associated with the table are applied. A warning message is issued
* via the sqlite3_log() mechanism with the error code SQLITE_SCHEMA. At most
* one such warning is issued for each table in the changeset.
*
* For each change for which there is a compatible table, an attempt is made 
* to modify the table contents according to the UPDATE, INSERT or DELETE 
* change. If a change cannot be applied cleanly, the conflict handler 
* function passed as the fifth argument to sqlite3changeset_apply() may be 
* invoked. A description of exactly when the conflict handler is invoked for 
* each type of change is below.
*
* Unlike the xFilter argument, xConflict may not be passed NULL. The results
* of passing anything other than a valid function pointer as the xConflict
* argument are undefined.
*
* Each time the conflict handler function is invoked, it must return one
* of [SQLITE_CHANGESET_OMIT], [SQLITE_CHANGESET_ABORT] or 
* [SQLITE_CHANGESET_REPLACE]. SQLITE_CHANGESET_REPLACE may only be returned
* if the second argument passed to the conflict handler is either
* SQLITE_CHANGESET_DATA or SQLITE_CHANGESET_CONFLICT. If the conflict-handler
* returns an illegal value, any changes already made are rolled back and
* the call to sqlite3changeset_apply() returns SQLITE_MISUSE. Different 
* actions are taken by sqlite3changeset_apply() depending on the value
* returned by each invocation of the conflict-handler function. Refer to
* the documentation for the three 
* [SQLITE_CHANGESET_OMIT|available return values] for details.
*
* <dl>
* <dt>DELETE Changes<dd>
*   For each DELETE change, the function checks if the target database 
*   contains a row with the same primary key value (or values) as the 
*   original row values stored in the changeset. If it does, and the values 
*   stored in all non-primary key columns also match the values stored in 
*   the changeset the row is deleted from the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the non-primary key fields contains a value different from the original
*   row value stored in the changeset, the conflict-handler function is
*   invoked with [SQLITE_CHANGESET_DATA] as the second argument. If the
*   database table has more columns than are recorded in the changeset,
*   only the values of those non-primary key fields are compared against
*   the current database contents - any trailing database table columns
*   are ignored.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the DELETE operation is attempted, but SQLite returns SQLITE_CONSTRAINT
*   (which can only happen if a foreign key constraint is violated), the
*   conflict-handler function is invoked with [SQLITE_CHANGESET_CONSTRAINT]
*   passed as the second argument. This includes the case where the DELETE
*   operation is attempted because an earlier call to the conflict handler
*   function returned [SQLITE_CHANGESET_REPLACE].
*
* <dt>INSERT Changes<dd>
*   For each INSERT change, an attempt is made to insert the new row into
*   the database. If the changeset row contains fewer fields than the
*   database table, the trailing fields are populated with their default
*   values.
*
*   If the attempt to insert the row fails because the database already 
*   contains a row with the same primary key values, the conflict handler
*   function is invoked with the second argument set to 
*   [SQLITE_CHANGESET_CONFLICT].
*
*   If the attempt to insert the row fails because of some other constraint
*   violation (e.g. NOT NULL or UNIQUE), the conflict handler function is 
*   invoked with the second argument set to [SQLITE_CHANGESET_CONSTRAINT].
*   This includes the case where the INSERT operation is re-attempted because 
*   an earlier call to the conflict handler function returned 
*   [SQLITE_CHANGESET_REPLACE].
*
* <dt>UPDATE Changes<dd>
*   For each UPDATE change, the function checks if the target database 
*   contains a row with the same primary key value (or values) as the 
*   original row values stored in the changeset. If it does, and the values 
*   stored in all modified non-primary key columns also match the values
*   stored in the changeset the row is updated within the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the modified non-primary key fields contains a value different from an
*   original row value stored in the changeset, the conflict-handler function
*   is invoked with [SQLITE_CHANGESET_DATA] as the second argument. Since
*   UPDATE changes only contain values for non-primary key fields that are
*   to be modified, only those fields need to match the original values to
*   avoid the SQLITE_CHANGESET_DATA conflict-handler callback.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the UPDATE operation is attempted, but SQLite returns 
*   SQLITE_CONSTRAINT, the conflict-handler function is invoked with 
*   [SQLITE_CHANGESET_CONSTRAINT] passed as the second argument.
*   This includes the case where the UPDATE operation is attempted after 
*   an earlier call to the conflict handler function returned
*   [SQLITE_CHANGESET_REPLACE].  
* </dl>
*
* It is safe to execute SQL statements, including those that write to the
* table that the callback related to, from within the xConflict callback.
* This can be used to further customize the applications conflict
* resolution strategy.
*
* All changes made by these functions are enclosed in a savepoint transaction.
* If any other error (aside from a constraint failure when attempting to
* write to the target database) occurs, then the savepoint transaction is
* rolled back, restoring the target database to its original state, and an 
* SQLite error code returned.
*
* If the output parameters (ppRebase) and (pnRebase) are non-NULL and
* the input is a changeset (not a patchset), then sqlite3changeset_apply_v2()
* may set (*ppRebase) to point to a "rebase" that may be used with the 
* sqlite3_rebaser APIs buffer before returning. In this case (*pnRebase)
* is set to the size of the buffer in bytes. It is the responsibility of the
* caller to eventually free any such buffer using sqlite3_free(). The buffer
* is only allocated and populated if one or more conflicts were encountered
* while applying the patchset. See comments surrounding the sqlite3_rebaser
* APIs for further details.
*
* The behavior of sqlite3changeset_apply_v2() and its streaming equivalent
* may be modified by passing a combination of
* [SQLITE_CHANGESETAPPLY_NOSAVEPOINT | supported flags] as the 9th parameter.
*
* Note that the sqlite3changeset_apply_v2() API is still <b>experimental</b>
* and therefore subject to change.
```

<a id="sym-426555"></a>

## sqlite3changeset_apply_v2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10389 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-426556"></a>

## sqlite3rebaser_create

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10630 · prototype

```
SQLITE_API int sqlite3rebaser_create(sqlite3_rebaser ** ppNew)
```

Комментарий исходника

```
* CAPI3REF: Create a changeset rebaser object.
* EXPERIMENTAL
*
* Allocate a new changeset rebaser object. If successful, set (*ppNew) to
* point to the new object and return SQLITE_OK. Otherwise, if an error
* occurs, return an SQLite error code (e.g. SQLITE_NOMEM) and set (*ppNew) 
* to NULL.
```

<a id="sym-426557"></a>

## sqlite3rebaser_configure

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10641 · prototype

```
SQLITE_API int sqlite3rebaser_configure(sqlite3_rebaser *,int nRebase,const void * pRebase)
```

Комментарий исходника

```
* CAPI3REF: Configure a changeset rebaser object.
* EXPERIMENTAL
*
* Configure the changeset rebaser object to rebase changesets according
* to the conflict resolutions described by buffer pRebase (size nRebase
* bytes), which must have been obtained from a previous call to
* sqlite3changeset_apply_v2().
```

<a id="sym-426558"></a>

## sqlite3rebaser_rebase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10660 · prototype

```
SQLITE_API int sqlite3rebaser_rebase(sqlite3_rebaser *,int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Rebase a changeset
* EXPERIMENTAL
*
* Argument pIn must point to a buffer containing a changeset nIn bytes
* in size. This function allocates and populates a buffer with a copy
* of the changeset rebased rebased according to the configuration of the
* rebaser object passed as the first argument. If successful, (*ppOut)
* is set to point to the new buffer containing the rebased changset and 
* (*pnOut) to its size in bytes and SQLITE_OK returned. It is the
* responsibility of the caller to eventually free the new buffer using
* sqlite3_free(). Otherwise, if an error occurs, (*ppOut) and (*pnOut)
* are set to zero and an SQLite error code returned.
```

<a id="sym-426559"></a>

## sqlite3rebaser_delete

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10674 · prototype

```
SQLITE_API void sqlite3rebaser_delete(sqlite3_rebaser * p)
```

Комментарий исходника

```
* CAPI3REF: Delete a changeset rebaser object.
* EXPERIMENTAL
*
* Delete the changeset rebaser object and all associated resources. There
* should be one call to this function for each successful invocation
* of sqlite3rebaser_create().
```

<a id="sym-426560"></a>

## sqlite3changeset_apply_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10766 · prototype

```
SQLITE_API int sqlite3changeset_apply_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Streaming Versions of API functions.
*
* The six streaming API xxx_strm() functions serve similar purposes to the 
* corresponding non-streaming API functions:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th>Streaming function<th>Non-streaming equivalent</th>
*   <tr><td>sqlite3changeset_apply_strm<td>[sqlite3changeset_apply] 
*   <tr><td>sqlite3changeset_apply_strm_v2<td>[sqlite3changeset_apply_v2] 
*   <tr><td>sqlite3changeset_concat_strm<td>[sqlite3changeset_concat] 
*   <tr><td>sqlite3changeset_invert_strm<td>[sqlite3changeset_invert] 
*   <tr><td>sqlite3changeset_start_strm<td>[sqlite3changeset_start] 
*   <tr><td>sqlite3session_changeset_strm<td>[sqlite3session_changeset] 
*   <tr><td>sqlite3session_patchset_strm<td>[sqlite3session_patchset] 
* </table>
*
* Non-streaming functions that accept changesets (or patchsets) as input
* require that the entire changeset be stored in a single buffer in memory. 
* Similarly, those that return a changeset or patchset do so by returning 
* a pointer to a single large buffer allocated using sqlite3_malloc(). 
* Normally this is convenient. However, if an application running in a 
* low-memory environment is required to handle very large changesets, the
* large contiguous memory allocations required can become onerous.
*
* In order to avoid this problem, instead of a single large buffer, input
* is passed to a streaming API functions by way of a callback function that
* the sessions module invokes to incrementally request input data as it is
* required. In all cases, a pair of API function parameters such as
*
*  <pre>
*  &nbsp;     int nChangeset,
*  &nbsp;     void *pChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xInput)(void *pIn, void *pData, int *pnData),
*  &nbsp;     void *pIn,
*  </pre>
*
* Each time the xInput callback is invoked by the sessions module, the first
* argument passed is a copy of the supplied pIn context pointer. The second 
* argument, pData, points to a buffer (*pnData) bytes in size. Assuming no 
* error occurs the xInput method should copy up to (*pnData) bytes of data 
* into the buffer and set (*pnData) to the actual number of bytes copied 
* before returning SQLITE_OK. If the input is completely exhausted, (*pnData) 
* should be set to zero to indicate this. Or, if an error occurs, an SQLite 
* error code should be returned. In all cases, if an xInput callback returns
* an error, all processing is abandoned and the streaming API function
* returns a copy of the error code to the caller.
*
* In the case of sqlite3changeset_start_strm(), the xInput callback may be
* invoked by the sessions module at any point during the lifetime of the
* iterator. If such an xInput callback returns an error, the iterator enters
* an error state, whereby all subsequent calls to iterator functions 
* immediately fail with the same error code as returned by xInput.
*
* Similarly, streaming API functions that return changesets (or patchsets)
* return them in chunks by way of a callback function instead of via a
* pointer to a single large buffer. In this case, a pair of parameters such
* as:
*
*  <pre>
*  &nbsp;     int *pnChangeset,
*  &nbsp;     void **ppChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xOutput)(void *pOut, const void *pData, int nData),
*  &nbsp;     void *pOut
*  </pre>
*
* The xOutput callback is invoked zero or more times to return data to
* the application. The first parameter passed to each call is a copy of the
* pOut pointer supplied by the application. The second parameter, pData,
* points to a buffer nData bytes in size containing the chunk of output
* data being returned. If the xOutput callback successfully processes the
* supplied data, it should return SQLITE_OK to indicate success. Otherwise,
* it should return some other SQLite error code. In this case processing
* is immediately abandoned and the streaming API function returns a copy
* of the xOutput error code to the application.
*
* The sessions module never invokes an xOutput callback with the third 
* parameter set to a value less than or equal to zero. Other than this,
* no guarantees are made as to the size of the chunks of data returned.
```

<a id="sym-426561"></a>

## sqlite3changeset_apply_v2_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10781 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-426562"></a>

## sqlite3changeset_concat_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10798 · prototype

```
SQLITE_API int sqlite3changeset_concat_strm(int (* xInputA)(void * pIn,void * pData,int * pnData),void * pInA,int (* xInputB)(void * pIn,void * pData,int * pnData),void * pInB,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-426563"></a>

## sqlite3changeset_invert_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10806 · prototype

```
SQLITE_API int sqlite3changeset_invert_strm(int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-426564"></a>

## sqlite3changeset_start_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10812 · prototype

```
SQLITE_API int sqlite3changeset_start_strm(sqlite3_changeset_iter ** pp,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-426565"></a>

## sqlite3session_changeset_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10817 · prototype

```
SQLITE_API int sqlite3session_changeset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-426566"></a>

## sqlite3session_patchset_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10822 · prototype

```
SQLITE_API int sqlite3session_patchset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-426567"></a>

## sqlite3changegroup_add_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10827 · prototype

```
SQLITE_API int sqlite3changegroup_add_strm(sqlite3_changegroup *,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-426568"></a>

## sqlite3changegroup_output_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10831 · prototype

```
SQLITE_API int sqlite3changegroup_output_strm(sqlite3_changegroup *,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-426569"></a>

## sqlite3rebaser_rebase_strm

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/persistence/sqlite3.h, строка 10835 · prototype

```
SQLITE_API int sqlite3rebaser_rebase_strm(sqlite3_rebaser * pRebaser,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-426570"></a>

## AJAPnpImpl::AJAPnpImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/linux/pnpimpl.h, строка 16 · prototype

```
AJAPnpImpl::AJAPnpImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426571"></a>

## AJAPnpImpl::~AJAPnpImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/linux/pnpimpl.h, строка 17 · prototype

```
AJAPnpImpl::~AJAPnpImpl(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426572"></a>

## AJAPnpImpl::Install

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/linux/pnpimpl.h, строка 19 · prototype

```
AJAStatus AJAPnpImpl::Install(AJAPnpCallback callback,void * refCon,uint32_t devices)
```

Реализация для этой записи пока не установлена.

<a id="sym-426573"></a>

## AJAPnpImpl::Uninstall

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/linux/pnpimpl.h, строка 20 · prototype

```
AJAStatus AJAPnpImpl::Uninstall(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426574"></a>

## AJAPnpImpl::GetCallback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/linux/pnpimpl.h, строка 22 · function

```
AJAPnpCallback AJAPnpImpl::GetCallback(void) const
```

AST · строки 22–22

```
22 Возвращает mCallback
```

<a id="sym-426575"></a>

## AJAPnpImpl::GetRefCon

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/linux/pnpimpl.h, строка 23 · function

```
void * AJAPnpImpl::GetRefCon(void) const
```

AST · строки 23–23

```
23 Возвращает mRefCon
```

<a id="sym-426576"></a>

## AJAPnpImpl::GetPnpDevices

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/linux/pnpimpl.h, строка 24 · function

```
uint32_t AJAPnpImpl::GetPnpDevices(void) const
```

AST · строки 24–24

```
24 Возвращает mDevices
```

<a id="sym-426577"></a>

## AJAPnpImpl::Worker

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/linux/pnpimpl.h, строка 27 · prototype

```
void * AJAPnpImpl::Worker(void * refCon)
```

Реализация для этой записи пока не установлена.

<a id="sym-426578"></a>

## DeviceNotifier::DeviceNotifier

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 38 · prototype

```
DeviceNotifier::DeviceNotifier(DeviceClientCallback callback,void * refcon)
```

Реализация для этой записи пока не установлена.

<a id="sym-426579"></a>

## DeviceNotifier::~DeviceNotifier

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 39 · prototype

```
DeviceNotifier::~DeviceNotifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-426580"></a>

## DeviceNotifier::Install

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 40 · prototype

```
bool DeviceNotifier::Install(CFMutableDictionaryRef dict=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-426581"></a>

## DeviceNotifier::Uninstall

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 41 · prototype

```
void DeviceNotifier::Uninstall()
```

Реализация для этой записи пока не установлена.

<a id="sym-426582"></a>

## DeviceNotifier::SetCallback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 44 · prototype

```
void DeviceNotifier::SetCallback(DeviceClientCallback callback,void * refcon)
```

Комментарий исходника

```
alternate way to set callback
```

<a id="sym-426583"></a>

## DeviceNotifier::CreateMatchingDictionary

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 48 · function

```
CFMutableDictionaryRef DeviceNotifier::CreateMatchingDictionary()
```

AST · строки 48–48

```
48 Возвращает NULL
```

<a id="sym-426584"></a>

## DeviceNotifier::CreateMatchingDictionary

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 49 · prototype

```
CFMutableDictionaryRef DeviceNotifier::CreateMatchingDictionary(CFStringRef deviceDriverName)
```

Реализация для этой записи пока не установлена.

<a id="sym-426585"></a>

## DeviceNotifier::DeviceAdded

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 52 · prototype

```
void DeviceNotifier::DeviceAdded(io_iterator_t iterator)
```

Комментарий исходника

```
callbacks
```

<a id="sym-426586"></a>

## DeviceNotifier::DeviceRemoved

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 53 · prototype

```
void DeviceNotifier::DeviceRemoved(io_iterator_t iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-426587"></a>

## DeviceNotifier::DeviceChanged

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 54 · prototype

```
void DeviceNotifier::DeviceChanged(io_service_t unitService,natural_t messageType,void * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-426588"></a>

## DeviceNotifier::AddGeneralInterest

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 57 · prototype

```
void DeviceNotifier::AddGeneralInterest(io_object_t service)
```

Комментарий исходника

```
util
```

<a id="sym-426589"></a>

## DeviceNotifier::MessageTypeToStr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 62 · prototype

```
std::string DeviceNotifier::MessageTypeToStr(const natural_t messageType)
```

Комментарий исходника

```
static void							SetDebugLogging (const uint64_t inWhichUserClientCommands);
```

<a id="sym-426590"></a>

## DeviceNotifier::DeviceAddedCallback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 65 · prototype

```
void DeviceNotifier::DeviceAddedCallback(DeviceNotifier * thisObject,io_iterator_t iterator)
```

Комментарий исходника

```
Non-Public Class Methods
```

<a id="sym-426591"></a>

## DeviceNotifier::DeviceRemovedCallback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 66 · prototype

```
void DeviceNotifier::DeviceRemovedCallback(DeviceNotifier * thisObject,io_iterator_t iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-426592"></a>

## DeviceNotifier::DeviceChangedCallback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 67 · prototype

```
void DeviceNotifier::DeviceChangedCallback(DeviceNotifier * thisObject,io_service_t unitService,natural_t messageType,void * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-426593"></a>

## KonaNotifier::KonaNotifier

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 90 · function

```
KonaNotifier::KonaNotifier(DeviceClientCallback callback,void * refcon)
```

AST · строки 90–91

```
91 Инициализирует — : DeviceNotifier (callback, refcon)
91 Пустое тело функции.
```

<a id="sym-426594"></a>

## KonaNotifier::~KonaNotifier

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 92 · function

```
KonaNotifier::~KonaNotifier()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-426595"></a>

## KonaNotifier::Install

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/devicenotifier.h, строка 93 · prototype

```
bool KonaNotifier::Install(CFMutableDictionaryRef dict=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-426596"></a>

## MasterPort::Get

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 27 · prototype

```
IONotificationPortRef MasterPort::Get(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426597"></a>

## MasterPort::GetInstance

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 28 · prototype

```
MasterPortPtr MasterPort::GetInstance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426598"></a>

## MasterPort::Create

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 30 · prototype

```
bool MasterPort::Create(MasterPortPtr & outObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-426599"></a>

## MasterPort::~MasterPort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 34 · prototype

```
MasterPort::~MasterPort()
```

Реализация для этой записи пока не установлена.

<a id="sym-426600"></a>

## MasterPort::GetPortRef

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 35 · function

```
IONotificationPortRef MasterPort::GetPortRef(void) const
```

AST · строки 35–35

```
35 Возвращает mpMasterPort
```

<a id="sym-426601"></a>

## MasterPort::operator IONotificationPortRef

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 36 · function

```
MasterPort::operator IONotificationPortRef() const
```

Границы Ctags · строки 36–36

```
36 Возвращает GetPortRef ()
```

<a id="sym-426602"></a>

## MasterPort::IsOkay

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 37 · function

```
bool MasterPort::IsOkay(void) const
```

AST · строки 37–37

```
37 Возвращает GetPortRef () ? true : false
```

<a id="sym-426603"></a>

## MasterPort::MasterPort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 40 · prototype

```
MasterPort::MasterPort()
```

Реализация для этой записи пока не установлена.

<a id="sym-426604"></a>

## MasterPort::MasterPort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 41 · function

```
MasterPort::MasterPort(const MasterPort & inObj)
```

AST · строки 41–41

```
41 Если (&inObj != this)
41   Вызывает assert (false)
```

<a id="sym-426605"></a>

## MasterPort::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/masterport.h, строка 42 · function

```
MasterPort & MasterPort::operator =(const MasterPort & inRHS)
```

Границы Ctags · строки 42–42

```
42 Если (&inRHS != this)
42   Вызывает assert (false)
42 Возвращает *this
```

<a id="sym-426606"></a>

## AJAPnpImpl::AJAPnpImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/pnpimpl.h, строка 19 · prototype

```
AJAPnpImpl::AJAPnpImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426607"></a>

## AJAPnpImpl::~AJAPnpImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/pnpimpl.h, строка 20 · prototype

```
AJAPnpImpl::~AJAPnpImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426608"></a>

## AJAPnpImpl::Install

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/pnpimpl.h, строка 22 · prototype

```
AJAStatus AJAPnpImpl::Install(AJAPnpCallback callback,void * refCon,uint32_t devices)
```

Реализация для этой записи пока не установлена.

<a id="sym-426609"></a>

## AJAPnpImpl::Uninstall

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/pnpimpl.h, строка 23 · prototype

```
AJAStatus AJAPnpImpl::Uninstall(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426610"></a>

## AJAPnpImpl::GetCallback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/pnpimpl.h, строка 25 · function

```
AJAPnpCallback AJAPnpImpl::GetCallback(void) const
```

AST · строки 25–25

```
25 Возвращает mCallback
```

<a id="sym-426611"></a>

## AJAPnpImpl::GetRefCon

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/pnpimpl.h, строка 26 · function

```
void * AJAPnpImpl::GetRefCon(void) const
```

AST · строки 26–26

```
26 Возвращает mRefCon
```

<a id="sym-426612"></a>

## AJAPnpImpl::GetPnpDevices

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/mac/pnpimpl.h, строка 27 · function

```
uint32_t AJAPnpImpl::GetPnpDevices(void) const
```

AST · строки 27–27

```
27 Возвращает mDevices
```

<a id="sym-426613"></a>

## AJAPnp::MessageToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 61 · prototype

```
std::string AJAPnp::MessageToString(const AJAPnpMessage inMsg)
```

Комментарий исходника

```
@brief		Converts an AJAPnpMessage into a human-readable string.

@param[in]	inMsg		Specifies the AJAPnpMessage to be converted into a string.

@return		A std::string containing the human-readable representation of AJAPnpMessage.
```

<a id="sym-426614"></a>

## AJAPnp::AJAPnp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 68 · prototype

```
AJAPnp::AJAPnp()
```

Комментарий исходника

```
@brief	Default constructor.
```

<a id="sym-426615"></a>

## AJAPnp::~AJAPnp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 73 · prototype

```
AJAPnp::~AJAPnp()
```

Комментарий исходника

```
@brief	Default destructor.
```

<a id="sym-426616"></a>

## AJAPnp::Install

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 95 · prototype

```
AJAStatus AJAPnp::Install(AJAPnpCallback pInCallback,void * inRefCon=NULL,uint32_t inDeviceMask=0xFFFFFFFF)
```

Комментарий исходника

```
@brief		Installs the given plug & play notification callback function, replacing any callback function that
			may have been installed earlier.

@param[in]	pInCallback		Specifies a valid (non-NULL) pointer to a client-defined function to be called when
							AJA devices are attached/detached to/from the host.
@param[in]	inRefCon		Optionally specifies a pointer-sized reference value that gets passed to the callback
							function. Defaults to zero.
@param[in]	inDeviceMask	Optionally specifies a bit mask that filters the types of devices to include/ignore
							(see AJAPnpDevice). Defaults to no filtering (i.e. notify for any/all device types).

@note		On macOS, the callback function is immediately called for each currently-attached matching device.

@bug		macOS: doesn't work on programs that don't provide a run loop.

@bug		Windows: doesn't work if the calling process is a Windows service.

@return		AJA_STATUS_SUCCESS		Install succeeded
			AJA_STATUS_FAIL			Install failed
```

<a id="sym-426617"></a>

## AJAPnp::GetCallback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 100 · prototype

```
AJAPnpCallback AJAPnp::GetCallback() const
```

Комментарий исходника

```
@return		the address of the currently-installed callback (NULL if none installed).
```

<a id="sym-426618"></a>

## AJAPnp::Uninstall

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 107 · prototype

```
AJAStatus AJAPnp::Uninstall()
```

Комментарий исходника

```
@brief		Uninstalls any previously-installed callback notifier.
@return		AJA_STATUS_SUCCESS		Uninstall succeeded
			AJA_STATUS_FAIL			Uninstall failed
```

<a id="sym-426619"></a>

## AJAPnp::GetRefCon

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 112 · prototype

```
void * AJAPnp::GetRefCon() const
```

Комментарий исходника

```
@return		the currently installed reference cookie.
```

<a id="sym-426620"></a>

## AJAPnp::GetPnpDevices

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 117 · prototype

```
uint32_t AJAPnp::GetPnpDevices() const
```

Комментарий исходника

```
@return		the current bit mask that filters which devices to include or ignore (see implementation).
```

<a id="sym-426621"></a>

## AJAPnp::AJAPnp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 126 · prototype

```
AJAPnp::AJAPnp(const AJAPnp & inObjToCopy)
```

Комментарий исходника

```
@brief		Hidden copy constructor.

@param[in]	inObjToCopy		Specifies the object to be copied.
```

<a id="sym-426622"></a>

## AJAPnp::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/pnp.h, строка 134 · prototype

```
AJAPnp & AJAPnp::operator =(const AJAPnp & inObjToCopy)
```

Комментарий исходника

```
@brief		Hidden assignment operator.

@param[in]	inObjToCopy		Specifies the object to be copied.
```

<a id="sym-426623"></a>

## AJAPnpImpl::AJAPnpImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/windows/pnpimpl.h, строка 17 · prototype

```
AJAPnpImpl::AJAPnpImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426624"></a>

## AJAPnpImpl::~AJAPnpImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/windows/pnpimpl.h, строка 18 · prototype

```
AJAPnpImpl::~AJAPnpImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426625"></a>

## AJAPnpImpl::Install

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/windows/pnpimpl.h, строка 20 · prototype

```
AJAStatus AJAPnpImpl::Install(AJAPnpCallback callback,void * refCon,uint32_t devices)
```

Реализация для этой записи пока не установлена.

<a id="sym-426626"></a>

## AJAPnpImpl::Uninstall

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/windows/pnpimpl.h, строка 21 · prototype

```
AJAStatus AJAPnpImpl::Uninstall(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426627"></a>

## AJAPnpImpl::GetCallback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/windows/pnpimpl.h, строка 23 · function

```
AJAPnpCallback AJAPnpImpl::GetCallback(void) const
```

AST · строки 23–23

```
23 Возвращает mCallback
```

<a id="sym-426628"></a>

## AJAPnpImpl::GetRefCon

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/windows/pnpimpl.h, строка 24 · function

```
void * AJAPnpImpl::GetRefCon(void) const
```

AST · строки 24–24

```
24 Возвращает mRefCon
```

<a id="sym-426629"></a>

## AJAPnpImpl::GetPnpDevices

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/windows/pnpimpl.h, строка 25 · function

```
uint32_t AJAPnpImpl::GetPnpDevices(void) const
```

AST · строки 25–25

```
25 Возвращает mDevices
```

<a id="sym-426630"></a>

## AJAPnpImpl::AddSignaled

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/windows/pnpimpl.h, строка 27 · prototype

```
void AJAPnpImpl::AddSignaled(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426631"></a>

## AJAPnpImpl::RemoveSignaled

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/pnp/windows/pnpimpl.h, строка 28 · prototype

```
void AJAPnpImpl::RemoveSignaled(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426632"></a>

## AJAAtomic::Exchange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 28 · prototype

```
void * AJAAtomic::Exchange(void * volatile * pTarget,void * pValue)
```

Комментарий исходника

```
Exchange the pointer value with the target.

@param[in,out]	pTarget The target of the exchange.
@param[in]		pValue	The value to exchange with the target.
@return					The value of the target before the exchange.
```

<a id="sym-426633"></a>

## AJAAtomic::Exchange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 37 · prototype

```
int32_t AJAAtomic::Exchange(int32_t volatile * pTarget,int32_t value)
```

Комментарий исходника

```
Exchange the integer value with the target.

@param[in,out]	pTarget The target of the exchange.
@param[in]		value	The value to exchange with the target.
@return					The value of the target before the exchange.
```

<a id="sym-426634"></a>

## AJAAtomic::Increment

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 45 · prototype

```
int32_t AJAAtomic::Increment(int32_t volatile * pTarget)
```

Комментарий исходника

```
Increment the integer target.

@param[in, out] pTarget The target to increment.
@return					The target value post increment.
```

<a id="sym-426635"></a>

## AJAAtomic::Decrement

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 53 · prototype

```
int32_t AJAAtomic::Decrement(int32_t volatile * pTarget)
```

Комментарий исходника

```
Decrement the integer target.

@param[in,out]	pTarget The target to decrement.
@return					The target value post decrement.
```

<a id="sym-426636"></a>

## AJAAtomic::Exchange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 62 · prototype

```
uint32_t AJAAtomic::Exchange(uint32_t volatile * pTarget,uint32_t value)
```

Комментарий исходника

```
Exchange unsigned integer value and target.

@param[in,out]	pTarget The target of the exchange.
@param[in]		value	The value to exchange with the target.
@return					The value of the target before the exchange.
```

<a id="sym-426637"></a>

## AJAAtomic::Increment

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 70 · prototype

```
uint32_t AJAAtomic::Increment(uint32_t volatile * pTarget)
```

Комментарий исходника

```
Increment the unsigned integer target.

@param[in,out]	pTarget The target to increment.
@return					The target value post increment.
```

<a id="sym-426638"></a>

## AJAAtomic::Decrement

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 78 · prototype

```
uint32_t AJAAtomic::Decrement(uint32_t volatile * pTarget)
```

Комментарий исходника

```
Decrement the unsigned integer target.

@param[in,out]	pTarget The target to decrement.
@return					The target value post decrement.
```

<a id="sym-426639"></a>

## AJAAtomic::Exchange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 87 · prototype

```
int64_t AJAAtomic::Exchange(int64_t volatile * pTarget,int64_t value)
```

Комментарий исходника

```
Exchange the integer value with the target.

@param[in,out]	pTarget The target of the exchange.
@param[in]		value	The value to exchange with the target.
@return					The value of the target before the exchange.
```

<a id="sym-426640"></a>

## AJAAtomic::Increment

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 95 · prototype

```
int64_t AJAAtomic::Increment(int64_t volatile * pTarget)
```

Комментарий исходника

```
Increment the integer target.

@param[in, out] pTarget The target to increment.
@return					The target value post increment.
```

<a id="sym-426641"></a>

## AJAAtomic::Decrement

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 103 · prototype

```
int64_t AJAAtomic::Decrement(int64_t volatile * pTarget)
```

Комментарий исходника

```
Decrement the integer target.

@param[in,out]	pTarget The target to decrement.
@return					The target value post decrement.
```

<a id="sym-426642"></a>

## AJAAtomic::Exchange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 112 · prototype

```
uint64_t AJAAtomic::Exchange(uint64_t volatile * pTarget,uint64_t value)
```

Комментарий исходника

```
Exchange unsigned integer value and target.

@param[in,out]	pTarget The target of the exchange.
@param[in]		value	The value to exchange with the target.
@return					The value of the target before the exchange.
```

<a id="sym-426643"></a>

## AJAAtomic::Increment

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 120 · prototype

```
uint64_t AJAAtomic::Increment(uint64_t volatile * pTarget)
```

Комментарий исходника

```
Increment the unsigned integer target.

@param[in,out]	pTarget The target to increment.
@return					The target value post increment.
```

<a id="sym-426644"></a>

## AJAAtomic::Decrement

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/atomic.h, строка 128 · prototype

```
uint64_t AJAAtomic::Decrement(uint64_t volatile * pTarget)
```

Комментарий исходника

```
Decrement the unsigned integer target.

@param[in,out]	pTarget The target to decrement.
@return					The target value post decrement.
```

<a id="sym-426645"></a>

## AJAStatusToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 236 · prototype

```
AJA_EXPORT std::string AJAStatusToString(const AJAStatus inStatus,const bool inDetailed=false)
```

Комментарий исходника

```
@param[in]	inStatus	The AJAStatus value of interest.
@param[in]	inDetailed	Optionally specifies the type of string content to return.
						If false, the default, returns the literal enum (e.g. "AJA_STATUS_FAIL").
						If true, returns a description (e.g. "Failed").
@return		A string that contains the given AJAStatus value as human-readable text.
```

<a id="sym-426646"></a>

## AJADebug::AJADebug

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 247 · function

```
AJADebug::AJADebug()
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-426647"></a>

## AJADebug::~AJADebug

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 248 · function

```
AJADebug::~AJADebug()
```

AST · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-426648"></a>

## AJADebug::Version

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 253 · prototype

```
uint32_t AJADebug::Version(void)
```

Комментарий исходника

```
@return		The debug facility's version number.
```

<a id="sym-426649"></a>

## AJADebug::TotalBytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 258 · prototype

```
uint32_t AJADebug::TotalBytes(void)
```

Комментарий исходника

```
@return		The size of the debug facility's shared memory region.
```

<a id="sym-426650"></a>

## AJADebug::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 272 · prototype

```
AJAStatus AJADebug::Open(bool incrementRefCount=false)
```

Комментарий исходника

```
Initialize the debug system.  

Invoke before reporting debug messages.

@param[in]	incrementRefCount	If true will increment the ref count in the shared memory,
								NOTE that this should only be true when used in something that is
								processing the log messages, like ajalogger.

@return		AJA_STATUS_SUCCESS	Debug system initialized
			AJA_STATUS_FAIL		Initialization failed
```

<a id="sym-426651"></a>

## AJADebug::Close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 286 · prototype

```
AJAStatus AJADebug::Close(bool decrementRefCount=false)
```

Комментарий исходника

```
Release resources used by the debug system.	 

Invoke before application terminates. 

@param[in]	decrementRefCount	If true will decrement the ref count in the shared memory,
								NOTE that this should only be true when used in something that is
								processing the log messages, like ajalogger.

@return		AJA_STATUS_SUCCESS	Debug system closed
			AJA_STATUS_FAIL		Close failed
```

<a id="sym-426652"></a>

## AJADebug::Enable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 297 · prototype

```
AJAStatus AJADebug::Enable(int32_t index,uint32_t destination=AJA_DEBUG_DESTINATION_NONE)
```

Комментарий исходника

```
Enable delivery of messages to the destination index.

@param[in]	index						Specify the message destinations for this group index.
@param[in]	destination					Bit array of message destinations (@link AJA_DEBUG_DESTINATION@endlink). 
@return		AJA_STATUS_SUCCESS			Destination enabled
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
```

<a id="sym-426653"></a>

## AJADebug::Disable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 308 · prototype

```
AJAStatus AJADebug::Disable(int32_t index,uint32_t destination=AJA_DEBUG_DESTINATION_NONE)
```

Комментарий исходника

```
Disable delivery of messages to the destination index.

@param[in]	index						Specify the message destinations for this group index.
@param[in]	destination					Bit array of message destinations (@link AJA_DEBUG_DESTINATION@endlink). 
@return		AJA_STATUS_SUCCESS			Destination disabled
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
```

<a id="sym-426654"></a>

## AJADebug::SetDestination

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 319 · prototype

```
AJAStatus AJADebug::SetDestination(int32_t index,uint32_t destination=AJA_DEBUG_DESTINATION_NONE)
```

Комментарий исходника

```
Enable delivery of messages to the destination index.

@param[in]	index						Specify the message destinations for this index.
@param[in]	destination					Bit array of message destinations (@link AJA_DEBUG_DESTINATION@endlink). 
@return		AJA_STATUS_SUCCESS			Destination disabled
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
```

<a id="sym-426655"></a>

## AJADebug::GetDestination

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 331 · prototype

```
AJAStatus AJADebug::GetDestination(const int32_t inGroup,uint32_t & outDestination)
```

Комментарий исходника

```
Get the destination associated with a debug group.

@param[in]	inGroup						Index of the group destination to return.
@param[out] outDestination				Receives the current destination
@return		AJA_STATUS_SUCCESS			Destination disabled
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426656"></a>

## AJADebug::IsActive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 337 · prototype

```
bool AJADebug::IsActive(int32_t index)
```

Комментарий исходника

```
@param[in]	index					The destination index of interest.
@return		True if the debug facility is open, and the destination index is valid and active;	otherwise false.
```

<a id="sym-426657"></a>

## AJADebug::IsOpen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 342 · prototype

```
bool AJADebug::IsOpen(void)
```

Комментарий исходника

```
@return		True if the debug facility is open;	 otherwise false.
```

<a id="sym-426658"></a>

## AJADebug::IsDebugBuild

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 347 · prototype

```
bool AJADebug::IsDebugBuild(void)
```

Комментарий исходника

```
@return		True if this class was built with AJA_DEBUG defined;  otherwise false.
```

<a id="sym-426659"></a>

## AJADebug::Report

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 358 · prototype

```
void AJADebug::Report(int32_t index,int32_t severity,const char * pFileName,int32_t lineNumber,...)
```

Комментарий исходника

```
Report debug message to the specified destination index.

@param[in]	index		Report the message to this destination index.
@param[in]	severity	Severity (::AJA_DEBUG_SEVERITY) of the message to report.
@param[in]	pFileName	The source filename reporting the message.
@param[in]	lineNumber	The line number in the source file reporting the message.
@param[in]	...			Format parameters to be passed to vsprintf. The first is the format itself.
```

<a id="sym-426660"></a>

## AJADebug::Report

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 369 · prototype

```
void AJADebug::Report(int32_t index,int32_t severity,const char * pFileName,int32_t lineNumber,const std::string & message)
```

Комментарий исходника

```
Report debug message to the specified destination index.

@param[in]	index		Report the message to this destination index.
@param[in]	severity	Severity (::AJA_DEBUG_SEVERITY) of the message to report.
@param[in]	pFileName	The source filename reporting the message.
@param[in]	lineNumber	The line number in the source file reporting the message.
@param[in]	message		The message to report.
```

<a id="sym-426661"></a>

## AJADebug::AssertWithMessage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 378 · prototype

```
void AJADebug::AssertWithMessage(const char * pFileName,int32_t lineNumber,const std::string & pExpression)
```

Комментарий исходника

```
Assert that an unexpected error has occurred.

@param[in]	pFileName		The source file name reporting the assertion.
@param[in]	lineNumber		The line number in the source file reporting the assertion.
@param[in]	pExpression		Expression that caused the assertion.
```

<a id="sym-426662"></a>

## AJADebug::MessageRingCapacity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 383 · prototype

```
uint32_t AJADebug::MessageRingCapacity(void)
```

Комментарий исходника

```
@return		The capacity of the debug logging facility's message ring.
```

<a id="sym-426663"></a>

## AJADebug::GetClientReferenceCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 394 · prototype

```
AJAStatus AJADebug::GetClientReferenceCount(int32_t & outRefCount)
```

Комментарий исходника

```
Get the reference count for the number of clients accessing shared debug info

@param[out] outRefCount					Receives the current client reference count.
@return		AJA_STATUS_SUCCESS			Reference count returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426664"></a>

## AJADebug::SetClientReferenceCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 406 · prototype

```
AJAStatus AJADebug::SetClientReferenceCount(int32_t refCount)
```

Комментарий исходника

```
Set the reference count for the number of clients accessing shared debug info
NOTE: in normal circumstances this should never be used, if set to 0 or less
	  the debug system will be closed (shared memory cleaned up)

@param[in]	refCount					The client reference count to set.
@return		AJA_STATUS_SUCCESS			Reference count set
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
```

<a id="sym-426665"></a>

## AJADebug::GetSequenceNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 417 · prototype

```
AJAStatus AJADebug::GetSequenceNumber(uint64_t & outSequenceNumber)
```

Комментарий исходника

```
Get the sequence number of the latest message

@param[out] outSequenceNumber			Receives the current sequence number.
@return		AJA_STATUS_SUCCESS			Sequence number returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426666"></a>

## AJADebug::GetMessageSequenceNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 429 · prototype

```
AJAStatus AJADebug::GetMessageSequenceNumber(const uint64_t sequenceNumber,uint64_t & outSequenceNumber)
```

Комментарий исходника

```
Get the sequence number recorded in the message.

@param[in]	sequenceNumber				Sequence number of the message.
@param[out] outSequenceNumber			Receives the sequence number recorded in the message.
@return		AJA_STATUS_SUCCESS			Group index returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426667"></a>

## AJADebug::GetMessageGroup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 441 · prototype

```
AJAStatus AJADebug::GetMessageGroup(const uint64_t sequenceNumber,int32_t & outGroupIndex)
```

Комментарий исходника

```
Get the group index that reported the message.

@param[in]	sequenceNumber				Sequence number of the message.
@param[out] outGroupIndex				Receives the group that reported the message.
@return		AJA_STATUS_SUCCESS			Group index returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426668"></a>

## AJADebug::GetMessageDestination

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 453 · prototype

```
AJAStatus AJADebug::GetMessageDestination(const uint64_t sequenceNumber,uint32_t & outDestination)
```

Комментарий исходника

```
Get the destination of the message.

@param[in]	sequenceNumber				Sequence number of the message.
@param[out] outDestination				Receives the destination of the message.
@return		AJA_STATUS_SUCCESS			Destination returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426669"></a>

## AJADebug::GetMessageTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 465 · prototype

```
AJAStatus AJADebug::GetMessageTime(const uint64_t sequenceNumber,uint64_t & outTime)
```

Комментарий исходника

```
Get the time the message was reported.

@param[in]	sequenceNumber			Sequence number of the message.
@param[out] outTime					Receives the time the message was reported.
@return		AJA_STATUS_SUCCESS		message time returned
			AJA_STATUS_OPEN			debug system not open
			AJA_STATUS_RANGE		index out of range
			AJA_STATUS_NULL			null output pointer
```

<a id="sym-426670"></a>

## AJADebug::GetMessageWallClockTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 477 · prototype

```
AJAStatus AJADebug::GetMessageWallClockTime(const uint64_t sequenceNumber,int64_t & outTime)
```

Комментарий исходника

```
Get the wall clock time the message was reported.

@param[in]	sequenceNumber			Sequence number of the message.
@param[out] outTime					Receives the wall clock time the message was reported, as returned from time()
@return		AJA_STATUS_SUCCESS		message time returned
			AJA_STATUS_OPEN			debug system not open
			AJA_STATUS_RANGE		index out of range
			AJA_STATUS_NULL			null output pointer
```

<a id="sym-426671"></a>

## AJADebug::GetMessageFileName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 490 · prototype

```
AJAStatus AJADebug::GetMessageFileName(const uint64_t sequenceNumber,std::string & outFileName)
```

Комментарий исходника

```
Get the source file name that reported the message.

@param[in]	sequenceNumber				Sequence number of the message.
@param[out] outFileName					Receives the source file name that reported the message.
@return		AJA_STATUS_SUCCESS			Message file name returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426672"></a>

## AJADebug::GetMessageLineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 502 · prototype

```
AJAStatus AJADebug::GetMessageLineNumber(const uint64_t sequenceNumber,int32_t & outLineNumber)
```

Комментарий исходника

```
Get the source line number that reported the message.

@param[in]	sequenceNumber				Sequence number of the message.
@param[out] outLineNumber				Receives the source line number that reported the message.
@return		AJA_STATUS_SUCCESS			Sequence number returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426673"></a>

## AJADebug::GetMessageSeverity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 514 · prototype

```
AJAStatus AJADebug::GetMessageSeverity(const uint64_t sequenceNumber,int32_t & outSeverity)
```

Комментарий исходника

```
Get the severity of the reported message.

@param[in]	sequenceNumber				Sequence number of the message.
@param[out] outSeverity					Receives the severity of the reported message.
@return		AJA_STATUS_SUCCESS			Message severity returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426674"></a>

## AJADebug::GetMessageText

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 526 · prototype

```
AJAStatus AJADebug::GetMessageText(const uint64_t sequenceNumber,std::string & outMessage)
```

Комментарий исходника

```
Get the message.

@param[in]	sequenceNumber				Sequence number of the message.
@param[out] outMessage					Receives the message text
@return		AJA_STATUS_SUCCESS			Message text returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426675"></a>

## AJADebug::GetProcessId

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 538 · prototype

```
AJAStatus AJADebug::GetProcessId(const uint64_t sequenceNumber,uint64_t & outPid)
```

Комментарий исходника

```
Get the Process Id that reported the message.

@param[in]	sequenceNumber			Sequence number of the message.
@param[out] outPid					Process Id that reported the message.
@return		AJA_STATUS_SUCCESS		message time returned
			AJA_STATUS_OPEN			debug system not open
			AJA_STATUS_RANGE		index out of range
			AJA_STATUS_NULL			null output pointer
```

<a id="sym-426676"></a>

## AJADebug::GetThreadId

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 550 · prototype

```
AJAStatus AJADebug::GetThreadId(const uint64_t sequenceNumber,uint64_t & outTid)
```

Комментарий исходника

```
Get the Thread Id that reported the message.

@param[in]	sequenceNumber			Sequence number of the message.
@param[out] outTid					Receives the thread Id that reported the message.
@return		AJA_STATUS_SUCCESS		message time returned
			AJA_STATUS_OPEN			debug system not open
			AJA_STATUS_RANGE		index out of range
			AJA_STATUS_NULL			null output pointer
```

<a id="sym-426677"></a>

## AJADebug::GetMessagesAccepted

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 561 · prototype

```
AJAStatus AJADebug::GetMessagesAccepted(uint64_t & outCount)
```

Комментарий исходника

```
Get the number of messages accepted into the ring since creation.

@param[out] outCount					Receives the number of messages
@return		AJA_STATUS_SUCCESS			Number of messages returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426678"></a>

## AJADebug::GetMessagesIgnored

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 572 · prototype

```
AJAStatus AJADebug::GetMessagesIgnored(uint64_t & outCount)
```

Комментарий исходника

```
Get the number of messages ignored and not put into the ring since creation.

@param[out] outCount					Receives the number of messages
@return		AJA_STATUS_SUCCESS			Number of messages returned
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_RANGE			Index out of range
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426679"></a>

## AJADebug::SeverityName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 578 · prototype

```
const std::string & AJADebug::SeverityName(const int32_t severity)
```

Комментарий исходника

```
@param[in]	severity	The Severity of interest.
@return					A human-readable string containing the name associated with the given Severity value.
```

<a id="sym-426680"></a>

## AJADebug::GroupName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 585 · prototype

```
const std::string & AJADebug::GroupName(const int32_t group)
```

Комментарий исходника

```
@param[in]	group	The Message Group of interest.
@return				A human-readable string containing the name associated with the given Message Group.
```

<a id="sym-426681"></a>

## AJADebug::SaveState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 595 · prototype

```
AJAStatus AJADebug::SaveState(const std::string & inFilePath)
```

Комментарий исходника

```
Write group state to a text file.

@param[in]	inFilePath					The group state file path.
@return		AJA_STATUS_SUCCESS			State saved
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426682"></a>

## AJADebug::RestoreState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 605 · prototype

```
AJAStatus AJADebug::RestoreState(const std::string & inFilePath)
```

Комментарий исходника

```
Read group state from a text file.

@param[in]	inFilePath					The group state file path.
@return		AJA_STATUS_SUCCESS			State restored
			AJA_STATUS_OPEN				Debug system not open
			AJA_STATUS_NULL				Null output pointer
```

<a id="sym-426683"></a>

## AJADebug::StatsCapacity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 610 · prototype

```
uint32_t AJADebug::StatsCapacity(void)
```

Комментарий исходника

```
@return		The capacity of the debug facility's stats buffer.
```

<a id="sym-426684"></a>

## AJADebug::HasStats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 615 · prototype

```
bool AJADebug::HasStats(void)
```

Комментарий исходника

```
@return		True if stats are supported; otherwise false.
```

<a id="sym-426685"></a>

## AJADebug::StatAllocate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 623 · prototype

```
AJAStatus AJADebug::StatAllocate(const uint32_t inKey)
```

Комментарий исходника

```
Registers/adds new stat, prepares for first use.

@param[in]	inKey						The timer/counter key to be registered/allocated.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426686"></a>

## AJADebug::StatFree

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 631 · prototype

```
AJAStatus AJADebug::StatFree(const uint32_t inKey)
```

Комментарий исходника

```
Unregisters/deletes the given stat.

@param[in]	inKey						The timer/counter to be unregistered/deleted.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426687"></a>

## AJADebug::StatIsAllocated

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 639 · prototype

```
bool AJADebug::StatIsAllocated(const uint32_t inKey)
```

Комментарий исходника

```
Answers if the given stat is allocated (in use).

@param[in]	inKey						The timer/counter of interest.
@return		True if stat is allocated;	otherwise false.
```

<a id="sym-426688"></a>

## AJADebug::StatReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 647 · prototype

```
AJAStatus AJADebug::StatReset(const uint32_t inKey)
```

Комментарий исходника

```
Resets/clears the given timer/counter stat.

@param[in]	inKey						The timer/counter of interest.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426689"></a>

## AJADebug::StatTimerStart

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 655 · prototype

```
AJAStatus AJADebug::StatTimerStart(const uint32_t inKey)
```

Комментарий исходника

```
Starts the given timer stat by recording the host OS' high-resolution clock.

@param[in]	inKey						The timer of interest.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426690"></a>

## AJADebug::StatTimerStop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 664 · prototype

```
AJAStatus AJADebug::StatTimerStop(const uint32_t inKey)
```

Комментарий исходника

```
Stops the given timer stat, storing the elapsed time since the last Start call
into the timer's deque of elapsed times.

@param[in]	inKey						The timer of interest.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426691"></a>

## AJADebug::StatCounterIncrement

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 673 · prototype

```
AJAStatus AJADebug::StatCounterIncrement(const uint32_t inKey,const uint32_t inIncrement=1)
```

Комментарий исходника

```
Increments the given counter stat.

@param[in]	inKey						The counter of interest.
@param[in]	inIncrement					Optionally specifies the increment value. Defaults to 1.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426692"></a>

## AJADebug::StatSetValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 682 · prototype

```
AJAStatus AJADebug::StatSetValue(const uint32_t inKey,const uint32_t inValue)
```

Комментарий исходника

```
Records a new value for the stat.

@param[in]	inKey						The counter of interest.
@param[in]	inValue						Specifies the value.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426693"></a>

## AJADebug::StatGetInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 691 · prototype

```
AJAStatus AJADebug::StatGetInfo(const uint32_t inKey,AJADebugStat & outInfo)
```

Комментарий исходника

```
Answers with the given stat's info.

@param[in]	inKey						The timer/counter of interest.
@param[out] outInfo						Receives the timer/counter info.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426694"></a>

## AJADebug::StatGetKeys

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 700 · prototype

```
AJAStatus AJADebug::StatGetKeys(std::vector<uint32_t> & outKeys,uint32_t & outSeqNum)
```

Комментарий исходника

```
Queries which stats are currently allocated.

@param[out] outKeys						Receives the list of allocated stats.
@param[out] outSeqNum					Receives the list change sequence number (to detect if the list changed).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426695"></a>

## AJADebug::StatGetKeys

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 709 · prototype

```
AJAStatus AJADebug::StatGetKeys(std::set<uint32_t> & outKeys,uint32_t & outSeqNum)
```

Комментарий исходника

```
Queries which stats are currently allocated.

@param[out] outKeys						Receives the set of allocated stats.
@param[out] outSeqNum					Receives the set change sequence number (to detect if the set changed).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426696"></a>

## AJADebug::StatGetSequenceNum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 717 · prototype

```
AJAStatus AJADebug::StatGetSequenceNum(uint32_t & outSeqNum)
```

Комментарий исходника

```
Queries the stats change sequence number, for detecting if the stats set changed).

@param[out] outSeqNum					Receives the current change sequence number.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-426697"></a>

## AJADebug::DebugTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 724 · prototype

```
int64_t AJADebug::DebugTime(void)
```

Комментарий исходника

```
Get the current time at the debug rate.

@return		The current time in debug ticks.
```

<a id="sym-426698"></a>

## AJADebug::GetSeverityString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 727 · prototype

```
const char * AJADebug::GetSeverityString(int32_t severity)
```

Комментарий исходника

```
Old APIs
```

<a id="sym-426699"></a>

## AJADebug::GetGroupString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 728 · prototype

```
const char * AJADebug::GetGroupString(int32_t group)
```

Реализация для этой записи пока не установлена.

<a id="sym-426700"></a>

## AJADebug::GetDestination

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 729 · function

```
AJAStatus AJADebug::GetDestination(int32_t index,uint32_t * pDestination)
```

AST · строки 729–729

```
729 Возвращает pDestination ? GetDestination(index, *pDestination) : AJA_STATUS_NULL
```

<a id="sym-426701"></a>

## AJADebug::GetClientReferenceCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 730 · function

```
AJAStatus AJADebug::GetClientReferenceCount(int32_t * pRefCount)
```

AST · строки 730–730

```
730 Возвращает pRefCount ? GetClientReferenceCount(*pRefCount) : AJA_STATUS_NULL
```

<a id="sym-426702"></a>

## AJADebug::GetSequenceNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 731 · function

```
AJAStatus AJADebug::GetSequenceNumber(uint64_t * pSequenceNumber)
```

AST · строки 731–731

```
731 Возвращает pSequenceNumber ? GetSequenceNumber(*pSequenceNumber) : AJA_STATUS_NULL
```

<a id="sym-426703"></a>

## AJADebug::GetMessageSequenceNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 732 · function

```
AJAStatus AJADebug::GetMessageSequenceNumber(uint64_t sequenceNumber,uint64_t * pSequenceNumber)
```

AST · строки 732–732

```
732 Возвращает pSequenceNumber ? GetMessageSequenceNumber(sequenceNumber, *pSequenceNumber) : AJA_STATUS_NULL
```

<a id="sym-426704"></a>

## AJADebug::GetMessageGroup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 733 · function

```
AJAStatus AJADebug::GetMessageGroup(uint64_t sequenceNumber,int32_t * pGroupIndex)
```

AST · строки 733–733

```
733 Возвращает pGroupIndex ? GetMessageGroup(sequenceNumber, *pGroupIndex) : AJA_STATUS_NULL
```

<a id="sym-426705"></a>

## AJADebug::GetMessageDestination

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 734 · function

```
AJAStatus AJADebug::GetMessageDestination(uint64_t sequenceNumber,uint32_t * pDestination)
```

AST · строки 734–734

```
734 Возвращает pDestination ? GetMessageDestination(sequenceNumber, *pDestination) : AJA_STATUS_NULL
```

<a id="sym-426706"></a>

## AJADebug::GetMessageTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 735 · function

```
AJAStatus AJADebug::GetMessageTime(uint64_t sequenceNumber,uint64_t * pTime)
```

AST · строки 735–735

```
735 Возвращает pTime ? GetMessageTime(sequenceNumber, *pTime) : AJA_STATUS_NULL
```

<a id="sym-426707"></a>

## AJADebug::GetMessageWallClockTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 736 · function

```
AJAStatus AJADebug::GetMessageWallClockTime(uint64_t sequenceNumber,int64_t * pTime)
```

AST · строки 736–736

```
736 Возвращает pTime ? GetMessageWallClockTime(sequenceNumber, *pTime) : AJA_STATUS_NULL
```

<a id="sym-426708"></a>

## AJADebug::GetMessageFileName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 737 · prototype

```
AJAStatus AJADebug::GetMessageFileName(uint64_t sequenceNumber,const char ** ppFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-426709"></a>

## AJADebug::GetMessageLineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 738 · function

```
AJAStatus AJADebug::GetMessageLineNumber(uint64_t sequenceNumber,int32_t * pLineNumber)
```

AST · строки 738–738

```
738 Возвращает pLineNumber ? GetMessageLineNumber(sequenceNumber, *pLineNumber) : AJA_STATUS_NULL
```

<a id="sym-426710"></a>

## AJADebug::GetMessageSeverity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 739 · function

```
AJAStatus AJADebug::GetMessageSeverity(uint64_t sequenceNumber,int32_t * pSeverity)
```

AST · строки 739–739

```
739 Возвращает pSeverity ? GetMessageSeverity(sequenceNumber, *pSeverity) : AJA_STATUS_NULL
```

<a id="sym-426711"></a>

## AJADebug::GetMessageText

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 740 · prototype

```
AJAStatus AJADebug::GetMessageText(uint64_t sequenceNumber,const char ** ppMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-426712"></a>

## AJADebug::GetProcessId

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 741 · function

```
AJAStatus AJADebug::GetProcessId(uint64_t sequenceNumber,uint64_t * pPid)
```

AST · строки 741–741

```
741 Возвращает pPid ? GetProcessId(sequenceNumber, *pPid) : AJA_STATUS_NULL
```

<a id="sym-426713"></a>

## AJADebug::GetThreadId

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 742 · function

```
AJAStatus AJADebug::GetThreadId(uint64_t sequenceNumber,uint64_t * pTid)
```

AST · строки 742–742

```
742 Возвращает pTid ? GetThreadId(sequenceNumber, *pTid) : AJA_STATUS_NULL
```

<a id="sym-426714"></a>

## AJADebug::GetMessagesAccepted

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 743 · function

```
AJAStatus AJADebug::GetMessagesAccepted(uint64_t * pCount)
```

AST · строки 743–743

```
743 Возвращает pCount ? GetMessagesAccepted(*pCount) : AJA_STATUS_NULL
```

<a id="sym-426715"></a>

## AJADebug::GetMessagesIgnored

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 744 · function

```
AJAStatus AJADebug::GetMessagesIgnored(uint64_t * pCount)
```

AST · строки 744–744

```
744 Возвращает pCount ? GetMessagesIgnored(*pCount) : AJA_STATUS_NULL
```

<a id="sym-426716"></a>

## AJADebug::GetPrivateDataLoc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 747 · prototype

```
void * AJADebug::GetPrivateDataLoc(void)
```

Комментарий исходника

```
Other APIs
```

<a id="sym-426717"></a>

## AJADebug::GetPrivateDataLen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 748 · prototype

```
size_t AJADebug::GetPrivateDataLen(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426718"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debug.h, строка 752 · prototype

```
std::ostream & operator <<(std::ostream & oss,const AJADebugStat & inStat)
```

Реализация для этой записи пока не установлена.

<a id="sym-426719"></a>

## AJADebugStat::AJADebugStat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 273 · function

```
AJADebugStat::AJADebugStat()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–273

```
273 Вызывает Reset()
```

<a id="sym-426720"></a>

## AJADebugStat::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 275 · function

```
void AJADebugStat::Reset(void)
```

AST · строки 275–282

```
277 Записывает в fMin значение 0xFFFFFFFF
278 Записывает в fMax значение fCount = 0
279 Записывает в fLastTimeStamp значение 0
280 Цикл — for (size_t n(0); n < AJA_DEBUG_STAT_DEQUE_SIZE; n++)
281   Записывает в fValues[n] значение 0
```

<a id="sym-426721"></a>

## AJADebugStat::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 283 · prototype

```
bool AJADebugStat::operator ==(const AJADebugStat & inRHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426722"></a>

## AJADebugStat::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 284 · function

```
bool AJADebugStat::operator !=(const AJADebugStat & inRHS) const
```

AST · строки 284–284

```
284 Возвращает !(*this == inRHS)
```

<a id="sym-426723"></a>

## AJADebugStat::Average

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 286 · prototype

```
double AJADebugStat::Average(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426724"></a>

## AJADebugStat::Sum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 287 · prototype

```
uint64_t AJADebugStat::Sum(size_t inNum=AJA_DEBUG_STAT_DEQUE_SIZE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426725"></a>

## AJADebugStat::Minimum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 288 · prototype

```
uint32_t AJADebugStat::Minimum(size_t inNum=AJA_DEBUG_STAT_DEQUE_SIZE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426726"></a>

## AJADebugStat::Maximum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 289 · prototype

```
uint32_t AJADebugStat::Maximum(size_t inNum=AJA_DEBUG_STAT_DEQUE_SIZE) const
```

Реализация для этой записи пока не установлена.

<a id="sym-426727"></a>

## AJADebugStat::Start

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 290 · prototype

```
void AJADebugStat::Start(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426728"></a>

## AJADebugStat::Stop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 291 · prototype

```
bool AJADebugStat::Stop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426729"></a>

## AJADebugStat::IncrementCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 298 · prototype

```
bool AJADebugStat::IncrementCount(const uint32_t inIncrement=1,const bool inRollOver=true)
```

Комментарий исходника

```
Increments fCount by the given amount, and sets fLastTimeStamp if successful.
@param[in]	inIncrement		Optionally specifies a different increment value. Defaults to 1.
@param[in]	inRollOver		Optionally controls if overflow is permitted. Defaults to true.
```

<a id="sym-426730"></a>

## AJADebugStat::DecrementCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 305 · prototype

```
bool AJADebugStat::DecrementCount(const uint32_t inDecrement=1,const bool inRollUnder=true)
```

Комментарий исходника

```
Decrements fCount by the given amount, and sets fLastTimeStamp if successful.
@param[in]	inDecrement		Optionally specifies a different increment value. Defaults to 1.
@param[in]	inRollUnder		Optionally controls if underflow is permitted. Defaults to true.
```

<a id="sym-426731"></a>

## AJADebugStat::IsSimpleCounter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 307 · function

```
bool AJADebugStat::IsSimpleCounter(void) const
```

AST · строки 307–307

```
307 Возвращает fMin == 0xFFFFFFFF && !fMax
```

<a id="sym-426732"></a>

## AJADebugStat::SetValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 308 · prototype

```
void AJADebugStat::SetValue(const uint32_t inValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-426733"></a>

## AJADebugStat::GetCurrentValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 309 · function

```
uint32_t AJADebugStat::GetCurrentValue(void) const
```

AST · строки 309–309

```
309 Возвращает fCount ? fValues[CurrentValueIndex()] : 0
```

<a id="sym-426734"></a>

## AJADebugStat::CurrentValueIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 310 · function

```
int AJADebugStat::CurrentValueIndex(void) const
```

AST · строки 310–310

```
310 Возвращает fCount ? int((fCount - 1) % AJA_DEBUG_STAT_DEQUE_SIZE) : 9999
```

<a id="sym-426735"></a>

## AJADebugStat::GetValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 311 · function

```
uint32_t AJADebugStat::GetValue(void) const
```

AST · строки 311–311

```
311 Возвращает IsSimpleCounter() ? fCount : GetCurrentValue()
```

<a id="sym-426736"></a>

## AJADebugStat::StatKeyName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 315 · prototype

```
std::string AJADebugStat::StatKeyName(const int inKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-426737"></a>

## AJADebugStat::StatKeyHasName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 316 · function

```
bool AJADebugStat::StatKeyHasName(const int inKey)
```

AST · строки 316–316

```
316 Возвращает !StatKeyName(inKey).empty()
```

<a id="sym-426738"></a>

## AJADebugStat::SetStatKeyName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 317 · prototype

```
bool AJADebugStat::SetStatKeyName(const int inKey,const std::string & inName)
```

Реализация для этой записи пока не установлена.

<a id="sym-426739"></a>

## AJADebugStat::NamedStatKeys

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/debugshare.h, строка 318 · prototype

```
std::vector<int> AJADebugStat::NamedStatKeys(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426740"></a>

## AJADiskStatus::AJADiskStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/diskstatus.h, строка 29 · prototype

```
AJADiskStatus::AJADiskStatus()
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается AJADiskStatus(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426741"></a>

## AJADiskStatus::~AJADiskStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/diskstatus.h, строка 30 · prototype

```
AJADiskStatus::~AJADiskStatus()
```

Реализация для этой записи пока не установлена.

<a id="sym-426742"></a>

## AJADiskStatus::GetFreeAndTotalSpace

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/diskstatus.h, строка 41 · prototype

```
bool AJADiskStatus::GetFreeAndTotalSpace(const char * dirPath,double & freeSpace,double & totalSpace,AJADiskStatusUnitType unitType=AJADiskStatusUnitTypeGigaByte)
```

Комментарий исходника

```
Get the available free space and total drive space for path.

@param[in]	dirPath		Path to the volume to get space info about.
@param[out]	freeSpace	Available free space on volume in unitType units, is untouched if return is false.
@param[out]	totalSpace	Total space on volume in unitType units, is untouched if return is false.
@param[in]	unitType	Unit of measure for space values, B, KB, MB, GB
@return					true if successfully got space info for path, false for failure.
```

<a id="sym-426743"></a>

## AJAEvent::AJAEvent

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 37 · prototype

```
AJAEvent::AJAEvent(bool manualReset=true,const std::string & name="")
```

Комментарий исходника

```
Constructor obtains an event object from the system.

The event is automatically reset when the first waiting thread is released.  Set manualReset
to control the reset with the api.  Specify a name if the event is to be shared system wide.

@param[in]	manualReset		true if event must be reset by caller.
							false if event automatically reset.
@param[in]	name			Name of a shared lock object.
```

<a id="sym-426744"></a>

## AJAEvent::~AJAEvent

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 38 · prototype

```
AJAEvent::~AJAEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-426745"></a>

## AJAEvent::Signal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 47 · prototype

```
AJAStatus AJAEvent::Signal()
```

Комментарий исходника

```
Set the event to the signaled state.

@return		AJA_STATUS_SUCCESS		Event signaled
			AJA_STATUS_FAIL			Signal failed
			AJA_STATUS_OPEN			Event not initialized
```

<a id="sym-426746"></a>

## AJAEvent::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 56 · prototype

```
AJAStatus AJAEvent::Clear()
```

Комментарий исходника

```
Set the event to a non signaled state.

@return		AJA_STATUS_SUCCESS		Event cleared
			AJA_STATUS_FAIL			Clear failed
			AJA_STATUS_OPEN			Event not initialized
```

<a id="sym-426747"></a>

## AJAEvent::SetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 66 · prototype

```
AJAStatus AJAEvent::SetState(bool signaled=true)
```

Комментарий исходника

```
Set the event to the state specified by the parameter signaled.

@param[in]	signaled				True to signal, false to clear
@return		AJA_STATUS_SUCCESS		State set
			AJA_STATUS_FAIL			State not set
			AJA_STATUS_OPEN			Event not initialized
```

<a id="sym-426748"></a>

## AJAEvent::GetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 76 · prototype

```
AJAStatus AJAEvent::GetState(bool * pSignaled)
```

Комментарий исходника

```
Get the current state of the event.

@param[out]	pSignaled				True if signaled
@return		AJA_STATUS_SUCCESS		State available
			AJA_STATUS_OPEN			Event not initialized
			AJA_STATUS_FAIL			Event error
```

<a id="sym-426749"></a>

## AJAEvent::SetManualReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 85 · prototype

```
AJAStatus AJAEvent::SetManualReset(bool manualReset)
```

Комментарий исходника

```
Set the manual reset state.

@param[in]	manualReset				True to enable manual signal reset, False to enabled automatically reset of signal
@return		AJA_STATUS_SUCCESS		Manual reset state set
			AJA_STATUS_FAIL			Manual reset state not set
```

<a id="sym-426750"></a>

## AJAEvent::GetManualReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 94 · prototype

```
AJAStatus AJAEvent::GetManualReset(bool * pManualReset)
```

Комментарий исходника

```
Get the manual reset state.

@param[out]	pManualReset			True indicates manually reset of signal is required, False indicates it is automatic
@return		AJA_STATUS_SUCCESS		Manual reset state initialized
			AJA_STATUS_FAIL			Manual reset state not initialized
```

<a id="sym-426751"></a>

## AJAEvent::WaitForSignal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 105 · prototype

```
AJAStatus AJAEvent::WaitForSignal(uint32_t timeout=0xffffffff)
```

Комментарий исходника

```
Wait for the event to be signaled.

@param[in]	timeout					Wait timeout in milliseconds.
@return		AJA_STATUS_SUCCESS		Event was signaled
			AJA_STATUS_TIMEOUT		Event wait timeout
			AJA_STATUS_OPEN			Event not initialized
			AJA_STATUS_FAIL			Event error
```

<a id="sym-426752"></a>

## AJAEvent::GetEventObject

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 114 · prototype

```
AJAStatus AJAEvent::GetEventObject(uint64_t * pEventObject)
```

Комментарий исходника

```
Get the system event object.

@param[out]	pEventObject			The system event object
@return		AJA_STATUS_SUCCESS		Event object returned
			AJA_STATUS_OPEN			Event not initialized
```

<a id="sym-426753"></a>

## AJAWaitForEvents

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/event.h, строка 137 · prototype

```
AJA_EXPORT AJAStatus AJAWaitForEvents(AJAEvent * pList,uint32_t numEvents,bool all=true,uint32_t timeout=0xffffffff)
```

Комментарий исходника

```
Wait for a list of events to be signaled.
@relates AJAEvent

The wait can terminate when one or all of the events in the list is signaled.

@param[in]	pList					An array of events (AJAEventPtr).
@param[in]	numEvents				Number of events in the event array.
@param[in]	all						true to wait for all events to be signaled.
@param[in]	timeout					Wait timeout in milliseconds (0xffffffff infinite).
@return		AJA_STATUS_SUCCESS		events signaled
			AJA_STATUS_TIMEOUT		event wait timeout
			AJA_STATUS_OPEN			event not initialized
			AJA_STATUS_RANGE		numEvents out of range
			AJA_STATUS_FAIL			event error
```

<a id="sym-426754"></a>

## AJAFileIO::AJAFileIO

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 67 · prototype

```
AJAFileIO::AJAFileIO()
```

Вхождение вызова · строки 67–67

```
67 В теле другой функции вызывается AJAFileIO(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426755"></a>

## AJAFileIO::~AJAFileIO

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 68 · prototype

```
AJAFileIO::~AJAFileIO()
```

Реализация для этой записи пока не установлена.

<a id="sym-426756"></a>

## AJAFileIO::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 80 · prototype

```
AJAStatus AJAFileIO::Open(const std::string & fileName,const int flags,const int properties)
```

Комментарий исходника

```
Open a file.

@param[in]	fileName			The fully qualified file name
@param[in]	flags				The way in which the file is opened
@param[in]	properties			Indicates whether the file is buffered or not

@return		AJA_STATUS_SUCCESS	A file has been successfully opened
			AJA_STATUS_FAIL		A file could not be opened
```

<a id="sym-426757"></a>

## AJAFileIO::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 85 · prototype

```
AJAStatus AJAFileIO::Open(const std::wstring & fileName,const int flags,const int properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-426758"></a>

## AJAFileIO::Close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 96 · prototype

```
AJAStatus AJAFileIO::Close()
```

Комментарий исходника

```
Close a file.

@return		AJA_STATUS_SUCCESS	The file was successfully closed
			AJA_STATUS_FAIL		The file could not be closed
```

<a id="sym-426759"></a>

## AJAFileIO::IsOpen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 103 · prototype

```
bool AJAFileIO::IsOpen()
```

Комментарий исходника

```
Tests for a valid open file.

@return		bool				'true' if a valid file is available
```

<a id="sym-426760"></a>

## AJAFileIO::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 113 · prototype

```
uint32_t AJAFileIO::Read(uint8_t * pBuffer,const uint32_t length)
```

Комментарий исходника

```
Read the contents of the file.

@param[out] pBuffer				The buffer to be written to
@param[in]	length				The number of bytes to be read

@return		uint32_t			The number of bytes actually read
```

<a id="sym-426761"></a>

## AJAFileIO::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 123 · prototype

```
uint32_t AJAFileIO::Read(std::string & buffer,const uint32_t length)
```

Комментарий исходника

```
Read the contents of the file.

@param[out] buffer				The buffer to be written to
@param[in]	length				The number of bytes to be read

@return		uint32_t			The number of bytes actually read
```

<a id="sym-426762"></a>

## AJAFileIO::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 133 · prototype

```
uint32_t AJAFileIO::Write(const uint8_t * pBuffer,const uint32_t length) const
```

Комментарий исходника

```
Write the contents of the file.

@param[in]	pBuffer				The buffer to be written out
@param[in]	length				The number of bytes to be written

@return		uint32_t			The number of bytes actually written
```

<a id="sym-426763"></a>

## AJAFileIO::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 142 · prototype

```
uint32_t AJAFileIO::Write(const std::string & buffer) const
```

Комментарий исходника

```
Write the contents of the file.

@param[in]	buffer				The buffer to be written out

@return		uint32_t			The number of bytes actually written
```

<a id="sym-426764"></a>

## AJAFileIO::Sync

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 149 · prototype

```
AJAStatus AJAFileIO::Sync()
```

Комментарий исходника

```
Flush the cache 

@return		AJA_STATUS_SUCCESS	Was able to sync file
```

<a id="sym-426765"></a>

## AJAFileIO::Truncate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 158 · prototype

```
AJAStatus AJAFileIO::Truncate(int32_t offset)
```

Комментарий исходника

```
Truncates the file.

@param[in]	offset			The size offset of the file

@return		AJA_STATUS_SUCCESS	Was able to truncate file
```

<a id="sym-426766"></a>

## AJAFileIO::Tell

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 165 · prototype

```
int64_t AJAFileIO::Tell()
```

Комментарий исходника

```
Retrieves the offset of the file pointer from the start of a file.

@return		int64_t			The position of the file pointer, -1 if error
```

<a id="sym-426767"></a>

## AJAFileIO::Seek

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 175 · prototype

```
AJAStatus AJAFileIO::Seek(const int64_t distance,const AJAFileSetFlag flag) const
```

Комментарий исходника

```
Moves the offset of the file pointer.

@param[in]	distance			The distance to move the file pointer
@param[in]	flag				Describes from whence to move the file pointer

@return		AJA_STATUS_SUCCESS	The position of the file pointer was moved
```

<a id="sym-426768"></a>

## AJAFileIO::FileInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 186 · prototype

```
AJAStatus AJAFileIO::FileInfo(int64_t & createTime,int64_t & modTime,int64_t & size)
```

Комментарий исходника

```
Get some basic file info

@param[out] createTime			Time of file creation, measured in seconds since 1970
@param[out] modTime				Last time file was modified, measured in seconds since 1970
@param[out] size				Size of the file in bytes

@return		AJA_STATUS_SUCCESS	Was able to get info from the file
```

<a id="sym-426769"></a>

## AJAFileIO::FileInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 187 · prototype

```
AJAStatus AJAFileIO::FileInfo(int64_t & createTime,int64_t & modTime,int64_t & size,std::string & filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-426770"></a>

## AJAFileIO::FileExists

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 196 · prototype

```
bool AJAFileIO::FileExists(const std::wstring & fileName)
```

Комментарий исходника

```
Test file to see if it exists

@param[in]	fileName			The fully qualified file name

@return		bool				true if file exists
```

<a id="sym-426771"></a>

## AJAFileIO::FileExists

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 197 · prototype

```
bool AJAFileIO::FileExists(const std::string & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-426772"></a>

## AJAFileIO::Delete

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 207 · prototype

```
AJAStatus AJAFileIO::Delete(const std::string & fileName)
```

Комментарий исходника

```
Remove the file from the system

@param[in]	fileName			The fully qualified file name

@return		AJA_STATUS_SUCCESS	The file was successfully deleteed
			AJA_STATUS_FAIL		The file could not be deleted
```

<a id="sym-426773"></a>

## AJAFileIO::Delete

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 208 · prototype

```
AJAStatus AJAFileIO::Delete(const std::wstring & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-426774"></a>

## AJAFileIO::ReadDirectory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 220 · prototype

```
AJAStatus AJAFileIO::ReadDirectory(const std::string & directory,const std::string & filePattern,std::vector<std::string> & fileContainer)
```

Комментарий исходника

```
Retrieves a set of files from a directory.
Changes the current directory.

@param[in]	directory			The path to the directory
@param[in]	filePattern			The pattern within the directory to match
@param[out] fileContainer		The files that match the file pattern

@return		AJA_STATUS_SUCCESS	The returned container has a size > 0
```

<a id="sym-426775"></a>

## AJAFileIO::ReadDirectory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 225 · prototype

```
AJAStatus AJAFileIO::ReadDirectory(const std::wstring & directory,const std::wstring & filePattern,std::vector<std::wstring> & fileContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-426776"></a>

## AJAFileIO::DoesDirectoryContain

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 239 · prototype

```
AJAStatus AJAFileIO::DoesDirectoryContain(const std::string & directory,const std::string & filePattern)
```

Комментарий исходника

```
Tests if a directory contains a file that matches the pattern.
Does not change the current directory.

@param[in]	directory			The path to the directory
@param[in]	filePattern			The pattern within the directory to match

@return		AJA_STATUS_SUCCESS	If the directory has at least one matching file
```

<a id="sym-426777"></a>

## AJAFileIO::DoesDirectoryContain

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 243 · prototype

```
AJAStatus AJAFileIO::DoesDirectoryContain(const std::wstring & directory,const std::wstring & filePattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-426778"></a>

## AJAFileIO::DoesDirectoryExist

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 255 · prototype

```
AJAStatus AJAFileIO::DoesDirectoryExist(const std::string & directory)
```

Комментарий исходника

```
Tests if a directory exists.
Does not change the current directory.

@param[in]	directory			The path to the directory

@return		AJA_STATUS_SUCCESS	If and only if the directory exists
```

<a id="sym-426779"></a>

## AJAFileIO::DoesDirectoryExist

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 256 · prototype

```
AJAStatus AJAFileIO::DoesDirectoryExist(const std::wstring & directory)
```

Реализация для этой записи пока не установлена.

<a id="sym-426780"></a>

## AJAFileIO::DirectoryExists

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 266 · prototype

```
bool AJAFileIO::DirectoryExists(const std::string & directory)
```

Комментарий исходника

```
Tests if a directory exists.
Does not change the current directory.

@param[in]	directory	The path to the directory

@return		true		If and only if the directory exists
```

<a id="sym-426781"></a>

## AJAFileIO::DirectoryExists

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 267 · prototype

```
bool AJAFileIO::DirectoryExists(const std::wstring & directory)
```

Реализация для этой записи пока не установлена.

<a id="sym-426782"></a>

## AJAFileIO::IsDirectoryEmpty

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 277 · prototype

```
AJAStatus AJAFileIO::IsDirectoryEmpty(const std::string & directory)
```

Комментарий исходника

```
Tests if a directory is empty.
Does not change the current directory.

@param[in]	directory			The path to the directory

@return		AJA_STATUS_SUCCESS	If and only if the directory contains no files
```

<a id="sym-426783"></a>

## AJAFileIO::IsDirectoryEmpty

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 278 · prototype

```
AJAStatus AJAFileIO::IsDirectoryEmpty(const std::wstring & directory)
```

Реализация для этой записи пока не установлена.

<a id="sym-426784"></a>

## AJAFileIO::TempDirectory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 287 · prototype

```
AJAStatus AJAFileIO::TempDirectory(std::string & directory)
```

Комментарий исходника

```
Retrieves a path to the temp directory

@param[out] directory	The path to the temp directory

@return		AJA_STATUS_SUCCESS	If and only if a temp directory found
```

<a id="sym-426785"></a>

## AJAFileIO::TempDirectory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 288 · prototype

```
AJAStatus AJAFileIO::TempDirectory(std::wstring & directory)
```

Реализация для этой записи пока не установлена.

<a id="sym-426786"></a>

## AJAFileIO::GetWorkingDirectory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 297 · prototype

```
AJAStatus AJAFileIO::GetWorkingDirectory(std::string & directory)
```

Комментарий исходника

```
Retrieves the path to the current working directory

@param[out]	directory	Path of the current working directory

@return		AJA_STATUS_SUCCESS If and only if current working directory retrieved.
```

<a id="sym-426787"></a>

## AJAFileIO::GetWorkingDirectory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 298 · prototype

```
AJAStatus AJAFileIO::GetWorkingDirectory(std::wstring & directory)
```

Реализация для этой записи пока не установлена.

<a id="sym-426788"></a>

## AJAFileIO::GetDirectoryName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 309 · prototype

```
AJAStatus AJAFileIO::GetDirectoryName(const std::string & path,std::string & directory)
```

Комментарий исходника

```
Retrieves the directory name from the specified path.

@param[in]	path	Path from which to extract the directory name

@param[out]	directory	Path of the directory extracted from specified path

@return		AJA_STATUS_SUCCESS If and only if the directory name is extracted
```

<a id="sym-426789"></a>

## AJAFileIO::GetDirectoryName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 310 · prototype

```
AJAStatus AJAFileIO::GetDirectoryName(const std::wstring & path,std::wstring & directory)
```

Реализация для этой записи пока не установлена.

<a id="sym-426790"></a>

## AJAFileIO::GetFileName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 321 · prototype

```
AJAStatus AJAFileIO::GetFileName(const std::string & path,std::string & filename)
```

Комментарий исходника

```
Retrieves the filename (with extension) from the specified path.

@param[in]	path	Path from which to extract the filename

@param[out]	filename	Filename extracted from specified path

@return		AJA_STATUS_SUCCESS If and only if the filename is extracted
```

<a id="sym-426791"></a>

## AJAFileIO::GetFileName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 322 · prototype

```
AJAStatus AJAFileIO::GetFileName(const std::wstring & path,std::wstring & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-426792"></a>

## AJAFileIO::GetExecutablePath

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 331 · prototype

```
AJAStatus AJAFileIO::GetExecutablePath(std::string & path)
```

Комментарий исходника

```
Retrieves the full path of the currently running exectuable.

@param[out]	path	Path of the running executable

@return		AJA_STATUS_SUCCESS If and only if the executable path is retrieved
```

<a id="sym-426793"></a>

## AJAFileIO::GetExecutablePath

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 332 · prototype

```
AJAStatus AJAFileIO::GetExecutablePath(std::wstring & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-426794"></a>

## AJAFileIO::SetHandle

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 339 · prototype

```
void AJAFileIO::SetHandle(FILE * fp)
```

Комментарий исходника

```
Set private file handle from FILE pointer.

@param[in]	fp					The FILE pointer
```

<a id="sym-426795"></a>

## AJAFileIO::GetHandle

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 342 · function

```
void * AJAFileIO::GetHandle(void)
```

AST · строки 342–342

```
342 Возвращает mFileDescriptor
```

<a id="sym-426796"></a>

## AJAFileIO::GetHandle

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/file_io.h, строка 344 · function

```
void * AJAFileIO::GetHandle(void)
```

AST · строки 344–344

```
344 Возвращает mpFile
```

<a id="sym-426797"></a>

## AJASystemInfo::AJASystemInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 91 · prototype

```
AJASystemInfo::AJASystemInfo(const AJASystemInfoMemoryUnit inUnits=AJA_SystemInfoMemoryUnit_Megabytes,AJASystemInfoSections sections=AJA_SystemInfoSection_All)
```

Комментарий исходника

```
@brief		 Default constructor that instantiates the platform-specific implementation,
			 then calls Rescan.
@param[in]	 inUnits	 Optionally specifies the AJASystemInfoMemoryUnit to use.
						 Defaults to "megabytes".
@param[in]	 sections	 The sections of the info structure to rescan, bitwise OR the desired sections
						 or use AJA_SystemInfoSection_All (the default) for all sections or
						 AJA_SystemInfoSection_None for no sections. In the case of AJA_SystemInfoSection_None
						 only the labels are set, no scanning is done at initialization.
```

<a id="sym-426798"></a>

## AJASystemInfo::~AJASystemInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 94 · prototype

```
AJASystemInfo::~AJASystemInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-426799"></a>

## AJASystemInfo::Rescan

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 103 · prototype

```
AJAStatus AJASystemInfo::Rescan(AJASystemInfoSections sections=AJA_SystemInfoSection_All)
```

Комментарий исходника

```
Rescans the host system.
@param[in]	 sections	 The sections of the info structure to rescan, bitwise OR the desired sections
						 or use AJA_SystemInfoSection_All (the default) for all sections or
						 AJA_SystemInfoSection_None for no sections. In the case of AJA_SystemInfoSection_None
						 only the labels are set, no scanning is done.
```

<a id="sym-426800"></a>

## AJASystemInfo::GetValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 111 · prototype

```
AJAStatus AJASystemInfo::GetValue(const AJASystemInfoTag inTag,std::string & outValue) const
```

Комментарий исходника

```
@brief		 Answers with the host system info value string for the given AJASystemInfoTag.
@param[in]	 inTag		The AJASystemInfoTag of interest
@param[out]	 outValue	Receives the value string
@return		 AJA_SUCCESS if successful
```

<a id="sym-426801"></a>

## AJASystemInfo::GetLabel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 119 · prototype

```
AJAStatus AJASystemInfo::GetLabel(const AJASystemInfoTag inTag,std::string & outLabel) const
```

Комментарий исходника

```
@brief		 Answers with the host system info label string for the given AJASystemInfoTag.
@param[in]	 inTag		The AJASystemInfoTag of interest
@param[out]	 outLabel	Receives the label string
@return		 AJA_SUCCESS if successful
```

<a id="sym-426802"></a>

## AJASystemInfo::GetLabelValuePairs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 127 · prototype

```
AJAStatus AJASystemInfo::GetLabelValuePairs(AJALabelValuePairs & outTable,bool clearTable=false) const
```

Комментарий исходника

```
@brief		 Generates a "table" of label/value pairs that contains the complete host system info table.
@param[out]	 outTable	  The AJALabelValuePairs table.
@param[in]	 clearTable	  Clear the passed in table before adding new items? Defaults to false.
@return		 AJA_SUCCESS if successful
```

<a id="sym-426803"></a>

## AJASystemInfo::ToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 133 · prototype

```
void AJASystemInfo::ToString(std::string & outAllLabelsAndValues) const
```

Комментарий исходника

```
@brief		 Answers with a multi-line string that contains the complete host system info table.
@param[out]	 outAllLabelsAndValues	 Receives the string
```

<a id="sym-426804"></a>

## AJASystemInfo::ToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 143 · prototype

```
std::string AJASystemInfo::ToString(const size_t inValueWrapLen=0,const size_t inGutterWidth=3) const
```

Комментарий исходника

```
@return		 A multi-line string containing the complete host system info table.
@param[in]	 inValueWrapLen		  Optionally specifies the maximum width of the "value" column,
								  in characters. Zero, the default, disables wrapping.
								  (However, wrapping always occurs on line-breaks (e.g. CRLF, LF, CR, etc.)).
@param[in]	 inGutterWidth		  Optionally specifies the gap ("gutter") between the "label"
								  and "value" columns, in character spaces. Defaults to 3 spaces.
```

<a id="sym-426805"></a>

## AJASystemInfo::ToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 158 · prototype

```
std::string AJASystemInfo::ToString(const AJALabelValuePairs & inLabelValuePairs,const size_t inValueWrapLen=0,const size_t inGutterWidth=3)
```

Комментарий исходника

```
@brief		 Generates a multi-line string from a "table" of label/value pairs that, when displayed
			 in a monospaced font, appears as a neat, two-column table.
@param[in]	 inLabelValuePairs	  The AJALabelValuePairs to be formatted as a table.
@param[in]	 inValueWrapLen		  Optionally specifies the maximum width of the "value" column,
								  in characters. Zero, the default, disables any/all wrapping.
								  (However, wrapping always occurs on line-breaks (e.g. CRLF, LF, CR, etc.)).
@param[in]	 inGutterWidth		  Optionally specifies the gap ("gutter") between the "label"
								  and "value" columns, in character spaces. Defaults to 3 spaces.
@return		 A multi-line string containing the formatted AJALabelValuePairs table.
@bug		 Multi-byte UTF8 characters need to be counted as one character.
```

<a id="sym-426806"></a>

## AJASystemInfo::append

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 168 · function

```
AJALabelValuePairs & AJASystemInfo::append(AJALabelValuePairs & inOutTable,const std::string & inLabel,const std::string & inValue=std::string ())
```

Границы Ctags · строки 168–169

```
169 Вызывает inOutTable.push_back(AJALabelValuePair(inLabel,inValue))
169 Возвращает inOutTable
```

<a id="sym-426807"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 182 · prototype

```
AJA_EXPORT std::ostream & operator <<(std::ostream & outStream,const AJASystemInfo & inData)
```

Комментарий исходника

```
@brief		Streams a human-readable representation of the AJASystemInfo into the given output stream.
@param		outStream		The stream into which the given AJASystemInfo will be printed.
@param[in]	inData			The AJASystemInfo to be streamed.
@return		A reference to the given "outStream".
```

<a id="sym-426808"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 190 · prototype

```
AJA_EXPORT std::ostream & operator <<(std::ostream & outStream,const AJALabelValuePair & inData)
```

Комментарий исходника

```
@brief		Streams a human-readable representation of the AJALabelValuePair into the given output stream.
@param		outStream		The stream into which the given AJALabelValuePair will be printed.
@param[in]	inData			The AJALabelValuePair to be streamed.
@return		A reference to the given "outStream".
```

<a id="sym-426809"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/info.h, строка 198 · prototype

```
AJA_EXPORT std::ostream & operator <<(std::ostream & outStream,const AJALabelValuePairs & inData)
```

Комментарий исходника

```
@brief		Streams a human-readable representation of the AJALabelValuePairs into the given output stream.
@param		outStream		The stream into which the given AJALabelValuePairs will be printed.
@param[in]	inData			The AJALabelValuePairs to be streamed.
@return		A reference to the given "outStream".
```

<a id="sym-426810"></a>

## AJAEventImpl::AJAEventImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 20 · prototype

```
AJAEventImpl::AJAEventImpl(bool manualReset,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-426811"></a>

## AJAEventImpl::~AJAEventImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 21 · prototype

```
AJAEventImpl::~AJAEventImpl(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426812"></a>

## AJAEventImpl::Signal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 23 · prototype

```
AJAStatus AJAEventImpl::Signal(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426813"></a>

## AJAEventImpl::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 24 · prototype

```
AJAStatus AJAEventImpl::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426814"></a>

## AJAEventImpl::SetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 26 · prototype

```
AJAStatus AJAEventImpl::SetState(bool signaled=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426815"></a>

## AJAEventImpl::GetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 27 · prototype

```
AJAStatus AJAEventImpl::GetState(bool * pSignaled)
```

Реализация для этой записи пока не установлена.

<a id="sym-426816"></a>

## AJAEventImpl::SetManualReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 29 · prototype

```
AJAStatus AJAEventImpl::SetManualReset(bool manualReset)
```

Реализация для этой записи пока не установлена.

<a id="sym-426817"></a>

## AJAEventImpl::GetManualReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 30 · prototype

```
AJAStatus AJAEventImpl::GetManualReset(bool * pManualReset)
```

Реализация для этой записи пока не установлена.

<a id="sym-426818"></a>

## AJAEventImpl::WaitForSignal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 32 · prototype

```
AJAStatus AJAEventImpl::WaitForSignal(uint32_t timeout=0xffffffff)
```

Реализация для этой записи пока не установлена.

<a id="sym-426819"></a>

## AJAEventImpl::GetEventObject

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/eventimpl.h, строка 34 · prototype

```
AJAStatus AJAEventImpl::GetEventObject(uint64_t * pEventObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-426820"></a>

## AJASystemInfoImpl::AJASystemInfoImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/infoimpl.h, строка 18 · prototype

```
AJASystemInfoImpl::AJASystemInfoImpl(int units)
```

Реализация для этой записи пока не установлена.

<a id="sym-426821"></a>

## AJASystemInfoImpl::~AJASystemInfoImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/infoimpl.h, строка 19 · prototype

```
AJASystemInfoImpl::~AJASystemInfoImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426822"></a>

## AJASystemInfoImpl::Rescan

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/infoimpl.h, строка 21 · prototype

```
AJAStatus AJASystemInfoImpl::Rescan(AJASystemInfoSections sections)
```

Реализация для этой записи пока не установлена.

<a id="sym-426823"></a>

## AJALockImpl::AJALockImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/lockimpl.h, строка 22 · prototype

```
AJALockImpl::AJALockImpl(const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-426824"></a>

## AJALockImpl::~AJALockImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/lockimpl.h, строка 23 · prototype

```
AJALockImpl::~AJALockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426825"></a>

## AJALockImpl::Lock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/lockimpl.h, строка 25 · prototype

```
AJAStatus AJALockImpl::Lock(uint32_t uTimeout=0xffffffff)
```

Реализация для этой записи пока не установлена.

<a id="sym-426826"></a>

## AJALockImpl::Unlock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/lockimpl.h, строка 26 · prototype

```
AJAStatus AJALockImpl::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-426827"></a>

## AJAProcessImpl::AJAProcessImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/processimpl.h, строка 20 · prototype

```
AJAProcessImpl::AJAProcessImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426828"></a>

## AJAProcessImpl::~AJAProcessImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/processimpl.h, строка 21 · prototype

```
AJAProcessImpl::~AJAProcessImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426829"></a>

## AJAProcessImpl::GetPid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/processimpl.h, строка 23 · prototype

```
uint64_t AJAProcessImpl::GetPid()
```

Реализация для этой записи пока не установлена.

<a id="sym-426830"></a>

## AJAProcessImpl::IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/processimpl.h, строка 24 · prototype

```
bool AJAProcessImpl::IsValid(uint64_t pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-426831"></a>

## AJAProcessImpl::Activate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/processimpl.h, строка 25 · prototype

```
bool AJAProcessImpl::Activate(uint64_t handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-426832"></a>

## AJAProcessImpl::Activate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/processimpl.h, строка 26 · prototype

```
bool AJAProcessImpl::Activate(const char * pWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-426833"></a>

## AJAThreadImpl::AJAThreadImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 22 · prototype

```
AJAThreadImpl::AJAThreadImpl(AJAThread * pThreadContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-426834"></a>

## AJAThreadImpl::~AJAThreadImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 23 · prototype

```
AJAThreadImpl::~AJAThreadImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426835"></a>

## AJAThreadImpl::Start

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 25 · prototype

```
AJAStatus AJAThreadImpl::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-426836"></a>

## AJAThreadImpl::Stop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 27 · prototype

```
AJAStatus AJAThreadImpl::Stop(uint32_t timeout=0xffffffff)
```

Реализация для этой записи пока не установлена.

<a id="sym-426837"></a>

## AJAThreadImpl::Kill

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 29 · prototype

```
AJAStatus AJAThreadImpl::Kill(uint32_t exitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-426838"></a>

## AJAThreadImpl::Active

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 31 · prototype

```
bool AJAThreadImpl::Active()
```

Реализация для этой записи пока не установлена.

<a id="sym-426839"></a>

## AJAThreadImpl::IsCurrentThread

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 32 · prototype

```
bool AJAThreadImpl::IsCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-426840"></a>

## AJAThreadImpl::SetPriority

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 34 · prototype

```
AJAStatus AJAThreadImpl::SetPriority(AJAThreadPriority threadPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-426841"></a>

## AJAThreadImpl::GetPriority

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 35 · prototype

```
AJAStatus AJAThreadImpl::GetPriority(AJAThreadPriority * pThreadPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-426842"></a>

## AJAThreadImpl::SetRealTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 37 · prototype

```
AJAStatus AJAThreadImpl::SetRealTime(AJAThreadRealTimePolicy policy,int priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-426843"></a>

## AJAThreadImpl::Attach

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 39 · prototype

```
AJAStatus AJAThreadImpl::Attach(AJAThreadFunction * pThreadFunction,void * pUserContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-426844"></a>

## AJAThreadImpl::SetThreadName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 40 · prototype

```
AJAStatus AJAThreadImpl::SetThreadName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-426845"></a>

## AJAThreadImpl::GetThreadId

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 42 · prototype

```
uint64_t AJAThreadImpl::GetThreadId()
```

Реализация для этой записи пока не установлена.

<a id="sym-426846"></a>

## AJAThreadImpl::ThreadProcStatic

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/linux/threadimpl.h, строка 43 · prototype

```
void * AJAThreadImpl::ThreadProcStatic(void * pThreadImplContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-426847"></a>

## AJALock::AJALock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/lock.h, строка 39 · prototype

```
AJALock::AJALock(const char * pName=NULL)
```

Комментарий исходника

```
Constructor obtains a lockable object from the system.

Specify a name if the lock is to be shared system wide.

@param	pName	Name of a shared lock object.
```

<a id="sym-426848"></a>

## AJALock::~AJALock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/lock.h, строка 40 · prototype

```
AJALock::~AJALock()
```

Реализация для этой записи пока не установлена.

<a id="sym-426849"></a>

## AJALock::Lock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/lock.h, строка 51 · prototype

```
AJAStatus AJALock::Lock(uint32_t timeout=LOCK_TIME_INFINITE)
```

Комментарий исходника

```
Request the lock.

@param[in]						timeout	Request timeout in milliseconds (0xffffffff infinite).
@return		AJA_STATUS_SUCCESS	Object locked
			AJA_STATUS_TIMEOUT	Lock wait timeout
			AJA_STATUS_OPEN		Lock not initialized
			AJA_STATUS_FAIL		Lock failed
```

<a id="sym-426850"></a>

## AJALock::Unlock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/lock.h, строка 59 · prototype

```
AJAStatus AJALock::Unlock()
```

Комментарий исходника

```
Release the lock.

@return		AJA_STATUS_SUCCESS	Lock released
			AJA_STATUS_OPEN		Lock not initialized
```

<a id="sym-426851"></a>

## AJALock::IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/lock.h, строка 65 · function

```
bool AJALock::IsValid(void) const
```

AST · строки 65–72

```
67 Ветка препроцессора — #if defined(AJA_USE_CPLUSPLUS11) && !defined(AJA_BAREMETAL)
68   Возвращает mpMutex != nullptr
69   Ветка препроцессора — #else
70     Возвращает mpImpl != NULL
```

<a id="sym-426852"></a>

## AJALock::AJALock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/lock.h, строка 74 · prototype

```
AJALock::AJALock(const AJALock & inLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-426853"></a>

## AJALock::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/lock.h, строка 75 · prototype

```
AJALock & AJALock::operator =(const AJALock & inLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-426854"></a>

## AJAAutoLock::AJAAutoLock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/lock.h, строка 98 · prototype

```
AJAAutoLock::AJAAutoLock(AJALock * pLock=NULL)
```

Комментарий исходника

```
Constructor waits for lock.

@param[in]	pLock	The required lock.
```

<a id="sym-426855"></a>

## AJAAutoLock::~AJAAutoLock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/lock.h, строка 103 · prototype

```
AJAAutoLock::~AJAAutoLock()
```

Комментарий исходника

```
Destructor releases lock.
```

<a id="sym-426856"></a>

## log_odprintf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 16 · prototype

```
void __cdecl log_odprintf(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-426857"></a>

## AJALog::AJALog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 108 · prototype

```
AJALog::AJALog()
```

Комментарий исходника

```
Singleton initialization of logging service.
```

<a id="sym-426858"></a>

## AJALog::~AJALog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 113 · prototype

```
AJALog::~AJALog()
```

Комментарий исходника

```
Singleton release of logging service.
```

<a id="sym-426859"></a>

## AJARunAverage::AJARunAverage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 139 · function

```
AJARunAverage::AJARunAverage()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-426860"></a>

## AJARunAverage::AJARunAverage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 145 · function

```
AJARunAverage::AJARunAverage(uint64_t sampleSize)
```

Передаёт управление Resize с аргументами sampleSize. Сам вызов записан как отдельная инструкция.

AST · строки 145–146

```
146 Вызывает Resize(sampleSize)
```

<a id="sym-426861"></a>

## AJARunAverage::~AJARunAverage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 147 · function

```
AJARunAverage::~AJARunAverage()
```

AST · строки 147–148

```
148 Пустое тело функции.
```

<a id="sym-426862"></a>

## AJARunAverage::Resize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 150 · prototype

```
void AJARunAverage::Resize(uint64_t sampleSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-426863"></a>

## AJARunAverage::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 151 · prototype

```
void AJARunAverage::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-426864"></a>

## AJARunAverage::Mark

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 153 · prototype

```
void AJARunAverage::Mark(int64_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-426865"></a>

## AJARunAverage::LastValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 154 · prototype

```
int64_t AJARunAverage::LastValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-426866"></a>

## AJARunAverage::MarkAverage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 155 · prototype

```
int64_t AJARunAverage::MarkAverage(int64_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-426867"></a>

## AJARunAverage::Average

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 156 · prototype

```
int64_t AJARunAverage::Average()
```

Реализация для этой записи пока не установлена.

<a id="sym-426868"></a>

## AJARunAverage::Total

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 157 · function

```
uint64_t AJARunAverage::Total()
```

AST · строки 157–157

```
157 Возвращает _samplesTotal
```

<a id="sym-426869"></a>

## AJARunAverage::SampleSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 158 · function

```
uint64_t AJARunAverage::SampleSize()
```

AST · строки 158–158

```
158 Возвращает _sampleSize
```

<a id="sym-426870"></a>

## AJARunTimeAverage::AJARunTimeAverage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 169 · function

```
AJARunTimeAverage::AJARunTimeAverage()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-426871"></a>

## AJARunTimeAverage::AJARunTimeAverage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 173 · prototype

```
AJARunTimeAverage::AJARunTimeAverage(int sampleSize)
```

Вхождение вызова · строки 173–173

```
173 В теле другой функции вызывается AJARunTimeAverage(int sampleSize). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426872"></a>

## AJARunTimeAverage::~AJARunTimeAverage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 174 · function

```
AJARunTimeAverage::~AJARunTimeAverage()
```

AST · строки 174–175

```
175 Пустое тело функции.
```

<a id="sym-426873"></a>

## AJARunTimeAverage::Resize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 177 · prototype

```
void AJARunTimeAverage::Resize(uint64_t sampleSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-426874"></a>

## AJARunTimeAverage::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 178 · prototype

```
void AJARunTimeAverage::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-426875"></a>

## AJARunTimeAverage::ResetTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 179 · prototype

```
void AJARunTimeAverage::ResetTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-426876"></a>

## AJARunTimeAverage::MarkDeltaTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 181 · prototype

```
int64_t AJARunTimeAverage::MarkDeltaTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-426877"></a>

## AJARunTimeAverage::MarkDeltaAverage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 182 · prototype

```
int64_t AJARunTimeAverage::MarkDeltaAverage()
```

Реализация для этой записи пока не установлена.

<a id="sym-426878"></a>

## AJATimeLog::AJATimeLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 193 · prototype

```
AJATimeLog::AJATimeLog()
```

Вхождение вызова · строки 193–193

```
193 В теле другой функции вызывается AJATimeLog(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426879"></a>

## AJATimeLog::AJATimeLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 194 · prototype

```
AJATimeLog::AJATimeLog(const char * tag,int unit=AJA_DebugUnit_Critical)
```

Реализация для этой записи пока не установлена.

<a id="sym-426880"></a>

## AJATimeLog::AJATimeLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 195 · prototype

```
AJATimeLog::AJATimeLog(const std::string & tag,int unit=AJA_DebugUnit_Critical)
```

Реализация для этой записи пока не установлена.

<a id="sym-426881"></a>

## AJATimeLog::~AJATimeLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 196 · prototype

```
AJATimeLog::~AJATimeLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-426882"></a>

## AJATimeLog::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 201 · prototype

```
void AJATimeLog::Reset()
```

Комментарий исходника

```
reset timer.
```

<a id="sym-426883"></a>

## AJATimeLog::PrintReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 206 · prototype

```
void AJATimeLog::PrintReset()
```

Комментарий исходника

```
Print does reset along with print
```

<a id="sym-426884"></a>

## AJATimeLog::PrintResetIf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 207 · function

```
void AJATimeLog::PrintResetIf(bool bEnable=true)
```

AST · строки 207–208

```
208 Если (bEnable)
208   Вызывает PrintReset()
```

<a id="sym-426885"></a>

## AJATimeLog::PrintDelta

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 214 · prototype

```
void AJATimeLog::PrintDelta(bool bReset=true)
```

Комментарий исходника

```
Print tag, appended tag, and delta-time since last reset.
@param[in]	bReset			true if time is reset after print
```

<a id="sym-426886"></a>

## AJATimeLog::PrintDelta

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 215 · prototype

```
void AJATimeLog::PrintDelta(const char * addedTag,bool bReset=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426887"></a>

## AJATimeLog::PrintDelta

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 216 · prototype

```
void AJATimeLog::PrintDelta(uint64_t threashold,const char * addedTag,bool bReset)
```

Реализация для этой записи пока не установлена.

<a id="sym-426888"></a>

## AJATimeLog::PrintDelta

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 218 · function

```
void AJATimeLog::PrintDelta(const std::string & addedTag,bool bReset=true)
```

AST · строки 218–219

```
219 Вызывает PrintDelta(addedTag.c_str(), bReset)
```

<a id="sym-426889"></a>

## AJATimeLog::PrintDeltaIf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 226 · function

```
void AJATimeLog::PrintDeltaIf(bool bEnable,bool bReset=true)
```

AST · строки 226–227

```
227 Если (bEnable)
227   Вызывает PrintDelta(bReset)
```

<a id="sym-426890"></a>

## AJATimeLog::PrintDeltaIf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 228 · function

```
void AJATimeLog::PrintDeltaIf(bool bEnable,const char * addedTag,bool bReset=true)
```

AST · строки 228–229

```
229 Если (bEnable)
229   Вызывает PrintDelta(addedTag, bReset)
```

<a id="sym-426891"></a>

## AJATimeLog::PrintDeltaIf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 230 · function

```
void AJATimeLog::PrintDeltaIf(bool bEnable,const std::string & addedTag,bool bReset=true)
```

AST · строки 230–231

```
231 Вызывает PrintDeltaIf(bEnable, addedTag.c_str(), bReset)
```

<a id="sym-426892"></a>

## AJATimeLog::GetDelta

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 237 · prototype

```
int32_t AJATimeLog::GetDelta(bool bReset=true)
```

Комментарий исходника

```
Get delta-time since last reset.
@param[in]	bReset			true if time is reset after get
```

<a id="sym-426893"></a>

## AJATimeLog::GetLastDelta

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 238 · function

```
int32_t AJATimeLog::GetLastDelta()
```

AST · строки 238–239

```
239 Возвращает (int32_t)_lastDelta
```

<a id="sym-426894"></a>

## AJATimeLog::GetLastDeltaMs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 240 · function

```
int32_t AJATimeLog::GetLastDeltaMs()
```

AST · строки 240–241

```
241 Возвращает (int32_t)(_lastDelta/1000)
```

<a id="sym-426895"></a>

## AJATimeLog::PrintValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 247 · prototype

```
void AJATimeLog::PrintValue(int64_t val)
```

Комментарий исходника

```
Optional print tag, appended tag, and delta-time since last reset.
@param[in]	val				value to print
```

<a id="sym-426896"></a>

## AJATimeLog::PrintValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 248 · prototype

```
void AJATimeLog::PrintValue(int64_t val,const char * addedTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-426897"></a>

## AJATimeLog::PrintValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 249 · function

```
void AJATimeLog::PrintValue(int64_t val,const std::string & addedTag)
```

AST · строки 249–250

```
250 Вызывает PrintValue(val, addedTag.c_str())
```

<a id="sym-426898"></a>

## AJATimeLog::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 252 · prototype

```
void AJATimeLog::Print(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-426899"></a>

## AJATimeLog::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 253 · function

```
void AJATimeLog::Print(const std::string & str)
```

AST · строки 253–254

```
254 Вызывает Print(str.c_str())
```

<a id="sym-426900"></a>

## AJATimeLog::GetUnit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 256 · function

```
int AJATimeLog::GetUnit()
```

AST · строки 256–257

```
257 Возвращает _unit
```

<a id="sym-426901"></a>

## AJATimeLog::SetUnit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 258 · function

```
void AJATimeLog::SetUnit(int unit)
```

Выполняет присваивание _unit из unit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–259

```
259 Записывает в _unit значение unit
```

<a id="sym-426902"></a>

## AJATimeLog::GetTag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 261 · function

```
std::string AJATimeLog::GetTag()
```

AST · строки 261–262

```
262 Возвращает _tag
```

<a id="sym-426903"></a>

## AJATimeLog::SetTag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/log.h, строка 263 · function

```
void AJATimeLog::SetTag(const char * tag)
```

Выполняет присваивание _tag из tag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–264

```
264 Записывает в _tag значение tag
```

<a id="sym-426904"></a>

## AJAEventImpl::AJAEventImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 20 · prototype

```
AJAEventImpl::AJAEventImpl(bool manualReset,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-426905"></a>

## AJAEventImpl::~AJAEventImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 21 · prototype

```
AJAEventImpl::~AJAEventImpl(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426906"></a>

## AJAEventImpl::Signal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 23 · prototype

```
AJAStatus AJAEventImpl::Signal(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426907"></a>

## AJAEventImpl::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 24 · prototype

```
AJAStatus AJAEventImpl::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426908"></a>

## AJAEventImpl::SetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 26 · prototype

```
AJAStatus AJAEventImpl::SetState(bool signaled=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426909"></a>

## AJAEventImpl::GetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 27 · prototype

```
AJAStatus AJAEventImpl::GetState(bool * pSignaled)
```

Реализация для этой записи пока не установлена.

<a id="sym-426910"></a>

## AJAEventImpl::SetManualReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 29 · prototype

```
AJAStatus AJAEventImpl::SetManualReset(bool manualReset)
```

Реализация для этой записи пока не установлена.

<a id="sym-426911"></a>

## AJAEventImpl::GetManualReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 30 · prototype

```
AJAStatus AJAEventImpl::GetManualReset(bool * pManualReset)
```

Реализация для этой записи пока не установлена.

<a id="sym-426912"></a>

## AJAEventImpl::WaitForSignal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 32 · prototype

```
AJAStatus AJAEventImpl::WaitForSignal(uint32_t timeout=0xffffffff)
```

Реализация для этой записи пока не установлена.

<a id="sym-426913"></a>

## AJAEventImpl::GetEventObject

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/eventimpl.h, строка 34 · prototype

```
AJAStatus AJAEventImpl::GetEventObject(uint64_t * pEventObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-426914"></a>

## AJASystemInfoImpl::AJASystemInfoImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/infoimpl.h, строка 18 · prototype

```
AJASystemInfoImpl::AJASystemInfoImpl(int units)
```

Реализация для этой записи пока не установлена.

<a id="sym-426915"></a>

## AJASystemInfoImpl::~AJASystemInfoImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/infoimpl.h, строка 19 · prototype

```
AJASystemInfoImpl::~AJASystemInfoImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426916"></a>

## AJASystemInfoImpl::Rescan

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/infoimpl.h, строка 21 · prototype

```
AJAStatus AJASystemInfoImpl::Rescan(AJASystemInfoSections sections)
```

Реализация для этой записи пока не установлена.

<a id="sym-426917"></a>

## AJALockImpl::AJALockImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/lockimpl.h, строка 20 · prototype

```
AJALockImpl::AJALockImpl(const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-426918"></a>

## AJALockImpl::~AJALockImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/lockimpl.h, строка 21 · prototype

```
AJALockImpl::~AJALockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426919"></a>

## AJALockImpl::Lock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/lockimpl.h, строка 23 · prototype

```
AJAStatus AJALockImpl::Lock(uint32_t uTimeout=0xffffffff)
```

Реализация для этой записи пока не установлена.

<a id="sym-426920"></a>

## AJALockImpl::Unlock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/lockimpl.h, строка 24 · prototype

```
AJAStatus AJALockImpl::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-426921"></a>

## AJAProcessImpl::AJAProcessImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/processimpl.h, строка 20 · prototype

```
AJAProcessImpl::AJAProcessImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426922"></a>

## AJAProcessImpl::~AJAProcessImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/processimpl.h, строка 21 · prototype

```
AJAProcessImpl::~AJAProcessImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426923"></a>

## AJAProcessImpl::GetPid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/processimpl.h, строка 23 · prototype

```
uint64_t AJAProcessImpl::GetPid()
```

Реализация для этой записи пока не установлена.

<a id="sym-426924"></a>

## AJAProcessImpl::IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/processimpl.h, строка 24 · prototype

```
bool AJAProcessImpl::IsValid(uint64_t pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-426925"></a>

## AJAProcessImpl::Activate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/processimpl.h, строка 26 · prototype

```
bool AJAProcessImpl::Activate(const char * pWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-426926"></a>

## AJAProcessImpl::Activate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/processimpl.h, строка 27 · prototype

```
bool AJAProcessImpl::Activate(uint64_t handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-426927"></a>

## clock_gettime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/pthreadsextra.h, строка 38 · prototype

```
int clock_gettime(clockid_t clk_id,struct timespec * tp)
```

Комментарий исходника

```
ignore the clockid_t in this implementation
```

<a id="sym-426928"></a>

## pthread_mutex_timedlock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/pthreadsextra.h, строка 39 · prototype

```
int pthread_mutex_timedlock(pthread_mutex_t * __restrict mutex,const struct timespec * __restrict abs_timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-426929"></a>

## gettid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/pthreadsextra.h, строка 40 · prototype

```
pid_t gettid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426930"></a>

## AJAThreadImpl::AJAThreadImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 22 · prototype

```
AJAThreadImpl::AJAThreadImpl(AJAThread * pThreadContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-426931"></a>

## AJAThreadImpl::~AJAThreadImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 23 · prototype

```
AJAThreadImpl::~AJAThreadImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426932"></a>

## AJAThreadImpl::Start

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 25 · prototype

```
AJAStatus AJAThreadImpl::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-426933"></a>

## AJAThreadImpl::Stop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 26 · prototype

```
AJAStatus AJAThreadImpl::Stop(uint32_t timeout=0xffffffff)
```

Реализация для этой записи пока не установлена.

<a id="sym-426934"></a>

## AJAThreadImpl::Kill

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 28 · prototype

```
AJAStatus AJAThreadImpl::Kill(uint32_t exitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-426935"></a>

## AJAThreadImpl::Active

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 30 · prototype

```
bool AJAThreadImpl::Active()
```

Реализация для этой записи пока не установлена.

<a id="sym-426936"></a>

## AJAThreadImpl::IsCurrentThread

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 31 · prototype

```
bool AJAThreadImpl::IsCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-426937"></a>

## AJAThreadImpl::SetPriority

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 33 · prototype

```
AJAStatus AJAThreadImpl::SetPriority(AJAThreadPriority threadPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-426938"></a>

## AJAThreadImpl::GetPriority

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 34 · prototype

```
AJAStatus AJAThreadImpl::GetPriority(AJAThreadPriority * pThreadPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-426939"></a>

## AJAThreadImpl::SetRealTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 36 · prototype

```
AJAStatus AJAThreadImpl::SetRealTime(AJAThreadRealTimePolicy policy,int priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-426940"></a>

## AJAThreadImpl::Attach

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 38 · prototype

```
AJAStatus AJAThreadImpl::Attach(AJAThreadFunction * pThreadFunction,void * pUserContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-426941"></a>

## AJAThreadImpl::GetThreadId

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 40 · prototype

```
uint64_t AJAThreadImpl::GetThreadId()
```

Реализация для этой записи пока не установлена.

<a id="sym-426942"></a>

## AJAThreadImpl::ThreadProcStatic

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 41 · prototype

```
void * AJAThreadImpl::ThreadProcStatic(void * pThreadImplContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-426943"></a>

## AJAThreadImpl::SetThreadName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/mac/threadimpl.h, строка 42 · prototype

```
AJAStatus AJAThreadImpl::SetThreadName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-426944"></a>

## aja::make_unique

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/make_unique_shim.h, строка 10 · function

```
std::unique_ptr<T> aja::make_unique(Args &&...args)
```

AST · строки 10–13

```
12 Возвращает std::unique_ptr<T>(new T(std::forward<Args>(args)...))
```

<a id="sym-426945"></a>

## AJAMemory::AJAMemory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/memory.h, строка 21 · prototype

```
AJAMemory::AJAMemory()
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается AJAMemory(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426946"></a>

## AJAMemory::~AJAMemory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/memory.h, строка 22 · prototype

```
AJAMemory::~AJAMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-426947"></a>

## AJAMemory::Allocate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/memory.h, строка 30 · prototype

```
void * AJAMemory::Allocate(size_t size)
```

Комментарий исходника

```
Allocate memory with no specific alignment requirements.

@param[in]	size	Bytes of memory to allocate.
@return				Address of allocated memory.  NULL if allocation fails.
```

<a id="sym-426948"></a>

## AJAMemory::Free

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/memory.h, строка 37 · prototype

```
void AJAMemory::Free(void * pMemory)
```

Комментарий исходника

```
Free memory allocated using Allocate().

@param[in]	pMemory		Address of memory to free.
```

<a id="sym-426949"></a>

## AJAMemory::AllocateAligned

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/memory.h, строка 46 · prototype

```
void * AJAMemory::AllocateAligned(size_t size,size_t alignment)
```

Комментарий исходника

```
Allocate memory aligned to alignment bytes.

@param[in]	size		Bytes of memory to allocate.
@param[in]	alignment	Alignment of allocated memory in bytes.
@return					Address of allocated memory.  NULL if allocation fails.
```

<a id="sym-426950"></a>

## AJAMemory::FreeAligned

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/memory.h, строка 53 · prototype

```
void AJAMemory::FreeAligned(void * pMemory)
```

Комментарий исходника

```
Free memory allocated using AllocateAligned().

@param[in]	pMemory		Address of memory to free.
```

<a id="sym-426951"></a>

## AJAMemory::AllocateShared

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/memory.h, строка 66 · prototype

```
void * AJAMemory::AllocateShared(size_t * size,const char * pShareName,bool global=true)
```

Комментарий исходника

```
Allocate memory aligned to alignment bytes.

Allocates a named system wide memory region.  If the named memory already exists that memory is
returned and size is updated to reflect the preallocated size.

@param[in,out]	size		Bytes of memory to allocate.
@param[in]		pShareName	Name of system wide memory to allocate.
@param[in]		global		If true, shared memory region will be accessible across user accounts (Windows-only).
@return						Address of allocated memory.  NULL if allocation fails.
```

<a id="sym-426952"></a>

## AJAMemory::FreeShared

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/memory.h, строка 73 · prototype

```
void AJAMemory::FreeShared(void * pMemory)
```

Комментарий исходника

```
Free memory allocated using AllocateShared().

@param[in]	pMemory		Address of memory to free.
```

<a id="sym-426953"></a>

## AJAProcess::AJAProcess

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/process.h, строка 23 · prototype

```
AJAProcess::AJAProcess()
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается AJAProcess(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426954"></a>

## AJAProcess::~AJAProcess

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/process.h, строка 24 · prototype

```
AJAProcess::~AJAProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-426955"></a>

## AJAProcess::GetPid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/process.h, строка 31 · prototype

```
uint64_t AJAProcess::GetPid()
```

Комментарий исходника

```
Get the Process ID of the current running process

@return					The process ID of the current process, expressed as a 64 bit unsigned integer
```

<a id="sym-426956"></a>

## AJAProcess::IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/process.h, строка 40 · prototype

```
bool AJAProcess::IsValid(uint64_t pid)
```

Комментарий исходника

```
Determine whether the given pid represents a currently running, valid process.

@param[in]	pid			The process ID of the process in question.

@return					true if the given process is valid, otherwise false.
```

<a id="sym-426957"></a>

## AJAProcess::Activate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/process.h, строка 49 · prototype

```
bool AJAProcess::Activate(uint64_t handle)
```

Комментарий исходника

```
Activate the main window associated with the given handle.

@param[in]	handle		An OS-dependent window handle (HWND on Windows)

@return					true if the given window was activated, false if it couln't be found.
```

<a id="sym-426958"></a>

## AJAProcess::Activate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/process.h, строка 60 · prototype

```
bool AJAProcess::Activate(const char * pWindow)
```

Комментарий исходника

```
Activate the main window associated with the given handle, alternate form.

@param[in]	pWindow		NULL terminated character string representing the window caption.
						Pass * at the front to find having the tail of their titles matching, 
						i.e. "* - AJA ControlPanel"

@return					true if the given window was activated, false if it couln't be found.
```

<a id="sym-426959"></a>

## aja::write_registry_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/system.h, строка 28 · prototype

```
AJA_EXPORT bool aja::write_registry_string(HKEY hkey,std::string key_path,std::string key,std::string value)
```

Реализация для этой записи пока не установлена.

<a id="sym-426960"></a>

## aja::write_registry_dword

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/system.h, строка 30 · prototype

```
AJA_EXPORT bool aja::write_registry_dword(HKEY hkey,std::string key_path,std::string key,DWORD value)
```

Реализация для этой записи пока не установлена.

<a id="sym-426961"></a>

## aja::read_registry_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/system.h, строка 32 · prototype

```
AJA_EXPORT std::string aja::read_registry_string(HKEY hkey,std::string key_path,std::string key)
```

Реализация для этой записи пока не установлена.

<a id="sym-426962"></a>

## aja::read_registry_dword

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/system.h, строка 34 · prototype

```
AJA_EXPORT DWORD aja::read_registry_dword(HKEY hkey,std::string key_path,std::string key)
```

Реализация для этой записи пока не установлена.

<a id="sym-426963"></a>

## aja::reveal_file_in_file_manager

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/system.h, строка 52 · prototype

```
AJA_EXPORT int aja::reveal_file_in_file_manager(const std::string & filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-426964"></a>

## AJATime::GetSystemTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 39 · prototype

```
int64_t AJATime::GetSystemTime(void)
```

Комментарий исходника

```
@brief		Returns the current value of the host system's low-resolution clock, in milliseconds.
@return		The current value of the host system's low-resolution clock, in milliseconds.
```

<a id="sym-426965"></a>

## AJATime::GetSystemCounter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 45 · prototype

```
int64_t AJATime::GetSystemCounter(void)
```

Комментарий исходника

```
@brief		Returns the current value of the host system's high-resolution time counter.
@return		The current value of the host system's high-resolution time counter.
```

<a id="sym-426966"></a>

## AJATime::GetSystemFrequency

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 51 · prototype

```
int64_t AJATime::GetSystemFrequency(void)
```

Комментарий исходника

```
@brief		Returns the frequency of the host system's high-resolution time counter.
@return		The high resolution counter frequency in ticks per second.
```

<a id="sym-426967"></a>

## AJATime::GetSystemSeconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 57 · prototype

```
double AJATime::GetSystemSeconds(void)
```

Комментарий исходника

```
@brief		Returns the current value of the host's high-resolution clock, in seconds.
@return		Current value of the host's clock, in seconds, based on GetSystemCounter() and GetSystemFrequency().
```

<a id="sym-426968"></a>

## AJATime::GetSystemMilliseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 63 · prototype

```
uint64_t AJATime::GetSystemMilliseconds(void)
```

Комментарий исходника

```
@brief		Returns the current value of the host's high-resolution clock, in milliseconds.
@return		Current value of the host's clock, in milliseconds, based on GetSystemCounter() and GetSystemFrequency().
```

<a id="sym-426969"></a>

## AJATime::GetSystemMicroseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 69 · prototype

```
uint64_t AJATime::GetSystemMicroseconds(void)
```

Комментарий исходника

```
@brief		Returns the current value of the host's high-resolution clock, in microseconds.
@return		Current value of the host's clock, in microseconds, based on GetSystemCounter() and GetSystemFrequency().
```

<a id="sym-426970"></a>

## AJATime::GetSystemNanoseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 75 · prototype

```
uint64_t AJATime::GetSystemNanoseconds(void)
```

Комментарий исходника

```
@brief		Returns the current value of the host's high-resolution clock, in nanoseconds.
@return		Current value of the host's clock, in nanoseconds, based on GetSystemCounter() and GetSystemFrequency().
```

<a id="sym-426971"></a>

## AJATime::Sleep

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 81 · prototype

```
void AJATime::Sleep(const int32_t inMilliseconds)
```

Комментарий исходника

```
@brief		Suspends execution of the current thread for a given number of milliseconds.
@param		inMilliseconds		Specifies the sleep time, in milliseconds.
```

<a id="sym-426972"></a>

## AJATime::SleepInMicroseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 87 · prototype

```
void AJATime::SleepInMicroseconds(const int32_t inMicroseconds)
```

Комментарий исходника

```
@brief		Suspends execution of the current thread for a given number of microseconds.
@param		inMicroseconds		Time to sleep (microseconds).
```

<a id="sym-426973"></a>

## AJATime::SleepInNanoseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 93 · prototype

```
void AJATime::SleepInNanoseconds(const uint64_t inNanoseconds)
```

Комментарий исходника

```
@brief		Suspends execution of the current thread for a given number of nanoseconds.
@param		inNanoseconds		Time to sleep (nanoseconds).
```

<a id="sym-426974"></a>

## AJATime::CollectSleepStats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 96 · prototype

```
bool AJATime::CollectSleepStats(const bool inEnable=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426975"></a>

## AJATime::GetSleepStats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/systemtime.h, строка 97 · prototype

```
std::string AJATime::GetSleepStats(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-426976"></a>

## AJAThread::AJAThread

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 73 · prototype

```
AJAThread::AJAThread()
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается AJAThread(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426977"></a>

## AJAThread::~AJAThread

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 74 · prototype

```
AJAThread::~AJAThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-426978"></a>

## AJAThread::Start

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 83 · prototype

```
AJAStatus AJAThread::Start()
```

Комментарий исходника

```
Start the thread.

@return		AJA_STATUS_SUCCESS	Thread started
			AJA_STATUS_FAIL		Thread start failed
```

<a id="sym-426979"></a>

## AJAThread::Stop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 94 · prototype

```
AJAStatus AJAThread::Stop(uint32_t timeout=0xffffffff)
```

Реализация для этой записи пока не установлена.

<a id="sym-426980"></a>

## AJAThread::Kill

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 102 · prototype

```
AJAStatus AJAThread::Kill(uint32_t exitCode)
```

Комментарий исходника

```
Kill the thread.

@return		AJA_STATUS_SUCCESS	Thread killed
			AJA_STATUS_FAIL		Thread could not be killed
```

<a id="sym-426981"></a>

## AJAThread::Active

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 110 · prototype

```
bool AJAThread::Active()
```

Комментарий исходника

```
Is the thread active.

@return		true	Thread active
			false	Thread inactive
```

<a id="sym-426982"></a>

## AJAThread::IsCurrentThread

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 118 · prototype

```
bool AJAThread::IsCurrentThread()
```

Комментарий исходника

```
Is this the current running thread.

@return		true	Thread current
			false	Thread not current
```

<a id="sym-426983"></a>

## AJAThread::SetPriority

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 128 · prototype

```
AJAStatus AJAThread::SetPriority(AJAThreadPriority priority)
```

Комментарий исходника

```
Set the thread priority.

@param[in]	priority	New thread priority.
@return		AJA_STATUS_SUCCESS		Thread priority set
			AJA_STATUS_RANGE		Unknown priority
			AJA_STATUS_FAIL			Priority not set
```

<a id="sym-426984"></a>

## AJAThread::GetPriority

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 136 · prototype

```
AJAStatus AJAThread::GetPriority(AJAThreadPriority * pPriority)
```

Комментарий исходника

```
Get the thread priority.

@return		AJA_STATUS_SUCCESS		Priority returned
			AJA_STATUS_NULL			PPriority is null
```

<a id="sym-426985"></a>

## AJAThread::SetRealTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 147 · prototype

```
AJAStatus AJAThread::SetRealTime(AJAThreadRealTimePolicy policy,int priority)
```

Комментарий исходника

```
Set the thread to be realtime.

@param[in]	policy					Thread realtime policy
@param[in]	priority				Realtime priority
@return		AJA_STATUS_SUCCESS		Thread priority set
			AJA_STATUS_RANGE		Unknown priority
			AJA_STATUS_FAIL			Priority not set
```

<a id="sym-426986"></a>

## AJAThread::ThreadRun

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 159 · prototype

```
AJAStatus AJAThread::ThreadRun()
```

Комментарий исходника

```
Controlling function for the new thread.

This function calls ThreadInit() once then continuously call ThreadLoop until Terminate() is
true or ThreadLoop() returns false.	 ThreadFlush() is called last.	Override this function
for complete control of the thread.

@return		AJA_STATUS_SUCCESS	No thread errors
			AJA_STATUS_FAIL		ThreadInit or ThreadFlush returned failure.
```

<a id="sym-426987"></a>

## AJAThread::ThreadInit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 169 · prototype

```
AJAStatus AJAThread::ThreadInit()
```

Комментарий исходника

```
Initialize the thread resources.

Override this function to initialize thread resources before executing the inner loop.

@return		AJA_STATUS_SUCCESS	Initialize successful
			AJA_STATUS_FAIL		Initialize failed
```

<a id="sym-426988"></a>

## AJAThread::ThreadLoop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 179 · prototype

```
bool AJAThread::ThreadLoop()
```

Комментарий исходника

```
The thread inner loop.

Override this function to repeat a task while the thread is active.

@return		true	Loop continues
			false	Loop stops
```

<a id="sym-426989"></a>

## AJAThread::ThreadFlush

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 189 · prototype

```
AJAStatus AJAThread::ThreadFlush()
```

Комментарий исходника

```
Flush the thread resources.

Override this function to cleanup before the thread exits.

@return		AJA_STATUS_SUCCESS	Thread flush successful
			AJA_STATUS_FAIL		Thread flush failed
```

<a id="sym-426990"></a>

## AJAThread::Terminate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 199 · prototype

```
bool AJAThread::Terminate()
```

Комментарий исходника

```
The thread must terminate.

Threads call this function to determine when to stop.

@return		true	Thread stop requested
			false	Thread can continue
```

<a id="sym-426991"></a>

## AJAThread::Attach

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 211 · prototype

```
AJAStatus AJAThread::Attach(AJAThreadFunction * pThreadFunction,void * pUserContext)
```

Комментарий исходника

```
Attach an external thread function.

The external function is called when the thread starts and returns when Terminate() is true
or the task is complete.

@param[in]	pThreadFunction		External thread entry point
@param[in]	pUserContext		Context passed to external thread function.
return		AJA_STATUS_SUCCESS	External function attached
```

<a id="sym-426992"></a>

## AJAThread::SetThreadName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 221 · prototype

```
AJAStatus AJAThread::SetThreadName(const char * name)
```

Комментарий исходника

```
Sets the thread name

NOTE: This call must be made from within the thread.

@param[in]	name			Name to assign to the thread
```

<a id="sym-426993"></a>

## AJAThread::GetThreadId

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/thread.h, строка 228 · prototype

```
uint64_t AJAThread::GetThreadId()
```

Комментарий исходника

```
Get the Thread Id of the current running thread

@return The thread Id of the current thread, expressed as a 64 bit unsigned integer
```

<a id="sym-426994"></a>

## AJAEventImpl::AJAEventImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/windows/eventimpl.h, строка 20 · prototype

```
AJAEventImpl::AJAEventImpl(bool manualReset,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-426995"></a>

## AJAEventImpl::~AJAEventImpl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/windows/eventimpl.h, строка 21 · prototype

```
AJAEventImpl::~AJAEventImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-426996"></a>

## AJAEventImpl::Signal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/windows/eventimpl.h, строка 23 · prototype

```
AJAStatus AJAEventImpl::Signal()
```

Реализация для этой записи пока не установлена.

<a id="sym-426997"></a>

## AJAEventImpl::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/windows/eventimpl.h, строка 24 · prototype

```
AJAStatus AJAEventImpl::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-426998"></a>

## AJAEventImpl::SetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/windows/eventimpl.h, строка 26 · prototype

```
AJAStatus AJAEventImpl::SetState(bool signaled=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-426999"></a>

## AJAEventImpl::GetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/windows/eventimpl.h, строка 27 · prototype

```
AJAStatus AJAEventImpl::GetState(bool * pSignaled)
```

Реализация для этой записи пока не установлена.

<a id="sym-427000"></a>

## AJAEventImpl::SetManualReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/system/windows/eventimpl.h, строка 29 · prototype

```
AJAStatus AJAEventImpl::SetManualReset(bool manualReset)
```

Реализация для этой записи пока не установлена.

