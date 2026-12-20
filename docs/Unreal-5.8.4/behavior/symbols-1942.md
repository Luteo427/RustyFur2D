# Записи 1941001–1942000

[По модулям](README.md) · [Предыдущий том](symbols-1941.md) · [Следующий том](symbols-1943.md)

<a id="sym-1941001"></a>

## SteamNetworkingIdentity::GetSteamID64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 272 · prototype

```
uint64 SteamNetworkingIdentity::GetSteamID64() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941053)

<a id="sym-1941002"></a>

## SteamNetworkingIdentity::SetXboxPairwiseID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 274 · prototype

```
bool SteamNetworkingIdentity::SetXboxPairwiseID(const char * pszString)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941054)

<a id="sym-1941003"></a>

## SteamNetworkingIdentity::GetXboxPairwiseID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 275 · prototype

```
const char * SteamNetworkingIdentity::GetXboxPairwiseID() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941055)

<a id="sym-1941004"></a>

## SteamNetworkingIdentity::SetPSNID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 277 · prototype

```
void SteamNetworkingIdentity::SetPSNID(uint64 id)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941056)

<a id="sym-1941005"></a>

## SteamNetworkingIdentity::GetPSNID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 278 · prototype

```
uint64 SteamNetworkingIdentity::GetPSNID() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941057)

<a id="sym-1941006"></a>

## SteamNetworkingIdentity::SetIPAddr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 280 · prototype

```
void SteamNetworkingIdentity::SetIPAddr(const SteamNetworkingIPAddr & addr)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941058)

<a id="sym-1941007"></a>

## SteamNetworkingIdentity::GetIPAddr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 281 · prototype

```
const SteamNetworkingIPAddr * SteamNetworkingIdentity::GetIPAddr() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941059)

<a id="sym-1941008"></a>

## SteamNetworkingIdentity::SetIPv4Addr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 282 · prototype

```
void SteamNetworkingIdentity::SetIPv4Addr(uint32 nIPv4,uint16 nPort)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941060)

<a id="sym-1941009"></a>

## SteamNetworkingIdentity::GetIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 283 · prototype

```
uint32 SteamNetworkingIdentity::GetIPv4() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941061)

<a id="sym-1941010"></a>

## SteamNetworkingIdentity::GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 285 · prototype

```
ESteamNetworkingFakeIPType SteamNetworkingIdentity::GetFakeIPType() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941062)

<a id="sym-1941011"></a>

## SteamNetworkingIdentity::IsFakeIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 286 · function

```
bool SteamNetworkingIdentity::IsFakeIP() const
```

AST · строки 286–286

```
286 Возвращает GetFakeIPType() > k_ESteamNetworkingFakeIPType_NotFake
```

<a id="sym-1941012"></a>

## SteamNetworkingIdentity::SetLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 290 · prototype

```
void SteamNetworkingIdentity::SetLocalHost()
```

[Разбор связанной реализации](symbols-1942.md#sym-1941063)

Комментарий исходника

```
"localhost" is equivalent for many purposes to "anonymous."  Our remote
will identify us by the network address we use.
```

<a id="sym-1941013"></a>

## SteamNetworkingIdentity::IsLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 291 · prototype

```
bool SteamNetworkingIdentity::IsLocalHost() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941064)

<a id="sym-1941014"></a>

## SteamNetworkingIdentity::SetGenericString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 293 · prototype

```
bool SteamNetworkingIdentity::SetGenericString(const char * pszString)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941065)

<a id="sym-1941015"></a>

## SteamNetworkingIdentity::GetGenericString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 294 · prototype

```
const char * SteamNetworkingIdentity::GetGenericString() const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941066)

<a id="sym-1941016"></a>

## SteamNetworkingIdentity::SetGenericBytes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 296 · prototype

```
bool SteamNetworkingIdentity::SetGenericBytes(const void * data,size_t cbLen)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941067)

<a id="sym-1941017"></a>

## SteamNetworkingIdentity::GetGenericBytes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 297 · prototype

```
const uint8 * SteamNetworkingIdentity::GetGenericBytes(int & cbLen) const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941068)

<a id="sym-1941018"></a>

## SteamNetworkingIdentity::operator ==

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 300 · prototype

```
bool SteamNetworkingIdentity::operator ==(const SteamNetworkingIdentity & x) const
```

[Разбор связанной реализации](symbols-1942.md#sym-1941069)

Комментарий исходника

```
See if two identities are identical
```

<a id="sym-1941019"></a>

## SteamNetworkingIdentity::ToString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 308 · prototype

```
void SteamNetworkingIdentity::ToString(char * buf,size_t cbBuf) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1940.md#sym-1939362) · [вариант 2](symbols-1940.md#sym-1939367)

Комментарий исходника

```
Print to a human-readable string.  This is suitable for debug messages
or any other time you need to encode the identity as a string.  It has a
URL-like format (type:<type-data>).  Your buffer should be at least
k_cchMaxString bytes big to avoid truncation.

See also SteamNetworkingIPAddrRender
```

<a id="sym-1941020"></a>

## SteamNetworkingIdentity::ParseString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 315 · prototype

```
bool SteamNetworkingIdentity::ParseString(const char * pszStr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1940.md#sym-1939363) · [вариант 2](symbols-1940.md#sym-1939368)

Комментарий исходника

```
Parse back a string that was generated using ToString.  If we don't understand the
string, but it looks "reasonable" (it matches the pattern type:<type-data> and doesn't
have any funky characters, etc), then we will return true, and the type is set to
k_ESteamNetworkingIdentityType_UnknownType.  false will only be returned if the string
looks invalid.
```

<a id="sym-1941021"></a>

## SteamNetworkingMessage_t::Release

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 927 · prototype

```
void SteamNetworkingMessage_t::Release()
```

[Разбор связанной реализации](symbols-1942.md#sym-1941070)

Комментарий исходника

```
You MUST call this when you're done with the object,
to free up memory, etc.
```

<a id="sym-1941022"></a>

## SteamNetworkingMessage_t::GetSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 931 · function

```
uint32 SteamNetworkingMessage_t::GetSize() const
```

AST · строки 931–931

```
931 Возвращает m_cbSize
```

<a id="sym-1941023"></a>

## SteamNetworkingMessage_t::GetData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 932 · function

```
const void * SteamNetworkingMessage_t::GetData() const
```

AST · строки 932–932

```
932 Возвращает m_pData
```

<a id="sym-1941024"></a>

## SteamNetworkingMessage_t::GetChannel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 933 · function

```
int SteamNetworkingMessage_t::GetChannel() const
```

AST · строки 933–933

```
933 Возвращает m_nChannel
```

<a id="sym-1941025"></a>

## SteamNetworkingMessage_t::GetConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 934 · function

```
HSteamNetConnection SteamNetworkingMessage_t::GetConnection() const
```

AST · строки 934–934

```
934 Возвращает m_conn
```

<a id="sym-1941026"></a>

## SteamNetworkingMessage_t::GetConnectionUserData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 935 · function

```
int64 SteamNetworkingMessage_t::GetConnectionUserData() const
```

AST · строки 935–935

```
935 Возвращает m_nConnUserData
```

<a id="sym-1941027"></a>

## SteamNetworkingMessage_t::GetTimeReceived

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 936 · function

```
SteamNetworkingMicroseconds SteamNetworkingMessage_t::GetTimeReceived() const
```

AST · строки 936–936

```
936 Возвращает m_usecTimeReceived
```

<a id="sym-1941028"></a>

## SteamNetworkingMessage_t::GetMessageNumber

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 937 · function

```
int64 SteamNetworkingMessage_t::GetMessageNumber() const
```

AST · строки 937–937

```
937 Возвращает m_nMessageNumber
```

<a id="sym-1941029"></a>

## SteamNetworkingMessage_t::~SteamNetworkingMessage_t

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 945 · function

```
SteamNetworkingMessage_t::~SteamNetworkingMessage_t()
```

AST · строки 945–945

```
945 Пустое тело функции.
```

<a id="sym-1941030"></a>

## SteamNetworkingConfigValue_t::SetInt32

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1763 · function

```
void SteamNetworkingConfigValue_t::SetInt32(ESteamNetworkingConfigValue eVal,int32_t data)
```

AST · строки 1763–1768

```
1765 Записывает в m_eValue значение eVal
1766 Записывает в m_eDataType значение k_ESteamNetworkingConfig_Int32
1767 Записывает в m_val.m_int32 значение data
```

<a id="sym-1941031"></a>

## SteamNetworkingConfigValue_t::SetInt64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1769 · function

```
void SteamNetworkingConfigValue_t::SetInt64(ESteamNetworkingConfigValue eVal,int64_t data)
```

AST · строки 1769–1774

```
1771 Записывает в m_eValue значение eVal
1772 Записывает в m_eDataType значение k_ESteamNetworkingConfig_Int64
1773 Записывает в m_val.m_int64 значение data
```

<a id="sym-1941032"></a>

## SteamNetworkingConfigValue_t::SetFloat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1775 · function

```
void SteamNetworkingConfigValue_t::SetFloat(ESteamNetworkingConfigValue eVal,float data)
```

AST · строки 1775–1780

```
1777 Записывает в m_eValue значение eVal
1778 Записывает в m_eDataType значение k_ESteamNetworkingConfig_Float
1779 Записывает в m_val.m_float значение data
```

<a id="sym-1941033"></a>

## SteamNetworkingConfigValue_t::SetPtr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1781 · function

```
void SteamNetworkingConfigValue_t::SetPtr(ESteamNetworkingConfigValue eVal,void * data)
```

AST · строки 1781–1786

```
1783 Записывает в m_eValue значение eVal
1784 Записывает в m_eDataType значение k_ESteamNetworkingConfig_Ptr
1785 Записывает в m_val.m_ptr значение data
```

<a id="sym-1941034"></a>

## SteamNetworkingConfigValue_t::SetString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1787 · function

```
void SteamNetworkingConfigValue_t::SetString(ESteamNetworkingConfigValue eVal,const char * data)
```

AST · строки 1787–1792

```
1789 Записывает в m_eValue значение eVal
1790 Записывает в m_eDataType значение k_ESteamNetworkingConfig_Ptr
1791 Записывает в m_val.m_string значение data
```

<a id="sym-1941035"></a>

## CalculateSteamNetworkingPOPIDFromString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1836 · function

```
SteamNetworkingPOPID CalculateSteamNetworkingPOPIDFromString(const char * pszCode)
```

AST · строки 1836–1858

```
1848 Объявляет — SteamNetworkingPOPID result = (uint32)(uint8)pszCode[0] << 16U;
1849 Если ( result && pszCode[1] )
1851   Обновляет result операцией |= с ( (uint32)(uint8)pszCode[1] << 8U )
1852   Если ( pszCode[2] )
1854     Обновляет result операцией |= с (uint32)(uint8)pszCode[2] | ( (uint32)(uint8)pszCode[3] << 24U )
1857 Возвращает result
```

<a id="sym-1941036"></a>

## GetSteamNetworkingLocationPOPStringFromID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1864 · function

```
void GetSteamNetworkingLocationPOPStringFromID(SteamNetworkingPOPID id,char (& szCode)[N])
```

AST · строки 1864–1872

```
1866 Операция — static_assert( N >= 5, "Fixed-size buffer not big enough to hold SDR POP ID" );
1867 Записывает в szCode[0] значение char( id >> 16U )
1868 Записывает в szCode[1] значение char( id >> 8U )
1869 Записывает в szCode[2] значение char( id )
1870 Записывает в szCode[3] значение char( id >> 24U )
1871 Записывает в szCode[4] значение 0
```

<a id="sym-1941037"></a>

## SteamNetworkingPOPIDRender::SteamNetworkingPOPIDRender

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1882 · function

```
SteamNetworkingPOPIDRender::SteamNetworkingPOPIDRender(SteamNetworkingPOPID x)
```

Передаёт управление GetSteamNetworkingLocationPOPStringFromID с аргументами  x, buf . Сам вызов записан как отдельная инструкция.

AST · строки 1882–1882

```
1882 Вызывает GetSteamNetworkingLocationPOPStringFromID( x, buf )
```

<a id="sym-1941038"></a>

## SteamNetworkingPOPIDRender::c_str

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1883 · function

```
const char * SteamNetworkingPOPIDRender::c_str() const
```

AST · строки 1883–1883

```
1883 Возвращает buf
```

<a id="sym-1941039"></a>

## SteamNetworkingIPAddr::Clear

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1899 · function

```
void SteamNetworkingIPAddr::Clear()
```

AST · строки 1899–1899

```
1899 Вызывает memset( this, 0, sizeof(*this) )
```

<a id="sym-1941040"></a>

## SteamNetworkingIPAddr::IsIPv6AllZeros

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1900 · function

```
bool SteamNetworkingIPAddr::IsIPv6AllZeros() const
```

AST · строки 1900–1900

```
1900 Объявляет — const uint64 *q = (const uint64 *)m_ipv6;
1900 Возвращает q[0] == 0 && q[1] == 0
```

<a id="sym-1941041"></a>

## SteamNetworkingIPAddr::SetIPv6

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1901 · function

```
void SteamNetworkingIPAddr::SetIPv6(const uint8 * ipv6,uint16 nPort)
```

AST · строки 1901–1901

```
1901 Вызывает memcpy( m_ipv6, ipv6, 16 )
1901 Записывает в m_port значение nPort
```

<a id="sym-1941042"></a>

## SteamNetworkingIPAddr::SetIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1902 · function

```
void SteamNetworkingIPAddr::SetIPv4(uint32 nIP,uint16 nPort)
```

AST · строки 1902–1902

```
1902 Записывает в m_ipv4.m_8zeros значение 0
1902 Записывает в m_ipv4.m_0000 значение 0
1902 Записывает в m_ipv4.m_ffff значение 0xffff
1902 Записывает в m_ipv4.m_ip[0] значение uint8(nIP>>24)
1902 Записывает в m_ipv4.m_ip[1] значение uint8(nIP>>16)
1902 Записывает в m_ipv4.m_ip[2] значение uint8(nIP>>8)
1902 Записывает в m_ipv4.m_ip[3] значение uint8(nIP)
1902 Записывает в m_port значение nPort
```

<a id="sym-1941043"></a>

## SteamNetworkingIPAddr::IsIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1903 · function

```
bool SteamNetworkingIPAddr::IsIPv4() const
```

AST · строки 1903–1903

```
1903 Возвращает m_ipv4.m_8zeros == 0 && m_ipv4.m_0000 == 0 && m_ipv4.m_ffff == 0xffff
```

<a id="sym-1941044"></a>

## SteamNetworkingIPAddr::GetIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1904 · function

```
uint32 SteamNetworkingIPAddr::GetIPv4() const
```

AST · строки 1904–1904

```
1904 Возвращает IsIPv4() ? ( (uint32(m_ipv4.m_ip[0])<<24) | (uint32(m_ipv4.m_ip[1])<<16) | (uint32(m_ipv4.m_ip[2])<<8) | uint32(m_ipv4.m_ip[3]) ) : 0
```

<a id="sym-1941045"></a>

## SteamNetworkingIPAddr::SetIPv6LocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1905 · function

```
void SteamNetworkingIPAddr::SetIPv6LocalHost(uint16 nPort)
```

AST · строки 1905–1905

```
1905 Записывает в m_ipv4.m_8zeros значение 0
1905 Записывает в m_ipv4.m_0000 значение 0
1905 Записывает в m_ipv4.m_ffff значение 0
1905 Записывает в m_ipv6[12] значение 0
1905 Записывает в m_ipv6[13] значение 0
1905 Записывает в m_ipv6[14] значение 0
1905 Записывает в m_ipv6[15] значение 1
1905 Записывает в m_port значение nPort
```

<a id="sym-1941046"></a>

## SteamNetworkingIPAddr::IsLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1906 · function

```
bool SteamNetworkingIPAddr::IsLocalHost() const
```

AST · строки 1906–1906

```
1906 Возвращает ( m_ipv4.m_8zeros == 0 && m_ipv4.m_0000 == 0 && m_ipv4.m_ffff == 0 && m_ipv6[12] == 0 && m_ipv6[13] == 0 && m_ipv6[14] == 0 && m_ipv6[15] == 1 ) || ( GetIPv4() == 0x7f000001 )
```

<a id="sym-1941047"></a>

## SteamNetworkingIPAddr::operator ==

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1907 · function

```
bool SteamNetworkingIPAddr::operator ==(const SteamNetworkingIPAddr & x) const
```

AST · строки 1907–1907

```
1907 Возвращает memcmp( this, &x, sizeof(SteamNetworkingIPAddr) ) == 0
```

<a id="sym-1941048"></a>

## SteamNetworkingIdentity::Clear

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1909 · function

```
void SteamNetworkingIdentity::Clear()
```

AST · строки 1909–1909

```
1909 Вызывает memset( this, 0, sizeof(*this) )
```

<a id="sym-1941049"></a>

## SteamNetworkingIdentity::IsInvalid

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1910 · function

```
bool SteamNetworkingIdentity::IsInvalid() const
```

Результат определяет оператор == для левого операнда m_eType и правого операнда k_ESteamNetworkingIdentityType_Invalid.

AST · строки 1910–1910

```
1910 Возвращает m_eType == k_ESteamNetworkingIdentityType_Invalid
```

<a id="sym-1941050"></a>

## SteamNetworkingIdentity::SetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1911 · function

```
void SteamNetworkingIdentity::SetSteamID(CSteamID steamID)
```

AST · строки 1911–1911

```
1911 Вызывает SetSteamID64( steamID.ConvertToUint64() )
```

<a id="sym-1941051"></a>

## SteamNetworkingIdentity::GetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1912 · function

```
CSteamID SteamNetworkingIdentity::GetSteamID() const
```

AST · строки 1912–1912

```
1912 Возвращает CSteamID( GetSteamID64() )
```

<a id="sym-1941052"></a>

## SteamNetworkingIdentity::SetSteamID64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1913 · function

```
void SteamNetworkingIdentity::SetSteamID64(uint64 steamID)
```

AST · строки 1913–1913

```
1913 Записывает в m_eType значение k_ESteamNetworkingIdentityType_SteamID
1913 Записывает в m_cbSize значение sizeof( m_steamID64 )
1913 Записывает в m_steamID64 значение steamID
```

<a id="sym-1941053"></a>

## SteamNetworkingIdentity::GetSteamID64

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1914 · function

```
uint64 SteamNetworkingIdentity::GetSteamID64() const
```

AST · строки 1914–1914

```
1914 Возвращает m_eType == k_ESteamNetworkingIdentityType_SteamID ? m_steamID64 : 0
```

<a id="sym-1941054"></a>

## SteamNetworkingIdentity::SetXboxPairwiseID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1915 · function

```
bool SteamNetworkingIdentity::SetXboxPairwiseID(const char * pszString)
```

AST · строки 1915–1916

```
1915 Объявляет — size_t l = strlen( pszString );
1915 Если ( l < 1 || l >= sizeof(m_szXboxPairwiseID) )
1915   Возвращает false
1916 Записывает в m_eType значение k_ESteamNetworkingIdentityType_XboxPairwiseID
1916 Записывает в m_cbSize значение int(l+1)
1916 Вызывает memcpy( m_szXboxPairwiseID, pszString, m_cbSize )
1916 Возвращает true
```

<a id="sym-1941055"></a>

## SteamNetworkingIdentity::GetXboxPairwiseID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1917 · function

```
const char * SteamNetworkingIdentity::GetXboxPairwiseID() const
```

AST · строки 1917–1917

```
1917 Возвращает m_eType == k_ESteamNetworkingIdentityType_XboxPairwiseID ? m_szXboxPairwiseID : NULL
```

<a id="sym-1941056"></a>

## SteamNetworkingIdentity::SetPSNID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1918 · function

```
void SteamNetworkingIdentity::SetPSNID(uint64 id)
```

AST · строки 1918–1918

```
1918 Записывает в m_eType значение k_ESteamNetworkingIdentityType_SonyPSN
1918 Записывает в m_cbSize значение sizeof( m_PSNID )
1918 Записывает в m_PSNID значение id
```

<a id="sym-1941057"></a>

## SteamNetworkingIdentity::GetPSNID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1919 · function

```
uint64 SteamNetworkingIdentity::GetPSNID() const
```

AST · строки 1919–1919

```
1919 Возвращает m_eType == k_ESteamNetworkingIdentityType_SonyPSN ? m_PSNID : 0
```

<a id="sym-1941058"></a>

## SteamNetworkingIdentity::SetIPAddr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1920 · function

```
void SteamNetworkingIdentity::SetIPAddr(const SteamNetworkingIPAddr & addr)
```

AST · строки 1920–1920

```
1920 Записывает в m_eType значение k_ESteamNetworkingIdentityType_IPAddress
1920 Записывает в m_cbSize значение (int)sizeof(m_ip)
1920 Записывает в m_ip значение addr
```

<a id="sym-1941059"></a>

## SteamNetworkingIdentity::GetIPAddr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1921 · function

```
const SteamNetworkingIPAddr * SteamNetworkingIdentity::GetIPAddr() const
```

AST · строки 1921–1921

```
1921 Возвращает m_eType == k_ESteamNetworkingIdentityType_IPAddress ? &m_ip : NULL
```

<a id="sym-1941060"></a>

## SteamNetworkingIdentity::SetIPv4Addr

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1922 · function

```
void SteamNetworkingIdentity::SetIPv4Addr(uint32 nIPv4,uint16 nPort)
```

AST · строки 1922–1922

```
1922 Записывает в m_eType значение k_ESteamNetworkingIdentityType_IPAddress
1922 Записывает в m_cbSize значение (int)sizeof(m_ip)
1922 Вызывает m_ip.SetIPv4( nIPv4, nPort )
```

<a id="sym-1941061"></a>

## SteamNetworkingIdentity::GetIPv4

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1923 · function

```
uint32 SteamNetworkingIdentity::GetIPv4() const
```

AST · строки 1923–1923

```
1923 Возвращает m_eType == k_ESteamNetworkingIdentityType_IPAddress ? m_ip.GetIPv4() : 0
```

<a id="sym-1941062"></a>

## SteamNetworkingIdentity::GetFakeIPType

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1924 · function

```
ESteamNetworkingFakeIPType SteamNetworkingIdentity::GetFakeIPType() const
```

AST · строки 1924–1924

```
1924 Возвращает m_eType == k_ESteamNetworkingIdentityType_IPAddress ? m_ip.GetFakeIPType() : k_ESteamNetworkingFakeIPType_Invalid
```

<a id="sym-1941063"></a>

## SteamNetworkingIdentity::SetLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1925 · function

```
void SteamNetworkingIdentity::SetLocalHost()
```

AST · строки 1925–1925

```
1925 Записывает в m_eType значение k_ESteamNetworkingIdentityType_IPAddress
1925 Записывает в m_cbSize значение (int)sizeof(m_ip)
1925 Вызывает m_ip.SetIPv6LocalHost()
```

<a id="sym-1941064"></a>

## SteamNetworkingIdentity::IsLocalHost

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1926 · function

```
bool SteamNetworkingIdentity::IsLocalHost() const
```

AST · строки 1926–1926

```
1926 Возвращает m_eType == k_ESteamNetworkingIdentityType_IPAddress && m_ip.IsLocalHost()
```

<a id="sym-1941065"></a>

## SteamNetworkingIdentity::SetGenericString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1927 · function

```
bool SteamNetworkingIdentity::SetGenericString(const char * pszString)
```

AST · строки 1927–1928

```
1927 Объявляет — size_t l = strlen( pszString );
1927 Если ( l >= sizeof(m_szGenericString) )
1927   Возвращает false
1928 Записывает в m_eType значение k_ESteamNetworkingIdentityType_GenericString
1928 Записывает в m_cbSize значение int(l+1)
1928 Вызывает memcpy( m_szGenericString, pszString, m_cbSize )
1928 Возвращает true
```

<a id="sym-1941066"></a>

## SteamNetworkingIdentity::GetGenericString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1929 · function

```
const char * SteamNetworkingIdentity::GetGenericString() const
```

AST · строки 1929–1929

```
1929 Возвращает m_eType == k_ESteamNetworkingIdentityType_GenericString ? m_szGenericString : NULL
```

<a id="sym-1941067"></a>

## SteamNetworkingIdentity::SetGenericBytes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1930 · function

```
bool SteamNetworkingIdentity::SetGenericBytes(const void * data,size_t cbLen)
```

AST · строки 1930–1931

```
1930 Если ( cbLen > sizeof(m_genericBytes) )
1930   Возвращает false
1931 Записывает в m_eType значение k_ESteamNetworkingIdentityType_GenericBytes
1931 Записывает в m_cbSize значение int(cbLen)
1931 Вызывает memcpy( m_genericBytes, data, m_cbSize )
1931 Возвращает true
```

<a id="sym-1941068"></a>

## SteamNetworkingIdentity::GetGenericBytes

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1932 · function

```
const uint8 * SteamNetworkingIdentity::GetGenericBytes(int & cbLen) const
```

AST · строки 1932–1933

```
1932 Если ( m_eType != k_ESteamNetworkingIdentityType_GenericBytes )
1932   Возвращает NULL
1933 Записывает в cbLen значение m_cbSize
1933 Возвращает m_genericBytes
```

<a id="sym-1941069"></a>

## SteamNetworkingIdentity::operator ==

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1934 · function

```
bool SteamNetworkingIdentity::operator ==(const SteamNetworkingIdentity & x) const
```

AST · строки 1934–1934

```
1934 Возвращает m_eType == x.m_eType && m_cbSize == x.m_cbSize && memcmp( m_genericBytes, x.m_genericBytes, m_cbSize ) == 0
```

<a id="sym-1941070"></a>

## SteamNetworkingMessage_t::Release

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamnetworkingtypes.h, строка 1935 · function

```
void SteamNetworkingMessage_t::Release()
```

AST · строки 1935–1935

```
1935 Вызывает (*m_pfnRelease)( this )
```

<a id="sym-1941071"></a>

## SteamIPAddress_t::IsSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamtypes.h, строка 124 · function

```
bool SteamIPAddress_t::IsSet() const
```

AST · строки 124–134

```
126 Если ( k_ESteamIPTypeIPv4 == m_eType )
128   Возвращает m_unIPv4 != 0
130 Иначе
132   Возвращает m_ipv6Qword[0] !=0 || m_ipv6Qword[1] != 0
```

<a id="sym-1941072"></a>

## SteamIPAddress_t::IPv4Any

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamtypes.h, строка 136 · function

```
SteamIPAddress_t SteamIPAddress_t::IPv4Any()
```

AST · строки 136–143

```
138 Объявляет — SteamIPAddress_t ipOut;
139 Записывает в ipOut.m_eType значение k_ESteamIPTypeIPv4
140 Записывает в ipOut.m_unIPv4 значение 0
142 Возвращает ipOut
```

<a id="sym-1941073"></a>

## SteamIPAddress_t::IPv6Any

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamtypes.h, строка 145 · function

```
SteamIPAddress_t SteamIPAddress_t::IPv6Any()
```

AST · строки 145–153

```
147 Объявляет — SteamIPAddress_t ipOut;
148 Записывает в ipOut.m_eType значение k_ESteamIPTypeIPv6
149 Записывает в ipOut.m_ipv6Qword[0] значение 0
150 Записывает в ipOut.m_ipv6Qword[1] значение 0
152 Возвращает ipOut
```

<a id="sym-1941074"></a>

## SteamIPAddress_t::IPv4Loopback

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamtypes.h, строка 155 · function

```
SteamIPAddress_t SteamIPAddress_t::IPv4Loopback()
```

AST · строки 155–162

```
157 Объявляет — SteamIPAddress_t ipOut;
158 Записывает в ipOut.m_eType значение k_ESteamIPTypeIPv4
159 Записывает в ipOut.m_unIPv4 значение 0x7f000001
161 Возвращает ipOut
```

<a id="sym-1941075"></a>

## SteamIPAddress_t::IPv6Loopback

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/steamtypes.h, строка 164 · function

```
SteamIPAddress_t SteamIPAddress_t::IPv6Loopback()
```

AST · строки 164–173

```
166 Объявляет — SteamIPAddress_t ipOut;
167 Записывает в ipOut.m_eType значение k_ESteamIPTypeIPv6
168 Записывает в ipOut.m_ipv6Qword[0] значение 0
169 Записывает в ipOut.m_ipv6Qword[1] значение 0
170 Записывает в ipOut.m_rgubIPv6[15] значение 1
172 Возвращает ipOut
```

<a id="sym-1941076"></a>

## tinyxml2::StrPair::StrPair

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 152 · function

```
tinyxml2::StrPair::StrPair()
```

AST · строки 152–152

```
152 Инициализирует — : _flags( 0 ), _start( 0 ), _end( 0 )
152 Пустое тело функции.
```

<a id="sym-1941077"></a>

## tinyxml2::StrPair::~StrPair

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 153 · prototype

```
tinyxml2::StrPair::~StrPair()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941078"></a>

## tinyxml2::StrPair::Set

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 155 · function

```
void tinyxml2::StrPair::Set(char * start,char * end,int flags)
```

AST · строки 155–162

```
156 Вызывает TIXMLASSERT( start )
157 Вызывает TIXMLASSERT( end )
158 Вызывает Reset()
159 Записывает в _start значение start
160 Записывает в _end значение end
161 Записывает в _flags значение flags | NEEDS_FLUSH
```

<a id="sym-1941079"></a>

## tinyxml2::StrPair::GetStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 164 · prototype

```
const char * tinyxml2::StrPair::GetStr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941080"></a>

## tinyxml2::StrPair::Empty

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 166 · function

```
bool tinyxml2::StrPair::Empty() const
```

Результат определяет оператор == для левого операнда _start и правого операнда _end.

AST · строки 166–168

```
167 Возвращает _start == _end
```

<a id="sym-1941081"></a>

## tinyxml2::StrPair::SetInternedStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 170 · function

```
void tinyxml2::StrPair::SetInternedStr(const char * str)
```

AST · строки 170–173

```
171 Вызывает Reset()
172 Записывает в _start значение const_cast<char*>(str)
```

<a id="sym-1941082"></a>

## tinyxml2::StrPair::SetStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 175 · prototype

```
void tinyxml2::StrPair::SetStr(const char * str,int flags=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941083"></a>

## tinyxml2::StrPair::ParseText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 177 · prototype

```
char * tinyxml2::StrPair::ParseText(char * in,const char * endTag,int strFlags,int * curLineNumPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941084"></a>

## tinyxml2::StrPair::ParseName

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 178 · prototype

```
char * tinyxml2::StrPair::ParseName(char * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941085"></a>

## tinyxml2::StrPair::TransferTo

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 180 · prototype

```
void tinyxml2::StrPair::TransferTo(StrPair * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941086"></a>

## tinyxml2::StrPair::Reset

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 181 · prototype

```
void tinyxml2::StrPair::Reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 158](symbols-1942.md#sym-1941078) · [строка 171](symbols-1942.md#sym-1941081)

<a id="sym-1941087"></a>

## tinyxml2::StrPair::CollapseWhitespace

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 184 · prototype

```
void tinyxml2::StrPair::CollapseWhitespace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941088"></a>

## tinyxml2::StrPair::StrPair

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 195 · prototype

```
tinyxml2::StrPair::StrPair(const StrPair & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941089"></a>

## tinyxml2::StrPair::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 196 · prototype

```
void tinyxml2::StrPair::operator =(const StrPair & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941090"></a>

## tinyxml2::DynArray::DynArray

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 209 · function

```
tinyxml2::DynArray::DynArray()
```

AST · строки 209–214

```
209 Инициализирует — : _mem( _pool ), _allocated( INITIAL_SIZE ), _size( 0 )
213 Пустое тело функции.
```

<a id="sym-1941091"></a>

## tinyxml2::DynArray::~DynArray

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 216 · function

```
tinyxml2::DynArray::~DynArray()
```

AST · строки 216–220

```
217 Если ( _mem != _pool )
218   Операция — delete [] _mem
```

<a id="sym-1941092"></a>

## tinyxml2::DynArray::Clear

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 222 · function

```
void tinyxml2::DynArray::Clear()
```

Выполняет присваивание _size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–224

```
223 Записывает в _size значение 0
```

<a id="sym-1941093"></a>

## tinyxml2::DynArray::Push

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 226 · function

```
void tinyxml2::DynArray::Push(T t)
```

AST · строки 226–231

```
227 Вызывает TIXMLASSERT( _size < INT_MAX )
228 Вызывает EnsureCapacity( _size+1 )
229 Записывает в _mem[_size] значение t
230 Операция — ++_size
```

<a id="sym-1941094"></a>

## tinyxml2::DynArray::PushArr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 233 · function

```
T * tinyxml2::DynArray::PushArr(int count)
```

AST · строки 233–240

```
234 Вызывает TIXMLASSERT( count >= 0 )
235 Вызывает TIXMLASSERT( _size <= INT_MAX - count )
236 Вызывает EnsureCapacity( _size+count )
237 Объявляет — T* ret = &_mem[_size];
238 Обновляет _size операцией += с count
239 Возвращает ret
```

<a id="sym-1941095"></a>

## tinyxml2::DynArray::Pop

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 242 · function

```
T tinyxml2::DynArray::Pop()
```

AST · строки 242–246

```
243 Вызывает TIXMLASSERT( _size > 0 )
244 Операция — --_size
245 Возвращает _mem[_size]
```

<a id="sym-1941096"></a>

## tinyxml2::DynArray::PopArr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 248 · function

```
void tinyxml2::DynArray::PopArr(int count)
```

AST · строки 248–251

```
249 Вызывает TIXMLASSERT( _size >= count )
250 Обновляет _size операцией -= с count
```

<a id="sym-1941097"></a>

## tinyxml2::DynArray::Empty

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 253 · function

```
bool tinyxml2::DynArray::Empty() const
```

Результат определяет оператор == для левого операнда _size и правого операнда 0.

AST · строки 253–255

```
254 Возвращает _size == 0
```

<a id="sym-1941098"></a>

## tinyxml2::DynArray::operator []

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 257 · function

```
T & tinyxml2::DynArray::operator [](int i)
```

Границы Ctags · строки 257–260

```
258 Вызывает TIXMLASSERT( i>= 0 && i < _size )
259 Возвращает _mem[i]
```

<a id="sym-1941099"></a>

## tinyxml2::DynArray::operator []

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 262 · function

```
const T & tinyxml2::DynArray::operator [](int i) const
```

Границы Ctags · строки 262–265

```
263 Вызывает TIXMLASSERT( i>= 0 && i < _size )
264 Возвращает _mem[i]
```

<a id="sym-1941100"></a>

## tinyxml2::DynArray::PeekTop

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 267 · function

```
const T & tinyxml2::DynArray::PeekTop() const
```

Границы Ctags · строки 267–270

```
268 Вызывает TIXMLASSERT( _size > 0 )
269 Возвращает _mem[ _size - 1]
```

<a id="sym-1941101"></a>

## tinyxml2::DynArray::Size

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 272 · function

```
int tinyxml2::DynArray::Size() const
```

AST · строки 272–275

```
273 Вызывает TIXMLASSERT( _size >= 0 )
274 Возвращает _size
```

<a id="sym-1941102"></a>

## tinyxml2::DynArray::Capacity

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 277 · function

```
int tinyxml2::DynArray::Capacity() const
```

AST · строки 277–280

```
278 Вызывает TIXMLASSERT( _allocated >= INITIAL_SIZE )
279 Возвращает _allocated
```

<a id="sym-1941103"></a>

## tinyxml2::DynArray::SwapRemove

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 282 · function

```
void tinyxml2::DynArray::SwapRemove(int i)
```

AST · строки 282–287

```
283 Вызывает TIXMLASSERT(i >= 0 && i < _size)
284 Вызывает TIXMLASSERT(_size > 0)
285 Записывает в _mem[i] значение _mem[_size - 1]
286 Операция — --_size
```

<a id="sym-1941104"></a>

## tinyxml2::DynArray::Mem

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 289 · function

```
const T * tinyxml2::DynArray::Mem() const
```

AST · строки 289–292

```
290 Вызывает TIXMLASSERT( _mem )
291 Возвращает _mem
```

<a id="sym-1941105"></a>

## tinyxml2::DynArray::Mem

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 294 · function

```
T * tinyxml2::DynArray::Mem()
```

AST · строки 294–297

```
295 Вызывает TIXMLASSERT( _mem )
296 Возвращает _mem
```

<a id="sym-1941106"></a>

## tinyxml2::DynArray::DynArray

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 300 · prototype

```
tinyxml2::DynArray::DynArray(const DynArray &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941107"></a>

## tinyxml2::DynArray::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 301 · prototype

```
void tinyxml2::DynArray::operator =(const DynArray &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941108"></a>

## tinyxml2::DynArray::EnsureCapacity

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 303 · function

```
void tinyxml2::DynArray::EnsureCapacity(int cap)
```

AST · строки 303–317

```
304 Вызывает TIXMLASSERT( cap > 0 )
305 Если ( cap > _allocated )
306   Вызывает TIXMLASSERT( cap <= INT_MAX / 2 )
307   Объявляет — const int newAllocated = cap * 2;
308   Объявляет — T* newMem = new T[newAllocated];
309   Вызывает TIXMLASSERT( newAllocated >= _size )
310   Вызывает memcpy( newMem, _mem, sizeof(T)*_size )
311   Если ( _mem != _pool )
312     Операция — delete [] _mem
314   Записывает в _mem значение newMem
315   Записывает в _allocated значение newAllocated
```

<a id="sym-1941109"></a>

## tinyxml2::MemPool::MemPool

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 333 · function

```
tinyxml2::MemPool::MemPool()
```

AST · строки 333–333

```
333 Пустое тело функции.
```

<a id="sym-1941110"></a>

## tinyxml2::MemPool::~MemPool

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 334 · function

```
tinyxml2::MemPool::~MemPool()
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-1941111"></a>

## tinyxml2::MemPool::ItemSize

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 336 · prototype

```
int tinyxml2::MemPool::ItemSize() const
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941112"></a>

## tinyxml2::MemPool::Alloc

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 337 · prototype

```
void * tinyxml2::MemPool::Alloc()
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941113"></a>

## tinyxml2::MemPool::Free

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 338 · prototype

```
void tinyxml2::MemPool::Free(void *)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941114"></a>

## tinyxml2::MemPool::SetTracked

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 339 · prototype

```
void tinyxml2::MemPool::SetTracked()
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941115"></a>

## tinyxml2::MemPoolT::MemPoolT

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 350 · function

```
tinyxml2::MemPoolT::MemPoolT()
```

AST · строки 350–350

```
350 Инициализирует — : _blockPtrs(), _root(0), _currentAllocs(0), _nAllocs(0), _maxAllocs(0), _nUntracked(0)
350 Пустое тело функции.
```

<a id="sym-1941116"></a>

## tinyxml2::MemPoolT::~MemPoolT

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 351 · function

```
tinyxml2::MemPoolT::~MemPoolT()
```

AST · строки 351–353

```
352 Вызывает MemPoolT< ITEM_SIZE >::Clear()
```

<a id="sym-1941117"></a>

## tinyxml2::MemPoolT::Clear

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 355 · function

```
void tinyxml2::MemPoolT::Clear()
```

AST · строки 355–366

```
357 Цикл с условием — while( !_blockPtrs.Empty())
358   Объявляет — Block* lastBlock = _blockPtrs.Pop();
359   Операция — delete lastBlock
361 Записывает в _root значение 0
362 Записывает в _currentAllocs значение 0
363 Записывает в _nAllocs значение 0
364 Записывает в _maxAllocs значение 0
365 Записывает в _nUntracked значение 0
```

<a id="sym-1941118"></a>

## tinyxml2::MemPoolT::ItemSize

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 368 · function

```
int tinyxml2::MemPoolT::ItemSize() const
```

AST · строки 368–370

```
369 Возвращает ITEM_SIZE
```

<a id="sym-1941119"></a>

## tinyxml2::MemPoolT::CurrentAllocs

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 371 · function

```
int tinyxml2::MemPoolT::CurrentAllocs() const
```

AST · строки 371–373

```
372 Возвращает _currentAllocs
```

<a id="sym-1941120"></a>

## tinyxml2::MemPoolT::Alloc

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 375 · function

```
void * tinyxml2::MemPoolT::Alloc()
```

AST · строки 375–399

```
376 Если ( !_root )
378   Объявляет — Block* block = new Block();
379   Вызывает _blockPtrs.Push( block )
381   Объявляет — Item* blockItems = block->items;
382   Цикл — for( int i = 0; i < ITEMS_PER_BLOCK - 1; ++i )
383     Записывает в blockItems[i].next значение &(blockItems[i + 1])
385   Записывает в blockItems[ITEMS_PER_BLOCK - 1].next значение 0
386   Записывает в _root значение blockItems
388 Объявляет — Item* const result = _root;
389 Вызывает TIXMLASSERT( result != 0 )
390 Записывает в _root значение _root->next
392 Операция — ++_currentAllocs
393 Если ( _currentAllocs > _maxAllocs )
394   Записывает в _maxAllocs значение _currentAllocs
396 Операция — ++_nAllocs
397 Операция — ++_nUntracked
398 Возвращает result
```

<a id="sym-1941121"></a>

## tinyxml2::MemPoolT::Free

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 401 · function

```
void tinyxml2::MemPoolT::Free(void * mem)
```

AST · строки 401–412

```
402 Если ( !mem )
403   Завершает вызов без значения
405 Операция — --_currentAllocs
406 Объявляет — Item* item = static_cast<Item*>( mem );
407 Ветка препроцессора — #ifdef TINYXML2_DEBUG
408   Вызывает memset( item, 0xfe, sizeof( *item ) )
410 Записывает в item->next значение _root
411 Записывает в _root значение item
```

<a id="sym-1941122"></a>

## tinyxml2::MemPoolT::Trace

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 413 · function

```
void tinyxml2::MemPoolT::Trace(const char * name)
```

AST · строки 413–417

```
414 Вызывает printf( "Mempool %s watermark=%d [%dk] current=%d size=%d nAlloc=%d blocks=%d\n", name, _maxAllocs, _maxAllocs * ITEM_SIZE / 1024, _currentAllocs, ITEM_SIZE, _nAllocs, _blockPtrs.Size() )
```

<a id="sym-1941123"></a>

## tinyxml2::MemPoolT::SetTracked

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 419 · function

```
void tinyxml2::MemPoolT::SetTracked()
```

AST · строки 419–421

```
420 Операция — --_nUntracked
```

<a id="sym-1941124"></a>

## tinyxml2::MemPoolT::Untracked

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 423 · function

```
int tinyxml2::MemPoolT::Untracked() const
```

AST · строки 423–425

```
424 Возвращает _nUntracked
```

<a id="sym-1941125"></a>

## tinyxml2::MemPoolT::MemPoolT

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 441 · prototype

```
tinyxml2::MemPoolT::MemPoolT(const MemPoolT &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941126"></a>

## tinyxml2::MemPoolT::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 442 · prototype

```
void tinyxml2::MemPoolT::operator =(const MemPoolT &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941127"></a>

## tinyxml2::XMLVisitor::~XMLVisitor

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 484 · function

```
tinyxml2::XMLVisitor::~XMLVisitor()
```

AST · строки 484–484

```
484 Пустое тело функции.
```

<a id="sym-1941128"></a>

## tinyxml2::XMLVisitor::VisitEnter

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 487 · function

```
bool tinyxml2::XMLVisitor::VisitEnter(const XMLDocument &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 487–489

```
488 Возвращает true
```

<a id="sym-1941129"></a>

## tinyxml2::XMLVisitor::VisitExit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 491 · function

```
bool tinyxml2::XMLVisitor::VisitExit(const XMLDocument &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 491–493

```
492 Возвращает true
```

<a id="sym-1941130"></a>

## tinyxml2::XMLVisitor::VisitEnter

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 496 · function

```
bool tinyxml2::XMLVisitor::VisitEnter(const XMLElement &,const XMLAttribute *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 496–498

```
497 Возвращает true
```

<a id="sym-1941131"></a>

## tinyxml2::XMLVisitor::VisitExit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 500 · function

```
bool tinyxml2::XMLVisitor::VisitExit(const XMLElement &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 500–502

```
501 Возвращает true
```

<a id="sym-1941132"></a>

## tinyxml2::XMLVisitor::Visit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 505 · function

```
bool tinyxml2::XMLVisitor::Visit(const XMLDeclaration &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 505–507

```
506 Возвращает true
```

<a id="sym-1941133"></a>

## tinyxml2::XMLVisitor::Visit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 509 · function

```
bool tinyxml2::XMLVisitor::Visit(const XMLText &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 509–511

```
510 Возвращает true
```

<a id="sym-1941134"></a>

## tinyxml2::XMLVisitor::Visit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 513 · function

```
bool tinyxml2::XMLVisitor::Visit(const XMLComment &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 513–515

```
514 Возвращает true
```

<a id="sym-1941135"></a>

## tinyxml2::XMLVisitor::Visit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 517 · function

```
bool tinyxml2::XMLVisitor::Visit(const XMLUnknown &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 517–519

```
518 Возвращает true
```

<a id="sym-1941136"></a>

## tinyxml2::XMLUtil::SkipWhiteSpace

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 554 · function

```
const char * tinyxml2::XMLUtil::SkipWhiteSpace(const char * p,int * curLineNumPtr)
```

AST · строки 554–565

```
555 Вызывает TIXMLASSERT( p )
557 Цикл с условием — while( IsWhiteSpace(*p) )
558   Если (curLineNumPtr && *p == '\n')
559     Операция — ++(*curLineNumPtr)
561   Операция — ++p
563 Вызывает TIXMLASSERT( p )
564 Возвращает p
```

<a id="sym-1941137"></a>

## tinyxml2::XMLUtil::SkipWhiteSpace

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 566 · function

```
char * tinyxml2::XMLUtil::SkipWhiteSpace(char * const p,int * curLineNumPtr)
```

AST · строки 566–568

```
567 Возвращает const_cast<char*>( SkipWhiteSpace( const_cast<const char*>(p), curLineNumPtr ) )
```

<a id="sym-1941138"></a>

## tinyxml2::XMLUtil::IsWhiteSpace

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 572 · function

```
bool tinyxml2::XMLUtil::IsWhiteSpace(char p)
```

AST · строки 572–574

```
573 Возвращает !IsUTF8Continuation(p) && isspace( static_cast<unsigned char>(p) )
```

<a id="sym-1941139"></a>

## tinyxml2::XMLUtil::IsNameStartChar

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 576 · function

```
bool tinyxml2::XMLUtil::IsNameStartChar(unsigned char ch)
```

AST · строки 576–585

```
577 Если ( ch >= 128 )
579   Возвращает true
581 Если ( isalpha( ch ) )
582   Возвращает true
584 Возвращает ch == ':' || ch == '_'
```

<a id="sym-1941140"></a>

## tinyxml2::XMLUtil::IsNameChar

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 587 · function

```
bool tinyxml2::XMLUtil::IsNameChar(unsigned char ch)
```

AST · строки 587–592

```
588 Возвращает IsNameStartChar( ch ) || isdigit( ch ) || ch == '.' || ch == '-'
```

<a id="sym-1941141"></a>

## tinyxml2::XMLUtil::IsPrefixHex

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 594 · function

```
bool tinyxml2::XMLUtil::IsPrefixHex(const char * p)
```

AST · строки 594–597

```
595 Записывает в p значение SkipWhiteSpace(p, 0)
596 Возвращает p && *p == '0' && ( *(p + 1) == 'x' || *(p + 1) == 'X')
```

<a id="sym-1941142"></a>

## tinyxml2::XMLUtil::StringEqual

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 599 · function

```
bool tinyxml2::XMLUtil::StringEqual(const char * p,const char * q,int nChar=INT_MAX)
```

AST · строки 599–607

```
600 Если ( p == q )
601   Возвращает true
603 Вызывает TIXMLASSERT( p )
604 Вызывает TIXMLASSERT( q )
605 Вызывает TIXMLASSERT( nChar >= 0 )
606 Возвращает strncmp( p, q, nChar ) == 0
```

<a id="sym-1941143"></a>

## tinyxml2::XMLUtil::IsUTF8Continuation

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 609 · function

```
bool tinyxml2::XMLUtil::IsUTF8Continuation(const char p)
```

AST · строки 609–611

```
610 Возвращает ( p & 0x80 ) != 0
```

<a id="sym-1941144"></a>

## tinyxml2::XMLUtil::ReadBOM

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 613 · prototype

```
const char * tinyxml2::XMLUtil::ReadBOM(const char * p,bool * hasBOM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941145"></a>

## tinyxml2::XMLUtil::GetCharacterRef

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 616 · prototype

```
const char * tinyxml2::XMLUtil::GetCharacterRef(const char * p,char * value,int * length)
```

Комментарий исходника

```
p is the starting location,
the UTF-8 value of the entity will be placed in value, and length filled in.
```

<a id="sym-1941146"></a>

## tinyxml2::XMLUtil::ConvertUTF32ToUTF8

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 617 · prototype

```
void tinyxml2::XMLUtil::ConvertUTF32ToUTF8(unsigned long input,char * output,int * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941147"></a>

## tinyxml2::XMLUtil::ToStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 620 · prototype

```
void tinyxml2::XMLUtil::ToStr(int v,char * buffer,int bufferSize)
```

Комментарий исходника

```
converts primitive types to strings
```

<a id="sym-1941148"></a>

## tinyxml2::XMLUtil::ToStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 621 · prototype

```
void tinyxml2::XMLUtil::ToStr(unsigned v,char * buffer,int bufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941149"></a>

## tinyxml2::XMLUtil::ToStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 622 · prototype

```
void tinyxml2::XMLUtil::ToStr(bool v,char * buffer,int bufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941150"></a>

## tinyxml2::XMLUtil::ToStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 623 · prototype

```
void tinyxml2::XMLUtil::ToStr(float v,char * buffer,int bufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941151"></a>

## tinyxml2::XMLUtil::ToStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 624 · prototype

```
void tinyxml2::XMLUtil::ToStr(double v,char * buffer,int bufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941152"></a>

## tinyxml2::XMLUtil::ToStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 625 · prototype

```
void tinyxml2::XMLUtil::ToStr(int64_t v,char * buffer,int bufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941153"></a>

## tinyxml2::XMLUtil::ToStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 626 · prototype

```
void tinyxml2::XMLUtil::ToStr(uint64_t v,char * buffer,int bufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941154"></a>

## tinyxml2::XMLUtil::ToInt

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 629 · prototype

```
bool tinyxml2::XMLUtil::ToInt(const char * str,int * value)
```

Комментарий исходника

```
converts strings to primitive types
```

<a id="sym-1941155"></a>

## tinyxml2::XMLUtil::ToUnsigned

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 630 · prototype

```
bool tinyxml2::XMLUtil::ToUnsigned(const char * str,unsigned * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941156"></a>

## tinyxml2::XMLUtil::ToBool

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 631 · prototype

```
bool tinyxml2::XMLUtil::ToBool(const char * str,bool * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941157"></a>

## tinyxml2::XMLUtil::ToFloat

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 632 · prototype

```
bool tinyxml2::XMLUtil::ToFloat(const char * str,float * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941158"></a>

## tinyxml2::XMLUtil::ToDouble

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 633 · prototype

```
bool tinyxml2::XMLUtil::ToDouble(const char * str,double * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941159"></a>

## tinyxml2::XMLUtil::ToInt64

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 634 · prototype

```
bool tinyxml2::XMLUtil::ToInt64(const char * str,int64_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941160"></a>

## tinyxml2::XMLUtil::ToUnsigned64

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 635 · prototype

```
bool tinyxml2::XMLUtil::ToUnsigned64(const char * str,uint64_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941161"></a>

## tinyxml2::XMLUtil::SetBoolSerialization

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 641 · prototype

```
void tinyxml2::XMLUtil::SetBoolSerialization(const char * writeTrue,const char * writeFalse)
```

Комментарий исходника

```
Changes what is serialized for a boolean value.
Default to "true" and "false". Shouldn't be changed
unless you have a special testing or compatibility need.
Be careful: static, global, & not thread safe.
Be sure to set static const memory as parameters.
```

<a id="sym-1941162"></a>

## tinyxml2::XMLNode::GetDocument

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 681 · function

```
const XMLDocument * tinyxml2::XMLNode::GetDocument() const
```

AST · строки 681–684

```
682 Вызывает TIXMLASSERT( _document )
683 Возвращает _document
```

<a id="sym-1941163"></a>

## tinyxml2::XMLNode::GetDocument

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 686 · function

```
XMLDocument * tinyxml2::XMLNode::GetDocument()
```

AST · строки 686–689

```
687 Вызывает TIXMLASSERT( _document )
688 Возвращает _document
```

<a id="sym-1941164"></a>

## tinyxml2::XMLNode::ToElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 692 · function

```
XMLElement * tinyxml2::XMLNode::ToElement()
```

AST · строки 692–694

```
693 Возвращает 0
```

<a id="sym-1941165"></a>

## tinyxml2::XMLNode::ToText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 696 · function

```
XMLText * tinyxml2::XMLNode::ToText()
```

AST · строки 696–698

```
697 Возвращает 0
```

<a id="sym-1941166"></a>

## tinyxml2::XMLNode::ToComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 700 · function

```
XMLComment * tinyxml2::XMLNode::ToComment()
```

AST · строки 700–702

```
701 Возвращает 0
```

<a id="sym-1941167"></a>

## tinyxml2::XMLNode::ToDocument

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 704 · function

```
XMLDocument * tinyxml2::XMLNode::ToDocument()
```

AST · строки 704–706

```
705 Возвращает 0
```

<a id="sym-1941168"></a>

## tinyxml2::XMLNode::ToDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 708 · function

```
XMLDeclaration * tinyxml2::XMLNode::ToDeclaration()
```

AST · строки 708–710

```
709 Возвращает 0
```

<a id="sym-1941169"></a>

## tinyxml2::XMLNode::ToUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 712 · function

```
XMLUnknown * tinyxml2::XMLNode::ToUnknown()
```

AST · строки 712–714

```
713 Возвращает 0
```

<a id="sym-1941170"></a>

## tinyxml2::XMLNode::ToElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 716 · function

```
const XMLElement * tinyxml2::XMLNode::ToElement() const
```

AST · строки 716–718

```
717 Возвращает 0
```

<a id="sym-1941171"></a>

## tinyxml2::XMLNode::ToText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 719 · function

```
const XMLText * tinyxml2::XMLNode::ToText() const
```

AST · строки 719–721

```
720 Возвращает 0
```

<a id="sym-1941172"></a>

## tinyxml2::XMLNode::ToComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 722 · function

```
const XMLComment * tinyxml2::XMLNode::ToComment() const
```

AST · строки 722–724

```
723 Возвращает 0
```

<a id="sym-1941173"></a>

## tinyxml2::XMLNode::ToDocument

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 725 · function

```
const XMLDocument * tinyxml2::XMLNode::ToDocument() const
```

AST · строки 725–727

```
726 Возвращает 0
```

<a id="sym-1941174"></a>

## tinyxml2::XMLNode::ToDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 728 · function

```
const XMLDeclaration * tinyxml2::XMLNode::ToDeclaration() const
```

AST · строки 728–730

```
729 Возвращает 0
```

<a id="sym-1941175"></a>

## tinyxml2::XMLNode::ToUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 731 · function

```
const XMLUnknown * tinyxml2::XMLNode::ToUnknown() const
```

AST · строки 731–733

```
732 Возвращает 0
```

<a id="sym-1941176"></a>

## tinyxml2::XMLNode::Value

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 744 · prototype

```
const char * tinyxml2::XMLNode::Value() const
```

Комментарий исходника

```
The meaning of 'value' changes for the specific type.
@verbatim
Document:	empty (NULL is returned, not an empty string)
Element:	name of the element
Comment:	the comment text
Unknown:	the tag contents
Text:		the text string
@endverbatim
```

<a id="sym-1941177"></a>

## tinyxml2::XMLNode::SetValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 749 · prototype

```
void tinyxml2::XMLNode::SetValue(const char * val,bool staticMem=false)
```

Комментарий исходника

```
Set the Value of an XML node.
@sa Value()
```

<a id="sym-1941178"></a>

## tinyxml2::XMLNode::GetLineNum

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 752 · function

```
int tinyxml2::XMLNode::GetLineNum() const
```

AST · строки 752–752

```
752 Возвращает _parseLineNum
```

<a id="sym-1941179"></a>

## tinyxml2::XMLNode::Parent

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 755 · function

```
const XMLNode * tinyxml2::XMLNode::Parent() const
```

AST · строки 755–757

```
756 Возвращает _parent
```

<a id="sym-1941180"></a>

## tinyxml2::XMLNode::Parent

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 759 · function

```
XMLNode * tinyxml2::XMLNode::Parent()
```

AST · строки 759–761

```
760 Возвращает _parent
```

<a id="sym-1941181"></a>

## tinyxml2::XMLNode::NoChildren

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 764 · function

```
bool tinyxml2::XMLNode::NoChildren() const
```

Возвращает результат применения оператора ! к _firstChild.

AST · строки 764–766

```
765 Возвращает !_firstChild
```

<a id="sym-1941182"></a>

## tinyxml2::XMLNode::FirstChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 769 · function

```
const XMLNode * tinyxml2::XMLNode::FirstChild() const
```

AST · строки 769–771

```
770 Возвращает _firstChild
```

<a id="sym-1941183"></a>

## tinyxml2::XMLNode::FirstChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 773 · function

```
XMLNode * tinyxml2::XMLNode::FirstChild()
```

AST · строки 773–775

```
774 Возвращает _firstChild
```

<a id="sym-1941184"></a>

## tinyxml2::XMLNode::FirstChildElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 780 · prototype

```
const XMLElement * tinyxml2::XMLNode::FirstChildElement(const char * name=0) const
```

Комментарий исходника

```
Get the first child element, or optionally the first child
element with the specified name.
```

<a id="sym-1941185"></a>

## tinyxml2::XMLNode::FirstChildElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 782 · function

```
XMLElement * tinyxml2::XMLNode::FirstChildElement(const char * name=0)
```

AST · строки 782–784

```
783 Возвращает const_cast<XMLElement*>(const_cast<const XMLNode*>(this)->FirstChildElement( name ))
```

<a id="sym-1941186"></a>

## tinyxml2::XMLNode::LastChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 787 · function

```
const XMLNode * tinyxml2::XMLNode::LastChild() const
```

AST · строки 787–789

```
788 Возвращает _lastChild
```

<a id="sym-1941187"></a>

## tinyxml2::XMLNode::LastChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 791 · function

```
XMLNode * tinyxml2::XMLNode::LastChild()
```

AST · строки 791–793

```
792 Возвращает _lastChild
```

<a id="sym-1941188"></a>

## tinyxml2::XMLNode::LastChildElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 798 · prototype

```
const XMLElement * tinyxml2::XMLNode::LastChildElement(const char * name=0) const
```

Комментарий исходника

```
Get the last child element or optionally the last child
element with the specified name.
```

<a id="sym-1941189"></a>

## tinyxml2::XMLNode::LastChildElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 800 · function

```
XMLElement * tinyxml2::XMLNode::LastChildElement(const char * name=0)
```

AST · строки 800–802

```
801 Возвращает const_cast<XMLElement*>(const_cast<const XMLNode*>(this)->LastChildElement(name) )
```

<a id="sym-1941190"></a>

## tinyxml2::XMLNode::PreviousSibling

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 805 · function

```
const XMLNode * tinyxml2::XMLNode::PreviousSibling() const
```

AST · строки 805–807

```
806 Возвращает _prev
```

<a id="sym-1941191"></a>

## tinyxml2::XMLNode::PreviousSibling

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 809 · function

```
XMLNode * tinyxml2::XMLNode::PreviousSibling()
```

AST · строки 809–811

```
810 Возвращает _prev
```

<a id="sym-1941192"></a>

## tinyxml2::XMLNode::PreviousSiblingElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 814 · prototype

```
const XMLElement * tinyxml2::XMLNode::PreviousSiblingElement(const char * name=0) const
```

Комментарий исходника

```
Get the previous (left) sibling element of this node, with an optionally supplied name.
```

<a id="sym-1941193"></a>

## tinyxml2::XMLNode::PreviousSiblingElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 816 · function

```
XMLElement * tinyxml2::XMLNode::PreviousSiblingElement(const char * name=0)
```

AST · строки 816–818

```
817 Возвращает const_cast<XMLElement*>(const_cast<const XMLNode*>(this)->PreviousSiblingElement( name ) )
```

<a id="sym-1941194"></a>

## tinyxml2::XMLNode::NextSibling

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 821 · function

```
const XMLNode * tinyxml2::XMLNode::NextSibling() const
```

AST · строки 821–823

```
822 Возвращает _next
```

<a id="sym-1941195"></a>

## tinyxml2::XMLNode::NextSibling

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 825 · function

```
XMLNode * tinyxml2::XMLNode::NextSibling()
```

AST · строки 825–827

```
826 Возвращает _next
```

<a id="sym-1941196"></a>

## tinyxml2::XMLNode::NextSiblingElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 830 · prototype

```
const XMLElement * tinyxml2::XMLNode::NextSiblingElement(const char * name=0) const
```

Комментарий исходника

```
Get the next (right) sibling element of this node, with an optionally supplied name.
```

<a id="sym-1941197"></a>

## tinyxml2::XMLNode::NextSiblingElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 832 · function

```
XMLElement * tinyxml2::XMLNode::NextSiblingElement(const char * name=0)
```

AST · строки 832–834

```
833 Возвращает const_cast<XMLElement*>(const_cast<const XMLNode*>(this)->NextSiblingElement( name ) )
```

<a id="sym-1941198"></a>

## tinyxml2::XMLNode::InsertEndChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 843 · prototype

```
XMLNode * tinyxml2::XMLNode::InsertEndChild(XMLNode * addThis)
```

Комментарий исходника

```
Add a child node as the last (right) child.
If the child node is already part of the document,
it is moved from its old location to the new location.
Returns the addThis argument or 0 if the node does not
belong to the same document.
```

<a id="sym-1941199"></a>

## tinyxml2::XMLNode::LinkEndChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 845 · function

```
XMLNode * tinyxml2::XMLNode::LinkEndChild(XMLNode * addThis)
```

Возвращает результат InsertEndChild с аргументами  addThis . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 845–847

```
846 Возвращает InsertEndChild( addThis )
```

<a id="sym-1941200"></a>

## tinyxml2::XMLNode::InsertFirstChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 855 · prototype

```
XMLNode * tinyxml2::XMLNode::InsertFirstChild(XMLNode * addThis)
```

Комментарий исходника

```
Add a child node as the first (left) child.
If the child node is already part of the document,
it is moved from its old location to the new location.
Returns the addThis argument or 0 if the node does not
belong to the same document.
```

<a id="sym-1941201"></a>

## tinyxml2::XMLNode::InsertAfterChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 864 · prototype

```
XMLNode * tinyxml2::XMLNode::InsertAfterChild(XMLNode * afterThis,XMLNode * addThis)
```

Комментарий исходника

```
Add a node after the specified child node.
If the child node is already part of the document,
it is moved from its old location to the new location.
Returns the addThis argument or 0 if the afterThis node
is not a child of this node, or if the node does not
belong to the same document.
```

<a id="sym-1941202"></a>

## tinyxml2::XMLNode::DeleteChildren

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 869 · prototype

```
void tinyxml2::XMLNode::DeleteChildren()
```

Комментарий исходника

```
Delete all the children of this node.
```

<a id="sym-1941203"></a>

## tinyxml2::XMLNode::DeleteChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 874 · prototype

```
void tinyxml2::XMLNode::DeleteChild(XMLNode * node)
```

Комментарий исходника

```
Delete a child of this node.
```

<a id="sym-1941204"></a>

## tinyxml2::XMLNode::ShallowClone

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 885 · prototype

```
XMLNode * tinyxml2::XMLNode::ShallowClone(XMLDocument * document) const
```

Явное объявление · строки 885–885

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941205"></a>

## tinyxml2::XMLNode::DeepClone

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 900 · prototype

```
XMLNode * tinyxml2::XMLNode::DeepClone(XMLDocument * target) const
```

Комментарий исходника

```
Make a copy of this node and all its children.

If the 'target' is null, then the nodes will
be allocated in the current document. If 'target'
is specified, the memory will be allocated is the
specified XMLDocument.

NOTE: This is probably not the correct tool to
copy a document, since XMLDocuments can have multiple
top level XMLNodes. You probably want to use
XMLDocument::DeepCopy()
```

<a id="sym-1941206"></a>

## tinyxml2::XMLNode::ShallowEqual

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 908 · prototype

```
bool tinyxml2::XMLNode::ShallowEqual(const XMLNode * compare) const
```

Явное объявление · строки 908–908

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941207"></a>

## tinyxml2::XMLNode::Accept

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 932 · prototype

```
bool tinyxml2::XMLNode::Accept(XMLVisitor * visitor) const
```

Явное объявление · строки 932–932

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941208"></a>

## tinyxml2::XMLNode::SetUserData

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 939 · function

```
void tinyxml2::XMLNode::SetUserData(void * userData)
```

Выполняет присваивание _userData из userData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 939–939

```
939 Записывает в _userData значение userData
```

<a id="sym-1941209"></a>

## tinyxml2::XMLNode::GetUserData

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 946 · function

```
void * tinyxml2::XMLNode::GetUserData() const
```

AST · строки 946–946

```
946 Возвращает _userData
```

<a id="sym-1941210"></a>

## tinyxml2::XMLNode::XMLNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 949 · prototype

```
tinyxml2::XMLNode::XMLNode(XMLDocument *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941211"></a>

## tinyxml2::XMLNode::~XMLNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 950 · prototype

```
tinyxml2::XMLNode::~XMLNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941212"></a>

## tinyxml2::XMLNode::ParseDeep

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 952 · prototype

```
char * tinyxml2::XMLNode::ParseDeep(char * p,StrPair * parentEndTag,int * curLineNumPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941213"></a>

## tinyxml2::XMLNode::Unlink

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 969 · prototype

```
void tinyxml2::XMLNode::Unlink(XMLNode * child)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941214"></a>

## tinyxml2::XMLNode::DeleteNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 970 · prototype

```
void tinyxml2::XMLNode::DeleteNode(XMLNode * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941215"></a>

## tinyxml2::XMLNode::InsertChildPreamble

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 971 · prototype

```
void tinyxml2::XMLNode::InsertChildPreamble(XMLNode * insertThis) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941216"></a>

## tinyxml2::XMLNode::ToElementWithName

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 972 · prototype

```
const XMLElement * tinyxml2::XMLNode::ToElementWithName(const char * name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941217"></a>

## tinyxml2::XMLNode::XMLNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 974 · prototype

```
tinyxml2::XMLNode::XMLNode(const XMLNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941218"></a>

## tinyxml2::XMLNode::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 975 · prototype

```
XMLNode & tinyxml2::XMLNode::operator =(const XMLNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941219"></a>

## tinyxml2::XMLText::Accept

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 995 · prototype

```
bool tinyxml2::XMLText::Accept(XMLVisitor * visitor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941220"></a>

## tinyxml2::XMLText::ToText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 997 · function

```
XMLText * tinyxml2::XMLText::ToText()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 997–999

```
998 Возвращает this
```

<a id="sym-1941221"></a>

## tinyxml2::XMLText::ToText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1000 · function

```
const XMLText * tinyxml2::XMLText::ToText() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1000–1002

```
1001 Возвращает this
```

<a id="sym-1941222"></a>

## tinyxml2::XMLText::SetCData

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1005 · function

```
void tinyxml2::XMLText::SetCData(bool isCData)
```

Выполняет присваивание _isCData из isCData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1005–1007

```
1006 Записывает в _isCData значение isCData
```

<a id="sym-1941223"></a>

## tinyxml2::XMLText::CData

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1009 · function

```
bool tinyxml2::XMLText::CData() const
```

AST · строки 1009–1011

```
1010 Возвращает _isCData
```

<a id="sym-1941224"></a>

## tinyxml2::XMLText::ShallowClone

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1013 · prototype

```
XMLNode * tinyxml2::XMLText::ShallowClone(XMLDocument * document) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941225"></a>

## tinyxml2::XMLText::ShallowEqual

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1014 · prototype

```
bool tinyxml2::XMLText::ShallowEqual(const XMLNode * compare) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941226"></a>

## tinyxml2::XMLText::XMLText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1017 · function

```
tinyxml2::XMLText::XMLText(XMLDocument * doc)
```

AST · строки 1017–1017

```
1017 Инициализирует — : XMLNode( doc ), _isCData( false )
1017 Пустое тело функции.
```

<a id="sym-1941227"></a>

## tinyxml2::XMLText::~XMLText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1018 · function

```
tinyxml2::XMLText::~XMLText()
```

AST · строки 1018–1018

```
1018 Пустое тело функции.
```

<a id="sym-1941228"></a>

## tinyxml2::XMLText::ParseDeep

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1020 · prototype

```
char * tinyxml2::XMLText::ParseDeep(char * p,StrPair * parentEndTag,int * curLineNumPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941229"></a>

## tinyxml2::XMLText::XMLText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1025 · prototype

```
tinyxml2::XMLText::XMLText(const XMLText &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941230"></a>

## tinyxml2::XMLText::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1026 · prototype

```
XMLText & tinyxml2::XMLText::operator =(const XMLText &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941231"></a>

## tinyxml2::XMLComment::ToComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1035 · function

```
XMLComment * tinyxml2::XMLComment::ToComment()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1035–1037

```
1036 Возвращает this
```

<a id="sym-1941232"></a>

## tinyxml2::XMLComment::ToComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1038 · function

```
const XMLComment * tinyxml2::XMLComment::ToComment() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1038–1040

```
1039 Возвращает this
```

<a id="sym-1941233"></a>

## tinyxml2::XMLComment::Accept

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1042 · prototype

```
bool tinyxml2::XMLComment::Accept(XMLVisitor * visitor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941234"></a>

## tinyxml2::XMLComment::ShallowClone

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1044 · prototype

```
XMLNode * tinyxml2::XMLComment::ShallowClone(XMLDocument * document) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941235"></a>

## tinyxml2::XMLComment::ShallowEqual

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1045 · prototype

```
bool tinyxml2::XMLComment::ShallowEqual(const XMLNode * compare) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941236"></a>

## tinyxml2::XMLComment::XMLComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1048 · prototype

```
tinyxml2::XMLComment::XMLComment(XMLDocument * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941237"></a>

## tinyxml2::XMLComment::~XMLComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1049 · prototype

```
tinyxml2::XMLComment::~XMLComment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941238"></a>

## tinyxml2::XMLComment::ParseDeep

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1051 · prototype

```
char * tinyxml2::XMLComment::ParseDeep(char * p,StrPair * parentEndTag,int * curLineNumPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941239"></a>

## tinyxml2::XMLComment::XMLComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1054 · prototype

```
tinyxml2::XMLComment::XMLComment(const XMLComment &)
```

Вхождение вызова · строки 1054–1054

```
1054 В теле другой функции вызывается XMLComment( const XMLComment& ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1941240"></a>

## tinyxml2::XMLComment::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1055 · prototype

```
XMLComment & tinyxml2::XMLComment::operator =(const XMLComment &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941241"></a>

## tinyxml2::XMLDeclaration::ToDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1074 · function

```
XMLDeclaration * tinyxml2::XMLDeclaration::ToDeclaration()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1074–1076

```
1075 Возвращает this
```

<a id="sym-1941242"></a>

## tinyxml2::XMLDeclaration::ToDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1077 · function

```
const XMLDeclaration * tinyxml2::XMLDeclaration::ToDeclaration() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1077–1079

```
1078 Возвращает this
```

<a id="sym-1941243"></a>

## tinyxml2::XMLDeclaration::Accept

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1081 · prototype

```
bool tinyxml2::XMLDeclaration::Accept(XMLVisitor * visitor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941244"></a>

## tinyxml2::XMLDeclaration::ShallowClone

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1083 · prototype

```
XMLNode * tinyxml2::XMLDeclaration::ShallowClone(XMLDocument * document) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941245"></a>

## tinyxml2::XMLDeclaration::ShallowEqual

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1084 · prototype

```
bool tinyxml2::XMLDeclaration::ShallowEqual(const XMLNode * compare) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941246"></a>

## tinyxml2::XMLDeclaration::XMLDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1087 · prototype

```
tinyxml2::XMLDeclaration::XMLDeclaration(XMLDocument * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941247"></a>

## tinyxml2::XMLDeclaration::~XMLDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1088 · prototype

```
tinyxml2::XMLDeclaration::~XMLDeclaration()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941248"></a>

## tinyxml2::XMLDeclaration::ParseDeep

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1090 · prototype

```
char * tinyxml2::XMLDeclaration::ParseDeep(char * p,StrPair * parentEndTag,int * curLineNumPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941249"></a>

## tinyxml2::XMLDeclaration::XMLDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1093 · prototype

```
tinyxml2::XMLDeclaration::XMLDeclaration(const XMLDeclaration &)
```

Вхождение вызова · строки 1093–1093

```
1093 В теле другой функции вызывается XMLDeclaration( const XMLDeclaration& ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1941250"></a>

## tinyxml2::XMLDeclaration::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1094 · prototype

```
XMLDeclaration & tinyxml2::XMLDeclaration::operator =(const XMLDeclaration &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941251"></a>

## tinyxml2::XMLUnknown::ToUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1109 · function

```
XMLUnknown * tinyxml2::XMLUnknown::ToUnknown()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1109–1111

```
1110 Возвращает this
```

<a id="sym-1941252"></a>

## tinyxml2::XMLUnknown::ToUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1112 · function

```
const XMLUnknown * tinyxml2::XMLUnknown::ToUnknown() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1112–1114

```
1113 Возвращает this
```

<a id="sym-1941253"></a>

## tinyxml2::XMLUnknown::Accept

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1116 · prototype

```
bool tinyxml2::XMLUnknown::Accept(XMLVisitor * visitor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941254"></a>

## tinyxml2::XMLUnknown::ShallowClone

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1118 · prototype

```
XMLNode * tinyxml2::XMLUnknown::ShallowClone(XMLDocument * document) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941255"></a>

## tinyxml2::XMLUnknown::ShallowEqual

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1119 · prototype

```
bool tinyxml2::XMLUnknown::ShallowEqual(const XMLNode * compare) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941256"></a>

## tinyxml2::XMLUnknown::XMLUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1122 · prototype

```
tinyxml2::XMLUnknown::XMLUnknown(XMLDocument * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941257"></a>

## tinyxml2::XMLUnknown::~XMLUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1123 · prototype

```
tinyxml2::XMLUnknown::~XMLUnknown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941258"></a>

## tinyxml2::XMLUnknown::ParseDeep

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1125 · prototype

```
char * tinyxml2::XMLUnknown::ParseDeep(char * p,StrPair * parentEndTag,int * curLineNumPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941259"></a>

## tinyxml2::XMLUnknown::XMLUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1128 · prototype

```
tinyxml2::XMLUnknown::XMLUnknown(const XMLUnknown &)
```

Вхождение вызова · строки 1128–1128

```
1128 В теле другой функции вызывается XMLUnknown( const XMLUnknown& ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1941260"></a>

## tinyxml2::XMLUnknown::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1129 · prototype

```
XMLUnknown & tinyxml2::XMLUnknown::operator =(const XMLUnknown &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941261"></a>

## tinyxml2::XMLAttribute::Name

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1145 · prototype

```
const char * tinyxml2::XMLAttribute::Name() const
```

Комментарий исходника

```
The name of the attribute.
```

<a id="sym-1941262"></a>

## tinyxml2::XMLAttribute::Value

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1148 · prototype

```
const char * tinyxml2::XMLAttribute::Value() const
```

Комментарий исходника

```
The value of the attribute.
```

<a id="sym-1941263"></a>

## tinyxml2::XMLAttribute::GetLineNum

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1151 · function

```
int tinyxml2::XMLAttribute::GetLineNum() const
```

AST · строки 1151–1151

```
1151 Возвращает _parseLineNum
```

<a id="sym-1941264"></a>

## tinyxml2::XMLAttribute::Next

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1154 · function

```
const XMLAttribute * tinyxml2::XMLAttribute::Next() const
```

AST · строки 1154–1156

```
1155 Возвращает _next
```

<a id="sym-1941265"></a>

## tinyxml2::XMLAttribute::IntValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1162 · function

```
int tinyxml2::XMLAttribute::IntValue() const
```

AST · строки 1162–1166

```
1163 Объявляет — int i = 0;
1164 Вызывает QueryIntValue(&i)
1165 Возвращает i
```

<a id="sym-1941266"></a>

## tinyxml2::XMLAttribute::Int64Value

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1168 · function

```
int64_t tinyxml2::XMLAttribute::Int64Value() const
```

AST · строки 1168–1172

```
1169 Объявляет — int64_t i = 0;
1170 Вызывает QueryInt64Value(&i)
1171 Возвращает i
```

<a id="sym-1941267"></a>

## tinyxml2::XMLAttribute::Unsigned64Value

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1174 · function

```
uint64_t tinyxml2::XMLAttribute::Unsigned64Value() const
```

AST · строки 1174–1178

```
1175 Объявляет — uint64_t i = 0;
1176 Вызывает QueryUnsigned64Value(&i)
1177 Возвращает i
```

<a id="sym-1941268"></a>

## tinyxml2::XMLAttribute::UnsignedValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1181 · function

```
unsigned tinyxml2::XMLAttribute::UnsignedValue() const
```

AST · строки 1181–1185

```
1182 Объявляет — unsigned i=0;
1183 Вызывает QueryUnsignedValue( &i )
1184 Возвращает i
```

<a id="sym-1941269"></a>

## tinyxml2::XMLAttribute::BoolValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1187 · function

```
bool tinyxml2::XMLAttribute::BoolValue() const
```

AST · строки 1187–1191

```
1188 Объявляет — bool b=false;
1189 Вызывает QueryBoolValue( &b )
1190 Возвращает b
```

<a id="sym-1941270"></a>

## tinyxml2::XMLAttribute::DoubleValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1193 · function

```
double tinyxml2::XMLAttribute::DoubleValue() const
```

AST · строки 1193–1197

```
1194 Объявляет — double d=0;
1195 Вызывает QueryDoubleValue( &d )
1196 Возвращает d
```

<a id="sym-1941271"></a>

## tinyxml2::XMLAttribute::FloatValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1199 · function

```
float tinyxml2::XMLAttribute::FloatValue() const
```

AST · строки 1199–1203

```
1200 Объявляет — float f=0;
1201 Вызывает QueryFloatValue( &f )
1202 Возвращает f
```

<a id="sym-1941272"></a>

## tinyxml2::XMLAttribute::QueryIntValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1209 · prototype

```
XMLError tinyxml2::XMLAttribute::QueryIntValue(int * value) const
```

Комментарий исходника

```
QueryIntValue interprets the attribute as an integer, and returns the value
in the provided parameter. The function will return XML_SUCCESS on success,
and XML_WRONG_ATTRIBUTE_TYPE if the conversion is not successful.
```

<a id="sym-1941273"></a>

## tinyxml2::XMLAttribute::QueryUnsignedValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1211 · prototype

```
XMLError tinyxml2::XMLAttribute::QueryUnsignedValue(unsigned int * value) const
```

Комментарий исходника

```
See QueryIntValue
```

<a id="sym-1941274"></a>

## tinyxml2::XMLAttribute::QueryInt64Value

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1213 · prototype

```
XMLError tinyxml2::XMLAttribute::QueryInt64Value(int64_t * value) const
```

Комментарий исходника

```
See QueryIntValue
```

<a id="sym-1941275"></a>

## tinyxml2::XMLAttribute::QueryUnsigned64Value

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1215 · prototype

```
XMLError tinyxml2::XMLAttribute::QueryUnsigned64Value(uint64_t * value) const
```

Комментарий исходника

```
See QueryIntValue
```

<a id="sym-1941276"></a>

## tinyxml2::XMLAttribute::QueryBoolValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1217 · prototype

```
XMLError tinyxml2::XMLAttribute::QueryBoolValue(bool * value) const
```

Комментарий исходника

```
See QueryIntValue
```

<a id="sym-1941277"></a>

## tinyxml2::XMLAttribute::QueryDoubleValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1219 · prototype

```
XMLError tinyxml2::XMLAttribute::QueryDoubleValue(double * value) const
```

Комментарий исходника

```
See QueryIntValue
```

<a id="sym-1941278"></a>

## tinyxml2::XMLAttribute::QueryFloatValue

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1221 · prototype

```
XMLError tinyxml2::XMLAttribute::QueryFloatValue(float * value) const
```

Комментарий исходника

```
See QueryIntValue
```

<a id="sym-1941279"></a>

## tinyxml2::XMLAttribute::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1224 · prototype

```
void tinyxml2::XMLAttribute::SetAttribute(const char * value)
```

Комментарий исходника

```
Set the attribute to a string value.
```

<a id="sym-1941280"></a>

## tinyxml2::XMLAttribute::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1226 · prototype

```
void tinyxml2::XMLAttribute::SetAttribute(int value)
```

Комментарий исходника

```
Set the attribute to value.
```

<a id="sym-1941281"></a>

## tinyxml2::XMLAttribute::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1228 · prototype

```
void tinyxml2::XMLAttribute::SetAttribute(unsigned value)
```

Комментарий исходника

```
Set the attribute to value.
```

<a id="sym-1941282"></a>

## tinyxml2::XMLAttribute::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1230 · prototype

```
void tinyxml2::XMLAttribute::SetAttribute(int64_t value)
```

Комментарий исходника

```
Set the attribute to value.
```

<a id="sym-1941283"></a>

## tinyxml2::XMLAttribute::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1232 · prototype

```
void tinyxml2::XMLAttribute::SetAttribute(uint64_t value)
```

Комментарий исходника

```
Set the attribute to value.
```

<a id="sym-1941284"></a>

## tinyxml2::XMLAttribute::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1234 · prototype

```
void tinyxml2::XMLAttribute::SetAttribute(bool value)
```

Комментарий исходника

```
Set the attribute to value.
```

<a id="sym-1941285"></a>

## tinyxml2::XMLAttribute::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1236 · prototype

```
void tinyxml2::XMLAttribute::SetAttribute(double value)
```

Комментарий исходника

```
Set the attribute to value.
```

<a id="sym-1941286"></a>

## tinyxml2::XMLAttribute::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1238 · prototype

```
void tinyxml2::XMLAttribute::SetAttribute(float value)
```

Комментарий исходника

```
Set the attribute to value.
```

<a id="sym-1941287"></a>

## tinyxml2::XMLAttribute::XMLAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1243 · function

```
tinyxml2::XMLAttribute::XMLAttribute()
```

AST · строки 1243–1243

```
1243 Инициализирует — : _name(), _value(),_parseLineNum( 0 ), _next( 0 ), _memPool( 0 )
1243 Пустое тело функции.
```

<a id="sym-1941288"></a>

## tinyxml2::XMLAttribute::~XMLAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1244 · function

```
tinyxml2::XMLAttribute::~XMLAttribute()
```

AST · строки 1244–1244

```
1244 Пустое тело функции.
```

<a id="sym-1941289"></a>

## tinyxml2::XMLAttribute::XMLAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1246 · prototype

```
tinyxml2::XMLAttribute::XMLAttribute(const XMLAttribute &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941290"></a>

## tinyxml2::XMLAttribute::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1247 · prototype

```
void tinyxml2::XMLAttribute::operator =(const XMLAttribute &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941291"></a>

## tinyxml2::XMLAttribute::SetName

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1248 · prototype

```
void tinyxml2::XMLAttribute::SetName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941292"></a>

## tinyxml2::XMLAttribute::ParseDeep

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1250 · prototype

```
char * tinyxml2::XMLAttribute::ParseDeep(char * p,bool processEntities,int * curLineNumPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941293"></a>

## tinyxml2::XMLElement::Name

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1269 · function

```
const char * tinyxml2::XMLElement::Name() const
```

Возвращает результат Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1269–1271

```
1270 Возвращает Value()
```

<a id="sym-1941294"></a>

## tinyxml2::XMLElement::SetName

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1273 · function

```
void tinyxml2::XMLElement::SetName(const char * str,bool staticMem=false)
```

Передаёт управление SetValue с аргументами  str, staticMem . Сам вызов записан как отдельная инструкция.

AST · строки 1273–1275

```
1274 Вызывает SetValue( str, staticMem )
```

<a id="sym-1941295"></a>

## tinyxml2::XMLElement::ToElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1277 · function

```
XMLElement * tinyxml2::XMLElement::ToElement()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1277–1279

```
1278 Возвращает this
```

<a id="sym-1941296"></a>

## tinyxml2::XMLElement::ToElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1280 · function

```
const XMLElement * tinyxml2::XMLElement::ToElement() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1280–1282

```
1281 Возвращает this
```

<a id="sym-1941297"></a>

## tinyxml2::XMLElement::Accept

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1283 · prototype

```
bool tinyxml2::XMLElement::Accept(XMLVisitor * visitor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941298"></a>

## tinyxml2::XMLElement::Attribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1308 · prototype

```
const char * tinyxml2::XMLElement::Attribute(const char * name,const char * value=0) const
```

Комментарий исходника

```
Given an attribute name, Attribute() returns the value
for the attribute of that name, or null if none
exists. For example:

@verbatim
const char* value = ele->Attribute( "foo" );
@endverbatim

The 'value' parameter is normally null. However, if specified,
the attribute will only be returned if the 'name' and 'value'
match. This allow you to write code:

@verbatim
if ( ele->Attribute( "foo", "bar" ) ) callFooIsBar();
@endverbatim

rather than:
@verbatim
if ( ele->Attribute( "foo" ) ) {
if ( strcmp( ele->Attribute( "foo" ), "bar" ) == 0 ) callFooIsBar();
}
@endverbatim
```

<a id="sym-1941299"></a>

## tinyxml2::XMLElement::IntAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1316 · prototype

```
int tinyxml2::XMLElement::IntAttribute(const char * name,int defaultValue=0) const
```

Комментарий исходника

```
Given an attribute name, IntAttribute() returns the value
of the attribute interpreted as an integer. The default
value will be returned if the attribute isn't present,
or if there is an error. (For a method with error
checking, see QueryIntAttribute()).
```

<a id="sym-1941300"></a>

## tinyxml2::XMLElement::UnsignedAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1318 · prototype

```
unsigned tinyxml2::XMLElement::UnsignedAttribute(const char * name,unsigned defaultValue=0) const
```

Комментарий исходника

```
See IntAttribute()
```

<a id="sym-1941301"></a>

## tinyxml2::XMLElement::Int64Attribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1320 · prototype

```
int64_t tinyxml2::XMLElement::Int64Attribute(const char * name,int64_t defaultValue=0) const
```

Комментарий исходника

```
See IntAttribute()
```

<a id="sym-1941302"></a>

## tinyxml2::XMLElement::Unsigned64Attribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1322 · prototype

```
uint64_t tinyxml2::XMLElement::Unsigned64Attribute(const char * name,uint64_t defaultValue=0) const
```

Комментарий исходника

```
See IntAttribute()
```

<a id="sym-1941303"></a>

## tinyxml2::XMLElement::BoolAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1324 · prototype

```
bool tinyxml2::XMLElement::BoolAttribute(const char * name,bool defaultValue=false) const
```

Комментарий исходника

```
See IntAttribute()
```

<a id="sym-1941304"></a>

## tinyxml2::XMLElement::DoubleAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1326 · prototype

```
double tinyxml2::XMLElement::DoubleAttribute(const char * name,double defaultValue=0) const
```

Комментарий исходника

```
See IntAttribute()
```

<a id="sym-1941305"></a>

## tinyxml2::XMLElement::FloatAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1328 · prototype

```
float tinyxml2::XMLElement::FloatAttribute(const char * name,float defaultValue=0) const
```

Комментарий исходника

```
See IntAttribute()
```

<a id="sym-1941306"></a>

## tinyxml2::XMLElement::QueryIntAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1343 · function

```
XMLError tinyxml2::XMLElement::QueryIntAttribute(const char * name,int * value) const
```

AST · строки 1343–1349

```
1344 Объявляет — const XMLAttribute* a = FindAttribute( name );
1345 Если ( !a )
1346   Возвращает XML_NO_ATTRIBUTE
1348 Возвращает a->QueryIntValue( value )
```

<a id="sym-1941307"></a>

## tinyxml2::XMLElement::QueryUnsignedAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1352 · function

```
XMLError tinyxml2::XMLElement::QueryUnsignedAttribute(const char * name,unsigned int * value) const
```

AST · строки 1352–1358

```
1353 Объявляет — const XMLAttribute* a = FindAttribute( name );
1354 Если ( !a )
1355   Возвращает XML_NO_ATTRIBUTE
1357 Возвращает a->QueryUnsignedValue( value )
```

<a id="sym-1941308"></a>

## tinyxml2::XMLElement::QueryInt64Attribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1361 · function

```
XMLError tinyxml2::XMLElement::QueryInt64Attribute(const char * name,int64_t * value) const
```

AST · строки 1361–1367

```
1362 Объявляет — const XMLAttribute* a = FindAttribute(name);
1363 Если (!a)
1364   Возвращает XML_NO_ATTRIBUTE
1366 Возвращает a->QueryInt64Value(value)
```

<a id="sym-1941309"></a>

## tinyxml2::XMLElement::QueryUnsigned64Attribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1370 · function

```
XMLError tinyxml2::XMLElement::QueryUnsigned64Attribute(const char * name,uint64_t * value) const
```

AST · строки 1370–1376

```
1371 Объявляет — const XMLAttribute* a = FindAttribute(name);
1372 Если (!a)
1373   Возвращает XML_NO_ATTRIBUTE
1375 Возвращает a->QueryUnsigned64Value(value)
```

<a id="sym-1941310"></a>

## tinyxml2::XMLElement::QueryBoolAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1379 · function

```
XMLError tinyxml2::XMLElement::QueryBoolAttribute(const char * name,bool * value) const
```

AST · строки 1379–1385

```
1380 Объявляет — const XMLAttribute* a = FindAttribute( name );
1381 Если ( !a )
1382   Возвращает XML_NO_ATTRIBUTE
1384 Возвращает a->QueryBoolValue( value )
```

<a id="sym-1941311"></a>

## tinyxml2::XMLElement::QueryDoubleAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1387 · function

```
XMLError tinyxml2::XMLElement::QueryDoubleAttribute(const char * name,double * value) const
```

AST · строки 1387–1393

```
1388 Объявляет — const XMLAttribute* a = FindAttribute( name );
1389 Если ( !a )
1390   Возвращает XML_NO_ATTRIBUTE
1392 Возвращает a->QueryDoubleValue( value )
```

<a id="sym-1941312"></a>

## tinyxml2::XMLElement::QueryFloatAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1395 · function

```
XMLError tinyxml2::XMLElement::QueryFloatAttribute(const char * name,float * value) const
```

AST · строки 1395–1401

```
1396 Объявляет — const XMLAttribute* a = FindAttribute( name );
1397 Если ( !a )
1398   Возвращает XML_NO_ATTRIBUTE
1400 Возвращает a->QueryFloatValue( value )
```

<a id="sym-1941313"></a>

## tinyxml2::XMLElement::QueryStringAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1404 · function

```
XMLError tinyxml2::XMLElement::QueryStringAttribute(const char * name,const char ** value) const
```

AST · строки 1404–1411

```
1405 Объявляет — const XMLAttribute* a = FindAttribute(name);
1406 Если (!a)
1407   Возвращает XML_NO_ATTRIBUTE
1409 Записывает в *value значение a->Value()
1410 Возвращает XML_SUCCESS
```

<a id="sym-1941314"></a>

## tinyxml2::XMLElement::QueryAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1432 · function

```
XMLError tinyxml2::XMLElement::QueryAttribute(const char * name,int * value) const
```

Возвращает результат QueryIntAttribute с аргументами  name, value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1432–1434

```
1433 Возвращает QueryIntAttribute( name, value )
```

<a id="sym-1941315"></a>

## tinyxml2::XMLElement::QueryAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1436 · function

```
XMLError tinyxml2::XMLElement::QueryAttribute(const char * name,unsigned int * value) const
```

Возвращает результат QueryUnsignedAttribute с аргументами  name, value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1436–1438

```
1437 Возвращает QueryUnsignedAttribute( name, value )
```

<a id="sym-1941316"></a>

## tinyxml2::XMLElement::QueryAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1440 · function

```
XMLError tinyxml2::XMLElement::QueryAttribute(const char * name,int64_t * value) const
```

Возвращает результат QueryInt64Attribute с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1440–1442

```
1441 Возвращает QueryInt64Attribute(name, value)
```

<a id="sym-1941317"></a>

## tinyxml2::XMLElement::QueryAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1444 · function

```
XMLError tinyxml2::XMLElement::QueryAttribute(const char * name,uint64_t * value) const
```

Возвращает результат QueryUnsigned64Attribute с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1444–1446

```
1445 Возвращает QueryUnsigned64Attribute(name, value)
```

<a id="sym-1941318"></a>

## tinyxml2::XMLElement::QueryAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1448 · function

```
XMLError tinyxml2::XMLElement::QueryAttribute(const char * name,bool * value) const
```

Возвращает результат QueryBoolAttribute с аргументами  name, value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1448–1450

```
1449 Возвращает QueryBoolAttribute( name, value )
```

<a id="sym-1941319"></a>

## tinyxml2::XMLElement::QueryAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1452 · function

```
XMLError tinyxml2::XMLElement::QueryAttribute(const char * name,double * value) const
```

Возвращает результат QueryDoubleAttribute с аргументами  name, value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1452–1454

```
1453 Возвращает QueryDoubleAttribute( name, value )
```

<a id="sym-1941320"></a>

## tinyxml2::XMLElement::QueryAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1456 · function

```
XMLError tinyxml2::XMLElement::QueryAttribute(const char * name,float * value) const
```

Возвращает результат QueryFloatAttribute с аргументами  name, value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1456–1458

```
1457 Возвращает QueryFloatAttribute( name, value )
```

<a id="sym-1941321"></a>

## tinyxml2::XMLElement::QueryAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1460 · function

```
XMLError tinyxml2::XMLElement::QueryAttribute(const char * name,const char ** value) const
```

Возвращает результат QueryStringAttribute с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1460–1462

```
1461 Возвращает QueryStringAttribute(name, value)
```

<a id="sym-1941322"></a>

## tinyxml2::XMLElement::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1465 · function

```
void tinyxml2::XMLElement::SetAttribute(const char * name,const char * value)
```

AST · строки 1465–1468

```
1466 Объявляет — XMLAttribute* a = FindOrCreateAttribute( name );
1467 Вызывает a->SetAttribute( value )
```

<a id="sym-1941323"></a>

## tinyxml2::XMLElement::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1470 · function

```
void tinyxml2::XMLElement::SetAttribute(const char * name,int value)
```

AST · строки 1470–1473

```
1471 Объявляет — XMLAttribute* a = FindOrCreateAttribute( name );
1472 Вызывает a->SetAttribute( value )
```

<a id="sym-1941324"></a>

## tinyxml2::XMLElement::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1475 · function

```
void tinyxml2::XMLElement::SetAttribute(const char * name,unsigned value)
```

AST · строки 1475–1478

```
1476 Объявляет — XMLAttribute* a = FindOrCreateAttribute( name );
1477 Вызывает a->SetAttribute( value )
```

<a id="sym-1941325"></a>

## tinyxml2::XMLElement::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1481 · function

```
void tinyxml2::XMLElement::SetAttribute(const char * name,int64_t value)
```

AST · строки 1481–1484

```
1482 Объявляет — XMLAttribute* a = FindOrCreateAttribute(name);
1483 Вызывает a->SetAttribute(value)
```

<a id="sym-1941326"></a>

## tinyxml2::XMLElement::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1487 · function

```
void tinyxml2::XMLElement::SetAttribute(const char * name,uint64_t value)
```

AST · строки 1487–1490

```
1488 Объявляет — XMLAttribute* a = FindOrCreateAttribute(name);
1489 Вызывает a->SetAttribute(value)
```

<a id="sym-1941327"></a>

## tinyxml2::XMLElement::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1493 · function

```
void tinyxml2::XMLElement::SetAttribute(const char * name,bool value)
```

AST · строки 1493–1496

```
1494 Объявляет — XMLAttribute* a = FindOrCreateAttribute( name );
1495 Вызывает a->SetAttribute( value )
```

<a id="sym-1941328"></a>

## tinyxml2::XMLElement::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1498 · function

```
void tinyxml2::XMLElement::SetAttribute(const char * name,double value)
```

AST · строки 1498–1501

```
1499 Объявляет — XMLAttribute* a = FindOrCreateAttribute( name );
1500 Вызывает a->SetAttribute( value )
```

<a id="sym-1941329"></a>

## tinyxml2::XMLElement::SetAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1503 · function

```
void tinyxml2::XMLElement::SetAttribute(const char * name,float value)
```

AST · строки 1503–1506

```
1504 Объявляет — XMLAttribute* a = FindOrCreateAttribute( name );
1505 Вызывает a->SetAttribute( value )
```

<a id="sym-1941330"></a>

## tinyxml2::XMLElement::DeleteAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1511 · prototype

```
void tinyxml2::XMLElement::DeleteAttribute(const char * name)
```

Комментарий исходника

```
Delete an attribute.
```

<a id="sym-1941331"></a>

## tinyxml2::XMLElement::FirstAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1514 · function

```
const XMLAttribute * tinyxml2::XMLElement::FirstAttribute() const
```

AST · строки 1514–1516

```
1515 Возвращает _rootAttribute
```

<a id="sym-1941332"></a>

## tinyxml2::XMLElement::FindAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1518 · prototype

```
const XMLAttribute * tinyxml2::XMLElement::FindAttribute(const char * name) const
```

Комментарий исходника

```
Query a specific attribute in the list.
```

<a id="sym-1941333"></a>

## tinyxml2::XMLElement::GetText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1548 · prototype

```
const char * tinyxml2::XMLElement::GetText() const
```

Комментарий исходника

```
Convenience function for easy access to the text inside an element. Although easy
and concise, GetText() is limited compared to getting the XMLText child
and accessing it directly.

If the first child of 'this' is a XMLText, the GetText()
returns the character string of the Text node, else null is returned.

This is a convenient method for getting the text of simple contained text:
@verbatim
<foo>This is text</foo>
const char* str = fooElement->GetText();
@endverbatim

'str' will be a pointer to "This is text".

Note that this function can be misleading. If the element foo was created from
this XML:
@verbatim
<foo><b>This is text</b></foo>
@endverbatim

then the value of str would be null. The first child node isn't a text node, it is
another element. From this XML:
@verbatim
<foo>This is <b>text</b></foo>
@endverbatim
GetText() will return "This is ".
```

<a id="sym-1941334"></a>

## tinyxml2::XMLElement::SetText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1584 · prototype

```
void tinyxml2::XMLElement::SetText(const char * inText)
```

Комментарий исходника

```
Convenience function for easy access to the text inside an element. Although easy
and concise, SetText() is limited compared to creating an XMLText child
and mutating it directly.

If the first child of 'this' is a XMLText, SetText() sets its value to
the given string, otherwise it will create a first child that is an XMLText.

This is a convenient method for setting the text of simple contained text:
@verbatim
<foo>This is text</foo>
fooElement->SetText( "Hullaballoo!" );
<foo>Hullaballoo!</foo>
@endverbatim

Note that this function can be misleading. If the element foo was created from
this XML:
@verbatim
<foo><b>This is text</b></foo>
@endverbatim

then it will not change "This is text", but rather prefix it with a text element:
@verbatim
<foo>Hullaballoo!<b>This is text</b></foo>
@endverbatim

For this XML:
@verbatim
<foo />
@endverbatim
SetText() will generate
@verbatim
<foo>Hullaballoo!</foo>
@endverbatim
```

<a id="sym-1941335"></a>

## tinyxml2::XMLElement::SetText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1586 · prototype

```
void tinyxml2::XMLElement::SetText(int value)
```

Комментарий исходника

```
Convenience method for setting text inside an element. See SetText() for important limitations.
```

<a id="sym-1941336"></a>

## tinyxml2::XMLElement::SetText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1588 · prototype

```
void tinyxml2::XMLElement::SetText(unsigned value)
```

Комментарий исходника

```
Convenience method for setting text inside an element. See SetText() for important limitations.
```

<a id="sym-1941337"></a>

## tinyxml2::XMLElement::SetText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1590 · prototype

```
void tinyxml2::XMLElement::SetText(int64_t value)
```

Комментарий исходника

```
Convenience method for setting text inside an element. See SetText() for important limitations.
```

<a id="sym-1941338"></a>

## tinyxml2::XMLElement::SetText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1592 · prototype

```
void tinyxml2::XMLElement::SetText(uint64_t value)
```

Комментарий исходника

```
Convenience method for setting text inside an element. See SetText() for important limitations.
```

<a id="sym-1941339"></a>

## tinyxml2::XMLElement::SetText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1594 · prototype

```
void tinyxml2::XMLElement::SetText(bool value)
```

Комментарий исходника

```
Convenience method for setting text inside an element. See SetText() for important limitations.
```

<a id="sym-1941340"></a>

## tinyxml2::XMLElement::SetText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1596 · prototype

```
void tinyxml2::XMLElement::SetText(double value)
```

Комментарий исходника

```
Convenience method for setting text inside an element. See SetText() for important limitations.
```

<a id="sym-1941341"></a>

## tinyxml2::XMLElement::SetText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1598 · prototype

```
void tinyxml2::XMLElement::SetText(float value)
```

Комментарий исходника

```
Convenience method for setting text inside an element. See SetText() for important limitations.
```

<a id="sym-1941342"></a>

## tinyxml2::XMLElement::QueryIntText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1626 · prototype

```
XMLError tinyxml2::XMLElement::QueryIntText(int * ival) const
```

Комментарий исходника

```
Convenience method to query the value of a child text node. This is probably best
shown by example. Given you have a document is this form:
@verbatim
<point>
<x>1</x>
<y>1.4</y>
</point>
@endverbatim

The QueryIntText() and similar functions provide a safe and easier way to get to the
"value" of x and y.

@verbatim
int x = 0;
float y = 0;	// types of x and y are contrived for example
const XMLElement* xElement = pointElement->FirstChildElement( "x" );
const XMLElement* yElement = pointElement->FirstChildElement( "y" );
xElement->QueryIntText( &x );
yElement->QueryFloatText( &y );
@endverbatim

@returns XML_SUCCESS (0) on success, XML_CAN_NOT_CONVERT_TEXT if the text cannot be converted
to the requested type, and XML_NO_TEXT_NODE if there is no child text to query.
```

<a id="sym-1941343"></a>

## tinyxml2::XMLElement::QueryUnsignedText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1628 · prototype

```
XMLError tinyxml2::XMLElement::QueryUnsignedText(unsigned * uval) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941344"></a>

## tinyxml2::XMLElement::QueryInt64Text

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1630 · prototype

```
XMLError tinyxml2::XMLElement::QueryInt64Text(int64_t * uval) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941345"></a>

## tinyxml2::XMLElement::QueryUnsigned64Text

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1632 · prototype

```
XMLError tinyxml2::XMLElement::QueryUnsigned64Text(uint64_t * uval) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941346"></a>

## tinyxml2::XMLElement::QueryBoolText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1634 · prototype

```
XMLError tinyxml2::XMLElement::QueryBoolText(bool * bval) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941347"></a>

## tinyxml2::XMLElement::QueryDoubleText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1636 · prototype

```
XMLError tinyxml2::XMLElement::QueryDoubleText(double * dval) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941348"></a>

## tinyxml2::XMLElement::QueryFloatText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1638 · prototype

```
XMLError tinyxml2::XMLElement::QueryFloatText(float * fval) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941349"></a>

## tinyxml2::XMLElement::IntText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1640 · prototype

```
int tinyxml2::XMLElement::IntText(int defaultValue=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941350"></a>

## tinyxml2::XMLElement::UnsignedText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1643 · prototype

```
unsigned tinyxml2::XMLElement::UnsignedText(unsigned defaultValue=0) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941351"></a>

## tinyxml2::XMLElement::Int64Text

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1645 · prototype

```
int64_t tinyxml2::XMLElement::Int64Text(int64_t defaultValue=0) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941352"></a>

## tinyxml2::XMLElement::Unsigned64Text

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1647 · prototype

```
uint64_t tinyxml2::XMLElement::Unsigned64Text(uint64_t defaultValue=0) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941353"></a>

## tinyxml2::XMLElement::BoolText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1649 · prototype

```
bool tinyxml2::XMLElement::BoolText(bool defaultValue=false) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941354"></a>

## tinyxml2::XMLElement::DoubleText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1651 · prototype

```
double tinyxml2::XMLElement::DoubleText(double defaultValue=0) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941355"></a>

## tinyxml2::XMLElement::FloatText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1653 · prototype

```
float tinyxml2::XMLElement::FloatText(float defaultValue=0) const
```

Комментарий исходника

```
See QueryIntText()
```

<a id="sym-1941356"></a>

## tinyxml2::XMLElement::InsertNewChildElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1659 · prototype

```
XMLElement * tinyxml2::XMLElement::InsertNewChildElement(const char * name)
```

Комментарий исходника

```
Convenience method to create a new XMLElement and add it as last (right)
child of this node. Returns the created and inserted element.
```

<a id="sym-1941357"></a>

## tinyxml2::XMLElement::InsertNewComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1661 · prototype

```
XMLComment * tinyxml2::XMLElement::InsertNewComment(const char * comment)
```

Комментарий исходника

```
See InsertNewChildElement()
```

<a id="sym-1941358"></a>

## tinyxml2::XMLElement::InsertNewText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1663 · prototype

```
XMLText * tinyxml2::XMLElement::InsertNewText(const char * text)
```

Комментарий исходника

```
See InsertNewChildElement()
```

<a id="sym-1941359"></a>

## tinyxml2::XMLElement::InsertNewDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1665 · prototype

```
XMLDeclaration * tinyxml2::XMLElement::InsertNewDeclaration(const char * text)
```

Комментарий исходника

```
See InsertNewChildElement()
```

<a id="sym-1941360"></a>

## tinyxml2::XMLElement::InsertNewUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1667 · prototype

```
XMLUnknown * tinyxml2::XMLElement::InsertNewUnknown(const char * text)
```

Комментарий исходника

```
See InsertNewChildElement()
```

<a id="sym-1941361"></a>

## tinyxml2::XMLElement::ClosingType

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1676 · function

```
ElementClosingType tinyxml2::XMLElement::ClosingType() const
```

AST · строки 1676–1678

```
1677 Возвращает _closingType
```

<a id="sym-1941362"></a>

## tinyxml2::XMLElement::ShallowClone

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1679 · prototype

```
XMLNode * tinyxml2::XMLElement::ShallowClone(XMLDocument * document) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941363"></a>

## tinyxml2::XMLElement::ShallowEqual

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1680 · prototype

```
bool tinyxml2::XMLElement::ShallowEqual(const XMLNode * compare) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941364"></a>

## tinyxml2::XMLElement::ParseDeep

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1683 · prototype

```
char * tinyxml2::XMLElement::ParseDeep(char * p,StrPair * parentEndTag,int * curLineNumPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941365"></a>

## tinyxml2::XMLElement::XMLElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1686 · prototype

```
tinyxml2::XMLElement::XMLElement(XMLDocument * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941366"></a>

## tinyxml2::XMLElement::~XMLElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1687 · prototype

```
tinyxml2::XMLElement::~XMLElement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941367"></a>

## tinyxml2::XMLElement::XMLElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1688 · prototype

```
tinyxml2::XMLElement::XMLElement(const XMLElement &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941368"></a>

## tinyxml2::XMLElement::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1689 · prototype

```
void tinyxml2::XMLElement::operator =(const XMLElement &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941369"></a>

## tinyxml2::XMLElement::FindOrCreateAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1691 · prototype

```
XMLAttribute * tinyxml2::XMLElement::FindOrCreateAttribute(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941370"></a>

## tinyxml2::XMLElement::ParseAttributes

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1692 · prototype

```
char * tinyxml2::XMLElement::ParseAttributes(char * p,int * curLineNumPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941371"></a>

## tinyxml2::XMLElement::DeleteAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1693 · prototype

```
void tinyxml2::XMLElement::DeleteAttribute(XMLAttribute * attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941372"></a>

## tinyxml2::XMLElement::CreateAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1694 · prototype

```
XMLAttribute * tinyxml2::XMLElement::CreateAttribute()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941373"></a>

## tinyxml2::XMLDocument::XMLDocument

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1728 · prototype

```
tinyxml2::XMLDocument::XMLDocument(bool processEntities=true,Whitespace whitespaceMode=PRESERVE_WHITESPACE)
```

Комментарий исходника

```
constructor
```

<a id="sym-1941374"></a>

## tinyxml2::XMLDocument::~XMLDocument

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1729 · prototype

```
tinyxml2::XMLDocument::~XMLDocument()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941375"></a>

## tinyxml2::XMLDocument::ToDocument

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1731 · function

```
XMLDocument * tinyxml2::XMLDocument::ToDocument()
```

AST · строки 1731–1734

```
1732 Вызывает TIXMLASSERT( this == _document )
1733 Возвращает this
```

<a id="sym-1941376"></a>

## tinyxml2::XMLDocument::ToDocument

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1735 · function

```
const XMLDocument * tinyxml2::XMLDocument::ToDocument() const
```

AST · строки 1735–1738

```
1736 Вызывает TIXMLASSERT( this == _document )
1737 Возвращает this
```

<a id="sym-1941377"></a>

## tinyxml2::XMLDocument::Parse

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1750 · prototype

```
XMLError tinyxml2::XMLDocument::Parse(const char * xml,size_t nBytes=static_cast<size_t> (-1))
```

Комментарий исходника

```
Parse an XML file from a character string.
Returns XML_SUCCESS (0) on success, or
an errorID.

You may optionally pass in the 'nBytes', which is
the number of bytes which will be parsed. If not
specified, TinyXML-2 will assume 'xml' points to a
null terminated string.
```

<a id="sym-1941378"></a>

## tinyxml2::XMLDocument::LoadFile

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1757 · prototype

```
XMLError tinyxml2::XMLDocument::LoadFile(const char * filename)
```

Комментарий исходника

```
Load an XML file from disk.
Returns XML_SUCCESS (0) on success, or
an errorID.
```

<a id="sym-1941379"></a>

## tinyxml2::XMLDocument::LoadFile

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1770 · prototype

```
XMLError tinyxml2::XMLDocument::LoadFile(FILE *)
```

Комментарий исходника

```
Load an XML file from disk. You are responsible
for providing and closing the FILE*.

NOTE: The file should be opened as binary ("rb")
not text in order for TinyXML-2 to correctly
do newline normalization.

Returns XML_SUCCESS (0) on success, or
an errorID.
```

<a id="sym-1941380"></a>

## tinyxml2::XMLDocument::SaveFile

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1777 · prototype

```
XMLError tinyxml2::XMLDocument::SaveFile(const char * filename,bool compact=false)
```

Комментарий исходника

```
Save the XML file to disk.
Returns XML_SUCCESS (0) on success, or
an errorID.
```

<a id="sym-1941381"></a>

## tinyxml2::XMLDocument::SaveFile

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1786 · prototype

```
XMLError tinyxml2::XMLDocument::SaveFile(FILE * fp,bool compact=false)
```

Комментарий исходника

```
Save the XML file to disk. You are responsible
for providing and closing the FILE*.

Returns XML_SUCCESS (0) on success, or
an errorID.
```

<a id="sym-1941382"></a>

## tinyxml2::XMLDocument::ProcessEntities

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1788 · function

```
bool tinyxml2::XMLDocument::ProcessEntities() const
```

AST · строки 1788–1790

```
1789 Возвращает _processEntities
```

<a id="sym-1941383"></a>

## tinyxml2::XMLDocument::WhitespaceMode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1791 · function

```
Whitespace tinyxml2::XMLDocument::WhitespaceMode() const
```

AST · строки 1791–1793

```
1792 Возвращает _whitespaceMode
```

<a id="sym-1941384"></a>

## tinyxml2::XMLDocument::HasBOM

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1798 · function

```
bool tinyxml2::XMLDocument::HasBOM() const
```

AST · строки 1798–1800

```
1799 Возвращает _writeBOM
```

<a id="sym-1941385"></a>

## tinyxml2::XMLDocument::SetBOM

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1803 · function

```
void tinyxml2::XMLDocument::SetBOM(bool useBOM)
```

Выполняет присваивание _writeBOM из useBOM. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1803–1805

```
1804 Записывает в _writeBOM значение useBOM
```

<a id="sym-1941386"></a>

## tinyxml2::XMLDocument::RootElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1810 · function

```
XMLElement * tinyxml2::XMLDocument::RootElement()
```

Возвращает результат FirstChildElement без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1810–1812

```
1811 Возвращает FirstChildElement()
```

<a id="sym-1941387"></a>

## tinyxml2::XMLDocument::RootElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1813 · function

```
const XMLElement * tinyxml2::XMLDocument::RootElement() const
```

Возвращает результат FirstChildElement без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1813–1815

```
1814 Возвращает FirstChildElement()
```

<a id="sym-1941388"></a>

## tinyxml2::XMLDocument::Print

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1831 · prototype

```
void tinyxml2::XMLDocument::Print(XMLPrinter * streamer=0) const
```

Комментарий исходника

```
Print the Document. If the Printer is not provided, it will
print to stdout. If you provide Printer, this can print to a file:
@verbatim
XMLPrinter printer( fp );
doc.Print( &printer );
@endverbatim

Or you can use a printer to print to memory:
@verbatim
XMLPrinter printer;
doc.Print( &printer );
// printer.CStr() has a const char* to the XML
@endverbatim
```

<a id="sym-1941389"></a>

## tinyxml2::XMLDocument::Accept

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1832 · prototype

```
bool tinyxml2::XMLDocument::Accept(XMLVisitor * visitor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941390"></a>

## tinyxml2::XMLDocument::NewElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1839 · prototype

```
XMLElement * tinyxml2::XMLDocument::NewElement(const char * name)
```

Комментарий исходника

```
Create a new Element associated with
this Document. The memory for the Element
is managed by the Document.
```

<a id="sym-1941391"></a>

## tinyxml2::XMLDocument::NewComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1845 · prototype

```
XMLComment * tinyxml2::XMLDocument::NewComment(const char * comment)
```

Комментарий исходника

```
Create a new Comment associated with
this Document. The memory for the Comment
is managed by the Document.
```

<a id="sym-1941392"></a>

## tinyxml2::XMLDocument::NewText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1851 · prototype

```
XMLText * tinyxml2::XMLDocument::NewText(const char * text)
```

Комментарий исходника

```
Create a new Text associated with
this Document. The memory for the Text
is managed by the Document.
```

<a id="sym-1941393"></a>

## tinyxml2::XMLDocument::NewDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1863 · prototype

```
XMLDeclaration * tinyxml2::XMLDocument::NewDeclaration(const char * text=0)
```

Комментарий исходника

```
Create a new Declaration associated with
this Document. The memory for the object
is managed by the Document.

If the 'text' param is null, the standard
declaration is used.:
@verbatim
<?xml version="1.0" encoding="UTF-8"?>
@endverbatim
```

<a id="sym-1941394"></a>

## tinyxml2::XMLDocument::NewUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1869 · prototype

```
XMLUnknown * tinyxml2::XMLDocument::NewUnknown(const char * text)
```

Комментарий исходника

```
Create a new Unknown associated with
this Document. The memory for the object
is managed by the Document.
```

<a id="sym-1941395"></a>

## tinyxml2::XMLDocument::DeleteNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1875 · prototype

```
void tinyxml2::XMLDocument::DeleteNode(XMLNode * node)
```

Комментарий исходника

```
Delete a node associated with this document.
It will be unlinked from the DOM.
```

<a id="sym-1941396"></a>

## tinyxml2::XMLDocument::ClearError

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1878 · prototype

```
void tinyxml2::XMLDocument::ClearError()
```

Комментарий исходника

```
Clears the error flags.
```

<a id="sym-1941397"></a>

## tinyxml2::XMLDocument::Error

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1881 · function

```
bool tinyxml2::XMLDocument::Error() const
```

Результат определяет оператор != для левого операнда _errorID и правого операнда XML_SUCCESS.

AST · строки 1881–1883

```
1882 Возвращает _errorID != XML_SUCCESS
```

<a id="sym-1941398"></a>

## tinyxml2::XMLDocument::ErrorID

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1885 · function

```
XMLError tinyxml2::XMLDocument::ErrorID() const
```

AST · строки 1885–1887

```
1886 Возвращает _errorID
```

<a id="sym-1941399"></a>

## tinyxml2::XMLDocument::ErrorName

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1888 · prototype

```
const char * tinyxml2::XMLDocument::ErrorName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1941400"></a>

## tinyxml2::XMLDocument::ErrorIDToName

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1889 · prototype

```
const char * tinyxml2::XMLDocument::ErrorIDToName(XMLError errorID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941401"></a>

## tinyxml2::XMLDocument::ErrorStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1894 · prototype

```
const char * tinyxml2::XMLDocument::ErrorStr() const
```

Комментарий исходника

```
Returns a "long form" error description. A hopefully helpful
diagnostic with location, line number, and/or additional info.
```

<a id="sym-1941402"></a>

## tinyxml2::XMLDocument::PrintError

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1897 · prototype

```
void tinyxml2::XMLDocument::PrintError() const
```

Комментарий исходника

```
A (trivial) utility function that prints the ErrorStr() to stdout.
```

<a id="sym-1941403"></a>

## tinyxml2::XMLDocument::ErrorLineNum

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1900 · function

```
int tinyxml2::XMLDocument::ErrorLineNum() const
```

AST · строки 1900–1903

```
1902 Возвращает _errorLineNum
```

<a id="sym-1941404"></a>

## tinyxml2::XMLDocument::Clear

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1906 · prototype

```
void tinyxml2::XMLDocument::Clear()
```

Комментарий исходника

```
Clear the document, resetting it to the initial state.
```

<a id="sym-1941405"></a>

## tinyxml2::XMLDocument::DeepCopy

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1915 · prototype

```
void tinyxml2::XMLDocument::DeepCopy(XMLDocument * target) const
```

Комментарий исходника

```
Copies this document to a target document.
The target will be completely cleared before the copy.
If you want to copy a sub-tree, see XMLNode::DeepClone().

NOTE: that the 'target' must be non-null.
```

<a id="sym-1941406"></a>

## tinyxml2::XMLDocument::Identify

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1918 · prototype

```
char * tinyxml2::XMLDocument::Identify(char * p,XMLNode ** node)
```

Комментарий исходника

```
internal
```

<a id="sym-1941407"></a>

## tinyxml2::XMLDocument::MarkInUse

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1921 · prototype

```
void tinyxml2::XMLDocument::MarkInUse(const XMLNode * const)
```

Комментарий исходника

```
internal
```

<a id="sym-1941408"></a>

## tinyxml2::XMLDocument::ShallowClone

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1923 · function

```
XMLNode * tinyxml2::XMLDocument::ShallowClone(XMLDocument *) const
```

AST · строки 1923–1925

```
1924 Возвращает 0
```

<a id="sym-1941409"></a>

## tinyxml2::XMLDocument::ShallowEqual

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1926 · function

```
bool tinyxml2::XMLDocument::ShallowEqual(const XMLNode *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1926–1928

```
1927 Возвращает false
```

<a id="sym-1941410"></a>

## tinyxml2::XMLDocument::XMLDocument

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1931 · prototype

```
tinyxml2::XMLDocument::XMLDocument(const XMLDocument &)
```

Вхождение вызова · строки 1931–1931

```
1931 В теле другой функции вызывается XMLDocument( const XMLDocument& ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1941411"></a>

## tinyxml2::XMLDocument::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1932 · prototype

```
void tinyxml2::XMLDocument::operator =(const XMLDocument &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941412"></a>

## tinyxml2::XMLDocument::Parse

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1958 · prototype

```
void tinyxml2::XMLDocument::Parse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941413"></a>

## tinyxml2::XMLDocument::SetError

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1960 · prototype

```
void tinyxml2::XMLDocument::SetError(XMLError error,int lineNum,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941414"></a>

## tinyxml2::XMLDocument::DepthTracker::DepthTracker

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1967 · function

```
tinyxml2::XMLDocument::DepthTracker::DepthTracker(XMLDocument * document)
```

AST · строки 1967–1970

```
1968 Записывает в this->_document значение document
1969 Вызывает document->PushDepth()
```

<a id="sym-1941415"></a>

## tinyxml2::XMLDocument::DepthTracker::~DepthTracker

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1971 · function

```
tinyxml2::XMLDocument::DepthTracker::~DepthTracker()
```

Передаёт управление _document->PopDepth без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1971–1973

```
1972 Вызывает _document->PopDepth()
```

<a id="sym-1941416"></a>

## tinyxml2::XMLDocument::PushDepth

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1977 · prototype

```
void tinyxml2::XMLDocument::PushDepth()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941417"></a>

## tinyxml2::XMLDocument::PopDepth

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1978 · prototype

```
void tinyxml2::XMLDocument::PopDepth()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941418"></a>

## tinyxml2::XMLDocument::CreateUnlinkedNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1981 · prototype

```
NodeType * tinyxml2::XMLDocument::CreateUnlinkedNode(MemPoolT<PoolElementSize> & pool)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941419)

<a id="sym-1941419"></a>

## tinyxml2::XMLDocument::CreateUnlinkedNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 1985 · function

```
NodeType * tinyxml2::XMLDocument::CreateUnlinkedNode(MemPoolT<PoolElementSize> & pool)
```

AST · строки 1985–1995

```
1987 Вызывает TIXMLASSERT( sizeof( NodeType ) == PoolElementSize )
1988 Вызывает TIXMLASSERT( sizeof( NodeType ) == pool.ItemSize() )
1989 Объявляет — NodeType* returnNode = new (pool.Alloc()) NodeType( this );
1990 Вызывает TIXMLASSERT( returnNode )
1991 Записывает в returnNode->_memPool значение &pool
1993 Вызывает _unlinked.Push(returnNode)
1994 Возвращает returnNode
```

<a id="sym-1941420"></a>

## tinyxml2::XMLHandle::XMLHandle

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2056 · function

```
tinyxml2::XMLHandle::XMLHandle(XMLNode * node)
```

AST · строки 2056–2057

```
2056 Инициализирует — : _node( node )
2056 Пустое тело функции.
```

<a id="sym-1941421"></a>

## tinyxml2::XMLHandle::XMLHandle

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2059 · function

```
tinyxml2::XMLHandle::XMLHandle(XMLNode & node)
```

AST · строки 2059–2060

```
2059 Инициализирует — : _node( &node )
2059 Пустое тело функции.
```

<a id="sym-1941422"></a>

## tinyxml2::XMLHandle::XMLHandle

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2062 · function

```
tinyxml2::XMLHandle::XMLHandle(const XMLHandle & ref)
```

AST · строки 2062–2063

```
2062 Инициализирует — : _node( ref._node )
2062 Пустое тело функции.
```

<a id="sym-1941423"></a>

## tinyxml2::XMLHandle::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2065 · function

```
XMLHandle & tinyxml2::XMLHandle::operator =(const XMLHandle & ref)
```

Границы Ctags · строки 2065–2068

```
2066 Записывает в _node значение ref._node
2067 Возвращает *this
```

<a id="sym-1941424"></a>

## tinyxml2::XMLHandle::FirstChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2071 · function

```
XMLHandle tinyxml2::XMLHandle::FirstChild()
```

AST · строки 2071–2073

```
2072 Возвращает XMLHandle( _node ? _node->FirstChild() : 0 )
```

<a id="sym-1941425"></a>

## tinyxml2::XMLHandle::FirstChildElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2075 · function

```
XMLHandle tinyxml2::XMLHandle::FirstChildElement(const char * name=0)
```

AST · строки 2075–2077

```
2076 Возвращает XMLHandle( _node ? _node->FirstChildElement( name ) : 0 )
```

<a id="sym-1941426"></a>

## tinyxml2::XMLHandle::LastChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2079 · function

```
XMLHandle tinyxml2::XMLHandle::LastChild()
```

AST · строки 2079–2081

```
2080 Возвращает XMLHandle( _node ? _node->LastChild() : 0 )
```

<a id="sym-1941427"></a>

## tinyxml2::XMLHandle::LastChildElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2083 · function

```
XMLHandle tinyxml2::XMLHandle::LastChildElement(const char * name=0)
```

AST · строки 2083–2085

```
2084 Возвращает XMLHandle( _node ? _node->LastChildElement( name ) : 0 )
```

<a id="sym-1941428"></a>

## tinyxml2::XMLHandle::PreviousSibling

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2087 · function

```
XMLHandle tinyxml2::XMLHandle::PreviousSibling()
```

AST · строки 2087–2089

```
2088 Возвращает XMLHandle( _node ? _node->PreviousSibling() : 0 )
```

<a id="sym-1941429"></a>

## tinyxml2::XMLHandle::PreviousSiblingElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2091 · function

```
XMLHandle tinyxml2::XMLHandle::PreviousSiblingElement(const char * name=0)
```

AST · строки 2091–2093

```
2092 Возвращает XMLHandle( _node ? _node->PreviousSiblingElement( name ) : 0 )
```

<a id="sym-1941430"></a>

## tinyxml2::XMLHandle::NextSibling

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2095 · function

```
XMLHandle tinyxml2::XMLHandle::NextSibling()
```

AST · строки 2095–2097

```
2096 Возвращает XMLHandle( _node ? _node->NextSibling() : 0 )
```

<a id="sym-1941431"></a>

## tinyxml2::XMLHandle::NextSiblingElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2099 · function

```
XMLHandle tinyxml2::XMLHandle::NextSiblingElement(const char * name=0)
```

AST · строки 2099–2101

```
2100 Возвращает XMLHandle( _node ? _node->NextSiblingElement( name ) : 0 )
```

<a id="sym-1941432"></a>

## tinyxml2::XMLHandle::ToNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2104 · function

```
XMLNode * tinyxml2::XMLHandle::ToNode()
```

AST · строки 2104–2106

```
2105 Возвращает _node
```

<a id="sym-1941433"></a>

## tinyxml2::XMLHandle::ToElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2108 · function

```
XMLElement * tinyxml2::XMLHandle::ToElement()
```

AST · строки 2108–2110

```
2109 Возвращает ( _node ? _node->ToElement() : 0 )
```

<a id="sym-1941434"></a>

## tinyxml2::XMLHandle::ToText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2112 · function

```
XMLText * tinyxml2::XMLHandle::ToText()
```

AST · строки 2112–2114

```
2113 Возвращает ( _node ? _node->ToText() : 0 )
```

<a id="sym-1941435"></a>

## tinyxml2::XMLHandle::ToUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2116 · function

```
XMLUnknown * tinyxml2::XMLHandle::ToUnknown()
```

AST · строки 2116–2118

```
2117 Возвращает ( _node ? _node->ToUnknown() : 0 )
```

<a id="sym-1941436"></a>

## tinyxml2::XMLHandle::ToDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2120 · function

```
XMLDeclaration * tinyxml2::XMLHandle::ToDeclaration()
```

AST · строки 2120–2122

```
2121 Возвращает ( _node ? _node->ToDeclaration() : 0 )
```

<a id="sym-1941437"></a>

## tinyxml2::XMLConstHandle::XMLConstHandle

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2136 · function

```
tinyxml2::XMLConstHandle::XMLConstHandle(const XMLNode * node)
```

AST · строки 2136–2137

```
2136 Инициализирует — : _node( node )
2136 Пустое тело функции.
```

<a id="sym-1941438"></a>

## tinyxml2::XMLConstHandle::XMLConstHandle

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2138 · function

```
tinyxml2::XMLConstHandle::XMLConstHandle(const XMLNode & node)
```

AST · строки 2138–2139

```
2138 Инициализирует — : _node( &node )
2138 Пустое тело функции.
```

<a id="sym-1941439"></a>

## tinyxml2::XMLConstHandle::XMLConstHandle

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2140 · function

```
tinyxml2::XMLConstHandle::XMLConstHandle(const XMLConstHandle & ref)
```

AST · строки 2140–2141

```
2140 Инициализирует — : _node( ref._node )
2140 Пустое тело функции.
```

<a id="sym-1941440"></a>

## tinyxml2::XMLConstHandle::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2143 · function

```
XMLConstHandle & tinyxml2::XMLConstHandle::operator =(const XMLConstHandle & ref)
```

Границы Ctags · строки 2143–2146

```
2144 Записывает в _node значение ref._node
2145 Возвращает *this
```

<a id="sym-1941441"></a>

## tinyxml2::XMLConstHandle::FirstChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2148 · function

```
const XMLConstHandle tinyxml2::XMLConstHandle::FirstChild() const
```

AST · строки 2148–2150

```
2149 Возвращает XMLConstHandle( _node ? _node->FirstChild() : 0 )
```

<a id="sym-1941442"></a>

## tinyxml2::XMLConstHandle::FirstChildElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2151 · function

```
const XMLConstHandle tinyxml2::XMLConstHandle::FirstChildElement(const char * name=0) const
```

AST · строки 2151–2153

```
2152 Возвращает XMLConstHandle( _node ? _node->FirstChildElement( name ) : 0 )
```

<a id="sym-1941443"></a>

## tinyxml2::XMLConstHandle::LastChild

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2154 · function

```
const XMLConstHandle tinyxml2::XMLConstHandle::LastChild() const
```

AST · строки 2154–2156

```
2155 Возвращает XMLConstHandle( _node ? _node->LastChild() : 0 )
```

<a id="sym-1941444"></a>

## tinyxml2::XMLConstHandle::LastChildElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2157 · function

```
const XMLConstHandle tinyxml2::XMLConstHandle::LastChildElement(const char * name=0) const
```

AST · строки 2157–2159

```
2158 Возвращает XMLConstHandle( _node ? _node->LastChildElement( name ) : 0 )
```

<a id="sym-1941445"></a>

## tinyxml2::XMLConstHandle::PreviousSibling

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2160 · function

```
const XMLConstHandle tinyxml2::XMLConstHandle::PreviousSibling() const
```

AST · строки 2160–2162

```
2161 Возвращает XMLConstHandle( _node ? _node->PreviousSibling() : 0 )
```

<a id="sym-1941446"></a>

## tinyxml2::XMLConstHandle::PreviousSiblingElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2163 · function

```
const XMLConstHandle tinyxml2::XMLConstHandle::PreviousSiblingElement(const char * name=0) const
```

AST · строки 2163–2165

```
2164 Возвращает XMLConstHandle( _node ? _node->PreviousSiblingElement( name ) : 0 )
```

<a id="sym-1941447"></a>

## tinyxml2::XMLConstHandle::NextSibling

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2166 · function

```
const XMLConstHandle tinyxml2::XMLConstHandle::NextSibling() const
```

AST · строки 2166–2168

```
2167 Возвращает XMLConstHandle( _node ? _node->NextSibling() : 0 )
```

<a id="sym-1941448"></a>

## tinyxml2::XMLConstHandle::NextSiblingElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2169 · function

```
const XMLConstHandle tinyxml2::XMLConstHandle::NextSiblingElement(const char * name=0) const
```

AST · строки 2169–2171

```
2170 Возвращает XMLConstHandle( _node ? _node->NextSiblingElement( name ) : 0 )
```

<a id="sym-1941449"></a>

## tinyxml2::XMLConstHandle::ToNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2174 · function

```
const XMLNode * tinyxml2::XMLConstHandle::ToNode() const
```

AST · строки 2174–2176

```
2175 Возвращает _node
```

<a id="sym-1941450"></a>

## tinyxml2::XMLConstHandle::ToElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2177 · function

```
const XMLElement * tinyxml2::XMLConstHandle::ToElement() const
```

AST · строки 2177–2179

```
2178 Возвращает ( _node ? _node->ToElement() : 0 )
```

<a id="sym-1941451"></a>

## tinyxml2::XMLConstHandle::ToText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2180 · function

```
const XMLText * tinyxml2::XMLConstHandle::ToText() const
```

AST · строки 2180–2182

```
2181 Возвращает ( _node ? _node->ToText() : 0 )
```

<a id="sym-1941452"></a>

## tinyxml2::XMLConstHandle::ToUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2183 · function

```
const XMLUnknown * tinyxml2::XMLConstHandle::ToUnknown() const
```

AST · строки 2183–2185

```
2184 Возвращает ( _node ? _node->ToUnknown() : 0 )
```

<a id="sym-1941453"></a>

## tinyxml2::XMLConstHandle::ToDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2186 · function

```
const XMLDeclaration * tinyxml2::XMLConstHandle::ToDeclaration() const
```

AST · строки 2186–2188

```
2187 Возвращает ( _node ? _node->ToDeclaration() : 0 )
```

<a id="sym-1941454"></a>

## tinyxml2::XMLPrinter::XMLPrinter

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2246 · prototype

```
tinyxml2::XMLPrinter::XMLPrinter(FILE * file=0,bool compact=false,int depth=0)
```

Комментарий исходника

```
Construct the printer. If the FILE* is specified,
this will print to the FILE. Else it will print
to memory, and the result is available in CStr().
If 'compact' is set to true, then output is created
with only required whitespace and newlines.
```

<a id="sym-1941455"></a>

## tinyxml2::XMLPrinter::~XMLPrinter

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2247 · function

```
tinyxml2::XMLPrinter::~XMLPrinter()
```

AST · строки 2247–2247

```
2247 Пустое тело функции.
```

<a id="sym-1941456"></a>

## tinyxml2::XMLPrinter::PushHeader

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2250 · prototype

```
void tinyxml2::XMLPrinter::PushHeader(bool writeBOM,bool writeDeclaration)
```

Комментарий исходника

```
If streaming, write the BOM and declaration.
```

<a id="sym-1941457"></a>

## tinyxml2::XMLPrinter::OpenElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2254 · prototype

```
void tinyxml2::XMLPrinter::OpenElement(const char * name,bool compactMode=false)
```

Комментарий исходника

```
If streaming, start writing an element.
The element must be closed with CloseElement()
```

<a id="sym-1941458"></a>

## tinyxml2::XMLPrinter::PushAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2256 · prototype

```
void tinyxml2::XMLPrinter::PushAttribute(const char * name,const char * value)
```

Комментарий исходника

```
If streaming, add an attribute to an open element.
```

<a id="sym-1941459"></a>

## tinyxml2::XMLPrinter::PushAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2257 · prototype

```
void tinyxml2::XMLPrinter::PushAttribute(const char * name,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941460"></a>

## tinyxml2::XMLPrinter::PushAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2258 · prototype

```
void tinyxml2::XMLPrinter::PushAttribute(const char * name,unsigned value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941461"></a>

## tinyxml2::XMLPrinter::PushAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2259 · prototype

```
void tinyxml2::XMLPrinter::PushAttribute(const char * name,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941462"></a>

## tinyxml2::XMLPrinter::PushAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2260 · prototype

```
void tinyxml2::XMLPrinter::PushAttribute(const char * name,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941463"></a>

## tinyxml2::XMLPrinter::PushAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2261 · prototype

```
void tinyxml2::XMLPrinter::PushAttribute(const char * name,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941464"></a>

## tinyxml2::XMLPrinter::PushAttribute

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2262 · prototype

```
void tinyxml2::XMLPrinter::PushAttribute(const char * name,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941465"></a>

## tinyxml2::XMLPrinter::CloseElement

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2264 · prototype

```
void tinyxml2::XMLPrinter::CloseElement(bool compactMode=false)
```

Комментарий исходника

```
If streaming, close the Element.
```

<a id="sym-1941466"></a>

## tinyxml2::XMLPrinter::PushText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2267 · prototype

```
void tinyxml2::XMLPrinter::PushText(const char * text,bool cdata=false)
```

Комментарий исходника

```
Add a text node.
```

<a id="sym-1941467"></a>

## tinyxml2::XMLPrinter::PushText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2269 · prototype

```
void tinyxml2::XMLPrinter::PushText(int value)
```

Комментарий исходника

```
Add a text node from an integer.
```

<a id="sym-1941468"></a>

## tinyxml2::XMLPrinter::PushText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2271 · prototype

```
void tinyxml2::XMLPrinter::PushText(unsigned value)
```

Комментарий исходника

```
Add a text node from an unsigned.
```

<a id="sym-1941469"></a>

## tinyxml2::XMLPrinter::PushText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2273 · prototype

```
void tinyxml2::XMLPrinter::PushText(int64_t value)
```

Комментарий исходника

```
Add a text node from a signed 64bit integer.
```

<a id="sym-1941470"></a>

## tinyxml2::XMLPrinter::PushText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2275 · prototype

```
void tinyxml2::XMLPrinter::PushText(uint64_t value)
```

Комментарий исходника

```
Add a text node from an unsigned 64bit integer.
```

<a id="sym-1941471"></a>

## tinyxml2::XMLPrinter::PushText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2277 · prototype

```
void tinyxml2::XMLPrinter::PushText(bool value)
```

Комментарий исходника

```
Add a text node from a bool.
```

<a id="sym-1941472"></a>

## tinyxml2::XMLPrinter::PushText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2279 · prototype

```
void tinyxml2::XMLPrinter::PushText(float value)
```

Комментарий исходника

```
Add a text node from a float.
```

<a id="sym-1941473"></a>

## tinyxml2::XMLPrinter::PushText

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2281 · prototype

```
void tinyxml2::XMLPrinter::PushText(double value)
```

Комментарий исходника

```
Add a text node from a double.
```

<a id="sym-1941474"></a>

## tinyxml2::XMLPrinter::PushComment

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2284 · prototype

```
void tinyxml2::XMLPrinter::PushComment(const char * comment)
```

Комментарий исходника

```
Add a comment
```

<a id="sym-1941475"></a>

## tinyxml2::XMLPrinter::PushDeclaration

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2286 · prototype

```
void tinyxml2::XMLPrinter::PushDeclaration(const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941476"></a>

## tinyxml2::XMLPrinter::PushUnknown

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2287 · prototype

```
void tinyxml2::XMLPrinter::PushUnknown(const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941477"></a>

## tinyxml2::XMLPrinter::VisitEnter

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2289 · prototype

```
bool tinyxml2::XMLPrinter::VisitEnter(const XMLDocument &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941478"></a>

## tinyxml2::XMLPrinter::VisitExit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2290 · function

```
bool tinyxml2::XMLPrinter::VisitExit(const XMLDocument &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2290–2292

```
2291 Возвращает true
```

<a id="sym-1941479"></a>

## tinyxml2::XMLPrinter::VisitEnter

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2294 · prototype

```
bool tinyxml2::XMLPrinter::VisitEnter(const XMLElement & element,const XMLAttribute * attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941480"></a>

## tinyxml2::XMLPrinter::VisitExit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2295 · prototype

```
bool tinyxml2::XMLPrinter::VisitExit(const XMLElement & element)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941481"></a>

## tinyxml2::XMLPrinter::Visit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2297 · prototype

```
bool tinyxml2::XMLPrinter::Visit(const XMLText & text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941482"></a>

## tinyxml2::XMLPrinter::Visit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2298 · prototype

```
bool tinyxml2::XMLPrinter::Visit(const XMLComment & comment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941483"></a>

## tinyxml2::XMLPrinter::Visit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2299 · prototype

```
bool tinyxml2::XMLPrinter::Visit(const XMLDeclaration & declaration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941484"></a>

## tinyxml2::XMLPrinter::Visit

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2300 · prototype

```
bool tinyxml2::XMLPrinter::Visit(const XMLUnknown & unknown)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941485"></a>

## tinyxml2::XMLPrinter::CStr

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2306 · function

```
const char * tinyxml2::XMLPrinter::CStr() const
```

Возвращает результат _buffer.Mem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2306–2308

```
2307 Возвращает _buffer.Mem()
```

<a id="sym-1941486"></a>

## tinyxml2::XMLPrinter::CStrSize

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2314 · function

```
int tinyxml2::XMLPrinter::CStrSize() const
```

Возвращает результат _buffer.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2314–2316

```
2315 Возвращает _buffer.Size()
```

<a id="sym-1941487"></a>

## tinyxml2::XMLPrinter::ClearBuffer

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2321 · function

```
void tinyxml2::XMLPrinter::ClearBuffer(bool resetToFirstElement=true)
```

AST · строки 2321–2325

```
2322 Вызывает _buffer.Clear()
2323 Вызывает _buffer.Push(0)
2324 Записывает в _firstElement значение resetToFirstElement
```

<a id="sym-1941488"></a>

## tinyxml2::XMLPrinter::CompactMode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2328 · function

```
bool tinyxml2::XMLPrinter::CompactMode(const XMLElement &)
```

AST · строки 2328–2328

```
2328 Возвращает _compactMode
```

<a id="sym-1941489"></a>

## tinyxml2::XMLPrinter::PrintSpace

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2333 · prototype

```
void tinyxml2::XMLPrinter::PrintSpace(int depth)
```

Комментарий исходника

```
Prints out the space before an element. You may override to change
the space and tabs used. A PrintSpace() override should call Print().
```

<a id="sym-1941490"></a>

## tinyxml2::XMLPrinter::Print

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2334 · prototype

```
void tinyxml2::XMLPrinter::Print(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941491"></a>

## tinyxml2::XMLPrinter::Write

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2335 · prototype

```
void tinyxml2::XMLPrinter::Write(const char * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941492"></a>

## tinyxml2::XMLPrinter::Putc

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2336 · prototype

```
void tinyxml2::XMLPrinter::Putc(char ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941493"></a>

## tinyxml2::XMLPrinter::Write

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2338 · function

```
void tinyxml2::XMLPrinter::Write(const char * data)
```

AST · строки 2338–2338

```
2338 Вызывает Write(data, strlen(data))
```

<a id="sym-1941494"></a>

## tinyxml2::XMLPrinter::SealElementIfJustOpened

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2340 · prototype

```
void tinyxml2::XMLPrinter::SealElementIfJustOpened()
```

Реализация для этой записи пока не установлена.

<a id="sym-1941495"></a>

## tinyxml2::XMLPrinter::PrepareForNewNode

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2349 · prototype

```
void tinyxml2::XMLPrinter::PrepareForNewNode(bool compactMode)
```

Комментарий исходника

```
Prepares to write a new node. This includes sealing an element that was
just opened, and writing any whitespace necessary if not in compact mode.
```

<a id="sym-1941496"></a>

## tinyxml2::XMLPrinter::PrintString

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2350 · prototype

```
void tinyxml2::XMLPrinter::PrintString(const char *,bool restrictedEntitySet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941497"></a>

## tinyxml2::XMLPrinter::XMLPrinter

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2369 · prototype

```
tinyxml2::XMLPrinter::XMLPrinter(const XMLPrinter &)
```

Комментарий исходника

```
Prohibit cloning, intentionally not implemented
```

<a id="sym-1941498"></a>

## tinyxml2::XMLPrinter::operator =

Source/ThirdParty/TinyXML2/9.0.0/include/tinyxml2.h, строка 2370 · prototype

```
XMLPrinter & tinyxml2::XMLPrinter::operator =(const XMLPrinter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941499"></a>

## VHACD::IVHACD::IUserCallback::~IUserCallback

Source/ThirdParty/VHACD/public/VHACD.h, строка 67 · function

```
VHACD::IVHACD::IUserCallback::~IUserCallback()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1941500"></a>

## VHACD::IVHACD::IUserCallback::Update

Source/ThirdParty/VHACD/public/VHACD.h, строка 68 · prototype

```
void VHACD::IVHACD::IUserCallback::Update(const double overallProgress,const double stageProgress,const double operationProgress,const char * const stage,const char * const operation)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941501"></a>

## VHACD::IVHACD::IUserLogger::~IUserLogger

Source/ThirdParty/VHACD/public/VHACD.h, строка 78 · function

```
VHACD::IVHACD::IUserLogger::~IUserLogger()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1941502"></a>

## VHACD::IVHACD::IUserLogger::Log

Source/ThirdParty/VHACD/public/VHACD.h, строка 79 · prototype

```
void VHACD::IVHACD::IUserLogger::Log(const char * const msg)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941503"></a>

## VHACD::IVHACD::IUserProfiler::~IUserProfiler

Source/ThirdParty/VHACD/public/VHACD.h, строка 84 · function

```
VHACD::IVHACD::IUserProfiler::~IUserProfiler()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1941504"></a>

## VHACD::IVHACD::IUserProfiler::AllocTagId

Source/ThirdParty/VHACD/public/VHACD.h, строка 85 · prototype

```
uint32_t VHACD::IVHACD::IUserProfiler::AllocTagId(const char * const tagName)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941505"></a>

## VHACD::IVHACD::IUserProfiler::EnterTag

Source/ThirdParty/VHACD/public/VHACD.h, строка 86 · prototype

```
void VHACD::IVHACD::IUserProfiler::EnterTag(uint32_t tagId)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941506"></a>

## VHACD::IVHACD::IUserProfiler::ExitTag

Source/ThirdParty/VHACD/public/VHACD.h, строка 87 · prototype

```
void VHACD::IVHACD::IUserProfiler::ExitTag()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941507"></a>

## VHACD::IVHACD::IUserProfiler::Bookmark

Source/ThirdParty/VHACD/public/VHACD.h, строка 88 · prototype

```
void VHACD::IVHACD::IUserProfiler::Bookmark(const char * const text)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941508"></a>

## VHACD::IVHACD::IUserTaskRunner::~IUserTaskRunner

Source/ThirdParty/VHACD/public/VHACD.h, строка 93 · function

```
VHACD::IVHACD::IUserTaskRunner::~IUserTaskRunner()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1941509"></a>

## VHACD::IVHACD::IUserTaskRunner::StartTask

Source/ThirdParty/VHACD/public/VHACD.h, строка 94 · prototype

```
void * VHACD::IVHACD::IUserTaskRunner::StartTask(std::function<void ()> func)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941510"></a>

## VHACD::IVHACD::IUserTaskRunner::JoinTask

Source/ThirdParty/VHACD/public/VHACD.h, строка 95 · prototype

```
void VHACD::IVHACD::IUserTaskRunner::JoinTask(void * Task)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941511"></a>

## VHACD::IVHACD::Parameters::Parameters

Source/ThirdParty/VHACD/public/VHACD.h, строка 110 · function

```
VHACD::IVHACD::Parameters::Parameters(void)
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает Init()
```

<a id="sym-1941512"></a>

## VHACD::IVHACD::Parameters::Init

Source/ThirdParty/VHACD/public/VHACD.h, строка 111 · function

```
void VHACD::IVHACD::Parameters::Init(void)
```

AST · строки 111–131

```
113 Записывает в m_resolution значение 100000
114 Записывает в m_concavity значение 0.001
115 Записывает в m_planeDownsampling значение 4
116 Записывает в m_convexhullDownsampling значение 4
117 Записывает в m_alpha значение 0.05
118 Записывает в m_beta значение 0.05
119 Записывает в m_pca значение 0
120 Записывает в m_mode значение 0
121 Записывает в m_maxNumVerticesPerCH значение 64
122 Записывает в m_minVolumePerCH значение 0.0001
123 Записывает в m_callback значение 0
124 Записывает в m_logger значение 0
125 Записывает в m_profiler значение 0
126 Записывает в m_taskRunner значение 0
127 Записывает в m_convexhullApproximation значение true
128 Записывает в m_oclAcceleration значение true
129 Записывает в m_maxConvexHulls значение 1024
130 Записывает в m_projectHullVertices значение true
```

<a id="sym-1941513"></a>

## VHACD::IVHACD::Cancel

Source/ThirdParty/VHACD/public/VHACD.h, строка 152 · prototype

```
void VHACD::IVHACD::Cancel()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941514"></a>

## VHACD::IVHACD::Compute

Source/ThirdParty/VHACD/public/VHACD.h, строка 153 · prototype

```
bool VHACD::IVHACD::Compute(const float * const points,const uint32_t countPoints,const uint32_t * const triangles,const uint32_t countTriangles,const Parameters & params)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941515"></a>

## VHACD::IVHACD::Compute

Source/ThirdParty/VHACD/public/VHACD.h, строка 159 · prototype

```
bool VHACD::IVHACD::Compute(const double * const points,const uint32_t countPoints,const uint32_t * const triangles,const uint32_t countTriangles,const Parameters & params)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941516"></a>

## VHACD::IVHACD::GetNConvexHulls

Source/ThirdParty/VHACD/public/VHACD.h, строка 165 · prototype

```
uint32_t VHACD::IVHACD::GetNConvexHulls() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941517"></a>

## VHACD::IVHACD::GetConvexHull

Source/ThirdParty/VHACD/public/VHACD.h, строка 166 · prototype

```
void VHACD::IVHACD::GetConvexHull(const uint32_t index,ConvexHull & ch) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941518"></a>

## VHACD::IVHACD::Clean

Source/ThirdParty/VHACD/public/VHACD.h, строка 167 · prototype

```
void VHACD::IVHACD::Clean(void)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941519"></a>

## VHACD::IVHACD::Release

Source/ThirdParty/VHACD/public/VHACD.h, строка 168 · prototype

```
void VHACD::IVHACD::Release(void)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941520"></a>

## VHACD::IVHACD::OCLInit

Source/ThirdParty/VHACD/public/VHACD.h, строка 169 · prototype

```
bool VHACD::IVHACD::OCLInit(void * const oclDevice,IUserLogger * const logger=0)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941521"></a>

## VHACD::IVHACD::OCLRelease

Source/ThirdParty/VHACD/public/VHACD.h, строка 172 · prototype

```
bool VHACD::IVHACD::OCLRelease(IUserLogger * const logger=0)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941522"></a>

## VHACD::IVHACD::ComputeCenterOfMass

Source/ThirdParty/VHACD/public/VHACD.h, строка 176 · prototype

```
bool VHACD::IVHACD::ComputeCenterOfMass(double centerOfMass[3]) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941523"></a>

## VHACD::IVHACD::IsReady

Source/ThirdParty/VHACD/public/VHACD.h, строка 182 · function

```
bool VHACD::IVHACD::IsReady(void) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 182–185

```
184 Возвращает true
```

<a id="sym-1941524"></a>

## VHACD::IVHACD::~IVHACD

Source/ThirdParty/VHACD/public/VHACD.h, строка 188 · function

```
VHACD::IVHACD::~IVHACD(void)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1941525"></a>

## VHACD::ProfilerEventScope::ProfilerEventScope

Source/ThirdParty/VHACD/public/VHACD.h, строка 195 · function

```
VHACD::ProfilerEventScope::ProfilerEventScope(IVHACD::IUserProfiler * InProfiler,uint32_t InTagId)
```

AST · строки 195–201

```
196 Инициализирует — : mProfiler(InProfiler)
198 Если (mProfiler)
199   Вызывает mProfiler->EnterTag(InTagId)
```

<a id="sym-1941526"></a>

## VHACD::ProfilerEventScope::~ProfilerEventScope

Source/ThirdParty/VHACD/public/VHACD.h, строка 203 · function

```
VHACD::ProfilerEventScope::~ProfilerEventScope()
```

AST · строки 203–208

```
205 Если (mProfiler)
206   Вызывает mProfiler->ExitTag()
```

<a id="sym-1941527"></a>

## VHACD::CreateVHACD

Source/ThirdParty/VHACD/public/VHACD.h, строка 211 · prototype

```
IVHACD * VHACD::CreateVHACD(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941528"></a>

## VHACD::CreateVHACD_ASYNC

Source/ThirdParty/VHACD/public/VHACD.h, строка 212 · prototype

```
IVHACD * VHACD::CreateVHACD_ASYNC(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941529"></a>

## vorbis_info_init

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 165 · prototype

```
void vorbis_info_init(vorbis_info * vi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941530"></a>

## vorbis_info_clear

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 166 · prototype

```
void vorbis_info_clear(vorbis_info * vi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941531"></a>

## vorbis_info_blocksize

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 167 · prototype

```
int vorbis_info_blocksize(vorbis_info * vi,int zo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941532"></a>

## vorbis_comment_init

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 168 · prototype

```
void vorbis_comment_init(vorbis_comment * vc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941533"></a>

## vorbis_comment_add

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 169 · prototype

```
void vorbis_comment_add(vorbis_comment * vc,const char * comment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941534"></a>

## vorbis_comment_add_tag

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 170 · prototype

```
void vorbis_comment_add_tag(vorbis_comment * vc,const char * tag,const char * contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941535"></a>

## vorbis_comment_query

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 172 · prototype

```
char * vorbis_comment_query(vorbis_comment * vc,const char * tag,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941536"></a>

## vorbis_comment_query_count

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 173 · prototype

```
int vorbis_comment_query_count(vorbis_comment * vc,const char * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941537"></a>

## vorbis_comment_clear

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 174 · prototype

```
void vorbis_comment_clear(vorbis_comment * vc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941538"></a>

## vorbis_block_init

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 176 · prototype

```
int vorbis_block_init(vorbis_dsp_state * v,vorbis_block * vb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941539"></a>

## vorbis_block_clear

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 177 · prototype

```
int vorbis_block_clear(vorbis_block * vb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941540"></a>

## vorbis_dsp_clear

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 178 · prototype

```
void vorbis_dsp_clear(vorbis_dsp_state * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941541"></a>

## vorbis_granule_time

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 179 · prototype

```
double vorbis_granule_time(vorbis_dsp_state * v,ogg_int64_t granulepos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941542"></a>

## vorbis_version_string

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 182 · prototype

```
const char * vorbis_version_string(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941543"></a>

## vorbis_analysis_init

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 186 · prototype

```
int vorbis_analysis_init(vorbis_dsp_state * v,vorbis_info * vi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941544"></a>

## vorbis_commentheader_out

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 187 · prototype

```
int vorbis_commentheader_out(vorbis_comment * vc,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941545"></a>

## vorbis_analysis_headerout

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 188 · prototype

```
int vorbis_analysis_headerout(vorbis_dsp_state * v,vorbis_comment * vc,ogg_packet * op,ogg_packet * op_comm,ogg_packet * op_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941546"></a>

## vorbis_analysis_buffer

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 193 · prototype

```
float ** vorbis_analysis_buffer(vorbis_dsp_state * v,int vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941547"></a>

## vorbis_analysis_wrote

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 194 · prototype

```
int vorbis_analysis_wrote(vorbis_dsp_state * v,int vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941548"></a>

## vorbis_analysis_blockout

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 195 · prototype

```
int vorbis_analysis_blockout(vorbis_dsp_state * v,vorbis_block * vb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941549"></a>

## vorbis_analysis

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 196 · prototype

```
int vorbis_analysis(vorbis_block * vb,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941550"></a>

## vorbis_bitrate_addblock

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 198 · prototype

```
int vorbis_bitrate_addblock(vorbis_block * vb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941551"></a>

## vorbis_bitrate_flushpacket

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 199 · prototype

```
int vorbis_bitrate_flushpacket(vorbis_dsp_state * vd,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941552"></a>

## vorbis_synthesis_idheader

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 203 · prototype

```
int vorbis_synthesis_idheader(ogg_packet * op)
```

Комментарий исходника

```
Vorbis PRIMITIVES: synthesis layer ******************************
```

<a id="sym-1941553"></a>

## vorbis_synthesis_headerin

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 204 · prototype

```
int vorbis_synthesis_headerin(vorbis_info * vi,vorbis_comment * vc,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941554"></a>

## vorbis_synthesis_init

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 207 · prototype

```
int vorbis_synthesis_init(vorbis_dsp_state * v,vorbis_info * vi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941555"></a>

## vorbis_synthesis_restart

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 208 · prototype

```
int vorbis_synthesis_restart(vorbis_dsp_state * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941556"></a>

## vorbis_synthesis

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 209 · prototype

```
int vorbis_synthesis(vorbis_block * vb,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941557"></a>

## vorbis_synthesis_trackonly

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 210 · prototype

```
int vorbis_synthesis_trackonly(vorbis_block * vb,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941558"></a>

## vorbis_synthesis_blockin

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 211 · prototype

```
int vorbis_synthesis_blockin(vorbis_dsp_state * v,vorbis_block * vb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941559"></a>

## vorbis_synthesis_pcmout

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 212 · prototype

```
int vorbis_synthesis_pcmout(vorbis_dsp_state * v,float *** pcm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941560"></a>

## vorbis_synthesis_lapout

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 213 · prototype

```
int vorbis_synthesis_lapout(vorbis_dsp_state * v,float *** pcm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941561"></a>

## vorbis_synthesis_read

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 214 · prototype

```
int vorbis_synthesis_read(vorbis_dsp_state * v,int samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941562"></a>

## vorbis_packet_blocksize

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 215 · prototype

```
long vorbis_packet_blocksize(vorbis_info * vi,ogg_packet * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941563"></a>

## vorbis_synthesis_halfrate

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 217 · prototype

```
int vorbis_synthesis_halfrate(vorbis_info * v,int flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941564"></a>

## vorbis_synthesis_halfrate_p

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/codec.h, строка 218 · prototype

```
int vorbis_synthesis_halfrate_p(vorbis_info * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941565"></a>

## vorbis_encode_init

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisenc.h, строка 60 · prototype

```
int vorbis_encode_init(vorbis_info * vi,long channels,long rate,long max_bitrate,long nominal_bitrate,long min_bitrate)
```

Комментарий исходника

```
This is the primary function within libvorbisenc for setting up managed
bitrate modes.

Before this function is called, the \ref vorbis_info
struct should be initialized by using vorbis_info_init() from the libvorbis
API.  After encoding, vorbis_info_clear() should be called.

The max_bitrate, nominal_bitrate, and min_bitrate settings are used to set
constraints for the encoded file.  This function uses these settings to
select the appropriate encoding mode and set it up.

\param vi               Pointer to an initialized \ref vorbis_info struct.
\param channels         The number of channels to be encoded.
\param rate             The sampling rate of the source audio.
\param max_bitrate      Desired maximum bitrate (limit). -1 indicates unset.
\param nominal_bitrate  Desired average, or central, bitrate. -1 indicates unset.
\param min_bitrate      Desired minimum bitrate. -1 indicates unset.

\return Zero for success, and negative values for failure.

\retval 0          Success.
\retval OV_EFAULT  Internal logic fault; indicates a bug or heap/stack corruption.
\retval OV_EINVAL  Invalid setup request, eg, out of range argument.
\retval OV_EIMPL   Unimplemented mode; unable to comply with bitrate request.
```

<a id="sym-1941566"></a>

## vorbis_encode_setup_managed

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisenc.h, строка 97 · prototype

```
int vorbis_encode_setup_managed(vorbis_info * vi,long channels,long rate,long max_bitrate,long nominal_bitrate,long min_bitrate)
```

Комментарий исходника

```
This function performs step-one of a three-step bitrate-managed encode
setup.  It functions similarly to the one-step setup performed by \ref
vorbis_encode_init but allows an application to make further encode setup
tweaks using \ref vorbis_encode_ctl before finally calling \ref
vorbis_encode_setup_init to complete the setup process.

Before this function is called, the \ref vorbis_info struct should be
initialized by using vorbis_info_init() from the libvorbis API.  After
encoding, vorbis_info_clear() should be called.

The max_bitrate, nominal_bitrate, and min_bitrate settings are used to set
constraints for the encoded file.  This function uses these settings to
select the appropriate encoding mode and set it up.

\param vi                Pointer to an initialized vorbis_info struct.
\param channels          The number of channels to be encoded.
\param rate              The sampling rate of the source audio.
\param max_bitrate       Desired maximum bitrate (limit). -1 indicates unset.
\param nominal_bitrate   Desired average, or central, bitrate. -1 indicates unset.
\param min_bitrate       Desired minimum bitrate. -1 indicates unset.

\return Zero for success, and negative for failure.

\retval 0           Success
\retval OV_EFAULT   Internal logic fault; indicates a bug or heap/stack corruption.
\retval OV_EINVAL   Invalid setup request, eg, out of range argument.
\retval OV_EIMPL    Unimplemented mode; unable to comply with bitrate request.
```

<a id="sym-1941567"></a>

## vorbis_encode_setup_vbr

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisenc.h, строка 129 · prototype

```
int vorbis_encode_setup_vbr(vorbis_info * vi,long channels,long rate,float quality)
```

Комментарий исходника

```
This function performs step-one of a three-step variable bitrate
(quality-based) encode setup.  It functions similarly to the one-step setup
performed by \ref vorbis_encode_init_vbr() but allows an application to
make further encode setup tweaks using \ref vorbis_encode_ctl() before
finally calling \ref vorbis_encode_setup_init to complete the setup
process.

Before this function is called, the \ref vorbis_info struct should be
initialized by using \ref vorbis_info_init() from the libvorbis API.  After
encoding, vorbis_info_clear() should be called.

\param vi        Pointer to an initialized vorbis_info struct.
\param channels  The number of channels to be encoded.
\param rate      The sampling rate of the source audio.
\param quality   Desired quality level, currently from -0.1 to 1.0 (lo to hi).

\return Zero for success, and negative values for failure.

\retval  0          Success
\retval  OV_EFAULT  Internal logic fault; indicates a bug or heap/stack corruption.
\retval  OV_EINVAL  Invalid setup request, eg, out of range argument.
\retval  OV_EIMPL   Unimplemented mode; unable to comply with quality level request.
```

<a id="sym-1941568"></a>

## vorbis_encode_init_vbr

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisenc.h, строка 158 · prototype

```
int vorbis_encode_init_vbr(vorbis_info * vi,long channels,long rate,float base_quality)
```

Комментарий исходника

```
This is the primary function within libvorbisenc for setting up variable
bitrate ("quality" based) modes.


Before this function is called, the vorbis_info struct should be
initialized by using vorbis_info_init() from the libvorbis API. After
encoding, vorbis_info_clear() should be called.

\param vi           Pointer to an initialized vorbis_info struct.
\param channels     The number of channels to be encoded.
\param rate         The sampling rate of the source audio.
\param base_quality Desired quality level, currently from -0.1 to 1.0 (lo to hi).


\return Zero for success, or a negative number for failure.

\retval 0           Success
\retval OV_EFAULT   Internal logic fault; indicates a bug or heap/stack corruption.
\retval OV_EINVAL   Invalid setup request, eg, out of range argument.
\retval OV_EIMPL    Unimplemented mode; unable to comply with quality level request.
```

<a id="sym-1941569"></a>

## vorbis_encode_setup_init

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisenc.h, строка 192 · prototype

```
int vorbis_encode_setup_init(vorbis_info * vi)
```

Комментарий исходника

```
This function performs the last stage of three-step encoding setup, as
described in the API overview under managed bitrate modes.

Before this function is called, the \ref vorbis_info struct should be
initialized by using vorbis_info_init() from the libvorbis API, one of
\ref vorbis_encode_setup_managed() or \ref vorbis_encode_setup_vbr() called to
initialize the high-level encoding setup, and \ref vorbis_encode_ctl()
called if necessary to make encoding setup changes.
vorbis_encode_setup_init() finalizes the highlevel encoding structure into
a complete encoding setup after which the application may make no further
setup changes.

After encoding, vorbis_info_clear() should be called.

\param vi Pointer to an initialized \ref vorbis_info struct.

\return Zero for success, and negative values for failure.

\retval  0           Success.
\retval  OV_EFAULT  Internal logic fault; indicates a bug or heap/stack corruption.

\retval OV_EINVAL   Attempt to use vorbis_encode_setup_init() without first
calling one of vorbis_encode_setup_managed() or vorbis_encode_setup_vbr() to
initialize the high-level encoding setup
```

<a id="sym-1941570"></a>

## vorbis_encode_ctl

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisenc.h, строка 220 · prototype

```
int vorbis_encode_ctl(vorbis_info * vi,int number,void * arg)
```

Комментарий исходника

```
This function implements a generic interface to miscellaneous encoder
settings similar to the classic UNIX 'ioctl()' system call.  Applications
may use vorbis_encode_ctl() to query or set bitrate management or quality
mode details by using one of several \e request arguments detailed below.
vorbis_encode_ctl() must be called after one of
vorbis_encode_setup_managed() or vorbis_encode_setup_vbr().  When used
to modify settings, \ref vorbis_encode_ctl() must be called before \ref
vorbis_encode_setup_init().

\param vi      Pointer to an initialized vorbis_info struct.

\param number Specifies the desired action; See \ref encctlcodes "the list
of available requests".

\param arg void * pointing to a data structure matching the request
argument.

\retval 0          Success. Any further return information (such as the result of a
query) is placed into the storage pointed to by *arg.

\retval OV_EINVAL  Invalid argument, or an attempt to modify a setting after
calling vorbis_encode_setup_init().

\retval OV_EIMPL   Unimplemented or unknown request
```

<a id="sym-1941571"></a>

## _ov_header_fseek_wrap

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 53 · function

```
int _ov_header_fseek_wrap(FILE * f,ogg_int64_t off,int whence)
```

AST · строки 53–63

```
54 Если (f==NULL)
54   Возвращает (-1)
56 Ветка препроцессора — #ifdef __MINGW32__
57   Возвращает fseeko64(f,off,whence)
58   Ветка препроцессора — #elif defined (_WIN32)
59     Возвращает _fseeki64(f,off,whence)
60     Ветка препроцессора — #else
61       Возвращает fseek(f,off,whence)
```

<a id="sym-1941572"></a>

## ov_clear

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 149 · prototype

```
int ov_clear(OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941573"></a>

## ov_fopen

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 150 · prototype

```
int ov_fopen(const char * path,OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941574"></a>

## ov_open

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 151 · prototype

```
int ov_open(FILE * f,OggVorbis_File * vf,const char * initial,long ibytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941575"></a>

## ov_open_callbacks

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 152 · prototype

```
int ov_open_callbacks(void * datasource,OggVorbis_File * vf,const char * initial,long ibytes,ov_callbacks callbacks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941576"></a>

## ov_test

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 155 · prototype

```
int ov_test(FILE * f,OggVorbis_File * vf,const char * initial,long ibytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941577"></a>

## ov_test_callbacks

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 156 · prototype

```
int ov_test_callbacks(void * datasource,OggVorbis_File * vf,const char * initial,long ibytes,ov_callbacks callbacks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941578"></a>

## ov_test_open

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 158 · prototype

```
int ov_test_open(OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941579"></a>

## ov_bitrate

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 160 · prototype

```
long ov_bitrate(OggVorbis_File * vf,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941580"></a>

## ov_bitrate_instant

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 161 · prototype

```
long ov_bitrate_instant(OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941581"></a>

## ov_streams

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 162 · prototype

```
long ov_streams(OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941582"></a>

## ov_seekable

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 163 · prototype

```
long ov_seekable(OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941583"></a>

## ov_serialnumber

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 164 · prototype

```
long ov_serialnumber(OggVorbis_File * vf,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941584"></a>

## ov_raw_total

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 166 · prototype

```
ogg_int64_t ov_raw_total(OggVorbis_File * vf,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941585"></a>

## ov_pcm_total

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 167 · prototype

```
ogg_int64_t ov_pcm_total(OggVorbis_File * vf,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941586"></a>

## ov_time_total

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 168 · prototype

```
double ov_time_total(OggVorbis_File * vf,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941587"></a>

## ov_raw_seek

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 170 · prototype

```
int ov_raw_seek(OggVorbis_File * vf,ogg_int64_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941588"></a>

## ov_pcm_seek

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 171 · prototype

```
int ov_pcm_seek(OggVorbis_File * vf,ogg_int64_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941589"></a>

## ov_pcm_seek_page

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 172 · prototype

```
int ov_pcm_seek_page(OggVorbis_File * vf,ogg_int64_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941590"></a>

## ov_time_seek

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 173 · prototype

```
int ov_time_seek(OggVorbis_File * vf,double pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941591"></a>

## ov_time_seek_page

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 174 · prototype

```
int ov_time_seek_page(OggVorbis_File * vf,double pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941592"></a>

## ov_raw_seek_lap

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 176 · prototype

```
int ov_raw_seek_lap(OggVorbis_File * vf,ogg_int64_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941593"></a>

## ov_pcm_seek_lap

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 177 · prototype

```
int ov_pcm_seek_lap(OggVorbis_File * vf,ogg_int64_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941594"></a>

## ov_pcm_seek_page_lap

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 178 · prototype

```
int ov_pcm_seek_page_lap(OggVorbis_File * vf,ogg_int64_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941595"></a>

## ov_time_seek_lap

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 179 · prototype

```
int ov_time_seek_lap(OggVorbis_File * vf,double pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941596"></a>

## ov_time_seek_page_lap

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 180 · prototype

```
int ov_time_seek_page_lap(OggVorbis_File * vf,double pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941597"></a>

## ov_raw_tell

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 182 · prototype

```
ogg_int64_t ov_raw_tell(OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941598"></a>

## ov_pcm_tell

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 183 · prototype

```
ogg_int64_t ov_pcm_tell(OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941599"></a>

## ov_time_tell

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 184 · prototype

```
double ov_time_tell(OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941600"></a>

## ov_info

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 186 · prototype

```
vorbis_info * ov_info(OggVorbis_File * vf,int link)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941601"></a>

## ov_comment

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 187 · prototype

```
vorbis_comment * ov_comment(OggVorbis_File * vf,int link)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941602"></a>

## ov_read_float

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 189 · prototype

```
long ov_read_float(OggVorbis_File * vf,float *** pcm_channels,int samples,int * bitstream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941603"></a>

## ov_read_filter

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 191 · prototype

```
long ov_read_filter(OggVorbis_File * vf,char * buffer,int length,int bigendianp,int word,int sgned,int * bitstream,void (* filter)(float ** pcm,long channels,long samples,void * filter_param),void * filter_param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941604"></a>

## ov_read

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 194 · prototype

```
long ov_read(OggVorbis_File * vf,char * buffer,int length,int bigendianp,int word,int sgned,int * bitstream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941605"></a>

## ov_crosslap

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 196 · prototype

```
int ov_crosslap(OggVorbis_File * vf1,OggVorbis_File * vf2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941606"></a>

## ov_halfrate

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 198 · prototype

```
int ov_halfrate(OggVorbis_File * vf,int flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941607"></a>

## ov_halfrate_p

Source/ThirdParty/Vorbis/libvorbis-1.3.2/include/vorbis/vorbisfile.h, строка 199 · prototype

```
int ov_halfrate_p(OggVorbis_File * vf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941608"></a>

## shaderc_compiler_initialize

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 268 · prototype

```
SHADERC_EXPORT shaderc_compiler_t shaderc_compiler_initialize(void)
```

Комментарий исходника

```
Returns a shaderc_compiler_t that can be used to compile modules.
A return of NULL indicates that there was an error initializing the compiler.
Any function operating on shaderc_compiler_t must offer the basic
thread-safety guarantee.
[http://herbsutter.com/2014/01/13/gotw-95-solution-thread-safety-and-synchronization/]
That is: concurrent invocation of these functions on DIFFERENT objects needs
no synchronization; concurrent invocation of these functions on the SAME
object requires synchronization IF AND ONLY IF some of them take a non-const
argument.
```

<a id="sym-1941609"></a>

## shaderc_compiler_release

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 273 · prototype

```
SHADERC_EXPORT void shaderc_compiler_release(shaderc_compiler_t)
```

Комментарий исходника

```
Releases the resources held by the shaderc_compiler_t.
After this call it is invalid to make any future calls to functions
involving this shaderc_compiler_t.
```

<a id="sym-1941610"></a>

## shaderc_compile_options_initialize

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 285 · prototype

```
SHADERC_EXPORT shaderc_compile_options_t shaderc_compile_options_initialize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941611"></a>

## shaderc_compile_options_clone

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 290 · prototype

```
SHADERC_EXPORT shaderc_compile_options_t shaderc_compile_options_clone(const shaderc_compile_options_t options)
```

Комментарий исходника

```
Returns a copy of the given shaderc_compile_options_t.
If NULL is passed as the parameter the call is the same as
shaderc_compile_options_init.
```

<a id="sym-1941612"></a>

## shaderc_compile_options_release

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 296 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_release(shaderc_compile_options_t options)
```

Комментарий исходника

```
Releases the compilation options. It is invalid to use the given
shaderc_compile_options_t object in any future calls. It is safe to pass
NULL to this function, and doing such will have no effect.
```

<a id="sym-1941613"></a>

## shaderc_compile_options_add_macro_definition

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 310 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_add_macro_definition(shaderc_compile_options_t options,const char * name,size_t name_length,const char * value,size_t value_length)
```

Комментарий исходника

```
Adds a predefined macro to the compilation options. This has the same
effect as passing -Dname=value to the command-line compiler.  If value
is NULL, it has the same effect as passing -Dname to the command-line
compiler. If a macro definition with the same name has previously been
added, the value is replaced with the new value. The macro name and
value are passed in with char pointers, which point to their data, and
the lengths of their data. The strings that the name and value pointers
point to must remain valid for the duration of the call, but can be
modified or deleted after this function has returned. In case of adding
a valueless macro, the value argument should be a null pointer or the
value_length should be 0u.
```

<a id="sym-1941614"></a>

## shaderc_compile_options_set_source_language

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 315 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_source_language(shaderc_compile_options_t options,shaderc_source_language lang)
```

Комментарий исходника

```
Sets the source language.  The default is GLSL.
```

<a id="sym-1941615"></a>

## shaderc_compile_options_set_generate_debug_info

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 319 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_generate_debug_info(shaderc_compile_options_t options)
```

Комментарий исходника

```
Sets the compiler mode to generate debug information in the output.
```

<a id="sym-1941616"></a>

## shaderc_compile_options_set_optimization_level

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 324 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_optimization_level(shaderc_compile_options_t options,shaderc_optimization_level level)
```

Комментарий исходника

```
Sets the compiler optimization level to the given level. Only the last one
takes effect if multiple calls of this function exist.
```

<a id="sym-1941617"></a>

## shaderc_compile_options_set_forced_version_profile

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 332 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_forced_version_profile(shaderc_compile_options_t options,int version,shaderc_profile profile)
```

Комментарий исходника

```
Forces the GLSL language version and profile to a given pair. The version
number is the same as would appear in the #version annotation in the source.
Version and profile specified here overrides the #version annotation in the
source. Use profile: 'shaderc_profile_none' for GLSL versions that do not
define profiles, e.g. versions below 150.
```

<a id="sym-1941618"></a>

## shaderc_compile_options_set_include_callbacks

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 384 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_include_callbacks(shaderc_compile_options_t options,shaderc_include_resolve_fn resolver,shaderc_include_result_release_fn result_releaser,void * user_data)
```

Комментарий исходника

```
Sets includer callback functions.
```

<a id="sym-1941619"></a>

## shaderc_compile_options_set_suppress_warnings

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 392 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_suppress_warnings(shaderc_compile_options_t options)
```

Комментарий исходника

```
Sets the compiler mode to suppress warnings, overriding warnings-as-errors
mode. When both suppress-warnings and warnings-as-errors modes are
turned on, warning messages will be inhibited, and will not be emitted
as error messages.
```

<a id="sym-1941620"></a>

## shaderc_compile_options_set_target_env

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 400 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_target_env(shaderc_compile_options_t options,shaderc_target_env target,uint32_t version)
```

Комментарий исходника

```
Sets the target shader environment, affecting which warnings or errors will
be issued.  The version will be for distinguishing between different versions
of the target environment.  The version value should be either 0 or
a value listed in shaderc_env_version.  The 0 value maps to Vulkan 1.0 if
|target| is Vulkan, and it maps to OpenGL 4.5 if |target| is OpenGL.
```

<a id="sym-1941621"></a>

## shaderc_compile_options_set_target_spirv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 410 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_target_spirv(shaderc_compile_options_t options,shaderc_spirv_version version)
```

Комментарий исходника

```
Sets the target SPIR-V version. The generated module will use this version
of SPIR-V.  Each target environment determines what versions of SPIR-V
it can consume.  Defaults to the highest version of SPIR-V 1.0 which is
required to be supported by the target environment.  E.g. Default to SPIR-V
1.0 for Vulkan 1.0 and SPIR-V 1.3 for Vulkan 1.1.
```

<a id="sym-1941622"></a>

## shaderc_compile_options_set_warnings_as_errors

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 417 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_warnings_as_errors(shaderc_compile_options_t options)
```

Комментарий исходника

```
Sets the compiler mode to treat all warnings as errors. Note the
suppress-warnings mode overrides this option, i.e. if both
warning-as-errors and suppress-warnings modes are set, warnings will not
be emitted as error messages.
```

<a id="sym-1941623"></a>

## shaderc_compile_options_set_limit

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 421 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_limit(shaderc_compile_options_t options,shaderc_limit limit,int value)
```

Комментарий исходника

```
Sets a resource limit.
```

<a id="sym-1941624"></a>

## shaderc_compile_options_set_auto_bind_uniforms

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 426 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_auto_bind_uniforms(shaderc_compile_options_t options,bool auto_bind)
```

Комментарий исходника

```
Sets whether the compiler should automatically assign bindings to uniforms
that aren't already explicitly bound in the shader source.
```

<a id="sym-1941625"></a>

## shaderc_compile_options_set_auto_combined_image_sampler

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 431 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_auto_combined_image_sampler(shaderc_compile_options_t options,bool upgrade)
```

Комментарий исходника

```
Sets whether the compiler should automatically remove sampler variables
and convert image variables to combined image-sampler variables.
```

<a id="sym-1941626"></a>

## shaderc_compile_options_set_hlsl_io_mapping

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 436 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_hlsl_io_mapping(shaderc_compile_options_t options,bool hlsl_iomap)
```

Комментарий исходника

```
Sets whether the compiler should use HLSL IO mapping rules for bindings.
Defaults to false.
```

<a id="sym-1941627"></a>

## shaderc_compile_options_set_hlsl_offsets

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 442 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_hlsl_offsets(shaderc_compile_options_t options,bool hlsl_offsets)
```

Комментарий исходника

```
Sets whether the compiler should determine block member offsets using HLSL
packing rules instead of standard GLSL rules.  Defaults to false.  Only
affects GLSL compilation.  HLSL rules are always used when compiling HLSL.
```

<a id="sym-1941628"></a>

## shaderc_compile_options_set_binding_base

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 449 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_binding_base(shaderc_compile_options_t options,shaderc_uniform_kind kind,uint32_t base)
```

Комментарий исходника

```
Sets the base binding number used for for a uniform resource type when
automatically assigning bindings.  For GLSL compilation, sets the lowest
automatically assigned number.  For HLSL compilation, the regsiter number
assigned to the resource is added to this specified base.
```

<a id="sym-1941629"></a>

## shaderc_compile_options_set_binding_base_for_stage

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 457 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_binding_base_for_stage(shaderc_compile_options_t options,shaderc_shader_kind shader_kind,shaderc_uniform_kind kind,uint32_t base)
```

Комментарий исходника

```
Like shaderc_compile_options_set_binding_base, but only takes effect when
compiling a given shader stage.  The stage is assumed to be one of vertex,
fragment, tessellation evaluation, tesselation control, geometry, or compute.
```

<a id="sym-1941630"></a>

## shaderc_compile_options_set_preserve_bindings

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 463 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_preserve_bindings(shaderc_compile_options_t options,bool preserve_bindings)
```

Комментарий исходника

```
Sets whether the compiler should preserve all bindings, even when those
bindings are not used.
```

<a id="sym-1941631"></a>

## shaderc_compile_options_set_max_id_bound

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 466 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_max_id_bound(shaderc_compile_options_t options,uint32_t max_id_bound)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941632"></a>

## shaderc_compile_options_set_auto_map_locations

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 471 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_auto_map_locations(shaderc_compile_options_t options,bool auto_map)
```

Комментарий исходника

```
Sets whether the compiler should automatically assign locations to
uniform variables that don't have explicit locations in the shader source.
```

<a id="sym-1941633"></a>

## shaderc_compile_options_set_hlsl_register_set_and_binding_for_stage

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 476 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_hlsl_register_set_and_binding_for_stage(shaderc_compile_options_t options,shaderc_shader_kind shader_kind,const char * reg,const char * set,const char * binding)
```

Комментарий исходника

```
Sets a descriptor set and binding for an HLSL register in the given stage.
This method keeps a copy of the string data.
```

<a id="sym-1941634"></a>

## shaderc_compile_options_set_hlsl_register_set_and_binding

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 482 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_hlsl_register_set_and_binding(shaderc_compile_options_t options,const char * reg,const char * set,const char * binding)
```

Комментарий исходника

```
Like shaderc_compile_options_set_hlsl_register_set_and_binding_for_stage,
but affects all shader stages.
```

<a id="sym-1941635"></a>

## shaderc_compile_options_set_hlsl_functionality1

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 488 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_hlsl_functionality1(shaderc_compile_options_t options,bool enable)
```

Комментарий исходника

```
Sets whether the compiler should enable extension
SPV_GOOGLE_hlsl_functionality1.
```

<a id="sym-1941636"></a>

## shaderc_compile_options_set_hlsl_16bit_types

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 492 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_hlsl_16bit_types(shaderc_compile_options_t options,bool enable)
```

Комментарий исходника

```
Sets whether 16-bit types are supported in HLSL or not.
```

<a id="sym-1941637"></a>

## shaderc_compile_options_set_vulkan_rules_relaxed

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 498 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_vulkan_rules_relaxed(shaderc_compile_options_t options,bool enable)
```

Комментарий исходника

```
Enables or disables relaxed Vulkan rules.

This allows most OpenGL shaders to compile under Vulkan semantics.
```

<a id="sym-1941638"></a>

## shaderc_compile_options_set_invert_y

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 502 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_invert_y(shaderc_compile_options_t options,bool enable)
```

Комментарий исходника

```
Sets whether the compiler should invert position.Y output in vertex shader.
```

<a id="sym-1941639"></a>

## shaderc_compile_options_set_nan_clamp

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 509 · prototype

```
SHADERC_EXPORT void shaderc_compile_options_set_nan_clamp(shaderc_compile_options_t options,bool enable)
```

Комментарий исходника

```
Sets whether the compiler generates code for max and min builtins which,
if given a NaN operand, will return the other operand. Similarly, the clamp
builtin will favour the non-NaN operands, as if clamp were implemented
as a composition of max and min.
```

<a id="sym-1941640"></a>

## shaderc_compile_into_spv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 535 · prototype

```
SHADERC_EXPORT shaderc_compilation_result_t shaderc_compile_into_spv(const shaderc_compiler_t compiler,const char * source_text,size_t source_text_size,shaderc_shader_kind shader_kind,const char * input_file_name,const char * entry_point_name,const shaderc_compile_options_t additional_options)
```

Комментарий исходника

```
Takes a GLSL source string and the associated shader kind, input file
name, compiles it according to the given additional_options. If the shader
kind is not set to a specified kind, but shaderc_glslc_infer_from_source,
the compiler will try to deduce the shader kind from the source
string and a failure in deducing will generate an error. Currently only
#pragma annotation is supported. If the shader kind is set to one of the
default shader kinds, the compiler will fall back to the default shader
kind in case it failed to deduce the shader kind from source string.
The input_file_name is a null-termintated string. It is used as a tag to
identify the source string in cases like emitting error messages. It
doesn't have to be a 'file name'.
The source string will be compiled into SPIR-V binary and a
shaderc_compilation_result will be returned to hold the results.
The entry_point_name null-terminated string defines the name of the entry
point to associate with this GLSL source. If the additional_options
parameter is not null, then the compilation is modified by any options
present.  May be safely called from multiple threads without explicit
synchronization. If there was failure in allocating the compiler object,
null will be returned.
```

<a id="sym-1941641"></a>

## shaderc_compile_into_spv_assembly

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 544 · prototype

```
SHADERC_EXPORT shaderc_compilation_result_t shaderc_compile_into_spv_assembly(const shaderc_compiler_t compiler,const char * source_text,size_t source_text_size,shaderc_shader_kind shader_kind,const char * input_file_name,const char * entry_point_name,const shaderc_compile_options_t additional_options)
```

Комментарий исходника

```
Like shaderc_compile_into_spv, but the result contains SPIR-V assembly text
instead of a SPIR-V binary module.  The SPIR-V assembly syntax is as defined
by the SPIRV-Tools open source project.
```

<a id="sym-1941642"></a>

## shaderc_compile_into_preprocessed_text

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 552 · prototype

```
SHADERC_EXPORT shaderc_compilation_result_t shaderc_compile_into_preprocessed_text(const shaderc_compiler_t compiler,const char * source_text,size_t source_text_size,shaderc_shader_kind shader_kind,const char * input_file_name,const char * entry_point_name,const shaderc_compile_options_t additional_options)
```

Комментарий исходника

```
Like shaderc_compile_into_spv, but the result contains preprocessed source
code instead of a SPIR-V binary module
```

<a id="sym-1941643"></a>

## shaderc_assemble_into_spv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 567 · prototype

```
SHADERC_EXPORT shaderc_compilation_result_t shaderc_assemble_into_spv(const shaderc_compiler_t compiler,const char * source_assembly,size_t source_assembly_size,const shaderc_compile_options_t additional_options)
```

Комментарий исходника

```
Takes an assembly string of the format defined in the SPIRV-Tools project
(https://github.com/KhronosGroup/SPIRV-Tools/blob/master/syntax.md),
assembles it into SPIR-V binary and a shaderc_compilation_result will be
returned to hold the results.
The assembling will pick options suitable for assembling specified in the
additional_options parameter.
May be safely called from multiple threads without explicit synchronization.
If there was failure in allocating the compiler object, null will be
returned.
```

<a id="sym-1941644"></a>

## shaderc_result_release

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 577 · prototype

```
SHADERC_EXPORT void shaderc_result_release(shaderc_compilation_result_t result)
```

Комментарий исходника

```
Releases the resources held by the result object. It is invalid to use the
result object for any further operations.
```

<a id="sym-1941645"></a>

## shaderc_result_get_length

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 581 · prototype

```
SHADERC_EXPORT size_t shaderc_result_get_length(const shaderc_compilation_result_t result)
```

Комментарий исходника

```
Returns the number of bytes of the compilation output data in a result
object.
```

<a id="sym-1941646"></a>

## shaderc_result_get_num_warnings

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 584 · prototype

```
SHADERC_EXPORT size_t shaderc_result_get_num_warnings(const shaderc_compilation_result_t result)
```

Комментарий исходника

```
Returns the number of warnings generated during the compilation.
```

<a id="sym-1941647"></a>

## shaderc_result_get_num_errors

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 588 · prototype

```
SHADERC_EXPORT size_t shaderc_result_get_num_errors(const shaderc_compilation_result_t result)
```

Комментарий исходника

```
Returns the number of errors generated during the compilation.
```

<a id="sym-1941648"></a>

## shaderc_result_get_compilation_status

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 593 · prototype

```
SHADERC_EXPORT shaderc_compilation_status shaderc_result_get_compilation_status(const shaderc_compilation_result_t)
```

Комментарий исходника

```
Returns the compilation status, indicating whether the compilation succeeded,
or failed due to some reasons, like invalid shader stage or compilation
errors.
```

<a id="sym-1941649"></a>

## shaderc_result_get_bytes

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 601 · prototype

```
SHADERC_EXPORT const char * shaderc_result_get_bytes(const shaderc_compilation_result_t result)
```

Комментарий исходника

```
Returns a pointer to the start of the compilation output data bytes, either
SPIR-V binary or char string. When the source string is compiled into SPIR-V
binary, this is guaranteed to be castable to a uint32_t*. If the result
contains assembly text or preprocessed source text, the pointer will point to
the resulting array of characters.
```

<a id="sym-1941650"></a>

## shaderc_result_get_error_message

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 605 · prototype

```
SHADERC_EXPORT const char * shaderc_result_get_error_message(const shaderc_compilation_result_t result)
```

Комментарий исходника

```
Returns a null-terminated string that contains any error messages generated
during the compilation.
```

<a id="sym-1941651"></a>

## shaderc_get_spv_version

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 609 · prototype

```
SHADERC_EXPORT void shaderc_get_spv_version(unsigned int * version,unsigned int * revision)
```

Комментарий исходника

```
Provides the version & revision of the SPIR-V which will be produced
```

<a id="sym-1941652"></a>

## shaderc_parse_version_profile

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.h, строка 615 · prototype

```
SHADERC_EXPORT bool shaderc_parse_version_profile(const char * str,int * version,shaderc_profile * profile)
```

Комментарий исходника

```
Parses the version and profile from a given null-terminated string
containing both version and profile, like: '450core'. Returns false if
the string can not be parsed. Returns true when the parsing succeeds. The
parsed version and profile are returned through arguments.
```

<a id="sym-1941653"></a>

## shaderc::CompilationResult::CompilationResult

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 48 · function

```
shaderc::CompilationResult::CompilationResult(shaderc_compilation_result_t compilation_result)
```

AST · строки 48–49

```
49 Инициализирует — : compilation_result_(compilation_result)
49 Пустое тело функции.
```

<a id="sym-1941654"></a>

## shaderc::CompilationResult::CompilationResult

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 50 · function

```
shaderc::CompilationResult::CompilationResult()
```

AST · строки 50–50

```
50 Инициализирует — : compilation_result_(nullptr)
50 Пустое тело функции.
```

<a id="sym-1941655"></a>

## shaderc::CompilationResult::~CompilationResult

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 51 · function

```
shaderc::CompilationResult::~CompilationResult()
```

Передаёт управление shaderc_result_release с аргументами compilation_result_. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает shaderc_result_release(compilation_result_)
```

<a id="sym-1941656"></a>

## shaderc::CompilationResult::CompilationResult

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 53 · function

```
shaderc::CompilationResult::CompilationResult(CompilationResult && other)
```

AST · строки 53–55

```
53 Инициализирует — : compilation_result_(nullptr)
54 Записывает в *this значение std::move(other)
```

<a id="sym-1941657"></a>

## shaderc::CompilationResult::operator =

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 57 · function

```
CompilationResult & shaderc::CompilationResult::operator =(CompilationResult && other)
```

Границы Ctags · строки 57–64

```
58 Если (compilation_result_)
59   Вызывает shaderc_result_release(compilation_result_)
61 Записывает в compilation_result_ значение other.compilation_result_
62 Записывает в other.compilation_result_ значение nullptr
63 Возвращает *this
```

<a id="sym-1941658"></a>

## shaderc::CompilationResult::GetErrorMessage

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 67 · function

```
std::string shaderc::CompilationResult::GetErrorMessage() const
```

AST · строки 67–72

```
68 Если (!compilation_result_)
69   Возвращает ""
71 Возвращает shaderc_result_get_error_message(compilation_result_)
```

<a id="sym-1941659"></a>

## shaderc::CompilationResult::GetCompilationStatus

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 77 · function

```
shaderc_compilation_status shaderc::CompilationResult::GetCompilationStatus() const
```

AST · строки 77–82

```
78 Если (!compilation_result_)
79   Возвращает shaderc_compilation_status_null_result_object
81 Возвращает shaderc_result_get_compilation_status(compilation_result_)
```

<a id="sym-1941660"></a>

## shaderc::CompilationResult::cbegin

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 87 · function

```
const_iterator shaderc::CompilationResult::cbegin() const
```

AST · строки 87–91

```
88 Если (!compilation_result_)
88   Возвращает nullptr
89 Возвращает reinterpret_cast<const_iterator>( shaderc_result_get_bytes(compilation_result_))
```

<a id="sym-1941661"></a>

## shaderc::CompilationResult::cend

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 96 · function

```
const_iterator shaderc::CompilationResult::cend() const
```

AST · строки 96–101

```
97 Если (!compilation_result_)
97   Возвращает nullptr
98 Возвращает cbegin() + shaderc_result_get_length(compilation_result_) / sizeof(OutputElementType)
```

<a id="sym-1941662"></a>

## shaderc::CompilationResult::begin

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 104 · function

```
const_iterator shaderc::CompilationResult::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает cbegin()
```

<a id="sym-1941663"></a>

## shaderc::CompilationResult::end

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 106 · function

```
const_iterator shaderc::CompilationResult::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает cend()
```

<a id="sym-1941664"></a>

## shaderc::CompilationResult::GetNumWarnings

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 109 · function

```
size_t shaderc::CompilationResult::GetNumWarnings() const
```

AST · строки 109–114

```
110 Если (!compilation_result_)
111   Возвращает 0
113 Возвращает shaderc_result_get_num_warnings(compilation_result_)
```

<a id="sym-1941665"></a>

## shaderc::CompilationResult::GetNumErrors

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 117 · function

```
size_t shaderc::CompilationResult::GetNumErrors() const
```

AST · строки 117–122

```
118 Если (!compilation_result_)
119   Возвращает 0
121 Возвращает shaderc_result_get_num_errors(compilation_result_)
```

<a id="sym-1941666"></a>

## shaderc::CompilationResult::CompilationResult

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 125 · prototype

```
shaderc::CompilationResult::CompilationResult(const CompilationResult & other)
```

Явное объявление · строки 125–125

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1941667"></a>

## shaderc::CompilationResult::operator =

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 126 · prototype

```
CompilationResult & shaderc::CompilationResult::operator =(const CompilationResult & other)
```

Явное объявление · строки 126–126

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1941668"></a>

## shaderc::CompileOptions::CompileOptions

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 142 · function

```
shaderc::CompileOptions::CompileOptions()
```

AST · строки 142–142

```
142 Записывает в options_ значение shaderc_compile_options_initialize()
```

<a id="sym-1941669"></a>

## shaderc::CompileOptions::~CompileOptions

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 143 · function

```
shaderc::CompileOptions::~CompileOptions()
```

Передаёт управление shaderc_compile_options_release с аргументами options_. Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает shaderc_compile_options_release(options_)
```

<a id="sym-1941670"></a>

## shaderc::CompileOptions::CompileOptions

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 144 · function

```
shaderc::CompileOptions::CompileOptions(const CompileOptions & other)
```

AST · строки 144–146

```
145 Записывает в options_ значение shaderc_compile_options_clone(other.options_)
```

<a id="sym-1941671"></a>

## shaderc::CompileOptions::CompileOptions

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 147 · function

```
shaderc::CompileOptions::CompileOptions(CompileOptions && other)
```

AST · строки 147–150

```
148 Записывает в options_ значение other.options_
149 Записывает в other.options_ значение nullptr
```

<a id="sym-1941672"></a>

## shaderc::CompileOptions::AddMacroDefinition

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 154 · function

```
void shaderc::CompileOptions::AddMacroDefinition(const char * name,size_t name_length,const char * value,size_t value_length)
```

Передаёт управление shaderc_compile_options_add_macro_definition с аргументами options_, name, name_length, value, value_length. Сам вызов записан как отдельная инструкция.

AST · строки 154–158

```
156 Вызывает shaderc_compile_options_add_macro_definition(options_, name, name_length, value, value_length)
```

<a id="sym-1941673"></a>

## shaderc::CompileOptions::AddMacroDefinition

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 161 · function

```
void shaderc::CompileOptions::AddMacroDefinition(const std::string & name)
```

AST · строки 161–163

```
162 Вызывает AddMacroDefinition(name.c_str(), name.size(), nullptr, 0u)
```

<a id="sym-1941674"></a>

## shaderc::CompileOptions::AddMacroDefinition

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 166 · function

```
void shaderc::CompileOptions::AddMacroDefinition(const std::string & name,const std::string & value)
```

AST · строки 166–168

```
167 Вызывает AddMacroDefinition(name.c_str(), name.size(), value.c_str(), value.size())
```

<a id="sym-1941675"></a>

## shaderc::CompileOptions::SetGenerateDebugInfo

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 171 · function

```
void shaderc::CompileOptions::SetGenerateDebugInfo()
```

Передаёт управление shaderc_compile_options_set_generate_debug_info с аргументами options_. Сам вызов записан как отдельная инструкция.

AST · строки 171–173

```
172 Вызывает shaderc_compile_options_set_generate_debug_info(options_)
```

<a id="sym-1941676"></a>

## shaderc::CompileOptions::SetOptimizationLevel

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 177 · function

```
void shaderc::CompileOptions::SetOptimizationLevel(shaderc_optimization_level level)
```

Передаёт управление shaderc_compile_options_set_optimization_level с аргументами options_, level. Сам вызов записан как отдельная инструкция.

AST · строки 177–179

```
178 Вызывает shaderc_compile_options_set_optimization_level(options_, level)
```

<a id="sym-1941677"></a>

## shaderc::CompileOptions::IncluderInterface::GetInclude

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 185 · prototype

```
shaderc_include_result * shaderc::CompileOptions::IncluderInterface::GetInclude(const char * requested_source,shaderc_include_type type,const char * requesting_source,size_t include_depth)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941678"></a>

## shaderc::CompileOptions::IncluderInterface::ReleaseInclude

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 191 · prototype

```
void shaderc::CompileOptions::IncluderInterface::ReleaseInclude(shaderc_include_result * data)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1941679"></a>

## shaderc::CompileOptions::IncluderInterface::~IncluderInterface

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 193 · prototype

```
shaderc::CompileOptions::IncluderInterface::~IncluderInterface()
```

Явное объявление · строки 193–193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1941680"></a>

## shaderc::CompileOptions::SetIncluder

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 199 · function

```
void shaderc::CompileOptions::SetIncluder(std::unique_ptr<IncluderInterface> && includer)
```

AST · строки 199–215

```
200 Записывает в includer_ значение std::move(includer)
201 Вызывает shaderc_compile_options_set_include_callbacks( options_, [](void* user_data, const char* requested_source, int type, const char* requesting_source, size_t include_depth) { auto* sub_includer = static_cast<IncluderInterface*>(user_data); return sub_includer->GetInclude( requested_source, static_cast<shaderc_include_type>(type), requesting_source, include_depth); }, [](void* user_data, shaderc_include_result* include_result) { auto* sub_includer = static_cast<IncluderInterface*>(user_data); return sub_includer->ReleaseInclude(include_result); }, includer_.get())
```

<a id="sym-1941681"></a>

## shaderc::CompileOptions::SetIncluder::__anondcba232b0102

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 204 · function

```
shaderc::CompileOptions::SetIncluder::__anondcba232b0102(void* user_data, const char* requested_source, int type, const char* requesting_source, size_t include_depth)
```

Лямбда AST · строки 204–209

```
203 Захват лямбды — []
205 Объявляет — auto* sub_includer = static_cast<IncluderInterface*>(user_data);
206 Возвращает sub_includer->GetInclude( requested_source, static_cast<shaderc_include_type>(type), requesting_source, include_depth)
```

<a id="sym-1941682"></a>

## shaderc::CompileOptions::SetIncluder::__anondcba232b0202

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 210 · function

```
shaderc::CompileOptions::SetIncluder::__anondcba232b0202(void* user_data, shaderc_include_result* include_result)
```

Лямбда AST · строки 210–213

```
210 Захват лямбды — []
211 Объявляет — auto* sub_includer = static_cast<IncluderInterface*>(user_data);
212 Возвращает sub_includer->ReleaseInclude(include_result)
```

<a id="sym-1941683"></a>

## shaderc::CompileOptions::SetForcedVersionProfile

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 222 · function

```
void shaderc::CompileOptions::SetForcedVersionProfile(int version,shaderc_profile profile)
```

Передаёт управление shaderc_compile_options_set_forced_version_profile с аргументами options_, version, profile. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
223 Вызывает shaderc_compile_options_set_forced_version_profile(options_, version, profile)
```

<a id="sym-1941684"></a>

## shaderc::CompileOptions::SetSuppressWarnings

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 231 · function

```
void shaderc::CompileOptions::SetSuppressWarnings()
```

Передаёт управление shaderc_compile_options_set_suppress_warnings с аргументами options_. Сам вызов записан как отдельная инструкция.

AST · строки 231–233

```
232 Вызывает shaderc_compile_options_set_suppress_warnings(options_)
```

<a id="sym-1941685"></a>

## shaderc::CompileOptions::SetSourceLanguage

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 236 · function

```
void shaderc::CompileOptions::SetSourceLanguage(shaderc_source_language lang)
```

Передаёт управление shaderc_compile_options_set_source_language с аргументами options_, lang. Сам вызов записан как отдельная инструкция.

AST · строки 236–238

```
237 Вызывает shaderc_compile_options_set_source_language(options_, lang)
```

<a id="sym-1941686"></a>

## shaderc::CompileOptions::SetTargetEnvironment

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 245 · function

```
void shaderc::CompileOptions::SetTargetEnvironment(shaderc_target_env target,uint32_t version)
```

Передаёт управление shaderc_compile_options_set_target_env с аргументами options_, target, version. Сам вызов записан как отдельная инструкция.

AST · строки 245–247

```
246 Вызывает shaderc_compile_options_set_target_env(options_, target, version)
```

<a id="sym-1941687"></a>

## shaderc::CompileOptions::SetTargetSpirv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 254 · function

```
void shaderc::CompileOptions::SetTargetSpirv(shaderc_spirv_version version)
```

Передаёт управление shaderc_compile_options_set_target_spirv с аргументами options_, version. Сам вызов записан как отдельная инструкция.

AST · строки 254–256

```
255 Вызывает shaderc_compile_options_set_target_spirv(options_, version)
```

<a id="sym-1941688"></a>

## shaderc::CompileOptions::SetWarningsAsErrors

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 262 · function

```
void shaderc::CompileOptions::SetWarningsAsErrors()
```

Передаёт управление shaderc_compile_options_set_warnings_as_errors с аргументами options_. Сам вызов записан как отдельная инструкция.

AST · строки 262–264

```
263 Вызывает shaderc_compile_options_set_warnings_as_errors(options_)
```

<a id="sym-1941689"></a>

## shaderc::CompileOptions::SetLimit

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 267 · function

```
void shaderc::CompileOptions::SetLimit(shaderc_limit limit,int value)
```

Передаёт управление shaderc_compile_options_set_limit с аргументами options_, limit, value. Сам вызов записан как отдельная инструкция.

AST · строки 267–269

```
268 Вызывает shaderc_compile_options_set_limit(options_, limit, value)
```

<a id="sym-1941690"></a>

## shaderc::CompileOptions::SetAutoBindUniforms

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 273 · function

```
void shaderc::CompileOptions::SetAutoBindUniforms(bool auto_bind)
```

Передаёт управление shaderc_compile_options_set_auto_bind_uniforms с аргументами options_, auto_bind. Сам вызов записан как отдельная инструкция.

AST · строки 273–275

```
274 Вызывает shaderc_compile_options_set_auto_bind_uniforms(options_, auto_bind)
```

<a id="sym-1941691"></a>

## shaderc::CompileOptions::SetAutoSampledTextures

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 279 · function

```
void shaderc::CompileOptions::SetAutoSampledTextures(bool auto_sampled)
```

Передаёт управление shaderc_compile_options_set_auto_combined_image_sampler с аргументами options_, auto_sampled. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
280 Вызывает shaderc_compile_options_set_auto_combined_image_sampler(options_, auto_sampled)
```

<a id="sym-1941692"></a>

## shaderc::CompileOptions::SetHlslIoMapping

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 286 · function

```
void shaderc::CompileOptions::SetHlslIoMapping(bool hlsl_iomap)
```

Передаёт управление shaderc_compile_options_set_hlsl_io_mapping с аргументами options_, hlsl_iomap. Сам вызов записан как отдельная инструкция.

AST · строки 286–288

```
287 Вызывает shaderc_compile_options_set_hlsl_io_mapping(options_, hlsl_iomap)
```

<a id="sym-1941693"></a>

## shaderc::CompileOptions::SetHlslOffsets

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 293 · function

```
void shaderc::CompileOptions::SetHlslOffsets(bool hlsl_offsets)
```

Передаёт управление shaderc_compile_options_set_hlsl_offsets с аргументами options_, hlsl_offsets. Сам вызов записан как отдельная инструкция.

AST · строки 293–295

```
294 Вызывает shaderc_compile_options_set_hlsl_offsets(options_, hlsl_offsets)
```

<a id="sym-1941694"></a>

## shaderc::CompileOptions::SetBindingBase

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 301 · function

```
void shaderc::CompileOptions::SetBindingBase(shaderc_uniform_kind kind,uint32_t base)
```

Передаёт управление shaderc_compile_options_set_binding_base с аргументами options_, kind, base. Сам вызов записан как отдельная инструкция.

AST · строки 301–303

```
302 Вызывает shaderc_compile_options_set_binding_base(options_, kind, base)
```

<a id="sym-1941695"></a>

## shaderc::CompileOptions::SetBindingBaseForStage

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 308 · function

```
void shaderc::CompileOptions::SetBindingBaseForStage(shaderc_shader_kind shader_kind,shaderc_uniform_kind kind,uint32_t base)
```

Передаёт управление shaderc_compile_options_set_binding_base_for_stage с аргументами options_, shader_kind, kind, base. Сам вызов записан как отдельная инструкция.

AST · строки 308–312

```
310 Вызывает shaderc_compile_options_set_binding_base_for_stage(options_, shader_kind, kind, base)
```

<a id="sym-1941696"></a>

## shaderc::CompileOptions::SetPreserveBindings

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 316 · function

```
void shaderc::CompileOptions::SetPreserveBindings(bool preserve_bindings)
```

Передаёт управление shaderc_compile_options_set_preserve_bindings с аргументами options_, preserve_bindings. Сам вызов записан как отдельная инструкция.

AST · строки 316–318

```
317 Вызывает shaderc_compile_options_set_preserve_bindings(options_, preserve_bindings)
```

<a id="sym-1941697"></a>

## shaderc::CompileOptions::SetMaxIdBound

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 320 · function

```
void shaderc::CompileOptions::SetMaxIdBound(uint32_t max_id_bound)
```

Передаёт управление shaderc_compile_options_set_max_id_bound с аргументами options_, max_id_bound. Сам вызов записан как отдельная инструкция.

AST · строки 320–322

```
321 Вызывает shaderc_compile_options_set_max_id_bound(options_, max_id_bound)
```

<a id="sym-1941698"></a>

## shaderc::CompileOptions::SetAutoMapLocations

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 326 · function

```
void shaderc::CompileOptions::SetAutoMapLocations(bool auto_map)
```

Передаёт управление shaderc_compile_options_set_auto_map_locations с аргументами options_, auto_map. Сам вызов записан как отдельная инструкция.

AST · строки 326–328

```
327 Вызывает shaderc_compile_options_set_auto_map_locations(options_, auto_map)
```

<a id="sym-1941699"></a>

## shaderc::CompileOptions::SetHlslRegisterSetAndBindingForStage

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 332 · function

```
void shaderc::CompileOptions::SetHlslRegisterSetAndBindingForStage(shaderc_shader_kind shader_kind,const std::string & reg,const std::string & set,const std::string & binding)
```

AST · строки 332–338

```
336 Вызывает shaderc_compile_options_set_hlsl_register_set_and_binding_for_stage( options_, shader_kind, reg.c_str(), set.c_str(), binding.c_str())
```

<a id="sym-1941700"></a>

## shaderc::CompileOptions::SetHlslRegisterSetAndBinding

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 342 · function

```
void shaderc::CompileOptions::SetHlslRegisterSetAndBinding(const std::string & reg,const std::string & set,const std::string & binding)
```

AST · строки 342–347

```
345 Вызывает shaderc_compile_options_set_hlsl_register_set_and_binding( options_, reg.c_str(), set.c_str(), binding.c_str())
```

<a id="sym-1941701"></a>

## shaderc::CompileOptions::SetHlslFunctionality1

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 351 · function

```
void shaderc::CompileOptions::SetHlslFunctionality1(bool enable)
```

Передаёт управление shaderc_compile_options_set_hlsl_functionality1 с аргументами options_, enable. Сам вызов записан как отдельная инструкция.

AST · строки 351–353

```
352 Вызывает shaderc_compile_options_set_hlsl_functionality1(options_, enable)
```

<a id="sym-1941702"></a>

## shaderc::CompileOptions::SetHlsl16BitTypes

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 356 · function

```
void shaderc::CompileOptions::SetHlsl16BitTypes(bool enable)
```

Передаёт управление shaderc_compile_options_set_hlsl_16bit_types с аргументами options_, enable. Сам вызов записан как отдельная инструкция.

AST · строки 356–358

```
357 Вызывает shaderc_compile_options_set_hlsl_16bit_types(options_, enable)
```

<a id="sym-1941703"></a>

## shaderc::CompileOptions::SetVulkanRulesRelaxed

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 363 · function

```
void shaderc::CompileOptions::SetVulkanRulesRelaxed(bool enable)
```

Передаёт управление shaderc_compile_options_set_vulkan_rules_relaxed с аргументами options_, enable. Сам вызов записан как отдельная инструкция.

AST · строки 363–365

```
364 Вызывает shaderc_compile_options_set_vulkan_rules_relaxed(options_, enable)
```

<a id="sym-1941704"></a>

## shaderc::CompileOptions::SetInvertY

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 368 · function

```
void shaderc::CompileOptions::SetInvertY(bool enable)
```

Передаёт управление shaderc_compile_options_set_invert_y с аргументами options_, enable. Сам вызов записан как отдельная инструкция.

AST · строки 368–370

```
369 Вызывает shaderc_compile_options_set_invert_y(options_, enable)
```

<a id="sym-1941705"></a>

## shaderc::CompileOptions::SetNanClamp

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 376 · function

```
void shaderc::CompileOptions::SetNanClamp(bool enable)
```

Передаёт управление shaderc_compile_options_set_nan_clamp с аргументами options_, enable. Сам вызов записан как отдельная инструкция.

AST · строки 376–378

```
377 Вызывает shaderc_compile_options_set_nan_clamp(options_, enable)
```

<a id="sym-1941706"></a>

## shaderc::CompileOptions::operator =

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 381 · prototype

```
CompileOptions & shaderc::CompileOptions::operator =(const CompileOptions & other)
```

Явное объявление · строки 381–381

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1941707"></a>

## shaderc::Compiler::Compiler

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 391 · function

```
shaderc::Compiler::Compiler()
```

AST · строки 391–391

```
391 Инициализирует — : compiler_(shaderc_compiler_initialize())
391 Пустое тело функции.
```

<a id="sym-1941708"></a>

## shaderc::Compiler::~Compiler

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 392 · function

```
shaderc::Compiler::~Compiler()
```

Передаёт управление shaderc_compiler_release с аргументами compiler_. Сам вызов записан как отдельная инструкция.

AST · строки 392–392

```
392 Вызывает shaderc_compiler_release(compiler_)
```

<a id="sym-1941709"></a>

## shaderc::Compiler::Compiler

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 394 · function

```
shaderc::Compiler::Compiler(Compiler && other)
```

AST · строки 394–397

```
395 Записывает в compiler_ значение other.compiler_
396 Записывает в other.compiler_ значение nullptr
```

<a id="sym-1941710"></a>

## shaderc::Compiler::IsValid

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 399 · function

```
bool shaderc::Compiler::IsValid() const
```

Результат определяет оператор != для левого операнда compiler_ и правого операнда nullptr.

AST · строки 399–399

```
399 Возвращает compiler_ != nullptr
```

<a id="sym-1941711"></a>

## shaderc::Compiler::CompileGlslToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 426 · function

```
SpvCompilationResult shaderc::Compiler::CompileGlslToSpv(const char * source_text,size_t source_text_size,shaderc_shader_kind shader_kind,const char * input_file_name,const char * entry_point_name,const CompileOptions & options) const
```

AST · строки 426–436

```
432 Объявляет — shaderc_compilation_result_t compilation_result = shaderc_compile_into_spv( compiler_, source_text, source_text_size, shader_kind, input_file_name, entry_point_name, options.options_);
435 Возвращает SpvCompilationResult(compilation_result)
```

<a id="sym-1941712"></a>

## shaderc::Compiler::CompileGlslToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 442 · function

```
SpvCompilationResult shaderc::Compiler::CompileGlslToSpv(const char * source_text,size_t source_text_size,shaderc_shader_kind shader_kind,const char * input_file_name,const CompileOptions & options) const
```

Возвращает результат CompileGlslToSpv с аргументами source_text, source_text_size, shader_kind, input_file_name, "main", options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–449

```
447 Возвращает CompileGlslToSpv(source_text, source_text_size, shader_kind, input_file_name, "main", options)
```

<a id="sym-1941713"></a>

## shaderc::Compiler::CompileGlslToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 454 · function

```
SpvCompilationResult shaderc::Compiler::CompileGlslToSpv(const char * source_text,size_t source_text_size,shaderc_shader_kind shader_kind,const char * input_file_name) const
```

AST · строки 454–462

```
458 Объявляет — shaderc_compilation_result_t compilation_result = shaderc_compile_into_spv(compiler_, source_text, source_text_size, shader_kind, input_file_name, "main", nullptr);
461 Возвращает SpvCompilationResult(compilation_result)
```

<a id="sym-1941714"></a>

## shaderc::Compiler::CompileGlslToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 468 · function

```
SpvCompilationResult shaderc::Compiler::CompileGlslToSpv(const std::string & source_text,shaderc_shader_kind shader_kind,const char * input_file_name,const CompileOptions & options) const
```

AST · строки 468–474

```
472 Возвращает CompileGlslToSpv(source_text.data(), source_text.size(), shader_kind, input_file_name, options)
```

<a id="sym-1941715"></a>

## shaderc::Compiler::CompileGlslToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 480 · function

```
SpvCompilationResult shaderc::Compiler::CompileGlslToSpv(const std::string & source_text,shaderc_shader_kind shader_kind,const char * input_file_name,const char * entry_point_name,const CompileOptions & options) const
```

AST · строки 480–487

```
485 Возвращает CompileGlslToSpv(source_text.data(), source_text.size(), shader_kind, input_file_name, entry_point_name, options)
```

<a id="sym-1941716"></a>

## shaderc::Compiler::CompileGlslToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 493 · function

```
SpvCompilationResult shaderc::Compiler::CompileGlslToSpv(const std::string & source_text,shaderc_shader_kind shader_kind,const char * input_file_name) const
```

AST · строки 493–498

```
496 Возвращает CompileGlslToSpv(source_text.data(), source_text.size(), shader_kind, input_file_name)
```

<a id="sym-1941717"></a>

## shaderc::Compiler::AssembleToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 508 · function

```
SpvCompilationResult shaderc::Compiler::AssembleToSpv(const char * source_assembly,size_t source_assembly_size,const CompileOptions & options) const
```

AST · строки 508–513

```
511 Возвращает SpvCompilationResult(shaderc_assemble_into_spv( compiler_, source_assembly, source_assembly_size, options.options_))
```

<a id="sym-1941718"></a>

## shaderc::Compiler::AssembleToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 518 · function

```
SpvCompilationResult shaderc::Compiler::AssembleToSpv(const char * source_assembly,size_t source_assembly_size) const
```

AST · строки 518–522

```
520 Возвращает SpvCompilationResult(shaderc_assemble_into_spv( compiler_, source_assembly, source_assembly_size, nullptr))
```

<a id="sym-1941719"></a>

## shaderc::Compiler::AssembleToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 528 · function

```
SpvCompilationResult shaderc::Compiler::AssembleToSpv(const std::string & source_assembly,const CompileOptions & options) const
```

AST · строки 528–533

```
530 Возвращает SpvCompilationResult( shaderc_assemble_into_spv(compiler_, source_assembly.data(), source_assembly.size(), options.options_))
```

<a id="sym-1941720"></a>

## shaderc::Compiler::AssembleToSpv

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 539 · function

```
SpvCompilationResult shaderc::Compiler::AssembleToSpv(const std::string & source_assembly) const
```

AST · строки 539–542

```
540 Возвращает SpvCompilationResult(shaderc_assemble_into_spv( compiler_, source_assembly.data(), source_assembly.size(), nullptr))
```

<a id="sym-1941721"></a>

## shaderc::Compiler::CompileGlslToSpvAssembly

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 547 · function

```
AssemblyCompilationResult shaderc::Compiler::CompileGlslToSpvAssembly(const char * source_text,size_t source_text_size,shaderc_shader_kind shader_kind,const char * input_file_name,const char * entry_point_name,const CompileOptions & options) const
```

AST · строки 547–556

```
551 Объявляет — shaderc_compilation_result_t compilation_result = shaderc_compile_into_spv_assembly( compiler_, source_text, source_text_size, shader_kind, input_file_name, entry_point_name, options.options_);
555 Возвращает AssemblyCompilationResult(compilation_result)
```

<a id="sym-1941722"></a>

## shaderc::Compiler::CompileGlslToSpvAssembly

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 561 · function

```
AssemblyCompilationResult shaderc::Compiler::CompileGlslToSpvAssembly(const char * source_text,size_t source_text_size,shaderc_shader_kind shader_kind,const char * input_file_name,const CompileOptions & options) const
```

Возвращает результат CompileGlslToSpvAssembly с аргументами source_text, source_text_size, shader_kind, input_file_name, "main", options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–567

```
565 Возвращает CompileGlslToSpvAssembly(source_text, source_text_size, shader_kind, input_file_name, "main", options)
```

<a id="sym-1941723"></a>

## shaderc::Compiler::CompileGlslToSpvAssembly

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 573 · function

```
AssemblyCompilationResult shaderc::Compiler::CompileGlslToSpvAssembly(const std::string & source_text,shaderc_shader_kind shader_kind,const char * input_file_name,const char * entry_point_name,const CompileOptions & options) const
```

AST · строки 573–580

```
577 Возвращает CompileGlslToSpvAssembly(source_text.data(), source_text.size(), shader_kind, input_file_name, entry_point_name, options)
```

<a id="sym-1941724"></a>

## shaderc::Compiler::CompileGlslToSpvAssembly

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 585 · function

```
AssemblyCompilationResult shaderc::Compiler::CompileGlslToSpvAssembly(const std::string & source_text,shaderc_shader_kind shader_kind,const char * input_file_name,const CompileOptions & options) const
```

Возвращает результат CompileGlslToSpvAssembly с аргументами source_text, shader_kind, input_file_name, "main", options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–590

```
588 Возвращает CompileGlslToSpvAssembly(source_text, shader_kind, input_file_name, "main", options)
```

<a id="sym-1941725"></a>

## shaderc::Compiler::PreprocessGlsl

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 595 · function

```
PreprocessedSourceCompilationResult shaderc::Compiler::PreprocessGlsl(const char * source_text,size_t source_text_size,shaderc_shader_kind shader_kind,const char * input_file_name,const CompileOptions & options) const
```

AST · строки 595–604

```
599 Объявляет — shaderc_compilation_result_t compilation_result = shaderc_compile_into_preprocessed_text( compiler_, source_text, source_text_size, shader_kind, input_file_name, "main", options.options_);
603 Возвращает PreprocessedSourceCompilationResult(compilation_result)
```

<a id="sym-1941726"></a>

## shaderc::Compiler::PreprocessGlsl

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 609 · function

```
PreprocessedSourceCompilationResult shaderc::Compiler::PreprocessGlsl(const std::string & source_text,shaderc_shader_kind shader_kind,const char * input_file_name,const CompileOptions & options) const
```

AST · строки 609–614

```
612 Возвращает PreprocessGlsl(source_text.data(), source_text.size(), shader_kind, input_file_name, options)
```

<a id="sym-1941727"></a>

## shaderc::Compiler::Compiler

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 617 · prototype

```
shaderc::Compiler::Compiler(const Compiler &)
```

Явное объявление · строки 617–617

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1941728"></a>

## shaderc::Compiler::operator =

Source/ThirdParty/Vulkan/Include/shaderc/shaderc.hpp, строка 618 · prototype

```
Compiler & shaderc::Compiler::operator =(const Compiler & other)
```

Явное объявление · строки 618–618

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1941729"></a>

## VmaPoolCreateInfo::VMA_EXTENDS_VK_STRUCT

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1394 · prototype

```
void * VMA_NULLABLE VmaPoolCreateInfo::VMA_EXTENDS_VK_STRUCT(VkMemoryAllocateInfo)
```

[Одноимённые определения макроса](macros.md#macro-2020)

Комментарий исходника

```
\brief Additional `pNext` chain to be attached to `VkMemoryAllocateInfo` used for every allocation made by this pool. Optional.

Optional, can be null. If not null, it must point to a `pNext` chain of structures that can be attached to `VkMemoryAllocateInfo`.
It can be useful for special needs such as adding `VkExportMemoryAllocateInfoKHR`.
Structures pointed by this member must remain alive and unchanged for the whole lifetime of the custom pool.

Please note that some structures, e.g. `VkMemoryPriorityAllocateInfoEXT`, `VkMemoryDedicatedAllocateInfoKHR`,
can be attached automatically by this library when using other, more convenient of its features.
```

<a id="sym-1941730"></a>

## VmaDefragmentationPassMoveInfo::VMA_LEN_IF_NOT_NULL

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1574 · prototype

```
VmaDefragmentationMove * VMA_NULLABLE VmaDefragmentationPassMoveInfo::VMA_LEN_IF_NOT_NULL(moveCount)
```

[Одноимённые определения макроса](macros.md#macro-2021)

Комментарий исходника

```
\brief Array of moves to be performed by the user in the current defragmentation pass.

Pointer to an array of `moveCount` elements, owned by VMA, created in vmaBeginDefragmentationPass(), destroyed in vmaEndDefragmentationPass().

For each element, you should:

1. Create a new buffer/image in the place pointed by VmaDefragmentationMove::dstMemory + VmaDefragmentationMove::dstOffset.
2. Copy data from the VmaDefragmentationMove::srcAllocation e.g. using `vkCmdCopyBuffer`, `vkCmdCopyImage`.
3. Make sure these commands finished executing on the GPU.
4. Destroy the old buffer/image.

Only then you can finish defragmentation pass by calling vmaEndDefragmentationPass().
After this call, the allocation will point to the new place in memory.

Alternatively, if you cannot move specific allocation, you can set VmaDefragmentationMove::operation to #VMA_DEFRAGMENTATION_MOVE_OPERATION_IGNORE.

Alternatively, if you decide you want to completely remove the allocation:

1. Destroy its buffer/image.
2. Set VmaDefragmentationMove::operation to #VMA_DEFRAGMENTATION_MOVE_OPERATION_DESTROY.

Then, after vmaEndDefragmentationPass() the allocation will be freed.
```

<a id="sym-1941731"></a>

## vmaImportVulkanFunctionsFromVolk

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1723 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaImportVulkanFunctionsFromVolk(const VmaAllocatorCreateInfo * VMA_NOT_NULL pAllocatorCreateInfo,VmaVulkanFunctions * VMA_NOT_NULL pDstVulkanFunctions)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942757)

Комментарий исходника

```
\brief Fully initializes `pDstVulkanFunctions` structure with Vulkan functions needed by VMA
using [volk library](https://github.com/zeux/volk).

This function is defined in VMA header only if "volk.h" was included before it.

To use this function properly:

-# Initialize volk and Vulkan:
-# Call `volkInitialize()`
-# Create `VkInstance` object
-# Call `volkLoadInstance()`
-# Create `VkDevice` object
-# Call `volkLoadDevice()`
-# Fill in structure #VmaAllocatorCreateInfo, especially members:
- VmaAllocatorCreateInfo::device
- VmaAllocatorCreateInfo::vulkanApiVersion
- VmaAllocatorCreateInfo::flags - set appropriate flags for the Vulkan extensions you enabled
-# Create an instance of the #VmaVulkanFunctions structure.
-# Call vmaImportVulkanFunctionsFromVolk().
Parameter `pAllocatorCreateInfo` is read to find out which functions should be fetched for
appropriate Vulkan version and extensions.
Parameter `pDstVulkanFunctions` is filled with those function pointers, or null if not applicable.
-# Attach the #VmaVulkanFunctions structure to VmaAllocatorCreateInfo::pVulkanFunctions.
-# Call vmaCreateAllocator() to create the #VmaAllocator object.

Example:

\code
VmaAllocatorCreateInfo allocatorCreateInfo = {};
allocatorCreateInfo.physicalDevice = myPhysicalDevice;
allocatorCreateInfo.device = myDevice;
allocatorCreateInfo.instance = myInstance;
allocatorCreateInfo.vulkanApiVersion = VK_API_VERSION_1_3;
allocatorCreateInfo.flags = VMA_ALLOCATOR_CREATE_EXT_MEMORY_BUDGET_BIT |
VMA_ALLOCATOR_CREATE_EXT_MEMORY_PRIORITY_BIT |
VMA_ALLOCATOR_CREATE_KHR_EXTERNAL_MEMORY_WIN32_BIT;

VmaVulkanFunctions vulkanFunctions;
VkResult res = vmaImportVulkanFunctionsFromVolk(&allocatorCreateInfo, &vulkanFunctions);
// Check res...
allocatorCreateInfo.pVulkanFunctions = &vulkanFunctions;

VmaAllocator allocator;
res = vmaCreateAllocator(&allocatorCreateInfo, &allocator);
// Check res...
\endcode

Internally in this function, pointers to functions related to the entire Vulkan instance are fetched using global function definitions,
while pointers to functions related to the Vulkan device are fetched using `volkLoadDeviceTable()` for given `pAllocatorCreateInfo->device`.
```

<a id="sym-1941732"></a>

## vmaCreateAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1729 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAllocator(const VmaAllocatorCreateInfo * VMA_NOT_NULL pCreateInfo,VmaAllocator VMA_NULLABLE * VMA_NOT_NULL pAllocator)
```

Комментарий исходника

```
Creates #VmaAllocator object.
```

<a id="sym-1941733"></a>

## vmaDestroyAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1734 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyAllocator(VmaAllocator VMA_NULLABLE allocator)
```

Комментарий исходника

```
Destroys allocator object.
```

<a id="sym-1941734"></a>

## vmaGetAllocatorInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1742 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetAllocatorInfo(VmaAllocator VMA_NOT_NULL allocator,VmaAllocatorInfo * VMA_NOT_NULL pAllocatorInfo)
```

Комментарий исходника

```
\brief Returns information about existing #VmaAllocator object - handle to Vulkan device etc.

It might be useful if you want to keep just the #VmaAllocator handle and fetch other required handles to
`VkPhysicalDevice`, `VkDevice` etc. every time using this function.
```

<a id="sym-1941735"></a>

## vmaGetPhysicalDeviceProperties

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1750 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetPhysicalDeviceProperties(VmaAllocator VMA_NOT_NULL allocator,const VkPhysicalDeviceProperties * VMA_NULLABLE * VMA_NOT_NULL ppPhysicalDeviceProperties)
```

Комментарий исходника

```
PhysicalDeviceProperties are fetched from physicalDevice by the allocator.
You can access it here, without fetching it again on your own.
```

<a id="sym-1941736"></a>

## vmaGetMemoryProperties

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1758 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetMemoryProperties(VmaAllocator VMA_NOT_NULL allocator,const VkPhysicalDeviceMemoryProperties * VMA_NULLABLE * VMA_NOT_NULL ppPhysicalDeviceMemoryProperties)
```

Комментарий исходника

```
PhysicalDeviceMemoryProperties are fetched from physicalDevice by the allocator.
You can access it here, without fetching it again on your own.
```

<a id="sym-1941737"></a>

## vmaGetMemoryTypeProperties

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1768 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetMemoryTypeProperties(VmaAllocator VMA_NOT_NULL allocator,uint32_t memoryTypeIndex,VkMemoryPropertyFlags * VMA_NOT_NULL pFlags)
```

Комментарий исходника

```
\brief Given Memory Type Index, returns Property Flags of this memory type.

This is just a convenience function. Same information can be obtained using
vmaGetMemoryProperties().
```

<a id="sym-1941738"></a>

## vmaSetCurrentFrameIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1775 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetCurrentFrameIndex(VmaAllocator VMA_NOT_NULL allocator,uint32_t frameIndex)
```

Комментарий исходника

```
\brief Sets index of the current frame.
```

<a id="sym-1941739"></a>

## vmaCalculateStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1796 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaCalculateStatistics(VmaAllocator VMA_NOT_NULL allocator,VmaTotalStatistics * VMA_NOT_NULL pStats)
```

Комментарий исходника

```
\brief Retrieves statistics from current state of the Allocator.

This function is called "calculate" not "get" because it has to traverse all
internal data structures, so it may be quite slow. Use it for debugging purposes.
For faster but more brief statistics suitable to be called every frame or every allocation,
use vmaGetHeapBudgets().

Note that when using allocator from multiple threads, returned information may immediately
become outdated.
```

<a id="sym-1941740"></a>

## vmaFindMemoryTypeIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1838 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFindMemoryTypeIndex(VmaAllocator VMA_NOT_NULL allocator,uint32_t memoryTypeBits,const VmaAllocationCreateInfo * VMA_NOT_NULL pAllocationCreateInfo,uint32_t * VMA_NOT_NULL pMemoryTypeIndex)
```

Комментарий исходника

```
\brief Helps to find memoryTypeIndex, given memoryTypeBits and VmaAllocationCreateInfo.

This algorithm tries to find a memory type that:

- Is allowed by memoryTypeBits.
- Contains all the flags from pAllocationCreateInfo->requiredFlags.
- Matches intended usage.
- Has as many flags from pAllocationCreateInfo->preferredFlags as possible.

\return Returns VK_ERROR_FEATURE_NOT_PRESENT if not found. Receiving such result
from this function or any other allocating function probably means that your
device doesn't support any memory type with requested features for the specific
type of resource you want to use it for. Please check parameters of your
resource, like image layout (OPTIMAL versus LINEAR) or mip level count.
```

<a id="sym-1941741"></a>

## vmaFindMemoryTypeIndexForBufferInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1850 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFindMemoryTypeIndexForBufferInfo(VmaAllocator VMA_NOT_NULL allocator,const VkBufferCreateInfo * VMA_NOT_NULL pBufferCreateInfo,const VmaAllocationCreateInfo * VMA_NOT_NULL pAllocationCreateInfo,uint32_t * VMA_NOT_NULL pMemoryTypeIndex)
```

Комментарий исходника

```
\brief Helps to find memoryTypeIndex, given VkBufferCreateInfo and VmaAllocationCreateInfo.

It can be useful e.g. to determine value to be used as VmaPoolCreateInfo::memoryTypeIndex.
It internally creates a temporary, dummy buffer that never has memory bound.
```

<a id="sym-1941742"></a>

## vmaFindMemoryTypeIndexForImageInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1862 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFindMemoryTypeIndexForImageInfo(VmaAllocator VMA_NOT_NULL allocator,const VkImageCreateInfo * VMA_NOT_NULL pImageCreateInfo,const VmaAllocationCreateInfo * VMA_NOT_NULL pAllocationCreateInfo,uint32_t * VMA_NOT_NULL pMemoryTypeIndex)
```

Комментарий исходника

```
\brief Helps to find memoryTypeIndex, given VkImageCreateInfo and VmaAllocationCreateInfo.

It can be useful e.g. to determine value to be used as VmaPoolCreateInfo::memoryTypeIndex.
It internally creates a temporary, dummy image that never has memory bound.
```

<a id="sym-1941743"></a>

## vmaCreatePool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1874 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreatePool(VmaAllocator VMA_NOT_NULL allocator,const VmaPoolCreateInfo * VMA_NOT_NULL pCreateInfo,VmaPool VMA_NULLABLE * VMA_NOT_NULL pPool)
```

Комментарий исходника

```
\brief Allocates Vulkan device memory and creates #VmaPool object.

\param allocator Allocator object.
\param pCreateInfo Parameters of pool to create.
\param[out] pPool Handle to created pool.
```

<a id="sym-1941744"></a>

## vmaDestroyPool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1881 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyPool(VmaAllocator VMA_NOT_NULL allocator,VmaPool VMA_NULLABLE pool)
```

Комментарий исходника

```
\brief Destroys #VmaPool object and frees Vulkan device memory.
```

<a id="sym-1941745"></a>

## vmaGetPoolStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1901 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetPoolStatistics(VmaAllocator VMA_NOT_NULL allocator,VmaPool VMA_NOT_NULL pool,VmaStatistics * VMA_NOT_NULL pPoolStats)
```

Комментарий исходника

```
\brief Retrieves statistics of existing #VmaPool object.

\param allocator Allocator object.
\param pool Pool object.
\param[out] pPoolStats Statistics of specified pool.

Note that when using the pool from multiple threads, returned information may immediately
become outdated.
```

<a id="sym-1941746"></a>

## vmaCalculatePoolStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1912 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaCalculatePoolStatistics(VmaAllocator VMA_NOT_NULL allocator,VmaPool VMA_NOT_NULL pool,VmaDetailedStatistics * VMA_NOT_NULL pPoolStats)
```

Комментарий исходника

```
\brief Retrieves detailed statistics of existing #VmaPool object.

\param allocator Allocator object.
\param pool Pool object.
\param[out] pPoolStats Statistics of specified pool.
```

<a id="sym-1941747"></a>

## vmaCheckPoolCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1938 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCheckPoolCorruption(VmaAllocator VMA_NOT_NULL allocator,VmaPool VMA_NOT_NULL pool)
```

Комментарий исходника

```
\brief Checks magic number in margins around all allocations in given memory pool in search for corruptions.

Corruption detection is enabled only when `VMA_DEBUG_DETECT_CORRUPTION` macro is defined to nonzero,
`VMA_DEBUG_MARGIN` is defined to nonzero and the pool is created in memory type that is
`HOST_VISIBLE` and `HOST_COHERENT`. For more information, see [Corruption detection](@ref debugging_memory_usage_corruption_detection).

Possible return values:

- `VK_ERROR_FEATURE_NOT_PRESENT` - corruption detection is not enabled for specified pool.
- `VK_SUCCESS` - corruption detection has been performed and succeeded.
- `VK_ERROR_UNKNOWN` - corruption detection has been performed and found memory corruptions around one of the allocations.
`VMA_ASSERT` is also fired in that case.
- Other value: Error returned by Vulkan, e.g. memory mapping failure.
```

<a id="sym-1941748"></a>

## vmaGetPoolName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1948 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetPoolName(VmaAllocator VMA_NOT_NULL allocator,VmaPool VMA_NOT_NULL pool,const char * VMA_NULLABLE * VMA_NOT_NULL ppName)
```

Комментарий исходника

```
\brief Retrieves name of a custom pool.

After the call `ppName` is either null or points to an internally-owned null-terminated string
containing name of the pool that was previously set. The pointer becomes invalid when the pool is
destroyed or its name is changed using vmaSetPoolName().
```

<a id="sym-1941749"></a>

## vmaSetPoolName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1958 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetPoolName(VmaAllocator VMA_NOT_NULL allocator,VmaPool VMA_NOT_NULL pool,const char * VMA_NULLABLE pName)
```

Комментарий исходника

```
\brief Sets name of a custom pool.

`pName` can be either null or pointer to a null-terminated string with new name for the pool.
Function makes internal copy of the string, so it can be changed or freed immediately after this call.
```

<a id="sym-1941750"></a>

## vmaAllocateMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 1976 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaAllocateMemory(VmaAllocator VMA_NOT_NULL allocator,const VkMemoryRequirements * VMA_NOT_NULL pVkMemoryRequirements,const VmaAllocationCreateInfo * VMA_NOT_NULL pCreateInfo,VmaAllocation VMA_NULLABLE * VMA_NOT_NULL pAllocation,VmaAllocationInfo * VMA_NULLABLE pAllocationInfo)
```

Комментарий исходника

```
\brief General purpose memory allocation.

\param allocator
\param pVkMemoryRequirements
\param pCreateInfo
\param[out] pAllocation Handle to allocated memory.
\param[out] pAllocationInfo Optional. Information about allocated memory. It can be later fetched using function vmaGetAllocationInfo().

You should free the memory using vmaFreeMemory() or vmaFreeMemoryPages().

It is recommended to use vmaAllocateMemoryForBuffer(), vmaAllocateMemoryForImage(),
vmaCreateBuffer(), vmaCreateImage() instead whenever possible.
```

<a id="sym-1941751"></a>

## vmaAllocateMemoryPages

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2002 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaAllocateMemoryPages(VmaAllocator VMA_NOT_NULL allocator,const VkMemoryRequirements * VMA_NOT_NULL VMA_LEN_IF_NOT_NULL (allocationCount)pVkMemoryRequirements,const VmaAllocationCreateInfo * VMA_NOT_NULL VMA_LEN_IF_NOT_NULL (allocationCount)pCreateInfo,size_t allocationCount,VmaAllocation VMA_NULLABLE * VMA_NOT_NULL VMA_LEN_IF_NOT_NULL (allocationCount)pAllocations,VmaAllocationInfo * VMA_NULLABLE VMA_LEN_IF_NOT_NULL (allocationCount)pAllocationInfo)
```

Комментарий исходника

```
\brief General purpose memory allocation for multiple allocation objects at once.

\param allocator Allocator object.
\param pVkMemoryRequirements Memory requirements for each allocation.
\param pCreateInfo Creation parameters for each allocation.
\param allocationCount Number of allocations to make.
\param[out] pAllocations Pointer to array that will be filled with handles to created allocations.
\param[out] pAllocationInfo Optional. Pointer to array that will be filled with parameters of created allocations.

You should free the memory using vmaFreeMemory() or vmaFreeMemoryPages().

Word "pages" is just a suggestion to use this function to allocate pieces of memory needed for sparse binding.
It is just a general purpose allocation function able to make multiple allocations at once.
It may be internally optimized to be more efficient than calling vmaAllocateMemory() `allocationCount` times.

All allocations are made using same parameters. All of them are created out of the same memory pool and type.
If any allocation fails, all allocations already made within this function call are also freed, so that when
returned result is not `VK_SUCCESS`, `pAllocation` array is always entirely filled with `VK_NULL_HANDLE`.
```

<a id="sym-1941752"></a>

## vmaAllocateMemoryForBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2024 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaAllocateMemoryForBuffer(VmaAllocator VMA_NOT_NULL allocator,VkBuffer VMA_NOT_NULL_NON_DISPATCHABLE buffer,const VmaAllocationCreateInfo * VMA_NOT_NULL pCreateInfo,VmaAllocation VMA_NULLABLE * VMA_NOT_NULL pAllocation,VmaAllocationInfo * VMA_NULLABLE pAllocationInfo)
```

Комментарий исходника

```
\brief Allocates memory suitable for given `VkBuffer`.

\param allocator
\param buffer
\param pCreateInfo
\param[out] pAllocation Handle to allocated memory.
\param[out] pAllocationInfo Optional. Information about allocated memory. It can be later fetched using function vmaGetAllocationInfo().

It only creates #VmaAllocation. To bind the memory to the buffer, use vmaBindBufferMemory().

This is a special-purpose function. In most cases you should use vmaCreateBuffer().

You must free the allocation using vmaFreeMemory() when no longer needed.
```

<a id="sym-1941753"></a>

## vmaAllocateMemoryForImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2045 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaAllocateMemoryForImage(VmaAllocator VMA_NOT_NULL allocator,VkImage VMA_NOT_NULL_NON_DISPATCHABLE image,const VmaAllocationCreateInfo * VMA_NOT_NULL pCreateInfo,VmaAllocation VMA_NULLABLE * VMA_NOT_NULL pAllocation,VmaAllocationInfo * VMA_NULLABLE pAllocationInfo)
```

Комментарий исходника

```
\brief Allocates memory suitable for given `VkImage`.

\param allocator
\param image
\param pCreateInfo
\param[out] pAllocation Handle to allocated memory.
\param[out] pAllocationInfo Optional. Information about allocated memory. It can be later fetched using function vmaGetAllocationInfo().

It only creates #VmaAllocation. To bind the memory to the buffer, use vmaBindImageMemory().

This is a special-purpose function. In most cases you should use vmaCreateImage().

You must free the allocation using vmaFreeMemory() when no longer needed.
```

<a id="sym-1941754"></a>

## vmaFreeMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2056 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaFreeMemory(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NULLABLE allocation)
```

Комментарий исходника

```
\brief Frees memory previously allocated using vmaAllocateMemory(), vmaAllocateMemoryForBuffer(), or vmaAllocateMemoryForImage().

Passing `VK_NULL_HANDLE` as `allocation` is valid. Such function call is just skipped.
```

<a id="sym-1941755"></a>

## vmaFreeMemoryPages

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2070 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaFreeMemoryPages(VmaAllocator VMA_NOT_NULL allocator,size_t allocationCount,const VmaAllocation VMA_NULLABLE * VMA_NOT_NULL VMA_LEN_IF_NOT_NULL (allocationCount)pAllocations)
```

Комментарий исходника

```
\brief Frees memory and destroys multiple allocations.

Word "pages" is just a suggestion to use this function to free pieces of memory used for sparse binding.
It is just a general purpose function to free memory and destroy allocations made using e.g. vmaAllocateMemory(),
vmaAllocateMemoryPages() and other functions.
It may be internally optimized to be more efficient than calling vmaFreeMemory() `allocationCount` times.

Allocations in `pAllocations` array can come from any memory pools and types.
Passing `VK_NULL_HANDLE` as elements of `pAllocations` array is valid. Such entries are just skipped.
```

<a id="sym-1941756"></a>

## vmaGetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2088 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetAllocationInfo(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VmaAllocationInfo * VMA_NOT_NULL pAllocationInfo)
```

Комментарий исходника

```
\brief Returns current information about specified allocation.

Current parameters of given allocation are returned in `pAllocationInfo`.

Although this function doesn't lock any mutex, so it should be quite efficient,
you should avoid calling it too often.
You can retrieve same VmaAllocationInfo structure while creating your resource, from function
vmaCreateBuffer(), vmaCreateImage(). You can remember it if you are sure parameters don't change
(e.g. due to defragmentation).

There is also a new function vmaGetAllocationInfo2() that offers extended information
about the allocation, returned using new structure #VmaAllocationInfo2.
```

<a id="sym-1941757"></a>

## vmaGetAllocationInfo2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2100 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetAllocationInfo2(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VmaAllocationInfo2 * VMA_NOT_NULL pAllocationInfo)
```

Комментарий исходника

```
\brief Returns extended information about specified allocation.

Current parameters of given allocation are returned in `pAllocationInfo`.
Extended parameters in structure #VmaAllocationInfo2 include memory block size
and a flag telling whether the allocation has dedicated memory.
It can be useful e.g. for interop with OpenGL.
```

<a id="sym-1941758"></a>

## vmaSetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2111 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetAllocationUserData(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,void * VMA_NULLABLE pUserData)
```

Комментарий исходника

```
\brief Sets pUserData in given allocation to new value.

The value of pointer `pUserData` is copied to allocation's `pUserData`.
It is opaque, so you can use it however you want - e.g.
as a pointer, ordinal number or some handle to you own data.
```

<a id="sym-1941759"></a>

## vmaSetAllocationName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2124 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetAllocationName(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,const char * VMA_NULLABLE pName)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942788)

Комментарий исходника

```
\brief Sets pName in given allocation to new value.

`pName` must be either null, or pointer to a null-terminated string. The function
makes local copy of the string and sets it as allocation's `pName`. String
passed as pName doesn't need to be valid for whole lifetime of the allocation -
you can free it after this call. String previously pointed by allocation's
`pName` is freed from memory.
```

<a id="sym-1941760"></a>

## vmaGetAllocationMemoryProperties

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2135 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetAllocationMemoryProperties(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkMemoryPropertyFlags * VMA_NOT_NULL pFlags)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942789)

Комментарий исходника

```
\brief Given an allocation, returns Property Flags of its memory type.

This is just a convenience function. Same information can be obtained using
vmaGetAllocationInfo() + vmaGetMemoryProperties().
```

<a id="sym-1941761"></a>

## vmaGetMemoryWin32Handle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2170 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaGetMemoryWin32Handle(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,HANDLE hTargetProcess,HANDLE * VMA_NOT_NULL pHandle)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942828)

Комментарий исходника

```
\brief Given an allocation, returns Win32 handle that may be imported by other processes or APIs.

\param hTargetProcess Must be a valid handle to target process or null. If it's null, the function returns
handle for the current process.
\param[out] pHandle Output parameter that returns the handle.

The function fills `pHandle` with handle that can be used in target process.
The handle is fetched using function `vkGetMemoryWin32HandleKHR`.
When no longer needed, you must close it using:

\code
CloseHandle(handle);
\endcode

You can close it any time, before or after destroying the allocation object.
It is reference-counted internally by Windows.

Note the handle is returned for the entire `VkDeviceMemory` block that the allocation belongs to.
If the allocation is sub-allocated from a larger block, you may need to consider the offset of the allocation
(VmaAllocationInfo::offset).

If the function fails with `VK_ERROR_FEATURE_NOT_PRESENT` error code, please double-check
that VmaVulkanFunctions::vkGetMemoryWin32HandleKHR function pointer is set, e.g. either by using `VMA_DYNAMIC_VULKAN_FUNCTIONS`
or by manually passing it through VmaAllocatorCreateInfo::pVulkanFunctions.

For more information, see chapter \ref vk_khr_external_memory_win32.
```

<a id="sym-1941762"></a>

## vmaMapMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2211 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaMapMemory(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,void * VMA_NULLABLE * VMA_NOT_NULL ppData)
```

Комментарий исходника

```
\brief Maps memory represented by given allocation and returns pointer to it.

Maps memory represented by given allocation to make it accessible to CPU code.
When succeeded, `*ppData` contains pointer to first byte of this memory.

\warning
If the allocation is part of a bigger `VkDeviceMemory` block, returned pointer is
correctly offsetted to the beginning of region assigned to this particular allocation.
Unlike the result of `vkMapMemory`, it points to the allocation, not to the beginning of the whole block.
You should not add VmaAllocationInfo::offset to it!

Mapping is internally reference-counted and synchronized, so despite raw Vulkan
function `vkMapMemory()` cannot be used to map same block of `VkDeviceMemory`
multiple times simultaneously, it is safe to call this function on allocations
assigned to the same memory block. Actual Vulkan memory will be mapped on first
mapping and unmapped on last unmapping.

If the function succeeded, you must call vmaUnmapMemory() to unmap the
allocation when mapping is no longer needed or before freeing the allocation, at
the latest.

It also safe to call this function multiple times on the same allocation. You
must call vmaUnmapMemory() same number of times as you called vmaMapMemory().

It is also safe to call this function on allocation created with
#VMA_ALLOCATION_CREATE_MAPPED_BIT flag. Its memory stays mapped all the time.
You must still call vmaUnmapMemory() same number of times as you called
vmaMapMemory(). You must not call vmaUnmapMemory() additional time to free the
"0-th" mapping made automatically due to #VMA_ALLOCATION_CREATE_MAPPED_BIT flag.

This function fails when used on allocation made in memory type that is not
`HOST_VISIBLE`.

This function doesn't automatically flush or invalidate caches.
If the allocation is made from a memory types that is not `HOST_COHERENT`,
you also need to use vmaInvalidateAllocation() / vmaFlushAllocation(), as required by Vulkan specification.
```

<a id="sym-1941763"></a>

## vmaUnmapMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2224 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaUnmapMemory(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation)
```

Комментарий исходника

```
\brief Unmaps memory represented by given allocation, mapped previously using vmaMapMemory().

For details, see description of vmaMapMemory().

This function doesn't automatically flush or invalidate caches.
If the allocation is made from a memory types that is not `HOST_COHERENT`,
you also need to use vmaInvalidateAllocation() / vmaFlushAllocation(), as required by Vulkan specification.
```

<a id="sym-1941764"></a>

## vmaFlushAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2249 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFlushAllocation(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkDeviceSize offset,VkDeviceSize size)
```

Комментарий исходника

```
\brief Flushes memory of given allocation.

Calls `vkFlushMappedMemoryRanges()` for memory associated with given range of given allocation.
It needs to be called after writing to a mapped memory for memory types that are not `HOST_COHERENT`.
Unmap operation doesn't do that automatically.

- `offset` must be relative to the beginning of allocation.
- `size` can be `VK_WHOLE_SIZE`. It means all memory from `offset` the the end of given allocation.
- `offset` and `size` don't have to be aligned.
They are internally rounded down/up to multiply of `nonCoherentAtomSize`.
- If `size` is 0, this call is ignored.
- If memory type that the `allocation` belongs to is not `HOST_VISIBLE` or it is `HOST_COHERENT`,
this call is ignored.

Warning! `offset` and `size` are relative to the contents of given `allocation`.
If you mean whole allocation, you can pass 0 and `VK_WHOLE_SIZE`, respectively.
Do not pass allocation's offset as `offset`!!!

This function returns the `VkResult` from `vkFlushMappedMemoryRanges` if it is
called, otherwise `VK_SUCCESS`.
```

<a id="sym-1941765"></a>

## vmaInvalidateAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2276 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaInvalidateAllocation(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkDeviceSize offset,VkDeviceSize size)
```

Комментарий исходника

```
\brief Invalidates memory of given allocation.

Calls `vkInvalidateMappedMemoryRanges()` for memory associated with given range of given allocation.
It needs to be called before reading from a mapped memory for memory types that are not `HOST_COHERENT`.
Map operation doesn't do that automatically.

- `offset` must be relative to the beginning of allocation.
- `size` can be `VK_WHOLE_SIZE`. It means all memory from `offset` the the end of given allocation.
- `offset` and `size` don't have to be aligned.
They are internally rounded down/up to multiply of `nonCoherentAtomSize`.
- If `size` is 0, this call is ignored.
- If memory type that the `allocation` belongs to is not `HOST_VISIBLE` or it is `HOST_COHERENT`,
this call is ignored.

Warning! `offset` and `size` are relative to the contents of given `allocation`.
If you mean whole allocation, you can pass 0 and `VK_WHOLE_SIZE`, respectively.
Do not pass allocation's offset as `offset`!!!

This function returns the `VkResult` from `vkInvalidateMappedMemoryRanges` if
it is called, otherwise `VK_SUCCESS`.
```

<a id="sym-1941766"></a>

## vmaFlushAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2296 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFlushAllocations(VmaAllocator VMA_NOT_NULL allocator,uint32_t allocationCount,const VmaAllocation VMA_NOT_NULL * VMA_NULLABLE VMA_LEN_IF_NOT_NULL (allocationCount)allocations,const VkDeviceSize * VMA_NULLABLE VMA_LEN_IF_NOT_NULL (allocationCount)offsets,const VkDeviceSize * VMA_NULLABLE VMA_LEN_IF_NOT_NULL (allocationCount)sizes)
```

Комментарий исходника

```
\brief Flushes memory of given set of allocations.

Calls `vkFlushMappedMemoryRanges()` for memory associated with given ranges of given allocations.
For more information, see documentation of vmaFlushAllocation().

\param allocator
\param allocationCount
\param allocations
\param offsets If not null, it must point to an array of offsets of regions to flush, relative to the beginning of respective allocations. Null means all offsets are zero.
\param sizes If not null, it must point to an array of sizes of regions to flush in respective allocations. Null means `VK_WHOLE_SIZE` for all allocations.

This function returns the `VkResult` from `vkFlushMappedMemoryRanges` if it is
called, otherwise `VK_SUCCESS`.
```

<a id="sym-1941767"></a>

## vmaInvalidateAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2317 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaInvalidateAllocations(VmaAllocator VMA_NOT_NULL allocator,uint32_t allocationCount,const VmaAllocation VMA_NOT_NULL * VMA_NULLABLE VMA_LEN_IF_NOT_NULL (allocationCount)allocations,const VkDeviceSize * VMA_NULLABLE VMA_LEN_IF_NOT_NULL (allocationCount)offsets,const VkDeviceSize * VMA_NULLABLE VMA_LEN_IF_NOT_NULL (allocationCount)sizes)
```

Комментарий исходника

```
\brief Invalidates memory of given set of allocations.

Calls `vkInvalidateMappedMemoryRanges()` for memory associated with given ranges of given allocations.
For more information, see documentation of vmaInvalidateAllocation().

\param allocator
\param allocationCount
\param allocations
\param offsets If not null, it must point to an array of offsets of regions to flush, relative to the beginning of respective allocations. Null means all offsets are zero.
\param sizes If not null, it must point to an array of sizes of regions to flush in respective allocations. Null means `VK_WHOLE_SIZE` for all allocations.

This function returns the `VkResult` from `vkInvalidateMappedMemoryRanges` if it is
called, otherwise `VK_SUCCESS`.
```

<a id="sym-1941768"></a>

## vmaCopyMemoryToAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2344 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCopyMemoryToAllocation(VmaAllocator VMA_NOT_NULL allocator,const void * VMA_NOT_NULL VMA_LEN_IF_NOT_NULL (size)pSrcHostPointer,VmaAllocation VMA_NOT_NULL dstAllocation,VkDeviceSize dstAllocationLocalOffset,VkDeviceSize size)
```

Комментарий исходника

```
\brief Maps the allocation temporarily if needed, copies data from specified host pointer to it, and flushes the memory from the host caches if needed.

\param allocator
\param pSrcHostPointer Pointer to the host data that become source of the copy.
\param dstAllocation   Handle to the allocation that becomes destination of the copy.
\param dstAllocationLocalOffset  Offset within `dstAllocation` where to write copied data, in bytes.
\param size            Number of bytes to copy.

This is a convenience function that allows to copy data from a host pointer to an allocation easily.
Same behavior can be achieved by calling vmaMapMemory(), `memcpy()`, vmaUnmapMemory(), vmaFlushAllocation().

This function can be called only for allocations created in a memory type that has `VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT` flag.
It can be ensured e.g. by using #VMA_MEMORY_USAGE_AUTO and #VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT or
#VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT.
Otherwise, the function will fail and generate a Validation Layers error.

`dstAllocationLocalOffset` is relative to the contents of given `dstAllocation`.
If you mean whole allocation, you should pass 0.
Do not pass allocation's offset within device memory block this parameter!
```

<a id="sym-1941769"></a>

## vmaCopyAllocationToMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2372 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCopyAllocationToMemory(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL srcAllocation,VkDeviceSize srcAllocationLocalOffset,void * VMA_NOT_NULL VMA_LEN_IF_NOT_NULL (size)pDstHostPointer,VkDeviceSize size)
```

Комментарий исходника

```
\brief Invalidates memory in the host caches if needed, maps the allocation temporarily if needed, and copies data from it to a specified host pointer.

\param allocator
\param srcAllocation   Handle to the allocation that becomes source of the copy.
\param srcAllocationLocalOffset  Offset within `srcAllocation` where to read copied data, in bytes.
\param pDstHostPointer Pointer to the host memory that become destination of the copy.
\param size            Number of bytes to copy.

This is a convenience function that allows to copy data from an allocation to a host pointer easily.
Same behavior can be achieved by calling vmaInvalidateAllocation(), vmaMapMemory(), `memcpy()`, vmaUnmapMemory().

This function should be called only for allocations created in a memory type that has `VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT`
and `VK_MEMORY_PROPERTY_HOST_CACHED_BIT` flag.
It can be ensured e.g. by using #VMA_MEMORY_USAGE_AUTO and #VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT.
Otherwise, the function may fail and generate a Validation Layers error.
It may also work very slowly when reading from an uncached memory.

`srcAllocationLocalOffset` is relative to the contents of given `srcAllocation`.
If you mean whole allocation, you should pass 0.
Do not pass allocation's offset within device memory block as this parameter!
```

<a id="sym-1941770"></a>

## vmaCheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2396 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCheckCorruption(VmaAllocator VMA_NOT_NULL allocator,uint32_t memoryTypeBits)
```

Комментарий исходника

```
\brief Checks magic number in margins around all allocations in given memory types (in both default and custom pools) in search for corruptions.

\param allocator
\param memoryTypeBits Bit mask, where each bit set means that a memory type with that index should be checked.

Corruption detection is enabled only when `VMA_DEBUG_DETECT_CORRUPTION` macro is defined to nonzero,
`VMA_DEBUG_MARGIN` is defined to nonzero and only for memory types that are
`HOST_VISIBLE` and `HOST_COHERENT`. For more information, see [Corruption detection](@ref debugging_memory_usage_corruption_detection).

Possible return values:

- `VK_ERROR_FEATURE_NOT_PRESENT` - corruption detection is not enabled for any of specified memory types.
- `VK_SUCCESS` - corruption detection has been performed and succeeded.
- `VK_ERROR_UNKNOWN` - corruption detection has been performed and found memory corruptions around one of the allocations.
`VMA_ASSERT` is also fired in that case.
- Other value: Error returned by Vulkan, e.g. memory mapping failure.
```

<a id="sym-1941771"></a>

## vmaBeginDefragmentation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2412 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBeginDefragmentation(VmaAllocator VMA_NOT_NULL allocator,const VmaDefragmentationInfo * VMA_NOT_NULL pInfo,VmaDefragmentationContext VMA_NULLABLE * VMA_NOT_NULL pContext)
```

Комментарий исходника

```
\brief Begins defragmentation process.

\param allocator Allocator object.
\param pInfo Structure filled with parameters of defragmentation.
\param[out] pContext Context object that must be passed to vmaEndDefragmentation() to finish defragmentation.
\returns
- `VK_SUCCESS` if defragmentation can begin.
- `VK_ERROR_FEATURE_NOT_PRESENT` if defragmentation is not supported.

For more information about defragmentation, see documentation chapter:
[Defragmentation](@ref defragmentation).
```

<a id="sym-1941772"></a>

## vmaEndDefragmentation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2425 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaEndDefragmentation(VmaAllocator VMA_NOT_NULL allocator,VmaDefragmentationContext VMA_NOT_NULL context,VmaDefragmentationStats * VMA_NULLABLE pStats)
```

Комментарий исходника

```
\brief Ends defragmentation process.

\param allocator Allocator object.
\param context Context object that has been created by vmaBeginDefragmentation().
\param[out] pStats Optional stats for the defragmentation. Can be null.

Use this function to finish defragmentation started by vmaBeginDefragmentation().
```

<a id="sym-1941773"></a>

## vmaBeginDefragmentationPass

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2440 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBeginDefragmentationPass(VmaAllocator VMA_NOT_NULL allocator,VmaDefragmentationContext VMA_NOT_NULL context,VmaDefragmentationPassMoveInfo * VMA_NOT_NULL pPassInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942801)

Комментарий исходника

```
\brief Starts single defragmentation pass.

\param allocator Allocator object.
\param context Context object that has been created by vmaBeginDefragmentation().
\param[out] pPassInfo Computed information for current pass.
\returns
- `VK_SUCCESS` if no more moves are possible. Then you can omit call to vmaEndDefragmentationPass() and simply end whole defragmentation.
- `VK_INCOMPLETE` if there are pending moves returned in `pPassInfo`. You need to perform them, call vmaEndDefragmentationPass(),
and then preferably try another pass with vmaBeginDefragmentationPass().
```

<a id="sym-1941774"></a>

## vmaEndDefragmentationPass

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2463 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaEndDefragmentationPass(VmaAllocator VMA_NOT_NULL allocator,VmaDefragmentationContext VMA_NOT_NULL context,VmaDefragmentationPassMoveInfo * VMA_NOT_NULL pPassInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942802)

Комментарий исходника

```
\brief Ends single defragmentation pass.

\param allocator Allocator object.
\param context Context object that has been created by vmaBeginDefragmentation().
\param pPassInfo Computed information for current pass filled by vmaBeginDefragmentationPass() and possibly modified by you.

Returns `VK_SUCCESS` if no more moves are possible or `VK_INCOMPLETE` if more defragmentations are possible.

Ends incremental defragmentation pass and commits all defragmentation moves from `pPassInfo`.
After this call:

- Allocations at `pPassInfo[i].srcAllocation` that had `pPassInfo[i].operation ==` #VMA_DEFRAGMENTATION_MOVE_OPERATION_COPY
(which is the default) will be pointing to the new destination place.
- Allocation at `pPassInfo[i].srcAllocation` that had `pPassInfo[i].operation ==` #VMA_DEFRAGMENTATION_MOVE_OPERATION_DESTROY
will be freed.

If no more moves are possible you can end whole defragmentation.
```

<a id="sym-1941775"></a>

## vmaBindBufferMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2480 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBindBufferMemory(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkBuffer VMA_NOT_NULL_NON_DISPATCHABLE buffer)
```

Комментарий исходника

```
\brief Binds buffer to allocation.

Binds specified buffer to region of memory represented by specified allocation.
Gets `VkDeviceMemory` handle and offset from the allocation.
If you want to create a buffer, allocate memory for it and bind them together separately,
you should use this function for binding instead of standard `vkBindBufferMemory()`,
because it ensures proper synchronization so that when a `VkDeviceMemory` object is used by multiple
allocations, calls to `vkBind*Memory()` or `vkMapMemory()` won't happen from multiple threads simultaneously
(which is illegal in Vulkan).

It is recommended to use function vmaCreateBuffer() instead of this one.
```

<a id="sym-1941776"></a>

## vmaBindBufferMemory2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2498 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBindBufferMemory2(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkDeviceSize allocationLocalOffset,VkBuffer VMA_NOT_NULL_NON_DISPATCHABLE buffer,const void * VMA_NULLABLE VMA_EXTENDS_VK_STRUCT (VkBindBufferMemoryInfoKHR)pNext)
```

Комментарий исходника

```
\brief Binds buffer to allocation with additional parameters.

\param allocator
\param allocation
\param allocationLocalOffset Additional offset to be added while binding, relative to the beginning of the `allocation`. Normally it should be 0.
\param buffer
\param pNext A chain of structures to be attached to `VkBindBufferMemoryInfoKHR` structure used internally. Normally it should be null.

This function is similar to vmaBindBufferMemory(), but it provides additional parameters.

If `pNext` is not null, #VmaAllocator object must have been created with #VMA_ALLOCATOR_CREATE_KHR_BIND_MEMORY2_BIT flag
or with VmaAllocatorCreateInfo::vulkanApiVersion `>= VK_API_VERSION_1_1`. Otherwise the call fails.
```

<a id="sym-1941777"></a>

## vmaBindImageMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2517 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBindImageMemory(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkImage VMA_NOT_NULL_NON_DISPATCHABLE image)
```

Комментарий исходника

```
\brief Binds image to allocation.

Binds specified image to region of memory represented by specified allocation.
Gets `VkDeviceMemory` handle and offset from the allocation.
If you want to create an image, allocate memory for it and bind them together separately,
you should use this function for binding instead of standard `vkBindImageMemory()`,
because it ensures proper synchronization so that when a `VkDeviceMemory` object is used by multiple
allocations, calls to `vkBind*Memory()` or `vkMapMemory()` won't happen from multiple threads simultaneously
(which is illegal in Vulkan).

It is recommended to use function vmaCreateImage() instead of this one.
```

<a id="sym-1941778"></a>

## vmaBindImageMemory2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2535 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBindImageMemory2(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkDeviceSize allocationLocalOffset,VkImage VMA_NOT_NULL_NON_DISPATCHABLE image,const void * VMA_NULLABLE VMA_EXTENDS_VK_STRUCT (VkBindImageMemoryInfoKHR)pNext)
```

Комментарий исходника

```
\brief Binds image to allocation with additional parameters.

\param allocator
\param allocation
\param allocationLocalOffset Additional offset to be added while binding, relative to the beginning of the `allocation`. Normally it should be 0.
\param image
\param pNext A chain of structures to be attached to `VkBindImageMemoryInfoKHR` structure used internally. Normally it should be null.

This function is similar to vmaBindImageMemory(), but it provides additional parameters.

If `pNext` is not null, #VmaAllocator object must have been created with #VMA_ALLOCATOR_CREATE_KHR_BIND_MEMORY2_BIT flag
or with VmaAllocatorCreateInfo::vulkanApiVersion `>= VK_API_VERSION_1_1`. Otherwise the call fails.
```

<a id="sym-1941779"></a>

## vmaCreateBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2576 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateBuffer(VmaAllocator VMA_NOT_NULL allocator,const VkBufferCreateInfo * VMA_NOT_NULL pBufferCreateInfo,const VmaAllocationCreateInfo * VMA_NOT_NULL pAllocationCreateInfo,VkBuffer VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pBuffer,VmaAllocation VMA_NULLABLE * VMA_NOT_NULL pAllocation,VmaAllocationInfo * VMA_NULLABLE pAllocationInfo)
```

Комментарий исходника

```
\brief Creates a new `VkBuffer`, allocates and binds memory for it.

\param allocator
\param pBufferCreateInfo
\param pAllocationCreateInfo
\param[out] pBuffer Buffer that was created.
\param[out] pAllocation Allocation that was created.
\param[out] pAllocationInfo Optional. Information about allocated memory. It can be later fetched using function vmaGetAllocationInfo().

This function automatically:

-# Creates buffer.
-# Allocates appropriate memory for it.
-# Binds the buffer with the memory.

If any of these operations fail, buffer and allocation are not created,
returned value is negative error code, `*pBuffer` and `*pAllocation` are null.

If the function succeeded, you must destroy both buffer and allocation when you
no longer need them using either convenience function vmaDestroyBuffer() or
separately, using `vkDestroyBuffer()` and vmaFreeMemory().

If #VMA_ALLOCATOR_CREATE_KHR_DEDICATED_ALLOCATION_BIT flag was used,
VK_KHR_dedicated_allocation extension is used internally to query driver whether
it requires or prefers the new buffer to have dedicated allocation. If yes,
and if dedicated allocation is possible
(#VMA_ALLOCATION_CREATE_NEVER_ALLOCATE_BIT is not used), it creates dedicated
allocation for this buffer, just like when using
#VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT.

\note This function creates a new `VkBuffer`. Sub-allocation of parts of one large buffer,
although recommended as a good practice, is out of scope of this library and could be implemented
by the user as a higher-level logic on top of VMA.
```

<a id="sym-1941780"></a>

## vmaCreateBufferWithAlignment

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2590 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateBufferWithAlignment(VmaAllocator VMA_NOT_NULL allocator,const VkBufferCreateInfo * VMA_NOT_NULL pBufferCreateInfo,const VmaAllocationCreateInfo * VMA_NOT_NULL pAllocationCreateInfo,VkDeviceSize minAlignment,VkBuffer VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pBuffer,VmaAllocation VMA_NULLABLE * VMA_NOT_NULL pAllocation,VmaAllocationInfo * VMA_NULLABLE pAllocationInfo)
```

Комментарий исходника

```
\brief Creates a buffer with additional minimum alignment.

Similar to vmaCreateBuffer() but provides additional parameter `minAlignment` which allows to specify custom,
minimum alignment to be used when placing the buffer inside a larger memory block, which may be needed e.g.
for interop with OpenGL.
```

<a id="sym-1941781"></a>

## vmaCreateAliasingBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2620 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAliasingBuffer(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,const VkBufferCreateInfo * VMA_NOT_NULL pBufferCreateInfo,VkBuffer VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pBuffer)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942809)

Комментарий исходника

```
\brief Creates a new `VkBuffer`, binds already created memory for it.

\param allocator
\param allocation Allocation that provides memory to be used for binding new buffer to it.
\param pBufferCreateInfo
\param[out] pBuffer Buffer that was created.

This function automatically:

-# Creates buffer.
-# Binds the buffer with the supplied memory.

If any of these operations fail, buffer is not created,
returned value is negative error code and `*pBuffer` is null.

If the function succeeded, you must destroy the buffer when you
no longer need it using `vkDestroyBuffer()`. If you want to also destroy the corresponding
allocation you can use convenience function vmaDestroyBuffer().

\note There is a new version of this function augmented with parameter `allocationLocalOffset` - see vmaCreateAliasingBuffer2().
```

<a id="sym-1941782"></a>

## vmaCreateAliasingBuffer2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2648 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAliasingBuffer2(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkDeviceSize allocationLocalOffset,const VkBufferCreateInfo * VMA_NOT_NULL pBufferCreateInfo,VkBuffer VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pBuffer)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942810)

Комментарий исходника

```
\brief Creates a new `VkBuffer`, binds already created memory for it.

\param allocator
\param allocation Allocation that provides memory to be used for binding new buffer to it.
\param allocationLocalOffset Additional offset to be added while binding, relative to the beginning of the allocation. Normally it should be 0.
\param pBufferCreateInfo 
\param[out] pBuffer Buffer that was created.

This function automatically:

-# Creates buffer.
-# Binds the buffer with the supplied memory.

If any of these operations fail, buffer is not created,
returned value is negative error code and `*pBuffer` is null.

If the function succeeded, you must destroy the buffer when you
no longer need it using `vkDestroyBuffer()`. If you want to also destroy the corresponding
allocation you can use convenience function vmaDestroyBuffer().

\note This is a new version of the function augmented with parameter `allocationLocalOffset`.
```

<a id="sym-1941783"></a>

## vmaDestroyBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2666 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyBuffer(VmaAllocator VMA_NOT_NULL allocator,VkBuffer VMA_NULLABLE_NON_DISPATCHABLE buffer,VmaAllocation VMA_NULLABLE allocation)
```

Комментарий исходника

```
\brief Destroys Vulkan buffer and frees allocated memory.

This is just a convenience function equivalent to:

\code
vkDestroyBuffer(device, buffer, allocationCallbacks);
vmaFreeMemory(allocator, allocation);
\endcode

It is safe to pass null as buffer and/or allocation.
```

<a id="sym-1941784"></a>

## vmaCreateImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2672 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateImage(VmaAllocator VMA_NOT_NULL allocator,const VkImageCreateInfo * VMA_NOT_NULL pImageCreateInfo,const VmaAllocationCreateInfo * VMA_NOT_NULL pAllocationCreateInfo,VkImage VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pImage,VmaAllocation VMA_NULLABLE * VMA_NOT_NULL pAllocation,VmaAllocationInfo * VMA_NULLABLE pAllocationInfo)
```

Комментарий исходника

```
Function similar to vmaCreateBuffer().
```

<a id="sym-1941785"></a>

## vmaCreateAliasingImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2681 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAliasingImage(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,const VkImageCreateInfo * VMA_NOT_NULL pImageCreateInfo,VkImage VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pImage)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942813)

Комментарий исходника

```
Function similar to vmaCreateAliasingBuffer() but for images.
```

<a id="sym-1941786"></a>

## vmaCreateAliasingImage2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2688 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAliasingImage2(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkDeviceSize allocationLocalOffset,const VkImageCreateInfo * VMA_NOT_NULL pImageCreateInfo,VkImage VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pImage)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942814)

Комментарий исходника

```
Function similar to vmaCreateAliasingBuffer2() but for images.
```

<a id="sym-1941787"></a>

## vmaDestroyImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2706 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyImage(VmaAllocator VMA_NOT_NULL allocator,VkImage VMA_NULLABLE_NON_DISPATCHABLE image,VmaAllocation VMA_NULLABLE allocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942815)

Комментарий исходника

```
\brief Destroys Vulkan image and frees allocated memory.

This is just a convenience function equivalent to:

\code
vkDestroyImage(device, image, allocationCallbacks);
vmaFreeMemory(allocator, allocation);
\endcode

It is safe to pass null as image and/or allocation.
```

<a id="sym-1941788"></a>

## vmaCreateVirtualBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2723 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateVirtualBlock(const VmaVirtualBlockCreateInfo * VMA_NOT_NULL pCreateInfo,VmaVirtualBlock VMA_NULLABLE * VMA_NOT_NULL pVirtualBlock)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942816)

Комментарий исходника

```
\brief Creates new #VmaVirtualBlock object.

\param pCreateInfo Parameters for creation.
\param[out] pVirtualBlock Returned virtual block object or `VMA_NULL` if creation failed.
```

<a id="sym-1941789"></a>

## vmaDestroyVirtualBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2736 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyVirtualBlock(VmaVirtualBlock VMA_NULLABLE virtualBlock)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942817)

Комментарий исходника

```
\brief Destroys #VmaVirtualBlock object.

Please note that you should consciously handle virtual allocations that could remain unfreed in the block.
You should either free them individually using vmaVirtualFree() or call vmaClearVirtualBlock()
if you are sure this is what you want. If you do neither, an assert is called.

If you keep pointers to some additional metadata associated with your virtual allocations in their `pUserData`,
don't forget to free them.
```

<a id="sym-1941790"></a>

## vmaIsVirtualBlockEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2741 · prototype

```
VMA_CALL_PRE VkBool32 VMA_CALL_POST vmaIsVirtualBlockEmpty(VmaVirtualBlock VMA_NOT_NULL virtualBlock)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942818)

Комментарий исходника

```
\brief Returns true of the #VmaVirtualBlock is empty - contains 0 virtual allocations and has all its space available for new allocations.
```

<a id="sym-1941791"></a>

## vmaGetVirtualAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2746 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetVirtualAllocationInfo(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaVirtualAllocation VMA_NOT_NULL_NON_DISPATCHABLE allocation,VmaVirtualAllocationInfo * VMA_NOT_NULL pVirtualAllocInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942819)

Комментарий исходника

```
\brief Returns information about a specific virtual allocation within a virtual block, like its size and `pUserData` pointer.
```

<a id="sym-1941792"></a>

## vmaVirtualAllocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2761 · prototype

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaVirtualAllocate(VmaVirtualBlock VMA_NOT_NULL virtualBlock,const VmaVirtualAllocationCreateInfo * VMA_NOT_NULL pCreateInfo,VmaVirtualAllocation VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pAllocation,VkDeviceSize * VMA_NULLABLE pOffset)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942820)

Комментарий исходника

```
\brief Allocates new virtual allocation inside given #VmaVirtualBlock.

If the allocation fails due to not enough free space available, `VK_ERROR_OUT_OF_DEVICE_MEMORY` is returned
(despite the function doesn't ever allocate actual GPU memory).
`pAllocation` is then set to `VK_NULL_HANDLE` and `pOffset`, if not null, it set to `UINT64_MAX`.

\param virtualBlock Virtual block
\param pCreateInfo Parameters for the allocation
\param[out] pAllocation Returned handle of the new allocation
\param[out] pOffset Returned offset of the new allocation. Optional, can be null.
```

<a id="sym-1941793"></a>

## vmaVirtualFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2771 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaVirtualFree(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaVirtualAllocation VMA_NULLABLE_NON_DISPATCHABLE allocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942821)

Комментарий исходника

```
\brief Frees virtual allocation inside given #VmaVirtualBlock.

It is correct to call this function with `allocation == VK_NULL_HANDLE` - it does nothing.
```

<a id="sym-1941794"></a>

## vmaClearVirtualBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2783 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaClearVirtualBlock(VmaVirtualBlock VMA_NOT_NULL virtualBlock)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942822)

Комментарий исходника

```
\brief Frees all virtual allocations inside given #VmaVirtualBlock.

You must either call this function or free each virtual allocation individually with vmaVirtualFree()
before destroying a virtual block. Otherwise, an assert is called.

If you keep pointer to some additional metadata associated with your virtual allocation in its `pUserData`,
don't forget to free it as well.
```

<a id="sym-1941795"></a>

## vmaSetVirtualAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2788 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetVirtualAllocationUserData(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaVirtualAllocation VMA_NOT_NULL_NON_DISPATCHABLE allocation,void * VMA_NULLABLE pUserData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942823)

Комментарий исходника

```
\brief Changes custom pointer associated with given virtual allocation.
```

<a id="sym-1941796"></a>

## vmaGetVirtualBlockStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2797 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetVirtualBlockStatistics(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaStatistics * VMA_NOT_NULL pStats)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942824)

Комментарий исходника

```
\brief Calculates and returns statistics about virtual allocations and memory usage in given #VmaVirtualBlock.

This function is fast to call. For more detailed statistics, see vmaCalculateVirtualBlockStatistics().
```

<a id="sym-1941797"></a>

## vmaCalculateVirtualBlockStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2806 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaCalculateVirtualBlockStatistics(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaDetailedStatistics * VMA_NOT_NULL pStats)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942825)

Комментарий исходника

```
\brief Calculates and returns detailed statistics about virtual allocations and memory usage in given #VmaVirtualBlock.

This function is slow to call. Use for debugging purposes.
For less detailed statistics, see vmaGetVirtualBlockStatistics().
```

<a id="sym-1941798"></a>

## vmaBuildVirtualBlockStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2825 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaBuildVirtualBlockStatsString(VmaVirtualBlock VMA_NOT_NULL virtualBlock,char * VMA_NULLABLE * VMA_NOT_NULL ppStatsString,VkBool32 detailedMap)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942826)

Комментарий исходника

```
\brief Builds and returns a null-terminated string in JSON format with information about given #VmaVirtualBlock.
\param virtualBlock Virtual block.
\param[out] ppStatsString Returned string.
\param detailedMap Pass `VK_FALSE` to only obtain statistics as returned by vmaCalculateVirtualBlockStatistics(). Pass `VK_TRUE` to also obtain full list of allocations and free spaces.

Returned string must be freed using vmaFreeVirtualBlockStatsString().
```

<a id="sym-1941799"></a>

## vmaFreeVirtualBlockStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2831 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaFreeVirtualBlockStatsString(VmaVirtualBlock VMA_NOT_NULL virtualBlock,char * VMA_NULLABLE pStatsString)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942827)

Комментарий исходника

```
Frees a string returned by vmaBuildVirtualBlockStatsString().
```

<a id="sym-1941800"></a>

## vmaBuildStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2840 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaBuildStatsString(VmaAllocator VMA_NOT_NULL allocator,char * VMA_NULLABLE * VMA_NOT_NULL ppStatsString,VkBool32 detailedMap)
```

Комментарий исходника

```
\brief Builds and returns statistics as a null-terminated string in JSON format.
\param allocator
\param[out] ppStatsString Must be freed using vmaFreeStatsString() function.
\param detailedMap
```

<a id="sym-1941801"></a>

## vmaFreeStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 2845 · prototype

```
VMA_CALL_PRE void VMA_CALL_POST vmaFreeStatsString(VmaAllocator VMA_NOT_NULL allocator,char * VMA_NULLABLE pStatsString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941802"></a>

## vma_aligned_alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3020 · function

```
void * vma_aligned_alloc(size_t alignment,size_t size)
```

AST · строки 3020–3029

```
3023 Если (alignment < sizeof(void*))
3025   Записывает в alignment значение sizeof(void*)
3028 Возвращает memalign(alignment, size)
```

<a id="sym-1941803"></a>

## vma_aligned_alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3037 · function

```
void * vma_aligned_alloc(size_t alignment,size_t size)
```

AST · строки 3037–3064

```
3055 Если (alignment < sizeof(void*))
3057   Записывает в alignment значение sizeof(void*)
3060 Объявляет — void *pointer;
3061 Если (posix_memalign(&pointer, alignment, size) == 0)
3062   Возвращает pointer
3063 Возвращает VMA_NULL
```

<a id="sym-1941804"></a>

## vma_aligned_alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3066 · function

```
void * vma_aligned_alloc(size_t alignment,size_t size)
```

Возвращает результат _aligned_malloc с аргументами size, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3066–3069

```
3068 Возвращает _aligned_malloc(size, alignment)
```

<a id="sym-1941805"></a>

## vma_aligned_alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3071 · function

```
void * vma_aligned_alloc(size_t alignment,size_t size)
```

Возвращает результат aligned_alloc с аргументами alignment, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3071–3074

```
3073 Возвращает aligned_alloc(alignment, size)
```

<a id="sym-1941806"></a>

## vma_aligned_alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3076 · function

```
void * vma_aligned_alloc(size_t alignment,size_t size)
```

AST · строки 3076–3080

```
3078 Вызывает VMA_ASSERT(0 && "Could not implement aligned_alloc automatically. Please enable C++17 or later in your compiler or provide custom implementation of macro VMA_SYSTEM_ALIGNED_MALLOC (and VMA_SYSTEM_ALIGNED_FREE if needed) using the API of your system.")
3079 Возвращает VMA_NULL
```

<a id="sym-1941807"></a>

## vma_aligned_free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3084 · function

```
void vma_aligned_free(void * ptr)
```

Передаёт управление _aligned_free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 3084–3087

```
3086 Вызывает _aligned_free(ptr)
```

<a id="sym-1941808"></a>

## vma_aligned_free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3089 · function

```
void vma_aligned_free(void * VMA_NULLABLE ptr)
```

Передаёт управление free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 3089–3092

```
3091 Вызывает free(ptr)
```

<a id="sym-1941809"></a>

## VmaUint32ToStr

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3174 · function

```
void VmaUint32ToStr(char * VMA_NOT_NULL outStr,size_t strLen,uint32_t num)
```

Передаёт управление snprintf с аргументами outStr, strLen, "%" PRIu32, num. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 3174–3177

```
3176 Вызывает snprintf(outStr, strLen, "%" PRIu32, num)
```

<a id="sym-1941810"></a>

## VmaUint64ToStr

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3178 · function

```
void VmaUint64ToStr(char * VMA_NOT_NULL outStr,size_t strLen,uint64_t num)
```

Передаёт управление snprintf с аргументами outStr, strLen, "%" PRIu64, num. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 3178–3181

```
3180 Вызывает snprintf(outStr, strLen, "%" PRIu64, num)
```

<a id="sym-1941811"></a>

## VmaPtrToStr

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3182 · function

```
void VmaPtrToStr(char * VMA_NOT_NULL outStr,size_t strLen,const void * ptr)
```

Передаёт управление snprintf с аргументами outStr, strLen, "%p", ptr. Сам вызов записан как отдельная инструкция.

AST · строки 3182–3185

```
3184 Вызывает snprintf(outStr, strLen, "%p", ptr)
```

<a id="sym-1941812"></a>

## VmaMutex::VmaMutex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3193 · prototype

```
VmaMutex::VmaMutex()
```

Явное объявление · строки 3193–3193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1941813"></a>

## VmaMutex::Lock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3194 · function

```
void VmaMutex::Lock()
```

Передаёт управление m_Mutex.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3194–3194

```
3194 Вызывает m_Mutex.lock()
```

<a id="sym-1941814"></a>

## VmaMutex::Unlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3195 · function

```
void VmaMutex::Unlock()
```

Передаёт управление m_Mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3195–3195

```
3195 Вызывает m_Mutex.unlock()
```

<a id="sym-1941815"></a>

## VmaMutex::TryLock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3196 · function

```
bool VmaMutex::TryLock()
```

Возвращает результат m_Mutex.try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3196–3196

```
3196 Возвращает m_Mutex.try_lock()
```

<a id="sym-1941816"></a>

## VmaRWMutex::LockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3211 · function

```
void VmaRWMutex::LockRead()
```

Передаёт управление m_Mutex.lock_shared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3211–3211

```
3211 Вызывает m_Mutex.lock_shared()
```

<a id="sym-1941817"></a>

## VmaRWMutex::UnlockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3212 · function

```
void VmaRWMutex::UnlockRead()
```

Передаёт управление m_Mutex.unlock_shared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3212–3212

```
3212 Вызывает m_Mutex.unlock_shared()
```

<a id="sym-1941818"></a>

## VmaRWMutex::TryLockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3213 · function

```
bool VmaRWMutex::TryLockRead()
```

Возвращает результат m_Mutex.try_lock_shared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3213–3213

```
3213 Возвращает m_Mutex.try_lock_shared()
```

<a id="sym-1941819"></a>

## VmaRWMutex::LockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3214 · function

```
void VmaRWMutex::LockWrite()
```

Передаёт управление m_Mutex.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3214–3214

```
3214 Вызывает m_Mutex.lock()
```

<a id="sym-1941820"></a>

## VmaRWMutex::UnlockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3215 · function

```
void VmaRWMutex::UnlockWrite()
```

Передаёт управление m_Mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3215–3215

```
3215 Вызывает m_Mutex.unlock()
```

<a id="sym-1941821"></a>

## VmaRWMutex::TryLockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3216 · function

```
bool VmaRWMutex::TryLockWrite()
```

Возвращает результат m_Mutex.try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3216–3216

```
3216 Возвращает m_Mutex.try_lock()
```

<a id="sym-1941822"></a>

## VmaRWMutex::VmaRWMutex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3227 · function

```
VmaRWMutex::VmaRWMutex()
```

Передаёт управление InitializeSRWLock с аргументами &m_Lock. Сам вызов записан как отдельная инструкция.

AST · строки 3227–3227

```
3227 Вызывает InitializeSRWLock(&m_Lock)
```

<a id="sym-1941823"></a>

## VmaRWMutex::LockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3228 · function

```
void VmaRWMutex::LockRead()
```

Передаёт управление AcquireSRWLockShared с аргументами &m_Lock. Сам вызов записан как отдельная инструкция.

AST · строки 3228–3228

```
3228 Вызывает AcquireSRWLockShared(&m_Lock)
```

<a id="sym-1941824"></a>

## VmaRWMutex::UnlockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3229 · function

```
void VmaRWMutex::UnlockRead()
```

Передаёт управление ReleaseSRWLockShared с аргументами &m_Lock. Сам вызов записан как отдельная инструкция.

AST · строки 3229–3229

```
3229 Вызывает ReleaseSRWLockShared(&m_Lock)
```

<a id="sym-1941825"></a>

## VmaRWMutex::TryLockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3230 · function

```
bool VmaRWMutex::TryLockRead()
```

AST · строки 3230–3230

```
3230 Возвращает TryAcquireSRWLockShared(&m_Lock) != FALSE
```

<a id="sym-1941826"></a>

## VmaRWMutex::LockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3231 · function

```
void VmaRWMutex::LockWrite()
```

Передаёт управление AcquireSRWLockExclusive с аргументами &m_Lock. Сам вызов записан как отдельная инструкция.

AST · строки 3231–3231

```
3231 Вызывает AcquireSRWLockExclusive(&m_Lock)
```

<a id="sym-1941827"></a>

## VmaRWMutex::UnlockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3232 · function

```
void VmaRWMutex::UnlockWrite()
```

Передаёт управление ReleaseSRWLockExclusive с аргументами &m_Lock. Сам вызов записан как отдельная инструкция.

AST · строки 3232–3232

```
3232 Вызывает ReleaseSRWLockExclusive(&m_Lock)
```

<a id="sym-1941828"></a>

## VmaRWMutex::TryLockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3233 · function

```
bool VmaRWMutex::TryLockWrite()
```

AST · строки 3233–3233

```
3233 Возвращает TryAcquireSRWLockExclusive(&m_Lock) != FALSE
```

<a id="sym-1941829"></a>

## VmaRWMutex::LockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3243 · function

```
void VmaRWMutex::LockRead()
```

Передаёт управление m_Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3243–3243

```
3243 Вызывает m_Mutex.Lock()
```

<a id="sym-1941830"></a>

## VmaRWMutex::UnlockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3244 · function

```
void VmaRWMutex::UnlockRead()
```

Передаёт управление m_Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3244–3244

```
3244 Вызывает m_Mutex.Unlock()
```

<a id="sym-1941831"></a>

## VmaRWMutex::TryLockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3245 · function

```
bool VmaRWMutex::TryLockRead()
```

Возвращает результат m_Mutex.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3245–3245

```
3245 Возвращает m_Mutex.TryLock()
```

<a id="sym-1941832"></a>

## VmaRWMutex::LockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3246 · function

```
void VmaRWMutex::LockWrite()
```

Передаёт управление m_Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3246–3246

```
3246 Вызывает m_Mutex.Lock()
```

<a id="sym-1941833"></a>

## VmaRWMutex::UnlockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3247 · function

```
void VmaRWMutex::UnlockWrite()
```

Передаёт управление m_Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3247–3247

```
3247 Вызывает m_Mutex.Unlock()
```

<a id="sym-1941834"></a>

## VmaRWMutex::TryLockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3248 · function

```
bool VmaRWMutex::TryLockWrite()
```

Возвращает результат m_Mutex.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3248–3248

```
3248 Возвращает m_Mutex.TryLock()
```

<a id="sym-1941835"></a>

## VK_DEFINE_NON_DISPATCHABLE_HANDLE

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3452 · prototype

```
VK_DEFINE_NON_DISPATCHABLE_HANDLE(VmaAllocHandle)
```

[Одноимённые определения макроса](macros.md#macro-2019)

Комментарий исходника

```
Opaque handle used by allocation algorithms to identify single allocation in any conforming way.
```

<a id="sym-1941836"></a>

## VmaCountBitsSet

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3534 · function

```
uint32_t VmaCountBitsSet(uint32_t v)
```

AST · строки 3534–3546

```
3536 Ветка препроцессора — #if VMA_CPP20
3537   Возвращает std::popcount(v)
3538   Ветка препроцессора — #else
3539     Объявляет — uint32_t c = v - ((v >> 1) & 0x55555555);
3540     Записывает в c значение ((c >> 2) & 0x33333333) + (c & 0x33333333)
3541     Записывает в c значение ((c >> 4) + c) & 0x0F0F0F0F
3542     Записывает в c значение ((c >> 8) + c) & 0x00FF00FF
3543     Записывает в c значение ((c >> 16) + c) & 0x0000FFFF
3544     Возвращает c
```

<a id="sym-1941837"></a>

## VmaBitScanLSB

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3548 · function

```
uint8_t VmaBitScanLSB(uint64_t mask)
```

AST · строки 3548–3572

```
3550 Ветка препроцессора — #if defined(_MSC_VER) && defined(_WIN64)
3551   Объявляет — unsigned long pos;
3552   Если (_BitScanForward64(&pos, mask))
3553     Возвращает static_cast<uint8_t>(pos)
3554   Возвращает UINT8_MAX
3555   Ветка препроцессора — #elif VMA_CPP20
3556     Если (mask != 0)
3557       Возвращает static_cast<uint8_t>(std::countr_zero(mask))
3558     Возвращает UINT8_MAX
3559     Ветка препроцессора — #elif defined __GNUC__ || defined __clang__
3560       Возвращает static_cast<uint8_t>(__builtin_ffsll(mask)) - 1U
3561       Ветка препроцессора — #else
3562         Объявляет — uint8_t pos = 0;
3563         Объявляет — uint64_t bit = 1;
3564         Тело цикла — do
3566           Если (mask & bit)
3567             Возвращает pos
3568           Обновляет bit операцией <<= с 1
3564         Условие продолжения — (pos++ < 63)
3570         Возвращает UINT8_MAX
```

<a id="sym-1941838"></a>

## VmaBitScanLSB

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3574 · function

```
uint8_t VmaBitScanLSB(uint32_t mask)
```

AST · строки 3574–3598

```
3576 Ветка препроцессора — #ifdef _MSC_VER
3577   Объявляет — unsigned long pos;
3578   Если (_BitScanForward(&pos, mask))
3579     Возвращает static_cast<uint8_t>(pos)
3580   Возвращает UINT8_MAX
3581   Ветка препроцессора — #elif VMA_CPP20
3582     Если (mask != 0)
3583       Возвращает static_cast<uint8_t>(std::countr_zero(mask))
3584     Возвращает UINT8_MAX
3585     Ветка препроцессора — #elif defined __GNUC__ || defined __clang__
3586       Возвращает static_cast<uint8_t>(__builtin_ffs(mask)) - 1U
3587       Ветка препроцессора — #else
3588         Объявляет — uint8_t pos = 0;
3589         Объявляет — uint32_t bit = 1;
3590         Тело цикла — do
3592           Если (mask & bit)
3593             Возвращает pos
3594           Обновляет bit операцией <<= с 1
3590         Условие продолжения — (pos++ < 31)
3596         Возвращает UINT8_MAX
```

<a id="sym-1941839"></a>

## VmaBitScanMSB

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3600 · function

```
uint8_t VmaBitScanMSB(uint64_t mask)
```

AST · строки 3600–3623

```
3602 Ветка препроцессора — #if defined(_MSC_VER) && defined(_WIN64)
3603   Объявляет — unsigned long pos;
3604   Если (_BitScanReverse64(&pos, mask))
3605     Возвращает static_cast<uint8_t>(pos)
3606   Ветка препроцессора — #elif VMA_CPP20
3607     Если (mask != 0)
3608       Возвращает 63 - static_cast<uint8_t>(std::countl_zero(mask))
3609     Ветка препроцессора — #elif defined __GNUC__ || defined __clang__
3610       Если (mask != 0)
3611         Возвращает 63 - static_cast<uint8_t>(__builtin_clzll(mask))
3612       Ветка препроцессора — #else
3613         Объявляет — uint8_t pos = 63;
3614         Объявляет — uint64_t bit = 1ULL << 63;
3615         Тело цикла — do
3617           Если (mask & bit)
3618             Возвращает pos
3619           Обновляет bit операцией >>= с 1
3615         Условие продолжения — (pos-- > 0)
3622 Возвращает UINT8_MAX
```

<a id="sym-1941840"></a>

## VmaBitScanMSB

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3625 · function

```
uint8_t VmaBitScanMSB(uint32_t mask)
```

AST · строки 3625–3648

```
3627 Ветка препроцессора — #ifdef _MSC_VER
3628   Объявляет — unsigned long pos;
3629   Если (_BitScanReverse(&pos, mask))
3630     Возвращает static_cast<uint8_t>(pos)
3631   Ветка препроцессора — #elif VMA_CPP20
3632     Если (mask != 0)
3633       Возвращает 31 - static_cast<uint8_t>(std::countl_zero(mask))
3634     Ветка препроцессора — #elif defined __GNUC__ || defined __clang__
3635       Если (mask != 0)
3636         Возвращает 31 - static_cast<uint8_t>(__builtin_clz(mask))
3637       Ветка препроцессора — #else
3638         Объявляет — uint8_t pos = 31;
3639         Объявляет — uint32_t bit = 1UL << 31;
3640         Тело цикла — do
3642           Если (mask & bit)
3643             Возвращает pos
3644           Обновляет bit операцией >>= с 1
3640         Условие продолжения — (pos-- > 0)
3647 Возвращает UINT8_MAX
```

<a id="sym-1941841"></a>

## VmaIsPow2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3656 · function

```
bool VmaIsPow2(T x)
```

AST · строки 3656–3659

```
3658 Возвращает (x & (x - 1)) == 0
```

<a id="sym-1941842"></a>

## VmaAlignUp

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3664 · function

```
T VmaAlignUp(T val,T alignment)
```

AST · строки 3664–3668

```
3666 Вызывает VMA_HEAVY_ASSERT(VmaIsPow2(alignment))
3667 Возвращает (val + alignment - 1) & ~(alignment - 1)
```

<a id="sym-1941843"></a>

## VmaAlignDown

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3673 · function

```
T VmaAlignDown(T val,T alignment)
```

AST · строки 3673–3677

```
3675 Вызывает VMA_HEAVY_ASSERT(VmaIsPow2(alignment))
3676 Возвращает val & ~(alignment - 1)
```

<a id="sym-1941844"></a>

## VmaRoundDiv

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3681 · function

```
T VmaRoundDiv(T x,T y)
```

AST · строки 3681–3684

```
3683 Возвращает (x + (y / (T)2)) / y
```

<a id="sym-1941845"></a>

## VmaDivideRoundingUp

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3688 · function

```
T VmaDivideRoundingUp(T x,T y)
```

AST · строки 3688–3691

```
3690 Возвращает (x + y - (T)1) / y
```

<a id="sym-1941846"></a>

## VmaNextPow2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3694 · function

```
uint32_t VmaNextPow2(uint32_t v)
```

AST · строки 3694–3704

```
3696 Операция — v--
3697 Обновляет v операцией |= с v >> 1
3698 Обновляет v операцией |= с v >> 2
3699 Обновляет v операцией |= с v >> 4
3700 Обновляет v операцией |= с v >> 8
3701 Обновляет v операцией |= с v >> 16
3702 Операция — v++
3703 Возвращает v
```

<a id="sym-1941847"></a>

## VmaNextPow2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3706 · function

```
uint64_t VmaNextPow2(uint64_t v)
```

AST · строки 3706–3717

```
3708 Операция — v--
3709 Обновляет v операцией |= с v >> 1
3710 Обновляет v операцией |= с v >> 2
3711 Обновляет v операцией |= с v >> 4
3712 Обновляет v операцией |= с v >> 8
3713 Обновляет v операцией |= с v >> 16
3714 Обновляет v операцией |= с v >> 32
3715 Операция — v++
3716 Возвращает v
```

<a id="sym-1941848"></a>

## VmaPrevPow2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3720 · function

```
uint32_t VmaPrevPow2(uint32_t v)
```

AST · строки 3720–3729

```
3722 Обновляет v операцией |= с v >> 1
3723 Обновляет v операцией |= с v >> 2
3724 Обновляет v операцией |= с v >> 4
3725 Обновляет v операцией |= с v >> 8
3726 Обновляет v операцией |= с v >> 16
3727 Записывает в v значение v ^ (v >> 1)
3728 Возвращает v
```

<a id="sym-1941849"></a>

## VmaPrevPow2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3731 · function

```
uint64_t VmaPrevPow2(uint64_t v)
```

AST · строки 3731–3741

```
3733 Обновляет v операцией |= с v >> 1
3734 Обновляет v операцией |= с v >> 2
3735 Обновляет v операцией |= с v >> 4
3736 Обновляет v операцией |= с v >> 8
3737 Обновляет v операцией |= с v >> 16
3738 Обновляет v операцией |= с v >> 32
3739 Записывает в v значение v ^ (v >> 1)
3740 Возвращает v
```

<a id="sym-1941850"></a>

## VmaStrIsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3743 · function

```
bool VmaStrIsEmpty(const char * pStr)
```

AST · строки 3743–3746

```
3745 Возвращает pStr == VMA_NULL || *pStr == '\0'
```

<a id="sym-1941851"></a>

## VmaBlocksOnSamePage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3755 · function

```
bool VmaBlocksOnSamePage(VkDeviceSize resourceAOffset,VkDeviceSize resourceASize,VkDeviceSize resourceBOffset,VkDeviceSize pageSize)
```

AST · строки 3755–3767

```
3761 Вызывает VMA_ASSERT(resourceAOffset + resourceASize <= resourceBOffset && resourceASize > 0 && pageSize > 0)
3762 Объявляет — VkDeviceSize resourceAEnd = resourceAOffset + resourceASize - 1;
3763 Объявляет — VkDeviceSize resourceAEndPage = resourceAEnd & ~(pageSize - 1);
3764 Объявляет — VkDeviceSize resourceBStart = resourceBOffset;
3765 Объявляет — VkDeviceSize resourceBStartPage = resourceBStart & ~(pageSize - 1);
3766 Возвращает resourceAEndPage == resourceBStartPage
```

<a id="sym-1941852"></a>

## VmaIsBufferImageGranularityConflict

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3775 · function

```
bool VmaIsBufferImageGranularityConflict(VmaSuballocationType suballocType1,VmaSuballocationType suballocType2)
```

AST · строки 3775–3808

```
3779 Если (suballocType1 > suballocType2)
3781   Вызывает std::swap(suballocType1, suballocType2)
3784 Выбор ветви — switch (suballocType1)
3786   Ветка VMA_SUBALLOCATION_TYPE_FREE
3787     Возвращает false
3788   Ветка VMA_SUBALLOCATION_TYPE_UNKNOWN
3789     Возвращает true
3790   Ветка VMA_SUBALLOCATION_TYPE_BUFFER
3791     Возвращает suballocType2 == VMA_SUBALLOCATION_TYPE_IMAGE_UNKNOWN || suballocType2 == VMA_SUBALLOCATION_TYPE_IMAGE_OPTIMAL
3794   Ветка VMA_SUBALLOCATION_TYPE_IMAGE_UNKNOWN
3795     Возвращает suballocType2 == VMA_SUBALLOCATION_TYPE_IMAGE_UNKNOWN || suballocType2 == VMA_SUBALLOCATION_TYPE_IMAGE_LINEAR || suballocType2 == VMA_SUBALLOCATION_TYPE_IMAGE_OPTIMAL
3799   Ветка VMA_SUBALLOCATION_TYPE_IMAGE_LINEAR
3800     Возвращает suballocType2 == VMA_SUBALLOCATION_TYPE_IMAGE_OPTIMAL
3802   Ветка VMA_SUBALLOCATION_TYPE_IMAGE_OPTIMAL
3803     Возвращает false
3804   Ветка default
3805     Вызывает VMA_ASSERT(0)
3806     Возвращает true
```

<a id="sym-1941853"></a>

## VmaWriteMagicValue

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3810 · function

```
void VmaWriteMagicValue(void * pData,VkDeviceSize offset)
```

AST · строки 3810–3822

```
3812 Ветка препроцессора — #if VMA_DEBUG_MARGIN > 0 && VMA_DEBUG_DETECT_CORRUPTION
3813   Объявляет — uint32_t* pDst = (uint32_t*)((char*)pData + offset);
3814   Объявляет — const size_t numberCount = VMA_DEBUG_MARGIN / sizeof(uint32_t);
3815   Цикл — for (size_t i = 0; i < numberCount; ++i, ++pDst)
3817     Записывает в *pDst значение VMA_CORRUPTION_DETECTION_MAGIC_VALUE
3819   Ветка препроцессора — #else
```

<a id="sym-1941854"></a>

## VmaValidateMagicValue

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3824 · function

```
bool VmaValidateMagicValue(const void * pData,VkDeviceSize offset)
```

AST · строки 3824–3838

```
3826 Ветка препроцессора — #if VMA_DEBUG_MARGIN > 0 && VMA_DEBUG_DETECT_CORRUPTION
3827   Объявляет — const uint32_t* pSrc = (const uint32_t*)((const char*)pData + offset);
3828   Объявляет — const size_t numberCount = VMA_DEBUG_MARGIN / sizeof(uint32_t);
3829   Цикл — for (size_t i = 0; i < numberCount; ++i, ++pSrc)
3831     Если (*pSrc != VMA_CORRUPTION_DETECTION_MAGIC_VALUE)
3833       Возвращает false
3837 Возвращает true
```

<a id="sym-1941855"></a>

## VmaFillGpuDefragmentationBufferCreateInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3844 · function

```
void VmaFillGpuDefragmentationBufferCreateInfo(VkBufferCreateInfo & outBufCreateInfo)
```

AST · строки 3844–3850

```
3846 Вызывает memset(&outBufCreateInfo, 0, sizeof(outBufCreateInfo))
3847 Записывает в outBufCreateInfo.sType значение VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO
3848 Записывает в outBufCreateInfo.usage значение VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT
3849 Записывает в outBufCreateInfo.size значение (VkDeviceSize)VMA_DEFAULT_LARGE_HEAP_BLOCK_SIZE
```

<a id="sym-1941856"></a>

## VmaBinaryFindFirstNotLess

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3863 · function

```
IterT VmaBinaryFindFirstNotLess(IterT beg,IterT end,const KeyT & key,const CmpLess & cmp)
```

AST · строки 3863–3880

```
3865 Объявляет — size_t down = 0;
3866 Объявляет — size_t up = size_t(end - beg);
3867 Цикл с условием — while (down < up)
3869   Объявляет — const size_t mid = down + (up - down) / 2;
3870   Если (cmp(*(beg + mid), key))
3872     Записывает в down значение mid + 1
3874   Иначе
3876     Записывает в up значение mid
3879 Возвращает beg + down
```

<a id="sym-1941857"></a>

## VmaBinaryFindSorted

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3883 · function

```
IterT VmaBinaryFindSorted(const IterT & beg,const IterT & end,const KeyT & value,const CmpLess & cmp)
```

AST · строки 3883–3893

```
3885 Объявляет — IterT it = VmaBinaryFindFirstNotLess<CmpLess, IterT, KeyT>( beg, end, value, cmp);
3887 Если (it == end || (!cmp(*it, value) && !cmp(value, *it)))
3890   Возвращает it
3892 Возвращает end
```

<a id="sym-1941858"></a>

## VmaValidatePointerArray

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3901 · function

```
bool VmaValidatePointerArray(uint32_t count,const T * arr)
```

AST · строки 3901–3919

```
3903 Цикл — for (uint32_t i = 0; i < count; ++i)
3905   Объявляет — const T iPtr = arr[i];
3906   Если (iPtr == VMA_NULL)
3908     Возвращает false
3910   Цикл — for (uint32_t j = i + 1; j < count; ++j)
3912     Если (iPtr == arr[j])
3914       Возвращает false
3918 Возвращает true
```

<a id="sym-1941859"></a>

## VmaPnextChainPushFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3922 · function

```
void VmaPnextChainPushFront(MainT * mainStruct,NewT * newStruct)
```

AST · строки 3922–3926

```
3924 Записывает в newStruct->pNext значение mainStruct->pNext
3925 Записывает в mainStruct->pNext значение newStruct
```

<a id="sym-1941860"></a>

## VmaPnextChainFind

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3930 · function

```
const FindT * VmaPnextChainFind(const MainT * mainStruct,VkStructureType sType)
```

AST · строки 3930–3941

```
3932 Цикл — for(const VkBaseInStructure* s = (const VkBaseInStructure*)mainStruct->pNext; s != VMA_NULL; s = s->pNext)
3935   Если (s->sType == sType)
3937     Возвращает (const FindT*)s
3940 Возвращает VMA_NULL
```

<a id="sym-1941861"></a>

## VmaBufferImageUsage::VmaBufferImageUsage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3956 · function

```
VmaBufferImageUsage::VmaBufferImageUsage()
```

AST · строки 3956–3956

```
3956 Записывает в *this значение UNKNOWN
```

<a id="sym-1941862"></a>

## VmaBufferImageUsage::VmaBufferImageUsage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3957 · function

```
VmaBufferImageUsage::VmaBufferImageUsage(BaseType usage)
```

AST · строки 3957–3957

```
3957 Инициализирует — : Value(usage)
3957 Пустое тело функции.
```

<a id="sym-1941863"></a>

## VmaBufferImageUsage::VmaBufferImageUsage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3958 · prototype

```
VmaBufferImageUsage::VmaBufferImageUsage(const VkBufferCreateInfo & createInfo,bool useKhrMaintenance5)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941869)

<a id="sym-1941864"></a>

## VmaBufferImageUsage::VmaBufferImageUsage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3959 · prototype

```
VmaBufferImageUsage::VmaBufferImageUsage(const VkImageCreateInfo & createInfo)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941870)

<a id="sym-1941865"></a>

## VmaBufferImageUsage::operator ==

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3961 · function

```
bool VmaBufferImageUsage::operator ==(const VmaBufferImageUsage & rhs) const
```

Результат определяет оператор == для левого операнда Value и правого операнда rhs.Value.

AST · строки 3961–3961

```
3961 Возвращает Value == rhs.Value
```

<a id="sym-1941866"></a>

## VmaBufferImageUsage::operator !=

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3962 · function

```
bool VmaBufferImageUsage::operator !=(const VmaBufferImageUsage & rhs) const
```

Результат определяет оператор != для левого операнда Value и правого операнда rhs.Value.

AST · строки 3962–3962

```
3962 Возвращает Value != rhs.Value
```

<a id="sym-1941867"></a>

## VmaBufferImageUsage::Contains

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3964 · function

```
bool VmaBufferImageUsage::Contains(BaseType flag) const
```

AST · строки 3964–3964

```
3964 Возвращает (Value & flag) != 0
```

<a id="sym-1941868"></a>

## VmaBufferImageUsage::ContainsDeviceAccess

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3965 · function

```
bool VmaBufferImageUsage::ContainsDeviceAccess() const
```

AST · строки 3965–3969

```
3968 Возвращает (Value & ~BaseType(VK_BUFFER_USAGE_TRANSFER_DST_BIT | VK_BUFFER_USAGE_TRANSFER_SRC_BIT)) != 0
```

<a id="sym-1941869"></a>

## VmaBufferImageUsage::VmaBufferImageUsage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3974 · function

```
VmaBufferImageUsage::VmaBufferImageUsage(const VkBufferCreateInfo & createInfo,bool useKhrMaintenance5)
```

AST · строки 3974–3994

```
3977 Ветка препроцессора — #if VMA_KHR_MAINTENANCE5
3978   Если (useKhrMaintenance5)
3983     Объявляет — const VkBufferUsageFlags2CreateInfoKHR* const usageFlags2 = VmaPnextChainFind<VkBufferUsageFlags2CreateInfoKHR>(&createInfo, VK_STRUCTURE_TYPE_BUFFER_USAGE_FLAGS_2_CREATE_INFO_KHR);
3985     Если (usageFlags2 != VMA_NULL)
3987       Записывает в this->Value значение usageFlags2->usage
3988       Завершает вызов без значения
3993 Записывает в this->Value значение (BaseType)createInfo.usage
```

<a id="sym-1941870"></a>

## VmaBufferImageUsage::VmaBufferImageUsage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 3996 · function

```
VmaBufferImageUsage::VmaBufferImageUsage(const VkImageCreateInfo & createInfo)
```

AST · строки 3996–4001

```
3997 Инициализирует — : Value((BaseType)createInfo.usage)
3998 Пустое тело функции.
```

<a id="sym-1941871"></a>

## FindMemoryPreferences

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4005 · function

```
bool FindMemoryPreferences(bool isIntegratedGPU,const VmaAllocationCreateInfo & allocCreateInfo,VmaBufferImageUsage bufImgUsage,VkMemoryPropertyFlags & outRequiredFlags,VkMemoryPropertyFlags & outPreferredFlags,VkMemoryPropertyFlags & outNotPreferredFlags)
```

AST · строки 4005–4152

```
4013 Записывает в outRequiredFlags значение allocCreateInfo.requiredFlags
4014 Записывает в outPreferredFlags значение allocCreateInfo.preferredFlags
4015 Записывает в outNotPreferredFlags значение 0
4017 Выбор ветви — switch(allocCreateInfo.usage)
4019   Ветка VMA_MEMORY_USAGE_UNKNOWN
4020     Выходит из ближайшего цикла или switch — break;
4021   Ветка VMA_MEMORY_USAGE_GPU_ONLY
4022     Если (!isIntegratedGPU || (outPreferredFlags & VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) == 0)
4024       Обновляет outPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4026     Выходит из ближайшего цикла или switch — break;
4027   Ветка VMA_MEMORY_USAGE_CPU_ONLY
4028     Обновляет outRequiredFlags операцией |= с VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
4029     Выходит из ближайшего цикла или switch — break;
4030   Ветка VMA_MEMORY_USAGE_CPU_TO_GPU
4031     Обновляет outRequiredFlags операцией |= с VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
4032     Если (!isIntegratedGPU || (outPreferredFlags & VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) == 0)
4034       Обновляет outPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4036     Выходит из ближайшего цикла или switch — break;
4037   Ветка VMA_MEMORY_USAGE_GPU_TO_CPU
4038     Обновляет outRequiredFlags операцией |= с VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
4039     Обновляет outPreferredFlags операцией |= с VK_MEMORY_PROPERTY_HOST_CACHED_BIT
4040     Выходит из ближайшего цикла или switch — break;
4041   Ветка VMA_MEMORY_USAGE_CPU_COPY
4042     Обновляет outNotPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4043     Выходит из ближайшего цикла или switch — break;
4044   Ветка VMA_MEMORY_USAGE_GPU_LAZILY_ALLOCATED
4045     Обновляет outRequiredFlags операцией |= с VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT
4046     Выходит из ближайшего цикла или switch — break;
4047   Ветка VMA_MEMORY_USAGE_AUTO
4048   Ветка VMA_MEMORY_USAGE_AUTO_PREFER_DEVICE
4049   Ветка VMA_MEMORY_USAGE_AUTO_PREFER_HOST
4051     Если (bufImgUsage == VmaBufferImageUsage::UNKNOWN)
4053       Вызывает VMA_ASSERT(0 && "VMA_MEMORY_USAGE_AUTO* values can only be used with functions like vmaCreateBuffer, vmaCreateImage so that the details of the created resource are known." " Maybe you use VkBufferUsageFlags2CreateInfoKHR but forgot to use VMA_ALLOCATOR_CREATE_KHR_MAINTENANCE5_BIT?" )
4055       Возвращает false
4058     Объявляет — const bool deviceAccess = bufImgUsage.ContainsDeviceAccess();
4059     Объявляет — const bool hostAccessSequentialWrite = (allocCreateInfo.flags & VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT) != 0;
4060     Объявляет — const bool hostAccessRandom = (allocCreateInfo.flags & VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT) != 0;
4061     Объявляет — const bool hostAccessAllowTransferInstead = (allocCreateInfo.flags & VMA_ALLOCATION_CREATE_HOST_ACCESS_ALLOW_TRANSFER_INSTEAD_BIT) != 0;
4062     Объявляет — const bool preferDevice = allocCreateInfo.usage == VMA_MEMORY_USAGE_AUTO_PREFER_DEVICE;
4063     Объявляет — const bool preferHost = allocCreateInfo.usage == VMA_MEMORY_USAGE_AUTO_PREFER_HOST;
4066     Если (hostAccessRandom)
4069       Обновляет outPreferredFlags операцией |= с VK_MEMORY_PROPERTY_HOST_CACHED_BIT
4071       Если (!isIntegratedGPU && deviceAccess && hostAccessAllowTransferInstead && !preferHost)
4077         Обновляет outPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4079       Иначе
4082         Обновляет outRequiredFlags операцией |= с VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
4086     Иначе
4086       Если (hostAccessSequentialWrite)
4089         Обновляет outNotPreferredFlags операцией |= с VK_MEMORY_PROPERTY_HOST_CACHED_BIT
4091         Если (!isIntegratedGPU && deviceAccess && hostAccessAllowTransferInstead && !preferHost)
4093           Обновляет outPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT | VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
4095         Иначе
4097           Обновляет outRequiredFlags операцией |= с VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
4099           Если (deviceAccess)
4102             Если (preferHost)
4103               Обновляет outNotPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4104             Иначе
4105               Обновляет outPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4108           Иначе
4111             Если (preferDevice)
4112               Обновляет outPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4113             Иначе
4114               Обновляет outNotPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4119       Иначе
4133         Если (preferHost)
4134           Обновляет outNotPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4135         Иначе
4136           Обновляет outPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
4138     Выходит из ближайшего цикла или switch — break;
4140   Ветка default
4141     Вызывает VMA_ASSERT(0)
4145 Если (((allocCreateInfo.requiredFlags | allocCreateInfo.preferredFlags) & (VK_MEMORY_PROPERTY_DEVICE_COHERENT_BIT_AMD_COPY | VK_MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD_COPY)) == 0)
4148   Обновляет outNotPreferredFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD_COPY
4151 Возвращает true
```

<a id="sym-1941872"></a>

## VmaMalloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4157 · function

```
void * VmaMalloc(const VkAllocationCallbacks * pAllocationCallbacks,size_t size,size_t alignment)
```

AST · строки 4157–4175

```
4159 Объявляет — void* result = VMA_NULL;
4160 Если ((pAllocationCallbacks != VMA_NULL) && (pAllocationCallbacks->pfnAllocation != VMA_NULL))
4163   Записывает в result значение (*pAllocationCallbacks->pfnAllocation)( pAllocationCallbacks->pUserData, size, alignment, VK_SYSTEM_ALLOCATION_SCOPE_OBJECT)
4169 Иначе
4171   Записывает в result значение VMA_SYSTEM_ALIGNED_MALLOC(size, alignment)
4173 Вызывает VMA_ASSERT(result != VMA_NULL && "CPU memory allocation failed.")
4174 Возвращает result
```

<a id="sym-1941873"></a>

## VmaFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4177 · function

```
void VmaFree(const VkAllocationCallbacks * pAllocationCallbacks,void * ptr)
```

AST · строки 4177–4188

```
4179 Если ((pAllocationCallbacks != VMA_NULL) && (pAllocationCallbacks->pfnFree != VMA_NULL))
4182   Вызывает (*pAllocationCallbacks->pfnFree)(pAllocationCallbacks->pUserData, ptr)
4184 Иначе
4186   Вызывает VMA_SYSTEM_ALIGNED_FREE(ptr)
```

<a id="sym-1941874"></a>

## VmaAllocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4191 · function

```
T * VmaAllocate(const VkAllocationCallbacks * pAllocationCallbacks)
```

AST · строки 4191–4194

```
4193 Возвращает (T*)VmaMalloc(pAllocationCallbacks, sizeof(T), VMA_ALIGN_OF(T))
```

<a id="sym-1941875"></a>

## VmaAllocateArray

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4197 · function

```
T * VmaAllocateArray(const VkAllocationCallbacks * pAllocationCallbacks,size_t count)
```

AST · строки 4197–4200

```
4199 Возвращает (T*)VmaMalloc(pAllocationCallbacks, sizeof(T) * count, VMA_ALIGN_OF(T))
```

<a id="sym-1941876"></a>

## vma_delete

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4207 · function

```
void vma_delete(const VkAllocationCallbacks * pAllocationCallbacks,T * ptr)
```

AST · строки 4207–4211

```
4209 Вызывает ptr->~T()
4210 Вызывает VmaFree(pAllocationCallbacks, ptr)
```

<a id="sym-1941877"></a>

## vma_delete_array

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4214 · function

```
void vma_delete_array(const VkAllocationCallbacks * pAllocationCallbacks,T * ptr,size_t count)
```

AST · строки 4214–4224

```
4216 Если (ptr != VMA_NULL)
4218   Цикл — for (size_t i = count; i--; )
4220     Вызывает ptr[i].~T()
4222   Вызывает VmaFree(pAllocationCallbacks, ptr)
```

<a id="sym-1941878"></a>

## VmaCreateStringCopy

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4226 · function

```
char * VmaCreateStringCopy(const VkAllocationCallbacks * allocs,const char * srcStr)
```

AST с фрагментами · строки 4226–4236

```
4228 Если (srcStr != VMA_NULL)
4230   Объявляет — const size_t len = strlen(srcStr);
4231   Объявляет — char* const result = vma_new_array(allocs, char, len + 1);
4232   Вызывает memcpy(result, srcStr, len + 1)
4233   Возвращает result
4235 Возвращает VMA_NULL
```

<a id="sym-1941879"></a>

## VmaCreateStringCopy

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4239 · function

```
char * VmaCreateStringCopy(const VkAllocationCallbacks * allocs,const char * srcStr,size_t strLen)
```

AST с фрагментами · строки 4239–4249

```
4241 Если (srcStr != VMA_NULL)
4243   Объявляет — char* const result = vma_new_array(allocs, char, strLen + 1);
4244   Вызывает memcpy(result, srcStr, strLen)
4245   Записывает в result[strLen] значение '\0'
4246   Возвращает result
4248 Возвращает VMA_NULL
```

<a id="sym-1941880"></a>

## VmaFreeString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4252 · function

```
void VmaFreeString(const VkAllocationCallbacks * allocs,char * str)
```

AST · строки 4252–4259

```
4254 Если (str != VMA_NULL)
4256   Объявляет — const size_t len = strlen(str);
4257   Вызывает vma_delete_array(allocs, str, len + 1)
```

<a id="sym-1941881"></a>

## VmaVectorInsertSorted

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4262 · function

```
size_t VmaVectorInsertSorted(VectorT & vector,const typename VectorT::value_type & value)
```

AST · строки 4262–4271

```
4264 Объявляет — const size_t indexToInsert = VmaBinaryFindFirstNotLess( vector.data(), vector.data() + vector.size(), value, CmpLess()) - vector.data();
4269 Вызывает VmaVectorInsert(vector, indexToInsert, value)
4270 Возвращает indexToInsert
```

<a id="sym-1941882"></a>

## VmaVectorRemoveSorted

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4274 · function

```
bool VmaVectorRemoveSorted(VectorT & vector,const typename VectorT::value_type & value)
```

AST · строки 4274–4289

```
4276 Объявляет — CmpLess comparator;
4277 Объявляет — typename VectorT::iterator it = VmaBinaryFindFirstNotLess( vector.begin(), vector.end(), value, comparator);
4282 Если ((it != vector.end()) && !comparator(*it, value) && !comparator(value, *it))
4284   Объявляет — size_t indexToRemove = it - vector.begin();
4285   Вызывает VmaVectorRemove(vector, indexToRemove)
4286   Возвращает true
4288 Возвращает false
```

<a id="sym-1941883"></a>

## VmaClearStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4294 · function

```
void VmaClearStatistics(VmaStatistics & outStats)
```

AST · строки 4294–4300

```
4296 Записывает в outStats.blockCount значение 0
4297 Записывает в outStats.allocationCount значение 0
4298 Записывает в outStats.blockBytes значение 0
4299 Записывает в outStats.allocationBytes значение 0
```

<a id="sym-1941884"></a>

## VmaAddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4302 · function

```
void VmaAddStatistics(VmaStatistics & inoutStats,const VmaStatistics & src)
```

AST · строки 4302–4308

```
4304 Обновляет inoutStats.blockCount операцией += с src.blockCount
4305 Обновляет inoutStats.allocationCount операцией += с src.allocationCount
4306 Обновляет inoutStats.blockBytes операцией += с src.blockBytes
4307 Обновляет inoutStats.allocationBytes операцией += с src.allocationBytes
```

<a id="sym-1941885"></a>

## VmaClearDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4310 · function

```
void VmaClearDetailedStatistics(VmaDetailedStatistics & outStats)
```

AST · строки 4310–4318

```
4312 Вызывает VmaClearStatistics(outStats.statistics)
4313 Записывает в outStats.unusedRangeCount значение 0
4314 Записывает в outStats.allocationSizeMin значение VK_WHOLE_SIZE
4315 Записывает в outStats.allocationSizeMax значение 0
4316 Записывает в outStats.unusedRangeSizeMin значение VK_WHOLE_SIZE
4317 Записывает в outStats.unusedRangeSizeMax значение 0
```

<a id="sym-1941886"></a>

## VmaAddDetailedStatisticsAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4320 · function

```
void VmaAddDetailedStatisticsAllocation(VmaDetailedStatistics & inoutStats,VkDeviceSize size)
```

AST · строки 4320–4326

```
4322 Операция — inoutStats.statistics.allocationCount++
4323 Обновляет inoutStats.statistics.allocationBytes операцией += с size
4324 Записывает в inoutStats.allocationSizeMin значение VMA_MIN(inoutStats.allocationSizeMin, size)
4325 Записывает в inoutStats.allocationSizeMax значение VMA_MAX(inoutStats.allocationSizeMax, size)
```

<a id="sym-1941887"></a>

## VmaAddDetailedStatisticsUnusedRange

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4328 · function

```
void VmaAddDetailedStatisticsUnusedRange(VmaDetailedStatistics & inoutStats,VkDeviceSize size)
```

AST · строки 4328–4333

```
4330 Операция — inoutStats.unusedRangeCount++
4331 Записывает в inoutStats.unusedRangeSizeMin значение VMA_MIN(inoutStats.unusedRangeSizeMin, size)
4332 Записывает в inoutStats.unusedRangeSizeMax значение VMA_MAX(inoutStats.unusedRangeSizeMax, size)
```

<a id="sym-1941888"></a>

## VmaAddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4335 · function

```
void VmaAddDetailedStatistics(VmaDetailedStatistics & inoutStats,const VmaDetailedStatistics & src)
```

AST · строки 4335–4343

```
4337 Вызывает VmaAddStatistics(inoutStats.statistics, src.statistics)
4338 Обновляет inoutStats.unusedRangeCount операцией += с src.unusedRangeCount
4339 Записывает в inoutStats.allocationSizeMin значение VMA_MIN(inoutStats.allocationSizeMin, src.allocationSizeMin)
4340 Записывает в inoutStats.allocationSizeMax значение VMA_MAX(inoutStats.allocationSizeMax, src.allocationSizeMax)
4341 Записывает в inoutStats.unusedRangeSizeMin значение VMA_MIN(inoutStats.unusedRangeSizeMin, src.unusedRangeSizeMin)
4342 Записывает в inoutStats.unusedRangeSizeMax значение VMA_MAX(inoutStats.unusedRangeSizeMax, src.unusedRangeSizeMax)
```

<a id="sym-1941889"></a>

## VmaMutexLock::VmaMutexLock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4353 · function

```
VmaMutexLock::VmaMutexLock(VMA_MUTEX & mutex,bool useMutex=true)
```

AST · строки 4353–4357

```
4353 Инициализирует — : m_pMutex(useMutex ? &mutex : VMA_NULL)
4356 Если (m_pMutex)
4356   Вызывает m_pMutex->Lock()
```

<a id="sym-1941890"></a>

## VmaMutexLock::~VmaMutexLock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4358 · function

```
VmaMutexLock::~VmaMutexLock()
```

AST · строки 4358–4358

```
4358 Если (m_pMutex)
4358   Вызывает m_pMutex->Unlock()
```

<a id="sym-1941891"></a>

## VmaMutexLockRead::VmaMutexLockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4369 · function

```
VmaMutexLockRead::VmaMutexLockRead(VMA_RW_MUTEX & mutex,bool useMutex)
```

AST · строки 4369–4373

```
4369 Инициализирует — : m_pMutex(useMutex ? &mutex : VMA_NULL)
4372 Если (m_pMutex)
4372   Вызывает m_pMutex->LockRead()
```

<a id="sym-1941892"></a>

## VmaMutexLockRead::~VmaMutexLockRead

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4374 · function

```
VmaMutexLockRead::~VmaMutexLockRead()
```

AST · строки 4374–4374

```
4374 Если (m_pMutex)
4374   Вызывает m_pMutex->UnlockRead()
```

<a id="sym-1941893"></a>

## VmaMutexLockWrite::VmaMutexLockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4385 · function

```
VmaMutexLockWrite::VmaMutexLockWrite(VMA_RW_MUTEX & mutex,bool useMutex)
```

AST · строки 4385–4389

```
4386 Инициализирует — : m_pMutex(useMutex ? &mutex : VMA_NULL)
4388 Если (m_pMutex)
4388   Вызывает m_pMutex->LockWrite()
```

<a id="sym-1941894"></a>

## VmaMutexLockWrite::~VmaMutexLockWrite

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4390 · function

```
VmaMutexLockWrite::~VmaMutexLockWrite()
```

AST · строки 4390–4390

```
4390 Если (m_pMutex)
4390   Вызывает m_pMutex->UnlockWrite()
```

<a id="sym-1941895"></a>

## AtomicTransactionalIncrement::~AtomicTransactionalIncrement

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4412 · function

```
AtomicTransactionalIncrement::~AtomicTransactionalIncrement()
```

AST · строки 4412–4416

```
4414 Если (m_Atomic)
4415   Операция — --(*m_Atomic)
```

<a id="sym-1941896"></a>

## AtomicTransactionalIncrement::Commit

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4418 · function

```
void AtomicTransactionalIncrement::Commit()
```

Выполняет присваивание m_Atomic из VMA_NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4418–4418

```
4418 Записывает в m_Atomic значение VMA_NULL
```

<a id="sym-1941897"></a>

## AtomicTransactionalIncrement::Increment

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4419 · function

```
T AtomicTransactionalIncrement::Increment(AtomicT * atomic)
```

AST · строки 4419–4423

```
4421 Записывает в m_Atomic значение atomic
4422 Возвращает m_Atomic->fetch_add(1)
```

<a id="sym-1941898"></a>

## VmaStlAllocator::VmaStlAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4438 · function

```
VmaStlAllocator::VmaStlAllocator(const VkAllocationCallbacks * pCallbacks)
```

AST · строки 4438–4438

```
4438 Инициализирует — : m_pCallbacks(pCallbacks)
4438 Пустое тело функции.
```

<a id="sym-1941899"></a>

## VmaStlAllocator::VmaStlAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4440 · function

```
VmaStlAllocator::VmaStlAllocator(const VmaStlAllocator<U> & src)
```

AST · строки 4440–4440

```
4440 Инициализирует — : m_pCallbacks(src.m_pCallbacks)
4440 Пустое тело функции.
```

<a id="sym-1941900"></a>

## VmaStlAllocator::VmaStlAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4441 · prototype

```
VmaStlAllocator::VmaStlAllocator(const VmaStlAllocator &)
```

Явное объявление · строки 4441–4441

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1941901"></a>

## VmaStlAllocator::operator =

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4442 · prototype

```
VmaStlAllocator & VmaStlAllocator::operator =(const VmaStlAllocator &)
```

Явное объявление · строки 4442–4442

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1941902"></a>

## VmaStlAllocator::allocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4444 · function

```
T * VmaStlAllocator::allocate(size_t n)
```

AST · строки 4444–4444

```
4444 Возвращает VmaAllocateArray<T>(m_pCallbacks, n)
```

<a id="sym-1941903"></a>

## VmaStlAllocator::deallocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4445 · function

```
void VmaStlAllocator::deallocate(T * p,size_t n)
```

Передаёт управление VmaFree с аргументами m_pCallbacks, p. Сам вызов записан как отдельная инструкция.

AST · строки 4445–4445

```
4445 Вызывает VmaFree(m_pCallbacks, p)
```

<a id="sym-1941904"></a>

## VmaStlAllocator::operator ==

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4448 · function

```
bool VmaStlAllocator::operator ==(const VmaStlAllocator<U> & rhs) const
```

Результат определяет оператор == для левого операнда m_pCallbacks и правого операнда rhs.m_pCallbacks.

AST · строки 4448–4451

```
4450 Возвращает m_pCallbacks == rhs.m_pCallbacks
```

<a id="sym-1941905"></a>

## VmaStlAllocator::operator !=

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4453 · function

```
bool VmaStlAllocator::operator !=(const VmaStlAllocator<U> & rhs) const
```

Результат определяет оператор != для левого операнда m_pCallbacks и правого операнда rhs.m_pCallbacks.

AST · строки 4453–4456

```
4455 Возвращает m_pCallbacks != rhs.m_pCallbacks
```

<a id="sym-1941906"></a>

## VmaVector::VmaVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4472 · prototype

```
VmaVector::VmaVector(const AllocatorT & allocator)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941938)

<a id="sym-1941907"></a>

## VmaVector::VmaVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4473 · prototype

```
VmaVector::VmaVector(size_t count,const AllocatorT & allocator)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941939)

<a id="sym-1941908"></a>

## VmaVector::VmaVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4476 · function

```
VmaVector::VmaVector(size_t count,const T & value,const AllocatorT & allocator)
```

AST · строки 4476–4476

```
4476 Инициализирует — : VmaVector(count, allocator)
4476 Пустое тело функции.
```

<a id="sym-1941909"></a>

## VmaVector::VmaVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4477 · prototype

```
VmaVector::VmaVector(const VmaVector<T,AllocatorT> & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941910"></a>

## VmaVector::operator =

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4478 · prototype

```
VmaVector & VmaVector::operator =(const VmaVector & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1941911"></a>

## VmaVector::~VmaVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4479 · function

```
VmaVector::~VmaVector()
```

Передаёт управление VmaFree с аргументами m_Allocator.m_pCallbacks, m_pArray. Сам вызов записан как отдельная инструкция.

AST · строки 4479–4479

```
4479 Вызывает VmaFree(m_Allocator.m_pCallbacks, m_pArray)
```

<a id="sym-1941912"></a>

## VmaVector::empty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4481 · function

```
bool VmaVector::empty() const
```

Результат определяет оператор == для левого операнда m_Count и правого операнда 0.

AST · строки 4481–4481

```
4481 Возвращает m_Count == 0
```

<a id="sym-1941913"></a>

## VmaVector::size

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4482 · function

```
size_t VmaVector::size() const
```

AST · строки 4482–4482

```
4482 Возвращает m_Count
```

<a id="sym-1941914"></a>

## VmaVector::data

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4483 · function

```
T * VmaVector::data()
```

AST · строки 4483–4483

```
4483 Возвращает m_pArray
```

<a id="sym-1941915"></a>

## VmaVector::front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4484 · function

```
T & VmaVector::front()
```

Границы Ctags · строки 4484–4484

```
4484 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4484 Возвращает m_pArray[0]
```

<a id="sym-1941916"></a>

## VmaVector::back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4485 · function

```
T & VmaVector::back()
```

Границы Ctags · строки 4485–4485

```
4485 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4485 Возвращает m_pArray[m_Count - 1]
```

<a id="sym-1941917"></a>

## VmaVector::data

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4486 · function

```
const T * VmaVector::data() const
```

AST · строки 4486–4486

```
4486 Возвращает m_pArray
```

<a id="sym-1941918"></a>

## VmaVector::front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4487 · function

```
const T & VmaVector::front() const
```

Границы Ctags · строки 4487–4487

```
4487 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4487 Возвращает m_pArray[0]
```

<a id="sym-1941919"></a>

## VmaVector::back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4488 · function

```
const T & VmaVector::back() const
```

Границы Ctags · строки 4488–4488

```
4488 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4488 Возвращает m_pArray[m_Count - 1]
```

<a id="sym-1941920"></a>

## VmaVector::begin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4490 · function

```
iterator VmaVector::begin()
```

AST · строки 4490–4490

```
4490 Возвращает m_pArray
```

<a id="sym-1941921"></a>

## VmaVector::end

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4491 · function

```
iterator VmaVector::end()
```

AST · строки 4491–4491

```
4491 Возвращает m_pArray + m_Count
```

<a id="sym-1941922"></a>

## VmaVector::cbegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4492 · function

```
const_iterator VmaVector::cbegin() const
```

AST · строки 4492–4492

```
4492 Возвращает m_pArray
```

<a id="sym-1941923"></a>

## VmaVector::cend

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4493 · function

```
const_iterator VmaVector::cend() const
```

AST · строки 4493–4493

```
4493 Возвращает m_pArray + m_Count
```

<a id="sym-1941924"></a>

## VmaVector::begin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4494 · function

```
const_iterator VmaVector::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4494–4494

```
4494 Возвращает cbegin()
```

<a id="sym-1941925"></a>

## VmaVector::end

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4495 · function

```
const_iterator VmaVector::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4495–4495

```
4495 Возвращает cend()
```

<a id="sym-1941926"></a>

## VmaVector::pop_front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4497 · function

```
void VmaVector::pop_front()
```

AST · строки 4497–4497

```
4497 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4497 Вызывает remove(0)
```

<a id="sym-1941927"></a>

## VmaVector::pop_back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4498 · function

```
void VmaVector::pop_back()
```

AST · строки 4498–4498

```
4498 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4498 Вызывает resize(size() - 1)
```

<a id="sym-1941928"></a>

## VmaVector::push_front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4499 · function

```
void VmaVector::push_front(const T & src)
```

Передаёт управление insert с аргументами 0, src. Сам вызов записан как отдельная инструкция.

AST · строки 4499–4499

```
4499 Вызывает insert(0, src)
```

<a id="sym-1941929"></a>

## VmaVector::push_back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4501 · prototype

```
void VmaVector::push_back(const T & src)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941942)

<a id="sym-1941930"></a>

## VmaVector::reserve

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4502 · prototype

```
void VmaVector::reserve(size_t newCapacity,bool freeMemory=false)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941943)

<a id="sym-1941931"></a>

## VmaVector::resize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4503 · prototype

```
void VmaVector::resize(size_t newCount)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941944)

<a id="sym-1941932"></a>

## VmaVector::clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4504 · function

```
void VmaVector::clear()
```

Передаёт управление resize с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 4504–4504

```
4504 Вызывает resize(0)
```

<a id="sym-1941933"></a>

## VmaVector::shrink_to_fit

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4505 · prototype

```
void VmaVector::shrink_to_fit()
```

[Разбор связанной реализации](symbols-1942.md#sym-1941945)

<a id="sym-1941934"></a>

## VmaVector::insert

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4506 · prototype

```
void VmaVector::insert(size_t index,const T & src)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941946)

<a id="sym-1941935"></a>

## VmaVector::remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4507 · prototype

```
void VmaVector::remove(size_t index)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941947)

<a id="sym-1941936"></a>

## VmaVector::operator []

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4509 · function

```
T & VmaVector::operator [](size_t index)
```

Границы Ctags · строки 4509–4509

```
4509 Вызывает VMA_HEAVY_ASSERT(index < m_Count)
4509 Возвращает m_pArray[index]
```

<a id="sym-1941937"></a>

## VmaVector::operator []

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4510 · function

```
const T & VmaVector::operator [](size_t index) const
```

Границы Ctags · строки 4510–4510

```
4510 Вызывает VMA_HEAVY_ASSERT(index < m_Count)
4510 Возвращает m_pArray[index]
```

<a id="sym-1941938"></a>

## VmaVector::VmaVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4521 · function

```
VmaVector::VmaVector(const AllocatorT & allocator)
```

AST · строки 4521–4525

```
4522 Инициализирует — : m_Allocator(allocator), m_pArray(VMA_NULL), m_Count(0), m_Capacity(0)
4525 Пустое тело функции.
```

<a id="sym-1941939"></a>

## VmaVector::VmaVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4528 · function

```
VmaVector::VmaVector(size_t count,const AllocatorT & allocator)
```

AST · строки 4528–4532

```
4529 Инициализирует — : m_Allocator(allocator), m_pArray(count ? (T*)VmaAllocateArray<T>(allocator.m_pCallbacks, count) : VMA_NULL), m_Count(count), m_Capacity(count)
4532 Пустое тело функции.
```

<a id="sym-1941940"></a>

## VmaVector::VmaVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4535 · function

```
VmaVector::VmaVector(const VmaVector & src)
```

AST · строки 4535–4545

```
4536 Инициализирует — : m_Allocator(src.m_Allocator), m_pArray(src.m_Count ? (T*)VmaAllocateArray<T>(src.m_Allocator.m_pCallbacks, src.m_Count) : VMA_NULL), m_Count(src.m_Count), m_Capacity(src.m_Count)
4541 Если (m_Count != 0)
4543   Вызывает memcpy(m_pArray, src.m_pArray, m_Count * sizeof(T))
```

<a id="sym-1941941"></a>

## VmaVector::operator =

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4548 · function

```
VmaVector<T,AllocatorT> & VmaVector::operator =(const VmaVector & rhs)
```

Границы Ctags · строки 4548–4559

```
4550 Если (&rhs != this)
4552   Вызывает resize(rhs.m_Count)
4553   Если (m_Count != 0)
4555     Вызывает memcpy(m_pArray, rhs.m_pArray, m_Count * sizeof(T))
4558 Возвращает *this
```

<a id="sym-1941942"></a>

## VmaVector::push_back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4562 · function

```
void VmaVector::push_back(const T & src)
```

AST · строки 4562–4567

```
4564 Объявляет — const size_t newIndex = size();
4565 Вызывает resize(newIndex + 1)
4566 Записывает в m_pArray[newIndex] значение src
```

<a id="sym-1941943"></a>

## VmaVector::reserve

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4570 · function

```
void VmaVector::reserve(size_t newCapacity,bool freeMemory)
```

AST · строки 4570–4590

```
4572 Записывает в newCapacity значение VMA_MAX(newCapacity, m_Count)
4574 Если ((newCapacity < m_Capacity) && !freeMemory)
4576   Записывает в newCapacity значение m_Capacity
4579 Если (newCapacity != m_Capacity)
4581   Объявляет — T* const newArray = newCapacity ? VmaAllocateArray<T>(m_Allocator, newCapacity) : VMA_NULL;
4582   Если (m_Count != 0)
4584     Вызывает memcpy(newArray, m_pArray, m_Count * sizeof(T))
4586   Вызывает VmaFree(m_Allocator.m_pCallbacks, m_pArray)
4587   Записывает в m_Capacity значение newCapacity
4588   Записывает в m_pArray значение newArray
```

<a id="sym-1941944"></a>

## VmaVector::resize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4593 · function

```
void VmaVector::resize(size_t newCount)
```

AST · строки 4593–4615

```
4595 Объявляет — size_t newCapacity = m_Capacity;
4596 Если (newCount > m_Capacity)
4598   Записывает в newCapacity значение VMA_MAX(newCount, VMA_MAX(m_Capacity * 3 / 2, (size_t)8))
4601 Если (newCapacity != m_Capacity)
4603   Объявляет — T* const newArray = newCapacity ? VmaAllocateArray<T>(m_Allocator.m_pCallbacks, newCapacity) : VMA_NULL;
4604   Объявляет — const size_t elementsToCopy = VMA_MIN(m_Count, newCount);
4605   Если (elementsToCopy != 0)
4607     Вызывает memcpy(newArray, m_pArray, elementsToCopy * sizeof(T))
4609   Вызывает VmaFree(m_Allocator.m_pCallbacks, m_pArray)
4610   Записывает в m_Capacity значение newCapacity
4611   Записывает в m_pArray значение newArray
4614 Записывает в m_Count значение newCount
```

<a id="sym-1941945"></a>

## VmaVector::shrink_to_fit

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4618 · function

```
void VmaVector::shrink_to_fit()
```

AST · строки 4618–4632

```
4620 Если (m_Capacity > m_Count)
4622   Объявляет — T* newArray = VMA_NULL;
4623   Если (m_Count > 0)
4625     Записывает в newArray значение VmaAllocateArray<T>(m_Allocator.m_pCallbacks, m_Count)
4626     Вызывает memcpy(newArray, m_pArray, m_Count * sizeof(T))
4628   Вызывает VmaFree(m_Allocator.m_pCallbacks, m_pArray)
4629   Записывает в m_Capacity значение m_Count
4630   Записывает в m_pArray значение newArray
```

<a id="sym-1941946"></a>

## VmaVector::insert

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4635 · function

```
void VmaVector::insert(size_t index,const T & src)
```

AST · строки 4635–4645

```
4637 Вызывает VMA_HEAVY_ASSERT(index <= m_Count)
4638 Объявляет — const size_t oldCount = size();
4639 Вызывает resize(oldCount + 1)
4640 Если (index < oldCount)
4642   Вызывает memmove(m_pArray + (index + 1), m_pArray + index, (oldCount - index) * sizeof(T))
4644 Записывает в m_pArray[index] значение src
```

<a id="sym-1941947"></a>

## VmaVector::remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4648 · function

```
void VmaVector::remove(size_t index)
```

AST · строки 4648–4657

```
4650 Вызывает VMA_HEAVY_ASSERT(index < m_Count)
4651 Объявляет — const size_t oldCount = size();
4652 Если (index < oldCount - 1)
4654   Вызывает memmove(m_pArray + index, m_pArray + (index + 1), (oldCount - index - 1) * sizeof(T))
4656 Вызывает resize(oldCount - 1)
```

<a id="sym-1941948"></a>

## VmaVectorInsert

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4661 · function

```
void VmaVectorInsert(VmaVector<T,allocatorT> & vec,size_t index,const T & item)
```

Передаёт управление vec.insert с аргументами index, item. Сам вызов записан как отдельная инструкция.

AST · строки 4661–4664

```
4663 Вызывает vec.insert(index, item)
```

<a id="sym-1941949"></a>

## VmaVectorRemove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4667 · function

```
void VmaVectorRemove(VmaVector<T,allocatorT> & vec,size_t index)
```

Передаёт управление vec.remove с аргументами index. Сам вызов записан как отдельная инструкция.

AST · строки 4667–4670

```
4669 Вызывает vec.remove(index)
```

<a id="sym-1941950"></a>

## VmaSmallVector::VmaSmallVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4688 · prototype

```
VmaSmallVector::VmaSmallVector(const AllocatorT & allocator)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941975)

<a id="sym-1941951"></a>

## VmaSmallVector::VmaSmallVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4689 · prototype

```
VmaSmallVector::VmaSmallVector(size_t count,const AllocatorT & allocator)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941976)

<a id="sym-1941952"></a>

## VmaSmallVector::VmaSmallVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4691 · prototype

```
VmaSmallVector::VmaSmallVector(const VmaSmallVector<SrcT,SrcAllocatorT,SrcN> &)
```

Явное объявление · строки 4691–4691

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1941953"></a>

## VmaSmallVector::operator =

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4693 · prototype

```
VmaSmallVector<T,AllocatorT,N> & VmaSmallVector::operator =(const VmaSmallVector<SrcT,SrcAllocatorT,SrcN> &)
```

Явное объявление · строки 4693–4693

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1941954"></a>

## VmaSmallVector::~VmaSmallVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4694 · prototype

```
VmaSmallVector::~VmaSmallVector()
```

Явное объявление · строки 4694–4694

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1941955"></a>

## VmaSmallVector::empty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4696 · function

```
bool VmaSmallVector::empty() const
```

Результат определяет оператор == для левого операнда m_Count и правого операнда 0.

AST · строки 4696–4696

```
4696 Возвращает m_Count == 0
```

<a id="sym-1941956"></a>

## VmaSmallVector::size

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4697 · function

```
size_t VmaSmallVector::size() const
```

AST · строки 4697–4697

```
4697 Возвращает m_Count
```

<a id="sym-1941957"></a>

## VmaSmallVector::data

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4698 · function

```
T * VmaSmallVector::data()
```

AST · строки 4698–4698

```
4698 Возвращает m_Count > N ? m_DynamicArray.data() : m_StaticArray
```

<a id="sym-1941958"></a>

## VmaSmallVector::front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4699 · function

```
T & VmaSmallVector::front()
```

Границы Ctags · строки 4699–4699

```
4699 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4699 Возвращает data()[0]
```

<a id="sym-1941959"></a>

## VmaSmallVector::back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4700 · function

```
T & VmaSmallVector::back()
```

Границы Ctags · строки 4700–4700

```
4700 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4700 Возвращает data()[m_Count - 1]
```

<a id="sym-1941960"></a>

## VmaSmallVector::data

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4701 · function

```
const T * VmaSmallVector::data() const
```

AST · строки 4701–4701

```
4701 Возвращает m_Count > N ? m_DynamicArray.data() : m_StaticArray
```

<a id="sym-1941961"></a>

## VmaSmallVector::front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4702 · function

```
const T & VmaSmallVector::front() const
```

Границы Ctags · строки 4702–4702

```
4702 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4702 Возвращает data()[0]
```

<a id="sym-1941962"></a>

## VmaSmallVector::back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4703 · function

```
const T & VmaSmallVector::back() const
```

Границы Ctags · строки 4703–4703

```
4703 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4703 Возвращает data()[m_Count - 1]
```

<a id="sym-1941963"></a>

## VmaSmallVector::begin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4705 · function

```
iterator VmaSmallVector::begin()
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4705–4705

```
4705 Возвращает data()
```

<a id="sym-1941964"></a>

## VmaSmallVector::end

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4706 · function

```
iterator VmaSmallVector::end()
```

AST · строки 4706–4706

```
4706 Возвращает data() + m_Count
```

<a id="sym-1941965"></a>

## VmaSmallVector::pop_front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4708 · function

```
void VmaSmallVector::pop_front()
```

AST · строки 4708–4708

```
4708 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4708 Вызывает remove(0)
```

<a id="sym-1941966"></a>

## VmaSmallVector::pop_back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4709 · function

```
void VmaSmallVector::pop_back()
```

AST · строки 4709–4709

```
4709 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
4709 Вызывает resize(size() - 1)
```

<a id="sym-1941967"></a>

## VmaSmallVector::push_front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4710 · function

```
void VmaSmallVector::push_front(const T & src)
```

Передаёт управление insert с аргументами 0, src. Сам вызов записан как отдельная инструкция.

AST · строки 4710–4710

```
4710 Вызывает insert(0, src)
```

<a id="sym-1941968"></a>

## VmaSmallVector::push_back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4712 · prototype

```
void VmaSmallVector::push_back(const T & src)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941977)

<a id="sym-1941969"></a>

## VmaSmallVector::resize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4713 · prototype

```
void VmaSmallVector::resize(size_t newCount,bool freeMemory=false)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941978)

<a id="sym-1941970"></a>

## VmaSmallVector::clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4714 · prototype

```
void VmaSmallVector::clear(bool freeMemory=false)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941979)

<a id="sym-1941971"></a>

## VmaSmallVector::insert

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4715 · prototype

```
void VmaSmallVector::insert(size_t index,const T & src)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941980)

<a id="sym-1941972"></a>

## VmaSmallVector::remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4716 · prototype

```
void VmaSmallVector::remove(size_t index)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941981)

<a id="sym-1941973"></a>

## VmaSmallVector::operator []

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4718 · function

```
T & VmaSmallVector::operator [](size_t index)
```

Границы Ctags · строки 4718–4718

```
4718 Вызывает VMA_HEAVY_ASSERT(index < m_Count)
4718 Возвращает data()[index]
```

<a id="sym-1941974"></a>

## VmaSmallVector::operator []

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4719 · function

```
const T & VmaSmallVector::operator [](size_t index) const
```

Границы Ctags · строки 4719–4719

```
4719 Вызывает VMA_HEAVY_ASSERT(index < m_Count)
4719 Возвращает data()[index]
```

<a id="sym-1941975"></a>

## VmaSmallVector::VmaSmallVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4729 · function

```
VmaSmallVector::VmaSmallVector(const AllocatorT & allocator)
```

AST · строки 4729–4731

```
4730 Инициализирует — : m_Count(0), m_DynamicArray(allocator)
4731 Пустое тело функции.
```

<a id="sym-1941976"></a>

## VmaSmallVector::VmaSmallVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4734 · function

```
VmaSmallVector::VmaSmallVector(size_t count,const AllocatorT & allocator)
```

AST · строки 4734–4736

```
4735 Инициализирует — : m_Count(count), m_DynamicArray(count > N ? count : 0, allocator)
4736 Пустое тело функции.
```

<a id="sym-1941977"></a>

## VmaSmallVector::push_back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4739 · function

```
void VmaSmallVector::push_back(const T & src)
```

AST · строки 4739–4744

```
4741 Объявляет — const size_t newIndex = size();
4742 Вызывает resize(newIndex + 1)
4743 Записывает в data()[newIndex] значение src
```

<a id="sym-1941978"></a>

## VmaSmallVector::resize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4747 · function

```
void VmaSmallVector::resize(size_t newCount,bool freeMemory)
```

AST · строки 4747–4785

```
4749 Если (newCount > N && m_Count > N)
4752   Вызывает m_DynamicArray.resize(newCount)
4753   Если (freeMemory)
4755     Вызывает m_DynamicArray.shrink_to_fit()
4758 Иначе
4758   Если (newCount > N && m_Count <= N)
4761     Вызывает m_DynamicArray.resize(newCount)
4762     Если (m_Count > 0)
4764       Вызывает memcpy(m_DynamicArray.data(), m_StaticArray, m_Count * sizeof(T))
4767   Иначе
4767     Если (newCount <= N && m_Count > N)
4770       Если (newCount > 0)
4772         Вызывает memcpy(m_StaticArray, m_DynamicArray.data(), newCount * sizeof(T))
4774       Вызывает m_DynamicArray.resize(0)
4775       Если (freeMemory)
4777         Вызывает m_DynamicArray.shrink_to_fit()
4780     Иначе
4784 Записывает в m_Count значение newCount
```

<a id="sym-1941979"></a>

## VmaSmallVector::clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4788 · function

```
void VmaSmallVector::clear(bool freeMemory)
```

AST · строки 4788–4796

```
4790 Вызывает m_DynamicArray.clear()
4791 Если (freeMemory)
4793   Вызывает m_DynamicArray.shrink_to_fit()
4795 Записывает в m_Count значение 0
```

<a id="sym-1941980"></a>

## VmaSmallVector::insert

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4799 · function

```
void VmaSmallVector::insert(size_t index,const T & src)
```

AST · строки 4799–4811

```
4801 Вызывает VMA_HEAVY_ASSERT(index <= m_Count)
4802 Объявляет — const size_t oldCount = size();
4803 Вызывает resize(oldCount + 1)
4804 Объявляет — T* const dataPtr = data();
4805 Если (index < oldCount)
4808   Вызывает memmove(dataPtr + (index + 1), dataPtr + index, (oldCount - index) * sizeof(T))
4810 Записывает в dataPtr[index] значение src
```

<a id="sym-1941981"></a>

## VmaSmallVector::remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4814 · function

```
void VmaSmallVector::remove(size_t index)
```

AST · строки 4814–4825

```
4816 Вызывает VMA_HEAVY_ASSERT(index < m_Count)
4817 Объявляет — const size_t oldCount = size();
4818 Если (index < oldCount - 1)
4821   Объявляет — T* const dataPtr = data();
4822   Вызывает memmove(dataPtr + index, dataPtr + (index + 1), (oldCount - index - 1) * sizeof(T))
4824 Вызывает resize(oldCount - 1)
```

<a id="sym-1941982"></a>

## VmaPoolAllocator::VmaPoolAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4840 · prototype

```
VmaPoolAllocator::VmaPoolAllocator(const VkAllocationCallbacks * pAllocationCallbacks,uint32_t firstBlockCapacity)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941987)

<a id="sym-1941983"></a>

## VmaPoolAllocator::~VmaPoolAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4841 · prototype

```
VmaPoolAllocator::~VmaPoolAllocator()
```

[Разбор связанной реализации](symbols-1942.md#sym-1941988)

<a id="sym-1941984"></a>

## VmaPoolAllocator::Alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4842 · prototype

```
T * VmaPoolAllocator::Alloc(Types &&...args)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941989)

<a id="sym-1941985"></a>

## VmaPoolAllocator::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4843 · prototype

```
void VmaPoolAllocator::Free(T * ptr)
```

[Разбор связанной реализации](symbols-1942.md#sym-1941990)

<a id="sym-1941986"></a>

## VmaPoolAllocator::CreateNewBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4862 · prototype

```
ItemBlock & VmaPoolAllocator::CreateNewBlock()
```

[Разбор связанной реализации](symbols-1942.md#sym-1941991)

<a id="sym-1941987"></a>

## VmaPoolAllocator::VmaPoolAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4867 · function

```
VmaPoolAllocator::VmaPoolAllocator(const VkAllocationCallbacks * pAllocationCallbacks,uint32_t firstBlockCapacity)
```

AST · строки 4867–4873

```
4868 Инициализирует — : m_pAllocationCallbacks(pAllocationCallbacks), m_FirstBlockCapacity(firstBlockCapacity), m_ItemBlocks(VmaStlAllocator<ItemBlock>(pAllocationCallbacks))
4872 Вызывает VMA_ASSERT(m_FirstBlockCapacity > 1)
```

<a id="sym-1941988"></a>

## VmaPoolAllocator::~VmaPoolAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4876 · function

```
VmaPoolAllocator::~VmaPoolAllocator()
```

AST · строки 4876–4881

```
4878 Цикл — for (size_t i = m_ItemBlocks.size(); i--;)
4879   Вызывает vma_delete_array(m_pAllocationCallbacks, m_ItemBlocks[i].pItems, m_ItemBlocks[i].Capacity)
4880 Вызывает m_ItemBlocks.clear()
```

<a id="sym-1941989"></a>

## VmaPoolAllocator::Alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4884 · function

```
T * VmaPoolAllocator::Alloc(Types &&...args)
```

AST · строки 4884–4907

```
4886 Цикл — for (size_t i = m_ItemBlocks.size(); i--; )
4888   Объявляет — ItemBlock& block = m_ItemBlocks[i];
4890   Если (block.FirstFreeIndex != UINT32_MAX)
4892     Объявляет — Item* const pItem = &block.pItems[block.FirstFreeIndex];
4893     Записывает в block.FirstFreeIndex значение pItem->NextFreeIndex
4894     Объявляет — T* result = (T*)&pItem->Value;
4895     Операция — new(result)T(std::forward<Types>(args)...)
4896     Возвращает result
4901 Объявляет — ItemBlock& newBlock = CreateNewBlock();
4902 Объявляет — Item* const pItem = &newBlock.pItems[0];
4903 Записывает в newBlock.FirstFreeIndex значение pItem->NextFreeIndex
4904 Объявляет — T* result = (T*)&pItem->Value;
4905 Операция — new(result) T(std::forward<Types>(args)...)
4906 Возвращает result
```

<a id="sym-1941990"></a>

## VmaPoolAllocator::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4910 · function

```
void VmaPoolAllocator::Free(T * ptr)
```

AST · строки 4910–4932

```
4913 Цикл — for (size_t i = m_ItemBlocks.size(); i--; )
4915   Объявляет — ItemBlock& block = m_ItemBlocks[i];
4918   Объявляет — Item* pItemPtr = VMA_NULL;
4919   Вызывает memcpy(&pItemPtr, &ptr, sizeof(pItemPtr))
4922   Если ((pItemPtr >= block.pItems) && (pItemPtr < block.pItems + block.Capacity))
4924     Вызывает ptr->~T()
4925     Объявляет — const uint32_t index = static_cast<uint32_t>(pItemPtr - block.pItems);
4926     Записывает в pItemPtr->NextFreeIndex значение block.FirstFreeIndex
4927     Записывает в block.FirstFreeIndex значение index
4928     Завершает вызов без значения
4931 Вызывает VMA_ASSERT(0 && "Pointer doesn't belong to this memory pool.")
```

<a id="sym-1941991"></a>

## VmaPoolAllocator::CreateNewBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4935 · function

```
VmaPoolAllocator<T>::ItemBlock & VmaPoolAllocator::CreateNewBlock()
```

Границы Ctags · строки 4935–4954

```
4937 Объявляет — const uint32_t newBlockCapacity = m_ItemBlocks.empty() ? m_FirstBlockCapacity : m_ItemBlocks.back().Capacity * 3 / 2;
4940 Объявляет — const ItemBlock newBlock = { vma_new_array(m_pAllocationCallbacks, Item, newBlockCapacity), newBlockCapacity, 0 };
4947 Вызывает m_ItemBlocks.push_back(newBlock)
4950 Цикл — for (uint32_t i = 0; i < newBlockCapacity - 1; ++i)
4951   Записывает в newBlock.pItems[i].NextFreeIndex значение i + 1
4952 Записывает в newBlock.pItems[newBlockCapacity - 1].NextFreeIndex значение UINT32_MAX
4953 Возвращает m_ItemBlocks.back()
```

<a id="sym-1941992"></a>

## VmaRawList::VmaRawList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4975 · prototype

```
VmaRawList::VmaRawList(const VkAllocationCallbacks * pAllocationCallbacks)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942012)

<a id="sym-1941993"></a>

## VmaRawList::~VmaRawList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4978 · prototype

```
VmaRawList::~VmaRawList()
```

Явное объявление · строки 4978–4978

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1941994"></a>

## VmaRawList::GetCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4980 · function

```
size_t VmaRawList::GetCount() const
```

AST · строки 4980–4980

```
4980 Возвращает m_Count
```

<a id="sym-1941995"></a>

## VmaRawList::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4981 · function

```
bool VmaRawList::IsEmpty() const
```

Результат определяет оператор == для левого операнда m_Count и правого операнда 0.

AST · строки 4981–4981

```
4981 Возвращает m_Count == 0
```

<a id="sym-1941996"></a>

## VmaRawList::Front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4983 · function

```
ItemType * VmaRawList::Front()
```

AST · строки 4983–4983

```
4983 Возвращает m_pFront
```

<a id="sym-1941997"></a>

## VmaRawList::Back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4984 · function

```
ItemType * VmaRawList::Back()
```

AST · строки 4984–4984

```
4984 Возвращает m_pBack
```

<a id="sym-1941998"></a>

## VmaRawList::Front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4985 · function

```
const ItemType * VmaRawList::Front() const
```

AST · строки 4985–4985

```
4985 Возвращает m_pFront
```

<a id="sym-1941999"></a>

## VmaRawList::Back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4986 · function

```
const ItemType * VmaRawList::Back() const
```

AST · строки 4986–4986

```
4986 Возвращает m_pBack
```

<a id="sym-1942000"></a>

## VmaRawList::PushFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4988 · prototype

```
ItemType * VmaRawList::PushFront()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5207](symbols-1943.md#sym-1942022)

