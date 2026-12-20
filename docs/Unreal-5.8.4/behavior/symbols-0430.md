# Записи 429001–430000

[По модулям](README.md) · [Предыдущий том](symbols-0429.md) · [Следующий том](symbols-0431.md)

<a id="sym-429001"></a>

## IPVNetConfig::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 121 · prototype

```
bool IPVNetConfig::operator !=(const IPVNetConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-429002"></a>

## CNTV2MBController::CNTV2MBController

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 131 · prototype

```
CNTV2MBController::CNTV2MBController(CNTV2Card & device)
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается CNTV2MBController(CNTV2Card & device). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-429003"></a>

## CNTV2MBController::SetMBNetworkConfiguration

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 135 · prototype

```
bool CNTV2MBController::SetMBNetworkConfiguration(eSFP port,std::string ipaddr,std::string netmask,std::string gateway)
```

Комментарий исходника

```
all these methods block until response received or timeout
```

<a id="sym-429004"></a>

## CNTV2MBController::DisableNetworkInterface

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 136 · prototype

```
bool CNTV2MBController::DisableNetworkInterface(eSFP port)
```

Реализация для этой записи пока не установлена.

<a id="sym-429005"></a>

## CNTV2MBController::GetRemoteMAC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 137 · prototype

```
bool CNTV2MBController::GetRemoteMAC(std::string remote_IPAddress,eSFP port,NTV2Stream stream,std::string & MACaddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-429006"></a>

## CNTV2MBController::SetIGMPVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 138 · prototype

```
bool CNTV2MBController::SetIGMPVersion(uint32_t version)
```

Реализация для этой записи пока не установлена.

<a id="sym-429007"></a>

## CNTV2MBController::SetIGMPGroup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 140 · prototype

```
void CNTV2MBController::SetIGMPGroup(eSFP port,NTV2Stream stream,uint32_t mcast_addr,uint32_t src_addr,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-429008"></a>

## CNTV2MBController::UnsetIGMPGroup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 141 · prototype

```
void CNTV2MBController::UnsetIGMPGroup(eSFP port,NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-429009"></a>

## CNTV2MBController::EnableIGMPGroup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 142 · prototype

```
void CNTV2MBController::EnableIGMPGroup(eSFP port,NTV2Stream stream,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-429010"></a>

## CNTV2MBController::SetTxLinkState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 144 · prototype

```
bool CNTV2MBController::SetTxLinkState(NTV2Channel channel,bool sfp1Enable,bool sfp2Enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-429011"></a>

## CNTV2MBController::GetTxLinkState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 145 · prototype

```
bool CNTV2MBController::GetTxLinkState(NTV2Channel channel,bool & sfp1Enable,bool & sfp2Enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-429012"></a>

## CNTV2MBController::SetRxLinkState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 146 · prototype

```
bool CNTV2MBController::SetRxLinkState(NTV2Channel channel,bool sfp1Enable,bool sfp2Enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-429013"></a>

## CNTV2MBController::GetRxLinkState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 147 · prototype

```
bool CNTV2MBController::GetRxLinkState(NTV2Channel channel,bool & sfp1Enable,bool & sfp2Enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-429014"></a>

## CNTV2MBController::SetDualLinkMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 149 · prototype

```
bool CNTV2MBController::SetDualLinkMode(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-429015"></a>

## CNTV2MBController::GetDualLinkMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 150 · prototype

```
bool CNTV2MBController::GetDualLinkMode(bool & enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-429016"></a>

## CNTV2MBController::SetRxMatch

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 152 · prototype

```
bool CNTV2MBController::SetRxMatch(NTV2Channel channel,eSFP link,uint8_t match)
```

Реализация для этой записи пока не установлена.

<a id="sym-429017"></a>

## CNTV2MBController::GetRxMatch

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 153 · prototype

```
bool CNTV2MBController::GetRxMatch(NTV2Channel channel,eSFP link,uint8_t & match)
```

Реализация для этой записи пока не установлена.

<a id="sym-429018"></a>

## CNTV2MBController::SetSFPActive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 155 · prototype

```
bool CNTV2MBController::SetSFPActive(eSFP sfp)
```

Реализация для этой записи пока не установлена.

<a id="sym-429019"></a>

## CNTV2MBController::SetSFPInactive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 156 · prototype

```
bool CNTV2MBController::SetSFPInactive(eSFP sfp)
```

Реализация для этой записи пока не установлена.

<a id="sym-429020"></a>

## CNTV2MBController::GetSFPActive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 157 · prototype

```
bool CNTV2MBController::GetSFPActive(eSFP sfp)
```

Реализация для этой записи пока не установлена.

<a id="sym-429021"></a>

## CNTV2MBController::SetTxFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 159 · prototype

```
bool CNTV2MBController::SetTxFormat(NTV2Channel chan,NTV2VideoFormat fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-429022"></a>

## CNTV2MBController::GetTxFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 160 · prototype

```
bool CNTV2MBController::GetTxFormat(NTV2Channel chan,NTV2VideoFormat & fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-429023"></a>

## CNTV2MBController::GetNTPTimestamp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 162 · prototype

```
uint64_t CNTV2MBController::GetNTPTimestamp()
```

Реализация для этой записи пока не установлена.

<a id="sym-429024"></a>

## CNTV2MBController::PushSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 163 · prototype

```
bool CNTV2MBController::PushSDP(std::string filename,std::stringstream & sdpstream)
```

Реализация для этой записи пока не установлена.

<a id="sym-429025"></a>

## CNTV2MBController::GetSDP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 164 · prototype

```
bool CNTV2MBController::GetSDP(std::string url,std::string & sdp)
```

Реализация для этой записи пока не установлена.

<a id="sym-429026"></a>

## CNTV2MBController::GetSFPInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 166 · prototype

```
bool CNTV2MBController::GetSFPInfo(eSFP port,SFPMSAData & sfpdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-429027"></a>

## CNTV2MBController::SetLLDPInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 168 · prototype

```
bool CNTV2MBController::SetLLDPInfo(std::string sysname)
```

Реализация для этой записи пока не установлена.

<a id="sym-429028"></a>

## CNTV2MBController::GetLLDPInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 169 · prototype

```
bool CNTV2MBController::GetLLDPInfo(std::string & chassisId0,std::string & portId0,std::string & chassisId1,std::string & portId1)
```

Реализация для этой записи пока не установлена.

<a id="sym-429029"></a>

## CNTV2MBController::GetRemoteMACFromArpTable

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 174 · prototype

```
eArpState CNTV2MBController::GetRemoteMACFromArpTable(std::string remote_IPAddress,eSFP port,NTV2Stream stream,std::string & MACaddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-429030"></a>

## CNTV2MBController::SendArpRequest

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 175 · prototype

```
bool CNTV2MBController::SendArpRequest(std::string remote_IPAddress,eSFP port)
```

Реализация для этой записи пока не установлена.

<a id="sym-429031"></a>

## CNTV2MBController::splitResponse

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 177 · prototype

```
void CNTV2MBController::splitResponse(const std::string response,std::vector<std::string> & results)
```

Реализация для этой записи пока не установлена.

<a id="sym-429032"></a>

## CNTV2MBController::getDecimal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 178 · prototype

```
bool CNTV2MBController::getDecimal(const std::string & resp,const std::string & parm,uint32_t & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-429033"></a>

## CNTV2MBController::getHex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 179 · prototype

```
bool CNTV2MBController::getHex(const std::string & resp,const std::string & parm,uint32_t & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-429034"></a>

## CNTV2MBController::getString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 180 · prototype

```
bool CNTV2MBController::getString(const std::string & resp,const std::string & parm,std::string & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-429035"></a>

## CNTV2MBController::getIGMPCBOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mbcontroller.h, строка 181 · prototype

```
uint32_t CNTV2MBController::getIGMPCBOffset(eSFP port,NTV2Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-429036"></a>

## IntelRecordInfo::IntelRecordInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 32 · function

```
IntelRecordInfo::IntelRecordInfo()
```

AST · строки 32–37

```
33 Инициализирует — : byteCount (0) , linearAddress (0) , segmentAddress (0) , recordType (IRT_UNKNOWN) , checkSum (0)
37 Пустое тело функции.
```

<a id="sym-429037"></a>

## CNTV2MCSfile::CNTV2MCSfile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 57 · prototype

```
CNTV2MCSfile::CNTV2MCSfile()
```

Комментарий исходника

```
@brief		My constructor.
```

<a id="sym-429038"></a>

## CNTV2MCSfile::~CNTV2MCSfile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 62 · prototype

```
CNTV2MCSfile::~CNTV2MCSfile()
```

Комментарий исходника

```
@brief		My destructor.
```

<a id="sym-429039"></a>

## CNTV2MCSfile::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 69 · prototype

```
bool CNTV2MCSfile::Open(const std::string & inMCSFilePath)
```

Комментарий исходника

```
@brief		Opens the bitfile at the given path, then parses its header.
@param[in]	inMCSFilePath	Specifies the path to the MCS bitfile to be parsed.
@return		True if open & parse succeeds; otherwise false.
```

<a id="sym-429040"></a>

## CNTV2MCSfile::Close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 74 · prototype

```
void CNTV2MCSfile::Close(void)
```

Комментарий исходника

```
@brief	Closes mcs file (if open).
```

<a id="sym-429041"></a>

## CNTV2MCSfile::InsertBitFile

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 75 · prototype

```
bool CNTV2MCSfile::InsertBitFile(const std::string & inBitFileName,const std::string & inMCSFileName,const std::string & inUserMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-429042"></a>

## CNTV2MCSfile::IRecordOutput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 76 · prototype

```
void CNTV2MCSfile::IRecordOutput(const char * pIRecord)
```

Реализация для этой записи пока не установлена.

<a id="sym-429043"></a>

## CNTV2MCSfile::GetFileByteStream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 78 · prototype

```
uint32_t CNTV2MCSfile::GetFileByteStream(uint32_t numberOfLines=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-429044"></a>

## CNTV2MCSfile::isReady

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 79 · prototype

```
bool CNTV2MCSfile::isReady(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429045"></a>

## CNTV2MCSfile::FindExtendedLinearAddressRecord

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 80 · prototype

```
bool CNTV2MCSfile::FindExtendedLinearAddressRecord(uint16_t address=0x0000)
```

Реализация для этой записи пока не установлена.

<a id="sym-429046"></a>

## CNTV2MCSfile::GetCurrentParsedRecord

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 81 · prototype

```
bool CNTV2MCSfile::GetCurrentParsedRecord(IntelRecordInfo & recordInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-429047"></a>

## CNTV2MCSfile::GetPartition

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 82 · prototype

```
uint32_t CNTV2MCSfile::GetPartition(UByteSequence & patitionBuffer,uint16_t baseELARaddress,uint16_t & partitionOffset,bool nextPartition=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-429048"></a>

## CNTV2MCSfile::GetBitfileDateString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 83 · function

```
const std::string & CNTV2MCSfile::GetBitfileDateString(void) const
```

Границы Ctags · строки 83–83

```
83 Возвращает mBitfileDate
```

<a id="sym-429049"></a>

## CNTV2MCSfile::GetBitfileDesignString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 84 · function

```
const std::string & CNTV2MCSfile::GetBitfileDesignString(void) const
```

Границы Ctags · строки 84–84

```
84 Возвращает mBitfileDesignName
```

<a id="sym-429050"></a>

## CNTV2MCSfile::GetBitfilePartNameString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 85 · function

```
const std::string & CNTV2MCSfile::GetBitfilePartNameString(void) const
```

Границы Ctags · строки 85–85

```
85 Возвращает mBitfilePartName
```

<a id="sym-429051"></a>

## CNTV2MCSfile::GetBitfileTimeString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 86 · function

```
const std::string & CNTV2MCSfile::GetBitfileTimeString(void) const
```

Границы Ctags · строки 86–86

```
86 Возвращает mBitfileTime
```

<a id="sym-429052"></a>

## CNTV2MCSfile::GetMCSPackageVersionString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 87 · prototype

```
std::string CNTV2MCSfile::GetMCSPackageVersionString(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429053"></a>

## CNTV2MCSfile::GetMCSPackageDateString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 88 · prototype

```
std::string CNTV2MCSfile::GetMCSPackageDateString(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429054"></a>

## CNTV2MCSfile::GetMCSHeaderInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 89 · prototype

```
bool CNTV2MCSfile::GetMCSHeaderInfo(const std::string & inMCSFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-429055"></a>

## CNTV2MCSfile::GetLastError

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 90 · function

```
const std::string & CNTV2MCSfile::GetLastError(void) const
```

Границы Ctags · строки 90–90

```
90 Возвращает mLastError
```

<a id="sym-429056"></a>

## CNTV2MCSfile::SetLastError

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 93 · prototype

```
void CNTV2MCSfile::SetLastError(const std::string & inStr,const bool inAppend=false)
```

[Одноимённые определения макроса](macros.md#macro-1850)

<a id="sym-429057"></a>

## CNTV2MCSfile::ParseCurrentRecord

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 96 · prototype

```
bool CNTV2MCSfile::ParseCurrentRecord(IntelRecordInfo & recordInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-429058"></a>

## CNTV2MCSfile::GetMCSInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2mcsfile.h, строка 97 · prototype

```
void CNTV2MCSfile::GetMCSInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-429059"></a>

## NTV2Dictionary::size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 96 · function

```
size_t NTV2Dictionary::size(void) const
```

Возвращает результат mDict.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает mDict.size()
```

<a id="sym-429060"></a>

## NTV2Dictionary::empty

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 97 · function

```
bool NTV2Dictionary::empty(void) const
```

Возвращает результат mDict.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает mDict.empty()
```

<a id="sym-429061"></a>

## NTV2Dictionary::hasKey

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 98 · function

```
bool NTV2Dictionary::hasKey(const std::string & inKey) const
```

AST · строки 98–98

```
98 Возвращает mDict.find(inKey) != mDict.end()
```

<a id="sym-429062"></a>

## NTV2Dictionary::valueForKey

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 99 · prototype

```
std::string NTV2Dictionary::valueForKey(const std::string & inKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429063"></a>

## NTV2Dictionary::u16ValueForKey

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 100 · prototype

```
uint16_t NTV2Dictionary::u16ValueForKey(const std::string & inKey,const uint16_t inDefault=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429064"></a>

## NTV2Dictionary::keys

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 101 · prototype

```
NTV2StringSet NTV2Dictionary::keys(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429065"></a>

## NTV2Dictionary::largestKeySize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 102 · prototype

```
size_t NTV2Dictionary::largestKeySize(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429066"></a>

## NTV2Dictionary::largestValueSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 103 · prototype

```
size_t NTV2Dictionary::largestValueSize(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429067"></a>

## NTV2Dictionary::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 104 · prototype

```
std::ostream & NTV2Dictionary::Print(std::ostream & oss,const bool inCompact=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429068"></a>

## NTV2Dictionary::serialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 105 · prototype

```
bool NTV2Dictionary::serialize(std::string & outStr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429069"></a>

## NTV2Dictionary::clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 112 · function

```
void NTV2Dictionary::clear(void)
```

Передаёт управление mDict.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает mDict.clear()
```

<a id="sym-429070"></a>

## NTV2Dictionary::insert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 113 · prototype

```
bool NTV2Dictionary::insert(const std::string & inKey,const std::string & inValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-429071"></a>

## NTV2Dictionary::erase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 114 · function

```
size_t NTV2Dictionary::erase(const std::string & inKey)
```

AST · строки 114–114

```
114 Возвращает hasKey(inKey) ? mDict.erase(inKey) : 0
```

<a id="sym-429072"></a>

## NTV2Dictionary::updateFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 115 · prototype

```
size_t NTV2Dictionary::updateFrom(const NTV2Dictionary & inDict)
```

Реализация для этой записи пока не установлена.

<a id="sym-429073"></a>

## NTV2Dictionary::addFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 116 · prototype

```
size_t NTV2Dictionary::addFrom(const NTV2Dictionary & inDict)
```

Реализация для этой записи пока не установлена.

<a id="sym-429074"></a>

## NTV2Dictionary::deserialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 117 · prototype

```
bool NTV2Dictionary::deserialize(const std::string & inStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-429075"></a>

## NTV2Dictionary::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 119 · function

```
NTV2Dictionary::NTV2_DEPRECATED_f(size_t UpdateFrom (const NTV2Dictionary & inDict))
```

Возвращает результат updateFrom с аргументами inDict. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает updateFrom(inDict)
```

<a id="sym-429076"></a>

## NTV2Dictionary::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 120 · function

```
NTV2Dictionary::NTV2_DEPRECATED_f(size_t AddFrom (const NTV2Dictionary & inDict))
```

Возвращает результат addFrom с аргументами inDict. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает addFrom(inDict)
```

<a id="sym-429077"></a>

## NTV2Dictionary::initializeFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 127 · function

```
size_t NTV2Dictionary::initializeFrom(const Dict & inDict)
```

AST · строки 127–127

```
127 Записывает в mDict значение inDict
127 Возвращает size()
```

<a id="sym-429078"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 138 · function

```
std::ostream & operator <<(std::ostream & oss,const NTV2Dictionary & inDict)
```

Возвращает результат inDict.Print с аргументами oss. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–138

```
138 Возвращает inDict.Print(oss)
```

<a id="sym-429079"></a>

## NTV2DeviceSpecParser::NTV2DeviceSpecParser

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 149 · prototype

```
NTV2DeviceSpecParser::NTV2DeviceSpecParser(const std::string inSpec="")
```

Вхождение вызова · строки 149–149

```
149 В теле другой функции вызывается NTV2DeviceSpecParser (const std::string inSpec = ""). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-429080"></a>

## NTV2DeviceSpecParser::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 150 · prototype

```
void NTV2DeviceSpecParser::Reset(const std::string inSpec="")
```

Реализация для этой записи пока не установлена.

<a id="sym-429081"></a>

## NTV2DeviceSpecParser::DeviceSpec

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 151 · function

```
const std::string & NTV2DeviceSpecParser::DeviceSpec(void) const
```

Границы Ctags · строки 151–151

```
151 Возвращает mSpec
```

<a id="sym-429082"></a>

## NTV2DeviceSpecParser::HasDeviceSpec

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 152 · function

```
bool NTV2DeviceSpecParser::HasDeviceSpec(void) const
```

AST · строки 152–152

```
152 Возвращает !DeviceSpec().empty()
```

<a id="sym-429083"></a>

## NTV2DeviceSpecParser::Successful

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 153 · function

```
bool NTV2DeviceSpecParser::Successful(void) const
```

AST · строки 153–153

```
153 Возвращает !Failed()
```

<a id="sym-429084"></a>

## NTV2DeviceSpecParser::Failed

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 154 · function

```
bool NTV2DeviceSpecParser::Failed(void) const
```

AST · строки 154–154

```
154 Возвращает DeviceSpec().empty() ? true : HasErrors()
```

<a id="sym-429085"></a>

## NTV2DeviceSpecParser::HasScheme

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 155 · function

```
bool NTV2DeviceSpecParser::HasScheme(void) const
```

Возвращает результат HasResult с аргументами kConnectParamScheme. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает HasResult(kConnectParamScheme)
```

<a id="sym-429086"></a>

## NTV2DeviceSpecParser::Scheme

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 156 · function

```
std::string NTV2DeviceSpecParser::Scheme(void) const
```

Возвращает результат Result с аргументами kConnectParamScheme. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает Result(kConnectParamScheme)
```

<a id="sym-429087"></a>

## NTV2DeviceSpecParser::IsLocalDevice

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 157 · function

```
bool NTV2DeviceSpecParser::IsLocalDevice(void) const
```

AST · строки 157–157

```
157 Возвращает Scheme() == kLegalSchemeNTV2Local || Scheme() == kLegalSchemeNTV2
```

<a id="sym-429088"></a>

## NTV2DeviceSpecParser::ErrorCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 158 · function

```
size_t NTV2DeviceSpecParser::ErrorCount(void) const
```

Возвращает результат mErrors.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает mErrors.size()
```

<a id="sym-429089"></a>

## NTV2DeviceSpecParser::HasErrors

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 159 · function

```
bool NTV2DeviceSpecParser::HasErrors(void) const
```

AST · строки 159–159

```
159 Возвращает ErrorCount() > 0
```

<a id="sym-429090"></a>

## NTV2DeviceSpecParser::Error

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 160 · function

```
std::string NTV2DeviceSpecParser::Error(const size_t inIndex=0) const
```

AST · строки 160–160

```
160 Если (inIndex < mErrors.size())
160   Возвращает mErrors.at(inIndex)
160 Возвращает ""
```

<a id="sym-429091"></a>

## NTV2DeviceSpecParser::Errors

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 161 · function

```
NTV2StringList NTV2DeviceSpecParser::Errors(void) const
```

AST · строки 161–161

```
161 Возвращает mErrors
```

<a id="sym-429092"></a>

## NTV2DeviceSpecParser::Results

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 162 · function

```
NTV2ConnectParams NTV2DeviceSpecParser::Results(void) const
```

AST · строки 162–162

```
162 Возвращает mResult
```

<a id="sym-429093"></a>

## NTV2DeviceSpecParser::HasResult

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 163 · function

```
bool NTV2DeviceSpecParser::HasResult(const std::string & inKey) const
```

Возвращает результат mResult.hasKey с аргументами inKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает mResult.hasKey(inKey)
```

<a id="sym-429094"></a>

## NTV2DeviceSpecParser::Result

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 164 · function

```
std::string NTV2DeviceSpecParser::Result(const std::string & inKey) const
```

Возвращает результат mResult.valueForKey с аргументами inKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает mResult.valueForKey(inKey)
```

<a id="sym-429095"></a>

## NTV2DeviceSpecParser::Resource

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 165 · prototype

```
std::string NTV2DeviceSpecParser::Resource(const bool inStripLeadSlash=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429096"></a>

## NTV2DeviceSpecParser::PrintErrors

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 166 · prototype

```
std::ostream & NTV2DeviceSpecParser::PrintErrors(std::ostream & oss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429097"></a>

## NTV2DeviceSpecParser::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 167 · prototype

```
std::ostream & NTV2DeviceSpecParser::Print(std::ostream & oss,const bool inDumpResults=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429098"></a>

## NTV2DeviceSpecParser::InfoString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 168 · prototype

```
std::string NTV2DeviceSpecParser::InfoString(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429099"></a>

## NTV2DeviceSpecParser::DeviceSerial

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 169 · function

```
std::string NTV2DeviceSpecParser::DeviceSerial(void) const
```

Возвращает результат Result с аргументами kConnectParamDevSerial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает Result(kConnectParamDevSerial)
```

<a id="sym-429100"></a>

## NTV2DeviceSpecParser::DeviceModel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 170 · function

```
std::string NTV2DeviceSpecParser::DeviceModel(void) const
```

Возвращает результат Result с аргументами kConnectParamDevModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает Result(kConnectParamDevModel)
```

<a id="sym-429101"></a>

## NTV2DeviceSpecParser::DeviceID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 171 · prototype

```
NTV2DeviceID NTV2DeviceSpecParser::DeviceID(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429102"></a>

## NTV2DeviceSpecParser::DeviceIndex

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 172 · prototype

```
UWord NTV2DeviceSpecParser::DeviceIndex(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429103"></a>

## NTV2DeviceSpecParser::QueryParams

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 173 · function

```
const NTV2Dictionary & NTV2DeviceSpecParser::QueryParams(void) const
```

Границы Ctags · строки 173–173

```
173 Возвращает mQueryParams
```

<a id="sym-429104"></a>

## NTV2DeviceSpecParser::QueryParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 174 · function

```
std::string NTV2DeviceSpecParser::QueryParam(const std::string & inKey) const
```

Возвращает результат mQueryParams.valueForKey с аргументами inKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает mQueryParams.valueForKey(inKey)
```

<a id="sym-429105"></a>

## NTV2DeviceSpecParser::test

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 176 · prototype

```
void NTV2DeviceSpecParser::test(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429106"></a>

## NTV2DeviceSpecParser::Parse

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 180 · prototype

```
void NTV2DeviceSpecParser::Parse(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429107"></a>

## NTV2DeviceSpecParser::ParseHexNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 181 · prototype

```
bool NTV2DeviceSpecParser::ParseHexNumber(size_t & pos,std::string & outToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-429108"></a>

## NTV2DeviceSpecParser::ParseDecNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 182 · prototype

```
bool NTV2DeviceSpecParser::ParseDecNumber(size_t & pos,std::string & outToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-429109"></a>

## NTV2DeviceSpecParser::ParseAlphaNumeric

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 183 · prototype

```
bool NTV2DeviceSpecParser::ParseAlphaNumeric(size_t & pos,std::string & outToken,const std::string & inOtherChars="")
```

Реализация для этой записи пока не установлена.

<a id="sym-429110"></a>

## NTV2DeviceSpecParser::ParseScheme

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 184 · prototype

```
bool NTV2DeviceSpecParser::ParseScheme(size_t & pos,std::string & outToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-429111"></a>

## NTV2DeviceSpecParser::ParseSerialNum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 185 · prototype

```
bool NTV2DeviceSpecParser::ParseSerialNum(size_t & pos,std::string & outToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-429112"></a>

## NTV2DeviceSpecParser::ParseDeviceID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 186 · prototype

```
bool NTV2DeviceSpecParser::ParseDeviceID(size_t & pos,std::string & outToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-429113"></a>

## NTV2DeviceSpecParser::ParseModelName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 187 · prototype

```
bool NTV2DeviceSpecParser::ParseModelName(size_t & pos,std::string & outToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-429114"></a>

## NTV2DeviceSpecParser::ParseDNSName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 188 · prototype

```
bool NTV2DeviceSpecParser::ParseDNSName(size_t & pos,std::string & outDNSName)
```

Реализация для этой записи пока не установлена.

<a id="sym-429115"></a>

## NTV2DeviceSpecParser::ParseIPv4Address

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 189 · prototype

```
bool NTV2DeviceSpecParser::ParseIPv4Address(size_t & pos,std::string & outIPv4)
```

Реализация для этой записи пока не установлена.

<a id="sym-429116"></a>

## NTV2DeviceSpecParser::ParseHostAddressAndPortNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 190 · prototype

```
bool NTV2DeviceSpecParser::ParseHostAddressAndPortNumber(size_t & pos,std::string & outAddr,std::string & outPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-429117"></a>

## NTV2DeviceSpecParser::ParseResourcePath

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 191 · prototype

```
bool NTV2DeviceSpecParser::ParseResourcePath(size_t & pos,std::string & outRsrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-429118"></a>

## NTV2DeviceSpecParser::ParseParamAssignment

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 192 · prototype

```
bool NTV2DeviceSpecParser::ParseParamAssignment(size_t & pos,std::string & outKey,std::string & outValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-429119"></a>

## NTV2DeviceSpecParser::ParseQuery

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 193 · prototype

```
bool NTV2DeviceSpecParser::ParseQuery(size_t & pos,NTV2Dictionary & outParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-429120"></a>

## NTV2DeviceSpecParser::LargestResultKey

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 194 · function

```
int NTV2DeviceSpecParser::LargestResultKey(void) const
```

AST · строки 194–194

```
194 Возвращает int(mResult.largestKeySize())
```

<a id="sym-429121"></a>

## NTV2DeviceSpecParser::LargestResultValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 195 · function

```
int NTV2DeviceSpecParser::LargestResultValue(void) const
```

AST · строки 195–195

```
195 Возвращает int(mResult.largestValueSize())
```

<a id="sym-429122"></a>

## NTV2DeviceSpecParser::CharAt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 196 · function

```
char NTV2DeviceSpecParser::CharAt(const size_t inPos)
```

AST · строки 196–196

```
196 Возвращает inPos < mSpec.length() ? mSpec.at(inPos) : 0
```

<a id="sym-429123"></a>

## NTV2DeviceSpecParser::SpecLength

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 197 · function

```
size_t NTV2DeviceSpecParser::SpecLength(void) const
```

Возвращает результат mSpec.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает mSpec.length()
```

<a id="sym-429124"></a>

## NTV2DeviceSpecParser::CurrentPosition

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 198 · function

```
size_t NTV2DeviceSpecParser::CurrentPosition(void) const
```

AST · строки 198–198

```
198 Возвращает mPos
```

<a id="sym-429125"></a>

## NTV2DeviceSpecParser::AddError

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 199 · function

```
void NTV2DeviceSpecParser::AddError(const std::string & inError)
```

Передаёт управление mErrors.push_back с аргументами inError. Сам вызов записан как отдельная инструкция.

AST · строки 199–199

```
199 Вызывает mErrors.push_back(inError)
```

<a id="sym-429126"></a>

## NTV2DeviceSpecParser::IsUpperLetter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 200 · prototype

```
bool NTV2DeviceSpecParser::IsUpperLetter(const char inChar)
```

Реализация для этой записи пока не установлена.

<a id="sym-429127"></a>

## NTV2DeviceSpecParser::IsLowerLetter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 201 · prototype

```
bool NTV2DeviceSpecParser::IsLowerLetter(const char inChar)
```

Реализация для этой записи пока не установлена.

<a id="sym-429128"></a>

## NTV2DeviceSpecParser::IsLetter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 202 · prototype

```
bool NTV2DeviceSpecParser::IsLetter(const char inChar,const bool inIncludeUnderscore=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-429129"></a>

## NTV2DeviceSpecParser::IsDecimalDigit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 203 · prototype

```
bool NTV2DeviceSpecParser::IsDecimalDigit(const char inChar)
```

Реализация для этой записи пока не установлена.

<a id="sym-429130"></a>

## NTV2DeviceSpecParser::IsHexDigit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 204 · prototype

```
bool NTV2DeviceSpecParser::IsHexDigit(const char inChar)
```

Реализация для этой записи пока не установлена.

<a id="sym-429131"></a>

## NTV2DeviceSpecParser::IsLegalSerialNumChar

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 205 · prototype

```
bool NTV2DeviceSpecParser::IsLegalSerialNumChar(const char inChar)
```

Реализация для этой записи пока не установлена.

<a id="sym-429132"></a>

## NTV2RPCBase::ShortSDKVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 222 · prototype

```
std::string NTV2RPCBase::ShortSDKVersion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429133"></a>

## NTV2RPCBase::AJAFingerprint

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 223 · prototype

```
std::string NTV2RPCBase::AJAFingerprint(const bool inLowerCase=false,const bool inStripColons=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-429134"></a>

## NTV2RPCBase::NTV2RPCBase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 226 · prototype

```
NTV2RPCBase::NTV2RPCBase(NTV2Dictionary params,uint32_t * pRefCon)
```

Вхождение вызова · строки 226–226

```
226 В теле другой функции вызывается NTV2RPCBase (NTV2Dictionary params, uint32_t * pRefCon). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-429135"></a>

## NTV2RPCBase::~NTV2RPCBase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 227 · prototype

```
NTV2RPCBase::~NTV2RPCBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-429136"></a>

## NTV2RPCBase::SetParams

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 228 · prototype

```
bool NTV2RPCBase::SetParams(const NTV2ConfigParams & inNewParams,const bool inAugment=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-429137"></a>

## NTV2RPCClientAPI::CreateClient

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 257 · prototype

```
NTV2RPCClientAPI * NTV2RPCClientAPI::CreateClient(NTV2ConnectParams & inParams)
```

Комментарий исходника

```
@brief		Instantiates a new NTV2RPCClientAPI instance using the given ::NTV2ConnectParams.
@returns	A pointer to the new instance, or nullptr upon failure.
@param		inParams	A non-const reference to the NTV2ConnectParams dictionary.
```

<a id="sym-429138"></a>

## NTV2RPCClientAPI::HostName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 264 · function

```
std::string NTV2RPCClientAPI::HostName(void) const
```

Возвращает результат ConnectParam с аргументами kConnectParamHost. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает ConnectParam(kConnectParamHost)
```

<a id="sym-429139"></a>

## NTV2RPCClientAPI::Name

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 265 · function

```
std::string NTV2RPCClientAPI::Name(void) const
```

AST · строки 265–265

```
265 Возвращает ""
```

<a id="sym-429140"></a>

## NTV2RPCClientAPI::Description

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 266 · prototype

```
std::string NTV2RPCClientAPI::Description(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429141"></a>

## NTV2RPCClientAPI::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 267 · prototype

```
std::ostream & NTV2RPCClientAPI::Print(std::ostream & oss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429142"></a>

## NTV2RPCClientAPI::NTV2Connect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 274 · prototype

```
bool NTV2RPCClientAPI::NTV2Connect(void)
```

Комментарий исходника

```
@{
```

<a id="sym-429143"></a>

## NTV2RPCClientAPI::NTV2Disconnect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 275 · prototype

```
bool NTV2RPCClientAPI::NTV2Disconnect(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429144"></a>

## NTV2RPCClientAPI::IsConnected

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 276 · function

```
bool NTV2RPCClientAPI::IsConnected(void) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 276–276

```
276 Возвращает false
```

<a id="sym-429145"></a>

## NTV2RPCClientAPI::ConnectParams

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 283 · prototype

```
NTV2ConnectParams NTV2RPCClientAPI::ConnectParams(void) const
```

Комментарий исходника

```
@{
```

<a id="sym-429146"></a>

## NTV2RPCClientAPI::HasConnectParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 284 · prototype

```
bool NTV2RPCClientAPI::HasConnectParam(const std::string & inParam) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429147"></a>

## NTV2RPCClientAPI::ConnectParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 285 · prototype

```
std::string NTV2RPCClientAPI::ConnectParam(const std::string & inParam) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429148"></a>

## NTV2RPCClientAPI::ConnectHasScheme

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 286 · prototype

```
bool NTV2RPCClientAPI::ConnectHasScheme(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429149"></a>

## NTV2RPCClientAPI::SetConnectParams

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 287 · function

```
bool NTV2RPCClientAPI::SetConnectParams(const NTV2ConnectParams & inNewParams,const bool inAugment=false)
```

AST · строки 287–287

```
287 Возвращает !IsConnected() && SetParams(inNewParams, inAugment)
```

<a id="sym-429150"></a>

## NTV2RPCClientAPI::NTV2ReadRegisterRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 294 · prototype

```
bool NTV2RPCClientAPI::NTV2ReadRegisterRemote(const ULWord regNum,ULWord & outRegValue,const ULWord regMask,const ULWord regShift)
```

Комментарий исходника

```
@{
```

<a id="sym-429151"></a>

## NTV2RPCClientAPI::NTV2WriteRegisterRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 295 · prototype

```
bool NTV2RPCClientAPI::NTV2WriteRegisterRemote(const ULWord regNum,const ULWord regValue,const ULWord regMask,const ULWord regShift)
```

Реализация для этой записи пока не установлена.

<a id="sym-429152"></a>

## NTV2RPCClientAPI::NTV2AutoCirculateRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 296 · prototype

```
bool NTV2RPCClientAPI::NTV2AutoCirculateRemote(AUTOCIRCULATE_DATA & autoCircData)
```

Реализация для этой записи пока не установлена.

<a id="sym-429153"></a>

## NTV2RPCClientAPI::NTV2WaitForInterruptRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 297 · prototype

```
bool NTV2RPCClientAPI::NTV2WaitForInterruptRemote(const INTERRUPT_ENUMS eInterrupt,const ULWord timeOutMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-429154"></a>

## NTV2RPCClientAPI::NTV2DMATransferRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 298 · prototype

```
bool NTV2RPCClientAPI::NTV2DMATransferRemote(const NTV2DMAEngine inDMAEngine,const bool inIsRead,const ULWord inFrameNumber,NTV2Buffer & inOutBuffer,const ULWord inCardOffsetBytes,const ULWord inNumSegments,const ULWord inSegmentHostPitch,const ULWord inSegmentCardPitch,const bool inSynchronous)
```

Реализация для этой записи пока не установлена.

<a id="sym-429155"></a>

## NTV2RPCClientAPI::NTV2MessageRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 303 · prototype

```
bool NTV2RPCClientAPI::NTV2MessageRemote(NTV2_HEADER * pInMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-429156"></a>

## NTV2RPCClientAPI::NTV2GetBoolParamRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 310 · prototype

```
bool NTV2RPCClientAPI::NTV2GetBoolParamRemote(const ULWord inParamID,ULWord & outValue)
```

Комментарий исходника

```
@{
```

<a id="sym-429157"></a>

## NTV2RPCClientAPI::NTV2GetNumericParamRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 311 · prototype

```
bool NTV2RPCClientAPI::NTV2GetNumericParamRemote(const ULWord inParamID,ULWord & outValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-429158"></a>

## NTV2RPCClientAPI::NTV2GetSupportedRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 312 · prototype

```
bool NTV2RPCClientAPI::NTV2GetSupportedRemote(const ULWord inEnumsID,ULWordSet & outSupported)
```

Реализация для этой записи пока не установлена.

<a id="sym-429159"></a>

## NTV2RPCClientAPI::NTV2QueryDevices

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 328 · function

```
bool NTV2RPCClientAPI::NTV2QueryDevices(NTV2StringList & outDeviceInfos)
```

AST · строки 328–328

```
328 Вызывает outDeviceInfos.clear()
328 Возвращает true
```

<a id="sym-429160"></a>

## NTV2RPCClientAPI::NTV2DriverGetBitFileInformationRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 331 · prototype

```
bool NTV2RPCClientAPI::NTV2DriverGetBitFileInformationRemote(BITFILE_INFO_STRUCT & bitFileInfo,const NTV2BitFileType bitFileType)
```

Реализация для этой записи пока не установлена.

<a id="sym-429161"></a>

## NTV2RPCClientAPI::NTV2DriverGetBuildInformationRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 332 · prototype

```
bool NTV2RPCClientAPI::NTV2DriverGetBuildInformationRemote(BUILD_INFO_STRUCT & buildInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-429162"></a>

## NTV2RPCClientAPI::NTV2DownloadTestPatternRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 333 · prototype

```
bool NTV2RPCClientAPI::NTV2DownloadTestPatternRemote(const NTV2Channel channel,const NTV2PixelFormat testPatternFBF,const UWord signalMask,const bool testPatDMAEnb,const ULWord testPatNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-429163"></a>

## NTV2RPCClientAPI::NTV2ReadRegisterMultiRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 335 · prototype

```
bool NTV2RPCClientAPI::NTV2ReadRegisterMultiRemote(const ULWord numRegs,ULWord & outFailedRegNum,NTV2RegInfo outRegs[])
```

Реализация для этой записи пока не установлена.

<a id="sym-429164"></a>

## NTV2RPCClientAPI::NTV2GetDriverVersionRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 336 · prototype

```
bool NTV2RPCClientAPI::NTV2GetDriverVersionRemote(ULWord & outDriverVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-429165"></a>

## NTV2RPCClientAPI::~NTV2RPCClientAPI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 339 · prototype

```
NTV2RPCClientAPI::~NTV2RPCClientAPI()
```

Реализация для этой записи пока не установлена.

<a id="sym-429166"></a>

## NTV2RPCClientAPI::NTV2RPCClientAPI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 342 · prototype

```
NTV2RPCClientAPI::NTV2RPCClientAPI(NTV2ConnectParams inParams,void * pRefCon)
```

Реализация для этой записи пока не установлена.

<a id="sym-429167"></a>

## NTV2RPCClientAPI::NTV2OpenRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 344 · prototype

```
bool NTV2RPCClientAPI::NTV2OpenRemote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429168"></a>

## NTV2RPCClientAPI::NTV2CloseRemote

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 345 · prototype

```
bool NTV2RPCClientAPI::NTV2CloseRemote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429169"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 353 · function

```
std::ostream & operator <<(std::ostream & oss,const NTV2RPCClientAPI & inObj)
```

Возвращает результат inObj.Print с аргументами oss. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 353–353

```
353 Возвращает inObj.Print(oss)
```

<a id="sym-429170"></a>

## NTV2RPCServerAPI::CreateServer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 369 · prototype

```
NTV2RPCServerAPI * NTV2RPCServerAPI::CreateServer(NTV2ConfigParams & inParams)
```

Комментарий исходника

```
@brief		Factory method that instantiates a new NTV2RPCServerAPI instance using a plugin based on the
specified config parameters.
@param[in]	inParams	Specifies the server configuration.
The "Scheme" parameter (required) determines the plugin to load.
@return		If successful, a non-zero pointer to the new NTV2RPCServerAPI instance;  otherwise nullptr (zero).
```

<a id="sym-429171"></a>

## NTV2RPCServerAPI::CreateServer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 379 · prototype

```
NTV2RPCServerAPI * NTV2RPCServerAPI::CreateServer(const std::string & inURL)
```

Комментарий исходника

```
@brief		Factory method that instantiates a new NTV2RPCServerAPI instance using a plugin based on the
specified URL.
@param[in]	inURL	Specifies the server configuration.
The URL scheme (required) determines the plugin to load.
It must start with "ntv2", and the remainder of the name must match a DLL/dylib/so name.
@return		If successful, a non-zero pointer to the new NTV2RPCServerAPI instance;  otherwise nullptr (zero).
```

<a id="sym-429172"></a>

## NTV2RPCServerAPI::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 386 · prototype

```
std::ostream & NTV2RPCServerAPI::Print(std::ostream & oss) const
```

Комментарий исходника

```
@{
```

<a id="sym-429173"></a>

## NTV2RPCServerAPI::IsRunning

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 387 · function

```
bool NTV2RPCServerAPI::IsRunning(void) const
```

AST · строки 387–387

```
387 Возвращает mRunning
```

<a id="sym-429174"></a>

## NTV2RPCServerAPI::ConfigParams

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 394 · prototype

```
NTV2ConfigParams NTV2RPCServerAPI::ConfigParams(void) const
```

Комментарий исходника

```
@{
```

<a id="sym-429175"></a>

## NTV2RPCServerAPI::HasConfigParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 395 · prototype

```
bool NTV2RPCServerAPI::HasConfigParam(const std::string & inParam) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429176"></a>

## NTV2RPCServerAPI::ConfigParam

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 396 · prototype

```
std::string NTV2RPCServerAPI::ConfigParam(const std::string & inParam) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429177"></a>

## NTV2RPCServerAPI::SetConfigParams

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 397 · function

```
bool NTV2RPCServerAPI::SetConfigParams(const NTV2ConfigParams & inNewParams,const bool inAugment=false)
```

Возвращает результат SetParams с аргументами inNewParams, inAugment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает SetParams(inNewParams, inAugment)
```

<a id="sym-429178"></a>

## NTV2RPCServerAPI::RunServer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 404 · prototype

```
void NTV2RPCServerAPI::RunServer(void)
```

Комментарий исходника

```
@{
```

<a id="sym-429179"></a>

## NTV2RPCServerAPI::Stop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 405 · function

```
void NTV2RPCServerAPI::Stop(void)
```

Выполняет присваивание mTerminate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–405

```
405 Записывает в mTerminate значение true
```

<a id="sym-429180"></a>

## NTV2RPCServerAPI::NTV2RPCServerAPI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 409 · prototype

```
NTV2RPCServerAPI::NTV2RPCServerAPI(NTV2ConnectParams inParams,void * pRefCon)
```

Вхождение вызова · строки 409–409

```
409 В теле другой функции вызывается NTV2RPCServerAPI (NTV2ConnectParams inParams, void * pRefCon). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-429181"></a>

## NTV2RPCServerAPI::~NTV2RPCServerAPI

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 410 · prototype

```
NTV2RPCServerAPI::~NTV2RPCServerAPI()
```

Реализация для этой записи пока не установлена.

<a id="sym-429182"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubaccess.h, строка 418 · function

```
std::ostream & operator <<(std::ostream & oss,const NTV2RPCServerAPI & inObj)
```

Возвращает результат inObj.Print с аргументами oss. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 418–418

```
418 Возвращает inObj.Print(oss)
```

<a id="sym-429183"></a>

## ntv2nub::kDisableByteSwap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 23 · prototype

```
const bool ntv2nub::kDisableByteSwap(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-429184"></a>

## ntv2nub::kEnableByteSwapIfNeeded

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 24 · prototype

```
const bool ntv2nub::kEnableByteSwapIfNeeded(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-429185"></a>

## ntv2nub::PUSHU8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 26 · function

```
void ntv2nub::PUSHU8(const uint8_t inVal,std::vector<uint8_t> & inArr)
```

Передаёт управление inArr.push_back с аргументами inVal. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает inArr.push_back(inVal)
```

<a id="sym-429186"></a>

## ntv2nub::PUSHU16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 31 · function

```
void ntv2nub::PUSHU16(const uint16_t inVal,std::vector<uint8_t> & inArr,const bool dontSwap=false)
```

AST · строки 31–36

```
33 Объявляет — const uint16_t _u16 ((NTV2HostIsBigEndian || dontSwap) ? inVal : NTV2EndianSwap16HtoB(inVal));
34 Объявляет — const UByte * _pU16 (reinterpret_cast<const UByte*>(&_u16));
35 Вызывает inArr.push_back(_pU16[0])
35 Вызывает inArr.push_back(_pU16[1])
```

<a id="sym-429187"></a>

## ntv2nub::PUSHU32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 38 · function

```
void ntv2nub::PUSHU32(const uint32_t inVal,std::vector<uint8_t> & inArr,const bool dontSwap=false)
```

AST · строки 38–44

```
40 Объявляет — const uint32_t _u32 ((NTV2HostIsBigEndian || dontSwap) ? inVal : NTV2EndianSwap32HtoB(inVal));
41 Объявляет — const UByte * _pU32 (reinterpret_cast<const UByte*>(&_u32));
42 Вызывает inArr.push_back(_pU32[0])
42 Вызывает inArr.push_back(_pU32[1])
43 Вызывает inArr.push_back(_pU32[2])
43 Вызывает inArr.push_back(_pU32[3])
```

<a id="sym-429188"></a>

## ntv2nub::PUSHU64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 46 · function

```
void ntv2nub::PUSHU64(const uint64_t inVal,std::vector<uint8_t> & inArr,const bool dontSwap=false)
```

AST · строки 46–54

```
48 Объявляет — const uint64_t _u64 ((NTV2HostIsBigEndian || dontSwap) ? inVal : NTV2EndianSwap64HtoB(inVal));
49 Объявляет — const UByte * _pU64 (reinterpret_cast<const UByte*>(&_u64));
50 Вызывает inArr.push_back(_pU64[0])
50 Вызывает inArr.push_back(_pU64[1])
51 Вызывает inArr.push_back(_pU64[2])
51 Вызывает inArr.push_back(_pU64[3])
52 Вызывает inArr.push_back(_pU64[4])
52 Вызывает inArr.push_back(_pU64[5])
53 Вызывает inArr.push_back(_pU64[6])
53 Вызывает inArr.push_back(_pU64[7])
```

<a id="sym-429189"></a>

## ntv2nub::POPU8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 56 · function

```
void ntv2nub::POPU8(uint8_t & outVal,const std::vector<uint8_t> & inArr,std::size_t & inOutNdx)
```

AST · строки 56–59

```
58 Записывает в outVal значение inArr.at(inOutNdx++)
```

<a id="sym-429190"></a>

## ntv2nub::POPU16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 61 · function

```
void ntv2nub::POPU16(uint16_t & outVal,const std::vector<uint8_t> & inArr,std::size_t & inOutNdx,const bool dontSwap=false)
```

AST · строки 61–67

```
63 Объявляет — uint16_t _u16(0);
64 Операция — UByte * _pU8(reinterpret_cast<UByte*>(&_u16))
65 Записывает в _pU8[0] значение inArr.at(inOutNdx++)
65 Записывает в _pU8[1] значение inArr.at(inOutNdx++)
66 Записывает в outVal значение (NTV2HostIsBigEndian || dontSwap) ? _u16 : NTV2EndianSwap16BtoH(_u16)
```

<a id="sym-429191"></a>

## ntv2nub::POPU32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 69 · function

```
void ntv2nub::POPU32(uint32_t & outVal,const std::vector<uint8_t> & inArr,std::size_t & inOutNdx,const bool dontSwap=false)
```

AST · строки 69–76

```
71 Объявляет — uint32_t _u32(0);
72 Операция — UByte * _pU8(reinterpret_cast<UByte*>(&_u32))
73 Записывает в _pU8[0] значение inArr.at(inOutNdx++)
73 Записывает в _pU8[1] значение inArr.at(inOutNdx++)
74 Записывает в _pU8[2] значение inArr.at(inOutNdx++)
74 Записывает в _pU8[3] значение inArr.at(inOutNdx++)
75 Записывает в outVal значение (NTV2HostIsBigEndian || dontSwap) ? _u32 : NTV2EndianSwap32BtoH(_u32)
```

<a id="sym-429192"></a>

## ntv2nub::POPU64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2nubtypes.h, строка 78 · function

```
void ntv2nub::POPU64(uint64_t & outVal,const std::vector<uint8_t> & inArr,std::size_t & inOutNdx,const bool dontSwap=false)
```

AST · строки 78–87

```
80 Объявляет — uint32_t _u64(0);
81 Операция — UByte * _pU8(reinterpret_cast<UByte*>(&_u64))
82 Записывает в _pU8[0] значение inArr.at(inOutNdx++)
82 Записывает в _pU8[1] значение inArr.at(inOutNdx++)
83 Записывает в _pU8[2] значение inArr.at(inOutNdx++)
83 Записывает в _pU8[3] значение inArr.at(inOutNdx++)
84 Записывает в _pU8[4] значение inArr.at(inOutNdx++)
84 Записывает в _pU8[5] значение inArr.at(inOutNdx++)
85 Записывает в _pU8[6] значение inArr.at(inOutNdx++)
85 Записывает в _pU8[7] значение inArr.at(inOutNdx++)
86 Записывает в outVal значение (NTV2HostIsBigEndian || dontSwap) ? _u64 : NTV2EndianSwap64BtoH(_u64)
```

<a id="sym-429193"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 60 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2AudioChannelPairs & inSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-429194"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 64 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2AudioChannelQuads & inSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-429195"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 68 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2AudioChannelOctets & inSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-429196"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 73 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2DoubleArray & inVector)
```

Реализация для этой записи пока не установлена.

<a id="sym-429197"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 79 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStr,const NTV2DIDSet & inDIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-429198"></a>

## NTV2PrintULWordVector

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3892 · prototype

```
AJAExport std::ostream & NTV2PrintULWordVector(const NTV2ULWordVector & inObj,std::ostream & inOutStream=std::cout)
```

Комментарий исходника

```
@brief		Streams a human-readable dump of the given NTV2ULWordVector into the specified output stream.
@param[in]	inObj			Specifies the NTV2ULWordVector to be printed on the output stream.
@param		inOutStream		Specifies the output stream to receive the dump. Defaults to std::cout.
@return		A non-constant reference to the given output stream.
```

<a id="sym-429199"></a>

## NTV2PrintChannelList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3904 · prototype

```
AJAExport std::ostream & NTV2PrintChannelList(const NTV2ChannelList & inObj,const bool inCompact=true,std::ostream & inOutStream=std::cout)
```

Комментарий исходника

```
@brief		Streams a human-readable dump of the given NTV2ChannelList into the specified output stream.
@param[in]	inObj			Specifies the NTV2ChannelList to be streamed to the output stream.
@param		inCompact		Use 'true' for a compact display (the default);	 otherwise use 'false' for a long-format.
@param		inOutStream		Specifies the output stream to receive the dump. Defaults to std::cout.
@return		A non-constant reference to the given output stream.
```

<a id="sym-429200"></a>

## NTV2ChannelListToStr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3911 · prototype

```
AJAExport std::string NTV2ChannelListToStr(const NTV2ChannelList & inObj,const bool inCompact=true)
```

Комментарий исходника

```
@return		A human-readable string containing a dump of the channel list.
@param[in]	inObj			Specifies the NTV2ChannelList to be converted.
@param		inCompact		Use 'true' for a compact display (the default);	 otherwise use 'false' for a long-format.
```

<a id="sym-429201"></a>

## NTV2PrintChannelSet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3923 · prototype

```
AJAExport std::ostream & NTV2PrintChannelSet(const NTV2ChannelSet & inObj,const bool inCompact=true,std::ostream & inOutStream=std::cout)
```

Комментарий исходника

```
@brief		Streams a human-readable dump of the given NTV2ChannelSet into the specified output stream.
@param[in]	inObj			Specifies the NTV2ChannelSet to be streamed to the output stream.
@param		inCompact		Use 'true' for a compact display (the default);	 otherwise use 'false' for a long-format.
@param		inOutStream		Specifies the output stream to receive the dump. Defaults to std::cout.
@return		A non-constant reference to the given output stream.
```

<a id="sym-429202"></a>

## NTV2ChannelSetToStr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3930 · prototype

```
AJAExport std::string NTV2ChannelSetToStr(const NTV2ChannelSet & inObj,const bool inCompact=true)
```

Комментарий исходника

```
@return		A human-readable string containing a dump of the channel set.
@param[in]	inObj			Specifies the NTV2ChannelSet to be converted.
@param		inCompact		Use 'true' for a compact display (the default);	 otherwise use 'false' for a long-format.
```

<a id="sym-429203"></a>

## NTV2MakeChannelSet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3937 · prototype

```
AJAExport NTV2ChannelSet NTV2MakeChannelSet(const NTV2Channel inFirstChannel,const UWord inNumChannels=1)
```

Комментарий исходника

```
@param[in]	inFirstChannel	Specifies the first NTV2Channel.
@param		inNumChannels	Specifies the number of channels.
@return		An NTV2ChannelSet having the specified contiguous range of channels.
```

<a id="sym-429204"></a>

## NTV2MakeChannelSet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3943 · prototype

```
AJAExport NTV2ChannelSet NTV2MakeChannelSet(const NTV2ChannelList inChannels)
```

Комментарий исходника

```
@param[in]	inChannels		Specifies the NTV2Channels that should go into the NTV2ChannelSet.
@return		An NTV2ChannelSet having the same channels as contained in the specified list.
```

<a id="sym-429205"></a>

## NTV2MakeChannelList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3950 · prototype

```
AJAExport NTV2ChannelList NTV2MakeChannelList(const NTV2Channel inFirstChannel,const UWord inNumChannels=1)
```

Комментарий исходника

```
@param[in]	inFirstChannel	Specifies the first NTV2Channel.
@param		inNumChannels	Specifies the number of channels.
@return		An NTV2ChannelList having the specified contiguous range of channels.
```

<a id="sym-429206"></a>

## NTV2MakeChannelList

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3956 · prototype

```
AJAExport NTV2ChannelList NTV2MakeChannelList(const NTV2ChannelSet inChannels)
```

Комментарий исходника

```
@param[in]	inChannels		Specifies the NTV2Channels that should go into the NTV2ChannelList.
@return		An NTV2ChannelList having the same channels as contained in the specified set.
```

<a id="sym-429207"></a>

## NTV2PrintAudioSystemSet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3969 · prototype

```
AJAExport std::ostream & NTV2PrintAudioSystemSet(const NTV2AudioSystemSet & inObj,const bool inCompact=true,std::ostream & inOutStream=std::cout)
```

Комментарий исходника

```
@brief		Streams a human-readable dump of the given NTV2AudioSystemSet into the specified output stream.
@param[in]	inObj			Specifies the NTV2AudioSystemSet to be streamed to the output stream.
@param		inCompact		Use 'true' for a compact display (the default);	 otherwise use 'false' for a long-format.
@param		inOutStream		Specifies the output stream to receive the dump. Defaults to std::cout.
@return		A non-constant reference to the given output stream.
```

<a id="sym-429208"></a>

## NTV2AudioSystemSetToStr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3976 · prototype

```
AJAExport std::string NTV2AudioSystemSetToStr(const NTV2AudioSystemSet & inObj,const bool inCompact=true)
```

Комментарий исходника

```
@return		A human-readable string containing a dump of the NTV2AudioSystemSet.
@param[in]	inObj			Specifies the NTV2AudioSystemSet to be render.
@param		inCompact		Use 'true' for a compact display (the default);	 otherwise use 'false' for a long-format.
```

<a id="sym-429209"></a>

## NTV2MakeAudioSystemSet

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 3983 · prototype

```
AJAExport NTV2AudioSystemSet NTV2MakeAudioSystemSet(const NTV2AudioSystem inFirstAudioSystem,const UWord inCount=1)
```

Комментарий исходника

```
@param[in]	inFirstAudioSystem	Specifies the first NTV2AudioSystem.
@param		inCount				Specifies the number of audio systems.
@return		An NTV2AudioSystemSet having the specified contiguous range of NTV2AudioSystems.
```

<a id="sym-429210"></a>

## NTV2_STRUCT_BEGIN

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4021 · prototype

```
NTV2_STRUCT_BEGIN(NTV2RegInfo)
```

[Одноимённые определения макроса](macros.md#macro-1592)

Комментарий исходника

```
@brief	Everything needed to call CNTV2Card::ReadRegister or CNTV2Card::WriteRegister functions.
```

<a id="sym-429211"></a>

## NTV2RegInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4035 · function

```
NTV2RegInfo(const ULWord inRegNum=0,const ULWord inValue=0,const ULWord inMask=0xFFFFFFFF,const ULWord inShift=0)
```

AST · строки 4035–4041

```
4036 Инициализирует — : registerNumber (inRegNum), registerValue (inValue), registerMask (inMask), registerShift (inShift)
4040 Пустое тело функции.
```

<a id="sym-429212"></a>

## Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4050 · function

```
void Set(const ULWord inRegNum,const ULWord inValue,const ULWord inMask=0xFFFFFFFF,const ULWord inShift=0)
```

AST · строки 4050–4052

```
4052 Вызывает setRegNum(inRegNum).setValue(inValue).setMask(inMask).setShift(inShift)
```

<a id="sym-429213"></a>

## MakeInvalid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4056 · function

```
void MakeInvalid(void)
```

AST · строки 4056–4057

```
4057 Записывает в registerNumber значение registerValue = registerMask = registerShift = 0xFFFFFFFF
```

<a id="sym-429214"></a>

## IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4063 · function

```
bool IsValid(void) const
```

AST · строки 4063–4064

```
4063 Возвращает regNum() != 0xFFFFFFFF || value() != 0xFFFFFFFF || mask() != 0xFFFFFFFF || shift() != 0xFFFFFFFF
```

<a id="sym-429215"></a>

## operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4072 · function

```
bool operator ==(const NTV2RegInfo & inRHS) const
```

AST · строки 4072–4073

```
4072 Возвращает regNum() == inRHS.regNum() && value() == inRHS.value() && mask() == inRHS.mask() && shift() == inRHS.shift()
```

<a id="sym-429216"></a>

## operator <

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4079 · prototype

```
bool operator <(const NTV2RegInfo & inRHS) const
```

Комментарий исходника

```
@return		True if I'm less than the right-hand-side NTV2RegInfo.
@param[in]	inRHS		Specifies the right-hand-side NTV2RegInfo that will be compared to me.
@note		To synthesize the other comparison operators (!=, <=, >, >=), in client code, add "#include <utility>", and "using namespace std::rel_ops;".
```

<a id="sym-429217"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4088 · prototype

```
std::ostream & Print(std::ostream & outputStream,const bool inAsCode=false) const
```

Комментарий исходника

```
@brief		Renders me to the given output stream in a human-readable format.
@param		outputStream	Specifies the output stream in which to Print my contents.
@param		inAsCode		Deprecated as of SDK 16.0 -- use PrintCode instead. Defaults to false.
If true, renders me as source code.
@return		The output stream.
```

<a id="sym-429218"></a>

## PrintCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4097 · prototype

```
std::ostream & PrintCode(std::ostream & outputStream,const int inRadix=16,const NTV2DeviceID inDeviceID=DEVICE_ID_INVALID) const
```

Комментарий исходника

```
@brief		Renders me to the given output stream as source code using a "WriteRegister" function call.
@param		outputStream	Specifies the output stream to write into.
@param[in]	inRadix			Optionally specifies the radix to use for the my register value. Defaults to hexadecimal (base 16).
@param[in]	inDeviceID		Optionally specifies the ::NTV2DeviceID for properly interpreting my register values.
@return		The output stream.
```

<a id="sym-429219"></a>

## regNum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4099 · function

```
ULWord regNum(void) const
```

AST · строки 4099–4099

```
4099 Возвращает registerNumber
```

<a id="sym-429220"></a>

## value

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4100 · function

```
ULWord value(void) const
```

AST · строки 4100–4100

```
4100 Возвращает registerValue
```

<a id="sym-429221"></a>

## mask

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4101 · function

```
ULWord mask(void) const
```

AST · строки 4101–4101

```
4101 Возвращает registerMask
```

<a id="sym-429222"></a>

## shift

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4102 · function

```
ULWord shift(void) const
```

AST · строки 4102–4102

```
4102 Возвращает registerShift
```

<a id="sym-429223"></a>

## setRegNum

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4103 · function

```
NTV2RegInfo & setRegNum(const ULWord val)
```

Границы Ctags · строки 4103–4103

```
4103 Записывает в registerNumber значение val
4103 Возвращает *this
```

<a id="sym-429224"></a>

## setValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4104 · function

```
NTV2RegInfo & setValue(const ULWord val)
```

Границы Ctags · строки 4104–4104

```
4104 Записывает в registerShift значение val
4104 Возвращает *this
```

<a id="sym-429225"></a>

## setMask

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4105 · function

```
NTV2RegInfo & setMask(const ULWord val)
```

Границы Ctags · строки 4105–4105

```
4105 Записывает в registerMask значение val
4105 Возвращает *this
```

<a id="sym-429226"></a>

## setShift

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4106 · function

```
NTV2RegInfo & setShift(const ULWord val)
```

Границы Ctags · строки 4106–4106

```
4106 Если (val < 32)
4106   Записывает в registerShift значение val
4106 Возвращает *this
```

<a id="sym-429227"></a>

## FindFirstMatchingRegisterNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4126 · prototype

```
AJAExport NTV2RegReadsConstIter FindFirstMatchingRegisterNumber(const uint32_t inRegNum,const NTV2RegReads & inRegInfos)
```

Комментарий исходника

```
@brief		Returns a const iterator to the first entry in the NTV2RegInfo collection with a matching register number.
@param[in]	inRegNum	Specifies the register number of interest.
@param[in]	inRegInfos	Specifies the NTV2RegInfo collection to search.
@return		A const_iterator that references the entry in the NTV2RegInfo collection, or "end()" if not found.
```

<a id="sym-429228"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4134 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2RegInfo & inObj)
```

Комментарий исходника

```
@brief		Writes the given NTV2RegInfo to the specified output stream.
@param		inOutStream Specifies the output stream to receive the human-readable representation of the NTV2RegInfo instance.
@param[in]	inObj		Specifies the NTV2RegInfo instance to print to the output stream.
@return A non-constant reference to the specified output stream.
```

<a id="sym-429229"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4142 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2RegisterWrites & inObj)
```

Комментарий исходника

```
@brief		Writes the given NTV2RegisterWrites to the specified output stream.
@param		inOutStream Specifies the output stream to receive the human-readable representation of the NTV2RegisterWrites instance.
@param[in]	inObj		Specifies the NTV2RegisterWrites instance to print to the output stream.
@return A non-constant reference to the specified output stream.
```

<a id="sym-429230"></a>

## NTV2RoutingEntry::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4153 · prototype

```
NTV2RoutingEntry & NTV2RoutingEntry::operator =(const NTV2RegInfo & inRHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-429231"></a>

## AutoCircVidProcInfo::AutoCircVidProcInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4367 · prototype

```
AJAExport AutoCircVidProcInfo::AutoCircVidProcInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-429232"></a>

## AUTOCIRCULATE_DATA::AUTOCIRCULATE_DATA

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4546 · prototype

```
AJAExport AUTOCIRCULATE_DATA::AUTOCIRCULATE_DATA(const AUTO_CIRC_COMMAND inCommand=AUTO_CIRC_COMMAND_INVALID,const NTV2Crosspoint inCrosspoint=NTV2CROSSPOINT_INVALID)
```

Реализация для этой записи пока не установлена.

<a id="sym-429233"></a>

## AUTOCIRCULATE_DATA::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4547 · prototype

```
AJAExport std::ostream & AUTOCIRCULATE_DATA::Print(std::ostream & oss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429234"></a>

## AutoCircGenericTask::AutoCircGenericTask

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 4887 · function

```
AJAExport AutoCircGenericTask::AutoCircGenericTask()
```

AST · строки 4887–4887

```
4887 Записывает в u.registerTask.regNum значение u.registerTask.mask = u.registerTask.shift = u.registerTask.value = 0
```

<a id="sym-429235"></a>

## NTV2FrameSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5794 · function

```
NTV2FrameSize NTV2FrameSize(const ULWord inWidth=0,const ULWord inHeight=0)
```

AST · строки 5794–5794

```
5794 Вызывает Set (inWidth, inHeight)
```

<a id="sym-429236"></a>

## NTV2FrameSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5795 · function

```
NTV2FrameSize(const NTV2FrameGeometry inFG)
```

AST · строки 5795–5795

```
5795 Вызывает set(FGWidth(inFG), FGHeight(inFG))
```

<a id="sym-429237"></a>

## width

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5796 · function

```
ULWord width(void) const
```

AST · строки 5796–5796

```
5796 Возвращает mWidth
```

<a id="sym-429238"></a>

## height

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5797 · function

```
ULWord height(void) const
```

AST · строки 5797–5797

```
5797 Возвращает mHeight
```

<a id="sym-429239"></a>

## isValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5798 · function

```
bool isValid(void) const
```

AST · строки 5798–5798

```
5798 Возвращает magnitude() > 0
```

<a id="sym-429240"></a>

## operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5799 · function

```
bool operator ==(const NTV2FrameSize & rhs) const
```

AST · строки 5799–5799

```
5799 Возвращает magnitude() == rhs.magnitude()
```

<a id="sym-429241"></a>

## operator <

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5800 · function

```
bool operator <(const NTV2FrameSize & rhs) const
```

AST · строки 5800–5800

```
5800 Возвращает magnitude() < rhs.magnitude()
```

<a id="sym-429242"></a>

## operator bool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5801 · function

```
operator bool() const
```

Возвращает результат isValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5801–5801

```
5801 Возвращает isValid()
```

<a id="sym-429243"></a>

## operator NTV2FrameGeometry

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5802 · prototype

```
operator NTV2FrameGeometry() const
```

Реализация для этой записи пока не установлена.

<a id="sym-429244"></a>

## setWidth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5809 · function

```
NTV2FrameSize & setWidth(const ULWord inValue)
```

Границы Ctags · строки 5809–5809

```
5809 Записывает в mWidth значение inValue
5809 Возвращает *this
```

<a id="sym-429245"></a>

## setHeight

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5816 · function

```
NTV2FrameSize & setHeight(const ULWord inValue)
```

Границы Ctags · строки 5816–5816

```
5816 Записывает в mHeight значение inValue
5816 Возвращает *this
```

<a id="sym-429246"></a>

## set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5824 · function

```
NTV2FrameSize & set(const ULWord inWidth,const ULWord inHeight)
```

Границы Ctags · строки 5824–5824

```
5824 Возвращает setWidth(inWidth).setHeight(inHeight)
```

<a id="sym-429247"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5831 · function

```
NTV2FrameSize & operator =(const NTV2FrameGeometry & rhs)
```

Границы Ctags · строки 5831–5831

```
5831 Возвращает set(FGWidth(rhs), FGHeight(rhs))
```

<a id="sym-429248"></a>

## reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5837 · function

```
NTV2FrameSize & reset(void)
```

Границы Ctags · строки 5837–5837

```
5837 Возвращает set (0, 0)
```

<a id="sym-429249"></a>

## swap

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5843 · function

```
NTV2FrameSize & swap(void)
```

Границы Ctags · строки 5843–5843

```
5843 Возвращает set (height(), width())
```

<a id="sym-429250"></a>

## GetWidth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5846 · function

```
ULWord GetWidth(void) const
```

Возвращает результат width без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5846–5846

```
5846 Возвращает width()
```

<a id="sym-429251"></a>

## GetHeight

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5847 · function

```
ULWord GetHeight(void) const
```

Возвращает результат height без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5847–5847

```
5847 Возвращает height()
```

<a id="sym-429252"></a>

## Width

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5848 · function

```
ULWord Width(void) const
```

Возвращает результат width без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5848–5848

```
5848 Возвращает width()
```

<a id="sym-429253"></a>

## Height

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5849 · function

```
ULWord Height(void) const
```

Возвращает результат height без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5849–5849

```
5849 Возвращает height()
```

<a id="sym-429254"></a>

## IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5850 · function

```
bool IsValid(void) const
```

Возвращает результат isValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5850–5850

```
5850 Возвращает isValid()
```

<a id="sym-429255"></a>

## SetWidth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5851 · function

```
NTV2FrameSize & SetWidth(const ULWord v)
```

Возвращает результат setWidth с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5851–5851

```
5851 Возвращает setWidth(v)
```

<a id="sym-429256"></a>

## SetHeight

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5852 · function

```
NTV2FrameSize & SetHeight(const ULWord v)
```

Возвращает результат setHeight с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5852–5852

```
5852 Возвращает setHeight(v)
```

<a id="sym-429257"></a>

## Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5853 · function

```
NTV2FrameSize & Set(const ULWord w,const ULWord h)
```

Возвращает результат set с аргументами w,h. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5853–5853

```
5853 Возвращает set(w,h)
```

<a id="sym-429258"></a>

## Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5854 · function

```
NTV2FrameSize & Reset(void)
```

Возвращает результат reset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5854–5854

```
5854 Возвращает reset()
```

<a id="sym-429259"></a>

## FGWidth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5857 · prototype

```
ULWord FGWidth(const NTV2FrameGeometry fg)
```

Реализация для этой записи пока не установлена.

<a id="sym-429260"></a>

## FGHeight

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5858 · prototype

```
ULWord FGHeight(const NTV2FrameGeometry fg)
```

Реализация для этой записи пока не установлена.

<a id="sym-429261"></a>

## magnitude

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5861 · function

```
NTV2_BEGIN_PROTECTED uint64_t magnitude(void) const
```

AST · строки 5861–5861

```
5861 Возвращает (uint64_t(width()) << 32) | uint64_t(height())
```

<a id="sym-429262"></a>

## NTV2SegmentedXferInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5898 · function

```
NTV2SegmentedXferInfo NTV2SegmentedXferInfo()
```

AST · строки 5898–5905

```
5899 Инициализирует — : mFlags (0), mNumSegments (0), mElementsPerSegment (0), mInitialSrcOffset (0), mInitialDstOffset (0), mSrcElementsPerRow (0), mDstElementsPerRow (0)
5905 Вызывает setElementLength(1)
```

<a id="sym-429263"></a>

## isValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5911 · function

```
bool isValid(void) const
```

AST · строки 5911–5911

```
5911 Возвращает getSegmentCount() && getSegmentLength() ? true : false
```

<a id="sym-429264"></a>

## getSegmentCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5912 · function

```
ULWord getSegmentCount(void) const
```

AST · строки 5912–5912

```
5912 Возвращает mNumSegments
```

<a id="sym-429265"></a>

## getSegmentLength

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5913 · function

```
ULWord getSegmentLength(void) const
```

AST · строки 5913–5913

```
5913 Возвращает mElementsPerSegment
```

<a id="sym-429266"></a>

## getSourceOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5914 · function

```
ULWord getSourceOffset(void) const
```

AST · строки 5914–5914

```
5914 Возвращает mInitialSrcOffset
```

<a id="sym-429267"></a>

## getDestOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5915 · function

```
ULWord getDestOffset(void) const
```

AST · строки 5915–5915

```
5915 Возвращает mInitialDstOffset
```

<a id="sym-429268"></a>

## getSourcePitch

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5916 · function

```
ULWord getSourcePitch(void) const
```

AST · строки 5916–5916

```
5916 Возвращает mSrcElementsPerRow
```

<a id="sym-429269"></a>

## getDestPitch

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5917 · function

```
ULWord getDestPitch(void) const
```

AST · строки 5917–5917

```
5917 Возвращает mDstElementsPerRow
```

<a id="sym-429270"></a>

## getElementLength

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5924 · function

```
ULWord getElementLength(void) const
```

AST · строки 5924–5924

```
5924 Возвращает ULWord(1 << (mFlags & 3))
```

<a id="sym-429271"></a>

## isSourceBottomUp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5925 · function

```
bool isSourceBottomUp(void) const
```

AST · строки 5925–5925

```
5925 Возвращает mFlags & BIT(8) ? true : false
```

<a id="sym-429272"></a>

## isSourceTopDown

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5926 · function

```
bool isSourceTopDown(void) const
```

AST · строки 5926–5926

```
5926 Возвращает mFlags & BIT(8) ? false : true
```

<a id="sym-429273"></a>

## isDestBottomUp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5927 · function

```
bool isDestBottomUp(void) const
```

AST · строки 5927–5927

```
5927 Возвращает mFlags & BIT(9) ? true : false
```

<a id="sym-429274"></a>

## isDestTopDown

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5928 · function

```
bool isDestTopDown(void) const
```

AST · строки 5928–5928

```
5928 Возвращает mFlags & BIT(9) ? false : true
```

<a id="sym-429275"></a>

## getTotalElements

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5929 · function

```
ULWord getTotalElements(void) const
```

AST · строки 5929–5929

```
5929 Возвращает getSegmentCount() * getSegmentLength()
```

<a id="sym-429276"></a>

## getTotalBytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5930 · function

```
ULWord getTotalBytes(void) const
```

AST · строки 5930–5930

```
5930 Возвращает getTotalElements() * getElementLength()
```

<a id="sym-429277"></a>

## getSourceEndOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5935 · function

```
ULWord getSourceEndOffset(void) const
```

AST · строки 5935–5936

```
5936 Возвращает getSourceOffset() + getSourcePitch() * getSegmentCount() + getSegmentLength()
```

<a id="sym-429278"></a>

## getDestEndOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5941 · function

```
ULWord getDestEndOffset(void) const
```

AST · строки 5941–5942

```
5942 Возвращает getDestOffset() + getDestPitch() * getSegmentCount() + getSegmentLength()
```

<a id="sym-429279"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5950 · prototype

```
std::ostream & Print(std::ostream & inStrm,const bool inDumpSegments=false) const
```

Комментарий исходника

```
@brief		Writes a human-readable description of me into a given output stream.
@param		inStrm			A non-constant reference to the output stream that will receive the description.
@param[in]	inDumpSegments	If true, also dumps a description of each segment. Defaults to false.
@return		A reference to the output stream.
```

<a id="sym-429280"></a>

## getSourceCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5957 · prototype

```
std::string getSourceCode(const bool inInclDecl=true) const
```

Комментарий исходника

```
@param[in]	inInclDecl	If true, the default, include a declaration statement in the source code.
@return		A string containing C++ source code that, when compiled, will result in a NTV2SegmentedXferInfo
instance that will perfectly match me.
```

<a id="sym-429281"></a>

## containsElementAtOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5963 · prototype

```
bool containsElementAtOffset(const ULWord inElementOffset) const
```

Комментарий исходника

```
@param[in]	inElementOffset		Specifies the element offset of interest.
@return		True if the element is contained within me.
```

<a id="sym-429282"></a>

## operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5970 · prototype

```
bool operator !=(const NTV2SegmentedXferInfo & inRHS) const
```

Комментарий исходника

```
@param[in]	inRHS	Specifies the NTV2SegmentedXferInfo to compare with me.
@return		True if not equal.
@note		The element sizes must match (though this ought to be compensated for in the comparison).
```

<a id="sym-429283"></a>

## operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5977 · function

```
bool operator ==(const NTV2SegmentedXferInfo & inRHS) const
```

AST · строки 5977–5977

```
5977 Возвращает !(*this != inRHS)
```

<a id="sym-429284"></a>

## reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5985 · prototype

```
NTV2SegmentedXferInfo & reset(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429285"></a>

## setSegmentInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 5993 · function

```
NTV2SegmentedXferInfo & setSegmentInfo(const ULWord inNumSegs,const ULWord inSegLength)
```

Границы Ctags · строки 5993–5994

```
5994 Возвращает setSegmentCount(inNumSegs).setSegmentLength(inSegLength)
```

<a id="sym-429286"></a>

## setSegmentCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6001 · function

```
NTV2SegmentedXferInfo & setSegmentCount(const ULWord inNumSegments)
```

Границы Ctags · строки 6001–6002

```
6002 Записывает в mNumSegments значение inNumSegments
6002 Возвращает *this
```

<a id="sym-429287"></a>

## setSegmentLength

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6009 · function

```
NTV2SegmentedXferInfo & setSegmentLength(const ULWord inNumElements)
```

Границы Ctags · строки 6009–6010

```
6010 Записывает в mElementsPerSegment значение inNumElements
6010 Возвращает *this
```

<a id="sym-429288"></a>

## setSourceInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6018 · function

```
NTV2SegmentedXferInfo & setSourceInfo(const ULWord inOffset,const ULWord inPitch)
```

Границы Ctags · строки 6018–6019

```
6019 Возвращает setSourceOffset(inOffset).setSourcePitch(inPitch)
```

<a id="sym-429289"></a>

## setSourceOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6026 · function

```
NTV2SegmentedXferInfo & setSourceOffset(const ULWord inOffset)
```

Границы Ctags · строки 6026–6027

```
6027 Записывает в mInitialSrcOffset значение inOffset
6027 Возвращает *this
```

<a id="sym-429290"></a>

## setSourcePitch

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6034 · function

```
NTV2SegmentedXferInfo & setSourcePitch(const ULWord inPitch)
```

Границы Ctags · строки 6034–6035

```
6035 Записывает в mSrcElementsPerRow значение inPitch
6035 Возвращает *this
```

<a id="sym-429291"></a>

## setSourceDirection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6043 · function

```
NTV2SegmentedXferInfo & setSourceDirection(const bool inTopDown)
```

Границы Ctags · строки 6043–6048

```
6044 Обновляет mFlags операцией &= с ~(BIT(8))
6045 Если (!inTopDown)
6046   Обновляет mFlags операцией |= с BIT(8)
6047 Возвращает *this
```

<a id="sym-429292"></a>

## setSourceFlipped

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6055 · function

```
NTV2SegmentedXferInfo & setSourceFlipped(const bool inFlipped=Direction_Flipped)
```

Возвращает результат setSourceDirection с аргументами inFlipped. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6055–6055

```
6055 Возвращает setSourceDirection(inFlipped)
```

<a id="sym-429293"></a>

## setDestInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6063 · function

```
NTV2SegmentedXferInfo & setDestInfo(const ULWord inOffset,const ULWord inPitch)
```

Границы Ctags · строки 6063–6064

```
6064 Возвращает setDestOffset(inOffset).setDestPitch(inPitch)
```

<a id="sym-429294"></a>

## setDestOffset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6071 · function

```
NTV2SegmentedXferInfo & setDestOffset(const ULWord inOffset)
```

Границы Ctags · строки 6071–6071

```
6071 Записывает в mInitialDstOffset значение inOffset
6071 Возвращает *this
```

<a id="sym-429295"></a>

## setDestPitch

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6078 · function

```
NTV2SegmentedXferInfo & setDestPitch(const ULWord inPitch)
```

Границы Ctags · строки 6078–6078

```
6078 Записывает в mDstElementsPerRow значение inPitch
6078 Возвращает *this
```

<a id="sym-429296"></a>

## setDestDirection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6086 · function

```
NTV2SegmentedXferInfo & setDestDirection(const bool inTopDown)
```

Границы Ctags · строки 6086–6091

```
6087 Обновляет mFlags операцией &= с ~(BIT(9))
6088 Если (!inTopDown)
6089   Обновляет mFlags операцией |= с BIT(9)
6090 Возвращает *this
```

<a id="sym-429297"></a>

## setDestFlipped

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6098 · function

```
NTV2SegmentedXferInfo & setDestFlipped(const bool inFlipped=Direction_Flipped)
```

Возвращает результат setDestDirection с аргументами inFlipped. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6098–6098

```
6098 Возвращает setDestDirection(inFlipped)
```

<a id="sym-429298"></a>

## setElementLength

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6106 · function

```
NTV2SegmentedXferInfo & setElementLength(const ULWord inBytesPerElement)
```

Границы Ctags · строки 6106–6117

```
6108 Если (inBytesPerElement && inBytesPerElement < 9)
6109   Если (!(inBytesPerElement & (inBytesPerElement - 1)))
6111     Объявляет — ULWord num(inBytesPerElement), lengthBits(0);
6112     Цикл с условием — while (num >>= 1)
6113       Операция — lengthBits++
6114     Записывает в mFlags значение (mFlags & ~3UL) | (lengthBits & 3UL)
6116 Возвращает *this
```

<a id="sym-429299"></a>

## swapSourceAndDestination

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6122 · prototype

```
NTV2SegmentedXferInfo & swapSourceAndDestination(void)
```

Комментарий исходника

```
@brief		Swaps my source and destination offsets, pitches and scan directions.
@return		A reference to me.
```

<a id="sym-429300"></a>

## NTV2_STRUCT_END

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6147 · prototype

```
NTV2_END_PRIVATE NTV2_STRUCT_END(NTV2SegmentedXferInfo)
```

[Одноимённые определения макроса](macros.md#macro-1593)

<a id="sym-429301"></a>

## NTV2Buffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6212 · prototype

```
NTV2_END_PRIVATE NTV2Buffer(const void * pInUserPointer,const size_t inByteCount)
```

Комментарий исходника

```
@brief		Constructs me from a client-supplied address and size.
@param[in]	pInUserPointer	Specifies the user-space virtual memory address. The client is entirely responsible for it.
Ignored if inByteCount is zero.
@param[in]	inByteCount		Specifies the byte count. Ignored if pInUserPointer is NULL.
```

<a id="sym-429302"></a>

## NTV2Buffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6221 · prototype

```
NTV2Buffer(const size_t inByteCount=0)
```

Комментарий исходника

```
@brief		Constructs me from a client-specified byte count.
In this case, I assume full responsibility for automatically freeing the memory I allocate.
@param[in]	inByteCount		Optionally specifies the size of the allocated buffer, in bytes. Defaults to zero.
If non-zero, causes Allocate to be called, and if successful, automatically zeroes the buffer.
If zero (the default), I don't allocate anything, and my host pointer will be NULL.
```

<a id="sym-429303"></a>

## NTV2Buffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6227 · prototype

```
NTV2Buffer(const NTV2Buffer & inObj)
```

Комментарий исходника

```
@brief		Constructs me from another NTV2Buffer instance.
@param[in]	inObj		NTV2Buffer instance to "deep" copy into me.
```

<a id="sym-429304"></a>

## ~NTV2Buffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6232 · prototype

```
~NTV2Buffer()
```

Комментарий исходника

```
@brief		My destructor. If I'm responsible for the memory, I free it here.
```

<a id="sym-429305"></a>

## GetHostPointer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6242 · function

```
void * GetHostPointer(void) const
```

AST · строки 6242–6248

```
6244 Если (sizeof(int*) == 4)
6245   Возвращает reinterpret_cast <void*>((fUserSpacePtr & 0xFFFFFFFF00000000) >> 32)
6246 Иначе
6247   Возвращает reinterpret_cast <void*>(fUserSpacePtr)
```

<a id="sym-429306"></a>

## GetRawHostPointer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6254 · function

```
ULWord64 GetRawHostPointer(void) const
```

AST · строки 6254–6254

```
6254 Возвращает fUserSpacePtr
```

<a id="sym-429307"></a>

## GetByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6259 · function

```
ULWord GetByteCount(void) const
```

AST · строки 6259–6259

```
6259 Возвращает fByteCount
```

<a id="sym-429308"></a>

## IsAllocatedBySDK

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6265 · function

```
bool IsAllocatedBySDK(void) const
```

AST · строки 6265–6265

```
6265 Возвращает fFlags & NTV2Buffer_ALLOCATED ? true : false
```

<a id="sym-429309"></a>

## IsProvidedByClient

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6271 · function

```
bool IsProvidedByClient(void) const
```

AST · строки 6271–6271

```
6271 Возвращает fFlags & NTV2Buffer_ALLOCATED ? false : true
```

<a id="sym-429310"></a>

## IsPageAligned

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6276 · function

```
bool IsPageAligned(void) const
```

AST · строки 6276–6276

```
6276 Возвращает fFlags & NTV2Buffer_PAGE_ALIGNED ? true : false
```

<a id="sym-429311"></a>

## IsNULL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6281 · function

```
bool IsNULL(void) const
```

AST · строки 6281–6281

```
6281 Возвращает GetHostPointer() == AJA_NULL || GetByteCount() == 0
```

<a id="sym-429312"></a>

## operator bool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6286 · function

```
operator bool() const
```

Границы Ctags · строки 6286–6286

```
6286 Возвращает !IsNULL()
```

<a id="sym-429313"></a>

## operator size_t

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6291 · function

```
operator size_t() const
```

Границы Ctags · строки 6291–6291

```
6291 Возвращает size_t(GetByteCount())
```

<a id="sym-429314"></a>

## GetHostAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6300 · prototype

```
void * GetHostAddress(const ULWord inByteOffset,const bool inFromEnd=false) const
```

Комментарий исходника

```
@param[in]	inByteOffset	Specifies the offset from the start (or end) of my memory buffer.
Must be less than my size (see GetByteCount).
@param[in]	inFromEnd		Specify 'true' to reference the end of my buffer.
Specify 'false' (the default) to reference the start of my buffer.
@return		The host address of the given byte. Returns NULL upon failure.
```

<a id="sym-429315"></a>

## Find

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6311 · function

```
bool Find(const T & inValue,int & inOutIndex) const
```

AST с фрагментами · строки 6311–6335

```
6313 Объявляет — const bool isAscending(inOutIndex >= 0);
6314 Объявляет — const int maxNdx(int(GetByteCount()) / sizeof(T));
6315 Если (isAscending && inOutIndex >= maxNdx)
6316   Возвращает false
6317 Если (!isAscending && (1 - inOutIndex) >= maxNdx)
6318   Возвращает false
6319 Объявляет — const T * pValues(*this);
6320 Если (isAscending)
6322   Цикл — for (int ndx(inOutIndex); ndx < maxNdx; ndx++)
6323     Если (pValues[ndx] == inValue)
6324       Записывает в inOutIndex значение ndx
6324       Возвращает true
6326 Иначе
6328   Объявляет — const int minNdx(0 - maxNdx);
6329   Цикл — for (int ndx(inOutIndex); ndx >= minNdx; ndx++)
6330     Если (pValues[maxNdx + ndx] == inValue)
6331       Записывает в inOutIndex значение ndx
6331       Возвращает true
6333 Записывает в inOutIndex значение 0
6334 Возвращает false
```

<a id="sym-429316"></a>

## FindAll

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6342 · prototype

```
ULWordSet & FindAll(ULWordSet & outOffsets,const NTV2Buffer & inValue) const
```

Комментарий исходника

```
@return		A non-const reference to the outOffsets parameter.
@param[out]	outOffsets	Receives the byte offsets to every occurrence in my buffer.
@param[in]	inValue		Specifies the data to search for.
```

<a id="sym-429317"></a>

## IsContentEqual

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6350 · prototype

```
bool IsContentEqual(const NTV2Buffer & inBuffer,const ULWord inByteOffset=0,const ULWord inByteCount=0xFFFFFFFF) const
```

Комментарий исходника

```
@return		True if the given memory buffer's contents are identical to my own.
@param[in]	inBuffer		Specifies the memory buffer whose contents are to be compared with mine.
@param[in]	inByteOffset	Specifies the byte offset to start comparing. Defaults to the first byte.
@param[in]	inByteCount		Specifies the maximum number of bytes to compare. Defaults to 0xFFFFFFFF (entire buffer).
```

<a id="sym-429318"></a>

## NextDifference

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6360 · prototype

```
bool NextDifference(const NTV2Buffer & inBuffer,ULWord & byteOffset) const
```

Комментарий исходника

```
@brief		Answers with the byte offset to the first or next difference.
@param[in]	inBuffer		Specifies the memory buffer whose contents are to be compared with mine.
The buffer sizes must match.
@param		byteOffset		On entry, specifies the byte offset where comparing starts (use zero to find the first difference);
on exit, receives the byte offset of the next difference found (or 0xFFFFFFFF if identical).
@return		True if successful; otherwise false.
```

<a id="sym-429319"></a>

## GetRingChangedByteRange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6381 · prototype

```
bool GetRingChangedByteRange(const NTV2Buffer & inBuffer,ULWord & outByteOffsetFirst,ULWord & outByteOffsetLast) const
```

Комментарий исходника

```
@brief		Assuming my contents and the contents of the given buffer comprise ring buffers that periodically get overwritten
in contiguous variable-length chunks, answers with the contiguous byte range that differs between the two.
@param[in]	inBuffer			Specifies the memory buffer whose contents are to be compared with mine. Contents are
assumed to comprise a ring buffer, where data periodically gets overwritten in chunks.
@param[out] outByteOffsetFirst	Receives the offset, in bytes, from the start of the buffer, of the first byte of the contiguous
range that's different.
Zero indicates the first byte in the buffer.
If equal to NTV2Buffer::GetByteCount(), then both buffers are identical.
If greater than 'outByteOffsetLast', then a wrap condition exists (see Note).
@param[out] outByteOffsetLast	Receives the offset, in bytes, from the start of the buffer, of the last byte of the contiguous
range that's different.
Zero indicates the first byte in the buffer.
If equal to NTV2Buffer::GetByteCount(), then both buffers are identical.
If less than 'outByteOffsetFirst', a wrap condition exists (see Note).
@note		If a wrap condition exists -- i.e., the contiguous byte range that differs starts near the end and wraps around
to near the front -- then 'outByteOffsetFirst' will be greater than 'outByteOffsetLast'.
@return		True if successful;	 otherwise false.
```

<a id="sym-429320"></a>

## Allocate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6398 · prototype

```
bool Allocate(const size_t inByteCount,const bool inPageAligned=false)
```

Комментарий исходника

```
@brief		Allocates (or re-allocates) my user-space storage using the given byte count.
I assume full responsibility for any memory that I allocate.
@param[in]	inByteCount		Specifies the number of bytes to allocate.
Specifying zero is the same as calling Set(NULL, 0).
@param[in]	inPageAligned	Optionally specifies page alignment. If true, allocates a
page-aligned block. If false (default), uses operator new.
@return		True if successful;	 otherwise false.
@note		Any memory that I was referencing prior to this call that I was responsible for will automatically be freed.
```

<a id="sym-429321"></a>

## Deallocate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6404 · prototype

```
bool Deallocate(void)
```

Комментарий исходника

```
@brief		Deallocates my user-space storage (if I own it -- i.e. from a prior call to Allocate).
@return		True if successful;	 otherwise false.
```

<a id="sym-429322"></a>

## Fill

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6411 · function

```
bool Fill(const T & inValue)
```

AST · строки 6411–6428

```
6413 Объявляет — T* pT = reinterpret_cast<T*>(GetHostPointer());
6414 Если (!pT)
6415   Возвращает false
6418 Объявляет — size_t bufferSize = GetByteCount() / sizeof(T);
6419 Если (bufferSize == 0)
6420   Возвращает false
6423 Цикл — for (size_t i = 0; i < bufferSize; ++i)
6424   Записывает в pT[i] значение inValue
6427 Возвращает true
```

<a id="sym-429323"></a>

## Fill

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6437 · function

```
bool Fill(const T & inValue,const NTV2SegmentedXferInfo & inXferInfo)
```

AST с фрагментами · строки 6437–6464

```
6439 Если (!inXferInfo.isValid())
6440   Возвращает false
6442 Объявляет — NTV2Buffer segData(inXferInfo.getElementLength() * inXferInfo.getSegmentCount() * inXferInfo.getSegmentLength());
6443 Если (!segData.Fill(inValue))
6444   Возвращает false
6447 Объявляет — ULWord srcOffset (0);
6448 Объявляет — ULWord dstOffset (inXferInfo.getDestOffset() * inXferInfo.getElementLength());
6449 Объявляет — const ULWord dstPitch (inXferInfo.getDestPitch() * inXferInfo.getElementLength());
6450 Объявляет — const ULWord bytesPerSeg (inXferInfo.getSegmentLength() * inXferInfo.getElementLength());
6451 Цикл — for (ULWord segNdx(0); segNdx < inXferInfo.getSegmentCount(); segNdx++)
6453   Объявляет — const void * pSrc (segData.GetHostAddress(srcOffset));
6454   Объявляет — void * pDst (GetHostAddress(dstOffset));
6455   Если (!pSrc)
6455     Возвращает false
6456   Если (!pDst)
6456     Возвращает false
6457   Если (dstOffset + bytesPerSeg > GetByteCount())
6458     Возвращает false
6459   Вызывает ::memcpy (pDst, pSrc, bytesPerSeg)
6460   Обновляет srcOffset операцией += с bytesPerSeg
6461   Обновляет dstOffset операцией += с dstPitch
6463 Возвращает true
```

<a id="sym-429324"></a>

## Truncate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6472 · prototype

```
bool Truncate(const size_t inByteCount)
```

Комментарий исходника

```
@brief		Truncates me to the given length. No reallocation takes place.
@param[in]	inByteCount		Specifies my new length. Specify zero to Deallocate.
Otherwise must be less than my current length.
@return		True if successful; otherwise false.
```

<a id="sym-429325"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6478 · prototype

```
NTV2Buffer & operator =(const NTV2Buffer & inRHS)
```

Комментарий исходника

```
@brief		Assigns me from another NTV2Buffer instance.
@param[in]	inRHS		Specifies the NTV2Buffer instance to assign ("deep" copy) to me.
```

<a id="sym-429326"></a>

## Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6490 · prototype

```
bool Set(const void * pInUserPointer,const size_t inByteCount)
```

Комментарий исходника

```
@brief		Sets (or resets) me from a client-supplied address and size.
@param[in]	pInUserPointer	Specifies the user-space virtual memory address. The client is entirely responsible for it.
Ignored if inByteCount is zero.
@param[in]	inByteCount		Specifies the byte count. Ignored if pInUserPointer is NULL.
@return		True if both pInUserPointer and inByteCount agree (i.e. if pInUserPointer
and inByteCount are both zero, or if they're both non-zero);  otherwise false
if they don't agree (i.e. one is non-zero and the other is zero, or vice-versa).
@note		Any memory that I was referencing prior to this call that I was responsible for will automatically be freed.
```

<a id="sym-429327"></a>

## SetAndFill

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6503 · prototype

```
bool SetAndFill(const void * pInUserPointer,const size_t inByteCount,const UByte inValue)
```

Комментарий исходника

```
@brief		Sets (or resets) me from a client-supplied address and size.
@param[in]	pInUserPointer	Specifies the user-space virtual memory address. The client is entirely responsible for it.
Ignored if inByteCount is zero.
@param[in]	inByteCount		Specifies the byte count. Ignored if pInUserPointer is NULL.
@param[in]	inValue			Specifies the value to fill the buffer with.
@return		True if both pInUserPointer and inByteCount agree (i.e. if pInUserPointer and inByteCount
are both zero, or if they're both non-zero);  otherwise false if they don't agree (i.e. one
is non-zero and the other is zero, or vice-versa).
@note		Any memory that I was referencing prior to this call that I was responsible for will automatically be freed.
```

<a id="sym-429328"></a>

## SetFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6512 · prototype

```
bool SetFrom(const NTV2Buffer & inBuffer)
```

Комментарий исходника

```
@brief		Replaces my contents from the given memory buffer without resizing me.
@param[in]	inBuffer	Specifies the memory buffer whose contents are to be copied into my own.
If this buffer is larger than I am, I am not resized; instead, only
those bytes that fit in me will be copied.
@return		True if successful; otherwise false.
```

<a id="sym-429329"></a>

## SetFromHexString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6523 · prototype

```
bool SetFromHexString(const std::string & inStr)
```

Комментарий исходника

```
@brief		Replaces my contents from the given hex-encoded string, resizing me if necessary.
@param[in]	inStr		Specifies the hex-encoded string whose contents will be
decoded and used to resize and fill me. Any whitespace
characters are skipped and ignored. All other characters
must be a hexadecimal digit (upper or lower case).
@return		True if successful; otherwise false.
@see		NTV2Buffer::toHexString
```

<a id="sym-429330"></a>

## CopyFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6531 · prototype

```
bool CopyFrom(const void * pInSrcBuffer,const ULWord inByteCount)
```

Комментарий исходника

```
@brief		Replaces my contents from the given memory buffer, resizing me to the new byte count.
@param[in]	pInSrcBuffer	Specifies the memory buffer whose contents are to be copied into my own.
@param[in]	inByteCount		Specifies the number of bytes to be copied.
@return		True if successful; otherwise false.
```

<a id="sym-429331"></a>

## CopyFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6543 · prototype

```
bool CopyFrom(const NTV2Buffer & inSrcBuffer,const ULWord inSrcByteOffset,const ULWord inDstByteOffset,const ULWord inByteCount)
```

Комментарий исходника

```
@brief		Copies bytes from the given memory buffer into me.
@param[in]	inSrcBuffer			Specifies the source memory buffer to be copied into me.
@param[in]	inSrcByteOffset		Specifies the offset, in bytes, at which reading will commence in the source buffer.
@param[in]	inDstByteOffset		Specifies the offset, in bytes, at which writing will commence in me.
@param[in]	inByteCount			Specifies the total number of bytes to copy.
@return		True if successful; otherwise false.
@note		The offsets and byte counts are checked against the existing sizes of the two buffers.
The function will return false for any overflow.
```

<a id="sym-429332"></a>

## CopyFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6552 · prototype

```
bool CopyFrom(const NTV2Buffer & inSrcBuffer,const NTV2SegmentedXferInfo & inXferInfo)
```

Комментарий исходника

```
@brief		Copies data segments from a given source buffer into me (the destination).
@param[in]	inSrcBuffer			Specifies the source memory buffer to be copied into me.
@param[in]	inXferInfo			Specifies how segments are transferred.
@return		True if successful; otherwise false.
@note		Offsets and lengths are checked. The function will return false for any overflow or underflow.
```

<a id="sym-429333"></a>

## SwapWith

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6563 · prototype

```
bool SwapWith(NTV2Buffer & inBuffer)
```

Комментарий исходника

```
@brief		Swaps my underlying buffer with another's.
@param[in]	inBuffer	Specifies the NTV2Buffer I'll swap buffers with.
@return		True if successful; otherwise false.
@note		The buffers must have identical sizes, and must have equal ownership attributes.
@note		AJA recommends not using this function to swap NTV2Buffers that were allocated in different
executable modules (e.g., on Windows, an NTV2Buffer that was allocated in a DLL with another
that was allocated in an EXE).
```

<a id="sym-429334"></a>

## ByteSwap64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6570 · prototype

```
bool ByteSwap64(void)
```

Комментарий исходника

```
@brief		Byte-swaps my contents 64-bits at a time.
@return		True if successful;	 otherwise false.
@note		If my size (in bytes) is not evenly divisible by 8, the very last byte(s) won't get swapped.
```

<a id="sym-429335"></a>

## ByteSwap32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6577 · prototype

```
bool ByteSwap32(void)
```

Комментарий исходника

```
@brief		Byte-swaps my contents 32-bits at a time.
@return		True if successful;	 otherwise false.
@note		If my size (in bytes) is not evenly divisible by 4, the very last byte(s) won't get swapped.
```

<a id="sym-429336"></a>

## ByteSwap16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6584 · prototype

```
bool ByteSwap16(void)
```

Комментарий исходника

```
@brief		Byte-swaps my contents 16-bits at a time.
@return		True if successful;	 otherwise false.
@note		If my size (in bytes) is not evenly divisible by 2, the very last byte won't get swapped.
```

<a id="sym-429337"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6596 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me into the given output stream.
@param	inOutStream		The output stream to receive my human-readable representation.
@return A reference to the given output stream.
```

<a id="sym-429338"></a>

## AsString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6602 · prototype

```
std::string AsString(UWord inDumpMaxBytes=0) const
```

Комментарий исходника

```
@param	inDumpMaxBytes		If non-zero, includes a hex dump of my contents up to the number of specified bytes (64 maximum).
@return A string containing a human-readable representation of me.
```

<a id="sym-429339"></a>

## toHexString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6612 · prototype

```
bool toHexString(std::string & outStr,const size_t inLineBreakInterval=0) const
```

Комментарий исходника

```
@brief	Converts my contents into a hex-encoded string.
@param[out]	outStr				Receives the hexadecimal-encoded string representation of my contents.
@param[in]	inLineBreakInterval	Optionally inserts a newline into the resulting string at the specified
byte count interval. Defaults to zero (no newlines are inserted).
@return True if successful; otherwise false.
@see	NTV2Buffer::SetFromHexString
```

<a id="sym-429340"></a>

## Dump

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6634 · prototype

```
std::ostream & Dump(std::ostream & inOutputStream=std::cout,const size_t inStartByteOffset=0,const size_t inByteCount=0,const size_t inRadix=16,const size_t inBytesPerGroup=4,const size_t inGroupsPerLine=8,const size_t inAddressRadix=0,const bool inShowAscii=false,const size_t inAddrOffset=0) const
```

Комментарий исходника

```
@brief	Dumps me in hex/octal/decimal, with/without Ascii, to the given output stream.
@param	inOutputStream		Output stream that will receive the dump. Defaults to std::cout.
@param	inStartByteOffset	The starting offset, in bytes, where the dump will start.
@param	inByteCount			The number of bytes to be dumped. If zero, all bytes will be dumped.
@param	inRadix				Specifies the radix of the dumped memory values.
16=hex, 10=decimal, 8=octal, 2=binary -- all others disallowed.
@param	inBytesPerGroup		Number of bytes to dump per contiguous group of numbers. Defaults to 4.
@param	inGroupsPerLine		Number of contiguous groups of numbers to dump per output line.
If zero, no grouping is done, and address & ASCII display is suppressed.
Defaults to 8.
@param	inAddressRadix		Specifies the radix of the address column.
0=omit, 2=binary, 8=octal, 10=decimal, 16=hex -- all others disallowed.
Defaults to 0.
@param	inShowAscii			If True, show ASCII characters; otherwise no ASCII characters.
Overridden to false if inGroupsPerLine is zero. Defaults to false.
@param	inAddrOffset		Specifies a value to be added to the addresses that appear in the dump.
Ignored if inGroupsPerLine is zero.
@return A non-constant reference to the output stream that received the dump.
```

<a id="sym-429341"></a>

## Dump

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6665 · prototype

```
std::string & Dump(std::string & inOutputString,const size_t inStartByteOffset=0,const size_t inByteCount=0,const size_t inRadix=16,const size_t inBytesPerGroup=4,const size_t inGroupsPerLine=8,const size_t inAddressRadix=0,const bool inShowAscii=false,const size_t inAddrOffset=0) const
```

Комментарий исходника

```
@brief	Dumps me in hex/octal/decimal, with/without Ascii, into the given string.
@param	inOutputString		String that will receive the dump. Appends the dump to the end of
whatever is already in the string.
@param	inStartByteOffset	The starting offset, in bytes, where the dump will start.
@param	inByteCount			The number of bytes to be dumped. If zero, all bytes will be dumped.
@param	inRadix				Specifies the radix of the dumped memory values.
16=hex, 10=decimal, 8=octal, 2=binary -- all others disallowed.
@param	inBytesPerGroup		Number of bytes to dump per contiguous group of numbers. Defaults to 4.
@param	inGroupsPerLine		Number of contiguous groups of numbers to dump per output line.
If zero, no grouping is done, and address & ASCII display is suppressed.
Defaults to 8.
@param	inAddressRadix		Specifies the radix of the address column.
0=omit, 2=binary, 8=octal, 10=decimal, 16=hex -- all others disallowed.
Defaults to 0.
@param	inShowAscii			If True, show ASCII characters; otherwise no ASCII characters.
Overridden to false if inGroupsPerLine is zero. Defaults to false.
@param	inAddrOffset		Specifies a value to be added to the addresses that appear in the dump.
Ignored if inGroupsPerLine is zero.
@return A reference to the output string that received the dump.
```

<a id="sym-429342"></a>

## operator const T*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6683 · function

```
operator const T*() const
```

Границы Ctags · строки 6683–6683

```
6683 Возвращает reinterpret_cast<const T*>(GetHostPointer())
```

<a id="sym-429343"></a>

## operator T*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6688 · function

```
operator T*() const
```

Границы Ctags · строки 6688–6688

```
6688 Возвращает reinterpret_cast<T*>(GetHostPointer())
```

<a id="sym-429344"></a>

## Segment

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6700 · prototype

```
NTV2Buffer & Segment(NTV2Buffer & outPtr,const ULWord inByteOffset,const ULWord inByteCount) const
```

Комментарий исходника

```
@brief		Resets an NTV2Buffer instance to reference a contiguous segment (portion) of my memory buffer.
@param[out] outPtr			The NTV2Buffer to be reset to my sub-segment.
Note this receives a reference my segment, not a copy of it.
@param[in]	inByteOffset	Specifies the offset, in bytes, where the segment starts.
@param[in]	inByteCount		Specifies the segment length, in bytes.
@return		The specified NTV2Buffer.	 It will be set to null/empty upon failure.
@note		The offset and byte count are both checked against my buffer size.
@warning	Using the "outPtr" instance after my destruction will likely cause access violations, heap corruption, etc.
```

<a id="sym-429345"></a>

## U8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6708 · function

```
uint8_t U8(const int inIndex) const
```

AST с фрагментами · строки 6708–6708

```
6708 Объявляет — const uint8_t* pVal(*this);
6708 Возвращает pVal[inIndex < 0 ? int(GetByteCount()) + inIndex : inIndex]
```

<a id="sym-429346"></a>

## U8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6716 · function

```
uint8_t & U8(const int inIndex)
```

Границы Ctags с фрагментами · строки 6716–6716

```
6716 Объявляет — uint8_t* pVal(*this);
6716 Возвращает pVal[inIndex < 0 ? int(GetByteCount()) + inIndex : inIndex]
```

<a id="sym-429347"></a>

## I8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6718 · function

```
int8_t I8(const int inIndex) const
```

AST с фрагментами · строки 6718–6718

```
6718 Объявляет — const int8_t* pVal(*this);
6718 Возвращает pVal[inIndex < 0 ? int(GetByteCount()) + inIndex : inIndex]
```

<a id="sym-429348"></a>

## I8

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6719 · function

```
int8_t & I8(const int inIndex)
```

Границы Ctags с фрагментами · строки 6719–6719

```
6719 Объявляет — int8_t* pVal(*this);
6719 Возвращает pVal[inIndex < 0 ? int(GetByteCount()) + inIndex : inIndex]
```

<a id="sym-429349"></a>

## U16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6720 · function

```
uint16_t U16(const int inIndex) const
```

AST с фрагментами · строки 6720–6720

```
6720 Объявляет — const uint16_t* pVal(*this);
6720 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/2) + inIndex : inIndex]
```

<a id="sym-429350"></a>

## U16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6721 · function

```
uint16_t & U16(const int inIndex)
```

Границы Ctags с фрагментами · строки 6721–6721

```
6721 Объявляет — uint16_t* pVal(*this);
6721 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/2) + inIndex : inIndex]
```

<a id="sym-429351"></a>

## I16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6722 · function

```
int16_t I16(const int inIndex) const
```

AST с фрагментами · строки 6722–6722

```
6722 Объявляет — const int16_t* pVal(*this);
6722 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/2) + inIndex : inIndex]
```

<a id="sym-429352"></a>

## I16

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6723 · function

```
int16_t & I16(const int inIndex)
```

Границы Ctags с фрагментами · строки 6723–6723

```
6723 Объявляет — int16_t* pVal(*this);
6723 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/2) + inIndex : inIndex]
```

<a id="sym-429353"></a>

## U32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6724 · function

```
uint32_t U32(const int inIndex) const
```

AST с фрагментами · строки 6724–6724

```
6724 Объявляет — const uint32_t* pVal(*this);
6724 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/4) + inIndex : inIndex]
```

<a id="sym-429354"></a>

## U32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6725 · function

```
uint32_t & U32(const int inIndex)
```

Границы Ctags с фрагментами · строки 6725–6725

```
6725 Объявляет — uint32_t* pVal(*this);
6725 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/4) + inIndex : inIndex]
```

<a id="sym-429355"></a>

## I32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6726 · function

```
int32_t I32(const int inIndex) const
```

AST с фрагментами · строки 6726–6726

```
6726 Объявляет — const int32_t* pVal(*this);
6726 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/4) + inIndex : inIndex]
```

<a id="sym-429356"></a>

## I32

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6727 · function

```
int32_t & I32(const int inIndex)
```

Границы Ctags с фрагментами · строки 6727–6727

```
6727 Объявляет — int32_t* pVal(*this);
6727 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/4) + inIndex : inIndex]
```

<a id="sym-429357"></a>

## U64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6728 · function

```
uint64_t U64(const int inIndex) const
```

AST с фрагментами · строки 6728–6728

```
6728 Объявляет — const uint64_t* pVal(*this);
6728 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/8) + inIndex : inIndex]
```

<a id="sym-429358"></a>

## U64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6729 · function

```
uint64_t & U64(const int inIndex)
```

Границы Ctags с фрагментами · строки 6729–6729

```
6729 Объявляет — uint64_t* pVal(*this);
6729 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/8) + inIndex : inIndex]
```

<a id="sym-429359"></a>

## I64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6730 · function

```
int64_t I64(const int inIndex) const
```

AST с фрагментами · строки 6730–6730

```
6730 Объявляет — const int64_t* pVal(*this);
6730 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/8) + inIndex : inIndex]
```

<a id="sym-429360"></a>

## I64

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6731 · function

```
int64_t & I64(const int inIndex)
```

Границы Ctags с фрагментами · строки 6731–6731

```
6731 Объявляет — int64_t* pVal(*this);
6731 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/8) + inIndex : inIndex]
```

<a id="sym-429361"></a>

## FL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6732 · function

```
float FL(const int inIndex) const
```

AST с фрагментами · строки 6732–6732

```
6732 Объявляет — const float* pVal(*this);
6732 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/sizeof(float)) + inIndex : inIndex]
```

<a id="sym-429362"></a>

## FL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6733 · function

```
float & FL(const int inIndex)
```

Границы Ctags с фрагментами · строки 6733–6733

```
6733 Объявляет — float* pVal(*this);
6733 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/sizeof(float)) + inIndex : inIndex]
```

<a id="sym-429363"></a>

## DBL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6734 · function

```
double DBL(const int inIndex) const
```

AST с фрагментами · строки 6734–6734

```
6734 Объявляет — const double* pVal(*this);
6734 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/sizeof(double)) + inIndex : inIndex]
```

<a id="sym-429364"></a>

## DBL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6735 · function

```
double & DBL(const int inIndex)
```

Границы Ctags с фрагментами · строки 6735–6735

```
6735 Объявляет — double* pVal(*this);
6735 Возвращает pVal[inIndex < 0 ? int(GetByteCount()/sizeof(double)) + inIndex : inIndex]
```

<a id="sym-429365"></a>

## GetU64s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6756 · prototype

```
bool GetU64s(ULWord64Sequence & outU64s,const size_t inU64Offset=0,const size_t inMaxSize=16,const bool inByteSwap=false) const
```

Комментарий исходника

```
@brief		Answers with my contents as a vector of unsigned 16-bit values.
@param[out] outU64s			Receives my contents as a vector of unsigned 64-bit values.
@param[in]	inU64Offset		The starting offset, in 64-bit words, where copying will commence.
@param[in]	inMaxSize		Specifies the maximum number of 64-bit values to be returned.
Use zero for unlimited.
The actual number of returned 64-bit values may be less than this, depending on my size.
Defaults to 16.
@param[in]	inByteSwap		Specifies if the resulting values will be byte-swapped or not.
Specify 'true' to byte-swap;  specify 'false' to return the normal, unswapped values.
Defaults to 'false'.
@return						True if successful;	 otherwise false.
@note		If my length is not evenly divisible by 8, my last bytes won't appear in the resulting vector.
```

<a id="sym-429366"></a>

## GetU64s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6770 · function

```
ULWord64Sequence GetU64s(const size_t inU64Offset=0,const size_t inMaxSize=16,const bool inByteSwap=false) const
```

AST · строки 6770–6770

```
6770 Объявляет — ULWord64Sequence result;
6770 Вызывает GetU64s(result, inU64Offset, inMaxSize, inByteSwap)
6770 Возвращает result
```

<a id="sym-429367"></a>

## GetU32s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6786 · prototype

```
bool GetU32s(ULWordSequence & outU32s,const size_t inU32Offset=0,const size_t inMaxSize=32,const bool inByteSwap=false) const
```

Комментарий исходника

```
@brief		Answers with my contents as a vector of unsigned 32-bit values.
@param[out] outU32s			Receives my contents as a vector of unsigned 32-bit values.
@param[in]	inU32Offset		The starting offset, in 32-bit words, where copying will commence.
@param[in]	inMaxSize		Specifies the maximum number of 32-bit values to be returned.
Use zero for unlimited.
The actual number of returned 32-bit values may be less than this, depending on my size.
Defaults to 32.
@param[in]	inByteSwap		Specifies if the resulting values will be byte-swapped or not.
Specify 'true' to byte-swap;  specify 'false' to return the normal, unswapped values.
Defaults to 'false'.
@return						True if successful;	 otherwise false.
@note		If my length is not evenly divisible by 4, my last bytes won't appear in the resulting vector.
```

<a id="sym-429368"></a>

## GetU32s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6800 · function

```
ULWordSequence GetU32s(const size_t inU32Offset=0,const size_t inMaxSize=32,const bool inByteSwap=false) const
```

AST · строки 6800–6800

```
6800 Объявляет — ULWordSequence result;
6800 Вызывает GetU32s(result, inU32Offset, inMaxSize, inByteSwap)
6800 Возвращает result
```

<a id="sym-429369"></a>

## GetU16s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6816 · prototype

```
bool GetU16s(UWordSequence & outU16s,const size_t inU16Offset=0,const size_t inMaxSize=64,const bool inByteSwap=false) const
```

Комментарий исходника

```
@brief		Answers with my contents as a vector of unsigned 16-bit values.
@param[out] outU16s			Receives my contents as a vector of unsigned 16-bit values.
@param[in]	inU16Offset		The starting offset, in 16-bit words, where copying will commence.
@param[in]	inMaxSize		Specifies the maximum number of 16-bit values to be returned.
Use zero for unlimited.
The actual number of returned 16-bit values may be less than this, depending on my size.
Defaults to 64.
@param[in]	inByteSwap		Specifies if the resulting values will be byte-swapped or not.
Specify 'true' to byte-swap;  specify 'false' to return the normal, unswapped values.
Defaults to 'false'.
@return						True if successful;	 otherwise false.
@note		If my length is not evenly divisible by 2, my last byte won't appear in the resulting vector.
```

<a id="sym-429370"></a>

## GetU16s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6830 · function

```
UWordSequence GetU16s(const size_t inU16Offset=0,const size_t inMaxSize=64,const bool inByteSwap=false) const
```

AST · строки 6830–6830

```
6830 Объявляет — UWordSequence result;
6830 Вызывает GetU16s(result, inU16Offset, inMaxSize, inByteSwap)
6830 Возвращает result
```

<a id="sym-429371"></a>

## GetU8s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6842 · prototype

```
bool GetU8s(UByteSequence & outU8s,const size_t inU8Offset=0,const size_t inMaxSize=128) const
```

Комментарий исходника

```
@brief		Answers with my contents as a vector of unsigned 8-bit values.
@param[out] outU8s			Receives my contents as a vector of unsigned 8-bit values.
@param[in]	inU8Offset		The starting offset, in bytes, where copying will commence.
@param[in]	inMaxSize		Specifies the maximum number of 8-bit values to be returned.
Use zero for unlimited.
The actual number of returned 8-bit values may be less than this, depending on my size.
Defaults to 128.
@return						True if successful;	 otherwise false.
```

<a id="sym-429372"></a>

## GetU8s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6852 · function

```
UByteSequence GetU8s(const size_t inU8Offset=0,const size_t inMaxSize=128) const
```

AST · строки 6852–6852

```
6852 Объявляет — UByteSequence result;
6852 Вызывает GetU8s(result, inU8Offset, inMaxSize)
6852 Возвращает result
```

<a id="sym-429373"></a>

## AppendU8s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6859 · prototype

```
bool AppendU8s(UByteSequence & outU8s) const
```

Комментарий исходника

```
@brief		Appends my contents to an existing UByteSequence.
@param[out]	outU8s			The vector to be appended to.
@return						True if successful;	 otherwise false.
```

<a id="sym-429374"></a>

## GetString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6872 · prototype

```
bool GetString(std::string & outString,const size_t inU8Offset=0,const size_t inMaxSize=128) const
```

Комментарий исходника

```
@brief		Answers with my contents as a character string.
@param[out] outString		Receives the character string copied from my contents.
@param[in]	inU8Offset		The starting offset, in bytes, where copying will commence.
@param[in]	inMaxSize		Specifies the maximum number of 8-bit values to be returned.
Use zero for unlimited.
The actual number of returned 8-bit values may be less than this, depending on my size.
Defaults to 128.
@return						True if successful;	 otherwise false.
@note		Byte copying terminates at the first zero byte that's encountered in my buffer.
```

<a id="sym-429375"></a>

## GetString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6883 · function

```
std::string GetString(const size_t inU8Offset=0,const size_t inMaxSize=128) const
```

AST · строки 6883–6883

```
6883 Объявляет — std::string result;
6883 Вызывает GetString(result, inU8Offset, inMaxSize)
6883 Возвращает result
```

<a id="sym-429376"></a>

## PutU64s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6894 · prototype

```
bool PutU64s(const ULWord64Sequence & inU64s,const size_t inU64Offset=0,const bool inByteSwap=false)
```

Комментарий исходника

```
@brief		Copies a vector of unsigned 64-bit values into me.
@param[in]	inU64s			The vector of unsigned 64-bit values to be copied into me.
@param[in]	inU64Offset		Specifies my starting offset (of 64-bit values) at which the vector values will be written.
Defaults to zero.
@param[in]	inByteSwap		Specifies if the 64-bit values will be byte-swapped or not before being written into me.
Specify 'true' to byte-swap;  otherwise specify 'false'. Defaults to 'false'.
@return						True if successful;	 otherwise false.
```

<a id="sym-429377"></a>

## PutU32s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6905 · prototype

```
bool PutU32s(const ULWordSequence & inU32s,const size_t inU32Offset=0,const bool inByteSwap=false)
```

Комментарий исходника

```
@brief		Copies a vector of unsigned 32-bit values into me.
@param[in]	inU32s			The vector of unsigned 32-bit values to be copied into me.
@param[in]	inU32Offset		Specifies my starting offset (of 32-bit values) at which the vector values will be written.
Defaults to zero.
@param[in]	inByteSwap		Specifies if the 32-bit values will be byte-swapped or not before being written into me.
Specify 'true' to byte-swap;  otherwise specify 'false'. Defaults to 'false'.
@return						True if successful;	 otherwise false.
```

<a id="sym-429378"></a>

## PutU16s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6916 · prototype

```
bool PutU16s(const UWordSequence & inU16s,const size_t inU16Offset=0,const bool inByteSwap=false)
```

Комментарий исходника

```
@brief		Copies a vector of unsigned 16-bit values into me.
@param[in]	inU16s			The vector of unsigned 16-bit values to be copied into me.
@param[in]	inU16Offset		Specifies my starting offset (of 16-bit values) at which the vector values will be written.
Defaults to zero.
@param[in]	inByteSwap		Specifies if the 16-bit values will be byte-swapped or not before being written into me.
Specify 'true' to byte-swap;  otherwise specify 'false'. Defaults to 'false'.
@return						True if successful;	 otherwise false.
```

<a id="sym-429379"></a>

## PutU8s

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6925 · prototype

```
bool PutU8s(const UByteSequence & inU8s,const size_t inU8Offset=0)
```

Комментарий исходника

```
@brief		Copies a vector of unsigned 8-bit values into me.
@param[in]	inU8s			The vector of unsigned 8-bit values to be copied into me.
@param[in]	inU8Offset		Specifies my starting byte offset at which the vector values will be written.
Defaults to zero.
@return						True if successful;	 otherwise false.
```

<a id="sym-429380"></a>

## DefaultPageSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6935 · prototype

```
size_t DefaultPageSize(void)
```

Комментарий исходника

```
@return		Default page size, in bytes.
```

<a id="sym-429381"></a>

## SetDefaultPageSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6942 · prototype

```
bool SetDefaultPageSize(const size_t inNewSize)
```

Комментарий исходника

```
@brief		Changes the default page size for use in future page-aligned allocations.
@param[in]	inNewSize		The new page size value, in bytes. Must be a power of 2.
@return		True if successful;	 otherwise false.
```

<a id="sym-429382"></a>

## HostPageSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6947 · prototype

```
size_t HostPageSize(void)
```

Комментарий исходника

```
@return		Host OS/hardware page size, in bytes.
```

<a id="sym-429383"></a>

## NTV2_STRUCT_BEGIN

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6962 · prototype

```
NTV2_STRUCT_BEGIN(NTV2_RP188)
```

[Одноимённые определения макроса](macros.md#macro-1592)

Комментарий исходника

```
@brief	This struct replaces the old RP188_STRUCT.
```

<a id="sym-429384"></a>

## NTV2_RP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6993 · function

```
NTV2_RP188(const ULWord inDBB=0xFFFFFFFF,const ULWord inLow=0xFFFFFFFF,const ULWord inHigh=0xFFFFFFFF)
```

AST · строки 6993–6993

```
6993 Инициализирует — : fDBB (inDBB), fLo (inLow), fHi (inHigh)
6993 Пустое тело функции.
```

<a id="sym-429385"></a>

## NTV2_RP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 6999 · function

```
NTV2_RP188(const RP188_STRUCT & inOldRP188)
```

AST · строки 6999–6999

```
6999 Инициализирует — : fDBB (inOldRP188.DBB), fLo (inOldRP188.Low), fHi (inOldRP188.High)
6999 Пустое тело функции.
```

<a id="sym-429386"></a>

## IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7004 · function

```
bool IsValid(void) const
```

AST · строки 7004–7004

```
7004 Возвращает fDBB != 0xFFFFFFFF || fLo != 0xFFFFFFFF || fHi != 0xFFFFFFFF
```

<a id="sym-429387"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7011 · function

```
NTV2_RP188 & operator =(const RP188_STRUCT & inRHS)
```

Границы Ctags · строки 7011–7011

```
7011 Записывает в fDBB значение inRHS.DBB
7011 Записывает в fLo значение inRHS.Low
7011 Записывает в fHi значение inRHS.High
7011 Возвращает *this
```

<a id="sym-429388"></a>

## operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7017 · function

```
bool operator !=(const RP188_STRUCT & inRHS) const
```

AST · строки 7017–7017

```
7017 Возвращает fDBB != inRHS.DBB || fLo != inRHS.Low || fHi != inRHS.High
```

<a id="sym-429389"></a>

## Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7025 · function

```
void Set(const ULWord inDBB=0xFFFFFFFF,const ULWord inLow=0xFFFFFFFF,const ULWord inHigh=0xFFFFFFFF)
```

AST · строки 7025–7025

```
7025 Записывает в fDBB значение inDBB
7025 Записывает в fLo значение inLow
7025 Записывает в fHi значение inHigh
```

<a id="sym-429390"></a>

## operator RP188_STRUCT

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7031 · function

```
operator RP188_STRUCT() const
```

Границы Ctags · строки 7031–7031

```
7031 Объявляет — RP188_STRUCT result;
7031 Записывает в result.DBB значение fDBB
7031 Записывает в result.Low значение fLo
7031 Записывает в result.High значение fHi
7031 Возвращает result
```

<a id="sym-429391"></a>

## operator bool

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7036 · function

```
operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7036–7036

```
7036 Возвращает IsValid()
```

<a id="sym-429392"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7060 · prototype

```
NTV2TimeCodeList & operator <<(NTV2TimeCodeList & inOutList,const NTV2_RP188 & inRP188)
```

Комментарий исходника

```
@brief	Appends the given NTV2_RP188 struct to the specified NTV2TimeCodeList.
@param		inOutList	Specifies the NTV2TimeCodeList to be appended to.
@param[in]	inRP188		Specifies the NTV2_RP188 to append to the list.
@return A non-constant reference to the specified NTV2TimeCodeList.
```

<a id="sym-429393"></a>

## NTV2_STRUCT_BEGIN

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7068 · prototype

```
NTV2_STRUCT_BEGIN(NTV2SDIInputStatus)
```

[Одноимённые определения макроса](macros.md#macro-1592)

Комментарий исходника

```
@brief	For devices that support it (see ::NTV2DeviceCanDoSDIErrorChecks ), this struct reports SDI input error status information.
@note	This struct uses a constructor to properly initialize itself. Do not use <b>memset</b> or <b>bzero</b> to initialize or "clear" it.
```

<a id="sym-429394"></a>

## NTV2SDIInputStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7087 · prototype

```
NTV2SDIInputStatus()
```

Комментарий исходника

```
@brief	Constructs a default NTV2SDIInputStatus.
```

<a id="sym-429395"></a>

## Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7092 · prototype

```
void Clear(void)
```

Комментарий исходника

```
@brief	Constructs a default NTV2SDIInputStatus.
```

<a id="sym-429396"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7099 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me into the given output stream.
@param	inOutStream		The output stream to receive my human-readable representation.
@return A reference to the given output stream.
```

<a id="sym-429397"></a>

## NTV2_STRUCT_BEGIN

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7109 · prototype

```
NTV2SDIInputStatus NTV2_STRUCT_BEGIN(NTV2HDMIOutputStatus)
```

[Одноимённые определения макроса](macros.md#macro-1592)

Комментарий исходника

```
@brief	Reports HDMI output status information.
@note	This struct uses a constructor to properly initialize itself.
Do not use <b>memset</b> or <b>bzero</b> to initialize or "clear" it.
```

<a id="sym-429398"></a>

## NTV2HDMIOutputStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7125 · function

```
NTV2HDMIOutputStatus()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7125–7125

```
7125 Вызывает Clear()
```

<a id="sym-429399"></a>

## NTV2HDMIOutputStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7131 · function

```
NTV2HDMIOutputStatus(const ULWord inData)
```

AST · строки 7131–7131

```
7131 Вызывает Clear()
7131 Вызывает SetFromRegValue(inData)
```

<a id="sym-429400"></a>

## Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7133 · prototype

```
void Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429401"></a>

## SetFromRegValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7140 · prototype

```
bool SetFromRegValue(const ULWord inData)
```

Комментарий исходника

```
@brief	Sets my fields from the given status register value.
@param[in]	inData		The status register value.
@return True if successful;	 otherwise false.
```

<a id="sym-429402"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7147 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me into the given output stream.
@param	inOutStream		The output stream to receive my human-readable representation.
@return A reference to the given output stream.
```

<a id="sym-429403"></a>

## NTV2_STRUCT_BEGIN

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7156 · prototype

```
NTV2HMDIOutputStatus NTV2_STRUCT_BEGIN(NTV2_HEADER)
```

[Одноимённые определения макроса](macros.md#macro-1592)

Комментарий исходника

```
@brief	All new NTV2 structs start with this common header.
@note	This struct uses a constructor to properly initialize itself. Do not use <b>memset</b> or <b>bzero</b> to initialize or "clear" it.
```

<a id="sym-429404"></a>

## NTV2_HEADER

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7174 · prototype

```
NTV2_END_PRIVATE NTV2_HEADER(const ULWord inStructureType,const ULWord inSizeInBytes)
```

Комментарий исходника

```
@brief		Constructs a default NTV2_HEADER having the proper tag, version, and the given type and size.
@param[in]	inStructureType		Specifies the structure type.
@param[in]	inSizeInBytes		Specifies the total size of the structure.
```

<a id="sym-429405"></a>

## GetSizeInBytes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7176 · function

```
ULWord GetSizeInBytes(void) const
```

AST · строки 7176–7176

```
7176 Возвращает fSizeInBytes
```

<a id="sym-429406"></a>

## GetTag

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7177 · function

```
ULWord GetTag(void) const
```

AST · строки 7177–7177

```
7177 Возвращает fHeaderTag
```

<a id="sym-429407"></a>

## GetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7178 · function

```
ULWord GetType(void) const
```

AST · строки 7178–7178

```
7178 Возвращает fType
```

<a id="sym-429408"></a>

## GetHeaderVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7179 · function

```
ULWord GetHeaderVersion(void) const
```

AST · строки 7179–7179

```
7179 Возвращает fHeaderVersion
```

<a id="sym-429409"></a>

## GetVersion

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7180 · function

```
ULWord GetVersion(void) const
```

AST · строки 7180–7180

```
7180 Возвращает fVersion
```

<a id="sym-429410"></a>

## GetPointerSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7181 · function

```
ULWord GetPointerSize(void) const
```

AST · строки 7181–7181

```
7181 Возвращает fPointerSize
```

<a id="sym-429411"></a>

## GetConnectionID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7182 · function

```
ULWord GetConnectionID(void) const
```

AST · строки 7182–7182

```
7182 Возвращает fOperation
```

<a id="sym-429412"></a>

## SetConnectionID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7183 · function

```
void SetConnectionID(const ULWord inValue)
```

Выполняет присваивание fOperation из inValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7183–7183

```
7183 Записывает в fOperation значение inValue
```

<a id="sym-429413"></a>

## GetResultStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7184 · function

```
ULWord GetResultStatus(void) const
```

AST · строки 7184–7184

```
7184 Возвращает fResultStatus
```

<a id="sym-429414"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7191 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me into the given output stream.
@param	inOutStream		The output stream to receive my human-readable representation.
@return A reference to the given output stream.
```

<a id="sym-429415"></a>

## IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7196 · function

```
bool IsValid(void) const
```

AST · строки 7196–7196

```
7196 Возвращает NTV2_IS_VALID_HEADER_TAG(fHeaderTag) && NTV2_IS_VALID_STRUCT_TYPE(fType)
```

<a id="sym-429416"></a>

## ClearResultStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7198 · function

```
void ClearResultStatus(void)
```

Выполняет присваивание fResultStatus из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7198–7198

```
7198 Записывает в fResultStatus значение 0
```

<a id="sym-429417"></a>

## FourCCToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7200 · prototype

```
std::string FourCCToString(const ULWord in4CC)
```

Реализация для этой записи пока не установлена.

<a id="sym-429418"></a>

## NTV2_STRUCT_END

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7204 · prototype

```
NTV2_RPC_CODEC_DECLS NTV2_STRUCT_END(NTV2_HEADER)
```

[Одноимённые определения макроса](macros.md#macro-1593)

<a id="sym-429419"></a>

## NTV2_TRAILER

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7216 · prototype

```
NTV2_TRAILER()
```

Реализация для этой записи пока не установлена.

<a id="sym-429420"></a>

## IsValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7221 · function

```
bool IsValid(void) const
```

AST · строки 7221–7221

```
7221 Возвращает NTV2_IS_VALID_TRAILER_TAG (fTrailerTag)
```

<a id="sym-429421"></a>

## NTV2_STRUCT_END

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7225 · prototype

```
NTV2_RPC_CODEC_DECLS NTV2_STRUCT_END(NTV2_TRAILER)
```

[Одноимённые определения макроса](macros.md#macro-1593)

<a id="sym-429422"></a>

## NTV2SegmentedDMAInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7264 · prototype

```
NTV2SegmentedDMAInfo()
```

Комментарий исходника

```
@brief	Constructs a disabled NTV2SegmentedDMAInfo struct.
```

<a id="sym-429423"></a>

## NTV2SegmentedDMAInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7273 · prototype

```
NTV2SegmentedDMAInfo(const ULWord inNumSegments,const ULWord inNumActiveBytesPerRow,const ULWord inHostBytesPerRow,const ULWord inDeviceBytesPerRow)
```

Комментарий исходника

```
@brief	Constructs an NTV2SegmentedDMAInfo struct from a segment count, a host pitch, and device pitch value.
@param[in]	inNumSegments			Specifies the number of segments (lines) to DMA.
@param[in]	inNumActiveBytesPerRow	Specifies the number of active bytes in a row of video.
@param[in]	inHostBytesPerRow		Specifies the offset, in bytes, between two adjacent segments on the host.
@param[in]	inDeviceBytesPerRow		Specifies the offset, in bytes, between two adjacent segments on the device.
```

<a id="sym-429424"></a>

## Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7283 · prototype

```
void Set(const ULWord inNumSegments,const ULWord inNumActiveBytesPerRow,const ULWord inHostBytesPerRow,const ULWord inDeviceBytesPerRow)
```

[Разбор связанной реализации](symbols-0430.md#sym-429212)

Комментарий исходника

```
@brief	Sets the NTV2SegmentedDMAInfo struct members.
@param[in]	inNumSegments			Specifies the number of segments (lines) to DMA.
If 1 or zero, performs a Reset, and the remaining parameters are ignored.
@param[in]	inNumActiveBytesPerRow	Specifies the number of active bytes in a row of video.
@param[in]	inHostBytesPerRow		Specifies the offset, in bytes, between two adjacent segments on the host.
@param[in]	inDeviceBytesPerRow		Specifies the offset, in bytes, between two adjacent segments on the device.
```

<a id="sym-429425"></a>

## Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7288 · prototype

```
void Reset(void)
```

Комментарий исходника

```
@brief	Resets the NTV2SegmentedDMAInfo struct members to their default values (normal, non-segmented AutoCirculate DMA transfers).
```

<a id="sym-429426"></a>

## GetSegmentCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7293 · function

```
ULWord GetSegmentCount(void) const
```

AST · строки 7293–7293

```
7293 Возвращает acNumSegments
```

<a id="sym-429427"></a>

## IsSegmented

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7298 · function

```
bool IsSegmented(void) const
```

AST · строки 7298–7298

```
7298 Возвращает GetSegmentCount() > 1
```

<a id="sym-429428"></a>

## NTV2_STRUCT_END

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7302 · prototype

```
NTV2_RPC_CODEC_DECLS NTV2_STRUCT_END(NTV2SegmentedDMAInfo)
```

[Одноимённые определения макроса](macros.md#macro-1593)

<a id="sym-429429"></a>

## NTV2ColorCorrectionData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7324 · prototype

```
NTV2ColorCorrectionData()
```

Комментарий исходника

```
@brief	Constructs a default NTV2ColorCorrectionData struct.
```

<a id="sym-429430"></a>

## ~NTV2ColorCorrectionData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7329 · prototype

```
~NTV2ColorCorrectionData()
```

Комментарий исходника

```
@brief	My destructor, which frees my private color correction table buffer.
```

<a id="sym-429431"></a>

## Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7334 · prototype

```
void Clear(void)
```

Комментарий исходника

```
@brief	Frees my private color correction table buffer and resets my mode to "invalid".
```

<a id="sym-429432"></a>

## IsActive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7339 · function

```
bool IsActive(void) const
```

AST · строки 7339–7339

```
7339 Возвращает NTV2_IS_ACTIVE_COLOR_CORRECTION_MODE (ccMode) && ccLookupTables.GetHostPointer ()
```

<a id="sym-429433"></a>

## Set

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7349 · prototype

```
bool Set(const NTV2ColorCorrectionMode inMode,const ULWord inSaturation,const void * pInTableData)
```

Комментарий исходника

```
@brief	Sets this struct from the given mode, saturation and table data, replacing any existing mode, saturation and table data.
@param[in]	inMode			Specifies the color correction mode.
@param[in]	inSaturation	Specifies the saturation value (valid only for 3-way color correction mode).
@param[in]	pInTableData	Specifies a valid, non-NULL pointer to a buffer that's at least NTV2_COLORCORRECTOR_TABLESIZE
bytes long, that contains the table data to copy into my private buffer.
@return True if successful;	 otherwise false.
```

<a id="sym-429434"></a>

## NTV2ColorCorrectionData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7354 · function

```
NTV2_RPC_CODEC_DECLS NTV2_BEGIN_PRIVATE NTV2ColorCorrectionData(const NTV2ColorCorrectionData & inObj)
```

AST · строки 7354–7354

```
7354 Инициализирует — : ccLookupTables (0)
7354 Операция — (void) inObj
```

<a id="sym-429435"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7355 · function

```
NTV2ColorCorrectionData & operator =(const NTV2ColorCorrectionData & inRHS)
```

Границы Ctags · строки 7355–7355

```
7355 Операция — (void) inRHS
7355 Возвращает *this
```

<a id="sym-429436"></a>

## NTV2_STRUCT_END

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7358 · prototype

```
NTV2_END_PRIVATE NTV2_STRUCT_END(NTV2ColorCorrectionData)
```

[Одноимённые определения макроса](macros.md#macro-1593)

<a id="sym-429437"></a>

## AUTOCIRCULATE_STATUS

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7387 · prototype

```
AUTOCIRCULATE_STATUS(const NTV2Crosspoint inCrosspoint=NTV2CROSSPOINT_CHANNEL1)
```

Комментарий исходника

```
@brief	Constructs a default AUTOCIRCULATE_STATUS struct for the given NTV2Crosspoint.
```

<a id="sym-429438"></a>

## CopyTo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7394 · prototype

```
bool CopyTo(AUTOCIRCULATE_STATUS_STRUCT & outOldStruct)
```

Комментарий исходника

```
@brief		Copies my data into the given AUTOCIRCULATE_STATUS_STRUCT.
@param[out] outOldStruct	Specifies the old AUTOCIRCULATE_STATUS_STRUCT that is to receive the copied data.
@return		True if successful;	 otherwise false.
```

<a id="sym-429439"></a>

## CopyFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7401 · prototype

```
bool CopyFrom(const AUTOCIRCULATE_STATUS_STRUCT & inOldStruct)
```

Комментарий исходника

```
@brief		Copies the given AUTOCIRCULATE_STATUS_STRUCT into me.
@param[in]	inOldStruct		Specifies the old AUTOCIRCULATE_STATUS_STRUCT that is to supply the copied data.
@return		True if successful;	 otherwise false.
```

<a id="sym-429440"></a>

## Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7406 · prototype

```
void Clear(void)
```

Комментарий исходника

```
@brief		Clears my data.
```

<a id="sym-429441"></a>

## GetFrameCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7411 · function

```
ULWord GetFrameCount(void) const
```

AST · строки 7411–7411

```
7411 Возвращает IsStopped() ? 0 : ULWord (acEndFrame - acStartFrame + 1)
```

<a id="sym-429442"></a>

## GetDroppedFrameCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7416 · function

```
ULWord GetDroppedFrameCount(void) const
```

AST · строки 7416–7416

```
7416 Возвращает acFramesDropped
```

<a id="sym-429443"></a>

## GetProcessedFrameCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7421 · function

```
ULWord GetProcessedFrameCount(void) const
```

AST · строки 7421–7421

```
7421 Возвращает acFramesProcessed
```

<a id="sym-429444"></a>

## GetBufferLevel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7426 · function

```
ULWord GetBufferLevel(void) const
```

AST · строки 7426–7426

```
7426 Возвращает acBufferLevel
```

<a id="sym-429445"></a>

## GetNumAvailableOutputFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7431 · function

```
ULWord GetNumAvailableOutputFrames(void) const
```

AST · строки 7431–7431

```
7431 Возвращает GetFrameCount () > GetBufferLevel() ? GetFrameCount () - GetBufferLevel() : 0
```

<a id="sym-429446"></a>

## CanAcceptMoreOutputFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7436 · function

```
bool CanAcceptMoreOutputFrames(void) const
```

AST · строки 7436–7436

```
7436 Возвращает GetNumAvailableOutputFrames () > 1
```

<a id="sym-429447"></a>

## HasAvailableInputFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7475 · function

```
bool HasAvailableInputFrame(void) const
```

AST · строки 7475–7475

```
7475 Возвращает GetBufferLevel() > 1
```

<a id="sym-429448"></a>

## GetActiveFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7480 · function

```
LWord GetActiveFrame(void) const
```

AST · строки 7480–7480

```
7480 Возвращает acActiveFrame
```

<a id="sym-429449"></a>

## GetStartFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7485 · function

```
uint16_t GetStartFrame(void) const
```

Возвращает результат uint16_t с аргументами acStartFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7485–7485

```
7485 Возвращает uint16_t(acStartFrame)
```

<a id="sym-429450"></a>

## GetEndFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7490 · function

```
uint16_t GetEndFrame(void) const
```

Возвращает результат uint16_t с аргументами acEndFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7490–7490

```
7490 Возвращает uint16_t(acEndFrame)
```

<a id="sym-429451"></a>

## GetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7495 · function

```
NTV2AutoCirculateState GetState(void) const
```

AST · строки 7495–7495

```
7495 Возвращает acState
```

<a id="sym-429452"></a>

## GetAudioSystem

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7500 · function

```
NTV2AudioSystem GetAudioSystem(void) const
```

AST · строки 7500–7500

```
7500 Возвращает acAudioSystem
```

<a id="sym-429453"></a>

## IsRunning

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7505 · function

```
bool IsRunning(void) const
```

AST · строки 7505–7505

```
7505 Возвращает GetState () == NTV2_AUTOCIRCULATE_RUNNING
```

<a id="sym-429454"></a>

## IsStarting

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7510 · function

```
bool IsStarting(void) const
```

AST · строки 7510–7510

```
7510 Возвращает GetState () == NTV2_AUTOCIRCULATE_STARTING || GetState () == NTV2_AUTOCIRCULATE_STARTING_AT_TIME
```

<a id="sym-429455"></a>

## IsStopped

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7515 · function

```
bool IsStopped(void) const
```

AST · строки 7515–7515

```
7515 Возвращает GetState () == NTV2_AUTOCIRCULATE_DISABLED
```

<a id="sym-429456"></a>

## IsStopping

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7520 · function

```
bool IsStopping(void) const
```

AST · строки 7520–7520

```
7520 Возвращает GetState () == NTV2_AUTOCIRCULATE_STOPPING
```

<a id="sym-429457"></a>

## IsPaused

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7525 · function

```
bool IsPaused(void) const
```

AST · строки 7525–7525

```
7525 Возвращает GetState () == NTV2_AUTOCIRCULATE_PAUSED
```

<a id="sym-429458"></a>

## WithAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7530 · function

```
bool WithAudio(void) const
```

AST · строки 7530–7530

```
7530 Возвращает NTV2_IS_VALID_AUDIO_SYSTEM (GetAudioSystem ())
```

<a id="sym-429459"></a>

## OptionFlags

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7535 · function

```
ULWord OptionFlags(void) const
```

AST · строки 7535–7535

```
7535 Возвращает acOptionFlags
```

<a id="sym-429460"></a>

## WithCustomAnc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7540 · function

```
bool WithCustomAnc(void) const
```

AST · строки 7540–7540

```
7540 Возвращает OptionFlags() & AUTOCIRCULATE_WITH_ANC
```

<a id="sym-429461"></a>

## WithRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7545 · function

```
bool WithRP188(void) const
```

AST · строки 7545–7545

```
7545 Возвращает OptionFlags() & AUTOCIRCULATE_WITH_RP188
```

<a id="sym-429462"></a>

## WithLTC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7550 · function

```
bool WithLTC(void) const
```

AST · строки 7550–7550

```
7550 Возвращает OptionFlags() & AUTOCIRCULATE_WITH_LTC
```

<a id="sym-429463"></a>

## WithFBFChange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7555 · function

```
bool WithFBFChange(void) const
```

AST · строки 7555–7555

```
7555 Возвращает OptionFlags() & AUTOCIRCULATE_WITH_FBFCHANGE
```

<a id="sym-429464"></a>

## WithFBOChange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7560 · function

```
bool WithFBOChange(void) const
```

AST · строки 7560–7560

```
7560 Возвращает OptionFlags() & AUTOCIRCULATE_WITH_FBOCHANGE
```

<a id="sym-429465"></a>

## WithColorCorrect

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7565 · function

```
bool WithColorCorrect(void) const
```

AST · строки 7565–7565

```
7565 Возвращает OptionFlags() & AUTOCIRCULATE_WITH_COLORCORRECT
```

<a id="sym-429466"></a>

## WithVidProc

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7570 · function

```
bool WithVidProc(void) const
```

AST · строки 7570–7570

```
7570 Возвращает OptionFlags() & AUTOCIRCULATE_WITH_VIDPROC
```

<a id="sym-429467"></a>

## IsFieldMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7575 · function

```
bool IsFieldMode(void) const
```

AST · строки 7575–7575

```
7575 Возвращает OptionFlags() & AUTOCIRCULATE_WITH_FIELDS
```

<a id="sym-429468"></a>

## WithHDMIAuxData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7580 · function

```
bool WithHDMIAuxData(void) const
```

AST · строки 7580–7580

```
7580 Возвращает OptionFlags() & AUTOCIRCULATE_WITH_HDMIAUX
```

<a id="sym-429469"></a>

## IsInput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7585 · function

```
bool IsInput(void) const
```

Возвращает результат NTV2_IS_INPUT_CROSSPOINT с аргументами acCrosspoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7585–7585

```
7585 Возвращает NTV2_IS_INPUT_CROSSPOINT(acCrosspoint)
```

<a id="sym-429470"></a>

## IsOutput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7590 · function

```
bool IsOutput(void) const
```

Возвращает результат NTV2_IS_OUTPUT_CROSSPOINT с аргументами acCrosspoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7590–7590

```
7590 Возвращает NTV2_IS_OUTPUT_CROSSPOINT(acCrosspoint)
```

<a id="sym-429471"></a>

## GetMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7595 · function

```
NTV2Mode GetMode(void) const
```

AST · строки 7595–7595

```
7595 Возвращает IsStopped() ? NTV2_MODE_INVALID : (IsInput() ? NTV2_MODE_INPUT : NTV2_MODE_OUTPUT)
```

<a id="sym-429472"></a>

## GetChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7600 · prototype

```
NTV2Channel GetChannel(void) const
```

Комментарий исходника

```
@return		My channel.
```

<a id="sym-429473"></a>

## operator [] 

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7606 · prototype

```
std::string operator [] (const unsigned inIndexNum) const
```

Комментарий исходника

```
@return		A string containing the human-readable data for the given zero-based index value.
@param[in]	inIndexNum	A zero-based index number that specifies which member data value to return.
```

<a id="sym-429474"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7611 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 7611–7611

```
7611 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429475"></a>

## GetRegisterNumbers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7629 · prototype

```
AJAExport NTV2RegNumSet GetRegisterNumbers(const NTV2RegReads & inRegInfos)
```

Комментарий исходника

```
@param[in]	inRegInfos	Specifies the NTV2RegInfo collection.
@return		A set of unique register numbers contained in the NTV2RegInfo collection.
```

<a id="sym-429476"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7637 · prototype

```
NTV2RegisterNumberSet & operator <<(NTV2RegisterNumberSet & inOutSet,const ULWord inRegisterNumber)
```

Комментарий исходника

```
@brief	Adds the given register number to the specified NTV2RegisterNumberSet.
@param		inOutSet			Specifies the NTV2RegisterNumberSet to be added to.
@param[in]	inRegisterNumber	Specifies the NTV2RegisterNumber to add to the set.
@return A non-constant reference to the specified NTV2RegisterNumberSet.
```

<a id="sym-429477"></a>

## NTV2_STRUCT_BEGIN

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7650 · prototype

```
NTV2_STRUCT_BEGIN(NTV2GetRegisters)
```

[Одноимённые определения макроса](macros.md#macro-1592)

Комментарий исходника

```
@brief	This is used by the CNTV2Card::ReadRegisters function.
@note	There is no need to access any of this structure's fields directly. Simply call the CNTV2Card instance's ReadRegisters function.
@note	This struct uses a constructor to properly initialize itself. Do not use <b>memset</b> or <b>bzero</b> to initialize or "clear" it.
```

<a id="sym-429478"></a>

## NTV2GetRegisters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7667 · prototype

```
NTV2_END_PRIVATE NTV2GetRegisters(const NTV2RegNumSet & inRegisterNumbers=NTV2RegNumSet ())
```

Комментарий исходника

```
@brief	Constructs an NTV2GetRegisters struct from the given set of register numbers.
@param[in]	inRegisterNumbers	A set of distinct NTV2RegisterNumbers to copy into the mRegisters field.
If omitted, defaults to an empty set.
```

<a id="sym-429479"></a>

## NTV2GetRegisters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7673 · prototype

```
NTV2GetRegisters(NTV2RegisterReads & inRegReads)
```

Комментарий исходника

```
@brief	Constructs me from the given NTV2RegInfo sequence.
@param[in]	inRegReads	An NTV2RegInfo sequence that identifies the register numbers to be read.
```

<a id="sym-429480"></a>

## ResetUsing

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7679 · prototype

```
bool ResetUsing(const NTV2RegNumSet & inRegisterNumbers)
```

Комментарий исходника

```
@brief	Resets me, starting over, now using the given NTV2RegisterNumberSet.
@param[in]	inRegisterNumbers	A set of distinct NTV2RegisterNumbers to copy into my mInRegisters field.
```

<a id="sym-429481"></a>

## ResetUsing

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7686 · function

```
bool ResetUsing(const NTV2RegisterReads & inRegReads)
```

AST · строки 7686–7686

```
7686 Возвращает ResetUsing(::GetRegisterNumbers(inRegReads))
```

<a id="sym-429482"></a>

## GetGoodRegisters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7693 · prototype

```
bool GetGoodRegisters(NTV2RegNumSet & outGoodRegNums) const
```

Комментарий исходника

```
@brief		Returns an NTV2RegNumSet built from my mOutGoodRegisters field.
@param[out] outGoodRegNums	Receives the set of "good" registers.
@return		True if successful;	 otherwise false.
```

<a id="sym-429483"></a>

## GetRegisterValues

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7700 · prototype

```
bool GetRegisterValues(NTV2RegisterValueMap & outValues) const
```

Комментарий исходника

```
@brief	Returns an NTV2RegisterValueMap built from my mOutGoodRegisters and mOutValues fields.
@param[out] outValues	Receives the register/value map.
@return True if successful;	 otherwise false.
```

<a id="sym-429484"></a>

## GetRegisterValues

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7709 · prototype

```
bool GetRegisterValues(NTV2RegisterReads & inOutValues) const
```

Комментарий исходника

```
@brief	Returns a NTV2RegInfo sequence built from my mOutGoodRegisters and mOutValues fields.
@param[out] inOutValues		If empty upon entry, receives all successfully-read register values;
otherwise updates only the register values it already contains
(if they were requested and successfully read).
@return True if successful;	 otherwise false.
```

<a id="sym-429485"></a>

## GetRequestedRegisterNumbers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7716 · prototype

```
bool GetRequestedRegisterNumbers(NTV2RegNumSet & outRegNums) const
```

Комментарий исходника

```
@brief	Answers with the set of register numbers that were requested.
@param[out]	outRegNums		Receives the set of unique register numbers.
@return	True if successful;  otherwise false.
```

<a id="sym-429486"></a>

## GetBadRegisters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7723 · prototype

```
bool GetBadRegisters(NTV2RegNumSet & outBadRegNums) const
```

Комментарий исходника

```
@brief		Returns the set of register numbers that were not read successfully.
@param[out] outBadRegNums	Receives the set of "bad" registers.
@return		True if successful;	 otherwise false.
```

<a id="sym-429487"></a>

## PatchRegister

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7731 · prototype

```
bool PatchRegister(const ULWord inRegNum,const ULWord inValue)
```

Комментарий исходника

```
@brief		Patches the given register value.
@param[in]	inRegNum	Specifies the register to be patched.
@param[in]	inValue		Specifies the new value.
@return		True if successful;	 otherwise false.
```

<a id="sym-429488"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7738 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me to the given output stream.
@param	inOutStream		Specifies the output stream to use.
@return A reference to the output stream.
```

<a id="sym-429489"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7743 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 7743–7743

```
7743 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429490"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7746 · function

```
NTV2_RPC_CODEC_DECLS NTV2_IS_STRUCT_VALID_IMPL(mHeader,mTrailer)
```

Границы Ctags · строки 7746–7750

```
7750 Операция — (void) inObj
```

<a id="sym-429491"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7751 · function

```
NTV2GetRegisters & operator =(const NTV2GetRegisters & inRHS)
```

Границы Ctags · строки 7751–7751

```
7751 Операция — (void) inRHS
7751 Возвращает *this
```

<a id="sym-429492"></a>

## NTV2_STRUCT_END

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7755 · prototype

```
NTV2_END_PRIVATE NTV2_STRUCT_END(NTV2GetRegisters)
```

[Одноимённые определения макроса](macros.md#macro-1593)

<a id="sym-429493"></a>

## NTV2SetRegisters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7777 · prototype

```
NTV2SetRegisters(const NTV2RegWrites & inRegWrites=NTV2RegWrites ())
```

Комментарий исходника

```
@brief	Constructs an NTV2SetRegisters struct from the given NTV2RegisterWrites collection.
@param[in]	inRegWrites		An ordered collection of NTV2ReadWriteRegisterSingle structs to be copied into my mInRegInfos field.
If omitted, defaults to an empty collection.
```

<a id="sym-429494"></a>

## ResetUsing

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7784 · prototype

```
bool ResetUsing(const NTV2RegWrites & inRegWrites)
```

Комментарий исходника

```
@brief	Resets me, starting over, now using the given NTV2RegisterNumberSet.
@param[in]	inRegWrites		An ordered collection of NTV2ReadWriteRegisterSingle structs to be copied into my mInRegInfos field.
If omitted, defaults to an empty collection.
```

<a id="sym-429495"></a>

## GetFailedRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7791 · prototype

```
bool GetFailedRegisterWrites(NTV2RegWrites & outFailedRegWrites) const
```

Комментарий исходника

```
@brief		Returns an NTV2RegisterWrites built from my mOutBadRegInfos field.
@param[out] outFailedRegWrites	Receives the list of failed writes.
@return		True if successful;	 otherwise false.
```

<a id="sym-429496"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7796 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 7796–7796

```
7796 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429497"></a>

## GetRequestedRegisterCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7798 · function

```
ULWord GetRequestedRegisterCount(void) const
```

AST · строки 7798–7798

```
7798 Возвращает mInNumRegisters
```

<a id="sym-429498"></a>

## GetRequestedRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7799 · prototype

```
bool GetRequestedRegisterWrites(NTV2RegWrites & outRegWrites) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429499"></a>

## GetNumFailedWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7800 · function

```
ULWord GetNumFailedWrites(void) const
```

AST · строки 7800–7800

```
7800 Возвращает mOutNumFailures
```

<a id="sym-429500"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7807 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me to the given output stream.
@param	inOutStream		Specifies the output stream to use.
@return A reference to the output stream.
```

<a id="sym-429501"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7810 · function

```
NTV2_RPC_CODEC_DECLS NTV2_IS_STRUCT_VALID_IMPL(mHeader,mTrailer)
```

Границы Ctags · строки 7810–7814

```
7814 Операция — (void) inObj
```

<a id="sym-429502"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7815 · function

```
NTV2SetRegisters & operator =(const NTV2SetRegisters & inRHS)
```

Границы Ctags · строки 7815–7815

```
7815 Операция — (void) inRHS
7815 Возвращает *this
```

<a id="sym-429503"></a>

## NTV2_STRUCT_END

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7819 · prototype

```
NTV2_END_PRIVATE NTV2_STRUCT_END(NTV2SetRegisters)
```

[Одноимённые определения макроса](macros.md#macro-1593)

<a id="sym-429504"></a>

## NTV2BankSelGetSetRegs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7840 · prototype

```
NTV2BankSelGetSetRegs(const NTV2RegInfo & inBankSelect,const NTV2RegInfo & inRegInfo,const bool inDoWrite=false)
```

Комментарий исходника

```
@brief	Constructs an NTV2BankSelGetSetRegs struct for atomically reading or writing the given bank-selected register.
@param[in]	inBankSelect	The bank select register info.
@param[in]	inRegInfo		The register info of the register to be read or written.
@param[in]	inDoWrite		Specify 'true' to write the register value;	 otherwise use 'false'. Defaults to 'false'.
```

<a id="sym-429505"></a>

## GetRegInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7846 · prototype

```
NTV2RegInfo GetRegInfo(const UWord inIndex0=0) const
```

Комментарий исходника

```
@return The NTV2RegInfo at the given zero-based index position.
@param	inIndex0		Specifies the zero-based index of the NTV2RegInfo to retrieve from my array.
```

<a id="sym-429506"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7853 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me to the given output stream.
@param	inOutStream		Specifies the output stream to use.
@return A reference to the output stream.
```

<a id="sym-429507"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7858 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 7858–7858

```
7858 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429508"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7861 · function

```
NTV2_RPC_CODEC_DECLS NTV2_IS_STRUCT_VALID_IMPL(mHeader,mTrailer)
```

Границы Ctags · строки 7861–7865

```
7865 Операция — (void) inObj
```

<a id="sym-429509"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7866 · function

```
NTV2BankSelGetSetRegs & operator =(const NTV2BankSelGetSetRegs & inRHS)
```

Границы Ctags · строки 7866–7866

```
7866 Операция — (void) inRHS
7866 Возвращает *this
```

<a id="sym-429510"></a>

## NTV2_STRUCT_END

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7869 · prototype

```
NTV2_END_PRIVATE NTV2_STRUCT_END(NTV2BankSelGetSetRegs)
```

[Одноимённые определения макроса](macros.md#macro-1593)

<a id="sym-429511"></a>

## NTV2VirtualData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7891 · prototype

```
NTV2VirtualData(const ULWord inTag,const void * inVirtualData,const size_t inVirtualDataSize,const bool inDoWrite=false)
```

Комментарий исходника

```
@brief	Constructs an NTV2VirtualData struct for reading or writing virtual data.
@param[in]	inTag				The tag to use.
@param[in]	inVirtualData		Pointer to vitrual data.
@param[in]	inVirtualDataSize	The size of the virtual data.
@param[in]	inDoWrite			True if writing, false if reading.
```

<a id="sym-429512"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7898 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me to the given output stream.
@param	inOutStream		Specifies the output stream to use.
@return A reference to the output stream.
```

<a id="sym-429513"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7903 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 7903–7903

```
7903 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429514"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7906 · prototype

```
NTV2_RPC_CODEC_DECLS NTV2_IS_STRUCT_VALID_IMPL(mHeader,mTrailer)
```

[Одноимённые определения макроса](macros.md#macro-1588)

<a id="sym-429515"></a>

## NTV2SDIInStatistics

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7928 · prototype

```
NTV2_END_PRIVATE NTV2SDIInStatistics()
```

Комментарий исходника

```
@brief	Constructs an NTV2GetSDIStatistics struct and initializes it to its default state.
```

<a id="sym-429516"></a>

## Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7933 · prototype

```
void Clear(void)
```

Комментарий исходника

```
@brief		Resets the struct to its initialized state.
```

<a id="sym-429517"></a>

## GetSDIInputStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7941 · prototype

```
bool GetSDIInputStatus(NTV2SDIInputStatus & outStatus,const UWord inSDIInputIndex0=0)
```

Комментарий исходника

```
@brief		Answers with the NTV2SDIInputStatus for the given SDI input spigot.
@param[out] outStatus			Receives the NTV2SDIInputStatus for the given SDI input.
@param[in]	inSDIInputIndex0	Specifies the zero-based index of the SDI input of interest.
@return		True if successful;	 otherwise false.
```

<a id="sym-429518"></a>

## operator [] 

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7947 · prototype

```
NTV2SDIInputStatus & operator [] (const size_t inSDIInputIndex0)
```

Комментарий исходника

```
@return		A non-const reference to the NTV2SDIInputStatus record for the given SDI input.
@param[in]	inSDIInputIndex0	Specifies the zero-based index of the SDI input of interest.
```

<a id="sym-429519"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7954 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me to the given output stream.
@param	inOutStream		Specifies the output stream to use.
@return A reference to the output stream.
```

<a id="sym-429520"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 7957 · prototype

```
NTV2_RPC_CODEC_DECLS NTV2_IS_STRUCT_VALID_IMPL(mHeader,mTrailer)
```

[Одноимённые определения макроса](macros.md#macro-1588)

<a id="sym-429521"></a>

## NTV2_SHOULD_BE_DEPRECATED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8055 · prototype

```
NTV2_SHOULD_BE_DEPRECATED(NTV2_RP188 acRP188)
```

[Одноимённые определения макроса](macros.md#macro-1590)

<a id="sym-429522"></a>

## FRAME_STAMP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8063 · prototype

```
FRAME_STAMP()
```

Комментарий исходника

```
@brief	Constructs a default FRAME_STAMP structure.
```

<a id="sym-429523"></a>

## FRAME_STAMP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8069 · prototype

```
FRAME_STAMP(const FRAME_STAMP & inObj)
```

Комментарий исходника

```
@brief	Constructs me from another FRAME_STAMP.
@param[in]	inObj	Specifies the FRAME_STAMP to be copied.
```

<a id="sym-429524"></a>

## ~FRAME_STAMP

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8074 · prototype

```
~FRAME_STAMP()
```

Комментарий исходника

```
@brief	My destructor.
```

<a id="sym-429525"></a>

## SetFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8080 · prototype

```
bool SetFrom(const FRAME_STAMP_STRUCT & inOldStruct)
```

Комментарий исходника

```
@brief		Sets my fields from the given FRAME_STAMP_STRUCT.
@param[in]	inOldStruct		Specifies the FRAME_STAMP_STRUCT that is to be copied into me.
```

<a id="sym-429526"></a>

## CopyTo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8086 · prototype

```
bool CopyTo(FRAME_STAMP_STRUCT & outOldStruct) const
```

Комментарий исходника

```
@brief		Copies my fields into the given FRAME_STAMP_STRUCT.
@param[out] outOldStruct	Specifies the FRAME_STAMP_STRUCT that is to be copied from me.
```

<a id="sym-429527"></a>

## GetInputTimeCodes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8094 · prototype

```
bool GetInputTimeCodes(NTV2TimeCodeList & outValues) const
```

Комментарий исходника

```
@brief		Returns all RP188 timecodes associated with the frame in NTV2TCIndex order.
@param[out] outValues	Receives the NTV2TimeCodeList that was transferred from the device.
An NTV2TCIndex enum value can be used to index into the list to fetch the desired timecode of interest.
@return		True if successful;	 otherwise false.
```

<a id="sym-429528"></a>

## GetInputTimeCodes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8105 · prototype

```
bool GetInputTimeCodes(NTV2TimeCodes & outTimeCodes,const NTV2Channel inSDIInput,const bool inValidOnly=true) const
```

Комментарий исходника

```
@brief		Returns only those timecodes from the frame that are associated with a given SDI input.
@param[out] outTimeCodes	Receives the timecode values.
@param[in]	inSDIInput		Specifies the SDI input of interest, expressed as an ::NTV2Channel.
@param[in]	inValidOnly		Optionally specifies if only valid timecodes should be returned. Defaults to true.
Specify false to return all timecode values associated with the channel of interest,
even if they're not valid.
@return		True if successful;	 otherwise false.
```

<a id="sym-429529"></a>

## GetInputTimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8115 · prototype

```
bool GetInputTimeCode(NTV2_RP188 & outTimeCode,const NTV2TCIndex inTCIndex=NTV2_TCINDEX_SDI1) const
```

Комментарий исходника

```
@brief		Answers with a specific timecode captured in my acTimeCodes member.
@param[out] outTimeCode		Receives the requested timecode value.
@param[in]	inTCIndex		Specifies which NTV2TCIndex to use. Defaults to NTV2_TCINDEX_SDI1.
@note		Note that specifying an SDI input source that's not connected to the framestore associated with the
channel being AutoCirculated will likely result in a timecode that's not frame-accurate.
@return		True if successful;	 otherwise false.
```

<a id="sym-429530"></a>

## GetSDIInputStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8123 · prototype

```
bool GetSDIInputStatus(NTV2SDIInputStatus & outStatus,const UWord inSDIInputIndex0=0) const
```

Комментарий исходника

```
@brief		Answers with the NTV2SDIInputStatus for the given SDI input spigot.
@param[out] outStatus			Receives the NTV2SDIInputStatus for the given SDI input.
@param[in]	inSDIInputIndex0	Specifies the zero-based index of the SDI input of interest.
@return		True if successful;	 otherwise false.
```

<a id="sym-429531"></a>

## SetInputTimecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8132 · prototype

```
bool SetInputTimecode(const NTV2TCIndex inTCNdx,const NTV2_RP188 & inTimecode)
```

Комментарий исходника

```
@brief		Sets one of my input timecodes.
@param[in]	inTCNdx		Specifies which timecode (slot) to set.
@param[in]	inTimecode	Specifies the timecode data to write.
@return		True if successful;	 otherwise false.
@note		This function is provided for internal SDK use only.
```

<a id="sym-429532"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8138 · prototype

```
FRAME_STAMP & operator =(const FRAME_STAMP & inRHS)
```

Комментарий исходника

```
@param[in]	inRHS		The FRAME_STAMP to be assigned (copied) into me.
@return		A reference to me.
```

<a id="sym-429533"></a>

## operator [] 

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8144 · prototype

```
std::string operator [] (const unsigned inIndexNum) const
```

Комментарий исходника

```
@return		A string containing the human-readable data for the given zero-based index value.
@param[in]	inIndexNum	A zero-based index number that specifies which member data value to return.
```

<a id="sym-429534"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8149 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 8149–8149

```
8149 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429535"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8152 · prototype

```
NTV2_RPC_CODEC_DECLS NTV2_IS_STRUCT_VALID_IMPL(acHeader,acTrailer)
```

[Разбор связанной реализации](symbols-0430.md#sym-429546)

<a id="sym-429536"></a>

## AUTOCIRCULATE_TRANSFER_STATUS

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8181 · prototype

```
AUTOCIRCULATE_TRANSFER_STATUS()
```

Комментарий исходника

```
@brief	Constructs a default AUTOCIRCULATE_TRANSFER_STATUS structure.
```

<a id="sym-429537"></a>

## GetFrameStamp

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8186 · function

```
const FRAME_STAMP & GetFrameStamp(void) const
```

Границы Ctags · строки 8186–8186

```
8186 Возвращает acFrameStamp
```

<a id="sym-429538"></a>

## GetTransferFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8191 · function

```
LWord GetTransferFrame(void) const
```

AST · строки 8191–8191

```
8191 Возвращает acTransferFrame
```

<a id="sym-429539"></a>

## GetState

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8196 · function

```
NTV2AutoCirculateState GetState(void) const
```

AST · строки 8196–8196

```
8196 Возвращает acState
```

<a id="sym-429540"></a>

## GetBufferLevel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8201 · function

```
ULWord GetBufferLevel(void) const
```

AST · строки 8201–8201

```
8201 Возвращает acBufferLevel
```

<a id="sym-429541"></a>

## GetProcessedFrameCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8206 · function

```
ULWord GetProcessedFrameCount(void) const
```

AST · строки 8206–8206

```
8206 Возвращает acFramesProcessed
```

<a id="sym-429542"></a>

## GetDroppedFrameCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8211 · function

```
ULWord GetDroppedFrameCount(void) const
```

AST · строки 8211–8211

```
8211 Возвращает acFramesDropped
```

<a id="sym-429543"></a>

## GetCapturedAudioByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8218 · function

```
ULWord GetCapturedAudioByteCount(void) const
```

AST · строки 8218–8218

```
8218 Возвращает acAudioTransferSize
```

<a id="sym-429544"></a>

## GetCapturedAncByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8226 · function

```
ULWord GetCapturedAncByteCount(const bool inField2=false) const
```

Выбирает возвращаемое выражение по условию inField2. При истинном условии вычисляется acAncField2TransferSize, при ложном — acAncTransferSize.

AST · строки 8226–8226

```
8226 Возвращает inField2 ? acAncField2TransferSize : acAncTransferSize
```

<a id="sym-429545"></a>

## GetCapturedAuxByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8234 · function

```
ULWord GetCapturedAuxByteCount(const bool inField2=false) const
```

Возвращает результат GetCapturedAncByteCount с аргументами inField2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8234–8234

```
8234 Возвращает GetCapturedAncByteCount(inField2)
```

<a id="sym-429546"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8237 · function

```
NTV2_RPC_CODEC_DECLS NTV2_IS_STRUCT_VALID_IMPL(acHeader,acTrailer)
```

Границы Ctags · строки 8237–8240

```
8240 Операция — (void) inObj
```

<a id="sym-429547"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8241 · function

```
AUTOCIRCULATE_TRANSFER_STATUS & operator =(const AUTOCIRCULATE_TRANSFER_STATUS & inRHS)
```

Границы Ctags · строки 8241–8241

```
8241 Операция — (void) inRHS
8241 Возвращает *this
```

<a id="sym-429548"></a>

## NTV2_STRUCT_END

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8244 · prototype

```
NTV2_END_PRIVATE NTV2_STRUCT_END(AUTOCIRCULATE_TRANSFER_STATUS)
```

[Одноимённые определения макроса](macros.md#macro-1593)

<a id="sym-429549"></a>

## NTV2_SHOULD_BE_DEPRECATED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8337 · prototype

```
NTV2_SHOULD_BE_DEPRECATED(NTV2_RP188 acRP188)
```

[Одноимённые определения макроса](macros.md#macro-1590)

<a id="sym-429550"></a>

## NTV2_SHOULD_BE_DEPRECATED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8338 · prototype

```
NTV2_SHOULD_BE_DEPRECATED(NTV2Crosspoint acCrosspoint)
```

[Одноимённые определения макроса](macros.md#macro-1590)

<a id="sym-429551"></a>

## AUTOCIRCULATE_TRANSFER

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8347 · prototype

```
AUTOCIRCULATE_TRANSFER()
```

Комментарий исходника

```
@{
```

<a id="sym-429552"></a>

## ~AUTOCIRCULATE_TRANSFER

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8348 · prototype

```
~AUTOCIRCULATE_TRANSFER()
```

Реализация для этой записи пока не установлена.

<a id="sym-429553"></a>

## AUTOCIRCULATE_TRANSFER

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8373 · prototype

```
AUTOCIRCULATE_TRANSFER(ULWord * pInVideoBuffer,const ULWord inVideoByteCount,ULWord * pInAudioBuffer=AJA_NULL,const ULWord inAudioByteCount=0,ULWord * pInANCBuffer=AJA_NULL,const ULWord inANCByteCount=0,ULWord * pInANCF2Buffer=AJA_NULL,const ULWord inANCF2ByteCount=0)
```

Комментарий исходника

```
@brief	Constructs an AUTOCIRCULATE_TRANSFER object to use in a CNTV2Card::AutoCirculateTransfer call.
@param	pInVideoBuffer		Specifies a pointer to the host video buffer. On capture, this buffer will be written during the DMA operation.
On playout, this buffer will be read during the DMA operation. If NULL, no video will be transferred.
@param	inVideoByteCount	On capture, specifies the maximum capacity of the host video buffer, in bytes.
On playout, specifies the number of video bytes to transfer from the host buffer.
If zero, no video will be transferred.
@param	pInAudioBuffer		Optionally specifies a pointer to the host audio buffer. On capture, audio data will be DMA'd to this buffer.
On playout, audio data will be read from this buffer. If NULL, no audio will be transferred.
Defaults to NULL.
@param	inAudioByteCount	Optionally specifies the maximum capacity of the host audio buffer, in bytes. If zero, no audio will be transferred.
Defaults to zero.
@param	pInANCBuffer		Optionally specifies a pointer to the host ancillary data buffer. On capture, ancillary data will be DMA'd into this buffer.
On playout, ancillary data will be read from this buffer. If NULL, no Field 1 ancillary data will be transferred.
Defaults to NULL.
@param	inANCByteCount		Optionally specifies the maximum capacity of the Field 1 host ancillary data buffer, in bytes.
If zero, no ancillary data (progressive or interlaced F1) will be transferred.	Defaults to zero.
@param	pInANCF2Buffer		Optionally specifies a pointer to the Field 2 host ancillary data buffer. On capture, ancillary data will be DMA'd into this buffer.
On playout, ancillary data will be read from this buffer. If NULL, no ancillary data will be transferred.
Defaults to NULL.
@param	inANCF2ByteCount	Optionally specifies the maximum capacity of the Field 2 host ancillary data buffer, in bytes.
If zero, no ancillary data (interlaced F2) will be transferred.	 Defaults to zero.
```

<a id="sym-429554"></a>

## Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8380 · prototype

```
void Clear(void)
```

Комментарий исходника

```
@brief		Resets the struct to its initialized state, with timecode capture disabled, freeing all buffers that were allocated by the SDK.
(Buffers set by the client application are zeroed but not freed.)
```

<a id="sym-429555"></a>

## AUTOCIRCULATE_TRANSFER

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8383 · function

```
NTV2_BEGIN_PRIVATE AUTOCIRCULATE_TRANSFER(const AUTOCIRCULATE_TRANSFER & inObj)
```

AST · строки 8383–8386

```
8384 Инициализирует — : acHeader(0xFEFEFEFE, 0), acVideoBuffer(0), acAudioBuffer(0), acANCBuffer(0), acANCField2Buffer(0), acOutputTimeCodes(0), acHDMIAuxData(0)
8386 Операция — (void) inObj
```

<a id="sym-429556"></a>

## operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8387 · function

```
AUTOCIRCULATE_TRANSFER & operator =(const AUTOCIRCULATE_TRANSFER & inRHS)
```

Границы Ctags · строки 8387–8387

```
8387 Операция — (void) inRHS
8387 Возвращает *this
```

<a id="sym-429557"></a>

## SetBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8420 · prototype

```
NTV2_END_PRIVATE bool SetBuffers(ULWord * pInVideoBuffer,const ULWord inVideoByteCount,ULWord * pInAudioBuffer,const ULWord inAudioByteCount,ULWord * pInANCBuffer,const ULWord inANCByteCount,ULWord * pInANCF2Buffer=AJA_NULL,const ULWord inANCF2ByteCount=0)
```

Комментарий исходника

```
@brief	Sets my buffers for use in a subsequent call to CNTV2Card::AutoCirculateTransfer.
@param	pInVideoBuffer		Specifies a pointer to the host video buffer. On capture, this buffer will be written during the DMA operation.
On playout, this buffer will be read during the DMA operation. If NULL, no video will be transferred.
@param	inVideoByteCount	On capture, specifies the maximum capacity of the host video buffer, in bytes.
On playout, specifies the number of video bytes to transfer from the host buffer.
If zero, no video will be transferred.
@param	pInAudioBuffer		Specifies a pointer to the host audio buffer. On capture, audio data will be DMA'd to this buffer.
On playout, audio data will be read from this buffer. If NULL, no audio will be transferred.
@param	inAudioByteCount	On capture, specifies the maximum capacity of the host audio buffer, in bytes.
On playout, specifies the number of audio bytes (and therefore audio samples) to transfer from the host buffer.
If zero, no audio will be transferred.
@param	pInANCBuffer		Specifies a pointer to the host ancillary data buffer. On capture, ancillary data will be DMA'd into this buffer.
On playout, ancillary data will be read from this buffer. If NULL, no ancillary data will be transferred.
@param	inANCByteCount		On capture, specifies the maximum capacity of the host ancillary data buffer, in bytes. After the transfer,
it will contain the actual number of bytes transferred.
On playout, specifies the number of ancillary data bytes to transfer from the host buffer.
If zero, no ancillary data will be transferred.
@param	pInANCF2Buffer		Optionally specifies a pointer to the Field 2 host ancillary data buffer. On capture, ancillary data for Field 2
(interlaced video formats only) will be DMA'd into this buffer.
On playout, ancillary data for Field 2 (interlaced video formats only) will be read from this buffer.
If NULL, no Field 2 ancillary data will be transferred. Defaults to NULL.
@param	inANCF2ByteCount	Optionally specifies the maximum capacity of the Field 2 host ancillary data buffer, in bytes.
If zero, no ancillary data (interlaced F2) will be transferred.	 Defaults to zero.
```

<a id="sym-429558"></a>

## SetVideoBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8436 · prototype

```
bool SetVideoBuffer(ULWord * pInVideoBuffer,const ULWord inVideoByteCount)
```

Комментарий исходника

```
@brief	Sets my video buffer for use in a subsequent call to CNTV2Card::AutoCirculateTransfer.
@param	pInVideoBuffer		Specifies a pointer to the host video buffer. On capture, this buffer will be written during the DMA operation.
On playout, this buffer will be read during the DMA operation. If NULL, no video data will be transferred.
@param	inVideoByteCount	Specifies the maximum capacity of the host video buffer, in bytes, or the maximum number of video data bytes to transfer.
If zero, no video data will be transferred.
@return True if successful;	 otherwise false.
@note	Having the \c pInAudioBuffer address start on at least an 8-byte boundary or even better, on a page boundary,
and the \c inAudioByteCount be a multiple of 8-bytes (or optimally a multiple of a page) increases PCIe DMA
efficiency on most modern operating systems.
```

<a id="sym-429559"></a>

## SetAudioBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8448 · prototype

```
bool SetAudioBuffer(ULWord * pInAudioBuffer,const ULWord inAudioByteCount)
```

Комментарий исходника

```
@brief	Sets my audio buffer for use in a subsequent call to CNTV2Card::AutoCirculateTransfer.
@param	pInAudioBuffer		Specifies a pointer to the host audio buffer. On capture, audio data will be DMA'd into this buffer.
On playout, audio data will be DMA'd from this buffer. If NULL, no audio data will be transferred.
@param	inAudioByteCount	On capture, specifies the maximum capacity of the host audio buffer, in bytes;	on playout, specifies
the number of audio bytes (and therefore audio samples) to transfer. If zero, no audio data will be transferred.
@return True if successful;	 otherwise false.
@note	Having the \c pInAudioBuffer address start on at least an 8-byte boundary or even better, on a page boundary, increases PCIe
DMA efficiency on most modern operating systems.
```

<a id="sym-429560"></a>

## SetAncBuffers

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8471 · prototype

```
bool SetAncBuffers(ULWord * pInANCBuffer,const ULWord inANCByteCount,ULWord * pInANCF2Buffer=AJA_NULL,const ULWord inANCF2ByteCount=0)
```

Комментарий исходника

```
@brief	Sets my ancillary data buffers for use in a subsequent call to CNTV2Card::AutoCirculateTransfer.
@param	pInANCBuffer		Specifies a pointer to the host ancillary data buffer. On capture, ancillary data will be DMA'd into this buffer.
On playout, ancillary data will be read from this buffer. If NULL, no ancillary data will be transferred.
@param	inANCByteCount		On capture, specifies the maximum capacity of the host ancillary data buffer, in bytes. After the transfer,
it will contain the actual number of bytes transferred.
On playout, specifies the number of ancillary data bytes to transfer from the host buffer.
If zero, no ancillary data will be transferred.
@param	pInANCF2Buffer		Optionally specifies a pointer to the Field 2 host ancillary data buffer. On capture, ancillary data for Field 2
(interlaced video formats only) will be DMA'd into this buffer.
On playout, ancillary data for Field 2 (interlaced video formats only) will be read from this buffer.
If NULL, no Field 2 ancillary data will be transferred. Defaults to NULL.
@param	inANCF2ByteCount	Optionally specifies the maximum capacity of the Field 2 host ancillary data buffer, in bytes, or the maximum
number of Field 2 ancillary data bytes to transfer. If zero, no F2 ancillary data will be transferred.
Defaults to zero.
@note	If using a non-NULL pointer address for either \c pInANCBuffer or \c pInANCF2Buffer, be sure they're aligned to the nearest 8-byte boundary.
@note	If using a non-zero byte count, AJA recommends using a 2048-byte buffer (per field). There's no need to fill the entire buffer,
but the data it contains should be compatible with what's documented in \ref anccapture or \ref ancplayout (as appropriate).
@note	This function also works for \ref auxiliarydata.
@return True if successful;	 otherwise false.
```

<a id="sym-429561"></a>

## GetVideoBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8476 · function

```
const NTV2Buffer & GetVideoBuffer(void) const
```

Границы Ctags · строки 8476–8476

```
8476 Возвращает acVideoBuffer
```

<a id="sym-429562"></a>

## GetAudioBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8481 · function

```
const NTV2Buffer & GetAudioBuffer(void) const
```

Границы Ctags · строки 8481–8481

```
8481 Возвращает acAudioBuffer
```

<a id="sym-429563"></a>

## GetAncBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8487 · function

```
const NTV2Buffer & GetAncBuffer(const bool inField2=false) const
```

Выбирает возвращаемое выражение по условию inField2. При истинном условии вычисляется acANCField2Buffer, при ложном — acANCBuffer.

Границы Ctags · строки 8487–8487

```
8487 Возвращает inField2 ? acANCField2Buffer : acANCBuffer
```

<a id="sym-429564"></a>

## SetOutputTimeCodes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8503 · prototype

```
bool SetOutputTimeCodes(const NTV2TimeCodes & inValues)
```

Комментарий исходника

```
@brief		Intended for playout, replaces the contents of my acOutputTimeCodes member.
@param[in]	inValues	Specifies the NTV2TimeCodes map to transfer to the device.
@return		True if successful;	 otherwise false.
@note		The NTV2TimeCodes map should be populated only with timecodes that make sense for the AutoCirculate
channel that's in use, otherwise the timecode output of other channels may be affected.
@note		To work right, CNTV2Card::AutoCirculateInitForOutput must have been initialized with the AUTOCIRCULATE_WITH_RP188 option.
```

<a id="sym-429565"></a>

## SetOutputTimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8515 · prototype

```
bool SetOutputTimeCode(const NTV2_RP188 & inTimecode,const NTV2TCIndex inTCIndex=NTV2_TCINDEX_SDI1)
```

Комментарий исходника

```
@brief		Intended for playout, sets one element of my acOutputTimeCodes member.
@param[in]	inTimecode	Specifies the timecode value.
@param[in]	inTCIndex	Specifies which NTV2TCIndex to use. Defaults to NTV2_TCINDEX_SDI1.
@note		Note that specifying an SDI output destination that's not connected to the framestore associated with the
channel being AutoCirculated can result in the wrong timecode being transmitted from another AutoCirculate
channel's SDI output(s).
@note		To work right, CNTV2Card::AutoCirculateInitForOutput must have been initialized with the AUTOCIRCULATE_WITH_RP188 option.
@return		True if successful;	 otherwise false.
```

<a id="sym-429566"></a>

## SetAllOutputTimeCodes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8525 · prototype

```
bool SetAllOutputTimeCodes(const NTV2_RP188 & inTimecode,const bool inIncludeF2=true)
```

Комментарий исходника

```
@brief		Intended for playout, replaces all elements of my acOutputTimeCodes member with the given timecode value.
@param[in]	inTimecode		Specifies the timecode value to use for all possible embedded (VITC, ATC-LTC) and analog timecode outputs for the device.
@param[in]	inIncludeF2		Specify true to include Field2 timecode values (VITC2), or false to exclude them. Defaults to true.
@note		Note that specifying an SDI output destination that's not connected to the framestore associated with the
AutoCirculate channel can result in the wrong timecode being transmitted from another channel's SDI output(s).
@return		True if successful;	 otherwise false.
```

<a id="sym-429567"></a>

## GetInputTimeCodes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8534 · prototype

```
bool GetInputTimeCodes(NTV2TimeCodeList & outValues) const
```

Комментарий исходника

```
@brief		Intended for capture, answers with the timecodes captured in my acTransferStatus member's acFrameStamp member.
@param[out] outValues	Receives the NTV2TimeCodeList that was transferred from the device.
(An NTV2TCIndex value can be used as in index in the list.)
@return		True if successful;	 otherwise false.
@note		To work right, CNTV2Card::AutoCirculateInitForInput must have been initialized with the AUTOCIRCULATE_WITH_RP188 option.
```

<a id="sym-429568"></a>

## GetInputTimeCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8546 · prototype

```
bool GetInputTimeCode(NTV2_RP188 & outTimeCode,const NTV2TCIndex inTCIndex=NTV2_TCINDEX_SDI1) const
```

Комментарий исходника

```
@brief		Intended for capture, answers with a specific timecode captured in my acTransferStatus member's
acFrameStamp member's acTimeCodes member.
@param[out] outTimeCode		Receives the requested timecode value.
@param[in]	inTCIndex		Specifies which NTV2TCIndex to use. Defaults to NTV2_TCINDEX_SDI1.
@note		Note that specifying an SDI input source that's not connected to the framestore associated with the
channel being AutoCirculated will likely result in a timecode that's not frame-accurate.
@note		To work right, CNTV2Card::AutoCirculateInitForInput must have been initialized with the AUTOCIRCULATE_WITH_RP188 option.
@return		True if successful;	 otherwise false.
```

<a id="sym-429569"></a>

## GetInputTimeCodes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8560 · prototype

```
bool GetInputTimeCodes(NTV2TimeCodes & outTimeCodes,const NTV2Channel inSDIInput=NTV2_CHANNEL1,const bool inValidOnly=true) const
```

Комментарий исходника

```
@brief		Retrieves the timecodes from the captured frame that are associated with the given SDI input.
@param[out] outTimeCodes	Receives the timecode values as a mapping of ::NTV2TCIndex values to ::NTV2_RP188 objects.
@param[in]	inSDIInput		Specifies the SDI input of interest as an ::NTV2Channel. Defaults to ::NTV2_CHANNEL1 (SDI In 1).
@param[in]	inValidOnly		Optionally specifies if only valid timecodes should be returned. Defaults to true.
Specify false to return all timecode values associated with the SDI input of interest,
even if they're not valid.
@note		Note that specifying an SDI input source that's not connected to the framestore associated with the
channel being AutoCirculated will likely result in a timecode that's not frame-accurate.
@note		To work right, CNTV2Card::AutoCirculateInitForInput must have been initialized with the AUTOCIRCULATE_WITH_RP188 option.
@return		True if successful;	 otherwise false.
```

<a id="sym-429570"></a>

## SetFrameUserCookie

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8577 · function

```
bool SetFrameUserCookie(const ULWord64 & inUserCookie)
```

AST · строки 8577–8577

```
8577 Записывает в acInUserCookie значение inUserCookie
8577 Возвращает true
```

<a id="sym-429571"></a>

## SetFrameBufferFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8586 · prototype

```
bool SetFrameBufferFormat(const NTV2FrameBufferFormat inNewFormat)
```

Комментарий исходника

```
@brief		Sets my acFrameBufferFormat value to the given new value (if valid and circulating with AUTOCIRCULATE_WITH_FBFCHANGE option).
@param[in]	inNewFormat		Specifies the new frame buffer format value to change to. Must be a valid format for the device.
@return		True if successful;	 otherwise false.
@note		This function call is ignored if CNTV2Card::AutoCirculateInitForInput or CNTV2Card::AutoCirculateInitForOutput were
called without the AUTOCIRCULATE_WITH_FBFCHANGE option set.
```

<a id="sym-429572"></a>

## EnableQuarterSizeExpandMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8591 · function

```
void EnableQuarterSizeExpandMode(void)
```

Выполняет присваивание acVideoQuarterSizeExpand из NTV2_QuarterSizeExpandOn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8591–8591

```
8591 Записывает в acVideoQuarterSizeExpand значение NTV2_QuarterSizeExpandOn
```

<a id="sym-429573"></a>

## DisableQuarterSizeExpandMode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8596 · function

```
void DisableQuarterSizeExpandMode(void)
```

Выполняет присваивание acVideoQuarterSizeExpand из NTV2_QuarterSizeExpandOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8596–8596

```
8596 Записывает в acVideoQuarterSizeExpand значение NTV2_QuarterSizeExpandOff
```

<a id="sym-429574"></a>

## IsQuarterSizeExpandModeEnabled

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8601 · function

```
bool IsQuarterSizeExpandModeEnabled(void) const
```

Результат определяет оператор == для левого операнда acVideoQuarterSizeExpand и правого операнда NTV2_QuarterSizeExpandOn.

AST · строки 8601–8601

```
8601 Возвращает acVideoQuarterSizeExpand == NTV2_QuarterSizeExpandOn
```

<a id="sym-429575"></a>

## GetTransferStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8607 · function

```
const AUTOCIRCULATE_TRANSFER_STATUS & GetTransferStatus(void) const
```

Границы Ctags · строки 8607–8607

```
8607 Возвращает acTransferStatus
```

<a id="sym-429576"></a>

## GetFrameInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8613 · function

```
const FRAME_STAMP & GetFrameInfo(void) const
```

Границы Ctags · строки 8613–8613

```
8613 Возвращает acTransferStatus.acFrameStamp
```

<a id="sym-429577"></a>

## GetCapturedAudioByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8619 · function

```
ULWord GetCapturedAudioByteCount(void) const
```

Возвращает результат acTransferStatus.GetCapturedAudioByteCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8619–8619

```
8619 Возвращает acTransferStatus.GetCapturedAudioByteCount()
```

<a id="sym-429578"></a>

## NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8621 · function

```
NTV2_DEPRECATED_f(ULWord GetAudioByteCount (void)const)
```

AST · строки 8621–8621

```
8621 Возвращает GetCapturedAudioByteCount ()
```

<a id="sym-429579"></a>

## GetCapturedAncByteCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8629 · function

```
ULWord GetCapturedAncByteCount(const bool inField2=false) const
```

Возвращает результат acTransferStatus.GetCapturedAncByteCount с аргументами inField2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8629–8629

```
8629 Возвращает acTransferStatus.GetCapturedAncByteCount(inField2)
```

<a id="sym-429580"></a>

## NTV2_SHOULD_BE_DEPRECATED

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8630 · function

```
NTV2_SHOULD_BE_DEPRECATED(ULWord GetAncByteCount (const bool inField2=false)const)
```

Возвращает результат GetCapturedAncByteCount с аргументами inField2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8630–8630

```
8630 Возвращает GetCapturedAncByteCount(inField2)
```

<a id="sym-429581"></a>

## GetFrameBufferFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8635 · function

```
NTV2FrameBufferFormat GetFrameBufferFormat(void) const
```

AST · строки 8635–8635

```
8635 Возвращает acFrameBufferFormat
```

<a id="sym-429582"></a>

## GetTransferFrameNumber

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8640 · function

```
LWord GetTransferFrameNumber(void) const
```

Возвращает результат acTransferStatus.GetTransferFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8640–8640

```
8640 Возвращает acTransferStatus.GetTransferFrame()
```

<a id="sym-429583"></a>

## EnableSegmentedDMAs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8660 · prototype

```
bool EnableSegmentedDMAs(const ULWord inNumSegments,const ULWord inNumActiveBytesPerLine,const ULWord inHostBytesPerLine,const ULWord inDeviceBytesPerLine)
```

Комментарий исходника

```
@brief		Enables segmented DMAs given a segment count, a host pitch, and device pitch value.
@param[in]	inNumSegments				Specifies the number of segments (lines) to DMA. If zero or 1, this actually disables segmented DMAs,
and the remaining parameters are ignored.
@param[in]	inNumActiveBytesPerLine		Specifies the number of active bytes in a line of video.
@param[in]	inHostBytesPerLine			Specifies the offset, in bytes, between two adjacent segments on the host.
@param[in]	inDeviceBytesPerLine		Specifies the offset, in bytes, between two adjacent segments on the device.
@return		True if successful;	 otherwise false.
@note		IMPORTANT:	For segmented DMAs, the AUTOCIRCULATE_TRANSFER::acVideoBuffer.fByteCount field holds the segment byte count (i.e.,
the number of bytes to transfer per segment.
@todo		Add a new \c inNumBytesPerSegment parameter to eliminate the necessity of setting AUTOCIRCULATE_TRANSFER::acVideoBuffer.fByteCount
to store the bytes-per-segment value.
```

<a id="sym-429584"></a>

## DisableSegmentedDMAs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8666 · prototype

```
bool DisableSegmentedDMAs(void)
```

Комментарий исходника

```
@brief		Disables segmented DMAs, performing a Reset on my acInSegmentedDMAInfo.
@return		True if successful;	 otherwise false.
```

<a id="sym-429585"></a>

## SegmentedDMAsEnabled

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8671 · prototype

```
bool SegmentedDMAsEnabled(void) const
```

Комментарий исходника

```
@return		True if segmented DMAs are currently enabled;  otherwise false.
```

<a id="sym-429586"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8677 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 8677–8677

```
8677 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429587"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8680 · prototype

```
NTV2_RPC_CODEC_DECLS NTV2_IS_STRUCT_VALID_IMPL(acHeader,acTrailer)
```

[Разбор связанной реализации](symbols-0430.md#sym-429546)

<a id="sym-429588"></a>

## NTV2DebugLogging

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8703 · prototype

```
NTV2DebugLogging(const bool inEnable=false)
```

Комментарий исходника

```
@brief	Constructs an NTV2DebugLogging struct.
@param[in]	inEnable			False to disable (the default), or True to enable.
```

<a id="sym-429589"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8710 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me to the given output stream.
@param	inOutStream		Specifies the output stream to use.
@return A reference to the output stream.
```

<a id="sym-429590"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8712 · prototype

```
NTV2_IS_STRUCT_VALID_IMPL(mHeader,mTrailer)
```

[Одноимённые определения макроса](macros.md#macro-1588)

<a id="sym-429591"></a>

## NTV2BufferLock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8739 · prototype

```
NTV2BufferLock()
```

Комментарий исходника

```
@{
```

<a id="sym-429592"></a>

## ~NTV2BufferLock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8740 · function

```
~NTV2BufferLock()
```

AST · строки 8740–8740

```
8740 Пустое тело функции.
```

<a id="sym-429593"></a>

## NTV2BufferLock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8747 · prototype

```
NTV2BufferLock(const NTV2Buffer & inBuffer,const ULWord inFlags)
```

Комментарий исходника

```
@brief	Constructs an NTV2BufferLock object to use in a CNTV2Card::DMABufferLock call.
@param	inBuffer		Specifies the memory to be locked for DMA operations.
@param	inFlags			Specifies action flags (e.g. ::DMABUFFERLOCK_LOCK, etc.).
```

<a id="sym-429594"></a>

## NTV2BufferLock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8755 · prototype

```
NTV2BufferLock(const ULWord * pInBuffer,const ULWord inByteCount,const ULWord inFlags)
```

Комментарий исходника

```
@brief	Constructs an NTV2BufferLock object to use in a CNTV2Card::DMABufferLock call.
@param	pInBuffer		Specifies a pointer to the host buffer. This buffer will be locked for DMA operations.
@param	inByteCount		Specifies a the length of the buffer to lock in bytes.
@param	inFlags			Specifies action flags (lock, unlock, etc)
```

<a id="sym-429595"></a>

## NTV2BufferLock

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8762 · prototype

```
NTV2BufferLock(const ULWord64 inMaxLockSize,const ULWord inFlags)
```

Комментарий исходника

```
@brief	Constructs an NTV2BufferLock object to use in a CNTV2Card::DMABufferLock call.
@param	inMaxLockSize	Specifies the maximum lock size in bytes
@param	inFlags			Specifies action flags (lock, unlock, etc)
```

<a id="sym-429596"></a>

## SetBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8774 · prototype

```
bool SetBuffer(const NTV2Buffer & inBuffer)
```

Комментарий исходника

```
@brief	Sets the buffer to lock for use in a subsequent call to CNTV2Card::DMABufferLock.
@param	inBuffer		Specifies the memory to be locked for DMA operations.
@return True if successful;	 otherwise false.
```

<a id="sym-429597"></a>

## SetBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8782 · function

```
bool SetBuffer(const ULWord * pInBuffer,const ULWord inByteCount)
```

AST · строки 8782–8785

```
8784 Возвращает SetBuffer(NTV2Buffer(pInBuffer, inByteCount))
```

<a id="sym-429598"></a>

## SetFlags

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8791 · function

```
void SetFlags(const ULWord inFlags)
```

AST · строки 8791–8791

```
8791 Операция — NTV2_ASSERT_STRUCT_VALID
8791 Записывает в mFlags значение inFlags
```

<a id="sym-429599"></a>

## SetMaxLockSize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8797 · function

```
void SetMaxLockSize(const ULWord64 inNumBytes)
```

AST · строки 8797–8797

```
8797 Операция — NTV2_ASSERT_STRUCT_VALID
8797 Записывает в mMaxLockSize значение inNumBytes
```

<a id="sym-429600"></a>

## Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8803 · function

```
void Clear(void)
```

AST · строки 8803–8808

```
8805 Вызывает SetBuffer(NTV2Buffer())
8806 Вызывает SetFlags(0)
8807 Вызывает SetMaxLockSize(0)
```

<a id="sym-429601"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8816 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me to the given output stream.
@param	inOutStream		Specifies the output stream to use.
@return A reference to the output stream.
```

<a id="sym-429602"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8818 · prototype

```
NTV2_IS_STRUCT_VALID_IMPL(mHeader,mTrailer)
```

[Одноимённые определения макроса](macros.md#macro-1588)

<a id="sym-429603"></a>

## NTV2Bitstream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8843 · prototype

```
NTV2Bitstream()
```

Комментарий исходника

```
@{
```

<a id="sym-429604"></a>

## ~NTV2Bitstream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8844 · function

```
~NTV2Bitstream()
```

AST · строки 8844–8844

```
8844 Пустое тело функции.
```

<a id="sym-429605"></a>

## NTV2Bitstream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8851 · prototype

```
NTV2Bitstream(const NTV2Buffer & inBuffer,const ULWord inFlags)
```

Комментарий исходника

```
@brief	Constructs an NTV2Bitstream object to use in a CNTV2Card::LoadBitstream call.
@param	inBuffer		Specifies the memory containing the bitstream to load.
@param	inFlags			Specifies action flags (fragment swap, etc.).
```

<a id="sym-429606"></a>

## NTV2Bitstream

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8859 · prototype

```
NTV2Bitstream(const ULWord * pInBuffer,const ULWord inByteCount,const ULWord inFlags)
```

Комментарий исходника

```
@brief	Constructs an NTV2Bitstream object to use in a CNTV2Card::LoadBitstream call.
@param	pInBuffer		Specifies a pointer to the host buffer containing the bitstream to load.
@param	inByteCount		Specifies a the length of the bitstream in bytes.
@param	inFlags			Specifies action flags (fragment, swap, etc)
```

<a id="sym-429607"></a>

## SetBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8871 · prototype

```
bool SetBuffer(const NTV2Buffer & inBuffer)
```

Комментарий исходника

```
@brief	Sets the buffer to lock for use in a subsequent call to CNTV2Card::LoadBitstream.
@param	inBuffer		Specifies the memory containing the bitstream to load.
@return True if successful;	 otherwise false.
```

<a id="sym-429608"></a>

## SetBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8879 · function

```
bool SetBuffer(const ULWord * pInBuffer,const ULWord inByteCount)
```

AST · строки 8879–8879

```
8879 Возвращает SetBuffer(NTV2Buffer(pInBuffer, inByteCount))
```

<a id="sym-429609"></a>

## SetFlags

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8885 · function

```
void SetFlags(const ULWord inFlags)
```

AST · строки 8885–8885

```
8885 Операция — NTV2_ASSERT_STRUCT_VALID
8885 Записывает в mFlags значение inFlags
```

<a id="sym-429610"></a>

## Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8890 · function

```
void Clear(void)
```

AST · строки 8890–8890

```
8890 Вызывает SetBuffer(NTV2Buffer())
```

<a id="sym-429611"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8898 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Комментарий исходника

```
@brief	Prints a human-readable representation of me to the given output stream.
@param	inOutStream		Specifies the output stream to use.
@return A reference to the output stream.
```

<a id="sym-429612"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8903 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 8903–8903

```
8903 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429613"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8906 · prototype

```
NTV2_RPC_CODEC_DECLS NTV2_IS_STRUCT_VALID_IMPL(mHeader,mTrailer)
```

[Одноимённые определения макроса](macros.md#macro-1588)

<a id="sym-429614"></a>

## NTV2StreamChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8974 · prototype

```
NTV2StreamChannel()
```

Комментарий исходника

```
@{
```

<a id="sym-429615"></a>

## ~NTV2StreamChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8975 · function

```
~NTV2StreamChannel()
```

AST · строки 8975–8975

```
8975 Пустое тело функции.
```

<a id="sym-429616"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8978 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 8978–8978

```
8978 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429617"></a>

## GetQueueDepth

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8984 · function

```
ULWord GetQueueDepth(void)
```

AST · строки 8984–8984

```
8984 Возвращает (ULWord)(mQueueCount - mReleaseCount)
```

<a id="sym-429618"></a>

## IsIdle

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8990 · function

```
bool IsIdle(void)
```

AST · строки 8990–8990

```
8990 Возвращает ((mStreamState & NTV2_STREAM_CHANNEL_STATE_IDLE) != 0)
```

<a id="sym-429619"></a>

## IsActive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 8996 · function

```
bool IsActive(void)
```

AST · строки 8996–8996

```
8996 Возвращает ((mStreamState & NTV2_STREAM_CHANNEL_STATE_ACTIVE) != 0)
```

<a id="sym-429620"></a>

## HasError

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9002 · function

```
bool HasError(void)
```

AST · строки 9002–9002

```
9002 Возвращает ((mStreamState & NTV2_STREAM_CHANNEL_STATE_ERROR) != 0)
```

<a id="sym-429621"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9004 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429622"></a>

## NTV2_IS_STRUCT_VALID_IMPL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9006 · prototype

```
NTV2_IS_STRUCT_VALID_IMPL(mHeader,mTrailer)
```

[Одноимённые определения макроса](macros.md#macro-1588)

<a id="sym-429623"></a>

## NTV2StreamBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9036 · prototype

```
NTV2StreamBuffer()
```

Комментарий исходника

```
@{
```

<a id="sym-429624"></a>

## ~NTV2StreamBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9037 · function

```
~NTV2StreamBuffer()
```

AST · строки 9037–9037

```
9037 Пустое тело функции.
```

<a id="sym-429625"></a>

## operator NTV2_HEADER*

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9040 · function

```
operator NTV2_HEADER*()
```

Границы Ctags · строки 9040–9040

```
9040 Возвращает reinterpret_cast<NTV2_HEADER*>(this)
```

<a id="sym-429626"></a>

## Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9042 · prototype

```
std::ostream & Print(std::ostream & inOutStream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429627"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9081 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const UWordSequence & inData)
```

Комментарий исходника

```
@brief		Prints the given ::UWordSequence contents into the given output stream.
@param		inOutStream		The stream into which the given ::UWordSequence will be printed.
@param[in]	inData			Specifies the ::UWordSequence to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429628"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9089 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const ULWordSequence & inData)
```

Комментарий исходника

```
@brief		Prints the given ::ULWordSequence contents into the given output stream.
@param		inOutStream		The stream into which the given ::ULWordSequence will be printed.
@param[in]	inData			Specifies the ::ULWordSequence to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429629"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9097 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const ULWord64Sequence & inData)
```

Комментарий исходника

```
@brief		Prints the given ::ULWord64Sequence contents into the given output stream.
@param		inOutStream		The stream into which the given ::ULWord64Sequence will be printed.
@param[in]	inData			Specifies the ::ULWord64Sequence to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429630"></a>

## NTV2AutoCirculateStateToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9103 · prototype

```
AJAExport std::string NTV2AutoCirculateStateToString(const NTV2AutoCirculateState inState)
```

Комментарий исходника

```
@return		A string that contains the human-readable representation of the given ::NTV2AutoCirculateState value.
@param[in]	inState		Specifies the ::NTV2AutoCirculateState of interest.
```

<a id="sym-429631"></a>

## NTV2DeviceGetSupportedVideoFormats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9113 · prototype

```
AJAExport bool NTV2DeviceGetSupportedVideoFormats(const NTV2DeviceID inDeviceID,NTV2VideoFormatSet & outFormats)
```

Комментарий исходника

```
@brief	Returns a set of distinct ::NTV2VideoFormat values supported on the given device.
@param[in]	inDeviceID	Specifies the ::NTV2DeviceID of the device of interest.
Specify DEVICE_ID_INVALID to return ALL known video formats.
@param[out] outFormats	Receives the set of requested distinct ::NTV2VideoFormat values.
@return		True if successful;	 otherwise false.
@todo	This needs to be moved to a C++ compatible "device features" module.
```

<a id="sym-429632"></a>

## operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9121 · prototype

```
AJAExport NTV2VideoFormatSet & operator +=(NTV2VideoFormatSet & inOutSet,const NTV2VideoFormatSet inSet)
```

Комментарий исходника

```
@brief		Appends the given ::NTV2VideoFormatSet contents into the given set.
@param		inOutSet	The set to which the other set will be appended.
@param[in]	inSet		Specifies the set whose contents will be appended.
@return		A reference to the modified set.
```

<a id="sym-429633"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9129 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOStream,const NTV2VideoFormatSet & inFormats)
```

Комментарий исходника

```
@brief		Prints the given ::NTV2VideoFormatSet contents into the given output stream.
@param		inOStream	The stream into which the human-readable list will be written.
@param[in]	inFormats	Specifies the set of video formats to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429634"></a>

## NTV2DeviceGetSupportedPixelFormats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9138 · prototype

```
AJAExport bool NTV2DeviceGetSupportedPixelFormats(const NTV2DeviceID inDeviceID,NTV2PixelFormats & outFormats)
```

Комментарий исходника

```
@brief		Returns a set of distinct ::NTV2FrameBufferFormat values supported on the given device.
@param[in]	inDeviceID	Specifies the ::NTV2DeviceID of the device of interest.
@param[out] outFormats	Receives the set of distinct ::NTV2FrameBufferFormat values supported by the device.
@return		True if successful;	 otherwise false.
@todo		This needs to be moved to a C++ compatible "device features" module.
```

<a id="sym-429635"></a>

## NTV2GetSupportedPixelFormats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9145 · prototype

```
AJAExport bool NTV2GetSupportedPixelFormats(NTV2PixelFormats & outFormats)
```

Комментарий исходника

```
@brief		Returns a set of all ::NTV2PixelFormat values supported (used) by any/all supported NTV2 devices.
@param[out] outFormats	Receives the set of NTV2PixelFormats supported by any/all NTV2 devices.
@return		True if successful;	 otherwise false.
```

<a id="sym-429636"></a>

## NTV2GetUnsupportedPixelFormats

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9152 · prototype

```
AJAExport bool NTV2GetUnsupportedPixelFormats(NTV2PixelFormats & outFormats)
```

Комментарий исходника

```
@brief		Returns a set of ::NTV2PixelFormat values not suported by any NTV2 device.
@param[out] outFormats	Receives the set of NTV2PixelFormats not supported by any NTV2 device.
@return		True if successful;	 otherwise false.
```

<a id="sym-429637"></a>

## NTV2GetSupportedStandards

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9159 · prototype

```
AJAExport bool NTV2GetSupportedStandards(NTV2StandardSet & outStandards)
```

Комментарий исходника

```
@brief		Returns a set of all ::NTV2Standard values supported (used) by any/all supported NTV2 devices.
@param[out] outStandards	Receives the set of NTV2Standards supported by any/all NTV2 devices.
@return		True if successful;	 otherwise false.
```

<a id="sym-429638"></a>

## NTV2GetUnsupportedStandards

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9166 · prototype

```
AJAExport bool NTV2GetUnsupportedStandards(NTV2StandardSet & outStandards)
```

Комментарий исходника

```
@brief		Returns a set of ::NTV2Standard values not suported by any NTV2 device.
@param[out] outStandards	Receives the set of NTV2Standards not supported by any NTV2 device.
@return		True if successful;	 otherwise false.
```

<a id="sym-429639"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9174 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOStream,const NTV2PixelFormats & inFormats)
```

Комментарий исходника

```
@brief		Prints the given ::NTV2FrameBufferFormatSet contents into the given output stream.
@param		inOStream	The stream into which the human-readable list will be written.
@param[in]	inFormats	Specifies the set of pixel formats to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429640"></a>

## operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9182 · prototype

```
AJAExport NTV2PixelFormats & operator +=(NTV2PixelFormats & inOutSet,const NTV2PixelFormats inSet)
```

Комментарий исходника

```
@brief		Appends the given ::NTV2FrameBufferFormatSet contents into the given set.
@param		inOutSet	The set to which the other set will be appended.
@param[in]	inSet		Specifies the set whose contents will be appended.
@return		A reference to the modified set.
```

<a id="sym-429641"></a>

## NTV2DeviceGetSupportedStandards

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9191 · prototype

```
AJAExport bool NTV2DeviceGetSupportedStandards(const NTV2DeviceID inDeviceID,NTV2StandardSet & outStandards)
```

Комментарий исходника

```
@brief	Returns a set of distinct ::NTV2Standard values supported on the given device.
@param[in]	inDeviceID		Specifies the ::NTV2DeviceID of the device of interest.
@param[out] outStandards	Receives the set of distinct ::NTV2Standard values supported by the device.
@return		True if successful;	 otherwise false.
@todo	This needs to be moved to a C++ compatible "device features" module.
```

<a id="sym-429642"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9199 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOStream,const NTV2StandardSet & inStandards)
```

Комментарий исходника

```
@brief		Prints the given ::NTV2StandardSet contents into the given output stream.
@param		inOStream		The stream into which the human-readable list will be written.
@param[in]	inStandards		Specifies the set of ::NTV2Standard values to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429643"></a>

## operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9207 · prototype

```
AJAExport NTV2StandardSet & operator +=(NTV2StandardSet & inOutSet,const NTV2StandardSet inSet)
```

Комментарий исходника

```
@brief		Appends the given ::NTV2StandardSet contents into the given set.
@param		inOutSet	The set to which the other set will be appended.
@param[in]	inSet		Specifies the set whose contents will be appended.
@return		A reference to the modified set.
```

<a id="sym-429644"></a>

## NTV2DeviceGetSupportedGeometries

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9216 · prototype

```
AJAExport bool NTV2DeviceGetSupportedGeometries(const NTV2DeviceID inDeviceID,NTV2GeometrySet & outGeometries)
```

Комментарий исходника

```
@brief		Returns a set of distinct ::NTV2FrameGeometry values supported on the given device.
@param[in]	inDeviceID		Specifies the ::NTV2DeviceID of the device of interest.
@param[out] outGeometries	Receives the set of distinct ::NTV2FrameGeometry values supported by the device.
@return		True if successful;	 otherwise false.
@todo		Needs to be moved to a C++ compatible "device features" module.
```

<a id="sym-429645"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9224 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOStream,const NTV2GeometrySet & inGeometries)
```

Комментарий исходника

```
@brief		Prints the given ::NTV2GeometrySet contents into the given output stream.
@param		inOStream		The stream into which the human-readable list will be written.
@param[in]	inGeometries	Specifies the set of ::NTV2FrameGeometry values to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429646"></a>

## operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9232 · prototype

```
AJAExport NTV2GeometrySet & operator +=(NTV2GeometrySet & inOutSet,const NTV2GeometrySet inSet)
```

Комментарий исходника

```
@brief		Appends the given ::NTV2GeometrySet contents into the given set.
@param		inOutSet	The set to which the other set will be appended.
@param[in]	inSet		Specifies the set whose contents will be appended.
@return		A reference to the modified set.
```

<a id="sym-429647"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9240 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOStream,const NTV2InputSourceSet & inSet)
```

Комментарий исходника

```
@brief		Prints the given ::NTV2InputSourceSet contents into the given output stream.
@param		inOStream	The stream into which the human-readable list will be written.
@param[in]	inSet		Specifies the set to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429648"></a>

## operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9248 · prototype

```
AJAExport NTV2InputSourceSet & operator +=(NTV2InputSourceSet & inOutSet,const NTV2InputSourceSet & inSet)
```

Комментарий исходника

```
@brief		Appends the given ::NTV2InputSourceSet's contents into the given set.
@param		inOutSet	The set to which the other set will be appended.
@param[in]	inSet		Specifies the set whose contents will be appended.
@return		A reference to the modified set.
```

<a id="sym-429649"></a>

## NTV2DeviceGetSupportedInputSources

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9259 · prototype

```
AJAExport bool NTV2DeviceGetSupportedInputSources(const NTV2DeviceID inDeviceID,NTV2InputSourceSet & outInputSources,const NTV2IOKinds inKinds=NTV2_IOKINDS_ALL)
```

Комментарий исходника

```
@brief		Returns a set of distinct ::NTV2InputSource values supported on the given device.
@param[in]	inDeviceID		Specifies the ::NTV2DeviceID of the device of interest.
Specify ::DEVICE_ID_INVALID to disable the "is supported" check.
@param[out] outInputSources	Receives the set of distinct ::NTV2InputSource values supported by the device.
@param[in]	inKinds			Specifies the kinds of inputs of interest.  Defaults to ALL.
@return		True if successful;	 otherwise false.
@todo		Needs to be moved to a C++ compatible "device features" module.
```

<a id="sym-429650"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9267 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOStream,const NTV2OutputDestinations & inSet)
```

Комментарий исходника

```
@brief		Prints the given ::NTV2OutputDestinations' contents into the given output stream.
@param		inOStream	The stream into which the human-readable list will be written.
@param[in]	inSet		Specifies the set to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429651"></a>

## operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9275 · prototype

```
AJAExport NTV2OutputDestinations & operator +=(NTV2OutputDestinations & inOutSet,const NTV2OutputDestinations & inSet)
```

Комментарий исходника

```
@brief		Appends the given ::NTV2OutputDestinations' contents into the given set.
@param		inOutSet	The set to which the other set will be appended.
@param[in]	inSet		Specifies the set whose contents will be appended.
@return		A reference to the modified set.
```

<a id="sym-429652"></a>

## NTV2DeviceGetSupportedOutputDests

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9286 · prototype

```
AJAExport bool NTV2DeviceGetSupportedOutputDests(const NTV2DeviceID inDeviceID,NTV2OutputDestinations & outOutputDests,const NTV2IOKinds inKinds=NTV2_IOKINDS_ALL)
```

Комментарий исходника

```
@brief		Returns a set of distinct ::NTV2OutputDest values supported on the given device.
@param[in]	inDeviceID			Specifies the ::NTV2DeviceID of the device of interest.
Specify ::DEVICE_ID_INVALID to disable the "is supported" check.
@param[out] outOutputDests		Receives the set of distinct ::NTV2OutputDest values supported by the device.
@param[in]	inKinds				Specifies the kinds of outputs of interest.  Defaults to ALL.
@return		True if successful;	 otherwise false.
@todo		Needs to be moved to a C++ compatible "device features" module.
```

<a id="sym-429653"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9294 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOStream,const NTV2FrameRateSet & inSet)
```

Комментарий исходника

```
@brief		Prints the given ::NTV2FrameRateSet into the given output stream.
@param		inOStream	The stream into which the human-readable list will be written.
@param[in]	inSet		Specifies the set to be streamed.
@return		The "inOStream" that was specified.
```

<a id="sym-429654"></a>

## operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9302 · prototype

```
AJAExport NTV2FrameRateSet & operator +=(NTV2FrameRateSet & inOutSet,const NTV2FrameRateSet & inSet)
```

Комментарий исходника

```
@brief		Appends the given ::NTV2FrameRateSet into the given set.
@param		inOutSet	The set to which the other set will be appended.
@param[in]	inSet		Specifies the set whose contents will be appended.
@return		A reference to the modified set.
```

<a id="sym-429655"></a>

## NTV2DeviceGetSupportedFrameRates

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9312 · prototype

```
AJAExport bool NTV2DeviceGetSupportedFrameRates(const NTV2DeviceID inDeviceID,NTV2FrameRateSet & outRates)
```

Комментарий исходника

```
@brief		Returns a set of distinct ::NTV2FrameRate values supported on the given device.
@param[in]	inDeviceID			Specifies the ::NTV2DeviceID of the device of interest.
Specify ::DEVICE_ID_INVALID to disable the "is supported" check.
@param[out] outRates			Receives the requested ::NTV2FrameRateSet.
@return		True if successful;	 otherwise false.
@todo		Needs to be moved to a C++ compatible "device features" module.
```

<a id="sym-429656"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9321 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2_HEADER & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2_HEADER to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2_HEADER to be streamed.
@return The ostream being used.
```

<a id="sym-429657"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9329 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2_TRAILER & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2_TRAILER to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2_TRAILER to be streamed.
@return The ostream being used.
```

<a id="sym-429658"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9337 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2Buffer & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2Buffer to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2Buffer to be streamed.
@return The ostream being used.
```

<a id="sym-429659"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9345 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2_RP188 & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2_RP188 struct to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2_RP188 struct to be streamed.
@return The ostream being used.
```

<a id="sym-429660"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9353 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2TimeCodeList & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2TimeCodeList to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2TimeCodeList to be streamed.
@return The ostream being used.
```

<a id="sym-429661"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9361 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2TimeCodes & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2TimeCodes map to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2TimeCodes map to be streamed.
@return The ostream being used.
```

<a id="sym-429662"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9369 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2TCIndexes & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2TCIndexes to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2TCIndexes set to be streamed.
@return The ostream being used.
```

<a id="sym-429663"></a>

## operator +=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9377 · prototype

```
AJAExport NTV2TCIndexes & operator +=(NTV2TCIndexes & inOutSet,const NTV2TCIndexes & inSet)
```

Комментарий исходника

```
@brief		Appends the given ::NTV2TCIndexes contents into the given set.
@param		inOutSet	The set to which the other set will be appended.
@param[in]	inSet		Specifies the set whose contents will be appended.
@return		A reference to the modified set.
```

<a id="sym-429664"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9385 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const FRAME_STAMP & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::FRAME_STAMP to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::FRAME_STAMP to be streamed.
@return The ostream being used.
```

<a id="sym-429665"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9393 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const AUTOCIRCULATE_STATUS & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::AUTOCIRCULATE_STATUS to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::AUTOCIRCULATE_STATUS to be streamed.
@return The ostream being used.
```

<a id="sym-429666"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9401 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2SegmentedDMAInfo & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2SegmentedDMAInfo to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2SegmentedDMAInfo to be streamed.
@return The ostream being used.
```

<a id="sym-429667"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9409 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const AUTOCIRCULATE_TRANSFER & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::AUTOCIRCULATE_TRANSFER to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::AUTOCIRCULATE_TRANSFER to be streamed.
@return The ostream being used.
```

<a id="sym-429668"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9417 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const FRAME_STAMP & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::FRAME_STAMP to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::FRAME_STAMP to be streamed.
@return The ostream being used.
```

<a id="sym-429669"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9425 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const AUTOCIRCULATE_TRANSFER_STATUS & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::AUTOCIRCULATE_TRANSFER_STATUS to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::AUTOCIRCULATE_TRANSFER_STATUS to be streamed.
@return The ostream being used.
```

<a id="sym-429670"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9433 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2RegisterNumberSet & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2RegisterNumberSet to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2RegisterNumberSet to be streamed.
@return The ostream being used.
```

<a id="sym-429671"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9441 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2RegisterValueMap & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2RegisterValueMap to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2RegisterValueMap to be streamed.
@return The ostream being used.
```

<a id="sym-429672"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9449 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const AutoCircVidProcInfo & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::AutoCircVidProcInfo to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::AutoCircVidProcInfo to be streamed.
@return The ostream being used.
```

<a id="sym-429673"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9457 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2ColorCorrectionData & inObj)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2ColorCorrectionData to the specified ostream in a human-readable format.
@param		inOutStream		Specifies the ostream to use.
@param[in]	inObj			Specifies the ::NTV2ColorCorrectionData to be streamed.
@return The ostream being used.
```

<a id="sym-429674"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9465 · function

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2GetRegisters & inObj)
```

Границы Ctags · строки 9465–9465

```
9465 Возвращает inObj.Print (inOutStream)
```

<a id="sym-429675"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9473 · function

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2SetRegisters & inObj)
```

Границы Ctags · строки 9473–9473

```
9473 Возвращает inObj.Print (inOutStream)
```

<a id="sym-429676"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9481 · function

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2BankSelGetSetRegs & inObj)
```

Границы Ctags · строки 9481–9481

```
9481 Возвращает inObj.Print (inOutStream)
```

<a id="sym-429677"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9489 · function

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2SDIInStatistics & inObj)
```

Границы Ctags · строки 9489–9489

```
9489 Возвращает inObj.Print (inOutStream)
```

<a id="sym-429678"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9497 · function

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2SDIInputStatus & inObj)
```

Границы Ctags · строки 9497–9497

```
9497 Возвращает inObj.Print (inOutStream)
```

<a id="sym-429679"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9505 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStrm,const NTV2SegmentedXferInfo & inXferInfo)
```

Комментарий исходника

```
@brief	Streams the given ::NTV2SegmentedXferInfo to the specified ostream in a human-readable format.
@param		inOutStrm		Specifies the ostream to use.
@param[in]	inXferInfo		Specifies the ::NTV2SegmentedXferInfo to be streamed.
@return The ostream being used.
```

<a id="sym-429680"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9513 · function

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2DebugLogging & inObj)
```

Границы Ctags · строки 9513–9513

```
9513 Возвращает inObj.Print (inOutStream)
```

<a id="sym-429681"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2publicinterface.h, строка 9521 · function

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2BufferLock & inObj)
```

Границы Ctags · строки 9521–9521

```
9521 Возвращает inObj.Print (inOutStream)
```

<a id="sym-429682"></a>

## CNTV2RegisterExpert::GetDisplayName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 94 · prototype

```
std::string CNTV2RegisterExpert::GetDisplayName(const uint32_t inRegNum)
```

Комментарий исходника

```
@param[in]	inRegNum	Specifies the register number.
@return		A string that contains the name of the register (or empty if unknown).
```

<a id="sym-429683"></a>

## CNTV2RegisterExpert::GetDisplayValue

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 103 · prototype

```
std::string CNTV2RegisterExpert::GetDisplayValue(const uint32_t inRegNum,const uint32_t inRegValue,const NTV2DeviceID inDeviceID=DEVICE_ID_NOTFOUND)
```

Комментарий исходника

```
@param[in]	inRegNum	Specifies the register number.
@param[in]	inRegValue	Specifies the 32-bit register value.
@param[in]	inDeviceID	Optionally specifies an NTV2DeviceID. Defaults to DEVICE_ID_NOTFOUND.
@return		A string that contains the human-readable rendering of the value of the given register
(or empty if unknown).
```

<a id="sym-429684"></a>

## CNTV2RegisterExpert::IsRegisterInClass

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 110 · prototype

```
bool CNTV2RegisterExpert::IsRegisterInClass(const uint32_t inRegNum,const std::string & inClassName)
```

Комментарий исходника

```
@param[in]	inRegNum	Specifies the register number.
@param[in]	inClassName Specifies the class name.
@return		True if the register is a member of the class;	otherwise false.
```

<a id="sym-429685"></a>

## CNTV2RegisterExpert::IsReadOnly

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 116 · function

```
bool CNTV2RegisterExpert::IsReadOnly(const uint32_t inRegNum)
```

AST · строки 116–116

```
116 Возвращает IsRegisterInClass (inRegNum, kRegClass_ReadOnly)
```

<a id="sym-429686"></a>

## CNTV2RegisterExpert::IsWriteOnly

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 122 · function

```
bool CNTV2RegisterExpert::IsWriteOnly(const uint32_t inRegNum)
```

AST · строки 122–122

```
122 Возвращает IsRegisterInClass (inRegNum, kRegClass_WriteOnly)
```

<a id="sym-429687"></a>

## CNTV2RegisterExpert::GetAllRegisterClasses

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 127 · prototype

```
NTV2StringSet CNTV2RegisterExpert::GetAllRegisterClasses(void)
```

Комментарий исходника

```
@return		A set of strings containing the names of all known register classes.
```

<a id="sym-429688"></a>

## CNTV2RegisterExpert::GetRegisterClasses

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 132 · prototype

```
NTV2StringSet CNTV2RegisterExpert::GetRegisterClasses(const uint32_t inRegNum,const bool inRemovePrefix=false)
```

Комментарий исходника

```
@return		A set of strings containing the names of all register classes the given register belongs to.
```

<a id="sym-429689"></a>

## CNTV2RegisterExpert::GetRegistersForClass

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 138 · prototype

```
NTV2RegNumSet CNTV2RegisterExpert::GetRegistersForClass(const std::string & inClassName)
```

Комментарий исходника

```
@param[in]	inClassName Specifies the register class.
@return		A set of register numbers that belong to the specified class. Will be empty if none found.
```

<a id="sym-429690"></a>

## CNTV2RegisterExpert::GetRegistersForChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 145 · prototype

```
NTV2RegNumSet CNTV2RegisterExpert::GetRegistersForChannel(const NTV2Channel inChannel)
```

Комментарий исходника

```
@param[in]	inChannel	Specifies a valid NTV2Channel.
@return		A set of register numbers that are associated with the given NTV2Channel (class kRegClass_ChannelN).
Will be empty if an invalid NTV2Channel is specified.
```

<a id="sym-429691"></a>

## CNTV2RegisterExpert::GetRegistersForDevice

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 155 · prototype

```
NTV2RegNumSet CNTV2RegisterExpert::GetRegistersForDevice(const NTV2DeviceID inDeviceID,const int inOtherRegsToInclude=kIncludeOtherRegs_None)
```

Комментарий исходника

```
@param[in]	inDeviceID				Specifies a valid NTV2DeviceID.
@param[in]	inOtherRegsToInclude	A bit mask of other registers to include (or zero, the default, for no others).
Specify kIncludeOtherRegs_VRegs to include virtual regs;
Specify kIncludeOtherRegs_XptMap to include crosspoint mapping regs.
@return		A set of register numbers that are legal for the device having the given NTV2DeviceID.
Will be empty if an invalid NTV2DeviceID is specified.
```

<a id="sym-429692"></a>

## CNTV2RegisterExpert::GetRegistersWithName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 165 · prototype

```
NTV2RegNumSet CNTV2RegisterExpert::GetRegistersWithName(const std::string & inName,const int inSearchStyle=EXACTMATCH)
```

Комментарий исходника

```
@param[in]	inName			Specifies a non-empty string that contains all or part of a register name.
@param[in]	inSearchStyle	Specifies the search style. Must be EXACTMATCH (the default), CONTAINS,
STARTSWITH or ENDSWITH.
@return		A set of register numbers that match all or part of the given name.
Empty if none match.
@note		All searching is performed case-insensitively.
```

<a id="sym-429693"></a>

## CNTV2RegisterExpert::GetInputCrosspointID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 176 · prototype

```
NTV2InputCrosspointID CNTV2RegisterExpert::GetInputCrosspointID(const uint32_t inXptRegNum,const uint32_t inMaskIndex)
```

Комментарий исходника

```
@param[in]	inXptRegNum		Specifies the crosspoint select group register number. Note that it only makes
sense to pass register numbers having names that start with "kRegXptSelectGroup".
@param[in]	inMaskIndex		Specifies the mask index, an unsigned value that must be less than 4.
(0 specifies the least significant byte of the crosspoint register value,
3 specifies the most significant byte, etc.)
@return		The NTV2InputCrosspointID of the widget input crosspoint associated with the given "Xpt"
register and mask index, or NTV2_INPUT_CROSSPOINT_INVALID if there isn't one.
```

<a id="sym-429694"></a>

## CNTV2RegisterExpert::GetCrosspointSelectGroupRegisterInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 185 · prototype

```
bool CNTV2RegisterExpert::GetCrosspointSelectGroupRegisterInfo(const NTV2InputCrosspointID inInputXpt,uint32_t & outXptRegNum,uint32_t & outMaskIndex)
```

Комментарий исходника

```
@brief		Answers with the crosspoint select register and mask information for a given widget input.
@param[in]	inInputXpt		Specifies the NTV2InputCrosspointID of interest.
@param[out] outXptRegNum	Receives the crosspoint select group register number.
@param[out] outMaskIndex	Receives the mask index (where 0=0x000000FF, 1=0x0000FF00, 2=0x00FF0000, 3=0xFF000000).
@return		True if successful;	 otherwise false.
```

<a id="sym-429695"></a>

## CNTV2RegisterExpert::IsAllocated

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 191 · prototype

```
bool CNTV2RegisterExpert::IsAllocated(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429696"></a>

## CNTV2RegisterExpert::Allocate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 199 · prototype

```
bool CNTV2RegisterExpert::Allocate(void)
```

Комментарий исходника

```
@brief		Explicitly allocates the Register Expert singleton.
@return		True if successful;	 otherwise false.
@note		Normally, there is no need to call this function, as the RegisterExpert singleton is
automatically allocated.
```

<a id="sym-429697"></a>

## CNTV2RegisterExpert::Deallocate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2registerexpert.h, строка 207 · prototype

```
bool CNTV2RegisterExpert::Deallocate(void)
```

Комментарий исходника

```
@brief		Explicitly deallocates the Register Expert singleton.
@return		True if successful;	 otherwise false.
@note		Normally, there is no need to call this function, as the RegisterExpert singleton is
automatically deallocated.
```

<a id="sym-429698"></a>

## ReSampleLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2resample.h, строка 19 · prototype

```
AJAExport void ReSampleLine(RGBAlphaPixel * Input,RGBAlphaPixel * Output,UWord startPixel,UWord endPixel,LWord numInputPixels,LWord numOutputPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-429699"></a>

## ReSampleLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2resample.h, строка 30 · prototype

```
AJAExport void ReSampleLine(Word * Input,Word * Output,UWord startPixel,UWord endPixel,LWord numInputPixels,LWord numOutputPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-429700"></a>

## ReSampleYCbCrSampleLine

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2resample.h, строка 41 · prototype

```
AJAExport void ReSampleYCbCrSampleLine(Word * Input,Word * Output,LWord numInputPixels,LWord numOutputPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-429701"></a>

## ReSampleAudio

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2resample.h, строка 49 · prototype

```
AJAExport void ReSampleAudio(Word * Input,Word * Output,UWord startPixel,UWord endPixel,LWord numInputPixels,LWord numOutputPixels,Word channelInterleaveMulitplier=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-429702"></a>

## RoutingExpert::GetInstance

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 24 · prototype

```
RoutingExpertPtr RoutingExpert::GetInstance(const bool inCreateIfNecessary=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-429703"></a>

## RoutingExpert::DisposeInstance

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 25 · prototype

```
bool RoutingExpert::DisposeInstance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429704"></a>

## RoutingExpert::NumInstances

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 26 · prototype

```
uint32_t RoutingExpert::NumInstances(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429705"></a>

## RoutingExpert::RoutingExpert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 29 · prototype

```
RoutingExpert::RoutingExpert()
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается RoutingExpert(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-429706"></a>

## RoutingExpert::~RoutingExpert

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 31 · prototype

```
RoutingExpert::~RoutingExpert()
```

Реализация для этой записи пока не установлена.

<a id="sym-429707"></a>

## RoutingExpert::InputXptToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 34 · prototype

```
std::string RoutingExpert::InputXptToString(const NTV2InputXptID inInputXpt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429708"></a>

## RoutingExpert::OutputXptToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 35 · prototype

```
std::string RoutingExpert::OutputXptToString(const NTV2OutputXptID inOutputXpt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429709"></a>

## RoutingExpert::StringToInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 36 · prototype

```
NTV2InputXptID RoutingExpert::StringToInputXpt(const std::string & inStr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429710"></a>

## RoutingExpert::StringToOutputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 37 · prototype

```
NTV2OutputXptID RoutingExpert::StringToOutputXpt(const std::string & inStr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429711"></a>

## RoutingExpert::WidgetIDToType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 38 · prototype

```
NTV2WidgetType RoutingExpert::WidgetIDToType(const NTV2WidgetID inWidgetID)
```

Реализация для этой записи пока не установлена.

<a id="sym-429712"></a>

## RoutingExpert::WidgetIDToChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 39 · prototype

```
NTV2Channel RoutingExpert::WidgetIDToChannel(const NTV2WidgetID inWidgetID)
```

Реализация для этой записи пока не установлена.

<a id="sym-429713"></a>

## RoutingExpert::WidgetIDFromTypeAndChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 40 · prototype

```
NTV2WidgetID RoutingExpert::WidgetIDFromTypeAndChannel(const NTV2WidgetType inWidgetType,const NTV2Channel inChannel)
```

Реализация для этой записи пока не установлена.

<a id="sym-429714"></a>

## RoutingExpert::GetWidgetsForOutput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 41 · prototype

```
bool RoutingExpert::GetWidgetsForOutput(const NTV2OutputXptID inOutputXpt,NTV2WidgetIDSet & outWidgetIDs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429715"></a>

## RoutingExpert::GetWidgetsForInput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 42 · prototype

```
bool RoutingExpert::GetWidgetsForInput(const NTV2InputXptID inInputXpt,NTV2WidgetIDSet & outWidgetIDs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429716"></a>

## RoutingExpert::GetWidgetInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 43 · prototype

```
bool RoutingExpert::GetWidgetInputs(const NTV2WidgetID inWidgetID,NTV2InputXptIDSet & outInputs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429717"></a>

## RoutingExpert::GetWidgetOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 44 · prototype

```
bool RoutingExpert::GetWidgetOutputs(const NTV2WidgetID inWidgetID,NTV2OutputXptIDSet & outOutputs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429718"></a>

## RoutingExpert::IsOutputXptValid

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 45 · prototype

```
bool RoutingExpert::IsOutputXptValid(const NTV2OutputXptID inOutputXpt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429719"></a>

## RoutingExpert::IsRGBOnlyInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 46 · prototype

```
bool RoutingExpert::IsRGBOnlyInputXpt(const NTV2InputXptID inInputXpt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429720"></a>

## RoutingExpert::IsYUVOnlyInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 47 · prototype

```
bool RoutingExpert::IsYUVOnlyInputXpt(const NTV2InputXptID inInputXpt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429721"></a>

## RoutingExpert::IsKeyInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 48 · prototype

```
bool RoutingExpert::IsKeyInputXpt(const NTV2InputXptID inInputXpt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429722"></a>

## RoutingExpert::IsSDIWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 49 · prototype

```
bool RoutingExpert::IsSDIWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429723"></a>

## RoutingExpert::IsSDIInWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 50 · prototype

```
bool RoutingExpert::IsSDIInWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429724"></a>

## RoutingExpert::IsSDIOutWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 51 · prototype

```
bool RoutingExpert::IsSDIOutWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429725"></a>

## RoutingExpert::Is3GSDIWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 52 · prototype

```
bool RoutingExpert::Is3GSDIWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429726"></a>

## RoutingExpert::Is12GSDIWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 53 · prototype

```
bool RoutingExpert::Is12GSDIWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429727"></a>

## RoutingExpert::IsDualLinkWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 54 · prototype

```
bool RoutingExpert::IsDualLinkWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429728"></a>

## RoutingExpert::IsDualLinkInWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 55 · prototype

```
bool RoutingExpert::IsDualLinkInWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429729"></a>

## RoutingExpert::IsDualLinkOutWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 56 · prototype

```
bool RoutingExpert::IsDualLinkOutWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429730"></a>

## RoutingExpert::IsHDMIWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 57 · prototype

```
bool RoutingExpert::IsHDMIWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429731"></a>

## RoutingExpert::IsHDMIInWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 58 · prototype

```
bool RoutingExpert::IsHDMIInWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429732"></a>

## RoutingExpert::IsHDMIOutWidget

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 59 · prototype

```
bool RoutingExpert::IsHDMIOutWidget(const NTV2WidgetType inWidgetType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429733"></a>

## RoutingExpert::InitInputXpt2String

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 102 · prototype

```
void RoutingExpert::InitInputXpt2String(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429734"></a>

## RoutingExpert::InitOutputXpt2String

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 103 · prototype

```
void RoutingExpert::InitOutputXpt2String(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429735"></a>

## RoutingExpert::InitInputXpt2WidgetIDs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 104 · prototype

```
void RoutingExpert::InitInputXpt2WidgetIDs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429736"></a>

## RoutingExpert::InitOutputXpt2WidgetIDs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 105 · prototype

```
void RoutingExpert::InitOutputXpt2WidgetIDs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429737"></a>

## RoutingExpert::InitWidgetIDToChannels

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 106 · prototype

```
void RoutingExpert::InitWidgetIDToChannels(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429738"></a>

## RoutingExpert::InitWidgetIDToWidgetTypes

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2routingexpert.h, строка 107 · prototype

```
void RoutingExpert::InitWidgetIDToWidgetTypes(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429739"></a>

## CRP188::CRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 59 · prototype

```
CRP188::CRP188()
```

Комментарий исходника

```
Constructors
```

<a id="sym-429740"></a>

## CRP188::CRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 60 · prototype

```
CRP188::CRP188(const RP188_STRUCT & rp188,const TimecodeFormat tcFormat=kTCFormat30fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-429741"></a>

## CRP188::CRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 61 · prototype

```
CRP188::CRP188(const NTV2_RP188 & rp188,const TimecodeFormat tcFormat=kTCFormat30fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-429742"></a>

## CRP188::CRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 62 · prototype

```
CRP188::CRP188(const std::string & sRP188,const TimecodeFormat tcFormat=kTCFormat30fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-429743"></a>

## CRP188::CRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 63 · prototype

```
CRP188::CRP188(ULWord ulFrms,ULWord ulSecs,ULWord ulMins,ULWord ulHrs,const TimecodeFormat tcFormat=kTCFormat30fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-429744"></a>

## CRP188::CRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 64 · prototype

```
CRP188::CRP188(ULWord frames,const TimecodeFormat tcFormat=kTCFormat30fps)
```

Реализация для этой записи пока не установлена.

<a id="sym-429745"></a>

## CRP188::~CRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 65 · prototype

```
CRP188::~CRP188()
```

Реализация для этой записи пока не установлена.

<a id="sym-429746"></a>

## CRP188::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 66 · prototype

```
void CRP188::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-429747"></a>

## CRP188::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 67 · prototype

```
bool CRP188::operator ==(const CRP188 & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-429748"></a>

## CRP188::SetRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 70 · prototype

```
void CRP188::SetRP188(ULWord ulFrms,ULWord ulSecs,ULWord ulMins,ULWord ulHrs,NTV2FrameRate frameRate,const bool bDropFrame=false,const bool bSMPTE372=false)
```

Комментарий исходника

```
Setters
```

<a id="sym-429749"></a>

## CRP188::SetRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 72 · prototype

```
void CRP188::SetRP188(const RP188_STRUCT & rp188,const TimecodeFormat tcFormat=kTCFormatUnknown)
```

Реализация для этой записи пока не установлена.

<a id="sym-429750"></a>

## CRP188::SetRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 73 · prototype

```
void CRP188::SetRP188(const NTV2_RP188 & rp188,const TimecodeFormat tcFormat=kTCFormatUnknown)
```

Реализация для этой записи пока не установлена.

<a id="sym-429751"></a>

## CRP188::SetRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 74 · prototype

```
void CRP188::SetRP188(const std::string & sRP188,const TimecodeFormat tcFormat=kTCFormatUnknown)
```

Реализация для этой записи пока не установлена.

<a id="sym-429752"></a>

## CRP188::SetRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 75 · prototype

```
void CRP188::SetRP188(ULWord ulFrms,ULWord ulSecs,ULWord ulMins,ULWord ulHrs,const TimecodeFormat tcFormat=kTCFormatUnknown)
```

Реализация для этой записи пока не установлена.

<a id="sym-429753"></a>

## CRP188::SetRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 76 · prototype

```
void CRP188::SetRP188(ULWord frames,const TimecodeFormat tcFormat=kTCFormatUnknown)
```

Реализация для этой записи пока не установлена.

<a id="sym-429754"></a>

## CRP188::SetDropFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 78 · prototype

```
void CRP188::SetDropFrame(bool bDropFrameFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-429755"></a>

## CRP188::SetColorFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 79 · prototype

```
void CRP188::SetColorFrame(bool bColorFrameFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-429756"></a>

## CRP188::SetVaricamFrameActive

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 80 · prototype

```
void CRP188::SetVaricamFrameActive(bool bVaricamActive,ULWord frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-429757"></a>

## CRP188::SetVaricamRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 81 · prototype

```
void CRP188::SetVaricamRate(NTV2FrameRate frameRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-429758"></a>

## CRP188::SetFieldID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 82 · prototype

```
void CRP188::SetFieldID(ULWord fieldID)
```

Реализация для этой записи пока не установлена.

<a id="sym-429759"></a>

## CRP188::GetFieldID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 83 · prototype

```
bool CRP188::GetFieldID(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429760"></a>

## CRP188::SetBFGBits

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 84 · prototype

```
void CRP188::SetBFGBits(bool bBFG0,bool bBFG1,bool bBFG2)
```

Реализация для этой записи пока не установлена.

<a id="sym-429761"></a>

## CRP188::SetSource

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 85 · prototype

```
void CRP188::SetSource(UByte src)
```

Реализация для этой записи пока не установлена.

<a id="sym-429762"></a>

## CRP188::SetOutputFilter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 86 · prototype

```
void CRP188::SetOutputFilter(UByte src)
```

Реализация для этой записи пока не установлена.

<a id="sym-429763"></a>

## CRP188::GetRP188Str

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 89 · prototype

```
bool CRP188::GetRP188Str(std::string & sRP188) const
```

Комментарий исходника

```
Getters
```

<a id="sym-429764"></a>

## CRP188::GetRP188CString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 90 · prototype

```
const char * CRP188::GetRP188CString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-429765"></a>

## CRP188::GetRP188Secs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 91 · prototype

```
bool CRP188::GetRP188Secs(ULWord & ulSecs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429766"></a>

## CRP188::GetRP188Frms

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 92 · prototype

```
bool CRP188::GetRP188Frms(ULWord & ulFrms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429767"></a>

## CRP188::GetRP188Mins

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 93 · prototype

```
bool CRP188::GetRP188Mins(ULWord & ulMins) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429768"></a>

## CRP188::GetRP188Hrs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 94 · prototype

```
bool CRP188::GetRP188Hrs(ULWord & ulHrs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429769"></a>

## CRP188::GetRP188Reg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 95 · prototype

```
bool CRP188::GetRP188Reg(RP188_STRUCT & outRP188) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429770"></a>

## CRP188::GetRP188Reg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 96 · prototype

```
bool CRP188::GetRP188Reg(NTV2_RP188 & outRP188) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429771"></a>

## CRP188::GetFrameCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 97 · prototype

```
bool CRP188::GetFrameCount(ULWord & frameCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-429772"></a>

## CRP188::MaxFramesPerDay

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 98 · prototype

```
ULWord CRP188::MaxFramesPerDay(TimecodeFormat format=kTCFormatUnknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429773"></a>

## CRP188::ConvertTimecode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 99 · prototype

```
void CRP188::ConvertTimecode(ULWord & frameCount,TimecodeFormat format,ULWord hours,ULWord minutes,ULWord seconds,ULWord frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-429774"></a>

## CRP188::ConvertFrameCount

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 100 · prototype

```
void CRP188::ConvertFrameCount(ULWord frameCount,TimecodeFormat format,ULWord & hours,ULWord & minutes,ULWord & seconds,ULWord & frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-429775"></a>

## CRP188::AddFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 101 · prototype

```
ULWord CRP188::AddFrames(ULWord frameCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-429776"></a>

## CRP188::SubtractFrames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 102 · prototype

```
ULWord CRP188::SubtractFrames(ULWord frameCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-429777"></a>

## CRP188::GetRP188UserBitsStr

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 103 · prototype

```
bool CRP188::GetRP188UserBitsStr(std::string & sRP188UB)
```

Реализация для этой записи пока не установлена.

<a id="sym-429778"></a>

## CRP188::GetRP188UserBitsCString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 104 · prototype

```
const char * CRP188::GetRP188UserBitsCString()
```

Реализация для этой записи пока не установлена.

<a id="sym-429779"></a>

## CRP188::GetSource

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 105 · prototype

```
UByte CRP188::GetSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-429780"></a>

## CRP188::GetOutputFilter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 106 · prototype

```
UByte CRP188::GetOutputFilter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-429781"></a>

## CRP188::GetTimecodeFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 107 · function

```
TimecodeFormat CRP188::GetTimecodeFormat()
```

AST · строки 107–107

```
107 Возвращает _tcFormat
```

<a id="sym-429782"></a>

## CRP188::IsFreshRP188

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 110 · function

```
bool CRP188::IsFreshRP188(void)
```

AST · строки 110–111

```
111 Возвращает (_bFresh)
```

<a id="sym-429783"></a>

## CRP188::VaricamFrame0

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 112 · function

```
bool CRP188::VaricamFrame0(void)
```

AST · строки 112–113

```
113 Возвращает (_bVaricamActiveF0)
```

<a id="sym-429784"></a>

## CRP188::VaricamFrame1

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 114 · function

```
bool CRP188::VaricamFrame1(void)
```

AST · строки 114–115

```
115 Возвращает (_bVaricamActiveF1)
```

<a id="sym-429785"></a>

## CRP188::VaricamFrameRate

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 116 · prototype

```
ULWord CRP188::VaricamFrameRate(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429786"></a>

## CRP188::defaultFrameRateForTimecodeFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 117 · prototype

```
NTV2FrameRate CRP188::defaultFrameRateForTimecodeFormat(TimecodeFormat format=kTCFormatUnknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429787"></a>

## CRP188::FormatIsDropFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 118 · prototype

```
bool CRP188::FormatIsDropFrame(TimecodeFormat format=kTCFormatUnknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429788"></a>

## CRP188::FormatIs60_50fps

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 119 · prototype

```
bool CRP188::FormatIs60_50fps(TimecodeFormat format=kTCFormatUnknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429789"></a>

## CRP188::FormatIsPAL

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 120 · prototype

```
bool CRP188::FormatIsPAL(TimecodeFormat format=kTCFormatUnknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429790"></a>

## CRP188::FieldID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 122 · function

```
ULWord CRP188::FieldID(void)
```

AST · строки 122–123

```
123 Возвращает (_fieldID)
```

<a id="sym-429791"></a>

## CRP188::DropFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 124 · function

```
bool CRP188::DropFrame(void)
```

AST · строки 124–125

```
125 Возвращает (_bDropFrameFlag)
```

<a id="sym-429792"></a>

## CRP188::ColorFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 126 · function

```
bool CRP188::ColorFrame(void)
```

AST · строки 126–127

```
127 Возвращает (_bColorFrameFlag)
```

<a id="sym-429793"></a>

## CRP188::BinaryGroup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 128 · prototype

```
ULWord CRP188::BinaryGroup(ULWord smpteNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-429794"></a>

## CRP188::SetBinaryGroup

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 132 · prototype

```
bool CRP188::SetBinaryGroup(ULWord smpteNum,ULWord bits)
```

Комментарий исходника

```
For historical reasons, calling SetRP188 clears the user bits, so a call to either of these two functions
should be done after the timecode value is set
```

<a id="sym-429795"></a>

## CRP188::SetUserBits

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 133 · prototype

```
bool CRP188::SetUserBits(ULWord bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-429796"></a>

## CRP188::UDW

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 135 · prototype

```
ULWord CRP188::UDW(ULWord smpteUDW)
```

Реализация для этой записи пока не установлена.

<a id="sym-429797"></a>

## CRP188::FramesPerSecond

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 136 · prototype

```
ULWord CRP188::FramesPerSecond(TimecodeFormat format=kTCFormatUnknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429798"></a>

## CRP188::DefaultFrameRateForTimecodeFormat

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 137 · prototype

```
NTV2FrameRate CRP188::DefaultFrameRateForTimecodeFormat(TimecodeFormat format=kTCFormatUnknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429799"></a>

## CRP188::InitBurnIn

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 140 · prototype

```
bool CRP188::InitBurnIn(NTV2FrameBufferFormat frameBufferFormat,NTV2FrameDimensions frameDimensions,LWord percentY=0)
```

Комментарий исходника

```
Modifiers
```

<a id="sym-429800"></a>

## CRP188::writeV210Pixel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 141 · prototype

```
void CRP188::writeV210Pixel(char ** pBytePtr,int x,int c,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-429801"></a>

## CRP188::BurnTC

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 142 · prototype

```
bool CRP188::BurnTC(char * pBaseVideoAddress,int rowBytes,TimecodeBurnMode burnMode,int64_t frameCount=kDefaultFrameCount,bool bDisplay60_50fpsAs30_25=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-429802"></a>

## CRP188::CopyDigit

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 143 · prototype

```
void CRP188::CopyDigit(char * pDigit,int digitWidth,int digitHeight,char * pFrameBuff,int fbRowBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-429803"></a>

## CRP188::GetTimeCodeString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 144 · prototype

```
std::string CRP188::GetTimeCodeString(bool bDisplay60_50fpsAs30_25=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-429804"></a>

## CRP188::ConvertTcStrToVal

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 147 · prototype

```
void CRP188::ConvertTcStrToVal(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429805"></a>

## CRP188::ConvertTcStrToReg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 148 · prototype

```
void CRP188::ConvertTcStrToReg(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429806"></a>

## CRP188::RP188ToUserBits

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 149 · prototype

```
void CRP188::RP188ToUserBits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429807"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2rp188.h, строка 190 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & outputStream,const CRP188 & inObj)
```

Комментарий исходника

```
@brief		Prints the given CRP188's contents into the given output stream.
@param		outputStream	The stream into which the human-readable timecode will be written.
@param[in]	inObj			Specifies the CRP188 instance to be streamed.
@return		The ostream that was specified.
```

<a id="sym-429808"></a>

## CNTV2SerialControl::CNTV2SerialControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 37 · prototype

```
CNTV2SerialControl::CNTV2SerialControl(const UWord inDeviceIndex=0,const UWord inSerialPortIndexNum=0)
```

Комментарий исходника

```
Constructors & Destructors
```

<a id="sym-429809"></a>

## CNTV2SerialControl::~CNTV2SerialControl

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 38 · prototype

```
CNTV2SerialControl::~CNTV2SerialControl()
```

Реализация для этой записи пока не установлена.

<a id="sym-429810"></a>

## CNTV2SerialControl::Open

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 41 · function

```
bool CNTV2SerialControl::Open(void)
```

AST · строки 41–41

```
41 Возвращает _ntv2Card.IsOpen ()
```

<a id="sym-429811"></a>

## CNTV2SerialControl::Close

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 42 · function

```
void CNTV2SerialControl::Close(void)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-429812"></a>

## CNTV2SerialControl::Play

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 43 · prototype

```
ULWord CNTV2SerialControl::Play(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429813"></a>

## CNTV2SerialControl::ReversePlay

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 44 · prototype

```
ULWord CNTV2SerialControl::ReversePlay(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429814"></a>

## CNTV2SerialControl::Stop

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 45 · prototype

```
ULWord CNTV2SerialControl::Stop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429815"></a>

## CNTV2SerialControl::FastForward

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 46 · prototype

```
ULWord CNTV2SerialControl::FastForward(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429816"></a>

## CNTV2SerialControl::Rewind

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 47 · prototype

```
ULWord CNTV2SerialControl::Rewind(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429817"></a>

## CNTV2SerialControl::AdvanceFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 48 · prototype

```
ULWord CNTV2SerialControl::AdvanceFrame(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429818"></a>

## CNTV2SerialControl::BackFrame

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 49 · prototype

```
ULWord CNTV2SerialControl::BackFrame(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429819"></a>

## CNTV2SerialControl::GotoFrameByHMS

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 50 · prototype

```
ULWord CNTV2SerialControl::GotoFrameByHMS(UByte inHrs,UByte inMins,UByte inSecs,UByte inFrames)
```

Реализация для этой записи пока не установлена.

<a id="sym-429820"></a>

## CNTV2SerialControl::GetTimecodeString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 51 · prototype

```
ULWord CNTV2SerialControl::GetTimecodeString(SByte * timecodeString)
```

Реализация для этой записи пока не установлена.

<a id="sym-429821"></a>

## CNTV2SerialControl::GetLastResponse

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 54 · function

```
const SerialMachineResponse & CNTV2SerialControl::GetLastResponse(void) const
```

Границы Ctags · строки 54–54

```
54 Возвращает _serialMachineResponse
```

<a id="sym-429822"></a>

## CNTV2SerialControl::WriteCommand

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 56 · prototype

```
bool CNTV2SerialControl::WriteCommand(const UByte * txBuffer,bool response=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-429823"></a>

## CNTV2SerialControl::WriteTxBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 58 · prototype

```
bool CNTV2SerialControl::WriteTxBuffer(const UByte * txBuffer,UWord length)
```

Реализация для этой записи пока не установлена.

<a id="sym-429824"></a>

## CNTV2SerialControl::ReadRxBuffer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 59 · prototype

```
bool CNTV2SerialControl::ReadRxBuffer(UByte * rxBuffer,UWord & actualLength,UWord maxlength)
```

Реализация для этой записи пока не установлена.

<a id="sym-429825"></a>

## CNTV2SerialControl::GotACK

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 61 · prototype

```
bool CNTV2SerialControl::GotACK(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429826"></a>

## CNTV2SerialControl::WaitForRxInterrupt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 63 · prototype

```
bool CNTV2SerialControl::WaitForRxInterrupt(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429827"></a>

## CNTV2SerialControl::WaitForTxInterrupt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2serialcontrol.h, строка 64 · prototype

```
bool CNTV2SerialControl::WaitForTxInterrupt(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429828"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 22 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2OutputXptIDSet & inObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-429829"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 30 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2InputXptIDSet & inObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-429830"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 35 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2WidgetIDSet & inObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-429831"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 44 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2XptConnection & inObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-429832"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 45 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const NTV2XptConnections & inObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-429833"></a>

## CNTV2SignalRouter::CNTV2SignalRouter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 60 · function

```
CNTV2SignalRouter::CNTV2SignalRouter()
```

AST · строки 60–60

```
60 Вызывает Reset ()
```

<a id="sym-429834"></a>

## CNTV2SignalRouter::~CNTV2SignalRouter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 61 · function

```
CNTV2SignalRouter::~CNTV2SignalRouter()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-429835"></a>

## CNTV2SignalRouter::AddConnection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 70 · prototype

```
bool CNTV2SignalRouter::AddConnection(const NTV2InputXptID inSignalInput,const NTV2OutputXptID inSignalOutput=NTV2_XptBlack)
```

Комментарий исходника

```
@brief		Adds a connection between a widget's signal input (sink) and another widget's signal output (source).
@param[in]	inSignalInput		Specifies the widget signal input (sink) as an ::NTV2InputXptID.
@param[in]	inSignalOutput		Specifies the widget signal output (source) as an ::NTV2OutputXptID. If not specified, uses ::NTV2_XptBlack.
@return		True if successfully added;	 otherwise false.
@see		CNTV2Card::Connect, CNTV2SignalRouter::RemoveConnection
```

<a id="sym-429836"></a>

## CNTV2SignalRouter::RemoveConnection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 79 · prototype

```
bool CNTV2SignalRouter::RemoveConnection(const NTV2InputXptID inSignalInput,const NTV2OutputXptID inSignalOutput)
```

Комментарий исходника

```
@brief		Removes the connection between the specified input (signal sink) and output (signal source).
@param[in]	inSignalInput		Specifies the widget signal input (sink) as an ::NTV2InputXptID.
@param[in]	inSignalOutput		Specifies the widget signal output (source) as an ::NTV2OutputXptID.
@return		True if successfully removed;  otherwise false.
@see		CNTV2Card::Disconnect, CNTV2SignalRouter::AddConnection
```

<a id="sym-429837"></a>

## CNTV2SignalRouter::HasConnection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 88 · prototype

```
bool CNTV2SignalRouter::HasConnection(const NTV2InputXptID inSignalInput,const NTV2OutputXptID inSignalOutput) const
```

Комментарий исходника

```
@brief		Answers true if I contain a connection between the specified input (signal sink) and output (signal source).
@param[in]	inSignalInput		Specifies the widget signal input (sink) as an ::NTV2InputXptID.
@param[in]	inSignalOutput		Specifies the widget signal output (source) as an ::NTV2OutputXptID.
@return		True if I have such a connection;  otherwise false.
@see		CNTV2Card::IsConnected, CNTV2Card::IsConnectedTo
```

<a id="sym-429838"></a>

## CNTV2SignalRouter::HasInput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 96 · prototype

```
bool CNTV2SignalRouter::HasInput(const NTV2InputXptID inSignalInput) const
```

Комментарий исходника

```
@brief		Answers true if I contain a connection that involves the given input (signal sink).
@param[in]	inSignalInput		Specifies the widget signal input (sink) of interest as an ::NTV2InputXptID.
@return		True if I have a connection involving the given input;	otherwise false.
@see		CNTV2Card::IsConnected, CNTV2Card::GetConnectedInput, CNTV2SignalRouter::HasConnection
```

<a id="sym-429839"></a>

## CNTV2SignalRouter::GetConnectedOutput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 103 · prototype

```
NTV2OutputXptID CNTV2SignalRouter::GetConnectedOutput(const NTV2InputXptID inSignalInput) const
```

Комментарий исходника

```
@return		The output crosspoint that the given input is connected to, or NTV2_XptBlack if not connected.
@param[in]	inSignalInput		Specifies the widget signal input (sink) of interest.
@see		CNTV2Card::GetConnectedOutput
```

<a id="sym-429840"></a>

## CNTV2SignalRouter::Reset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 109 · function

```
void CNTV2SignalRouter::Reset(void)
```

AST · строки 109–109

```
109 Вызывает mConnections.clear ()
```

<a id="sym-429841"></a>

## CNTV2SignalRouter::ResetFromRegisters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 118 · prototype

```
bool CNTV2SignalRouter::ResetFromRegisters(const NTV2InputXptIDSet & inInputXpts,const NTV2RegisterReads & inRegReads)
```

Комментарий исходника

```
@brief		Resets me, erasing any/all existing connections, then rebuilding my connections from the given register values.
@param[in]	inInputXpts		Specifies the input crosspoints of interest (perhaps obtained from CNTV2SignalRouter::GetAllWidgetInputs).
@param[in]	inRegReads		Specifies the routing registers/values (perhaps obtained from CNTV2Card::ReadRegisters).
@return		True if successful;	 otherwise false.
@see		CNTV2SignalRouter::Reset, CNTV2SignalRouter::GetRegisterWrites
```

<a id="sym-429842"></a>

## CNTV2SignalRouter::ResetFrom

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 126 · function

```
bool CNTV2SignalRouter::ResetFrom(const NTV2XptConnections & inConnections)
```

AST · строки 126–126

```
126 Записывает в mConnections значение inConnections
126 Возвращает true
```

<a id="sym-429843"></a>

## CNTV2SignalRouter::GetNumberOfConnections

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 132 · function

```
ULWord CNTV2SignalRouter::GetNumberOfConnections(void) const
```

AST · строки 132–132

```
132 Возвращает ULWord (mConnections.size ())
```

<a id="sym-429844"></a>

## CNTV2SignalRouter::IsEmpty

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 138 · function

```
bool CNTV2SignalRouter::IsEmpty(void) const
```

Возвращает результат mConnections.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает mConnections.empty()
```

<a id="sym-429845"></a>

## CNTV2SignalRouter::GetConnections

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 143 · function

```
NTV2XptConnections CNTV2SignalRouter::GetConnections(void) const
```

AST · строки 143–143

```
143 Возвращает mConnections
```

<a id="sym-429846"></a>

## CNTV2SignalRouter::GetRegisterWrites

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 150 · prototype

```
bool CNTV2SignalRouter::GetRegisterWrites(NTV2RegisterWrites & outRegWrites) const
```

Комментарий исходника

```
@brief		Returns a sequence of NTV2RegInfo values that can be written to an NTV2 device using its WriteRegisters function.
@param[out] outRegWrites	Receives a sequence of NTV2ReadWriteRegisterSingle values.
@return		True if successful;	 otherwise false.
```

<a id="sym-429847"></a>

## CNTV2SignalRouter::Compare

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 164 · prototype

```
bool CNTV2SignalRouter::Compare(const CNTV2SignalRouter & inRHS,NTV2XptConnections & outNew,NTV2XptConnections & outChanged,NTV2XptConnections & outMissing) const
```

Комментарий исходника

```
@brief		Compares me with another routing, and returns three connection mappings as a result of the comparison:
those that are new, changed, and missing.
@param[in]	inRHS		The CNTV2SignalRouter that I'm being compared with.
@param[out] outNew		Receives the new connections (those that I have, but RHS doesn't).
@param[out] outChanged	Receives the changed connections, where only the output crosspoint changed.
The output crosspoint of these changed connections will be those from "inRHS"
-- not the new ones.
@param[out] outMissing	Receives the deleted connections (those that RHS has, but I don't).
@return		True if identical (i.e. the returned output connection maps are all empty);	 otherwise false.
@see		CNTV2SignalRouter::operator ==, CNTV2SignalRouter::operator !=
```

<a id="sym-429848"></a>

## CNTV2SignalRouter::operator ==

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 174 · function

```
bool CNTV2SignalRouter::operator ==(const CNTV2SignalRouter & inRHS) const
```

AST · строки 174–174

```
174 Объявляет — NTV2XptConnections tmp;
174 Возвращает Compare(inRHS, tmp,tmp,tmp)
```

<a id="sym-429849"></a>

## CNTV2SignalRouter::operator !=

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 181 · function

```
bool CNTV2SignalRouter::operator !=(const CNTV2SignalRouter & inRHS) const
```

AST · строки 181–181

```
181 Возвращает !(inRHS == *this)
```

<a id="sym-429850"></a>

## CNTV2SignalRouter::Print

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 190 · prototype

```
std::ostream & CNTV2SignalRouter::Print(std::ostream & inOutStream,const bool inForRetailDisplay=false) const
```

Комментарий исходника

```
@brief		Prints me in a human-readable format to the given output stream.
@param		inOutStream			Specifies the output stream that is to receive the human-readable data.
@param[in]	inForRetailDisplay	Specify true to use human-readable names in the display;  otherwise false to use names found in the SDK.
@return		A reference to the specified output stream.
@see		CNTV2SignalRouter::PrintCode
```

<a id="sym-429851"></a>

## CNTV2SignalRouter::PrintCodeConfig::PrintCodeConfig

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 220 · prototype

```
CNTV2SignalRouter::PrintCodeConfig::PrintCodeConfig()
```

Комментарий исходника

```
@brief	Default constructor sets the following default settings:
-	include "//"-style comments and variable declarations;
-	uses CNTV2Card calls;
-	uses standard newline line breaks.
```

<a id="sym-429852"></a>

## CNTV2SignalRouter::PrintCode

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 231 · prototype

```
bool CNTV2SignalRouter::PrintCode(std::string & outCode,const PrintCodeConfig & inConfig=PrintCodeConfig ()) const
```

Комментарий исходника

```
@brief		Prints me as source code to the given output stream.
@param[out] outCode		Receives the generated source code.
@param[in]	inConfig	Specifies how the source code will be generated.
If unspecified, uses the PrintCodeConfig's default settings.
@return		True if successful;	 otherwise false.
@see		CNTV2SignalRouter::Print
```

<a id="sym-429853"></a>

## CNTV2SignalRouter::GetRouteROMInfoFromReg

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 251 · prototype

```
bool CNTV2SignalRouter::GetRouteROMInfoFromReg(const ULWord inROMRegNum,const ULWord inROMRegValue,NTV2InputXptID & outInputXpt,NTV2OutputXptIDSet & outOutputXpts,const bool inAppendOutputXpts=false)
```

Комментарий исходника

```
@brief	Answers with the ::NTV2InputXptID and ::NTV2OutputXptIDSet for the given ROM register value.
@param[in]	inROMRegNum			Specifies the ROM register number.
@param[in]	inROMRegValue		Specifies the ROM register value.
@param[out] outInputXpt			Receives the input crosspoint associated with the ROM register.
@param[out] outOutputXpts		Receives the valid (implemented) output crosspoint routes.
@param[in]	inAppendOutputXpts	If true, appends output crosspoints to the output set;
otherwise clears the output crosspoint set (the default).
@return True if successful;	 otherwise false.
```

<a id="sym-429854"></a>

## CNTV2SignalRouter::GetPossibleConnections

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 261 · prototype

```
bool CNTV2SignalRouter::GetPossibleConnections(const NTV2RegReads & inROMRegisters,NTV2PossibleConnections & outConnections)
```

Комментарий исходника

```
@brief		Answers with the implemented crosspoint connections as obtained from the given ROM registers.
@param[in]	inROMRegisters	The ROM register numbers and values.
@param[out] outConnections	Receives the legal implemented connections/routes.
@return True if successful;	 otherwise false.
```

<a id="sym-429855"></a>

## CNTV2SignalRouter::MakeRouteROMRegisters

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 269 · prototype

```
bool CNTV2SignalRouter::MakeRouteROMRegisters(NTV2RegReads & outROMRegisters)
```

Комментарий исходника

```
@brief		Prepares an initialized, zeroed NTV2RegReads that's prepared to read all ROM registers from a device.
@param[out] outROMRegisters Receives the prepared NTV2RegReads.
@return		True if successful;	 otherwise false.
```

<a id="sym-429856"></a>

## CNTV2SignalRouter::NTV2InputCrosspointIDToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 277 · prototype

```
std::string CNTV2SignalRouter::NTV2InputCrosspointIDToString(const NTV2InputXptID inInputXpt)
```

Комментарий исходника

```
@brief		Returns a string containing the most compact human-readable form for a given input crosspoint.
@param[in]	inInputXpt		Specifies the ::NTV2InputXptID of interest.
@return		A string containing the most compact human-readable representation of the input crosspoint.
@see		CNTV2SignalRouter::NTV2OutputCrosspointIDToString, CNTV2SignalRouter::StringToNTV2InputCrosspointID
```

<a id="sym-429857"></a>

## CNTV2SignalRouter::NTV2OutputCrosspointIDToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 285 · prototype

```
std::string CNTV2SignalRouter::NTV2OutputCrosspointIDToString(const NTV2OutputXptID inOutputXpt)
```

Комментарий исходника

```
@brief		Returns a string containing the most compact human-readable form for a given output crosspoint.
@param[in]	inOutputXpt		Specifies the ::NTV2OutputXptID of interest.
@return		A string containing the most compact human-readable representation of the output crosspoint.
@see		CNTV2SignalRouter::NTV2InputCrosspointIDToString, CNTV2SignalRouter::StringToNTV2OutputCrosspointID
```

<a id="sym-429858"></a>

## CNTV2SignalRouter::StringToNTV2InputCrosspointID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 293 · prototype

```
NTV2InputXptID CNTV2SignalRouter::StringToNTV2InputCrosspointID(const std::string & inStr)
```

Комментарий исходника

```
@brief		Returns a string containing the most compact human-readable form for a given input crosspoint.
@param[in]	inStr		Specifies the string to convert into an NTV2InputXptID.
@return		The corresponding input crosspoint.
@see		CNTV2SignalRouter::StringToNTV2OutputCrosspointID, CNTV2SignalRouter::NTV2InputCrosspointIDToString
```

<a id="sym-429859"></a>

## CNTV2SignalRouter::StringToNTV2OutputCrosspointID

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 301 · prototype

```
NTV2OutputXptID CNTV2SignalRouter::StringToNTV2OutputCrosspointID(const std::string & inStr)
```

Комментарий исходника

```
@brief		Returns the output crosspoint that corresponds to the given string.
@param[in]	inStr		Specifies the string to convert into an NTV2OutputXptID.
@return		The corresponding output crosspoint.
@see		CNTV2SignalRouter::StringToNTV2InputCrosspointID, CNTV2SignalRouter::NTV2OutputCrosspointIDToString
```

<a id="sym-429860"></a>

## CNTV2SignalRouter::GetWidgetIDs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 309 · prototype

```
bool CNTV2SignalRouter::GetWidgetIDs(const NTV2DeviceID inDeviceID,NTV2WidgetIDSet & outWidgets)
```

Комментарий исходника

```
@brief		Returns the widget IDs supported by the given device.
@param[in]	inDeviceID		Specifies the NTV2DeviceID of the NTV2 device of interest.
@param[out] outWidgets		Receives the NTV2WidgetIDSet of widgets that are supported by the given device.
@return		True if successful;	 otherwise false.
```

<a id="sym-429861"></a>

## CNTV2SignalRouter::GetWidgetsForOutput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 318 · prototype

```
bool CNTV2SignalRouter::GetWidgetsForOutput(const NTV2OutputXptID inOutputXpt,NTV2WidgetIDSet & outWidgetIDs)
```

Комментарий исходника

```
@brief		Returns the widgets that "own" the specified output crosspoint.
@param[in]	inOutputXpt		Specifies the output crosspoint of interest.
@param[out] outWidgetIDs	Receives the NTV2WidgetIDSet containing the widgets that "own" the output
crosspoint (or an empty set upon failure).
@return		True if successful;	 otherwise false.
```

<a id="sym-429862"></a>

## CNTV2SignalRouter::GetWidgetForOutput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 331 · prototype

```
bool CNTV2SignalRouter::GetWidgetForOutput(const NTV2OutputXptID inOutputXpt,NTV2WidgetID & outWidgetID,const NTV2DeviceID inDeviceID=DEVICE_ID_NOTFOUND)
```

Комментарий исходника

```
@brief		Returns the widget that "owns" the specified output crosspoint.
@param[in]	inOutputXpt		Specifies the output crosspoint of interest.
@param[out] outWidgetID		Receives the ::NTV2WidgetID of the widget that "owns" the output crosspoint
(or ::NTV2_WIDGET_INVALID upon failure).
@param[in]	inDeviceID		Optionally specifies a device ID to resolve any ambiguity if more than
one ::NTV2WidgetID is associated with the given ::NTV2OutputXptID.
Defaults to ::DEVICE_ID_NOTFOUND.
@note		The default behavior is to answer with the first ::NTV2WidgetID found in the ::NTV2WidgetIDSet.
@return		True if successful;	 otherwise false.
```

<a id="sym-429863"></a>

## CNTV2SignalRouter::GetWidgetsForInput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 340 · prototype

```
bool CNTV2SignalRouter::GetWidgetsForInput(const NTV2InputXptID inInputXpt,NTV2WidgetIDSet & outWidgetIDs)
```

Комментарий исходника

```
@brief		Returns the widgets that "own" the specified input crosspoint.
@param[in]	inInputXpt		Specifies the input crosspoint of interest.
@param[out] outWidgetIDs	Receives the ::NTV2WidgetIDSet containing the widgets that "own" the input
crosspoint (or an empty set upon failure).
@return		True if successful;	 otherwise false.
```

<a id="sym-429864"></a>

## CNTV2SignalRouter::GetWidgetForInput

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 352 · prototype

```
bool CNTV2SignalRouter::GetWidgetForInput(const NTV2InputXptID inInputXpt,NTV2WidgetID & outWidgetID,const NTV2DeviceID inDeviceID=DEVICE_ID_NOTFOUND)
```

Комментарий исходника

```
@brief		Returns the widget that "owns" the specified input crosspoint.
@param[in]	inInputXpt		Specifies the input crosspoint of interest.
@param[out] outWidgetID		Receives the ::NTV2WidgetID of the widget that "owns" the input crosspoint
(or ::NTV2_WIDGET_INVALID upon failure).
@param[in]	inDeviceID		Optionally specifies a device ID to resolve any ambiguity if more than
one ::NTV2WidgetID is associated with the given ::NTV2InputXptID.
Defaults to ::DEVICE_ID_NOTFOUND, which returns the first match.
@return		True if successful;	 otherwise false.
```

<a id="sym-429865"></a>

## CNTV2SignalRouter::GetWidgetInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 361 · prototype

```
bool CNTV2SignalRouter::GetWidgetInputs(const NTV2WidgetID inWidgetID,NTV2InputXptIDSet & outInputs)
```

Комментарий исходника

```
@brief		Returns the input crosspoints known to be "owned" by the given widget.
@param[in]	inWidgetID		Specifies the ::NTV2WidgetID of the widget of interest.
@param[out] outInputs		Receives the set of ::NTV2InputXptIDSet that are "owned" by the widget
(or empty upon failure).
@return		True if successful;	 otherwise false.
```

<a id="sym-429866"></a>

## CNTV2SignalRouter::GetAllWidgetInputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 369 · prototype

```
bool CNTV2SignalRouter::GetAllWidgetInputs(const NTV2DeviceID inDeviceID,NTV2InputXptIDSet & outInputs)
```

Комментарий исходника

```
@brief		Returns all supported widget input crosspoints for the given device.
@param[in]	inDeviceID		Specifies the ::NTV2DeviceID of the device of interest.
@param[out] outInputs		Receives the ::NTV2InputXptIDSet (or empty upon failure).
@return		True if successful;	 otherwise false.
```

<a id="sym-429867"></a>

## CNTV2SignalRouter::GetAllRoutingRegInfos

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 377 · prototype

```
bool CNTV2SignalRouter::GetAllRoutingRegInfos(const NTV2InputXptIDSet & inInputs,NTV2RegisterWrites & outRegInfos)
```

Комментарий исходника

```
@brief		Returns all routing registers for the given set of input crosspoints.
@param[in]	inInputs		Specifies the input crosspoints.
@param[out] outRegInfos		Receives the ::NTV2RegInfo collection (empty upon failure).
@return		True if successful;	 otherwise false.
```

<a id="sym-429868"></a>

## CNTV2SignalRouter::GetWidgetOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 386 · prototype

```
bool CNTV2SignalRouter::GetWidgetOutputs(const NTV2WidgetID inWidgetID,NTV2OutputXptIDSet & outOutputs)
```

Комментарий исходника

```
@brief		Returns the output crosspoints known to be "owned" by the given widget.
@param[in]	inWidgetID		Specifies the ::NTV2WidgetID of the widget of interest.
@param[out] outOutputs		Receives the set of ::NTV2OutputXptIDSet that are "owned" by the widget
(or empty upon failure).
@return		True if successful;	 otherwise false.
```

<a id="sym-429869"></a>

## CNTV2SignalRouter::GetAllWidgetOutputs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 394 · prototype

```
bool CNTV2SignalRouter::GetAllWidgetOutputs(const NTV2DeviceID inDeviceID,NTV2OutputXptIDSet & outOutputs)
```

Комментарий исходника

```
@brief		Returns all supported widget output crosspoints for the given device.
@param[in]	inDeviceID		Specifies the ::NTV2DeviceID of the device of interest.
@param[out] outOutputs		Receives the ::NTV2OutputXptIDSet (or empty upon failure).
@return		True if successful;	 otherwise false.
```

<a id="sym-429870"></a>

## CNTV2SignalRouter::GetConnectionsFromRegs

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 403 · prototype

```
bool CNTV2SignalRouter::GetConnectionsFromRegs(const NTV2InputXptIDSet & inInputXptIDs,const NTV2RegisterReads & inRegValues,NTV2XptConnections & outConnections)
```

Комментарий исходника

```
@brief		Converts a set of crosspoint registers into a set of crosspoint connections.
@param[in]	inInputXptIDs	Specifies the input crosspoints.
@param[in]	inRegValues		Specifies the crosspoint register values.
@param[out] outConnections	Receives the connections found in the given register values.
@return		True if successful;	 otherwise false.
```

<a id="sym-429871"></a>

## CNTV2SignalRouter::IsRGBOnlyInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 409 · prototype

```
bool CNTV2SignalRouter::IsRGBOnlyInputXpt(const NTV2InputXptID inInputXpt)
```

Комментарий исходника

```
@param[in]	inInputXpt	Specifies the input crosspoint ID of interest.
@return		True if the input only accepts RGB;	 otherwise false.
```

<a id="sym-429872"></a>

## CNTV2SignalRouter::IsYUVOnlyInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 415 · prototype

```
bool CNTV2SignalRouter::IsYUVOnlyInputXpt(const NTV2InputXptID inInputXpt)
```

Комментарий исходника

```
@param[in]	inInputXpt	Specifies the input crosspoint ID of interest.
@return		True if the input only accepts YCbCr;  otherwise false.
```

<a id="sym-429873"></a>

## CNTV2SignalRouter::IsKeyInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 421 · prototype

```
bool CNTV2SignalRouter::IsKeyInputXpt(const NTV2InputXptID inInputXpt)
```

Комментарий исходника

```
@param[in]	inInputXpt	Specifies the input crosspoint ID of interest.
@return		True if the input is a mask/key input;	otherwise false.
```

<a id="sym-429874"></a>

## CNTV2SignalRouter::WidgetIDToChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 427 · prototype

```
NTV2Channel CNTV2SignalRouter::WidgetIDToChannel(const NTV2WidgetID inWidgetID)
```

Комментарий исходника

```
@param[in]	inWidgetID		Specifies the widget ID of interest.
@return		The corresponding channel.
```

<a id="sym-429875"></a>

## CNTV2SignalRouter::WidgetIDFromTypeAndChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 434 · prototype

```
NTV2WidgetID CNTV2SignalRouter::WidgetIDFromTypeAndChannel(const NTV2WidgetType inWidgetType,const NTV2Channel inChannel)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@param[in]	inChannel		Specifies the channel of interest.
@return		The corresponding widget ID.
```

<a id="sym-429876"></a>

## CNTV2SignalRouter::WidgetIDToType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 440 · prototype

```
NTV2WidgetType CNTV2SignalRouter::WidgetIDToType(const NTV2WidgetID inWidgetID)
```

Комментарий исходника

```
@param[in]	inWidgetID		Specifies the widget ID of interest.
@return		The corresponding widget type.
```

<a id="sym-429877"></a>

## CNTV2SignalRouter::IsSDIWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 446 · prototype

```
bool CNTV2SignalRouter::IsSDIWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is an SDI widget.
```

<a id="sym-429878"></a>

## CNTV2SignalRouter::IsSDIInputWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 452 · prototype

```
bool CNTV2SignalRouter::IsSDIInputWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is an SDI Input Widget.
```

<a id="sym-429879"></a>

## CNTV2SignalRouter::IsSDIOutputWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 458 · prototype

```
bool CNTV2SignalRouter::IsSDIOutputWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is an SDI Output widget.
```

<a id="sym-429880"></a>

## CNTV2SignalRouter::Is3GSDIWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 464 · prototype

```
bool CNTV2SignalRouter::Is3GSDIWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is a 3G SDI widget.
```

<a id="sym-429881"></a>

## CNTV2SignalRouter::Is12GSDIWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 470 · prototype

```
bool CNTV2SignalRouter::Is12GSDIWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is a 12G SDI widget.
```

<a id="sym-429882"></a>

## CNTV2SignalRouter::IsDualLinkWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 476 · prototype

```
bool CNTV2SignalRouter::IsDualLinkWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is a Dual Link widget.
```

<a id="sym-429883"></a>

## CNTV2SignalRouter::IsDualLinkInWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 482 · prototype

```
bool CNTV2SignalRouter::IsDualLinkInWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is a Dual Link Input widget.
```

<a id="sym-429884"></a>

## CNTV2SignalRouter::IsDualLinkOutWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 488 · prototype

```
bool CNTV2SignalRouter::IsDualLinkOutWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is a Dual Link Output widget.
```

<a id="sym-429885"></a>

## CNTV2SignalRouter::IsHDMIWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 494 · prototype

```
bool CNTV2SignalRouter::IsHDMIWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is an HDMI widget.
```

<a id="sym-429886"></a>

## CNTV2SignalRouter::IsHDMIInWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 500 · prototype

```
bool CNTV2SignalRouter::IsHDMIInWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is an HDMI Input widget.
```

<a id="sym-429887"></a>

## CNTV2SignalRouter::IsHDMIOutWidgetType

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 506 · prototype

```
bool CNTV2SignalRouter::IsHDMIOutWidgetType(const NTV2WidgetType inWidgetType)
```

Комментарий исходника

```
@param[in]	inWidgetType	Specifies the widget type of interest.
@return		True if the widget type is an HDMI Output widget.
```

<a id="sym-429888"></a>

## CNTV2SignalRouter::CompareConnections

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 516 · prototype

```
bool CNTV2SignalRouter::CompareConnections(const NTV2XptConnections & inLHS,const NTV2XptConnections & inRHS,NTV2XptConnections & outNew,NTV2XptConnections & outRemoved)
```

Комментарий исходника

```
@brief		Compares two sets of crosspoint connections.
@param[in]	inLHS		Specifies the input crosspoints.
@param[in]	inRHS		Specifies the crosspoint register values.
@param[out] outNew		Receives the new connections found in the RHS that aren't in the LHS.
@param[out] outRemoved	Receives the deleted connections not found in the RHS that are in the LHS.
@return		True if successful;	 otherwise false.
```

<a id="sym-429889"></a>

## CNTV2SignalRouter::CreateFromString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 530 · prototype

```
bool CNTV2SignalRouter::CreateFromString(const std::string & inString,NTV2XptConnections & outConnections)
```

Комментарий исходника

```
@brief		Decodes a given string into a map of crosspoint connections.
@param[in]	inString			Specifies the string to be parsed. It can contain the pnemonics that
CNTV2SignalRouter::PrintCode generates, or a simple C++ code snippet that contains
one or more "device.Connect(...)" calls.
@param[out] outConnections		Receives the connections from what is successfully parsed from the string.
It will be empty if this function fails.
@return		True if successful;	 otherwise false.
```

<a id="sym-429890"></a>

## CNTV2SignalRouter::CreateFromString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 540 · prototype

```
bool CNTV2SignalRouter::CreateFromString(const std::string & inString,CNTV2SignalRouter & outRouter)
```

Комментарий исходника

```
@brief		Sets the router from the given string.
@param[in]	inString		Specifies the string to be parsed.
@param[out] outRouter		The CNTV2SignalRouter to be cleared and set from what is parsed from the string.
It will be empty if this function fails.
@return		True if successful;	 otherwise false.
@see		CNTV2SignalRouter::PrintCode, CNTV2SignalRouter::ResetFromRegisters
```

<a id="sym-429891"></a>

## CNTV2SignalRouter::ToCodeString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 551 · prototype

```
bool CNTV2SignalRouter::ToCodeString(std::string & outCode,const NTV2XptConnections & inConnections,const PrintCodeConfig & inConfig=PrintCodeConfig ())
```

Комментарий исходника

```
@brief		Converts the given map of crosspoint connections into source code.
@param[out] outCode			Receives the generated source code.
@param[in]	inConnections	Receives the connections from what is successfully parsed from the string.
It will be empty if this function fails.
@param[in]	inConfig		Specifies how the source code will be generated.
If unspecified, uses the PrintCodeConfig's default settings.
@return		True if successful;	 otherwise false.
```

<a id="sym-429892"></a>

## CNTV2SignalRouter::IsInitialized

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 554 · prototype

```
bool CNTV2SignalRouter::IsInitialized(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429893"></a>

## CNTV2SignalRouter::Initialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 563 · prototype

```
bool CNTV2SignalRouter::Initialize(void)
```

Комментарий исходника

```
@brief		Explicitly allocates and initializes the Routing Expert singleton.
@return		True if successful;	 otherwise false.
@note		Normally, there is no need to call this function, as the Routing Expert singleton is
automatically allocated and initialized.
@see		CNTV2SignalRouter::Deinitialize
```

<a id="sym-429894"></a>

## CNTV2SignalRouter::Deinitialize

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 572 · prototype

```
bool CNTV2SignalRouter::Deinitialize(void)
```

Комментарий исходника

```
@brief		Explicitly deinitializes and deallocates the Routing Expert singleton.
@return		True if successful;	 otherwise false.
@note		Normally, there is no need to call this function, as the Routing Expert singleton is
automatically deinitialized and deallocated.
@see		CNTV2SignalRouter::Initialize
```

<a id="sym-429895"></a>

## GetFrameStoreInputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 582 · prototype

```
AJAExport NTV2InputXptID GetFrameStoreInputXptFromChannel(const NTV2Channel inFrameStore,const bool inIsBInput=false)
```

Комментарий исходника

```
@return		The appropriate ::NTV2InputXptID for the given FrameStore, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inFrameStore	Specifies the FrameStore of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inIsBInput		Specify true to obtain the "B" input crosspoint (for dual-link). Defaults to false (the "A" input crosspoint).
```

<a id="sym-429896"></a>

## GetCSCInputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 589 · prototype

```
AJAExport NTV2InputXptID GetCSCInputXptFromChannel(const NTV2Channel inCSC,const bool inIsKeyInput=false)
```

Комментарий исходника

```
@return		The appropriate ::NTV2InputXptID for the given color space converter (CSC) widget, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inCSC			Specifies the CSC of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inIsKeyInput	Specify true to obtain the key (alpha) input crosspoint. Defaults to false (the video input crosspoint).
```

<a id="sym-429897"></a>

## GetLUTInputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 595 · prototype

```
AJAExport NTV2InputXptID GetLUTInputXptFromChannel(const NTV2Channel inLUT)
```

Комментарий исходника

```
@return		The appropriate ::NTV2InputXptID for the given LUT widget, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inLUT			Specifies the LUT of interest, expressed as an ::NTV2Channel (a zero-based index value).
```

<a id="sym-429898"></a>

## GetDLInInputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 602 · prototype

```
AJAExport NTV2InputXptID GetDLInInputXptFromChannel(const NTV2Channel inChannel,const bool inLinkB=false)
```

Комментарий исходника

```
@return		The appropriate ::NTV2InputXptID for the given Dual-Link Input widget, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inChannel		Specifies the Dual-Link Input converter of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inLinkB			Specifies whether to return the A or the B link crosspoint ID. Defaults to the A link crosspoint.
```

<a id="sym-429899"></a>

## GetDLOutInputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 608 · prototype

```
AJAExport NTV2InputXptID GetDLOutInputXptFromChannel(const NTV2Channel inDLOutWidget)
```

Комментарий исходника

```
@return		The appropriate ::NTV2InputXptID for the given Dual Link Output widget, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inDLOutWidget		Specifies the Dual Link Output of interest, expressed as an ::NTV2Channel (a zero-based index value).
```

<a id="sym-429900"></a>

## GetCSCOutputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 617 · prototype

```
AJAExport NTV2OutputXptID GetCSCOutputXptFromChannel(const NTV2Channel inCSC,const bool inIsKey=false,const bool inIsRGB=false)
```

Комментарий исходника

```
@return		The appropriate NTV2OutputCrosspointID for the given color space converter (CSC) widget, or ::NTV2_OUTPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inCSC			Specifies the CSC of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inIsKey			Specify true to obtain the key (alpha) output crosspoint. Defaults to false (the video output crosspoint).
@param[in]	inIsRGB			Specify true to obtain the RGB video output crosspoint. Defaults to false (the YUV video output crosspoint).
Ignored if true passed to inIsKey.
```

<a id="sym-429901"></a>

## GetLUTOutputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 623 · prototype

```
AJAExport NTV2OutputXptID GetLUTOutputXptFromChannel(const NTV2Channel inLUT)
```

Комментарий исходника

```
@return		The appropriate NTV2OutputCrosspointID for the given LUT widget.
@param[in]	inLUT			Specifies the LUT of interest, expressed as an ::NTV2Channel (a zero-based index value).
```

<a id="sym-429902"></a>

## GetFrameStoreOutputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 631 · prototype

```
AJAExport NTV2OutputXptID GetFrameStoreOutputXptFromChannel(const NTV2Channel inFrameStore,const bool inIsRGB=false,const bool inIs425=false)
```

Комментарий исходника

```
@return		The appropriate NTV2OutputCrosspointID for the given FrameStore, or ::NTV2_OUTPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inFrameStore	Specifies the FrameStore of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inIsRGB			Specify true to obtain the RGB output crosspoint. Defaults to false (the YUV output crosspoint).
@param[in]	inIs425			Specify true to obtain the 425 output crosspoint. Defaults to false (the normal non-425 output crosspoint).
```

<a id="sym-429903"></a>

## GetInputSourceOutputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 645 · prototype

```
AJAExport NTV2OutputXptID GetInputSourceOutputXpt(const NTV2InputSource inInputSource,const bool inIsSDI_DS2=false,const bool inIsHDMI_RGB=false,const UWord inHDMI_Quadrant=0)
```

Комментарий исходника

```
@return		The appropriate ::NTV2OutputCrosspointID for the given ::NTV2InputSource, or ::NTV2_OUTPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inInputSource	Specifies the NTV2InputSource of interest.
@param[in]	inIsSDI_DS2		Specify true to obtain the DS2 output crosspoint (for SDI input sources).
Defaults to false (the DS1 output crosspoint).
Ignored for non-SDI input sources.
@param[in]	inIsHDMI_RGB	Specify true to obtain the RGB output crosspoint (for HDMI input sources).
Defaults to false (the YUV output crosspoint).
Ignored for non-HDMI input sources.
@param[in]	inHDMI_Quadrant Specifies the 4K/UHD quadrant of interest (for HDMI input sources), where 0=upperLeft, 1=upperRight, 2=lowerLeft, 3=lowerRight.
Defaults to 0 (upperLeft). Ignored for non-HDMI input sources.
```

<a id="sym-429904"></a>

## GetSDIInputOutputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 653 · prototype

```
AJAExport NTV2OutputXptID GetSDIInputOutputXptFromChannel(const NTV2Channel inSDIInput,const bool inIsDS2=false)
```

Комментарий исходника

```
@return		The appropriate SDI input's ::NTV2OutputCrosspointID for the given SDI Input, or ::NTV2_OUTPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inSDIInput		Specifies the SDI Input widget of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inIsDS2			Specify true to obtain the DS2 output crosspoint. Defaults to false (the DS1 output crosspoint).
```

<a id="sym-429905"></a>

## GetDLOutOutputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 660 · prototype

```
AJAExport NTV2OutputXptID GetDLOutOutputXptFromChannel(const NTV2Channel inDLOutput,const bool inIsLinkB=false)
```

Комментарий исходника

```
@return		The ::NTV2OutputCrosspointID for the given Dual Link Output, or ::NTV2_OUTPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inDLOutput		Specifies the Dual-Link Output widget of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inIsLinkB		Specify true to obtain the DS2 output crosspoint. Defaults to false (the DS1 output crosspoint).
```

<a id="sym-429906"></a>

## GetDLInOutputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 666 · prototype

```
AJAExport NTV2OutputXptID GetDLInOutputXptFromChannel(const NTV2Channel inDLInput)
```

Комментарий исходника

```
@return		The appropriate ::NTV2OutputCrosspointID for the given Dual Link Input, or ::NTV2_OUTPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inDLInput		Specifies the Dual-Link Input widget of interest, expressed as an ::NTV2Channel (a zero-based index value).
```

<a id="sym-429907"></a>

## GetOutputDestInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 678 · prototype

```
AJAExport NTV2InputXptID GetOutputDestInputXpt(const NTV2OutputDestination inOutputDest,const bool inIsSDI_DS2=false,const UWord inHDMI_Quadrant=99)
```

Комментарий исходника

```
@return		The appropriate ::NTV2InputXptID for the given ::NTV2OutputDestination, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inOutputDest	Specifies the ::NTV2OutputDestination of interest.
@param[in]	inIsSDI_DS2		Specify true to obtain the DS2 input crosspoint (SDI output destinations only). Defaults to false (the DS1 input).
Ignored for non-SDI output destinations.
@param[in]	inHDMI_Quadrant Specifies the 4K/UHD quadrant of interest (for HDMI output destinations),
where 0=upperLeft, 1=upperRight, 2=lowerLeft, 3=lowerRight.
Values above 3 are deemed to be non-4K/UHD (the default).
Ignored for non-HDMI output destinations.
```

<a id="sym-429908"></a>

## GetSDIOutputInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 685 · prototype

```
AJAExport NTV2InputXptID GetSDIOutputInputXpt(const NTV2Channel inSDIOutput,const bool inIsDS2=false)
```

Комментарий исходника

```
@return		The appropriate ::NTV2InputXptID for the given SDI Output, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inSDIOutput		Specifies the SDI Output widget of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inIsDS2			Specify true to obtain the DS2 input crosspoint. Defaults to false (the DS1 input).
```

<a id="sym-429909"></a>

## GetMixerOutputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 693 · prototype

```
AJAExport NTV2OutputXptID GetMixerOutputXptFromChannel(const NTV2Channel inChannel,const bool inIsKey=false)
```

Комментарий исходника

```
@return		The appropriate mixer's ::NTV2OutputCrosspointID for the given ::NTV2Channel, or ::NTV2_OUTPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inChannel		Specifies the ::NTV2Channel of interest. Mixer 1 is used for channels 1 & 2, mixer 2 for channels 3 & 4, etc.
@param[in]	inIsKey			Specify true to obtain the key output crosspoint. Defaults to false (the video output crosspoint).
@see		::GetMixerFGInputXpt, ::GetMixerBGInputXpt, \ref widget_mixkey
```

<a id="sym-429910"></a>

## GetMixerFGInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 701 · prototype

```
AJAExport NTV2InputXptID GetMixerFGInputXpt(const NTV2Channel inChannel,const bool inIsKey=false)
```

Комментарий исходника

```
@return		The appropriate mixer's foreground ::NTV2InputXptID for the given ::NTV2Channel, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inChannel		Specifies the ::NTV2Channel of interest. Mixer 1 is used for channels 1 & 2, mixer 2 for channels 3 & 4, etc.
@param[in]	inIsKey			Specify true to obtain the key input crosspoint. Defaults to false (the video input).
@see		::GetMixerBGInputXpt, ::GetMixerOutputXptFromChannel, \ref widget_mixkey
```

<a id="sym-429911"></a>

## GetMixerBGInputXpt

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 709 · prototype

```
AJAExport NTV2InputXptID GetMixerBGInputXpt(const NTV2Channel inChannel,const bool inIsKey=false)
```

Комментарий исходника

```
@return		The appropriate mixer's background ::NTV2InputXptID for the given ::NTV2Channel, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inChannel		Specifies the ::NTV2Channel of interest. Mixer 1 is used for channels 1 & 2, mixer 2 for channels 3 & 4, etc.
@param[in]	inIsKey			Specify true to obtain the key input crosspoint. Defaults to false (the video input).
@see		::GetMixerFGInputXpt, ::GetMixerOutputXptFromChannel, \ref widget_mixkey
```

<a id="sym-429912"></a>

## GetTSIMuxInputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 716 · prototype

```
AJAExport NTV2InputXptID GetTSIMuxInputXptFromChannel(const NTV2Channel inTSIMuxer,const bool inLinkB=false)
```

Комментарий исходника

```
@return		The appropriate ::NTV2InputXptID for the given TSI Muxer widget, or ::NTV2_INPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inTSIMuxer		Specifies the 425Mux widget of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inLinkB			Specify true to obtain the "B" input crosspoint. Defaults to false, the "A" input.
```

<a id="sym-429913"></a>

## GetTSIMuxOutputXptFromChannel

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 724 · prototype

```
AJAExport NTV2OutputXptID GetTSIMuxOutputXptFromChannel(const NTV2Channel inTSIMuxer,const bool inLinkB=false,const bool inIsRGB=false)
```

Комментарий исходника

```
@return		The appropriate ::NTV2OutputXptID for the given TSI Muxer, or ::NTV2_OUTPUT_CROSSPOINT_INVALID upon failure.
@param[in]	inTSIMuxer		Specifies the 425Mux widget of interest, expressed as an ::NTV2Channel (a zero-based index value).
@param[in]	inLinkB			Specify true to obtain the "B" output crosspoint. Defaults to false, the "A" output.
@param[in]	inIsRGB			Specify true to obtain the RGB output crosspoint. Defaults to false, the YUV output.
```

<a id="sym-429914"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2signalrouter.h, строка 728 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & inOutStream,const CNTV2SignalRouter & inObj)
```

Комментарий исходника

```
Stream operators
```

<a id="sym-429915"></a>

## CNTV2SpiFlash::CNTV2SpiFlash

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 27 · function

```
CNTV2SpiFlash::CNTV2SpiFlash(bool verbose=false)
```

AST · строки 27–27

```
27 Инициализирует — : mVerbose(verbose)
27 Пустое тело функции.
```

<a id="sym-429916"></a>

## CNTV2SpiFlash::~CNTV2SpiFlash

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 28 · function

```
CNTV2SpiFlash::~CNTV2SpiFlash()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-429917"></a>

## CNTV2SpiFlash::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 30 · prototype

```
bool CNTV2SpiFlash::Read(const uint32_t address,std::vector<uint8_t> & data,uint32_t maxBytes=1)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-429918"></a>

## CNTV2SpiFlash::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 31 · prototype

```
bool CNTV2SpiFlash::Write(const uint32_t address,const std::vector<uint8_t> data,uint32_t maxBytes=1)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-429919"></a>

## CNTV2SpiFlash::Erase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 32 · prototype

```
bool CNTV2SpiFlash::Erase(const uint32_t address,uint32_t bytes)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-429920"></a>

## CNTV2SpiFlash::Verify

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 33 · prototype

```
bool CNTV2SpiFlash::Verify(const uint32_t address,const std::vector<uint8_t> & dataWritten)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-429921"></a>

## CNTV2SpiFlash::Size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 34 · prototype

```
uint32_t CNTV2SpiFlash::Size(SpiFlashSection sectionID=SPI_FLASH_SECTION_TOTAL)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-429922"></a>

## CNTV2SpiFlash::Offset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 35 · prototype

```
uint32_t CNTV2SpiFlash::Offset(SpiFlashSection sectionID=SPI_FLASH_SECTION_TOTAL)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-429923"></a>

## CNTV2SpiFlash::SetVerbosity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 36 · function

```
void CNTV2SpiFlash::SetVerbosity(bool verbose)
```

Выполняет присваивание mVerbose из verbose. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в mVerbose значение verbose
```

<a id="sym-429924"></a>

## CNTV2SpiFlash::GetVerbosity

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 37 · function

```
bool CNTV2SpiFlash::GetVerbosity()
```

AST · строки 37–37

```
37 Возвращает mVerbose
```

<a id="sym-429925"></a>

## CNTV2SpiFlash::DeviceSupported

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 39 · function

```
bool CNTV2SpiFlash::DeviceSupported(NTV2DeviceID deviceId)
```

AST · строки 39–39

```
39 Операция — (void)deviceId
39 Возвращает false
```

<a id="sym-429926"></a>

## CNTV2AxiSpiFlash::CNTV2AxiSpiFlash

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 48 · prototype

```
CNTV2AxiSpiFlash::CNTV2AxiSpiFlash(int index=0,bool verbose=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-429927"></a>

## CNTV2AxiSpiFlash::~CNTV2AxiSpiFlash

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 49 · prototype

```
CNTV2AxiSpiFlash::~CNTV2AxiSpiFlash()
```

Реализация для этой записи пока не установлена.

<a id="sym-429928"></a>

## CNTV2AxiSpiFlash::Read

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 52 · prototype

```
bool CNTV2AxiSpiFlash::Read(const uint32_t address,std::vector<uint8_t> & data,uint32_t maxBytes=1)
```

Комментарий исходника

```
common flash interface
```

<a id="sym-429929"></a>

## CNTV2AxiSpiFlash::Write

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 53 · prototype

```
bool CNTV2AxiSpiFlash::Write(const uint32_t address,const std::vector<uint8_t> data,uint32_t maxBytes=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-429930"></a>

## CNTV2AxiSpiFlash::Erase

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 54 · prototype

```
bool CNTV2AxiSpiFlash::Erase(const uint32_t address,uint32_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-429931"></a>

## CNTV2AxiSpiFlash::Verify

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 55 · prototype

```
bool CNTV2AxiSpiFlash::Verify(const uint32_t address,const std::vector<uint8_t> & dataWritten)
```

Реализация для этой записи пока не установлена.

<a id="sym-429932"></a>

## CNTV2AxiSpiFlash::Size

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 56 · prototype

```
uint32_t CNTV2AxiSpiFlash::Size(SpiFlashSection sectionID=SPI_FLASH_SECTION_TOTAL)
```

Реализация для этой записи пока не установлена.

<a id="sym-429933"></a>

## CNTV2AxiSpiFlash::Offset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 57 · prototype

```
uint32_t CNTV2AxiSpiFlash::Offset(SpiFlashSection sectionID=SPI_FLASH_SECTION_TOTAL)
```

Реализация для этой записи пока не установлена.

<a id="sym-429934"></a>

## CNTV2AxiSpiFlash::DeviceSupported

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 58 · prototype

```
bool CNTV2AxiSpiFlash::DeviceSupported(NTV2DeviceID deviceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-429935"></a>

## CNTV2AxiSpiFlash::NTV2DeviceOk

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 62 · prototype

```
bool CNTV2AxiSpiFlash::NTV2DeviceOk()
```

Реализация для этой записи пока не установлена.

<a id="sym-429936"></a>

## CNTV2AxiSpiFlash::SpiReset

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 64 · prototype

```
void CNTV2AxiSpiFlash::SpiReset()
```

Реализация для этой записи пока не установлена.

<a id="sym-429937"></a>

## CNTV2AxiSpiFlash::SpiResetFifos

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 65 · prototype

```
bool CNTV2AxiSpiFlash::SpiResetFifos()
```

Реализация для этой записи пока не установлена.

<a id="sym-429938"></a>

## CNTV2AxiSpiFlash::SpiEnableWrite

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 66 · prototype

```
void CNTV2AxiSpiFlash::SpiEnableWrite(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-429939"></a>

## CNTV2AxiSpiFlash::SpiSendFIFOData

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 67 · prototype

```
void CNTV2AxiSpiFlash::SpiSendFIFOData()
```

Реализация для этой записи пока не установлена.

<a id="sym-429940"></a>

## CNTV2AxiSpiFlash::SpiTransfer

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 68 · prototype

```
bool CNTV2AxiSpiFlash::SpiTransfer(std::vector<uint8_t> commandSequence,const std::vector<uint8_t> inputData,std::vector<uint8_t> & outputData,uint32_t maxByteCutoff=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-429941"></a>

## CNTV2AxiSpiFlash::FlashDeviceInfo

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 72 · prototype

```
bool CNTV2AxiSpiFlash::FlashDeviceInfo(uint8_t & manufactureID,uint8_t & memInerfaceType,uint8_t & memDensity,uint8_t & sectorArchitecture,uint8_t & familyID)
```

Реализация для этой записи пока не установлена.

<a id="sym-429942"></a>

## CNTV2AxiSpiFlash::FlashReadConfig

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 75 · prototype

```
bool CNTV2AxiSpiFlash::FlashReadConfig(uint8_t & configValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-429943"></a>

## CNTV2AxiSpiFlash::FlashReadStatus

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 76 · prototype

```
bool CNTV2AxiSpiFlash::FlashReadStatus(uint8_t & statusValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-429944"></a>

## CNTV2AxiSpiFlash::FlashReadBankAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 77 · prototype

```
bool CNTV2AxiSpiFlash::FlashReadBankAddress(uint8_t & bankAddressVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-429945"></a>

## CNTV2AxiSpiFlash::FlashWriteBankAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 78 · prototype

```
bool CNTV2AxiSpiFlash::FlashWriteBankAddress(const uint8_t bankAddressVal)
```

Реализация для этой записи пока не установлена.

<a id="sym-429946"></a>

## CNTV2AxiSpiFlash::FlashFixAddress

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2spiinterface.h, строка 80 · prototype

```
void CNTV2AxiSpiFlash::FlashFixAddress(const uint32_t address,std::vector<uint8_t> & commandSequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-429947"></a>

## CNTV2SupportLogger::CNTV2SupportLogger

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 38 · prototype

```
CNTV2SupportLogger::CNTV2SupportLogger(CNTV2Card & card,NTV2SupportLoggerSections sections=NTV2_SupportLoggerSectionsAll)
```

Комментарий исходника

```
@brief		Construct from CNTV2Card instance.
@param[in]	card		Specifies the CNTV2Card instance of the device to be logged. The instance should already be open.
@param[in]	sections	Optionally specifies which sections to include in the log. Defaults to all sections.
```

<a id="sym-429948"></a>

## CNTV2SupportLogger::CNTV2SupportLogger

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 47 · prototype

```
CNTV2SupportLogger::CNTV2SupportLogger(UWord cardIndex=0,NTV2SupportLoggerSections sections=NTV2_SupportLoggerSectionsAll)
```

Комментарий исходника

```
@brief		Default constructor.
@param[in]	cardIndex	Optionally specifies the zero-based index of the CNTV2Card device to be logged.
Defaults to zero, the first device found.
@param[in]	sections	Optionally specifies which sections to include in the log. Defaults to all sections.
```

<a id="sym-429949"></a>

## CNTV2SupportLogger::~CNTV2SupportLogger

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 50 · prototype

```
CNTV2SupportLogger::~CNTV2SupportLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-429950"></a>

## CNTV2SupportLogger::Version

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 52 · prototype

```
int CNTV2SupportLogger::Version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-429951"></a>

## CNTV2SupportLogger::PrependToSection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 59 · prototype

```
void CNTV2SupportLogger::PrependToSection(uint32_t section,const std::string & sectionData)
```

Комментарий исходника

```
@brief		Prepends arbitrary string data to my support log, ahead of a given section.
@param[in]	section			Specifies the NTV2SupportLoggerSection to prepend.
@param[in]	sectionData		Specifies the text data to prepend.
```

<a id="sym-429952"></a>

## CNTV2SupportLogger::AppendToSection

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 66 · prototype

```
void CNTV2SupportLogger::AppendToSection(uint32_t section,const std::string & sectionData)
```

Комментарий исходника

```
@brief		Appends arbitrary string data to my support log, after a given section.
@param[in]	section			Specifies the NTV2SupportLoggerSection to append.
@param[in]	sectionData		Specifies the text data to append.
```

<a id="sym-429953"></a>

## CNTV2SupportLogger::AddHeader

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 73 · prototype

```
void CNTV2SupportLogger::AddHeader(const std::string & sectionName,const std::string & sectionData)
```

Комментарий исходника

```
@brief		Adds header text to my log.
@param[in]	sectionName		Specifies the section name.
@param[in]	sectionData		Specifies the header text.
```

<a id="sym-429954"></a>

## CNTV2SupportLogger::AddFooter

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 80 · prototype

```
void CNTV2SupportLogger::AddFooter(const std::string & sectionName,const std::string & sectionData)
```

Комментарий исходника

```
@brief		Adds footer text to my log.
@param[in]	sectionName		Specifies the section name.
@param[in]	sectionData		Specifies the footer text.
```

<a id="sym-429955"></a>

## CNTV2SupportLogger::ToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 82 · prototype

```
std::string CNTV2SupportLogger::ToString(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429956"></a>

## CNTV2SupportLogger::ToString

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 88 · prototype

```
void CNTV2SupportLogger::ToString(std::string & outString) const
```

Комментарий исходника

```
@brief		Writes my support log into a string object.
@param[out] outString	Receives my entire support log as a standard string, replacing its contents.
```

<a id="sym-429957"></a>

## CNTV2SupportLogger::LoadFromLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 90 · prototype

```
bool CNTV2SupportLogger::LoadFromLog(const std::string & inLogFilePath,const bool bForceLoad)
```

Реализация для этой записи пока не установлена.

<a id="sym-429958"></a>

## CNTV2SupportLogger::FetchInfoLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 94 · prototype

```
void CNTV2SupportLogger::FetchInfoLog(std::ostringstream & oss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429959"></a>

## CNTV2SupportLogger::FetchRegisterLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 95 · prototype

```
void CNTV2SupportLogger::FetchRegisterLog(std::ostringstream & oss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429960"></a>

## CNTV2SupportLogger::FetchAutoCirculateLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 96 · prototype

```
void CNTV2SupportLogger::FetchAutoCirculateLog(std::ostringstream & oss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429961"></a>

## CNTV2SupportLogger::FetchAudioLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 97 · prototype

```
void CNTV2SupportLogger::FetchAudioLog(std::ostringstream & oss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429962"></a>

## CNTV2SupportLogger::FetchRoutingLog

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 98 · prototype

```
void CNTV2SupportLogger::FetchRoutingLog(std::ostringstream & oss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429963"></a>

## CNTV2SupportLogger::InventLogFilePathAndName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 110 · prototype

```
std::string CNTV2SupportLogger::InventLogFilePathAndName(CNTV2Card & inDevice,std::string inPrefix="aja_supportlog",std::string inExtension="log")
```

Реализация для этой записи пока не установлена.

<a id="sym-429964"></a>

## CNTV2SupportLogger::DumpDeviceSDRAM

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 113 · prototype

```
bool CNTV2SupportLogger::DumpDeviceSDRAM(CNTV2Card & inDevice,const std::string & inFilePath,std::ostream & msgStream)
```

Реализация для этой записи пока не установлена.

<a id="sym-429965"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2supportlogger.h, строка 125 · prototype

```
AJAExport std::ostream & operator <<(std::ostream & outStream,const CNTV2SupportLogger & inData)
```

Комментарий исходника

```
@brief		Writes a given CNTV2SupportLogger's text into the given output stream.
@param		outStream		Specifies the output stream to be written.
@param[in]	inData			Specifies the CNTV2SupportLogger.
@return		A reference to the same output stream that was specified in "outStream".
```

<a id="sym-429966"></a>

## CNTV2Task::CNTV2Task

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 26 · prototype

```
CNTV2Task::CNTV2Task()
```

Комментарий исходника

```
constructors
```

<a id="sym-429967"></a>

## CNTV2Task::CNTV2Task

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 27 · prototype

```
CNTV2Task::CNTV2Task(const CNTV2Task & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-429968"></a>

## CNTV2Task::~CNTV2Task

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 28 · prototype

```
CNTV2Task::~CNTV2Task()
```

Реализация для этой записи пока не установлена.

<a id="sym-429969"></a>

## CNTV2Task::Init

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 31 · prototype

```
AJA_VIRTUAL void CNTV2Task::Init()
```

Комментарий исходника

```
initialize the task list
```

<a id="sym-429970"></a>

## CNTV2Task::Clear

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 34 · prototype

```
AJA_VIRTUAL void CNTV2Task::Clear()
```

Комментарий исходника

```
clear the task list
```

<a id="sym-429971"></a>

## CNTV2Task::AddRegisterWriteTask

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 37 · prototype

```
AJA_VIRTUAL AutoCircGenericTask * CNTV2Task::AddRegisterWriteTask(ULWord registerNum,ULWord registerValue,ULWord registerMask=0xffffffff,ULWord registerShift=0)
```

Комментарий исходника

```
add a frame synchronized register write
```

<a id="sym-429972"></a>

## CNTV2Task::AddRegisterReadTask

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 43 · prototype

```
AJA_VIRTUAL AutoCircGenericTask * CNTV2Task::AddRegisterReadTask(ULWord registerNum,ULWord registerMask=0xffffffff,ULWord registerShift=0)
```

Комментарий исходника

```
add a frame synchronized register read
```

<a id="sym-429973"></a>

## CNTV2Task::AddTimeCodeWriteTask

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 48 · prototype

```
AJA_VIRTUAL AutoCircGenericTask * CNTV2Task::AddTimeCodeWriteTask(RP188_STRUCT * pTCInOut1=NULL,RP188_STRUCT * pTCInOut2=NULL,RP188_STRUCT * pLTCEmbedded=NULL,RP188_STRUCT * pLTCAnalog=NULL,RP188_STRUCT * pLTCEmbedded2=NULL,RP188_STRUCT * pLTCAnalog2=NULL,RP188_STRUCT * pTCInOut3=NULL,RP188_STRUCT * pTCInOut4=NULL,RP188_STRUCT * pTCInOut5=NULL,RP188_STRUCT * pTCInOut6=NULL,RP188_STRUCT * pTCInOut7=NULL,RP188_STRUCT * pTCInOut8=NULL)
```

Комментарий исходника

```
add time code write
```

<a id="sym-429974"></a>

## CNTV2Task::AddTimeCodeReadTask

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 62 · prototype

```
AJA_VIRTUAL AutoCircGenericTask * CNTV2Task::AddTimeCodeReadTask()
```

Комментарий исходника

```
add time code read
```

<a id="sym-429975"></a>

## CNTV2Task::GetTask

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 65 · prototype

```
AJA_VIRTUAL AutoCircGenericTask * CNTV2Task::GetTask(ULWord index)
```

Комментарий исходника

```
get a task by index
```

<a id="sym-429976"></a>

## CNTV2Task::GetTask

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 66 · prototype

```
AJA_VIRTUAL const AutoCircGenericTask & CNTV2Task::GetTask(const ULWord index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-429977"></a>

## CNTV2Task::GetNumTasks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 69 · prototype

```
AJA_VIRTUAL ULWord CNTV2Task::GetNumTasks(void) const
```

Комментарий исходника

```
get the current number of tasks
```

<a id="sym-429978"></a>

## CNTV2Task::GetMaxTasks

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 72 · prototype

```
AJA_VIRTUAL ULWord CNTV2Task::GetMaxTasks(void) const
```

Комментарий исходника

```
get the maximum number of tasks
```

<a id="sym-429979"></a>

## CNTV2Task::GetTaskStruct

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 75 · prototype

```
AJA_VIRTUAL PAUTOCIRCULATE_TASK_STRUCT CNTV2Task::GetTaskStruct()
```

Комментарий исходника

```
get a pointer to the task structure for TransferWithAutoCirculate_Ex2
```

<a id="sym-429980"></a>

## CNTV2Task::operator =

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 78 · prototype

```
AJA_VIRTUAL CNTV2Task & CNTV2Task::operator =(const CNTV2Task & other)
```

Комментарий исходника

```
operators
```

<a id="sym-429981"></a>

## CNTV2Task::operator AUTOCIRCULATE_TASK_STRUCT

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 79 · function

```
AJA_VIRTUAL CNTV2Task::operator AUTOCIRCULATE_TASK_STRUCT() const
```

Границы Ctags · строки 79–79

```
79 Возвращает m_AutoCircTask
```

<a id="sym-429982"></a>

## CNTV2Task::operator PAUTOCIRCULATE_TASK_STRUCT

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 80 · function

```
AJA_VIRTUAL CNTV2Task::operator PAUTOCIRCULATE_TASK_STRUCT()
```

Применяет унарный оператор & к m_AutoCircTask и возвращает результат.

Границы Ctags · строки 80–80

```
80 Возвращает &m_AutoCircTask
```

<a id="sym-429983"></a>

## CNTV2Task::InitTaskArray

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 84 · prototype

```
bool CNTV2Task::InitTaskArray(AutoCircGenericTask * pTaskArray,ULWord numTasks)
```

Комментарий исходника

```
used internally and by the driver
```

<a id="sym-429984"></a>

## CNTV2Task::CopyTaskArray

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 85 · prototype

```
ULWord CNTV2Task::CopyTaskArray(AutoCircGenericTask * pDstArray,ULWord dstSize,ULWord dstMax,const AutoCircGenericTask * pSrcArray,ULWord srcSize,ULWord srcNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-429985"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 95 · prototype

```
std::ostream & operator <<(std::ostream & inOutStream,const AutoCircGenericTask & inObj)
```

Комментарий исходника

```
ostream operators
```

<a id="sym-429986"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 96 · prototype

```
std::ostream & operator <<(std::ostream & inOutStream,const CNTV2Task & inObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-429987"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 97 · prototype

```
std::ostream & operator <<(std::ostream & inOutStream,const AutoCircRegisterTask & inObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-429988"></a>

## operator <<

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2task.h, строка 98 · prototype

```
std::ostream & operator <<(std::ostream & inOutStream,const AutoCircTimeCodeTask & inObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-429989"></a>

## NTV2TestPatternGen::canDrawTestPattern

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 83 · prototype

```
bool NTV2TestPatternGen::canDrawTestPattern(const NTV2TestPatternSelect inPattern,const NTV2FormatDescriptor & inDesc)
```

Комментарий исходника

```
@param[in]	inPattern	Specifies the test pattern of interest.
@param[in]	inDesc		Specifies a description of the raster being used.
@return		True, if the given test pattern can be drawn for the given raster description.
```

<a id="sym-429990"></a>

## NTV2TestPatternGen::getTestPatternNames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 89 · prototype

```
NTV2TestPatternNames NTV2TestPatternGen::getTestPatternNames(void)
```

Комментарий исходника

```
@return		An ordered collection of strings containing the names of all available test patterns.
```

<a id="sym-429991"></a>

## NTV2TestPatternGen::getColorNames

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 94 · prototype

```
NTV2StringList NTV2TestPatternGen::getColorNames(void)
```

Комментарий исходника

```
@return		An ordered collection of strings containing the names of all available flat-field "web colors".
```

<a id="sym-429992"></a>

## NTV2TestPatternGen::findTestPatternByName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 100 · prototype

```
NTV2TestPatternSelect NTV2TestPatternGen::findTestPatternByName(const std::string & inName)
```

Комментарий исходника

```
@return		The test pattern that corresponds to the given name.
@param[in]	inName	Specifies the test pattern name. The search is done case-insensitively.
```

<a id="sym-429993"></a>

## NTV2TestPatternGen::findRGBColorByName

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 114 · prototype

```
ULWord NTV2TestPatternGen::findRGBColorByName(const std::string & inName)
```

Комментарий исходника

```
@return		The flat-field RGB "web color" value that corresponds to the given name.
The highest-order byte in the 32-bit result is 0x00; the next-lower byte
is the Red value (0-255); the next-lower byte is the Green value (0-255);
the lowest-order byte is the Blue value (0-255). A zero return value
means "not found".
@param[in]	inName	Specifies the "web color" name. The search is done case-insensitively.
@note		"Black" and "White" are not returned, as these are available as ordinary
test patterns NTV2_TestPatt_Black and NTV2_TestPatt_White, respectively.
@bug		As currently implemented and documented, this function only returns
8-bit deep color values.
```

<a id="sym-429994"></a>

## NTV2TestPatternGen::NTV2TestPatternGen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 123 · prototype

```
NTV2TestPatternGen::NTV2TestPatternGen()
```

Комментарий исходника

```
@{
```

<a id="sym-429995"></a>

## NTV2TestPatternGen::~NTV2TestPatternGen

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 124 · function

```
NTV2TestPatternGen::~NTV2TestPatternGen()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-429996"></a>

## NTV2TestPatternGen::DrawTestPattern

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 143 · prototype

```
bool NTV2TestPatternGen::DrawTestPattern(const std::string & inTPName,const NTV2FormatDescriptor & inFormatDesc,NTV2Buffer & inBuffer)
```

Комментарий исходника

```
@brief		Renders the given test pattern or color into a host raster buffer.
@param[in]	inTPName		Specifies the name of the test pattern or web color to be drawn.
@param[in]	inFormatDesc	Describes the raster memory.
@param		inBuffer		Specifies the host memory buffer to be written.
@note		If the format descriptor describes a "tall" or "taller" (VANC) raster geometry,
the first byte in the specified buffer is presumed to be the start of the VANC region.
@note		If my mSetDstVancBlack member is true, the buffer's VANC region will also be cleared
to legal black.
@return		True if successful;  otherwise false.
@bug		Needs planar pixel format implementations.
```

<a id="sym-429997"></a>

## NTV2TestPatternGen::DrawTestPattern

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 158 · prototype

```
bool NTV2TestPatternGen::DrawTestPattern(const NTV2TestPatternSelect inPattern,const NTV2FormatDescriptor & inFormatDesc,NTV2Buffer & inBuffer)
```

Комментарий исходника

```
@brief		Renders the given test pattern into a host raster buffer.
@param[in]	inPattern		Specifies the test pattern to be drawn.
@param[in]	inFormatDesc	Describes the raster memory.
@param		inBuffer		Specifies the host memory buffer to be written.
@note		If the format descriptor describes a "tall" or "taller" (VANC) geometry, the
first byte in the specified buffer is presumed to be the start of the VANC region.
@note		If my mSetDstVancBlack member is true, the buffer's VANC region will also be cleared
to legal black.
@return		True if successful;  otherwise false.
@bug		Needs planar pixel format implementations.
```

<a id="sym-429998"></a>

## NTV2TestPatternGen::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 166 · prototype

```
NTV2TestPatternGen::NTV2_DEPRECATED_f(bool DrawTestPattern (const NTV2TestPatternID tp,const NTV2FormatDesc & fd,NTV2TestPatBuffer & buf))
```

[Одноимённые определения макроса](macros.md#macro-1587)

Комментарий исходника

```
@deprecated	Use the DrawTestPattern method that requires an NTV2Buffer to specify the buffer to fill.
```

<a id="sym-429999"></a>

## NTV2TestPatternGen::NTV2_DEPRECATED_f

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 170 · prototype

```
NTV2TestPatternGen::NTV2_DEPRECATED_f(bool DrawTestPattern (const NTV2TestPatternID tp,const uint32_t w,const uint32_t h,const NTV2PixelFormat pf,NTV2TestPatBuffer & buf))
```

[Одноимённые определения макроса](macros.md#macro-1587)

Комментарий исходника

```
@deprecated	Use the DrawTestPattern method that requires an NTV2Buffer to specify the buffer to fill.
```

<a id="sym-430000"></a>

## NTV2TestPatternGen::getUseRGBSmpteRange

Plugins/Media/AjaMedia/Source/ThirdParty/AjaLib/ntv2lib-deploy/includes/ajantv2/includes/ntv2testpatterngen.h, строка 178 · function

```
bool NTV2TestPatternGen::getUseRGBSmpteRange(void) const
```

AST · строки 178–178

```
178 Возвращает mSetRGBSmpteRange
```

