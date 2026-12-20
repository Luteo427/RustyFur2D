# Записи 425001–426000

[По модулям](README.md) · [Предыдущий том](symbols-0425.md) · [Следующий том](symbols-0427.md)

<a id="sym-425001"></a>

## AJAAncDataLoc::IsHanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 325 · function

```
bool AJAAncDataLoc::IsHanc(void) const
```

AST · строки 325–325

```
325 Возвращает GetDataSpace() == AJAAncDataSpace_HANC
```

<a id="sym-425002"></a>

## AJAAncDataLoc::GetLineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 327 · function

```
uint16_t AJAAncDataLoc::GetLineNumber(void) const
```

AST · строки 327–327

```
327 Возвращает mLineNum
```

<a id="sym-425003"></a>

## AJAAncDataLoc::GetHorizontalOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 339 · function

```
uint16_t AJAAncDataLoc::GetHorizontalOffset(void) const
```

AST · строки 339–339

```
339 Возвращает mHorizOffset & 0x0FFF
```

<a id="sym-425004"></a>

## AJAAncDataLoc::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 347 · prototype

```
std::ostream & AJAAncDataLoc::Print(std::ostream & ostrm,const bool inCompact=true) const
```

Комментарий исходника

```
@brief		Writes a human-readable rendition of me into the given output stream.
@param		ostrm		Specifies the output stream.
@param[in]	inCompact	Specify 'true' for compact output;  otherwise 'false' for more detail.
@return		The given output stream.
```

<a id="sym-425005"></a>

## AJAAncDataLoc::SetDataLink

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 354 · function

```
AJAAncDataLoc & AJAAncDataLoc::SetDataLink(const AJAAncDataLink inLink)
```

Границы Ctags · строки 354–354

```
354 Записывает в mLink значение inLink
354 Возвращает *this
```

<a id="sym-425006"></a>

## AJAAncDataLoc::SetDataStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 361 · function

```
AJAAncDataLoc & AJAAncDataLoc::SetDataStream(const AJAAncDataStream inStream)
```

Границы Ctags · строки 361–361

```
361 Записывает в mStream значение inStream
361 Возвращает *this
```

<a id="sym-425007"></a>

## AJAAncDataLoc::SetDataChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 368 · function

```
AJAAncDataLoc & AJAAncDataLoc::SetDataChannel(const AJAAncDataChannel inChannel)
```

Границы Ctags · строки 368–368

```
368 Записывает в mChannel значение inChannel
368 Возвращает *this
```

<a id="sym-425008"></a>

## AJAAncDataLoc::SetDataVideoStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 370 · function

```
AJAAncDataLoc & AJAAncDataLoc::SetDataVideoStream(const AJAAncDataChannel inChannel)
```

Возвращает результат SetDataChannel с аргументами inChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 370–370

```
370 Возвращает SetDataChannel(inChannel)
```

<a id="sym-425009"></a>

## AJAAncDataLoc::SetDataSpace

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 378 · function

```
AJAAncDataLoc & AJAAncDataLoc::SetDataSpace(const AJAAncDataSpace inSpace)
```

Границы Ctags · строки 378–385

```
380 Если (IS_VANC_AJAAncDataSpace(inSpace))
381   Записывает в mHorizOffset значение AJAAncDataHorizOffset_AnyVanc
382 Иначе
382   Если (IS_HANC_AJAAncDataSpace(inSpace))
383     Записывает в mHorizOffset значение AJAAncDataHorizOffset_AnyHanc
384 Возвращает *this
```

<a id="sym-425010"></a>

## AJAAncDataLoc::SetLineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 393 · function

```
AJAAncDataLoc & AJAAncDataLoc::SetLineNumber(const uint16_t inLineNum)
```

Границы Ctags · строки 393–393

```
393 Записывает в mLineNum значение inLineNum
393 Возвращает *this
```

<a id="sym-425011"></a>

## AJAAncDataLoc::SetHorizontalOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 408 · function

```
AJAAncDataLoc & AJAAncDataLoc::SetHorizontalOffset(uint16_t inHOffset)
```

Границы Ctags · строки 408–419

```
409 Обновляет inHOffset операцией &= с 0x0FFF
410 Если (inHOffset == AJAAncDataHorizOffset_AnyVanc)
411   Записывает в mHorizOffset значение inHOffset
412 Иначе
412   Если (inHOffset == AJAAncDataHorizOffset_AnyHanc)
413     Записывает в mHorizOffset значение inHOffset
414   Иначе
414     Если (inHOffset == AJAAncDataHorizOffset_Anywhere)
415       Записывает в mHorizOffset значение inHOffset
416     Иначе
417       Записывает в mHorizOffset значение inHOffset
418 Возвращает *this
```

<a id="sym-425012"></a>

## AJAAncDataLoc::OrdinalValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 431 · function

```
uint64_t AJAAncDataLoc::OrdinalValue(void) const
```

AST · строки 431–440

```
433 Объявляет — const uint64_t hOffset (mHorizOffset == AJAAncDataHorizOffset_AnyVanc || mHorizOffset == AJAAncDataHorizOffset_Anywhere ? 0 : mHorizOffset);
434 Возвращает ((uint64_t(mLineNum) << 27) // LLLLLLLLLLLL | (uint64_t(GetDataSpace()) << 24) // SSS | (hOffset << 12) // HHHHHHHHHHHH | (uint64_t(mChannel) << 9) // CCC | (uint64_t(mStream) << 2) // DDDDDDD | uint64_t(mLink))
```

<a id="sym-425013"></a>

## AJAAncDataLocToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 459 · prototype

```
AJAExport std::string AJAAncDataLocToString(const AJAAncDataLoc & inValue,const bool inCompact=true)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given AJAAncDataLoc value (or empty if invalid).
@param[in]	inValue		Specifies the AJAAncDataLoc to be converted.
@param[in]	inCompact	If true (the default), returns the compact representation;  otherwise use the longer symbolic format.
```

<a id="sym-425014"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 467 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const AJAAncDataLoc & inData)
```

Комментарий исходника

```
@brief	Writes a human-readable rendition of the given AJAAncDataLoc into the given output stream.
@param		inOutStream		Specifies the output stream to be written.
@param[in]	inData			Specifies the AJAAncDataLoc to be rendered into the output stream.
@return		A non-constant reference to the specified output stream.
```

<a id="sym-425015"></a>

## AJAAncDataCodingToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 489 · prototype

```
AJAExport const std::string & AJAAncDataCodingToString(const AJAAncDataCoding inValue,const bool inCompact=true)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given AJAAncDataCoding value (or empty if invalid).
@param[in]	inValue		Specifies the AJAAncDataCoding to be converted.
@param[in]	inCompact	If true (the default), returns the compact representation;  otherwise use the longer symbolic format.
```

<a id="sym-425016"></a>

## AJAAncBufferFormatToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 516 · prototype

```
AJAExport const std::string & AJAAncBufferFormatToString(const AJAAncBufferFormat inValue,const bool inCompact=true)
```

Комментарий исходника

```
@return		A string containing a human-readable representation of the given AJAAncBufferFormat value (or empty if invalid).
@param[in]	inValue		Specifies the AJAAncBufferFormat to be converted.
@param[in]	inCompact	If true (the default), returns the compact representation;  otherwise use the longer symbolic format.
```

<a id="sym-425017"></a>

## AJAAncillaryData::AJAAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 560 · prototype

```
AJAAncillaryData::AJAAncillaryData()
```

Вхождение вызова · строки 560–560

```
560 В теле другой функции вызывается AJAAncillaryData (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425018"></a>

## AJAAncillaryData::AJAAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 566 · prototype

```
AJAAncillaryData::AJAAncillaryData(const AJAAncillaryData & inClone)
```

Комментарий исходника

```
@brief	My copy constructor (from reference).
@param[in]	inClone	The AJAAncillaryData object to be cloned.
```

<a id="sym-425019"></a>

## AJAAncillaryData::AJAAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 572 · prototype

```
AJAAncillaryData::AJAAncillaryData(const AJAAncillaryData * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor (from pointer).
@param[in]	pInClone	A valid pointer to the AJAAncillaryData object to be cloned.
```

<a id="sym-425020"></a>

## AJAAncillaryData::~AJAAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 574 · prototype

```
AJAAncillaryData::~AJAAncillaryData()
```

Реализация для этой записи пока не установлена.

<a id="sym-425021"></a>

## AJAAncillaryData::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 575 · prototype

```
void AJAAncillaryData::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425022"></a>

## AJAAncillaryData::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 576 · prototype

```
AJAAncillaryData * AJAAncillaryData::Clone(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425023"></a>

## AJAAncillaryData::GetDID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 585 · function

```
uint8_t AJAAncillaryData::GetDID(void) const
```

AST · строки 585–585

```
585 Возвращает m_DID
```

<a id="sym-425024"></a>

## AJAAncillaryData::GetSID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 586 · function

```
uint8_t AJAAncillaryData::GetSID(void) const
```

AST · строки 586–586

```
586 Возвращает m_SID
```

<a id="sym-425025"></a>

## AJAAncillaryData::GetDC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 587 · function

```
uint32_t AJAAncillaryData::GetDC(void) const
```

AST · строки 587–587

```
587 Возвращает uint32_t(m_payload.size())
```

<a id="sym-425026"></a>

## AJAAncillaryData::GetDIDSIDPair

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 588 · function

```
AJAAncDIDSIDPair AJAAncillaryData::GetDIDSIDPair(void) const
```

AST · строки 588–588

```
588 Возвращает AJAAncDIDSIDPair(GetDID(),GetSID())
```

<a id="sym-425027"></a>

## AJAAncillaryData::GetDIDSID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 589 · function

```
AJAAncPktDIDSID AJAAncillaryData::GetDIDSID(void) const
```

AST · строки 589–589

```
589 Возвращает ToAJAAncPktDIDSID(GetDID(),GetSID())
```

<a id="sym-425028"></a>

## AJAAncillaryData::GetPayloadByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 590 · function

```
size_t AJAAncillaryData::GetPayloadByteCount(void) const
```

AST · строки 590–590

```
590 Возвращает size_t(GetDC())
```

<a id="sym-425029"></a>

## AJAAncillaryData::GetAncillaryDataType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 591 · function

```
AJAAncDataType AJAAncillaryData::GetAncillaryDataType(void) const
```

AST · строки 591–591

```
591 Возвращает m_ancType
```

<a id="sym-425030"></a>

## AJAAncillaryData::GetFrameID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 592 · function

```
uint32_t AJAAncillaryData::GetFrameID(void) const
```

AST · строки 592–592

```
592 Возвращает m_frameID
```

<a id="sym-425031"></a>

## AJAAncillaryData::GetDataLocation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 594 · function

```
const AJAAncDataLoc & AJAAncillaryData::GetDataLocation(void) const
```

Границы Ctags · строки 594–594

```
594 Возвращает m_location
```

<a id="sym-425032"></a>

## AJAAncillaryData::GetDataLocation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 595 · function

```
AJAAncDataLoc & AJAAncillaryData::GetDataLocation(void)
```

Границы Ctags · строки 595–595

```
595 Возвращает m_location
```

<a id="sym-425033"></a>

## AJAAncillaryData::GetDataCoding

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 596 · function

```
AJAAncDataCoding AJAAncillaryData::GetDataCoding(void) const
```

AST · строки 596–596

```
596 Возвращает m_coding
```

<a id="sym-425034"></a>

## AJAAncillaryData::GetBufferFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 597 · function

```
AJAAncBufferFormat AJAAncillaryData::GetBufferFormat(void) const
```

AST · строки 597–597

```
597 Возвращает m_bufferFmt
```

<a id="sym-425035"></a>

## AJAAncillaryData::GetChecksum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 598 · function

```
uint8_t AJAAncillaryData::GetChecksum(void) const
```

AST · строки 598–598

```
598 Возвращает m_checksum
```

<a id="sym-425036"></a>

## AJAAncillaryData::GetLocationVideoLink

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 600 · function

```
AJAAncDataLink AJAAncillaryData::GetLocationVideoLink(void) const
```

AST · строки 600–600

```
600 Возвращает GetDataLocation().GetDataLink()
```

<a id="sym-425037"></a>

## AJAAncillaryData::GetLocationDataStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 601 · function

```
AJAAncDataStream AJAAncillaryData::GetLocationDataStream(void) const
```

AST · строки 601–601

```
601 Возвращает GetDataLocation().GetDataStream()
```

<a id="sym-425038"></a>

## AJAAncillaryData::GetLocationDataChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 602 · function

```
AJAAncDataChannel AJAAncillaryData::GetLocationDataChannel(void) const
```

AST · строки 602–602

```
602 Возвращает GetDataLocation().GetDataChannel()
```

<a id="sym-425039"></a>

## AJAAncillaryData::GetLocationVideoSpace

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 603 · function

```
AJAAncDataSpace AJAAncillaryData::GetLocationVideoSpace(void) const
```

AST · строки 603–603

```
603 Возвращает GetDataLocation().GetDataSpace()
```

<a id="sym-425040"></a>

## AJAAncillaryData::GetLocationLineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 604 · function

```
uint16_t AJAAncillaryData::GetLocationLineNumber(void) const
```

AST · строки 604–604

```
604 Возвращает GetDataLocation().GetLineNumber()
```

<a id="sym-425041"></a>

## AJAAncillaryData::GetLocationHorizOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 605 · function

```
uint16_t AJAAncillaryData::GetLocationHorizOffset(void) const
```

AST · строки 605–605

```
605 Возвращает GetDataLocation().GetHorizontalOffset()
```

<a id="sym-425042"></a>

## AJAAncillaryData::GetStreamInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 606 · prototype

```
uint16_t AJAAncillaryData::GetStreamInfo(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425043"></a>

## AJAAncillaryData::UserData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 607 · function

```
const uint64_t & AJAAncillaryData::UserData(void) const
```

Границы Ctags · строки 607–607

```
607 Возвращает m_userData
```

<a id="sym-425044"></a>

## AJAAncillaryData::GetAuxType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 609 · function

```
uint8_t AJAAncillaryData::GetAuxType(void) const
```

AST · строки 609–609

```
609 Возвращает m_auxType
```

<a id="sym-425045"></a>

## AJAAncillaryData::GetAuxHB1

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 610 · function

```
uint8_t AJAAncillaryData::GetAuxHB1(void) const
```

AST · строки 610–610

```
610 Возвращает m_auxHB1
```

<a id="sym-425046"></a>

## AJAAncillaryData::GetAuxHB2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 611 · function

```
uint8_t AJAAncillaryData::GetAuxHB2(void) const
```

AST · строки 611–611

```
611 Возвращает m_auxHB2
```

<a id="sym-425047"></a>

## AJAAncillaryData::HasStreamInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 616 · function

```
bool AJAAncillaryData::HasStreamInfo(void) const
```

AST · строки 616–616

```
616 Возвращает IS_VALID_AJAAncDataLink(GetLocationVideoLink()) && IS_VALID_AJAAncDataStream(GetLocationDataStream())
```

<a id="sym-425048"></a>

## AJAAncillaryData::IsEmpty

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 617 · function

```
bool AJAAncillaryData::IsEmpty(void) const
```

AST · строки 617–617

```
617 Возвращает GetDC() == 0
```

<a id="sym-425049"></a>

## AJAAncillaryData::IsLumaChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 618 · function

```
bool AJAAncillaryData::IsLumaChannel(void) const
```

AST · строки 618–618

```
618 Возвращает GetDataLocation().IsLumaChannel ()
```

<a id="sym-425050"></a>

## AJAAncillaryData::IsChromaChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 619 · function

```
bool AJAAncillaryData::IsChromaChannel(void) const
```

AST · строки 619–619

```
619 Возвращает GetDataLocation().IsChromaChannel ()
```

<a id="sym-425051"></a>

## AJAAncillaryData::IsVanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 620 · function

```
bool AJAAncillaryData::IsVanc(void) const
```

AST · строки 620–620

```
620 Возвращает GetDataLocation().IsVanc ()
```

<a id="sym-425052"></a>

## AJAAncillaryData::IsHanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 621 · function

```
bool AJAAncillaryData::IsHanc(void) const
```

AST · строки 621–621

```
621 Возвращает GetDataLocation().IsHanc ()
```

<a id="sym-425053"></a>

## AJAAncillaryData::IsDigital

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 622 · function

```
bool AJAAncillaryData::IsDigital(void) const
```

AST · строки 622–622

```
622 Возвращает GetDataCoding() == AJAAncDataCoding_Digital
```

<a id="sym-425054"></a>

## AJAAncillaryData::IsRaw

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 623 · function

```
bool AJAAncillaryData::IsRaw(void) const
```

AST · строки 623–623

```
623 Возвращает GetDataCoding() == AJAAncDataCoding_Raw
```

<a id="sym-425055"></a>

## AJAAncillaryData::IsFBVANC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 624 · function

```
bool AJAAncillaryData::IsFBVANC(void) const
```

AST · строки 624–624

```
624 Возвращает GetBufferFormat() == AJAAncBufferFormat_FBVANC
```

<a id="sym-425056"></a>

## AJAAncillaryData::IsSDI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 625 · function

```
bool AJAAncillaryData::IsSDI(void) const
```

AST · строки 625–625

```
625 Возвращает GetBufferFormat() == AJAAncBufferFormat_SDI
```

<a id="sym-425057"></a>

## AJAAncillaryData::IsRTP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 626 · function

```
bool AJAAncillaryData::IsRTP(void) const
```

AST · строки 626–626

```
626 Возвращает GetBufferFormat() == AJAAncBufferFormat_RTP
```

<a id="sym-425058"></a>

## AJAAncillaryData::IsHDMI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 627 · function

```
bool AJAAncillaryData::IsHDMI(void) const
```

AST · строки 627–627

```
627 Возвращает GetBufferFormat() == AJAAncBufferFormat_HDMI
```

<a id="sym-425059"></a>

## AJAAncillaryData::isHDMIAuxInfoFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 634 · function

```
bool AJAAncillaryData::isHDMIAuxInfoFrame(void) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 634–634

```
634 Возвращает false
```

<a id="sym-425060"></a>

## AJAAncillaryData::Calculate8BitChecksum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 642 · prototype

```
uint8_t AJAAncillaryData::Calculate8BitChecksum(void) const
```

Комментарий исходника

```
@brief	Generates an 8-bit checksum from the DID + SID + DC + payload data.
@note	This is NOT the same as the official SMPTE-291 checksum, which is 9 bits wide and should be calculated by the hardware embedder.
@note	The calculated checksum is NOT stored in my m_checksum member variable. Call SetChecksum to store it.
@return		The calculated 8-bit checksum.
```

<a id="sym-425061"></a>

## AJAAncillaryData::Calculate9BitChecksum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 649 · prototype

```
uint16_t AJAAncillaryData::Calculate9BitChecksum(void) const
```

Комментарий исходника

```
@brief		Generates the official SMPTE 291 9-bit checksum from the DID + SID + DC + payload data.
@note		This class is only applicable to 8-bit ancillary data applications.
@return		The calculated 9-bit checksum.
```

<a id="sym-425062"></a>

## AJAAncillaryData::ChecksumOK

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 656 · function

```
bool AJAAncillaryData::ChecksumOK(void) const
```

AST · строки 656–656

```
656 Возвращает m_checksum == Calculate8BitChecksum ()
```

<a id="sym-425063"></a>

## AJAAncillaryData::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 658 · prototype

```
AJAAncillaryData & AJAAncillaryData::operator =(const AJAAncillaryData & inRHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-425064"></a>

## AJAAncillaryData::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 664 · prototype

```
bool AJAAncillaryData::operator ==(const AJAAncillaryData & inRHS) const
```

Комментарий исходника

```
@param[in]	inRHS	The packet I am to be compared with.
@return		True if I'm identical to the RHS packet.
```

<a id="sym-425065"></a>

## AJAAncillaryData::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 670 · function

```
bool AJAAncillaryData::operator !=(const AJAAncillaryData & inRHS) const
```

AST · строки 670–670

```
670 Возвращает !(*this == inRHS)
```

<a id="sym-425066"></a>

## AJAAncillaryData::Compare

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 679 · prototype

```
AJAStatus AJAAncillaryData::Compare(const AJAAncillaryData & inRHS,const bool inIgnoreLocation=true,const bool inIgnoreChecksum=true) const
```

Комментарий исходника

```
@brief		Compares me with another packet.
@param[in]	inRHS				The packet I am to be compared with.
@param[in]	inIgnoreLocation	If true, don't compare each packet's AJAAncDataLoc info. Defaults to true.
@param[in]	inIgnoreChecksum	If true, don't compare each packet's checksums. Defaults to true.
@return		AJA_STATUS_SUCCESS if equal;  otherwise AJA_STATUS_FAIL.
```

<a id="sym-425067"></a>

## AJAAncillaryData::SetDID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 693 · prototype

```
AJAStatus AJAAncillaryData::SetDID(const uint8_t inDataID)
```

Комментарий исходника

```
@brief		Sets my Data ID (DID).
@param[in]	inDataID	Specifies my new Data ID (for digital ancillary data, usually the "official" SMPTE packet ID).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425068"></a>

## AJAAncillaryData::SetSID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 700 · prototype

```
AJAStatus AJAAncillaryData::SetSID(const uint8_t inSID)
```

Комментарий исходника

```
@brief		Sets my Secondary Data ID (SID) - (aka the Data Block Number (DBN) for "Type 1" SMPTE-291 packets).
@param[in]	inSID		Specifies my new secondary Data ID.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425069"></a>

## AJAAncillaryData::SetDIDSID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 707 · function

```
AJAStatus AJAAncillaryData::SetDIDSID(const AJAAncDIDSIDPair & inDIDSID)
```

AST · строки 707–707

```
707 Вызывает SetDID(inDIDSID.first)
707 Возвращает SetSID(inDIDSID.second)
```

<a id="sym-425070"></a>

## AJAAncillaryData::SetChecksum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 718 · prototype

```
AJAStatus AJAAncillaryData::SetChecksum(const uint8_t inChecksum8,const bool inValidate=false)
```

Комментарий исходника

```
@brief		Sets my 8-bit checksum. Note that it is not usually necessary to generate an 8-bit checksum, since the ANC Insertion
hardware ignores this field and (for SMPTE-291 Anc packets) generates and inserts its own "proper" 9-bit SMPTE-291 checksum.
@param[in]	inChecksum8		Specifies the new 8-bit checksum.
@param[in]	inValidate		If 'true', fails the function if the given checksum doesn't match the result
of the AJAAncillaryData::Calculate8BitChecksum function.
If 'false', does not validate the given checksum. Defaults to 'false'.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425071"></a>

## AJAAncillaryData::SetDataLocation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 725 · prototype

```
AJAStatus AJAAncillaryData::SetDataLocation(const AJAAncDataLoc & inLoc)
```

Комментарий исходника

```
@brief		Sets my ancillary data "location" within the video stream.
@param[in]	inLoc		Specifies the new AJAAncDataLoc value.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425072"></a>

## AJAAncillaryData::SetLocationVideoLink

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 732 · prototype

```
AJAStatus AJAAncillaryData::SetLocationVideoLink(const AJAAncDataLink inLink)
```

Комментарий исходника

```
@brief		Sets my ancillary data "location" within the video stream.
@param[in]	inLink	Specifies the new video link value (A or B).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425073"></a>

## AJAAncillaryData::SetLocationDataStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 739 · prototype

```
AJAStatus AJAAncillaryData::SetLocationDataStream(const AJAAncDataStream inStream)
```

Комментарий исходника

```
@brief		Sets my ancillary data "location" data stream value (DS1,DS2...).
@param[in]	inStream	Specifies my new data stream (DS1,DS2...) value.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425074"></a>

## AJAAncillaryData::SetLocationDataChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 746 · prototype

```
AJAStatus AJAAncillaryData::SetLocationDataChannel(const AJAAncDataChannel inChannel)
```

Комментарий исходника

```
@brief		Sets my ancillary data "location" data channel value (Y or C).
@param[in]	inChannel	Specifies my new data channel (Y or C) value.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425075"></a>

## AJAAncillaryData::SetLocationLineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 753 · prototype

```
AJAStatus AJAAncillaryData::SetLocationLineNumber(const uint16_t inLineNum)
```

Комментарий исходника

```
@brief	Sets my ancillary data "location" frame line number.
@param[in]	inLineNum	Specifies the new frame line number value (SMPTE line numbering).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425076"></a>

## AJAAncillaryData::SetLocationHorizOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 760 · prototype

```
AJAStatus AJAAncillaryData::SetLocationHorizOffset(const uint16_t inOffset)
```

Комментарий исходника

```
@brief	Sets my ancillary data "location" horizontal offset.
@param[in]	inOffset	Specifies the new horizontal offset value. \sa AJAAncDataLoc::SetHorizontalOffset.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425077"></a>

## AJAAncillaryData::SetDataCoding

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 767 · prototype

```
AJAStatus AJAAncillaryData::SetDataCoding(const AJAAncDataCoding inCodingType)
```

Комментарий исходника

```
@brief		Sets my ancillary data coding type (e.g. digital or analog/raw waveform).
@param[in]	inCodingType	AJAAncDataCoding
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425078"></a>

## AJAAncillaryData::SetFrameID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 774 · function

```
AJAAncillaryData & AJAAncillaryData::SetFrameID(const uint32_t inFrameID)
```

Границы Ctags · строки 774–774

```
774 Записывает в m_frameID значение inFrameID
774 Возвращает *this
```

<a id="sym-425079"></a>

## AJAAncillaryData::SetBufferFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 781 · function

```
AJAAncillaryData & AJAAncillaryData::SetBufferFormat(const AJAAncBufferFormat inFmt)
```

Границы Ctags · строки 781–781

```
781 Записывает в m_bufferFmt значение inFmt
781 Возвращает *this
```

<a id="sym-425080"></a>

## AJAAncillaryData::UserData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 783 · function

```
uint64_t & AJAAncillaryData::UserData(void)
```

Границы Ctags · строки 783–783

```
783 Возвращает m_userData
```

<a id="sym-425081"></a>

## AJAAncillaryData::GetPayloadByteAtIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 796 · prototype

```
uint8_t AJAAncillaryData::GetPayloadByteAtIndex(const uint32_t inIndex0) const
```

Комментарий исходника

```
@param[in]	inIndex0	Specifies the zero-based index value. This should be less than GetDC's result.
@return		The payload data byte at the given zero-based index (or zero if the index value is invalid).
```

<a id="sym-425082"></a>

## AJAAncillaryData::GetPayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 801 · function

```
const uint8_t * AJAAncillaryData::GetPayloadData(void) const
```

AST · строки 801–801

```
801 Возвращает m_payload.empty() ? NULL : &(m_payload[0])
```

<a id="sym-425083"></a>

## AJAAncillaryData::GetPayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 809 · prototype

```
AJAStatus AJAAncillaryData::GetPayloadData(uint8_t * pBuffer,const uint32_t inByteCapacity) const
```

Комментарий исходника

```
@brief		Copies my payload data into an external buffer.
@param[in]	pBuffer			Specifies a valid, non-null starting address to where the payload data is to be copied.
@param[in]	inByteCapacity	Specifies the maximum number of bytes that can be safely copied into the external buffer.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425084"></a>

## AJAAncillaryData::GetPayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 817 · prototype

```
AJAStatus AJAAncillaryData::GetPayloadData(UWordSequence & outUDWs,const bool inAddParity=true) const
```

Комментарий исходника

```
@brief		Appends my payload data onto the given UDW vector as 10-bit User Data Words (UDWs), adding parity as needed.
@param[out]	outUDWs			The 10-bit UDW vector to be appended to.
@param[in]	inAddParity		If true, each UDW will have even parity added.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425085"></a>

## AJAAncillaryData::SetPayloadByteAtIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 831 · prototype

```
AJAStatus AJAAncillaryData::SetPayloadByteAtIndex(const uint8_t inDataByte,const uint32_t inIndex0)
```

Комментарий исходника

```
@param[in]	inDataByte	Specifies the data byte to be stored in my payload buffer.
@param[in]	inIndex0	Specifies the zero-based index value. This should be less than GetDC's result.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425086"></a>

## AJAAncillaryData::SetPayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 839 · prototype

```
AJAStatus AJAAncillaryData::SetPayloadData(const uint8_t * pInData,const uint32_t inByteCount)
```

Комментарий исходника

```
@brief		Copy data from external memory into my local payload memory.
@param[in]	pInData		Specifies the address of the first byte of the external payload data to be copied (source).
@param[in]	inByteCount	Specifies the number of bytes of payload data to be copied.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425087"></a>

## AJAAncillaryData::AppendPayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 847 · prototype

```
AJAStatus AJAAncillaryData::AppendPayloadData(const uint8_t * pInBuffer,const uint32_t inByteCount)
```

Комментарий исходника

```
@brief		Appends data from an external buffer onto the end of my existing payload.
@param[in]	pInBuffer		Specifies a valid, non-NULL starting address of the external buffer from which the payload data will be copied.
@param[in]	inByteCount		Specifies the number of bytes to append.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425088"></a>

## AJAAncillaryData::AppendPayload

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 854 · prototype

```
AJAStatus AJAAncillaryData::AppendPayload(const AJAAncillaryData & inAncData)
```

Комментарий исходника

```
@brief		Appends payload data from another AJAAncillaryData object to my existing payload.
@param[in]	inAncData	The AJAAncillaryData object whose payload data is to be appended to my own.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425089"></a>

## AJAAncillaryData::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 859 · function

```
AJAAncillaryData::NTV2_DEPRECATED_f(AJAStatus AppendPayload (const AJAAncillaryData * pInAncData))
```

AST · строки 859–859

```
859 Возвращает pInAncData ? AppendPayload (*pInAncData) : AJA_STATUS_NULL
```

<a id="sym-425090"></a>

## AJAAncillaryData::SetFromSMPTE334

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 869 · prototype

```
AJAStatus AJAAncillaryData::SetFromSMPTE334(const uint16_t * pInData,const uint32_t inNumWords,const AJAAncDataLoc & inLocInfo)
```

Комментарий исходника

```
@brief	Copies payload data from an external 16-bit source into local payload memory.
@param[in]	pInData		A valid, non-NULL pointer to the external payload data to be copied (source).
The upper 8 bits of each 16-bit word will be skipped and ignored.
@param[in]	inNumWords	Specifies the number of 16-bit words of payload data to copy.
@param[in]	inLocInfo	Specifies the anc data location information.
@return					AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425091"></a>

## AJAAncillaryData::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 876 · prototype

```
AJAStatus AJAAncillaryData::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses (interprets) the "local" ancillary data from my payload data.
@note		This method is overridden by specific packet types (e.g. AJAAncillaryData_Cea608_Vanc).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425092"></a>

## AJAAncillaryData::GotValidReceiveData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 887 · function

```
bool AJAAncillaryData::GotValidReceiveData(void) const
```

AST · строки 887–887

```
887 Возвращает m_rcvDataValid
```

<a id="sym-425093"></a>

## AJAAncillaryData::GeneratePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 894 · function

```
AJAStatus AJAAncillaryData::GeneratePayloadData(void)
```

AST · строки 894–894

```
894 Возвращает AJA_STATUS_SUCCESS
```

<a id="sym-425094"></a>

## AJAAncillaryData::InitWithReceivedData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 911 · prototype

```
AJAStatus AJAAncillaryData::InitWithReceivedData(const uint8_t * pInData,const size_t inMaxBytes,const AJAAncDataLoc & inLocationInfo,uint32_t & outPacketByteCount)
```

Комментарий исходника

```
@brief		Initializes me from "raw" ancillary data received from hardware (ingest) -- see \ref ancgumpformat.
@param[in]	pInData				Specifies the starting address of the "raw" packet data that was received from the AJA device.
@param[in]	inMaxBytes			Specifies the maximum number of bytes left in the source buffer.
@param[in]	inLocationInfo		Specifies the default location info.
@param[out]	outPacketByteCount	Receives the size (in bytes) of the parsed packet.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425095"></a>

## AJAAncillaryData::InitAuxWithReceivedData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 923 · prototype

```
AJAStatus AJAAncillaryData::InitAuxWithReceivedData(const uint8_t * pInData,const size_t inMaxBytes,uint32_t & outPacketByteCount)
```

Комментарий исходника

```
@brief		Initializes me from "raw" ancillary data received from hardware (ingest) -- see \ref ancgumpformat.
@param[in]	pInData				Specifies the starting address of the "raw" packet data that was received from the AJA device.
@param[in]	inMaxBytes			Specifies the maximum number of bytes left in the source buffer.
@param[in]	inLocationInfo		Specifies the default location info.
@param[out]	outPacketByteCount	Receives the size (in bytes) of the parsed packet.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425096"></a>

## AJAAncillaryData::InitWithReceivedData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 934 · prototype

```
AJAStatus AJAAncillaryData::InitWithReceivedData(const std::vector<uint8_t> & inData,const AJAAncDataLoc & inLocationInfo)
```

Комментарий исходника

```
@brief		Initializes me from "raw" ancillary data received from hardware (ingest) -- see \ref ancgumpformat.
@param[in]	inData				Specifies the "raw" packet data.
@param[in]	inLocationInfo		Specifies the default location info.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425097"></a>

## AJAAncillaryData::InitWithReceivedData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 948 · prototype

```
AJAStatus AJAAncillaryData::InitWithReceivedData(const ULWordSequence & inData,uint16_t & inOutStartIndex,const bool inIgnoreChecksum=false)
```

Комментарий исходника

```
@brief		Initializes me from the given 32-bit IP packet words received from hardware (ingest).
@param[in]	inData				Specifies the "raw" packet data (in network byte order).
@param		inOutStartIndex		On entry, specifies the zero-based starting index number of the first
32-bit word associated with this Ancillary data packet.
On exit, if successful, receives the zero-based starting index number
of the first 32-bit word associated with the NEXT packet that may be
in the vector.
@param[in]	inIgnoreChecksum	If true, ignores checksum failures. Defaults to false (don't ignore).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425098"></a>

## AJAAncillaryData::GetRawPacketSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 963 · prototype

```
AJAStatus AJAAncillaryData::GetRawPacketSize(uint32_t & outPacketSize) const
```

Комментарий исходника

```
@brief		Returns the number of "raw" ancillary data bytes that will be generated by AJAAncillaryData::GenerateTransmitData
(for playback mode).
@param[out]	outPacketSize	Receives the size (in bytes) of the packet I will generate.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425099"></a>

## AJAAncillaryData::GenerateTransmitData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 972 · prototype

```
AJAStatus AJAAncillaryData::GenerateTransmitData(uint8_t * pBuffer,const size_t inMaxBytes,uint32_t & outPacketSize)
```

Комментарий исходника

```
@brief		Generates "raw" ancillary data from my internal ancillary data (playback) -- see \ref ancgumpformat.
@param		pBuffer				Pointer to "raw" packet data buffer to be filled.
@param[in]	inMaxBytes			Maximum number of bytes left in the given data buffer.
@param[out]	outPacketSize		Receives the size, in bytes, of the generated packet.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425100"></a>

## AJAAncillaryData::GenerateTransmitData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 979 · prototype

```
AJAStatus AJAAncillaryData::GenerateTransmitData(UWordSequence & outData)
```

Комментарий исходника

```
@brief		Generates "raw" 10-bit ancillary packet component data from my internal ancillary data (playback).
@param		outData				Specifies the vector to which data will be appended.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425101"></a>

## AJAAncillaryData::GenerateTransmitData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 987 · prototype

```
AJAStatus AJAAncillaryData::GenerateTransmitData(ULWordSequence & outData)
```

Комментарий исходника

```
@brief		Generates the 32-bit IP packet words necessary for constructing an outgoing IP/RTP stream.
@param		outData				Specifies the vector into which data will be appended.
The data will be in network byte order (big-endian).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425102"></a>

## AJAAncillaryData::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1002 · prototype

```
std::ostream & AJAAncillaryData::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425103"></a>

## AJAAncillaryData::DumpPayload

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1009 · prototype

```
std::ostream & AJAAncillaryData::DumpPayload(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief		Dumps a human-readable representation of my payload bytes into the given output stream.
@param		inOutStream		Specifies the output stream.
@return		The given output stream.
```

<a id="sym-425104"></a>

## AJAAncillaryData::CompareWithInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1019 · prototype

```
std::string AJAAncillaryData::CompareWithInfo(const AJAAncillaryData & inRHS,const bool inIgnoreLocation=true,const bool inIgnoreChecksum=true) const
```

Комментарий исходника

```
@brief		Compares me with another packet and returns a string that describes what's different.
@param[in]	inRHS				The packet I am to be compared with.
@param[in]	inIgnoreLocation	If true, don't compare each packet's AJAAncDataLoc info. Defaults to true.
@param[in]	inIgnoreChecksum	If true, don't compare each packet's checksums. Defaults to true.
@return		Empty string if equal;  otherwise a string that contains one or more differences found,
delimited by newline characters.
```

<a id="sym-425105"></a>

## AJAAncillaryData::IDAsString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1021 · prototype

```
std::string AJAAncillaryData::IDAsString(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425106"></a>

## AJAAncillaryData::AsString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1027 · prototype

```
std::string AJAAncillaryData::AsString(const uint16_t inDumpMaxBytes=0) const
```

Комментарий исходника

```
@return		Converts me into a compact, human-readable string.
@param[in]	inDumpMaxBytes		Number of payload bytes to dump into the returned string. Defaults to zero (none).
```

<a id="sym-425107"></a>

## AJAAncillaryData::DIDSIDToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1035 · prototype

```
std::string AJAAncillaryData::DIDSIDToString(const uint8_t inDID,const uint8_t inSDID)
```

Комментарий исходника

```
@return	A string containing a human-readable representation of the given DID/SDID values,
or empty for invalid or unknown values.
@param[in]	inDID	Specifies the Data ID value.
@param[in]	inSDID	Specifies the Secondary Data ID value.
```

<a id="sym-425108"></a>

## AJAAncillaryData::AuxPacketTypeToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1042 · prototype

```
std::string AJAAncillaryData::AuxPacketTypeToString(const uint8_t inAuxPktType)
```

Комментарий исходника

```
@return	A string containing a human-readable representation of a given HDMI Aux Packet Type value,
or empty for invalid or unknown values.
@param[in]	inAuxPktType	Specifies the packet type of interest.
```

<a id="sym-425109"></a>

## AJAAncillaryData::AuxPacketTypeIsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1048 · prototype

```
bool AJAAncillaryData::AuxPacketTypeIsValid(const uint8_t inAuxPktType)
```

Комментарий исходника

```
@returns	true if the given HDMI Aux Packet Type value is valid;  otherwise false.
@param[in]	inAuxPktType	Specifies the packet type of interest.
```

<a id="sym-425110"></a>

## AJAAncillaryData::AddEvenParity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1058 · prototype

```
uint16_t AJAAncillaryData::AddEvenParity(const uint8_t inDataByte)
```

Комментарий исходника

```
@return		The given data byte in bits 7:0, plus even parity in bit 8 and ~bit 8 in bit 9.
@param[in]	inDataByte		The given data byte to have parity added to it.
```

<a id="sym-425111"></a>

## AJAAncillaryData::GetAncPacketsFromVANCLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1081 · prototype

```
bool AJAAncillaryData::GetAncPacketsFromVANCLine(const UWordSequence & inYUV16Line,const AncChannelSearchSelect inChanSelect,U16Packets & outRawPackets,U16Packet & outWordOffsets)
```

Комментарий исходника

```
@brief		Extracts whatever VANC packets are found inside the given 16-bit YUV line buffer.
@param[in]	inYUV16Line			Specifies the uint16_t sequence containing the 10-bit YUV VANC line data components.
(Use ::UnpackLine_10BitYUVtoUWordSequence to convert a VANC line from an NTV2_FBF_10BIT_YCBCR
frame buffer into this format. Use UnpackLine_8BitYUVtoU16s to convert a VANC line from an
::NTV2_FBF_8BIT_YCBCR frame buffer into this format.)
@param[in]	inChanSelect		Specifies the ancillary data channel to search. Use AncChannelSearch_Y for luma, AncChannelSearch_C
for chroma, or AncChannelSearch_Both for both (SD only).
@param[out]	outRawPackets		Receives the packet vector, which will contain one vector of uint16_t values per extracted packet.
Each packet in the returned list will start with the 0x000/0x3FF/0x3FF/DID/SDID/DC
sequence, followed by each 10-bit packet data word, and ending with the checksum word.
@param[out]	outWordOffsets		Receives the horizontal word offsets into the line, one for each packet found.
This should have the same number of elements as "outRawPackets".
These offsets can also be used to discern which channel each packet originated in (Y or C).
@return		True if successful;  false if failed.
@note		This function will not finish parsing the line once a parity, checksum, or overrun error is discovered in the line.
```

<a id="sym-425112"></a>

## AJAAncillaryData::Unpack8BitYCbCrToU16sVANCLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1104 · prototype

```
bool AJAAncillaryData::Unpack8BitYCbCrToU16sVANCLine(const void * pInYUV8Line,U16Packet & outU16YUVLine,const uint32_t inNumPixels)
```

Комментарий исходника

```
@brief		Converts a single line of ::NTV2_FBF_8BIT_YCBCR data from the given source buffer into an ordered
sequence of uint16_t values that contain the resulting 10-bit even-parity data.
@param[in]	pInYUV8Line			A valid, non-NULL pointer to the start of the VANC line in an ::NTV2_FBF_8BIT_YCBCR
video buffer.
@param[out]	outU16YUVLine		Receives the converted 10-bit-per-component values as an ordered sequence of
uint16_t values, which will include even parity and valid checksums.
@param[in]	inNumPixels			Specifies the length of the line to be converted, in pixels.
@return		True if successful;  otherwise false.
@warning	Do not use this function for SD rasters!
@note		If SMPTE ancillary data is detected in the video, this routine "intelligently" stretches it by copying
the 8-bits to the LS 8-bits of the 10-bit output, recalculating parity and checksums as needed.
(This emulates what NTV2 device firmware does during playout of ::NTV2_FBF_8BIT_YCBCR frame buffers
with ::NTV2_VANCDATA_8BITSHIFT_ENABLE.)
@note		This function assumes any line that doesn't start with 0x00/0xFF/0xFF has no anc packets. This is done
not only to save CPU time, but also because NTV2 firmware anc embedders/inserters always start the
first anc packet at the first pixel position in the VANC line, and place subsequent packets, if any,
in immediate succession, without gaps.
```

<a id="sym-425113"></a>

## AJAAncillaryData::Unpack8BitYCbCrToU16sVANCLineSD

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1126 · prototype

```
bool AJAAncillaryData::Unpack8BitYCbCrToU16sVANCLineSD(const void * pInYUV8Line,UWordSequence & outU16YUVLine,const uint32_t inNumPixels)
```

Комментарий исходника

```
@brief		SD version of Unpack8BitYCbCrToU16sVANCLine.
@param[in]	pInYUV8Line			A valid, non-NULL pointer to the start of the VANC line in an ::NTV2_FBF_8BIT_YCBCR
video buffer.
@param[out]	outU16YUVLine		Receives the converted 10-bit-per-component values as an ordered sequence of
uint16_t values. Anc packets begin with a 0x000/0xFFF/0xFFF sequence. Packet
data includes even parity and valid checksums.
@param[in]	inNumPixels			Specifies the length of the line to be converted, in pixels.
@return		True if successful;  otherwise false.
@warning	Do not use this function for HD rasters!
@note		If SMPTE ancillary data is detected in the video, this routine "intelligently" stretches it by copying
the 8-bits to the LS 8-bits of the 10-bit output, recalculating parity and checksums as needed.
(This emulates what NTV2 device firmware does during playout of ::NTV2_FBF_8BIT_YCBCR frame buffers
with ::NTV2_VANCDATA_8BITSHIFT_ENABLE.)
@note		This function assumes any line that doesn't start with 0x00/0xFF/0xFF has no anc packets. This is done
not only to save CPU time, but also because NTV2 firmware anc embedders/inserters always start the
first anc packet at the first pixel position in the VANC line, and place subsequent packets, if any,
in immediate succession, without gaps.
```

<a id="sym-425114"></a>

## AJAAncillaryData::GetInstanceCounts

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1130 · prototype

```
void AJAAncillaryData::GetInstanceCounts(uint32_t & outConstructed,uint32_t & outDestructed)
```

Реализация для этой записи пока не установлена.

<a id="sym-425115"></a>

## AJAAncillaryData::GetNumActiveInstances

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1131 · prototype

```
uint32_t AJAAncillaryData::GetNumActiveInstances(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425116"></a>

## AJAAncillaryData::GetNumConstructed

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1132 · prototype

```
uint32_t AJAAncillaryData::GetNumConstructed(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425117"></a>

## AJAAncillaryData::GetNumDestructed

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1133 · prototype

```
uint32_t AJAAncillaryData::GetNumDestructed(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425118"></a>

## AJAAncillaryData::ResetInstanceCounts

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1134 · prototype

```
void AJAAncillaryData::ResetInstanceCounts(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425119"></a>

## AJAAncillaryData::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1141 · prototype

```
void AJAAncillaryData::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425120"></a>

## AJAAncillaryData::AllocDataMemory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1143 · prototype

```
AJAStatus AJAAncillaryData::AllocDataMemory(const uint32_t inNumBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-425121"></a>

## AJAAncillaryData::FreeDataMemory

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1144 · prototype

```
AJAStatus AJAAncillaryData::FreeDataMemory(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425122"></a>

## AJAAncillaryData::GetGUMPHeaderByte1

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1146 · function

```
uint8_t AJAAncillaryData::GetGUMPHeaderByte1(void)
```

AST · строки 1146–1146

```
1146 Возвращает 0xFF
```

<a id="sym-425123"></a>

## AJAAncillaryData::GetGUMPHeaderByte2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1147 · prototype

```
uint8_t AJAAncillaryData::GetGUMPHeaderByte2(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425124"></a>

## AJAAncillaryData::GetGUMPHeaderByte3

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1148 · function

```
uint8_t AJAAncillaryData::GetGUMPHeaderByte3(void) const
```

AST · строки 1148–1148

```
1148 Возвращает GetLocationLineNumber() & 0x7F
```

<a id="sym-425125"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1179 · function

```
std::ostream & operator <<(std::ostream & inOutStream,const AJAAncillaryData & inAncData)
```

Возвращает результат inAncData.Print с аргументами inOutStream. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1179–1179

```
1179 Возвращает inAncData.Print(inOutStream)
```

<a id="sym-425126"></a>

## AJARTPAncPayloadHeader::BufferStartsWithRTPHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1196 · prototype

```
bool AJARTPAncPayloadHeader::BufferStartsWithRTPHeader(const NTV2Buffer & inBuffer)
```

Комментарий исходника

```
@return		True if the given buffer starts with an RTP packet header.
@param[in]	inBuffer		Specifies the buffer to inspect.
```

<a id="sym-425127"></a>

## AJARTPAncPayloadHeader::GetHeaderWordCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1198 · function

```
size_t AJARTPAncPayloadHeader::GetHeaderWordCount(void)
```

AST · строки 1198–1198

```
1198 Возвращает 5
```

<a id="sym-425128"></a>

## AJARTPAncPayloadHeader::GetHeaderByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1199 · function

```
size_t AJARTPAncPayloadHeader::GetHeaderByteCount(void)
```

AST · строки 1199–1199

```
1199 Возвращает GetHeaderWordCount() * sizeof(uint32_t)
```

<a id="sym-425129"></a>

## AJARTPAncPayloadHeader::FieldSignalToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1205 · prototype

```
const std::string & AJARTPAncPayloadHeader::FieldSignalToString(const uint8_t inFBits)
```

Комментарий исходника

```
@return		A string containing a human-readable description of the given Field Bits value.
@param[in]	inFBits		Specifies the Field Bits of interest.
```

<a id="sym-425130"></a>

## AJARTPAncPayloadHeader::AJARTPAncPayloadHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1210 · prototype

```
AJARTPAncPayloadHeader::AJARTPAncPayloadHeader()
```

Вхождение вызова · строки 1210–1210

```
1210 В теле другой функции вызывается AJARTPAncPayloadHeader (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425131"></a>

## AJARTPAncPayloadHeader::~AJARTPAncPayloadHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1211 · function

```
AJARTPAncPayloadHeader::~AJARTPAncPayloadHeader()
```

AST · строки 1211–1211

```
1211 Пустое тело функции.
```

<a id="sym-425132"></a>

## AJARTPAncPayloadHeader::IsNULL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1217 · prototype

```
bool AJARTPAncPayloadHeader::IsNULL(void) const
```

Комментарий исходника

```
@{
```

<a id="sym-425133"></a>

## AJARTPAncPayloadHeader::IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1218 · prototype

```
bool AJARTPAncPayloadHeader::IsValid(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425134"></a>

## AJARTPAncPayloadHeader::IsEndOfFieldOrFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1219 · function

```
bool AJARTPAncPayloadHeader::IsEndOfFieldOrFrame(void) const
```

AST · строки 1219–1219

```
1219 Возвращает mMarkerBit
```

<a id="sym-425135"></a>

## AJARTPAncPayloadHeader::GetPayloadType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1220 · function

```
uint8_t AJARTPAncPayloadHeader::GetPayloadType(void) const
```

AST · строки 1220–1220

```
1220 Возвращает mPayloadType
```

<a id="sym-425136"></a>

## AJARTPAncPayloadHeader::GetSequenceNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1221 · function

```
uint32_t AJARTPAncPayloadHeader::GetSequenceNumber(void) const
```

AST · строки 1221–1221

```
1221 Возвращает mSequenceNumber
```

<a id="sym-425137"></a>

## AJARTPAncPayloadHeader::GetTimeStamp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1222 · function

```
uint32_t AJARTPAncPayloadHeader::GetTimeStamp(void) const
```

AST · строки 1222–1222

```
1222 Возвращает mTimeStamp
```

<a id="sym-425138"></a>

## AJARTPAncPayloadHeader::GetSyncSourceID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1223 · function

```
uint32_t AJARTPAncPayloadHeader::GetSyncSourceID(void) const
```

AST · строки 1223–1223

```
1223 Возвращает mSyncSourceID
```

<a id="sym-425139"></a>

## AJARTPAncPayloadHeader::GetPayloadLength

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1224 · function

```
uint16_t AJARTPAncPayloadHeader::GetPayloadLength(void) const
```

AST · строки 1224–1224

```
1224 Возвращает mPayloadLength
```

<a id="sym-425140"></a>

## AJARTPAncPayloadHeader::GetAncPacketCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1225 · function

```
uint8_t AJARTPAncPayloadHeader::GetAncPacketCount(void) const
```

AST · строки 1225–1225

```
1225 Возвращает mAncCount
```

<a id="sym-425141"></a>

## AJARTPAncPayloadHeader::GetFieldSignal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1226 · function

```
uint8_t AJARTPAncPayloadHeader::GetFieldSignal(void) const
```

AST · строки 1226–1226

```
1226 Возвращает mFieldSignal & 3
```

<a id="sym-425142"></a>

## AJARTPAncPayloadHeader::IsProgressive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1227 · function

```
bool AJARTPAncPayloadHeader::IsProgressive(void) const
```

Результат определяет оператор == для левого операнда mFieldSignal и правого операнда 0.

AST · строки 1227–1227

```
1227 Возвращает mFieldSignal == 0
```

<a id="sym-425143"></a>

## AJARTPAncPayloadHeader::NoFieldSpecified

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1228 · function

```
bool AJARTPAncPayloadHeader::NoFieldSpecified(void) const
```

Возвращает результат IsProgressive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1228

```
1228 Возвращает IsProgressive()
```

<a id="sym-425144"></a>

## AJARTPAncPayloadHeader::IsField1

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1229 · function

```
bool AJARTPAncPayloadHeader::IsField1(void) const
```

Результат определяет оператор == для левого операнда mFieldSignal и правого операнда 2.

AST · строки 1229–1229

```
1229 Возвращает mFieldSignal == 2
```

<a id="sym-425145"></a>

## AJARTPAncPayloadHeader::IsField2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1230 · function

```
bool AJARTPAncPayloadHeader::IsField2(void) const
```

Результат определяет оператор == для левого операнда mFieldSignal и правого операнда 3.

AST · строки 1230–1230

```
1230 Возвращает mFieldSignal == 3
```

<a id="sym-425146"></a>

## AJARTPAncPayloadHeader::IsValidFieldSignal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1231 · function

```
bool AJARTPAncPayloadHeader::IsValidFieldSignal(void) const
```

Результат определяет оператор != для левого операнда mFieldSignal и правого операнда 1.

AST · строки 1231–1231

```
1231 Возвращает mFieldSignal != 1
```

<a id="sym-425147"></a>

## AJARTPAncPayloadHeader::HasPaddingBytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1232 · function

```
bool AJARTPAncPayloadHeader::HasPaddingBytes(void) const
```

AST · строки 1232–1232

```
1232 Возвращает mPBit
```

<a id="sym-425148"></a>

## AJARTPAncPayloadHeader::HasExtendedHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1233 · function

```
bool AJARTPAncPayloadHeader::HasExtendedHeader(void) const
```

AST · строки 1233–1233

```
1233 Возвращает mXBit
```

<a id="sym-425149"></a>

## AJARTPAncPayloadHeader::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1239 · prototype

```
bool AJARTPAncPayloadHeader::operator ==(const AJARTPAncPayloadHeader & inRHS) const
```

Комментарий исходника

```
@return		True if the RHS payload header state matches my own current state;  otherwise false.
@param[in]	inRHS	The RHS operand ::AJARTPAncPayloadHeader to compare with me.
```

<a id="sym-425150"></a>

## AJARTPAncPayloadHeader::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1245 · function

```
bool AJARTPAncPayloadHeader::operator !=(const AJARTPAncPayloadHeader & inRHS) const
```

AST · строки 1245–1245

```
1245 Возвращает !(operator == (inRHS))
```

<a id="sym-425151"></a>

## AJARTPAncPayloadHeader::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1252 · prototype

```
std::ostream & AJARTPAncPayloadHeader::Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief		Writes a human-readable dump of my current state into a given output stream.
@param		inOutStream		The output stream to write into.
@return		A reference to the specified output stream.
```

<a id="sym-425152"></a>

## AJARTPAncPayloadHeader::WriteToULWordVector

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1267 · prototype

```
bool AJARTPAncPayloadHeader::WriteToULWordVector(ULWordSequence & outVector,const bool inReset=true) const
```

Комментарий исходника

```
@brief		Writes an RTP packet header based on my current state into the given ::ULWordSequence.
Each 32-bit word will be written in network byte order.
@param[out]	outVector	Specifies the ::ULWordSequence to receive the RTP header words.
@param[in]	inReset		Clears the ::ULWordSequence before appending my header, if true (the default).
Specify false to append the 32-bit words to the ::ULWordSequence without first clearing it.
@return		True if successful;  otherwise false.
```

<a id="sym-425153"></a>

## AJARTPAncPayloadHeader::WriteToBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1277 · prototype

```
bool AJARTPAncPayloadHeader::WriteToBuffer(NTV2Buffer & outBuffer,const ULWord inU32Offset=0) const
```

Комментарий исходника

```
@brief		Writes an RTP packet header based on my current state into the given buffer.
Each 32-bit word will be written in network byte order.
@param[out]	outBuffer	Specifies the buffer to modify.
@param[in]	inU32Offset	Specifies where to start writing in the buffer, as a count of 32-bit words.
Defaults to zero (the start of the buffer).
@return		True if successful;  otherwise false.
```

<a id="sym-425154"></a>

## AJARTPAncPayloadHeader::ReadFromULWordVector

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1285 · prototype

```
bool AJARTPAncPayloadHeader::ReadFromULWordVector(const ULWordSequence & inVector)
```

Комментарий исходника

```
@brief		Resets my current state from the RTP packet header stored in the given ::ULWordSequence.
Each 32-bit word in the vector is expected to be in network byte order.
@param[in]	inVector	A vector of 32-bit words. Each word must be in network byte order.
@return		True if successful;  otherwise false.
```

<a id="sym-425155"></a>

## AJARTPAncPayloadHeader::ReadFromBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1293 · prototype

```
bool AJARTPAncPayloadHeader::ReadFromBuffer(const NTV2Buffer & inBuffer)
```

Комментарий исходника

```
@brief		Resets my current state from the RTP packet header stored in the given buffer.
Each 32-bit word in the vector is expected to be in network byte order.
@param[in]	inBuffer	A buffer containing a number of 32-bit words. Each word must be in network byte order.
@return		True if successful;  otherwise false.
```

<a id="sym-425156"></a>

## AJARTPAncPayloadHeader::SetField1

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1304 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetField1(void)
```

Возвращает результат SetFieldSignal с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1304–1304

```
1304 Возвращает SetFieldSignal(2)
```

<a id="sym-425157"></a>

## AJARTPAncPayloadHeader::SetField2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1310 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetField2(void)
```

Возвращает результат SetFieldSignal с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1310–1310

```
1310 Возвращает SetFieldSignal(3)
```

<a id="sym-425158"></a>

## AJARTPAncPayloadHeader::SetProgressive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1316 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetProgressive(void)
```

Возвращает результат SetFieldSignal с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1316–1316

```
1316 Возвращает SetFieldSignal(0)
```

<a id="sym-425159"></a>

## AJARTPAncPayloadHeader::SetPayloadType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1323 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetPayloadType(const uint8_t inPayloadType)
```

Границы Ctags · строки 1323–1323

```
1323 Записывает в mPayloadType значение inPayloadType & 0x7F
1323 Возвращает *this
```

<a id="sym-425160"></a>

## AJARTPAncPayloadHeader::SetPayloadLength

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1330 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetPayloadLength(const uint16_t inByteCount)
```

Границы Ctags · строки 1330–1330

```
1330 Записывает в mPayloadLength значение inByteCount
1330 Возвращает *this
```

<a id="sym-425161"></a>

## AJARTPAncPayloadHeader::SetAncPacketCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1337 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetAncPacketCount(const uint8_t inPktCount)
```

Границы Ctags · строки 1337–1337

```
1337 Записывает в mAncCount значение inPktCount
1337 Возвращает *this
```

<a id="sym-425162"></a>

## AJARTPAncPayloadHeader::SetTimeStamp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1344 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetTimeStamp(const uint32_t inTimeStamp)
```

Границы Ctags · строки 1344–1344

```
1344 Записывает в mTimeStamp значение inTimeStamp
1344 Возвращает *this
```

<a id="sym-425163"></a>

## AJARTPAncPayloadHeader::SetSyncSourceID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1351 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetSyncSourceID(const uint32_t inSyncSrcID)
```

Границы Ctags · строки 1351–1351

```
1351 Записывает в mSyncSourceID значение inSyncSrcID
1351 Возвращает *this
```

<a id="sym-425164"></a>

## AJARTPAncPayloadHeader::SetSequenceNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1358 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetSequenceNumber(const uint32_t inSeqNumber)
```

Границы Ctags · строки 1358–1358

```
1358 Записывает в mSequenceNumber значение inSeqNumber
1358 Возвращает *this
```

<a id="sym-425165"></a>

## AJARTPAncPayloadHeader::SetCCBits

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1365 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetCCBits(const uint8_t inCCBits)
```

Границы Ctags · строки 1365–1365

```
1365 Записывает в mCCBits значение inCCBits & 0x0F
1365 Возвращает *this
```

<a id="sym-425166"></a>

## AJARTPAncPayloadHeader::SetEndOfFieldOrFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1372 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetEndOfFieldOrFrame(const bool inIsLast=true)
```

Границы Ctags · строки 1372–1372

```
1372 Записывает в mMarkerBit значение inIsLast
1372 Возвращает *this
```

<a id="sym-425167"></a>

## AJARTPAncPayloadHeader::SetFromPacketHeaderULWordAtIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1382 · prototype

```
bool AJARTPAncPayloadHeader::SetFromPacketHeaderULWordAtIndex(const unsigned inIndex0,const uint32_t inULWord)
```

Комментарий исходника

```
@brief		Resets (part of) my state from a given 32-bit word in an existing RTP header.
@param[in]	inIndex0	Specifies which 32-bit word of the RTP header as a zero-based index number (must be under 5).
@param[in]	inULWord	Specifies the 32-bit word from the RTP header (in network-byte-order).
@return		True if successful;  otherwise false.
```

<a id="sym-425168"></a>

## AJARTPAncPayloadHeader::SetFieldSignal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1389 · function

```
AJARTPAncPayloadHeader & AJARTPAncPayloadHeader::SetFieldSignal(const uint8_t inFieldSignal)
```

Границы Ctags · строки 1389–1389

```
1389 Записывает в mFieldSignal значение (inFieldSignal & 0x03)
1389 Возвращает *this
```

<a id="sym-425169"></a>

## AJARTPAncPayloadHeader::GetPacketHeaderULWordForIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1397 · prototype

```
bool AJARTPAncPayloadHeader::GetPacketHeaderULWordForIndex(const unsigned inIndex0,uint32_t & outULWord) const
```

Комментарий исходника

```
@brief		Answers with the 32-bit RTP packet header value for the given position. The returned value will be in network byte order.
@param[in]	inIndex0	Specifies which 32-bit word of the RTP packet header to calculate and return. It's a zero-based index number, and must be under 5.
@param[out]	outULWord	Receives the requested 32-bit RTP packet header value. It will be in network byte order.
@return		True if successful;  otherwise false.
```

<a id="sym-425170"></a>

## AJARTPAncPayloadHeader::GetPacketHeaderULWordForIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1403 · function

```
uint32_t AJARTPAncPayloadHeader::GetPacketHeaderULWordForIndex(const unsigned inIndex0) const
```

AST · строки 1403–1403

```
1403 Объявляет — uint32_t result(0);
1403 Вызывает GetPacketHeaderULWordForIndex(inIndex0, result)
1403 Возвращает result
```

<a id="sym-425171"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1428 · function

```
std::ostream & operator <<(std::ostream & inOutStrm,const AJARTPAncPayloadHeader & inObj)
```

Возвращает результат inObj.Print с аргументами inOutStrm. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1428–1428

```
1428 Возвращает inObj.Print(inOutStrm)
```

<a id="sym-425172"></a>

## AJARTPAncPacketHeader::AJARTPAncPacketHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1441 · prototype

```
AJARTPAncPacketHeader::AJARTPAncPacketHeader()
```

Комментарий исходника

```
@{
```

<a id="sym-425173"></a>

## AJARTPAncPacketHeader::AJARTPAncPacketHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1442 · prototype

```
AJARTPAncPacketHeader::AJARTPAncPacketHeader(const AJAAncDataLoc & inLocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-425174"></a>

## AJARTPAncPacketHeader::~AJARTPAncPacketHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1443 · function

```
AJARTPAncPacketHeader::~AJARTPAncPacketHeader()
```

AST · строки 1443–1443

```
1443 Пустое тело функции.
```

<a id="sym-425175"></a>

## AJARTPAncPacketHeader::GetULWord

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1450 · prototype

```
uint32_t AJARTPAncPacketHeader::GetULWord(void) const
```

Комментарий исходника

```
@{
```

<a id="sym-425176"></a>

## AJARTPAncPacketHeader::IsCBitSet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1451 · function

```
bool AJARTPAncPacketHeader::IsCBitSet(void) const
```

AST · строки 1451–1451

```
1451 Возвращает mCBit
```

<a id="sym-425177"></a>

## AJARTPAncPacketHeader::IsSBitSet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1452 · function

```
bool AJARTPAncPacketHeader::IsSBitSet(void) const
```

AST · строки 1452–1452

```
1452 Возвращает mSBit
```

<a id="sym-425178"></a>

## AJARTPAncPacketHeader::GetLineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1453 · function

```
uint16_t AJARTPAncPacketHeader::GetLineNumber(void) const
```

AST · строки 1453–1453

```
1453 Возвращает mLineNum
```

<a id="sym-425179"></a>

## AJARTPAncPacketHeader::GetHorizOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1454 · function

```
uint16_t AJARTPAncPacketHeader::GetHorizOffset(void) const
```

AST · строки 1454–1454

```
1454 Возвращает mHOffset
```

<a id="sym-425180"></a>

## AJARTPAncPacketHeader::GetStreamNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1455 · function

```
uint8_t AJARTPAncPacketHeader::GetStreamNumber(void) const
```

AST · строки 1455–1455

```
1455 Возвращает mStreamNum
```

<a id="sym-425181"></a>

## AJARTPAncPacketHeader::AsDataLocation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1456 · prototype

```
AJAAncDataLoc AJARTPAncPacketHeader::AsDataLocation(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425182"></a>

## AJARTPAncPacketHeader::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1463 · prototype

```
std::ostream & AJARTPAncPacketHeader::Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief		Streams a human-readable represetation of my current state to the given output stream.
@param[in]	inOutStream		Specifies the output stream to receive my state information.
@return		A non-constant reference to the given output stream.
```

<a id="sym-425183"></a>

## AJARTPAncPacketHeader::SetCChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1474 · function

```
AJARTPAncPacketHeader & AJARTPAncPacketHeader::SetCChannel(void)
```

Границы Ctags · строки 1474–1474

```
1474 Записывает в mCBit значение true
1474 Возвращает *this
```

<a id="sym-425184"></a>

## AJARTPAncPacketHeader::SetYChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1480 · function

```
AJARTPAncPacketHeader & AJARTPAncPacketHeader::SetYChannel(void)
```

Границы Ctags · строки 1480–1480

```
1480 Записывает в mCBit значение false
1480 Возвращает *this
```

<a id="sym-425185"></a>

## AJARTPAncPacketHeader::SetLineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1487 · function

```
AJARTPAncPacketHeader & AJARTPAncPacketHeader::SetLineNumber(const uint16_t inLineNum)
```

Границы Ctags · строки 1487–1487

```
1487 Записывает в mLineNum значение inLineNum & 0x7FF
1487 Возвращает *this
```

<a id="sym-425186"></a>

## AJARTPAncPacketHeader::SetHorizOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1494 · function

```
AJARTPAncPacketHeader & AJARTPAncPacketHeader::SetHorizOffset(const uint16_t inHOffset)
```

Границы Ctags · строки 1494–1494

```
1494 Записывает в mHOffset значение inHOffset & 0x0FFF
1494 Возвращает *this
```

<a id="sym-425187"></a>

## AJARTPAncPacketHeader::SetStreamNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1502 · function

```
AJARTPAncPacketHeader & AJARTPAncPacketHeader::SetStreamNumber(const uint8_t inStreamNum)
```

Границы Ctags · строки 1502–1502

```
1502 Записывает в mStreamNum значение inStreamNum & 0x07F
1502 Возвращает *this
```

<a id="sym-425188"></a>

## AJARTPAncPacketHeader::SetDataStreamFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1510 · function

```
AJARTPAncPacketHeader & AJARTPAncPacketHeader::SetDataStreamFlag(const bool inFlag)
```

Границы Ctags · строки 1510–1510

```
1510 Записывает в mSBit значение inFlag
1510 Возвращает *this
```

<a id="sym-425189"></a>

## AJARTPAncPacketHeader::SetFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1517 · prototype

```
AJARTPAncPacketHeader & AJARTPAncPacketHeader::SetFrom(const AJAAncDataLoc & inLocation)
```

Комментарий исходника

```
@brief		Resets me from a given ::AJAAncDataLoc.
@param[in]	inLocation		Specifies the ::AJAAncDataLoc to reset my current state from.
@return		A non-constant reference to myself (for daisy-chaining "Set..." calls).
```

<a id="sym-425190"></a>

## AJARTPAncPacketHeader::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1524 · function

```
AJARTPAncPacketHeader & AJARTPAncPacketHeader::operator =(const AJAAncDataLoc & inRHS)
```

Возвращает результат SetFrom с аргументами inRHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1524–1524

```
1524 Возвращает SetFrom(inRHS)
```

<a id="sym-425191"></a>

## AJARTPAncPacketHeader::SetFromULWord

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1536 · prototype

```
bool AJARTPAncPacketHeader::SetFromULWord(const uint32_t inULWord)
```

Комментарий исходника

```
@brief		Resets my current state by decoding the given 4-byte header value.
@param[in]	inULWord	The 4-byte header value obtained from an RTP packet, in network-byte-order.
@return		True if successful;  otherwise false.
```

<a id="sym-425192"></a>

## AJARTPAncPacketHeader::ReadFromULWordVector

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1545 · prototype

```
bool AJARTPAncPacketHeader::ReadFromULWordVector(const ULWordSequence & inVector,const unsigned inIndex0)
```

Комментарий исходника

```
@brief		Resets my current state by decoding the 4-byte header value stored in the given ::ULWordSequence
at the given zero-based index position.
@param[in]	inVector	A ::ULWordSequence of 4-byte words, each in network-byte-order.
@param[in]	inIndex0	Specifies the position (offset) of the header word in the ::ULWordSequence.
@return		True if successful;  otherwise false.
```

<a id="sym-425193"></a>

## AJARTPAncPacketHeader::WriteToULWordVector

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1554 · prototype

```
bool AJARTPAncPacketHeader::WriteToULWordVector(ULWordSequence & outVector,const bool inReset=true) const
```

Комментарий исходника

```
@brief		Writes my 4-byte header value into the given ::ULWordSequence. The 4-byte value will be in network byte order.
@param[out]	outVector	Specifies the ::ULWordSequence to receive my 4-byte header value.
@param[in]	inReset		Optionally clears the ::ULWordSequence before appending, if true (the default).
Specify false to append my header value to the ::ULWordSequence without first clearing it.
@return		True if successful;  otherwise false.
```

<a id="sym-425194"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1571 · function

```
std::ostream & operator <<(std::ostream & inOutStrm,const AJARTPAncPacketHeader & inObj)
```

Возвращает результат inObj.Print с аргументами inOutStrm. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1571–1571

```
1571 Возвращает inObj.Print(inOutStrm)
```

<a id="sym-425195"></a>

## AJAAncillaryDataVideoStreamToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata.h, строка 1588 · function

```
AJAExport const std::string & AJAAncillaryDataVideoStreamToString(const AJAAncillaryDataVideoStream inValue,const bool inCompact=true)
```

Возвращает результат AJAAncDataChannelToString с аргументами inValue,inCompact. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1588–1591

```
1590 Возвращает AJAAncDataChannelToString(inValue,inCompact)
```

<a id="sym-425196"></a>

## AJAAncillaryData_Cea608::AJAAncillaryData_Cea608

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 21 · prototype

```
AJAAncillaryData_Cea608::AJAAncillaryData_Cea608()
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается AJAAncillaryData_Cea608 (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425197"></a>

## AJAAncillaryData_Cea608::AJAAncillaryData_Cea608

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 27 · prototype

```
AJAAncillaryData_Cea608::AJAAncillaryData_Cea608(const AJAAncillaryData_Cea608 & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone	The object to be cloned.
```

<a id="sym-425198"></a>

## AJAAncillaryData_Cea608::AJAAncillaryData_Cea608

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 33 · prototype

```
AJAAncillaryData_Cea608::AJAAncillaryData_Cea608(const AJAAncillaryData_Cea608 * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the object to be cloned.
```

<a id="sym-425199"></a>

## AJAAncillaryData_Cea608::AJAAncillaryData_Cea608

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 39 · prototype

```
AJAAncillaryData_Cea608::AJAAncillaryData_Cea608(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInData		A valid pointer to the object to be cloned.
```

<a id="sym-425200"></a>

## AJAAncillaryData_Cea608::~AJAAncillaryData_Cea608

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 41 · prototype

```
AJAAncillaryData_Cea608::~AJAAncillaryData_Cea608()
```

Реализация для этой записи пока не установлена.

<a id="sym-425201"></a>

## AJAAncillaryData_Cea608::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 43 · prototype

```
void AJAAncillaryData_Cea608::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425202"></a>

## AJAAncillaryData_Cea608::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 50 · prototype

```
AJAAncillaryData_Cea608 & AJAAncillaryData_Cea608::operator =(const AJAAncillaryData_Cea608 & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425203"></a>

## AJAAncillaryData_Cea608::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 53 · function

```
AJAAncillaryData_Cea608 * AJAAncillaryData_Cea608::Clone(void) const
```

AST · строки 53–53

```
53 Возвращает new AJAAncillaryData_Cea608 (this)
```

<a id="sym-425204"></a>

## AJAAncillaryData_Cea608::SetCEA608Bytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 62 · prototype

```
AJAStatus AJAAncillaryData_Cea608::SetCEA608Bytes(const uint8_t inByte1,const uint8_t inByte2)
```

Комментарий исходника

```
@brief		Set the CEA608 payload bytes.
@note		This function assumes the caller has already added parity.
@param[in]	inByte1		Specifies the first byte of the pair.
@param[in]	inByte2		Specifies the second byte of the pair.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425205"></a>

## AJAAncillaryData_Cea608::GetCEA608Bytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 71 · prototype

```
AJAStatus AJAAncillaryData_Cea608::GetCEA608Bytes(uint8_t & outByte1,uint8_t & outByte2,bool & outIsValid) const
```

Комментарий исходника

```
@brief		Answers with the CEA608 payload bytes.
@param[out]	outByte1		Receives the first byte of the pair (includes parity).
@param[out]	outByte2		Receives the second byte of the pair (includes parity).
@param[out]	outIsValid		Receives 'true' if returned data is valid.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425206"></a>

## AJAAncillaryData_Cea608::SetCEA608Characters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 81 · prototype

```
AJAStatus AJAAncillaryData_Cea608::SetCEA608Characters(const uint8_t inChar1,const uint8_t inChar2)
```

Комментарий исходника

```
@brief		Sets the CEA608 payload characters. Uses the least significant 7 bits of the input values
and adds odd parity.
@param[in]	inChar1		Specifies the first character of the pair.
@param[in]	inChar2		Specifies the second character of the pair.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425207"></a>

## AJAAncillaryData_Cea608::GetCEA608Characters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 90 · prototype

```
AJAStatus AJAAncillaryData_Cea608::GetCEA608Characters(uint8_t & outChar1,uint8_t & outChar2,bool & outIsValid) const
```

Комментарий исходника

```
@brief		Answers with the CEA608 payload characters.
@param[out]	outChar1	Receives the first character of the pair (after stripping odd parity).
@param[out]	outChar2	Receives the second character of the pair (after stripping odd parity).
@param[out]	outIsValid	Receives 'true' if the returned characters are valid;  otherwise 'false'.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425208"></a>

## AJAAncillaryData_Cea608::AddOddParity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 97 · prototype

```
uint8_t AJAAncillaryData_Cea608::AddOddParity(const uint8_t inValue)
```

Комментарий исходника

```
@brief		Set/Clear bit 7 of a byte to make odd parity.
@param[in]	inValue		Specifies the 7-bit input value.
@return		The least-significant 7 bits of the input byte with bit 7 set or cleared to make odd parity.
```

<a id="sym-425209"></a>

## AJAAncillaryData_Cea608::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 105 · prototype

```
std::ostream & AJAAncillaryData_Cea608::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425210"></a>

## AJAAncillaryData_Cea608::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 111 · prototype

```
AJAAncDataType AJAAncillaryData_Cea608::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncDataType if I recognize this Anc data (or AJAAncDataType_Unknown if unrecognized).
```

<a id="sym-425211"></a>

## AJAAncillaryData_Cea608::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608.h, строка 114 · prototype

```
void AJAAncillaryData_Cea608::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425212"></a>

## AJAAncillaryData_Cea608_Line21::AJAAncillaryData_Cea608_Line21

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 30 · prototype

```
AJAAncillaryData_Cea608_Line21::AJAAncillaryData_Cea608_Line21()
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается AJAAncillaryData_Cea608_Line21 (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425213"></a>

## AJAAncillaryData_Cea608_Line21::AJAAncillaryData_Cea608_Line21

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 36 · prototype

```
AJAAncillaryData_Cea608_Line21::AJAAncillaryData_Cea608_Line21(const AJAAncillaryData_Cea608_Line21 & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone	The object to be cloned.
```

<a id="sym-425214"></a>

## AJAAncillaryData_Cea608_Line21::AJAAncillaryData_Cea608_Line21

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 42 · prototype

```
AJAAncillaryData_Cea608_Line21::AJAAncillaryData_Cea608_Line21(const AJAAncillaryData_Cea608_Line21 * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the object to be cloned.
```

<a id="sym-425215"></a>

## AJAAncillaryData_Cea608_Line21::AJAAncillaryData_Cea608_Line21

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 48 · prototype

```
AJAAncillaryData_Cea608_Line21::AJAAncillaryData_Cea608_Line21(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInData		A valid pointer to the object to be cloned.
```

<a id="sym-425216"></a>

## AJAAncillaryData_Cea608_Line21::~AJAAncillaryData_Cea608_Line21

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 50 · prototype

```
AJAAncillaryData_Cea608_Line21::~AJAAncillaryData_Cea608_Line21()
```

Реализация для этой записи пока не установлена.

<a id="sym-425217"></a>

## AJAAncillaryData_Cea608_Line21::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 52 · prototype

```
void AJAAncillaryData_Cea608_Line21::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425218"></a>

## AJAAncillaryData_Cea608_Line21::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 59 · prototype

```
AJAAncillaryData_Cea608_Line21 & AJAAncillaryData_Cea608_Line21::operator =(const AJAAncillaryData_Cea608_Line21 & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425219"></a>

## AJAAncillaryData_Cea608_Line21::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 61 · function

```
AJAAncillaryData_Cea608_Line21 * AJAAncillaryData_Cea608_Line21::Clone(void) const
```

AST · строки 61–61

```
61 Возвращает new AJAAncillaryData_Cea608_Line21 (this)
```

<a id="sym-425220"></a>

## AJAAncillaryData_Cea608_Line21::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 67 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Line21::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425221"></a>

## AJAAncillaryData_Cea608_Line21::GeneratePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 74 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Line21::GeneratePayloadData(void)
```

Комментарий исходника

```
@brief		Generate the payload data from the "local" ancillary data.
@note		This method is overridden for the specific Anc data type.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425222"></a>

## AJAAncillaryData_Cea608_Line21::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 80 · prototype

```
AJAAncDataType AJAAncillaryData_Cea608_Line21::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncDataType if I recognize this Anc data (or AJAAncDataType_Unknown if unrecognized).
```

<a id="sym-425223"></a>

## AJAAncillaryData_Cea608_Line21::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 84 · prototype

```
void AJAAncillaryData_Cea608_Line21::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425224"></a>

## AJAAncillaryData_Cea608_Line21::AllocEncodeBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 85 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Line21::AllocEncodeBuffer(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425225"></a>

## AJAAncillaryData_Cea608_Line21::InitEncodeBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 96 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Line21::InitEncodeBuffer(const uint32_t inLineStartOffset,uint32_t & outDataStartOffset)
```

Комментарий исходника

```
@brief		Initializes the payload buffer with all of the "static" pixels, e.g. run-in clock, pre- and post- black, etc.
@param[in]	inLineStartOffset	Pixel count from beginning of line (buffer) to the start of the waveform.
@param[out]	outDataStartOffset	Receives the pixel count from beginning of line (buffer) to the first data pixel
(required by the AJAAncillaryData_Cea608_Line21::EncodeLine function).
@return		AJA_STATUS_SUCCESS if successful, or AJA_STATUS_FAIL if payload not allocated or wrong size.
```

<a id="sym-425226"></a>

## AJAAncillaryData_Cea608_Line21::EncodeLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 106 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Line21::EncodeLine(const uint8_t inChar1,const uint8_t inChar2,const uint32_t inDataStartOffset)
```

Комментарий исходника

```
@brief		Encode and insert the given 8-bit characters into the (already initialized) payload buffer.
@param[in]	inChar1				Specifies the 8-bit "1st" character on the line.
@param[in]	inChar2				Specifies the 8-bit "2nd" character on the line.
@param[in]	inDataStartOffset	Specifies the pixel count from beginning of line (buffer) to the first data pixel.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425227"></a>

## AJAAncillaryData_Cea608_Line21::EncodeCharacter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 114 · prototype

```
uint8_t * AJAAncillaryData_Cea608_Line21::EncodeCharacter(uint8_t * ptr,const uint8_t inChar)
```

Комментарий исходника

```
@brief		Encodes a single 8-bit character from just after the transition to the first bit until just before the transition from the last bit.
@param[in]	ptr			Pointer to the location in buffer where the encoding should start.
@param[in]	inChar		Specifies the 8-bit character to encode.
@return		Pointer to next pixel in the buffer following the end of the encoded byte.
```

<a id="sym-425228"></a>

## AJAAncillaryData_Cea608_Line21::EncodeTransition

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 124 · prototype

```
uint8_t * AJAAncillaryData_Cea608_Line21::EncodeTransition(uint8_t * ptr,const uint8_t inStartLevel,const uint8_t inEndLevel)
```

Комментарий исходника

```
@brief		Encodes a single bit transition from the "from" level to the "to" level.
@param[in]	ptr				ptr to the location in buffer where the encoding should start
@param[in]	inStartLevel	Specifies the beginning level (0=low, >0=high).
@param[in]	inEndLevel		Specifies the ending level (0=low, >0=high).
@return		Pointer to next pixel in the buffer following the end of the encoded transition.
```

<a id="sym-425229"></a>

## AJAAncillaryData_Cea608_Line21::DecodeLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 138 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Line21::DecodeLine(uint8_t & outChar1,uint8_t & outChar2,bool & outGotClock) const
```

Комментарий исходника

```
@brief		Decodes the payload to extract the two captioning characters.
The caller must check \c outGotClock to determine whether a valid CEA-608 ("Line 21")
waveform was found: lack of captioning waveform does NOT return an error!
@param[out]	outChar1	Receives data byte 1 (set to 0xFF if no clock or data is found).
@param[out]	outChar2	Receives data byte 2 (set to 0xFF if no clock or data is found).
@param[out]	outGotClock	Receives 'true' if a valid CEA-608 ("Line 21") clock waveform was found.
@return		AJA_STATUS_SUCCESS if successful, or AJA_STATUS_FAIL if payload not allocated or wrong size.
```

<a id="sym-425230"></a>

## AJAAncillaryData_Cea608_Line21::CheckDecodeClock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 148 · prototype

```
const uint8_t * AJAAncillaryData_Cea608_Line21::CheckDecodeClock(const uint8_t * pInLine,bool & outGotClock)
```

Комментарий исходника

```
@brief		Checks for the existence of a CEA-608 "analog" waveform and, if found, returns a pointer
to the start of the data bits.
@param[in]	pInLine		The start of the payload buffer.
@param[out]	outGotClock	Receives 'true' if a valid CEA-608 ("Line 21") clock waveform was found.
@return					Pointer to the middle of the first data bit (used by DecodeCharacters function).
```

<a id="sym-425231"></a>

## AJAAncillaryData_Cea608_Line21::DecodeCharacters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_line21.h, строка 161 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Line21::DecodeCharacters(const uint8_t * ptr,uint8_t & outChar1,uint8_t & outChar2)
```

Комментарий исходника

```
@brief		Decodes the two CEA-608 data characters for this line.
@param[in]	ptr			Points to the middle of the first data bit in the waveform
(i.e. the one following the '1' start bit).
@param[out]	outChar1	Receives data byte 1.
@param[out]	outChar2	Receives data byte 2.
@return		AJA_STATUS_SUCCESS if successful.
@note		This function returns the parity bit of each character in the MS bit position.
It makes no calculation or value judgment as to the correctness of the parity.
```

<a id="sym-425232"></a>

## AJAAncillaryData_Cea608_Vanc::AJAAncillaryData_Cea608_Vanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 29 · prototype

```
AJAAncillaryData_Cea608_Vanc::AJAAncillaryData_Cea608_Vanc()
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается AJAAncillaryData_Cea608_Vanc (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425233"></a>

## AJAAncillaryData_Cea608_Vanc::AJAAncillaryData_Cea608_Vanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 35 · prototype

```
AJAAncillaryData_Cea608_Vanc::AJAAncillaryData_Cea608_Vanc(const AJAAncillaryData_Cea608_Vanc & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone	The AJAAncillaryData object to be cloned.
```

<a id="sym-425234"></a>

## AJAAncillaryData_Cea608_Vanc::AJAAncillaryData_Cea608_Vanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 41 · prototype

```
AJAAncillaryData_Cea608_Vanc::AJAAncillaryData_Cea608_Vanc(const AJAAncillaryData_Cea608_Vanc * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the AJAAncillaryData object to be cloned.
```

<a id="sym-425235"></a>

## AJAAncillaryData_Cea608_Vanc::AJAAncillaryData_Cea608_Vanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 47 · prototype

```
AJAAncillaryData_Cea608_Vanc::AJAAncillaryData_Cea608_Vanc(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	Constructs me from a generic AJAAncillaryData object.
@param[in]	pInData	A valid pointer to the AJAAncillaryData object.
```

<a id="sym-425236"></a>

## AJAAncillaryData_Cea608_Vanc::~AJAAncillaryData_Cea608_Vanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 49 · prototype

```
AJAAncillaryData_Cea608_Vanc::~AJAAncillaryData_Cea608_Vanc()
```

Реализация для этой записи пока не установлена.

<a id="sym-425237"></a>

## AJAAncillaryData_Cea608_Vanc::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 51 · prototype

```
void AJAAncillaryData_Cea608_Vanc::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425238"></a>

## AJAAncillaryData_Cea608_Vanc::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 58 · prototype

```
AJAAncillaryData_Cea608_Vanc & AJAAncillaryData_Cea608_Vanc::operator =(const AJAAncillaryData_Cea608_Vanc & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425239"></a>

## AJAAncillaryData_Cea608_Vanc::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 60 · function

```
AJAAncillaryData_Cea608_Vanc * AJAAncillaryData_Cea608_Vanc::Clone(void) const
```

AST · строки 60–60

```
60 Возвращает new AJAAncillaryData_Cea608_Vanc (this)
```

<a id="sym-425240"></a>

## AJAAncillaryData_Cea608_Vanc::SetLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 68 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Vanc::SetLine(const bool inIsF2,const uint8_t inLineNum)
```

Комментарий исходника

```
@brief		Sets my SMPTE 334 (CEA608) field/line numbers.
@param[in]	inIsF2		Specifies the field number ('true' for F2, 'false' for F1).
@param[in]	inLineNum	Specifies the line number (see SMPTE 334-1 for details).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425241"></a>

## AJAAncillaryData_Cea608_Vanc::GetLineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 70 · function

```
uint16_t AJAAncillaryData_Cea608_Vanc::GetLineNumber(void) const
```

AST · строки 70–70

```
70 Возвращает m_lineNum
```

<a id="sym-425242"></a>

## AJAAncillaryData_Cea608_Vanc::IsField2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 71 · function

```
bool AJAAncillaryData_Cea608_Vanc::IsField2(void) const
```

AST · строки 71–71

```
71 Возвращает m_isF2
```

<a id="sym-425243"></a>

## AJAAncillaryData_Cea608_Vanc::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 77 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Vanc::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425244"></a>

## AJAAncillaryData_Cea608_Vanc::GeneratePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 84 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Vanc::GeneratePayloadData(void)
```

Комментарий исходника

```
@brief		Generate the payload data from my "local" ancillary data.
@note		This method is overridden for the specific Anc data type.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425245"></a>

## AJAAncillaryData_Cea608_Vanc::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 92 · prototype

```
std::ostream & AJAAncillaryData_Cea608_Vanc::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425246"></a>

## AJAAncillaryData_Cea608_Vanc::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 98 · prototype

```
AJAAncDataType AJAAncillaryData_Cea608_Vanc::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncDataType if I recognize this Anc data (or AJAAncDataType_Unknown if unrecognized).
```

<a id="sym-425247"></a>

## AJAAncillaryData_Cea608_Vanc::GetLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 101 · prototype

```
AJAStatus AJAAncillaryData_Cea608_Vanc::GetLine(uint8_t & outFieldNum,uint8_t & outLineNum) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425248"></a>

## AJAAncillaryData_Cea608_Vanc::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea608_vanc.h, строка 104 · prototype

```
void AJAAncillaryData_Cea608_Vanc::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425249"></a>

## AJAAncillaryData_Cea708::AJAAncillaryData_Cea708

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 26 · prototype

```
AJAAncillaryData_Cea708::AJAAncillaryData_Cea708()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается AJAAncillaryData_Cea708 (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425250"></a>

## AJAAncillaryData_Cea708::AJAAncillaryData_Cea708

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 32 · prototype

```
AJAAncillaryData_Cea708::AJAAncillaryData_Cea708(const AJAAncillaryData_Cea708 & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone		The object to be cloned.
```

<a id="sym-425251"></a>

## AJAAncillaryData_Cea708::AJAAncillaryData_Cea708

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 38 · prototype

```
AJAAncillaryData_Cea708::AJAAncillaryData_Cea708(const AJAAncillaryData_Cea708 * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the object to be cloned.
```

<a id="sym-425252"></a>

## AJAAncillaryData_Cea708::AJAAncillaryData_Cea708

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 44 · prototype

```
AJAAncillaryData_Cea708::AJAAncillaryData_Cea708(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInData		A valid pointer to the object to be cloned.
```

<a id="sym-425253"></a>

## AJAAncillaryData_Cea708::~AJAAncillaryData_Cea708

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 46 · prototype

```
AJAAncillaryData_Cea708::~AJAAncillaryData_Cea708()
```

Реализация для этой записи пока не установлена.

<a id="sym-425254"></a>

## AJAAncillaryData_Cea708::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 48 · prototype

```
void AJAAncillaryData_Cea708::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425255"></a>

## AJAAncillaryData_Cea708::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 55 · prototype

```
AJAAncillaryData_Cea708 & AJAAncillaryData_Cea708::operator =(const AJAAncillaryData_Cea708 & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425256"></a>

## AJAAncillaryData_Cea708::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 57 · function

```
AJAAncillaryData_Cea708 * AJAAncillaryData_Cea708::Clone(void) const
```

AST · строки 57–57

```
57 Возвращает new AJAAncillaryData_Cea708 (this)
```

<a id="sym-425257"></a>

## AJAAncillaryData_Cea708::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 63 · prototype

```
AJAStatus AJAAncillaryData_Cea708::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425258"></a>

## AJAAncillaryData_Cea708::GeneratePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 70 · prototype

```
AJAStatus AJAAncillaryData_Cea708::GeneratePayloadData(void)
```

Комментарий исходника

```
@brief		Generate the payload data from the "local" ancillary data.
@note		This method is overridden for the specific Anc data type.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425259"></a>

## AJAAncillaryData_Cea708::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 76 · prototype

```
AJAAncDataType AJAAncillaryData_Cea708::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncillaryDataType if I recognize this Anc data (or AJAAncillaryDataType_Unknown if unrecognized).
```

<a id="sym-425260"></a>

## AJAAncillaryData_Cea708::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 84 · prototype

```
std::ostream & AJAAncillaryData_Cea708::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425261"></a>

## AJAAncillaryData_Cea708::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_cea708.h, строка 87 · prototype

```
void AJAAncillaryData_Cea708::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425262"></a>

## AJAAncillaryData_FrameStatusInfo524D::AJAAncillaryData_FrameStatusInfo524D

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 27 · prototype

```
AJAAncillaryData_FrameStatusInfo524D::AJAAncillaryData_FrameStatusInfo524D()
```

Вхождение вызова · строки 27–27

```
27 В теле другой функции вызывается AJAAncillaryData_FrameStatusInfo524D (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425263"></a>

## AJAAncillaryData_FrameStatusInfo524D::AJAAncillaryData_FrameStatusInfo524D

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 33 · prototype

```
AJAAncillaryData_FrameStatusInfo524D::AJAAncillaryData_FrameStatusInfo524D(const AJAAncillaryData_FrameStatusInfo524D & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone	The AJAAncillaryData object to be cloned.
```

<a id="sym-425264"></a>

## AJAAncillaryData_FrameStatusInfo524D::AJAAncillaryData_FrameStatusInfo524D

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 39 · prototype

```
AJAAncillaryData_FrameStatusInfo524D::AJAAncillaryData_FrameStatusInfo524D(const AJAAncillaryData_FrameStatusInfo524D * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the AJAAncillaryData object to be cloned.
```

<a id="sym-425265"></a>

## AJAAncillaryData_FrameStatusInfo524D::AJAAncillaryData_FrameStatusInfo524D

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 45 · prototype

```
AJAAncillaryData_FrameStatusInfo524D::AJAAncillaryData_FrameStatusInfo524D(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	Constructs me from a generic AJAAncillaryData object.
@param[in]	pInData	A valid pointer to the AJAAncillaryData object.
```

<a id="sym-425266"></a>

## AJAAncillaryData_FrameStatusInfo524D::~AJAAncillaryData_FrameStatusInfo524D

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 47 · prototype

```
AJAAncillaryData_FrameStatusInfo524D::~AJAAncillaryData_FrameStatusInfo524D()
```

Реализация для этой записи пока не установлена.

<a id="sym-425267"></a>

## AJAAncillaryData_FrameStatusInfo524D::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 49 · prototype

```
void AJAAncillaryData_FrameStatusInfo524D::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425268"></a>

## AJAAncillaryData_FrameStatusInfo524D::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 56 · prototype

```
AJAAncillaryData_FrameStatusInfo524D & AJAAncillaryData_FrameStatusInfo524D::operator =(const AJAAncillaryData_FrameStatusInfo524D & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425269"></a>

## AJAAncillaryData_FrameStatusInfo524D::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 59 · function

```
AJAAncillaryData_FrameStatusInfo524D * AJAAncillaryData_FrameStatusInfo524D::Clone(void) const
```

AST · строки 59–59

```
59 Возвращает new AJAAncillaryData_FrameStatusInfo524D (this)
```

<a id="sym-425270"></a>

## AJAAncillaryData_FrameStatusInfo524D::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 65 · prototype

```
AJAStatus AJAAncillaryData_FrameStatusInfo524D::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425271"></a>

## AJAAncillaryData_FrameStatusInfo524D::IsRecording

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 67 · function

```
bool AJAAncillaryData_FrameStatusInfo524D::IsRecording(void) const
```

AST · строки 67–67

```
67 Возвращает m_IsRecording
```

<a id="sym-425272"></a>

## AJAAncillaryData_FrameStatusInfo524D::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 73 · prototype

```
AJAAncDataType AJAAncillaryData_FrameStatusInfo524D::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncDataType if I recognize this Anc data (or AJAAncDataType_Unknown if unrecognized).
```

<a id="sym-425273"></a>

## AJAAncillaryData_FrameStatusInfo524D::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 81 · prototype

```
std::ostream & AJAAncillaryData_FrameStatusInfo524D::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425274"></a>

## AJAAncillaryData_FrameStatusInfo524D::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo524D.h, строка 85 · prototype

```
void AJAAncillaryData_FrameStatusInfo524D::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425275"></a>

## AJAAncillaryData_FrameStatusInfo5251::AJAAncillaryData_FrameStatusInfo5251

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 26 · prototype

```
AJAAncillaryData_FrameStatusInfo5251::AJAAncillaryData_FrameStatusInfo5251()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается AJAAncillaryData_FrameStatusInfo5251 (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425276"></a>

## AJAAncillaryData_FrameStatusInfo5251::AJAAncillaryData_FrameStatusInfo5251

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 32 · prototype

```
AJAAncillaryData_FrameStatusInfo5251::AJAAncillaryData_FrameStatusInfo5251(const AJAAncillaryData_FrameStatusInfo5251 & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone	The AJAAncillaryData object to be cloned.
```

<a id="sym-425277"></a>

## AJAAncillaryData_FrameStatusInfo5251::AJAAncillaryData_FrameStatusInfo5251

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 38 · prototype

```
AJAAncillaryData_FrameStatusInfo5251::AJAAncillaryData_FrameStatusInfo5251(const AJAAncillaryData_FrameStatusInfo5251 * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the AJAAncillaryData object to be cloned.
```

<a id="sym-425278"></a>

## AJAAncillaryData_FrameStatusInfo5251::AJAAncillaryData_FrameStatusInfo5251

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 44 · prototype

```
AJAAncillaryData_FrameStatusInfo5251::AJAAncillaryData_FrameStatusInfo5251(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	Constructs me from a generic AJAAncillaryData object.
@param[in]	pInData	A valid pointer to the AJAAncillaryData object.
```

<a id="sym-425279"></a>

## AJAAncillaryData_FrameStatusInfo5251::~AJAAncillaryData_FrameStatusInfo5251

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 46 · prototype

```
AJAAncillaryData_FrameStatusInfo5251::~AJAAncillaryData_FrameStatusInfo5251()
```

Реализация для этой записи пока не установлена.

<a id="sym-425280"></a>

## AJAAncillaryData_FrameStatusInfo5251::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 48 · prototype

```
void AJAAncillaryData_FrameStatusInfo5251::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425281"></a>

## AJAAncillaryData_FrameStatusInfo5251::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 55 · prototype

```
AJAAncillaryData_FrameStatusInfo5251 & AJAAncillaryData_FrameStatusInfo5251::operator =(const AJAAncillaryData_FrameStatusInfo5251 & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425282"></a>

## AJAAncillaryData_FrameStatusInfo5251::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 58 · function

```
AJAAncillaryData_FrameStatusInfo5251 * AJAAncillaryData_FrameStatusInfo5251::Clone(void) const
```

AST · строки 58–58

```
58 Возвращает new AJAAncillaryData_FrameStatusInfo5251 (this)
```

<a id="sym-425283"></a>

## AJAAncillaryData_FrameStatusInfo5251::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 64 · prototype

```
AJAStatus AJAAncillaryData_FrameStatusInfo5251::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425284"></a>

## AJAAncillaryData_FrameStatusInfo5251::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 72 · prototype

```
std::ostream & AJAAncillaryData_FrameStatusInfo5251::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425285"></a>

## AJAAncillaryData_FrameStatusInfo5251::IsRecording

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 74 · function

```
bool AJAAncillaryData_FrameStatusInfo5251::IsRecording(void) const
```

AST · строки 74–74

```
74 Возвращает m_IsRecording
```

<a id="sym-425286"></a>

## AJAAncillaryData_FrameStatusInfo5251::IsValidFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 76 · function

```
bool AJAAncillaryData_FrameStatusInfo5251::IsValidFrame(void) const
```

AST · строки 76–76

```
76 Возвращает m_IsValidFrame
```

<a id="sym-425287"></a>

## AJAAncillaryData_FrameStatusInfo5251::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 82 · prototype

```
AJAAncDataType AJAAncillaryData_FrameStatusInfo5251::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncDataType if I recognize this Anc data (or AJAAncDataType_Unknown if unrecognized).
```

<a id="sym-425288"></a>

## AJAAncillaryData_FrameStatusInfo5251::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_framestatusinfo5251.h, строка 86 · prototype

```
void AJAAncillaryData_FrameStatusInfo5251::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425289"></a>

## AJAAncillaryData_HDR_HDR10::AJAAncillaryData_HDR_HDR10

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 24 · prototype

```
AJAAncillaryData_HDR_HDR10::AJAAncillaryData_HDR_HDR10()
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается AJAAncillaryData_HDR_HDR10 (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425290"></a>

## AJAAncillaryData_HDR_HDR10::AJAAncillaryData_HDR_HDR10

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 30 · prototype

```
AJAAncillaryData_HDR_HDR10::AJAAncillaryData_HDR_HDR10(const AJAAncillaryData_HDR_HDR10 & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone	The AJAAncillaryData object to be cloned.
```

<a id="sym-425291"></a>

## AJAAncillaryData_HDR_HDR10::AJAAncillaryData_HDR_HDR10

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 36 · prototype

```
AJAAncillaryData_HDR_HDR10::AJAAncillaryData_HDR_HDR10(const AJAAncillaryData_HDR_HDR10 * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the AJAAncillaryData object to be cloned.
```

<a id="sym-425292"></a>

## AJAAncillaryData_HDR_HDR10::AJAAncillaryData_HDR_HDR10

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 42 · prototype

```
AJAAncillaryData_HDR_HDR10::AJAAncillaryData_HDR_HDR10(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	Constructs me from a generic AJAAncillaryData object.
@param[in]	pInData	A valid pointer to the AJAAncillaryData object.
```

<a id="sym-425293"></a>

## AJAAncillaryData_HDR_HDR10::~AJAAncillaryData_HDR_HDR10

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 44 · prototype

```
AJAAncillaryData_HDR_HDR10::~AJAAncillaryData_HDR_HDR10()
```

Реализация для этой записи пока не установлена.

<a id="sym-425294"></a>

## AJAAncillaryData_HDR_HDR10::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 46 · prototype

```
void AJAAncillaryData_HDR_HDR10::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425295"></a>

## AJAAncillaryData_HDR_HDR10::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 53 · prototype

```
AJAAncillaryData_HDR_HDR10 & AJAAncillaryData_HDR_HDR10::operator =(const AJAAncillaryData_HDR_HDR10 & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425296"></a>

## AJAAncillaryData_HDR_HDR10::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 56 · function

```
AJAAncillaryData_HDR_HDR10 * AJAAncillaryData_HDR_HDR10::Clone(void) const
```

AST · строки 56–56

```
56 Возвращает new AJAAncillaryData_HDR_HDR10 (this)
```

<a id="sym-425297"></a>

## AJAAncillaryData_HDR_HDR10::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 62 · prototype

```
AJAStatus AJAAncillaryData_HDR_HDR10::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425298"></a>

## AJAAncillaryData_HDR_HDR10::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 70 · prototype

```
std::ostream & AJAAncillaryData_HDR_HDR10::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425299"></a>

## AJAAncillaryData_HDR_HDR10::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 76 · prototype

```
AJAAncDataType AJAAncillaryData_HDR_HDR10::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncDataType if I recognize this Anc data (or AJAAncDataType_Unknown if unrecognized).
```

<a id="sym-425300"></a>

## AJAAncillaryData_HDR_HDR10::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hdr10.h, строка 80 · prototype

```
void AJAAncillaryData_HDR_HDR10::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425301"></a>

## AJAAncillaryData_HDR_HLG::AJAAncillaryData_HDR_HLG

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 24 · prototype

```
AJAAncillaryData_HDR_HLG::AJAAncillaryData_HDR_HLG()
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается AJAAncillaryData_HDR_HLG (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425302"></a>

## AJAAncillaryData_HDR_HLG::AJAAncillaryData_HDR_HLG

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 30 · prototype

```
AJAAncillaryData_HDR_HLG::AJAAncillaryData_HDR_HLG(const AJAAncillaryData_HDR_HLG & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone	The AJAAncillaryData object to be cloned.
```

<a id="sym-425303"></a>

## AJAAncillaryData_HDR_HLG::AJAAncillaryData_HDR_HLG

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 36 · prototype

```
AJAAncillaryData_HDR_HLG::AJAAncillaryData_HDR_HLG(const AJAAncillaryData_HDR_HLG * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the AJAAncillaryData object to be cloned.
```

<a id="sym-425304"></a>

## AJAAncillaryData_HDR_HLG::AJAAncillaryData_HDR_HLG

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 42 · prototype

```
AJAAncillaryData_HDR_HLG::AJAAncillaryData_HDR_HLG(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	Constructs me from a generic AJAAncillaryData object.
@param[in]	pInData	A valid pointer to the AJAAncillaryData object.
```

<a id="sym-425305"></a>

## AJAAncillaryData_HDR_HLG::~AJAAncillaryData_HDR_HLG

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 44 · prototype

```
AJAAncillaryData_HDR_HLG::~AJAAncillaryData_HDR_HLG()
```

Реализация для этой записи пока не установлена.

<a id="sym-425306"></a>

## AJAAncillaryData_HDR_HLG::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 46 · prototype

```
void AJAAncillaryData_HDR_HLG::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425307"></a>

## AJAAncillaryData_HDR_HLG::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 53 · prototype

```
AJAAncillaryData_HDR_HLG & AJAAncillaryData_HDR_HLG::operator =(const AJAAncillaryData_HDR_HLG & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425308"></a>

## AJAAncillaryData_HDR_HLG::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 56 · function

```
AJAAncillaryData_HDR_HLG * AJAAncillaryData_HDR_HLG::Clone(void) const
```

AST · строки 56–56

```
56 Возвращает new AJAAncillaryData_HDR_HLG (this)
```

<a id="sym-425309"></a>

## AJAAncillaryData_HDR_HLG::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 62 · prototype

```
AJAStatus AJAAncillaryData_HDR_HLG::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425310"></a>

## AJAAncillaryData_HDR_HLG::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 70 · prototype

```
std::ostream & AJAAncillaryData_HDR_HLG::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425311"></a>

## AJAAncillaryData_HDR_HLG::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 76 · prototype

```
AJAAncDataType AJAAncillaryData_HDR_HLG::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncDataType if I recognize this Anc data (or AJAAncDataType_Unknown if unrecognized).
```

<a id="sym-425312"></a>

## AJAAncillaryData_HDR_HLG::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_hlg.h, строка 80 · prototype

```
void AJAAncillaryData_HDR_HLG::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425313"></a>

## AJAAncillaryData_HDR_SDR::AJAAncillaryData_HDR_SDR

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 24 · prototype

```
AJAAncillaryData_HDR_SDR::AJAAncillaryData_HDR_SDR()
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается AJAAncillaryData_HDR_SDR (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425314"></a>

## AJAAncillaryData_HDR_SDR::AJAAncillaryData_HDR_SDR

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 30 · prototype

```
AJAAncillaryData_HDR_SDR::AJAAncillaryData_HDR_SDR(const AJAAncillaryData_HDR_SDR & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone	The AJAAncillaryData object to be cloned.
```

<a id="sym-425315"></a>

## AJAAncillaryData_HDR_SDR::AJAAncillaryData_HDR_SDR

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 36 · prototype

```
AJAAncillaryData_HDR_SDR::AJAAncillaryData_HDR_SDR(const AJAAncillaryData_HDR_SDR * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the AJAAncillaryData object to be cloned.
```

<a id="sym-425316"></a>

## AJAAncillaryData_HDR_SDR::AJAAncillaryData_HDR_SDR

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 42 · prototype

```
AJAAncillaryData_HDR_SDR::AJAAncillaryData_HDR_SDR(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	Constructs me from a generic AJAAncillaryData object.
@param[in]	pInData	A valid pointer to the AJAAncillaryData object.
```

<a id="sym-425317"></a>

## AJAAncillaryData_HDR_SDR::~AJAAncillaryData_HDR_SDR

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 44 · prototype

```
AJAAncillaryData_HDR_SDR::~AJAAncillaryData_HDR_SDR()
```

Реализация для этой записи пока не установлена.

<a id="sym-425318"></a>

## AJAAncillaryData_HDR_SDR::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 46 · prototype

```
void AJAAncillaryData_HDR_SDR::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425319"></a>

## AJAAncillaryData_HDR_SDR::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 53 · prototype

```
AJAAncillaryData_HDR_SDR & AJAAncillaryData_HDR_SDR::operator =(const AJAAncillaryData_HDR_SDR & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425320"></a>

## AJAAncillaryData_HDR_SDR::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 56 · function

```
AJAAncillaryData_HDR_SDR * AJAAncillaryData_HDR_SDR::Clone(void) const
```

AST · строки 56–56

```
56 Возвращает new AJAAncillaryData_HDR_SDR (this)
```

<a id="sym-425321"></a>

## AJAAncillaryData_HDR_SDR::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 62 · prototype

```
AJAStatus AJAAncillaryData_HDR_SDR::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425322"></a>

## AJAAncillaryData_HDR_SDR::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 70 · prototype

```
std::ostream & AJAAncillaryData_HDR_SDR::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425323"></a>

## AJAAncillaryData_HDR_SDR::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 76 · prototype

```
AJAAncDataType AJAAncillaryData_HDR_SDR::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncDataType if I recognize this Anc data (or AJAAncDataType_Unknown if unrecognized).
```

<a id="sym-425324"></a>

## AJAAncillaryData_HDR_SDR::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_hdr_sdr.h, строка 80 · prototype

```
void AJAAncillaryData_HDR_SDR::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425325"></a>

## AJAAncillaryData_Timecode::AJAAncillaryData_Timecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 39 · prototype

```
AJAAncillaryData_Timecode::AJAAncillaryData_Timecode()
```

Вхождение вызова · строки 39–39

```
39 В теле другой функции вызывается AJAAncillaryData_Timecode (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425326"></a>

## AJAAncillaryData_Timecode::AJAAncillaryData_Timecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 40 · prototype

```
AJAAncillaryData_Timecode::AJAAncillaryData_Timecode(const AJAAncillaryData_Timecode & inClone)
```

Реализация для этой записи пока не установлена.

<a id="sym-425327"></a>

## AJAAncillaryData_Timecode::AJAAncillaryData_Timecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 41 · prototype

```
AJAAncillaryData_Timecode::AJAAncillaryData_Timecode(const AJAAncillaryData_Timecode * pClone)
```

Реализация для этой записи пока не установлена.

<a id="sym-425328"></a>

## AJAAncillaryData_Timecode::AJAAncillaryData_Timecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 42 · prototype

```
AJAAncillaryData_Timecode::AJAAncillaryData_Timecode(const AJAAncillaryData * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-425329"></a>

## AJAAncillaryData_Timecode::~AJAAncillaryData_Timecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 44 · function

```
AJAAncillaryData_Timecode::~AJAAncillaryData_Timecode()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-425330"></a>

## AJAAncillaryData_Timecode::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 46 · prototype

```
void AJAAncillaryData_Timecode::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425331"></a>

## AJAAncillaryData_Timecode::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 53 · prototype

```
AJAAncillaryData_Timecode & AJAAncillaryData_Timecode::operator =(const AJAAncillaryData_Timecode & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425332"></a>

## AJAAncillaryData_Timecode::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 55 · function

```
AJAAncillaryData_Timecode * AJAAncillaryData_Timecode::Clone(void) const
```

AST · строки 55–55

```
55 Возвращает new AJAAncillaryData_Timecode (this)
```

<a id="sym-425333"></a>

## AJAAncillaryData_Timecode::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 61 · prototype

```
AJAStatus AJAAncillaryData_Timecode::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425334"></a>

## AJAAncillaryData_Timecode::GeneratePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 69 · function

```
AJAStatus AJAAncillaryData_Timecode::GeneratePayloadData(void)
```

AST · строки 69–69

```
69 Возвращает AJA_STATUS_SUCCESS
```

<a id="sym-425335"></a>

## AJAAncillaryData_Timecode::SetTimeHexValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 81 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetTimeHexValue(const uint8_t inDigitNum,const uint8_t inHexValue,const uint8_t inMask=0x0f)
```

Комментарий исходника

```
@brief		Sets my raw "time" hex values.
@param[in]	inDigitNum	Specifies the index (0-7) of time digits in "transmission" order:
0 = 1st (frame units) digit, 1 = 2nd digit, ... 7 = last (hour tens) digit.
@param[in]	inHexValue	Specifies the hex value (least significant 4 bits) to be set.
@param[in]	inMask		Optionally specifies which bits to set: (1 = set bit to new value, 0 = retain current bit value).
Defaults to 0x0F.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425336"></a>

## AJAAncillaryData_Timecode::GetTimeHexValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 92 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetTimeHexValue(uint8_t inDigitNum,uint8_t & outHexValue,uint8_t inMask=0x0f) const
```

Комментарий исходника

```
@brief		Answers with my current raw "time" hex values.
@param[in]	inDigitNum	Specifies the index (0-7) of the time digit of interest, in "transmission" order:
0 = 1st (frame units) digit, 1 = 2nd digit, ... 7 = last (hour tens) digit.
@param[out]	outHexValue	Receives the hex value (least significant 4 bits) to be set.
@param[in]	inMask		Optionally specifies which bits to receive: (1 = set bit to new value, 0 = retain current bit value).
Defaults to 0x0F.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425337"></a>

## AJAAncillaryData_Timecode::SetTimeDigits

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 107 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetTimeDigits(const uint8_t inHourTens,const uint8_t inHourOnes,const uint8_t inMinTens,const uint8_t inMinOnes,const uint8_t inSecsTens,const uint8_t inSecsOnes,const uint8_t inFrameTens,const uint8_t inFrameOnes)
```

Комментарий исходника

```
@brief		Sets my timecode "time" using discrete BCD digits.
@param[in]	inHourTens	Specifies the hours "tens" digit value.
@param[in]	inHourOnes	Specifies the hours "ones" digit value.
@param[in]	inMinTens	Specifies the minutes "tens" digit value.
@param[in]	inMinOnes	Specifies the minutes "ones" digit value.
@param[in]	inSecsTens	Specifies the seconds "tens" digit value.
@param[in]	inSecsOnes	Specifies the seconds "ones" digit value.
@param[in]	inFrameTens	Specifies the frame "tens" digit value.
@param[in]	inFrameOnes	Specifies the frame "ones" digit value.
@note		Each digit is masked to the number of bits allotted in the payload. Note that the digit order is reversed!
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425338"></a>

## AJAAncillaryData_Timecode::GetTimeDigits

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 125 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetTimeDigits(uint8_t & outHourTens,uint8_t & outHourOnes,uint8_t & outMinTens,uint8_t & outMinOnes,uint8_t & outSecsTens,uint8_t & outSecsOnes,uint8_t & outFrameTens,uint8_t & outFrameOnes) const
```

Комментарий исходника

```
@brief		Answers with my current timecode "time" as discrete BCD digits.
@param[out]	outHourTens	Specifies the hours "tens" digit value.
@param[out]	outHourOnes	Specifies the hours "ones" digit value.
@param[out]	outMinTens	Specifies the minutes "tens" digit value.
@param[out]	outMinOnes	Specifies the minutes "ones" digit value.
@param[out]	outSecsTens	Specifies the seconds "tens" digit value.
@param[out]	outSecsOnes	Specifies the seconds "ones" digit value.
@param[out]	outFrameTens	Specifies the frame "tens" digit value.
@param[out]	outFrameOnes	Specifies the frame "ones" digit value.
@note		Each digit is masked to the number of bits allotted in the payload. Note that the digit order is reversed!
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425339"></a>

## AJAAncillaryData_Timecode::SetTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 140 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetTime(const AJAAncillaryData_Timecode_Format inFormat,const uint32_t inHours,const uint32_t inMinutes,const uint32_t inSeconds,const uint32_t inFrames)
```

Комментарий исходника

```
@brief		Sets my timecode "time" with hours, minutes, seconds, frames (in decimal, not BCD digits).
@param[in]	inFormat	Specifies a valid AJAAncillaryData_Timecode_Format.
@param[in]	inHours		Specifies the hours value, which must be less than 24.
@param[in]	inMinutes	Specifies the minutes value, which must be less than 60.
@param[in]	inSeconds	Specifies the seconds value, which must be less than 60.
@param[in]	inFrames	Specifies the frame value, which must be less than the frame rate.
@note		This method takes into account the "FieldID" bit for HFR timecode formats (e.g. p50, p59.94, p60, etc.).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425340"></a>

## AJAAncillaryData_Timecode::GetTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 153 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetTime(const AJAAncillaryData_Timecode_Format inFormat,uint32_t & outHours,uint32_t & outMinutes,uint32_t & outSeconds,uint32_t & outFrames) const
```

Комментарий исходника

```
@brief		Answers with my current timecode "time" as individual hour, minute, second, and frame components (in decimal, not BCD digits).
@param[in]	inFormat	Specifies a valid AJAAncillaryData_Timecode_Format.
@param[out]	outHours	Receives the hours value.
@param[out]	outMinutes	Receives the minutes value.
@param[out]	outSeconds	Receives the seconds value.
@param[out]	outFrames	Receives the frame value.
@note		This method takes into account the "FieldID" bit for HFR timecode formats (e.g. p50, p59.94, p60, etc.).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425341"></a>

## AJAAncillaryData_Timecode::SetTimecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 163 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetTimecode(const AJATimeCode & inTimecode,const AJATimeBase & inTimeBase,const bool inIsDropFrame)
```

Комментарий исходника

```
@brief		Sets my timecode "time" from an AJATimeCode.
@param[in]	inTimecode		Specifies the timecode.
@param[in]	inTimeBase		Specifies the time base (frame rate) associated with the specified timecode.
@param[in]	inIsDropFrame	Specify 'true' for dropframe; otherwise false.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425342"></a>

## AJAAncillaryData_Timecode::GetTimecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 171 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetTimecode(AJATimeCode & outTimecode,const AJATimeBase & inTimeBase) const
```

Комментарий исходника

```
@brief		Answers with my timecode "time" as an AJATimeCode.
@param[out]	outTimecode		Receives the timecode.
@param[in]	inTimeBase		Specifies the time base (frame rate).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425343"></a>

## AJAAncillaryData_Timecode::SetBinaryGroupHexValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 180 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetBinaryGroupHexValue(uint8_t digitNum,uint8_t hexValue,uint8_t mask=0x0f)
```

Комментарий исходника

```
@brief		Sets my raw "Binary Group" hex values.
@param[in]	digitNum	the index (0 - 7) of the Binary Group value in "transmission" order, i.e. 0 = 1st (BG1) digit, 1 = 2nd digit, ..., 7 = last (BG7) digit
@param[in]	hexValue	the hex value (ls 4 bits) to be set/get
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425344"></a>

## AJAAncillaryData_Timecode::GetBinaryGroupHexValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 181 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetBinaryGroupHexValue(uint8_t digitNum,uint8_t & hexValue,uint8_t mask=0x0f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425345"></a>

## AJAAncillaryData_Timecode::SetBinaryGroups

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 188 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetBinaryGroups(uint8_t bg8,uint8_t bg7,uint8_t bg6,uint8_t bg5,uint8_t bg4,uint8_t bg3,uint8_t bg2,uint8_t bg1)
```

Комментарий исходника

```
@brief		Sets my binary group values.
@param[in]	bg8		binary group values (only the ls 4 bits of each value are retained) - note that the BG order is reversed!)
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425346"></a>

## AJAAncillaryData_Timecode::GetBinaryGroups

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 189 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetBinaryGroups(uint8_t & bg8,uint8_t & bg7,uint8_t & bg6,uint8_t & bg5,uint8_t & bg4,uint8_t & bg3,uint8_t & bg2,uint8_t & bg1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425347"></a>

## AJAAncillaryData_Timecode::SetFieldIdFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 198 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetFieldIdFlag(bool bFlag,AJAAncillaryData_Timecode_Format tcFmt=AJAAncillaryData_Timecode_Format_Unknown)
```

Комментарий исходника

```
@brief		Sets my FieldID flag.
@param[in]	bFlag		false = field 1 (0), true = field 2 (1)
@param[in]	tcFmt	  	AJAAncillaryData_Timecode_Format associated with timecode (default is handled as 30-frame timecode).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425348"></a>

## AJAAncillaryData_Timecode::GetFieldIdFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 199 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetFieldIdFlag(bool & bFlag,AJAAncillaryData_Timecode_Format tcFmt=AJAAncillaryData_Timecode_Format_Unknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425349"></a>

## AJAAncillaryData_Timecode::SetDropFrameFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 208 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetDropFrameFlag(bool bFlag,AJAAncillaryData_Timecode_Format tcFmt=AJAAncillaryData_Timecode_Format_Unknown)
```

Комментарий исходника

```
@brief		Sets my drop frame flag.
@param[in]	bFlag		false = non-dropframe format, true = drop frame
@param[in]	tcFmt	  	AJAAncillaryData_Timecode_Format associated with timecode (default is handled as 30-frame timecode).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425350"></a>

## AJAAncillaryData_Timecode::GetDropFrameFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 209 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetDropFrameFlag(bool & bFlag,AJAAncillaryData_Timecode_Format tcFmt=AJAAncillaryData_Timecode_Format_Unknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425351"></a>

## AJAAncillaryData_Timecode::SetColorFrameFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 218 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetColorFrameFlag(bool bFlag,AJAAncillaryData_Timecode_Format tcFmt=AJAAncillaryData_Timecode_Format_Unknown)
```

Комментарий исходника

```
@brief		Sets my color frame flag.
@param[in]	bFlag		false = no relation between color frames and timecode values, true = timecode values are aligned with color frames (see SMPTE-12M).
@param[in]	tcFmt	  	AJAAncillaryData_Timecode_Format associated with timecode (default is handled as 30-frame timecode).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425352"></a>

## AJAAncillaryData_Timecode::GetColorFrameFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 219 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetColorFrameFlag(bool & bFlag,AJAAncillaryData_Timecode_Format tcFmt=AJAAncillaryData_Timecode_Format_Unknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425353"></a>

## AJAAncillaryData_Timecode::SetBinaryGroupFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 228 · prototype

```
AJAStatus AJAAncillaryData_Timecode::SetBinaryGroupFlag(const uint8_t inBGFlag,const AJAAncillaryData_Timecode_Format inFormat=AJAAncillaryData_Timecode_Format_Unknown)
```

Комментарий исходника

```
@brief		Sets my binary group flag (3 bits).
@param[in]	inBGFlag	Specifies the BG Flag value (only the least significant 3 bits are retained).
@param[in]	inFormat	Specifies the timecode format associated with timecode (default is handled as 30-frame timecode).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425354"></a>

## AJAAncillaryData_Timecode::GetBinaryGroupFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 236 · prototype

```
AJAStatus AJAAncillaryData_Timecode::GetBinaryGroupFlag(uint8_t & outBGFlag,const AJAAncillaryData_Timecode_Format inFormat=AJAAncillaryData_Timecode_Format_Unknown) const
```

Комментарий исходника

```
@brief		Answers with my current binary group flag (3 bits).
@param[out]	outBGFlag	Specifies the BG Flag value (only the least significant 3 bits are retained).
@param[in]	inFormat	Specifies the timecode format associated with timecode (default is handled as 30-frame timecode).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425355"></a>

## AJAAncillaryData_Timecode::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 242 · prototype

```
AJAAncDataType AJAAncillaryData_Timecode::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to an AJAAncillaryData instance.
@return		The AJAAncDataType if I recognize this ancillary data (or unknown if unrecognized).
```

<a id="sym-425356"></a>

## AJAAncillaryData_Timecode::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 250 · prototype

```
std::ostream & AJAAncillaryData_Timecode::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425357"></a>

## AJAAncillaryData_Timecode::TimecodeString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 255 · prototype

```
std::string AJAAncillaryData_Timecode::TimecodeString(void) const
```

Комментарий исходника

```
@return		A string containing my human-readable timecode.
```

<a id="sym-425358"></a>

## AJAAncillaryData_Timecode::GetTimecodeFormatFromTimeBase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 262 · prototype

```
AJAAncillaryData_Timecode_Format AJAAncillaryData_Timecode::GetTimecodeFormatFromTimeBase(const AJATimeBase & inTimeBase)
```

Комментарий исходника

```
@brief		Get the timecode format that matches the input timebase.
@param[in]	inTimeBase		Specifies the time base (frame rate) associated with the specified timecode.
@return		The AJAAncillaryData_Timecode_Format that corresponds to the input timebase, returns AJAAncillaryData_Timecode_Format_Unknown when no match found.
```

<a id="sym-425359"></a>

## AJAAncillaryData_Timecode::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 265 · prototype

```
void AJAAncillaryData_Timecode::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425360"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode.h, строка 315 · function

```
std::ostream & operator <<(std::ostream & inOutStream,const AJAAncillaryData_Timecode & inAncData)
```

Границы Ctags · строки 315–315

```
315 Возвращает inAncData.Print (inOutStream)
```

<a id="sym-425361"></a>

## AJAAncillaryData_Timecode_ATC::AJAAncillaryData_Timecode_ATC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 46 · prototype

```
AJAAncillaryData_Timecode_ATC::AJAAncillaryData_Timecode_ATC()
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается AJAAncillaryData_Timecode_ATC (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425362"></a>

## AJAAncillaryData_Timecode_ATC::AJAAncillaryData_Timecode_ATC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 52 · prototype

```
AJAAncillaryData_Timecode_ATC::AJAAncillaryData_Timecode_ATC(const AJAAncillaryData_Timecode_ATC & inClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	inClone	The object to be cloned.
```

<a id="sym-425363"></a>

## AJAAncillaryData_Timecode_ATC::AJAAncillaryData_Timecode_ATC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 58 · prototype

```
AJAAncillaryData_Timecode_ATC::AJAAncillaryData_Timecode_ATC(const AJAAncillaryData_Timecode_ATC * pInClone)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInClone	A valid pointer to the object to be cloned.
```

<a id="sym-425364"></a>

## AJAAncillaryData_Timecode_ATC::AJAAncillaryData_Timecode_ATC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 64 · prototype

```
AJAAncillaryData_Timecode_ATC::AJAAncillaryData_Timecode_ATC(const AJAAncillaryData * pInData)
```

Комментарий исходника

```
@brief	My copy constructor.
@param[in]	pInData		A valid pointer to the object to be cloned.
```

<a id="sym-425365"></a>

## AJAAncillaryData_Timecode_ATC::~AJAAncillaryData_Timecode_ATC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 66 · prototype

```
AJAAncillaryData_Timecode_ATC::~AJAAncillaryData_Timecode_ATC()
```

Реализация для этой записи пока не установлена.

<a id="sym-425366"></a>

## AJAAncillaryData_Timecode_ATC::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 68 · prototype

```
void AJAAncillaryData_Timecode_ATC::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425367"></a>

## AJAAncillaryData_Timecode_ATC::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 75 · prototype

```
AJAAncillaryData_Timecode_ATC & AJAAncillaryData_Timecode_ATC::operator =(const AJAAncillaryData_Timecode_ATC & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425368"></a>

## AJAAncillaryData_Timecode_ATC::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 77 · function

```
AJAAncillaryData_Timecode_ATC * AJAAncillaryData_Timecode_ATC::Clone(void) const
```

AST · строки 77–77

```
77 Возвращает new AJAAncillaryData_Timecode_ATC (this)
```

<a id="sym-425369"></a>

## AJAAncillaryData_Timecode_ATC::SetDBB1

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 86 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::SetDBB1(uint8_t dbb1)
```

Комментарий исходника

```
Set/Get the Distributed Binary Bits

@param[in]	dbb1		DBB bits 
@return					AJA_STATUS_SUCCESS
```

<a id="sym-425370"></a>

## AJAAncillaryData_Timecode_ATC::GetDBB1

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 87 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::GetDBB1(uint8_t & dbb1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425371"></a>

## AJAAncillaryData_Timecode_ATC::SetDBB2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 89 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::SetDBB2(uint8_t dbb2)
```

Реализация для этой записи пока не установлена.

<a id="sym-425372"></a>

## AJAAncillaryData_Timecode_ATC::GetDBB2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 90 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::GetDBB2(uint8_t & dbb2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425373"></a>

## AJAAncillaryData_Timecode_ATC::SetDBB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 92 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::SetDBB(uint8_t dbb1,uint8_t dbb2)
```

Реализация для этой записи пока не установлена.

<a id="sym-425374"></a>

## AJAAncillaryData_Timecode_ATC::GetDBB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 93 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::GetDBB(uint8_t & dbb1,uint8_t & dbb2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425375"></a>

## AJAAncillaryData_Timecode_ATC::SetDBB1PayloadType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 101 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::SetDBB1PayloadType(const AJAAncillaryData_Timecode_ATC_DBB1PayloadType inType)
```

Комментарий исходника

```
@brief		Sets my payload type.
@param[in]	inType		Specifies the payload type.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425376"></a>

## AJAAncillaryData_Timecode_ATC::GetDBB1PayloadType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 108 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::GetDBB1PayloadType(AJAAncillaryData_Timecode_ATC_DBB1PayloadType & outType) const
```

Комментарий исходника

```
@brief		Answers with my current payload type.
@param[out]	outType		Receives my payload type.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425377"></a>

## AJAAncillaryData_Timecode_ATC::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 114 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425378"></a>

## AJAAncillaryData_Timecode_ATC::GeneratePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 121 · prototype

```
AJAStatus AJAAncillaryData_Timecode_ATC::GeneratePayloadData(void)
```

Комментарий исходника

```
@brief		Generate the payload data from the "local" ancillary data.
@note		This method is overridden for the specific Anc data type.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425379"></a>

## AJAAncillaryData_Timecode_ATC::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 129 · prototype

```
std::ostream & AJAAncillaryData_Timecode_ATC::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425380"></a>

## AJAAncillaryData_Timecode_ATC::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 135 · prototype

```
AJAAncDataType AJAAncillaryData_Timecode_ATC::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to a base AJAAncillaryData object that contains the Anc data to inspect.
@return		AJAAncDataType if I recognize this Anc data (or AJAAncDataType_Unknown if unrecognized).
```

<a id="sym-425381"></a>

## AJAAncillaryData_Timecode_ATC::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_atc.h, строка 138 · prototype

```
void AJAAncillaryData_Timecode_ATC::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425382"></a>

## AJAAncillaryData_Timecode_VITC::AJAAncillaryData_Timecode_VITC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 44 · prototype

```
AJAAncillaryData_Timecode_VITC::AJAAncillaryData_Timecode_VITC()
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается AJAAncillaryData_Timecode_VITC (). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425383"></a>

## AJAAncillaryData_Timecode_VITC::AJAAncillaryData_Timecode_VITC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 45 · prototype

```
AJAAncillaryData_Timecode_VITC::AJAAncillaryData_Timecode_VITC(const AJAAncillaryData_Timecode_VITC & clone)
```

Реализация для этой записи пока не установлена.

<a id="sym-425384"></a>

## AJAAncillaryData_Timecode_VITC::AJAAncillaryData_Timecode_VITC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 46 · prototype

```
AJAAncillaryData_Timecode_VITC::AJAAncillaryData_Timecode_VITC(const AJAAncillaryData_Timecode_VITC * pClone)
```

Реализация для этой записи пока не установлена.

<a id="sym-425385"></a>

## AJAAncillaryData_Timecode_VITC::AJAAncillaryData_Timecode_VITC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 47 · prototype

```
AJAAncillaryData_Timecode_VITC::AJAAncillaryData_Timecode_VITC(const AJAAncillaryData * pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-425386"></a>

## AJAAncillaryData_Timecode_VITC::~AJAAncillaryData_Timecode_VITC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 49 · function

```
AJAAncillaryData_Timecode_VITC::~AJAAncillaryData_Timecode_VITC()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-425387"></a>

## AJAAncillaryData_Timecode_VITC::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 51 · prototype

```
void AJAAncillaryData_Timecode_VITC::Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425388"></a>

## AJAAncillaryData_Timecode_VITC::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 58 · prototype

```
AJAAncillaryData_Timecode_VITC & AJAAncillaryData_Timecode_VITC::operator =(const AJAAncillaryData_Timecode_VITC & inRHS)
```

Комментарий исходника

```
@brief	Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The value to be assigned to me.
@return		A reference to myself.
```

<a id="sym-425389"></a>

## AJAAncillaryData_Timecode_VITC::Clone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 60 · function

```
AJAAncillaryData_Timecode_VITC * AJAAncillaryData_Timecode_VITC::Clone(void) const
```

AST · строки 60–60

```
60 Возвращает new AJAAncillaryData_Timecode_VITC (this)
```

<a id="sym-425390"></a>

## AJAAncillaryData_Timecode_VITC::ParsePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 66 · prototype

```
AJAStatus AJAAncillaryData_Timecode_VITC::ParsePayloadData(void)
```

Комментарий исходника

```
@brief		Parses out (interprets) the "local" ancillary data from my payload data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425391"></a>

## AJAAncillaryData_Timecode_VITC::GeneratePayloadData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 73 · prototype

```
AJAStatus AJAAncillaryData_Timecode_VITC::GeneratePayloadData(void)
```

Комментарий исходника

```
@brief		Generate the payload data from the "local" ancillary data.
@note		This method is overridden for the specific Anc data type.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425392"></a>

## AJAAncillaryData_Timecode_VITC::GetVITCDataType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 75 · function

```
AJAAncillaryData_Timecode_VITC_Type AJAAncillaryData_Timecode_VITC::GetVITCDataType(void) const
```

AST · строки 75–75

```
75 Возвращает m_vitcType
```

<a id="sym-425393"></a>

## AJAAncillaryData_Timecode_VITC::SetVITCDataType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 82 · prototype

```
AJAStatus AJAAncillaryData_Timecode_VITC::SetVITCDataType(const AJAAncillaryData_Timecode_VITC_Type inType)
```

Комментарий исходника

```
@brief		Sets my VITC data type.
@param[in]	inType	Specifies my new VITC data type.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425394"></a>

## AJAAncillaryData_Timecode_VITC::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 90 · prototype

```
std::ostream & AJAAncillaryData_Timecode_VITC::Print(std::ostream & inOutStream,const bool inDetailed=false) const
```

Комментарий исходника

```
@brief		Streams a human-readable representation of me to the given output stream.
@param		inOutStream		Specifies the output stream.
@param[in]	inDetailed		Specify 'true' for a detailed representation;  otherwise use 'false' for a brief one.
@return		The given output stream.
```

<a id="sym-425395"></a>

## AJAAncillaryData_Timecode_VITC::RecognizeThisAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 97 · prototype

```
AJAAncDataType AJAAncillaryData_Timecode_VITC::RecognizeThisAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@param[in]	pInAncData	A valid pointer to an AJAAncillaryData instance.
@return		The AJAAncDataType if I recognize this ancillary data (or unknown if unrecognized).
```

<a id="sym-425396"></a>

## AJAAncillaryData_Timecode_VITC::VITCTypeToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 103 · prototype

```
std::string AJAAncillaryData_Timecode_VITC::VITCTypeToString(const AJAAncillaryData_Timecode_VITC_Type inType)
```

Комментарий исходника

```
@param[in]	inType	Specifies the VITC data type.
@return		A string containing a human-readable representation of the given VITC data type.
```

<a id="sym-425397"></a>

## AJAAncillaryData_Timecode_VITC::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 107 · prototype

```
void AJAAncillaryData_Timecode_VITC::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425398"></a>

## AJAAncillaryData_Timecode_VITC::DecodeLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 110 · prototype

```
bool AJAAncillaryData_Timecode_VITC::DecodeLine(const uint8_t * pInLine)
```

Комментарий исходника

```
Encode methods ported/stolen from ntv2vitc.cpp
```

<a id="sym-425399"></a>

## AJAAncillaryData_Timecode_VITC::EncodeLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 111 · prototype

```
AJAStatus AJAAncillaryData_Timecode_VITC::EncodeLine(uint8_t * pOutLine) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425400"></a>

## AJAAncillaryData_Timecode_VITC::DoVITCBitPair

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydata_timecode_vitc.h, строка 115 · prototype

```
void AJAAncillaryData_Timecode_VITC::DoVITCBitPair(uint8_t * pLine,uint32_t & pixelIndex,bool bPrevBit,bool bBit0,bool bBit1,bool bDropBit)
```

Реализация для этой записи пока не установлена.

<a id="sym-425401"></a>

## AJAAncillaryDataFactory::Create

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydatafactory.h, строка 29 · prototype

```
AJAAncillaryData * AJAAncillaryDataFactory::Create(const AJAAncDataType inAncType,const AJAAncillaryData & inAncData)
```

Комментарий исходника

```
@brief		Creates a new particular subtype of ::AJAAncillaryData object.
@param[in]	inAncType	Specifies the subtype of ::AJAAncillaryData object (subclass) to instantiate.
@param[in]	inAncData	Supplies an existing ::AJAAncillaryData object to clone from.
@return		A pointer to the new instance;  or NULL upon failure.
```

<a id="sym-425402"></a>

## AJAAncillaryDataFactory::Create

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydatafactory.h, строка 37 · prototype

```
AJAAncillaryData * AJAAncillaryDataFactory::Create(const AJAAncDataType inAncType,const AJAAncillaryData * pInAncData=NULL)
```

Комментарий исходника

```
@brief		Creates a new ::AJAAncillaryData object having a particular subtype.
@param[in]	inAncType	Type of ::AJAAncillaryData object (subclass) to instantiate.
@param[in]	pInAncData	Optionally supplies an existing ::AJAAncillaryData object to clone from.
@return		A pointer to the new instance;  or NULL upon failure.
```

<a id="sym-425403"></a>

## AJAAncillaryDataFactory::GuessAncillaryDataType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydatafactory.h, строка 46 · prototype

```
AJAAncDataType AJAAncillaryDataFactory::GuessAncillaryDataType(const AJAAncillaryData & inAncData)
```

Комментарий исходника

```
@brief		Given a generic ::AJAAncillaryData object, attempts to guess what kind of specific
::AJAAncillaryData object it might be from its raw packet data.
@param[in]	inAncData	An ::AJAAncillaryData object that contains "raw" packet data.
@return		The guessed ::AJAAncDataType (or ::AJAAncDataType_Unknown if no idea...).
```

<a id="sym-425404"></a>

## AJAAncillaryDataFactory::GuessAncillaryDataType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarydatafactory.h, строка 55 · prototype

```
AJAAncDataType AJAAncillaryDataFactory::GuessAncillaryDataType(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@brief		Given a generic ::AJAAncillaryData object, attempts to guess what kind of specific
::AJAAncillaryData object from its raw packet data.
@param[in]	pInAncData	A valid, non-NULL pointer to an ::AJAAncillaryData object that contains
"raw" packet data.
@return		The guessed ::AJAAncDataType (or ::AJAAncDataType_Unknown if no idea...).
```

<a id="sym-425405"></a>

## AJAAncillaryList::SetFromVANCData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 83 · prototype

```
AJAStatus AJAAncillaryList::SetFromVANCData(const NTV2Buffer & inFrameBuffer,const NTV2FormatDescriptor & inFormatDesc,AJAAncillaryList & outPackets,const uint32_t inFrameNum=0)
```

Комментарий исходника

```
@brief		Returns all packets found in the VANC lines of the given NTV2 frame buffer.
@param[in]	inFrameBuffer		Specifies the NTV2 frame buffer (or at least the portion containing the VANC lines).
@param[in]	inFormatDesc		Describes the frame buffer (pixel format, video standard, etc.).
@param[out]	outPackets			Receives the packets found.
@param[in]	inFrameNum			If non-zero, specifies/sets the frame identifier for the packets.
@return		AJA_STATUS_SUCCESS if successful.
@bug		The ::AJAAncDataLink in the ::AJAAncillaryDataLocation in each of the returned packets
is currently ::AJAAncDataLink_A, which will be incorrect if, for example, the FrameStore
that delivered the \c inFrameBuffer was sourced from the "B" link of a Dual-Link SDI source.
```

<a id="sym-425406"></a>

## AJAAncillaryList::SetFromDeviceAncBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 96 · prototype

```
AJAStatus AJAAncillaryList::SetFromDeviceAncBuffers(const NTV2Buffer & inF1AncBuffer,const NTV2Buffer & inF2AncBuffer,AJAAncillaryList & outPackets,const uint32_t inFrameNum=0)
```

Комментарий исходника

```
@brief		Returns all ancillary data packets found in the given F1 and F2 ancillary data buffers.
@param[in]	inF1AncBuffer		Specifies the F1 ancillary data buffer.
@param[in]	inF2AncBuffer		Specifies the F2 ancillary data buffer.
@param[out]	outPackets			Receives the packet list.
@param[in]	inFrameNum			If non-zero, replaces the frame identifier of new packets that have a zero frame ID.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425407"></a>

## AJAAncillaryList::SetFromDeviceAuxBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 109 · prototype

```
AJAStatus AJAAncillaryList::SetFromDeviceAuxBuffers(const NTV2Buffer & inF1AuxBuffer,const NTV2Buffer & inF2AuxBuffer,AJAAncillaryList & outPackets,const uint32_t inFrameNum=0)
```

Комментарий исходника

```
@brief		Returns all HDMI Aux data packets found in the given F1 and F2 aux data buffers.
@param[in]	inF1AuxBuffer		Specifies the F1 ancillary data buffer.
@param[in]	inF2AuxBuffer		Specifies the F2 ancillary data buffer.
@param[out]	outPackets			Receives the packet list.
@param[in]	inFrameNum			If non-zero, replaces the frame identifier of new packets that have a zero frame ID.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425408"></a>

## AJAAncillaryList::ClearAnalogAncillaryDataTypeMap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 123 · prototype

```
AJAStatus AJAAncillaryList::ClearAnalogAncillaryDataTypeMap(void)
```

Комментарий исходника

```
@brief		Clears my global Analog Ancillary Data Type map.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425409"></a>

## AJAAncillaryList::SetAnalogAncillaryDataTypeMap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 131 · prototype

```
AJAStatus AJAAncillaryList::SetAnalogAncillaryDataTypeMap(const AJAAncillaryAnalogTypeMap & inMap)
```

Комментарий исходника

```
@brief		Copies the given map to the global Analog Ancillary Data Type map.
@param[in]	inMap	The map to copy.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425410"></a>

## AJAAncillaryList::GetAnalogAncillaryDataTypeMap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 139 · prototype

```
AJAStatus AJAAncillaryList::GetAnalogAncillaryDataTypeMap(AJAAncillaryAnalogTypeMap & outMap)
```

Комментарий исходника

```
@brief		Returns a copy of the global Analog Ancillary Data Type map.
@param[out]	outMap	Receives a copy of the map.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425411"></a>

## AJAAncillaryList::SetAnalogAncillaryDataTypeForLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 149 · prototype

```
AJAStatus AJAAncillaryList::SetAnalogAncillaryDataTypeForLine(const uint16_t inLineNum,const AJAAncDataType inType)
```

Комментарий исходника

```
@brief		Sets (or changes) the map entry for the designated line to the designated type.
@param[in]	inLineNum	Specifies the frame line number to be added or changed.
@param[in]	inType		Specifies the ancillary data type to be associated with this line.
Use AJAAncDataType_Unknown to remove any associations with the line.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425412"></a>

## AJAAncillaryList::GetAnalogAncillaryDataTypeForLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 158 · prototype

```
AJAAncDataType AJAAncillaryList::GetAnalogAncillaryDataTypeForLine(const uint16_t inLineNum)
```

Комментарий исходника

```
@brief		Answers with the ancillary data type associated with the designated line.
@param[in]	inLineNum		Specifies the frame line number of interest.
@return		The ancillary data type associated with the designated line, if any;
otherwise AJAAncDataType_Unknown if the line has no association.
```

<a id="sym-425413"></a>

## AJAAncillaryList::SetIncludeZeroLengthPackets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 165 · prototype

```
void AJAAncillaryList::SetIncludeZeroLengthPackets(const bool inExclude)
```

Комментарий исходника

```
@brief		Sets whether or not zero-length packets are included or not.
@param[in]	inExclude	Specify true to exclude zero-length packets.
```

<a id="sym-425414"></a>

## AJAAncillaryList::GetExcludedZeroLengthPacketCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 166 · prototype

```
uint32_t AJAAncillaryList::GetExcludedZeroLengthPacketCount(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425415"></a>

## AJAAncillaryList::ResetExcludedZeroLengthPacketCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 167 · prototype

```
void AJAAncillaryList::ResetExcludedZeroLengthPacketCount(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425416"></a>

## AJAAncillaryList::IsIncludingZeroLengthPackets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 168 · prototype

```
bool AJAAncillaryList::IsIncludingZeroLengthPackets(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425417"></a>

## AJAAncillaryList::AJAAncillaryList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 177 · prototype

```
AJAAncillaryList::AJAAncillaryList()
```

Комментарий исходника

```
@{
```

<a id="sym-425418"></a>

## AJAAncillaryList::AJAAncillaryList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 178 · function

```
AJAAncillaryList::AJAAncillaryList(const AJAAncillaryList & inRHS)
```

AST · строки 178–178

```
178 Записывает в *this значение inRHS
```

<a id="sym-425419"></a>

## AJAAncillaryList::~AJAAncillaryList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 179 · prototype

```
AJAAncillaryList::~AJAAncillaryList()
```

Реализация для этой записи пока не установлена.

<a id="sym-425420"></a>

## AJAAncillaryList::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 186 · prototype

```
AJAAncillaryList & AJAAncillaryList::operator =(const AJAAncillaryList & inRHS)
```

Комментарий исходника

```
@brief		Assignment operator -- replaces my contents with the right-hand-side value.
@param[in]	inRHS	The list of packets to be copied into me.
@return		A non-const reference to myself.
```

<a id="sym-425421"></a>

## AJAAncillaryList::AJAAncillaryList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 195 · prototype

```
AJAAncillaryList::AJAAncillaryList(AJAAncillaryList && inRHS)
```

Комментарий исходника

```
@brief		Move-assignment constructor -- moves contents from the right-hand-side to my contents,
replacing my contents, and resets the right-hand-side.
@param[in]	inRHS	The list of packets to move into me.
@return		A non-const reference to myself.
```

<a id="sym-425422"></a>

## AJAAncillaryList::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 202 · prototype

```
AJAAncillaryList & AJAAncillaryList::operator =(AJAAncillaryList && inRHS)
```

Комментарий исходника

```
@brief		Move-assignment operator -- moves contents from the right-hand-side to my contents,
replacing my contents, and resets the right-hand-side.
@param[in]	inRHS	The list of packets to move into me.
@return		A non-const reference to myself.
```

<a id="sym-425423"></a>

## AJAAncillaryList::CountAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 216 · function

```
uint32_t AJAAncillaryList::CountAncillaryData(void) const
```

AST · строки 216–216

```
216 Возвращает uint32_t(m_ancList.size())
```

<a id="sym-425424"></a>

## AJAAncillaryList::IsEmpty

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 221 · function

```
bool AJAAncillaryList::IsEmpty(void) const
```

AST · строки 221–221

```
221 Возвращает !CountAncillaryData()
```

<a id="sym-425425"></a>

## AJAAncillaryList::GetAncillaryDataAtIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 229 · prototype

```
AJAAncillaryData * AJAAncillaryList::GetAncillaryDataAtIndex(const uint32_t inIndex) const
```

Комментарий исходника

```
@brief		Answers with the AJAAncillaryData object at the given index.
@param[in]	inIndex		Specifies the zero-based index position.
@return		The AJAAncillaryData object at the given index (or NULL if not found).
@note		I own the returned object. If my contents are cleared or I'm destroyed, the returned pointer will be invalid.
```

<a id="sym-425426"></a>

## AJAAncillaryList::CountAncillaryDataWithType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 236 · prototype

```
uint32_t AJAAncillaryList::CountAncillaryDataWithType(const AJAAncDataType inMatchType) const
```

Комментарий исходника

```
@brief		Answers with the number of AJAAncillaryData objects having the given type.
@param[in]	inMatchType		Specifies the AJAAncDataType to match.
@return		The number of AJAAncillaryData objects having the given type.
```

<a id="sym-425427"></a>

## AJAAncillaryList::GetAncillaryDataWithType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 245 · prototype

```
AJAAncillaryData * AJAAncillaryList::GetAncillaryDataWithType(const AJAAncDataType inMatchType,const uint32_t inIndex=0) const
```

Комментарий исходника

```
@brief		Answers with the AJAAncillaryData object having the given type and index.
@param[in]	inMatchType		Specifies the AJAAncDataType to match.
@param[in]	inIndex			Specifies the desired instance of the given type (use zero for the first one).
@return		The AJAAncillaryData object (or NULL if not found).
@note		The AJAAncillaryList owns the returned object. If the list gets Cleared or deleted, the returned pointer will become invalid.
```

<a id="sym-425428"></a>

## AJAAncillaryList::CountAncillaryDataWithID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 253 · prototype

```
uint32_t AJAAncillaryList::CountAncillaryDataWithID(const uint8_t inDID,const uint8_t inSID) const
```

Комментарий исходника

```
@brief		Answers with the number of AncillaryData objects having the given DataID and SecondaryID.
@param[in]	inDID	Specifies the DataID to match. Use AJAAncillaryDataWildcard_DID to match any/all DIDs.
@param[in]	inSID	Specifies the secondary ID to match. Use AJAAncillaryDataWildcard_SID to match any/all SIDs.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425429"></a>

## AJAAncillaryList::GetAncillaryDataWithID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 263 · prototype

```
AJAAncillaryData * AJAAncillaryList::GetAncillaryDataWithID(const uint8_t inDID,const uint8_t inSID,const uint32_t inIndex=0) const
```

Комментарий исходника

```
@brief		Answers with the AJAAncillaryData object having the given DataID and SecondaryID, at the given index.
@param[in]	inDID		DataID to match (use AJAAncillaryDataWildcard_DID to match "any" DID)
@param[in]	inSID		Secondary ID to match (use AJAAncillaryDataWildcard_SID to match "any" SID)
@param[in]	inIndex		Specifies which instance among those having the given DID and SID (use zero for the first one).
@return		The AJAAncillaryData object having the given DID, SID and index.
@note		The AJAAncillaryList owns the returned object. If the list gets Cleared or deleted, the returned pointer will become invalid.
```

<a id="sym-425430"></a>

## AJAAncillaryList::GetAncillaryPacketIDs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 265 · prototype

```
AJAAncPktDIDSIDSet AJAAncillaryList::GetAncillaryPacketIDs(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425431"></a>

## AJAAncillaryList::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 278 · prototype

```
AJAStatus AJAAncillaryList::Clear(void)
```

Комментарий исходника

```
@brief	Removes and frees all of my AJAAncillaryData objects.
@return	AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425432"></a>

## AJAAncillaryList::AddAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 285 · prototype

```
AJAStatus AJAAncillaryList::AddAncillaryData(const AJAAncillaryList & inPackets)
```

Комментарий исходника

```
@brief		Appends a copy of the given list's packets to me.
@param[in]	inPackets	Specifies the AJAAncillaryList containing the packets to be copied and added to me.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425433"></a>

## AJAAncillaryList::AddAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 292 · prototype

```
AJAStatus AJAAncillaryList::AddAncillaryData(const AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@brief		Appends a copy of the given AJAAncillaryData object to me.
@param[in]	pInAncData	Specifies the AJAAncillaryData object to be copied and added to me.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425434"></a>

## AJAAncillaryList::AddAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 299 · function

```
AJAStatus AJAAncillaryList::AddAncillaryData(const AJAAncillaryData & inAncData)
```

Возвращает результат AddAncillaryData с аргументами &inAncData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает AddAncillaryData(&inAncData)
```

<a id="sym-425435"></a>

## AJAAncillaryList::RemoveAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 307 · prototype

```
AJAStatus AJAAncillaryList::RemoveAncillaryData(AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@brief		Removes all copies of the AJAAncillaryData object from me.
@note		The given AJAAncillaryData object is not freed/deleted -- it's only removed from my list.
@param[in]	pInAncData	Specifies the AJAAncillaryData object to remove.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425436"></a>

## AJAAncillaryList::DeleteAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 314 · prototype

```
AJAStatus AJAAncillaryList::DeleteAncillaryData(AJAAncillaryData * pInAncData)
```

Комментарий исходника

```
@brief		Removes all copies of the AJAAncillaryData object from me and deletes the object itself.
@param[in]	pInAncData	Specifies the AJAAncillaryData object to remove and delete.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425437"></a>

## AJAAncillaryList::SortListByDID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 327 · prototype

```
AJAStatus AJAAncillaryList::SortListByDID(void)
```

Комментарий исходника

```
@brief		Sort the AncillaryDataList by DataID (DID) value.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425438"></a>

## AJAAncillaryList::SortListBySID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 333 · prototype

```
AJAStatus AJAAncillaryList::SortListBySID(void)
```

Комментарий исходника

```
@brief		Sort the AncillaryDataList by Secondary ID (SID) value.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425439"></a>

## AJAAncillaryList::SortListByLocation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 340 · prototype

```
AJAStatus AJAAncillaryList::SortListByLocation(void)
```

Комментарий исходника

```
@brief		Sort the AncillaryDataList by "location", i.e. where in the video (field, line num, HANC/VANC)
the data came from or will be inserted to.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425440"></a>

## AJAAncillaryList::Compare

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 350 · prototype

```
AJAStatus AJAAncillaryList::Compare(const AJAAncillaryList & inCompareList,const bool inIgnoreLocation=true,const bool inIgnoreChecksum=true) const
```

Комментарий исходника

```
@brief		Compares me with another list.
@param[in]	inCompareList		Specifies the other list to be compared with me.
@param[in]	inIgnoreLocation	If true, don't compare each packet's AJAAncillaryDataLocation info. Defaults to true.
@param[in]	inIgnoreChecksum	If true, don't compare each packet's checksums. Defaults to true.
@return		AJA_STATUS_SUCCESS if equal;  otherwise AJA_STATUS_FAIL.
@note		The sort order of each list, to be considered identical, must be the same.
```

<a id="sym-425441"></a>

## AJAAncillaryList::CompareWithInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 362 · prototype

```
std::string AJAAncillaryList::CompareWithInfo(const AJAAncillaryList & inCompareList,const bool inIgnoreLocation=true,const bool inIgnoreChecksum=true) const
```

Комментарий исходника

```
@brief		Compares me with another list and returns a std::string that contains a human-readable explanation
of the first difference found (if any).
@param[in]	inCompareList		Specifies the other list to be compared with me.
@param[in]	inIgnoreLocation	If true, don't compare each packet's AJAAncillaryDataLocation info. Defaults to true.
@param[in]	inIgnoreChecksum	If true, don't compare each packet's checksums. Defaults to true.
@return		A string that contains a human-readable explanation of the first difference found (if any);
or an empty string if the lists are identical.
@note		The sort order of each list, to be considered identical, must be the same.
```

<a id="sym-425442"></a>

## AJAAncillaryList::CompareWithInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 373 · prototype

```
bool AJAAncillaryList::CompareWithInfo(std::vector<std::string> & outDiffs,const AJAAncillaryList & inCompareList,const bool inIgnoreLocation=true,const bool inIgnoreChecksum=true) const
```

Комментарий исходника

```
@brief		Compares me with another packet list and answers with a list of std::strings of all per-packet differences.
@param[out]	outDiffs			Receives a list of per-packet differences. If empty, no differences were found.
@param[in]	inCompareList		Specifies the other packet list to be compared with me.
@param[in]	inIgnoreLocation	If true (the default), don't compare each packet's AJAAncillaryDataLocation info.
@param[in]	inIgnoreChecksum	If true (the default), don't compare each packet's checksums.
@return		True if the packet lists are identical;  otherwise false.
@note		The sort order of each list, to be considered identical, must be the same.
```

<a id="sym-425443"></a>

## AJAAncillaryList::GetAncillaryDataTransmitSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 390 · prototype

```
AJAStatus AJAAncillaryList::GetAncillaryDataTransmitSize(const bool inIsProgressive,const uint32_t inF2StartLine,uint32_t & outF1ByteCount,uint32_t & outF2ByteCount)
```

Комментарий исходника

```
@brief		Answers with the sizes of the buffers (one for field 1, one for field 2) needed to hold the anc data inserter
"transmit" data for all of my AJAAncillaryData objects.
@param[in]	inIsProgressive		Specify true for insertion into Progressive (transport) frames, or false for interlaced or psf.
@param[in]	inF2StartLine		For interlaced/psf frames, specifies the line number where "field 2" begins;  otherwise ignored.
@param[out]	outF1ByteCount		Receives the size (in bytes) of the buffer needed to hold the "Field 1" anc data.
@param[out]	outF2ByteCount		Receives the size (in bytes) of the buffer needed to hold the "Field 2" anc data.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425444"></a>

## AJAAncillaryList::GetAncillaryDataTransmitData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 407 · prototype

```
AJAStatus AJAAncillaryList::GetAncillaryDataTransmitData(const bool inIsProgressive,const uint32_t inF2StartLine,uint8_t * pOutF1AncData,const uint32_t inF1ByteCountMax,uint8_t * pOutF2AncData,const uint32_t inF2ByteCountMax)
```

Комментарий исходника

```
@brief		Builds one or two ancillary data buffers (one for field 1, one for field 2) with the anc data inserter
"transmit" data for all of my AJAAncillaryData objects.
@param[in]	inIsProgressive		Specify true for insertion into Progressive (transport) frames, or false for interlaced or psf.
@param[in]	inF2StartLine		For interlaced/psf frames, specifies the line number where "field 2" begins;  otherwise ignored.
@param		pOutF1AncData		Specifies the valid, non-NULL starting address of the "Field 1" ancillary data buffer.
Note that this buffer is written for Progressive frames.
@param[in]	inF1ByteCountMax	Specifies the capacity (in bytes) of the Field 1 buffer (may be larger than needed).
@param		pOutF2AncData		Specifies the valid, non-NULL starting address of the "Field 2" ancillary data buffer.
Note that this buffer is not written for Progressive frames.
@param[in]	inF2ByteCountMax	Specifies the capacity (in bytes) of the Field 2 buffer (may be larger than needed).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425445"></a>

## AJAAncillaryList::GetTransmitData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 423 · prototype

```
AJAStatus AJAAncillaryList::GetTransmitData(NTV2Buffer & F1Buffer,NTV2Buffer & F2Buffer,const bool inIsProgressive=true,const uint32_t inF2StartLine=0)
```

Комментарий исходника

```
@brief		Encodes my AJAAncillaryData packets into the given buffers in the default \ref ancgumpformat .
The buffer contents are replaced;  the unused remainder, if any, will be zeroed.
@param		F1Buffer			Specifies the buffer memory into which Field 1's anc data will be written.
@param		F2Buffer			Specifies the buffer memory into which Field 2's anc data will be written.
@param		inIsProgressive		Specify true to designate the output ancillary data stream as progressive; 
otherwise, specify false. Defaults to true (is progressive).
@param[in]	inF2StartLine		For interlaced/psf frames, specifies the line number where Field 2 begins;  otherwise ignored.
Defaults to zero (progressive). For interlaced video, see NTV2SmpteLineNumber::GetLastLine .
@note		This function has a side-effect of automatically sorting my packets by ascending location before encoding.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425446"></a>

## AJAAncillaryList::GetSDITransmitData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 426 · function

```
AJAStatus AJAAncillaryList::GetSDITransmitData(NTV2Buffer & F1Buffer,NTV2Buffer & F2Buffer,const bool inIsProgressive=true,const uint32_t inF2StartLine=0)
```

Возвращает результат GetTransmitData с аргументами F1Buffer, F2Buffer, inIsProgressive, inF2StartLine. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–428

```
428 Возвращает GetTransmitData(F1Buffer, F2Buffer, inIsProgressive, inF2StartLine)
```

<a id="sym-425447"></a>

## AJAAncillaryList::GetVANCTransmitData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 438 · prototype

```
AJAStatus AJAAncillaryList::GetVANCTransmitData(NTV2Buffer & inFrameBuffer,const NTV2FormatDescriptor & inFormatDesc)
```

Комментарий исходника

```
@brief		Writes my AJAAncillaryData objects into the given tall/taller frame buffer having the given raster/format.
@param		inFrameBuffer		Specifies the frame buffer memory on the host to modify.
@param[in]	inFormatDesc		Describes the frame buffer's raster and pixel format.
@note		Before writing, I automatically sort my packets by location.
@return		AJA_STATUS_SUCCESS if successful.
@bug		Currently ignores each packet's horizontal offset (assumes AJAAncDataHorizOffset_Anywhere).
```

<a id="sym-425448"></a>

## AJAAncillaryList::GetIPTransmitData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 454 · prototype

```
AJAStatus AJAAncillaryList::GetIPTransmitData(NTV2Buffer & F1Buffer,NTV2Buffer & F2Buffer,const bool inIsProgressive=true,const uint32_t inF2StartLine=0)
```

Комментарий исходника

```
@brief		Explicitly encodes my AJAAncillaryData packets into the given buffers in \ref ancrtpformat .
The buffer contents are replaced;  the unused remainder, if any, will be zeroed.
@param		F1Buffer			Specifies the buffer memory into which Field 1's IP/RTP data will be written.
@param		F2Buffer			Specifies the buffer memory into which Field 2's IP/RTP data will be written.
@param[in]	inIsProgressive		Specify true to designate the output ancillary data stream as progressive; 
otherwise, specify false. Defaults to true (is progressive).
@param[in]	inF2StartLine		For interlaced/psf frames, specifies the line number where Field 2 begins;  otherwise ignored.
Defaults to zero (progressive).
@note		This function has the following side-effects:
-	Sorts my packets by ascending location before encoding.
-	Calls AJAAncillaryData::GenerateTransmitData on each of my packets.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425449"></a>

## AJAAncillaryList::GetHDMITransmitData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 469 · function

```
AJAStatus AJAAncillaryList::GetHDMITransmitData(NTV2Buffer & F1Buffer,NTV2Buffer & F2Buffer,const bool inIsProgressive=true,const uint32_t inF2StartLine=0)
```

AST · строки 469–471

```
471 Возвращает AJA_STATUS_UNSUPPORTED
```

<a id="sym-425450"></a>

## AJAAncillaryList::GetIPTransmitDataLength

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 483 · prototype

```
AJAStatus AJAAncillaryList::GetIPTransmitDataLength(uint32_t & outF1ByteCount,uint32_t & outF2ByteCount,const bool inIsProgressive=true,const uint32_t inF2StartLine=0)
```

Комментарий исходника

```
@brief		Answers with the number of bytes required to store IP/RTP for my AJAAncillaryData packets in \ref ancrtpformat .
@param[out]	outF1ByteCount		Receives the requisite byte count for Field 1's IP/RTP packet data.
@param[out]	outF2ByteCount		Receives the requisite byte count for Field 1's IP/RTP packet data.
@param[in]	inIsProgressive		Specify true to designate the output ancillary data stream as progressive; 
otherwise, specify false. Defaults to true (is progressive).
@param[in]	inF2StartLine		For interlaced/psf frames, specifies the line number where Field 2 begins;  otherwise ignored.
Defaults to zero (progressive).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425451"></a>

## AJAAncillaryList::AllowMultiRTPTransmit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 491 · function

```
bool AJAAncillaryList::AllowMultiRTPTransmit(void) const
```

AST · строки 491–491

```
491 Возвращает m_xmitMultiRTP
```

<a id="sym-425452"></a>

## AJAAncillaryList::SetAllowMultiRTPTransmit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 499 · function

```
void AJAAncillaryList::SetAllowMultiRTPTransmit(const bool inAllow)
```

Выполняет присваивание m_xmitMultiRTP из inAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 499–499

```
499 Записывает в m_xmitMultiRTP значение inAllow
```

<a id="sym-425453"></a>

## AJAAncillaryList::AddReceivedAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 519 · prototype

```
AJAStatus AJAAncillaryList::AddReceivedAncillaryData(const NTV2Buffer & inReceivedData,const uint32_t inFrameNum=0)
```

Комментарий исходника

```
@brief		Parse "raw" ancillary data bytes received from hardware (ingest) -- see \ref ancgumpformat --
into separate AJAAncillaryData objects and appends them to me.
@param[in]	inReceivedData		Specifies the buffer that contains "raw" ancillary data received from an
Anc Extractor widget.
@param[in]	inFrameNum			Optionally specifies the frame identifier.
@details	For each packet parsed from the received data, AJAAncillaryDataFactory::GuessAncillaryDataType
is called to ascertain the packet's AJAAncDataType, then AJAAncillaryDataFactory::Create
is used to instantiate the specific AJAAncillaryData subclass instance.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425454"></a>

## AJAAncillaryList::AddReceivedAuxiliaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 532 · prototype

```
AJAStatus AJAAncillaryList::AddReceivedAuxiliaryData(const NTV2Buffer & inReceivedData,const uint32_t inFrameNum=0)
```

Комментарий исходника

```
@brief		Parse "raw" HDMI auxillary data bytes received from hardware (ingest) into separate
AJAAncillaryData objects and appends them to me.
@param[in]	inReceivedData		Specifies the buffer that contains "raw" auxiliary data received from an
HDMI Aux Extractor widget.
@param[in]	inFrameNum			If non-zero, replaces the frame identifier of new packets that have a zero frame ID.
@details	For each packet parsed from the received data, AJAAncillaryDataFactory::GuessAncillaryDataType
is called to ascertain the packet's AJAAncDataType, then AJAAncillaryDataFactory::Create
is used to instantiate the specific AJAAncillaryData subclass instance.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425455"></a>

## AJAAncillaryList::AddReceivedAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 543 · prototype

```
AJAStatus AJAAncillaryList::AddReceivedAncillaryData(const ULWordSequence & inReceivedData)
```

Комментарий исходника

```
@brief		Parse a "raw" RTP packet received from hardware (ingest) in network byte order into separate
AJAAncillaryData objects and appends them to me.
@param[in]	inReceivedData		The received packet words in network byte order.
@details	For each packet parsed from the received data, AJAAncillaryDataFactory::GuessAncillaryDataType
is called to ascertain the packet's AJAAncDataType, then AJAAncillaryDataFactory::Create
is used to instantiate the specific AJAAncillaryData subclass instance.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425456"></a>

## AJAAncillaryList::AddVANCData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 555 · prototype

```
AJAStatus AJAAncillaryList::AddVANCData(const UWordSequence & inPacketWords,const AJAAncillaryDataLocation & inLocation,const uint32_t inFrameNum=0)
```

Комментарий исходника

```
@brief		Adds the packet that originated in the VANC lines of an NTV2 frame buffer to my list.
@param[in]	inPacketWords		Specifies the "raw" 16-bit User Data Words of the packet to be added. The first
six elements must be 0x0000, 0x03ff, 0x03ff, DID, SDID, DC, data words, and CS.
Each word will have its upper byte masked off.
@param[in]	inLocation			Specifies where the packet was found.
@param[in]	inFrameNum			If non-zero, specifies/sets the frame identifier for the added packets.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425457"></a>

## AJAAncillaryList::AllowMultiRTPReceive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 564 · function

```
bool AJAAncillaryList::AllowMultiRTPReceive(void) const
```

AST · строки 564–564

```
564 Возвращает m_rcvMultiRTP
```

<a id="sym-425458"></a>

## AJAAncillaryList::SetAllowMultiRTPReceive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 571 · function

```
void AJAAncillaryList::SetAllowMultiRTPReceive(const bool inAllow)
```

Выполняет присваивание m_rcvMultiRTP из inAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 571–571

```
571 Записывает в m_rcvMultiRTP значение inAllow
```

<a id="sym-425459"></a>

## AJAAncillaryList::IgnoreChecksumErrors

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 579 · function

```
bool AJAAncillaryList::IgnoreChecksumErrors(void) const
```

AST · строки 579–579

```
579 Возвращает m_ignoreCS
```

<a id="sym-425460"></a>

## AJAAncillaryList::SetIgnoreChecksumErrors

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 586 · function

```
void AJAAncillaryList::SetIgnoreChecksumErrors(const bool inIgnore)
```

Выполняет присваивание m_ignoreCS из inIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 586–586

```
586 Записывает в m_ignoreCS значение inIgnore
```

<a id="sym-425461"></a>

## AJAAncillaryList::ParseAllAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 592 · prototype

```
AJAStatus AJAAncillaryList::ParseAllAncillaryData(void)
```

Комментарий исходника

```
@brief		Sends a "ParsePayloadData" command to all of my AJAAncillaryData objects.
@return		AJA_STATUS_SUCCESS if all items parse successfully;  otherwise the last failure result.
```

<a id="sym-425462"></a>

## AJAAncillaryList::AddReceivedAncillaryData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 594 · function

```
AJAStatus AJAAncillaryList::AddReceivedAncillaryData(const uint8_t * rcvData,const uint32_t rcvCnt,const uint32_t frmNum=0)
```

AST · строки 594–598

```
597 Возвращает AddReceivedAncillaryData (NTV2Buffer (rcvData, rcvCnt), frmNum)
```

<a id="sym-425463"></a>

## AJAAncillaryList::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 614 · prototype

```
std::ostream & AJAAncillaryList::Print(std::ostream & oss,const bool inDetailed=true) const
```

Комментарий исходника

```
@brief		Dumps a human-readable description of every packet in my list to the given output stream.
@param		oss				The output stream.
@param[in]	inDetailed		If true, include some of the packet data;  otherwise omit packet data.
Defaults to true.
@return		The specified output stream.
```

<a id="sym-425464"></a>

## AJAAncillaryList::StripNativeInserterGUMPPackets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 624 · prototype

```
bool AJAAncillaryList::StripNativeInserterGUMPPackets(const NTV2Buffer & inSrc,NTV2Buffer & outDst)
```

Комментарий исходника

```
@brief		Copies GUMP from inSrc to outDst buffers, but removes ATC, VPID, VITC, EDH & raw/analog packets.
@param[in]	inSrc		Specifies the source GUMP buffer.
@param		outDst		Specifies the destination buffer. It must be at least as large as inSrc.
@note		Both inSrc and outDst buffers can refer to the same buffer.
@return		True if successful; otherwise false.
```

<a id="sym-425465"></a>

## AJAAncillaryList::GetAnalogAncillaryDataType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 637 · function

```
AJAAncDataType AJAAncillaryList::GetAnalogAncillaryDataType(const AJAAncillaryData & inAncData)
```

AST · строки 637–637

```
637 Возвращает GetAnalogAncillaryDataTypeForLine(inAncData.GetLocationLineNumber())
```

<a id="sym-425466"></a>

## AJAAncillaryList::BufferHasGUMPData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 639 · function

```
bool AJAAncillaryList::BufferHasGUMPData(const NTV2Buffer & inBuffer)
```

AST · строки 639–639

```
639 Возвращает inBuffer ? inBuffer.U8(0) == 0xFF : false
```

<a id="sym-425467"></a>

## AJAAncillaryList::AddFromDeviceAncBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 649 · prototype

```
AJAStatus AJAAncillaryList::AddFromDeviceAncBuffer(const NTV2Buffer & inAncBuffer,AJAAncillaryList & outPacketList,const uint32_t inFrameNum=0)
```

Комментарий исходника

```
@brief		Appends whatever can be decoded from the given device Anc buffer to the AJAAncillaryList.
@param[in]	inAncBuffer			Specifies the Anc buffer to be parsed.
@param		outPacketList		The AJAAncillaryList to be appended to, for whatever packets are found in the buffer.
@param[in]	inFrameNum			If non-zero, replaces the frame identifier of packets that have a zero frame ID.
@note		Called by SetFromDeviceAncBuffers, once for the F1 buffer, another time for the F2 buffer.
@return		AJA_STATUS_SUCCESS if successful, including if no Anc packets are found and added to the list.
```

<a id="sym-425468"></a>

## AJAAncillaryList::AddFromDeviceAuxBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 661 · prototype

```
AJAStatus AJAAncillaryList::AddFromDeviceAuxBuffer(const NTV2Buffer & inAuxBuffer,AJAAncillaryList & outPacketList,const uint32_t inFrameNum=0)
```

Комментарий исходника

```
@brief		Appends whatever can be decoded from the given device HDIM aux buffer to the AJAAncillaryList.
@param[in]	inAuxBuffer			Specifies the Anc buffer to be parsed.
@param		outPacketList		The AJAAncillaryList to be appended to, for whatever packets are found in the buffer.
@param[in]	inFrameNum			If non-zero, replaces the frame identifier of packets that have a zero frame ID.
@note		Called by SetFromDeviceAncBuffers, once for the F1 buffer, another time for the F2 buffer.
@return		AJA_STATUS_SUCCESS if successful, including if no Anc packets are found and added to the list.
```

<a id="sym-425469"></a>

## AJAAncillaryList::GetRTPPackets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 677 · prototype

```
AJAStatus AJAAncillaryList::GetRTPPackets(AJAU32Pkts & outF1U32Pkts,AJAU32Pkts & outF2U32Pkts,AJAAncPktCounts & outF1AncCounts,AJAAncPktCounts & outF2AncCounts,const bool inIsProgressive,const uint32_t inF2StartLine)
```

Комментарий исходника

```
@brief		Answers with my F1 & F2 SMPTE anc packets encoded as RTP ULWordSequences.
The returned ULWords are already network-byte-order, ready to encapsulate into an RTP packet buffer.
@param[out]	outF1U32Pkts	Receives my F1 AJAU32Pkts, containing zero or more RTP ULWordSequences.
@param[out]	outF2U32Pkts	Receives my F1 AJAU32Pkts, containing zero or more RTP ULWordSequences.
@param[out]	outF1AncCounts	Receives my F1 SMPTE Anc packet counts for each of the returned F1 RTP packets (in outF1U32Pkts).
@param[out]	outF2AncCounts	Receives my F2 SMPTE Anc packet counts for each of the returned F2 RTP packets (in outF2U32Pkts).
@param[in]	inIsProgressive	Specify false for interlace;  true for progressive/Psf.
@param[in]	inF2StartLine	For interlaced/psf frames, specifies the line number where Field 2 begins;  otherwise ignored.
Defaults to zero (progressive).
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425470"></a>

## AJAAncillaryList::WriteRTPPackets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 696 · prototype

```
AJAStatus AJAAncillaryList::WriteRTPPackets(NTV2Buffer & theBuffer,uint32_t & outBytesWritten,const AJAU32Pkts & inRTPPkts,const AJAAncPktCounts & inAncCounts,const bool inIsF2,const bool inIsProgressive)
```

Комментарий исходника

```
@brief		Fills the buffer with the given RTP packets.
@param		theBuffer		The buffer to be filled. An empty/NULL buffer is permitted, and
will copy no data, but instead will return the byte count that
otherwise would've been written.
@param[out]	outBytesWritten	Receives the total bytes written into the buffer (or that would
be written if given a non-NULL buffer).
@param[in]	inRTPPkts		The RTP packets, a vector of zero or more RTP ULWordSequences.
@param[in]	inAncCounts		The per-RTP-packet anc packet counts.
@param[in]	inIsF2			Specify false for Field1 (or progressive or Psf);  true for Field2.
@param[in]	inIsProgressive	Specify false for interlace;  true for progressive/Psf.
@return		AJA_STATUS_SUCCESS if successful.
```

<a id="sym-425471"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 720 · function

```
std::ostream & operator <<(std::ostream & inOutStream,const AJAAncillaryList & inList)
```

Возвращает результат inList.Print с аргументами inOutStream. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 720–720

```
720 Возвращает inList.Print(inOutStream)
```

<a id="sym-425472"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 728 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const AJAU32Pkts & inPkts)
```

Комментарий исходника

```
@brief		Writes the given AJAU32Pkts object into the given output stream in a human-readable format.
@param		inOutStream		Specifies the output stream to be written.
@param[in]	inPkts			Specifies the AJAU32Pkts object to be rendered into the output stream.
@return		A non-constant reference to the specified output stream.
```

<a id="sym-425473"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajaanc/includes/ancillarylist.h, строка 736 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const AJAAncPktDIDSIDSet & inSet)
```

Комментарий исходника

```
@brief		Writes the given AJAAncPktDIDSIDSet set into the given output stream in a human-readable format.
@param		inOutStream		Specifies the output stream to be written.
@param[in]	inSet			Specifies the AJAAncPktDIDSIDSet to be rendered into the output stream.
@return		A non-constant reference to the specified output stream.
```

<a id="sym-425474"></a>

## AJAMovingAvg::AJAMovingAvg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 39 · function

```
AJAMovingAvg::AJAMovingAvg(const size_t inMaxNumSamples=kDefaultMaxNumSamples)
```

Передаёт управление reset с аргументами inMaxNumSamples. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает reset(inMaxNumSamples)
```

<a id="sym-425475"></a>

## AJAMovingAvg::addSample

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 49 · function

```
void AJAMovingAvg::addSample(const T inValue)
```

AST · строки 49–59

```
50 Объявляет — AJAAutoLock tmp(&mLock);
51 Вызывает mValues.push_front(inValue)
52 Если (mValues.size() > mSampleCapacity)
53   Вызывает mValues.pop_back()
54 Операция — mTotNumSamples++
55 Если (inValue < mMinValue)
56   Записывает в mMinValue значение inValue
57 Если (inValue > mMaxValue)
58   Записывает в mMaxValue значение inValue
```

<a id="sym-425476"></a>

## AJAMovingAvg::reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 66 · function

```
void AJAMovingAvg::reset(const size_t inMaxNumSamples=kDefaultMaxNumSamples)
```

AST · строки 66–73

```
67 Объявляет — AJAAutoLock tmp(&mLock);
68 Вызывает mValues.clear()
69 Записывает в mSampleCapacity значение inMaxNumSamples
70 Записывает в mTotNumSamples значение 0
71 Записывает в mMinValue значение largestPossibleValue()
72 Записывает в mMaxValue значение smallestPossibleValue()
```

<a id="sym-425477"></a>

## AJAMovingAvg::numStoredSamples

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 78 · function

```
size_t AJAMovingAvg::numStoredSamples(void) const
```

AST · строки 78–78

```
78 Объявляет — AJAAutoLock tmp(&mLock);
78 Возвращает mValues.size()
```

<a id="sym-425478"></a>

## AJAMovingAvg::sampleCapacity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 83 · function

```
size_t AJAMovingAvg::sampleCapacity(void) const
```

AST · строки 83–83

```
83 Объявляет — AJAAutoLock tmp(&mLock);
83 Возвращает mSampleCapacity
```

<a id="sym-425479"></a>

## AJAMovingAvg::totalSamples

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 88 · function

```
size_t AJAMovingAvg::totalSamples(void) const
```

AST · строки 88–88

```
88 Объявляет — AJAAutoLock tmp(&mLock);
88 Возвращает mTotNumSamples
```

<a id="sym-425480"></a>

## AJAMovingAvg::isValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 93 · function

```
bool AJAMovingAvg::isValid(void) const
```

AST · строки 93–93

```
93 Объявляет — AJAAutoLock tmp(&mLock);
93 Возвращает totalSamples() > 0
```

<a id="sym-425481"></a>

## AJAMovingAvg::isEmpty

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 98 · function

```
bool AJAMovingAvg::isEmpty(void) const
```

AST · строки 98–98

```
98 Объявляет — AJAAutoLock tmp(&mLock);
98 Возвращает mValues.empty()
```

<a id="sym-425482"></a>

## AJAMovingAvg::isFilled

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 103 · function

```
bool AJAMovingAvg::isFilled(void) const
```

AST · строки 103–103

```
103 Объявляет — AJAAutoLock tmp(&mLock);
103 Возвращает totalSamples() >= sampleCapacity()
```

<a id="sym-425483"></a>

## AJAMovingAvg::average

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 108 · function

```
T AJAMovingAvg::average(void) const
```

AST · строки 108–113

```
109 Объявляет — AJAAutoLock tmp(&mLock);
110 Если (isEmpty())
111   Возвращает 0
112 Возвращает sum() / T(numStoredSamples())
```

<a id="sym-425484"></a>

## AJAMovingAvg::averageF

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 118 · function

```
double AJAMovingAvg::averageF(void) const
```

AST · строки 118–123

```
119 Объявляет — AJAAutoLock tmp(&mLock);
120 Если (isEmpty())
121   Возвращает 0.0
122 Возвращает double(sum()) / double(numStoredSamples())
```

<a id="sym-425485"></a>

## AJAMovingAvg::minimum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 128 · function

```
T AJAMovingAvg::minimum(void) const
```

AST · строки 128–128

```
128 Объявляет — AJAAutoLock tmp(&mLock);
128 Возвращает mMinValue
```

<a id="sym-425486"></a>

## AJAMovingAvg::recentMinimum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 133 · function

```
T AJAMovingAvg::recentMinimum(void) const
```

AST · строки 133–141

```
135 Объявляет — T result(largestPossibleValue());
136 Объявляет — AJAAutoLock tmp(&mLock);
137 Цикл — for (auto it(mValues.begin()); it != mValues.end(); ++it)
138   Если (*it < result)
139     Записывает в result значение *it
140 Возвращает result
```

<a id="sym-425487"></a>

## AJAMovingAvg::maximum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 146 · function

```
T AJAMovingAvg::maximum(void) const
```

AST · строки 146–146

```
146 Объявляет — AJAAutoLock tmp(&mLock);
146 Возвращает mMaxValue
```

<a id="sym-425488"></a>

## AJAMovingAvg::recentMaximum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 151 · function

```
T AJAMovingAvg::recentMaximum(void) const
```

AST · строки 151–159

```
153 Объявляет — T result(smallestPossibleValue());
154 Объявляет — AJAAutoLock tmp(&mLock);
155 Цикл — for (auto it(mValues.begin()); it != mValues.end(); ++it)
156   Если (*it > result)
157     Записывает в result значение *it
158 Возвращает result
```

<a id="sym-425489"></a>

## AJAMovingAvg::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 169 · function

```
std::ostream & AJAMovingAvg::Print(std::ostream & oss,const bool inDetailed=false) const
```

Границы Ctags · строки 169–181

```
171 Объявляет — AJAAutoLock tmp(&mLock);
172 Если (isValid())
174   Если (inDetailed)
175     Операция — oss << averageF() << " (avg) for last " << numStoredSamples() << " of " << totalSamples() << " samples" << std::endl << recentMinimum() << " (min), " << recentMaximum() << " (max)"
177   Иначе
177     Операция — oss << averageF()
179 Иначе
179   Операция — oss << "n/a"
180 Возвращает oss
```

<a id="sym-425490"></a>

## AJAMovingAvg::sum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 184 · function

```
T AJAMovingAvg::sum(void) const
```

AST · строки 184–193

```
186 Объявляет — AJAAutoLock tmp(&mLock);
187 Если (isEmpty())
188   Возвращает T(0)
189 Объявляет — T result = T(0);
190 Цикл — for (auto it(mValues.begin()); it != mValues.end(); ++it)
191   Обновляет result операцией += с *it
192 Возвращает result
```

<a id="sym-425491"></a>

## AJAMovingAvg::smallestPossibleValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 195 · function

```
T AJAMovingAvg::smallestPossibleValue(void)
```

AST с фрагментами · строки 195–224

```
197 Если (typeid(T) == typeid(char))
198   Возвращает SCHAR_MIN
199 Иначе
199   Если (typeid(T) == typeid(int8_t))
200     Возвращает SCHAR_MIN
201   Иначе
201     Если (typeid(T) == typeid(uint8_t))
202       Возвращает 0
203     Иначе
203       Если (typeid(T) == typeid(int16_t))
204         Возвращает T(SHRT_MIN)
205       Иначе
205         Если (typeid(T) == typeid(uint16_t))
206           Возвращает 0
207         Иначе
207           Если (typeid(T) == typeid(int))
208             Возвращает T(INT_MIN)
209           Иначе
209             Если (typeid(T) == typeid(int32_t))
210               Возвращает T(LONG_MIN)
211             Иначе
211               Если (typeid(T) == typeid(uint32_t))
212                 Возвращает 0
213               Иначе
213                 Если (typeid(T) == typeid(int64_t))
214                   Возвращает T(LLONG_MIN)
215                 Иначе
215                   Если (typeid(T) == typeid(uint64_t))
216                     Возвращает 0
217                   Иначе
217                     Если (typeid(T) == typeid(float))
218                       Возвращает T(-FLT_MAX)
219                     Иначе
219                       Если (typeid(T) == typeid(double))
220                         Возвращает T(-DBL_MAX)
221                       Иначе
221                         Если (typeid(T) == typeid(long double))
222                           Возвращает T(-LDBL_MAX)
223 Возвращает 0
```

<a id="sym-425492"></a>

## AJAMovingAvg::largestPossibleValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 226 · function

```
T AJAMovingAvg::largestPossibleValue(void)
```

AST с фрагментами · строки 226–255

```
228 Если (typeid(T) == typeid(char))
229   Возвращает SCHAR_MAX
230 Иначе
230   Если (typeid(T) == typeid(int8_t))
231     Возвращает SCHAR_MAX
232   Иначе
232     Если (typeid(T) == typeid(uint8_t))
233       Возвращает T(UCHAR_MAX)
234     Иначе
234       Если (typeid(T) == typeid(int16_t))
235         Возвращает T(SHRT_MAX)
236       Иначе
236         Если (typeid(T) == typeid(uint16_t))
237           Возвращает T(0xFFFF)
238         Иначе
238           Если (typeid(T) == typeid(int))
239             Возвращает T(INT_MAX)
240           Иначе
240             Если (typeid(T) == typeid(int32_t))
241               Возвращает T(LONG_MAX)
242             Иначе
242               Если (typeid(T) == typeid(uint32_t))
243                 Возвращает T(0xFFFFFFFF)
244               Иначе
244                 Если (typeid(T) == typeid(int64_t))
245                   Возвращает T(LLONG_MAX)
246                 Иначе
246                   Если (typeid(T) == typeid(uint64_t))
247                     Возвращает T(0xFFFFFFFFFFFFFFFF)
248                   Иначе
248                     Если (typeid(T) == typeid(float))
249                       Возвращает T(FLT_MAX)
250                     Иначе
250                       Если (typeid(T) == typeid(double))
251                         Возвращает T(DBL_MAX)
252                       Иначе
252                         Если (typeid(T) == typeid(long double))
253                           Возвращает T(LDBL_MAX)
254 Возвращает 0
```

<a id="sym-425493"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajamovingavg.h, строка 274 · function

```
std::ostream & operator <<(std::ostream & oss,const AJAMovingAvg<T> & inAvg)
```

Границы Ctags · строки 274–278

```
276 Вызывает inAvg.Print(oss,true)
277 Возвращает oss
```

<a id="sym-425494"></a>

## Referent::Referent

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 25 · prototype

```
Referent::Referent(TRef * ptr)
```

[Разбор связанной реализации](symbols-0426.md#sym-425498)

Комментарий исходника

```
Constructor
```

<a id="sym-425495"></a>

## Referent::AddRef

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 28 · prototype

```
void Referent::AddRef()
```

Комментарий исходника

```
Reference Count Management
```

<a id="sym-425496"></a>

## Referent::RemoveRef

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 29 · prototype

```
void Referent::RemoveRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-425497"></a>

## Referent::get

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 32 · prototype

```
TRef * Referent::get() const
```

Комментарий исходника

```
Access To Underlying Object
```

<a id="sym-425498"></a>

## Referent::Referent

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 43 · function

```
Referent::Referent(TRef * ptr)
```

AST · строки 43–47

```
44 Инициализирует — : m_nCount (1), m_pointer (ptr)
46 Пустое тело функции.
```

<a id="sym-425499"></a>

## Referent::AddRef

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 51 · function

```
void Referent::AddRef(void)
```

Передаёт управление AJAAtomic::Increment с аргументами &m_nCount. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает AJAAtomic::Increment(&m_nCount)
```

<a id="sym-425500"></a>

## Referent::RemoveRef

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 58 · function

```
void Referent::RemoveRef(void)
```

AST · строки 58–69

```
60 Если (m_nCount > 0)
62   Если (AJAAtomic::Decrement(&m_nCount) == 0)
64     Операция — delete m_pointer
65     Записывает в m_pointer значение 0
66     Операция — delete this
```

<a id="sym-425501"></a>

## Referent::get

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 73 · function

```
TRef * Referent::get(void) const
```

AST · строки 73–76

```
75 Возвращает m_pointer
```

<a id="sym-425502"></a>

## AJARefPtr::AJARefPtr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 95 · prototype

```
AJARefPtr::AJARefPtr(TRef * ptr=NULL)
```

[Разбор связанной реализации](symbols-0426.md#sym-425514)

Комментарий исходника

```
Construction & Destruction
```

<a id="sym-425503"></a>

## AJARefPtr::AJARefPtr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 96 · prototype

```
AJARefPtr::AJARefPtr(const AJARefPtr<TRef> & obToCopy)
```

[Разбор связанной реализации](symbols-0426.md#sym-425515)

<a id="sym-425504"></a>

## AJARefPtr::~AJARefPtr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 97 · prototype

```
AJARefPtr::~AJARefPtr()
```

[Разбор связанной реализации](symbols-0426.md#sym-425518)

<a id="sym-425505"></a>

## AJARefPtr::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 100 · prototype

```
AJARefPtr<TRef> & AJARefPtr::operator =(const AJARefPtr<TRef> & inRHS)
```

[Разбор связанной реализации](symbols-0426.md#sym-425516)

Комментарий исходника

```
Assignment
```

<a id="sym-425506"></a>

## AJARefPtr::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 101 · prototype

```
AJARefPtr<TRef> & AJARefPtr::operator =(TRef * pobRHS)
```

[Разбор связанной реализации](symbols-0426.md#sym-425517)

<a id="sym-425507"></a>

## AJARefPtr::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 104 · prototype

```
bool AJARefPtr::operator ==(const AJARefPtr<TRef> & inRHS) const
```

[Разбор связанной реализации](symbols-0426.md#sym-425519)

Комментарий исходника

```
Comparison
```

<a id="sym-425508"></a>

## AJARefPtr::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 105 · prototype

```
bool AJARefPtr::operator !=(const AJARefPtr<TRef> & inRHS) const
```

[Разбор связанной реализации](symbols-0426.md#sym-425520)

<a id="sym-425509"></a>

## AJARefPtr::operator <

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 106 · prototype

```
bool AJARefPtr::operator <(const AJARefPtr<TRef> & inRHS) const
```

[Разбор связанной реализации](symbols-0426.md#sym-425521)

<a id="sym-425510"></a>

## AJARefPtr::operator *

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 109 · prototype

```
TRef & AJARefPtr::operator *() const
```

[Разбор связанной реализации](symbols-0426.md#sym-425522)

Комментарий исходника

```
Dereferencing
```

<a id="sym-425511"></a>

## AJARefPtr::operator ->

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 110 · prototype

```
TRef * AJARefPtr::operator ->() const
```

[Разбор связанной реализации](symbols-0426.md#sym-425523)

<a id="sym-425512"></a>

## AJARefPtr::get

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 111 · prototype

```
TRef * AJARefPtr::get() const
```

[Разбор связанной реализации](symbols-0426.md#sym-425524)

<a id="sym-425513"></a>

## AJARefPtr::operator bool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 114 · prototype

```
AJARefPtr::operator bool() const
```

[Разбор связанной реализации](symbols-0426.md#sym-425525)

Комментарий исходника

```
Testing
```

<a id="sym-425514"></a>

## AJARefPtr::AJARefPtr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 123 · function

```
AJARefPtr::AJARefPtr(TRef * ptr)
```

AST · строки 123–125

```
123 Инициализирует — : m_pRef (new Referent <element_type> (ptr))
124 Пустое тело функции.
```

<a id="sym-425515"></a>

## AJARefPtr::AJARefPtr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 129 · function

```
AJARefPtr::AJARefPtr(const AJARefPtr<TRef> & obToCopy)
```

AST · строки 129–132

```
129 Инициализирует — : m_pRef (obToCopy.m_pRef)
131 Вызывает m_pRef->AddRef ()
```

<a id="sym-425516"></a>

## AJARefPtr::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 136 · function

```
AJARefPtr<TRef> & AJARefPtr::operator =(const AJARefPtr<TRef> & inRHS)
```

Границы Ctags · строки 136–146

```
138 Если (*this != inRHS)
140   Если (m_pRef)
141     Вызывает m_pRef->RemoveRef ()
142   Записывает в m_pRef значение inRHS.m_pRef
143   Вызывает m_pRef->AddRef ()
145 Возвращает *this
```

<a id="sym-425517"></a>

## AJARefPtr::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 150 · function

```
AJARefPtr<TRef> & AJARefPtr::operator =(TRef * pobRHS)
```

Границы Ctags · строки 150–159

```
152 Если (pobRHS != get ())
154   Если (m_pRef)
155     Вызывает m_pRef->RemoveRef ()
156   Записывает в m_pRef значение new Referent <element_type> (pobRHS)
158 Возвращает *this
```

<a id="sym-425518"></a>

## AJARefPtr::~AJARefPtr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 163 · function

```
AJARefPtr::~AJARefPtr()
```

AST · строки 163–166

```
165 Вызывает m_pRef->RemoveRef ()
```

<a id="sym-425519"></a>

## AJARefPtr::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 170 · function

```
bool AJARefPtr::operator ==(const AJARefPtr<TRef> & inRHS) const
```

AST · строки 170–173

```
172 Возвращает get() == inRHS.get()
```

<a id="sym-425520"></a>

## AJARefPtr::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 177 · function

```
bool AJARefPtr::operator !=(const AJARefPtr<TRef> & inRHS) const
```

AST · строки 177–180

```
179 Возвращает get() != inRHS.get ()
```

<a id="sym-425521"></a>

## AJARefPtr::operator <

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 184 · function

```
bool AJARefPtr::operator <(const AJARefPtr<TRef> & inRHS) const
```

AST · строки 184–187

```
186 Возвращает get() < inRHS.get ()
```

<a id="sym-425522"></a>

## AJARefPtr::operator *

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 191 · function

```
TRef & AJARefPtr::operator *() const
```

Границы Ctags · строки 191–194

```
193 Возвращает *(m_pRef->get())
```

<a id="sym-425523"></a>

## AJARefPtr::operator ->

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 198 · function

```
TRef * AJARefPtr::operator ->() const
```

AST · строки 198–201

```
200 Возвращает m_pRef ? m_pRef->get () : NULL
```

<a id="sym-425524"></a>

## AJARefPtr::get

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 205 · function

```
TRef * AJARefPtr::get() const
```

AST · строки 205–208

```
207 Возвращает m_pRef ? m_pRef->get () : NULL
```

<a id="sym-425525"></a>

## AJARefPtr::operator bool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/ajarefptr.h, строка 212 · function

```
AJARefPtr::operator bool() const
```

Границы Ctags · строки 212–215

```
214 Возвращает m_pRef && m_pRef->get () != 0
```

<a id="sym-425526"></a>

## AJA_GenerateAudioTone

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/audioutilities.h, строка 15 · prototype

```
uint32_t AJA_EXPORT AJA_GenerateAudioTone(uint32_t * audioBuffer,uint32_t numSamples,uint32_t numChannels,uint32_t numBits,uint32_t & cycleSample,double sampleRate,double * amplitude,double * frequency,bool endianConvert)
```

Реализация для этой записи пока не установлена.

<a id="sym-425527"></a>

## AJABuffer::AJABuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 19 · prototype

```
AJABuffer::AJABuffer()
```

Вхождение вызова · строки 19–19

```
19 В теле другой функции вызывается AJABuffer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425528"></a>

## AJABuffer::~AJABuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 20 · prototype

```
AJABuffer::~AJABuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-425529"></a>

## AJABuffer::AttachBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 30 · prototype

```
AJAStatus AJABuffer::AttachBuffer(uint8_t * pBuffer,size_t size)
```

Комментарий исходника

```
Attach a preallocated buffer.

@param[in]	pBuffer				Address of the memory to attach.
@param[in]	size				Size of the memory region.
@return		AJA_STATUS_SUCCESS	Buffer successfully attached
			AJA_STATUS_FAIL	Attach failed
```

<a id="sym-425530"></a>

## AJABuffer::AllocateBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 41 · prototype

```
AJAStatus AJABuffer::AllocateBuffer(size_t size,size_t alignment=0,char * pName=NULL)
```

Комментарий исходника

```
Allocate memory from the system.

@param[in]	size				Size of the memory buffer.
@param[in]	alignment			Memory buffer alignment in bytes.
@param[in]	pName				Name of shared memory buffer to attach.
@return		AJA_STATUS_SUCCESS	Buffer successfully allocated
			AJA_STATUS_FAIL	Allocation failed
```

<a id="sym-425531"></a>

## AJABuffer::FreeBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 49 · prototype

```
AJAStatus AJABuffer::FreeBuffer()
```

Комментарий исходника

```
Free allocated memory back to the system

@return		AJA_STATUS_SUCCESS	Buffer successfully freed
			AJA_STATUS_FAIL		Free failed
```

<a id="sym-425532"></a>

## AJABuffer::GetBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 56 · prototype

```
uint8_t * AJABuffer::GetBuffer()
```

Комментарий исходника

```
Get the buffer address.

@return		Address of the buffer.
```

<a id="sym-425533"></a>

## AJABuffer::GetUINT32Buffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 58 · prototype

```
uint32_t * AJABuffer::GetUINT32Buffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-425534"></a>

## AJABuffer::GetBufferSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 65 · prototype

```
size_t AJABuffer::GetBufferSize()
```

Комментарий исходника

```
Get the buffer size.

@return		Size of the buffer.
```

<a id="sym-425535"></a>

## AJABuffer::GetBufferAlignment

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 72 · prototype

```
size_t AJABuffer::GetBufferAlignment()
```

Комментарий исходника

```
Get the buffer alignment.

@return		Alignment of the buffer in bytes.
```

<a id="sym-425536"></a>

## AJABuffer::GetBufferName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 79 · prototype

```
const char * AJABuffer::GetBufferName()
```

Комментарий исходника

```
Get the name of the shared buffer.

@return		Name of the shared buffer, NULL if not shared.
```

<a id="sym-425537"></a>

## AJABuffer::SetDataOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 88 · prototype

```
AJAStatus AJABuffer::SetDataOffset(size_t offset)
```

Комментарий исходника

```
Set the offset of the data in the buffer.

@param[in]	offset					Offset of the data.
@return		AJA_STATUS_SUCCESS		Data offset set
			AJA_STATUS_RANGE		Data offset + data size > buffer size
```

<a id="sym-425538"></a>

## AJABuffer::GetDataOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 95 · prototype

```
size_t AJABuffer::GetDataOffset()
```

Комментарий исходника

```
Get the offset of the data in the buffer.

@return		Offset of the data.
```

<a id="sym-425539"></a>

## AJABuffer::SetDataSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 104 · prototype

```
AJAStatus AJABuffer::SetDataSize(size_t size)
```

Комментарий исходника

```
Set the size of the data region in the buffer

@param[in]	size					Size of the data.
@return		AJA_STATUS_SUCCESS		Size set
			AJA_STATUS_RANGE		Data offset + data size > buffer size
```

<a id="sym-425540"></a>

## AJABuffer::GetDataSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 111 · prototype

```
size_t AJABuffer::GetDataSize()
```

Комментарий исходника

```
Get the size of the data region in the buffer.

@return		Size of the data.
```

<a id="sym-425541"></a>

## AJABuffer::GetData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 118 · prototype

```
uint8_t * AJABuffer::GetData()
```

Комментарий исходника

```
Get the address of the data region in the buffer.

@return		Address of the data.
```

<a id="sym-425542"></a>

## AJABuffer::ComputeAlignment

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/buffer.h, строка 122 · prototype

```
void AJABuffer::ComputeAlignment()
```

Реализация для этой записи пока не установлена.

<a id="sym-425543"></a>

## AJAByteStream::AJAByteStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 17 · prototype

```
AJAByteStream::AJAByteStream(void * buf=NULL,size_t pos=0)
```

[Разбор связанной реализации](symbols-0426.md#sym-425567)

<a id="sym-425544"></a>

## AJAByteStream::Pos

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 19 · prototype

```
size_t AJAByteStream::Pos() const
```

[Разбор связанной реализации](symbols-0426.md#sym-425568)

<a id="sym-425545"></a>

## AJAByteStream::Buffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 20 · prototype

```
void * AJAByteStream::Buffer() const
```

[Разбор связанной реализации](symbols-0426.md#sym-425569)

<a id="sym-425546"></a>

## AJAByteStream::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 22 · prototype

```
void AJAByteStream::Reset()
```

[Разбор связанной реализации](symbols-0426.md#sym-425570)

<a id="sym-425547"></a>

## AJAByteStream::Seek

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 23 · prototype

```
void AJAByteStream::Seek(size_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425571)

<a id="sym-425548"></a>

## AJAByteStream::SeekFwd

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 24 · prototype

```
void AJAByteStream::SeekFwd(size_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425572)

<a id="sym-425549"></a>

## AJAByteStream::SeekRev

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 25 · prototype

```
void AJAByteStream::SeekRev(size_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425573)

<a id="sym-425550"></a>

## AJAByteStream::Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 27 · prototype

```
void AJAByteStream::Set(uint8_t val,size_t bytes)
```

[Разбор связанной реализации](symbols-0426.md#sym-425574)

<a id="sym-425551"></a>

## AJAByteStream::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 28 · prototype

```
void AJAByteStream::Write(const void * buf,size_t bytes)
```

[Разбор связанной реализации](symbols-0426.md#sym-425575)

<a id="sym-425552"></a>

## AJAByteStream::Write8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 29 · prototype

```
void AJAByteStream::Write8(uint8_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425576)

<a id="sym-425553"></a>

## AJAByteStream::Write16LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 30 · prototype

```
void AJAByteStream::Write16LE(uint16_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425577)

<a id="sym-425554"></a>

## AJAByteStream::Write16BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 31 · prototype

```
void AJAByteStream::Write16BE(uint16_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425578)

<a id="sym-425555"></a>

## AJAByteStream::Write32LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 32 · prototype

```
void AJAByteStream::Write32LE(uint32_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425579)

<a id="sym-425556"></a>

## AJAByteStream::Write32BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 33 · prototype

```
void AJAByteStream::Write32BE(uint32_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425580)

<a id="sym-425557"></a>

## AJAByteStream::Write64LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 34 · prototype

```
void AJAByteStream::Write64LE(uint64_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425581)

<a id="sym-425558"></a>

## AJAByteStream::Write64BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 35 · prototype

```
void AJAByteStream::Write64BE(uint64_t val)
```

[Разбор связанной реализации](symbols-0426.md#sym-425582)

<a id="sym-425559"></a>

## AJAByteStream::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 37 · prototype

```
void AJAByteStream::Read(void * buf,size_t LEn)
```

[Разбор связанной реализации](symbols-0426.md#sym-425583)

<a id="sym-425560"></a>

## AJAByteStream::Read8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 38 · prototype

```
uint8_t AJAByteStream::Read8()
```

[Разбор связанной реализации](symbols-0426.md#sym-425584)

<a id="sym-425561"></a>

## AJAByteStream::Read16LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 39 · prototype

```
uint16_t AJAByteStream::Read16LE()
```

[Разбор связанной реализации](symbols-0426.md#sym-425585)

<a id="sym-425562"></a>

## AJAByteStream::Read16BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 40 · prototype

```
uint16_t AJAByteStream::Read16BE()
```

[Разбор связанной реализации](symbols-0426.md#sym-425586)

<a id="sym-425563"></a>

## AJAByteStream::Read32LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 41 · prototype

```
uint32_t AJAByteStream::Read32LE()
```

[Разбор связанной реализации](symbols-0426.md#sym-425587)

<a id="sym-425564"></a>

## AJAByteStream::Read32BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 42 · prototype

```
uint32_t AJAByteStream::Read32BE()
```

[Разбор связанной реализации](symbols-0426.md#sym-425588)

<a id="sym-425565"></a>

## AJAByteStream::Read64LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 43 · prototype

```
uint64_t AJAByteStream::Read64LE()
```

[Разбор связанной реализации](symbols-0426.md#sym-425589)

<a id="sym-425566"></a>

## AJAByteStream::Read64BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 44 · prototype

```
uint64_t AJAByteStream::Read64BE()
```

[Разбор связанной реализации](symbols-0426.md#sym-425590)

<a id="sym-425567"></a>

## AJAByteStream::AJAByteStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 51 · function

```
AJAByteStream::AJAByteStream(void * buf,size_t pos)
```

AST · строки 51–53

```
51 Инициализирует — : b((uint8_t *)buf)
52 Вызывает Seek(pos)
```

<a id="sym-425568"></a>

## AJAByteStream::Pos

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 55 · function

```
size_t AJAByteStream::Pos() const
```

AST · строки 55–57

```
56 Возвращает (size_t)(c - b)
```

<a id="sym-425569"></a>

## AJAByteStream::Buffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 59 · function

```
void * AJAByteStream::Buffer() const
```

AST · строки 59–61

```
60 Возвращает b
```

<a id="sym-425570"></a>

## AJAByteStream::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 63 · function

```
void AJAByteStream::Reset()
```

AST · строки 63–66

```
64 Записывает в c значение b
65 Завершает вызов без значения
```

<a id="sym-425571"></a>

## AJAByteStream::Seek

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 68 · function

```
void AJAByteStream::Seek(size_t val)
```

AST · строки 68–71

```
69 Записывает в c значение b + val
70 Завершает вызов без значения
```

<a id="sym-425572"></a>

## AJAByteStream::SeekFwd

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 73 · function

```
void AJAByteStream::SeekFwd(size_t val)
```

AST · строки 73–76

```
74 Обновляет c операцией += с val
75 Завершает вызов без значения
```

<a id="sym-425573"></a>

## AJAByteStream::SeekRev

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 78 · function

```
void AJAByteStream::SeekRev(size_t val)
```

AST · строки 78–81

```
79 Обновляет c операцией -= с val
80 Завершает вызов без значения
```

<a id="sym-425574"></a>

## AJAByteStream::Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 83 · function

```
void AJAByteStream::Set(uint8_t val,size_t bytes)
```

AST · строки 83–87

```
84 Объявляет — uint8_t *last = c + bytes;
85 Цикл с условием — while(c != last)
85   Записывает в *c++ значение val
86 Завершает вызов без значения
```

<a id="sym-425575"></a>

## AJAByteStream::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 89 · function

```
void AJAByteStream::Write(const void * buf,size_t bytes)
```

AST · строки 89–93

```
90 Вызывает memcpy(c, buf, bytes)
91 Обновляет c операцией += с bytes
92 Завершает вызов без значения
```

<a id="sym-425576"></a>

## AJAByteStream::Write8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 95 · function

```
void AJAByteStream::Write8(uint8_t val)
```

AST · строки 95–98

```
96 Записывает в *c++ значение val
97 Завершает вызов без значения
```

<a id="sym-425577"></a>

## AJAByteStream::Write16LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 100 · function

```
void AJAByteStream::Write16LE(uint16_t val)
```

AST · строки 100–105

```
101 Записывает в c[0] значение val & 0xFF
102 Записывает в c[1] значение (val >> 8) & 0xFF
103 Обновляет c операцией += с 2
104 Завершает вызов без значения
```

<a id="sym-425578"></a>

## AJAByteStream::Write16BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 107 · function

```
void AJAByteStream::Write16BE(uint16_t val)
```

AST · строки 107–112

```
108 Записывает в c[0] значение (val >> 8) & 0xFF
109 Записывает в c[1] значение val & 0xFF
110 Обновляет c операцией += с 2
111 Завершает вызов без значения
```

<a id="sym-425579"></a>

## AJAByteStream::Write32LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 114 · function

```
void AJAByteStream::Write32LE(uint32_t val)
```

AST · строки 114–121

```
115 Записывает в c[0] значение val & 0xFF
116 Записывает в c[1] значение (val >> 8) & 0xFF
117 Записывает в c[2] значение (val >> 16) & 0xFF
118 Записывает в c[3] значение (val >> 24) & 0xFF
119 Обновляет c операцией += с 4
120 Завершает вызов без значения
```

<a id="sym-425580"></a>

## AJAByteStream::Write32BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 123 · function

```
void AJAByteStream::Write32BE(uint32_t val)
```

AST · строки 123–130

```
124 Записывает в c[0] значение (val >> 24) & 0xFF
125 Записывает в c[1] значение (val >> 16) & 0xFF
126 Записывает в c[2] значение (val >> 8) & 0xFF
127 Записывает в c[3] значение val & 0xFF
128 Обновляет c операцией += с 4
129 Завершает вызов без значения
```

<a id="sym-425581"></a>

## AJAByteStream::Write64LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 132 · function

```
void AJAByteStream::Write64LE(uint64_t val)
```

AST · строки 132–143

```
133 Записывает в c[0] значение val & 0xFF
134 Записывает в c[1] значение (val >> 8) & 0xFF
135 Записывает в c[2] значение (val >> 16) & 0xFF
136 Записывает в c[3] значение (val >> 24) & 0xFF
137 Записывает в c[4] значение (val >> 32) & 0xFF
138 Записывает в c[5] значение (val >> 40) & 0xFF
139 Записывает в c[6] значение (val >> 48) & 0xFF
140 Записывает в c[7] значение (val >> 56) & 0xFF
141 Обновляет c операцией += с 8
142 Завершает вызов без значения
```

<a id="sym-425582"></a>

## AJAByteStream::Write64BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 145 · function

```
void AJAByteStream::Write64BE(uint64_t val)
```

AST · строки 145–156

```
146 Записывает в c[0] значение (val >> 56) & 0xFF
147 Записывает в c[1] значение (val >> 48) & 0xFF
148 Записывает в c[2] значение (val >> 40) & 0xFF
149 Записывает в c[3] значение (val >> 32) & 0xFF
150 Записывает в c[4] значение (val >> 24) & 0xFF
151 Записывает в c[5] значение (val >> 16) & 0xFF
152 Записывает в c[6] значение (val >> 8) & 0xFF
153 Записывает в c[7] значение val & 0xFF
154 Обновляет c операцией += с 8
155 Завершает вызов без значения
```

<a id="sym-425583"></a>

## AJAByteStream::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 158 · function

```
void AJAByteStream::Read(void * buf,size_t bytes)
```

AST · строки 158–162

```
159 Объявляет — uint8_t *last = c + bytes, *o = (uint8_t *)buf;
160 Цикл с условием — while(c != last)
160   Записывает в *o++ значение *c++
161 Завершает вызов без значения
```

<a id="sym-425584"></a>

## AJAByteStream::Read8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 164 · function

```
uint8_t AJAByteStream::Read8()
```

AST · строки 164–166

```
165 Возвращает *c++
```

<a id="sym-425585"></a>

## AJAByteStream::Read16LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 168 · function

```
uint16_t AJAByteStream::Read16LE()
```

AST · строки 168–174

```
169 Объявляет — uint16_t ret;
170 Записывает в ret значение (uint16_t)c[0]
171 Обновляет ret операцией |= с (uint16_t)c[1] << 8
172 Обновляет c операцией += с 2
173 Возвращает ret
```

<a id="sym-425586"></a>

## AJAByteStream::Read16BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 176 · function

```
uint16_t AJAByteStream::Read16BE()
```

AST · строки 176–182

```
177 Объявляет — uint16_t ret;
178 Записывает в ret значение (uint16_t)c[0] << 8
179 Обновляет ret операцией |= с (uint16_t)c[1]
180 Обновляет c операцией += с 2
181 Возвращает ret
```

<a id="sym-425587"></a>

## AJAByteStream::Read32LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 184 · function

```
uint32_t AJAByteStream::Read32LE()
```

AST · строки 184–192

```
185 Объявляет — uint32_t ret;
186 Записывает в ret значение (uint32_t)c[0]
187 Обновляет ret операцией |= с (uint32_t)c[1] << 8
188 Обновляет ret операцией |= с (uint32_t)c[2] << 16
189 Обновляет ret операцией |= с (uint32_t)c[3] << 24
190 Обновляет c операцией += с 4
191 Возвращает ret
```

<a id="sym-425588"></a>

## AJAByteStream::Read32BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 194 · function

```
uint32_t AJAByteStream::Read32BE()
```

AST · строки 194–202

```
195 Объявляет — uint32_t ret;
196 Записывает в ret значение (uint32_t)c[0] << 24
197 Обновляет ret операцией |= с (uint32_t)c[1] << 16
198 Обновляет ret операцией |= с (uint32_t)c[2] << 8
199 Обновляет ret операцией |= с (uint32_t)c[3]
200 Обновляет c операцией += с 4
201 Возвращает ret
```

<a id="sym-425589"></a>

## AJAByteStream::Read64LE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 204 · function

```
uint64_t AJAByteStream::Read64LE()
```

AST · строки 204–216

```
205 Объявляет — uint64_t ret;
206 Записывает в ret значение (uint64_t)c[0]
207 Обновляет ret операцией |= с (uint64_t)c[1] << 8
208 Обновляет ret операцией |= с (uint64_t)c[2] << 16
209 Обновляет ret операцией |= с (uint64_t)c[3] << 24
210 Обновляет ret операцией |= с (uint64_t)c[4] << 32
211 Обновляет ret операцией |= с (uint64_t)c[5] << 40
212 Обновляет ret операцией |= с (uint64_t)c[6] << 48
213 Обновляет ret операцией |= с (uint64_t)c[7] << 56
214 Обновляет c операцией += с 8
215 Возвращает ret
```

<a id="sym-425590"></a>

## AJAByteStream::Read64BE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/bytestream.h, строка 218 · function

```
uint64_t AJAByteStream::Read64BE()
```

AST · строки 218–230

```
219 Объявляет — uint64_t ret;
220 Записывает в ret значение (uint64_t)c[0] << 56
221 Обновляет ret операцией |= с (uint64_t)c[1] << 48
222 Обновляет ret операцией |= с (uint64_t)c[2] << 40
223 Обновляет ret операцией |= с (uint64_t)c[3] << 32
224 Обновляет ret операцией |= с (uint64_t)c[4] << 24
225 Обновляет ret операцией |= с (uint64_t)c[5] << 16
226 Обновляет ret операцией |= с (uint64_t)c[6] << 8
227 Обновляет ret операцией |= с (uint64_t)c[7]
228 Обновляет c операцией += с 8
229 Возвращает ret
```

<a id="sym-425591"></a>

## AJACircularBuffer::AJACircularBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 36 · prototype

```
AJACircularBuffer::AJACircularBuffer()
```

[Разбор связанной реализации](symbols-0426.md#sym-425605)

Комментарий исходника

```
@brief	My default constructor.
```

<a id="sym-425592"></a>

## AJACircularBuffer::~AJACircularBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 42 · prototype

```
AJACircularBuffer::~AJACircularBuffer()
```

[Разбор связанной реализации](symbols-0426.md#sym-425606)

Комментарий исходника

```
@brief	My destructor.
```

<a id="sym-425593"></a>

## AJACircularBuffer::SetAbortFlag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 51 · function

```
void AJACircularBuffer::SetAbortFlag(const bool * pAbortFlag)
```

Выполняет присваивание mAbortFlag из pAbortFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в mAbortFlag значение pAbortFlag
```

<a id="sym-425594"></a>

## AJACircularBuffer::GetCircBufferCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 61 · function

```
unsigned int AJACircularBuffer::GetCircBufferCount(void) const
```

AST · строки 61–64

```
63 Возвращает mCircBufferCount
```

<a id="sym-425595"></a>

## AJACircularBuffer::IsEmpty

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 71 · function

```
bool AJACircularBuffer::IsEmpty(void) const
```

AST · строки 71–74

```
73 Возвращает GetCircBufferCount () == 0
```

<a id="sym-425596"></a>

## AJACircularBuffer::GetNumFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 80 · function

```
unsigned int AJACircularBuffer::GetNumFrames(void) const
```

AST · строки 80–83

```
82 Возвращает (unsigned int) mFrames.size ()
```

<a id="sym-425597"></a>

## AJACircularBuffer::Add

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 92 · function

```
AJAStatus AJACircularBuffer::Add(FrameDataPtr pInFrameData)
```

AST · строки 92–100

```
94 Вызывает mFrames.push_back(pInFrameData)
95 Объявляет — AJALock* lock = new AJALock;
96 Вызывает mLocks.push_back(lock)
98 Возвращает (mFrames.size() == mLocks.size() && lock) ? AJA_STATUS_SUCCESS : AJA_STATUS_FAIL
```

<a id="sym-425598"></a>

## AJACircularBuffer::StartProduceNextBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 109 · function

```
FrameDataPtr AJACircularBuffer::StartProduceNextBuffer(void)
```

AST · строки 109–136

```
111 Цикл с условием — while (1)
113   Если ( !WaitForLockOrAbort(&mDataBufferLock) )
114     Возвращает NULL
116   Если ( mCircBufferCount == mFrames.size() )
118     Вызывает mDataBufferLock.Unlock()
119     Если ( !WaitForEventOrAbort(&mNotFullEvent) )
120       Возвращает NULL
122     Переходит к следующей итерации — continue;
124   Выходит из ближайшего цикла или switch — break;
126 Если ( !WaitForLockOrAbort(mLocks[mHead]) )
126   Возвращает NULL
127 Записывает в mFillIndex значение mHead
128 Записывает в mHead значение (mHead+1)%((unsigned int)(mFrames.size()))
129 Операция — mCircBufferCount++
130 Если ( mCircBufferCount == mFrames.size() )
131   Вызывает mNotFullEvent.SetState(false)
133 Вызывает mDataBufferLock.Unlock()
135 Возвращает mFrames[mFillIndex]
```

<a id="sym-425599"></a>

## AJACircularBuffer::EndProduceNextBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 144 · prototype

```
void AJACircularBuffer::EndProduceNextBuffer(void)
```

Комментарий исходника

```
@brief	The producer thread calls this function to signal that it has finished populating the frame
it obtained from a prior call to StartProduceNextBuffer. This releases the frame, making it
available for processing by the consumer thread.
```

<a id="sym-425600"></a>

## AJACircularBuffer::StartConsumeNextBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 153 · function

```
FrameDataPtr AJACircularBuffer::StartConsumeNextBuffer(void)
```

AST · строки 153–182

```
155 Цикл с условием — while (1)
157   Если ( !WaitForLockOrAbort(&mDataBufferLock) )
158     Возвращает NULL
160   Если ( mCircBufferCount == 0 )
162     Вызывает mDataBufferLock.Unlock()
163     Если ( !WaitForEventOrAbort(&mNotEmptyEvent) )
164       Возвращает NULL
166     Переходит к следующей итерации — continue;
168   Выходит из ближайшего цикла или switch — break;
171 Если ( !WaitForLockOrAbort(mLocks[mTail]) )
172   Возвращает NULL
174 Записывает в mEmptyIndex значение mTail
175 Записывает в mTail значение (mTail+1)%((unsigned int)mFrames.size())
176 Операция — mCircBufferCount--
177 Если ( mCircBufferCount == 0 )
178   Вызывает mNotEmptyEvent.SetState(false)
179 Вызывает mDataBufferLock.Unlock()
181 Возвращает mFrames[mEmptyIndex]
```

<a id="sym-425601"></a>

## AJACircularBuffer::EndConsumeNextBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 190 · prototype

```
void AJACircularBuffer::EndConsumeNextBuffer(void)
```

Комментарий исходника

```
@brief	The consumer thread calls this function to signal that it has finished processing the frame it
obtained from a prior call to StartConsumeNextBuffer. This releases the frame, making it available
for filling by the producer thread.
```

<a id="sym-425602"></a>

## AJACircularBuffer::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 198 · prototype

```
void AJACircularBuffer::Clear(void)
```

[Разбор связанной реализации](symbols-0426.md#sym-425611)

Комментарий исходника

```
@brief	Clears my frame collection, their locks, everything.
@note	This is not thread-safe. Thus, before calling this method, be sure all locks have been released and
producer/consumer threads using me have terminated.
```

<a id="sym-425603"></a>

## AJACircularBuffer::WaitForEventOrAbort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 224 · prototype

```
bool AJACircularBuffer::WaitForEventOrAbort(AJAEvent * ajaEvent)
```

[Разбор связанной реализации](symbols-0426.md#sym-425609)

Комментарий исходника

```
@brief		Waits for the given event with a timeout, and abort the wait if mAbortFlag is set.
@param[in]	ajaEvent	Specifies a valid, non-NULL AJAEvent object to trigger on.
@return		True if the event triggers successfully; false otherwise.
```

<a id="sym-425604"></a>

## AJACircularBuffer::WaitForLockOrAbort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 232 · prototype

```
bool AJACircularBuffer::WaitForLockOrAbort(AJALock * ajaEvent)
```

[Разбор связанной реализации](symbols-0426.md#sym-425610)

Комментарий исходника

```
@brief		Wait for mutex with a timeout and check to see if mAbortFlag is set.
@param[in]	ajaEvent	Specifies a valid, non-NULL AJALock (mutex) object to wait on.
@return		True if mutex is received; otherwise false.
```

<a id="sym-425605"></a>

## AJACircularBuffer::AJACircularBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 239 · function

```
AJACircularBuffer::AJACircularBuffer()
```

AST · строки 239–247

```
240 Инициализирует — : mHead (0), mTail (0), mCircBufferCount (0), mFillIndex (0), mEmptyIndex (0), mAbortFlag (NULL)
246 Пустое тело функции.
```

<a id="sym-425606"></a>

## AJACircularBuffer::~AJACircularBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 250 · function

```
AJACircularBuffer::~AJACircularBuffer()
```

AST · строки 250–253

```
252 Вызывает Clear ()
```

<a id="sym-425607"></a>

## AJACircularBuffer::EndProduceNextBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 259 · function

```
void AJACircularBuffer::EndProduceNextBuffer()
```

AST · строки 259–263

```
261 Вызывает mLocks[mFillIndex]->Unlock()
262 Вызывает mNotEmptyEvent.SetState(true)
```

<a id="sym-425608"></a>

## AJACircularBuffer::EndConsumeNextBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 266 · function

```
void AJACircularBuffer::EndConsumeNextBuffer()
```

AST · строки 266–270

```
268 Вызывает mLocks[mEmptyIndex]->Unlock()
269 Вызывает mNotFullEvent.SetState(true)
```

<a id="sym-425609"></a>

## AJACircularBuffer::WaitForEventOrAbort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 273 · function

```
bool AJACircularBuffer::WaitForEventOrAbort(AJAEvent * ajaEvent)
```

AST · строки 273–290

```
275 Объявляет — const unsigned int timeout = 100;
277 Тело цикла — do
278   Объявляет — AJAStatus status = ajaEvent->WaitForSignal(timeout);
279   Если (status == AJA_STATUS_TIMEOUT)
280     Если ( mAbortFlag )
281       Если ( *mAbortFlag )
282         Возвращает false
283   Если (status == AJA_STATUS_FAIL)
284     Возвращает false
285   Если (status == AJA_STATUS_SUCCESS )
286     Выходит из ближайшего цикла или switch — break;
277 Условие продолжения — (1)
289 Возвращает true
```

<a id="sym-425610"></a>

## AJACircularBuffer::WaitForLockOrAbort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 293 · function

```
bool AJACircularBuffer::WaitForLockOrAbort(AJALock * ajaLock)
```

AST · строки 293–310

```
295 Объявляет — const unsigned int timeout = 100;
297 Тело цикла — do
298   Объявляет — AJAStatus status = ajaLock->Lock(timeout);
299   Если (status == AJA_STATUS_TIMEOUT)
300     Если ( mAbortFlag )
301       Если ( *mAbortFlag)
302         Возвращает false
303   Если (status == AJA_STATUS_FAIL)
304     Возвращает false
305   Если (status == AJA_STATUS_SUCCESS )
306     Выходит из ближайшего цикла или switch — break;
297 Условие продолжения — (1)
309 Возвращает true
```

<a id="sym-425611"></a>

## AJACircularBuffer::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/circularbuffer.h, строка 314 · function

```
void AJACircularBuffer::Clear(void)
```

AST · строки 314–324

```
316 Цикл — for (AJALockVector::iterator iter (mLocks.begin()); iter != mLocks.end(); ++iter)
317   Операция — delete *iter
319 Вызывает mLocks.clear()
320 Вызывает mFrames.clear()
322 Записывает в mHead значение mTail = mFillIndex = mEmptyIndex = mCircBufferCount = 0
323 Записывает в mAbortFlag значение NULL
```

<a id="sym-425612"></a>

## AJACommandLineOption::AJACommandLineOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 33 · prototype

```
AJACommandLineOption::AJACommandLineOption()
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается AJACommandLineOption(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425613"></a>

## AJACommandLineOption::AJACommandLineOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 34 · prototype

```
AJACommandLineOption::AJACommandLineOption(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-425614"></a>

## AJACommandLineOption::AJACommandLineOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 35 · prototype

```
AJACommandLineOption::AJACommandLineOption(const std::string & name,const std::string & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-425615"></a>

## AJACommandLineOption::AJACommandLineOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 37 · prototype

```
AJACommandLineOption::AJACommandLineOption(const std::string & name,const std::string & desc,const std::string & defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-425616"></a>

## AJACommandLineOption::AJACommandLineOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 40 · prototype

```
AJACommandLineOption::AJACommandLineOption(const AJAStringList & names)
```

Реализация для этой записи пока не установлена.

<a id="sym-425617"></a>

## AJACommandLineOption::AJACommandLineOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 41 · prototype

```
AJACommandLineOption::AJACommandLineOption(const AJAStringList & names,const std::string & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-425618"></a>

## AJACommandLineOption::AJACommandLineOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 43 · prototype

```
AJACommandLineOption::AJACommandLineOption(const AJAStringList & names,const std::string & desc,const std::string & defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-425619"></a>

## AJACommandLineOption::~AJACommandLineOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 46 · prototype

```
AJACommandLineOption::~AJACommandLineOption()
```

Реализация для этой записи пока не установлена.

<a id="sym-425620"></a>

## AJACommandLineOption::AddName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 53 · prototype

```
bool AJACommandLineOption::AddName(const std::string & name)
```

Комментарий исходника

```
Add an arg name to this command line option.

@param[in] name	The arg name to add.
```

<a id="sym-425621"></a>

## AJACommandLineOption::GetNames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 60 · prototype

```
AJAStringList AJACommandLineOption::GetNames() const
```

Комментарий исходника

```
Get list of arg names attached to this command line option.

@return	The list of names.
```

<a id="sym-425622"></a>

## AJACommandLineOption::GetDesc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 67 · prototype

```
std::string AJACommandLineOption::GetDesc() const
```

Комментарий исходника

```
Get the description string for this command line option.

@return	The description string.
```

<a id="sym-425623"></a>

## AJACommandLineOption::SetDesc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 74 · prototype

```
void AJACommandLineOption::SetDesc(const std::string & desc)
```

Комментарий исходника

```
Set the description string for this command line option.

@param[in] desc	The description string.
```

<a id="sym-425624"></a>

## AJACommandLineOption::GetExtraDesc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 81 · prototype

```
std::string AJACommandLineOption::GetExtraDesc() const
```

Комментарий исходника

```
Get the extra description string for this command line option.

@return	The extra description string.
```

<a id="sym-425625"></a>

## AJACommandLineOption::SetExtraDesc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 88 · prototype

```
void AJACommandLineOption::SetExtraDesc(const std::string & desc)
```

Комментарий исходника

```
Set the extra description string for this command line option.

@param[in] desc	The extra description string.
```

<a id="sym-425626"></a>

## AJACommandLineOption::SetDefaultValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 95 · prototype

```
void AJACommandLineOption::SetDefaultValue(const std::string & value)
```

Комментарий исходника

```
Set the default value string for this command line option.

@param[in] value	The default value string.
```

<a id="sym-425627"></a>

## AJACommandLineOption::GetDefaultValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 102 · prototype

```
std::string AJACommandLineOption::GetDefaultValue() const
```

Комментарий исходника

```
Get the default value string for this command line option.

@return	The default value string.
```

<a id="sym-425628"></a>

## AJACommandLineOption::AddValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 104 · prototype

```
void AJACommandLineOption::AddValue(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-425629"></a>

## AJACommandLineOption::GetValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 105 · prototype

```
std::string AJACommandLineOption::GetValue(size_t index=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425630"></a>

## AJACommandLineOption::GetValues

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 106 · prototype

```
AJAStringList AJACommandLineOption::GetValues() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425631"></a>

## AJACommandLineParser::AJACommandLineParser

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 142 · prototype

```
AJACommandLineParser::AJACommandLineParser(int flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425632"></a>

## AJACommandLineParser::AJACommandLineParser

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 143 · prototype

```
AJACommandLineParser::AJACommandLineParser(const std::string & name,int flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425633"></a>

## AJACommandLineParser::AJACommandLineParser

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 144 · prototype

```
AJACommandLineParser::AJACommandLineParser(const AJACommandLineParser & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-425634"></a>

## AJACommandLineParser::~AJACommandLineParser

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 145 · prototype

```
AJACommandLineParser::~AJACommandLineParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-425635"></a>

## AJACommandLineParser::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 146 · prototype

```
void AJACommandLineParser::operator =(const AJACommandLineParser & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-425636"></a>

## AJACommandLineParser::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 148 · prototype

```
void AJACommandLineParser::Reset(bool clearAll=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-425637"></a>

## AJACommandLineParser::Dump

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 149 · prototype

```
void AJACommandLineParser::Dump()
```

Реализация для этой записи пока не установлена.

<a id="sym-425638"></a>

## AJACommandLineParser::OptionByName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 151 · prototype

```
bool AJACommandLineParser::OptionByName(const std::string & name,AJACommandLineOption & opt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425639"></a>

## AJACommandLineParser::AddSubParser

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 159 · prototype

```
bool AJACommandLineParser::AddSubParser(AJACommandLineParser * sp)
```

Комментарий исходника

```
Register another AJACommandLineParser instance with this parser.

@param[in] sp	The subparser to add.

@return	Returns `true` if the subparser was added successfully, otherwise `false`.
```

<a id="sym-425640"></a>

## AJACommandLineParser::ParseArgs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 167 · prototype

```
void AJACommandLineParser::ParseArgs(const AJAStringList & args)
```

Комментарий исходника

```
Parse a list of strings containing command line args.

@param[in] args	The list of arg strings.

@return	Returns `true` if the command line args were parsed successfully, otherwise `false`.
```

<a id="sym-425641"></a>

## AJACommandLineParser::ParseArgs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 174 · prototype

```
void AJACommandLineParser::ParseArgs(int argc,const char * argv[])
```

Комментарий исходника

```
Parse a list of strings containing command line args.

@param[in] argc	The arg count.
@param[in] argv	The list of arg strings.
```

<a id="sym-425642"></a>

## AJACommandLineParser::ParseArgs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 181 · prototype

```
void AJACommandLineParser::ParseArgs(int argc,char * argv[])
```

Комментарий исходника

```
Parse a list of strings containing command line args.

@param[in] argc	The arg count.
@param[in] argv	The list of arg strings.
```

<a id="sym-425643"></a>

## AJACommandLineParser::IsSet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 189 · prototype

```
bool AJACommandLineParser::IsSet(const std::string & name) const
```

Комментарий исходника

```
Tests if the specified arg was set on the command line.

@param[in] name	The arg name.

@return	Returns `true` if the arg was set, otherwise `false`.
```

<a id="sym-425644"></a>

## AJACommandLineParser::Value

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 198 · prototype

```
AJAVariant AJACommandLineParser::Value(const std::string & name,size_t index=0) const
```

Комментарий исходника

```
Get a variant representing the value of the specified arg name.

@param[in] name	The arg name.
@param[in] index The index of the value to get.

@return	AJAVariant representing the arg value, if the arg was set, otherwise 0.
```

<a id="sym-425645"></a>

## AJACommandLineParser::Values

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 206 · prototype

```
AJAVariantList AJACommandLineParser::Values(const std::string & name) const
```

Комментарий исходника

```
Get a list of variants representing the values of the specified arg name.

@param[in] name	The arg name.

@return	AJAVariantList of values, empty if no values set.
```

<a id="sym-425646"></a>

## AJACommandLineParser::ValueString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 215 · prototype

```
std::string AJACommandLineParser::ValueString(const std::string & name,size_t index=0) const
```

Комментарий исходника

```
Get the string value for the specified arg name.

@param[in] name	The arg name.
@param[in] index The index of value to get.

@return	std::string value of the arg, if set, otherwise empty std::string.
```

<a id="sym-425647"></a>

## AJACommandLineParser::ValueStrings

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 223 · prototype

```
AJAStringList AJACommandLineParser::ValueStrings(const std::string & name) const
```

Комментарий исходника

```
Get a list of string values for the specified arg name.

@param[in] name	The arg name.

@return	AJAStringList of string values, empty if no values set.
```

<a id="sym-425648"></a>

## AJACommandLineParser::AddOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 233 · prototype

```
bool AJACommandLineParser::AddOption(const AJACommandLineOption & option)
```

Комментарий исходника

```
Add a command line option to this args parser.
This method will fail if another option with the
same name has already been added to this parser.

@param[in] option	The command line option to add.

@return	`true` if option was added successfully, otherwise `false`.
```

<a id="sym-425649"></a>

## AJACommandLineParser::AddOptions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 243 · prototype

```
bool AJACommandLineParser::AddOptions(const std::vector<AJACommandLineOption> & options)
```

Комментарий исходника

```
Add a list of command line options to this args parser.
This method will fail if the list contains an option whose
name has already been added to the args parser.

@param[in] options	The list of command line options to add.

@return	`true` if options are added successfully, otherwise `false`.
```

<a id="sym-425650"></a>

## AJACommandLineParser::AddHelpOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 248 · prototype

```
bool AJACommandLineParser::AddHelpOption()
```

Комментарий исходника

```
Add help option to this args parser.
If -h/--help is specified from the command line, will print the help string.
```

<a id="sym-425651"></a>

## AJACommandLineParser::GetName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 254 · prototype

```
std::string AJACommandLineParser::GetName() const
```

Комментарий исходника

```
Get the name of this command line args parser.

@return	The name of the parser, if any has been set, otherwise empty string.
```

<a id="sym-425652"></a>

## AJACommandLineParser::SetUsageText

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 260 · prototype

```
void AJACommandLineParser::SetUsageText(const std::string & usageText)
```

Комментарий исходника

```
Set the usage text string to print if help is invoked by the args parser.

@param[in] usageText	The usage text string.
```

<a id="sym-425653"></a>

## AJACommandLineParser::GetUsageText

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 266 · prototype

```
std::string AJACommandLineParser::GetUsageText() const
```

Комментарий исходника

```
Get the usage text string for this args parser.

@return	The usage text string, if set, otherwise empty string.
```

<a id="sym-425654"></a>

## AJACommandLineParser::SetHelpText

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 272 · prototype

```
void AJACommandLineParser::SetHelpText(const std::string & helpText)
```

Комментарий исходника

```
Set the help text string to print if help is invoked by the args parser.

@param[in] helpText	The help text string.
```

<a id="sym-425655"></a>

## AJACommandLineParser::GetHelpText

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 278 · prototype

```
std::string AJACommandLineParser::GetHelpText() const
```

Комментарий исходника

```
Get the help text string for this args parser.

@return	The help text string, if set, otherwise empty string.
```

<a id="sym-425656"></a>

## AJACommandLineParser::GetCommandName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 284 · prototype

```
std::string AJACommandLineParser::GetCommandName()
```

Комментарий исходника

```
Get the name of the command (if-any) represented by this args parser.

@return The command name string, if set, otherwise empty string.
```

<a id="sym-425657"></a>

## AJACommandLineParser::GetKnownOptions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 290 · prototype

```
AJAStringList AJACommandLineParser::GetKnownOptions()
```

Комментарий исходника

```
Get the list of known options parsed by this args parser from the command line.

@return A list of strings parsed from the command line recognized by this parser.
```

<a id="sym-425658"></a>

## AJACommandLineParser::GetUnknownOptions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 296 · prototype

```
AJAStringList AJACommandLineParser::GetUnknownOptions()
```

Комментарий исходника

```
Get the list of unknown options parsed by this args parser from the command line.

@return A list of strings parsed from the command line not recognized by this parser.
```

<a id="sym-425659"></a>

## AJACommandLineParser::hasOptionPrefix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 299 · prototype

```
bool AJACommandLineParser::hasOptionPrefix(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-425660"></a>

## AJACommandLineParser::reverseOptionSearch

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 300 · prototype

```
bool AJACommandLineParser::reverseOptionSearch(AJAStringListConstIter * iter,const AJAStringList & args,const std::string & arg,int prefixSize,AJACommandLineOption & opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-425661"></a>

## AJACommandLineParser::parseValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 301 · prototype

```
bool AJACommandLineParser::parseValue(const std::string & arg,std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-425662"></a>

## AJACommandLineParser::parseOptionValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 302 · prototype

```
bool AJACommandLineParser::parseOptionValue(const std::string & name,const std::string & arg,AJAStringList::const_iterator * iter,AJAStringList::const_iterator end)
```

Реализация для этой записи пока не установлена.

<a id="sym-425663"></a>

## AJACommandLineParser::setOptionValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 303 · prototype

```
bool AJACommandLineParser::setOptionValue(const std::string & name,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-425664"></a>

## AJACommandLineParser::removePrefix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/commandline.h, строка 304 · prototype

```
std::string AJACommandLineParser::removePrefix(const std::string & name,int & count)
```

Реализация для этой записи пока не установлена.

<a id="sym-425665"></a>

## aja::starts_with

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 34 · prototype

```
AJA_EXPORT bool aja::starts_with(const std::string & str,const std::string & needle)
```

Комментарий исходника

```
Determine if `str` starts with specified string.

@param[in]		str		The string to check
@param[in]		needle	The substring to look for at the start of str
@return			`true` if str starts with the specified string, otherwise `false`.
```

<a id="sym-425666"></a>

## aja::starts_with

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 42 · prototype

```
AJA_EXPORT bool aja::starts_with(const std::string & str,const char needle)
```

Комментарий исходника

```
Determine if `str` starts with specified character.

@param[in]		str		The string to check
@param[in]		needle	The character to look for at the start of str
@return			`true` if str starts with the specified string, otherwise `false`.
```

<a id="sym-425667"></a>

## aja::starts_with

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 50 · prototype

```
AJA_EXPORT bool aja::starts_with(const std::wstring & wstr,const std::wstring & needle)
```

Комментарий исходника

```
Determine if `wstr` starts with specified string.

@param[in]		wstr	The wide string to check
@param[in]		needle	The substring to look for at the start of wstr
@return			`true` if wstr starts with the specified string, otherwise `false`.
```

<a id="sym-425668"></a>

## aja::starts_with

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 58 · prototype

```
AJA_EXPORT bool aja::starts_with(const std::wstring & wstr,const wchar_t needle)
```

Комментарий исходника

```
Determine if `wstr` starts with specified character.

@param[in]		wstr	The wide string to check
@param[in]		needle	The wide character to look for at the start of wstr
@return			`true` if wstr starts with the specified string, otherwise `false`.
```

<a id="sym-425669"></a>

## aja::ends_with

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 66 · prototype

```
AJA_EXPORT bool aja::ends_with(const std::string & str,const std::string & needle)
```

Комментарий исходника

```
Determine if `str` ends with specified string.

@param[in]		str		The string to check
@param[in]		needle	The substring to look for at the end of str
@return			`true` if str ends with the specified string, otherwise `false`.
```

<a id="sym-425670"></a>

## aja::ends_with

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 74 · prototype

```
AJA_EXPORT bool aja::ends_with(const std::string & str,const char needle)
```

Комментарий исходника

```
Determine if `str` ends with specified character.

@param[in]		str		The string to check
@param[in]		needle	The character to look for at the end of str
@return			`true` if str ends with the specified string, otherwise `false`.
```

<a id="sym-425671"></a>

## aja::ends_with

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 82 · prototype

```
AJA_EXPORT bool aja::ends_with(const std::wstring & wstr,const std::wstring & needle)
```

Комментарий исходника

```
Determine if `wstr` ends with specified string.

@param[in]		wstr	The wide string to check
@param[in]		needle	The substring to look for at the end of wstr
@return			`true` if wstr ends with the specified string, otherwise `false`.
```

<a id="sym-425672"></a>

## aja::ends_with

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 90 · prototype

```
AJA_EXPORT bool aja::ends_with(const std::wstring & wstr,const wchar_t needle)
```

Комментарий исходника

```
Determine if `wstr` ends with specified character.

@param[in]		wstr	The wide string to check
@param[in]		needle	The wide character to look for at the end of wstr
@return			`true` if wstr ends with the specified string, otherwise `false`.
```

<a id="sym-425673"></a>

## aja::replace

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 100 · prototype

```
AJA_EXPORT std::string & aja::replace(std::string & str,const std::string & from,const std::string & to)
```

Комментарий исходника

```
Replaces all occurrences of a substring within a string with a new string

@param[in,out]	str	 The string to modify
@param[in]		from The substring to look for
@param[in]		to	 The string to replace the substring with
@return			Reference to the modified STL string
```

<a id="sym-425674"></a>

## aja::stoi

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 117 · prototype

```
AJA_EXPORT int aja::stoi(const std::string & str,std::size_t * idx=0,int base=10)
```

Комментарий исходника

```
Convert string to integer

@param[in]		str	 The string to get the int value of
@param[in,out]	idx	 Pointer to an object of type size_t, whose value is set by the function
					 to the position of the next character in str after the numerical value.
					 This parameter can also be a null pointer, in which case it is not used.
@param[in]		base Numerical base that determines the valid characters and their interpretation.
					 If this is 0, the base is determined by the format (like strtol).
@return			The int value of the input str
```

<a id="sym-425675"></a>

## aja::stol

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 130 · prototype

```
AJA_EXPORT long aja::stol(const std::string & str,std::size_t * idx=0,int base=10)
```

Комментарий исходника

```
Convert string to long

@param[in]		str	 The string to get the long value of
@param[in,out]	idx	 Pointer to an object of type size_t, whose value is set by the function
					 to the position of the next character in str after the numerical value.
					 This parameter can also be a null pointer, in which case it is not used.
@param[in]		base Numerical base that determines the valid characters and their interpretation.
					 If this is 0, the base is determined by the format (like strtol).
@return			The long value of the input str
```

<a id="sym-425676"></a>

## aja::stoul

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 156 · prototype

```
AJA_EXPORT unsigned long aja::stoul(const std::string & str,std::size_t * idx=0,int base=10)
```

Комментарий исходника

```
Convert string to unsigned long

@param[in]		str	 The string to get the unsigned long value of
@param[in,out]	idx	 Pointer to an object of type size_t, whose value is set by the function
					 to the position of the next character in str after the numerical value.
					 This parameter can also be a null pointer, in which case it is not used.
@param[in]		base Numerical base that determines the valid characters and their interpretation.
					 If this is 0, the base is determined by the format (like strtol).
@return			The unsigned long value of the input str
```

<a id="sym-425677"></a>

## aja::stoull

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 169 · prototype

```
AJA_EXPORT unsigned long long aja::stoull(const std::string & str,std::size_t * idx=0,int base=10)
```

Комментарий исходника

```
Convert string to unsigned long long

@param[in]		str	 The string to get the unsigned long long value of
@param[in,out]	idx	 Pointer to an object of type size_t, whose value is set by the function
					 to the position of the next character in str after the numerical value.
					 This parameter can also be a null pointer, in which case it is not used.
@param[in]		base Numerical base that determines the valid characters and their interpretation.
					 If this is 0, the base is determined by the format (like strtol).
@return			The unsigned long long value of the input str
```

<a id="sym-425678"></a>

## aja::stof

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 180 · prototype

```
AJA_EXPORT float aja::stof(const std::string & str,std::size_t * idx=0)
```

Комментарий исходника

```
Convert string to float

@param[in]		str	 The string to get the float value of
@param[in,out]	idx	 Pointer to an object of type size_t, whose value is set by the function
					 to the position of the next character in str after the numerical value.
					 This parameter can also be a null pointer, in which case it is not used.
@return			The float value of the input str
```

<a id="sym-425679"></a>

## aja::stod

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 191 · prototype

```
AJA_EXPORT double aja::stod(const std::string & str,std::size_t * idx=0)
```

Комментарий исходника

```
Convert string to double

@param[in]		str	 The string to get the double value of
@param[in,out]	idx	 Pointer to an object of type size_t, whose value is set by the function
					 to the position of the next character in str after the numerical value.
					 This parameter can also be a null pointer, in which case it is not used.
@return			The double value of the input str
```

<a id="sym-425680"></a>

## aja::stold

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 202 · prototype

```
AJA_EXPORT long double aja::stold(const std::string & str,std::size_t * idx=0)
```

Комментарий исходника

```
Convert string to long double

@param[in]		str	 The string to get the long double value of
@param[in,out]	idx	 Pointer to an object of type size_t, whose value is set by the function
					 to the position of the next character in str after the numerical value.
					 This parameter can also be a null pointer, in which case it is not used.
@return			The long double value of the input str
```

<a id="sym-425681"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 210 · prototype

```
AJA_EXPORT std::string aja::to_string(bool val)
```

Комментарий исходника

```
Convert numerical value to string

@param[in]	val The numerical value to convert
@return		A string representing the passed value
```

<a id="sym-425682"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 211 · prototype

```
AJA_EXPORT std::string aja::to_string(int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425683"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 212 · prototype

```
AJA_EXPORT std::string aja::to_string(long val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425684"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 213 · prototype

```
AJA_EXPORT std::string aja::to_string(long long val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425685"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 214 · prototype

```
AJA_EXPORT std::string aja::to_string(unsigned val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425686"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 215 · prototype

```
AJA_EXPORT std::string aja::to_string(unsigned long val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425687"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 216 · prototype

```
AJA_EXPORT std::string aja::to_string(unsigned long long val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425688"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 217 · prototype

```
AJA_EXPORT std::string aja::to_string(float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425689"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 218 · prototype

```
AJA_EXPORT std::string aja::to_string(double val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425690"></a>

## aja::to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 219 · prototype

```
AJA_EXPORT std::string aja::to_string(long double val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425691"></a>

## aja::string_to_wstring

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 228 · prototype

```
AJA_EXPORT bool aja::string_to_wstring(const std::string & str,std::wstring & wstr)
```

Комментарий исходника

```
Convert string to wstring

@param[in]	str The string to convert
@param[out] wstr The wstring to convert to
@return		true if success else false
```

<a id="sym-425692"></a>

## aja::wstring_to_string

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 237 · prototype

```
AJA_EXPORT bool aja::wstring_to_string(const std::wstring & wstr,std::string & str)
```

Комментарий исходника

```
Convert wstring to string

@param[in]	wstr The wstring to convert
@param[out] str	 The string to convert to
@return		true if success else false
```

<a id="sym-425693"></a>

## aja::string_to_cstring

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 247 · prototype

```
AJA_EXPORT bool aja::string_to_cstring(const std::string & str,char * c_str,size_t c_str_size)
```

Комментарий исходника

```
Convert string to cstring

@param[in]	str The string to convert
@param[out] c_str  The char buffer to use as a c string
@param[in]	c_str_size	The size of the passed in c_str buffer in bytes
@return		true if success else false
```

<a id="sym-425694"></a>

## aja::split

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 256 · prototype

```
AJA_EXPORT void aja::split(const std::string & str,const char delim,std::vector<std::string> & elems)
```

Комментарий исходника

```
Splits a string into substrings at a character delimiter

@param[in]	 str   The string to split into parts
@param[in]	 delim The character delimiter to split the string at
@param[out]	 elems A vector of strings that contains all the substrings
```

<a id="sym-425695"></a>

## aja::split

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 265 · prototype

```
AJA_EXPORT void aja::split(const std::wstring & str,const wchar_t delim,std::vector<std::wstring> & elems)
```

Комментарий исходника

```
Splits a wstring into substrings at a character delimiter

@param[in]	 str   The wstring to split into parts
@param[in]	 delim The wide character delimiter to split the wstring at
@param[out]	 elems A vector of wstrings that contains all the substrings
```

<a id="sym-425696"></a>

## aja::split

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 274 · prototype

```
AJA_EXPORT std::vector<std::string> aja::split(const std::string & str,const char delim)
```

Комментарий исходника

```
Splits a string into substrings at a character delimiter

@param[in]	str	  The string to split into parts
@param[in]	delim The character delimiter to split the string at
@return		A vector of strings that contains all the substrings
```

<a id="sym-425697"></a>

## aja::split

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 283 · prototype

```
AJA_EXPORT std::vector<std::wstring> aja::split(const std::wstring & str,const wchar_t delim)
```

Комментарий исходника

```
Splits a wstring into substrings at a character delimiter

@param[in]	str	  The wstring to split into parts
@param[in]	delim The wide character delimiter to split the wstring at
@return		A vector of wstrings that contains all the substrings
```

<a id="sym-425698"></a>

## aja::split

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 292 · prototype

```
AJA_EXPORT std::vector<std::string> aja::split(const std::string & inStr,const std::string & inDelim)
```

Комментарий исходника

```
Splits a string into substrings at a string delimiter

@param[in]	inStr	The string to split into parts
@param[in]	inDelim The delimiter string to split the string at
@return		A vector of strings that contains all the substrings
```

<a id="sym-425699"></a>

## aja::split

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 301 · prototype

```
AJA_EXPORT std::vector<std::wstring> aja::split(const std::wstring & inStr,const std::wstring & inDelim)
```

Комментарий исходника

```
Splits a wstring into substrings at a string delimiter

@param[in]	inStr	The wstring to split into parts
@param[in]	inDelim The delimiter wstring to split the string at
@return		A vector of wstrings that contains all the substrings
```

<a id="sym-425700"></a>

## aja::lower

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 309 · prototype

```
AJA_EXPORT std::string & aja::lower(std::string & str)
```

Комментарий исходника

```
Converts the passed string to lowercase

@param[in,out]	str	  The string to make lowercase
@return			Reference to the modified STL string
```

<a id="sym-425701"></a>

## aja::upper

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 317 · prototype

```
AJA_EXPORT std::string & aja::upper(std::string & str)
```

Комментарий исходника

```
Converts the passed string to uppercase

@param[in,out]	str	  The string to make uppercase
@return			Reference to the modified STL string
```

<a id="sym-425702"></a>

## aja::lstrip

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 326 · prototype

```
AJA_EXPORT std::string & aja::lstrip(std::string & str,const std::string & ws=aja::WHITESPACE)
```

Комментарий исходника

```
Strips the leading whitespace characters from the string

@param[in,out]	str	 The string to strip leading characters from
@param[in]		ws	 The whitespace characters to strip
@return			Reference to the modified STL string
```

<a id="sym-425703"></a>

## aja::rstrip

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 335 · prototype

```
AJA_EXPORT std::string & aja::rstrip(std::string & str,const std::string & ws=aja::WHITESPACE)
```

Комментарий исходника

```
Strips the trailing whitespace characters from the string

@param[in,out]	str	 The string to strip trailing characters from
@param[in]		ws	 The whitespace characters to strip
@return			Reference to the modified STL string
```

<a id="sym-425704"></a>

## aja::strip

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 344 · prototype

```
AJA_EXPORT std::string & aja::strip(std::string & str,const std::string & ws=aja::WHITESPACE)
```

Комментарий исходника

```
Strips the leading & trailing whitespace characters from the string

@param[in,out]	str	 The string to strip leading & trailing characters from
@param[in]		ws	 The whitespace characters to strip
@return			Reference to the modified STL string
```

<a id="sym-425705"></a>

## aja::join

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 353 · prototype

```
AJA_EXPORT std::string aja::join(const std::vector<std::string> & parts,const std::string & delim=" ")
```

Комментарий исходника

```
Join a vector of strings separated by a string delimiter

@param[in]	parts  The vector of strings to join together
@param[in]	delim  The string delimiter that will separate the strings
@return		The joined string made up of the parts concatinated with delimiter string
```

<a id="sym-425706"></a>

## aja::join

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 362 · prototype

```
AJA_EXPORT std::string aja::join(const std::set<std::string> & parts,const std::string & delim=" ")
```

Комментарий исходника

```
Join a set of strings separated by a string delimiter

@param[in]	parts  The set of strings to join together
@param[in]	delim  The string delimiter that will separate the strings
@return		The joined string made up of the parts concatinated with delimiter string
```

<a id="sym-425707"></a>

## aja::safer_strncpy

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 373 · prototype

```
AJA_EXPORT char * aja::safer_strncpy(char * target,const char * source,size_t num,size_t maxSize)
```

Комментарий исходника

```
Like strncpy() but always adds a null-character at last index of target string

@param[in,out]	target	Pointer to the destination array where the content is to be copied.
@param[in]		source	C string to be copied.
@param[in]		num		Maximum number of characters to be copied from source.
@param[in]		maxSize Maximum size of the destination array pointed to by target.
@return target is returned
```

<a id="sym-425708"></a>

## aja::is_hex_digit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 379 · prototype

```
AJA_EXPORT bool aja::is_hex_digit(const char inChr)
```

Комментарий исходника

```
@param[in]		inChr	The character of interest.
@return true if the given character is a hexadecimal digit (i.e. '0'-'9' or 'A'-'F' or 'a'-'f')
```

<a id="sym-425709"></a>

## aja::is_decimal_digit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 385 · prototype

```
AJA_EXPORT bool aja::is_decimal_digit(const char inChr)
```

Комментарий исходника

```
@param[in]		inChr	The character of interest.
@return true if the given character is a decimal digit (i.e. '0'-'9')
```

<a id="sym-425710"></a>

## aja::is_alpha_numeric

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 391 · prototype

```
AJA_EXPORT bool aja::is_alpha_numeric(const char inChr)
```

Комментарий исходника

```
@param[in]		inChr	The character of interest.
@return true if the given character is alphanumeric (i.e. '0'-'9' or 'A'-'Z' or 'a'-'z')
```

<a id="sym-425711"></a>

## aja::is_legal_decimal_number

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 398 · prototype

```
AJA_EXPORT bool aja::is_legal_decimal_number(const std::string & inStr,const size_t inMaxLength=2)
```

Комментарий исходника

```
@param[in]		inStr			The character string of interest.
@param[in]		inMaxLength		The maximum number of decimal digits allowed. Defaults to 2.
@return true if the given string is a decimal number (and does not exceed the maximum length)
```

<a id="sym-425712"></a>

## aja::is_legal_hex_serial_number

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 404 · prototype

```
AJA_EXPORT uint64_t aja::is_legal_hex_serial_number(const std::string & inStr)
```

Комментарий исходника

```
@param[in]		inStr	The character string of interest.
@return true if the given string contains a legal hexadecimal AJA device serial number
```

<a id="sym-425713"></a>

## aja::is_alpha_numeric

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/common.h, строка 410 · prototype

```
AJA_EXPORT bool aja::is_alpha_numeric(const std::string & inStr)
```

Комментарий исходника

```
@param[in]		inStr	The character string of interest.
@return true if every character in the given string is alphanumeric
```

<a id="sym-425714"></a>

## dpx_get_u32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 184 · prototype

```
uint32_t AJA_EXPORT dpx_get_u32(const uint32_t * ptr,bool BE)
```

Реализация для этой записи пока не установлена.

<a id="sym-425715"></a>

## dpx_set_u32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 185 · prototype

```
void AJA_EXPORT dpx_set_u32(uint32_t * ptr,bool BE,uint32_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425716"></a>

## dpx_get_u16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 186 · prototype

```
uint16_t AJA_EXPORT dpx_get_u16(const uint16_t * ptr,bool BE)
```

Реализация для этой записи пока не установлена.

<a id="sym-425717"></a>

## dpx_set_u16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 187 · prototype

```
void AJA_EXPORT dpx_set_u16(uint16_t * ptr,bool BE,uint16_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425718"></a>

## dpx_get_r32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 188 · prototype

```
float AJA_EXPORT dpx_get_r32(const float * ptr,bool BE)
```

Реализация для этой записи пока не установлена.

<a id="sym-425719"></a>

## dpx_set_r32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 189 · prototype

```
void AJA_EXPORT dpx_set_r32(float * ptr,bool BE,float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-425720"></a>

## DpxHdr::DpxHdr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 252 · function

```
DpxHdr::DpxHdr(void)
```

Передаёт управление init с аргументами DPX_C_MAGIC_BE. Сам вызов записан как отдельная инструкция.

AST · строки 252–252

```
252 Вызывает init(DPX_C_MAGIC_BE)
```

<a id="sym-425721"></a>

## DpxHdr::~DpxHdr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 253 · prototype

```
DpxHdr::~DpxHdr()
```

Реализация для этой записи пока не установлена.

<a id="sym-425722"></a>

## DpxHdr::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 255 · prototype

```
DpxHdr & DpxHdr::operator =(const DpxHdr & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-425723"></a>

## DpxHdr::init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 257 · prototype

```
void DpxHdr::init(uint32_t endianness)
```

Реализация для этой записи пока не установлена.

<a id="sym-425724"></a>

## DpxHdr::valid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 258 · prototype

```
bool DpxHdr::valid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425725"></a>

## DpxHdr::IsBigEndian

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 260 · function

```
bool DpxHdr::IsBigEndian()
```

Возвращает результат DPX_IS_BE с аргументами &m_hdr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает DPX_IS_BE(&m_hdr)
```

<a id="sym-425726"></a>

## DpxHdr::get_fi_time_stamp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 262 · prototype

```
std::string DpxHdr::get_fi_time_stamp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425727"></a>

## DpxHdr::set_fi_time_stamp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 263 · prototype

```
void DpxHdr::set_fi_time_stamp()
```

Реализация для этой записи пока не установлена.

<a id="sym-425728"></a>

## DpxHdr::set_s2_tcframe

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 265 · prototype

```
void DpxHdr::set_s2_tcframe(uint32_t frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-425729"></a>

## DpxHdr::get_s2_tcframe

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 266 · prototype

```
size_t DpxHdr::get_s2_tcframe() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425730"></a>

## DpxHdr::get_s2_filenumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 268 · prototype

```
uint32_t DpxHdr::get_s2_filenumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425731"></a>

## DpxHdr::set_s2_filenumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 269 · prototype

```
void DpxHdr::set_s2_filenumber(uint32_t fr)
```

Реализация для этой записи пока не установлена.

<a id="sym-425732"></a>

## DpxHdr::set_s2_ids

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 271 · prototype

```
void DpxHdr::set_s2_ids(uint8_t rid,uint8_t sid,uint8_t tid)
```

Реализация для этой записи пока не установлена.

<a id="sym-425733"></a>

## DpxHdr::get_s2_ids

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 272 · prototype

```
void DpxHdr::get_s2_ids(uint8_t * rid,uint8_t * sid,uint8_t * tid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425734"></a>

## DpxHdr::get_file_size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 274 · prototype

```
size_t DpxHdr::get_file_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-425735"></a>

## DpxHdr::get_generic_hdr_size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 275 · prototype

```
size_t DpxHdr::get_generic_hdr_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-425736"></a>

## DpxHdr::get_industry_hdr_size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 276 · prototype

```
size_t DpxHdr::get_industry_hdr_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-425737"></a>

## DpxHdr::get_user_hdr_size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 277 · prototype

```
size_t DpxHdr::get_user_hdr_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-425738"></a>

## DpxHdr::get_fi_image_offset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 281 · prototype

```
size_t DpxHdr::get_fi_image_offset() const
```

Комментарий исходника

```
File Info access
```

<a id="sym-425739"></a>

## DpxHdr::set_fi_image_offset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 282 · prototype

```
void DpxHdr::set_fi_image_offset(size_t offs)
```

Реализация для этой записи пока не установлена.

<a id="sym-425740"></a>

## DpxHdr::get_fi_file_size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 284 · prototype

```
size_t DpxHdr::get_fi_file_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425741"></a>

## DpxHdr::set_fi_file_size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 285 · prototype

```
void DpxHdr::set_fi_file_size(size_t offs)
```

Реализация для этой записи пока не установлена.

<a id="sym-425742"></a>

## DpxHdr::get_fi_version

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 287 · prototype

```
std::string DpxHdr::get_fi_version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425743"></a>

## DpxHdr::set_fi_version

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 288 · prototype

```
void DpxHdr::set_fi_version(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425744"></a>

## DpxHdr::get_fi_file_name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 290 · prototype

```
std::string DpxHdr::get_fi_file_name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425745"></a>

## DpxHdr::set_fi_file_name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 291 · prototype

```
void DpxHdr::set_fi_file_name(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425746"></a>

## DpxHdr::get_fi_creator

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 293 · prototype

```
std::string DpxHdr::get_fi_creator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425747"></a>

## DpxHdr::set_fi_creator

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 294 · prototype

```
void DpxHdr::set_fi_creator(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425748"></a>

## DpxHdr::get_fi_create_time

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 296 · prototype

```
std::string DpxHdr::get_fi_create_time() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425749"></a>

## DpxHdr::set_fi_create_time

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 297 · prototype

```
void DpxHdr::set_fi_create_time(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425750"></a>

## DpxHdr::get_fi_project

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 299 · prototype

```
std::string DpxHdr::get_fi_project() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425751"></a>

## DpxHdr::set_fi_project

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 300 · prototype

```
void DpxHdr::set_fi_project(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425752"></a>

## DpxHdr::get_fi_copyright

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 302 · prototype

```
std::string DpxHdr::get_fi_copyright() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425753"></a>

## DpxHdr::set_fi_copyright

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 303 · prototype

```
void DpxHdr::set_fi_copyright(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425754"></a>

## DpxHdr::set_ii_orientation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 306 · prototype

```
void DpxHdr::set_ii_orientation(uint16_t orientation)
```

Комментарий исходника

```
Image Info
```

<a id="sym-425755"></a>

## DpxHdr::get_ii_orientation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 307 · prototype

```
uint16_t DpxHdr::get_ii_orientation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425756"></a>

## DpxHdr::set_ii_element_number

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 309 · prototype

```
void DpxHdr::set_ii_element_number(uint16_t element_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-425757"></a>

## DpxHdr::get_ii_element_number

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 310 · prototype

```
uint16_t DpxHdr::get_ii_element_number() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425758"></a>

## DpxHdr::set_ii_pixels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 312 · prototype

```
void DpxHdr::set_ii_pixels(uint32_t pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-425759"></a>

## DpxHdr::get_ii_pixels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 313 · prototype

```
size_t DpxHdr::get_ii_pixels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425760"></a>

## DpxHdr::set_ii_lines

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 315 · prototype

```
void DpxHdr::set_ii_lines(uint32_t lines)
```

Реализация для этой записи пока не установлена.

<a id="sym-425761"></a>

## DpxHdr::get_ii_lines

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 316 · prototype

```
size_t DpxHdr::get_ii_lines(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425762"></a>

## DpxHdr::get_ii_image_size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 318 · function

```
size_t DpxHdr::get_ii_image_size()
```

AST · строки 318–349

```
321 Объявляет — uint32_t expectedSize = -1;
322 Если (get_ie_descriptor() == 50)
324   Если ( get_ie_bit_size() == 10 )
325     Записывает в expectedSize значение (uint32_t)(get_ii_pixels() * get_ii_lines() * 4)
326   Иначе
327     Записывает в expectedSize значение (uint32_t)(get_ii_pixels() * get_ii_lines() * 6)
329 Иначе
329   Если (get_ie_descriptor() == 100)
331     Если (get_ii_pixels() % 48 == 0)
332       Записывает в expectedSize значение (uint32_t)(get_ii_pixels() * get_ii_lines() * 8 / 3)
333     Иначе
334       Записывает в expectedSize значение (uint32_t)(((get_ii_pixels()/48+1)*48) * get_ii_lines() * 8 / 3)
347 Возвращает expectedSize
```

<a id="sym-425763"></a>

## DpxHdr::set_ie_data_sign

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 352 · prototype

```
void DpxHdr::set_ie_data_sign(uint32_t sign,int i=0)
```

Комментарий исходника

```
Image Element
```

<a id="sym-425764"></a>

## DpxHdr::get_ie_data_sign

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 353 · prototype

```
size_t DpxHdr::get_ie_data_sign(int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425765"></a>

## DpxHdr::set_ie_ref_low_data

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 355 · prototype

```
void DpxHdr::set_ie_ref_low_data(uint32_t data,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425766"></a>

## DpxHdr::get_ie_ref_low_data

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 356 · prototype

```
size_t DpxHdr::get_ie_ref_low_data(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425767"></a>

## DpxHdr::set_ie_ref_high_data

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 358 · prototype

```
void DpxHdr::set_ie_ref_high_data(uint32_t data,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425768"></a>

## DpxHdr::get_ie_ref_high_data

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 359 · prototype

```
size_t DpxHdr::get_ie_ref_high_data(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425769"></a>

## DpxHdr::set_ie_ref_low_quantity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 361 · prototype

```
void DpxHdr::set_ie_ref_low_quantity(float data,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425770"></a>

## DpxHdr::get_ie_ref_low_quantity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 362 · prototype

```
float DpxHdr::get_ie_ref_low_quantity(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425771"></a>

## DpxHdr::set_ie_ref_high_quantity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 364 · prototype

```
void DpxHdr::set_ie_ref_high_quantity(float data,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425772"></a>

## DpxHdr::get_ie_ref_high_quantity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 365 · prototype

```
float DpxHdr::get_ie_ref_high_quantity(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425773"></a>

## DpxHdr::set_ie_descriptor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 367 · prototype

```
void DpxHdr::set_ie_descriptor(uint8_t desc,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425774"></a>

## DpxHdr::get_ie_descriptor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 368 · prototype

```
uint8_t DpxHdr::get_ie_descriptor(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425775"></a>

## DpxHdr::set_ie_transfer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 370 · prototype

```
void DpxHdr::set_ie_transfer(uint8_t trans,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425776"></a>

## DpxHdr::get_ie_transfer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 371 · prototype

```
uint8_t DpxHdr::get_ie_transfer(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425777"></a>

## DpxHdr::set_ie_colorimetric

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 373 · prototype

```
void DpxHdr::set_ie_colorimetric(uint8_t c,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425778"></a>

## DpxHdr::get_ie_colorimetric

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 374 · prototype

```
uint8_t DpxHdr::get_ie_colorimetric(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425779"></a>

## DpxHdr::set_ie_bit_size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 376 · prototype

```
void DpxHdr::set_ie_bit_size(uint8_t bits,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425780"></a>

## DpxHdr::get_ie_bit_size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 377 · prototype

```
uint8_t DpxHdr::get_ie_bit_size(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425781"></a>

## DpxHdr::set_ie_packing

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 379 · prototype

```
void DpxHdr::set_ie_packing(uint16_t pack,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425782"></a>

## DpxHdr::get_ie_packing

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 380 · prototype

```
uint16_t DpxHdr::get_ie_packing(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425783"></a>

## DpxHdr::set_ie_encoding

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 382 · prototype

```
void DpxHdr::set_ie_encoding(uint16_t enc,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425784"></a>

## DpxHdr::get_ie_encoding

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 383 · prototype

```
uint16_t DpxHdr::get_ie_encoding(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425785"></a>

## DpxHdr::set_ie_data_offset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 385 · prototype

```
void DpxHdr::set_ie_data_offset(uint32_t offs,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425786"></a>

## DpxHdr::get_ie_data_offset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 386 · prototype

```
uint32_t DpxHdr::get_ie_data_offset(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425787"></a>

## DpxHdr::set_ie_eol_padding

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 388 · prototype

```
void DpxHdr::set_ie_eol_padding(uint32_t padding,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425788"></a>

## DpxHdr::get_ie_eol_padding

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 389 · prototype

```
uint32_t DpxHdr::get_ie_eol_padding(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425789"></a>

## DpxHdr::set_ie_eo_image_padding

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 391 · prototype

```
void DpxHdr::set_ie_eo_image_padding(uint32_t padding,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425790"></a>

## DpxHdr::get_ie_eo_image_padding

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 392 · prototype

```
uint32_t DpxHdr::get_ie_eo_image_padding(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425791"></a>

## DpxHdr::get_ie_description

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 394 · prototype

```
std::string DpxHdr::get_ie_description(int i=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425792"></a>

## DpxHdr::set_ie_description

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 395 · prototype

```
void DpxHdr::set_ie_description(const std::string & str,int i=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425793"></a>

## DpxHdr::get_is_filename

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 398 · prototype

```
std::string DpxHdr::get_is_filename() const
```

Комментарий исходника

```
Image Source access.
```

<a id="sym-425794"></a>

## DpxHdr::set_is_filename

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 399 · prototype

```
void DpxHdr::set_is_filename(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425795"></a>

## DpxHdr::get_is_creation_time

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 401 · prototype

```
std::string DpxHdr::get_is_creation_time() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425796"></a>

## DpxHdr::set_is_creation_time

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 402 · prototype

```
void DpxHdr::set_is_creation_time(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425797"></a>

## DpxHdr::get_is_input_device

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 404 · prototype

```
std::string DpxHdr::get_is_input_device() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425798"></a>

## DpxHdr::set_is_input_device

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 405 · prototype

```
void DpxHdr::set_is_input_device(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425799"></a>

## DpxHdr::get_is_input_serial

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 407 · prototype

```
std::string DpxHdr::get_is_input_serial() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425800"></a>

## DpxHdr::set_is_input_serial

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 408 · prototype

```
void DpxHdr::set_is_input_serial(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425801"></a>

## DpxHdr::get_film_mfg_id

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 411 · prototype

```
std::string DpxHdr::get_film_mfg_id() const
```

Комментарий исходника

```
Film header
```

<a id="sym-425802"></a>

## DpxHdr::set_film_mfg_id

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 412 · prototype

```
void DpxHdr::set_film_mfg_id(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425803"></a>

## DpxHdr::get_film_type

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 414 · prototype

```
std::string DpxHdr::get_film_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425804"></a>

## DpxHdr::set_film_type

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 415 · prototype

```
void DpxHdr::set_film_type(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425805"></a>

## DpxHdr::get_film_offset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 417 · prototype

```
std::string DpxHdr::get_film_offset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425806"></a>

## DpxHdr::set_film_offset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 418 · prototype

```
void DpxHdr::set_film_offset(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425807"></a>

## DpxHdr::get_film_prefix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 420 · prototype

```
std::string DpxHdr::get_film_prefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425808"></a>

## DpxHdr::set_film_prefix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 421 · prototype

```
void DpxHdr::set_film_prefix(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425809"></a>

## DpxHdr::get_film_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 423 · prototype

```
std::string DpxHdr::get_film_count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425810"></a>

## DpxHdr::set_film_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 424 · prototype

```
void DpxHdr::set_film_count(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425811"></a>

## DpxHdr::get_film_format

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 426 · prototype

```
std::string DpxHdr::get_film_format() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425812"></a>

## DpxHdr::set_film_format

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 427 · prototype

```
void DpxHdr::set_film_format(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425813"></a>

## DpxHdr::get_film_frame_position

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 429 · prototype

```
size_t DpxHdr::get_film_frame_position() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425814"></a>

## DpxHdr::set_film_frame_position

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 430 · prototype

```
void DpxHdr::set_film_frame_position(size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-425815"></a>

## DpxHdr::get_film_sequence_len

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 432 · prototype

```
size_t DpxHdr::get_film_sequence_len() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425816"></a>

## DpxHdr::set_film_sequence_len

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 433 · prototype

```
void DpxHdr::set_film_sequence_len(size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-425817"></a>

## DpxHdr::get_film_held_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 435 · prototype

```
size_t DpxHdr::get_film_held_count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425818"></a>

## DpxHdr::set_film_held_count

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 436 · prototype

```
void DpxHdr::set_film_held_count(size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-425819"></a>

## DpxHdr::get_film_frame_rate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 438 · prototype

```
float DpxHdr::get_film_frame_rate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425820"></a>

## DpxHdr::set_film_frame_rate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 439 · prototype

```
void DpxHdr::set_film_frame_rate(float len)
```

Реализация для этой записи пока не установлена.

<a id="sym-425821"></a>

## DpxHdr::get_film_shutter_angle

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 441 · prototype

```
float DpxHdr::get_film_shutter_angle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425822"></a>

## DpxHdr::set_film_shutter_angle

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 442 · prototype

```
void DpxHdr::set_film_shutter_angle(float)
```

Реализация для этой записи пока не установлена.

<a id="sym-425823"></a>

## DpxHdr::get_film_frame_id

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 444 · prototype

```
std::string DpxHdr::get_film_frame_id() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425824"></a>

## DpxHdr::set_film_frame_id

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 445 · prototype

```
void DpxHdr::set_film_frame_id(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425825"></a>

## DpxHdr::get_film_slate_info

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 447 · prototype

```
std::string DpxHdr::get_film_slate_info() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425826"></a>

## DpxHdr::set_film_slate_info

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 448 · prototype

```
void DpxHdr::set_film_slate_info(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-425827"></a>

## DpxHdr::get_tv_timecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 451 · prototype

```
size_t DpxHdr::get_tv_timecode() const
```

Комментарий исходника

```
TV header
```

<a id="sym-425828"></a>

## DpxHdr::set_tv_timecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 452 · prototype

```
void DpxHdr::set_tv_timecode(size_t tc)
```

Реализация для этой записи пока не установлена.

<a id="sym-425829"></a>

## DpxHdr::get_tv_userbits

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 454 · prototype

```
size_t DpxHdr::get_tv_userbits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425830"></a>

## DpxHdr::set_tv_userbits

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 455 · prototype

```
void DpxHdr::set_tv_userbits(size_t tc)
```

Реализация для этой записи пока не установлена.

<a id="sym-425831"></a>

## DpxHdr::get_tv_frame_rate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 457 · prototype

```
float DpxHdr::get_tv_frame_rate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425832"></a>

## DpxHdr::set_tv_frame_rate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 458 · prototype

```
void DpxHdr::set_tv_frame_rate(float fr)
```

Реализация для этой записи пока не установлена.

<a id="sym-425833"></a>

## DpxHdr::get_tv_interlace

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 460 · prototype

```
uint8_t DpxHdr::get_tv_interlace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-425834"></a>

## DpxHdr::set_tv_interlace

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 461 · prototype

```
void DpxHdr::set_tv_interlace(uint8_t interlace)
```

Реализация для этой записи пока не установлена.

<a id="sym-425835"></a>

## DpxHdr::GetHdr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 463 · function

```
const DPX_header_t & DpxHdr::GetHdr(void) const
```

Границы Ctags · строки 463–466

```
465 Возвращает (m_hdr)
```

<a id="sym-425836"></a>

## DpxHdr::GetHdr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 468 · function

```
DPX_header_t & DpxHdr::GetHdr(void)
```

Границы Ctags · строки 468–471

```
470 Возвращает (m_hdr)
```

<a id="sym-425837"></a>

## DpxHdr::GetHdrSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpx_hdr.h, строка 473 · function

```
size_t DpxHdr::GetHdrSize(void) const
```

AST · строки 473–476

```
475 Возвращает (sizeof(DPX_header_t))
```

<a id="sym-425838"></a>

## AJADPXFileIO::AJADPXFileIO

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 26 · prototype

```
AJA_EXPORT AJADPXFileIO::AJADPXFileIO()
```

Комментарий исходника

```
@brief	Constructs a DPX file IO object.
@note	Do not call this method without first calling the SetPath method.
```

<a id="sym-425839"></a>

## AJADPXFileIO::~AJADPXFileIO

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 28 · prototype

```
AJA_EXPORT AJADPXFileIO::~AJADPXFileIO()
```

Реализация для этой записи пока не установлена.

<a id="sym-425840"></a>

## AJADPXFileIO::GetFileList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 33 · prototype

```
AJA_EXPORT std::vector<std::string> & AJADPXFileIO::GetFileList()
```

Комментарий исходника

```
@brief		Returns the list of DPX files that were found at the destination.
```

<a id="sym-425841"></a>

## AJADPXFileIO::GetFileCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 38 · prototype

```
AJA_EXPORT uint32_t AJADPXFileIO::GetFileCount() const
```

Комментарий исходника

```
@brief		Returns the number of DPX files in the location specified by the path.
```

<a id="sym-425842"></a>

## AJADPXFileIO::GetIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 43 · prototype

```
AJA_EXPORT uint32_t AJADPXFileIO::GetIndex() const
```

Комментарий исходника

```
@brief		Returns the index in the file list of the next file to be read.
```

<a id="sym-425843"></a>

## AJADPXFileIO::GetLoopMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 48 · prototype

```
AJA_EXPORT bool AJADPXFileIO::GetLoopMode() const
```

Комментарий исходника

```
@brief		Returns the current setting of the loop play control.
```

<a id="sym-425844"></a>

## AJADPXFileIO::GetPauseMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 53 · prototype

```
AJA_EXPORT bool AJADPXFileIO::GetPauseMode() const
```

Комментарий исходника

```
@brief		Returns the current setting of the pause control.
```

<a id="sym-425845"></a>

## AJADPXFileIO::GetPath

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 58 · prototype

```
AJA_EXPORT std::string AJADPXFileIO::GetPath() const
```

Комментарий исходника

```
@brief		Returns the current path to the DPX files to be read.
```

<a id="sym-425846"></a>

## AJADPXFileIO::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 65 · prototype

```
AJA_EXPORT AJAStatus AJADPXFileIO::Read(const uint32_t inIndex)
```

Комментарий исходника

```
@brief		Read only the header from the specified file in the DPX sequence.
@param[in]	inIndex		Specifies the index number of the file to read.
0 <= outIndex <= FileCount
```

<a id="sym-425847"></a>

## AJADPXFileIO::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 74 · prototype

```
AJA_EXPORT AJAStatus AJADPXFileIO::Read(uint8_t & outBuffer,const uint32_t inBufferSize,uint32_t & outIndex)
```

Комментарий исходника

```
@brief		Read the next file in the DPX sequence.
@param[out]	outBuffer		Receives the DPX file image payload.
@param[in]	inBufferSize	Specifies the maximum number of bytes to store in outBuffer.
@param[out]	outIndex		Receives the index number of the file read.
0 <= outIndex <= FileCount
```

<a id="sym-425848"></a>

## AJADPXFileIO::SetFileList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 81 · prototype

```
void AJADPXFileIO::SetFileList(std::vector<std::string> & list)
```

Комментарий исходника

```
@brief		Specifies an ordered list of DPX files to read.
```

<a id="sym-425849"></a>

## AJADPXFileIO::SetIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 86 · prototype

```
AJA_EXPORT AJAStatus AJADPXFileIO::SetIndex(const uint32_t & index)
```

Комментарий исходника

```
@brief		Specifies the index in the file list of the next file to be read.
```

<a id="sym-425850"></a>

## AJADPXFileIO::SetLoopMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 93 · prototype

```
AJA_EXPORT void AJADPXFileIO::SetLoopMode(bool mode)
```

Комментарий исходника

```
@brief		Specifies the setting of the loop play control.
If true, the last file of a sequence is followed by the first file.
If false, attempting to read beyond the end of a sequence is an error.
```

<a id="sym-425851"></a>

## AJADPXFileIO::SetPauseMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 100 · prototype

```
AJA_EXPORT void AJADPXFileIO::SetPauseMode(bool mode)
```

Комментарий исходника

```
@brief		Specifies the setting of the pause control.
If true, pause mode will take effect.
If false, pause mode is canceled.
```

<a id="sym-425852"></a>

## AJADPXFileIO::SetPath

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 108 · prototype

```
AJA_EXPORT AJAStatus AJADPXFileIO::SetPath(const std::string & inPath)
```

Комментарий исходника

```
@brief		Change the path to the DPX files to be read.
@param[in]	inPath			Specifies the path to where the DPX files are located.
The file count will change to reflect the number of
files present in the new location.
```

<a id="sym-425853"></a>

## AJADPXFileIO::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/dpxfileio.h, строка 116 · prototype

```
AJA_EXPORT AJAStatus AJADPXFileIO::Write(const uint8_t & inBuffer,const uint32_t inBufferSize,const uint32_t & inIndex) const
```

Комментарий исходника

```
@brief		Write a DPX file.
@param[in]	inBuffer		Specifies the DPX file image payload.
@param[in]	inBufferSize	Specifies the number of payload bytes in inBuffer.
@param[in]	inIndex			Specifies the index number to be appended to the file name.
```

<a id="sym-425854"></a>

## CreateGuid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/guid.h, строка 30 · prototype

```
std::string AJA_EXPORT CreateGuid(void)
```

Комментарий исходника

```
Generates a uuid.

@return		An STL string that contains the new UUID.
```

<a id="sym-425855"></a>

## displayArgs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 208 · prototype

```
AJA_EXPORT void displayArgs(poptContext con,UNUSED (enum poptCallbackReason foo),struct poptOption * key,UNUSED (const char * arg),UNUSED (void * data))
```

Реализация для этой записи пока не установлена.

<a id="sym-425856"></a>

## poptFreeContext

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 252 · prototype

```
AJA_EXPORT poptContext poptFreeContext(poptContext con)
```

Комментарий исходника

```
\ingroup popt
Destroy context.
@param con		context
@return		NULL always
```

<a id="sym-425857"></a>

## poptGetContext

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 263 · prototype

```
AJA_EXPORT poptContext poptGetContext(const char * name,int argc,const char ** argv,const struct poptOption * options,unsigned int flags)
```

Комментарий исходника

```
\ingroup popt
Initialize popt context.
@param name		context name (usually argv[0] program name)
@param argc		no. of arguments
@param argv		argument array
@param options	address of popt option table
@param flags		or'd POPT_CONTEXT_* bits
@return		initialized popt context
```

<a id="sym-425858"></a>

## poptFini

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 274 · prototype

```
poptContext poptFini(poptContext con)
```

Комментарий исходника

```
\ingroup popt
Destroy context (alternative implementation).
@param con		context
@return		NULL always
```

<a id="sym-425859"></a>

## poptInit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 285 · prototype

```
poptContext poptInit(int argc,const char ** argv,const struct poptOption * options,const char * configPaths)
```

Комментарий исходника

```
\ingroup popt
Initialize popt context (alternative implementation).
This routine does poptGetContext() and then poptReadConfigFiles().
@param argc		no. of arguments
@param argv		argument array
@param options	address of popt option table
@param configPaths	colon separated file path(s) to read.
@return		initialized popt context (NULL on error).
```

<a id="sym-425860"></a>

## poptResetContext

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 293 · prototype

```
void poptResetContext(poptContext con)
```

Комментарий исходника

```
\ingroup popt
Reinitialize popt context.
@param con		context
```

<a id="sym-425861"></a>

## poptGetNextOpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 300 · prototype

```
AJA_EXPORT int poptGetNextOpt(poptContext con)
```

Комментарий исходника

```
\ingroup popt
Return value of next option found.
@param con		context
@return		next option val, -1 on last item, POPT_ERROR_* on error
```

<a id="sym-425862"></a>

## poptGetOptArg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 307 · prototype

```
AJA_EXPORT char * poptGetOptArg(poptContext con)
```

Комментарий исходника

```
\ingroup popt
Return next option argument (if any).
@param con		context
@return		option argument, NULL if no argument is available
```

<a id="sym-425863"></a>

## poptGetArg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 314 · prototype

```
AJA_EXPORT const char * poptGetArg(poptContext con)
```

Комментарий исходника

```
\ingroup popt
Return next argument.
@param con		context
@return		next argument, NULL if no argument is available
```

<a id="sym-425864"></a>

## poptPeekArg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 321 · prototype

```
const char * poptPeekArg(poptContext con)
```

Комментарий исходника

```
\ingroup popt
Peek at current argument.
@param con		context
@return		current argument, NULL if no argument is available
```

<a id="sym-425865"></a>

## poptGetArgs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 328 · prototype

```
const char ** poptGetArgs(poptContext con)
```

Комментарий исходника

```
\ingroup popt
Return remaining arguments.
@param con		context
@return		argument array, NULL terminated
```

<a id="sym-425866"></a>

## poptBadOption

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 336 · prototype

```
AJA_EXPORT const char * poptBadOption(poptContext con,unsigned int flags)
```

Комментарий исходника

```
\ingroup popt
Return the option which caused the most recent error.
@param con		context
@param flags		option flags
@return		offending option
```

<a id="sym-425867"></a>

## poptStuffArgs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 344 · prototype

```
int poptStuffArgs(poptContext con,const char ** argv)
```

Комментарий исходника

```
\ingroup popt
Add arguments to context.
@param con		context
@param argv		argument array, NULL terminated
@return		0 on success, POPT_ERROR_OPTSTOODEEP on failure
```

<a id="sym-425868"></a>

## poptAddAlias

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 355 · prototype

```
int poptAddAlias(poptContext con,struct poptAlias alias,int flags)
```

Комментарий исходника

```
\ingroup popt
Add alias to context.
@todo Pass alias by reference, not value.
@note This function is deprecated. Use poptAddItem instead.
@param con		context
@param alias		alias to add
@param flags		(unused)
@return		0 on success
```

<a id="sym-425869"></a>

## poptAddItem

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 364 · prototype

```
int poptAddItem(poptContext con,poptItem newItem,int flags)
```

Комментарий исходника

```
\ingroup popt
Add alias/exec item to context.
@param con		context
@param newItem	alias/exec item to add
@param flags		0 for alias, 1 for exec
@return		0 on success
```

<a id="sym-425870"></a>

## poptSaneFile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 371 · prototype

```
int poptSaneFile(const char * fn)
```

Комментарий исходника

```
\ingroup popt
Perform sanity checks on a file path.
@param fn		file name
@return		0 on OK, 1 on NOTOK.
```

<a id="sym-425871"></a>

## poptReadFile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 381 · prototype

```
int poptReadFile(const char * fn,char ** bp,size_t * nbp,int flags)
```

Комментарий исходника

```
Read a file into a buffer.
@param fn		file name
@retval *bp		buffer (malloc'd) (or NULL)
@retval *nbp		no. of bytes in buffer (including final NUL) (or NULL)
@param flags		1 to trim escaped newlines
return		0 on success
```

<a id="sym-425872"></a>

## poptReadConfigFile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 391 · prototype

```
int poptReadConfigFile(poptContext con,const char * fn)
```

Комментарий исходника

```
\ingroup popt
Read configuration file.
@param con		context
@param fn		file name to read
@return		0 on success, POPT_ERROR_ERRNO on failure
```

<a id="sym-425873"></a>

## poptReadConfigFiles

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 402 · prototype

```
int poptReadConfigFiles(poptContext con,const char * paths)
```

Комментарий исходника

```
\ingroup popt
Read configuration file(s).
Colon separated files to read, looping over poptReadConfigFile().
Note that an '@' character preceeding a path in the list will
also perform additional sanity checks on the file before reading.
@param con		context
@param paths		colon separated file name(s) to read
@return		0 on success, POPT_ERROR_BADCONFIG on failure
```

<a id="sym-425874"></a>

## poptReadDefaultConfig

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 410 · prototype

```
int poptReadDefaultConfig(poptContext con,int useEnv)
```

Комментарий исходника

```
\ingroup popt
Read default configuration from /etc/popt and $HOME/.popt.
@param con		context
@param useEnv	(unused)
@return		0 on success, POPT_ERROR_ERRNO on failure
```

<a id="sym-425875"></a>

## poptDupArgv

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 423 · prototype

```
int poptDupArgv(int argc,const char ** argv,int * argcPtr,const char *** argvPtr)
```

Комментарий исходника

```
\ingroup popt
Duplicate an argument array.
@note: The argument array is malloc'd as a single area, so only argv must
be free'd.

@param argc		no. of arguments
@param argv		argument array
@retval argcPtr	address of returned no. of arguments
@retval argvPtr	address of returned argument array
@return		0 on success, POPT_ERROR_NOARG on failure
```

<a id="sym-425876"></a>

## poptParseArgvString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 438 · prototype

```
int poptParseArgvString(const char * s,int * argcPtr,const char *** argvPtr)
```

Комментарий исходника

```
\ingroup popt
Parse a string into an argument array.
The parse allows ', ", and \ quoting, but ' is treated the same as " and
both may include \ quotes.
@note: The argument array is malloc'd as a single area, so only argv must
be free'd.

@param s		string to parse
@retval argcPtr	address of returned no. of arguments
@retval argvPtr	address of returned argument array
```

<a id="sym-425877"></a>

## poptConfigFileToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 487 · prototype

```
int poptConfigFileToString(FILE * fp,char ** argstrp,int flags)
```

Комментарий исходника

```
\ingroup popt
Parses an input configuration file and returns an string that is a
command line.  For use with popt.  You must free the return value when done.

Given the file:
\verbatim
# this line is ignored
#	this one too
aaa
bbb
ccc
bla=bla

this_is	  =	  fdsafdas
bad_line=
reall bad line
reall bad line  = again
5555=	55555
test = with lots of spaces
\endverbatim

The result is:
\verbatim
--aaa --bbb --ccc --bla="bla" --this_is="fdsafdas" --5555="55555" --test="with lots of spaces"
\endverbatim

Passing this to poptParseArgvString() yields an argv of:
\verbatim
'--aaa'
'--bbb'
'--ccc'
'--bla=bla'
'--this_is=fdsafdas'
'--5555=55555'
'--test=with lots of spaces'
\endverbatim

@bug NULL is returned if file line is too long.
@bug Silently ignores invalid lines.

@param fp		file handle to read
@param argstrp	return string of options (malloc'd)
@param flags		unused
@return		0 on success
@see			poptParseArgvString
```

<a id="sym-425878"></a>

## poptStrerror

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 494 · prototype

```
AJA_EXPORT const char * poptStrerror(const int error)
```

Комментарий исходника

```
\ingroup popt
Return formatted error string for popt failure.
@param error		popt error
@return		error string
```

<a id="sym-425879"></a>

## poptSetExecPath

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 502 · prototype

```
void poptSetExecPath(poptContext con,const char * path,int allowAbsolute)
```

Комментарий исходника

```
\ingroup popt
Limit search for executables.
@param con		context
@param path		single path to search for executables
@param allowAbsolute absolute paths only?
```

<a id="sym-425880"></a>

## poptPrintHelp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 510 · prototype

```
void poptPrintHelp(poptContext con,FILE * fp,int flags)
```

Комментарий исходника

```
\ingroup popt
Print detailed description of options.
@param con		context
@param fp		ouput file handle
@param flags		(unused)
```

<a id="sym-425881"></a>

## poptPrintUsage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 518 · prototype

```
void poptPrintUsage(poptContext con,FILE * fp,int flags)
```

Комментарий исходника

```
\ingroup popt
Print terse description of options.
@param con		context
@param fp		ouput file handle
@param flags		(unused)
```

<a id="sym-425882"></a>

## poptSetOtherOptionHelp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 525 · prototype

```
void poptSetOtherOptionHelp(poptContext con,const char * text)
```

Комментарий исходника

```
\ingroup popt
Provide text to replace default "[OPTION...]" in help/usage output.
@param con		context
@param text		replacement text
```

<a id="sym-425883"></a>

## poptGetInvocationName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 532 · prototype

```
const char * poptGetInvocationName(poptContext con)
```

Комментарий исходника

```
\ingroup popt
Return argv[0] from context.
@param con		context
@return		argv[0]
```

<a id="sym-425884"></a>

## poptStrippedArgv

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 541 · prototype

```
int poptStrippedArgv(poptContext con,int argc,char ** argv)
```

Комментарий исходника

```
\ingroup popt
Shuffle argv pointers to remove stripped args, returns new argc.
@param con		context
@param argc		no. of args
@param argv		arg vector
@return		new argc
```

<a id="sym-425885"></a>

## poptSaveString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 550 · prototype

```
int poptSaveString(const char *** argvp,unsigned int argInfo,const char * val)
```

Комментарий исходника

```
Add a string to an argv array.
@retval *argvp	argv array
@param argInfo	(unused)
@param val		string arg to add (using strdup)
@return		0 on success, POPT_ERROR_NULLARG/POPT_ERROR_BADOPERATION
```

<a id="sym-425886"></a>

## poptSaveLongLong

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 561 · prototype

```
int poptSaveLongLong(long long * arg,unsigned int argInfo,long long aLongLong)
```

Комментарий исходника

```
Save a long long, performing logical operation with value.
@warning Alignment check may be too strict on certain platorms.
@param arg		integer pointer, aligned on int boundary.
@param argInfo	logical operation (see POPT_ARGFLAG_*)
@param aLongLong value to use
@return		0 on success, POPT_ERROR_NULLARG/POPT_ERROR_BADOPERATION
```

<a id="sym-425887"></a>

## poptSaveLong

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 572 · prototype

```
int poptSaveLong(long * arg,unsigned int argInfo,long aLong)
```

Комментарий исходника

```
Save a long, performing logical operation with value.
@warning Alignment check may be too strict on certain platorms.
@param arg		integer pointer, aligned on int boundary.
@param argInfo	logical operation (see POPT_ARGFLAG_*)
@param aLong		value to use
@return		0 on success, POPT_ERROR_NULLARG/POPT_ERROR_BADOPERATION
```

<a id="sym-425888"></a>

## poptSaveShort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 582 · prototype

```
int poptSaveShort(short * arg,unsigned int argInfo,long aLong)
```

Комментарий исходника

```
Save a short integer, performing logical operation with value.
@warning Alignment check may be too strict on certain platorms.
@param arg		short pointer, aligned on short boundary.
@param argInfo	logical operation (see POPT_ARGFLAG_*)
@param aLong		value to use
@return		0 on success, POPT_ERROR_NULLARG/POPT_ERROR_BADOPERATION
```

<a id="sym-425889"></a>

## poptSaveInt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 592 · prototype

```
int poptSaveInt(int * arg,unsigned int argInfo,long aLong)
```

Комментарий исходника

```
Save an integer, performing logical operation with value.
@warning Alignment check may be too strict on certain platorms.
@param arg		integer pointer, aligned on int boundary.
@param argInfo	logical operation (see POPT_ARGFLAG_*)
@param aLong		value to use
@return		0 on success, POPT_ERROR_NULLARG/POPT_ERROR_BADOPERATION
```

<a id="sym-425890"></a>

## poptBitsAdd

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 607 · prototype

```
int poptBitsAdd(poptBits bits,const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-425891"></a>

## poptBitsChk

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 608 · prototype

```
int poptBitsChk(poptBits bits,const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-425892"></a>

## poptBitsClr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 609 · prototype

```
int poptBitsClr(poptBits bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-425893"></a>

## poptBitsDel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 610 · prototype

```
int poptBitsDel(poptBits bits,const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-425894"></a>

## poptBitsIntersect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 611 · prototype

```
int poptBitsIntersect(poptBits * ap,const poptBits b)
```

Реализация для этой записи пока не установлена.

<a id="sym-425895"></a>

## poptBitsUnion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 612 · prototype

```
int poptBitsUnion(poptBits * ap,const poptBits b)
```

Реализация для этой записи пока не установлена.

<a id="sym-425896"></a>

## poptBitsArgs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 613 · prototype

```
int poptBitsArgs(poptContext con,poptBits * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-425897"></a>

## poptSaveBits

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/options_popt.h, строка 622 · prototype

```
int poptSaveBits(poptBits * bitsp,unsigned int argInfo,const char * s)
```

Комментарий исходника

```
Save a string into a bit set (experimental).
@retval *bits	bit set (lazily malloc'd if NULL)
@param argInfo	logical operation (see POPT_ARGFLAG_*)
@param s		string to add to bit set
@return		0 on success, POPT_ERROR_NULLARG/POPT_ERROR_BADOPERATION
```

<a id="sym-425898"></a>

## AJAPerformance::AJAPerformance

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 34 · prototype

```
AJAPerformance::AJAPerformance(const std::string & name,AJATimerPrecision precision=AJATimerPrecisionMilliseconds,uint64_t skipEntries=0)
```

Комментарий исходника

```
Constructor

@param[in]	name The name for the performance object.
@param[in]	precision The Precision units to use.
@param[in]	skipEntries The number of entries to skip over before tracking performance,
						the idea here is to skip over any "warm-up" period.
```

<a id="sym-425899"></a>

## AJAPerformance::AJAPerformance

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 47 · prototype

```
AJAPerformance::AJAPerformance(const std::string & name,const AJAPerformanceExtraMap & values,AJATimerPrecision precision=AJATimerPrecisionMilliseconds,uint64_t skipEntries=0)
```

Комментарий исходника

```
Constructor

@param[in]	name The name for the performance object.
@param[in]	values Extra values that can be stored along with performance info.
@param[in]	precision The Precision units to use.
@param[in]	skipEntries The number of entries to skip over before tracking performance,
						the idea here is to skip over any "warm-up" period.
```

<a id="sym-425900"></a>

## AJAPerformance::AJAPerformance

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 58 · prototype

```
AJAPerformance::AJAPerformance(AJATimerPrecision precision=AJATimerPrecisionMilliseconds,uint64_t skipEntries=0)
```

Комментарий исходника

```
Constructor

@param[in]	precision The Precision units to use.
@param[in]	skipEntries The number of entries to skip over before tracking performance,
						the idea here is to skip over any "warm-up" period.
```

<a id="sym-425901"></a>

## AJAPerformance::~AJAPerformance

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 61 · prototype

```
AJAPerformance::~AJAPerformance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-425902"></a>

## AJAPerformance::SetExtras

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 68 · prototype

```
void AJAPerformance::SetExtras(const AJAPerformanceExtraMap & values)
```

Комментарий исходника

```
Set extra values that can be stored along with performance info

@param[in]	values The extra values to assign to this object
```

<a id="sym-425903"></a>

## AJAPerformance::Start

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 73 · prototype

```
void AJAPerformance::Start(void)
```

Комментарий исходника

```
Start the timer of the performance object
```

<a id="sym-425904"></a>

## AJAPerformance::Stop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 79 · prototype

```
void AJAPerformance::Stop(void)
```

Комментарий исходника

```
Stop the timer of the performance object and updates the performance stats:
number of entries, min time, max time, total time
```

<a id="sym-425905"></a>

## AJAPerformance::Report

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 87 · prototype

```
void AJAPerformance::Report(const std::string & name="",const char * pFileName=NULL,int32_t lineNumber=-1)
```

Комментарий исходника

```
Print out a performance report to AJADebug
@param[in]	name Name to use in printout, if empty will use the name passed in constructor
@param[in]	pFileName	The source filename reporting the performace.
@param[in]	lineNumber	The line number in the source file reporting the performance.
```

<a id="sym-425906"></a>

## AJAPerformance::Name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 92 · prototype

```
std::string AJAPerformance::Name(void)
```

Комментарий исходника

```
Returns the name for the performance object that was set in the constructor
```

<a id="sym-425907"></a>

## AJAPerformance::Precision

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 97 · prototype

```
AJATimerPrecision AJAPerformance::Precision(void)
```

Комментарий исходника

```
Returns the Precision units set in the constructor
```

<a id="sym-425908"></a>

## AJAPerformance::Entries

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 102 · prototype

```
uint64_t AJAPerformance::Entries(void)
```

Комментарий исходника

```
Returns the number of times that the start/stop pair has been called
```

<a id="sym-425909"></a>

## AJAPerformance::TotalTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 107 · prototype

```
uint64_t AJAPerformance::TotalTime(void)
```

Комментарий исходника

```
Returns the total elapsed time between all start/stop pairs (in Precision units)
```

<a id="sym-425910"></a>

## AJAPerformance::MinTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 112 · prototype

```
uint64_t AJAPerformance::MinTime(void)
```

Комментарий исходника

```
Returns the minimum time between all start/stop pairs (in Precision units)
```

<a id="sym-425911"></a>

## AJAPerformance::MaxTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 117 · prototype

```
uint64_t AJAPerformance::MaxTime(void)
```

Комментарий исходника

```
Returns the maximum time between all start/stop pairs (in Precision units)
```

<a id="sym-425912"></a>

## AJAPerformance::Mean

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 122 · prototype

```
double AJAPerformance::Mean(void)
```

Комментарий исходника

```
Returns the mean (average) time of all start/stop pairs (in Precision units)
```

<a id="sym-425913"></a>

## AJAPerformance::Variance

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 127 · prototype

```
double AJAPerformance::Variance(void)
```

Комментарий исходника

```
Returns the variance of all start/stop pairs (in Precision units)
```

<a id="sym-425914"></a>

## AJAPerformance::StandardDeviation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 132 · prototype

```
double AJAPerformance::StandardDeviation(void)
```

Комментарий исходника

```
Returns the standard deviation of all start/stop pairs (in Precision units)
```

<a id="sym-425915"></a>

## AJAPerformance::Extras

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 137 · prototype

```
const AJAPerformanceExtraMap AJAPerformance::Extras(void)
```

Комментарий исходника

```
Returns a map of any extra values stored in the performance object
```

<a id="sym-425916"></a>

## AJAPerformanceTracking_start

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 156 · prototype

```
bool AJAPerformanceTracking_start(AJAPerformanceTracking & stats,std::string key,AJATimerPrecision precision=AJATimerPrecisionMilliseconds,uint64_t skipEntries=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425917"></a>

## AJAPerformanceTracking_start

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 161 · prototype

```
bool AJAPerformanceTracking_start(AJAPerformanceTracking & stats,std::string key,const AJAPerformanceExtraMap & extras,AJATimerPrecision precision=AJATimerPrecisionMilliseconds,uint64_t skipEntries=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-425918"></a>

## AJAPerformanceTracking_stop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 166 · prototype

```
bool AJAPerformanceTracking_stop(AJAPerformanceTracking & stats,std::string key)
```

Реализация для этой записи пока не установлена.

<a id="sym-425919"></a>

## AJAPerformanceTracking_report

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/performance.h, строка 168 · prototype

```
bool AJAPerformanceTracking_report(AJAPerformanceTracking & stats,std::string title="",const char * pFileName=NULL,int32_t lineNumber=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-425920"></a>

## AJAPixelFormat::AJAPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 47 · prototype

```
AJAPixelFormat::AJAPixelFormat()
```

Вхождение вызова · строки 47–47

```
47 В теле другой функции вызывается AJAPixelFormat(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425921"></a>

## AJAPixelFormat::AJAPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 48 · prototype

```
AJAPixelFormat::AJAPixelFormat(AJA_PixelFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-425922"></a>

## AJAPixelFormat::~AJAPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 49 · prototype

```
AJAPixelFormat::~AJAPixelFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-425923"></a>

## AJAPixelFormat::Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 56 · prototype

```
void AJAPixelFormat::Set(AJA_PixelFormat format)
```

Комментарий исходника

```
Set current format value.

@param[in]	format	  new AJA_PixelFormat.
```

<a id="sym-425924"></a>

## AJAPixelFormat::Query

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 63 · prototype

```
AJA_PixelFormat AJAPixelFormat::Query(void)
```

Комментарий исходника

```
Query current format value.

@return		current AJA_PixelFormat value.
```

<a id="sym-425925"></a>

## AJAPixelFormat::QueryFourCC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 70 · prototype

```
uint32_t AJAPixelFormat::QueryFourCC(void)
```

Комментарий исходника

```
Query current fourCC value.

@return		current FourCC value.
```

<a id="sym-425926"></a>

## AJAPixelFormat::QueryDisplayName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 77 · prototype

```
const char * AJAPixelFormat::QueryDisplayName(void)
```

Комментарий исходника

```
Query display name.

@return		current display name.
```

<a id="sym-425927"></a>

## AJAPixelFormat::QueryRgb

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 84 · prototype

```
bool AJAPixelFormat::QueryRgb(void)
```

Комментарий исходника

```
Query RGB.

@return		whether or not current format is RGB.
```

<a id="sym-425928"></a>

## AJAPixelFormat::QueryBitDepth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 91 · prototype

```
uint32_t AJAPixelFormat::QueryBitDepth()
```

Комментарий исходника

```
Query max bit depth per component for specified format

@return		bit depth per component for specified format
```

<a id="sym-425929"></a>

## AJAPixelFormat::QueryBitDepth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 92 · prototype

```
uint32_t AJAPixelFormat::QueryBitDepth(AJA_PixelFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-425930"></a>

## AJAPixelFormat::QuerySubSampleType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 99 · prototype

```
AJASubSampleType AJAPixelFormat::QuerySubSampleType()
```

Комментарий исходника

```
Query chroma sub-sample type

@return		chroma sub-sample type
```

<a id="sym-425931"></a>

## AJAPixelFormat::QuerySubSampleType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 100 · prototype

```
AJASubSampleType AJAPixelFormat::QuerySubSampleType(AJA_PixelFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-425932"></a>

## AJAPixelFormat::QueryPlaneCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 107 · prototype

```
uint32_t AJAPixelFormat::QueryPlaneCount()
```

Комментарий исходника

```
Query plane count

@return		plane count
```

<a id="sym-425933"></a>

## AJAPixelFormat::QueryPlaneCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 108 · prototype

```
uint32_t AJAPixelFormat::QueryPlaneCount(AJA_PixelFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-425934"></a>

## AJAPixelFormat::QueryIsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 116 · prototype

```
bool AJAPixelFormat::QueryIsValid()
```

Комментарий исходника

```
Query is valid

@return		true if AJA pixel format is valid
```

<a id="sym-425935"></a>

## AJAPixelFormat::QueryIsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 117 · prototype

```
bool AJAPixelFormat::QueryIsValid(AJA_PixelFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-425936"></a>

## AJAPixelFormat::QueryScaleType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 125 · prototype

```
AJAScaleType AJAPixelFormat::QueryScaleType(void)
```

Комментарий исходника

```
Query Scale Type.

@return		what type of scale format uses if any.
```

<a id="sym-425937"></a>

## AJAPixelFormat::QueryNumberPossibleFormats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 133 · prototype

```
int AJAPixelFormat::QueryNumberPossibleFormats()
```

Комментарий исходника

```
Static method to get number of possible formats
Useful for filling out GUI's

@return		number of possible formats
```

<a id="sym-425938"></a>

## AJAPixelFormat::QueryFormatAtIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 143 · prototype

```
bool AJAPixelFormat::QueryFormatAtIndex(int index,AJAPixelFormat & fmt)
```

Комментарий исходника

```
Static method to get a format out of table of all possible formats

@param[in]	index	Zero-based index value.
@param[out] fmt		Receives format for index.
					Unmodified if index out of bounds.
@return		true if index within bounds
```

<a id="sym-425939"></a>

## AJAPixelFormat::QueryIsScalable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 156 · prototype

```
bool AJAPixelFormat::QueryIsScalable(uint32_t bitmapWidth,uint32_t wireWidth,uint32_t xAspect,uint32_t yAspect,AJA_PixelFormat * pMatchingFormat,AJA_PixelFormat * pScalingFormat)
```

Комментарий исходника

```
Static method to see if a source and target resolution are scalable

@param[in]	bitmapWidth	 width of the bitmap in PC memory
@param[in]	wireWidth	 width of the bitmap in Kona memory
@param[in]	xAspect		 Horizontal component of aspect ratio
@param[in]	yAspect		 Vertical component of aspect ratio
@param[in]	pMatchingFormat	 Pixel format used for matching
@param[out] pScalingFormat	 Receives scaling pixel format
@return		returns true if one of the pixel formats will suffice for scaling
```

<a id="sym-425940"></a>

## AJAPixelFormat::ConvertWidth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 167 · prototype

```
bool AJAPixelFormat::ConvertWidth(AJAScaleType scaleType,int xIn,int & xOut)
```

Комментарий исходника

```
Static method to convert scaled x resolution

@param[in]	scaleType	type of scaling to be done
@param[in]	xIn			either the wire or bitmap resolution
@param[out] xOut		the corrected resolution
@return		returns true if conversion occurred
```

<a id="sym-425941"></a>

## AJAPixelFormat::ConvertAspect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 179 · prototype

```
bool AJAPixelFormat::ConvertAspect(AJAScaleType scaleType,int hIn,int vIn,int & hOut,int & vOut)
```

Комментарий исходника

```
Static method to convert aspect ratio from wire to bitmap

@param[in]	scaleType	Type of scaling to be done
@param[in]	hIn			Horizontal value to convert
@param[in]	vIn			Vertical value to convert
@param[out] hOut		Converted horizontal value
@param[out] vOut		Converted vertical value
@return		True if conversion occurred
```

<a id="sym-425942"></a>

## AJAPixelFormat::QueryScaleType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 190 · prototype

```
bool AJAPixelFormat::QueryScaleType(int xWire,int xBitmap,AJA_PixelFormat & primaryFormat,AJAScaleType & scaleType)
```

Комментарий исходника

```
Static method to provide a suggested scaling type and primary pixel format

@param[in]	xWire		   wire resolution
@param[in]	xBitmap		   bitmap resolution
@param[out] primaryFormat  unscaled pixel format
@param[out] scaleType	   type of scaling that needs to occur
@return		returns true if conversion occurred
```

<a id="sym-425943"></a>

## AJAPixelFormat::QueryFullScaleWidth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 200 · prototype

```
int AJAPixelFormat::QueryFullScaleWidth(int scaledWidth,int height)
```

Комментарий исходника

```
Static method to provide expanded width for width-scaled rasters (e.g. DVCPro, HDV)

@param[in]	scaledWidth		width of scaled raster prior to full-width video expansion
@param[in]	height			height of scaled raster
@return		returns expanded width if input raster size matches known scaled raster type, otherwise returns input (scaledWidth)
```

<a id="sym-425944"></a>

## AJAPixelFormat::QueryScaledPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/pixelformat.h, строка 210 · prototype

```
AJA_PixelFormat AJAPixelFormat::QueryScaledPixelFormat(int scaledWidth,int height)
```

Комментарий исходника

```
Static method to provide associated pixel format (e.g. DVCPro, HDV)

@param[in]	scaledWidth		width of scaled raster prior to full-width video expansion
@param[in]	height			height of scaled raster
@return		returns associated pixel format
```

<a id="sym-425945"></a>

## AJATimeBase::AJATimeBase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 22 · prototype

```
AJATimeBase::AJATimeBase()
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается AJATimeBase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-425946"></a>

## AJATimeBase::AJATimeBase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 29 · prototype

```
AJATimeBase::AJATimeBase(AJA_FrameRate ajaFrameRate)
```

Комментарий исходника

```
Construct the time base class.

@param[in]	ajaFrameRate		Frame rate define found in videotypes.h
```

<a id="sym-425947"></a>

## AJATimeBase::AJATimeBase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 37 · prototype

```
AJATimeBase::AJATimeBase(int64_t frameTimeScale,int64_t frameDuration)
```

Комментарий исходника

```
Construct the time base class.

@param[in]	frameTimeScale		Time units per second (units/second)
@param[in]	frameDuration		Time units per frame (units/frame)
```

<a id="sym-425948"></a>

## AJATimeBase::AJATimeBase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 46 · prototype

```
AJATimeBase::AJATimeBase(int64_t frameTimeScale,int64_t frameDuration,int64_t audioRate)
```

Комментарий исходника

```
Construct the time base class.

@param[in]	frameTimeScale		Time units per second (units/second)
@param[in]	frameDuration		Time units per frame (units/frame)
@param[in]	audioRate			Audio sample rate (samples/second)
```

<a id="sym-425949"></a>

## AJATimeBase::AJATimeBase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 53 · prototype

```
AJATimeBase::AJATimeBase(const AJATimeBase & other)
```

Комментарий исходника

```
Copy constructor

@param[in]	other				AJATimeBase to copy
```

<a id="sym-425950"></a>

## AJATimeBase::~AJATimeBase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 55 · prototype

```
AJATimeBase::~AJATimeBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-425951"></a>

## AJATimeBase::SetToDefault

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 60 · prototype

```
void AJATimeBase::SetToDefault(void)
```

Комментарий исходника

```
Set to default value.
```

<a id="sym-425952"></a>

## AJATimeBase::SetFrameRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 70 · prototype

```
void AJATimeBase::SetFrameRate(int64_t frameTimeScale,int64_t frameDuration)
```

Комментарий исходника

```
Set the video frame rate to use in conversions.

The frame rate is specified as frameTimeScale/frameDuration = frames/second.

@param[in]	frameTimeScale	Time units per second (units/second)
@param[in]	frameDuration	Time units per frame (units/frame)
```

<a id="sym-425953"></a>

## AJATimeBase::SetAJAFrameRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 79 · prototype

```
void AJATimeBase::SetAJAFrameRate(AJA_FrameRate ajaFrameRate)
```

Комментарий исходника

```
Set the video frame rate to use in conversions.

The frame rate is specified Frame rate define found in videotypes.h

@param[in]	ajaFrameRate	AJA_FrameRate
```

<a id="sym-425954"></a>

## AJATimeBase::GetFrameRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 89 · prototype

```
void AJATimeBase::GetFrameRate(int64_t & frameTimeScale,int64_t & frameDuration) const
```

Комментарий исходника

```
Get the video frame rate used in conversions.

The frame rate is specified as frameTimeScale/frameDuration = frames/seconds.

@param[out] frameTimeScale	Time units per second (units/second)
@param[out] frameDuration	Time units per frame (units/frame)
```

<a id="sym-425955"></a>

## AJATimeBase::GetFrameRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 90 · prototype

```
void AJATimeBase::GetFrameRate(uint32_t & frameTimeScale,uint32_t & frameDuration) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425956"></a>

## AJATimeBase::GetFrameTimeScale

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 97 · prototype

```
int64_t AJATimeBase::GetFrameTimeScale(void) const
```

Комментарий исходника

```
Get the video frame time scale used in conversions.

@return		frameTimeScale	Time units per second (units/second)
```

<a id="sym-425957"></a>

## AJATimeBase::SetFrameTimeScale

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 104 · prototype

```
void AJATimeBase::SetFrameTimeScale(int64_t timeScale)
```

Комментарий исходника

```
Set the video frame duration used in conversions.

@param[in]	timeScale	Time units per second (units/second)
```

<a id="sym-425958"></a>

## AJATimeBase::GetFrameDuration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 111 · prototype

```
int64_t AJATimeBase::GetFrameDuration(void) const
```

Комментарий исходника

```
Get the video frame duration used in conversions.

@return		frameDuration	Time units per frame (units/frame)
```

<a id="sym-425959"></a>

## AJATimeBase::SetAudioRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 118 · prototype

```
void AJATimeBase::SetAudioRate(int64_t rate)
```

Комментарий исходника

```
Set the audio sample rate to use in conversions.

@param[in]	rate	Audio rate in samples/second.
```

<a id="sym-425960"></a>

## AJATimeBase::GetAudioRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 125 · prototype

```
int64_t AJATimeBase::GetAudioRate() const
```

Комментарий исходника

```
Get the audio sample rate used in conversions.

@return		Audio rate in samples/second.
```

<a id="sym-425961"></a>

## AJATimeBase::GetAJAFrameRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 132 · prototype

```
AJA_FrameRate AJATimeBase::GetAJAFrameRate(void) const
```

Комментарий исходника

```
Get the AJA_FrameRate which is close to the current value, return unknown if not close.

@return		AJA_FrameRate value, may be unknown
```

<a id="sym-425962"></a>

## AJATimeBase::SetTickRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 140 · prototype

```
void AJATimeBase::SetTickRate(int64_t rate)
```

Комментарий исходника

```
Set the system tick rate to use in conversions.

@param[in]	rate	System tick rate in ticks/second.
					0 == system native rate.
```

<a id="sym-425963"></a>

## AJATimeBase::GetTickRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 147 · prototype

```
int64_t AJATimeBase::GetTickRate() const
```

Комментарий исходника

```
Get the system tick rate used in conversions.

@return		Tick rate in ticks/second.
```

<a id="sym-425964"></a>

## AJATimeBase::FramesToSamples

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 156 · prototype

```
int64_t AJATimeBase::FramesToSamples(int64_t frames,bool round=false) const
```

Комментарий исходника

```
Convert video frames to audio samples.

@param[in]	frames	Video frame count to convert.
@param[in]	round	Round the result.
@return				Audio sample count.
```

<a id="sym-425965"></a>

## AJATimeBase::FramesToTicks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 165 · prototype

```
int64_t AJATimeBase::FramesToTicks(int64_t frames,bool round=false) const
```

Комментарий исходника

```
Convert video frames to system ticks.

@param[in]	frames	Video frame count to convert.
@param[in]	round	Round the result.
@return				System tick count.
```

<a id="sym-425966"></a>

## AJATimeBase::FramesToSeconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 173 · prototype

```
double AJATimeBase::FramesToSeconds(int64_t frames) const
```

Комментарий исходника

```
Convert video frames to time in seconds.

@param[in]	frames	Video frame count to convert.
@return				Time in seconds.
```

<a id="sym-425967"></a>

## AJATimeBase::ScaleUnitsToSeconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 181 · prototype

```
double AJATimeBase::ScaleUnitsToSeconds(int64_t num) const
```

Комментарий исходника

```
Convert time scale units to time in seconds.

@param[in]	num		Time scale units to convert.
@return				Time in seconds.
```

<a id="sym-425968"></a>

## AJATimeBase::FramesToMicroseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 190 · prototype

```
int64_t AJATimeBase::FramesToMicroseconds(int64_t frames,bool round=false) const
```

Комментарий исходника

```
Convert video frames to time in microseconds.

@param[in]	frames	Video frame count to convert.
@param[in]	round	Round the result.
@return				Time in microseconds.
```

<a id="sym-425969"></a>

## AJATimeBase::FramesToNanoseconds100

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 199 · prototype

```
int64_t AJATimeBase::FramesToNanoseconds100(int64_t frames,bool round=false) const
```

Комментарий исходника

```
Convert video frames to time in 100 nanoseconds.

@param[in]	frames	Video frame count to convert.
@param[in]	round	Round the result.
@return				Time in microseconds.
```

<a id="sym-425970"></a>

## AJATimeBase::SamplesToFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 208 · prototype

```
int64_t AJATimeBase::SamplesToFrames(int64_t samples,bool round=false) const
```

Комментарий исходника

```
Convert audio samples to video frames.

@param[in]	samples Audio sample count to convert.
@param[in]	round	Round the result.
@return				Video frame count.
```

<a id="sym-425971"></a>

## AJATimeBase::SamplesToTicks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 217 · prototype

```
int64_t AJATimeBase::SamplesToTicks(int64_t samples,bool round=false) const
```

Комментарий исходника

```
Convert audio samples to system ticks.

@param[in]	samples Audio sample count to convert.
@param[in]	round	Round the result.
@return				System tick count.
```

<a id="sym-425972"></a>

## AJATimeBase::SamplesToSeconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 225 · prototype

```
double AJATimeBase::SamplesToSeconds(int64_t samples)
```

Комментарий исходника

```
Convert audio samples to time in seconds.

@param[in]	samples Sample count to convert.
@return				Time in seconds.
```

<a id="sym-425973"></a>

## AJATimeBase::SamplesToMicroseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 234 · prototype

```
int64_t AJATimeBase::SamplesToMicroseconds(int64_t samples,bool round=false)
```

Комментарий исходника

```
Convert audio samples to time in microseconds.

@param[in]	samples Sample count to convert.
@param[in]	round	Round the result.
@return				Time in microseconds.
```

<a id="sym-425974"></a>

## AJATimeBase::TicksToFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 243 · prototype

```
int64_t AJATimeBase::TicksToFrames(int64_t ticks,bool round=false)
```

Комментарий исходника

```
Convert system ticks to video frames.

@param[in]	ticks	System tick count to convert.
@param[in]	round	Round the result.
@return				Video frame count.
```

<a id="sym-425975"></a>

## AJATimeBase::TicksToSamples

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 252 · prototype

```
int64_t AJATimeBase::TicksToSamples(int64_t ticks,bool round=false)
```

Комментарий исходника

```
Convert system ticks to audio samples.

@param[in]	ticks	System tick count to convert.
@param[in]	round	Round the result.
@return				Audio sample count.
```

<a id="sym-425976"></a>

## AJATimeBase::TicksToSeconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 260 · prototype

```
double AJATimeBase::TicksToSeconds(int64_t ticks)
```

Комментарий исходника

```
Convert system ticks to time in seconds.

@param[in]	ticks	System tick count to convert.
@return				Time in seconds.
```

<a id="sym-425977"></a>

## AJATimeBase::TicksToMicroseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 269 · prototype

```
int64_t AJATimeBase::TicksToMicroseconds(int64_t ticks,bool round=false)
```

Комментарий исходника

```
Convert system ticks to time in microseconds.

@param[in]	ticks	System tick count to convert.
@param[in]	round	Round the result.
@return				Time in microseconds.
```

<a id="sym-425978"></a>

## AJATimeBase::SecondsToFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 278 · prototype

```
int64_t AJATimeBase::SecondsToFrames(double seconds,bool round=false)
```

Комментарий исходника

```
Convert time in seconds to video frames.

@param[in]	seconds Time in seconds.
@param[in]	round	Round the result.
@return				Video frame count.
```

<a id="sym-425979"></a>

## AJATimeBase::SecondsToSamples

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 287 · prototype

```
int64_t AJATimeBase::SecondsToSamples(double seconds,bool round=false)
```

Комментарий исходника

```
Convert time in seconds to audio samples.

@param[in]	seconds Time in seconds.
@param[in]	round	Round the result.
@return				Audio sample count.
```

<a id="sym-425980"></a>

## AJATimeBase::SecondsToTicks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 296 · prototype

```
int64_t AJATimeBase::SecondsToTicks(double seconds,bool round=false)
```

Комментарий исходника

```
Convert time in seconds to system ticks.

@param[in]	seconds Time in seconds.
@param[in]	round	Round the result.
@return				System tick count.
```

<a id="sym-425981"></a>

## AJATimeBase::MicrosecondsToFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 305 · prototype

```
int64_t AJATimeBase::MicrosecondsToFrames(int64_t microseconds,bool round=false)
```

Комментарий исходника

```
Convert microseconds to video frames.

@param[in]	microseconds	System tick count to convert.
@param[in]	round			Round the result.
@return						Video frame count.
```

<a id="sym-425982"></a>

## AJATimeBase::Nanoseconds100ToFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 314 · prototype

```
int64_t AJATimeBase::Nanoseconds100ToFrames(int64_t nanoseconds100,bool round=false)
```

Комментарий исходника

```
Convert 100 nanoseconds to video frames.

@param[in]	nanoseconds100	100 nanosecond intervals to convert.
@param[in]	round			Round the result.
@return						Video frame count.
```

<a id="sym-425983"></a>

## AJATimeBase::MicrosecondsToSamples

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 323 · prototype

```
int64_t AJATimeBase::MicrosecondsToSamples(int64_t microseconds,bool round=false)
```

Комментарий исходника

```
Convert microseconds to audio samples.

@param[in]	microseconds	System tick count to convert.
@param[in]	round			Round the result.
@return						Audio sample count.
```

<a id="sym-425984"></a>

## AJATimeBase::MicrosecondsToTicks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 332 · prototype

```
int64_t AJATimeBase::MicrosecondsToTicks(int64_t microseconds,bool round=false)
```

Комментарий исходника

```
Convert microseconds to system ticks.

@param[in]	microseconds	System tick count to convert.
@param[in]	round			Round the result.
@return						Time in microseconds.
```

<a id="sym-425985"></a>

## AJATimeBase::GetSystemTicks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 339 · prototype

```
int64_t AJATimeBase::GetSystemTicks()
```

Комментарий исходника

```
Get the current value of the system tick count.

@return		System tick count.
```

<a id="sym-425986"></a>

## AJATimeBase::IsCloseTo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 347 · prototype

```
bool AJATimeBase::IsCloseTo(const AJATimeBase & timeBase) const
```

Комментарий исходника

```
Returns if timebases are reasonably close

@param[in]	timeBase		Time base to compare.
@return						True if the same or close (returns false if either duration is zero).
```

<a id="sym-425987"></a>

## AJATimeBase::IsCloseTo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 356 · prototype

```
bool AJATimeBase::IsCloseTo(int64_t frameTimeScale,int64_t frameDuration) const
```

Комментарий исходника

```
Returns if timebases are reasonably close

@param[in]	frameTimeScale	Time scale to compare.
@param[in]	frameDuration	Time duration to compare.
@return						True if the same or close (returns false if either duration is zero).
```

<a id="sym-425988"></a>

## AJATimeBase::IsNonIntegralRatio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 366 · prototype

```
bool AJATimeBase::IsNonIntegralRatio(void) const
```

Комментарий исходника

```
Test if the timescale is not a simple multiple of the duration

The intent is that even ratios are "non-drop", otherwise the timebase is "drop frame"
In this sense, this method can be thought of as equivalent to IsDropFrame()

@return						True if the timescale/duration ratio has a non-zero fraction, i.e. "drop frame".
```

<a id="sym-425989"></a>

## AJATimeBase::GetFramesPerSecond

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 373 · prototype

```
float AJATimeBase::GetFramesPerSecond(void) const
```

Комментарий исходника

```
Returns frames per second

@return		frames per second
```

<a id="sym-425990"></a>

## AJATimeBase::GetFramesPerSecondDouble

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 374 · prototype

```
double AJATimeBase::GetFramesPerSecondDouble(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425991"></a>

## AJATimeBase::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 376 · prototype

```
AJATimeBase & AJATimeBase::operator =(const AJATimeBase & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-425992"></a>

## AJATimeBase::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 377 · prototype

```
bool AJATimeBase::operator ==(const AJATimeBase & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425993"></a>

## AJATimeBase::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 378 · prototype

```
bool AJATimeBase::operator !=(const AJATimeBase & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-425994"></a>

## AJATimeBase::SecondsToMicroseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 387 · prototype

```
int64_t AJATimeBase::SecondsToMicroseconds(double seconds,bool round=false)
```

Комментарий исходника

```
Convert time in seconds to microseconds.

@param[in]	seconds Time in seconds.
@param[in]	round	Round the result.
@return				Time in microseconds.
```

<a id="sym-425995"></a>

## AJATimeBase::MicrosecondsToSeconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 395 · prototype

```
double AJATimeBase::MicrosecondsToSeconds(int64_t microseconds)
```

Комментарий исходника

```
Convert microseconds to time in seconds.

@param[in]	microseconds	System tick count to convert.
@return						Time in seconds.
```

<a id="sym-425996"></a>

## AJATimeBase::Convert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 397 · prototype

```
int64_t AJATimeBase::Convert(int64_t inValue,int64_t inRate,int64_t outRate,bool round,bool large)
```

Реализация для этой записи пока не установлена.

<a id="sym-425997"></a>

## AJATimeBase::Convert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 398 · prototype

```
int64_t AJATimeBase::Convert(int64_t inValue,int64_t inScale,int64_t inDuration,int64_t outScale,int64_t outDuration,bool round,bool large)
```

Реализация для этой записи пока не установлена.

<a id="sym-425998"></a>

## AJATimeBase::SetAJAFrameRatePrivate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timebase.h, строка 402 · prototype

```
void AJATimeBase::SetAJAFrameRatePrivate(AJA_FrameRate ajaFrameRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-425999"></a>

## AJATimeCode::AJATimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 31 · prototype

```
AJATimeCode::AJATimeCode()
```

Вхождение вызова · строки 31–31

```
31 В теле другой функции вызывается AJATimeCode(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-426000"></a>

## AJATimeCode::AJATimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajabase/common/timecode.h, строка 32 · prototype

```
AJATimeCode::AJATimeCode(uint32_t frame,bool bStdTcForHfr=true)
```

Реализация для этой записи пока не установлена.

