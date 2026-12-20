# Записи 428001–429000

[По модулям](README.md) · [Предыдущий том](symbols-0428.md) · [Следующий том](symbols-0430.md)

<a id="sym-428001"></a>

## CNTV2Card::HasMultiRasterWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6577 · function

```
AJA_VIRTUAL bool CNTV2Card::HasMultiRasterWidget(void)
```

Возвращает результат IsSupported с аргументами kDeviceCanDoHDMIMultiView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6577–6577

```
6577 Возвращает IsSupported(kDeviceCanDoHDMIMultiView)
```

<a id="sym-428002"></a>

## CNTV2Card::SetMultiRasterBypassEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6578 · prototype

```
AJA_VIRTUAL bool CNTV2Card::SetMultiRasterBypassEnable(const bool inEnable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428003"></a>

## CNTV2Card::GetMultiRasterBypassEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6579 · prototype

```
AJA_VIRTUAL bool CNTV2Card::GetMultiRasterBypassEnable(bool & outEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-428004"></a>

## CNTV2Card::IsMultiRasterWidgetChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6580 · prototype

```
AJA_VIRTUAL bool CNTV2Card::IsMultiRasterWidgetChannel(const NTV2Channel inChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428005"></a>

## CNTV2Card::IsBreakoutBoardConnected

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6583 · prototype

```
AJA_VIRTUAL bool CNTV2Card::IsBreakoutBoardConnected(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428006"></a>

## CNTV2Card::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6586 · function

```
AJA_VIRTUAL CNTV2Card::NTV2_DEPRECATED_f(bool SetAudioOutputMonitorSource (const NTV2AudioMonitorSelect inChannelPair,const NTV2Channel inAudioSystem=NTV2_CHANNEL1))
```

AST · строки 6586–6586

```
6586 Возвращает SetAudioOutputMonitorSource(inChannelPair, NTV2AudioSystem(inAudioSystem))
```

<a id="sym-428007"></a>

## CNTV2Card::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6587 · function

```
AJA_VIRTUAL CNTV2Card::NTV2_DEPRECATED_f(bool GetAudioOutputMonitorSource (NTV2AudioMonitorSelect & chp,NTV2Channel & ch))
```

AST · строки 6587–6587

```
6587 Объявляет — NTV2AudioSystem sys;
6587 Если (GetAudioOutputMonitorSource(chp, sys))
6587   Записывает в ch значение NTV2Channel(sys)
6587   Возвращает true
6587 Возвращает false
```

<a id="sym-428008"></a>

## CNTV2Card::GetSerialNumberLow

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6591 · prototype

```
AJA_VIRTUAL ULWord CNTV2Card::GetSerialNumberLow(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428009"></a>

## CNTV2Card::GetSerialNumberHigh

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6592 · prototype

```
AJA_VIRTUAL ULWord CNTV2Card::GetSerialNumberHigh(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428010"></a>

## CNTV2Card::IS_CHANNEL_VALID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6593 · function

```
AJA_VIRTUAL bool CNTV2Card::IS_CHANNEL_VALID(const NTV2Channel inChannel) const
```

AST · строки 6593–6593

```
6593 Возвращает !IS_CHANNEL_INVALID(inChannel)
```

<a id="sym-428011"></a>

## CNTV2Card::IS_CHANNEL_INVALID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6594 · prototype

```
AJA_VIRTUAL bool CNTV2Card::IS_CHANNEL_INVALID(const NTV2Channel inChannel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-428012"></a>

## CNTV2Card::IS_OUTPUT_SPIGOT_INVALID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6595 · prototype

```
AJA_VIRTUAL bool CNTV2Card::IS_OUTPUT_SPIGOT_INVALID(const UWord inOutputSpigot)
```

Реализация для этой записи пока не установлена.

<a id="sym-428013"></a>

## CNTV2Card::IS_INPUT_SPIGOT_INVALID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6596 · prototype

```
AJA_VIRTUAL bool CNTV2Card::IS_INPUT_SPIGOT_INVALID(const UWord inInputSpigot)
```

Реализация для этой записи пока не установлена.

<a id="sym-428014"></a>

## CNTV2Card::IS_HDMI_INPUT_SPIGOT_INVALID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6597 · prototype

```
AJA_VIRTUAL bool CNTV2Card::IS_HDMI_INPUT_SPIGOT_INVALID(const UWord inInputHDMIPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-428015"></a>

## CNTV2Card::SetWarmBootFirmwareReload

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6598 · prototype

```
AJA_VIRTUAL bool CNTV2Card::SetWarmBootFirmwareReload(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428016"></a>

## CNTV2Card::S2110DeviceAncToXferBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6602 · prototype

```
AJA_VIRTUAL bool CNTV2Card::S2110DeviceAncToXferBuffers(const NTV2Channel inChannel,AUTOCIRCULATE_TRANSFER & inOutXferInfo)
```

Комментарий исходника

```
Seamless Anc Playout & Capture
For AutoCirculate Playout
```

<a id="sym-428017"></a>

## CNTV2Card::S2110DeviceAncToBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6604 · prototype

```
AJA_VIRTUAL bool CNTV2Card::S2110DeviceAncToBuffers(const NTV2Channel inChannel,NTV2Buffer & ancF1,NTV2Buffer & ancF2)
```

Комментарий исходника

```
For Non-AutoCirculate Playout
```

<a id="sym-428018"></a>

## CNTV2Card::S2110DeviceAncFromXferBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6606 · prototype

```
AJA_VIRTUAL bool CNTV2Card::S2110DeviceAncFromXferBuffers(const NTV2Channel inChannel,AUTOCIRCULATE_TRANSFER & inOutXferInfo)
```

Комментарий исходника

```
For AutoCirculate Capture
```

<a id="sym-428019"></a>

## CNTV2Card::S2110DeviceAncFromBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6608 · prototype

```
AJA_VIRTUAL bool CNTV2Card::S2110DeviceAncFromBuffers(const NTV2Channel inChannel,NTV2Buffer & ancF1,NTV2Buffer & ancF2)
```

Комментарий исходника

```
For Non-AutoCirculate Capture
```

<a id="sym-428020"></a>

## CNTV2Card::WriteSDIInVPID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6609 · prototype

```
AJA_VIRTUAL bool CNTV2Card::WriteSDIInVPID(const NTV2Channel inChannel,const ULWord inValA,const ULWord inValB)
```

Реализация для этой записи пока не установлена.

<a id="sym-428021"></a>

## CNTV2Card::GetLargestFrameBufferFormatInUse

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6613 · prototype

```
AJA_VIRTUAL bool CNTV2Card::GetLargestFrameBufferFormatInUse(NTV2FrameBufferFormat & outFBF)
```

Комментарий исходника

```
frame buffer sizing helpers
```

<a id="sym-428022"></a>

## CNTV2Card::GetFrameInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6614 · prototype

```
AJA_VIRTUAL bool CNTV2Card::GetFrameInfo(const NTV2Channel inChannel,NTV2FrameGeometry & outGeometry,NTV2FrameBufferFormat & outFBF)
```

Реализация для этой записи пока не установлена.

<a id="sym-428023"></a>

## CNTV2Card::IsBufferSizeChangeRequired

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6615 · prototype

```
AJA_VIRTUAL bool CNTV2Card::IsBufferSizeChangeRequired(NTV2Channel channel,NTV2FrameGeometry currentGeometry,NTV2FrameGeometry newGeometry,NTV2FrameBufferFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-428024"></a>

## CNTV2Card::IsBufferSizeChangeRequired

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6617 · prototype

```
AJA_VIRTUAL bool CNTV2Card::IsBufferSizeChangeRequired(NTV2Channel channel,NTV2FrameGeometry geometry,NTV2FrameBufferFormat currentFormat,NTV2FrameBufferFormat newFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-428025"></a>

## CNTV2Card::GetFBSizeAndCountFromHW

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6619 · prototype

```
AJA_VIRTUAL bool CNTV2Card::GetFBSizeAndCountFromHW(ULWord & outSize,ULWord & outCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-428026"></a>

## CNTV2Card::IsMultiFormatActive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6621 · prototype

```
AJA_VIRTUAL bool CNTV2Card::IsMultiFormatActive(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428027"></a>

## CNTV2Card::CopyVideoFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6622 · prototype

```
AJA_VIRTUAL bool CNTV2Card::CopyVideoFormat(const NTV2Channel inSrc,const NTV2Channel inFirst,const NTV2Channel inLast)
```

Реализация для этой записи пока не установлена.

<a id="sym-428028"></a>

## SDRAMAuditor::SDRAMAuditor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6672 · function

```
SDRAMAuditor::SDRAMAuditor()
```

AST · строки 6672–6679

```
6673 Инициализирует — : mDeviceID (DEVICE_ID_INVALID), mFrameTags (), m8MB (0x00800000), mNumFrames (0), mIntrinsicSize (0)
6678 Пустое тело функции.
```

<a id="sym-428029"></a>

## SDRAMAuditor::SDRAMAuditor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6685 · function

```
SDRAMAuditor::SDRAMAuditor(CNTV2Card & inDevice)
```

AST · строки 6685–6693

```
6686 Инициализирует — : mDeviceID (DEVICE_ID_INVALID), mFrameTags (), m8MB (0x00800000), mNumFrames (0), mIntrinsicSize (0)
6692 Вызывает AssessDevice(inDevice)
```

<a id="sym-428030"></a>

## SDRAMAuditor::AssessDevice

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6704 · prototype

```
bool SDRAMAuditor::AssessDevice(CNTV2Card & inDevice,const bool inIgnoreStoppedAudioBuffers=false)
```

Комментарий исходника

```
@brief	Assesses the given device.
@param[in]	inDevice	The device of interest.
@param[in]	inIgnoreStoppedAudioBuffers		Optionally specifies how to treat stopped audio system buffer regions.
False means "do not ignore non-running audio engine buffers", which will
tag their buffer regions, making them potentially or likely to be in-use.
True means non-running audio buffers will not be tagged.
Defaults to false (erring on the safe side, to avoid potential conflicts).
```

<a id="sym-428031"></a>

## SDRAMAuditor::GetRegions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6715 · prototype

```
bool SDRAMAuditor::GetRegions(ULWordSequence & outFree,ULWordSequence & outUsed,ULWordSequence & outBad) const
```

Комментарий исходника

```
@brief	Answers with the lists of free, in-use and conflicting 8MB memory blocks.
Each ULWord represents a region -- an 8MB block offset in the most-significant 16 bits,
and the number of 8MB blocks in the least-significant 16 bits.
@param[out]	outFree		Receives the list of free (unused) memory regions.
@param[out]	outUsed		Receives the list of used memory regions.
@param[out]	outBad		Receives the list of colliding and illegal memory regions.
@return	True if successful;  otherwise false.
```

<a id="sym-428032"></a>

## SDRAMAuditor::GetFreeRegions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6721 · function

```
bool SDRAMAuditor::GetFreeRegions(ULWordSequence & outBlks) const
```

AST · строки 6721–6725

```
6723 Объявляет — ULWordSequence used, bad;
6724 Возвращает GetRegions (outBlks, used, bad)
```

<a id="sym-428033"></a>

## SDRAMAuditor::GetBadRegions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6731 · function

```
bool SDRAMAuditor::GetBadRegions(ULWordSequence & outBlks) const
```

AST · строки 6731–6735

```
6733 Объявляет — ULWordSequence used, free;
6734 Возвращает GetRegions (free, used, outBlks)
```

<a id="sym-428034"></a>

## SDRAMAuditor::GetUsedRegions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6741 · function

```
bool SDRAMAuditor::GetUsedRegions(ULWordSequence & outBlks) const
```

AST · строки 6741–6745

```
6743 Объявляет — ULWordSequence bad, free;
6744 Возвращает GetRegions (free, outBlks, bad)
```

<a id="sym-428035"></a>

## SDRAMAuditor::GetTagsForFrameIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6753 · prototype

```
bool SDRAMAuditor::GetTagsForFrameIndex(const UWord inIndex,NTV2StringSet & outTags) const
```

Комментарий исходника

```
@brief	Answers with the list of tags for the given frame number.
@param[in]	inIndex		Specifies the zero-based frame index number of the frame of interest.
@param[out]	outTags		Receives the list of tag strings (if any).
@return		True if successful;  otherwise false.
```

<a id="sym-428036"></a>

## SDRAMAuditor::HasFrameIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6755 · function

```
bool SDRAMAuditor::HasFrameIndex(const UWord inIndex) const
```

AST · строки 6755–6755

```
6755 Возвращает mFrameTags.find(inIndex) != mFrameTags.end()
```

<a id="sym-428037"></a>

## SDRAMAuditor::GetTagCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6757 · prototype

```
size_t SDRAMAuditor::GetTagCount(const UWord inIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-428038"></a>

## SDRAMAuditor::HasTag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6759 · function

```
bool SDRAMAuditor::HasTag(const UWord inIndex) const
```

AST · строки 6759–6759

```
6759 Возвращает GetTagCount(inIndex) > 0
```

<a id="sym-428039"></a>

## SDRAMAuditor::HasConflicts

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6760 · function

```
bool SDRAMAuditor::HasConflicts(const UWord inIndex) const
```

AST · строки 6760–6760

```
6760 Возвращает GetTagCount(inIndex) > 1
```

<a id="sym-428040"></a>

## SDRAMAuditor::GetIntrinsicFrameByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6761 · function

```
ULWord SDRAMAuditor::GetIntrinsicFrameByteCount(void) const
```

AST · строки 6761–6761

```
6761 Возвращает mIntrinsicSize
```

<a id="sym-428041"></a>

## SDRAMAuditor::TranslateRegions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6773 · prototype

```
bool SDRAMAuditor::TranslateRegions(ULWordSequence & outRgns,const ULWordSequence & inRgns,const bool inIsQuad,const bool inIsQuadQuad) const
```

Комментарий исходника

```
@brief		Translates an 8MB-chunked list of regions into another list of regions with frame indexes and sizes
expressed in frame units determined by the device's intrinsic frame size (measured when AssessDevice
was called) and also based on if the given quad or quad-quad mode is active.
@param[out]	outRgns			Receives the translated region list.
@param[in]	inRgns			Specifies the 8MB-based region list to be translated.
@param[in]	inIsQuad		Specify true if translated regions should be Quad-sized.
@param[in]	inIsQuadQuad	Specify true if translated regions should be Quad-Quad-sized.
@return		True if successful;  otherwise false.
```

<a id="sym-428042"></a>

## SDRAMAuditor::RawDump

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6780 · prototype

```
std::ostream & SDRAMAuditor::RawDump(std::ostream & oss) const
```

Комментарий исходника

```
@brief	Dumps a human-readable list of regions into the given stream.
@param	oss		Specifies the output stream to receives the report.
@return	A reference to the given output stream.
```

<a id="sym-428043"></a>

## SDRAMAuditor::DumpBlocks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6787 · prototype

```
std::ostream & SDRAMAuditor::DumpBlocks(std::ostream & oss) const
```

Комментарий исходника

```
@brief	Dumps all 8MB blocks/frames and their tags, if any, into the given stream.
@param	oss		Specifies the output stream to receives the report.
@return	A reference to the given output stream.
```

<a id="sym-428044"></a>

## SDRAMAuditor::CoalesceRegions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6794 · prototype

```
ULWordSet SDRAMAuditor::CoalesceRegions(const ULWordSequence & inRgn1,const ULWordSequence & inRgn2,const ULWordSequence & inRgn3)
```

Комментарий исходника

```
@return	The unique set of regions resulting from the union of the given three lists of regions.
```

<a id="sym-428045"></a>

## SDRAMAuditor::TagAudioBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6797 · prototype

```
bool SDRAMAuditor::TagAudioBuffers(CNTV2Card & inDevice,const bool inMarkStoppedAudioBuffersFree)
```

Реализация для этой записи пока не установлена.

<a id="sym-428046"></a>

## SDRAMAuditor::TagVideoFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6798 · prototype

```
bool SDRAMAuditor::TagVideoFrames(CNTV2Card & inDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-428047"></a>

## SDRAMAuditor::TagMemoryBlock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6799 · prototype

```
bool SDRAMAuditor::TagMemoryBlock(const ULWord inStartAddr,const ULWord inByteLength,const std::string & inTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-428048"></a>

## SDRAMAuditor::TagMemoryBlock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2card.h, строка 6800 · function

```
bool SDRAMAuditor::TagMemoryBlock(const uint64_t inStartAddr,const uint64_t inByteLength,const std::string & inTag)
```

AST · строки 6800–6803

```
6802 Возвращает TagMemoryBlock (ULWord(inStartAddr), ULWord(inByteLength), inTag)
```

<a id="sym-428049"></a>

## tx_2022_channel::tx_2022_channel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 25 · function

```
tx_2022_channel::tx_2022_channel()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает init()
```

<a id="sym-428050"></a>

## tx_2022_channel::init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 27 · prototype

```
void tx_2022_channel::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-428051"></a>

## tx_2022_channel::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 29 · prototype

```
bool tx_2022_channel::operator !=(const tx_2022_channel & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428052"></a>

## tx_2022_channel::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 30 · prototype

```
bool tx_2022_channel::operator ==(const tx_2022_channel & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428053"></a>

## rx_2022_channel::rx_2022_channel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 56 · function

```
rx_2022_channel::rx_2022_channel()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает init()
```

<a id="sym-428054"></a>

## rx_2022_channel::init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 58 · prototype

```
void rx_2022_channel::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-428055"></a>

## rx_2022_channel::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 60 · prototype

```
bool rx_2022_channel::operator !=(const rx_2022_channel & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428056"></a>

## rx_2022_channel::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 61 · prototype

```
bool rx_2022_channel::operator ==(const rx_2022_channel & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428057"></a>

## j2kEncoderConfig::j2kEncoderConfig

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 90 · function

```
j2kEncoderConfig::j2kEncoderConfig()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает init()
```

<a id="sym-428058"></a>

## j2kEncoderConfig::init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 92 · prototype

```
void j2kEncoderConfig::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-428059"></a>

## j2kEncoderConfig::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 94 · prototype

```
bool j2kEncoderConfig::operator ==(const j2kEncoderConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428060"></a>

## j2kEncoderConfig::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 95 · prototype

```
bool j2kEncoderConfig::operator !=(const j2kEncoderConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428061"></a>

## j2kDecoderConfig::j2kDecoderConfig

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 123 · function

```
j2kDecoderConfig::j2kDecoderConfig()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает init()
```

<a id="sym-428062"></a>

## j2kDecoderConfig::init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 124 · prototype

```
void j2kDecoderConfig::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-428063"></a>

## j2kDecoderConfig::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 126 · prototype

```
bool j2kDecoderConfig::operator ==(const j2kDecoderConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428064"></a>

## j2kDecoderConfig::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 127 · prototype

```
bool j2kDecoderConfig::operator !=(const j2kDecoderConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428065"></a>

## j2kDecoderStatus::j2kDecoderStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 138 · function

```
j2kDecoderStatus::j2kDecoderStatus()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–138

```
138 Вызывает init()
```

<a id="sym-428066"></a>

## j2kDecoderStatus::init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 139 · prototype

```
void j2kDecoderStatus::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-428067"></a>

## CNTV2Config2022::CNTV2Config2022

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 162 · prototype

```
CNTV2Config2022::CNTV2Config2022(CNTV2Card & device)
```

Вхождение вызова · строки 162–162

```
162 В теле другой функции вызывается CNTV2Config2022 (CNTV2Card & device). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-428068"></a>

## CNTV2Config2022::~CNTV2Config2022

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 163 · prototype

```
CNTV2Config2022::~CNTV2Config2022()
```

Реализация для этой записи пока не установлена.

<a id="sym-428069"></a>

## CNTV2Config2022::SetNetworkConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 165 · prototype

```
bool CNTV2Config2022::SetNetworkConfiguration(const eSFP sfp,const IPVNetConfig & netConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428070"></a>

## CNTV2Config2022::GetNetworkConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 166 · prototype

```
bool CNTV2Config2022::GetNetworkConfiguration(const eSFP sfp,IPVNetConfig & netConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428071"></a>

## CNTV2Config2022::SetNetworkConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 167 · prototype

```
bool CNTV2Config2022::SetNetworkConfiguration(const eSFP sfp,const std::string localIPAddress,const std::string subnetMask,const std::string gateway)
```

Реализация для этой записи пока не установлена.

<a id="sym-428072"></a>

## CNTV2Config2022::GetNetworkConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 168 · prototype

```
bool CNTV2Config2022::GetNetworkConfiguration(const eSFP sfp,std::string & localIPAddress,std::string & subnetMask,std::string & gateway)
```

Реализация для этой записи пока не установлена.

<a id="sym-428073"></a>

## CNTV2Config2022::DisableNetworkInterface

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 169 · prototype

```
bool CNTV2Config2022::DisableNetworkInterface(const eSFP sfp)
```

Реализация для этой записи пока не установлена.

<a id="sym-428074"></a>

## CNTV2Config2022::SetRxChannelConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 171 · prototype

```
bool CNTV2Config2022::SetRxChannelConfiguration(const NTV2Channel channel,const rx_2022_channel & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428075"></a>

## CNTV2Config2022::GetRxChannelConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 172 · prototype

```
bool CNTV2Config2022::GetRxChannelConfiguration(const NTV2Channel channel,rx_2022_channel & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428076"></a>

## CNTV2Config2022::SetRxChannelEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 174 · prototype

```
bool CNTV2Config2022::SetRxChannelEnable(const NTV2Channel channel,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428077"></a>

## CNTV2Config2022::GetRxChannelEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 175 · prototype

```
bool CNTV2Config2022::GetRxChannelEnable(const NTV2Channel channel,bool & enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-428078"></a>

## CNTV2Config2022::SetTxChannelConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 177 · prototype

```
bool CNTV2Config2022::SetTxChannelConfiguration(const NTV2Channel channel,const tx_2022_channel & txConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428079"></a>

## CNTV2Config2022::GetTxChannelConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 178 · prototype

```
bool CNTV2Config2022::GetTxChannelConfiguration(const NTV2Channel channel,tx_2022_channel & txConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428080"></a>

## CNTV2Config2022::SetTxChannelEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 180 · prototype

```
bool CNTV2Config2022::SetTxChannelEnable(const NTV2Channel channel,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428081"></a>

## CNTV2Config2022::GetTxChannelEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 181 · prototype

```
bool CNTV2Config2022::GetTxChannelEnable(const NTV2Channel channel,bool & enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-428082"></a>

## CNTV2Config2022::SetJ2KEncoderConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 183 · prototype

```
bool CNTV2Config2022::SetJ2KEncoderConfiguration(const NTV2Channel channel,const j2kEncoderConfig & j2kConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428083"></a>

## CNTV2Config2022::GetJ2KEncoderConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 184 · prototype

```
bool CNTV2Config2022::GetJ2KEncoderConfiguration(const NTV2Channel channel,j2kEncoderConfig & j2kConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428084"></a>

## CNTV2Config2022::SetJ2KDecoderConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 186 · prototype

```
bool CNTV2Config2022::SetJ2KDecoderConfiguration(const j2kDecoderConfig & j2kConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428085"></a>

## CNTV2Config2022::GetJ2KDecoderConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 187 · prototype

```
bool CNTV2Config2022::GetJ2KDecoderConfiguration(j2kDecoderConfig & j2kConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428086"></a>

## CNTV2Config2022::GetJ2KDecoderStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 188 · prototype

```
bool CNTV2Config2022::GetJ2KDecoderStatus(j2kDecoderStatus & j2kStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-428087"></a>

## CNTV2Config2022::Set2022_7_Mode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 190 · prototype

```
bool CNTV2Config2022::Set2022_7_Mode(bool enable,uint32_t rx_networkPathDifferential)
```

Реализация для этой записи пока не установлена.

<a id="sym-428088"></a>

## CNTV2Config2022::Get2022_7_Mode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 191 · prototype

```
bool CNTV2Config2022::Get2022_7_Mode(bool & enable,uint32_t & rx_networkPathDifferential)
```

Реализация для этой записи пока не установлена.

<a id="sym-428089"></a>

## CNTV2Config2022::SetIGMPDisable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 201 · prototype

```
bool CNTV2Config2022::SetIGMPDisable(eSFP sfp,bool disable)
```

Комментарий исходника

```
@brief		Disables the automatic (default) joining of multicast groups using IGMP, based on remote IP address for Rx Channels
@param[in]	sfp					Specifies SFP connector used.
@param[in]	disable				If true, IGMP messages will not be sent to join multicast groups
@note		When Rx channels are enabled for multicast IP addresses, by default the multicast group is joined. When Rx Channels
are disabled, if the channel is the last user of the group, then the subscription to the multicast group will be ended.
When IGMP is disabled, the above actions are not performed,
```

<a id="sym-428090"></a>

## CNTV2Config2022::GetIGMPDisable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 202 · prototype

```
bool CNTV2Config2022::GetIGMPDisable(eSFP sfp,bool & disabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-428091"></a>

## CNTV2Config2022::SetIGMPVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 204 · prototype

```
bool CNTV2Config2022::SetIGMPVersion(eIGMPVersion_t version)
```

Реализация для этой записи пока не установлена.

<a id="sym-428092"></a>

## CNTV2Config2022::GetIGMPVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 205 · prototype

```
bool CNTV2Config2022::GetIGMPVersion(eIGMPVersion_t & version)
```

Реализация для этой записи пока не установлена.

<a id="sym-428093"></a>

## CNTV2Config2022::SetBiDirectionalChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 207 · function

```
void CNTV2Config2022::SetBiDirectionalChannels(bool bidirectional)
```

Выполняет присваивание _biDirectionalChannels из bidirectional. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–207

```
207 Записывает в _biDirectionalChannels значение bidirectional
```

<a id="sym-428094"></a>

## CNTV2Config2022::GetBiDirectionalChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 208 · function

```
bool CNTV2Config2022::GetBiDirectionalChannels()
```

AST · строки 208–208

```
208 Возвращает _biDirectionalChannels
```

<a id="sym-428095"></a>

## CNTV2Config2022::GetMACAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 210 · prototype

```
bool CNTV2Config2022::GetMACAddress(eSFP sfp,NTV2Stream stream,std::string remoteIP,uint32_t & hi,uint32_t & lo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428096"></a>

## CNTV2Config2022::GetSFPMSAData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 212 · prototype

```
bool CNTV2Config2022::GetSFPMSAData(eSFP sfp,SFPMSAData & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-428097"></a>

## CNTV2Config2022::GetLinkStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 213 · prototype

```
bool CNTV2Config2022::GetLinkStatus(eSFP sfp,SFPStatus & sfpStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-428098"></a>

## CNTV2Config2022::Get2022ChannelRxStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 214 · prototype

```
bool CNTV2Config2022::Get2022ChannelRxStatus(NTV2Channel channel,s2022RxChannelStatus & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-428099"></a>

## CNTV2Config2022::SetIPServicesControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 216 · prototype

```
bool CNTV2Config2022::SetIPServicesControl(const bool enable,const bool forceReconfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428100"></a>

## CNTV2Config2022::GetIPServicesControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 217 · prototype

```
bool CNTV2Config2022::GetIPServicesControl(bool & enable,bool & forceReconfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428101"></a>

## CNTV2Config2022::getLastError

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 221 · prototype

```
std::string CNTV2Config2022::getLastError()
```

Комментарий исходника

```
If method returns false call this to get details
```

<a id="sym-428102"></a>

## CNTV2Config2022::getLastErrorCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 222 · prototype

```
NTV2IpError CNTV2Config2022::getLastErrorCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-428103"></a>

## CNTV2Config2022::ChannelSemaphoreSet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 225 · prototype

```
void CNTV2Config2022::ChannelSemaphoreSet(uint32_t controlReg,uint32_t baseaddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-428104"></a>

## CNTV2Config2022::ChannelSemaphoreClear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 226 · prototype

```
void CNTV2Config2022::ChannelSemaphoreClear(uint32_t controlReg,uint32_t baseaddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-428105"></a>

## CNTV2Config2022::SelectRxChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 228 · prototype

```
bool CNTV2Config2022::SelectRxChannel(NTV2Channel channel,eSFP sfp,uint32_t & baseAddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-428106"></a>

## CNTV2Config2022::SelectTxChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 229 · prototype

```
bool CNTV2Config2022::SelectTxChannel(NTV2Channel channel,eSFP sfp,uint32_t & baseAddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-428107"></a>

## CNTV2Config2022::VideoChannelToStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 231 · prototype

```
NTV2Stream CNTV2Config2022::VideoChannelToStream(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428108"></a>

## CNTV2Config2022::VideoStreamToChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 232 · prototype

```
NTV2Channel CNTV2Config2022::VideoStreamToChannel(const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428109"></a>

## CNTV2Config2022::GetTxLink

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2022.h, строка 236 · prototype

```
eSFP CNTV2Config2022::GetTxLink(NTV2Channel chan)
```

Реализация для этой записи пока не установлена.

<a id="sym-428110"></a>

## ChToVideoStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 215 · function

```
NTV2Stream ChToVideoStream(int ch)
```

AST · строки 215–216

```
216 Возвращает (NTV2Stream)(NTV2_VIDEO1_STREAM+ch)
```

<a id="sym-428111"></a>

## VideoStreamToCh

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 217 · function

```
int VideoStreamToCh(NTV2Stream s)
```

AST · строки 217–218

```
218 Возвращает (int)(s)
```

<a id="sym-428112"></a>

## ChToAudioStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 220 · function

```
NTV2Stream ChToAudioStream(int ch)
```

AST · строки 220–221

```
221 Возвращает (NTV2Stream)(NTV2_AUDIO1_STREAM+ch)
```

<a id="sym-428113"></a>

## AudioStreamToCh

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 222 · function

```
int AudioStreamToCh(NTV2Stream s)
```

AST · строки 222–223

```
223 Возвращает (int)(s >= NTV2_AUDIO1_STREAM ? s-NTV2_AUDIO1_STREAM : 0)
```

<a id="sym-428114"></a>

## ChToAncStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 225 · function

```
NTV2Stream ChToAncStream(int ch)
```

AST · строки 225–226

```
226 Возвращает (NTV2Stream)(NTV2_ANC1_STREAM+ch)
```

<a id="sym-428115"></a>

## AncStreamToCh

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 227 · function

```
int AncStreamToCh(NTV2Stream s)
```

AST · строки 227–228

```
228 Возвращает (int)(s >= NTV2_ANC1_STREAM ? s-NTV2_ANC1_STREAM : 0)
```

<a id="sym-428116"></a>

## tx_2110Config::tx_2110Config

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 237 · function

```
tx_2110Config::tx_2110Config()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–237

```
237 Вызывает init()
```

<a id="sym-428117"></a>

## tx_2110Config::init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 239 · prototype

```
void tx_2110Config::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-428118"></a>

## tx_2110Config::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 241 · prototype

```
bool tx_2110Config::operator !=(const tx_2110Config & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428119"></a>

## tx_2110Config::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 242 · prototype

```
bool tx_2110Config::operator ==(const tx_2110Config & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428120"></a>

## rx_2110Config::rx_2110Config

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 267 · function

```
rx_2110Config::rx_2110Config()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–267

```
267 Вызывает init()
```

<a id="sym-428121"></a>

## rx_2110Config::init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 269 · prototype

```
void rx_2110Config::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-428122"></a>

## rx_2110Config::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 271 · prototype

```
bool rx_2110Config::operator !=(const rx_2110Config & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428123"></a>

## rx_2110Config::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 272 · prototype

```
bool rx_2110Config::operator ==(const rx_2110Config & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-428124"></a>

## CNTV2Config2110::CNTV2Config2110

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 304 · prototype

```
CNTV2Config2110::CNTV2Config2110(CNTV2Card & device)
```

Вхождение вызова · строки 304–304

```
304 В теле другой функции вызывается CNTV2Config2110 (CNTV2Card & device). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-428125"></a>

## CNTV2Config2110::~CNTV2Config2110

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 305 · prototype

```
CNTV2Config2110::~CNTV2Config2110()
```

Реализация для этой записи пока не установлена.

<a id="sym-428126"></a>

## CNTV2Config2110::SetNetworkConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 307 · prototype

```
bool CNTV2Config2110::SetNetworkConfiguration(const eSFP sfp,const IPVNetConfig & netConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428127"></a>

## CNTV2Config2110::GetNetworkConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 308 · prototype

```
bool CNTV2Config2110::GetNetworkConfiguration(const eSFP sfp,IPVNetConfig & netConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428128"></a>

## CNTV2Config2110::SetNetworkConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 309 · prototype

```
bool CNTV2Config2110::SetNetworkConfiguration(const eSFP sfp,const std::string localIPAddress,const std::string subnetMask,const std::string gateway)
```

Реализация для этой записи пока не установлена.

<a id="sym-428129"></a>

## CNTV2Config2110::GetNetworkConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 310 · prototype

```
bool CNTV2Config2110::GetNetworkConfiguration(const eSFP sfp,std::string & localIPAddress,std::string & subnetMask,std::string & gateway)
```

Реализация для этой записи пока не установлена.

<a id="sym-428130"></a>

## CNTV2Config2110::DisableNetworkInterface

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 311 · prototype

```
bool CNTV2Config2110::DisableNetworkInterface(const eSFP sfp)
```

Реализация для этой записи пока не установлена.

<a id="sym-428131"></a>

## CNTV2Config2110::SetRxStreamConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 312 · prototype

```
bool CNTV2Config2110::SetRxStreamConfiguration(const eSFP sfp,const NTV2Stream stream,const rx_2110Config & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428132"></a>

## CNTV2Config2110::GetRxStreamConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 313 · prototype

```
bool CNTV2Config2110::GetRxStreamConfiguration(const eSFP sfp,const NTV2Stream stream,rx_2110Config & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428133"></a>

## CNTV2Config2110::SetRxStreamEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 314 · prototype

```
bool CNTV2Config2110::SetRxStreamEnable(const eSFP sfp,const NTV2Stream stream,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428134"></a>

## CNTV2Config2110::GetRxStreamEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 315 · prototype

```
bool CNTV2Config2110::GetRxStreamEnable(const eSFP sfp,const NTV2Stream stream,bool & enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-428135"></a>

## CNTV2Config2110::GetRxPacketCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 316 · prototype

```
bool CNTV2Config2110::GetRxPacketCount(const NTV2Stream stream,uint32_t & packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-428136"></a>

## CNTV2Config2110::GetRxByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 317 · prototype

```
bool CNTV2Config2110::GetRxByteCount(const NTV2Stream stream,uint32_t & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-428137"></a>

## CNTV2Config2110::GetRxByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 318 · prototype

```
bool CNTV2Config2110::GetRxByteCount(const eSFP sfp,uint64_t & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-428138"></a>

## CNTV2Config2110::SetTxStreamConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 320 · prototype

```
bool CNTV2Config2110::SetTxStreamConfiguration(const NTV2Stream stream,const tx_2110Config & txConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428139"></a>

## CNTV2Config2110::GetTxStreamConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 321 · prototype

```
bool CNTV2Config2110::GetTxStreamConfiguration(const NTV2Stream stream,tx_2110Config & txConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428140"></a>

## CNTV2Config2110::SetTxStreamEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 322 · prototype

```
bool CNTV2Config2110::SetTxStreamEnable(const NTV2Stream stream,bool enableSfp1,bool enableSfp2=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-428141"></a>

## CNTV2Config2110::GetTxStreamEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 323 · prototype

```
bool CNTV2Config2110::GetTxStreamEnable(const NTV2Stream stream,bool & sfp1Enabled,bool & sfp2Enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-428142"></a>

## CNTV2Config2110::GetTxPacketCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 324 · prototype

```
bool CNTV2Config2110::GetTxPacketCount(NTV2Stream stream,uint32_t & packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-428143"></a>

## CNTV2Config2110::GetTxByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 325 · prototype

```
bool CNTV2Config2110::GetTxByteCount(const eSFP sfp,uint64_t & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-428144"></a>

## CNTV2Config2110::SetPTPDomain

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 327 · prototype

```
bool CNTV2Config2110::SetPTPDomain(const uint8_t domain)
```

Реализация для этой записи пока не установлена.

<a id="sym-428145"></a>

## CNTV2Config2110::GetPTPDomain

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 328 · prototype

```
bool CNTV2Config2110::GetPTPDomain(uint8_t & domain)
```

Реализация для этой записи пока не установлена.

<a id="sym-428146"></a>

## CNTV2Config2110::SetPTPPreferredGrandMasterId

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 329 · prototype

```
bool CNTV2Config2110::SetPTPPreferredGrandMasterId(const uint8_t id[8])
```

Реализация для этой записи пока не установлена.

<a id="sym-428147"></a>

## CNTV2Config2110::GetPTPPreferredGrandMasterId

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 330 · prototype

```
bool CNTV2Config2110::GetPTPPreferredGrandMasterId(uint8_t (& id)[8])
```

Реализация для этой записи пока не установлена.

<a id="sym-428148"></a>

## CNTV2Config2110::GetPTPStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 331 · prototype

```
bool CNTV2Config2110::GetPTPStatus(PTPStatus & ptpStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-428149"></a>

## CNTV2Config2110::Set4KModeEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 333 · prototype

```
bool CNTV2Config2110::Set4KModeEnable(const bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428150"></a>

## CNTV2Config2110::Get4KModeEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 334 · prototype

```
bool CNTV2Config2110::Get4KModeEnable(bool & enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428151"></a>

## CNTV2Config2110::SetAudioCombineEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 347 · prototype

```
bool CNTV2Config2110::SetAudioCombineEnable(const bool enable)
```

Комментарий исходника

```
@brief		Enables or disables the audio combiner.
@param[in]	enable	Specify true to enable the audio combiner;	specify false to disable it.
@return		True if successful;	 otherwise false.
@note		This only affects 4K RX mode.
@note		This parameter can be set in the \ref ntv2konaipjsonsetup. Both JSON examples specify it in the "network2110" area.
@details	Normally the audio combiner is disabled when transmitting 16 audio channels over a single flow.
However, it is possible to divide the audio into multiple flows of 4 channels each, so in this case, on the RX side,
enable the audio combiner, so that it combines all the separate flows into a single 16-channel audio buffer.
@see		CNTV2Config2110::GetAudioCombineEnable
```

<a id="sym-428152"></a>

## CNTV2Config2110::GetAudioCombineEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 359 · prototype

```
bool CNTV2Config2110::GetAudioCombineEnable(bool & outEnabled)
```

Комментарий исходника

```
@brief		Answers with the enable/disable state of the audio combiner.
@param[out]	outEnabled	Receives true if the audio combiner is enabled;	 otherwise false if it's disabled.
@return		True if successful;	 otherwise false.
@note		This only affects 4K RX mode.
@details	Normally the audio combiner is off when transmitting 16 audio channels over a single flow.
However, it is possible to divide the audio into multiple flows of 4 channels each, so in this case, on the RX side,
enable the audio combiner so, that it combines all the separate flows into a single 16-channel audio buffer.
@see		CNTV2Config2110::SetAudioCombineEnable
```

<a id="sym-428153"></a>

## CNTV2Config2110::SetIPServicesControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 361 · prototype

```
bool CNTV2Config2110::SetIPServicesControl(const bool enable,const bool forceReconfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428154"></a>

## CNTV2Config2110::GetIPServicesControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 362 · prototype

```
bool CNTV2Config2110::GetIPServicesControl(bool & enable,bool & forceReconfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428155"></a>

## CNTV2Config2110::GetSDPUrl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 364 · prototype

```
std::string CNTV2Config2110::GetSDPUrl(const eSFP sfp,const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428156"></a>

## CNTV2Config2110::GetGeneratedSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 365 · prototype

```
std::string CNTV2Config2110::GetGeneratedSDP(bool enabledSfp1,bool enabledSfp2,const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428157"></a>

## CNTV2Config2110::GetActualSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 366 · prototype

```
bool CNTV2Config2110::GetActualSDP(std::string url,std::string & sdp)
```

Реализация для этой записи пока не установлена.

<a id="sym-428158"></a>

## CNTV2Config2110::ExtractRxVideoConfigFromSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 367 · prototype

```
bool CNTV2Config2110::ExtractRxVideoConfigFromSDP(std::string sdp,rx_2110Config & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428159"></a>

## CNTV2Config2110::ExtractRxVideoConfigFromSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 368 · prototype

```
bool CNTV2Config2110::ExtractRxVideoConfigFromSDP(std::string sdp,multiRx_2110Config & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428160"></a>

## CNTV2Config2110::ExtractRxAudioConfigFromSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 369 · prototype

```
bool CNTV2Config2110::ExtractRxAudioConfigFromSDP(std::string sdp,rx_2110Config & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428161"></a>

## CNTV2Config2110::ExtractRxAncConfigFromSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 370 · prototype

```
bool CNTV2Config2110::ExtractRxAncConfigFromSDP(std::string sdp,rx_2110Config & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428162"></a>

## CNTV2Config2110::SetIGMPDisable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 380 · prototype

```
bool CNTV2Config2110::SetIGMPDisable(const eSFP sfp,const bool disable)
```

Комментарий исходника

```
@brief		Disables the automatic (default) joining of multicast groups using IGMP, based on remote IP address for Rx Channels
@param[in]	sfp			Specifies SFP connector used.
@param[in]	disable		If true, IGMP messages will not be sent to join multicast groups
@note		When Rx channels are enabled for multicast IP addresses, by default the multicast group is joined. When Rx Channels
are disabled, if the channel is the last user of the group, then the subscription to the multicast group will be ended.
When IGMP is disabled, the above actions are not performed,
```

<a id="sym-428163"></a>

## CNTV2Config2110::GetIGMPDisable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 381 · prototype

```
bool CNTV2Config2110::GetIGMPDisable(const eSFP sfp,bool & disabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-428164"></a>

## CNTV2Config2110::SetIGMPVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 383 · prototype

```
bool CNTV2Config2110::SetIGMPVersion(const eIGMPVersion_t version)
```

Реализация для этой записи пока не установлена.

<a id="sym-428165"></a>

## CNTV2Config2110::GetIGMPVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 384 · prototype

```
bool CNTV2Config2110::GetIGMPVersion(eIGMPVersion_t & version)
```

Реализация для этой записи пока не установлена.

<a id="sym-428166"></a>

## CNTV2Config2110::SetBiDirectionalChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 386 · function

```
void CNTV2Config2110::SetBiDirectionalChannels(const bool bidirectional)
```

Выполняет присваивание _biDirectionalChannels из bidirectional. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 386–386

```
386 Записывает в _biDirectionalChannels значение bidirectional
```

<a id="sym-428167"></a>

## CNTV2Config2110::GetBiDirectionalChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 387 · function

```
bool CNTV2Config2110::GetBiDirectionalChannels(void)
```

AST · строки 387–387

```
387 Возвращает _biDirectionalChannels
```

<a id="sym-428168"></a>

## CNTV2Config2110::GetMACAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 389 · prototype

```
bool CNTV2Config2110::GetMACAddress(const eSFP port,const NTV2Stream stream,std::string remoteIP,uint32_t & hi,uint32_t & lo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428169"></a>

## CNTV2Config2110::GetSFPMSAData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 391 · prototype

```
bool CNTV2Config2110::GetSFPMSAData(eSFP port,SFPMSAData & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-428170"></a>

## CNTV2Config2110::GetLinkStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 392 · prototype

```
bool CNTV2Config2110::GetLinkStatus(eSFP port,SFPStatus & sfpStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-428171"></a>

## CNTV2Config2110::GenSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 394 · prototype

```
bool CNTV2Config2110::GenSDP(bool enableSfp1,bool enableSfp2,const NTV2Stream stream,bool pushit=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-428172"></a>

## CNTV2Config2110::Get2110TxStreamIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 396 · prototype

```
uint32_t CNTV2Config2110::Get2110TxStreamIndex(NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428173"></a>

## CNTV2Config2110::GetDecapsulatorAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 397 · prototype

```
uint32_t CNTV2Config2110::GetDecapsulatorAddress(eSFP sfp,NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428174"></a>

## CNTV2Config2110::SetLLDPInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 399 · prototype

```
bool CNTV2Config2110::SetLLDPInfo(std::string sysname)
```

Реализация для этой записи пока не установлена.

<a id="sym-428175"></a>

## CNTV2Config2110::GetLLDPInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 400 · prototype

```
bool CNTV2Config2110::GetLLDPInfo(std::string & chassisId0,std::string & portId0,std::string & chassisId1,std::string & portId1)
```

Реализация для этой записи пока не установлена.

<a id="sym-428176"></a>

## CNTV2Config2110::GetNTPTimestamp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 402 · prototype

```
uint64_t CNTV2Config2110::GetNTPTimestamp(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428177"></a>

## CNTV2Config2110::getLastError

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 405 · prototype

```
std::string CNTV2Config2110::getLastError(void)
```

Комментарий исходника

```
If method returns false call this to get details
```

<a id="sym-428178"></a>

## CNTV2Config2110::getLastErrorCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 406 · prototype

```
NTV2IpError CNTV2Config2110::getLastErrorCode(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428179"></a>

## CNTV2Config2110::GetDepacketizerAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 416 · prototype

```
uint32_t CNTV2Config2110::GetDepacketizerAddress(const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428180"></a>

## CNTV2Config2110::GetPacketizerAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 417 · prototype

```
uint32_t CNTV2Config2110::GetPacketizerAddress(const NTV2Stream stream,const VPIDSampling sampling)
```

Реализация для этой записи пока не установлена.

<a id="sym-428181"></a>

## CNTV2Config2110::GetFramerAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 418 · prototype

```
uint32_t CNTV2Config2110::GetFramerAddress(const eSFP sfp,const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428182"></a>

## CNTV2Config2110::SelectTxFramerChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 419 · prototype

```
void CNTV2Config2110::SelectTxFramerChannel(const NTV2Stream stream,const uint32_t baseAddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-428183"></a>

## CNTV2Config2110::AcquireFramerControlAccess

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 420 · prototype

```
void CNTV2Config2110::AcquireFramerControlAccess(const uint32_t baseAddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-428184"></a>

## CNTV2Config2110::ReleaseFramerControlAccess

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 421 · prototype

```
void CNTV2Config2110::ReleaseFramerControlAccess(const uint32_t baseAddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-428185"></a>

## CNTV2Config2110::EnableFramerStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 423 · prototype

```
void CNTV2Config2110::EnableFramerStream(const eSFP sfp,const NTV2Stream stream,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428186"></a>

## CNTV2Config2110::SetFramerStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 424 · prototype

```
bool CNTV2Config2110::SetFramerStream(const eSFP sfp,const NTV2Stream stream,const tx_2110Config & txConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428187"></a>

## CNTV2Config2110::GetFramerStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 425 · prototype

```
void CNTV2Config2110::GetFramerStream(const eSFP sfp,const NTV2Stream stream,tx_2110Config & txConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428188"></a>

## CNTV2Config2110::SetArbiter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 426 · prototype

```
void CNTV2Config2110::SetArbiter(const eSFP sfp,const NTV2Stream stream,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428189"></a>

## CNTV2Config2110::GetArbiter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 427 · prototype

```
void CNTV2Config2110::GetArbiter(const eSFP sfp,const NTV2Stream stream,bool & enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428190"></a>

## CNTV2Config2110::SetSampling

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 429 · prototype

```
void CNTV2Config2110::SetSampling(const eSFP sfp,const NTV2Stream stream,const VPIDSampling sampling)
```

Реализация для этой записи пока не установлена.

<a id="sym-428191"></a>

## CNTV2Config2110::GetSampling

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 430 · prototype

```
VPIDSampling CNTV2Config2110::GetSampling(const eSFP sfp,const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428192"></a>

## CNTV2Config2110::DisableDepacketizerStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 432 · prototype

```
void CNTV2Config2110::DisableDepacketizerStream(const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428193"></a>

## CNTV2Config2110::EnableDepacketizerStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 433 · prototype

```
void CNTV2Config2110::EnableDepacketizerStream(const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428194"></a>

## CNTV2Config2110::DisableDecapsulatorStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 434 · prototype

```
void CNTV2Config2110::DisableDecapsulatorStream(const eSFP sfp,const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428195"></a>

## CNTV2Config2110::EnableDecapsulatorStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 435 · prototype

```
void CNTV2Config2110::EnableDecapsulatorStream(const eSFP sfp,const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428196"></a>

## CNTV2Config2110::SetupDecapsulatorStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 437 · prototype

```
void CNTV2Config2110::SetupDecapsulatorStream(const eSFP sfp,const NTV2Stream stream,const rx_2110Config & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428197"></a>

## CNTV2Config2110::ResetPacketizerStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 439 · prototype

```
void CNTV2Config2110::ResetPacketizerStream(const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428198"></a>

## CNTV2Config2110::SetupDepacketizerStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 441 · prototype

```
void CNTV2Config2110::SetupDepacketizerStream(const NTV2Stream stream,const rx_2110Config & rxConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-428199"></a>

## CNTV2Config2110::ResetDepacketizerStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 442 · prototype

```
void CNTV2Config2110::ResetDepacketizerStream(const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428200"></a>

## CNTV2Config2110::SetVideoFormatForRxTx

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 444 · prototype

```
void CNTV2Config2110::SetVideoFormatForRxTx(const NTV2Stream stream,const NTV2VideoFormat format,const bool rx)
```

Реализация для этой записи пока не установлена.

<a id="sym-428201"></a>

## CNTV2Config2110::GetVideoFormatForRxTx

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 445 · prototype

```
void CNTV2Config2110::GetVideoFormatForRxTx(const NTV2Stream stream,NTV2VideoFormat & format,uint32_t & hwFormat,const bool rx)
```

Реализация для этой записи пока не установлена.

<a id="sym-428202"></a>

## CNTV2Config2110::ConfigurePTP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 447 · prototype

```
bool CNTV2Config2110::ConfigurePTP(const eSFP sfp,const std::string localIPAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-428203"></a>

## CNTV2Config2110::GenVideoStreamSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 449 · prototype

```
bool CNTV2Config2110::GenVideoStreamSDP(std::stringstream & sdp,const bool enableSfp1,const bool enableSfp2,const NTV2Stream stream,char * gmInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428204"></a>

## CNTV2Config2110::GenVideoStreamSDPInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 451 · prototype

```
bool CNTV2Config2110::GenVideoStreamSDPInfo(std::stringstream & sdp,const eSFP sfp,const NTV2Stream stream,char * gmInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428205"></a>

## CNTV2Config2110::GenVideoStreamMultiSDPInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 452 · prototype

```
bool CNTV2Config2110::GenVideoStreamMultiSDPInfo(std::stringstream & sdp,char * gmInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428206"></a>

## CNTV2Config2110::GenAudioStreamSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 453 · prototype

```
bool CNTV2Config2110::GenAudioStreamSDP(std::stringstream & sdp,const bool enableSfp1,const bool enableSfp2,const NTV2Stream stream,char * gmInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428207"></a>

## CNTV2Config2110::GenAudioStreamSDPInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 455 · prototype

```
bool CNTV2Config2110::GenAudioStreamSDPInfo(std::stringstream & sdp,const eSFP sfp,const NTV2Stream stream,char * gmInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428208"></a>

## CNTV2Config2110::GenAncStreamSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 456 · prototype

```
bool CNTV2Config2110::GenAncStreamSDP(std::stringstream & sdp,const bool enableSfp1,const bool enableSfp2,const NTV2Stream stream,char * gmInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428209"></a>

## CNTV2Config2110::GenAncStreamSDPInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 458 · prototype

```
bool CNTV2Config2110::GenAncStreamSDPInfo(std::stringstream & sdp,const eSFP sfp,const NTV2Stream stream,char * gmInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428210"></a>

## CNTV2Config2110::StreamType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 460 · prototype

```
NTV2StreamType CNTV2Config2110::StreamType(const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428211"></a>

## CNTV2Config2110::VideoStreamToChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 461 · prototype

```
NTV2Channel CNTV2Config2110::VideoStreamToChannel(const NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-428212"></a>

## CNTV2Config2110::To_String

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 464 · prototype

```
std::string CNTV2Config2110::To_String(int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-428213"></a>

## CNTV2Config2110::split

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 466 · prototype

```
std::vector<std::string> CNTV2Config2110::split(const char * str,char delim)
```

Реализация для этой записи пока не установлена.

<a id="sym-428214"></a>

## CNTV2Config2110::rateToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 468 · prototype

```
std::string CNTV2Config2110::rateToString(NTV2FrameRate rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-428215"></a>

## CNTV2Config2110::stringToRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 469 · prototype

```
NTV2FrameRate CNTV2Config2110::stringToRate(std::string str)
```

Реализация для этой записи пока не установлена.

<a id="sym-428216"></a>

## CNTV2Config2110::LeastCommonMultiple

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 471 · prototype

```
int CNTV2Config2110::LeastCommonMultiple(int a,int b)
```

Реализация для этой записи пока не установлена.

<a id="sym-428217"></a>

## CNTV2Config2110::getDescriptionValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 472 · prototype

```
int CNTV2Config2110::getDescriptionValue(int startLine,std::string type,std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-428218"></a>

## CNTV2Config2110::getVideoDescriptionValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2config2110.h, строка 473 · prototype

```
std::string CNTV2Config2110::getVideoDescriptionValue(std::string type)
```

Реализация для этой записи пока не установлена.

<a id="sym-428219"></a>

## CNTV2ConfigTs2022::CNTV2ConfigTs2022

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 63 · prototype

```
CNTV2ConfigTs2022::CNTV2ConfigTs2022(CNTV2Card & device)
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается CNTV2ConfigTs2022 (CNTV2Card & device). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-428220"></a>

## CNTV2ConfigTs2022::SetupJ2KEncoder

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 66 · prototype

```
bool CNTV2ConfigTs2022::SetupJ2KEncoder(const NTV2Channel channel,const j2kEncoderConfig & config)
```

Комментарий исходника

```
Setup the J2K encoder
```

<a id="sym-428221"></a>

## CNTV2ConfigTs2022::ReadbackJ2KEncoder

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 67 · prototype

```
bool CNTV2ConfigTs2022::ReadbackJ2KEncoder(const NTV2Channel channel,j2kEncoderConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-428222"></a>

## CNTV2ConfigTs2022::SetupJ2KDecoder

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 70 · prototype

```
bool CNTV2ConfigTs2022::SetupJ2KDecoder(const j2kDecoderConfig & config)
```

Комментарий исходника

```
Setup the J2K decoder
```

<a id="sym-428223"></a>

## CNTV2ConfigTs2022::ReadbackJ2KDecoder

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 71 · prototype

```
bool CNTV2ConfigTs2022::ReadbackJ2KDecoder(j2kDecoderConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-428224"></a>

## CNTV2ConfigTs2022::GetJ2KDecoderStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 72 · prototype

```
bool CNTV2ConfigTs2022::GetJ2KDecoderStatus(j2kDecoderStatus & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-428225"></a>

## CNTV2ConfigTs2022::getLastErrorCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 75 · prototype

```
NTV2IpError CNTV2ConfigTs2022::getLastErrorCode()
```

Комментарий исходника

```
If method returns false call this to get the error code
```

<a id="sym-428226"></a>

## CNTV2ConfigTs2022::SetupJ2KForEncode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 80 · prototype

```
bool CNTV2ConfigTs2022::SetupJ2KForEncode(const NTV2Channel channel)
```

Комментарий исходника

```
Setup the J2K encoder and TS
```

<a id="sym-428227"></a>

## CNTV2ConfigTs2022::SetupTsForEncode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 81 · prototype

```
bool CNTV2ConfigTs2022::SetupTsForEncode(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428228"></a>

## CNTV2ConfigTs2022::SetupEncodeTsTimer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 84 · prototype

```
bool CNTV2ConfigTs2022::SetupEncodeTsTimer(const NTV2Channel channel)
```

Комментарий исходника

```
Setup individual TS encode parts
```

<a id="sym-428229"></a>

## CNTV2ConfigTs2022::SetupEncodeTsJ2KEncoder

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 85 · prototype

```
bool CNTV2ConfigTs2022::SetupEncodeTsJ2KEncoder(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428230"></a>

## CNTV2ConfigTs2022::SetupEncodeTsMpegJ2kEncap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 86 · prototype

```
bool CNTV2ConfigTs2022::SetupEncodeTsMpegJ2kEncap(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428231"></a>

## CNTV2ConfigTs2022::SetupEncodeTsMpegPcrEncap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 87 · prototype

```
bool CNTV2ConfigTs2022::SetupEncodeTsMpegPcrEncap(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428232"></a>

## CNTV2ConfigTs2022::SetupEncodeTsMpegAesEncap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 88 · prototype

```
bool CNTV2ConfigTs2022::SetupEncodeTsMpegAesEncap(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428233"></a>

## CNTV2ConfigTs2022::SetupEncodeTsAesEncap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 89 · prototype

```
bool CNTV2ConfigTs2022::SetupEncodeTsAesEncap(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428234"></a>

## CNTV2ConfigTs2022::J2kCanAcceptCmd

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 92 · prototype

```
bool CNTV2ConfigTs2022::J2kCanAcceptCmd(const NTV2Channel channel)
```

Комментарий исходника

```
Routines to talk to the J2K part
```

<a id="sym-428235"></a>

## CNTV2ConfigTs2022::J2KGetNextT0Status

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 93 · prototype

```
bool CNTV2ConfigTs2022::J2KGetNextT0Status(const NTV2Channel channel,uint32_t * pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-428236"></a>

## CNTV2ConfigTs2022::GetT0CmdStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 94 · prototype

```
bool CNTV2ConfigTs2022::GetT0CmdStatus(const NTV2Channel channel,const uint32_t cmdId,uint32_t * pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-428237"></a>

## CNTV2ConfigTs2022::J2kSetParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 95 · prototype

```
void CNTV2ConfigTs2022::J2kSetParam(const NTV2Channel channel,uint32_t config,uint32_t param,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-428238"></a>

## CNTV2ConfigTs2022::J2kSetMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 96 · prototype

```
void CNTV2ConfigTs2022::J2kSetMode(const NTV2Channel channel,uint32_t tier,uint32_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-428239"></a>

## CNTV2ConfigTs2022::J2kGetFrameCounter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 97 · prototype

```
uint32_t CNTV2ConfigTs2022::J2kGetFrameCounter(const NTV2Channel channel,uint32_t tier)
```

Реализация для этой записи пока не установлена.

<a id="sym-428240"></a>

## CNTV2ConfigTs2022::J2kSetConfig

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 98 · prototype

```
void CNTV2ConfigTs2022::J2kSetConfig(const NTV2Channel channel,uint32_t config)
```

Реализация для этой записи пока не установлена.

<a id="sym-428241"></a>

## CNTV2ConfigTs2022::GetFeatures

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 100 · prototype

```
uint32_t CNTV2ConfigTs2022::GetFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-428242"></a>

## CNTV2ConfigTs2022::GenerateTableForMpegJ2kEncap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 102 · prototype

```
void CNTV2ConfigTs2022::GenerateTableForMpegJ2kEncap(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428243"></a>

## CNTV2ConfigTs2022::GenerateTableForMpegPcrEncap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 103 · prototype

```
void CNTV2ConfigTs2022::GenerateTableForMpegPcrEncap(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428244"></a>

## CNTV2ConfigTs2022::GenerateTableForMpegAesEncap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 104 · prototype

```
void CNTV2ConfigTs2022::GenerateTableForMpegAesEncap(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428245"></a>

## CNTV2ConfigTs2022::GetIpxJ2KAddr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 105 · prototype

```
uint32_t CNTV2ConfigTs2022::GetIpxJ2KAddr(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428246"></a>

## CNTV2ConfigTs2022::GetIpxTsAddr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 106 · prototype

```
uint32_t CNTV2ConfigTs2022::GetIpxTsAddr(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428247"></a>

## CNTV2ConfigTs2022::WriteJ2KConfigReg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 108 · prototype

```
bool CNTV2ConfigTs2022::WriteJ2KConfigReg(const NTV2Channel channel,const uint32_t reg,const uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-428248"></a>

## CNTV2ConfigTs2022::ReadJ2KConfigReg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 109 · prototype

```
bool CNTV2ConfigTs2022::ReadJ2KConfigReg(const NTV2Channel channel,const uint32_t reg,uint32_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-428249"></a>

## CNTV2ConfigTs2022::SetEncoderInputEnable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 111 · prototype

```
void CNTV2ConfigTs2022::SetEncoderInputEnable(const NTV2Channel channel,bool bEnable,bool bMDEnable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428250"></a>

## CNTV2ConfigTs2022::SetEncoderReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 112 · prototype

```
void CNTV2ConfigTs2022::SetEncoderReset(const NTV2Channel channel,bool bReset)
```

Реализация для этой записи пока не установлена.

<a id="sym-428251"></a>

## CNTV2ConfigTs2022::CalculateTsGen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2configts2022.h, строка 113 · prototype

```
int32_t CNTV2ConfigTs2022::CalculateTsGen(const NTV2Channel channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428252"></a>

## CNTV2CSCMatrix::CNTV2CSCMatrix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 105 · prototype

```
CNTV2CSCMatrix::CNTV2CSCMatrix(const NTV2ColorSpaceMatrixType inPreset=NTV2_Unity_Matrix)
```

Комментарий исходника

```
@brief		Instantiates and initializes the instance with a known set of coefficients.
@param[in]	inPreset		Specifies an initial setting for the matrix coefficients.
```

<a id="sym-428253"></a>

## CNTV2CSCMatrix::~CNTV2CSCMatrix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 111 · function

```
CNTV2CSCMatrix::~CNTV2CSCMatrix()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-428254"></a>

## CNTV2CSCMatrix::InitMatrix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 118 · prototype

```
void CNTV2CSCMatrix::InitMatrix(const NTV2ColorSpaceMatrixType inPreset)
```

Комментарий исходника

```
@brief		Replace the current matrix coefficients with a known set of coefficients.
@param[in]	inPreset		Specifies a new setting for the matrix coefficients.
```

<a id="sym-428255"></a>

## CNTV2CSCMatrix::GetCoefficient

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 126 · prototype

```
double CNTV2CSCMatrix::GetCoefficient(const NTV2CSCCoeffIndex inCoeffIndex) const
```

Комментарий исходника

```
@brief		Returns the value of a requested matrix coefficient.
@param[in]	inCoeffIndex	Specifies which matrix coefficient to return.
@return		The value of the requested coefficient.
```

<a id="sym-428256"></a>

## CNTV2CSCMatrix::SetCoefficient

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 134 · prototype

```
void CNTV2CSCMatrix::SetCoefficient(const NTV2CSCCoeffIndex inCoeffIndex,const double inCoefficient)
```

Комментарий исходника

```
@brief		Changes the specified matrix coefficient to the given value.
@param[in]	inCoeffIndex	Specifies which matrix coefficient to change.
@param[in]	inCoefficient	Specifies the new matrix coefficient value.
```

<a id="sym-428257"></a>

## CNTV2CSCMatrix::GetOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 142 · prototype

```
int16_t CNTV2CSCMatrix::GetOffset(const NTV2CSCOffsetIndex inOffsetIndex) const
```

Комментарий исходника

```
@brief		Returns the value of a requested offset.
@param[in]	inOffsetIndex	Specifies which offset to return.
@return		The value of the requested offset.
```

<a id="sym-428258"></a>

## CNTV2CSCMatrix::SetOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 150 · prototype

```
void CNTV2CSCMatrix::SetOffset(const NTV2CSCOffsetIndex inOffsetIndex,const int16_t inOffset)
```

Комментарий исходника

```
@brief		Changes the specified offset to the given value.
@param[in]	inOffsetIndex	Specifies which offset to change.
@param[in]	inOffset		Specifies the new offset value.
```

<a id="sym-428259"></a>

## CNTV2CSCMatrix::PreMultiply

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 157 · prototype

```
void CNTV2CSCMatrix::PreMultiply(const CNTV2CSCMatrix & inPreInstance)
```

Комментарий исходника

```
@brief		Pre-multiply the current 3x3 matrix by the matrix of the given instance.
@param[in]	inPreInstance	Specifies a reference to a CNTV2CSCMatrix instance.
```

<a id="sym-428260"></a>

## CNTV2CSCMatrix::PostMultiply

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 164 · prototype

```
void CNTV2CSCMatrix::PostMultiply(const CNTV2CSCMatrix & inPostInstance)
```

Комментарий исходника

```
@brief		Post-multiply the current 3x3 matrix by the matrix of the given instance.
@param[in]	inPostInstance	Specifies a reference to a CNTV2CSCMatrix instance.
```

<a id="sym-428261"></a>

## CNTV2CSCMatrix::SetGain

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 173 · prototype

```
void CNTV2CSCMatrix::SetGain(const double inGain0,const double inGain1,const double inGain2)
```

Комментарий исходника

```
@brief		Set the matrix diagonals (gains).
@param[in]	inGain0			Specifies the amount of gain to be applied to the 1st channel (unity = 1.0)
@param[in]	inGain1			Specifies the amount of gain to be applied to the 2nd channel
@param[in]	inGain2			Specifies the amount of gain to be applied to the 3rd channel
```

<a id="sym-428262"></a>

## CNTV2CSCMatrix::SetHueRotate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 181 · prototype

```
void CNTV2CSCMatrix::SetHueRotate(const double inDegrees)
```

Комментарий исходника

```
@brief		Set matrix for hue rotation.
@param[in]	inDegrees		Amount of Cb/Cr "rotation" (in degrees)
@note		Assumes chroma channels in In 1/Out B, In 2/Out C. This will not work for RGB.
```

<a id="sym-428263"></a>

## CNTV2CSCMatrix::SetPreOffsets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 190 · prototype

```
void CNTV2CSCMatrix::SetPreOffsets(const int16_t inOffset0,const int16_t inOffset1,const int16_t inOffset2)
```

Комментарий исходника

```
@brief		Set pre-offsets.
@param[in]	inOffset0		The zero, or "black" level of the 1st input channel
@param[in]	inOffset1		The zero, or "black" level of the 2nd input channel
@param[in]	inOffset2		The zero, or "black" level of the 3rd input channel
```

<a id="sym-428264"></a>

## CNTV2CSCMatrix::AddPreOffsets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 199 · prototype

```
void CNTV2CSCMatrix::AddPreOffsets(const int16_t inIncrement0,const int16_t inIncrement1,const int16_t inIncrement2)
```

Комментарий исходника

```
@brief		Add pre-offsets.
@param[in]	inIncrement0	The amount to be added to the existing preOffset0
@param[in]	inIncrement1	The amount to be added to the existing preOffset1
@param[in]	inIncrement2	The amount to be added to the existing preOffset2
```

<a id="sym-428265"></a>

## CNTV2CSCMatrix::SetPostOffsets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 208 · prototype

```
void CNTV2CSCMatrix::SetPostOffsets(const int16_t inOffsetA,const int16_t inOffsetB,const int16_t inOffsetC)
```

Комментарий исходника

```
@brief		Set post-offsets.
@param[in]	inOffsetA		The zero, or "black" level of the 1st output channel
@param[in]	inOffsetB		The zero, or "black" level of the 2nd output channel
@param[in]	inOffsetC		The zero, or "black" level of the 3rd output channel
```

<a id="sym-428266"></a>

## CNTV2CSCMatrix::AddPostOffsets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 217 · prototype

```
void CNTV2CSCMatrix::AddPostOffsets(const int16_t inIncrementA,const int16_t inIncrementB,const int16_t inIncrementC)
```

Комментарий исходника

```
@brief		Add post-offsets.
@param[in]	inIncrementA	The amount to be added to the existing postOffsetA
@param[in]	inIncrementB	The amount to be added to the existing postOffsetB
@param[in]	inIncrementC	The amount to be added to the existing postOffsetC
```

<a id="sym-428267"></a>

## CNTV2CSCMatrix::IsUnityMatrix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 225 · prototype

```
bool CNTV2CSCMatrix::IsUnityMatrix(void)
```

Комментарий исходника

```
@brief		Returns 'true' if this CSC Matrix has unity matrix coefficients.
@return		True if the matrix is a unity matrix; otherwise false
@note		ONLY compares matrix coefficients, NOT offsets.
```

<a id="sym-428268"></a>

## CNTV2CSCMatrix::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 232 · prototype

```
bool CNTV2CSCMatrix::operator ==(const CNTV2CSCMatrix & rhs) const
```

Комментарий исходника

```
@brief		Returns true if the matrix coefficients and offsets EXACTLY match those of the specified instance.
@note		Compares matrix coefficients and offsets.
```

<a id="sym-428269"></a>

## CNTV2CSCMatrix::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 239 · function

```
bool CNTV2CSCMatrix::operator !=(const CNTV2CSCMatrix & rhs) const
```

AST · строки 239–239

```
239 Возвращает !(*this == rhs)
```

<a id="sym-428270"></a>

## CNTV2CSCMatrix::IsEqual

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 249 · prototype

```
bool CNTV2CSCMatrix::IsEqual(const CNTV2CSCMatrix & inCSCMatrix,const double inMaxDiff=NTV2CSCMatrix_MaxCoeffDiff)
```

Комментарий исходника

```
@brief		Tests if the matrix coefficients can all be considered equal to those of the specified instance,
@param[in]	inCSCMatrix		Specifies a reference to a CNTV2CSCMatrix instance.
@param[in]	inMaxDiff		Specifies the amount by which two coefficients can differ and still be considered "equal"
@return		True if all the matrix coefficients differ by an amount less than the tolerance; otherwise false
@note		ONLY compares matrix coefficients, NOT offsets.
```

<a id="sym-428271"></a>

## CNTV2CSCMatrix::CoeffEqual

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2cscmatrix.h, строка 259 · prototype

```
bool CNTV2CSCMatrix::CoeffEqual(const double inCoeff1,const double inCoeff2,const double inMaxDiff)
```

Комментарий исходника

```
@brief		Tests if two coefficients differ by less than the fiven tolerance.
@param[in]	inCoeff1	Specifies the first coefficient to be compared
@param[in]	inCoeff2	Specifies the second coefficient to be compared
@param[in]	inMaxDiff	Specifies the amount by which two coefficients can differ and still be considered "equal"
@return		True if the the two oefficients differ by an amount less than the tolerance; otherwise false
```

<a id="sym-428272"></a>

## NTV2DeviceIDString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 13 · prototype

```
AJAExport const char * NTV2DeviceIDString(const NTV2DeviceID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-428273"></a>

## NTV2DeviceString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 14 · prototype

```
AJAExport const char * NTV2DeviceString(const NTV2DeviceID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-428274"></a>

## NTV2StandardString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 15 · prototype

```
AJAExport const char * NTV2StandardString(NTV2Standard std)
```

Реализация для этой записи пока не установлена.

<a id="sym-428275"></a>

## NTV2FrameBufferFormatString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 16 · prototype

```
AJAExport const char * NTV2FrameBufferFormatString(NTV2FrameBufferFormat fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-428276"></a>

## NTV2FrameGeometryString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 17 · prototype

```
AJAExport const char * NTV2FrameGeometryString(NTV2FrameGeometry geom)
```

Реализация для этой записи пока не установлена.

<a id="sym-428277"></a>

## NTV2FrameRateString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 18 · prototype

```
AJAExport const char * NTV2FrameRateString(NTV2FrameRate rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-428278"></a>

## NTV2VideoFormatString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 19 · prototype

```
AJAExport const char * NTV2VideoFormatString(NTV2VideoFormat fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-428279"></a>

## NTV2RegisterNameString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 20 · prototype

```
AJAExport const char * NTV2RegisterNameString(const ULWord inRegNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-428280"></a>

## NTV2InterruptEnumString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 21 · prototype

```
AJAExport const char * NTV2InterruptEnumString(const unsigned inInterruptEnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-428281"></a>

## odprintf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debug.h, строка 30 · prototype

```
AJAExport void __cdecl odprintf(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-428282"></a>

## debugPrintf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debugmacros.h, строка 177 · prototype

```
void debugPrintf(char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-428283"></a>

## dummyPrintf

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2debugmacros.h, строка 180 · prototype

```
void dummyPrintf(char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-428284"></a>

## DeviceCapabilities::DeviceCapabilities

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 23 · function

```
DeviceCapabilities::DeviceCapabilities(CNTV2DriverInterface & inDev)
```

AST · строки 23–23

```
23 Инициализирует — : dev(inDev)
23 Пустое тело функции.
```

<a id="sym-428285"></a>

## DeviceCapabilities::operator bool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 24 · function

```
DeviceCapabilities::operator bool() const
```

Возвращает результат dev.IsOpen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 24–24

```
24 Возвращает dev.IsOpen()
```

<a id="sym-428286"></a>

## DeviceCapabilities::CanChangeEmbeddedAudioClock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 25 · function

```
bool DeviceCapabilities::CanChangeEmbeddedAudioClock(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanChangeEmbeddedAudioClock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает dev.IsSupported(kDeviceCanChangeEmbeddedAudioClock)
```

<a id="sym-428287"></a>

## DeviceCapabilities::CanChangeFrameBufferSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 26 · function

```
bool DeviceCapabilities::CanChangeFrameBufferSize(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanChangeFrameBufferSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает dev.IsSupported(kDeviceCanChangeFrameBufferSize)
```

<a id="sym-428288"></a>

## DeviceCapabilities::CanDisableUFC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 27 · function

```
bool DeviceCapabilities::CanDisableUFC(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDisableUFC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает dev.IsSupported(kDeviceCanDisableUFC)
```

<a id="sym-428289"></a>

## DeviceCapabilities::CanDo12gRouting

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 28 · function

```
bool DeviceCapabilities::CanDo12gRouting(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDo12gRouting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает dev.IsSupported(kDeviceCanDo12gRouting)
```

<a id="sym-428290"></a>

## DeviceCapabilities::CanDo12GSDI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 29 · function

```
bool DeviceCapabilities::CanDo12GSDI(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDo12GSDI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает dev.IsSupported(kDeviceCanDo12GSDI)
```

<a id="sym-428291"></a>

## DeviceCapabilities::CanDo2110

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 30 · function

```
bool DeviceCapabilities::CanDo2110(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDo2110. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает dev.IsSupported(kDeviceCanDo2110)
```

<a id="sym-428292"></a>

## DeviceCapabilities::CanDo2KVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 31 · function

```
bool DeviceCapabilities::CanDo2KVideo(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDo2KVideo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает dev.IsSupported(kDeviceCanDo2KVideo)
```

<a id="sym-428293"></a>

## DeviceCapabilities::CanDo3GLevelConversion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 32 · function

```
bool DeviceCapabilities::CanDo3GLevelConversion(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDo3GLevelConversion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает dev.IsSupported(kDeviceCanDo3GLevelConversion)
```

<a id="sym-428294"></a>

## DeviceCapabilities::CanDo425Mux

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 33 · function

```
bool DeviceCapabilities::CanDo425Mux(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDo425Mux. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает dev.IsSupported(kDeviceCanDo425Mux)
```

<a id="sym-428295"></a>

## DeviceCapabilities::CanDo4KVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 34 · function

```
bool DeviceCapabilities::CanDo4KVideo(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDo4KVideo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает dev.IsSupported(kDeviceCanDo4KVideo)
```

<a id="sym-428296"></a>

## DeviceCapabilities::CanDo8KVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 35 · function

```
bool DeviceCapabilities::CanDo8KVideo(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDo8KVideo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает dev.IsSupported(kDeviceCanDo8KVideo)
```

<a id="sym-428297"></a>

## DeviceCapabilities::CanDoAESAudioIn

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 36 · function

```
bool DeviceCapabilities::CanDoAESAudioIn(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAESAudioIn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает dev.IsSupported(kDeviceCanDoAESAudioIn)
```

<a id="sym-428298"></a>

## DeviceCapabilities::CanDoAESAudioOut

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 37 · function

```
bool DeviceCapabilities::CanDoAESAudioOut(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAESAudioOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает dev.IsSupported(kDeviceCanDoAESAudioOut)
```

<a id="sym-428299"></a>

## DeviceCapabilities::CanDoAnalogAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 38 · function

```
bool DeviceCapabilities::CanDoAnalogAudio(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAnalogAudio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает dev.IsSupported(kDeviceCanDoAnalogAudio)
```

<a id="sym-428300"></a>

## DeviceCapabilities::CanDoAnalogVideoIn

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 39 · function

```
bool DeviceCapabilities::CanDoAnalogVideoIn(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAnalogVideoIn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает dev.IsSupported(kDeviceCanDoAnalogVideoIn)
```

<a id="sym-428301"></a>

## DeviceCapabilities::CanDoAnalogVideoOut

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 40 · function

```
bool DeviceCapabilities::CanDoAnalogVideoOut(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAnalogVideoOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает dev.IsSupported(kDeviceCanDoAnalogVideoOut)
```

<a id="sym-428302"></a>

## DeviceCapabilities::CanDoAudio192K

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 41 · function

```
bool DeviceCapabilities::CanDoAudio192K(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAudio192K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает dev.IsSupported(kDeviceCanDoAudio192K)
```

<a id="sym-428303"></a>

## DeviceCapabilities::CanDoAudio2Channels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 42 · function

```
bool DeviceCapabilities::CanDoAudio2Channels(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAudio2Channels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает dev.IsSupported(kDeviceCanDoAudio2Channels)
```

<a id="sym-428304"></a>

## DeviceCapabilities::CanDoAudio6Channels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 43 · function

```
bool DeviceCapabilities::CanDoAudio6Channels(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAudio6Channels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает dev.IsSupported(kDeviceCanDoAudio6Channels)
```

<a id="sym-428305"></a>

## DeviceCapabilities::CanDoAudio8Channels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 44 · function

```
bool DeviceCapabilities::CanDoAudio8Channels(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAudio8Channels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает dev.IsSupported(kDeviceCanDoAudio8Channels)
```

<a id="sym-428306"></a>

## DeviceCapabilities::CanDoAudio96K

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 45 · function

```
bool DeviceCapabilities::CanDoAudio96K(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAudio96K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает dev.IsSupported(kDeviceCanDoAudio96K)
```

<a id="sym-428307"></a>

## DeviceCapabilities::CanDoAudioDelay

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 46 · function

```
bool DeviceCapabilities::CanDoAudioDelay(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAudioDelay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает dev.IsSupported(kDeviceCanDoAudioDelay)
```

<a id="sym-428308"></a>

## DeviceCapabilities::CanDoAudioInput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 47 · function

```
bool DeviceCapabilities::CanDoAudioInput(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAudioInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает dev.IsSupported(kDeviceCanDoAudioInput)
```

<a id="sym-428309"></a>

## DeviceCapabilities::CanDoAudioMixer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 48 · function

```
bool DeviceCapabilities::CanDoAudioMixer(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAudioMixer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает dev.IsSupported(kDeviceCanDoAudioMixer)
```

<a id="sym-428310"></a>

## DeviceCapabilities::CanDoAudioOutput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 49 · function

```
bool DeviceCapabilities::CanDoAudioOutput(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoAudioOutput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает dev.IsSupported(kDeviceCanDoAudioOutput)
```

<a id="sym-428311"></a>

## DeviceCapabilities::CanDoBreakoutBoard

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 50 · function

```
bool DeviceCapabilities::CanDoBreakoutBoard(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoBreakoutBoard. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает dev.IsSupported(kDeviceCanDoBreakoutBoard)
```

<a id="sym-428312"></a>

## DeviceCapabilities::CanDoBreakoutBox

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 51 · function

```
bool DeviceCapabilities::CanDoBreakoutBox(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoBreakoutBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает dev.IsSupported(kDeviceCanDoBreakoutBox)
```

<a id="sym-428313"></a>

## DeviceCapabilities::CanDoCapture

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 52 · function

```
bool DeviceCapabilities::CanDoCapture(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoCapture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает dev.IsSupported(kDeviceCanDoCapture)
```

<a id="sym-428314"></a>

## DeviceCapabilities::CanDoColorCorrection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 53 · function

```
bool DeviceCapabilities::CanDoColorCorrection(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoColorCorrection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает dev.IsSupported(kDeviceCanDoColorCorrection)
```

<a id="sym-428315"></a>

## DeviceCapabilities::CanDoCustomAnc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 54 · function

```
bool DeviceCapabilities::CanDoCustomAnc(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoCustomAnc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает dev.IsSupported(kDeviceCanDoCustomAnc)
```

<a id="sym-428316"></a>

## DeviceCapabilities::CanDoCustomHancInsertion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 55 · function

```
bool DeviceCapabilities::CanDoCustomHancInsertion(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoCustomHancInsertion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает dev.IsSupported(kDeviceCanDoCustomHancInsertion)
```

<a id="sym-428317"></a>

## DeviceCapabilities::CanDoDSKOpacity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 56 · function

```
bool DeviceCapabilities::CanDoDSKOpacity(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoDSKOpacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает dev.IsSupported(kDeviceCanDoDSKOpacity)
```

<a id="sym-428318"></a>

## DeviceCapabilities::CanDoDualLink

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 57 · function

```
bool DeviceCapabilities::CanDoDualLink(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoDualLink. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает dev.IsSupported(kDeviceCanDoDualLink)
```

<a id="sym-428319"></a>

## DeviceCapabilities::CanDoDVCProHD

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 58 · function

```
bool DeviceCapabilities::CanDoDVCProHD(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoDVCProHD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает dev.IsSupported(kDeviceCanDoDVCProHD)
```

<a id="sym-428320"></a>

## DeviceCapabilities::CanDoEnhancedCSC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 59 · function

```
bool DeviceCapabilities::CanDoEnhancedCSC(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoEnhancedCSC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает dev.IsSupported(kDeviceCanDoEnhancedCSC)
```

<a id="sym-428321"></a>

## DeviceCapabilities::CanDoFramePulseSelect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 60 · function

```
bool DeviceCapabilities::CanDoFramePulseSelect(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoFramePulseSelect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает dev.IsSupported(kDeviceCanDoFramePulseSelect)
```

<a id="sym-428322"></a>

## DeviceCapabilities::CanDoFrameStore1Display

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 61 · function

```
bool DeviceCapabilities::CanDoFrameStore1Display(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoFrameStore1Display. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает dev.IsSupported(kDeviceCanDoFrameStore1Display)
```

<a id="sym-428323"></a>

## DeviceCapabilities::CanDoHDMIAuxCapture

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 62 · function

```
bool DeviceCapabilities::CanDoHDMIAuxCapture(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoHDMIAuxCapture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает dev.IsSupported(kDeviceCanDoHDMIAuxCapture)
```

<a id="sym-428324"></a>

## DeviceCapabilities::CanDoHDMIAuxPlayback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 63 · function

```
bool DeviceCapabilities::CanDoHDMIAuxPlayback(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoHDMIAuxPlayback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает dev.IsSupported(kDeviceCanDoHDMIAuxPlayback)
```

<a id="sym-428325"></a>

## DeviceCapabilities::CanDoHDMIHDROut

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 64 · function

```
bool DeviceCapabilities::CanDoHDMIHDROut(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoHDMIHDROut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает dev.IsSupported(kDeviceCanDoHDMIHDROut)
```

<a id="sym-428326"></a>

## DeviceCapabilities::CanDoHDMIMultiView

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 65 · function

```
bool DeviceCapabilities::CanDoHDMIMultiView(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoHDMIMultiView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает dev.IsSupported(kDeviceCanDoHDMIMultiView)
```

<a id="sym-428327"></a>

## DeviceCapabilities::CanDoHDMIOutStereo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 66 · function

```
bool DeviceCapabilities::CanDoHDMIOutStereo(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoHDMIOutStereo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает dev.IsSupported(kDeviceCanDoHDMIOutStereo)
```

<a id="sym-428328"></a>

## DeviceCapabilities::CanDoHDMIQuadRasterConversion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 67 · function

```
bool DeviceCapabilities::CanDoHDMIQuadRasterConversion(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoHDMIQuadRasterConversion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает dev.IsSupported(kDeviceCanDoHDMIQuadRasterConversion)
```

<a id="sym-428329"></a>

## DeviceCapabilities::CanDoHDV

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 68 · function

```
bool DeviceCapabilities::CanDoHDV(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoHDV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает dev.IsSupported(kDeviceCanDoHDV)
```

<a id="sym-428330"></a>

## DeviceCapabilities::CanDoHDVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 69 · function

```
bool DeviceCapabilities::CanDoHDVideo(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoHDVideo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает dev.IsSupported(kDeviceCanDoHDVideo)
```

<a id="sym-428331"></a>

## DeviceCapabilities::CanDoHFRRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 70 · function

```
bool DeviceCapabilities::CanDoHFRRGB(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoHFRRGB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает dev.IsSupported(kDeviceCanDoHFRRGB)
```

<a id="sym-428332"></a>

## DeviceCapabilities::CanDoIP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 71 · function

```
bool DeviceCapabilities::CanDoIP(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoIP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает dev.IsSupported(kDeviceCanDoIP)
```

<a id="sym-428333"></a>

## DeviceCapabilities::CanDoIsoConvert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 72 · function

```
bool DeviceCapabilities::CanDoIsoConvert(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoIsoConvert. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает dev.IsSupported(kDeviceCanDoIsoConvert)
```

<a id="sym-428334"></a>

## DeviceCapabilities::CanDoJ2K

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 73 · function

```
bool DeviceCapabilities::CanDoJ2K(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoJ2K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает dev.IsSupported(kDeviceCanDoJ2K)
```

<a id="sym-428335"></a>

## DeviceCapabilities::CanDoLTC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 74 · function

```
bool DeviceCapabilities::CanDoLTC(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoLTC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает dev.IsSupported(kDeviceCanDoLTC)
```

<a id="sym-428336"></a>

## DeviceCapabilities::CanDoLTCInOnRefPort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 75 · function

```
bool DeviceCapabilities::CanDoLTCInOnRefPort(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoLTCInOnRefPort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает dev.IsSupported(kDeviceCanDoLTCInOnRefPort)
```

<a id="sym-428337"></a>

## DeviceCapabilities::CanDoMSI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 76 · function

```
bool DeviceCapabilities::CanDoMSI(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoMSI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает dev.IsSupported(kDeviceCanDoMSI)
```

<a id="sym-428338"></a>

## DeviceCapabilities::CanDoMultiFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 77 · function

```
bool DeviceCapabilities::CanDoMultiFormat(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoMultiFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает dev.IsSupported(kDeviceCanDoMultiFormat)
```

<a id="sym-428339"></a>

## DeviceCapabilities::CanDoMultiLinkAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 78 · function

```
bool DeviceCapabilities::CanDoMultiLinkAudio(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoMultiLinkAudio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает dev.IsSupported(kDeviceCanDoMultiLinkAudio)
```

<a id="sym-428340"></a>

## DeviceCapabilities::CanDoPCMControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 79 · function

```
bool DeviceCapabilities::CanDoPCMControl(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoPCMControl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает dev.IsSupported(kDeviceCanDoPCMControl)
```

<a id="sym-428341"></a>

## DeviceCapabilities::CanDoPCMDetection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 80 · function

```
bool DeviceCapabilities::CanDoPCMDetection(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoPCMDetection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает dev.IsSupported(kDeviceCanDoPCMDetection)
```

<a id="sym-428342"></a>

## DeviceCapabilities::CanDoPIO

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 81 · function

```
bool DeviceCapabilities::CanDoPIO(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoPIO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает dev.IsSupported(kDeviceCanDoPIO)
```

<a id="sym-428343"></a>

## DeviceCapabilities::CanDoPlayback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 82 · function

```
bool DeviceCapabilities::CanDoPlayback(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoPlayback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает dev.IsSupported(kDeviceCanDoPlayback)
```

<a id="sym-428344"></a>

## DeviceCapabilities::CanDoProgrammableRS422

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 83 · function

```
bool DeviceCapabilities::CanDoProgrammableRS422(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoProgrammableRS422. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает dev.IsSupported(kDeviceCanDoProgrammableRS422)
```

<a id="sym-428345"></a>

## DeviceCapabilities::CanDoProRes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 84 · function

```
bool DeviceCapabilities::CanDoProRes(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoProRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает dev.IsSupported(kDeviceCanDoProRes)
```

<a id="sym-428346"></a>

## DeviceCapabilities::CanDoQREZ

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 85 · function

```
bool DeviceCapabilities::CanDoQREZ(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoQREZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает dev.IsSupported(kDeviceCanDoQREZ)
```

<a id="sym-428347"></a>

## DeviceCapabilities::CanDoQuarterExpand

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 86 · function

```
bool DeviceCapabilities::CanDoQuarterExpand(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoQuarterExpand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает dev.IsSupported(kDeviceCanDoQuarterExpand)
```

<a id="sym-428348"></a>

## DeviceCapabilities::CanDoRateConvert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 87 · function

```
bool DeviceCapabilities::CanDoRateConvert(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoRateConvert. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает dev.IsSupported(kDeviceCanDoRateConvert)
```

<a id="sym-428349"></a>

## DeviceCapabilities::CanDoRGBLevelAConversion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 88 · function

```
bool DeviceCapabilities::CanDoRGBLevelAConversion(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoRGBLevelAConversion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает dev.IsSupported(kDeviceCanDoRGBLevelAConversion)
```

<a id="sym-428350"></a>

## DeviceCapabilities::CanDoRGBPlusAlphaOut

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 89 · function

```
bool DeviceCapabilities::CanDoRGBPlusAlphaOut(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoRGBPlusAlphaOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает dev.IsSupported(kDeviceCanDoRGBPlusAlphaOut)
```

<a id="sym-428351"></a>

## DeviceCapabilities::CanDoRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 90 · function

```
bool DeviceCapabilities::CanDoRP188(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoRP188. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает dev.IsSupported(kDeviceCanDoRP188)
```

<a id="sym-428352"></a>

## DeviceCapabilities::CanDoSDIErrorChecks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 91 · function

```
bool DeviceCapabilities::CanDoSDIErrorChecks(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoSDIErrorChecks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает dev.IsSupported(kDeviceCanDoSDIErrorChecks)
```

<a id="sym-428353"></a>

## DeviceCapabilities::CanDoSDVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 92 · function

```
bool DeviceCapabilities::CanDoSDVideo(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoSDVideo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает dev.IsSupported(kDeviceCanDoSDVideo)
```

<a id="sym-428354"></a>

## DeviceCapabilities::CanDoStackedAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 93 · function

```
bool DeviceCapabilities::CanDoStackedAudio(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoStackedAudio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает dev.IsSupported(kDeviceCanDoStackedAudio)
```

<a id="sym-428355"></a>

## DeviceCapabilities::CanDoStereoIn

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 94 · function

```
bool DeviceCapabilities::CanDoStereoIn(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoStereoIn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает dev.IsSupported(kDeviceCanDoStereoIn)
```

<a id="sym-428356"></a>

## DeviceCapabilities::CanDoStereoOut

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 95 · function

```
bool DeviceCapabilities::CanDoStereoOut(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoStereoOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает dev.IsSupported(kDeviceCanDoStereoOut)
```

<a id="sym-428357"></a>

## DeviceCapabilities::CanDoStreamingDMA

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 96 · function

```
bool DeviceCapabilities::CanDoStreamingDMA(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoStreamingDMA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает dev.IsSupported(kDeviceCanDoStreamingDMA)
```

<a id="sym-428358"></a>

## DeviceCapabilities::CanDoThunderbolt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 97 · function

```
bool DeviceCapabilities::CanDoThunderbolt(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoThunderbolt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает dev.IsSupported(kDeviceCanDoThunderbolt)
```

<a id="sym-428359"></a>

## DeviceCapabilities::CanDoVideoProcessing

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 98 · function

```
bool DeviceCapabilities::CanDoVideoProcessing(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoVideoProcessing. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает dev.IsSupported(kDeviceCanDoVideoProcessing)
```

<a id="sym-428360"></a>

## DeviceCapabilities::CanDoVITC2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 99 · function

```
bool DeviceCapabilities::CanDoVITC2(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoVITC2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает dev.IsSupported(kDeviceCanDoVITC2)
```

<a id="sym-428361"></a>

## DeviceCapabilities::CanDoWarmBootFPGA

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 100 · function

```
bool DeviceCapabilities::CanDoWarmBootFPGA(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanDoWarmBootFPGA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает dev.IsSupported(kDeviceCanDoWarmBootFPGA)
```

<a id="sym-428362"></a>

## DeviceCapabilities::CanMeasureTemperature

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 101 · function

```
bool DeviceCapabilities::CanMeasureTemperature(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanMeasureTemperature. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает dev.IsSupported(kDeviceCanMeasureTemperature)
```

<a id="sym-428363"></a>

## DeviceCapabilities::CanReportFailSafeLoaded

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 102 · function

```
bool DeviceCapabilities::CanReportFailSafeLoaded(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanReportFailSafeLoaded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает dev.IsSupported(kDeviceCanReportFailSafeLoaded)
```

<a id="sym-428364"></a>

## DeviceCapabilities::CanReportFrameSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 103 · function

```
bool DeviceCapabilities::CanReportFrameSize(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanReportFrameSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает dev.IsSupported(kDeviceCanReportFrameSize)
```

<a id="sym-428365"></a>

## DeviceCapabilities::CanReportRunningFirmwareDate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 104 · function

```
bool DeviceCapabilities::CanReportRunningFirmwareDate(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanReportRunningFirmwareDate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает dev.IsSupported(kDeviceCanReportRunningFirmwareDate)
```

<a id="sym-428366"></a>

## DeviceCapabilities::CanThermostat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 105 · function

```
bool DeviceCapabilities::CanThermostat(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceCanThermostat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает dev.IsSupported(kDeviceCanThermostat)
```

<a id="sym-428367"></a>

## DeviceCapabilities::HasAudioMonitorRCAJacks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 106 · function

```
bool DeviceCapabilities::HasAudioMonitorRCAJacks(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasAudioMonitorRCAJacks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает dev.IsSupported(kDeviceHasAudioMonitorRCAJacks)
```

<a id="sym-428368"></a>

## DeviceCapabilities::HasBiDirectionalAnalogAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 107 · function

```
bool DeviceCapabilities::HasBiDirectionalAnalogAudio(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasBiDirectionalAnalogAudio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает dev.IsSupported(kDeviceHasBiDirectionalAnalogAudio)
```

<a id="sym-428369"></a>

## DeviceCapabilities::HasBiDirectionalSDI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 108 · function

```
bool DeviceCapabilities::HasBiDirectionalSDI(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasBiDirectionalSDI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает dev.IsSupported(kDeviceHasBiDirectionalSDI)
```

<a id="sym-428370"></a>

## DeviceCapabilities::HasBreakoutBoard

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 109 · function

```
bool DeviceCapabilities::HasBreakoutBoard(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasBreakoutBoard. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает dev.IsSupported(kDeviceHasBreakoutBoard)
```

<a id="sym-428371"></a>

## DeviceCapabilities::HasColorSpaceConverterOnChannel2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 110 · function

```
bool DeviceCapabilities::HasColorSpaceConverterOnChannel2(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasColorSpaceConverterOnChannel2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает dev.IsSupported(kDeviceHasColorSpaceConverterOnChannel2)
```

<a id="sym-428372"></a>

## DeviceCapabilities::HasCrosspointConnectROM

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 111 · function

```
bool DeviceCapabilities::HasCrosspointConnectROM(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasXptConnectROM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает dev.IsSupported(kDeviceHasXptConnectROM)
```

<a id="sym-428373"></a>

## DeviceCapabilities::HasGenlockv2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 112 · function

```
bool DeviceCapabilities::HasGenlockv2(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasGenlockv2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает dev.IsSupported(kDeviceHasGenlockv2)
```

<a id="sym-428374"></a>

## DeviceCapabilities::HasGenlockv3

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 113 · function

```
bool DeviceCapabilities::HasGenlockv3(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasGenlockv3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает dev.IsSupported(kDeviceHasGenlockv3)
```

<a id="sym-428375"></a>

## DeviceCapabilities::HasHeadphoneJack

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 114 · function

```
bool DeviceCapabilities::HasHeadphoneJack(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasHeadphoneJack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает dev.IsSupported(kDeviceHasHeadphoneJack)
```

<a id="sym-428376"></a>

## DeviceCapabilities::HasHEVCM30

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 115 · function

```
bool DeviceCapabilities::HasHEVCM30(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasHEVCM30. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает dev.IsSupported(kDeviceHasHEVCM30)
```

<a id="sym-428377"></a>

## DeviceCapabilities::HasHEVCM31

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 116 · function

```
bool DeviceCapabilities::HasHEVCM31(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasHEVCM31. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает dev.IsSupported(kDeviceHasHEVCM31)
```

<a id="sym-428378"></a>

## DeviceCapabilities::HasIDSwitch

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 117 · function

```
bool DeviceCapabilities::HasIDSwitch(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasIDSwitch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает dev.IsSupported(kDeviceHasIDSwitch)
```

<a id="sym-428379"></a>

## DeviceCapabilities::HasLEDAudioMeters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 118 · function

```
bool DeviceCapabilities::HasLEDAudioMeters(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasLEDAudioMeters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает dev.IsSupported(kDeviceHasLEDAudioMeters)
```

<a id="sym-428380"></a>

## DeviceCapabilities::HasMicInput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 119 · function

```
bool DeviceCapabilities::HasMicInput(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasMicrophoneInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает dev.IsSupported(kDeviceHasMicrophoneInput)
```

<a id="sym-428381"></a>

## DeviceCapabilities::HasNTV4FrameStores

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 120 · function

```
bool DeviceCapabilities::HasNTV4FrameStores(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasNTV4FrameStores. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает dev.IsSupported(kDeviceHasNTV4FrameStores)
```

<a id="sym-428382"></a>

## DeviceCapabilities::HasNWL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 121 · function

```
bool DeviceCapabilities::HasNWL(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasNWL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает dev.IsSupported(kDeviceHasNWL)
```

<a id="sym-428383"></a>

## DeviceCapabilities::HasPCIeGen2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 122 · function

```
bool DeviceCapabilities::HasPCIeGen2(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasPCIeGen2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает dev.IsSupported(kDeviceHasPCIeGen2)
```

<a id="sym-428384"></a>

## DeviceCapabilities::HasPWMFanControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 123 · function

```
bool DeviceCapabilities::HasPWMFanControl(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasPWMFanControl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает dev.IsSupported(kDeviceHasPWMFanControl)
```

<a id="sym-428385"></a>

## DeviceCapabilities::HasRetailSupport

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 124 · function

```
bool DeviceCapabilities::HasRetailSupport(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasRetailSupport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает dev.IsSupported(kDeviceHasRetailSupport)
```

<a id="sym-428386"></a>

## DeviceCapabilities::HasRotaryEncoder

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 125 · function

```
bool DeviceCapabilities::HasRotaryEncoder(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasRotaryEncoder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает dev.IsSupported(kDeviceHasRotaryEncoder)
```

<a id="sym-428387"></a>

## DeviceCapabilities::HasSDIRelays

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 126 · function

```
bool DeviceCapabilities::HasSDIRelays(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasSDIRelays. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает dev.IsSupported(kDeviceHasSDIRelays)
```

<a id="sym-428388"></a>

## DeviceCapabilities::HasSPIFlash

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 127 · function

```
bool DeviceCapabilities::HasSPIFlash(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasSPIFlash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает dev.IsSupported(kDeviceHasSPIFlash)
```

<a id="sym-428389"></a>

## DeviceCapabilities::HasSPIFlashSerial

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 128 · function

```
bool DeviceCapabilities::HasSPIFlashSerial(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasSPIFlashSerial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает dev.IsSupported(kDeviceHasSPIFlashSerial)
```

<a id="sym-428390"></a>

## DeviceCapabilities::HasSPIv2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 129 · function

```
bool DeviceCapabilities::HasSPIv2(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasSPIv2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает dev.IsSupported(kDeviceHasSPIv2)
```

<a id="sym-428391"></a>

## DeviceCapabilities::HasSPIv3

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 130 · function

```
bool DeviceCapabilities::HasSPIv3(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasSPIv3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает dev.IsSupported(kDeviceHasSPIv3)
```

<a id="sym-428392"></a>

## DeviceCapabilities::HasSPIv4

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 131 · function

```
bool DeviceCapabilities::HasSPIv4(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasSPIv4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает dev.IsSupported(kDeviceHasSPIv4)
```

<a id="sym-428393"></a>

## DeviceCapabilities::HasSPIv5

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 132 · function

```
bool DeviceCapabilities::HasSPIv5(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasSPIv5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает dev.IsSupported(kDeviceHasSPIv5)
```

<a id="sym-428394"></a>

## DeviceCapabilities::HasXilinxDMA

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 133 · function

```
bool DeviceCapabilities::HasXilinxDMA(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasXilinxDMA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает dev.IsSupported(kDeviceHasXilinxDMA)
```

<a id="sym-428395"></a>

## DeviceCapabilities::Is64Bit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 134 · function

```
bool DeviceCapabilities::Is64Bit(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceIs64Bit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает dev.IsSupported(kDeviceIs64Bit)
```

<a id="sym-428396"></a>

## DeviceCapabilities::IsDirectAddressable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 135 · function

```
bool DeviceCapabilities::IsDirectAddressable(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceIsDirectAddressable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает dev.IsSupported(kDeviceIsDirectAddressable)
```

<a id="sym-428397"></a>

## DeviceCapabilities::IsDNxIV

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 136 · function

```
bool DeviceCapabilities::IsDNxIV(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceHasMicrophoneInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает dev.IsSupported(kDeviceHasMicrophoneInput)
```

<a id="sym-428398"></a>

## DeviceCapabilities::IsExternalToHost

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 137 · function

```
bool DeviceCapabilities::IsExternalToHost(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceIsExternalToHost. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает dev.IsSupported(kDeviceIsExternalToHost)
```

<a id="sym-428399"></a>

## DeviceCapabilities::IsLocalPhysical

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 138 · function

```
bool DeviceCapabilities::IsLocalPhysical(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceIsLocalPhysical. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает dev.IsSupported(kDeviceIsLocalPhysical)
```

<a id="sym-428400"></a>

## DeviceCapabilities::IsSupported

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 139 · function

```
bool DeviceCapabilities::IsSupported(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceIsSupported. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает dev.IsSupported(kDeviceIsSupported)
```

<a id="sym-428401"></a>

## DeviceCapabilities::NeedsRoutingSetup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 140 · function

```
bool DeviceCapabilities::NeedsRoutingSetup(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceNeedsRoutingSetup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает dev.IsSupported(kDeviceNeedsRoutingSetup)
```

<a id="sym-428402"></a>

## DeviceCapabilities::SoftwareCanChangeFrameBufferSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 141 · function

```
bool DeviceCapabilities::SoftwareCanChangeFrameBufferSize(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceSoftwareCanChangeFrameBufferSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает dev.IsSupported(kDeviceSoftwareCanChangeFrameBufferSize)
```

<a id="sym-428403"></a>

## DeviceCapabilities::ROMHasBankSelect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 142 · function

```
bool DeviceCapabilities::ROMHasBankSelect(void)
```

Возвращает результат dev.IsSupported с аргументами kDeviceROMHasBankSelect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает dev.IsSupported(kDeviceROMHasBankSelect)
```

<a id="sym-428404"></a>

## DeviceCapabilities::GetActiveMemorySize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 144 · function

```
ULWord DeviceCapabilities::GetActiveMemorySize(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetActiveMemorySize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает dev.GetNumSupported(kDeviceGetActiveMemorySize)
```

<a id="sym-428405"></a>

## DeviceCapabilities::GetDACVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 145 · function

```
UWord DeviceCapabilities::GetDACVersion(void)
```

AST · строки 145–145

```
145 Возвращает UWord(dev.GetNumSupported(kDeviceGetDACVersion))
```

<a id="sym-428406"></a>

## DeviceCapabilities::GetDownConverterDelay

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 146 · function

```
UWord DeviceCapabilities::GetDownConverterDelay(void)
```

AST · строки 146–146

```
146 Возвращает UWord(dev.GetNumSupported(kDeviceGetDownConverterDelay))
```

<a id="sym-428407"></a>

## DeviceCapabilities::GetHDMIVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 147 · function

```
ULWord DeviceCapabilities::GetHDMIVersion(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetHDMIVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает dev.GetNumSupported(kDeviceGetHDMIVersion)
```

<a id="sym-428408"></a>

## DeviceCapabilities::GetLUTVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 148 · function

```
ULWord DeviceCapabilities::GetLUTVersion(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetLUTVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает dev.GetNumSupported(kDeviceGetLUTVersion)
```

<a id="sym-428409"></a>

## DeviceCapabilities::GetSPIFlashVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 149 · function

```
ULWord DeviceCapabilities::GetSPIFlashVersion(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetSPIFlashVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает dev.GetNumSupported(kDeviceGetSPIFlashVersion)
```

<a id="sym-428410"></a>

## DeviceCapabilities::GetMaxAudioChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 150 · function

```
UWord DeviceCapabilities::GetMaxAudioChannels(void)
```

AST · строки 150–150

```
150 Возвращает UWord(dev.GetNumSupported(kDeviceGetMaxAudioChannels))
```

<a id="sym-428411"></a>

## DeviceCapabilities::GetMaxRegisterNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 151 · function

```
ULWord DeviceCapabilities::GetMaxRegisterNumber(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetMaxRegisterNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает dev.GetNumSupported(kDeviceGetMaxRegisterNumber)
```

<a id="sym-428412"></a>

## DeviceCapabilities::GetMaxTransferCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 152 · function

```
ULWord DeviceCapabilities::GetMaxTransferCount(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetMaxTransferCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает dev.GetNumSupported(kDeviceGetMaxTransferCount)
```

<a id="sym-428413"></a>

## DeviceCapabilities::GetNum2022ChannelsSFP1

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 153 · function

```
UWord DeviceCapabilities::GetNum2022ChannelsSFP1(void)
```

AST · строки 153–153

```
153 Возвращает UWord(dev.GetNumSupported(kDeviceGetNum2022ChannelsSFP1))
```

<a id="sym-428414"></a>

## DeviceCapabilities::GetNum2022ChannelsSFP2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 154 · function

```
UWord DeviceCapabilities::GetNum2022ChannelsSFP2(void)
```

AST · строки 154–154

```
154 Возвращает UWord(dev.GetNumSupported(kDeviceGetNum2022ChannelsSFP2))
```

<a id="sym-428415"></a>

## DeviceCapabilities::GetNum4kQuarterSizeConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 155 · function

```
UWord DeviceCapabilities::GetNum4kQuarterSizeConverters(void)
```

AST · строки 155–155

```
155 Возвращает UWord(dev.GetNumSupported(kDeviceGetNum4kQuarterSizeConverters))
```

<a id="sym-428416"></a>

## DeviceCapabilities::GetNumAESAudioInputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 156 · function

```
UWord DeviceCapabilities::GetNumAESAudioInputChannels(void)
```

AST · строки 156–156

```
156 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumAESAudioInputChannels))
```

<a id="sym-428417"></a>

## DeviceCapabilities::GetNumAESAudioOutputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 157 · function

```
UWord DeviceCapabilities::GetNumAESAudioOutputChannels(void)
```

AST · строки 157–157

```
157 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumAESAudioOutputChannels))
```

<a id="sym-428418"></a>

## DeviceCapabilities::GetNumAnalogAudioInputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 158 · function

```
UWord DeviceCapabilities::GetNumAnalogAudioInputChannels(void)
```

AST · строки 158–158

```
158 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumAnalogAudioInputChannels))
```

<a id="sym-428419"></a>

## DeviceCapabilities::GetNumAnalogAudioOutputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 159 · function

```
UWord DeviceCapabilities::GetNumAnalogAudioOutputChannels(void)
```

AST · строки 159–159

```
159 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumAnalogAudioOutputChannels))
```

<a id="sym-428420"></a>

## DeviceCapabilities::GetNumAnalogVideoInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 160 · function

```
UWord DeviceCapabilities::GetNumAnalogVideoInputs(void)
```

AST · строки 160–160

```
160 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumAnalogVideoInputs))
```

<a id="sym-428421"></a>

## DeviceCapabilities::GetNumAnalogVideoOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 161 · function

```
UWord DeviceCapabilities::GetNumAnalogVideoOutputs(void)
```

AST · строки 161–161

```
161 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumAnalogVideoOutputs))
```

<a id="sym-428422"></a>

## DeviceCapabilities::GetNumAudioSystems

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 162 · function

```
UWord DeviceCapabilities::GetNumAudioSystems(void)
```

AST · строки 162–162

```
162 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumAudioSystems))
```

<a id="sym-428423"></a>

## DeviceCapabilities::GetNumCrossConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 163 · function

```
UWord DeviceCapabilities::GetNumCrossConverters(void)
```

AST · строки 163–163

```
163 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumCrossConverters))
```

<a id="sym-428424"></a>

## DeviceCapabilities::GetNumCSCs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 164 · function

```
UWord DeviceCapabilities::GetNumCSCs(void)
```

AST · строки 164–164

```
164 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumCSCs))
```

<a id="sym-428425"></a>

## DeviceCapabilities::GetNumDMAEngines

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 165 · function

```
ULWord DeviceCapabilities::GetNumDMAEngines(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetNumDMAEngines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает dev.GetNumSupported(kDeviceGetNumDMAEngines)
```

<a id="sym-428426"></a>

## DeviceCapabilities::GetNumDownConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 166 · function

```
UWord DeviceCapabilities::GetNumDownConverters(void)
```

AST · строки 166–166

```
166 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumDownConverters))
```

<a id="sym-428427"></a>

## DeviceCapabilities::GetNumEmbeddedAudioInputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 167 · function

```
UWord DeviceCapabilities::GetNumEmbeddedAudioInputChannels(void)
```

AST · строки 167–167

```
167 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumEmbeddedAudioInputChannels))
```

<a id="sym-428428"></a>

## DeviceCapabilities::GetNumEmbeddedAudioOutputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 168 · function

```
UWord DeviceCapabilities::GetNumEmbeddedAudioOutputChannels(void)
```

AST · строки 168–168

```
168 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumEmbeddedAudioOutputChannels))
```

<a id="sym-428429"></a>

## DeviceCapabilities::GetNumFrameStores

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 169 · function

```
UWord DeviceCapabilities::GetNumFrameStores(void)
```

AST · строки 169–169

```
169 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumFrameStores))
```

<a id="sym-428430"></a>

## DeviceCapabilities::GetNumFrameSyncs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 170 · function

```
UWord DeviceCapabilities::GetNumFrameSyncs(void)
```

AST · строки 170–170

```
170 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumFrameSyncs))
```

<a id="sym-428431"></a>

## DeviceCapabilities::GetNumHDMIAudioInputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 171 · function

```
UWord DeviceCapabilities::GetNumHDMIAudioInputChannels(void)
```

AST · строки 171–171

```
171 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumHDMIAudioInputChannels))
```

<a id="sym-428432"></a>

## DeviceCapabilities::GetNumHDMIAudioOutputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 172 · function

```
UWord DeviceCapabilities::GetNumHDMIAudioOutputChannels(void)
```

AST · строки 172–172

```
172 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumHDMIAudioOutputChannels))
```

<a id="sym-428433"></a>

## DeviceCapabilities::GetNumHDMIVideoInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 173 · function

```
UWord DeviceCapabilities::GetNumHDMIVideoInputs(void)
```

AST · строки 173–173

```
173 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumHDMIVideoInputs))
```

<a id="sym-428434"></a>

## DeviceCapabilities::GetNumHDMIVideoOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 174 · function

```
UWord DeviceCapabilities::GetNumHDMIVideoOutputs(void)
```

AST · строки 174–174

```
174 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumHDMIVideoOutputs))
```

<a id="sym-428435"></a>

## DeviceCapabilities::GetNumInputConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 175 · function

```
UWord DeviceCapabilities::GetNumInputConverters(void)
```

AST · строки 175–175

```
175 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumInputConverters))
```

<a id="sym-428436"></a>

## DeviceCapabilities::GetNumLTCInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 176 · function

```
UWord DeviceCapabilities::GetNumLTCInputs(void)
```

AST · строки 176–176

```
176 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumLTCInputs))
```

<a id="sym-428437"></a>

## DeviceCapabilities::GetNumLTCOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 177 · function

```
UWord DeviceCapabilities::GetNumLTCOutputs(void)
```

AST · строки 177–177

```
177 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumLTCOutputs))
```

<a id="sym-428438"></a>

## DeviceCapabilities::GetNumLUTBanks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 178 · function

```
UWord DeviceCapabilities::GetNumLUTBanks(void)
```

AST · строки 178–178

```
178 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumLUTBanks))
```

<a id="sym-428439"></a>

## DeviceCapabilities::GetNumLUTs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 179 · function

```
UWord DeviceCapabilities::GetNumLUTs(void)
```

AST · строки 179–179

```
179 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumLUTs))
```

<a id="sym-428440"></a>

## DeviceCapabilities::GetNumMicInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 180 · function

```
UWord DeviceCapabilities::GetNumMicInputs(void)
```

AST · строки 180–180

```
180 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumMicInputs))
```

<a id="sym-428441"></a>

## DeviceCapabilities::GetNumMixers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 181 · function

```
UWord DeviceCapabilities::GetNumMixers(void)
```

AST · строки 181–181

```
181 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumMixers))
```

<a id="sym-428442"></a>

## DeviceCapabilities::GetNumOutputConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 182 · function

```
UWord DeviceCapabilities::GetNumOutputConverters(void)
```

AST · строки 182–182

```
182 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumOutputConverters))
```

<a id="sym-428443"></a>

## DeviceCapabilities::GetNumReferenceVideoInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 183 · function

```
UWord DeviceCapabilities::GetNumReferenceVideoInputs(void)
```

AST · строки 183–183

```
183 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumReferenceVideoInputs))
```

<a id="sym-428444"></a>

## DeviceCapabilities::GetNumSerialPorts

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 184 · function

```
UWord DeviceCapabilities::GetNumSerialPorts(void)
```

AST · строки 184–184

```
184 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumSerialPorts))
```

<a id="sym-428445"></a>

## DeviceCapabilities::GetNumTSIMuxers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 185 · function

```
UWord DeviceCapabilities::GetNumTSIMuxers(void)
```

AST · строки 185–185

```
185 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumTSIMuxers))
```

<a id="sym-428446"></a>

## DeviceCapabilities::GetNumUpConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 186 · function

```
UWord DeviceCapabilities::GetNumUpConverters(void)
```

AST · строки 186–186

```
186 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumUpConverters))
```

<a id="sym-428447"></a>

## DeviceCapabilities::GetNumVideoChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 187 · function

```
ULWord DeviceCapabilities::GetNumVideoChannels(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetNumVideoChannels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает dev.GetNumSupported(kDeviceGetNumVideoChannels)
```

<a id="sym-428448"></a>

## DeviceCapabilities::GetNumVideoInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 188 · function

```
UWord DeviceCapabilities::GetNumVideoInputs(void)
```

AST · строки 188–188

```
188 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumVideoInputs))
```

<a id="sym-428449"></a>

## DeviceCapabilities::GetNumVideoOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 189 · function

```
UWord DeviceCapabilities::GetNumVideoOutputs(void)
```

AST · строки 189–189

```
189 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumVideoOutputs))
```

<a id="sym-428450"></a>

## DeviceCapabilities::GetPingLED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 190 · function

```
ULWord DeviceCapabilities::GetPingLED(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetPingLED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает dev.GetNumSupported(kDeviceGetPingLED)
```

<a id="sym-428451"></a>

## DeviceCapabilities::GetTotalNumAudioSystems

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 191 · function

```
UWord DeviceCapabilities::GetTotalNumAudioSystems(void)
```

AST · строки 191–191

```
191 Возвращает UWord(dev.GetNumSupported(kDeviceGetTotalNumAudioSystems))
```

<a id="sym-428452"></a>

## DeviceCapabilities::GetNumBufferedAudioSystems

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 192 · function

```
UWord DeviceCapabilities::GetNumBufferedAudioSystems(void)
```

AST · строки 192–192

```
192 Возвращает UWord(dev.GetNumSupported(kDeviceGetNumBufferedAudioSystems))
```

<a id="sym-428453"></a>

## DeviceCapabilities::GetUFCVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 193 · function

```
ULWord DeviceCapabilities::GetUFCVersion(void)
```

Возвращает результат dev.GetNumSupported с аргументами kDeviceGetUFCVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает dev.GetNumSupported(kDeviceGetUFCVersion)
```

<a id="sym-428454"></a>

## DeviceCapabilities::CanDoChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 199 · function

```
bool DeviceCapabilities::CanDoChannel(const NTV2Channel inChannel)
```

AST · строки 199–202

```
200 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_Channel));
201 Возвращает itms.find(ULWord(inChannel)) != itms.end()
```

<a id="sym-428455"></a>

## DeviceCapabilities::CanDoConversionMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 208 · function

```
bool DeviceCapabilities::CanDoConversionMode(const NTV2ConversionMode inMode)
```

AST · строки 208–211

```
209 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_ConversionMode));
210 Возвращает itms.find(ULWord(inMode)) != itms.end()
```

<a id="sym-428456"></a>

## DeviceCapabilities::CanDoDSKMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 217 · function

```
bool DeviceCapabilities::CanDoDSKMode(const NTV2DSKMode inMode)
```

AST · строки 217–220

```
218 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_DSKMode));
219 Возвращает itms.find(ULWord(inMode)) != itms.end()
```

<a id="sym-428457"></a>

## DeviceCapabilities::CanDoFrameBufferFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 226 · function

```
bool DeviceCapabilities::CanDoFrameBufferFormat(const NTV2PixelFormat inPF)
```

AST · строки 226–229

```
227 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_PixelFormat));
228 Возвращает itms.find(ULWord(inPF)) != itms.end()
```

<a id="sym-428458"></a>

## DeviceCapabilities::CanDoPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 230 · function

```
bool DeviceCapabilities::CanDoPixelFormat(const NTV2PixelFormat inPF)
```

Возвращает результат CanDoFrameBufferFormat с аргументами inPF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает CanDoFrameBufferFormat(inPF)
```

<a id="sym-428459"></a>

## DeviceCapabilities::CanDoInputSource

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 236 · function

```
bool DeviceCapabilities::CanDoInputSource(const NTV2InputSource inSrc)
```

AST · строки 236–239

```
237 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_InputSource));
238 Возвращает itms.find(ULWord(inSrc)) != itms.end()
```

<a id="sym-428460"></a>

## DeviceCapabilities::CanDoOutputDestination

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 245 · function

```
bool DeviceCapabilities::CanDoOutputDestination(const NTV2OutputDestination inDest)
```

AST · строки 245–248

```
246 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_OutputDest));
247 Возвращает itms.find(ULWord(inDest)) != itms.end()
```

<a id="sym-428461"></a>

## DeviceCapabilities::CanDoVideoFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 254 · function

```
bool DeviceCapabilities::CanDoVideoFormat(const NTV2VideoFormat inVF)
```

AST · строки 254–257

```
255 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_VideoFormat));
256 Возвращает itms.find(ULWord(inVF)) != itms.end()
```

<a id="sym-428462"></a>

## DeviceCapabilities::CanDoWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 263 · function

```
bool DeviceCapabilities::CanDoWidget(const NTV2WidgetID inWgtID)
```

AST · строки 263–266

```
264 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_WidgetID));
265 Возвращает itms.find(ULWord(inWgtID)) != itms.end()
```

<a id="sym-428463"></a>

## DeviceCapabilities::CanDoWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 273 · prototype

```
bool DeviceCapabilities::CanDoWidget(const NTV2WidgetType inWgtType,const UWord index0)
```

Комментарий исходника

```
@param[in]	inWgtType	Specifies the NTV2WidgetType.
@param[in]	index0		Specifies the widget of interest as a zero-based index.
@returns	True if the device firmware implements the given widget; otherwise false.
```

<a id="sym-428464"></a>

## DeviceCapabilities::PixelFormats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 278 · function

```
NTV2PixelFormats DeviceCapabilities::PixelFormats(void)
```

AST · строки 278–284

```
279 Объявляет — NTV2PixelFormats result;
280 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_PixelFormat));
281 Цикл — for (ULWordSetConstIter it(itms.begin()); it != itms.end(); ++it)
282   Вызывает result.insert(NTV2PixelFormat(*it))
283 Возвращает result
```

<a id="sym-428465"></a>

## DeviceCapabilities::VideoFormats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 289 · function

```
NTV2VideoFormatSet DeviceCapabilities::VideoFormats(void)
```

AST · строки 289–295

```
290 Объявляет — NTV2VideoFormatSet result;
291 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_VideoFormat));
292 Цикл — for (ULWordSetConstIter it(itms.begin()); it != itms.end(); ++it)
293   Вызывает result.insert(NTV2VideoFormat(*it))
294 Возвращает result
```

<a id="sym-428466"></a>

## DeviceCapabilities::InputTCIndexes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 300 · function

```
NTV2TCIndexes DeviceCapabilities::InputTCIndexes(void)
```

AST · строки 300–306

```
301 Объявляет — NTV2TCIndexes result;
302 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_InputTCIndex));
303 Цикл — for (ULWordSetConstIter it(itms.begin()); it != itms.end(); ++it)
304   Вызывает result.insert(NTV2TCIndex(*it))
305 Возвращает result
```

<a id="sym-428467"></a>

## DeviceCapabilities::OutputTCIndexes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 311 · function

```
NTV2TCIndexes DeviceCapabilities::OutputTCIndexes(void)
```

AST · строки 311–317

```
312 Объявляет — NTV2TCIndexes result;
313 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_OutputTCIndex));
314 Цикл — for (ULWordSetConstIter it(itms.begin()); it != itms.end(); ++it)
315   Вызывает result.insert(NTV2TCIndex(*it))
316 Возвращает result
```

<a id="sym-428468"></a>

## DeviceCapabilities::CanDoInputTCIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 323 · function

```
bool DeviceCapabilities::CanDoInputTCIndex(const NTV2TCIndex inTCNdx)
```

AST · строки 323–326

```
324 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_InputTCIndex));
325 Возвращает itms.find(ULWord(inTCNdx)) != itms.end()
```

<a id="sym-428469"></a>

## DeviceCapabilities::CanDoOutputTCIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicecapabilities.h, строка 332 · function

```
bool DeviceCapabilities::CanDoOutputTCIndex(const NTV2TCIndex inTCNdx)
```

AST · строки 332–335

```
333 Объявляет — const ULWordSet itms (dev.GetSupportedItems(kNTV2EnumsID_OutputTCIndex));
334 Возвращает itms.find(ULWord(inTCNdx)) != itms.end()
```

<a id="sym-428470"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 273 · prototype

```
AJAExport NTV2_DEPRECATED_f(bool NTV2DeviceCanDoAudioOut (const NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428471"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 274 · prototype

```
AJAExport NTV2_DEPRECATED_f(bool NTV2DeviceCanDoAudioIn (const NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428472"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 275 · prototype

```
AJAExport NTV2_DEPRECATED_f(bool NTV2DeviceCanDo292Out (NTV2DeviceID id,UWord ndx))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428473"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 276 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(bool NTV2DeviceCanDo3GOut (NTV2DeviceID id,UWord ndx))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428474"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 277 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(bool NTV2DeviceCanDo12GOut (NTV2DeviceID id,UWord ndx))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428475"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 278 · prototype

```
AJAExport NTV2_DEPRECATED_f(bool NTV2DeviceCanDo292In (NTV2DeviceID id,UWord ndx))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428476"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 279 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(bool NTV2DeviceCanDo3GIn (NTV2DeviceID id,UWord ndx))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428477"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 280 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(bool NTV2DeviceCanDo12GIn (NTV2DeviceID id,UWord ndx))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428478"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 281 · prototype

```
AJAExport NTV2_DEPRECATED_f(bool NTV2DeviceCanDoLTCEmbeddedN (NTV2DeviceID id,UWord ndx))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428479"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 282 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(bool NTV2DeviceCanDoOutputDestination (const NTV2DeviceID id,const NTV2OutputDest od))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428480"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 283 · prototype

```
AJAExport NTV2_DEPRECATED_f(bool NTV2DeviceCanDoColorCorrection (const NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428481"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 284 · prototype

```
AJAExport NTV2_DEPRECATED_f(bool NTV2DeviceCanDoProgrammableCSC (const NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428482"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 285 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(UWord Get8MBFrameSizeFactor (const NTV2FrameGeometry inFG,const NTV2FrameBufferFormat inFBF))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428483"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 288 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(ULWord NTV2DeviceGetFrameBufferSize (NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428484"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 289 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(ULWord NTV2DeviceGetNumberFrameBuffers (NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428485"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 290 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(ULWord NTV2DeviceGetAudioFrameBuffer (NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428486"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 291 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(ULWord NTV2DeviceGetAudioFrameBuffer2 (NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428487"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 293 · prototype

```
AJAExport NTV2_DEPRECATED_f(ULWord NTV2DeviceGetFrameBufferSize_Ex (NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428488"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 294 · prototype

```
AJAExport NTV2_DEPRECATED_f(ULWord NTV2DeviceGetNumberFrameBuffers_Ex (NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428489"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 295 · prototype

```
AJAExport NTV2_DEPRECATED_f(ULWord NTV2DeviceGetAudioFrameBuffer_Ex (NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428490"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 296 · prototype

```
AJAExport NTV2_DEPRECATED_f(ULWord NTV2DeviceGetAudioFrameBuffer2_Ex (NTV2DeviceID id))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428491"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 298 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(ULWord NTV2DeviceGetFrameBufferSize (NTV2DeviceID id,NTV2FrameGeometry fg,NTV2FrameBufferFormat fbf))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428492"></a>

## NTV2_SHOULD_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 299 · prototype

```
AJAExport NTV2_SHOULD_DEPRECATE(ULWord NTV2DeviceGetNumberFrameBuffers (NTV2DeviceID id,NTV2FrameGeometry fg,NTV2FrameBufferFormat fbf))
```

[Одноимённые определения макроса](macros.md#macro-1591)

<a id="sym-428493"></a>

## NTV2DeviceGetNumberVideoFrameBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 302 · prototype

```
AJAExport ULWord NTV2DeviceGetNumberVideoFrameBuffers(NTV2DeviceID inDeviceID,NTV2FrameGeometry inFrameGeometry,NTV2Framesize inFramesize)
```

Реализация для этой записи пока не установлена.

<a id="sym-428494"></a>

## NTV2DeviceGetAudioFrameBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 303 · prototype

```
AJAExport ULWord NTV2DeviceGetAudioFrameBuffer(NTV2DeviceID boardID,NTV2FrameGeometry frameGeometry,NTV2FrameBufferFormat frameFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-428495"></a>

## NTV2DeviceGetAudioFrameBuffer2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 304 · prototype

```
AJAExport ULWord NTV2DeviceGetAudioFrameBuffer2(NTV2DeviceID boardID,NTV2FrameGeometry frameGeometry,NTV2FrameBufferFormat frameFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-428496"></a>

## NTV2DeviceGetVideoFormatFromState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 306 · prototype

```
AJAExport bool NTV2DeviceGetVideoFormatFromState(NTV2VideoFormat * pOutValue,const NTV2FrameRate inFrameRate,const NTV2FrameGeometry inFrameGeometry,const NTV2Standard inStandard,const ULWord inIsSMPTE372Enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-428497"></a>

## NTV2DeviceGetVideoFormatFromState_Ex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 312 · prototype

```
AJAExport bool NTV2DeviceGetVideoFormatFromState_Ex(NTV2VideoFormat * pOutValue,const NTV2FrameRate inFrameRate,const NTV2FrameGeometry inFrameGeometry,const NTV2Standard inStandard,const ULWord inIsSMPTE372Enabled,const bool inIsProgressivePicture)
```

Реализация для этой записи пока не установлена.

<a id="sym-428498"></a>

## NTV2DeviceGetVideoFormatFromState_Ex2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 319 · prototype

```
AJAExport bool NTV2DeviceGetVideoFormatFromState_Ex2(NTV2VideoFormat * pOutValue,const NTV2FrameRate inFrameRate,const NTV2FrameGeometry inFrameGeometry,const NTV2Standard inStandard,const ULWord inIsSMPTE372Enabled,const bool inIsProgressivePicture,const bool inIsSquareDivision)
```

Реализация для этой записи пока не установлена.

<a id="sym-428499"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 328 · prototype

```
AJAExport NTV2_DEPRECATED_f(bool NTV2DeviceHasSPIv2 (const NTV2DeviceID inDeviceID);)
```

[Одноимённые определения макроса](macros.md#macro-1587)

Комментарий исходника

```
In SDK 17.0, these were all replaced by NTV2DeviceGetSPIFlashVersion:
```

<a id="sym-428500"></a>

## NTV2DeviceCanDoTCIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 354 · prototype

```
AJAExport bool NTV2DeviceCanDoTCIndex(const NTV2DeviceID inDeviceID,const NTV2TCIndex inTCIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-428501"></a>

## NTV2DeviceCanDoInputTCIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 355 · prototype

```
AJAExport bool NTV2DeviceCanDoInputTCIndex(const NTV2DeviceID inDeviceID,const NTV2TCIndex inTCIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-428502"></a>

## NTV2DeviceCanDoOutputTCIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 356 · prototype

```
AJAExport bool NTV2DeviceCanDoOutputTCIndex(const NTV2DeviceID inDeviceID,const NTV2TCIndex inTCIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-428503"></a>

## NTV2DeviceGetAudioMixerSystem

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 357 · prototype

```
AJAExport NTV2AudioSystem NTV2DeviceGetAudioMixerSystem(const NTV2DeviceID inDeviceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-428504"></a>

## NTV2DeviceGetHostAudioSystem

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 358 · prototype

```
AJAExport NTV2AudioSystem NTV2DeviceGetHostAudioSystem(const NTV2DeviceID inDeviceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-428505"></a>

## NTV2DeviceROMHasBankSelect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.h, строка 359 · prototype

```
AJAExport bool NTV2DeviceROMHasBankSelect(const NTV2DeviceID inDeviceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-428506"></a>

## NTV2DeviceCanChangeEmbeddedAudioClock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 24 · prototype

```
AJAExport bool NTV2DeviceCanChangeEmbeddedAudioClock(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428507"></a>

## NTV2DeviceCanChangeFrameBufferSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 30 · prototype

```
AJAExport bool NTV2DeviceCanChangeFrameBufferSize(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID does not have fixed frame buffer sizes.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428508"></a>

## NTV2DeviceCanDisableUFC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 36 · prototype

```
AJAExport bool NTV2DeviceCanDisableUFC(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has at least one UFC, and it can be disabled.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428509"></a>

## NTV2DeviceCanDo12gRouting

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 42 · prototype

```
AJAExport bool NTV2DeviceCanDo12gRouting(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports 12g routing crosspoints.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428510"></a>

## NTV2DeviceCanDo12GSDI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 48 · prototype

```
AJAExport bool NTV2DeviceCanDo12GSDI(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports 12G SDI
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428511"></a>

## NTV2DeviceCanDo2110

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 54 · prototype

```
AJAExport bool NTV2DeviceCanDo2110(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports SMPTE 2110
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428512"></a>

## NTV2DeviceCanDo25GIP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 60 · prototype

```
AJAExport bool NTV2DeviceCanDo25GIP(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports 25G IP(mutually exclusive with NTV2DeviceCanDoIP)
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428513"></a>

## NTV2DeviceCanDo2KVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 66 · prototype

```
AJAExport bool NTV2DeviceCanDo2KVideo(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID is capable of handling 2Kx1556 video.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428514"></a>

## NTV2DeviceCanDo3GLevelConversion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 72 · prototype

```
AJAExport bool NTV2DeviceCanDo3GLevelConversion(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can perform 3G level B to 3G level A conversion.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428515"></a>

## NTV2DeviceCanDo425Mux

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 78 · prototype

```
AJAExport bool NTV2DeviceCanDo425Mux(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports SMPTE 425 mux control.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428516"></a>

## NTV2DeviceCanDo4KVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 84 · prototype

```
AJAExport bool NTV2DeviceCanDo4KVideo(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can handle 4K/UHD video.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428517"></a>

## NTV2DeviceCanDo8KVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 90 · prototype

```
AJAExport bool NTV2DeviceCanDo8KVideo(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can handle 8K/UHD2 video.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428518"></a>

## NTV2DeviceCanDoAESAudioIn

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 96 · prototype

```
AJAExport bool NTV2DeviceCanDoAESAudioIn(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has at least one AES/EBU audio input.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428519"></a>

## NTV2DeviceCanDoAnalogAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 102 · prototype

```
AJAExport bool NTV2DeviceCanDoAnalogAudio(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has at least one analog audio input or output.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428520"></a>

## NTV2DeviceCanDoAnalogVideoIn

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 108 · prototype

```
AJAExport bool NTV2DeviceCanDoAnalogVideoIn(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has at least one analog video input.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428521"></a>

## NTV2DeviceCanDoAnalogVideoOut

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 114 · prototype

```
AJAExport bool NTV2DeviceCanDoAnalogVideoOut(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has at least one analog video output.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428522"></a>

## NTV2DeviceCanDoAudio192K

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 120 · prototype

```
AJAExport bool NTV2DeviceCanDoAudio192K(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if audio system(s) on the device having the given ID can be set to a 192kHz sample rate.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428523"></a>

## NTV2DeviceCanDoAudio96K

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 126 · prototype

```
AJAExport bool NTV2DeviceCanDoAudio96K(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if audio system(s) on the device having the given ID can be set to a 96kHz sample rate.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428524"></a>

## NTV2DeviceCanDoAudioDelay

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 132 · prototype

```
AJAExport bool NTV2DeviceCanDoAudioDelay(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if audio system(s) on the device having the given ID have an adjustable delay.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428525"></a>

## NTV2DeviceCanDoAudioMixer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 138 · prototype

```
AJAExport bool NTV2DeviceCanDoAudioMixer(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports an audio mixer (firmware dependent).
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428526"></a>

## NTV2DeviceCanDoBreakoutBoard

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 144 · prototype

```
AJAExport bool NTV2DeviceCanDoBreakoutBoard(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can be connected to an AJA breakout board.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428527"></a>

## NTV2DeviceCanDoBreakoutBox

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 150 · prototype

```
AJAExport bool NTV2DeviceCanDoBreakoutBox(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can be connected to an AJA breakout box.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428528"></a>

## NTV2DeviceCanDoCapture

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 156 · prototype

```
AJAExport bool NTV2DeviceCanDoCapture(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can capture (ingest) video.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428529"></a>

## NTV2DeviceCanDoClockMonitor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 162 · prototype

```
AJAExport bool NTV2DeviceCanDoClockMonitor(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device reports genlock frequencies
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428530"></a>

## NTV2DeviceCanDoCustomAnc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 168 · prototype

```
AJAExport bool NTV2DeviceCanDoCustomAnc(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports ANC insertion/extraction.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428531"></a>

## NTV2DeviceCanDoCustomAux

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 174 · prototype

```
AJAExport bool NTV2DeviceCanDoCustomAux(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports HDMI AUX insertion/extraction.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428532"></a>

## NTV2DeviceCanDoDSKOpacity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 180 · prototype

```
AJAExport bool NTV2DeviceCanDoDSKOpacity(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has a mixer/keyer whose opacity is adjustable.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428533"></a>

## NTV2DeviceCanDoDualLink

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 186 · prototype

```
AJAExport bool NTV2DeviceCanDoDualLink(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can input/output 10-bit RGB over 2-wire SDI.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428534"></a>

## NTV2DeviceCanDoDVCProHD

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 192 · prototype

```
AJAExport bool NTV2DeviceCanDoDVCProHD(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can squeeze/stretch between 1920x1080/1280x1080 and 1280x720/960x720.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428535"></a>

## NTV2DeviceCanDoEnhancedCSC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 198 · prototype

```
AJAExport bool NTV2DeviceCanDoEnhancedCSC(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has enhanced color space converter capability.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428536"></a>

## NTV2DeviceCanDoFramePulseSelect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 204 · prototype

```
AJAExport bool NTV2DeviceCanDoFramePulseSelect(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports frame pulse source independent of reference source
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428537"></a>

## NTV2DeviceCanDoFrameStore1Display

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 209 · prototype

```
AJAExport bool NTV2DeviceCanDoFrameStore1Display(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428538"></a>

## NTV2DeviceCanDoGPIO

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 215 · prototype

```
AJAExport bool NTV2DeviceCanDoGPIO(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports GPIO.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428539"></a>

## NTV2DeviceCanDoHDMIHDROut

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 221 · prototype

```
AJAExport bool NTV2DeviceCanDoHDMIHDROut(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports HDMI HDR output.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428540"></a>

## NTV2DeviceCanDoHDMIMultiView

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 227 · prototype

```
AJAExport bool NTV2DeviceCanDoHDMIMultiView(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device can rasterize 4 HD signals into a single HDMI output
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428541"></a>

## NTV2DeviceCanDoHDMIOutStereo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 233 · prototype

```
AJAExport bool NTV2DeviceCanDoHDMIOutStereo(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can handle 3D-stereo video output over HDMI.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428542"></a>

## NTV2DeviceCanDoHDV

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 239 · prototype

```
AJAExport bool NTV2DeviceCanDoHDV(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can squeeze/stretch between 1920x1080 and 1440x1080.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428543"></a>

## NTV2DeviceCanDoHDVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 245 · prototype

```
AJAExport bool NTV2DeviceCanDoHDVideo(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can handle HD (High Definition) video.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428544"></a>

## NTV2DeviceCanDoHFRRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 251 · prototype

```
AJAExport bool NTV2DeviceCanDoHFRRGB(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports 1080p > 50 RGB rates
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428545"></a>

## NTV2DeviceCanDoIDSwitch

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 257 · prototype

```
AJAExport bool NTV2DeviceCanDoIDSwitch(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports mechanical switch identification.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428546"></a>

## NTV2DeviceCanDoIP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 263 · prototype

```
AJAExport bool NTV2DeviceCanDoIP(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports 10G IP(mutually exclusive with NTV2DeviceCanDo25GIP)
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428547"></a>

## NTV2DeviceCanDoIsoConvert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 268 · prototype

```
AJAExport bool NTV2DeviceCanDoIsoConvert(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428548"></a>

## NTV2DeviceCanDoJ2K

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 274 · prototype

```
AJAExport bool NTV2DeviceCanDoJ2K(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports the JPEG 2000 codec
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428549"></a>

## NTV2DeviceCanDoLTC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 280 · prototype

```
AJAExport bool NTV2DeviceCanDoLTC(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can take in LTC (Linear TimeCode) from one of its inputs.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428550"></a>

## NTV2DeviceCanDoLTCInOnRefPort

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 286 · prototype

```
AJAExport bool NTV2DeviceCanDoLTCInOnRefPort(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can read LTC (Linear TimeCode) from its reference input.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428551"></a>

## NTV2DeviceCanDoMSI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 292 · prototype

```
AJAExport bool NTV2DeviceCanDoMSI(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the DMA hardware on the device having the given ID supports MSI (Message Signaled Interrupts).
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428552"></a>

## NTV2DeviceCanDoMultiFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 298 · prototype

```
AJAExport bool NTV2DeviceCanDoMultiFormat(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can simultaneously handle different video formats on more than one SDI input or output.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428553"></a>

## NTV2DeviceCanDoMultiLinkAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 304 · prototype

```
AJAExport bool NTV2DeviceCanDoMultiLinkAudio(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports grouped audio system control
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428554"></a>

## NTV2DeviceCanDoPCMControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 310 · prototype

```
AJAExport bool NTV2DeviceCanDoPCMControl(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the audio system(s) on the device having the given ID can set the per-audio-channel-pair non-PCM (Pulse Code Modulation) bits in outgoing embedded audio.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428555"></a>

## NTV2DeviceCanDoPCMDetection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 316 · prototype

```
AJAExport bool NTV2DeviceCanDoPCMDetection(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has per-audio-channel-pair PCM detection capabilities.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428556"></a>

## NTV2DeviceCanDoPIO

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 322 · prototype

```
AJAExport bool NTV2DeviceCanDoPIO(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports Programmed I/O.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428557"></a>

## NTV2DeviceCanDoPlayback

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 328 · prototype

```
AJAExport bool NTV2DeviceCanDoPlayback(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can output (play) video.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428558"></a>

## NTV2DeviceCanDoProgrammableRS422

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 334 · prototype

```
AJAExport bool NTV2DeviceCanDoProgrammableRS422(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has at least one RS-422 serial port, and it (they) can be programmed (for baud rate, parity, etc.).
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428559"></a>

## NTV2DeviceCanDoProRes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 340 · prototype

```
AJAExport bool NTV2DeviceCanDoProRes(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can can accommodate Apple ProRes-compressed video in its frame buffers.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428560"></a>

## NTV2DeviceCanDoQREZ

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 345 · prototype

```
AJAExport bool NTV2DeviceCanDoQREZ(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428561"></a>

## NTV2DeviceCanDoQuarterExpand

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 351 · prototype

```
AJAExport bool NTV2DeviceCanDoQuarterExpand(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device supports quarter-sized frames (pixel-halving/line-halving on input, pixel-double/line-double on output).
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428562"></a>

## NTV2DeviceCanDoRateConvert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 357 · prototype

```
AJAExport bool NTV2DeviceCanDoRateConvert(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can do frame rate conversion.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428563"></a>

## NTV2DeviceCanDoRGBLevelAConversion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 363 · prototype

```
AJAExport bool NTV2DeviceCanDoRGBLevelAConversion(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can do RGB over 3G Level A.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428564"></a>

## NTV2DeviceCanDoRGBPlusAlphaOut

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 369 · prototype

```
AJAExport bool NTV2DeviceCanDoRGBPlusAlphaOut(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device with the given ID has CSCs capable of splitting the key (alpha) and YCbCr (fill) from RGB frame buffers that include alpha. Has nothing to do with RGB wire formats.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428565"></a>

## NTV2DeviceCanDoRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 375 · prototype

```
AJAExport bool NTV2DeviceCanDoRP188(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can insert and/or extract RP-188/VITC.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428566"></a>

## NTV2DeviceCanDoSDIErrorChecks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 381 · prototype

```
AJAExport bool NTV2DeviceCanDoSDIErrorChecks(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can perform SDI error checking.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428567"></a>

## NTV2DeviceCanDoSDVideo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 387 · prototype

```
AJAExport bool NTV2DeviceCanDoSDVideo(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can handle SD (Standard Definition) video.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428568"></a>

## NTV2DeviceCanDoStackedAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 393 · prototype

```
AJAExport bool NTV2DeviceCanDoStackedAudio(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID uses a 'stacked' arrangement of its audio buffers.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428569"></a>

## NTV2DeviceCanDoStereoIn

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 399 · prototype

```
AJAExport bool NTV2DeviceCanDoStereoIn(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports 3D video input over dual-stream SDI.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428570"></a>

## NTV2DeviceCanDoStereoOut

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 405 · prototype

```
AJAExport bool NTV2DeviceCanDoStereoOut(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports 3D video output over dual-stream SDI.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428571"></a>

## NTV2DeviceCanDoThunderbolt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 411 · prototype

```
AJAExport bool NTV2DeviceCanDoThunderbolt(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID connects to the host using a Thunderbolt cable.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428572"></a>

## NTV2DeviceCanDoVersalSysMon

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 417 · prototype

```
AJAExport bool NTV2DeviceCanDoVersalSysMon(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device has "Versal Adaptive SoC System Monitor"
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428573"></a>

## NTV2DeviceCanDoVideoProcessing

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 422 · prototype

```
AJAExport bool NTV2DeviceCanDoVideoProcessing(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428574"></a>

## NTV2DeviceCanDoVITC2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 428 · prototype

```
AJAExport bool NTV2DeviceCanDoVITC2(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can insert and/or extract RP-188/VITC2.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428575"></a>

## NTV2DeviceCanDoWarmBootFPGA

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 434 · prototype

```
AJAExport bool NTV2DeviceCanDoWarmBootFPGA(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device is capable of doing a warm boot rather than power cycling after firmware update.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428576"></a>

## NTV2DeviceCanMeasureTemperature

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 440 · prototype

```
AJAExport bool NTV2DeviceCanMeasureTemperature(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can measure its temperature.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428577"></a>

## NTV2DeviceCanReportFailSafeLoaded

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 446 · prototype

```
AJAExport bool NTV2DeviceCanReportFailSafeLoaded(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can report if its "fail-safe" firmware is loaded and running.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428578"></a>

## NTV2DeviceCanReportFrameSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 451 · prototype

```
AJAExport bool NTV2DeviceCanReportFrameSize(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428579"></a>

## NTV2DeviceCanReportRunningFirmwareDate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 457 · prototype

```
AJAExport bool NTV2DeviceCanReportRunningFirmwareDate(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID can report its running (and not necessarily installed) firmware date.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428580"></a>

## NTV2DeviceCanThermostat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 463 · prototype

```
AJAExport bool NTV2DeviceCanThermostat(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the fan on the device having the given ID can be thermostatically controlled.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428581"></a>

## NTV2DeviceHasAudioMonitorRCAJacks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 469 · prototype

```
AJAExport bool NTV2DeviceHasAudioMonitorRCAJacks(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has a pair of unbalanced RCA audio monitor output jacks.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428582"></a>

## NTV2DeviceHasBiDirectionalAnalogAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 475 · prototype

```
AJAExport bool NTV2DeviceHasBiDirectionalAnalogAudio(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has a bi-directional analog audio connector.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428583"></a>

## NTV2DeviceHasBiDirectionalSDI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 481 · prototype

```
AJAExport bool NTV2DeviceHasBiDirectionalSDI(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the SDI connectors on the device having the given ID are bi-directional.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428584"></a>

## NTV2DeviceHasBracketLED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 487 · prototype

```
AJAExport bool NTV2DeviceHasBracketLED(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports LEDs at IO ports
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428585"></a>

## NTV2DeviceHasHeadphoneJack

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 493 · prototype

```
AJAExport bool NTV2DeviceHasHeadphoneJack(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has a headphone jack.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428586"></a>

## NTV2DeviceHasHEVCM30

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 499 · prototype

```
AJAExport bool NTV2DeviceHasHEVCM30(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has an HEVC M30 encoder/decoder.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428587"></a>

## NTV2DeviceHasHEVCM31

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 505 · prototype

```
AJAExport bool NTV2DeviceHasHEVCM31(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has an HEVC M31 encoder.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428588"></a>

## NTV2DeviceHasLEDAudioMeters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 511 · prototype

```
AJAExport bool NTV2DeviceHasLEDAudioMeters(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has LED audio meters.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428589"></a>

## NTV2DeviceHasLPProductCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 517 · prototype

```
AJAExport bool NTV2DeviceHasLPProductCode(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device has a local proc handling the product code
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428590"></a>

## NTV2DeviceHasNTV4FrameStores

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 523 · prototype

```
AJAExport bool NTV2DeviceHasNTV4FrameStores(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device has ntv4 frame stores
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428591"></a>

## NTV2DeviceHasNWL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 529 · prototype

```
AJAExport bool NTV2DeviceHasNWL(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has NorthWest Logic DMA hardware.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428592"></a>

## NTV2DeviceHasPCIeGen2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 535 · prototype

```
AJAExport bool NTV2DeviceHasPCIeGen2(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports 2nd-generation PCIe.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428593"></a>

## NTV2DeviceHasPWMFanControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 541 · prototype

```
AJAExport bool NTV2DeviceHasPWMFanControl(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device has PWM Fan Control
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428594"></a>

## NTV2DeviceHasRetailSupport

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 547 · prototype

```
AJAExport bool NTV2DeviceHasRetailSupport(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device can be configured and controlled by the retail services and AJA Control Panel.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428595"></a>

## NTV2DeviceHasRotaryEncoder

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 553 · prototype

```
AJAExport bool NTV2DeviceHasRotaryEncoder(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports rotary encoder volume control
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428596"></a>

## NTV2DeviceHasSDIRelays

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 559 · prototype

```
AJAExport bool NTV2DeviceHasSDIRelays(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID has bypass relays on its SDI connectors.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428597"></a>

## NTV2DeviceHasSPIFlash

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 564 · prototype

```
AJAExport bool NTV2DeviceHasSPIFlash(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428598"></a>

## NTV2DeviceHasSPIFlashSerial

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 569 · prototype

```
AJAExport bool NTV2DeviceHasSPIFlashSerial(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428599"></a>

## NTV2DeviceHasXilinxDMA

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 575 · prototype

```
AJAExport bool NTV2DeviceHasXilinxDMA(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device has Xilinx DMA engine
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428600"></a>

## NTV2DeviceIs64Bit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 580 · prototype

```
AJAExport bool NTV2DeviceIs64Bit(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428601"></a>

## NTV2DeviceIsDirectAddressable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 585 · prototype

```
AJAExport bool NTV2DeviceIsDirectAddressable(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428602"></a>

## NTV2DeviceIsExternalToHost

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 591 · prototype

```
AJAExport bool NTV2DeviceIsExternalToHost(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID connects to the host with a cable.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428603"></a>

## NTV2DeviceIsSupported

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 597 · prototype

```
AJAExport bool NTV2DeviceIsSupported(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the device having the given ID is supported by this SDK.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428604"></a>

## NTV2DeviceNeedsRoutingSetup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 603 · prototype

```
AJAExport bool NTV2DeviceNeedsRoutingSetup(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		True if the routing for the device having the given ID can be queried and/or changed.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428605"></a>

## NTV2DeviceSoftwareCanChangeFrameBufferSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 608 · prototype

```
AJAExport bool NTV2DeviceSoftwareCanChangeFrameBufferSize(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428606"></a>

## NTV2DeviceGetActiveMemorySize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 614 · prototype

```
AJAExport ULWord NTV2DeviceGetActiveMemorySize(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the size, in bytes, of the device's active RAM available for video and audio.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428607"></a>

## NTV2DeviceGetDACVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 620 · prototype

```
AJAExport UWord NTV2DeviceGetDACVersion(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the version number of the DAC on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428608"></a>

## NTV2DeviceGetDownConverterDelay

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 626 · prototype

```
AJAExport UWord NTV2DeviceGetDownConverterDelay(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the down-converter delay on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428609"></a>

## NTV2DeviceGetGenlockVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 632 · prototype

```
AJAExport UWord NTV2DeviceGetGenlockVersion(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the genlock hardware/firmware version number for the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428610"></a>

## NTV2DeviceGetHDMIVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 638 · prototype

```
AJAExport ULWord NTV2DeviceGetHDMIVersion(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the version number of the HDMI input or output hardware on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428611"></a>

## NTV2DeviceGetLUTVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 644 · prototype

```
AJAExport ULWord NTV2DeviceGetLUTVersion(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the version number of the LUT(s) on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428612"></a>

## NTV2DeviceGetMaxAudioChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 650 · prototype

```
AJAExport UWord NTV2DeviceGetMaxAudioChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the maximum number of audio channels that a single audio system can support on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428613"></a>

## NTV2DeviceGetMaxRegisterNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 656 · prototype

```
AJAExport ULWord NTV2DeviceGetMaxRegisterNumber(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the highest register number for the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428614"></a>

## NTV2DeviceGetMaxTransferCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 662 · prototype

```
AJAExport ULWord NTV2DeviceGetMaxTransferCount(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the maximum number of 32-bit words that the DMA engine can move at a time on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428615"></a>

## NTV2DeviceGetNum2022ChannelsSFP1

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 668 · prototype

```
AJAExport UWord NTV2DeviceGetNum2022ChannelsSFP1(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of 2022 channels configured on SFP 1 on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428616"></a>

## NTV2DeviceGetNum2022ChannelsSFP2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 674 · prototype

```
AJAExport UWord NTV2DeviceGetNum2022ChannelsSFP2(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of 2022 channels configured on SFP 2 on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428617"></a>

## NTV2DeviceGetNum25GSFPs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 680 · prototype

```
AJAExport UWord NTV2DeviceGetNum25GSFPs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of 25G SFPs for the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428618"></a>

## NTV2DeviceGetNum4kQuarterSizeConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 686 · prototype

```
AJAExport UWord NTV2DeviceGetNum4kQuarterSizeConverters(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of quarter-size 4K/UHD down-converters on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428619"></a>

## NTV2DeviceGetNumAESAudioInputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 692 · prototype

```
AJAExport UWord NTV2DeviceGetNumAESAudioInputChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of AES/EBU audio input channels on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428620"></a>

## NTV2DeviceGetNumAESAudioOutputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 698 · prototype

```
AJAExport UWord NTV2DeviceGetNumAESAudioOutputChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of AES/EBU audio output channels on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428621"></a>

## NTV2DeviceGetNumAnalogAudioInputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 704 · prototype

```
AJAExport UWord NTV2DeviceGetNumAnalogAudioInputChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of analog audio input channels on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428622"></a>

## NTV2DeviceGetNumAnalogAudioOutputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 710 · prototype

```
AJAExport UWord NTV2DeviceGetNumAnalogAudioOutputChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of analog audio output channels on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428623"></a>

## NTV2DeviceGetNumAnalogVideoInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 716 · prototype

```
AJAExport UWord NTV2DeviceGetNumAnalogVideoInputs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of analog video inputs on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428624"></a>

## NTV2DeviceGetNumAnalogVideoOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 722 · prototype

```
AJAExport UWord NTV2DeviceGetNumAnalogVideoOutputs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of analog video outputs on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428625"></a>

## NTV2DeviceGetNumAudioSystems

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 728 · prototype

```
AJAExport UWord NTV2DeviceGetNumAudioSystems(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of independent audio systems on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428626"></a>

## NTV2DeviceGetNumCrossConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 734 · prototype

```
AJAExport UWord NTV2DeviceGetNumCrossConverters(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of cross-converters on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428627"></a>

## NTV2DeviceGetNumCSCs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 740 · prototype

```
AJAExport UWord NTV2DeviceGetNumCSCs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of colorspace converter widgets on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428628"></a>

## NTV2DeviceGetNumDMAEngines

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 746 · prototype

```
AJAExport ULWord NTV2DeviceGetNumDMAEngines(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of DMA engines on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428629"></a>

## NTV2DeviceGetNumDownConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 752 · prototype

```
AJAExport UWord NTV2DeviceGetNumDownConverters(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of down-converters on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428630"></a>

## NTV2DeviceGetNumEmbeddedAudioInputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 758 · prototype

```
AJAExport UWord NTV2DeviceGetNumEmbeddedAudioInputChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of SDI-embedded input audio channels supported by the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428631"></a>

## NTV2DeviceGetNumEmbeddedAudioOutputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 764 · prototype

```
AJAExport UWord NTV2DeviceGetNumEmbeddedAudioOutputChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of SDI-embedded output audio channels supported by the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428632"></a>

## NTV2DeviceGetNumFrameStores

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 770 · prototype

```
AJAExport UWord NTV2DeviceGetNumFrameStores(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of frame stores on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428633"></a>

## NTV2DeviceGetNumFrameSyncs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 776 · prototype

```
AJAExport UWord NTV2DeviceGetNumFrameSyncs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of frame sync widgets on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428634"></a>

## NTV2DeviceGetNumHDMIAudioInputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 782 · prototype

```
AJAExport UWord NTV2DeviceGetNumHDMIAudioInputChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of HDMI audio input channels on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428635"></a>

## NTV2DeviceGetNumHDMIAudioOutputChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 788 · prototype

```
AJAExport UWord NTV2DeviceGetNumHDMIAudioOutputChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of HDMI audio output channels on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428636"></a>

## NTV2DeviceGetNumHDMIVideoInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 794 · prototype

```
AJAExport UWord NTV2DeviceGetNumHDMIVideoInputs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of HDMI video inputs on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428637"></a>

## NTV2DeviceGetNumHDMIVideoOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 800 · prototype

```
AJAExport UWord NTV2DeviceGetNumHDMIVideoOutputs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of HDMI video outputs on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428638"></a>

## NTV2DeviceGetNumInputConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 806 · prototype

```
AJAExport UWord NTV2DeviceGetNumInputConverters(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of input converter widgets on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428639"></a>

## NTV2DeviceGetNumLTCInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 812 · prototype

```
AJAExport UWord NTV2DeviceGetNumLTCInputs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of analog LTC inputs on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428640"></a>

## NTV2DeviceGetNumLTCOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 818 · prototype

```
AJAExport UWord NTV2DeviceGetNumLTCOutputs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of analog LTC outputs on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428641"></a>

## NTV2DeviceGetNumLUTBanks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 824 · prototype

```
AJAExport UWord NTV2DeviceGetNumLUTBanks(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of LUT banks on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428642"></a>

## NTV2DeviceGetNumLUTs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 830 · prototype

```
AJAExport UWord NTV2DeviceGetNumLUTs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of LUT widgets on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428643"></a>

## NTV2DeviceGetNumMixers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 836 · prototype

```
AJAExport UWord NTV2DeviceGetNumMixers(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of mixer/keyer widgets on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428644"></a>

## NTV2DeviceGetNumOutputConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 842 · prototype

```
AJAExport UWord NTV2DeviceGetNumOutputConverters(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of output converter widgets on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428645"></a>

## NTV2DeviceGetNumReferenceVideoInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 848 · prototype

```
AJAExport UWord NTV2DeviceGetNumReferenceVideoInputs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of reference video inputs on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428646"></a>

## NTV2DeviceGetNumSerialPorts

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 854 · prototype

```
AJAExport UWord NTV2DeviceGetNumSerialPorts(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of RS-422 serial ports on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428647"></a>

## NTV2DeviceGetNumUpConverters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 860 · prototype

```
AJAExport UWord NTV2DeviceGetNumUpConverters(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of up-converters on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428648"></a>

## NTV2DeviceGetNumVideoChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 866 · prototype

```
AJAExport ULWord NTV2DeviceGetNumVideoChannels(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of video channels supported on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428649"></a>

## NTV2DeviceGetNumVideoInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 872 · prototype

```
AJAExport UWord NTV2DeviceGetNumVideoInputs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of SDI video inputs on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428650"></a>

## NTV2DeviceGetNumVideoOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 878 · prototype

```
AJAExport UWord NTV2DeviceGetNumVideoOutputs(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the number of SDI video outputs on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428651"></a>

## NTV2DeviceGetPingLED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 884 · prototype

```
AJAExport ULWord NTV2DeviceGetPingLED(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the highest bit number of the LED bits in the Global Control Register on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428652"></a>

## NTV2DeviceGetSPIFlashVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 890 · prototype

```
AJAExport UWord NTV2DeviceGetSPIFlashVersion(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the SPI flash version number for the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428653"></a>

## NTV2DeviceGetUFCVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 896 · prototype

```
AJAExport ULWord NTV2DeviceGetUFCVersion(const NTV2DeviceID inDeviceID)
```

Комментарий исходника

```
@return		Returns the version number of the UFC on the device having the given ID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
```

<a id="sym-428654"></a>

## NTV2DeviceCanDoConversionMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 903 · prototype

```
AJAExport bool NTV2DeviceCanDoConversionMode(const NTV2DeviceID inDeviceID,const NTV2ConversionMode inConversionMode)
```

Комментарий исходника

```
@return		True if the device having the given ID supports the given NTV2ConversionMode.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
@param[in]	inConversionMode	Specifies the NTV2ConversionMode.
```

<a id="sym-428655"></a>

## NTV2DeviceCanDoDSKMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 910 · prototype

```
AJAExport bool NTV2DeviceCanDoDSKMode(const NTV2DeviceID inDeviceID,const NTV2DSKMode inDSKMode)
```

Комментарий исходника

```
@return		True if the device having the given ID supports the given NTV2DSKMode.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
@param[in]	inDSKMode		Specifies the NTV2DSKMode.
```

<a id="sym-428656"></a>

## NTV2DeviceCanDoFrameBufferFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 917 · prototype

```
AJAExport bool NTV2DeviceCanDoFrameBufferFormat(const NTV2DeviceID inDeviceID,const NTV2FrameBufferFormat inFBFormat)
```

Комментарий исходника

```
@return		True if the device having the given ID supports the given NTV2FrameBufferFormat.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
@param[in]	inFBFormat		Specifies the NTV2FrameBufferFormat.
```

<a id="sym-428657"></a>

## NTV2DeviceCanDoInputSource

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 924 · prototype

```
AJAExport bool NTV2DeviceCanDoInputSource(const NTV2DeviceID inDeviceID,const NTV2InputSource inInputSource)
```

Комментарий исходника

```
@return		True if the device having the given ID supports the given NTV2InputSource.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
@param[in]	inInputSource	Specifies the NTV2InputSource.
```

<a id="sym-428658"></a>

## NTV2DeviceCanDoVideoFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 931 · prototype

```
AJAExport bool NTV2DeviceCanDoVideoFormat(const NTV2DeviceID inDeviceID,const NTV2VideoFormat inVideoFormat)
```

Комментарий исходника

```
@return		True if the device having the given ID supports the given NTV2VideoFormat.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
@param[in]	inVideoFormat	Specifies the NTV2VideoFormat.
```

<a id="sym-428659"></a>

## NTV2DeviceCanDoWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicefeatures.hh, строка 938 · prototype

```
AJAExport bool NTV2DeviceCanDoWidget(const NTV2DeviceID inDeviceID,const NTV2WidgetID inWidgetID)
```

Комментарий исходника

```
@return		True if the device having the given ID supports the given NTV2WidgetID.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of interest.
@param[in]	inWidgetID		Specifies the NTV2WidgetID.
```

<a id="sym-428660"></a>

## NTV2DeviceInfo::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 107 · prototype

```
AJAExport bool NTV2DeviceInfo::operator ==(const NTV2DeviceInfo & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-428661"></a>

## NTV2DeviceInfo::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 108 · function

```
AJAExport bool NTV2DeviceInfo::operator !=(const NTV2DeviceInfo & rhs) const
```

AST · строки 108–108

```
108 Возвращает !(*this == rhs)
```

<a id="sym-428662"></a>

## NTV2DeviceInfo::NTV2DeviceInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 109 · prototype

```
AJAExport NTV2DeviceInfo::NTV2DeviceInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-428663"></a>

## NTV2DeviceInfo::NTV2DeviceInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 110 · prototype

```
AJAExport NTV2DeviceInfo::NTV2DeviceInfo(const NTV2DeviceInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-428664"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 124 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2AudioSampleRateList & inList)
```

Комментарий исходника

```
@brief	Streams the NTV2AudioSampleRateList to the given output stream in a human-readable format.
@param		inOutStr	The output stream into which the NTV2AudioSampleRateList is to be streamed.
@param[in]	inList		Specifies the NTV2AudioSampleRateList to be streamed.
@return		The output stream.
```

<a id="sym-428665"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 132 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2AudioChannelsPerFrameList & inList)
```

Комментарий исходника

```
@brief	Streams the NTV2AudioChannelsPerFrameList to the given output stream in a human-readable format.
@param		inOutStr	The output stream into which the NTV2AudioChannelsPerFrameList is to be streamed.
@param[in]	inList		Specifies the NTV2AudioChannelsPerFrameList to be streamed.
@return		The output stream.
```

<a id="sym-428666"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 140 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2AudioSourceList & inList)
```

Комментарий исходника

```
@brief	Streams the NTV2AudioSourceList to the given output stream in a human-readable format.
@param		inOutStr	The output stream into which the NTV2AudioSourceList is to be streamed.
@param[in]	inList		Specifies the NTV2AudioSourceList to be streamed.
@return		The output stream.
```

<a id="sym-428667"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 148 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2AudioBitsPerSampleList & inList)
```

Комментарий исходника

```
@brief	Streams the NTV2AudioBitsPerSampleList to the given output stream in a human-readable format.
@param		inOutStr	The output stream into which the NTV2AudioBitsPerSampleList is to be streamed.
@param[in]	inList		Specifies the NTV2AudioBitsPerSampleList to be streamed.
@return		The output stream.
```

<a id="sym-428668"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 156 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2DeviceInfo & inInfo)
```

Комментарий исходника

```
@brief	Streams the NTV2DeviceInfo to the given output stream in a human-readable format.
@param		inOutStr	The output stream into which the NTV2DeviceInfo is to be streamed.
@param[in]	inInfo		Specifies the NTV2DeviceInfo to be streamed.
@return		The output stream.
```

<a id="sym-428669"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 173 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2DeviceInfoList & inList)
```

Комментарий исходника

```
@brief		Streams the NTV2DeviceInfoList to an output stream in a human-readable format.
@param		inOutStr	The output stream into which the NTV2DeviceInfoList is to be streamed.
@param[in]	inList		Specifies the NTV2DeviceInfoList to be streamed.
@return		The output stream.
```

<a id="sym-428670"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 192 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2AudioPhysicalFormat & inFormat)
```

Комментарий исходника

```
@brief		Streams the AudioPhysicalFormat to an output stream in a human-readable format.
@param		inOutStr	The output stream into which the AudioPhysicalFormat is to be streamed.
@param[in]	inFormat	Specifies the AudioPhysicalFormat to be streamed.
@return		The output stream.
```

<a id="sym-428671"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 209 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2AudioPhysicalFormatList & inList)
```

Комментарий исходника

```
@brief		Streams the AudioPhysicalFormatList to an output stream in a human-readable format.
@param		inOutStr	The output stream into which the AudioPhysicalFormatList is to be streamed.
@param[in]	inList		Specifies the AudioPhysicalFormatList to be streamed.
@return		The output stream.
```

<a id="sym-428672"></a>

## CNTV2DeviceScanner::GetDeviceAtIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 227 · prototype

```
bool CNTV2DeviceScanner::GetDeviceAtIndex(const ULWord inDeviceIndexNumber,CNTV2Card & outDevice)
```

Комментарий исходника

```
@brief		Rescans the host, and returns an open CNTV2Card instance for the AJA device having the given zero-based index number.
@return		True if successful; otherwise false.
@param[in]	inDeviceIndexNumber Specifies the AJA device using a zero-based index number.
@param[out] outDevice			Receives the open, ready-to-use CNTV2Card instance.
```

<a id="sym-428673"></a>

## CNTV2DeviceScanner::GetFirstDeviceWithID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 235 · prototype

```
bool CNTV2DeviceScanner::GetFirstDeviceWithID(const NTV2DeviceID inDeviceID,CNTV2Card & outDevice)
```

Комментарий исходника

```
@brief		Rescans the host, and returns an open CNTV2Card instance for the first AJA device found on the host that has the given NTV2DeviceID.
@return		True if successful; otherwise false.
@param[in]	inDeviceID			Specifies the device identifier of interest.
@param[out] outDevice			Receives the open, ready-to-use CNTV2Card instance.
```

<a id="sym-428674"></a>

## CNTV2DeviceScanner::GetFirstDeviceWithName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 244 · prototype

```
bool CNTV2DeviceScanner::GetFirstDeviceWithName(const std::string & inNameSubString,CNTV2Card & outDevice)
```

Комментарий исходника

```
@brief		Rescans the host, and returns an open CNTV2Card instance for the first AJA device whose device identifier name contains the given substring.
@note		The name is compared case-insensitively (e.g., "iO4K" == "Io4k").
@return		True if successful; otherwise false.
@param[in]	inNameSubString		Specifies a portion of the device name to search for.
@param[out] outDevice			Receives the open, ready-to-use CNTV2Card instance.
```

<a id="sym-428675"></a>

## CNTV2DeviceScanner::GetVirtualDeviceWithName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 254 · prototype

```
bool CNTV2DeviceScanner::GetVirtualDeviceWithName(const std::string & inNameString,CNTV2Card & outDevice,const bool inRescan=true)
```

Комментарий исходника

```
@brief		Rescans the host, and returns an open CNTV2Card instance for the first virtual device with a matching name.
@note		Only virtual devices are compared.  The name is compared case-insensitively (e.g., "KONA5_Playout1" == "kona5_playout1").
@return		True if successful; otherwise false.
@param[in]	inNameString		Specifies the virtual device name to search for.
@param[out] outDevice			Receives the open, ready-to-use CNTV2Card instance.
@param[in]  inRescan			Will rescan devices before returning the open CNTV2Card instance.
```

<a id="sym-428676"></a>

## CNTV2DeviceScanner::GetFirstDeviceWithSerial

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 263 · prototype

```
bool CNTV2DeviceScanner::GetFirstDeviceWithSerial(const std::string & inSerialStr,CNTV2Card & outDevice)
```

Комментарий исходника

```
@brief		Rescans the host, and returns an open CNTV2Card instance for the first AJA device whose serial number contains the given value.
@note		The serial value is compared case-sensitively.
@return		True if successful; otherwise false.
@param[in]	inSerialStr			Specifies the device serial value to search for.
@param[out] outDevice			Receives the open, ready-to-use CNTV2Card instance of the first matching device.
```

<a id="sym-428677"></a>

## CNTV2DeviceScanner::GetDeviceWithSerial

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 272 · prototype

```
bool CNTV2DeviceScanner::GetDeviceWithSerial(const std::string & inSerialNumber,CNTV2Card & outDevice)
```

Комментарий исходника

```
@brief		Rescans the host, and returns an open CNTV2Card instance for the first AJA device whose serial number
matches the given value.
@return		True if successful; otherwise false.
@param[in]	inSerialNumber		Specifies the device serial value to search for.
@param[out] outDevice			Receives the open, ready-to-use CNTV2Card instance.
```

<a id="sym-428678"></a>

## CNTV2DeviceScanner::GetFirstDeviceFromArgument

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 286 · prototype

```
bool CNTV2DeviceScanner::GetFirstDeviceFromArgument(const std::string & inArgument,CNTV2Card & outDevice)
```

Комментарий исходника

```
@brief		Rescans the host, and returns an open CNTV2Card instance for the AJA device that matches a command line argument
according to the following evaluation sequence:
-#	1 or 2 digit unsigned decimal integer:	a zero-based device index number;
-#	8 or 9 character alphanumeric string:	device with a matching serial number string (case-insensitive comparison);
-#	3-16 character hexadecimal integer, optionally preceded by '0x':  device having a matching 64-bit serial number;
-#	All other cases:  first device (lowest index number) whose name contains the argument string (compared case-insensitively).
@return		True if successful; otherwise false.
@param[in]	inArgument			The argument string. If 'list' or '?', the std::cout stream is sent some
"help text" showing a list of all available devices.
@param[out] outDevice			Receives the open, ready-to-use CNTV2Card instance.
```

<a id="sym-428679"></a>

## CNTV2DeviceScanner::GetNumDevices

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 288 · prototype

```
size_t CNTV2DeviceScanner::GetNumDevices(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428680"></a>

## CNTV2DeviceScanner::GetDeviceRefName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 294 · prototype

```
std::string CNTV2DeviceScanner::GetDeviceRefName(CNTV2Card & inDevice)
```

Комментарий исходника

```
@param[in]	inDevice			The CNTV2Card instance that's open for the device of interest.
@return		A string containing the device name that will find the same given device using CNTV2DeviceScanner::GetFirstDeviceFromArgument.
```

<a id="sym-428681"></a>

## CNTV2DeviceScanner::IsLegalSerialNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 300 · prototype

```
bool CNTV2DeviceScanner::IsLegalSerialNumber(const std::string & inStr)
```

Комментарий исходника

```
@return True if the string contains a legal serial number.
@param[in]	inStr	The string to be tested.
```

<a id="sym-428682"></a>

## CNTV2DeviceScanner::IsLegalDecimalNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 303 · prototype

```
NTV2_DEPRECATED_f (bool) CNTV2DeviceScanner::IsLegalDecimalNumber(const std::string & inStr,const size_t maxLen=2)
```

Реализация для этой записи пока не установлена.

<a id="sym-428683"></a>

## CNTV2DeviceScanner::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 304 · prototype

```
CNTV2DeviceScanner::NTV2_DEPRECATED_f(uint64_t IsLegalHexSerialNumber (const std::string & inStr))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428684"></a>

## CNTV2DeviceScanner::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 305 · prototype

```
CNTV2DeviceScanner::NTV2_DEPRECATED_f(bool IsHexDigit (const char inChr))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428685"></a>

## CNTV2DeviceScanner::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 306 · prototype

```
CNTV2DeviceScanner::NTV2_DEPRECATED_f(bool IsDecimalDigit (const char inChr))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428686"></a>

## CNTV2DeviceScanner::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 307 · prototype

```
CNTV2DeviceScanner::NTV2_DEPRECATED_f(bool IsAlphaNumeric (const char inStr))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428687"></a>

## CNTV2DeviceScanner::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 308 · prototype

```
CNTV2DeviceScanner::NTV2_DEPRECATED_f(bool IsAlphaNumeric (const std::string & inStr))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428688"></a>

## CNTV2DeviceScanner::NTV2_MUST_DEPRECATE

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 311 · prototype

```
CNTV2DeviceScanner::NTV2_MUST_DEPRECATE(bool GetDeviceWithSerial (const uint64_t sn,CNTV2Card & dev))
```

AST файла · строки 311–325

```
316 Инициализирует — : explicit CNTV2DeviceScanner (const bool inScanNow = true); #if !defined(NTV2_DEPRECATE_16_3) explicit CNTV2DeviceScanner (bool inScanNow, UWord inDeviceMask); #endif // !defined(NTV2_DEPRECATE_16_3) static void ScanHardware (void); ///< @deprecated Do not use #if !defined(NTV2_DEPRECATE_17_1) static NTV2_DEPRECATED_f(void ScanHardware (const UWord inMask))
325 Операция — (void)inMask
325 Вызывает ScanHardware()
```

<a id="sym-428689"></a>

## CNTV2DeviceScanner::CNTV2DeviceScanner

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 317 · prototype

```
CNTV2DeviceScanner::CNTV2DeviceScanner(const bool inScanNow=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-428690"></a>

## CNTV2DeviceScanner::CNTV2DeviceScanner

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 319 · prototype

```
CNTV2DeviceScanner::CNTV2DeviceScanner(bool inScanNow,UWord inDeviceMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-428691"></a>

## CNTV2DeviceScanner::ScanHardware

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 323 · prototype

```
void CNTV2DeviceScanner::ScanHardware(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428692"></a>

## CNTV2DeviceScanner::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 325 · function

```
CNTV2DeviceScanner::NTV2_DEPRECATED_f(void ScanHardware (const UWord inMask))
```

AST · строки 325–325

```
325 Операция — (void)inMask
325 Вызывает ScanHardware()
```

<a id="sym-428693"></a>

## CNTV2DeviceScanner::DeviceIDPresent

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 327 · prototype

```
bool CNTV2DeviceScanner::DeviceIDPresent(const NTV2DeviceID inDeviceID,const bool inRescan=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-428694"></a>

## CNTV2DeviceScanner::GetDeviceInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 328 · prototype

```
bool CNTV2DeviceScanner::GetDeviceInfo(const ULWord inDeviceIndexNumber,NTV2DeviceInfo & outDeviceInfo,const bool inRescan=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-428695"></a>

## CNTV2DeviceScanner::GetDeviceInfoList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 329 · prototype

```
NTV2DeviceInfoList CNTV2DeviceScanner::GetDeviceInfoList(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428696"></a>

## CNTV2DeviceScanner::SortDeviceInfoList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 330 · function

```
void CNTV2DeviceScanner::SortDeviceInfoList(void)
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-428697"></a>

## CNTV2DeviceScanner::CompareDeviceInfoLists

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 331 · prototype

```
bool CNTV2DeviceScanner::CompareDeviceInfoLists(const NTV2DeviceInfoList & inOldList,const NTV2DeviceInfoList & inNewList,NTV2DeviceInfoList & outDevicesAdded,NTV2DeviceInfoList & outDevicesRemoved)
```

Реализация для этой записи пока не установлена.

<a id="sym-428698"></a>

## CNTV2DeviceScanner::SetDeviceAttributes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 336 · prototype

```
void CNTV2DeviceScanner::SetDeviceAttributes(NTV2DeviceInfo & inDeviceInfo,CNTV2Card & inDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-428699"></a>

## CNTV2DeviceScanner::SetAudioAttributes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 337 · prototype

```
void CNTV2DeviceScanner::SetAudioAttributes(NTV2DeviceInfo & inDeviceInfo,CNTV2Card & inDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-428700"></a>

## CNTV2DeviceScanner::GetVirtualDeviceList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2devicescanner.h, строка 338 · prototype

```
bool CNTV2DeviceScanner::GetVirtualDeviceList(NTV2DeviceInfoList & outVirtualDevList)
```

Реализация для этой записи пока не установлена.

<a id="sym-428701"></a>

## CNTV2DriverInterface::GetLegalSchemeNames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 64 · prototype

```
NTV2StringList CNTV2DriverInterface::GetLegalSchemeNames(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428702"></a>

## CNTV2DriverInterface::MaxNumDevices

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 65 · function

```
UWord CNTV2DriverInterface::MaxNumDevices(void)
```

AST · строки 65–65

```
65 Возвращает 32
```

<a id="sym-428703"></a>

## CNTV2DriverInterface::SetShareMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 72 · prototype

```
void CNTV2DriverInterface::SetShareMode(const bool inSharedMode)
```

Комментарий исходника

```
@brief		Specifies if subsequent Open calls should open the device in shared mode or not.
@note		On some platforms, this function may have no effect.
@param[in]	inSharedMode	Specify true for shared mode;  otherwise use false.
```

<a id="sym-428704"></a>

## CNTV2DriverInterface::GetShareMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 73 · prototype

```
bool CNTV2DriverInterface::GetShareMode(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428705"></a>

## CNTV2DriverInterface::SetOverlappedMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 80 · prototype

```
void CNTV2DriverInterface::SetOverlappedMode(const bool inOverlapMode)
```

Комментарий исходника

```
@brief		Specifies if the next Open call should try to open the device in overlapped mode or not.
@note		On some platforms,  this function may have no effect.
@param[in]	inOverlapMode	Specify true for overlapped mode;  otherwise use false.
```

<a id="sym-428706"></a>

## CNTV2DriverInterface::GetOverlappedMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 81 · prototype

```
bool CNTV2DriverInterface::GetOverlappedMode(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428707"></a>

## CNTV2DriverInterface::CNTV2DriverInterface

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 88 · prototype

```
CNTV2DriverInterface::CNTV2DriverInterface()
```

Вхождение вызова · строки 88–88

```
88 В теле другой функции вызывается CNTV2DriverInterface(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-428708"></a>

## CNTV2DriverInterface::~CNTV2DriverInterface

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 89 · prototype

```
CNTV2DriverInterface::~CNTV2DriverInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-428709"></a>

## CNTV2DriverInterface::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 98 · prototype

```
CNTV2DriverInterface & CNTV2DriverInterface::operator =(const CNTV2DriverInterface & inRHS)
```

Комментарий исходника

```
@brief	My assignment operator.
@note	We have intentionally disabled this capability because historically it was never implemented properly.
@param[in]	inRHS	The rvalue to be assigned to the lvalue.
@return	A non-constant reference to the lvalue.
```

<a id="sym-428710"></a>

## CNTV2DriverInterface::CNTV2DriverInterface

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 105 · prototype

```
CNTV2DriverInterface::CNTV2DriverInterface(const CNTV2DriverInterface & inObjToCopy)
```

Комментарий исходника

```
@brief	My copy constructor.
@note	We have intentionally disabled this capability because historically it was never implemented properly.
@param[in]	inObjToCopy		The object to be copied.
```

<a id="sym-428711"></a>

## CNTV2DriverInterface::GetDeviceID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 113 · prototype

```
AJA_VIRTUAL NTV2DeviceID CNTV2DriverInterface::GetDeviceID(void)
```

Комментарий исходника

```
@{
```

<a id="sym-428712"></a>

## CNTV2DriverInterface::GetIndexNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 114 · function

```
AJA_VIRTUAL UWord CNTV2DriverInterface::GetIndexNumber(void) const
```

AST · строки 114–114

```
114 Возвращает _boardNumber
```

<a id="sym-428713"></a>

## CNTV2DriverInterface::IsOpen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 115 · function

```
AJA_VIRTUAL bool CNTV2DriverInterface::IsOpen(void) const
```

AST · строки 115–115

```
115 Возвращает _boardOpened
```

<a id="sym-428714"></a>

## CNTV2DriverInterface::IsDeviceReady

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 124 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::IsDeviceReady(const bool inCheckValid=false)
```

Комментарий исходника

```
@return		True if the device is ready to be fully operable;  otherwise false.
@param[in]	inCheckValid	If true, additionally checks CNTV2Card::IsMBSystemValid. Defaults to false.
@note		Some devices have processors that require a lot of time (~30 to ~90 seconds) to start up after a PCIe bus reset,
power-up or wake from sleep. Calls to CNTV2Card::IsOpen, CNTV2Card::ReadRegister and CNTV2Card::WriteRegister
will all succeed, but the device won't be capable of either ingesting or playing video or performing DMA operations.
```

<a id="sym-428715"></a>

## CNTV2DriverInterface::IsMBSystemValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 125 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::IsMBSystemValid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428716"></a>

## CNTV2DriverInterface::IsMBSystemReady

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 126 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::IsMBSystemReady(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428717"></a>

## CNTV2DriverInterface::IsIPDevice

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 127 · function

```
AJA_VIRTUAL bool CNTV2DriverInterface::IsIPDevice(void)
```

AST · строки 127–127

```
127 Возвращает ::NTV2DeviceCanDoIP(GetDeviceID())
```

<a id="sym-428718"></a>

## CNTV2DriverInterface::Is25GIPDevice

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 128 · function

```
AJA_VIRTUAL bool CNTV2DriverInterface::Is25GIPDevice(void)
```

AST · строки 128–128

```
128 Возвращает ::NTV2DeviceCanDo25GIP(GetDeviceID())
```

<a id="sym-428719"></a>

## CNTV2DriverInterface::IsLPSystemReady

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 129 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::IsLPSystemReady(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428720"></a>

## CNTV2DriverInterface::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 142 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::Open(const UWord inDeviceIndex)
```

Комментарий исходника

```
@brief		Opens a local/physical AJA device so it can be monitored/controlled.
@param[in]	inDeviceIndex	Specifies a zero-based index number of the AJA device to open.
@result		True if successful; otherwise false.
@note		Before attempting the Open, if I'm currently open, Close will be called first.
```

<a id="sym-428721"></a>

## CNTV2DriverInterface::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 150 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::Open(const std::string & inURLSpec)
```

Комментарий исходника

```
@brief		Opens the specified local, remote or software device.
@param[in]	inURLSpec	Specifies the local, remote or software device to be opened.
@result		True if successful; otherwise false.
@note		Before attempting the Open, if I'm currently open, Close will be called first.
```

<a id="sym-428722"></a>

## CNTV2DriverInterface::Close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 158 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::Close(void)
```

Комментарий исходника

```
@brief		Closes me, releasing host resources that may have been allocated in a previous Open call.
@result		True if successful; otherwise false.
@details	This function closes any onnection to an AJA device.
Once closed, the device can no longer be queried or controlled by this instance.
```

<a id="sym-428723"></a>

## CNTV2DriverInterface::WriteRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 187 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::WriteRegister(const ULWord inRegNum,const ULWord inValue,const ULWord inMask=0xFFFFFFFF,const ULWord inShift=0)
```

Комментарий исходника

```
@brief		Updates or replaces all or part of the 32-bit contents of a specific register (real or virtual)
on the AJA device. Using the optional mask and shift parameters, it's possible to set or clear
any number of specific bits in a real register without altering any of the register's other bits.
@result		True if successful; otherwise false.
@param[in]	inRegNum	Specifies the register number of interest.
@param[in]	inValue		Specifies the desired new register value. If the "inShift" parameter is non-zero,
this value is shifted left by the designated number of bit positions before being
masked and applied to the real register contents.
@param[in]	inMask		Optionally specifies a bit mask to be applied to the new (shifted) value before
updating the register. Defaults to 0xFFFFFFFF, which does not perform any masking.
On Windows and MacOS, a zero mask is treated the same as 0xFFFFFFFF.
@param[in]	inShift		Optionally specifies the number of bits to left-shift the specified value before applying
it to the register. Defaults to zero, which does not perform any shifting.
On MacOS, this parameter is ignored.
On Windows, a shift value of 0xFFFFFFFF is treated the same as a zero shift value.
@note		This function should be used only when there is no higher-level function available to accomplish the desired task.
@note		The mask and shift parameters are ignored when setting a virtual register.
@bug		On MacOS, "holes" in the mask (i.e., one or more runs of 0-bits lying between more-significant and
less-significant 1-bits) were not handled correctly.
```

<a id="sym-428724"></a>

## CNTV2DriverInterface::ReadRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 203 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ReadRegister(const ULWord inRegNum,ULWord & outValue,const ULWord inMask=0xFFFFFFFF,const ULWord inShift=0)
```

Комментарий исходника

```
@brief		Reads all or part of the 32-bit contents of a specific register (real or virtual) on the AJA device.
Using the optional mask and shift parameters, it's possible to read any number of specific bits in a register
while ignoring the register's other bits.
@result		True if successful; otherwise false.
@param[in]	inRegNum	Specifies the register number of interest.
@param[out]	outValue	Receives the register value obtained from the device.
@param[in]	inMask		Optionally specifies a bit mask to be applied after reading the device register.
Zero and 0xFFFFFFFF masks are ignored. Defaults to 0xFFFFFFFF (no masking).
@param[in]	inShift		Optionally specifies the number of bits to right-shift the value obtained
from the device register after the mask has been applied. Defaults to zero (no shift).
@note		This function should be used only when there is no higher-level function available to accomplish the desired task.
@note		The mask and shift parameters are ignored when reading a virtual register.
```

<a id="sym-428725"></a>

## CNTV2DriverInterface::ReadRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 220 · function

```
bool CNTV2DriverInterface::ReadRegister(const ULWord inRegNum,T & outValue,const ULWord inMask=0xFFFFFFFF,const ULWord inShift=0)
```

AST · строки 220–227

```
222 Объявляет — ULWord regValue(0);
223 Объявляет — bool result (ReadRegister(inRegNum, regValue, inMask, inShift));
224 Если (result)
225   Записывает в outValue значение T(regValue)
226 Возвращает result
```

<a id="sym-428726"></a>

## CNTV2DriverInterface::ReadRegisters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 236 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ReadRegisters(NTV2RegisterReads & inOutValues)
```

Комментарий исходника

```
@brief		Reads the register(s) specified by the given ::NTV2RegInfo sequence.
@param[in]	inOutValues		Specifies the register(s) to be read, and upon return, contains their values.
@return		True only if all registers were read successfully;  otherwise false.
@note		This operation is not guaranteed to be performed atomically.
```

<a id="sym-428727"></a>

## CNTV2DriverInterface::DmaTransfer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 262 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::DmaTransfer(const NTV2DMAEngine inDMAEngine,const bool inIsRead,const ULWord inFrameNumber,ULWord * pFrameBuffer,const ULWord inCardOffsetBytes,const ULWord inTotalByteCount,const bool inSynchronous=true)
```

Комментарий исходника

```
@brief		Transfers data between the AJA device and the host. This function will block and not return to the caller until
the transfer has finished or failed.
@param[in]	inDMAEngine			Specifies the device DMA engine to use. Use NTV2_DMA_FIRST_AVAILABLE for most applications.
(Use the ::NTV2DeviceGetNumDMAEngines function to determine how many are available.)
@param[in]	inIsRead			Specifies the transfer direction. Use 'true' for reading (device-to-host).
Use 'false' for writing (host-to-device).
@param[in]	inFrameNumber		Specifies the zero-based frame number of the starting frame to be transferred to/from the device.
@param		pFrameBuffer		Specifies a valid, non-NULL address of the host buffer. If reading (device-to-host), this memory
will be written into. If writing (host-to-device), this memory will be read from.
@param[in]	inCardOffsetBytes	Specifies the byte offset into the device frame buffer where the data transfer will start.
@param[in]	inTotalByteCount	Specifies the total number of bytes to be transferred.
@param[in]	inSynchronous		This parameter is obsolete, and ignored.
@return		True if successful; otherwise false.
@note		The host buffer must be at least inByteCount + inOffsetBytes in size; otherwise, host memory will be corrupted,
or a bus error or other runtime exception may occur.
```

<a id="sym-428728"></a>

## CNTV2DriverInterface::DmaTransfer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 297 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::DmaTransfer(const NTV2DMAEngine inDMAEngine,const bool inIsRead,const ULWord inFrameNumber,ULWord * pFrameBuffer,const ULWord inCardOffsetBytes,const ULWord inTotalByteCount,const ULWord inNumSegments,const ULWord inHostPitchPerSeg,const ULWord inCardPitchPerSeg,const bool inSynchronous=true)
```

Комментарий исходника

```
@brief		Transfers data in segments between the AJA device and the host. This function will block
and not return to the caller until the transfer has finished or failed.
@param[in]	inDMAEngine			Specifies the device DMA engine to use. Use ::NTV2_DMA_FIRST_AVAILABLE
for most applications. (Use the ::NTV2DeviceGetNumDMAEngines function
to determine how many are available.)
@param[in]	inIsRead			Specifies the transfer direction. Use 'true' for reading (device-to-host).
Use 'false' for writing (host-to-device).
@param[in]	inFrameNumber		Specifies the zero-based frame number of the starting frame to be
transferred to/from the device.
@param		pFrameBuffer		Specifies a valid, non-NULL address of the host buffer. If reading
(device-to-host), this memory will be written into. If writing
(host-to-device), this memory will be read from.
@param[in]	inCardOffsetBytes	Specifies the byte offset into the device frame buffer where the data
transfer will start.
@param[in]	inTotalByteCount	Specifies the total number of bytes to be transferred.
@param[in]	inNumSegments		Specifies the number of segments to transfer. Note that this determines
the number of bytes per segment (by dividing into <i>inTotalByteCount</i>).
@param[in]	inHostPitchPerSeg	Specifies the number of bytes to increment the host memory pointer
after each segment is transferred.
@param[in]	inCardPitchPerSeg	Specifies the number of bytes to increment the on-device memory pointer
after each segment is transferred.
@param[in]	inSynchronous		This parameter is obsolete, and ignored.
@return		True if successful; otherwise false.
@note		The host buffer must be at least inByteCount + inOffsetBytes in size; otherwise, host memory will be corrupted,
or a bus error or other runtime exception may occur.
```

<a id="sym-428729"></a>

## CNTV2DriverInterface::DmaTransfer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 308 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::DmaTransfer(const NTV2DMAEngine inDMAEngine,const NTV2Channel inDMAChannel,const bool inTarget,const ULWord inFrameNumber,const ULWord inCardOffsetBytes,const ULWord inByteCount,const ULWord inNumSegments,const ULWord inSegmentHostPitch,const ULWord inSegmentCardPitch,const PCHANNEL_P2P_STRUCT & inP2PData)
```

Реализация для этой записи пока не установлена.

<a id="sym-428730"></a>

## CNTV2DriverInterface::ConfigureSubscription

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 324 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ConfigureSubscription(const bool bSubscribe,const INTERRUPT_ENUMS inInterruptType,PULWord & outSubcriptionHdl)
```

Комментарий исходника

```
@{
```

<a id="sym-428731"></a>

## CNTV2DriverInterface::ConfigureInterrupt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 325 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ConfigureInterrupt(const bool bEnable,const INTERRUPT_ENUMS eInterruptType)
```

Реализация для этой записи пока не установлена.

<a id="sym-428732"></a>

## CNTV2DriverInterface::GetInterruptCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 332 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::GetInterruptCount(const INTERRUPT_ENUMS eInterrupt,ULWord & outCount)
```

Комментарий исходника

```
@brief	Answers with the number of interrupts of the given type processed by the driver.
@param[in]	eInterrupt	The interrupt type of interest.
@param[out]	outCount	Receives the count value.
@return	True if successful;  otherwise false.
```

<a id="sym-428733"></a>

## CNTV2DriverInterface::WaitForInterrupt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 334 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::WaitForInterrupt(const INTERRUPT_ENUMS eInterrupt,const ULWord timeOutMs=68)
```

Реализация для этой записи пока не установлена.

<a id="sym-428734"></a>

## CNTV2DriverInterface::GetInterruptEvent

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 336 · prototype

```
AJA_VIRTUAL HANDLE CNTV2DriverInterface::GetInterruptEvent(const INTERRUPT_ENUMS eInterruptType)
```

Реализация для этой записи пока не установлена.

<a id="sym-428735"></a>

## CNTV2DriverInterface::GetInterruptEventCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 344 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::GetInterruptEventCount(const INTERRUPT_ENUMS inEventCode,ULWord & outCount)
```

Комментарий исходника

```
@brief		Answers with the number of interrupt events that I successfully waited for.
@param[in]	inEventCode		Specifies the interrupt of interest.
@param[out]	outCount		Receives the number of interrupt events that I successfully waited for.
@return		True if successful;  otherwise false.
@see		CNTV2DriverInterface::SetInterruptEventCount, \ref vidop-fldfrmint
```

<a id="sym-428736"></a>

## CNTV2DriverInterface::SetInterruptEventCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 353 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::SetInterruptEventCount(const INTERRUPT_ENUMS inEventCode,const ULWord inCount)
```

Комментарий исходника

```
@brief		Resets my interrupt event tally for the given interrupt type. (This is my count of the number of successful event waits.)
@param[in]	inEventCode		Specifies the interrupt type.
@param[in]	inCount			Specifies the new count value. Use zero to reset the tally.
@return		True if successful;  otherwise false.
@see		CNTV2DriverInterface::GetInterruptEventCount, \ref vidop-fldfrmint
```

<a id="sym-428737"></a>

## CNTV2DriverInterface::AutoCirculate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 365 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::AutoCirculate(AUTOCIRCULATE_DATA & pAutoCircData)
```

Комментарий исходника

```
@brief	Sends an AutoCirculate command to the NTV2 driver.
@param	pAutoCircData	Points to the AUTOCIRCULATE_DATA that contains the AutoCirculate API command and parameters.
@return	True if successful;  otherwise false.
```

<a id="sym-428738"></a>

## CNTV2DriverInterface::NTV2Message

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 373 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::NTV2Message(NTV2_HEADER * pInMessage)
```

Комментарий исходника

```
@brief	Sends a message to the NTV2 driver (the new, improved, preferred way).
@param	pInMessage	Points to the message to pass to the driver.
Valid messages start with an NTV2_HEADER and end with an NTV2_TRAILER.
@return	True if successful;  otherwise false.
```

<a id="sym-428739"></a>

## CNTV2DriverInterface::HevcSendMessage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 380 · function

```
AJA_VIRTUAL bool CNTV2DriverInterface::HevcSendMessage(HevcMessageHeader * pMessage)
```

AST · строки 380–380

```
380 Операция — (void) pMessage
380 Возвращает false
```

<a id="sym-428740"></a>

## CNTV2DriverInterface::ControlDriverDebugMessages

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 382 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ControlDriverDebugMessages(NTV2_DriverDebugMessageSet msgSet,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-428741"></a>

## CNTV2DriverInterface::GetNumFrameBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 385 · function

```
AJA_VIRTUAL ULWord CNTV2DriverInterface::GetNumFrameBuffers(void) const
```

AST · строки 385–385

```
385 Возвращает _ulNumFrameBuffers
```

<a id="sym-428742"></a>

## CNTV2DriverInterface::GetFrameBufferSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 386 · function

```
AJA_VIRTUAL ULWord CNTV2DriverInterface::GetFrameBufferSize(void) const
```

AST · строки 386–386

```
386 Возвращает _ulFrameBufferSize
```

<a id="sym-428743"></a>

## CNTV2DriverInterface::DriverGetBitFileInformation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 394 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::DriverGetBitFileInformation(BITFILE_INFO_STRUCT & outBitFileInfo,const NTV2BitFileType inBitFileType=NTV2_VideoProcBitFile)
```

Комментарий исходника

```
@brief		Answers with the currently-installed bitfile information.
@param[out]	outBitFileInfo	Receives the bitfile info.
@param[in]	inBitFileType	Optionally specifies the bitfile type of interest. Defaults to NTV2_VideoProcBitFile.
@return		True if successful;  otherwise false.
```

<a id="sym-428744"></a>

## CNTV2DriverInterface::DriverGetBuildInformation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 401 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::DriverGetBuildInformation(BUILD_INFO_STRUCT & outBuildInfo)
```

Комментарий исходника

```
@brief		Answers with the driver's build information.
@param[out]	outBuildInfo	Receives the build information.
@return		True if successful;  otherwise false.
```

<a id="sym-428745"></a>

## CNTV2DriverInterface::GetPackageInformation

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 408 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::GetPackageInformation(PACKAGE_INFO_STRUCT & outPkgInfo)
```

Комментарий исходника

```
@brief		Answers with the IP device's package information.
@param[out]	outPkgInfo	Receives the package information.
@return		True if successful;  otherwise false.
```

<a id="sym-428746"></a>

## CNTV2DriverInterface::BitstreamWrite

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 410 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::BitstreamWrite(const NTV2Buffer & inBuffer,const bool inFragment,const bool inSwap)
```

Реализация для этой записи пока не установлена.

<a id="sym-428747"></a>

## CNTV2DriverInterface::BitstreamReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 411 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::BitstreamReset(const bool inConfiguration,const bool inInterface)
```

Реализация для этой записи пока не установлена.

<a id="sym-428748"></a>

## CNTV2DriverInterface::BitstreamStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 412 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::BitstreamStatus(NTV2ULWordVector & outRegValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-428749"></a>

## CNTV2DriverInterface::BitstreamLoad

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 413 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::BitstreamLoad(const bool inSuspend,const bool inResume)
```

Реализация для этой записи пока не установлена.

<a id="sym-428750"></a>

## CNTV2DriverInterface::IsSupported

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 424 · function

```
AJA_VIRTUAL bool CNTV2DriverInterface::IsSupported(const NTV2BoolParamID inParamID)
```

AST · строки 424–429

```
425 Объявляет — ULWord value(0);
426 Если (IsOpen())
427   Вызывает GetBoolParam (ULWord(inParamID), value)
428 Возвращает bool(value)
```

<a id="sym-428751"></a>

## CNTV2DriverInterface::GetNumSupported

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 435 · function

```
AJA_VIRTUAL ULWord CNTV2DriverInterface::GetNumSupported(const NTV2NumericParamID inParamID)
```

AST · строки 435–440

```
436 Объявляет — ULWord value(0);
437 Если (IsOpen())
438   Вызывает GetNumericParam (ULWord(inParamID), value)
439 Возвращает value
```

<a id="sym-428752"></a>

## CNTV2DriverInterface::GetSupportedItems

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 447 · prototype

```
AJA_VIRTUAL ULWordSet CNTV2DriverInterface::GetSupportedItems(const NTV2EnumsID inEnumsID)
```

Комментарий исходника

```
@param[in]	inEnumsID	The NTV2EnumsID of interest.
@return		The supported items.
@see		vidop-features
```

<a id="sym-428753"></a>

## CNTV2DriverInterface::StreamChannelOps

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 451 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::StreamChannelOps(const NTV2Channel inChannel,ULWord flags,NTV2StreamChannel & status)
```

Комментарий исходника

```
stream channel operations
```

<a id="sym-428754"></a>

## CNTV2DriverInterface::StreamBufferOps

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 456 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::StreamBufferOps(const NTV2Channel inChannel,NTV2Buffer & inBuffer,ULWord64 bufferCookie,ULWord flags,NTV2StreamBuffer & status)
```

Комментарий исходника

```
stream buffer operations
```

<a id="sym-428755"></a>

## CNTV2DriverInterface::AcquireStreamForApplicationWithReference

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 483 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::AcquireStreamForApplicationWithReference(const ULWord inAppType,const int32_t inProcessID)
```

Комментарий исходника

```
@brief		A reference-counted version of CNTV2DriverInterface::AcquireStreamForApplication useful for
process groups.
@result		True if successful; otherwise false.
@param[in]	inAppType		A 32-bit "four CC" value that helps identify the calling application that is
requesting exclusive use of the device.
@param[in]	inProcessID		Specifies the OS-specific process identifier that uniquely identifies the running
process on the host machine that is requesting exclusive use of the device
(see AJAProcess::GetPid).
@details	This method reserves exclusive use of the AJA device by the given running host process,
recording both the "process ID" and 4-byte "application type" specified by the caller, and if
already reserved for the given application, increments a reference counter. If a different host
process has already reserved the device, the function will fail.
@note		Each call to CNTV2DriverInterface::AcquireStreamForApplicationWithReference should be balanced by
the same number of calls to CNTV2DriverInterface::ReleaseStreamForApplicationWithReference.
@see		CNTV2DriverInterface::ReleaseStreamForApplicationWithReference, \ref devicesharing
```

<a id="sym-428756"></a>

## CNTV2DriverInterface::ReleaseStreamForApplicationWithReference

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 501 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ReleaseStreamForApplicationWithReference(const ULWord inAppType,const int32_t inProcessID)
```

Комментарий исходника

```
@brief		A reference-counted version of CNTV2DriverInterface::ReleaseStreamForApplication useful for
process groups.
@result		True if successful; otherwise false.
@param[in]	inAppType		A 32-bit "four CC" value that helps identify the calling application that is
releasing exclusive use of the device.
@param[in]	inProcessID		Specifies the OS-specific process identifier that uniquely identifies the running
process on the host machine that is releasing exclusive use of the device
(see AJAProcess::GetPid).
@details	This method releases exclusive use of the AJA device by the given host process once the reference
count goes to zero. This method will fail if the specified application type or process ID values
don't match those used in the prior call to CNTV2DriverInterface::AcquireStreamForApplication.
@note		Each call to CNTV2DriverInterface::AcquireStreamForApplicationWithReference should be balanced by
the same number of calls to CNTV2DriverInterface::ReleaseStreamForApplicationWithReference.
@see		CNTV2DriverInterface::AcquireStreamForApplicationWithReference, \ref devicesharing
```

<a id="sym-428757"></a>

## CNTV2DriverInterface::AcquireStreamForApplication

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 521 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::AcquireStreamForApplication(const ULWord inAppType,const int32_t inProcessID)
```

Комментарий исходника

```
@brief		Reserves exclusive use of the AJA device for a given process, preventing other processes on the host
from acquiring it until subsequently released.
@result		True if successful; otherwise false.
@param[in]	inAppType		A 32-bit "four CC" value that helps identify the calling application that is
requesting exclusive use of the device.
@param[in]	inProcessID		Specifies the OS-specific process identifier that uniquely identifies the running
process on the host machine that is requesting exclusive use of the device
(see AJAProcess::GetPid).
@details	This method reserves exclusive use of the AJA device by the given running host process.
The AJA device records both the "process ID" and "four CC". If another host process has already
reserved the device, this function will fail.
@note		AJA recommends saving the device's ::NTV2EveryFrameTaskMode when this function is called, and
restoring it after CNTV2DriverInterface::ReleaseStreamForApplication is called.
@note		A call to CNTV2DriverInterface::AcquireStreamForApplication should always be balanced by a call to
CNTV2DriverInterface::ReleaseStreamForApplication.
@see		CNTV2DriverInterface::ReleaseStreamForApplication, \ref devicesharing
```

<a id="sym-428758"></a>

## CNTV2DriverInterface::ReleaseStreamForApplication

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 539 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ReleaseStreamForApplication(const ULWord inAppType,const int32_t inProcessID)
```

Комментарий исходника

```
@brief		Releases exclusive use of the AJA device for the given process, permitting other processes to
acquire it.
@result		True if successful; otherwise false.
@param[in]	inAppType		A 32-bit "four CC" value that helps identify the application that is releasing
its exclusive use of the device.
@param[in]	inProcessID		Specifies the OS-specific process identifier that uniquely identifies the running
process on the host machine that is releasing its exclusive use of the device
(see AJAProcess::GetPid).
@details	This method will fail if the specified application type or process ID values don't match those used
in the previous call to CNTV2DriverInterface::AcquireStreamForApplication.
@note		AJA recommends saving the device's ::NTV2EveryFrameTaskMode at the time
CNTV2DriverInterface::AcquireStreamForApplication is called, and restoring it after releasing
the device.
@see		CNTV2DriverInterface::AcquireStreamForApplication, \ref devicesharing
```

<a id="sym-428759"></a>

## CNTV2DriverInterface::SetStreamingApplication

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 554 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::SetStreamingApplication(const ULWord inAppType,const int32_t inProcessID)
```

Комментарий исходника

```
@brief		Sets the four-CC type and process ID of the application that should "own" the AJA device
(i.e. reserve it for exclusive use).
@result		True if successful; otherwise false.
@param[in]	inAppType		Specifies the 32-bit "four CC" value that helps identify the application that will
"own" the device.
@param[in]	inProcessID		Specifies the OS-specific process identifier of the host application process that
will "own" the device (see AJAProcess::GetPid).
@note		This function should only be used to forcibly set (or reset) the owning application after a crash or
other abnormal termination. In normal use, AJA recommends calling CNTV2DriverInterface::AcquireStreamForApplication
and CNTV2DriverInterface::ReleaseStreamForApplication (or their reference-counted equivalents).
@see		CNTV2DriverInterface::GetStreamingApplication, \ref devicesharing
```

<a id="sym-428760"></a>

## CNTV2DriverInterface::GetStreamingApplication

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 568 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::GetStreamingApplication(ULWord & outAppType,int32_t & outProcessID)
```

Комментарий исходника

```
@brief		Answers with the four-CC type and process ID of the application that currently "owns" the AJA device
(i.e. reserved it for exclusive use).
@result		True if successful; otherwise false.
@param[out]	outAppType		Receives the 32-bit "four CC" value of the application that currently "owns" the device.
@param[out]	outProcessID	Receives the OS-specific process identifier that uniquely identifies the running
application process on the host machine that currently "owns" the device
(see AJAProcess::GetPid).
@details	If the AJA retail agent (service) is controlling the device, the returned process ID will be zero,
and the returned app type will be <tt>NTV2_FOURCC('A','j','a','A')</tt>.
@see		CNTV2DriverInterface::SetStreamingApplication, \ref devicesharing
```

<a id="sym-428761"></a>

## CNTV2DriverInterface::ReadRP188Registers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 571 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ReadRP188Registers(const NTV2Channel inChannel,RP188_STRUCT * pRP188Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-428762"></a>

## CNTV2DriverInterface::GetHostName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 572 · function

```
AJA_VIRTUAL std::string CNTV2DriverInterface::GetHostName(void) const
```

Границы Ctags · строки 572–572

```
572 Возвращает IsRemote() ? _pRPCAPI->Name() : ""
```

<a id="sym-428763"></a>

## CNTV2DriverInterface::IsRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 573 · function

```
AJA_VIRTUAL bool CNTV2DriverInterface::IsRemote(void) const
```

Выбирает возвращаемое выражение по условию _pRPCAPI. При истинном условии вычисляется true, при ложном — false.

AST · строки 573–573

```
573 Возвращает _pRPCAPI ? true : false
```

<a id="sym-428764"></a>

## CNTV2DriverInterface::GetDescription

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 577 · prototype

```
AJA_VIRTUAL std::string CNTV2DriverInterface::GetDescription(void) const
```

Комментарий исходника

```
@return		String containing remote device description.
```

<a id="sym-428765"></a>

## CNTV2DriverInterface::GetNubProtocolVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 579 · function

```
AJA_VIRTUAL NTV2NubProtocolVersion CNTV2DriverInterface::GetNubProtocolVersion(void) const
```

AST · строки 579–579

```
579 Возвращает 0
```

<a id="sym-428766"></a>

## CNTV2DriverInterface::ConnectParams

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 584 · prototype

```
NTV2Dictionary CNTV2DriverInterface::ConnectParams(void) const
```

Комментарий исходника

```
@return		Const reference to my connection parameters dictionary (currently valid only for remote/software devices).
```

<a id="sym-428767"></a>

## CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 589 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED(bool SuspendAudio (void))
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 589–589

```
589 Возвращает true
```

<a id="sym-428768"></a>

## CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 590 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED(bool ResumeAudio (const ULWord inFBSize))
```

AST · строки 590–590

```
590 Операция — (void) inFBSize
590 Возвращает true
```

<a id="sym-428769"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 592 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool MapFrameBuffers (void))
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 592–592

```
592 Возвращает false
```

<a id="sym-428770"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 593 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool UnmapFrameBuffers (void))
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 593–593

```
593 Возвращает true
```

<a id="sym-428771"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 594 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool MapRegisters (void))
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 594–594

```
594 Возвращает false
```

<a id="sym-428772"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 595 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool UnmapRegisters (void))
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 595–595

```
595 Возвращает true
```

<a id="sym-428773"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 596 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool MapXena2Flash (void))
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 596–596

```
596 Возвращает false
```

<a id="sym-428774"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 597 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool UnmapXena2Flash (void))
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 597–597

```
597 Возвращает true
```

<a id="sym-428775"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 599 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool DmaUnlock (void))
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 599–599

```
599 Возвращает false
```

<a id="sym-428776"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 600 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool CompleteMemoryForDMA (ULWord * pHostBuffer))
```

AST · строки 600–600

```
600 Операция — (void)pHostBuffer
600 Возвращает false
```

<a id="sym-428777"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 601 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool PrepareMemoryForDMA (ULWord * pHostBuffer,const ULWord inNumBytes))
```

AST · строки 601–601

```
601 Операция — (void)pHostBuffer
601 Операция — (void)inNumBytes
601 Возвращает false
```

<a id="sym-428778"></a>

## CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 602 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED(bool GetInterruptCount (const INTERRUPT_ENUMS eInt,ULWord * pCnt))
```

AST · строки 602–602

```
602 Возвращает pCnt ? GetInterruptCount(eInt, *pCnt) : false
```

<a id="sym-428779"></a>

## CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 603 · prototype

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED(bool ReadRegisterMulti (const ULWord numRegs,ULWord * pOutWhichRegFailed,NTV2RegInfo aRegs[]))
```

[Одноимённые определения макроса](macros.md#macro-1590)

<a id="sym-428780"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 604 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(ULWord GetPCISlotNumber (void)const)
```

AST · строки 604–604

```
604 Возвращает _pciSlot
```

<a id="sym-428781"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 605 · prototype

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(Word SleepMs (const LWord msec))
```

[Одноимённые определения макроса](macros.md#macro-1587)

<a id="sym-428782"></a>

## CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 606 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_SHOULD_BE_DEPRECATED(ULWord GetAudioFrameBufferNumber (void)const)
```

AST · строки 606–606

```
606 Возвращает GetNumFrameBuffers() - 1
```

<a id="sym-428783"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 609 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool SetDefaultDeviceForPID (const int32_t procID))
```

AST · строки 609–609

```
609 Операция — (void)procID
609 Возвращает false
```

<a id="sym-428784"></a>

## CNTV2DriverInterface::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 610 · function

```
AJA_VIRTUAL CNTV2DriverInterface::NTV2_DEPRECATED_f(bool IsDefaultDeviceForPID (const int32_t procID))
```

AST · строки 610–610

```
610 Операция — (void)procID
610 Возвращает false
```

<a id="sym-428785"></a>

## CNTV2DriverInterface::GetRecordedRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 618 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::GetRecordedRegisterWrites(NTV2RegisterWrites & outRegWrites) const
```

Комментарий исходника

```
@{
```

<a id="sym-428786"></a>

## CNTV2DriverInterface::StartRecordRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 619 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::StartRecordRegisterWrites(const bool inSkipActualWrites=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-428787"></a>

## CNTV2DriverInterface::IsRecordingRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 620 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::IsRecordingRegisterWrites(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-428788"></a>

## CNTV2DriverInterface::StopRecordRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 621 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::StopRecordRegisterWrites(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428789"></a>

## CNTV2DriverInterface::PauseRecordRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 622 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::PauseRecordRegisterWrites(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428790"></a>

## CNTV2DriverInterface::ResumeRecordRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 623 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ResumeRecordRegisterWrites(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428791"></a>

## CNTV2DriverInterface::GetNumRecordedRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 624 · prototype

```
AJA_VIRTUAL ULWord CNTV2DriverInterface::GetNumRecordedRegisterWrites(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-428792"></a>

## CNTV2DriverInterface::OpenRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 636 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::OpenRemote(const NTV2DeviceSpecParser & inSpec)
```

Комментарий исходника

```
@brief		Peforms the housekeeping details of opening the remote/virtual device using the given specParser.
@param[in]	inSpec	Specifies a valid NTV2DeviceSpecParser that has successfully parsed a remote device URL spec.
@result		True if successful; otherwise false.
```

<a id="sym-428793"></a>

## CNTV2DriverInterface::CloseRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 637 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::CloseRemote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428794"></a>

## CNTV2DriverInterface::OpenLocalPhysical

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 638 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::OpenLocalPhysical(const UWord inDeviceIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-428795"></a>

## CNTV2DriverInterface::CloseLocalPhysical

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 639 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::CloseLocalPhysical(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428796"></a>

## CNTV2DriverInterface::ParseFlashHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 640 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ParseFlashHeader(BITFILE_INFO_STRUCT & outBitfileInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-428797"></a>

## CNTV2DriverInterface::GetBoolParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 641 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::GetBoolParam(const ULWord inParamID,ULWord & outValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-428798"></a>

## CNTV2DriverInterface::GetNumericParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 642 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::GetNumericParam(const ULWord inParamID,ULWord & outValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-428799"></a>

## CNTV2DriverInterface::GetRegInfoForBoolParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 650 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::GetRegInfoForBoolParam(const NTV2BoolParamID inParamID,NTV2RegInfo & outRegInfo)
```

Комментарий исходника

```
@brief		Answers with the NTV2RegInfo of the register associated with the given boolean (i.e., "Can Do") device feature.
@param[in]	inParamID		Specifies the device features parameter of interest.
@param[out] outRegInfo		Receives the associated NTV2RegInfo.
@return		True if successful; otherwise false.
```

<a id="sym-428800"></a>

## CNTV2DriverInterface::GetRegInfoForNumericParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 657 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::GetRegInfoForNumericParam(const NTV2NumericParamID inParamID,NTV2RegInfo & outRegInfo)
```

Комментарий исходника

```
@brief		Answers with the NTV2RegInfo of the register associated with the given numeric (i.e., "Get Num") device feature.
@param[in]	inParamID		Specifies the device features parameter of interest.
@param[out] outRegInfo		Receives the associated NTV2RegInfo.
@return		True if successful; otherwise false.
```

<a id="sym-428801"></a>

## CNTV2DriverInterface::BumpEventCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 663 · prototype

```
AJA_VIRTUAL void CNTV2DriverInterface::BumpEventCount(const INTERRUPT_ENUMS eInterruptType)
```

Комментарий исходника

```
@brief		Atomically increments the event count tally for the given interrupt type.
@param[in]	eInterruptType	Specifies the interrupt type of interest.
```

<a id="sym-428802"></a>

## CNTV2DriverInterface::FinishOpen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 668 · prototype

```
AJA_VIRTUAL void CNTV2DriverInterface::FinishOpen(void)
```

Комментарий исходника

```
@brief		Initializes my member variables after a successful Open.
```

<a id="sym-428803"></a>

## CNTV2DriverInterface::ReadFlashULWord

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverinterface.h, строка 669 · prototype

```
AJA_VIRTUAL bool CNTV2DriverInterface::ReadFlashULWord(const ULWord inAddress,ULWord & outValue,const ULWord inRetryCount=1000)
```

Реализация для этой записи пока не установлена.

<a id="sym-428804"></a>

## SetVirtualProcampRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverprocamp.h, строка 36 · prototype

```
bool SetVirtualProcampRegister(VirtualRegisterNum virtualRegisterNum,ULWord value,VirtualProcAmpRegisters * regs)
```

Реализация для этой записи пока не установлена.

<a id="sym-428805"></a>

## GetVirtualProcampRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverprocamp.h, строка 40 · prototype

```
bool GetVirtualProcampRegister(VirtualRegisterNum virtualRegisterNum,ULWord * value,VirtualProcAmpRegisters * regs)
```

Реализация для этой записи пока не установлена.

<a id="sym-428806"></a>

## WriteHardwareProcampRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverprocamp.h, строка 46 · prototype

```
bool WriteHardwareProcampRegister(ULWord inDeviceIndex,NTV2DeviceID deviceID,VirtualRegisterNum virtualRegisterNum,ULWord value,HardwareProcAmpRegisterImage * hwRegImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-428807"></a>

## RestoreHardwareProcampRegisters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverprocamp.h, строка 52 · prototype

```
bool RestoreHardwareProcampRegisters(ULWord inDeviceIndex,NTV2DeviceID deviceID,VirtualProcAmpRegisters * regs,HardwareProcAmpRegisterImage * hwRegImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-428808"></a>

## I2CWriteDataSingle

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverprocamp.h, строка 57 · prototype

```
bool I2CWriteDataSingle(ULWord inDeviceIndex,UByte I2CAddress,UByte I2CData)
```

Реализация для этой записи пока не установлена.

<a id="sym-428809"></a>

## I2CWriteDataDoublet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2driverprocamp.h, строка 59 · prototype

```
bool I2CWriteDataDoublet(ULWord inDeviceIndex,UByte I2CAddress1,UByte I2CData1,UByte I2CAddress2,UByte I2CData2)
```

Реализация для этой записи пока не установлена.

<a id="sym-428810"></a>

## CNTV2EnhancedCSC::CNTV2EnhancedCSC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 70 · function

```
CNTV2EnhancedCSC::CNTV2EnhancedCSC()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-428811"></a>

## CNTV2EnhancedCSC::~CNTV2EnhancedCSC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 71 · function

```
CNTV2EnhancedCSC::~CNTV2EnhancedCSC()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-428812"></a>

## CNTV2EnhancedCSC::Matrix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 76 · function

```
CNTV2CSCMatrix & CNTV2EnhancedCSC::Matrix(void)
```

Границы Ctags · строки 76–76

```
76 Возвращает mMatrix
```

<a id="sym-428813"></a>

## CNTV2EnhancedCSC::Matrix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 77 · function

```
const CNTV2CSCMatrix & CNTV2EnhancedCSC::Matrix(void) const
```

Границы Ctags · строки 77–77

```
77 Возвращает mMatrix
```

<a id="sym-428814"></a>

## CNTV2EnhancedCSC::SetInputPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 79 · prototype

```
bool CNTV2EnhancedCSC::SetInputPixelFormat(const NTV2EnhancedCSCPixelFormat inPixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-428815"></a>

## CNTV2EnhancedCSC::GetInputPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 80 · function

```
NTV2EnhancedCSCPixelFormat CNTV2EnhancedCSC::GetInputPixelFormat(void) const
```

AST · строки 80–80

```
80 Возвращает mInputPixelFormat
```

<a id="sym-428816"></a>

## CNTV2EnhancedCSC::SetOutputPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 82 · prototype

```
bool CNTV2EnhancedCSC::SetOutputPixelFormat(const NTV2EnhancedCSCPixelFormat inPixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-428817"></a>

## CNTV2EnhancedCSC::GetOutputPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 83 · function

```
NTV2EnhancedCSCPixelFormat CNTV2EnhancedCSC::GetOutputPixelFormat(void) const
```

AST · строки 83–83

```
83 Возвращает mOutputPixelFormat
```

<a id="sym-428818"></a>

## CNTV2EnhancedCSC::SetChromaFilterSelect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 85 · prototype

```
bool CNTV2EnhancedCSC::SetChromaFilterSelect(const NTV2EnhancedCSCChromaFilterSelect inChromaFilterSelect)
```

Реализация для этой записи пока не установлена.

<a id="sym-428819"></a>

## CNTV2EnhancedCSC::GetChromaFilterSelect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 86 · function

```
NTV2EnhancedCSCChromaFilterSelect CNTV2EnhancedCSC::GetChromaFilterSelect(void) const
```

AST · строки 86–86

```
86 Возвращает mChromaFilterSelect
```

<a id="sym-428820"></a>

## CNTV2EnhancedCSC::SetChromaEdgeControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 88 · prototype

```
bool CNTV2EnhancedCSC::SetChromaEdgeControl(const NTV2EnhancedCSCChromaEdgeControl inChromaEdgeControl)
```

Реализация для этой записи пока не установлена.

<a id="sym-428821"></a>

## CNTV2EnhancedCSC::GetChromaEdgeControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 89 · function

```
NTV2EnhancedCSCChromaEdgeControl CNTV2EnhancedCSC::GetChromaEdgeControl(void) const
```

AST · строки 89–89

```
89 Возвращает mChromaEdgeControl
```

<a id="sym-428822"></a>

## CNTV2EnhancedCSC::SetKeySource

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 91 · prototype

```
bool CNTV2EnhancedCSC::SetKeySource(const NTV2EnhancedCSCKeySource inKeySource)
```

Реализация для этой записи пока не установлена.

<a id="sym-428823"></a>

## CNTV2EnhancedCSC::GetKeySource

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 92 · function

```
NTV2EnhancedCSCKeySource CNTV2EnhancedCSC::GetKeySource(void) const
```

AST · строки 92–92

```
92 Возвращает mKeySource
```

<a id="sym-428824"></a>

## CNTV2EnhancedCSC::SetKeyOutputRange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 94 · prototype

```
bool CNTV2EnhancedCSC::SetKeyOutputRange(const NTV2EnhancedCSCKeyOutputRange inKeyOutputRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-428825"></a>

## CNTV2EnhancedCSC::GetKeyOutputRange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 95 · function

```
NTV2EnhancedCSCKeyOutputRange CNTV2EnhancedCSC::GetKeyOutputRange(void) const
```

AST · строки 95–95

```
95 Возвращает mKeyOutputRange
```

<a id="sym-428826"></a>

## CNTV2EnhancedCSC::SetKeyInputOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 97 · prototype

```
bool CNTV2EnhancedCSC::SetKeyInputOffset(const int16_t inKeyInputOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-428827"></a>

## CNTV2EnhancedCSC::GetKeyInputOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 98 · function

```
int16_t CNTV2EnhancedCSC::GetKeyInputOffset(void) const
```

AST · строки 98–98

```
98 Возвращает mKeyInputOffset
```

<a id="sym-428828"></a>

## CNTV2EnhancedCSC::SetKeyOutputOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 100 · prototype

```
bool CNTV2EnhancedCSC::SetKeyOutputOffset(const uint16_t inKeyOutputOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-428829"></a>

## CNTV2EnhancedCSC::GetKeyOutputOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 101 · function

```
uint16_t CNTV2EnhancedCSC::GetKeyOutputOffset(void) const
```

AST · строки 101–101

```
101 Возвращает mKeyOutputOffset
```

<a id="sym-428830"></a>

## CNTV2EnhancedCSC::SetKeyGain

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 103 · prototype

```
bool CNTV2EnhancedCSC::SetKeyGain(const double inKeyGain)
```

Реализация для этой записи пока не установлена.

<a id="sym-428831"></a>

## CNTV2EnhancedCSC::GetKeyGain

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 104 · function

```
double CNTV2EnhancedCSC::GetKeyGain(void) const
```

AST · строки 104–104

```
104 Возвращает mKeyGain
```

<a id="sym-428832"></a>

## CNTV2EnhancedCSC::SendToHardware

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 106 · prototype

```
bool CNTV2EnhancedCSC::SendToHardware(CNTV2Card & inDevice,const NTV2Channel inChannel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-428833"></a>

## CNTV2EnhancedCSC::GetFromHardware

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2enhancedcsc.h, строка 107 · prototype

```
bool CNTV2EnhancedCSC::GetFromHardware(CNTV2Card & inDevice,const NTV2Channel inChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-428834"></a>

## FloatToFixed

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2fixed.h, строка 49 · function

```
Fixed_ FloatToFixed(float inFlt)
```

AST · строки 49–52

```
51 Возвращает (Fixed_)(inFlt * (float)FIXED_ONE)
```

<a id="sym-428835"></a>

## FixedToFloat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2fixed.h, строка 54 · function

```
float FixedToFloat(Fixed_ inFix)
```

AST · строки 54–57

```
56 Возвращает ((float)inFix/(float)65536.0)
```

<a id="sym-428836"></a>

## FixedRound

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2fixed.h, строка 60 · function

```
Word FixedRound(Fixed_ inFix)
```

AST · строки 60–73

```
62 Объявляет — Word retValue;
64 Если ( inFix < 0 )
66   Записывает в retValue значение (Word)(-((-inFix+0x8000)>>16))
68 Иначе
70   Записывает в retValue значение (Word)((inFix + 0x8000)>>16)
72 Возвращает retValue
```

<a id="sym-428837"></a>

## FixedFrac

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2fixed.h, строка 75 · function

```
Fixed_ FixedFrac(Fixed_ inFix)
```

AST · строки 75–89

```
77 Объявляет — Fixed_ retValue;
79 Если ( inFix < 0 )
81   Записывает в retValue значение -inFix&0xFFFF
83 Иначе
85   Записывает в retValue значение inFix&0xFFFF
88 Возвращает retValue
```

<a id="sym-428838"></a>

## FixedTrunc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2fixed.h, строка 91 · function

```
Fixed_ FixedTrunc(Fixed_ inFix)
```

AST · строки 91–94

```
93 Возвращает (inFix>>16)
```

<a id="sym-428839"></a>

## FixedMix

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2fixed.h, строка 96 · function

```
Word FixedMix(Word min,Word max,Fixed_ mixer)
```

AST · строки 96–101

```
98 Объявляет — Fixed_ result = (max-min)*mixer+min;
100 Возвращает FixedRound(result)
```

<a id="sym-428840"></a>

## NTV2PrintRasterLineOffsets

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 33 · prototype

```
AJAExport std::ostream & NTV2PrintRasterLineOffsets(const NTV2RasterLineOffsets & inObj,std::ostream & inOutStream=std::cout)
```

Комментарий исходника

```
@brief		Streams a human-readable dump of the given NTV2RasterLineOffsets sequence into the specified output stream.
@param[in]	inObj			Specifies the NTV2RasterLineOffsets to be streamed to the output stream.
@param		inOutStream		Specifies the output stream to receive the dump. Defaults to std::cout.
@return		A non-constant reference to the given output stream.
```

<a id="sym-428841"></a>

## NTV2FormatDescriptor::NTV2FormatDescriptor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 51 · prototype

```
NTV2FormatDescriptor::NTV2FormatDescriptor()
```

Комментарий исходника

```
@brief	My default constructor initializes me in an "invalid" state.
```

<a id="sym-428842"></a>

## NTV2FormatDescriptor::NTV2FormatDescriptor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 63 · prototype

```
NTV2FormatDescriptor::NTV2FormatDescriptor(const ULWord inNumLines,const ULWord inNumPixels,const ULWord inLinePitch,const ULWord in1stActiveLine=0,const UByte inNumLumaBits=0,const UByte inNumChromaBits=0,const UByte inNumAlphaBits=0)
```

Комментарий исходника

```
@brief	Construct from line and pixel count, plus line pitch.
@param[in]	inNumLines		Specifies the total number of lines.
@param[in]	inNumPixels		Specifies the total number of pixels.
@param[in]	inLinePitch		Specifies the line pitch as the number of 32-bit words per line.
@param[in]	in1stActiveLine	Optionally specifies the first active line of video, where zero is the first (top) line. Defaults to zero.
@param[in]	inNumLumaBits	Optionally specifies the number of luma bits. Defaults to zero.
@param[in]	inNumChromaBits	Optionally specifies the number of chroma bits. Defaults to zero.
@param[in]	inNumAlphaBits	Optionally specifies the number of alpha bits. Defaults to zero.
```

<a id="sym-428843"></a>

## NTV2FormatDescriptor::NTV2FormatDescriptor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 77 · prototype

```
NTV2FormatDescriptor::NTV2FormatDescriptor(const NTV2Standard inStandard,const NTV2FrameBufferFormat inFrameBufferFormat,const NTV2VANCMode inVancMode=NTV2_VANCMODE_OFF)
```

Комментарий исходника

```
@brief		Constructs me from the given video standard, pixel format, and VANC settings.
@param[in]	inStandard				Specifies the video standard being used.
@param[in]	inFrameBufferFormat		Specifies the pixel format of the frame buffer.
@param[in]	inVancMode				Specifies the VANC mode. Defaults to OFF.
```

<a id="sym-428844"></a>

## NTV2FormatDescriptor::NTV2FormatDescriptor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 87 · prototype

```
NTV2FormatDescriptor::NTV2FormatDescriptor(const NTV2VideoFormat inVideoFormat,const NTV2FrameBufferFormat inFrameBufferFormat,const NTV2VANCMode inVancMode=NTV2_VANCMODE_OFF)
```

Комментарий исходника

```
@brief		Constructs me from the given video format, pixel format and VANC settings.
@param[in]	inVideoFormat			Specifies the video format being used.
@param[in]	inFrameBufferFormat		Specifies the pixel format of the frame buffer.
@param[in]	inVancMode				Specifies the VANC mode.
```

<a id="sym-428845"></a>

## NTV2FormatDescriptor::NTV2FormatDescriptor

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 99 · prototype

```
NTV2FormatDescriptor::NTV2FormatDescriptor(const NTV2FrameSize & inRasterSize,const NTV2PixelFormat inPixelFormat,const NTV2VANCMode inVancMode=NTV2_VANCMODE_OFF)
```

Комментарий исходника

```
@brief		Constructs me from the given video format, pixel format and VANC settings.
@param[in]	inRasterSize	Specifies the raster dimensions. 
@param[in]	inPixelFormat	Specifies the pixel format of the frame buffer.
@param[in]	inVancMode		Specifies the VANC mode. If NTV2_VANCMODE_TALL or NTV2_VANCMODE_TALLER,
"inRasterSize" must match a "tall" or "taller" NTV2FrameGeometry.
@note		Invalid or conflicting parameters will construct an invalid descriptor.
```

<a id="sym-428846"></a>

## NTV2FormatDescriptor::IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 112 · function

```
bool NTV2FormatDescriptor::IsValid(void) const
```

AST · строки 112–113

```
112 Возвращает numLines && numPixels && mNumPlanes && mLinePitch[0] && (mNumBitsLuma || mNumBitsChroma)
```

<a id="sym-428847"></a>

## NTV2FormatDescriptor::IsVANC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 114 · function

```
bool NTV2FormatDescriptor::IsVANC(void) const
```

AST · строки 114–114

```
114 Возвращает GetFirstActiveLine() > 0
```

<a id="sym-428848"></a>

## NTV2FormatDescriptor::IsPlanar

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 115 · function

```
bool NTV2FormatDescriptor::IsPlanar(void) const
```

AST · строки 115–115

```
115 Возвращает GetNumPlanes() > 1 || NTV2_IS_FBF_PLANAR (mPixelFormat)
```

<a id="sym-428849"></a>

## NTV2FormatDescriptor::GetVerticalSampleRatio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 124 · prototype

```
ULWord NTV2FormatDescriptor::GetVerticalSampleRatio(const UWord inPlaneIndex0=0) const
```

Комментарий исходника

```
@return		The number of samples spanned per sample used, usually 1 for most formats.
Returns zero if an invalid plane is specified.
@param[in]	inPlaneIndex0		Specifies the plane of interest. Defaults to zero.
@note		Used for asymmetric vertical sampling, such as 3-plane 4:2:0 formats, where
the returned value is 1 for the Y plane, and 2 for the Cb/Cr planes.
```

<a id="sym-428850"></a>

## NTV2FormatDescriptor::GetTotalRasterBytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 132 · function

```
ULWord NTV2FormatDescriptor::GetTotalRasterBytes(const UWord inPlaneIndex0=0) const
```

AST · строки 132–135

```
133 Объявляет — const ULWord vSamp(GetVerticalSampleRatio(inPlaneIndex0));
134 Возвращает vSamp ? (GetFullRasterHeight() * GetBytesPerRow(inPlaneIndex0) / vSamp) : 0
```

<a id="sym-428851"></a>

## NTV2FormatDescriptor::GetTotalBytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 140 · prototype

```
ULWord NTV2FormatDescriptor::GetTotalBytes(void) const
```

Комментарий исходника

```
@return		The total number of bytes required to hold the raster, including any VANC, and all planes of planar formats.
```

<a id="sym-428852"></a>

## NTV2FormatDescriptor::GetVideoWriteSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 146 · prototype

```
ULWord NTV2FormatDescriptor::GetVideoWriteSize(ULWord inPageSize=4096UL) const
```

Комментарий исходника

```
@return		The result of GetTotalBytes rounded up to the nearest page size.
@param[in]	inPageSize		Optionally specifies the page size to use. Defaults to 4096 (4K) bytes.
```

<a id="sym-428853"></a>

## NTV2FormatDescriptor::GetVisibleRasterBytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 152 · function

```
ULWord NTV2FormatDescriptor::GetVisibleRasterBytes(const UWord inPlaneIndex0=0) const
```

AST · строки 152–152

```
152 Возвращает GetVisibleRasterHeight() * GetBytesPerRow(inPlaneIndex0)
```

<a id="sym-428854"></a>

## NTV2FormatDescriptor::GetBytesPerRow

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 158 · function

```
ULWord NTV2FormatDescriptor::GetBytesPerRow(const UWord inPlaneIndex0=0) const
```

AST · строки 158–158

```
158 Возвращает inPlaneIndex0 < mNumPlanes ? mLinePitch[inPlaneIndex0] : 0
```

<a id="sym-428855"></a>

## NTV2FormatDescriptor::GetRasterWidth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 160 · function

```
ULWord NTV2FormatDescriptor::GetRasterWidth(void) const
```

AST · строки 160–160

```
160 Возвращает numPixels
```

<a id="sym-428856"></a>

## NTV2FormatDescriptor::GetNumPlanes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 161 · function

```
UWord NTV2FormatDescriptor::GetNumPlanes(void) const
```

AST · строки 161–161

```
161 Возвращает mNumPlanes
```

<a id="sym-428857"></a>

## NTV2FormatDescriptor::PlaneToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 162 · prototype

```
std::string NTV2FormatDescriptor::PlaneToString(const UWord inPlaneIndex0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-428858"></a>

## NTV2FormatDescriptor::ByteOffsetToPlane

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 169 · prototype

```
UWord NTV2FormatDescriptor::ByteOffsetToPlane(const ULWord inByteOffset) const
```

Комментарий исходника

```
@return		The zero-based index number of the plane that contains the byte at the given offset,
or 0xFFFF if the offset is not within any plane in the buffer.
@param[in]	inByteOffset	The offset, in bytes, to the byte of interest in the frame.
```

<a id="sym-428859"></a>

## NTV2FormatDescriptor::ByteOffsetToRasterLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 176 · prototype

```
UWord NTV2FormatDescriptor::ByteOffsetToRasterLine(const ULWord inByteOffset) const
```

Комментарий исходника

```
@return		The zero-based index number of the raster line (row) that contains the byte at the given offset,
or 0xFFFF if the offset does not fall within any plane or line in the buffer.
@param[in]	inByteOffset	The offset, in bytes, to the byte of interest in the raster buffer.
```

<a id="sym-428860"></a>

## NTV2FormatDescriptor::IsAtLineStart

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 182 · prototype

```
bool NTV2FormatDescriptor::IsAtLineStart(ULWord inByteOffset) const
```

Комментарий исходника

```
@return		True if the given byte offset is at the start of a new raster line (row);  otherwise false.
@param[in]	inByteOffset	The offset, in bytes, to the byte of interest in the frame.
```

<a id="sym-428861"></a>

## NTV2FormatDescriptor::GetRasterHeight

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 188 · function

```
ULWord NTV2FormatDescriptor::GetRasterHeight(const bool inVisibleOnly=false) const
```

AST · строки 188–188

```
188 Возвращает inVisibleOnly ? GetVisibleRasterHeight() : GetFullRasterHeight()
```

<a id="sym-428862"></a>

## NTV2FormatDescriptor::GetFullRasterHeight

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 193 · function

```
ULWord NTV2FormatDescriptor::GetFullRasterHeight(void) const
```

AST · строки 193–193

```
193 Возвращает numLines
```

<a id="sym-428863"></a>

## NTV2FormatDescriptor::GetFirstActiveLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 198 · function

```
ULWord NTV2FormatDescriptor::GetFirstActiveLine(void) const
```

AST · строки 198–198

```
198 Возвращает firstActiveLine
```

<a id="sym-428864"></a>

## NTV2FormatDescriptor::GetVisibleRasterHeight

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 203 · function

```
ULWord NTV2FormatDescriptor::GetVisibleRasterHeight(void) const
```

AST · строки 203–203

```
203 Возвращает GetFullRasterHeight() - GetFirstActiveLine()
```

<a id="sym-428865"></a>

## NTV2FormatDescriptor::GetRowBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 214 · prototype

```
bool NTV2FormatDescriptor::GetRowBuffer(const NTV2Buffer & inFrameBuffer,NTV2Buffer & inOutRowBuffer,const ULWord inRowIndex0,const UWord inPlaneIndex0=0) const
```

Комментарий исходника

```
@brief		Answers with an NTV2Buffer that describes the given row (and plane) given the NTV2Buffer
that describes the frame buffer.
@param[in]	inFrameBuffer		Specifies the frame buffer (that includes all planes, if planar).
@param		inOutRowBuffer		Receives the NTV2Buffer that references the row (and plane) in the frame buffer.
@param[in]	inRowIndex0			Specifies the row of interest in the buffer, where zero is the topmost row.
@param[in]	inPlaneIndex0		Optionally specifies the plane of interest. Defaults to zero.
@return		True if successful;  otherwise false.
```

<a id="sym-428866"></a>

## NTV2FormatDescriptor::GetRowAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 223 · prototype

```
const void * NTV2FormatDescriptor::GetRowAddress(const void * pInStartAddress,const ULWord inRowIndex0,const UWord inPlaneIndex0=0) const
```

Комментарий исходника

```
@return		A pointer to the start of the given row in the given buffer, or NULL if row index is bad
(using my description of the buffer contents).
@param[in]	pInStartAddress		A pointer to the raster buffer.
@param[in]	inRowIndex0			Specifies the row of interest in the buffer, where zero is the topmost row.
@param[in]	inPlaneIndex0		Specifies the plane of interest. Defaults to zero.
```

<a id="sym-428867"></a>

## NTV2FormatDescriptor::GetWriteableRowAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 232 · prototype

```
void * NTV2FormatDescriptor::GetWriteableRowAddress(void * pInStartAddress,const ULWord inRowIndex0,const UWord inPlaneIndex0=0) const
```

Комментарий исходника

```
@return		A non-const pointer to the start of the given row in the given buffer, or NULL if row index is bad
(using my description of the buffer contents).
@param[in]	pInStartAddress		A non-const pointer to the raster buffer.
@param[in]	inRowIndex0			Specifies the row of interest in the buffer, where zero is the topmost row.
@param[in]	inPlaneIndex0		Specifies the plane of interest. Defaults to zero.
```

<a id="sym-428868"></a>

## NTV2FormatDescriptor::RasterLineToByteOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 241 · prototype

```
ULWord NTV2FormatDescriptor::RasterLineToByteOffset(const ULWord inRowIndex0,const UWord inPlaneIndex0=0) const
```

Комментарий исходника

```
@return		The absolute byte offset from the start of the frame buffer to the start of the given raster line
in the given plane (or 0xFFFFFFFF if the row and/or plane indexes are bad).
@note		This function assumes that the planes contiguously abut each other in memory, in ascending address order.
@param[in]	inRowIndex0			Specifies the row of interest in the buffer, where zero is the topmost row.
@param[in]	inPlaneIndex0		Specifies the plane of interest. Defaults to zero.
```

<a id="sym-428869"></a>

## NTV2FormatDescriptor::GetTopVisibleRowAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 248 · function

```
UByte * NTV2FormatDescriptor::GetTopVisibleRowAddress(UByte * pInStartAddress) const
```

AST · строки 248–248

```
248 Возвращает (UByte *) GetRowAddress (pInStartAddress, firstActiveLine)
```

<a id="sym-428870"></a>

## NTV2FormatDescriptor::GetFirstChangedRow

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 258 · prototype

```
bool NTV2FormatDescriptor::GetFirstChangedRow(const void * pInStartAddress1,const void * pInStartAddress2,ULWord & outFirstChangedRowNum) const
```

Комментарий исходника

```
@brief		Compares two buffers line-by-line (using my description of the buffer contents).
@param[in]	pInStartAddress1		A valid, non-NULL pointer to the start of the first raster buffer.
@param[in]	pInStartAddress2		A valid, non-NULL pointer to the start of the second raster buffer.
@param[out]	outFirstChangedRowNum	Receives the zero-based row number of the first row that's different,
or 0xFFFFFFFF if identical.
@return		True if successful;  otherwise false.
```

<a id="sym-428871"></a>

## NTV2FormatDescriptor::GetChangedLines

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 271 · prototype

```
bool NTV2FormatDescriptor::GetChangedLines(NTV2RasterLineOffsets & outDiffs,const void * pInBuffer1,const void * pInBuffer2,const ULWord inMaxLines=0) const
```

Комментарий исходника

```
@brief		Compares two buffers line-by-line (using my description of the buffer contents).
@param[out]	outDiffs	Receives the ordered sequence of line offsets of the lines that differed.
This will be empty if the two buffers are identical (or if an error occurs).
@param[in]	pInBuffer1	Specifies the non-NULL address of the first memory buffer whose contents are to be compared.
@param[in]	pInBuffer2	Specifies the non-NULL address of the second memory buffer whose contents are to be compared.
@param[in]	inMaxLines	Optionally specifies the maximum number of lines to compare. If zero, all lines are compared.
Defaults to zero (all lines).
@return		True if successful;  otherwise false.
@note		The buffers must be large enough to accommodate my video standard/format or else a memory access violation will occur.
```

<a id="sym-428872"></a>

## NTV2FormatDescriptor::GetFullRasterDimensions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 276 · prototype

```
NTV2FrameDimensions NTV2FormatDescriptor::GetFullRasterDimensions(void) const
```

Комментарий исходника

```
@return		The full-raster NTV2FrameDimensions (including VANC lines, if any).
```

<a id="sym-428873"></a>

## NTV2FormatDescriptor::GetVisibleRasterDimensions

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 281 · prototype

```
NTV2FrameDimensions NTV2FormatDescriptor::GetVisibleRasterDimensions(void) const
```

Комментарий исходника

```
@return		The visible NTV2FrameDimensions (excluding VANC lines, if any).
```

<a id="sym-428874"></a>

## NTV2FormatDescriptor::GetSMPTELineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 290 · prototype

```
bool NTV2FormatDescriptor::GetSMPTELineNumber(const ULWord inLineOffset,ULWord & outSMPTELine,bool & outIsField2) const
```

Комментарий исходника

```
@brief		Answers with the equivalent SMPTE line number for the given line offset into the frame buffer I describe.
@param[in]	inLineOffset	Specifies the zero-based line offset into the frame buffer that I describe.
@param[out]	outSMPTELine	Receives the equivalent SMPTE line number.
@param[out]	outIsField2		Receives true if the line number is associated with Field 2 (interlaced only); otherwise false.
@return		True if successful;  otherwise false.
```

<a id="sym-428875"></a>

## NTV2FormatDescriptor::GetLineOffsetFromSMPTELine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 298 · prototype

```
bool NTV2FormatDescriptor::GetLineOffsetFromSMPTELine(const ULWord inSMPTELine,ULWord & outLineOffset) const
```

Комментарий исходника

```
@brief		Answers with the equivalent line offset into the raster I describe for the given SMPTE line number.
@param[in]	inSMPTELine		Specifies the SMPTE line number.
@param[out]	outLineOffset	Receives the zero-based line offset into the raster I describe.
@return		True if successful;  otherwise false.
```

<a id="sym-428876"></a>

## NTV2FormatDescriptor::GetSegmentedXferInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 307 · prototype

```
NTV2SegmentedXferInfo & NTV2FormatDescriptor::GetSegmentedXferInfo(NTV2SegmentedXferInfo & inSegmentInfo,const bool inIsSource=true) const
```

Комментарий исходника

```
@brief		Sets the given ::NTV2SegmentedXferInfo to match my raster, as a source or destination.
@param		inSegmentInfo	Specifies the segmented transfer object to modify.
@param[in]	inIsSource		Specify 'true' (the default) to set the "source" aspect of the transfer
info object;  otherwise 'false' to set the "destination" aspect of it.
@return		A non-const reference to the ::NTV2SegmentedXferInfo object.
```

<a id="sym-428877"></a>

## NTV2FormatDescriptor::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 313 · prototype

```
bool NTV2FormatDescriptor::operator ==(const NTV2FormatDescriptor & inRHS) const
```

Комментарий исходника

```
@return	True if I'm equal to the given NTV2FormatDescriptor.
@param[in]	inRHS	The right-hand-side operand that I'll be compared with.
```

<a id="sym-428878"></a>

## NTV2FormatDescriptor::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 321 · prototype

```
std::ostream & NTV2FormatDescriptor::Print(std::ostream & inOutStream,const bool inDetailed=true) const
```

Комментарий исходника

```
@brief		Writes a human-readable description of me into the given output stream.
@param		inOutStream		The output stream to be written into.
@param[in]	inDetailed		If true (the default), writes a detailed description;  otherwise writes a brief one.
@return		The output stream I was handed.
```

<a id="sym-428879"></a>

## NTV2FormatDescriptor::PrintSMPTELineNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 330 · prototype

```
std::ostream & NTV2FormatDescriptor::PrintSMPTELineNumber(std::ostream & inOutStream,const ULWord inLineOffset,const bool inForTextMode=false) const
```

Комментарий исходника

```
@brief		Writes the given frame buffer line offset as a formatted SMPTE line number into the given output stream.
@param		inOutStream		The output stream to be written into.
@param[in]	inLineOffset	Specifies the zero-based line offset in the frame buffer.
@param[in]	inForTextMode	Defaults to false. If true, omits the space between the field indicator and the line number, and adds leading zeroes to line number.
@return		The output stream I was handed.
```

<a id="sym-428880"></a>

## NTV2FormatDescriptor::GetVideoStandard

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 332 · function

```
NTV2Standard NTV2FormatDescriptor::GetVideoStandard(void) const
```

AST · строки 332–332

```
332 Возвращает mStandard
```

<a id="sym-428881"></a>

## NTV2FormatDescriptor::GetVideoFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 333 · function

```
NTV2VideoFormat NTV2FormatDescriptor::GetVideoFormat(void) const
```

AST · строки 333–333

```
333 Возвращает mVideoFormat
```

<a id="sym-428882"></a>

## NTV2FormatDescriptor::GetPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 334 · function

```
NTV2FrameBufferFormat NTV2FormatDescriptor::GetPixelFormat(void) const
```

AST · строки 334–334

```
334 Возвращает mPixelFormat
```

<a id="sym-428883"></a>

## NTV2FormatDescriptor::GetVANCMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 335 · function

```
NTV2VANCMode NTV2FormatDescriptor::GetVANCMode(void) const
```

AST · строки 335–335

```
335 Возвращает mVancMode
```

<a id="sym-428884"></a>

## NTV2FormatDescriptor::IsSD

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 336 · function

```
bool NTV2FormatDescriptor::IsSD(void) const
```

AST · строки 336–336

```
336 Возвращает NTV2_IS_SD_VIDEO_FORMAT(GetVideoFormat()) || NTV2_IS_SD_STANDARD(GetVideoStandard())
```

<a id="sym-428885"></a>

## NTV2FormatDescriptor::IsHD

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 337 · function

```
bool NTV2FormatDescriptor::IsHD(void) const
```

AST · строки 337–337

```
337 Возвращает NTV2_IS_HD_VIDEO_FORMAT(GetVideoFormat()) || NTV2_IS_HD_STANDARD(GetVideoStandard())
```

<a id="sym-428886"></a>

## NTV2FormatDescriptor::IsUHD

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 338 · function

```
bool NTV2FormatDescriptor::IsUHD(void) const
```

AST · строки 338–338

```
338 Возвращает NTV2_IS_UHD_VIDEO_FORMAT(GetVideoFormat()) || NTV2_IS_UHD_STANDARD(GetVideoStandard())
```

<a id="sym-428887"></a>

## NTV2FormatDescriptor::Is4K

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 339 · function

```
bool NTV2FormatDescriptor::Is4K(void) const
```

AST · строки 339–339

```
339 Возвращает NTV2_IS_4K_VIDEO_FORMAT(GetVideoFormat()) || NTV2_IS_4K_STANDARD(GetVideoStandard())
```

<a id="sym-428888"></a>

## NTV2FormatDescriptor::IsUHD2

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 340 · function

```
bool NTV2FormatDescriptor::IsUHD2(void) const
```

AST · строки 340–340

```
340 Возвращает NTV2_IS_UHD2_VIDEO_FORMAT(GetVideoFormat()) || NTV2_IS_UHD2_STANDARD(GetVideoStandard())
```

<a id="sym-428889"></a>

## NTV2FormatDescriptor::Is8K

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 341 · function

```
bool NTV2FormatDescriptor::Is8K(void) const
```

AST · строки 341–341

```
341 Возвращает NTV2_IS_8K_VIDEO_FORMAT(GetVideoFormat()) || NTV2_IS_8K_STANDARD(GetVideoStandard())
```

<a id="sym-428890"></a>

## NTV2FormatDescriptor::IsQuadRaster

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 342 · function

```
bool NTV2FormatDescriptor::IsQuadRaster(void) const
```

AST · строки 342–342

```
342 Возвращает NTV2_IS_QUAD_STANDARD(mStandard) || NTV2_IS_4K_VIDEO_FORMAT(mVideoFormat)
```

<a id="sym-428891"></a>

## NTV2FormatDescriptor::IsTallVanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 343 · function

```
bool NTV2FormatDescriptor::IsTallVanc(void) const
```

Результат определяет оператор == для левого операнда mVancMode и правого операнда NTV2_VANCMODE_TALL.

AST · строки 343–343

```
343 Возвращает mVancMode == NTV2_VANCMODE_TALL
```

<a id="sym-428892"></a>

## NTV2FormatDescriptor::IsTallerVanc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 344 · function

```
bool NTV2FormatDescriptor::IsTallerVanc(void) const
```

Результат определяет оператор == для левого операнда mVancMode и правого операнда NTV2_VANCMODE_TALLER.

AST · строки 344–344

```
344 Возвращает mVancMode == NTV2_VANCMODE_TALLER
```

<a id="sym-428893"></a>

## NTV2FormatDescriptor::GetFrameGeometry

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 345 · function

```
NTV2FrameGeometry NTV2FormatDescriptor::GetFrameGeometry(void) const
```

AST · строки 345–345

```
345 Возвращает mFrameGeometry
```

<a id="sym-428894"></a>

## NTV2FormatDescriptor::GetNumBitsLuma

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 346 · function

```
UByte NTV2FormatDescriptor::GetNumBitsLuma(void) const
```

AST · строки 346–346

```
346 Возвращает mNumBitsLuma
```

<a id="sym-428895"></a>

## NTV2FormatDescriptor::GetNumBitsChroma

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 347 · function

```
UByte NTV2FormatDescriptor::GetNumBitsChroma(void) const
```

AST · строки 347–347

```
347 Возвращает mNumBitsChroma
```

<a id="sym-428896"></a>

## NTV2FormatDescriptor::GetNumBitsAlpha

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 348 · function

```
UByte NTV2FormatDescriptor::GetNumBitsAlpha(void) const
```

AST · строки 348–348

```
348 Возвращает mNumBitsAlpha
```

<a id="sym-428897"></a>

## NTV2FormatDescriptor::HasAlpha

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 349 · function

```
bool NTV2FormatDescriptor::HasAlpha(void) const
```

AST · строки 349–349

```
349 Возвращает IsValid() && GetNumBitsAlpha()
```

<a id="sym-428898"></a>

## NTV2FormatDescriptor::IsRGB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 350 · function

```
bool NTV2FormatDescriptor::IsRGB(void) const
```

AST · строки 350–350

```
350 Возвращает GetNumBitsLuma() ? false : true
```

<a id="sym-428899"></a>

## NTV2FormatDescriptor::Is2KFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 351 · prototype

```
bool NTV2FormatDescriptor::Is2KFormat(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-428900"></a>

## NTV2FormatDescriptor::IsSDFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 354 · function

```
bool NTV2FormatDescriptor::IsSDFormat(void) const
```

AST · строки 354–354

```
354 Возвращает NTV2_IS_SD_VIDEO_FORMAT(GetVideoFormat()) || NTV2_IS_SD_STANDARD(GetVideoStandard())
```

<a id="sym-428901"></a>

## NTV2FormatDescriptor::MakeInvalid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 356 · prototype

```
void NTV2FormatDescriptor::MakeInvalid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428902"></a>

## NTV2FormatDescriptor::SetPixelFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 360 · function

```
void NTV2FormatDescriptor::SetPixelFormat(const NTV2PixelFormat inPixFmt)
```

Выполняет присваивание mPixelFormat из inPixFmt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–360

```
360 Записывает в mPixelFormat значение inPixFmt
```

<a id="sym-428903"></a>

## NTV2FormatDescriptor::SetBitsPerComponent

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 361 · function

```
void NTV2FormatDescriptor::SetBitsPerComponent(const UByte inLuma,const UByte inChroma,const UByte inAlpha)
```

AST · строки 361–361

```
361 Записывает в mNumBitsLuma значение inLuma
361 Записывает в mNumBitsChroma значение inChroma
361 Записывает в mNumBitsAlpha значение inAlpha
```

<a id="sym-428904"></a>

## NTV2FormatDescriptor::FinalizePlanar

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 362 · prototype

```
void NTV2FormatDescriptor::FinalizePlanar(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-428905"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 393 · function

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2FormatDescriptor & inFormatDesc)
```

Границы Ctags · строки 393–393

```
393 Возвращает inFormatDesc.Print (inOutStream)
```

<a id="sym-428906"></a>

## UnpackLine_10BitYUVtoUWordSequence

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2formatdescriptor.h, строка 405 · prototype

```
AJAExport bool UnpackLine_10BitYUVtoUWordSequence(const void * pIn10BitYUVLine,const NTV2FormatDescriptor & inFormatDesc,UWordSequence & out16BitYUVLine)
```

Комментарий исходника

```
@brief		Unpacks a line of NTV2_FBF_10BIT_YCBCR video into 16-bit-per-component YUV data.
@param[in]	pIn10BitYUVLine		A valid, non-NULL pointer to the start of the line that contains the packed NTV2_FBF_10BIT_YCBCR data
to be converted.
@param[in]	inFormatDesc		Describes the raster.
@param[out]	out16BitYUVLine		Receives the unpacked 16-bit-per-component YUV data. The sequence is cleared before filling.
The UWord sequence will be Cb0, Y0, Cr0, Y1, Cb1, Y2, Cr1, Y3, Cb2, Y4, Cr2, Y5, . . .
@return		True if successful;  otherwise false.
```

<a id="sym-428907"></a>

## MacAddr::AsString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 32 · prototype

```
std::string MacAddr::AsString(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-428908"></a>

## CNTV2FlashProgress::CNTV2FlashProgress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 41 · function

```
CNTV2FlashProgress::CNTV2FlashProgress()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-428909"></a>

## CNTV2FlashProgress::~CNTV2FlashProgress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 42 · function

```
CNTV2FlashProgress::~CNTV2FlashProgress()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-428910"></a>

## CNTV2FlashProgress::UpdatePercentage

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 43 · function

```
bool CNTV2FlashProgress::UpdatePercentage(const size_t inPercentage)
```

AST · строки 43–43

```
43 Операция — (void) inPercentage
43 Возвращает true
```

<a id="sym-428911"></a>

## CNTV2KonaFlashProgram::CNTV2KonaFlashProgram

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 50 · prototype

```
CNTV2KonaFlashProgram::CNTV2KonaFlashProgram()
```

Вхождение вызова · строки 50–50

```
50 В теле другой функции вызывается CNTV2KonaFlashProgram(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-428912"></a>

## CNTV2KonaFlashProgram::CNTV2KonaFlashProgram

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 51 · prototype

```
CNTV2KonaFlashProgram::CNTV2KonaFlashProgram(const UWord boardNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-428913"></a>

## CNTV2KonaFlashProgram::~CNTV2KonaFlashProgram

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 52 · prototype

```
CNTV2KonaFlashProgram::~CNTV2KonaFlashProgram()
```

Реализация для этой записи пока не установлена.

<a id="sym-428914"></a>

## CNTV2KonaFlashProgram::FlashBlockIDToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 53 · prototype

```
std::string CNTV2KonaFlashProgram::FlashBlockIDToString(const FlashBlockID inID,const bool inShortDisplay=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-428915"></a>

## CNTV2KonaFlashProgram::SetBoard

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 56 · prototype

```
bool CNTV2KonaFlashProgram::SetBoard(uint32_t index=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-428916"></a>

## CNTV2KonaFlashProgram::ReadHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 57 · prototype

```
bool CNTV2KonaFlashProgram::ReadHeader(FlashBlockID flashBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-428917"></a>

## CNTV2KonaFlashProgram::ReadInfoString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 58 · prototype

```
bool CNTV2KonaFlashProgram::ReadInfoString()
```

Реализация для этой записи пока не установлена.

<a id="sym-428918"></a>

## CNTV2KonaFlashProgram::SetBitFile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 59 · prototype

```
bool CNTV2KonaFlashProgram::SetBitFile(const std::string & inBitfileName,std::ostream & outMsgs,const FlashBlockID blockNumber=AUTO_FLASHBLOCK)
```

Реализация для этой записи пока не установлена.

<a id="sym-428919"></a>

## CNTV2KonaFlashProgram::SetMCSFile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 60 · prototype

```
bool CNTV2KonaFlashProgram::SetMCSFile(const std::string & sMCSFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-428920"></a>

## CNTV2KonaFlashProgram::Program

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 61 · prototype

```
std::string CNTV2KonaFlashProgram::Program(bool fullVerify=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-428921"></a>

## CNTV2KonaFlashProgram::ProgramFromMCS

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 62 · prototype

```
bool CNTV2KonaFlashProgram::ProgramFromMCS(bool verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-428922"></a>

## CNTV2KonaFlashProgram::ProgramSOC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 63 · prototype

```
bool CNTV2KonaFlashProgram::ProgramSOC(bool verify=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-428923"></a>

## CNTV2KonaFlashProgram::ProgramCustom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 64 · prototype

```
bool CNTV2KonaFlashProgram::ProgramCustom(const std::string & sCustomFileName,const uint32_t addr,std::ostream & outMsgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-428924"></a>

## CNTV2KonaFlashProgram::ProgramKonaxMB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 65 · prototype

```
bool CNTV2KonaFlashProgram::ProgramKonaxMB(const std::string & sCustomFileName,const uint32_t addr,std::ostream & outMsgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-428925"></a>

## CNTV2KonaFlashProgram::EraseBlock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 66 · prototype

```
bool CNTV2KonaFlashProgram::EraseBlock(FlashBlockID blockNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-428926"></a>

## CNTV2KonaFlashProgram::EraseChip

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 67 · prototype

```
bool CNTV2KonaFlashProgram::EraseChip(UWord chip=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-428927"></a>

## CNTV2KonaFlashProgram::CreateSRecord

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 68 · prototype

```
bool CNTV2KonaFlashProgram::CreateSRecord(bool bChangeEndian)
```

Реализация для этой записи пока не установлена.

<a id="sym-428928"></a>

## CNTV2KonaFlashProgram::CreateEDIDIntelRecord

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 69 · prototype

```
bool CNTV2KonaFlashProgram::CreateEDIDIntelRecord()
```

Реализация для этой записи пока не установлена.

<a id="sym-428929"></a>

## CNTV2KonaFlashProgram::SetQuietMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 70 · prototype

```
void CNTV2KonaFlashProgram::SetQuietMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-428930"></a>

## CNTV2KonaFlashProgram::VerifyFlash

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 71 · prototype

```
bool CNTV2KonaFlashProgram::VerifyFlash(FlashBlockID flashBlockNumber,bool fullVerify=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-428931"></a>

## CNTV2KonaFlashProgram::ReadFlash

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 72 · prototype

```
bool CNTV2KonaFlashProgram::ReadFlash(NTV2Buffer & outBuffer,const FlashBlockID flashID,CNTV2FlashProgress & inFlashProgress=CNTV2FlashProgress::nullUpdater)
```

Реализация для этой записи пока не установлена.

<a id="sym-428932"></a>

## CNTV2KonaFlashProgram::SetBankSelect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 73 · prototype

```
bool CNTV2KonaFlashProgram::SetBankSelect(BankSelect bankNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-428933"></a>

## CNTV2KonaFlashProgram::SetFlashBlockIDBank

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 74 · prototype

```
bool CNTV2KonaFlashProgram::SetFlashBlockIDBank(FlashBlockID blockID)
```

Реализация для этой записи пока не установлена.

<a id="sym-428934"></a>

## CNTV2KonaFlashProgram::ROMHasBankSelect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 75 · prototype

```
bool CNTV2KonaFlashProgram::ROMHasBankSelect()
```

Реализация для этой записи пока не установлена.

<a id="sym-428935"></a>

## CNTV2KonaFlashProgram::ReadBankSelect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 76 · prototype

```
uint32_t CNTV2KonaFlashProgram::ReadBankSelect()
```

Реализация для этой записи пока не установлена.

<a id="sym-428936"></a>

## CNTV2KonaFlashProgram::SetMBReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 77 · prototype

```
bool CNTV2KonaFlashProgram::SetMBReset()
```

Реализация для этой записи пока не установлена.

<a id="sym-428937"></a>

## CNTV2KonaFlashProgram::IsInstalledFWRunning

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 78 · prototype

```
bool CNTV2KonaFlashProgram::IsInstalledFWRunning(bool & outIsRunning,std::ostream & outErrorMsgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-428938"></a>

## CNTV2KonaFlashProgram::WriteCommand

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 79 · prototype

```
bool CNTV2KonaFlashProgram::WriteCommand(_FLASH_COMMAND inCommand)
```

Реализация для этой записи пока не установлена.

<a id="sym-428939"></a>

## CNTV2KonaFlashProgram::GetDesignName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 81 · function

```
std::string CNTV2KonaFlashProgram::GetDesignName(void) const
```

Возвращает результат _parser.DesignName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает _parser.DesignName()
```

<a id="sym-428940"></a>

## CNTV2KonaFlashProgram::GetPartName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 82 · function

```
std::string CNTV2KonaFlashProgram::GetPartName(void) const
```

Возвращает результат _parser.PartName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает _parser.PartName()
```

<a id="sym-428941"></a>

## CNTV2KonaFlashProgram::GetDate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 83 · function

```
std::string CNTV2KonaFlashProgram::GetDate(void) const
```

Возвращает результат _parser.Date без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает _parser.Date()
```

<a id="sym-428942"></a>

## CNTV2KonaFlashProgram::GetTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 84 · function

```
std::string CNTV2KonaFlashProgram::GetTime(void) const
```

Возвращает результат _parser.Time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает _parser.Time()
```

<a id="sym-428943"></a>

## CNTV2KonaFlashProgram::Parser

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 85 · function

```
const NTV2BitfileHeaderParser & CNTV2KonaFlashProgram::Parser(void) const
```

Границы Ctags · строки 85–85

```
85 Возвращает _parser
```

<a id="sym-428944"></a>

## CNTV2KonaFlashProgram::GetNumBytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 86 · function

```
uint32_t CNTV2KonaFlashProgram::GetNumBytes(void) const
```

AST · строки 86–86

```
86 Возвращает _numBytes
```

<a id="sym-428945"></a>

## CNTV2KonaFlashProgram::GetMCSInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 87 · function

```
const std::string & CNTV2KonaFlashProgram::GetMCSInfo(void) const
```

Границы Ctags · строки 87–87

```
87 Возвращает _mcsInfo
```

<a id="sym-428946"></a>

## CNTV2KonaFlashProgram::ParsePartitionFromFileLines

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 88 · prototype

```
void CNTV2KonaFlashProgram::ParsePartitionFromFileLines(uint32_t address,uint16_t & partitionOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-428947"></a>

## CNTV2KonaFlashProgram::CreateBankRecord

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 89 · prototype

```
bool CNTV2KonaFlashProgram::CreateBankRecord(BankSelect bankID)
```

Реализация для этой записи пока не установлена.

<a id="sym-428948"></a>

## CNTV2KonaFlashProgram::ProgramMACAddresses

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 91 · prototype

```
bool CNTV2KonaFlashProgram::ProgramMACAddresses(MacAddr * mac1,MacAddr * mac2)
```

Реализация для этой записи пока не установлена.

<a id="sym-428949"></a>

## CNTV2KonaFlashProgram::ReadMACAddresses

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 92 · prototype

```
bool CNTV2KonaFlashProgram::ReadMACAddresses(MacAddr & mac1,MacAddr & mac2)
```

Реализация для этой записи пока не установлена.

<a id="sym-428950"></a>

## CNTV2KonaFlashProgram::ProgramLicenseInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 93 · prototype

```
bool CNTV2KonaFlashProgram::ProgramLicenseInfo(const std::string & licenseString)
```

Реализация для этой записи пока не установлена.

<a id="sym-428951"></a>

## CNTV2KonaFlashProgram::ReadLicenseInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 94 · prototype

```
bool CNTV2KonaFlashProgram::ReadLicenseInfo(std::string & licenseString)
```

Реализация для этой записи пока не установлена.

<a id="sym-428952"></a>

## CNTV2KonaFlashProgram::DisplayData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 95 · prototype

```
void CNTV2KonaFlashProgram::DisplayData(const uint32_t address,const uint32_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-428953"></a>

## CNTV2KonaFlashProgram::ProgramInfoFromString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 96 · prototype

```
bool CNTV2KonaFlashProgram::ProgramInfoFromString(std::string infoString)
```

Реализация для этой записи пока не установлена.

<a id="sym-428954"></a>

## CNTV2KonaFlashProgram::FullProgram

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 97 · prototype

```
bool CNTV2KonaFlashProgram::FullProgram(std::vector<uint8_t> & dataBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-428955"></a>

## CNTV2KonaFlashProgram::NextMcsStep

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 99 · function

```
int32_t CNTV2KonaFlashProgram::NextMcsStep()
```

AST · строки 99–99

```
99 Возвращает ++_mcsStep
```

<a id="sym-428956"></a>

## CNTV2KonaFlashProgram::WaitForFlashNOTBusy

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 101 · prototype

```
bool CNTV2KonaFlashProgram::WaitForFlashNOTBusy()
```

Реализация для этой записи пока не установлена.

<a id="sym-428957"></a>

## CNTV2KonaFlashProgram::ProgramFlashValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 102 · prototype

```
bool CNTV2KonaFlashProgram::ProgramFlashValue(uint32_t address,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-428958"></a>

## CNTV2KonaFlashProgram::FastProgramFlash256

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 103 · prototype

```
bool CNTV2KonaFlashProgram::FastProgramFlash256(uint32_t address,uint32_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-428959"></a>

## CNTV2KonaFlashProgram::EraseSector

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 104 · prototype

```
bool CNTV2KonaFlashProgram::EraseSector(uint32_t sectorAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-428960"></a>

## CNTV2KonaFlashProgram::CheckFlashErasedWithBlockID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 105 · prototype

```
bool CNTV2KonaFlashProgram::CheckFlashErasedWithBlockID(FlashBlockID flashBlockNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-428961"></a>

## CNTV2KonaFlashProgram::ReadDeviceID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 106 · prototype

```
uint32_t CNTV2KonaFlashProgram::ReadDeviceID()
```

Реализация для этой записи пока не установлена.

<a id="sym-428962"></a>

## CNTV2KonaFlashProgram::SetDeviceProperties

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 107 · prototype

```
bool CNTV2KonaFlashProgram::SetDeviceProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-428963"></a>

## CNTV2KonaFlashProgram::DetermineFlashTypeAndBlockNumberFromFileName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 108 · prototype

```
void CNTV2KonaFlashProgram::DetermineFlashTypeAndBlockNumberFromFileName(const std::string & bitFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-428964"></a>

## CNTV2KonaFlashProgram::GetSectorAddressForSector

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 110 · function

```
uint32_t CNTV2KonaFlashProgram::GetSectorAddressForSector(FlashBlockID flashBlockNumber,uint32_t sectorNumber)
```

AST · строки 110–113

```
112 Возвращает GetBaseAddressForProgramming(flashBlockNumber)+(sectorNumber*_sectorSize)
```

<a id="sym-428965"></a>

## CNTV2KonaFlashProgram::GetBaseAddressForProgramming

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 115 · function

```
uint32_t CNTV2KonaFlashProgram::GetBaseAddressForProgramming(FlashBlockID flashBlockNumber)
```

AST · строки 115–129

```
117 Выбор ветви — switch ( flashBlockNumber )
119   Ветка default
120   Ветка MAIN_FLASHBLOCK
120     Возвращает _mainOffset
121   Ветка FAILSAFE_FLASHBLOCK
121     Возвращает _failSafeOffset
122   Ветка SOC1_FLASHBLOCK
122     Возвращает _soc1Offset
123   Ветка SOC2_FLASHBLOCK
123     Возвращает _soc2Offset
124   Ветка MAC_FLASHBLOCK
124     Возвращает _macOffset
125   Ветка MCS_INFO_BLOCK
125     Возвращает _mcsInfoOffset
126   Ветка LICENSE_BLOCK
126     Возвращает _licenseOffset
```

<a id="sym-428966"></a>

## CNTV2KonaFlashProgram::GetNumberOfSectors

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 131 · function

```
uint32_t CNTV2KonaFlashProgram::GetNumberOfSectors(FlashBlockID flashBlockNumber)
```

AST · строки 131–144

```
133 Выбор ветви — switch ( flashBlockNumber )
135   Ветка default
136   Ветка MAIN_FLASHBLOCK
136     Возвращает _numSectorsMain
137   Ветка FAILSAFE_FLASHBLOCK
137     Возвращает _numSectorsFailSafe
138   Ветка SOC1_FLASHBLOCK
138     Возвращает _numSectorsSOC1
139   Ветка SOC2_FLASHBLOCK
139     Возвращает _numSectorsSOC2
140   Ветка MAC_FLASHBLOCK
140     Возвращает 1
141   Ветка MCS_INFO_BLOCK
141     Возвращает 1
142   Ветка LICENSE_BLOCK
142     Возвращает 1
```

<a id="sym-428967"></a>

## CNTV2KonaFlashProgram::VerifySOCPartition

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 146 · prototype

```
bool CNTV2KonaFlashProgram::VerifySOCPartition(FlashBlockID flashID,uint32_t FlashBlockOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-428968"></a>

## CNTV2KonaFlashProgram::CheckAndFixMACs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 147 · prototype

```
bool CNTV2KonaFlashProgram::CheckAndFixMACs()
```

Реализация для этой записи пока не установлена.

<a id="sym-428969"></a>

## CNTV2KonaFlashProgram::MakeMACsFromSerial

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2konaflashprogram.h, строка 148 · prototype

```
bool CNTV2KonaFlashProgram::MakeMACsFromSerial(const char * sSerialNumber,MacAddr * pMac1,MacAddr * pMac2)
```

Реализация для этой записи пока не установлена.

<a id="sym-428970"></a>

## CNTV2MailBox::CNTV2MailBox

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 45 · prototype

```
CNTV2MailBox::CNTV2MailBox(CNTV2Card & device)
```

Вхождение вызова · строки 45–45

```
45 В теле другой функции вызывается CNTV2MailBox(CNTV2Card & device). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-428971"></a>

## CNTV2MailBox::~CNTV2MailBox

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 46 · prototype

```
CNTV2MailBox::~CNTV2MailBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-428972"></a>

## CNTV2MailBox::sendMsg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 48 · prototype

```
bool CNTV2MailBox::sendMsg(char * msg,uint32_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-428973"></a>

## CNTV2MailBox::sendMsg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 49 · prototype

```
bool CNTV2MailBox::sendMsg(uint32_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-428974"></a>

## CNTV2MailBox::getError

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 51 · prototype

```
void CNTV2MailBox::getError(std::string & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-428975"></a>

## CNTV2MailBox::getResponse

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 52 · prototype

```
void CNTV2MailBox::getResponse(std::string & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-428976"></a>

## CNTV2MailBox::WriteChannelRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 54 · prototype

```
bool CNTV2MailBox::WriteChannelRegister(ULWord reg,ULWord value,ULWord mask=0xFFFFFFFF,ULWord shift=0x0)
```

Реализация для этой записи пока не установлена.

<a id="sym-428977"></a>

## CNTV2MailBox::ReadChannelRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 56 · prototype

```
bool CNTV2MailBox::ReadChannelRegister(const ULWord inReg,ULWord & outValue,const ULWord inMask=0xFFFFFFFF,const ULWord inShift=0x0)
```

Реализация для этой записи пока не установлена.

<a id="sym-428978"></a>

## CNTV2MailBox::ReadChannelRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 57 · function

```
bool CNTV2MailBox::ReadChannelRegister(ULWord inReg,ULWord * pOutValue,ULWord mask=0xFFFFFFFF,ULWord shift=0x0)
```

AST · строки 57–57

```
57 Возвращает pOutValue ? ReadChannelRegister (inReg, *pOutValue, mask, shift) : false
```

<a id="sym-428979"></a>

## CNTV2MailBox::SetChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 59 · prototype

```
void CNTV2MailBox::SetChannel(ULWord channelOffset,ULWord channelNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-428980"></a>

## CNTV2MailBox::AcquireMailbox

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 61 · prototype

```
bool CNTV2MailBox::AcquireMailbox()
```

Реализация для этой записи пока не установлена.

<a id="sym-428981"></a>

## CNTV2MailBox::ReleaseMailbox

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 62 · prototype

```
void CNTV2MailBox::ReleaseMailbox()
```

Реализация для этой записи пока не установлена.

<a id="sym-428982"></a>

## CNTV2MailBox::rcvMsg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 65 · prototype

```
bool CNTV2MailBox::rcvMsg(uint32_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-428983"></a>

## CNTV2MailBox::writeMB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 67 · prototype

```
bool CNTV2MailBox::writeMB(uint32_t val,uint32_t timeout=MB_TIMEOUT)
```

Реализация для этой записи пока не установлена.

<a id="sym-428984"></a>

## CNTV2MailBox::readMB

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 68 · prototype

```
bool CNTV2MailBox::readMB(uint32_t & val,uint32_t timeout=MB_TIMEOUT)
```

Реализация для этой записи пока не установлена.

<a id="sym-428985"></a>

## CNTV2MailBox::waitSOM

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 70 · prototype

```
bool CNTV2MailBox::waitSOM(uint32_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-428986"></a>

## CNTV2MailBox::waitRxReady

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 71 · prototype

```
bool CNTV2MailBox::waitRxReady(uint32_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-428987"></a>

## CNTV2MailBox::waitTxReady

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 72 · prototype

```
bool CNTV2MailBox::waitTxReady(uint32_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-428988"></a>

## CNTV2MailBox::rxReady

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 74 · prototype

```
bool CNTV2MailBox::rxReady()
```

Реализация для этой записи пока не установлена.

<a id="sym-428989"></a>

## CNTV2MailBox::getStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 76 · prototype

```
uint32_t CNTV2MailBox::getStatus()
```

Реализация для этой записи пока не установлена.

<a id="sym-428990"></a>

## CNTV2MailBox::getFeatures

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 77 · prototype

```
uint32_t CNTV2MailBox::getFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-428991"></a>

## CNTV2MailBox::startTimer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 85 · prototype

```
void CNTV2MailBox::startTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-428992"></a>

## CNTV2MailBox::getElapsedTime

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 86 · prototype

```
uint64_t CNTV2MailBox::getElapsedTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-428993"></a>

## CNTV2MailBox::getSystemCounter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 87 · prototype

```
int64_t CNTV2MailBox::getSystemCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-428994"></a>

## CNTV2MailBox::getSystemFrequency

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 88 · prototype

```
int64_t CNTV2MailBox::getSystemFrequency()
```

Реализация для этой записи пока не установлена.

<a id="sym-428995"></a>

## CNTV2MailBox::getSystemMilliseconds

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 89 · prototype

```
uint64_t CNTV2MailBox::getSystemMilliseconds()
```

Реализация для этой записи пока не установлена.

<a id="sym-428996"></a>

## CNTV2MailBox::nextSeqNum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 92 · function

```
uint32_t CNTV2MailBox::nextSeqNum()
```

AST · строки 92–92

```
92 Если (++_seqNum > SEQNUM_MAX)
92   Возвращает SEQNUM_MIN
92 Иначе
92   Возвращает _seqNum
```

<a id="sym-428997"></a>

## CNTV2MailBox::currentSeqNum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mailbox.h, строка 93 · function

```
uint32_t CNTV2MailBox::currentSeqNum()
```

AST · строки 93–93

```
93 Возвращает _seqNum
```

<a id="sym-428998"></a>

## IPVNetConfig::IPVNetConfig

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 116 · function

```
IPVNetConfig::IPVNetConfig()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает init()
```

<a id="sym-428999"></a>

## IPVNetConfig::init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 118 · prototype

```
void IPVNetConfig::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-429000"></a>

## IPVNetConfig::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 120 · prototype

```
bool IPVNetConfig::operator ==(const IPVNetConfig & other)
```

Реализация для этой записи пока не установлена.

