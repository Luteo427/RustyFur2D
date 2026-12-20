# Записи 2019001–2020000

[По модулям](README.md) · [Предыдущий том](symbols-2019.md) · [Следующий том](symbols-2021.md)

<a id="sym-2019001"></a>

## cricket::JsepTransport::GetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 156 · prototype

```
absl::optional<rtc::SSLRole> cricket::JsepTransport::GetDtlsRole() const
```

Комментарий исходника

```
Returns role if negotiated, or empty absl::optional if it hasn't been
negotiated yet.
```

<a id="sym-2019002"></a>

## cricket::JsepTransport::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 159 · prototype

```
bool cricket::JsepTransport::GetStats(TransportStats * stats)
```

Комментарий исходника

```
TODO(deadbeef): Make this const. See comment in transportcontroller.h.
```

<a id="sym-2019003"></a>

## cricket::JsepTransport::local_description

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 161 · function

```
const JsepTransportDescription * cricket::JsepTransport::local_description() const
```

AST · строки 161–164

```
162 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
163 Возвращает local_description_.get()
```

<a id="sym-2019004"></a>

## cricket::JsepTransport::remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 166 · function

```
const JsepTransportDescription * cricket::JsepTransport::remote_description() const
```

AST · строки 166–169

```
167 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
168 Возвращает remote_description_.get()
```

<a id="sym-2019005"></a>

## cricket::JsepTransport::rtp_transport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 172 · function

```
webrtc::RtpTransportInternal * cricket::JsepTransport::rtp_transport() const
```

AST · строки 172–183

```
173 Если (dtls_srtp_transport_)
174   Возвращает dtls_srtp_transport_.get()
176 Если (sdes_transport_)
177   Возвращает sdes_transport_.get()
179 Если (unencrypted_rtp_transport_)
180   Возвращает unencrypted_rtp_transport_.get()
182 Возвращает nullptr
```

<a id="sym-2019006"></a>

## cricket::JsepTransport::rtp_dtls_transport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 185 · function

```
const DtlsTransportInternal * cricket::JsepTransport::rtp_dtls_transport() const
```

AST · строки 185–190

```
186 Если (rtp_dtls_transport_)
187   Возвращает rtp_dtls_transport_->internal()
189 Возвращает nullptr
```

<a id="sym-2019007"></a>

## cricket::JsepTransport::rtp_dtls_transport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 192 · function

```
DtlsTransportInternal * cricket::JsepTransport::rtp_dtls_transport()
```

AST · строки 192–197

```
193 Если (rtp_dtls_transport_)
194   Возвращает rtp_dtls_transport_->internal()
196 Возвращает nullptr
```

<a id="sym-2019008"></a>

## cricket::JsepTransport::rtcp_dtls_transport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 199 · function

```
const DtlsTransportInternal * cricket::JsepTransport::rtcp_dtls_transport() const
```

AST · строки 199–205

```
200 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
201 Если (rtcp_dtls_transport_)
202   Возвращает rtcp_dtls_transport_->internal()
204 Возвращает nullptr
```

<a id="sym-2019009"></a>

## cricket::JsepTransport::rtcp_dtls_transport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 207 · function

```
DtlsTransportInternal * cricket::JsepTransport::rtcp_dtls_transport()
```

AST · строки 207–213

```
208 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
209 Если (rtcp_dtls_transport_)
210   Возвращает rtcp_dtls_transport_->internal()
212 Возвращает nullptr
```

<a id="sym-2019010"></a>

## cricket::JsepTransport::RtpDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 215 · function

```
rtc::scoped_refptr<webrtc::DtlsTransport> cricket::JsepTransport::RtpDtlsTransport()
```

AST · строки 215–217

```
216 Возвращает rtp_dtls_transport_
```

<a id="sym-2019011"></a>

## cricket::JsepTransport::SctpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 219 · function

```
rtc::scoped_refptr<webrtc::SctpTransport> cricket::JsepTransport::SctpTransport() const
```

AST · строки 219–221

```
220 Возвращает sctp_transport_
```

<a id="sym-2019012"></a>

## cricket::JsepTransport::data_channel_transport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 225 · function

```
webrtc::DataChannelTransportInterface * cricket::JsepTransport::data_channel_transport() const
```

Возвращает результат sctp_transport_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает sctp_transport_.get()
```

<a id="sym-2019013"></a>

## cricket::JsepTransport::VerifyCertificateFingerprint

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 235 · prototype

```
webrtc::RTCError cricket::JsepTransport::VerifyCertificateFingerprint(const rtc::RTCCertificate * certificate,const rtc::SSLFingerprint * fingerprint) const
```

Комментарий исходника

```
Returns an error if the certificate's identity does not match the
fingerprint, or either is NULL.
```

<a id="sym-2019014"></a>

## cricket::JsepTransport::SetActiveResetSrtpParams

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 239 · prototype

```
void cricket::JsepTransport::SetActiveResetSrtpParams(bool active_reset_srtp_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019015"></a>

## cricket::JsepTransport::SetRtcpMux

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 242 · prototype

```
bool cricket::JsepTransport::SetRtcpMux(bool enable,webrtc::SdpType type,ContentSource source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019016"></a>

## cricket::JsepTransport::ActivateRtcpMux

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 244 · prototype

```
void cricket::JsepTransport::ActivateRtcpMux()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019017"></a>

## cricket::JsepTransport::SetSdes

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 246 · prototype

```
bool cricket::JsepTransport::SetSdes(const std::vector<CryptoParams> & cryptos,const std::vector<int> & encrypted_extension_ids,webrtc::SdpType type,ContentSource source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019018"></a>

## cricket::JsepTransport::NegotiateAndSetDtlsParameters

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 256 · prototype

```
webrtc::RTCError cricket::JsepTransport::NegotiateAndSetDtlsParameters(webrtc::SdpType local_description_type)
```

Комментарий исходника

```
Negotiates and sets the DTLS parameters based on the current local and
remote transport description, such as the DTLS role to use, and whether
DTLS should be activated.

Called when an answer TransportDescription is applied.
```

<a id="sym-2019019"></a>

## cricket::JsepTransport::NegotiateDtlsRole

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 262 · prototype

```
webrtc::RTCError cricket::JsepTransport::NegotiateDtlsRole(webrtc::SdpType local_description_type,ConnectionRole local_connection_role,ConnectionRole remote_connection_role,absl::optional<rtc::SSLRole> * negotiated_dtls_role)
```

Комментарий исходника

```
Negotiates the DTLS role based off the offer and answer as specified by
RFC 4145, section-4.1. Returns an RTCError if role cannot be determined
from the local description and remote description.
```

<a id="sym-2019020"></a>

## cricket::JsepTransport::SetRemoteIceParameters

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 269 · prototype

```
void cricket::JsepTransport::SetRemoteIceParameters(const IceParameters & ice_parameters,IceTransportInternal * ice)
```

Комментарий исходника

```
Pushes down the ICE parameters from the remote description.
```

<a id="sym-2019021"></a>

## cricket::JsepTransport::SetNegotiatedDtlsParameters

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 273 · prototype

```
webrtc::RTCError cricket::JsepTransport::SetNegotiatedDtlsParameters(DtlsTransportInternal * dtls_transport,absl::optional<rtc::SSLRole> dtls_role,rtc::SSLFingerprint * remote_fingerprint)
```

Комментарий исходника

```
Pushes down the DTLS parameters obtained via negotiation.
```

<a id="sym-2019022"></a>

## cricket::JsepTransport::GetTransportStats

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 278 · prototype

```
bool cricket::JsepTransport::GetTransportStats(DtlsTransportInternal * dtls_transport,int component,TransportStats * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019023"></a>

## cricket::JsepTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 286 · prototype

```
bool needs_ice_restart_ cricket::JsepTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
needs-ice-restart bit as described in JSEP.
```

<a id="sym-2019024"></a>

## cricket::JsepTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 288 · prototype

```
rtc::scoped_refptr<rtc::RTCCertificate> local_certificate_ cricket::JsepTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019025"></a>

## cricket::JsepTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 290 · prototype

```
std::unique_ptr<JsepTransportDescription> local_description_ cricket::JsepTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019026"></a>

## cricket::JsepTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 292 · prototype

```
std::unique_ptr<JsepTransportDescription> remote_description_ cricket::JsepTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019027"></a>

## cricket::JsepTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 309 · prototype

```
rtc::scoped_refptr<webrtc::DtlsTransport> rtcp_dtls_transport_ cricket::JsepTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019028"></a>

## cricket::JsepTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 313 · prototype

```
SrtpFilter sdes_negotiator_ cricket::JsepTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019029"></a>

## cricket::JsepTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 314 · prototype

```
RtcpMuxFilter rtcp_mux_negotiator_ cricket::JsepTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019030"></a>

## cricket::JsepTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 318 · prototype

```
absl::optional<std::vector<int>> send_extension_ids_ cricket::JsepTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019031"></a>

## cricket::JsepTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 320 · prototype

```
absl::optional<std::vector<int>> recv_extension_ids_ cricket::JsepTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019032"></a>

## webrtc::BundleManager::BundleManager

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 46 · function

```
webrtc::BundleManager::BundleManager(PeerConnectionInterface::BundlePolicy bundle_policy)
```

AST · строки 46–50

```
47 Инициализирует — : bundle_policy_(bundle_policy)
49 Вызывает sequence_checker_.Detach()
```

<a id="sym-2019033"></a>

## webrtc::BundleManager::bundle_groups

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 51 · function

```
const std::vector<std::unique_ptr<cricket::ContentGroup>> & webrtc::BundleManager::bundle_groups() const
```

Границы Ctags · строки 51–55

```
53 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
54 Возвращает bundle_groups_
```

<a id="sym-2019034"></a>

## webrtc::BundleManager::LookupGroupByMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 57 · prototype

```
const cricket::ContentGroup * webrtc::BundleManager::LookupGroupByMid(const std::string & mid) const
```

Комментарий исходника

```
Lookup a bundle group by a member mid name.
```

<a id="sym-2019035"></a>

## webrtc::BundleManager::LookupGroupByMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 58 · prototype

```
cricket::ContentGroup * webrtc::BundleManager::LookupGroupByMid(const std::string & mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019036"></a>

## webrtc::BundleManager::IsFirstMidInGroup

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 61 · prototype

```
bool webrtc::BundleManager::IsFirstMidInGroup(const std::string & mid) const
```

Комментарий исходника

```
Returns true if the MID is the first item of a group, or if
the MID is not a member of a group.
```

<a id="sym-2019037"></a>

## webrtc::BundleManager::Update

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 64 · prototype

```
void webrtc::BundleManager::Update(const cricket::SessionDescription * description,SdpType type)
```

Комментарий исходника

```
Update the groups description. This completely replaces the group
description with the one from the SessionDescription.
```

<a id="sym-2019038"></a>

## webrtc::BundleManager::DeleteMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 66 · prototype

```
void webrtc::BundleManager::DeleteMid(const cricket::ContentGroup * bundle_group,const std::string & mid)
```

Комментарий исходника

```
Delete a MID from the group that contains it.
```

<a id="sym-2019039"></a>

## webrtc::BundleManager::DeleteGroup

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 69 · prototype

```
void webrtc::BundleManager::DeleteGroup(const cricket::ContentGroup * bundle_group)
```

Комментарий исходника

```
Delete a group.
```

<a id="sym-2019040"></a>

## webrtc::BundleManager::Rollback

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 71 · prototype

```
void webrtc::BundleManager::Rollback()
```

Комментарий исходника

```
Roll back to previous stable state.
```

<a id="sym-2019041"></a>

## webrtc::BundleManager::Commit

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 73 · prototype

```
void webrtc::BundleManager::Commit()
```

Комментарий исходника

```
Commit current bundle groups.
```

<a id="sym-2019042"></a>

## webrtc::BundleManager::RefreshEstablishedBundleGroupsByMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 77 · prototype

```
void webrtc::BundleManager::RefreshEstablishedBundleGroupsByMid()
```

Комментарий исходника

```
Recalculate established_bundle_groups_by_mid_ from bundle_groups_.
```

<a id="sym-2019043"></a>

## webrtc::BundleManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 82 · prototype

```
std::vector<std::unique_ptr<cricket::ContentGroup>> bundle_groups_ webrtc::BundleManager::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019044"></a>

## webrtc::BundleManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 84 · prototype

```
std::vector<std::unique_ptr<cricket::ContentGroup>> stable_bundle_groups_ webrtc::BundleManager::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019045"></a>

## webrtc::JsepTransportCollection::JsepTransportCollection

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 95 · function

```
webrtc::JsepTransportCollection::JsepTransportCollection(std::function<bool (const std::string & mid,cricket::JsepTransport * transport)> map_change_callback,std::function<void ()> state_change_callback)
```

AST · строки 95–103

```
99 Инициализирует — : map_change_callback_(map_change_callback), state_change_callback_(state_change_callback)
102 Вызывает sequence_checker_.Detach()
```

<a id="sym-2019046"></a>

## webrtc::JsepTransportCollection::RegisterTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 105 · prototype

```
void webrtc::JsepTransportCollection::RegisterTransport(const std::string & mid,std::unique_ptr<cricket::JsepTransport> transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019047"></a>

## webrtc::JsepTransportCollection::Transports

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 109 · prototype

```
std::vector<cricket::JsepTransport * > webrtc::JsepTransportCollection::Transports()
```

Комментарий исходника

```
Returns all transports, including those not currently mapped to any MID
because they're being kept alive in case of rollback.
```

<a id="sym-2019048"></a>

## webrtc::JsepTransportCollection::ActiveTransports

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 111 · prototype

```
std::vector<cricket::JsepTransport * > webrtc::JsepTransportCollection::ActiveTransports()
```

Комментарий исходника

```
Only returns transports currently mapped to a MID.
```

<a id="sym-2019049"></a>

## webrtc::JsepTransportCollection::DestroyAllTransports

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 112 · prototype

```
void webrtc::JsepTransportCollection::DestroyAllTransports()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019050"></a>

## webrtc::JsepTransportCollection::GetTransportByName

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 114 · prototype

```
cricket::JsepTransport * webrtc::JsepTransportCollection::GetTransportByName(const std::string & mid)
```

Комментарий исходника

```
Lookup a JsepTransport by the MID that was used to register it.
```

<a id="sym-2019051"></a>

## webrtc::JsepTransportCollection::GetTransportByName

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 115 · prototype

```
const cricket::JsepTransport * webrtc::JsepTransportCollection::GetTransportByName(const std::string & mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019052"></a>

## webrtc::JsepTransportCollection::GetTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 118 · prototype

```
cricket::JsepTransport * webrtc::JsepTransportCollection::GetTransportForMid(const std::string & mid)
```

Комментарий исходника

```
Lookup a JsepTransport by any MID that refers to it.
```

<a id="sym-2019053"></a>

## webrtc::JsepTransportCollection::GetTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 119 · prototype

```
const cricket::JsepTransport * webrtc::JsepTransportCollection::GetTransportForMid(const std::string & mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019054"></a>

## webrtc::JsepTransportCollection::GetTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 121 · prototype

```
cricket::JsepTransport * webrtc::JsepTransportCollection::GetTransportForMid(absl::string_view mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019055"></a>

## webrtc::JsepTransportCollection::GetTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 122 · prototype

```
const cricket::JsepTransport * webrtc::JsepTransportCollection::GetTransportForMid(absl::string_view mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019056"></a>

## webrtc::JsepTransportCollection::SetTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 125 · prototype

```
bool webrtc::JsepTransportCollection::SetTransportForMid(const std::string & mid,cricket::JsepTransport * jsep_transport)
```

Комментарий исходника

```
Set transport for a MID. This may destroy a transport if it is no
longer in use.
```

<a id="sym-2019057"></a>

## webrtc::JsepTransportCollection::RemoveTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 129 · prototype

```
void webrtc::JsepTransportCollection::RemoveTransportForMid(const std::string & mid)
```

Комментарий исходника

```
Remove a transport for a MID. This may destroy a transport if it is
no longer in use.
```

<a id="sym-2019058"></a>

## webrtc::JsepTransportCollection::RollbackTransports

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 131 · prototype

```
bool webrtc::JsepTransportCollection::RollbackTransports()
```

Комментарий исходника

```
Roll back to previous stable mid-to-transport mappings.
```

<a id="sym-2019059"></a>

## webrtc::JsepTransportCollection::CommitTransports

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 135 · prototype

```
void webrtc::JsepTransportCollection::CommitTransports()
```

Комментарий исходника

```
Commit pending mid-transport mappings (rollback is no longer possible),
and destroy unused transports because we know now we'll never need them
again.
```

<a id="sym-2019060"></a>

## webrtc::JsepTransportCollection::TransportInUse

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 139 · prototype

```
bool webrtc::JsepTransportCollection::TransportInUse(cricket::JsepTransport * jsep_transport) const
```

Комментарий исходника

```
Returns true if any mid currently maps to this transport.
```

<a id="sym-2019061"></a>

## webrtc::JsepTransportCollection::TransportNeededForRollback

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 143 · prototype

```
bool webrtc::JsepTransportCollection::TransportNeededForRollback(cricket::JsepTransport * jsep_transport) const
```

Комментарий исходника

```
Returns true if any mid in the last stable mapping maps to this transport,
meaning it should be kept alive in case of rollback.
```

<a id="sym-2019062"></a>

## webrtc::JsepTransportCollection::MaybeDestroyJsepTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 147 · prototype

```
void webrtc::JsepTransportCollection::MaybeDestroyJsepTransport(cricket::JsepTransport * transport)
```

Комментарий исходника

```
Destroy a transport if it's no longer in use. This includes whether it
will be needed in case of rollback.
```

<a id="sym-2019063"></a>

## webrtc::JsepTransportCollection::DestroyUnusedTransports

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 150 · prototype

```
void webrtc::JsepTransportCollection::DestroyUnusedTransports()
```

Комментарий исходника

```
Destroys all transports that are no longer in use.
```

<a id="sym-2019064"></a>

## webrtc::JsepTransportCollection::IsConsistent

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 152 · prototype

```
bool webrtc::JsepTransportCollection::IsConsistent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019065"></a>

## webrtc::JsepTransportCollection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 157 · prototype

```
std::map<std::string,std::unique_ptr<cricket::JsepTransport>> jsep_transports_by_name_ webrtc::JsepTransportCollection::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019066"></a>

## webrtc::JsepTransportCollection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 162 · prototype

```
std::map<std::string,cricket::JsepTransport * > mid_to_transport_ webrtc::JsepTransportCollection::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019067"></a>

## webrtc::JsepTransportCollection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_collection.h, строка 166 · prototype

```
std::map<std::string,cricket::JsepTransport * > stable_mid_to_transport_ webrtc::JsepTransportCollection::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019068"></a>

## webrtc::JsepTransportController::Observer::~Observer

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 83 · function

```
webrtc::JsepTransportController::Observer::~Observer()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-2019069"></a>

## webrtc::JsepTransportController::Observer::OnTransportChanged

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 99 · prototype

```
bool webrtc::JsepTransportController::Observer::OnTransportChanged(const std::string & mid,RtpTransportInternal * rtp_transport,rtc::scoped_refptr<DtlsTransport> dtls_transport,DataChannelTransportInterface * data_channel_transport)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019070"></a>

## webrtc::JsepTransportController::JsepTransportController

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 147 · prototype

```
webrtc::JsepTransportController::JsepTransportController(rtc::Thread * network_thread,cricket::PortAllocator * port_allocator,AsyncDnsResolverFactoryInterface * async_dns_resolver_factory,Config config)
```

Комментарий исходника

```
The ICE related events are fired on the `network_thread`.
All the transport related methods are called on the `network_thread`
and destruction of the JsepTransportController must occur on the
`network_thread`.
```

<a id="sym-2019071"></a>

## webrtc::JsepTransportController::~JsepTransportController

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 152 · prototype

```
webrtc::JsepTransportController::~JsepTransportController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019072"></a>

## webrtc::JsepTransportController::JsepTransportController

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 154 · prototype

```
webrtc::JsepTransportController::JsepTransportController(const JsepTransportController &)
```

Явное объявление · строки 154–154

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2019073"></a>

## webrtc::JsepTransportController::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 155 · prototype

```
JsepTransportController & webrtc::JsepTransportController::operator =(const JsepTransportController &)
```

Явное объявление · строки 155–155

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2019074"></a>

## webrtc::JsepTransportController::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 161 · prototype

```
RTCError webrtc::JsepTransportController::SetLocalDescription(SdpType type,const cricket::SessionDescription * description)
```

Комментарий исходника

```
The main method to be called; applies a description at the transport
level, creating/destroying transport objects as needed and updating their
properties. This includes RTP, DTLS, and ICE (but not SCTP). At least not
yet? May make sense to in the future.
```

<a id="sym-2019075"></a>

## webrtc::JsepTransportController::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 164 · prototype

```
RTCError webrtc::JsepTransportController::SetRemoteDescription(SdpType type,const cricket::SessionDescription * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019076"></a>

## webrtc::JsepTransportController::GetRtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 169 · prototype

```
RtpTransportInternal * webrtc::JsepTransportController::GetRtpTransport(absl::string_view mid) const
```

Комментарий исходника

```
Get transports to be used for the provided `mid`. If bundling is enabled,
calling GetRtpTransport for multiple MIDs may yield the same object.
```

<a id="sym-2019077"></a>

## webrtc::JsepTransportController::GetDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 170 · prototype

```
cricket::DtlsTransportInternal * webrtc::JsepTransportController::GetDtlsTransport(const std::string & mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019078"></a>

## webrtc::JsepTransportController::GetRtcpDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 171 · prototype

```
const cricket::DtlsTransportInternal * webrtc::JsepTransportController::GetRtcpDtlsTransport(const std::string & mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019079"></a>

## webrtc::JsepTransportController::LookupDtlsTransportByMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 174 · prototype

```
rtc::scoped_refptr<webrtc::DtlsTransport> webrtc::JsepTransportController::LookupDtlsTransportByMid(const std::string & mid)
```

Комментарий исходника

```
Gets the externally sharable version of the DtlsTransport.
```

<a id="sym-2019080"></a>

## webrtc::JsepTransportController::GetSctpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 176 · prototype

```
rtc::scoped_refptr<SctpTransport> webrtc::JsepTransportController::GetSctpTransport(const std::string & mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019081"></a>

## webrtc::JsepTransportController::GetDataChannelTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 179 · prototype

```
DataChannelTransportInterface * webrtc::JsepTransportController::GetDataChannelTransport(const std::string & mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019082"></a>

## webrtc::JsepTransportController::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 187 · prototype

```
void webrtc::JsepTransportController::SetIceConfig(const cricket::IceConfig & config)
```

Комментарий исходника

```
This method is public to allow PeerConnection to update it from
SetConfiguration.
```

<a id="sym-2019083"></a>

## webrtc::JsepTransportController::SetNeedsIceRestartFlag

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 191 · prototype

```
void webrtc::JsepTransportController::SetNeedsIceRestartFlag()
```

Комментарий исходника

```
Set the "needs-ice-restart" flag as described in JSEP. After the flag is
set, offers should generate new ufrags/passwords until an ICE restart
occurs.
```

<a id="sym-2019084"></a>

## webrtc::JsepTransportController::NeedsIceRestart

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 196 · prototype

```
bool webrtc::JsepTransportController::NeedsIceRestart(const std::string & mid) const
```

Комментарий исходника

```
Returns true if the ICE restart flag above was set, and no ICE restart has
occurred yet for this transport (by applying a local description with
changed ufrag/password). If the transport has been deleted as a result of
bundling, returns false.
```

<a id="sym-2019085"></a>

## webrtc::JsepTransportController::MaybeStartGathering

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 199 · prototype

```
void webrtc::JsepTransportController::MaybeStartGathering()
```

Комментарий исходника

```
Start gathering candidates for any new transports, or transports doing an
ICE restart.
```

<a id="sym-2019086"></a>

## webrtc::JsepTransportController::AddRemoteCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 200 · prototype

```
RTCError webrtc::JsepTransportController::AddRemoteCandidates(const std::string & mid,const std::vector<cricket::Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019087"></a>

## webrtc::JsepTransportController::RemoveRemoteCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 203 · prototype

```
RTCError webrtc::JsepTransportController::RemoveRemoteCandidates(const std::vector<cricket::Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019088"></a>

## webrtc::JsepTransportController::SetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 211 · prototype

```
bool webrtc::JsepTransportController::SetLocalCertificate(const rtc::scoped_refptr<rtc::RTCCertificate> & certificate)
```

Комментарий исходника

```
Specifies the identity to use in this session.
Can only be called once.
```

<a id="sym-2019089"></a>

## webrtc::JsepTransportController::GetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 213 · prototype

```
rtc::scoped_refptr<rtc::RTCCertificate> webrtc::JsepTransportController::GetLocalCertificate(const std::string & mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019090"></a>

## webrtc::JsepTransportController::GetRemoteSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 217 · prototype

```
std::unique_ptr<rtc::SSLCertChain> webrtc::JsepTransportController::GetRemoteSSLCertChain(const std::string & mid) const
```

Комментарий исходника

```
Caller owns returned certificate chain. This method mainly exists for
stats reporting.
```

<a id="sym-2019091"></a>

## webrtc::JsepTransportController::GetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 220 · prototype

```
absl::optional<rtc::SSLRole> webrtc::JsepTransportController::GetDtlsRole(const std::string & mid) const
```

Комментарий исходника

```
Get negotiated role, if one has been negotiated.
```

<a id="sym-2019092"></a>

## webrtc::JsepTransportController::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 225 · prototype

```
bool webrtc::JsepTransportController::GetStats(const std::string & mid,cricket::TransportStats * stats)
```

Комментарий исходника

```
TODO(deadbeef): GetStats isn't const because all the way down to
OpenSSLStreamAdapter, GetSslCipherSuite and GetDtlsSrtpCryptoSuite are not
const. Fix this.
```

<a id="sym-2019093"></a>

## webrtc::JsepTransportController::initial_offerer

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 227 · function

```
bool webrtc::JsepTransportController::initial_offerer() const
```

AST · строки 227–227

```
227 Возвращает initial_offerer_ && *initial_offerer_
```

<a id="sym-2019094"></a>

## webrtc::JsepTransportController::SetActiveResetSrtpParams

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 229 · prototype

```
void webrtc::JsepTransportController::SetActiveResetSrtpParams(bool active_reset_srtp_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019095"></a>

## webrtc::JsepTransportController::RollbackTransports

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 231 · prototype

```
RTCError webrtc::JsepTransportController::RollbackTransports()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019096"></a>

## webrtc::JsepTransportController::SubscribeIceCandidateGathered

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 235 · function

```
void webrtc::JsepTransportController::SubscribeIceCandidateGathered(F && callback)
```

AST · строки 235–238

```
236 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
237 Вызывает signal_ice_candidates_gathered_.AddReceiver(std::forward<F>(callback))
```

<a id="sym-2019097"></a>

## webrtc::JsepTransportController::SubscribeIceConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 242 · function

```
void webrtc::JsepTransportController::SubscribeIceConnectionState(F && callback)
```

AST · строки 242–245

```
243 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
244 Вызывает signal_ice_connection_state_.AddReceiver(std::forward<F>(callback))
```

<a id="sym-2019098"></a>

## webrtc::JsepTransportController::SubscribeConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 249 · function

```
void webrtc::JsepTransportController::SubscribeConnectionState(F && callback)
```

AST · строки 249–252

```
250 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
251 Вызывает signal_connection_state_.AddReceiver(std::forward<F>(callback))
```

<a id="sym-2019099"></a>

## webrtc::JsepTransportController::SubscribeStandardizedIceConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 256 · function

```
void webrtc::JsepTransportController::SubscribeStandardizedIceConnectionState(F && callback)
```

AST · строки 256–260

```
257 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
258 Вызывает signal_standardized_ice_connection_state_.AddReceiver( std::forward<F>(callback))
```

<a id="sym-2019100"></a>

## webrtc::JsepTransportController::SubscribeIceGatheringState

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 264 · function

```
void webrtc::JsepTransportController::SubscribeIceGatheringState(F && callback)
```

AST · строки 264–267

```
265 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
266 Вызывает signal_ice_gathering_state_.AddReceiver(std::forward<F>(callback))
```

<a id="sym-2019101"></a>

## webrtc::JsepTransportController::SubscribeIceCandidateError

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 271 · function

```
void webrtc::JsepTransportController::SubscribeIceCandidateError(F && callback)
```

AST · строки 271–274

```
272 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
273 Вызывает signal_ice_candidate_error_.AddReceiver(std::forward<F>(callback))
```

<a id="sym-2019102"></a>

## webrtc::JsepTransportController::SubscribeIceCandidatesRemoved

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 278 · function

```
void webrtc::JsepTransportController::SubscribeIceCandidatesRemoved(F && callback)
```

AST · строки 278–281

```
279 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
280 Вызывает signal_ice_candidates_removed_.AddReceiver(std::forward<F>(callback))
```

<a id="sym-2019103"></a>

## webrtc::JsepTransportController::SubscribeIceCandidatePairChanged

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 285 · function

```
void webrtc::JsepTransportController::SubscribeIceCandidatePairChanged(F && callback)
```

AST · строки 285–288

```
286 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
287 Вызывает signal_ice_candidate_pair_changed_.AddReceiver(std::forward<F>(callback))
```

<a id="sym-2019104"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 298 · prototype

```
CallbackList<cricket::IceConnectionState> signal_ice_connection_state_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019105"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 301 · prototype

```
CallbackList<PeerConnectionInterface::PeerConnectionState> signal_connection_state_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019106"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 304 · prototype

```
CallbackList<PeerConnectionInterface::IceConnectionState> signal_standardized_ice_connection_state_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019107"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 310 · prototype

```
CallbackList<cricket::IceGatheringState> signal_ice_gathering_state_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019108"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 314 · prototype

```
CallbackList<const std::string &,const std::vector<cricket::Candidate> &> signal_ice_candidates_gathered_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019109"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 317 · prototype

```
CallbackList<const cricket::IceCandidateErrorEvent &> signal_ice_candidate_error_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019110"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 320 · prototype

```
CallbackList<const std::vector<cricket::Candidate> &> signal_ice_candidates_removed_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019111"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 323 · prototype

```
CallbackList<const cricket::CandidatePairChangeEvent &> signal_ice_candidate_pair_changed_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019112"></a>

## webrtc::JsepTransportController::ApplyDescription_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 325 · prototype

```
RTCError webrtc::JsepTransportController::ApplyDescription_n(bool local,SdpType type,const cricket::SessionDescription * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019113"></a>

## webrtc::JsepTransportController::ValidateAndMaybeUpdateBundleGroups

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 329 · prototype

```
RTCError webrtc::JsepTransportController::ValidateAndMaybeUpdateBundleGroups(bool local,SdpType type,const cricket::SessionDescription * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019114"></a>

## webrtc::JsepTransportController::ValidateContent

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 333 · prototype

```
RTCError webrtc::JsepTransportController::ValidateContent(const cricket::ContentInfo & content_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019115"></a>

## webrtc::JsepTransportController::HandleRejectedContent

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 335 · prototype

```
void webrtc::JsepTransportController::HandleRejectedContent(const cricket::ContentInfo & content_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019116"></a>

## webrtc::JsepTransportController::HandleBundledContent

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 337 · prototype

```
bool webrtc::JsepTransportController::HandleBundledContent(const cricket::ContentInfo & content_info,const cricket::ContentGroup & bundle_group)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019117"></a>

## webrtc::JsepTransportController::CreateJsepTransportDescription

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 341 · prototype

```
cricket::JsepTransportDescription webrtc::JsepTransportController::CreateJsepTransportDescription(const cricket::ContentInfo & content_info,const cricket::TransportInfo & transport_info,const std::vector<int> & encrypted_extension_ids,int rtp_abs_sendtime_extn_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019118"></a>

## webrtc::JsepTransportController::MergeEncryptedHeaderExtensionIdsForBundles

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 348 · prototype

```
std::map<const cricket::ContentGroup *,std::vector<int>> webrtc::JsepTransportController::MergeEncryptedHeaderExtensionIdsForBundles(const cricket::SessionDescription * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019119"></a>

## webrtc::JsepTransportController::GetEncryptedHeaderExtensionIds

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 350 · prototype

```
std::vector<int> webrtc::JsepTransportController::GetEncryptedHeaderExtensionIds(const cricket::ContentInfo & content_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019120"></a>

## webrtc::JsepTransportController::GetRtpAbsSendTimeHeaderExtensionId

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 353 · prototype

```
int webrtc::JsepTransportController::GetRtpAbsSendTimeHeaderExtensionId(const cricket::ContentInfo & content_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019121"></a>

## webrtc::JsepTransportController::GetJsepTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 360 · prototype

```
const cricket::JsepTransport * webrtc::JsepTransportController::GetJsepTransportForMid(const std::string & mid) const
```

Комментарий исходника

```
This method takes the BUNDLE group into account. If the JsepTransport is
destroyed because of BUNDLE, it would return the transport which other
transports are bundled on (In current implementation, it is the first
content in the BUNDLE group).
```

<a id="sym-2019122"></a>

## webrtc::JsepTransportController::GetJsepTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 362 · prototype

```
cricket::JsepTransport * webrtc::JsepTransportController::GetJsepTransportForMid(const std::string & mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019123"></a>

## webrtc::JsepTransportController::GetJsepTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 364 · prototype

```
const cricket::JsepTransport * webrtc::JsepTransportController::GetJsepTransportForMid(absl::string_view mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019124"></a>

## webrtc::JsepTransportController::GetJsepTransportForMid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 366 · prototype

```
cricket::JsepTransport * webrtc::JsepTransportController::GetJsepTransportForMid(absl::string_view mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019125"></a>

## webrtc::JsepTransportController::GetJsepTransportByName

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 371 · prototype

```
const cricket::JsepTransport * webrtc::JsepTransportController::GetJsepTransportByName(const std::string & transport_name) const
```

Комментарий исходника

```
Get the JsepTransport without considering the BUNDLE group. Return nullptr
if the JsepTransport is destroyed.
```

<a id="sym-2019126"></a>

## webrtc::JsepTransportController::GetJsepTransportByName

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 373 · prototype

```
cricket::JsepTransport * webrtc::JsepTransportController::GetJsepTransportByName(const std::string & transport_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019127"></a>

## webrtc::JsepTransportController::MaybeCreateJsepTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 380 · prototype

```
RTCError webrtc::JsepTransportController::MaybeCreateJsepTransport(bool local,const cricket::ContentInfo & content_info,const cricket::SessionDescription & description)
```

Комментарий исходника

```
Creates jsep transport. Noop if transport is already created.
Transport is created either during SetLocalDescription (`local` == true) or
during SetRemoteDescription (`local` == false). Passing `local` helps to
differentiate initiator (caller) from answerer (callee).
```

<a id="sym-2019128"></a>

## webrtc::JsepTransportController::DestroyAllJsepTransports_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 386 · prototype

```
void webrtc::JsepTransportController::DestroyAllJsepTransports_n()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019129"></a>

## webrtc::JsepTransportController::SetIceRole_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 388 · prototype

```
void webrtc::JsepTransportController::SetIceRole_n(cricket::IceRole ice_role)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019130"></a>

## webrtc::JsepTransportController::DetermineIceRole

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 390 · prototype

```
cricket::IceRole webrtc::JsepTransportController::DetermineIceRole(cricket::JsepTransport * jsep_transport,const cricket::TransportInfo & transport_info,SdpType type,bool local)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019131"></a>

## webrtc::JsepTransportController::CreateDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 396 · prototype

```
std::unique_ptr<cricket::DtlsTransportInternal> webrtc::JsepTransportController::CreateDtlsTransport(const cricket::ContentInfo & content_info,cricket::IceTransportInternal * ice)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019132"></a>

## webrtc::JsepTransportController::CreateIceTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 399 · prototype

```
rtc::scoped_refptr<webrtc::IceTransportInterface> webrtc::JsepTransportController::CreateIceTransport(const std::string & transport_name,bool rtcp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019133"></a>

## webrtc::JsepTransportController::CreateUnencryptedRtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 403 · prototype

```
std::unique_ptr<webrtc::RtpTransport> webrtc::JsepTransportController::CreateUnencryptedRtpTransport(const std::string & transport_name,rtc::PacketTransportInternal * rtp_packet_transport,rtc::PacketTransportInternal * rtcp_packet_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019134"></a>

## webrtc::JsepTransportController::CreateSdesTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 407 · prototype

```
std::unique_ptr<webrtc::SrtpTransport> webrtc::JsepTransportController::CreateSdesTransport(const std::string & transport_name,cricket::DtlsTransportInternal * rtp_dtls_transport,cricket::DtlsTransportInternal * rtcp_dtls_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019135"></a>

## webrtc::JsepTransportController::CreateDtlsSrtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 411 · prototype

```
std::unique_ptr<webrtc::DtlsSrtpTransport> webrtc::JsepTransportController::CreateDtlsSrtpTransport(const std::string & transport_name,cricket::DtlsTransportInternal * rtp_dtls_transport,cricket::DtlsTransportInternal * rtcp_dtls_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019136"></a>

## webrtc::JsepTransportController::GetDtlsTransports

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 419 · prototype

```
std::vector<cricket::DtlsTransportInternal * > webrtc::JsepTransportController::GetDtlsTransports()
```

Комментарий исходника

```
Collect all the DtlsTransports, including RTP and RTCP, from the
JsepTransports, including those not mapped to a MID because they are being
kept alive in case of rollback.
```

<a id="sym-2019137"></a>

## webrtc::JsepTransportController::GetActiveDtlsTransports

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 423 · prototype

```
std::vector<cricket::DtlsTransportInternal * > webrtc::JsepTransportController::GetActiveDtlsTransports()
```

Комментарий исходника

```
Same as the above, but doesn't include rollback transports.
JsepTransportController can iterate all the DtlsTransports and update the
aggregate states.
```

<a id="sym-2019138"></a>

## webrtc::JsepTransportController::OnTransportWritableState_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 426 · prototype

```
void webrtc::JsepTransportController::OnTransportWritableState_n(rtc::PacketTransportInternal * transport)
```

Комментарий исходника

```
Handlers for signals from Transport.
```

<a id="sym-2019139"></a>

## webrtc::JsepTransportController::OnTransportReceivingState_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 428 · prototype

```
void webrtc::JsepTransportController::OnTransportReceivingState_n(rtc::PacketTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019140"></a>

## webrtc::JsepTransportController::OnTransportGatheringState_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 430 · prototype

```
void webrtc::JsepTransportController::OnTransportGatheringState_n(cricket::IceTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019141"></a>

## webrtc::JsepTransportController::OnTransportCandidateGathered_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 432 · prototype

```
void webrtc::JsepTransportController::OnTransportCandidateGathered_n(cricket::IceTransportInternal * transport,const cricket::Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019142"></a>

## webrtc::JsepTransportController::OnTransportCandidateError_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 435 · prototype

```
void webrtc::JsepTransportController::OnTransportCandidateError_n(cricket::IceTransportInternal * transport,const cricket::IceCandidateErrorEvent & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019143"></a>

## webrtc::JsepTransportController::OnTransportCandidatesRemoved_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 438 · prototype

```
void webrtc::JsepTransportController::OnTransportCandidatesRemoved_n(cricket::IceTransportInternal * transport,const cricket::Candidates & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019144"></a>

## webrtc::JsepTransportController::OnTransportRoleConflict_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 441 · prototype

```
void webrtc::JsepTransportController::OnTransportRoleConflict_n(cricket::IceTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019145"></a>

## webrtc::JsepTransportController::OnTransportStateChanged_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 443 · prototype

```
void webrtc::JsepTransportController::OnTransportStateChanged_n(cricket::IceTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019146"></a>

## webrtc::JsepTransportController::OnTransportCandidatePairChanged_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 445 · prototype

```
void webrtc::JsepTransportController::OnTransportCandidatePairChanged_n(const cricket::CandidatePairChangeEvent & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019147"></a>

## webrtc::JsepTransportController::UpdateAggregateStates_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 448 · prototype

```
void webrtc::JsepTransportController::UpdateAggregateStates_n()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019148"></a>

## webrtc::JsepTransportController::OnRtcpPacketReceived_n

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 450 · prototype

```
void webrtc::JsepTransportController::OnRtcpPacketReceived_n(rtc::CopyOnWriteBuffer * packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019149"></a>

## webrtc::JsepTransportController::OnDtlsHandshakeError

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 454 · prototype

```
void webrtc::JsepTransportController::OnDtlsHandshakeError(rtc::SSLHandshakeError error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019150"></a>

## webrtc::JsepTransportController::OnTransportChanged

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 456 · prototype

```
bool webrtc::JsepTransportController::OnTransportChanged(const std::string & mid,cricket::JsepTransport * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019151"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 463 · prototype

```
JsepTransportCollection transports_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019152"></a>

## webrtc::JsepTransportController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport_controller.h, строка 477 · prototype

```
bool active_reset_srtp_params_ webrtc::JsepTransportController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019153"></a>

## webrtc::IceCandidateTypeToStatsType

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 48 · prototype

```
const char * webrtc::IceCandidateTypeToStatsType(const std::string & candidate_type)
```

Комментарий исходника

```
Conversion function to convert candidate type string to the corresponding one
from  enum RTCStatsIceCandidateType.
```

<a id="sym-2019154"></a>

## webrtc::AdapterTypeToStatsType

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 53 · prototype

```
const char * webrtc::AdapterTypeToStatsType(rtc::AdapterType type)
```

Комментарий исходника

```
Conversion function to convert adapter type to report string which are more
fitting to the general style of http://w3c.github.io/webrtc-stats. This is
only used by stats collector.
```

<a id="sym-2019155"></a>

## webrtc::LegacyStatsCollector::LegacyStatsCollector

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 62 · prototype

```
webrtc::LegacyStatsCollector::LegacyStatsCollector(PeerConnectionInternal * pc)
```

Комментарий исходника

```
The caller is responsible for ensuring that the pc outlives the
LegacyStatsCollector instance.
```

<a id="sym-2019156"></a>

## webrtc::LegacyStatsCollector::~LegacyStatsCollector

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 63 · prototype

```
webrtc::LegacyStatsCollector::~LegacyStatsCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019157"></a>

## webrtc::LegacyStatsCollector::AddStream

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 67 · prototype

```
void webrtc::LegacyStatsCollector::AddStream(MediaStreamInterface * stream)
```

Комментарий исходника

```
Adds a MediaStream with tracks that can be used as a `selector` in a call
to GetStats.
```

<a id="sym-2019158"></a>

## webrtc::LegacyStatsCollector::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 68 · prototype

```
void webrtc::LegacyStatsCollector::AddTrack(MediaStreamTrackInterface * track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019159"></a>

## webrtc::LegacyStatsCollector::AddLocalAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 71 · prototype

```
void webrtc::LegacyStatsCollector::AddLocalAudioTrack(AudioTrackInterface * audio_track,uint32_t ssrc)
```

Комментарий исходника

```
Adds a local audio track that is used for getting some voice statistics.
```

<a id="sym-2019160"></a>

## webrtc::LegacyStatsCollector::RemoveLocalAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 76 · prototype

```
void webrtc::LegacyStatsCollector::RemoveLocalAudioTrack(AudioTrackInterface * audio_track,uint32_t ssrc)
```

Комментарий исходника

```
Removes a local audio tracks that is used for getting some voice
statistics.
```

<a id="sym-2019161"></a>

## webrtc::LegacyStatsCollector::UpdateStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 80 · prototype

```
void webrtc::LegacyStatsCollector::UpdateStats(PeerConnectionInterface::StatsOutputLevel level)
```

Комментарий исходника

```
Gather statistics from the session and store them for future use.
```

<a id="sym-2019162"></a>

## webrtc::LegacyStatsCollector::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 90 · prototype

```
void webrtc::LegacyStatsCollector::GetStats(MediaStreamTrackInterface * track,StatsReports * reports)
```

Комментарий исходника

```
Gets a StatsReports of the last collected stats. Note that UpdateStats must
be called before this function to get the most recent stats. `selector` is
a track label or empty string. The most recent reports are stored in
`reports`.
TODO(tommi): Change this contract to accept a callback object instead
of filling in `reports`.  As is, there's a requirement that the caller
uses `reports` immediately without allowing any async activity on
the thread (message handling etc) and then discard the results.
```

<a id="sym-2019163"></a>

## webrtc::LegacyStatsCollector::PrepareReport

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 95 · prototype

```
StatsReport * webrtc::LegacyStatsCollector::PrepareReport(bool local,uint32_t ssrc,const std::string & track_id,const StatsReport::Id & transport_id,StatsReport::Direction direction)
```

Комментарий исходника

```
Prepare a local or remote SSRC report for the given ssrc. Used internally
in the ExtractStatsFromList template.
```

<a id="sym-2019164"></a>

## webrtc::LegacyStatsCollector::PrepareADMReport

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 101 · prototype

```
StatsReport * webrtc::LegacyStatsCollector::PrepareADMReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019165"></a>

## webrtc::LegacyStatsCollector::IsValidTrack

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 104 · prototype

```
bool webrtc::LegacyStatsCollector::IsValidTrack(const std::string & track_id)
```

Комментарий исходника

```
A track is invalid if there is no report data for it.
```

<a id="sym-2019166"></a>

## webrtc::LegacyStatsCollector::InvalidateCache

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 110 · prototype

```
void webrtc::LegacyStatsCollector::InvalidateCache()
```

Комментарий исходника

```
Reset the internal cache timestamp to force an update of the stats next
time UpdateStats() is called. This call needs to be made on the signaling
thread and should be made every time configuration changes that affect
stats have been made.
```

<a id="sym-2019167"></a>

## webrtc::LegacyStatsCollector::UseStandardBytesStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 112 · function

```
bool webrtc::LegacyStatsCollector::UseStandardBytesStats() const
```

AST · строки 112–112

```
112 Возвращает use_standard_bytes_stats_
```

<a id="sym-2019168"></a>

## webrtc::LegacyStatsCollector::TransportStats::TransportStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 120 · prototype

```
webrtc::LegacyStatsCollector::TransportStats::TransportStats()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2019169"></a>

## webrtc::LegacyStatsCollector::TransportStats::TransportStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 121 · function

```
webrtc::LegacyStatsCollector::TransportStats::TransportStats(std::string transport_name,cricket::TransportStats transport_stats)
```

AST · строки 121–123

```
123 Инициализирует — : name(std::move(transport_name)), stats(std::move(transport_stats))
123 Пустое тело функции.
```

<a id="sym-2019170"></a>

## webrtc::LegacyStatsCollector::TransportStats::TransportStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 124 · prototype

```
webrtc::LegacyStatsCollector::TransportStats::TransportStats(TransportStats &&)
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2019171"></a>

## webrtc::LegacyStatsCollector::TransportStats::TransportStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 125 · prototype

```
webrtc::LegacyStatsCollector::TransportStats::TransportStats(const TransportStats &)
```

Явное объявление · строки 125–125

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2019172"></a>

## webrtc::LegacyStatsCollector::SessionStats::SessionStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 134 · prototype

```
webrtc::LegacyStatsCollector::SessionStats::SessionStats()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2019173"></a>

## webrtc::LegacyStatsCollector::SessionStats::SessionStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 135 · prototype

```
webrtc::LegacyStatsCollector::SessionStats::SessionStats(SessionStats &&)
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2019174"></a>

## webrtc::LegacyStatsCollector::SessionStats::SessionStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 136 · prototype

```
webrtc::LegacyStatsCollector::SessionStats::SessionStats(const SessionStats &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2019175"></a>

## webrtc::LegacyStatsCollector::SessionStats::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 138 · prototype

```
SessionStats & webrtc::LegacyStatsCollector::SessionStats::operator =(SessionStats &&)
```

Явное объявление · строки 138–138

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2019176"></a>

## webrtc::LegacyStatsCollector::SessionStats::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 139 · prototype

```
SessionStats & webrtc::LegacyStatsCollector::SessionStats::operator =(SessionStats &)
```

Явное объявление · строки 139–139

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2019177"></a>

## webrtc::LegacyStatsCollector::GetTimeNow

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 147 · prototype

```
double webrtc::LegacyStatsCollector::GetTimeNow()
```

Комментарий исходника

```
Overridden in unit tests to fake timing.
```

<a id="sym-2019178"></a>

## webrtc::LegacyStatsCollector::CopySelectedReports

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 149 · prototype

```
bool webrtc::LegacyStatsCollector::CopySelectedReports(const std::string & selector,StatsReports * reports)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019179"></a>

## webrtc::LegacyStatsCollector::AddCandidateReport

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 153 · prototype

```
StatsReport * webrtc::LegacyStatsCollector::AddCandidateReport(const cricket::CandidateStats & candidate_stats,bool local)
```

Комментарий исходника

```
Helper method for creating IceCandidate report. `is_local` indicates
whether this candidate is local or remote.
```

<a id="sym-2019180"></a>

## webrtc::LegacyStatsCollector::AddCertificateReports

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 159 · prototype

```
StatsReport * webrtc::LegacyStatsCollector::AddCertificateReports(std::unique_ptr<rtc::SSLCertificateStats> cert_stats)
```

Комментарий исходника

```
Adds a report for this certificate and every certificate in its chain, and
returns the leaf certificate's report (`cert_stats`'s report).
```

<a id="sym-2019181"></a>

## webrtc::LegacyStatsCollector::AddConnectionInfoReport

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 162 · prototype

```
StatsReport * webrtc::LegacyStatsCollector::AddConnectionInfoReport(const std::string & content_name,int component,int connection_id,const StatsReport::Id & channel_report_id,const cricket::ConnectionInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019182"></a>

## webrtc::LegacyStatsCollector::ExtractDataInfo

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 168 · prototype

```
void webrtc::LegacyStatsCollector::ExtractDataInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019183"></a>

## webrtc::LegacyStatsCollector::ExtractSessionInfo

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 172 · prototype

```
std::map<std::string,std::string> webrtc::LegacyStatsCollector::ExtractSessionInfo()
```

Комментарий исходника

```
Returns the `transport_names_by_mid` member from the SessionStats as
gathered and used to populate the stats.
```

<a id="sym-2019184"></a>

## webrtc::LegacyStatsCollector::ExtractBweInfo

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 174 · prototype

```
void webrtc::LegacyStatsCollector::ExtractBweInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019185"></a>

## webrtc::LegacyStatsCollector::ExtractMediaInfo

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 175 · prototype

```
void webrtc::LegacyStatsCollector::ExtractMediaInfo(const std::map<std::string,std::string> & transport_names_by_mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019186"></a>

## webrtc::LegacyStatsCollector::ExtractSenderInfo

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 177 · prototype

```
void webrtc::LegacyStatsCollector::ExtractSenderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019187"></a>

## webrtc::LegacyStatsCollector::GetReport

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 178 · prototype

```
webrtc::StatsReport * webrtc::LegacyStatsCollector::GetReport(const StatsReport::StatsType & type,const std::string & id,StatsReport::Direction direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019188"></a>

## webrtc::LegacyStatsCollector::UpdateStatsFromExistingLocalAudioTracks

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 183 · prototype

```
void webrtc::LegacyStatsCollector::UpdateStatsFromExistingLocalAudioTracks(bool has_remote_tracks)
```

Комментарий исходника

```
Helper method to get stats from the local audio tracks.
```

<a id="sym-2019189"></a>

## webrtc::LegacyStatsCollector::UpdateReportFromAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 184 · prototype

```
void webrtc::LegacyStatsCollector::UpdateReportFromAudioTrack(AudioTrackInterface * track,StatsReport * report,bool has_remote_tracks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019190"></a>

## webrtc::LegacyStatsCollector::UpdateTrackReports

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 189 · prototype

```
void webrtc::LegacyStatsCollector::UpdateTrackReports()
```

Комментарий исходника

```
Helper method to update the timestamp of track records.
```

<a id="sym-2019191"></a>

## webrtc::LegacyStatsCollector::ExtractSessionInfo_n

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 191 · prototype

```
SessionStats webrtc::LegacyStatsCollector::ExtractSessionInfo_n(const std::vector<rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>>> & transceivers,absl::optional<std::string> sctp_transport_name,absl::optional<std::string> sctp_mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019192"></a>

## webrtc::LegacyStatsCollector::ExtractSessionInfo_s

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector.h, строка 196 · prototype

```
void webrtc::LegacyStatsCollector::ExtractSessionInfo_s(SessionStats & session_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019193"></a>

## webrtc::LegacyStatsCollectorInterface::~LegacyStatsCollectorInterface

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector_interface.h, строка 27 · function

```
webrtc::LegacyStatsCollectorInterface::~LegacyStatsCollectorInterface()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2019194"></a>

## webrtc::LegacyStatsCollectorInterface::AddLocalAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector_interface.h, строка 30 · prototype

```
void webrtc::LegacyStatsCollectorInterface::AddLocalAudioTrack(AudioTrackInterface * audio_track,uint32_t ssrc)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019195"></a>

## webrtc::LegacyStatsCollectorInterface::RemoveLocalAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector_interface.h, строка 35 · prototype

```
void webrtc::LegacyStatsCollectorInterface::RemoveLocalAudioTrack(AudioTrackInterface * audio_track,uint32_t ssrc)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019196"></a>

## webrtc::LegacyStatsCollectorInterface::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/legacy_stats_collector_interface.h, строка 37 · prototype

```
void webrtc::LegacyStatsCollectorInterface::GetStats(MediaStreamTrackInterface * track,StatsReports * reports)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019197"></a>

## webrtc::LocalAudioSource::Create

Source/ThirdParty/WebRTC/5414/Include/pc/local_audio_source.h, строка 27 · prototype

```
rtc::scoped_refptr<LocalAudioSource> webrtc::LocalAudioSource::Create(const cricket::AudioOptions * audio_options)
```

Комментарий исходника

```
Creates an instance of LocalAudioSource.
```

<a id="sym-2019198"></a>

## webrtc::LocalAudioSource::state

Source/ThirdParty/WebRTC/5414/Include/pc/local_audio_source.h, строка 30 · function

```
SourceState webrtc::LocalAudioSource::state() const
```

AST · строки 30–30

```
30 Возвращает kLive
```

<a id="sym-2019199"></a>

## webrtc::LocalAudioSource::remote

Source/ThirdParty/WebRTC/5414/Include/pc/local_audio_source.h, строка 31 · function

```
bool webrtc::LocalAudioSource::remote() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-2019200"></a>

## webrtc::LocalAudioSource::options

Source/ThirdParty/WebRTC/5414/Include/pc/local_audio_source.h, строка 33 · function

```
const cricket::AudioOptions webrtc::LocalAudioSource::options() const
```

AST · строки 33–33

```
33 Возвращает options_
```

<a id="sym-2019201"></a>

## webrtc::LocalAudioSource::AddSink

Source/ThirdParty/WebRTC/5414/Include/pc/local_audio_source.h, строка 35 · function

```
void webrtc::LocalAudioSource::AddSink(AudioTrackSinkInterface * sink)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-2019202"></a>

## webrtc::LocalAudioSource::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/pc/local_audio_source.h, строка 36 · function

```
void webrtc::LocalAudioSource::RemoveSink(AudioTrackSinkInterface * sink)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2019203"></a>

## webrtc::LocalAudioSource::LocalAudioSource

Source/ThirdParty/WebRTC/5414/Include/pc/local_audio_source.h, строка 39 · function

```
webrtc::LocalAudioSource::LocalAudioSource()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-2019204"></a>

## webrtc::LocalAudioSource::~LocalAudioSource

Source/ThirdParty/WebRTC/5414/Include/pc/local_audio_source.h, строка 40 · function

```
webrtc::LocalAudioSource::~LocalAudioSource()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-2019205"></a>

## webrtc::LocalAudioSource::Initialize

Source/ThirdParty/WebRTC/5414/Include/pc/local_audio_source.h, строка 43 · prototype

```
void webrtc::LocalAudioSource::Initialize(const cricket::AudioOptions * audio_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019206"></a>

## cricket::IsRtpProtocol

Source/ThirdParty/WebRTC/5414/Include/pc/media_protocol_names.h, строка 31 · prototype

```
bool cricket::IsRtpProtocol(absl::string_view protocol)
```

Комментарий исходника

```
Returns true if the given media section protocol indicates use of RTP.
```

<a id="sym-2019207"></a>

## cricket::IsSctpProtocol

Source/ThirdParty/WebRTC/5414/Include/pc/media_protocol_names.h, строка 33 · prototype

```
bool cricket::IsSctpProtocol(absl::string_view protocol)
```

Комментарий исходника

```
Returns true if the given media section protocol indicates use of SCTP.
```

<a id="sym-2019208"></a>

## cricket::IsPlainSctp

Source/ThirdParty/WebRTC/5414/Include/pc/media_protocol_names.h, строка 36 · prototype

```
bool cricket::IsPlainSctp(absl::string_view protocol)
```

Комментарий исходника

```
Returns true if the given media protocol is unencrypted SCTP
```

<a id="sym-2019209"></a>

## cricket::IsDtlsSctp

Source/ThirdParty/WebRTC/5414/Include/pc/media_protocol_names.h, строка 38 · prototype

```
bool cricket::IsDtlsSctp(absl::string_view protocol)
```

Комментарий исходника

```
Returns true if the given media protocol is encrypted SCTP
```

<a id="sym-2019210"></a>

## cricket::IsPlainRtp

Source/ThirdParty/WebRTC/5414/Include/pc/media_protocol_names.h, строка 41 · prototype

```
bool cricket::IsPlainRtp(absl::string_view protocol)
```

Комментарий исходника

```
Returns true if the given media protocol is unencrypted RTP
```

<a id="sym-2019211"></a>

## cricket::IsDtlsRtp

Source/ThirdParty/WebRTC/5414/Include/pc/media_protocol_names.h, строка 43 · prototype

```
bool cricket::IsDtlsRtp(absl::string_view protocol)
```

Комментарий исходника

```
Returns true if the given media protocol is encrypted RTP
```

<a id="sym-2019212"></a>

## cricket::MediaDescriptionOptions::MediaDescriptionOptions

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 68 · function

```
cricket::MediaDescriptionOptions::MediaDescriptionOptions(MediaType type,const std::string & mid,webrtc::RtpTransceiverDirection direction,bool stopped)
```

AST · строки 68–72

```
72 Инициализирует — : type(type), mid(mid), direction(direction), stopped(stopped)
72 Пустое тело функции.
```

<a id="sym-2019213"></a>

## cricket::MediaDescriptionOptions::AddAudioSender

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 76 · prototype

```
void cricket::MediaDescriptionOptions::AddAudioSender(const std::string & track_id,const std::vector<std::string> & stream_ids)
```

Комментарий исходника

```
TODO(deadbeef): When we don't support Plan B, there will only be one
sender per media description and this can be simplified.
```

<a id="sym-2019214"></a>

## cricket::MediaDescriptionOptions::AddVideoSender

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 78 · prototype

```
void cricket::MediaDescriptionOptions::AddVideoSender(const std::string & track_id,const std::vector<std::string> & stream_ids,const std::vector<RidDescription> & rids,const SimulcastLayerList & simulcast_layers,int num_sim_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019215"></a>

## cricket::MediaDescriptionOptions::AddSenderInternal

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 97 · prototype

```
void cricket::MediaDescriptionOptions::AddSenderInternal(const std::string & track_id,const std::vector<std::string> & stream_ids,const std::vector<RidDescription> & rids,const SimulcastLayerList & simulcast_layers,int num_sim_layers)
```

Комментарий исходника

```
Doesn't DCHECK on `type`.
```

<a id="sym-2019216"></a>

## cricket::MediaSessionOptions::MediaSessionOptions

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 109 · function

```
cricket::MediaSessionOptions::MediaSessionOptions()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-2019217"></a>

## cricket::MediaSessionOptions::has_audio

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 111 · function

```
bool cricket::MediaSessionOptions::has_audio() const
```

Возвращает результат HasMediaDescription с аргументами MEDIA_TYPE_AUDIO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает HasMediaDescription(MEDIA_TYPE_AUDIO)
```

<a id="sym-2019218"></a>

## cricket::MediaSessionOptions::has_video

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 112 · function

```
bool cricket::MediaSessionOptions::has_video() const
```

Возвращает результат HasMediaDescription с аргументами MEDIA_TYPE_VIDEO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает HasMediaDescription(MEDIA_TYPE_VIDEO)
```

<a id="sym-2019219"></a>

## cricket::MediaSessionOptions::has_data

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 113 · function

```
bool cricket::MediaSessionOptions::has_data() const
```

Возвращает результат HasMediaDescription с аргументами MEDIA_TYPE_DATA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает HasMediaDescription(MEDIA_TYPE_DATA)
```

<a id="sym-2019220"></a>

## cricket::MediaSessionOptions::HasMediaDescription

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 115 · prototype

```
bool cricket::MediaSessionOptions::HasMediaDescription(MediaType type) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 111](symbols-2020.md#sym-2019217) · [строка 112](symbols-2020.md#sym-2019218) · [строка 113](symbols-2020.md#sym-2019219)

<a id="sym-2019221"></a>

## cricket::MediaSessionDescriptionFactory::MediaSessionDescriptionFactory

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 148 · prototype

```
cricket::MediaSessionDescriptionFactory::MediaSessionDescriptionFactory(const TransportDescriptionFactory * factory,rtc::UniqueRandomIdGenerator * ssrc_generator)
```

Комментарий исходника

```
Simple constructor that does not set any configuration for the factory.
When using this constructor, the methods below can be used to set the
configuration.
The TransportDescriptionFactory and the UniqueRandomIdGenerator are not
owned by MediaSessionDescriptionFactory, so they must be kept alive by the
user of this class.
```

<a id="sym-2019222"></a>

## cricket::MediaSessionDescriptionFactory::MediaSessionDescriptionFactory

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 152 · prototype

```
cricket::MediaSessionDescriptionFactory::MediaSessionDescriptionFactory(cricket::MediaEngineInterface * media_engine,bool rtx_enabled,rtc::UniqueRandomIdGenerator * ssrc_generator,const TransportDescriptionFactory * factory)
```

Комментарий исходника

```
This helper automatically sets up the factory to get its configuration
from the specified MediaEngine
```

<a id="sym-2019223"></a>

## cricket::MediaSessionDescriptionFactory::audio_sendrecv_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 157 · prototype

```
const AudioCodecs & cricket::MediaSessionDescriptionFactory::audio_sendrecv_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019224"></a>

## cricket::MediaSessionDescriptionFactory::audio_send_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 158 · prototype

```
const AudioCodecs & cricket::MediaSessionDescriptionFactory::audio_send_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019225"></a>

## cricket::MediaSessionDescriptionFactory::audio_recv_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 159 · prototype

```
const AudioCodecs & cricket::MediaSessionDescriptionFactory::audio_recv_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019226"></a>

## cricket::MediaSessionDescriptionFactory::set_audio_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 160 · prototype

```
void cricket::MediaSessionDescriptionFactory::set_audio_codecs(const AudioCodecs & send_codecs,const AudioCodecs & recv_codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019227"></a>

## cricket::MediaSessionDescriptionFactory::video_sendrecv_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 162 · prototype

```
const VideoCodecs & cricket::MediaSessionDescriptionFactory::video_sendrecv_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019228"></a>

## cricket::MediaSessionDescriptionFactory::video_send_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 163 · prototype

```
const VideoCodecs & cricket::MediaSessionDescriptionFactory::video_send_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019229"></a>

## cricket::MediaSessionDescriptionFactory::video_recv_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 164 · prototype

```
const VideoCodecs & cricket::MediaSessionDescriptionFactory::video_recv_codecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019230"></a>

## cricket::MediaSessionDescriptionFactory::set_video_codecs

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 165 · prototype

```
void cricket::MediaSessionDescriptionFactory::set_video_codecs(const VideoCodecs & send_codecs,const VideoCodecs & recv_codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019231"></a>

## cricket::MediaSessionDescriptionFactory::filtered_rtp_header_extensions

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 167 · prototype

```
RtpHeaderExtensions cricket::MediaSessionDescriptionFactory::filtered_rtp_header_extensions(RtpHeaderExtensions extensions) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019232"></a>

## cricket::MediaSessionDescriptionFactory::secure

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 169 · function

```
SecurePolicy cricket::MediaSessionDescriptionFactory::secure() const
```

AST · строки 169–169

```
169 Возвращает secure_
```

<a id="sym-2019233"></a>

## cricket::MediaSessionDescriptionFactory::set_secure

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 170 · function

```
void cricket::MediaSessionDescriptionFactory::set_secure(SecurePolicy s)
```

Выполняет присваивание secure_ из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–170

```
170 Записывает в secure_ значение s
```

<a id="sym-2019234"></a>

## cricket::MediaSessionDescriptionFactory::set_enable_encrypted_rtp_header_extensions

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 172 · function

```
void cricket::MediaSessionDescriptionFactory::set_enable_encrypted_rtp_header_extensions(bool enable)
```

Выполняет присваивание enable_encrypted_rtp_header_extensions_ из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–174

```
173 Записывает в enable_encrypted_rtp_header_extensions_ значение enable
```

<a id="sym-2019235"></a>

## cricket::MediaSessionDescriptionFactory::set_is_unified_plan

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 176 · function

```
void cricket::MediaSessionDescriptionFactory::set_is_unified_plan(bool is_unified_plan)
```

Выполняет присваивание is_unified_plan_ из is_unified_plan. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–178

```
177 Записывает в is_unified_plan_ значение is_unified_plan
```

<a id="sym-2019236"></a>

## cricket::MediaSessionDescriptionFactory::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 180 · prototype

```
std::unique_ptr<SessionDescription> cricket::MediaSessionDescriptionFactory::CreateOffer(const MediaSessionOptions & options,const SessionDescription * current_description) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019237"></a>

## cricket::MediaSessionDescriptionFactory::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 183 · prototype

```
std::unique_ptr<SessionDescription> cricket::MediaSessionDescriptionFactory::CreateAnswer(const SessionDescription * offer,const MediaSessionOptions & options,const SessionDescription * current_description) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019238"></a>

## cricket::MediaSessionDescriptionFactory::GetAudioCodecsForOffer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 194 · prototype

```
const AudioCodecs & cricket::MediaSessionDescriptionFactory::GetAudioCodecsForOffer(const webrtc::RtpTransceiverDirection & direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019239"></a>

## cricket::MediaSessionDescriptionFactory::GetAudioCodecsForAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 196 · prototype

```
const AudioCodecs & cricket::MediaSessionDescriptionFactory::GetAudioCodecsForAnswer(const webrtc::RtpTransceiverDirection & offer,const webrtc::RtpTransceiverDirection & answer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019240"></a>

## cricket::MediaSessionDescriptionFactory::GetVideoCodecsForOffer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 199 · prototype

```
const VideoCodecs & cricket::MediaSessionDescriptionFactory::GetVideoCodecsForOffer(const webrtc::RtpTransceiverDirection & direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019241"></a>

## cricket::MediaSessionDescriptionFactory::GetVideoCodecsForAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 201 · prototype

```
const VideoCodecs & cricket::MediaSessionDescriptionFactory::GetVideoCodecsForAnswer(const webrtc::RtpTransceiverDirection & offer,const webrtc::RtpTransceiverDirection & answer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019242"></a>

## cricket::MediaSessionDescriptionFactory::GetCodecsForOffer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 204 · prototype

```
void cricket::MediaSessionDescriptionFactory::GetCodecsForOffer(const std::vector<const ContentInfo * > & current_active_contents,AudioCodecs * audio_codecs,VideoCodecs * video_codecs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019243"></a>

## cricket::MediaSessionDescriptionFactory::GetCodecsForAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 208 · prototype

```
void cricket::MediaSessionDescriptionFactory::GetCodecsForAnswer(const std::vector<const ContentInfo * > & current_active_contents,const SessionDescription & remote_offer,AudioCodecs * audio_codecs,VideoCodecs * video_codecs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019244"></a>

## cricket::MediaSessionDescriptionFactory::GetOfferedRtpHeaderExtensionsWithIds

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 213 · prototype

```
AudioVideoRtpHeaderExtensions cricket::MediaSessionDescriptionFactory::GetOfferedRtpHeaderExtensionsWithIds(const std::vector<const ContentInfo * > & current_active_contents,bool extmap_allow_mixed,const std::vector<MediaDescriptionOptions> & media_description_options) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019245"></a>

## cricket::MediaSessionDescriptionFactory::AddTransportOffer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 218 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddTransportOffer(const std::string & content_name,const TransportOptions & transport_options,const SessionDescription * current_desc,SessionDescription * offer,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019246"></a>

## cricket::MediaSessionDescriptionFactory::CreateTransportAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 224 · prototype

```
std::unique_ptr<TransportDescription> cricket::MediaSessionDescriptionFactory::CreateTransportAnswer(const std::string & content_name,const SessionDescription * offer_desc,const TransportOptions & transport_options,const SessionDescription * current_desc,bool require_transport_attributes,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019247"></a>

## cricket::MediaSessionDescriptionFactory::AddTransportAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 232 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddTransportAnswer(const std::string & content_name,const TransportDescription & transport_desc,SessionDescription * answer_desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019248"></a>

## cricket::MediaSessionDescriptionFactory::AddAudioContentForOffer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 240 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddAudioContentForOffer(const MediaDescriptionOptions & media_description_options,const MediaSessionOptions & session_options,const ContentInfo * current_content,const SessionDescription * current_description,const RtpHeaderExtensions & audio_rtp_extensions,const AudioCodecs & audio_codecs,StreamParamsVec * current_streams,SessionDescription * desc,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019249"></a>

## cricket::MediaSessionDescriptionFactory::AddVideoContentForOffer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 251 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddVideoContentForOffer(const MediaDescriptionOptions & media_description_options,const MediaSessionOptions & session_options,const ContentInfo * current_content,const SessionDescription * current_description,const RtpHeaderExtensions & video_rtp_extensions,const VideoCodecs & video_codecs,StreamParamsVec * current_streams,SessionDescription * desc,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019250"></a>

## cricket::MediaSessionDescriptionFactory::AddDataContentForOffer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 262 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddDataContentForOffer(const MediaDescriptionOptions & media_description_options,const MediaSessionOptions & session_options,const ContentInfo * current_content,const SessionDescription * current_description,StreamParamsVec * current_streams,SessionDescription * desc,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019251"></a>

## cricket::MediaSessionDescriptionFactory::AddUnsupportedContentForOffer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 271 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddUnsupportedContentForOffer(const MediaDescriptionOptions & media_description_options,const MediaSessionOptions & session_options,const ContentInfo * current_content,const SessionDescription * current_description,SessionDescription * desc,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019252"></a>

## cricket::MediaSessionDescriptionFactory::AddAudioContentForAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 279 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddAudioContentForAnswer(const MediaDescriptionOptions & media_description_options,const MediaSessionOptions & session_options,const ContentInfo * offer_content,const SessionDescription * offer_description,const ContentInfo * current_content,const SessionDescription * current_description,const TransportInfo * bundle_transport,const AudioCodecs & audio_codecs,const RtpHeaderExtensions & default_audio_rtp_header_extensions,StreamParamsVec * current_streams,SessionDescription * answer,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019253"></a>

## cricket::MediaSessionDescriptionFactory::AddVideoContentForAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 293 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddVideoContentForAnswer(const MediaDescriptionOptions & media_description_options,const MediaSessionOptions & session_options,const ContentInfo * offer_content,const SessionDescription * offer_description,const ContentInfo * current_content,const SessionDescription * current_description,const TransportInfo * bundle_transport,const VideoCodecs & video_codecs,const RtpHeaderExtensions & default_video_rtp_header_extensions,StreamParamsVec * current_streams,SessionDescription * answer,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019254"></a>

## cricket::MediaSessionDescriptionFactory::AddDataContentForAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 307 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddDataContentForAnswer(const MediaDescriptionOptions & media_description_options,const MediaSessionOptions & session_options,const ContentInfo * offer_content,const SessionDescription * offer_description,const ContentInfo * current_content,const SessionDescription * current_description,const TransportInfo * bundle_transport,StreamParamsVec * current_streams,SessionDescription * answer,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019255"></a>

## cricket::MediaSessionDescriptionFactory::AddUnsupportedContentForAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 319 · prototype

```
bool cricket::MediaSessionDescriptionFactory::AddUnsupportedContentForAnswer(const MediaDescriptionOptions & media_description_options,const MediaSessionOptions & session_options,const ContentInfo * offer_content,const SessionDescription * offer_description,const ContentInfo * current_content,const SessionDescription * current_description,const TransportInfo * bundle_transport,SessionDescription * answer,IceCredentialsIterator * ice_credentials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019256"></a>

## cricket::MediaSessionDescriptionFactory::ComputeAudioCodecsIntersectionAndUnion

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 330 · prototype

```
void cricket::MediaSessionDescriptionFactory::ComputeAudioCodecsIntersectionAndUnion()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019257"></a>

## cricket::MediaSessionDescriptionFactory::ComputeVideoCodecsIntersectionAndUnion

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 332 · prototype

```
void cricket::MediaSessionDescriptionFactory::ComputeVideoCodecsIntersectionAndUnion()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019258"></a>

## cricket::MediaSessionDescriptionFactory::ssrc_generator

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 334 · function

```
rtc::UniqueRandomIdGenerator * cricket::MediaSessionDescriptionFactory::ssrc_generator() const
```

Возвращает результат ssrc_generator_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–336

```
335 Возвращает ssrc_generator_.get()
```

<a id="sym-2019259"></a>

## cricket::IsMediaContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 362 · prototype

```
bool cricket::IsMediaContent(const ContentInfo * content)
```

Комментарий исходника

```
Convenience functions.
```

<a id="sym-2019260"></a>

## cricket::IsAudioContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 363 · prototype

```
bool cricket::IsAudioContent(const ContentInfo * content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019261"></a>

## cricket::IsVideoContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 364 · prototype

```
bool cricket::IsVideoContent(const ContentInfo * content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019262"></a>

## cricket::IsDataContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 365 · prototype

```
bool cricket::IsDataContent(const ContentInfo * content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019263"></a>

## cricket::IsUnsupportedContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 366 · prototype

```
bool cricket::IsUnsupportedContent(const ContentInfo * content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019264"></a>

## cricket::GetFirstMediaContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 367 · prototype

```
const ContentInfo * cricket::GetFirstMediaContent(const ContentInfos & contents,MediaType media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019265"></a>

## cricket::GetFirstAudioContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 369 · prototype

```
const ContentInfo * cricket::GetFirstAudioContent(const ContentInfos & contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019266"></a>

## cricket::GetFirstVideoContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 370 · prototype

```
const ContentInfo * cricket::GetFirstVideoContent(const ContentInfos & contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019267"></a>

## cricket::GetFirstDataContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 371 · prototype

```
const ContentInfo * cricket::GetFirstDataContent(const ContentInfos & contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019268"></a>

## cricket::GetFirstMediaContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 372 · prototype

```
const ContentInfo * cricket::GetFirstMediaContent(const SessionDescription * sdesc,MediaType media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019269"></a>

## cricket::GetFirstAudioContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 374 · prototype

```
const ContentInfo * cricket::GetFirstAudioContent(const SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019270"></a>

## cricket::GetFirstVideoContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 375 · prototype

```
const ContentInfo * cricket::GetFirstVideoContent(const SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019271"></a>

## cricket::GetFirstDataContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 376 · prototype

```
const ContentInfo * cricket::GetFirstDataContent(const SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019272"></a>

## cricket::GetFirstAudioContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 377 · prototype

```
const AudioContentDescription * cricket::GetFirstAudioContentDescription(const SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019273"></a>

## cricket::GetFirstVideoContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 379 · prototype

```
const VideoContentDescription * cricket::GetFirstVideoContentDescription(const SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019274"></a>

## cricket::GetFirstSctpDataContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 381 · prototype

```
const SctpDataContentDescription * cricket::GetFirstSctpDataContentDescription(const SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019275"></a>

## cricket::GetFirstMediaContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 385 · prototype

```
ContentInfo * cricket::GetFirstMediaContent(ContentInfos * contents,MediaType media_type)
```

Комментарий исходника

```
Non-const versions of the above functions.
Useful when modifying an existing description.
```

<a id="sym-2019276"></a>

## cricket::GetFirstAudioContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 386 · prototype

```
ContentInfo * cricket::GetFirstAudioContent(ContentInfos * contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019277"></a>

## cricket::GetFirstVideoContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 387 · prototype

```
ContentInfo * cricket::GetFirstVideoContent(ContentInfos * contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019278"></a>

## cricket::GetFirstDataContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 388 · prototype

```
ContentInfo * cricket::GetFirstDataContent(ContentInfos * contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019279"></a>

## cricket::GetFirstMediaContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 389 · prototype

```
ContentInfo * cricket::GetFirstMediaContent(SessionDescription * sdesc,MediaType media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019280"></a>

## cricket::GetFirstAudioContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 391 · prototype

```
ContentInfo * cricket::GetFirstAudioContent(SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019281"></a>

## cricket::GetFirstVideoContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 392 · prototype

```
ContentInfo * cricket::GetFirstVideoContent(SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019282"></a>

## cricket::GetFirstDataContent

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 393 · prototype

```
ContentInfo * cricket::GetFirstDataContent(SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019283"></a>

## cricket::GetFirstAudioContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 394 · prototype

```
AudioContentDescription * cricket::GetFirstAudioContentDescription(SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019284"></a>

## cricket::GetFirstVideoContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 396 · prototype

```
VideoContentDescription * cricket::GetFirstVideoContentDescription(SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019285"></a>

## cricket::GetFirstSctpDataContentDescription

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 398 · prototype

```
SctpDataContentDescription * cricket::GetFirstSctpDataContentDescription(SessionDescription * sdesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019286"></a>

## cricket::GetSupportedAudioSdesCryptoSuites

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 402 · prototype

```
void cricket::GetSupportedAudioSdesCryptoSuites(const webrtc::CryptoOptions & crypto_options,std::vector<int> * crypto_suites)
```

Комментарий исходника

```
Helper functions to return crypto suites used for SDES.
```

<a id="sym-2019287"></a>

## cricket::GetSupportedVideoSdesCryptoSuites

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 405 · prototype

```
void cricket::GetSupportedVideoSdesCryptoSuites(const webrtc::CryptoOptions & crypto_options,std::vector<int> * crypto_suites)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019288"></a>

## cricket::GetSupportedDataSdesCryptoSuites

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 408 · prototype

```
void cricket::GetSupportedDataSdesCryptoSuites(const webrtc::CryptoOptions & crypto_options,std::vector<int> * crypto_suites)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019289"></a>

## cricket::GetSupportedAudioSdesCryptoSuiteNames

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 411 · prototype

```
void cricket::GetSupportedAudioSdesCryptoSuiteNames(const webrtc::CryptoOptions & crypto_options,std::vector<std::string> * crypto_suite_names)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019290"></a>

## cricket::GetSupportedVideoSdesCryptoSuiteNames

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 414 · prototype

```
void cricket::GetSupportedVideoSdesCryptoSuiteNames(const webrtc::CryptoOptions & crypto_options,std::vector<std::string> * crypto_suite_names)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019291"></a>

## cricket::GetSupportedDataSdesCryptoSuiteNames

Source/ThirdParty/WebRTC/5414/Include/pc/media_session.h, строка 417 · prototype

```
void cricket::GetSupportedDataSdesCryptoSuiteNames(const webrtc::CryptoOptions & crypto_options,std::vector<std::string> * crypto_suite_names)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019292"></a>

## webrtc::MediaStream::Create

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 26 · prototype

```
rtc::scoped_refptr<MediaStream> webrtc::MediaStream::Create(const std::string & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019293"></a>

## webrtc::MediaStream::id

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 28 · function

```
std::string webrtc::MediaStream::id() const
```

AST · строки 28–28

```
28 Возвращает id_
```

<a id="sym-2019294"></a>

## webrtc::MediaStream::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 30 · prototype

```
bool webrtc::MediaStream::AddTrack(rtc::scoped_refptr<AudioTrackInterface> track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019295"></a>

## webrtc::MediaStream::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 31 · prototype

```
bool webrtc::MediaStream::AddTrack(rtc::scoped_refptr<VideoTrackInterface> track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019296"></a>

## webrtc::MediaStream::RemoveTrack

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 32 · prototype

```
bool webrtc::MediaStream::RemoveTrack(rtc::scoped_refptr<AudioTrackInterface> track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019297"></a>

## webrtc::MediaStream::RemoveTrack

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 33 · prototype

```
bool webrtc::MediaStream::RemoveTrack(rtc::scoped_refptr<VideoTrackInterface> track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019298"></a>

## webrtc::MediaStream::FindAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 34 · prototype

```
rtc::scoped_refptr<AudioTrackInterface> webrtc::MediaStream::FindAudioTrack(const std::string & track_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019299"></a>

## webrtc::MediaStream::FindVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 36 · prototype

```
rtc::scoped_refptr<VideoTrackInterface> webrtc::MediaStream::FindVideoTrack(const std::string & track_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019300"></a>

## webrtc::MediaStream::GetAudioTracks

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 39 · function

```
AudioTrackVector webrtc::MediaStream::GetAudioTracks()
```

AST · строки 39–39

```
39 Возвращает audio_tracks_
```

<a id="sym-2019301"></a>

## webrtc::MediaStream::GetVideoTracks

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 40 · function

```
VideoTrackVector webrtc::MediaStream::GetVideoTracks()
```

AST · строки 40–40

```
40 Возвращает video_tracks_
```

<a id="sym-2019302"></a>

## webrtc::MediaStream::MediaStream

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 43 · prototype

```
webrtc::MediaStream::MediaStream(const std::string & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019303"></a>

## webrtc::MediaStream::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 47 · prototype

```
bool webrtc::MediaStream::AddTrack(TrackVector * Tracks,rtc::scoped_refptr<Track> track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019304"></a>

## webrtc::MediaStream::RemoveTrack

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream.h, строка 49 · prototype

```
bool webrtc::MediaStream::RemoveTrack(TrackVector * Tracks,rtc::scoped_refptr<MediaStreamTrackInterface> track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019305"></a>

## webrtc::MediaStreamObserver::MediaStreamObserver

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream_observer.h, строка 25 · prototype

```
webrtc::MediaStreamObserver::MediaStreamObserver(MediaStreamInterface * stream,std::function<void (AudioTrackInterface *,MediaStreamInterface *)> audio_track_added_callback,std::function<void (AudioTrackInterface *,MediaStreamInterface *)> audio_track_removed_callback,std::function<void (VideoTrackInterface *,MediaStreamInterface *)> video_track_added_callback,std::function<void (VideoTrackInterface *,MediaStreamInterface *)> video_track_removed_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019306"></a>

## webrtc::MediaStreamObserver::stream

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream_observer.h, строка 37 · function

```
const MediaStreamInterface * webrtc::MediaStreamObserver::stream() const
```

Возвращает результат stream_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает stream_.get()
```

<a id="sym-2019307"></a>

## webrtc::MediaStreamObserver::OnChanged

Source/ThirdParty/WebRTC/5414/Include/pc/media_stream_observer.h, строка 39 · prototype

```
void webrtc::MediaStreamObserver::OnChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019308"></a>

## webrtc::PeerConnection::Create

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 112 · prototype

```
RTCErrorOr<rtc::scoped_refptr<PeerConnection>> webrtc::PeerConnection::Create(rtc::scoped_refptr<ConnectionContext> context,const PeerConnectionFactoryInterface::Options & options,std::unique_ptr<RtcEventLog> event_log,std::unique_ptr<Call> call,const PeerConnectionInterface::RTCConfiguration & configuration,PeerConnectionDependencies dependencies)
```

Комментарий исходника

```
Creates a PeerConnection and initializes it with the given values.
If the initialization fails, the function releases the PeerConnection
and returns nullptr.

Note that the function takes ownership of dependencies, and will
either use them or release them, whether it succeeds or fails.
```

<a id="sym-2019309"></a>

## webrtc::PeerConnection::local_streams

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 120 · prototype

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::PeerConnection::local_streams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019310"></a>

## webrtc::PeerConnection::remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 121 · prototype

```
rtc::scoped_refptr<StreamCollectionInterface> webrtc::PeerConnection::remote_streams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019311"></a>

## webrtc::PeerConnection::AddStream

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 122 · prototype

```
bool webrtc::PeerConnection::AddStream(MediaStreamInterface * local_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019312"></a>

## webrtc::PeerConnection::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 123 · prototype

```
void webrtc::PeerConnection::RemoveStream(MediaStreamInterface * local_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019313"></a>

## webrtc::PeerConnection::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 125 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::PeerConnection::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019314"></a>

## webrtc::PeerConnection::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 128 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::PeerConnection::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids,const std::vector<RtpEncodingParameters> & init_send_encodings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019315"></a>

## webrtc::PeerConnection::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 132 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::PeerConnection::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids,const std::vector<RtpEncodingParameters> * init_send_encodings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019316"></a>

## webrtc::PeerConnection::RemoveTrackOrError

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 136 · prototype

```
RTCError webrtc::PeerConnection::RemoveTrackOrError(rtc::scoped_refptr<RtpSenderInterface> sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019317"></a>

## webrtc::PeerConnection::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 139 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnection::AddTransceiver(rtc::scoped_refptr<MediaStreamTrackInterface> track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019318"></a>

## webrtc::PeerConnection::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 141 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnection::AddTransceiver(rtc::scoped_refptr<MediaStreamTrackInterface> track,const RtpTransceiverInit & init)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019319"></a>

## webrtc::PeerConnection::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 144 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnection::AddTransceiver(cricket::MediaType media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019320"></a>

## webrtc::PeerConnection::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 146 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnection::AddTransceiver(cricket::MediaType media_type,const RtpTransceiverInit & init)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019321"></a>

## webrtc::PeerConnection::CreateSender

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 150 · prototype

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::PeerConnection::CreateSender(const std::string & kind,const std::string & stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019322"></a>

## webrtc::PeerConnection::GetSenders

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 154 · prototype

```
std::vector<rtc::scoped_refptr<RtpSenderInterface>> webrtc::PeerConnection::GetSenders() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019323"></a>

## webrtc::PeerConnection::GetReceivers

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 156 · prototype

```
std::vector<rtc::scoped_refptr<RtpReceiverInterface>> webrtc::PeerConnection::GetReceivers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019324"></a>

## webrtc::PeerConnection::GetTransceivers

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 158 · prototype

```
std::vector<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnection::GetTransceivers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019325"></a>

## webrtc::PeerConnection::CreateDataChannelOrError

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 161 · prototype

```
RTCErrorOr<rtc::scoped_refptr<DataChannelInterface>> webrtc::PeerConnection::CreateDataChannelOrError(const std::string & label,const DataChannelInit * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019326"></a>

## webrtc::PeerConnection::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 165 · prototype

```
bool webrtc::PeerConnection::GetStats(StatsObserver * observer,webrtc::MediaStreamTrackInterface * track,StatsOutputLevel level)
```

Комментарий исходника

```
WARNING: LEGACY. See peerconnectioninterface.h
```

<a id="sym-2019327"></a>

## webrtc::PeerConnection::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 169 · prototype

```
void webrtc::PeerConnection::GetStats(RTCStatsCollectorCallback * callback)
```

Комментарий исходника

```
Spec-complaint GetStats(). See peerconnectioninterface.h
```

<a id="sym-2019328"></a>

## webrtc::PeerConnection::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 170 · prototype

```
void webrtc::PeerConnection::GetStats(rtc::scoped_refptr<RtpSenderInterface> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019329"></a>

## webrtc::PeerConnection::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 173 · prototype

```
void webrtc::PeerConnection::GetStats(rtc::scoped_refptr<RtpReceiverInterface> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019330"></a>

## webrtc::PeerConnection::ClearStatsCache

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 176 · prototype

```
void webrtc::PeerConnection::ClearStatsCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019331"></a>

## webrtc::PeerConnection::signaling_state

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 178 · prototype

```
SignalingState webrtc::PeerConnection::signaling_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019332"></a>

## webrtc::PeerConnection::ice_connection_state

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 180 · prototype

```
IceConnectionState webrtc::PeerConnection::ice_connection_state()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 182](symbols-2020.md#sym-2019333)

<a id="sym-2019333"></a>

## webrtc::PeerConnection::ice_connection_state_internal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 181 · function

```
IceConnectionState webrtc::PeerConnection::ice_connection_state_internal()
```

Возвращает результат ice_connection_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–183

```
182 Возвращает ice_connection_state()
```

<a id="sym-2019334"></a>

## webrtc::PeerConnection::standardized_ice_connection_state

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 184 · prototype

```
IceConnectionState webrtc::PeerConnection::standardized_ice_connection_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019335"></a>

## webrtc::PeerConnection::peer_connection_state

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 185 · prototype

```
PeerConnectionState webrtc::PeerConnection::peer_connection_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019336"></a>

## webrtc::PeerConnection::ice_gathering_state

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 186 · prototype

```
IceGatheringState webrtc::PeerConnection::ice_gathering_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019337"></a>

## webrtc::PeerConnection::can_trickle_ice_candidates

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 187 · prototype

```
absl::optional<bool> webrtc::PeerConnection::can_trickle_ice_candidates()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019338"></a>

## webrtc::PeerConnection::local_description

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 189 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnection::local_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019339"></a>

## webrtc::PeerConnection::remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 190 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnection::remote_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019340"></a>

## webrtc::PeerConnection::current_local_description

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 191 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnection::current_local_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019341"></a>

## webrtc::PeerConnection::current_remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 192 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnection::current_remote_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019342"></a>

## webrtc::PeerConnection::pending_local_description

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 194 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnection::pending_local_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019343"></a>

## webrtc::PeerConnection::pending_remote_description

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 195 · prototype

```
const SessionDescriptionInterface * webrtc::PeerConnection::pending_remote_description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019344"></a>

## webrtc::PeerConnection::RestartIce

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 198 · prototype

```
void webrtc::PeerConnection::RestartIce()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019345"></a>

## webrtc::PeerConnection::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 201 · prototype

```
void webrtc::PeerConnection::CreateOffer(CreateSessionDescriptionObserver * observer,const RTCOfferAnswerOptions & options)
```

Комментарий исходника

```
JSEP01
```

<a id="sym-2019346"></a>

## webrtc::PeerConnection::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 203 · prototype

```
void webrtc::PeerConnection::CreateAnswer(CreateSessionDescriptionObserver * observer,const RTCOfferAnswerOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019347"></a>

## webrtc::PeerConnection::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 206 · prototype

```
void webrtc::PeerConnection::SetLocalDescription(std::unique_ptr<SessionDescriptionInterface> desc,rtc::scoped_refptr<SetLocalDescriptionObserverInterface> observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019348"></a>

## webrtc::PeerConnection::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 210 · prototype

```
void webrtc::PeerConnection::SetLocalDescription(rtc::scoped_refptr<SetLocalDescriptionObserverInterface> observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019349"></a>

## webrtc::PeerConnection::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 215 · prototype

```
void webrtc::PeerConnection::SetLocalDescription(SetSessionDescriptionObserver * observer,SessionDescriptionInterface * desc)
```

Комментарий исходника

```
TODO(https://crbug.com/webrtc/11798): Delete these methods in favor of the
ones taking SetLocalDescriptionObserverInterface as argument.
```

<a id="sym-2019350"></a>

## webrtc::PeerConnection::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 217 · prototype

```
void webrtc::PeerConnection::SetLocalDescription(SetSessionDescriptionObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019351"></a>

## webrtc::PeerConnection::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 219 · prototype

```
void webrtc::PeerConnection::SetRemoteDescription(std::unique_ptr<SessionDescriptionInterface> desc,rtc::scoped_refptr<SetRemoteDescriptionObserverInterface> observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019352"></a>

## webrtc::PeerConnection::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 225 · prototype

```
void webrtc::PeerConnection::SetRemoteDescription(SetSessionDescriptionObserver * observer,SessionDescriptionInterface * desc)
```

Комментарий исходника

```
TODO(https://crbug.com/webrtc/11798): Delete this methods in favor of the
ones taking SetRemoteDescriptionObserverInterface as argument.
```

<a id="sym-2019353"></a>

## webrtc::PeerConnection::GetConfiguration

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 228 · prototype

```
PeerConnectionInterface::RTCConfiguration webrtc::PeerConnection::GetConfiguration()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019354"></a>

## webrtc::PeerConnection::SetConfiguration

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 229 · prototype

```
RTCError webrtc::PeerConnection::SetConfiguration(const PeerConnectionInterface::RTCConfiguration & configuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019355"></a>

## webrtc::PeerConnection::AddIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 231 · prototype

```
bool webrtc::PeerConnection::AddIceCandidate(const IceCandidateInterface * candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019356"></a>

## webrtc::PeerConnection::AddIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 232 · prototype

```
void webrtc::PeerConnection::AddIceCandidate(std::unique_ptr<IceCandidateInterface> candidate,std::function<void (RTCError)> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019357"></a>

## webrtc::PeerConnection::RemoveIceCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 234 · prototype

```
bool webrtc::PeerConnection::RemoveIceCandidates(const std::vector<cricket::Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019358"></a>

## webrtc::PeerConnection::SetBitrate

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 237 · prototype

```
RTCError webrtc::PeerConnection::SetBitrate(const BitrateSettings & bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019359"></a>

## webrtc::PeerConnection::SetAudioPlayout

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 239 · prototype

```
void webrtc::PeerConnection::SetAudioPlayout(bool playout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019360"></a>

## webrtc::PeerConnection::SetAudioRecording

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 240 · prototype

```
void webrtc::PeerConnection::SetAudioRecording(bool recording)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019361"></a>

## webrtc::PeerConnection::LookupDtlsTransportByMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 242 · prototype

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::PeerConnection::LookupDtlsTransportByMid(const std::string & mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019362"></a>

## webrtc::PeerConnection::LookupDtlsTransportByMidInternal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 244 · prototype

```
rtc::scoped_refptr<DtlsTransport> webrtc::PeerConnection::LookupDtlsTransportByMidInternal(const std::string & mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019363"></a>

## webrtc::PeerConnection::GetSctpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 247 · prototype

```
rtc::scoped_refptr<SctpTransportInterface> webrtc::PeerConnection::GetSctpTransport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019364"></a>

## webrtc::PeerConnection::AddAdaptationResource

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 249 · prototype

```
void webrtc::PeerConnection::AddAdaptationResource(rtc::scoped_refptr<Resource> resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019365"></a>

## webrtc::PeerConnection::StartRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 251 · prototype

```
bool webrtc::PeerConnection::StartRtcEventLog(std::unique_ptr<RtcEventLogOutput> output,int64_t output_period_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019366"></a>

## webrtc::PeerConnection::StartRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 253 · prototype

```
bool webrtc::PeerConnection::StartRtcEventLog(std::unique_ptr<RtcEventLogOutput> output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019367"></a>

## webrtc::PeerConnection::StopRtcEventLog

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 254 · prototype

```
void webrtc::PeerConnection::StopRtcEventLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019368"></a>

## webrtc::PeerConnection::Close

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 256 · prototype

```
void webrtc::PeerConnection::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019369"></a>

## webrtc::PeerConnection::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 258 · function

```
rtc::Thread * webrtc::PeerConnection::signaling_thread() const
```

Возвращает результат context_->signaling_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–260

```
259 Возвращает context_->signaling_thread()
```

<a id="sym-2019370"></a>

## webrtc::PeerConnection::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 262 · function

```
rtc::Thread * webrtc::PeerConnection::network_thread() const
```

Возвращает результат context_->network_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–264

```
263 Возвращает context_->network_thread()
```

<a id="sym-2019371"></a>

## webrtc::PeerConnection::worker_thread

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 265 · function

```
rtc::Thread * webrtc::PeerConnection::worker_thread() const
```

Возвращает результат context_->worker_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает context_->worker_thread()
```

<a id="sym-2019372"></a>

## webrtc::PeerConnection::session_id

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 267 · function

```
std::string webrtc::PeerConnection::session_id() const
```

AST · строки 267–269

```
268 Возвращает session_id_
```

<a id="sym-2019373"></a>

## webrtc::PeerConnection::initial_offerer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 271 · function

```
bool webrtc::PeerConnection::initial_offerer() const
```

AST · строки 271–274

```
272 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
273 Возвращает sdp_handler_->initial_offerer()
```

<a id="sym-2019374"></a>

## webrtc::PeerConnection::GetTransceiversInternal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 278 · function

```
std::vector<rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>>> webrtc::PeerConnection::GetTransceiversInternal() const
```

AST · строки 278–284

```
279 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
280 Если (!ConfiguredForMedia())
281   Возвращает {}
283 Возвращает rtp_manager()->transceivers()->List()
```

<a id="sym-2019375"></a>

## webrtc::PeerConnection::SignalSctpDataChannelCreated

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 286 · function

```
sigslot::signal1<SctpDataChannel * > & webrtc::PeerConnection::SignalSctpDataChannelCreated()
```

Границы Ctags · строки 286–289

```
287 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
288 Возвращает data_channel_controller_.SignalSctpDataChannelCreated()
```

<a id="sym-2019376"></a>

## webrtc::PeerConnection::GetDataChannelStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 291 · prototype

```
std::vector<DataChannelStats> webrtc::PeerConnection::GetDataChannelStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019377"></a>

## webrtc::PeerConnection::sctp_transport_name

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 293 · prototype

```
absl::optional<std::string> webrtc::PeerConnection::sctp_transport_name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019378"></a>

## webrtc::PeerConnection::sctp_mid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 294 · prototype

```
absl::optional<std::string> webrtc::PeerConnection::sctp_mid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019379"></a>

## webrtc::PeerConnection::GetPooledCandidateStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 296 · prototype

```
cricket::CandidateStatsList webrtc::PeerConnection::GetPooledCandidateStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019380"></a>

## webrtc::PeerConnection::GetTransportStatsByNames

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 297 · prototype

```
std::map<std::string,cricket::TransportStats> webrtc::PeerConnection::GetTransportStatsByNames(const std::set<std::string> & transport_names)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019381"></a>

## webrtc::PeerConnection::GetCallStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 299 · prototype

```
Call::Stats webrtc::PeerConnection::GetCallStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019382"></a>

## webrtc::PeerConnection::GetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 301 · prototype

```
bool webrtc::PeerConnection::GetLocalCertificate(const std::string & transport_name,rtc::scoped_refptr<rtc::RTCCertificate> * certificate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019383"></a>

## webrtc::PeerConnection::GetRemoteSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 304 · prototype

```
std::unique_ptr<rtc::SSLCertChain> webrtc::PeerConnection::GetRemoteSSLCertChain(const std::string & transport_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019384"></a>

## webrtc::PeerConnection::IceRestartPending

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 306 · prototype

```
bool webrtc::PeerConnection::IceRestartPending(const std::string & content_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019385"></a>

## webrtc::PeerConnection::NeedsIceRestart

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 307 · prototype

```
bool webrtc::PeerConnection::NeedsIceRestart(const std::string & content_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019386"></a>

## webrtc::PeerConnection::GetSslRole

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 308 · prototype

```
bool webrtc::PeerConnection::GetSslRole(const std::string & content_name,rtc::SSLRole * role)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019387"></a>

## webrtc::PeerConnection::NoteDataAddedEvent

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 311 · function

```
void webrtc::PeerConnection::NoteDataAddedEvent()
```

Передаёт управление NoteUsageEvent с аргументами UsageEvent::DATA_ADDED. Сам вызов записан как отдельная инструкция.

AST · строки 311–311

```
311 Вызывает NoteUsageEvent(UsageEvent::DATA_ADDED)
```

<a id="sym-2019388"></a>

## webrtc::PeerConnection::Observer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 313 · prototype

```
PeerConnectionObserver * webrtc::PeerConnection::Observer() const
```

Комментарий исходника

```
Returns the observer. Will crash on CHECK if the observer is removed.
```

<a id="sym-2019389"></a>

## webrtc::PeerConnection::IsClosed

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 314 · function

```
bool webrtc::PeerConnection::IsClosed() const
```

AST · строки 314–318

```
315 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
316 Возвращает !sdp_handler_ || sdp_handler_->signaling_state() == PeerConnectionInterface::kClosed
```

<a id="sym-2019390"></a>

## webrtc::PeerConnection::GetSctpSslRole

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 320 · prototype

```
bool webrtc::PeerConnection::GetSctpSslRole(rtc::SSLRole * role)
```

Комментарий исходника

```
Get current SSL role used by SCTP's underlying transport.
```

<a id="sym-2019391"></a>

## webrtc::PeerConnection::OnSctpDataChannelClosed

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 322 · prototype

```
void webrtc::PeerConnection::OnSctpDataChannelClosed(DataChannelInterface * channel)
```

Комментарий исходника

```
Handler for the "channel closed" signal
```

<a id="sym-2019392"></a>

## webrtc::PeerConnection::ShouldFireNegotiationNeededEvent

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 324 · prototype

```
bool webrtc::PeerConnection::ShouldFireNegotiationNeededEvent(uint32_t event_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019393"></a>

## webrtc::PeerConnection::legacy_stats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 327 · function

```
LegacyStatsCollector * webrtc::PeerConnection::legacy_stats()
```

AST · строки 327–330

```
328 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
329 Возвращает legacy_stats_.get()
```

<a id="sym-2019394"></a>

## webrtc::PeerConnection::data_channel_controller

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 331 · function

```
DataChannelController * webrtc::PeerConnection::data_channel_controller()
```

AST · строки 331–334

```
332 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
333 Возвращает &data_channel_controller_
```

<a id="sym-2019395"></a>

## webrtc::PeerConnection::dtls_enabled

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 335 · function

```
bool webrtc::PeerConnection::dtls_enabled() const
```

AST · строки 335–338

```
336 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
337 Возвращает dtls_enabled_
```

<a id="sym-2019396"></a>

## webrtc::PeerConnection::configuration

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 339 · function

```
const PeerConnectionInterface::RTCConfiguration * webrtc::PeerConnection::configuration() const
```

AST · строки 339–343

```
341 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
342 Возвращает &configuration_
```

<a id="sym-2019397"></a>

## webrtc::PeerConnection::message_handler

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 344 · function

```
PeerConnectionMessageHandler * webrtc::PeerConnection::message_handler()
```

AST · строки 344–347

```
345 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
346 Возвращает &message_handler_
```

<a id="sym-2019398"></a>

## webrtc::PeerConnection::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 349 · function

```
RtpTransmissionManager * webrtc::PeerConnection::rtp_manager()
```

Возвращает результат rtp_manager_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–349

```
349 Возвращает rtp_manager_.get()
```

<a id="sym-2019399"></a>

## webrtc::PeerConnection::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 350 · function

```
const RtpTransmissionManager * webrtc::PeerConnection::rtp_manager() const
```

Возвращает результат rtp_manager_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–352

```
351 Возвращает rtp_manager_.get()
```

<a id="sym-2019400"></a>

## webrtc::PeerConnection::transport_controller_s

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 354 · function

```
JsepTransportController * webrtc::PeerConnection::transport_controller_s()
```

AST · строки 354–357

```
355 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
356 Возвращает transport_controller_copy_
```

<a id="sym-2019401"></a>

## webrtc::PeerConnection::transport_controller_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 358 · function

```
JsepTransportController * webrtc::PeerConnection::transport_controller_n()
```

AST · строки 358–361

```
359 Вызывает RTC_DCHECK_RUN_ON(network_thread())
360 Возвращает transport_controller_.get()
```

<a id="sym-2019402"></a>

## webrtc::PeerConnection::port_allocator

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 362 · function

```
cricket::PortAllocator * webrtc::PeerConnection::port_allocator()
```

Возвращает результат port_allocator_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–364

```
363 Возвращает port_allocator_.get()
```

<a id="sym-2019403"></a>

## webrtc::PeerConnection::call_ptr

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 365 · function

```
Call * webrtc::PeerConnection::call_ptr()
```

AST · строки 365–365

```
365 Возвращает call_ptr_
```

<a id="sym-2019404"></a>

## webrtc::PeerConnection::context

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 367 · function

```
ConnectionContext * webrtc::PeerConnection::context()
```

Возвращает результат context_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает context_.get()
```

<a id="sym-2019405"></a>

## webrtc::PeerConnection::options

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 368 · function

```
const PeerConnectionFactoryInterface::Options * webrtc::PeerConnection::options() const
```

Применяет унарный оператор & к options_ и возвращает результат.

AST · строки 368–370

```
369 Возвращает &options_
```

<a id="sym-2019406"></a>

## webrtc::PeerConnection::SetIceConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 371 · prototype

```
void webrtc::PeerConnection::SetIceConnectionState(IceConnectionState new_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019407"></a>

## webrtc::PeerConnection::NoteUsageEvent

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 372 · prototype

```
void webrtc::PeerConnection::NoteUsageEvent(UsageEvent event)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 311](symbols-2020.md#sym-2019387)

<a id="sym-2019408"></a>

## webrtc::PeerConnection::AddRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 375 · prototype

```
void webrtc::PeerConnection::AddRemoteCandidate(const std::string & mid,const cricket::Candidate & candidate)
```

Комментарий исходника

```
Asynchronously adds a remote candidate on the network thread.
```

<a id="sym-2019409"></a>

## webrtc::PeerConnection::ReportSdpBundleUsage

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 379 · prototype

```
void webrtc::PeerConnection::ReportSdpBundleUsage(const SessionDescriptionInterface & remote_description)
```

Комментарий исходника

```
Report the UMA metric BundleUsage for the given remote description.
```

<a id="sym-2019410"></a>

## webrtc::PeerConnection::ReportFirstConnectUsageMetrics

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 383 · prototype

```
void webrtc::PeerConnection::ReportFirstConnectUsageMetrics()
```

Комментарий исходника

```
Report several UMA metrics on establishing the connection.
```

<a id="sym-2019411"></a>

## webrtc::PeerConnection::IsUnifiedPlan

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 391 · function

```
bool webrtc::PeerConnection::IsUnifiedPlan() const
```

AST · строки 391–394

```
392 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
393 Возвращает is_unified_plan_
```

<a id="sym-2019412"></a>

## webrtc::PeerConnection::ValidateBundleSettings

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 395 · prototype

```
bool webrtc::PeerConnection::ValidateBundleSettings(const cricket::SessionDescription * desc,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019413"></a>

## webrtc::PeerConnection::GetDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 403 · prototype

```
absl::optional<std::string> webrtc::PeerConnection::GetDataMid() const
```

Комментарий исходника

```
Returns the MID for the data section associated with the
SCTP data channel, if it has been set. If no data
channels are configured this will return nullopt.
```

<a id="sym-2019414"></a>

## webrtc::PeerConnection::SetSctpDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 405 · prototype

```
void webrtc::PeerConnection::SetSctpDataMid(const std::string & mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019415"></a>

## webrtc::PeerConnection::ResetSctpDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 407 · prototype

```
void webrtc::PeerConnection::ResetSctpDataMid()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019416"></a>

## webrtc::PeerConnection::StartSctpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 411 · prototype

```
void webrtc::PeerConnection::StartSctpTransport(int local_port,int remote_port,int max_message_size)
```

Комментарий исходника

```
Asynchronously calls SctpTransport::Start() on the network thread for
`sctp_mid()` if set. Called as part of setting the local description.
```

<a id="sym-2019417"></a>

## webrtc::PeerConnection::GetCryptoOptions

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 418 · prototype

```
CryptoOptions webrtc::PeerConnection::GetCryptoOptions()
```

Комментарий исходника

```
Returns the CryptoOptions for this PeerConnection. This will always
return the RTCConfiguration.crypto_options if set and will only default
back to the PeerConnectionFactory settings if nothing was set.
```

<a id="sym-2019418"></a>

## webrtc::PeerConnection::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 422 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnection::AddTransceiver(cricket::MediaType media_type,rtc::scoped_refptr<MediaStreamTrackInterface> track,const RtpTransceiverInit & init,bool fire_callback=true)
```

Комментарий исходника

```
Internal implementation for AddTransceiver family of methods. If
`fire_callback` is set, fires OnRenegotiationNeeded callback if successful.
```

<a id="sym-2019419"></a>

## webrtc::PeerConnection::GetRtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 429 · prototype

```
RtpTransportInternal * webrtc::PeerConnection::GetRtpTransport(const std::string & mid)
```

Комментарий исходника

```
Returns rtp transport, result can not be nullptr.
```

<a id="sym-2019420"></a>

## webrtc::PeerConnection::SrtpRequired

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 433 · prototype

```
bool webrtc::PeerConnection::SrtpRequired() const
```

Комментарий исходника

```
Returns true if SRTP (either using DTLS-SRTP or SDES) is required by
this session.
```

<a id="sym-2019421"></a>

## webrtc::PeerConnection::SetupDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 435 · prototype

```
bool webrtc::PeerConnection::SetupDataChannelTransport_n(const std::string & mid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019422"></a>

## webrtc::PeerConnection::TeardownDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 437 · prototype

```
void webrtc::PeerConnection::TeardownDataChannelTransport_n()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019423"></a>

## webrtc::PeerConnection::trials

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 439 · function

```
const FieldTrialsView & webrtc::PeerConnection::trials() const
```

Границы Ctags · строки 439–439

```
439 Возвращает *trials_
```

<a id="sym-2019424"></a>

## webrtc::PeerConnection::ConfiguredForMedia

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 441 · prototype

```
bool webrtc::PeerConnection::ConfiguredForMedia() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019425"></a>

## webrtc::PeerConnection::ReturnHistogramVeryQuicklyForTesting

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 444 · function

```
void webrtc::PeerConnection::ReturnHistogramVeryQuicklyForTesting()
```

AST · строки 444–447

```
445 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
446 Записывает в return_histogram_very_quickly_ значение true
```

<a id="sym-2019426"></a>

## webrtc::PeerConnection::RequestUsagePatternReportForTesting

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 448 · prototype

```
void webrtc::PeerConnection::RequestUsagePatternReportForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019427"></a>

## webrtc::PeerConnection::PeerConnection

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 452 · prototype

```
webrtc::PeerConnection::PeerConnection(rtc::scoped_refptr<ConnectionContext> context,const PeerConnectionFactoryInterface::Options & options,bool is_unified_plan,std::unique_ptr<RtcEventLog> event_log,std::unique_ptr<Call> call,PeerConnectionDependencies & dependencies,bool dtls_enabled)
```

Комментарий исходника

```
Available for rtc::scoped_refptr creation
```

<a id="sym-2019428"></a>

## webrtc::PeerConnection::Initialize

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 463 · prototype

```
RTCError webrtc::PeerConnection::Initialize(const PeerConnectionInterface::RTCConfiguration & configuration,PeerConnectionDependencies dependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019429"></a>

## webrtc::PeerConnection::InitializeTransportController_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 466 · prototype

```
JsepTransportController * webrtc::PeerConnection::InitializeTransportController_n(const RTCConfiguration & configuration,const PeerConnectionDependencies & dependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019430"></a>

## webrtc::PeerConnection::FindTransceiverBySender

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 472 · prototype

```
rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> webrtc::PeerConnection::FindTransceiverBySender(rtc::scoped_refptr<RtpSenderInterface> sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019431"></a>

## webrtc::PeerConnection::SetStandardizedIceConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 475 · prototype

```
void webrtc::PeerConnection::SetStandardizedIceConnectionState(PeerConnectionInterface::IceConnectionState new_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019432"></a>

## webrtc::PeerConnection::SetConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 478 · prototype

```
void webrtc::PeerConnection::SetConnectionState(PeerConnectionInterface::PeerConnectionState new_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019433"></a>

## webrtc::PeerConnection::OnIceGatheringChange

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 483 · prototype

```
void webrtc::PeerConnection::OnIceGatheringChange(IceGatheringState new_state)
```

Комментарий исходника

```
Called any time the IceGatheringState changes.
```

<a id="sym-2019434"></a>

## webrtc::PeerConnection::OnIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 486 · prototype

```
void webrtc::PeerConnection::OnIceCandidate(std::unique_ptr<IceCandidateInterface> candidate)
```

Комментарий исходника

```
New ICE candidate has been gathered.
```

<a id="sym-2019435"></a>

## webrtc::PeerConnection::OnIceCandidateError

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 489 · prototype

```
void webrtc::PeerConnection::OnIceCandidateError(const std::string & address,int port,const std::string & url,int error_code,const std::string & error_text)
```

Комментарий исходника

```
Gathering of an ICE candidate failed.
```

<a id="sym-2019436"></a>

## webrtc::PeerConnection::OnIceCandidatesRemoved

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 496 · prototype

```
void webrtc::PeerConnection::OnIceCandidatesRemoved(const std::vector<cricket::Candidate> & candidates)
```

Комментарий исходника

```
Some local ICE candidates have been removed.
```

<a id="sym-2019437"></a>

## webrtc::PeerConnection::OnSelectedCandidatePairChanged

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 499 · prototype

```
void webrtc::PeerConnection::OnSelectedCandidatePairChanged(const cricket::CandidatePairChangeEvent & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019438"></a>

## webrtc::PeerConnection::OnNegotiationNeeded

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 503 · prototype

```
void webrtc::PeerConnection::OnNegotiationNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019439"></a>

## webrtc::PeerConnection::InitializePortAllocator_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 509 · prototype

```
InitializePortAllocatorResult webrtc::PeerConnection::InitializePortAllocator_n(const cricket::ServerAddresses & stun_servers,const std::vector<cricket::RelayServerConfig> & turn_servers,const RTCConfiguration & configuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019440"></a>

## webrtc::PeerConnection::ReconfigurePortAllocator_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 515 · prototype

```
bool webrtc::PeerConnection::ReconfigurePortAllocator_n(const cricket::ServerAddresses & stun_servers,const std::vector<cricket::RelayServerConfig> & turn_servers,IceTransportsType type,int candidate_pool_size,PortPrunePolicy turn_port_prune_policy,webrtc::TurnCustomizer * turn_customizer,absl::optional<int> stun_candidate_keepalive_interval,bool have_local_description)
```

Комментарий исходника

```
Called when SetConfiguration is called to apply the supported subset
of the configuration on the network thread.
```

<a id="sym-2019441"></a>

## webrtc::PeerConnection::StartRtcEventLog_w

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 527 · prototype

```
bool webrtc::PeerConnection::StartRtcEventLog_w(std::unique_ptr<RtcEventLogOutput> output,int64_t output_period_ms)
```

Комментарий исходника

```
Starts output of an RTC event log to the given output object.
This function should only be called from the worker thread.
```

<a id="sym-2019442"></a>

## webrtc::PeerConnection::StopRtcEventLog_w

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 532 · prototype

```
void webrtc::PeerConnection::StopRtcEventLog_w()
```

Комментарий исходника

```
Stops recording an RTC event log.
This function should only be called from the worker thread.
```

<a id="sym-2019443"></a>

## webrtc::PeerConnection::GetTransportDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 536 · prototype

```
bool webrtc::PeerConnection::GetTransportDescription(const cricket::SessionDescription * description,const std::string & content_name,cricket::TransportDescription * info)
```

Комментарий исходника

```
Returns true and the TransportInfo of the given `content_name`
from `description`. Returns false if it's not available.
```

<a id="sym-2019444"></a>

## webrtc::PeerConnection::GetLocalCandidateMediaIndex

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 544 · prototype

```
bool webrtc::PeerConnection::GetLocalCandidateMediaIndex(const std::string & content_name,int * sdp_mline_index)
```

Комментарий исходника

```
Returns the media index for a local ice candidate given the content name.
Returns false if the local session description does not have a media
content called  `content_name`.
```

<a id="sym-2019445"></a>

## webrtc::PeerConnection::OnTransportControllerConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 549 · prototype

```
void webrtc::PeerConnection::OnTransportControllerConnectionState(cricket::IceConnectionState state)
```

Комментарий исходника

```
JsepTransportController signal handlers.
```

<a id="sym-2019446"></a>

## webrtc::PeerConnection::OnTransportControllerGatheringState

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 551 · prototype

```
void webrtc::PeerConnection::OnTransportControllerGatheringState(cricket::IceGatheringState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019447"></a>

## webrtc::PeerConnection::OnTransportControllerCandidatesGathered

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 553 · prototype

```
void webrtc::PeerConnection::OnTransportControllerCandidatesGathered(const std::string & transport_name,const std::vector<cricket::Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019448"></a>

## webrtc::PeerConnection::OnTransportControllerCandidateError

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 557 · prototype

```
void webrtc::PeerConnection::OnTransportControllerCandidateError(const cricket::IceCandidateErrorEvent & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019449"></a>

## webrtc::PeerConnection::OnTransportControllerCandidatesRemoved

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 560 · prototype

```
void webrtc::PeerConnection::OnTransportControllerCandidatesRemoved(const std::vector<cricket::Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019450"></a>

## webrtc::PeerConnection::OnTransportControllerCandidateChanged

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 563 · prototype

```
void webrtc::PeerConnection::OnTransportControllerCandidateChanged(const cricket::CandidatePairChangeEvent & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019451"></a>

## webrtc::PeerConnection::OnTransportControllerDtlsHandshakeError

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 566 · prototype

```
void webrtc::PeerConnection::OnTransportControllerDtlsHandshakeError(rtc::SSLHandshakeError error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019452"></a>

## webrtc::PeerConnection::ReportTransportStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 570 · prototype

```
void webrtc::PeerConnection::ReportTransportStats()
```

Комментарий исходника

```
Invoked when TransportController connection completion is signaled.
Reports stats for all transports in use.
```

<a id="sym-2019453"></a>

## webrtc::PeerConnection::ReportBestConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 573 · prototype

```
void webrtc::PeerConnection::ReportBestConnectionState(const cricket::TransportStats & stats)
```

Комментарий исходника

```
Gather the usage of IPv4/IPv6 as best connection.
```

<a id="sym-2019454"></a>

## webrtc::PeerConnection::ReportNegotiatedCiphers

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 575 · prototype

```
void webrtc::PeerConnection::ReportNegotiatedCiphers(bool dtls_enabled,const cricket::TransportStats & stats,const std::set<cricket::MediaType> & media_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019455"></a>

## webrtc::PeerConnection::ReportIceCandidateCollected

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 579 · prototype

```
void webrtc::PeerConnection::ReportIceCandidateCollected(const cricket::Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019456"></a>

## webrtc::PeerConnection::ReportUsagePattern

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 582 · prototype

```
void webrtc::PeerConnection::ReportUsagePattern() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019457"></a>

## webrtc::PeerConnection::ReportRemoteIceCandidateAdded

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 584 · prototype

```
void webrtc::PeerConnection::ReportRemoteIceCandidateAdded(const cricket::Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019458"></a>

## webrtc::PeerConnection::OnTransportChanged

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 592 · prototype

```
bool webrtc::PeerConnection::OnTransportChanged(const std::string & mid,RtpTransportInternal * rtp_transport,rtc::scoped_refptr<DtlsTransport> dtls_transport,DataChannelTransportInterface * data_channel_transport)
```

Комментарий исходника

```
JsepTransportController::Observer override.

Called by `transport_controller_` when processing transport information
from a session description, and the mapping from m= sections to transports
changed (as a result of BUNDLE negotiation, or m= sections being
rejected).
```

<a id="sym-2019459"></a>

## webrtc::PeerConnection::InitializeRtcpCallback

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 600 · prototype

```
std::function<void (const rtc::CopyOnWriteBuffer & packet,int64_t packet_time_us)> webrtc::PeerConnection::InitializeRtcpCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019460"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 610 · prototype

```
PeerConnectionObserver * observer_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019461"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 616 · prototype

```
std::unique_ptr<RtcEventLog> event_log_ webrtc::PeerConnection::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The EventLog needs to outlive `call_` (and any other object that uses it).
```

<a id="sym-2019462"></a>

## webrtc::PeerConnection::RTC_PT_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 620 · prototype

```
RtcEventLog * const event_log_ptr_ webrtc::PeerConnection::RTC_PT_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1754)

Комментарий исходника

```
Points to the same thing as `event_log_`. Since it's const, we may read the
pointer (but not touch the object) from any thread.
```

<a id="sym-2019463"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 622 · prototype

```
IceConnectionState ice_connection_state_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019464"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 625 · prototype

```
PeerConnectionInterface::IceConnectionState standardized_ice_connection_state_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019465"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 627 · prototype

```
PeerConnectionInterface::PeerConnectionState connection_state_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019466"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 629 · prototype

```
IceGatheringState ice_gathering_state_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019467"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 632 · prototype

```
PeerConnectionInterface::RTCConfiguration configuration_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019468"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 646 · prototype

```
const std::unique_ptr<rtc::SSLCertificateVerifier> tls_cert_verifier_ webrtc::PeerConnection::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019469"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 650 · prototype

```
std::unique_ptr<Call> call_ webrtc::PeerConnection::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The unique_ptr belongs to the worker thread, but the Call object manages
its own thread safety.
```

<a id="sym-2019470"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 662 · prototype

```
std::unique_ptr<LegacyStatsCollector> legacy_stats_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019471"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 664 · prototype

```
rtc::scoped_refptr<RTCStatsCollector> stats_collector_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019472"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 673 · prototype

```
std::unique_ptr<JsepTransportController> transport_controller_ webrtc::PeerConnection::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019473"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 675 · prototype

```
JsepTransportController * transport_controller_copy_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019474"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 684 · prototype

```
absl::optional<std::string> sctp_mid_s_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
`sctp_mid_` is the content name (MID) in SDP.
Note: this is used as the data channel MID by both SCTP and data channel
transports.  It is set when either transport is initialized and unset when
both transports are deleted.
There is one copy on the signaling thread and another copy on the
networking thread. Changes are always initiated from the signaling
thread, but applied first on the networking thread via an invoke().
```

<a id="sym-2019475"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 685 · prototype

```
absl::optional<std::string> sctp_mid_n_ webrtc::PeerConnection::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019476"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 686 · prototype

```
std::string sctp_transport_name_s_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019477"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 690 · prototype

```
std::unique_ptr<SdpOfferAnswerHandler> sdp_handler_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019478"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 694 · prototype

```
UsagePattern usage_pattern_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019479"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 695 · prototype

```
bool return_histogram_very_quickly_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019480"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 704 · prototype

```
PeerConnectionMessageHandler message_handler_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019481"></a>

## webrtc::PeerConnection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection.h, строка 712 · prototype

```
bool was_ever_connected_ webrtc::PeerConnection::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Did the connectionState ever change to `connected`?
Used to gather metrics only the first such state change.
```

<a id="sym-2019482"></a>

## webrtc::PeerConnectionFactory::Create

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 65 · prototype

```
rtc::scoped_refptr<PeerConnectionFactory> webrtc::PeerConnectionFactory::Create(PeerConnectionFactoryDependencies dependencies)
```

Комментарий исходника

```
Creates a PeerConnectionFactory. It returns nullptr on initialization
error.

The Dependencies structure allows simple management of all new
dependencies being added to the PeerConnectionFactory.
```

<a id="sym-2019483"></a>

## webrtc::PeerConnectionFactory::SetOptions

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 68 · prototype

```
void webrtc::PeerConnectionFactory::SetOptions(const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019484"></a>

## webrtc::PeerConnectionFactory::CreatePeerConnectionOrError

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 71 · prototype

```
RTCErrorOr<rtc::scoped_refptr<PeerConnectionInterface>> webrtc::PeerConnectionFactory::CreatePeerConnectionOrError(const PeerConnectionInterface::RTCConfiguration & configuration,PeerConnectionDependencies dependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019485"></a>

## webrtc::PeerConnectionFactory::GetRtpSenderCapabilities

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 75 · prototype

```
RtpCapabilities webrtc::PeerConnectionFactory::GetRtpSenderCapabilities(cricket::MediaType kind) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019486"></a>

## webrtc::PeerConnectionFactory::GetRtpReceiverCapabilities

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 78 · prototype

```
RtpCapabilities webrtc::PeerConnectionFactory::GetRtpReceiverCapabilities(cricket::MediaType kind) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019487"></a>

## webrtc::PeerConnectionFactory::CreateLocalMediaStream

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 81 · prototype

```
rtc::scoped_refptr<MediaStreamInterface> webrtc::PeerConnectionFactory::CreateLocalMediaStream(const std::string & stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019488"></a>

## webrtc::PeerConnectionFactory::CreateAudioSource

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 84 · prototype

```
rtc::scoped_refptr<AudioSourceInterface> webrtc::PeerConnectionFactory::CreateAudioSource(const cricket::AudioOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019489"></a>

## webrtc::PeerConnectionFactory::CreateVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 87 · prototype

```
rtc::scoped_refptr<VideoTrackInterface> webrtc::PeerConnectionFactory::CreateVideoTrack(const std::string & id,VideoTrackSourceInterface * video_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019490"></a>

## webrtc::PeerConnectionFactory::CreateAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 91 · prototype

```
rtc::scoped_refptr<AudioTrackInterface> webrtc::PeerConnectionFactory::CreateAudioTrack(const std::string & id,AudioSourceInterface * audio_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019491"></a>

## webrtc::PeerConnectionFactory::StartAecDump

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 95 · prototype

```
bool webrtc::PeerConnectionFactory::StartAecDump(FILE * file,int64_t max_size_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019492"></a>

## webrtc::PeerConnectionFactory::StopAecDump

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 96 · prototype

```
void webrtc::PeerConnectionFactory::StopAecDump()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019493"></a>

## webrtc::PeerConnectionFactory::sctp_transport_factory

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 98 · function

```
SctpTransportFactoryInterface * webrtc::PeerConnectionFactory::sctp_transport_factory()
```

Возвращает результат context_->sctp_transport_factory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает context_->sctp_transport_factory()
```

<a id="sym-2019494"></a>

## webrtc::PeerConnectionFactory::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 102 · function

```
rtc::Thread * webrtc::PeerConnectionFactory::signaling_thread() const
```

Возвращает результат context_->signaling_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–106

```
105 Возвращает context_->signaling_thread()
```

<a id="sym-2019495"></a>

## webrtc::PeerConnectionFactory::worker_thread

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 108 · function

```
rtc::Thread * webrtc::PeerConnectionFactory::worker_thread() const
```

Возвращает результат context_->worker_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает context_->worker_thread()
```

<a id="sym-2019496"></a>

## webrtc::PeerConnectionFactory::options

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 110 · function

```
const Options & webrtc::PeerConnectionFactory::options() const
```

Границы Ctags · строки 110–113

```
111 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
112 Возвращает options_
```

<a id="sym-2019497"></a>

## webrtc::PeerConnectionFactory::field_trials

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 115 · function

```
const FieldTrialsView & webrtc::PeerConnectionFactory::field_trials() const
```

Возвращает результат context_->field_trials без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 115–117

```
116 Возвращает context_->field_trials()
```

<a id="sym-2019498"></a>

## webrtc::PeerConnectionFactory::media_engine

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 119 · prototype

```
cricket::MediaEngineInterface * webrtc::PeerConnectionFactory::media_engine() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019499"></a>

## webrtc::PeerConnectionFactory::PeerConnectionFactory

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 123 · prototype

```
webrtc::PeerConnectionFactory::PeerConnectionFactory(rtc::scoped_refptr<ConnectionContext> context,PeerConnectionFactoryDependencies * dependencies)
```

Комментарий исходника

```
Constructor used by the static Create() method. Modifies the dependencies.
```

<a id="sym-2019500"></a>

## webrtc::PeerConnectionFactory::PeerConnectionFactory

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 128 · prototype

```
webrtc::PeerConnectionFactory::PeerConnectionFactory(PeerConnectionFactoryDependencies dependencies)
```

Комментарий исходника

```
Constructor for use in testing. Ignores the possibility of initialization
failure. The dependencies are passed in by std::move().
```

<a id="sym-2019501"></a>

## webrtc::PeerConnectionFactory::~PeerConnectionFactory

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 131 · prototype

```
webrtc::PeerConnectionFactory::~PeerConnectionFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019502"></a>

## webrtc::PeerConnectionFactory::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 134 · function

```
rtc::Thread * webrtc::PeerConnectionFactory::network_thread() const
```

Возвращает результат context_->network_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает context_->network_thread()
```

<a id="sym-2019503"></a>

## webrtc::PeerConnectionFactory::IsTrialEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 136 · prototype

```
bool webrtc::PeerConnectionFactory::IsTrialEnabled(absl::string_view key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019504"></a>

## webrtc::PeerConnectionFactory::CreateRtcEventLog_w

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 138 · prototype

```
std::unique_ptr<RtcEventLog> webrtc::PeerConnectionFactory::CreateRtcEventLog_w()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019505"></a>

## webrtc::PeerConnectionFactory::CreateCall_w

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 139 · prototype

```
std::unique_ptr<Call> webrtc::PeerConnectionFactory::CreateCall_w(RtcEventLog * event_log,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019506"></a>

## webrtc::PeerConnectionFactory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 144 · prototype

```
PeerConnectionFactoryInterface::Options options_ webrtc::PeerConnectionFactory::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019507"></a>

## webrtc::PeerConnectionFactory::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_factory.h, строка 155 · prototype

```
std::unique_ptr<Metronome> metronome_ webrtc::PeerConnectionFactory::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019508"></a>

## webrtc::PeerConnectionSdpMethods::~PeerConnectionSdpMethods

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 37 · prototype

```
webrtc::PeerConnectionSdpMethods::~PeerConnectionSdpMethods()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2019509"></a>

## webrtc::PeerConnectionSdpMethods::session_id

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 40 · prototype

```
std::string webrtc::PeerConnectionSdpMethods::session_id() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019510"></a>

## webrtc::PeerConnectionSdpMethods::NeedsIceRestart

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 46 · prototype

```
bool webrtc::PeerConnectionSdpMethods::NeedsIceRestart(const std::string & content_name) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019511"></a>

## webrtc::PeerConnectionSdpMethods::sctp_mid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 48 · prototype

```
absl::optional<std::string> webrtc::PeerConnectionSdpMethods::sctp_mid() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019512"></a>

## webrtc::PeerConnectionSdpMethods::configuration

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 53 · prototype

```
const PeerConnectionInterface::RTCConfiguration * webrtc::PeerConnectionSdpMethods::configuration() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019513"></a>

## webrtc::PeerConnectionSdpMethods::ReportSdpBundleUsage

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 57 · prototype

```
void webrtc::PeerConnectionSdpMethods::ReportSdpBundleUsage(const SessionDescriptionInterface & remote_description)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019514"></a>

## webrtc::PeerConnectionSdpMethods::message_handler

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 60 · prototype

```
PeerConnectionMessageHandler * webrtc::PeerConnectionSdpMethods::message_handler()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019515"></a>

## webrtc::PeerConnectionSdpMethods::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 61 · prototype

```
RtpTransmissionManager * webrtc::PeerConnectionSdpMethods::rtp_manager()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019516"></a>

## webrtc::PeerConnectionSdpMethods::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 62 · prototype

```
const RtpTransmissionManager * webrtc::PeerConnectionSdpMethods::rtp_manager() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019517"></a>

## webrtc::PeerConnectionSdpMethods::dtls_enabled

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 63 · prototype

```
bool webrtc::PeerConnectionSdpMethods::dtls_enabled() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019518"></a>

## webrtc::PeerConnectionSdpMethods::options

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 64 · prototype

```
const PeerConnectionFactoryInterface::Options * webrtc::PeerConnectionSdpMethods::options() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019519"></a>

## webrtc::PeerConnectionSdpMethods::GetCryptoOptions

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 69 · prototype

```
CryptoOptions webrtc::PeerConnectionSdpMethods::GetCryptoOptions()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019520"></a>

## webrtc::PeerConnectionSdpMethods::transport_controller_s

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 70 · prototype

```
JsepTransportController * webrtc::PeerConnectionSdpMethods::transport_controller_s()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019521"></a>

## webrtc::PeerConnectionSdpMethods::transport_controller_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 71 · prototype

```
JsepTransportController * webrtc::PeerConnectionSdpMethods::transport_controller_n()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019522"></a>

## webrtc::PeerConnectionSdpMethods::data_channel_controller

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 72 · prototype

```
DataChannelController * webrtc::PeerConnectionSdpMethods::data_channel_controller()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019523"></a>

## webrtc::PeerConnectionSdpMethods::port_allocator

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 73 · prototype

```
cricket::PortAllocator * webrtc::PeerConnectionSdpMethods::port_allocator()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019524"></a>

## webrtc::PeerConnectionSdpMethods::legacy_stats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 74 · prototype

```
LegacyStatsCollector * webrtc::PeerConnectionSdpMethods::legacy_stats()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019525"></a>

## webrtc::PeerConnectionSdpMethods::Observer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 76 · prototype

```
PeerConnectionObserver * webrtc::PeerConnectionSdpMethods::Observer() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019526"></a>

## webrtc::PeerConnectionSdpMethods::GetSctpSslRole

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 77 · prototype

```
bool webrtc::PeerConnectionSdpMethods::GetSctpSslRole(rtc::SSLRole * role)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019527"></a>

## webrtc::PeerConnectionSdpMethods::ice_connection_state_internal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 79 · prototype

```
PeerConnectionInterface::IceConnectionState webrtc::PeerConnectionSdpMethods::ice_connection_state_internal()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019528"></a>

## webrtc::PeerConnectionSdpMethods::SetIceConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 80 · prototype

```
void webrtc::PeerConnectionSdpMethods::SetIceConnectionState(PeerConnectionInterface::IceConnectionState new_state)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019529"></a>

## webrtc::PeerConnectionSdpMethods::NoteUsageEvent

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 82 · prototype

```
void webrtc::PeerConnectionSdpMethods::NoteUsageEvent(UsageEvent event)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019530"></a>

## webrtc::PeerConnectionSdpMethods::IsClosed

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 83 · prototype

```
bool webrtc::PeerConnectionSdpMethods::IsClosed() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019531"></a>

## webrtc::PeerConnectionSdpMethods::IsUnifiedPlan

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 90 · prototype

```
bool webrtc::PeerConnectionSdpMethods::IsUnifiedPlan() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019532"></a>

## webrtc::PeerConnectionSdpMethods::ValidateBundleSettings

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 91 · prototype

```
bool webrtc::PeerConnectionSdpMethods::ValidateBundleSettings(const cricket::SessionDescription * desc,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019533"></a>

## webrtc::PeerConnectionSdpMethods::GetDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 96 · prototype

```
absl::optional<std::string> webrtc::PeerConnectionSdpMethods::GetDataMid() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019534"></a>

## webrtc::PeerConnectionSdpMethods::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 100 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnectionSdpMethods::AddTransceiver(cricket::MediaType media_type,rtc::scoped_refptr<MediaStreamTrackInterface> track,const RtpTransceiverInit & init,bool fire_callback=true)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019535"></a>

## webrtc::PeerConnectionSdpMethods::StartSctpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 106 · prototype

```
void webrtc::PeerConnectionSdpMethods::StartSctpTransport(int local_port,int remote_port,int max_message_size)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019536"></a>

## webrtc::PeerConnectionSdpMethods::AddRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 111 · prototype

```
void webrtc::PeerConnectionSdpMethods::AddRemoteCandidate(const std::string & mid,const cricket::Candidate & candidate)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019537"></a>

## webrtc::PeerConnectionSdpMethods::call_ptr

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 114 · prototype

```
Call * webrtc::PeerConnectionSdpMethods::call_ptr()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019538"></a>

## webrtc::PeerConnectionSdpMethods::SrtpRequired

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 117 · prototype

```
bool webrtc::PeerConnectionSdpMethods::SrtpRequired() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019539"></a>

## webrtc::PeerConnectionSdpMethods::SetupDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 118 · prototype

```
bool webrtc::PeerConnectionSdpMethods::SetupDataChannelTransport_n(const std::string & mid)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019540"></a>

## webrtc::PeerConnectionSdpMethods::TeardownDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 119 · prototype

```
void webrtc::PeerConnectionSdpMethods::TeardownDataChannelTransport_n()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019541"></a>

## webrtc::PeerConnectionSdpMethods::SetSctpDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 120 · prototype

```
void webrtc::PeerConnectionSdpMethods::SetSctpDataMid(const std::string & mid)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019542"></a>

## webrtc::PeerConnectionSdpMethods::ResetSctpDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 121 · prototype

```
void webrtc::PeerConnectionSdpMethods::ResetSctpDataMid()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019543"></a>

## webrtc::PeerConnectionSdpMethods::trials

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 123 · prototype

```
const FieldTrialsView & webrtc::PeerConnectionSdpMethods::trials() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019544"></a>

## webrtc::PeerConnectionSdpMethods::ClearStatsCache

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 125 · prototype

```
void webrtc::PeerConnectionSdpMethods::ClearStatsCache()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019545"></a>

## webrtc::PeerConnectionInternal::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 134 · prototype

```
rtc::Thread * webrtc::PeerConnectionInternal::network_thread() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019546"></a>

## webrtc::PeerConnectionInternal::worker_thread

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 135 · prototype

```
rtc::Thread * webrtc::PeerConnectionInternal::worker_thread() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019547"></a>

## webrtc::PeerConnectionInternal::initial_offerer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 138 · prototype

```
bool webrtc::PeerConnectionInternal::initial_offerer() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019548"></a>

## webrtc::PeerConnectionInternal::GetTransceiversInternal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 142 · prototype

```
std::vector<rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>>> webrtc::PeerConnectionInternal::GetTransceiversInternal() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019549"></a>

## webrtc::PeerConnectionInternal::SignalSctpDataChannelCreated

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 145 · prototype

```
sigslot::signal1<SctpDataChannel * > & webrtc::PeerConnectionInternal::SignalSctpDataChannelCreated()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019550"></a>

## webrtc::PeerConnectionInternal::GetDataChannelStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 149 · function

```
std::vector<DataChannelStats> webrtc::PeerConnectionInternal::GetDataChannelStats() const
```

AST · строки 149–151

```
150 Возвращает {}
```

<a id="sym-2019551"></a>

## webrtc::PeerConnectionInternal::sctp_transport_name

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 153 · prototype

```
absl::optional<std::string> webrtc::PeerConnectionInternal::sctp_transport_name() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019552"></a>

## webrtc::PeerConnectionInternal::GetPooledCandidateStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 155 · prototype

```
cricket::CandidateStatsList webrtc::PeerConnectionInternal::GetPooledCandidateStats() const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019553"></a>

## webrtc::PeerConnectionInternal::GetTransportStatsByNames

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 161 · prototype

```
std::map<std::string,cricket::TransportStats> webrtc::PeerConnectionInternal::GetTransportStatsByNames(const std::set<std::string> & transport_names)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019554"></a>

## webrtc::PeerConnectionInternal::GetCallStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 163 · prototype

```
Call::Stats webrtc::PeerConnectionInternal::GetCallStats()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019555"></a>

## webrtc::PeerConnectionInternal::GetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 165 · prototype

```
bool webrtc::PeerConnectionInternal::GetLocalCertificate(const std::string & transport_name,rtc::scoped_refptr<rtc::RTCCertificate> * certificate)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019556"></a>

## webrtc::PeerConnectionInternal::GetRemoteSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 168 · prototype

```
std::unique_ptr<rtc::SSLCertChain> webrtc::PeerConnectionInternal::GetRemoteSSLCertChain(const std::string & transport_name)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019557"></a>

## webrtc::PeerConnectionInternal::IceRestartPending

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 172 · prototype

```
bool webrtc::PeerConnectionInternal::IceRestartPending(const std::string & content_name) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019558"></a>

## webrtc::PeerConnectionInternal::GetSslRole

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 175 · prototype

```
bool webrtc::PeerConnectionInternal::GetSslRole(const std::string & content_name,rtc::SSLRole * role)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019559"></a>

## webrtc::PeerConnectionInternal::NoteDataAddedEvent

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 178 · function

```
void webrtc::PeerConnectionInternal::NoteDataAddedEvent()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-2019560"></a>

## webrtc::PeerConnectionInternal::OnSctpDataChannelClosed

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_internal.h, строка 180 · function

```
void webrtc::PeerConnectionInternal::OnSctpDataChannelClosed(DataChannelInterface * channel)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-2019561"></a>

## webrtc::PeerConnectionMessageHandler::PeerConnectionMessageHandler

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_message_handler.h, строка 29 · function

```
webrtc::PeerConnectionMessageHandler::PeerConnectionMessageHandler(rtc::Thread * signaling_thread)
```

AST · строки 29–30

```
30 Инициализирует — : signaling_thread_(signaling_thread)
30 Пустое тело функции.
```

<a id="sym-2019562"></a>

## webrtc::PeerConnectionMessageHandler::~PeerConnectionMessageHandler

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_message_handler.h, строка 31 · prototype

```
webrtc::PeerConnectionMessageHandler::~PeerConnectionMessageHandler()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2019563"></a>

## webrtc::PeerConnectionMessageHandler::PostSetSessionDescriptionSuccess

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_message_handler.h, строка 33 · prototype

```
void webrtc::PeerConnectionMessageHandler::PostSetSessionDescriptionSuccess(SetSessionDescriptionObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019564"></a>

## webrtc::PeerConnectionMessageHandler::PostSetSessionDescriptionFailure

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_message_handler.h, строка 35 · prototype

```
void webrtc::PeerConnectionMessageHandler::PostSetSessionDescriptionFailure(SetSessionDescriptionObserver * observer,RTCError && error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019565"></a>

## webrtc::PeerConnectionMessageHandler::PostCreateSessionDescriptionFailure

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_message_handler.h, строка 37 · prototype

```
void webrtc::PeerConnectionMessageHandler::PostCreateSessionDescriptionFailure(CreateSessionDescriptionObserver * observer,RTCError error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019566"></a>

## webrtc::PeerConnectionMessageHandler::PostGetStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_message_handler.h, строка 40 · prototype

```
void webrtc::PeerConnectionMessageHandler::PostGetStats(StatsObserver * observer,LegacyStatsCollectorInterface * legacy_stats,MediaStreamTrackInterface * track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019567"></a>

## webrtc::PeerConnectionMessageHandler::RequestUsagePatternReport

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_message_handler.h, строка 43 · prototype

```
void webrtc::PeerConnectionMessageHandler::RequestUsagePatternReport(std::function<void ()>,int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019568"></a>

## webrtc::PeerConnectionSdpMethods::~PeerConnectionSdpMethods

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 36 · prototype

```
webrtc::PeerConnectionSdpMethods::~PeerConnectionSdpMethods()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2019569"></a>

## webrtc::PeerConnectionSdpMethods::session_id

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 39 · prototype

```
std::string webrtc::PeerConnectionSdpMethods::session_id() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019570"></a>

## webrtc::PeerConnectionSdpMethods::NeedsIceRestart

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 45 · prototype

```
bool webrtc::PeerConnectionSdpMethods::NeedsIceRestart(const std::string & content_name) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019571"></a>

## webrtc::PeerConnectionSdpMethods::sctp_mid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 47 · prototype

```
absl::optional<std::string> webrtc::PeerConnectionSdpMethods::sctp_mid() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019572"></a>

## webrtc::PeerConnectionSdpMethods::configuration

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 52 · prototype

```
const PeerConnectionInterface::RTCConfiguration * webrtc::PeerConnectionSdpMethods::configuration() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019573"></a>

## webrtc::PeerConnectionSdpMethods::ReportSdpFormatReceived

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 56 · prototype

```
void webrtc::PeerConnectionSdpMethods::ReportSdpFormatReceived(const SessionDescriptionInterface & remote_description)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019574"></a>

## webrtc::PeerConnectionSdpMethods::ReportSdpBundleUsage

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 60 · prototype

```
void webrtc::PeerConnectionSdpMethods::ReportSdpBundleUsage(const SessionDescriptionInterface & remote_description)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019575"></a>

## webrtc::PeerConnectionSdpMethods::message_handler

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 63 · prototype

```
PeerConnectionMessageHandler * webrtc::PeerConnectionSdpMethods::message_handler()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019576"></a>

## webrtc::PeerConnectionSdpMethods::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 64 · prototype

```
RtpTransmissionManager * webrtc::PeerConnectionSdpMethods::rtp_manager()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019577"></a>

## webrtc::PeerConnectionSdpMethods::rtp_manager

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 65 · prototype

```
const RtpTransmissionManager * webrtc::PeerConnectionSdpMethods::rtp_manager() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019578"></a>

## webrtc::PeerConnectionSdpMethods::dtls_enabled

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 66 · prototype

```
bool webrtc::PeerConnectionSdpMethods::dtls_enabled() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019579"></a>

## webrtc::PeerConnectionSdpMethods::options

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 67 · prototype

```
const PeerConnectionFactoryInterface::Options * webrtc::PeerConnectionSdpMethods::options() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019580"></a>

## webrtc::PeerConnectionSdpMethods::GetCryptoOptions

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 72 · prototype

```
CryptoOptions webrtc::PeerConnectionSdpMethods::GetCryptoOptions()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019581"></a>

## webrtc::PeerConnectionSdpMethods::transport_controller_s

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 73 · prototype

```
JsepTransportController * webrtc::PeerConnectionSdpMethods::transport_controller_s()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019582"></a>

## webrtc::PeerConnectionSdpMethods::transport_controller_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 74 · prototype

```
JsepTransportController * webrtc::PeerConnectionSdpMethods::transport_controller_n()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019583"></a>

## webrtc::PeerConnectionSdpMethods::data_channel_controller

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 75 · prototype

```
DataChannelController * webrtc::PeerConnectionSdpMethods::data_channel_controller()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019584"></a>

## webrtc::PeerConnectionSdpMethods::port_allocator

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 76 · prototype

```
cricket::PortAllocator * webrtc::PeerConnectionSdpMethods::port_allocator()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019585"></a>

## webrtc::PeerConnectionSdpMethods::stats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 77 · prototype

```
StatsCollector * webrtc::PeerConnectionSdpMethods::stats()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019586"></a>

## webrtc::PeerConnectionSdpMethods::Observer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 79 · prototype

```
PeerConnectionObserver * webrtc::PeerConnectionSdpMethods::Observer() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019587"></a>

## webrtc::PeerConnectionSdpMethods::GetSctpSslRole

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 80 · prototype

```
bool webrtc::PeerConnectionSdpMethods::GetSctpSslRole(rtc::SSLRole * role)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019588"></a>

## webrtc::PeerConnectionSdpMethods::ice_connection_state_internal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 82 · prototype

```
PeerConnectionInterface::IceConnectionState webrtc::PeerConnectionSdpMethods::ice_connection_state_internal()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019589"></a>

## webrtc::PeerConnectionSdpMethods::SetIceConnectionState

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 83 · prototype

```
void webrtc::PeerConnectionSdpMethods::SetIceConnectionState(PeerConnectionInterface::IceConnectionState new_state)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019590"></a>

## webrtc::PeerConnectionSdpMethods::NoteUsageEvent

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 85 · prototype

```
void webrtc::PeerConnectionSdpMethods::NoteUsageEvent(UsageEvent event)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019591"></a>

## webrtc::PeerConnectionSdpMethods::IsClosed

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 86 · prototype

```
bool webrtc::PeerConnectionSdpMethods::IsClosed() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019592"></a>

## webrtc::PeerConnectionSdpMethods::IsUnifiedPlan

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 93 · prototype

```
bool webrtc::PeerConnectionSdpMethods::IsUnifiedPlan() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019593"></a>

## webrtc::PeerConnectionSdpMethods::ValidateBundleSettings

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 94 · prototype

```
bool webrtc::PeerConnectionSdpMethods::ValidateBundleSettings(const cricket::SessionDescription * desc,const std::map<std::string,const cricket::ContentGroup * > & bundle_groups_by_mid)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019594"></a>

## webrtc::PeerConnectionSdpMethods::GetDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 99 · prototype

```
absl::optional<std::string> webrtc::PeerConnectionSdpMethods::GetDataMid() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019595"></a>

## webrtc::PeerConnectionSdpMethods::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 103 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpTransceiverInterface>> webrtc::PeerConnectionSdpMethods::AddTransceiver(cricket::MediaType media_type,rtc::scoped_refptr<MediaStreamTrackInterface> track,const RtpTransceiverInit & init,bool fire_callback=true)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019596"></a>

## webrtc::PeerConnectionSdpMethods::StartSctpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 109 · prototype

```
void webrtc::PeerConnectionSdpMethods::StartSctpTransport(int local_port,int remote_port,int max_message_size)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019597"></a>

## webrtc::PeerConnectionSdpMethods::AddRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 114 · prototype

```
void webrtc::PeerConnectionSdpMethods::AddRemoteCandidate(const std::string & mid,const cricket::Candidate & candidate)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019598"></a>

## webrtc::PeerConnectionSdpMethods::call_ptr

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 117 · prototype

```
Call * webrtc::PeerConnectionSdpMethods::call_ptr()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019599"></a>

## webrtc::PeerConnectionSdpMethods::SrtpRequired

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 120 · prototype

```
bool webrtc::PeerConnectionSdpMethods::SrtpRequired() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019600"></a>

## webrtc::PeerConnectionSdpMethods::SetupDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 121 · prototype

```
bool webrtc::PeerConnectionSdpMethods::SetupDataChannelTransport_n(const std::string & mid)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019601"></a>

## webrtc::PeerConnectionSdpMethods::TeardownDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 122 · prototype

```
void webrtc::PeerConnectionSdpMethods::TeardownDataChannelTransport_n()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019602"></a>

## webrtc::PeerConnectionSdpMethods::SetSctpDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 123 · prototype

```
void webrtc::PeerConnectionSdpMethods::SetSctpDataMid(const std::string & mid)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019603"></a>

## webrtc::PeerConnectionSdpMethods::ResetSctpDataMid

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 124 · prototype

```
void webrtc::PeerConnectionSdpMethods::ResetSctpDataMid()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019604"></a>

## webrtc::PeerConnectionSdpMethods::trials

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_sdp_methods.h, строка 126 · prototype

```
const FieldTrialsView & webrtc::PeerConnectionSdpMethods::trials() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019605"></a>

## webrtc::PeerConnectionWrapper::PeerConnectionWrapper

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 53 · prototype

```
webrtc::PeerConnectionWrapper::PeerConnectionWrapper(rtc::scoped_refptr<PeerConnectionFactoryInterface> pc_factory,rtc::scoped_refptr<PeerConnectionInterface> pc,std::unique_ptr<MockPeerConnectionObserver> observer)
```

Комментарий исходника

```
Constructs a PeerConnectionWrapper from the given PeerConnection.
The given PeerConnectionFactory should be the factory that created the
PeerConnection and the MockPeerConnectionObserver should be the observer
that is watching the PeerConnection.
```

<a id="sym-2019606"></a>

## webrtc::PeerConnectionWrapper::~PeerConnectionWrapper

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 57 · prototype

```
webrtc::PeerConnectionWrapper::~PeerConnectionWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019607"></a>

## webrtc::PeerConnectionWrapper::pc_factory

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 59 · prototype

```
PeerConnectionFactoryInterface * webrtc::PeerConnectionWrapper::pc_factory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019608"></a>

## webrtc::PeerConnectionWrapper::pc

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 60 · prototype

```
PeerConnectionInterface * webrtc::PeerConnectionWrapper::pc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019609"></a>

## webrtc::PeerConnectionWrapper::observer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 61 · prototype

```
MockPeerConnectionObserver * webrtc::PeerConnectionWrapper::observer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019610"></a>

## webrtc::PeerConnectionWrapper::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 66 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateOffer(const PeerConnectionInterface::RTCOfferAnswerOptions & options,std::string * error_out=nullptr)
```

Комментарий исходника

```
Calls the underlying PeerConnection's CreateOffer method and returns the
resulting SessionDescription once it is available. If the method call
failed, null is returned.
```

<a id="sym-2019611"></a>

## webrtc::PeerConnectionWrapper::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 70 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateOffer()
```

Комментарий исходника

```
Calls CreateOffer with default options.
```

<a id="sym-2019612"></a>

## webrtc::PeerConnectionWrapper::CreateOfferAndSetAsLocal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 72 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateOfferAndSetAsLocal(const PeerConnectionInterface::RTCOfferAnswerOptions & options)
```

Комментарий исходника

```
Calls CreateOffer and sets a copy of the offer as the local description.
```

<a id="sym-2019613"></a>

## webrtc::PeerConnectionWrapper::CreateOfferAndSetAsLocal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 75 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateOfferAndSetAsLocal()
```

Комментарий исходника

```
Calls CreateOfferAndSetAsLocal with default options.
```

<a id="sym-2019614"></a>

## webrtc::PeerConnectionWrapper::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 80 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateAnswer(const PeerConnectionInterface::RTCOfferAnswerOptions & options,std::string * error_out=nullptr)
```

Комментарий исходника

```
Calls the underlying PeerConnection's CreateAnswer method and returns the
resulting SessionDescription once it is available. If the method call
failed, null is returned.
```

<a id="sym-2019615"></a>

## webrtc::PeerConnectionWrapper::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 84 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateAnswer()
```

Комментарий исходника

```
Calls CreateAnswer with the default options.
```

<a id="sym-2019616"></a>

## webrtc::PeerConnectionWrapper::CreateAnswerAndSetAsLocal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 86 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateAnswerAndSetAsLocal(const PeerConnectionInterface::RTCOfferAnswerOptions & options)
```

Комментарий исходника

```
Calls CreateAnswer and sets a copy of the offer as the local description.
```

<a id="sym-2019617"></a>

## webrtc::PeerConnectionWrapper::CreateAnswerAndSetAsLocal

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 89 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateAnswerAndSetAsLocal()
```

Комментарий исходника

```
Calls CreateAnswerAndSetAsLocal with default options.
```

<a id="sym-2019618"></a>

## webrtc::PeerConnectionWrapper::CreateRollback

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 90 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateRollback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019619"></a>

## webrtc::PeerConnectionWrapper::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 95 · prototype

```
bool webrtc::PeerConnectionWrapper::SetLocalDescription(std::unique_ptr<SessionDescriptionInterface> desc,std::string * error_out=nullptr)
```

Комментарий исходника

```
Calls the underlying PeerConnection's SetLocalDescription method with the
given session description and waits for the success/failure response.
Returns true if the description was successfully set.
```

<a id="sym-2019620"></a>

## webrtc::PeerConnectionWrapper::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 100 · prototype

```
bool webrtc::PeerConnectionWrapper::SetRemoteDescription(std::unique_ptr<SessionDescriptionInterface> desc,std::string * error_out=nullptr)
```

Комментарий исходника

```
Calls the underlying PeerConnection's SetRemoteDescription method with the
given session description and waits for the success/failure response.
Returns true if the description was successfully set.
```

<a id="sym-2019621"></a>

## webrtc::PeerConnectionWrapper::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 102 · prototype

```
bool webrtc::PeerConnectionWrapper::SetRemoteDescription(std::unique_ptr<SessionDescriptionInterface> desc,RTCError * error_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019622"></a>

## webrtc::PeerConnectionWrapper::ExchangeOfferAnswerWith

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 118 · prototype

```
bool webrtc::PeerConnectionWrapper::ExchangeOfferAnswerWith(PeerConnectionWrapper * answerer)
```

Комментарий исходника

```
Does a round of offer/answer with the local PeerConnectionWrapper
generating the offer and the given PeerConnectionWrapper generating the
answer.
Equivalent to:
1. this->CreateOffer(offer_options)
2. this->SetLocalDescription(offer)
3. answerer->SetRemoteDescription(offer)
4. answerer->CreateAnswer(answer_options)
5. answerer->SetLocalDescription(answer)
6. this->SetRemoteDescription(answer)
Returns true if all steps succeed, false otherwise.
Suggested usage:
ASSERT_TRUE(caller->ExchangeOfferAnswerWith(callee.get()));
```

<a id="sym-2019623"></a>

## webrtc::PeerConnectionWrapper::ExchangeOfferAnswerWith

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 119 · prototype

```
bool webrtc::PeerConnectionWrapper::ExchangeOfferAnswerWith(PeerConnectionWrapper * answerer,const PeerConnectionInterface::RTCOfferAnswerOptions & offer_options,const PeerConnectionInterface::RTCOfferAnswerOptions & answer_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019624"></a>

## webrtc::PeerConnectionWrapper::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 127 · prototype

```
rtc::scoped_refptr<RtpTransceiverInterface> webrtc::PeerConnectionWrapper::AddTransceiver(cricket::MediaType media_type)
```

Комментарий исходника

```
The following are wrappers for the underlying PeerConnection's
AddTransceiver method. They return the result of calling AddTransceiver
with the given arguments, DCHECKing if there is an error.
```

<a id="sym-2019625"></a>

## webrtc::PeerConnectionWrapper::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 129 · prototype

```
rtc::scoped_refptr<RtpTransceiverInterface> webrtc::PeerConnectionWrapper::AddTransceiver(cricket::MediaType media_type,const RtpTransceiverInit & init)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019626"></a>

## webrtc::PeerConnectionWrapper::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 132 · prototype

```
rtc::scoped_refptr<RtpTransceiverInterface> webrtc::PeerConnectionWrapper::AddTransceiver(rtc::scoped_refptr<MediaStreamTrackInterface> track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019627"></a>

## webrtc::PeerConnectionWrapper::AddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 134 · prototype

```
rtc::scoped_refptr<RtpTransceiverInterface> webrtc::PeerConnectionWrapper::AddTransceiver(rtc::scoped_refptr<MediaStreamTrackInterface> track,const RtpTransceiverInit & init)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019628"></a>

## webrtc::PeerConnectionWrapper::CreateAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 139 · prototype

```
rtc::scoped_refptr<AudioTrackInterface> webrtc::PeerConnectionWrapper::CreateAudioTrack(const std::string & label)
```

Комментарий исходника

```
Returns a new dummy audio track with the given label.
```

<a id="sym-2019629"></a>

## webrtc::PeerConnectionWrapper::CreateVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 143 · prototype

```
rtc::scoped_refptr<VideoTrackInterface> webrtc::PeerConnectionWrapper::CreateVideoTrack(const std::string & label)
```

Комментарий исходника

```
Returns a new dummy video track with the given label.
```

<a id="sym-2019630"></a>

## webrtc::PeerConnectionWrapper::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 148 · prototype

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::PeerConnectionWrapper::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids={})
```

Комментарий исходника

```
Wrapper for the underlying PeerConnection's AddTrack method. DCHECKs if
AddTrack fails.
```

<a id="sym-2019631"></a>

## webrtc::PeerConnectionWrapper::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 152 · prototype

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::PeerConnectionWrapper::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids,const std::vector<RtpEncodingParameters> & init_send_encodings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019632"></a>

## webrtc::PeerConnectionWrapper::AddAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 159 · prototype

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::PeerConnectionWrapper::AddAudioTrack(const std::string & track_label,const std::vector<std::string> & stream_ids={})
```

Комментарий исходника

```
Calls the underlying PeerConnection's AddTrack method with an audio media
stream track not bound to any source.
```

<a id="sym-2019633"></a>

## webrtc::PeerConnectionWrapper::AddVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 165 · prototype

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::PeerConnectionWrapper::AddVideoTrack(const std::string & track_label,const std::vector<std::string> & stream_ids={})
```

Комментарий исходника

```
Calls the underlying PeerConnection's AddTrack method with a video media
stream track fed by a FakeVideoTrackSource.
```

<a id="sym-2019634"></a>

## webrtc::PeerConnectionWrapper::CreateDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 171 · prototype

```
rtc::scoped_refptr<DataChannelInterface> webrtc::PeerConnectionWrapper::CreateDataChannel(const std::string & label)
```

Комментарий исходника

```
Calls the underlying PeerConnection's CreateDataChannel method with default
initialization parameters.
```

<a id="sym-2019635"></a>

## webrtc::PeerConnectionWrapper::signaling_state

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 175 · prototype

```
PeerConnectionInterface::SignalingState webrtc::PeerConnectionWrapper::signaling_state()
```

Комментарий исходника

```
Returns the signaling state of the underlying PeerConnection.
```

<a id="sym-2019636"></a>

## webrtc::PeerConnectionWrapper::IsIceGatheringDone

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 178 · prototype

```
bool webrtc::PeerConnectionWrapper::IsIceGatheringDone()
```

Комментарий исходника

```
Returns true if ICE has finished gathering candidates.
```

<a id="sym-2019637"></a>

## webrtc::PeerConnectionWrapper::IsIceConnected

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 181 · prototype

```
bool webrtc::PeerConnectionWrapper::IsIceConnected()
```

Комментарий исходника

```
Returns true if ICE has established a connection.
```

<a id="sym-2019638"></a>

## webrtc::PeerConnectionWrapper::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 185 · prototype

```
rtc::scoped_refptr<const RTCStatsReport> webrtc::PeerConnectionWrapper::GetStats()
```

Комментарий исходника

```
Calls GetStats() on the underlying PeerConnection and returns the resulting
report. If GetStats() fails, this method returns null and fails the test.
```

<a id="sym-2019639"></a>

## webrtc::PeerConnectionWrapper::CreateSdp

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 188 · prototype

```
std::unique_ptr<SessionDescriptionInterface> webrtc::PeerConnectionWrapper::CreateSdp(rtc::FunctionView<void (CreateSessionDescriptionObserver *)> fn,std::string * error_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019640"></a>

## webrtc::PeerConnectionWrapper::SetSdp

Source/ThirdParty/WebRTC/5414/Include/pc/peer_connection_wrapper.h, строка 191 · prototype

```
bool webrtc::PeerConnectionWrapper::SetSdp(rtc::FunctionView<void (SetSessionDescriptionObserver *)> fn,std::string * error_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019641"></a>

## webrtc::proxy_internal::ScopedTrace::ScopedTrace

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 85 · prototype

```
webrtc::proxy_internal::ScopedTrace::ScopedTrace(const char * class_and_method_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019642"></a>

## webrtc::proxy_internal::ScopedTrace::~ScopedTrace

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 86 · prototype

```
webrtc::proxy_internal::ScopedTrace::~ScopedTrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019643"></a>

## webrtc::ReturnType::Invoke

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 97 · function

```
void webrtc::ReturnType::Invoke(C * c,M m,Args &&...args)
```

AST с фрагментами · строки 97–99

```
98 Записывает в r_ значение (c->*m)(std::forward<Args>(args)...)
```

<a id="sym-2019644"></a>

## webrtc::ReturnType::moved_result

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 101 · function

```
R webrtc::ReturnType::moved_result()
```

Возвращает результат std::move с аргументами r_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает std::move(r_)
```

<a id="sym-2019645"></a>

## webrtc::ReturnType::Invoke

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 111 · function

```
void webrtc::ReturnType::Invoke(C * c,M m,Args &&...args)
```

AST с фрагментами · строки 111–113

```
112 Операция — (c->*m)(std::forward<Args>(args)...)
```

<a id="sym-2019646"></a>

## webrtc::ReturnType::moved_result

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 115 · function

```
void webrtc::ReturnType::moved_result()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-2019647"></a>

## webrtc::MethodCall::MethodCall

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 122 · function

```
webrtc::MethodCall::MethodCall(C * c,Method m,Args &&...args)
```

AST · строки 122–125

```
123 Инициализирует — : c_(c), m_(m), args_(std::forward_as_tuple(std::forward<Args>(args)...))
125 Пустое тело функции.
```

<a id="sym-2019648"></a>

## webrtc::MethodCall::Marshal

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 127 · function

```
R webrtc::MethodCall::Marshal(rtc::Thread * t)
```

AST · строки 127–147

```
128 Если (t->IsCurrent())
129   Вызывает Invoke(std::index_sequence_for<Args...>())
130 Иначе
132   Если (!event_.has_value())
133     Вызывает event_.emplace()
136   Вызывает t->PostTask([this] { Invoke(std::index_sequence_for<Args...>()); RTC_DCHECK(event_.has_value()); event_.value().Set(); })
143   Вызывает RTC_DCHECK(event_.has_value())
144   Вызывает event_.value().Wait(rtc::Event::kForever)
146 Возвращает r_.moved_result()
```

<a id="sym-2019649"></a>

## webrtc::MethodCall::Marshal::__anona1d1bedf0102

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 136 · function

```
webrtc::MethodCall::Marshal::__anona1d1bedf0102
```

Лямбда AST · строки 136–141

```
136 Захват лямбды — [this]
137 Вызывает Invoke(std::index_sequence_for<Args...>())
139 Вызывает RTC_DCHECK(event_.has_value())
140 Вызывает event_.value().Set()
```

<a id="sym-2019650"></a>

## webrtc::MethodCall::Invoke

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 151 · function

```
void webrtc::MethodCall::Invoke(std::index_sequence<Is...>)
```

AST · строки 151–153

```
152 Вызывает r_.Invoke(c_, m_, std::move(std::get<Is>(args_))...)
```

<a id="sym-2019651"></a>

## webrtc::ConstMethodCall::ConstMethodCall

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 169 · function

```
webrtc::ConstMethodCall::ConstMethodCall(const C * c,Method m,Args &&...args)
```

AST · строки 169–172

```
170 Инициализирует — : c_(c), m_(m), args_(std::forward_as_tuple(std::forward<Args>(args)...))
172 Пустое тело функции.
```

<a id="sym-2019652"></a>

## webrtc::ConstMethodCall::Marshal

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 174 · function

```
R webrtc::ConstMethodCall::Marshal(rtc::Thread * t)
```

AST · строки 174–194

```
175 Если (t->IsCurrent())
176   Вызывает Invoke(std::index_sequence_for<Args...>())
177 Иначе
179   Если (!event_.has_value())
180     Вызывает event_.emplace()
183   Вызывает t->PostTask([this] { Invoke(std::index_sequence_for<Args...>()); RTC_DCHECK(event_.has_value()); event_.value().Set(); })
190   Вызывает RTC_DCHECK(event_.has_value())
191   Вызывает event_.value().Wait(rtc::Event::kForever)
193 Возвращает r_.moved_result()
```

<a id="sym-2019653"></a>

## webrtc::ConstMethodCall::Marshal::__anona1d1bedf0202

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 183 · function

```
webrtc::ConstMethodCall::Marshal::__anona1d1bedf0202
```

Лямбда AST · строки 183–188

```
183 Захват лямбды — [this]
184 Вызывает Invoke(std::index_sequence_for<Args...>())
186 Вызывает RTC_DCHECK(event_.has_value())
187 Вызывает event_.value().Set()
```

<a id="sym-2019654"></a>

## webrtc::ConstMethodCall::Invoke

Source/ThirdParty/WebRTC/5414/Include/pc/proxy.h, строка 198 · function

```
void webrtc::ConstMethodCall::Invoke(std::index_sequence<Is...>)
```

AST · строки 198–200

```
199 Вызывает r_.Invoke(c_, m_, std::move(std::get<Is>(args_))...)
```

<a id="sym-2019655"></a>

## webrtc::RemoteAudioSource::RemoteAudioSource

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 46 · prototype

```
webrtc::RemoteAudioSource::RemoteAudioSource(TaskQueueBase * worker_thread,OnAudioChannelGoneAction on_audio_channel_gone_action)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019656"></a>

## webrtc::RemoteAudioSource::Start

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 52 · prototype

```
void webrtc::RemoteAudioSource::Start(cricket::VoiceMediaChannel * media_channel,absl::optional<uint32_t> ssrc)
```

Комментарий исходника

```
Register and unregister remote audio source with the underlying media
engine.
```

<a id="sym-2019657"></a>

## webrtc::RemoteAudioSource::Stop

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 54 · prototype

```
void webrtc::RemoteAudioSource::Stop(cricket::VoiceMediaChannel * media_channel,absl::optional<uint32_t> ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019658"></a>

## webrtc::RemoteAudioSource::SetState

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 56 · prototype

```
void webrtc::RemoteAudioSource::SetState(SourceState new_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019659"></a>

## webrtc::RemoteAudioSource::state

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 59 · prototype

```
MediaSourceInterface::SourceState webrtc::RemoteAudioSource::state() const
```

Комментарий исходника

```
MediaSourceInterface implementation.
```

<a id="sym-2019660"></a>

## webrtc::RemoteAudioSource::remote

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 60 · prototype

```
bool webrtc::RemoteAudioSource::remote() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019661"></a>

## webrtc::RemoteAudioSource::SetVolume

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 63 · prototype

```
void webrtc::RemoteAudioSource::SetVolume(double volume)
```

Комментарий исходника

```
AudioSourceInterface implementation.
```

<a id="sym-2019662"></a>

## webrtc::RemoteAudioSource::RegisterAudioObserver

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 64 · prototype

```
void webrtc::RemoteAudioSource::RegisterAudioObserver(AudioObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019663"></a>

## webrtc::RemoteAudioSource::UnregisterAudioObserver

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 65 · prototype

```
void webrtc::RemoteAudioSource::UnregisterAudioObserver(AudioObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019664"></a>

## webrtc::RemoteAudioSource::AddSink

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 67 · prototype

```
void webrtc::RemoteAudioSource::AddSink(AudioTrackSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019665"></a>

## webrtc::RemoteAudioSource::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 68 · prototype

```
void webrtc::RemoteAudioSource::RemoveSink(AudioTrackSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019666"></a>

## webrtc::RemoteAudioSource::OnData

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 77 · prototype

```
void webrtc::RemoteAudioSource::OnData(const AudioSinkInterface::Data & audio)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019667"></a>

## webrtc::RemoteAudioSource::OnAudioChannelGone

Source/ThirdParty/WebRTC/5414/Include/pc/remote_audio_source.h, строка 78 · prototype

```
void webrtc::RemoteAudioSource::OnAudioChannelGone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019668"></a>

## webrtc::RTCStatsCollector::Create

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 62 · prototype

```
rtc::scoped_refptr<RTCStatsCollector> webrtc::RTCStatsCollector::Create(PeerConnectionInternal * pc,int64_t cache_lifetime_us=50* rtc::kNumMicrosecsPerMillisec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019669"></a>

## webrtc::RTCStatsCollector::GetStatsReport

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 73 · prototype

```
void webrtc::RTCStatsCollector::GetStatsReport(rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Комментарий исходника

```
Gets a recent stats report. If there is a report cached that is still fresh
it is returned, otherwise new stats are gathered and returned. A report is
considered fresh for `cache_lifetime_` ms. const RTCStatsReports are safe
to use across multiple threads and may be destructed on any thread.
If the optional selector argument is used, stats are filtered according to
stats selection algorithm before delivery.
https://w3c.github.io/webrtc-pc/#dfn-stats-selection-algorithm
```

<a id="sym-2019670"></a>

## webrtc::RTCStatsCollector::GetStatsReport

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 76 · prototype

```
void webrtc::RTCStatsCollector::GetStatsReport(rtc::scoped_refptr<RtpSenderInternal> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Комментарий исходника

```
If `selector` is null the selection algorithm is still applied (interpreted
as: no RTP streams are sent by selector). The result is empty.
```

<a id="sym-2019671"></a>

## webrtc::RTCStatsCollector::GetStatsReport

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 80 · prototype

```
void webrtc::RTCStatsCollector::GetStatsReport(rtc::scoped_refptr<RtpReceiverInternal> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Комментарий исходника

```
If `selector` is null the selection algorithm is still applied (interpreted
as: no RTP streams are received by selector). The result is empty.
```

<a id="sym-2019672"></a>

## webrtc::RTCStatsCollector::ClearCachedStatsReport

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 88 · prototype

```
void webrtc::RTCStatsCollector::ClearCachedStatsReport()
```

Комментарий исходника

```
Clears the cache's reference to the most recent stats report. Subsequently
calling `GetStatsReport` guarantees fresh stats. This method must be called
any time the PeerConnection visibly changes as a result of an API call as
per
https://w3c.github.io/webrtc-stats/#guidelines-for-getstats-results-caching-throttling
and it must be called any time negotiation happens.
```

<a id="sym-2019673"></a>

## webrtc::RTCStatsCollector::WaitForPendingRequest

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 92 · prototype

```
void webrtc::RTCStatsCollector::WaitForPendingRequest()
```

Комментарий исходника

```
If there is a `GetStatsReport` requests in-flight, waits until it has been
completed. Must be called on the signaling thread.
```

<a id="sym-2019674"></a>

## webrtc::RTCStatsCollector::RTCStatsCollector

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 95 · prototype

```
webrtc::RTCStatsCollector::RTCStatsCollector(PeerConnectionInternal * pc,int64_t cache_lifetime_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019675"></a>

## webrtc::RTCStatsCollector::~RTCStatsCollector

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 96 · prototype

```
webrtc::RTCStatsCollector::~RTCStatsCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019676"></a>

## webrtc::RTCStatsCollector::CertificateStatsPair::Copy

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 102 · prototype

```
CertificateStatsPair webrtc::RTCStatsCollector::CertificateStatsPair::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019677"></a>

## webrtc::RTCStatsCollector::ProducePartialResultsOnSignalingThreadImpl

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 106 · prototype

```
void webrtc::RTCStatsCollector::ProducePartialResultsOnSignalingThreadImpl(int64_t timestamp_us,RTCStatsReport * partial_report)
```

Комментарий исходника

```
Stats gathering on a particular thread. Virtual for the sake of testing.
```

<a id="sym-2019678"></a>

## webrtc::RTCStatsCollector::ProducePartialResultsOnNetworkThreadImpl

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 109 · prototype

```
void webrtc::RTCStatsCollector::ProducePartialResultsOnNetworkThreadImpl(int64_t timestamp_us,const std::map<std::string,cricket::TransportStats> & transport_stats_by_name,const std::map<std::string,CertificateStatsPair> & transport_cert_stats,RTCStatsReport * partial_report)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019679"></a>

## webrtc::RTCStatsCollector::RequestInfo::RequestInfo

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 122 · prototype

```
webrtc::RTCStatsCollector::RequestInfo::RequestInfo(rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Комментарий исходника

```
Constructs with FilterMode::kAll.
```

<a id="sym-2019680"></a>

## webrtc::RTCStatsCollector::RequestInfo::RequestInfo

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 126 · prototype

```
webrtc::RTCStatsCollector::RequestInfo::RequestInfo(rtc::scoped_refptr<RtpSenderInternal> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Комментарий исходника

```
Constructs with FilterMode::kSenderSelector. The selection algorithm is
applied even if `selector` is null, resulting in an empty report.
```

<a id="sym-2019681"></a>

## webrtc::RTCStatsCollector::RequestInfo::RequestInfo

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 130 · prototype

```
webrtc::RTCStatsCollector::RequestInfo::RequestInfo(rtc::scoped_refptr<RtpReceiverInternal> selector,rtc::scoped_refptr<RTCStatsCollectorCallback> callback)
```

Комментарий исходника

```
Constructs with FilterMode::kReceiverSelector. The selection algorithm is
applied even if `selector` is null, resulting in an empty report.
```

<a id="sym-2019682"></a>

## webrtc::RTCStatsCollector::RequestInfo::filter_mode

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 133 · function

```
FilterMode webrtc::RTCStatsCollector::RequestInfo::filter_mode() const
```

AST · строки 133–133

```
133 Возвращает filter_mode_
```

<a id="sym-2019683"></a>

## webrtc::RTCStatsCollector::RequestInfo::callback

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 134 · function

```
rtc::scoped_refptr<RTCStatsCollectorCallback> webrtc::RTCStatsCollector::RequestInfo::callback() const
```

AST · строки 134–136

```
135 Возвращает callback_
```

<a id="sym-2019684"></a>

## webrtc::RTCStatsCollector::RequestInfo::sender_selector

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 137 · function

```
rtc::scoped_refptr<RtpSenderInternal> webrtc::RTCStatsCollector::RequestInfo::sender_selector() const
```

AST · строки 137–140

```
138 Вызывает RTC_DCHECK(filter_mode_ == FilterMode::kSenderSelector)
139 Возвращает sender_selector_
```

<a id="sym-2019685"></a>

## webrtc::RTCStatsCollector::RequestInfo::receiver_selector

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 141 · function

```
rtc::scoped_refptr<RtpReceiverInternal> webrtc::RTCStatsCollector::RequestInfo::receiver_selector() const
```

AST · строки 141–144

```
142 Вызывает RTC_DCHECK(filter_mode_ == FilterMode::kReceiverSelector)
143 Возвращает receiver_selector_
```

<a id="sym-2019686"></a>

## webrtc::RTCStatsCollector::RequestInfo::RequestInfo

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 147 · prototype

```
webrtc::RTCStatsCollector::RequestInfo::RequestInfo(FilterMode filter_mode,rtc::scoped_refptr<RTCStatsCollectorCallback> callback,rtc::scoped_refptr<RtpSenderInternal> sender_selector,rtc::scoped_refptr<RtpReceiverInternal> receiver_selector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019687"></a>

## webrtc::RTCStatsCollector::GetStatsReportInternal

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 158 · prototype

```
void webrtc::RTCStatsCollector::GetStatsReportInternal(RequestInfo request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019688"></a>

## webrtc::RTCStatsCollector::DeliverCachedReport

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 175 · prototype

```
void webrtc::RTCStatsCollector::DeliverCachedReport(rtc::scoped_refptr<const RTCStatsReport> cached_report,std::vector<RequestInfo> requests)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019689"></a>

## webrtc::RTCStatsCollector::ProduceCertificateStats_n

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 180 · prototype

```
void webrtc::RTCStatsCollector::ProduceCertificateStats_n(int64_t timestamp_us,const std::map<std::string,CertificateStatsPair> & transport_cert_stats,RTCStatsReport * report) const
```

Комментарий исходника

```
Produces `RTCCertificateStats`.
```

<a id="sym-2019690"></a>

## webrtc::RTCStatsCollector::ProduceDataChannelStats_s

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 185 · prototype

```
void webrtc::RTCStatsCollector::ProduceDataChannelStats_s(int64_t timestamp_us,RTCStatsReport * report) const
```

Комментарий исходника

```
Produces `RTCDataChannelStats`.
```

<a id="sym-2019691"></a>

## webrtc::RTCStatsCollector::ProduceIceCandidateAndPairStats_n

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 188 · prototype

```
void webrtc::RTCStatsCollector::ProduceIceCandidateAndPairStats_n(int64_t timestamp_us,const std::map<std::string,cricket::TransportStats> & transport_stats_by_name,const Call::Stats & call_stats,RTCStatsReport * report) const
```

Комментарий исходника

```
Produces `RTCIceCandidatePairStats` and `RTCIceCandidateStats`.
```

<a id="sym-2019692"></a>

## webrtc::RTCStatsCollector::ProduceMediaStreamStats_s

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 195 · prototype

```
void webrtc::RTCStatsCollector::ProduceMediaStreamStats_s(int64_t timestamp_us,RTCStatsReport * report) const
```

Комментарий исходника

```
Produces `RTCMediaStreamStats`.
```

<a id="sym-2019693"></a>

## webrtc::RTCStatsCollector::ProduceMediaStreamTrackStats_s

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 198 · prototype

```
void webrtc::RTCStatsCollector::ProduceMediaStreamTrackStats_s(int64_t timestamp_us,RTCStatsReport * report) const
```

Комментарий исходника

```
Produces `RTCMediaStreamTrackStats`.
```

<a id="sym-2019694"></a>

## webrtc::RTCStatsCollector::ProduceMediaSourceStats_s

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 202 · prototype

```
void webrtc::RTCStatsCollector::ProduceMediaSourceStats_s(int64_t timestamp_us,RTCStatsReport * report) const
```

Комментарий исходника

```
Produces RTCMediaSourceStats, including RTCAudioSourceStats and
RTCVideoSourceStats.
```

<a id="sym-2019695"></a>

## webrtc::RTCStatsCollector::ProducePeerConnectionStats_s

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 205 · prototype

```
void webrtc::RTCStatsCollector::ProducePeerConnectionStats_s(int64_t timestamp_us,RTCStatsReport * report) const
```

Комментарий исходника

```
Produces `RTCPeerConnectionStats`.
```

<a id="sym-2019696"></a>

## webrtc::RTCStatsCollector::ProduceRTPStreamStats_n

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 212 · prototype

```
void webrtc::RTCStatsCollector::ProduceRTPStreamStats_n(int64_t timestamp_us,const std::vector<RtpTransceiverStatsInfo> & transceiver_stats_infos,RTCStatsReport * report) const
```

Комментарий исходника

```
Produces `RTCInboundRTPStreamStats`, `RTCOutboundRTPStreamStats`,
`RTCRemoteInboundRtpStreamStats`, `RTCRemoteOutboundRtpStreamStats` and any
referenced `RTCCodecStats`. This has to be invoked after transport stats
have been created because some metrics are calculated through lookup of
other metrics.
```

<a id="sym-2019697"></a>

## webrtc::RTCStatsCollector::ProduceAudioRTPStreamStats_n

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 216 · prototype

```
void webrtc::RTCStatsCollector::ProduceAudioRTPStreamStats_n(int64_t timestamp_us,const RtpTransceiverStatsInfo & stats,RTCStatsReport * report) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019698"></a>

## webrtc::RTCStatsCollector::ProduceVideoRTPStreamStats_n

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 219 · prototype

```
void webrtc::RTCStatsCollector::ProduceVideoRTPStreamStats_n(int64_t timestamp_us,const RtpTransceiverStatsInfo & stats,RTCStatsReport * report) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019699"></a>

## webrtc::RTCStatsCollector::ProduceTransportStats_n

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 223 · prototype

```
void webrtc::RTCStatsCollector::ProduceTransportStats_n(int64_t timestamp_us,const std::map<std::string,cricket::TransportStats> & transport_stats_by_name,const std::map<std::string,CertificateStatsPair> & transport_cert_stats,RTCStatsReport * report) const
```

Комментарий исходника

```
Produces `RTCTransportStats`.
```

<a id="sym-2019700"></a>

## webrtc::RTCStatsCollector::PrepareTransportCertificateStats_n

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 232 · prototype

```
std::map<std::string,CertificateStatsPair> webrtc::RTCStatsCollector::PrepareTransportCertificateStats_n(const std::map<std::string,cricket::TransportStats> & transport_stats_by_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019701"></a>

## webrtc::RTCStatsCollector::PrepareTransceiverStatsInfosAndCallStats_s_w_n

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 236 · prototype

```
void webrtc::RTCStatsCollector::PrepareTransceiverStatsInfosAndCallStats_s_w_n()
```

Комментарий исходника

```
The results are stored in `transceiver_stats_infos_` and `call_stats_`.
```

<a id="sym-2019702"></a>

## webrtc::RTCStatsCollector::ProducePartialResultsOnSignalingThread

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 239 · prototype

```
void webrtc::RTCStatsCollector::ProducePartialResultsOnSignalingThread(int64_t timestamp_us)
```

Комментарий исходника

```
Stats gathering on a particular thread.
```

<a id="sym-2019703"></a>

## webrtc::RTCStatsCollector::ProducePartialResultsOnNetworkThread

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 240 · prototype

```
void webrtc::RTCStatsCollector::ProducePartialResultsOnNetworkThread(int64_t timestamp_us,absl::optional<std::string> sctp_transport_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019704"></a>

## webrtc::RTCStatsCollector::MergeNetworkReport_s

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 245 · prototype

```
void webrtc::RTCStatsCollector::MergeNetworkReport_s()
```

Комментарий исходника

```
Merges `network_report_` into `partial_report_` and completes the request.
This is a NO-OP if `network_report_` is null.
```

<a id="sym-2019705"></a>

## webrtc::RTCStatsCollector::OnSctpDataChannelCreated

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 248 · prototype

```
void webrtc::RTCStatsCollector::OnSctpDataChannelCreated(SctpDataChannel * channel)
```

Комментарий исходника

```
Slots for signals (sigslot) that are wired up to `pc_`.
```

<a id="sym-2019706"></a>

## webrtc::RTCStatsCollector::OnDataChannelOpened

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 250 · prototype

```
void webrtc::RTCStatsCollector::OnDataChannelOpened(DataChannelInterface * channel)
```

Комментарий исходника

```
Slots for signals (sigslot) that are wired up to `channel`.
```

<a id="sym-2019707"></a>

## webrtc::RTCStatsCollector::OnDataChannelClosed

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 251 · prototype

```
void webrtc::RTCStatsCollector::OnDataChannelClosed(DataChannelInterface * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019708"></a>

## webrtc::RTCStatsCollector::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 291 · prototype

```
std::map<std::string,CertificateStatsPair> cached_certificates_by_transport_ webrtc::RTCStatsCollector::RTC_GUARDED_BY(cached_certificates_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019709"></a>

## webrtc::RTCStatsCollector::InternalRecord::InternalRecord

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 306 · function

```
webrtc::RTCStatsCollector::InternalRecord::InternalRecord()
```

AST · строки 306–306

```
306 Инициализирует — : data_channels_opened(0), data_channels_closed(0)
306 Пустое тело функции.
```

<a id="sym-2019710"></a>

## webrtc::CandidateTypeToRTCIceCandidateTypeForTesting

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 322 · prototype

```
const char * webrtc::CandidateTypeToRTCIceCandidateTypeForTesting(const std::string & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019711"></a>

## webrtc::DataStateToRTCDataChannelStateForTesting

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_collector.h, строка 324 · prototype

```
const char * webrtc::DataStateToRTCDataChannelStateForTesting(DataChannelInterface::DataState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019712"></a>

## webrtc::TakeReferencedStats

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_traversal.h, строка 28 · prototype

```
rtc::scoped_refptr<RTCStatsReport> webrtc::TakeReferencedStats(rtc::scoped_refptr<RTCStatsReport> report,const std::vector<std::string> & ids)
```

Комментарий исходника

```
Traverses the stats graph, taking all stats objects that are directly or
indirectly accessible from and including the stats objects identified by
`ids`, returning them as a new stats report.
This is meant to be used to implement the stats selection algorithm.
https://w3c.github.io/webrtc-pc/#dfn-stats-selection-algorithm
```

<a id="sym-2019713"></a>

## webrtc::GetStatsReferencedIds

Source/ThirdParty/WebRTC/5414/Include/pc/rtc_stats_traversal.h, строка 40 · prototype

```
std::vector<const std::string * > webrtc::GetStatsReferencedIds(const RTCStats & stats)
```

Комментарий исходника

```
Gets pointers to the string values of any members in `stats` that are used as
references for looking up other stats objects in the same report by ID. The
pointers are valid for the lifetime of `stats` assumings its members are not
modified.

For example, RTCCodecStats contains "transportId"
(RTCCodecStats::transport_id) referencing an RTCTransportStats.
https://w3c.github.io/webrtc-stats/#dom-rtccodecstats-transportid
```

<a id="sym-2019714"></a>

## cricket::RtcpMuxFilter::RtcpMuxFilter

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 21 · prototype

```
cricket::RtcpMuxFilter::RtcpMuxFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019715"></a>

## cricket::RtcpMuxFilter::IsFullyActive

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 24 · prototype

```
bool cricket::RtcpMuxFilter::IsFullyActive() const
```

Комментарий исходника

```
Whether RTCP mux has been negotiated with a final answer (not provisional).
```

<a id="sym-2019716"></a>

## cricket::RtcpMuxFilter::IsProvisionallyActive

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 29 · prototype

```
bool cricket::RtcpMuxFilter::IsProvisionallyActive() const
```

Комментарий исходника

```
Whether RTCP mux has been negotiated with a provisional answer; this means
a later answer could disable RTCP mux, and so the RTCP transport should
not be disposed yet.
```

<a id="sym-2019717"></a>

## cricket::RtcpMuxFilter::IsActive

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 33 · prototype

```
bool cricket::RtcpMuxFilter::IsActive() const
```

Комментарий исходника

```
Whether the filter is active, i.e. has RTCP mux been properly negotiated,
either with a final or provisional answer.
```

<a id="sym-2019718"></a>

## cricket::RtcpMuxFilter::SetActive

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 37 · prototype

```
void cricket::RtcpMuxFilter::SetActive()
```

Комментарий исходника

```
Make the filter active (fully, not provisionally) regardless of the
current state. This should be used when an endpoint *requires* RTCP mux.
```

<a id="sym-2019719"></a>

## cricket::RtcpMuxFilter::SetOffer

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 40 · prototype

```
bool cricket::RtcpMuxFilter::SetOffer(bool offer_enable,ContentSource src)
```

Комментарий исходника

```
Specifies whether the offer indicates the use of RTCP mux.
```

<a id="sym-2019720"></a>

## cricket::RtcpMuxFilter::SetProvisionalAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 43 · prototype

```
bool cricket::RtcpMuxFilter::SetProvisionalAnswer(bool answer_enable,ContentSource src)
```

Комментарий исходника

```
Specifies whether the provisional answer indicates the use of RTCP mux.
```

<a id="sym-2019721"></a>

## cricket::RtcpMuxFilter::SetAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 46 · prototype

```
bool cricket::RtcpMuxFilter::SetAnswer(bool answer_enable,ContentSource src)
```

Комментарий исходника

```
Specifies whether the answer indicates the use of RTCP mux.
```

<a id="sym-2019722"></a>

## cricket::RtcpMuxFilter::ExpectOffer

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 49 · prototype

```
bool cricket::RtcpMuxFilter::ExpectOffer(bool offer_enable,ContentSource source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019723"></a>

## cricket::RtcpMuxFilter::ExpectAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/rtcp_mux_filter.h, строка 50 · prototype

```
bool cricket::RtcpMuxFilter::ExpectAnswer(ContentSource source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019724"></a>

## webrtc::RtpTransceiverDirectionFromSendRecv

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_media_utils.h, строка 22 · prototype

```
RtpTransceiverDirection webrtc::RtpTransceiverDirectionFromSendRecv(bool send,bool recv)
```

Комментарий исходника

```
Returns the RtpTransceiverDirection that satisfies specified send and receive
conditions.
```

<a id="sym-2019725"></a>

## webrtc::RtpTransceiverDirectionHasSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_media_utils.h, строка 26 · prototype

```
bool webrtc::RtpTransceiverDirectionHasSend(RtpTransceiverDirection direction)
```

Комментарий исходника

```
Returns true only if the direction will send media.
```

<a id="sym-2019726"></a>

## webrtc::RtpTransceiverDirectionHasRecv

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_media_utils.h, строка 29 · prototype

```
bool webrtc::RtpTransceiverDirectionHasRecv(RtpTransceiverDirection direction)
```

Комментарий исходника

```
Returns true only if the direction will receive media.
```

<a id="sym-2019727"></a>

## webrtc::RtpTransceiverDirectionReversed

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_media_utils.h, строка 33 · prototype

```
RtpTransceiverDirection webrtc::RtpTransceiverDirectionReversed(RtpTransceiverDirection direction)
```

Комментарий исходника

```
Returns the RtpTransceiverDirection which is the reverse of the given
direction.
```

<a id="sym-2019728"></a>

## webrtc::RtpTransceiverDirectionWithSendSet

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_media_utils.h, строка 37 · prototype

```
RtpTransceiverDirection webrtc::RtpTransceiverDirectionWithSendSet(RtpTransceiverDirection direction,bool send=true)
```

Комментарий исходника

```
Returns the RtpTransceiverDirection with its send component set to `send`.
```

<a id="sym-2019729"></a>

## webrtc::RtpTransceiverDirectionWithRecvSet

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_media_utils.h, строка 42 · prototype

```
RtpTransceiverDirection webrtc::RtpTransceiverDirectionWithRecvSet(RtpTransceiverDirection direction,bool recv=true)
```

Комментарий исходника

```
Returns the RtpTransceiverDirection with its recv component set to `recv`.
```

<a id="sym-2019730"></a>

## webrtc::RtpTransceiverDirectionToString

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_media_utils.h, строка 47 · prototype

```
const char * webrtc::RtpTransceiverDirectionToString(RtpTransceiverDirection direction)
```

Комментарий исходника

```
Returns an unspecified string representation of the given direction.
```

<a id="sym-2019731"></a>

## webrtc::RtpTransceiverDirectionIntersection

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_media_utils.h, строка 50 · prototype

```
RtpTransceiverDirection webrtc::RtpTransceiverDirectionIntersection(RtpTransceiverDirection lhs,RtpTransceiverDirection rhs)
```

Комментарий исходника

```
Returns the intersection of the directions of two transceivers.
```

<a id="sym-2019732"></a>

## webrtc::operator <<

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_media_utils.h, строка 55 · function

```
std::ostream & webrtc::operator <<(std::ostream & os,RtpTransceiverDirection direction)
```

Границы Ctags · строки 55–59

```
58 Возвращает os << RtpTransceiverDirectionToString(direction)
```

<a id="sym-2019733"></a>

## webrtc::ToCricketFeedbackParam

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 46 · prototype

```
RTCErrorOr<cricket::FeedbackParam> webrtc::ToCricketFeedbackParam(const RtcpFeedback & feedback)
```

Комментарий исходника

```
Returns error on invalid input. Certain message types are only valid for
certain feedback types.
```

<a id="sym-2019734"></a>

## webrtc::ToCricketCodec

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 52 · prototype

```
RTCErrorOr<C> webrtc::ToCricketCodec(const RtpCodecParameters & codec)
```

Комментарий исходника

```
Verifies that the codec kind is correct, and it has mandatory parameters
filled, with values in valid ranges.
```

<a id="sym-2019735"></a>

## webrtc::ToCricketCodecs

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 57 · prototype

```
RTCErrorOr<std::vector<C>> webrtc::ToCricketCodecs(const std::vector<RtpCodecParameters> & codecs)
```

Комментарий исходника

```
Verifies that payload types aren't duplicated, in addition to normal
validation.
```

<a id="sym-2019736"></a>

## webrtc::ToCricketStreamParamsVec

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 62 · prototype

```
RTCErrorOr<cricket::StreamParamsVec> webrtc::ToCricketStreamParamsVec(const std::vector<RtpEncodingParameters> & encodings)
```

Комментарий исходника

```
SSRCs are allowed to be ommitted. This may be used for receive parameters
where SSRCs are unsignaled.
```

<a id="sym-2019737"></a>

## webrtc::ToRtcpFeedback

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 79 · prototype

```
absl::optional<RtcpFeedback> webrtc::ToRtcpFeedback(const cricket::FeedbackParam & cricket_feedback)
```

Комментарий исходника

```
Returns empty value if `cricket_feedback` is a feedback type not
supported/recognized.
```

<a id="sym-2019738"></a>

## webrtc::ToRtpEncodings

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 82 · prototype

```
std::vector<RtpEncodingParameters> webrtc::ToRtpEncodings(const cricket::StreamParamsVec & stream_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019739"></a>

## webrtc::ToRtpCodecParameters

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 86 · prototype

```
RtpCodecParameters webrtc::ToRtpCodecParameters(const C & cricket_codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019740"></a>

## webrtc::ToRtpCodecCapability

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 89 · prototype

```
RtpCodecCapability webrtc::ToRtpCodecCapability(const C & cricket_codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019741"></a>

## webrtc::ToRtpCapabilities

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 92 · prototype

```
RtpCapabilities webrtc::ToRtpCapabilities(const std::vector<C> & cricket_codecs,const cricket::RtpHeaderExtensions & cricket_extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019742"></a>

## webrtc::ToRtpParameters

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_parameters_conversion.h, строка 97 · prototype

```
RtpParameters webrtc::ToRtpParameters(const std::vector<C> & cricket_codecs,const cricket::RtpHeaderExtensions & cricket_extensions,const cricket::StreamParamsVec & stream_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019743"></a>

## webrtc::RtpReceiverInternal::Stop

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 47 · prototype

```
void webrtc::RtpReceiverInternal::Stop()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019744"></a>

## webrtc::RtpReceiverInternal::SetMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 56 · prototype

```
void webrtc::RtpReceiverInternal::SetMediaChannel(cricket::MediaChannel * media_channel)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019745"></a>

## webrtc::RtpReceiverInternal::SetupMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 60 · prototype

```
void webrtc::RtpReceiverInternal::SetupMediaChannel(uint32_t ssrc)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019746"></a>

## webrtc::RtpReceiverInternal::SetupUnsignaledMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 64 · prototype

```
void webrtc::RtpReceiverInternal::SetupUnsignaledMediaChannel()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019747"></a>

## webrtc::RtpReceiverInternal::set_transport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 66 · prototype

```
void webrtc::RtpReceiverInternal::set_transport(rtc::scoped_refptr<DtlsTransportInterface> dtls_transport)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019748"></a>

## webrtc::RtpReceiverInternal::ssrc

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 70 · prototype

```
uint32_t webrtc::RtpReceiverInternal::ssrc() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019749"></a>

## webrtc::RtpReceiverInternal::NotifyFirstPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 74 · prototype

```
void webrtc::RtpReceiverInternal::NotifyFirstPacketReceived()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019750"></a>

## webrtc::RtpReceiverInternal::set_stream_ids

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 79 · prototype

```
void webrtc::RtpReceiverInternal::set_stream_ids(std::vector<std::string> stream_ids)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019751"></a>

## webrtc::RtpReceiverInternal::SetStreams

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 83 · prototype

```
void webrtc::RtpReceiverInternal::SetStreams(const std::vector<rtc::scoped_refptr<MediaStreamInterface>> & streams)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019752"></a>

## webrtc::RtpReceiverInternal::AttachmentId

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 89 · prototype

```
int webrtc::RtpReceiverInternal::AttachmentId() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019753"></a>

## webrtc::RtpReceiverInternal::GenerateUniqueId

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 92 · prototype

```
int webrtc::RtpReceiverInternal::GenerateUniqueId()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019754"></a>

## webrtc::RtpReceiverInternal::CreateStreamsFromIds

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_receiver.h, строка 95 · prototype

```
std::vector<rtc::scoped_refptr<MediaStreamInterface>> webrtc::RtpReceiverInternal::CreateStreamsFromIds(std::vector<std::string> stream_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019755"></a>

## webrtc::UnimplementedRtpParameterHasValue

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 48 · prototype

```
bool webrtc::UnimplementedRtpParameterHasValue(const RtpParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019756"></a>

## webrtc::RtpSenderInternal::SetMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 57 · prototype

```
void webrtc::RtpSenderInternal::SetMediaChannel(cricket::MediaChannel * media_channel)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019757"></a>

## webrtc::RtpSenderInternal::SetSsrc

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 63 · prototype

```
void webrtc::RtpSenderInternal::SetSsrc(uint32_t ssrc)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019758"></a>

## webrtc::RtpSenderInternal::set_stream_ids

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 65 · prototype

```
void webrtc::RtpSenderInternal::set_stream_ids(const std::vector<std::string> & stream_ids)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019759"></a>

## webrtc::RtpSenderInternal::set_init_send_encodings

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 66 · prototype

```
void webrtc::RtpSenderInternal::set_init_send_encodings(const std::vector<RtpEncodingParameters> & init_send_encodings)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019760"></a>

## webrtc::RtpSenderInternal::set_transport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 68 · prototype

```
void webrtc::RtpSenderInternal::set_transport(rtc::scoped_refptr<DtlsTransportInterface> dtls_transport)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019761"></a>

## webrtc::RtpSenderInternal::Stop

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 71 · prototype

```
void webrtc::RtpSenderInternal::Stop()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019762"></a>

## webrtc::RtpSenderInternal::GetParametersInternal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 75 · prototype

```
RtpParameters webrtc::RtpSenderInternal::GetParametersInternal() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019763"></a>

## webrtc::RtpSenderInternal::SetParametersInternal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 76 · prototype

```
RTCError webrtc::RtpSenderInternal::SetParametersInternal(const RtpParameters & parameters)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019764"></a>

## webrtc::RtpSenderInternal::GetParametersInternalWithAllLayers

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 81 · prototype

```
RtpParameters webrtc::RtpSenderInternal::GetParametersInternalWithAllLayers() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019765"></a>

## webrtc::RtpSenderInternal::SetParametersInternalWithAllLayers

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 82 · prototype

```
RTCError webrtc::RtpSenderInternal::SetParametersInternalWithAllLayers(const RtpParameters & parameters)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019766"></a>

## webrtc::RtpSenderInternal::CheckSVCParameters

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 86 · function

```
RTCError webrtc::RtpSenderInternal::CheckSVCParameters(const RtpParameters & parameters)
```

Возвращает результат webrtc::RTCError::OK без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает webrtc::RTCError::OK()
```

<a id="sym-2019767"></a>

## webrtc::RtpSenderInternal::AttachmentId

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 93 · prototype

```
int webrtc::RtpSenderInternal::AttachmentId() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019768"></a>

## webrtc::RtpSenderInternal::DisableEncodingLayers

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 97 · prototype

```
RTCError webrtc::RtpSenderInternal::DisableEncodingLayers(const std::vector<std::string> & rid)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019769"></a>

## webrtc::RtpSenderInternal::SetTransceiverAsStopped

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 100 · prototype

```
void webrtc::RtpSenderInternal::SetTransceiverAsStopped()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019770"></a>

## webrtc::RtpSenderInternal::SetVideoCodecPreferences

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 104 · prototype

```
void webrtc::RtpSenderInternal::SetVideoCodecPreferences(std::vector<cricket::VideoCodec> codec_preferences)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019771"></a>

## webrtc::RtpSenderBase::SetStreamsObserver::~SetStreamsObserver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 113 · prototype

```
webrtc::RtpSenderBase::SetStreamsObserver::~SetStreamsObserver()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2019772"></a>

## webrtc::RtpSenderBase::SetStreamsObserver::OnSetStreams

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 114 · prototype

```
void webrtc::RtpSenderBase::SetStreamsObserver::OnSetStreams()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019773"></a>

## webrtc::RtpSenderBase::SetMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 121 · prototype

```
void webrtc::RtpSenderBase::SetMediaChannel(cricket::MediaChannel * media_channel)
```

Комментарий исходника

```
Sets the underlying MediaEngine channel associated with this RtpSender.
A VoiceMediaChannel should be used for audio RtpSenders and
a VideoMediaChannel should be used for video RtpSenders.
Must call SetMediaChannel(nullptr) before the media channel is destroyed.
```

<a id="sym-2019774"></a>

## webrtc::RtpSenderBase::SetTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 123 · prototype

```
bool webrtc::RtpSenderBase::SetTrack(MediaStreamTrackInterface * track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019775"></a>

## webrtc::RtpSenderBase::track

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 124 · function

```
rtc::scoped_refptr<MediaStreamTrackInterface> webrtc::RtpSenderBase::track() const
```

AST · строки 124–129

```
128 Возвращает track_
```

<a id="sym-2019776"></a>

## webrtc::RtpSenderBase::GetParameters

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 131 · prototype

```
RtpParameters webrtc::RtpSenderBase::GetParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019777"></a>

## webrtc::RtpSenderBase::SetParameters

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 132 · prototype

```
RTCError webrtc::RtpSenderBase::SetParameters(const RtpParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019778"></a>

## webrtc::RtpSenderBase::GetParametersInternal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 136 · prototype

```
RtpParameters webrtc::RtpSenderBase::GetParametersInternal() const
```

Комментарий исходника

```
`GetParameters` and `SetParameters` operate with a transactional model.
Allow access to get/set parameters without invalidating transaction id.
```

<a id="sym-2019779"></a>

## webrtc::RtpSenderBase::SetParametersInternal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 137 · prototype

```
RTCError webrtc::RtpSenderBase::SetParametersInternal(const RtpParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019780"></a>

## webrtc::RtpSenderBase::GetParametersInternalWithAllLayers

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 138 · prototype

```
RtpParameters webrtc::RtpSenderBase::GetParametersInternalWithAllLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019781"></a>

## webrtc::RtpSenderBase::SetParametersInternalWithAllLayers

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 139 · prototype

```
RTCError webrtc::RtpSenderBase::SetParametersInternalWithAllLayers(const RtpParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019782"></a>

## webrtc::RtpSenderBase::SetSsrc

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 146 · prototype

```
void webrtc::RtpSenderBase::SetSsrc(uint32_t ssrc)
```

Комментарий исходника

```
Used to set the SSRC of the sender, once a local description has been set.
If `ssrc` is 0, this indiates that the sender should disconnect from the
underlying transport (this occurs if the sender isn't seen in a local
description).
```

<a id="sym-2019783"></a>

## webrtc::RtpSenderBase::ssrc

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 147 · function

```
uint32_t webrtc::RtpSenderBase::ssrc() const
```

AST · строки 147–152

```
151 Возвращает ssrc_
```

<a id="sym-2019784"></a>

## webrtc::RtpSenderBase::stream_ids

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 154 · function

```
std::vector<std::string> webrtc::RtpSenderBase::stream_ids() const
```

AST · строки 154–157

```
155 Вызывает RTC_DCHECK_RUN_ON(signaling_thread_)
156 Возвращает stream_ids_
```

<a id="sym-2019785"></a>

## webrtc::RtpSenderBase::set_stream_ids

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 158 · function

```
void webrtc::RtpSenderBase::set_stream_ids(const std::vector<std::string> & stream_ids)
```

Выполняет присваивание stream_ids_ из stream_ids. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–160

```
159 Записывает в stream_ids_ значение stream_ids
```

<a id="sym-2019786"></a>

## webrtc::RtpSenderBase::SetStreams

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 161 · prototype

```
void webrtc::RtpSenderBase::SetStreams(const std::vector<std::string> & stream_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019787"></a>

## webrtc::RtpSenderBase::id

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 163 · function

```
std::string webrtc::RtpSenderBase::id() const
```

AST · строки 163–163

```
163 Возвращает id_
```

<a id="sym-2019788"></a>

## webrtc::RtpSenderBase::set_init_send_encodings

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 165 · function

```
void webrtc::RtpSenderBase::set_init_send_encodings(const std::vector<RtpEncodingParameters> & init_send_encodings)
```

Выполняет присваивание init_parameters_.encodings из init_send_encodings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в init_parameters_.encodings значение init_send_encodings
```

<a id="sym-2019789"></a>

## webrtc::RtpSenderBase::init_send_encodings

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 169 · function

```
std::vector<RtpEncodingParameters> webrtc::RtpSenderBase::init_send_encodings() const
```

AST · строки 169–172

```
170 Вызывает RTC_DCHECK_RUN_ON(signaling_thread_)
171 Возвращает init_parameters_.encodings
```

<a id="sym-2019790"></a>

## webrtc::RtpSenderBase::set_transport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 174 · function

```
void webrtc::RtpSenderBase::set_transport(rtc::scoped_refptr<DtlsTransportInterface> dtls_transport)
```

Выполняет присваивание dtls_transport_ из dtls_transport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в dtls_transport_ значение dtls_transport
```

<a id="sym-2019791"></a>

## webrtc::RtpSenderBase::dtls_transport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 178 · function

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::RtpSenderBase::dtls_transport() const
```

AST · строки 178–181

```
179 Вызывает RTC_DCHECK_RUN_ON(signaling_thread_)
180 Возвращает dtls_transport_
```

<a id="sym-2019792"></a>

## webrtc::RtpSenderBase::SetFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 183 · prototype

```
void webrtc::RtpSenderBase::SetFrameEncryptor(rtc::scoped_refptr<FrameEncryptorInterface> frame_encryptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019793"></a>

## webrtc::RtpSenderBase::GetFrameEncryptor

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 186 · function

```
rtc::scoped_refptr<FrameEncryptorInterface> webrtc::RtpSenderBase::GetFrameEncryptor() const
```

AST · строки 186–189

```
188 Возвращает frame_encryptor_
```

<a id="sym-2019794"></a>

## webrtc::RtpSenderBase::Stop

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 191 · prototype

```
void webrtc::RtpSenderBase::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019795"></a>

## webrtc::RtpSenderBase::AttachmentId

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 196 · function

```
int webrtc::RtpSenderBase::AttachmentId() const
```

AST · строки 196–196

```
196 Возвращает attachment_id_
```

<a id="sym-2019796"></a>

## webrtc::RtpSenderBase::DisableEncodingLayers

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 200 · prototype

```
RTCError webrtc::RtpSenderBase::DisableEncodingLayers(const std::vector<std::string> & rid)
```

Комментарий исходника

```
Disables the layers identified by the specified RIDs.
If the specified list is empty, this is a no-op.
```

<a id="sym-2019797"></a>

## webrtc::RtpSenderBase::SetEncoderToPacketizerFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 202 · prototype

```
void webrtc::RtpSenderBase::SetEncoderToPacketizerFrameTransformer(rtc::scoped_refptr<FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019798"></a>

## webrtc::RtpSenderBase::SetEncoderSelector

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 205 · prototype

```
void webrtc::RtpSenderBase::SetEncoderSelector(std::unique_ptr<VideoEncoderFactory::EncoderSelectorInterface> encoder_selector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019799"></a>

## webrtc::RtpSenderBase::SetEncoderSelectorOnChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 209 · prototype

```
void webrtc::RtpSenderBase::SetEncoderSelectorOnChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019800"></a>

## webrtc::RtpSenderBase::SetTransceiverAsStopped

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 211 · function

```
void webrtc::RtpSenderBase::SetTransceiverAsStopped()
```

AST · строки 211–214

```
212 Вызывает RTC_DCHECK_RUN_ON(signaling_thread_)
213 Записывает в is_transceiver_stopped_ значение true
```

<a id="sym-2019801"></a>

## webrtc::RtpSenderBase::SetVideoCodecPreferences

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 216 · function

```
void webrtc::RtpSenderBase::SetVideoCodecPreferences(std::vector<cricket::VideoCodec> codec_preferences)
```

Выполняет присваивание video_codec_preferences_ из codec_preferences. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в video_codec_preferences_ значение codec_preferences
```

<a id="sym-2019802"></a>

## webrtc::RtpSenderBase::RtpSenderBase

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 225 · prototype

```
webrtc::RtpSenderBase::RtpSenderBase(rtc::Thread * worker_thread,const std::string & id,SetStreamsObserver * set_streams_observer)
```

Комментарий исходника

```
If `set_streams_observer` is not null, it is invoked when SetStreams()
is called. `set_streams_observer` is not owned by this object. If not
null, it must be valid at least until this sender becomes stopped.
```

<a id="sym-2019803"></a>

## webrtc::RtpSenderBase::can_send_track

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 230 · function

```
bool webrtc::RtpSenderBase::can_send_track() const
```

AST · строки 230–230

```
230 Возвращает track_ && ssrc_
```

<a id="sym-2019804"></a>

## webrtc::RtpSenderBase::track_kind

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 232 · prototype

```
std::string webrtc::RtpSenderBase::track_kind() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019805"></a>

## webrtc::RtpSenderBase::SetSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 235 · prototype

```
void webrtc::RtpSenderBase::SetSend()
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019806"></a>

## webrtc::RtpSenderBase::ClearSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 237 · prototype

```
void webrtc::RtpSenderBase::ClearSend()
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019807"></a>

## webrtc::RtpSenderBase::AttachTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 241 · function

```
void webrtc::RtpSenderBase::AttachTrack()
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-2019808"></a>

## webrtc::RtpSenderBase::DetachTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 242 · function

```
void webrtc::RtpSenderBase::DetachTrack()
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-2019809"></a>

## webrtc::RtpSenderBase::AddTrackToStats

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 243 · function

```
void webrtc::RtpSenderBase::AddTrackToStats()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-2019810"></a>

## webrtc::RtpSenderBase::RemoveTrackFromStats

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 244 · function

```
void webrtc::RtpSenderBase::RemoveTrackFromStats()
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-2019811"></a>

## webrtc::RtpSenderBase::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 249 · prototype

```
bool stopped_ webrtc::RtpSenderBase::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019812"></a>

## webrtc::RtpSenderBase::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 250 · prototype

```
bool is_transceiver_stopped_ webrtc::RtpSenderBase::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019813"></a>

## webrtc::LocalAudioSinkAdapter::LocalAudioSinkAdapter

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 288 · prototype

```
webrtc::LocalAudioSinkAdapter::LocalAudioSinkAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019814"></a>

## webrtc::LocalAudioSinkAdapter::~LocalAudioSinkAdapter

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 289 · prototype

```
webrtc::LocalAudioSinkAdapter::~LocalAudioSinkAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019815"></a>

## webrtc::LocalAudioSinkAdapter::OnData

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 293 · prototype

```
void webrtc::LocalAudioSinkAdapter::OnData(const void * audio_data,int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames,absl::optional<int64_t> absolute_capture_timestamp_ms)
```

Комментарий исходника

```
AudioSinkInterface implementation.
```

<a id="sym-2019816"></a>

## webrtc::LocalAudioSinkAdapter::OnData

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 301 · function

```
void webrtc::LocalAudioSinkAdapter::OnData(const void * audio_data,int bits_per_sample,int sample_rate,size_t number_of_channels,size_t number_of_frames)
```

Передаёт управление OnData с аргументами audio_data, bits_per_sample, sample_rate, number_of_channels, number_of_frames, /*absolute_capture_timestamp_ms=*/absl::nullopt. Сам вызов записан как отдельная инструкция.

AST · строки 301–309

```
306 Вызывает OnData(audio_data, bits_per_sample, sample_rate, number_of_channels, number_of_frames, /*absolute_capture_timestamp_ms=*/absl::nullopt)
```

<a id="sym-2019817"></a>

## webrtc::LocalAudioSinkAdapter::NumPreferredChannels

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 312 · function

```
int webrtc::LocalAudioSinkAdapter::NumPreferredChannels() const
```

AST · строки 312–312

```
312 Возвращает num_preferred_channels_
```

<a id="sym-2019818"></a>

## webrtc::LocalAudioSinkAdapter::SetSink

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 315 · prototype

```
void webrtc::LocalAudioSinkAdapter::SetSink(cricket::AudioSource::Sink * sink)
```

Комментарий исходника

```
cricket::AudioSource implementation.
```

<a id="sym-2019819"></a>

## webrtc::AudioRtpSender::Create

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 332 · prototype

```
rtc::scoped_refptr<AudioRtpSender> webrtc::AudioRtpSender::Create(rtc::Thread * worker_thread,const std::string & id,LegacyStatsCollectorInterface * stats,SetStreamsObserver * set_streams_observer)
```

Комментарий исходника

```
Construct an RtpSender for audio with the given sender ID.
The sender is initialized with no track to send and no associated streams.
StatsCollector provided so that Add/RemoveLocalAudioTrack can be called
at the appropriate times.
If `set_streams_observer` is not null, it is invoked when SetStreams()
is called. `set_streams_observer` is not owned by this object. If not
null, it must be valid at least until this sender becomes stopped.
```

<a id="sym-2019820"></a>

## webrtc::AudioRtpSender::~AudioRtpSender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 337 · prototype

```
webrtc::AudioRtpSender::~AudioRtpSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019821"></a>

## webrtc::AudioRtpSender::CanInsertDtmf

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 340 · prototype

```
bool webrtc::AudioRtpSender::CanInsertDtmf()
```

Комментарий исходника

```
DtmfSenderProvider implementation.
```

<a id="sym-2019822"></a>

## webrtc::AudioRtpSender::InsertDtmf

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 341 · prototype

```
bool webrtc::AudioRtpSender::InsertDtmf(int code,int duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019823"></a>

## webrtc::AudioRtpSender::OnChanged

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 344 · prototype

```
void webrtc::AudioRtpSender::OnChanged()
```

Комментарий исходника

```
ObserverInterface implementation.
```

<a id="sym-2019824"></a>

## webrtc::AudioRtpSender::media_type

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 346 · function

```
cricket::MediaType webrtc::AudioRtpSender::media_type() const
```

AST · строки 346–348

```
347 Возвращает cricket::MEDIA_TYPE_AUDIO
```

<a id="sym-2019825"></a>

## webrtc::AudioRtpSender::track_kind

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 349 · function

```
std::string webrtc::AudioRtpSender::track_kind() const
```

AST · строки 349–351

```
350 Возвращает MediaStreamTrackInterface::kAudioKind
```

<a id="sym-2019826"></a>

## webrtc::AudioRtpSender::GetDtmfSender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 353 · prototype

```
rtc::scoped_refptr<DtmfSenderInterface> webrtc::AudioRtpSender::GetDtmfSender() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019827"></a>

## webrtc::AudioRtpSender::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 354 · prototype

```
RTCError webrtc::AudioRtpSender::GenerateKeyFrame(const std::vector<std::string> & rids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019828"></a>

## webrtc::AudioRtpSender::AudioRtpSender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 357 · prototype

```
webrtc::AudioRtpSender::AudioRtpSender(rtc::Thread * worker_thread,const std::string & id,LegacyStatsCollectorInterface * legacy_stats,SetStreamsObserver * set_streams_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019829"></a>

## webrtc::AudioRtpSender::SetSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 362 · prototype

```
void webrtc::AudioRtpSender::SetSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019830"></a>

## webrtc::AudioRtpSender::ClearSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 363 · prototype

```
void webrtc::AudioRtpSender::ClearSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019831"></a>

## webrtc::AudioRtpSender::AttachTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 366 · prototype

```
void webrtc::AudioRtpSender::AttachTrack()
```

Комментарий исходника

```
Hooks to allow custom logic when tracks are attached and detached.
```

<a id="sym-2019832"></a>

## webrtc::AudioRtpSender::DetachTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 367 · prototype

```
void webrtc::AudioRtpSender::DetachTrack()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019833"></a>

## webrtc::AudioRtpSender::AddTrackToStats

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 368 · prototype

```
void webrtc::AudioRtpSender::AddTrackToStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019834"></a>

## webrtc::AudioRtpSender::RemoveTrackFromStats

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 369 · prototype

```
void webrtc::AudioRtpSender::RemoveTrackFromStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019835"></a>

## webrtc::AudioRtpSender::voice_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 372 · function

```
cricket::VoiceMediaChannel * webrtc::AudioRtpSender::voice_media_channel()
```

AST · строки 372–374

```
373 Возвращает static_cast<cricket::VoiceMediaChannel*>(media_channel_)
```

<a id="sym-2019836"></a>

## webrtc::AudioRtpSender::audio_track

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 375 · function

```
rtc::scoped_refptr<AudioTrackInterface> webrtc::AudioRtpSender::audio_track() const
```

AST · строки 375–378

```
376 Возвращает rtc::scoped_refptr<AudioTrackInterface>( static_cast<AudioTrackInterface*>(track_.get()))
```

<a id="sym-2019837"></a>

## webrtc::VideoRtpSender::Create

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 397 · prototype

```
rtc::scoped_refptr<VideoRtpSender> webrtc::VideoRtpSender::Create(rtc::Thread * worker_thread,const std::string & id,SetStreamsObserver * set_streams_observer)
```

Комментарий исходника

```
Construct an RtpSender for video with the given sender ID.
The sender is initialized with no track to send and no associated streams.
If `set_streams_observer` is not null, it is invoked when SetStreams()
is called. `set_streams_observer` is not owned by this object. If not
null, it must be valid at least until this sender becomes stopped.
```

<a id="sym-2019838"></a>

## webrtc::VideoRtpSender::~VideoRtpSender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 401 · prototype

```
webrtc::VideoRtpSender::~VideoRtpSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019839"></a>

## webrtc::VideoRtpSender::OnChanged

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 404 · prototype

```
void webrtc::VideoRtpSender::OnChanged()
```

Комментарий исходника

```
ObserverInterface implementation
```

<a id="sym-2019840"></a>

## webrtc::VideoRtpSender::media_type

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 406 · function

```
cricket::MediaType webrtc::VideoRtpSender::media_type() const
```

AST · строки 406–408

```
407 Возвращает cricket::MEDIA_TYPE_VIDEO
```

<a id="sym-2019841"></a>

## webrtc::VideoRtpSender::track_kind

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 409 · function

```
std::string webrtc::VideoRtpSender::track_kind() const
```

AST · строки 409–411

```
410 Возвращает MediaStreamTrackInterface::kVideoKind
```

<a id="sym-2019842"></a>

## webrtc::VideoRtpSender::GetDtmfSender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 413 · prototype

```
rtc::scoped_refptr<DtmfSenderInterface> webrtc::VideoRtpSender::GetDtmfSender() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019843"></a>

## webrtc::VideoRtpSender::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 414 · prototype

```
RTCError webrtc::VideoRtpSender::GenerateKeyFrame(const std::vector<std::string> & rids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019844"></a>

## webrtc::VideoRtpSender::CheckSVCParameters

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 416 · prototype

```
RTCError webrtc::VideoRtpSender::CheckSVCParameters(const RtpParameters & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019845"></a>

## webrtc::VideoRtpSender::VideoRtpSender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 419 · prototype

```
webrtc::VideoRtpSender::VideoRtpSender(rtc::Thread * worker_thread,const std::string & id,SetStreamsObserver * set_streams_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019846"></a>

## webrtc::VideoRtpSender::SetSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 423 · prototype

```
void webrtc::VideoRtpSender::SetSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019847"></a>

## webrtc::VideoRtpSender::ClearSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 424 · prototype

```
void webrtc::VideoRtpSender::ClearSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019848"></a>

## webrtc::VideoRtpSender::AttachTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 427 · prototype

```
void webrtc::VideoRtpSender::AttachTrack()
```

Комментарий исходника

```
Hook to allow custom logic when tracks are attached.
```

<a id="sym-2019849"></a>

## webrtc::VideoRtpSender::video_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 430 · function

```
cricket::VideoMediaChannel * webrtc::VideoRtpSender::video_media_channel()
```

AST · строки 430–432

```
431 Возвращает static_cast<cricket::VideoMediaChannel*>(media_channel_)
```

<a id="sym-2019850"></a>

## webrtc::VideoRtpSender::video_track

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_sender.h, строка 433 · function

```
rtc::scoped_refptr<VideoTrackInterface> webrtc::VideoRtpSender::video_track() const
```

AST · строки 433–436

```
434 Возвращает rtc::scoped_refptr<VideoTrackInterface>( static_cast<VideoTrackInterface*>(track_.get()))
```

<a id="sym-2019851"></a>

## webrtc::RtpTransceiver::RtpTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 92 · prototype

```
webrtc::RtpTransceiver::RtpTransceiver(cricket::MediaType media_type,ConnectionContext * context)
```

Комментарий исходника

```
Construct a Plan B-style RtpTransceiver with no senders, receivers, or
channel set.
`media_type` specifies the type of RtpTransceiver (and, by transitivity,
the type of senders, receivers, and channel). Can either by audio or video.
```

<a id="sym-2019852"></a>

## webrtc::RtpTransceiver::RtpTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 98 · prototype

```
webrtc::RtpTransceiver::RtpTransceiver(rtc::scoped_refptr<RtpSenderProxyWithInternal<RtpSenderInternal>> sender,rtc::scoped_refptr<RtpReceiverProxyWithInternal<RtpReceiverInternal>> receiver,ConnectionContext * context,std::vector<RtpHeaderExtensionCapability> HeaderExtensionsToOffer,std::function<void ()> on_negotiation_needed)
```

Комментарий исходника

```
Construct a Unified Plan-style RtpTransceiver with the given sender and
receiver. The media type will be derived from the media types of the sender
and receiver. The sender and receiver should have the same media type.
`HeaderExtensionsToOffer` is used for initializing the return value of
HeaderExtensionsToOffer().
```

<a id="sym-2019853"></a>

## webrtc::RtpTransceiver::RtpTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 108 · prototype

```
webrtc::RtpTransceiver::RtpTransceiver(const RtpTransceiver &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2019854"></a>

## webrtc::RtpTransceiver::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 109 · prototype

```
RtpTransceiver & webrtc::RtpTransceiver::operator =(const RtpTransceiver &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2019855"></a>

## webrtc::RtpTransceiver::RtpTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 110 · prototype

```
webrtc::RtpTransceiver::RtpTransceiver(RtpTransceiver &&)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2019856"></a>

## webrtc::RtpTransceiver::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 111 · prototype

```
RtpTransceiver & webrtc::RtpTransceiver::operator =(RtpTransceiver &&)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2019857"></a>

## webrtc::RtpTransceiver::channel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 115 · function

```
cricket::ChannelInterface * webrtc::RtpTransceiver::channel() const
```

Возвращает результат channel_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает channel_.get()
```

<a id="sym-2019858"></a>

## webrtc::RtpTransceiver::CreateChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 118 · prototype

```
RTCError webrtc::RtpTransceiver::CreateChannel(absl::string_view mid,Call * call_ptr,const cricket::MediaConfig & media_config,bool srtp_required,CryptoOptions crypto_options,const cricket::AudioOptions & audio_options,const cricket::VideoOptions & video_options,VideoBitrateAllocatorFactory * video_bitrate_allocator_factory,std::function<RtpTransportInternal * (absl::string_view)> transport_lookup)
```

Комментарий исходника

```
Creates the Voice/VideoChannel and sets it.
```

<a id="sym-2019859"></a>

## webrtc::RtpTransceiver::SetChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 154 · prototype

```
void webrtc::RtpTransceiver::SetChannel(std::unique_ptr<cricket::ChannelInterface> channel,std::function<RtpTransportInternal * (const std::string &)> transport_lookup)
```

Комментарий исходника

```
Sets the Voice/VideoChannel. The caller must pass in the correct channel
implementation based on the type of the transceiver.  The call must
furthermore be made on the signaling thread.

`channel`: The channel instance to be associated with the transceiver.
This must be a valid pointer.
The state of the object
is expected to be newly constructed and not initalized for network
activity (see next parameter for more).

The transceiver takes ownership of `channel`.

`transport_lookup`: This
callback function will be used to look up the `RtpTransport` object
to associate with the channel via `BaseChannel::SetRtpTransport`.
The lookup function will be called on the network thread, synchronously
during the call to `SetChannel`.  This means that the caller of
`SetChannel()` may provide a callback function that references state
that exists within the calling scope of SetChannel (e.g. a variable
on the stack).
The reason for this design is to limit the number of times we jump
synchronously to the network thread from the signaling thread.
The callback allows us to combine the transport lookup with network
state initialization of the channel object.
ClearChannel() must be used before calling SetChannel() again.
```

<a id="sym-2019860"></a>

## webrtc::RtpTransceiver::ClearChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 159 · prototype

```
void webrtc::RtpTransceiver::ClearChannel()
```

Комментарий исходника

```
Clear the association between the transceiver and the channel.
```

<a id="sym-2019861"></a>

## webrtc::RtpTransceiver::AddSender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 163 · prototype

```
void webrtc::RtpTransceiver::AddSender(rtc::scoped_refptr<RtpSenderProxyWithInternal<RtpSenderInternal>> sender)
```

Комментарий исходника

```
Adds an RtpSender of the appropriate type to be owned by this transceiver.
Must not be null.
```

<a id="sym-2019862"></a>

## webrtc::RtpTransceiver::RemoveSender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 168 · prototype

```
bool webrtc::RtpTransceiver::RemoveSender(RtpSenderInterface * sender)
```

Комментарий исходника

```
Removes the given RtpSender. Returns false if the sender is not owned by
this transceiver.
```

<a id="sym-2019863"></a>

## webrtc::RtpTransceiver::senders

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 172 · function

```
std::vector<rtc::scoped_refptr<RtpSenderProxyWithInternal<RtpSenderInternal>>> webrtc::RtpTransceiver::senders() const
```

AST · строки 172–174

```
173 Возвращает senders_
```

<a id="sym-2019864"></a>

## webrtc::RtpTransceiver::AddReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 178 · prototype

```
void webrtc::RtpTransceiver::AddReceiver(rtc::scoped_refptr<RtpReceiverProxyWithInternal<RtpReceiverInternal>> receiver)
```

Комментарий исходника

```
Adds an RtpReceiver of the appropriate type to be owned by this
transceiver. Must not be null.
```

<a id="sym-2019865"></a>

## webrtc::RtpTransceiver::RemoveReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 184 · prototype

```
bool webrtc::RtpTransceiver::RemoveReceiver(RtpReceiverInterface * receiver)
```

Комментарий исходника

```
Removes the given RtpReceiver. Returns false if the sender is not owned by
this transceiver.
```

<a id="sym-2019866"></a>

## webrtc::RtpTransceiver::receivers

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 189 · function

```
std::vector<rtc::scoped_refptr<RtpReceiverProxyWithInternal<RtpReceiverInternal>>> webrtc::RtpTransceiver::receivers() const
```

AST · строки 189–191

```
190 Возвращает receivers_
```

<a id="sym-2019867"></a>

## webrtc::RtpTransceiver::sender_internal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 194 · prototype

```
rtc::scoped_refptr<RtpSenderInternal> webrtc::RtpTransceiver::sender_internal() const
```

Комментарий исходника

```
Returns the backing object for the transceiver's Unified Plan sender.
```

<a id="sym-2019868"></a>

## webrtc::RtpTransceiver::receiver_internal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 197 · prototype

```
rtc::scoped_refptr<RtpReceiverInternal> webrtc::RtpTransceiver::receiver_internal() const
```

Комментарий исходника

```
Returns the backing object for the transceiver's Unified Plan receiver.
```

<a id="sym-2019869"></a>

## webrtc::RtpTransceiver::mline_index

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 204 · function

```
absl::optional<size_t> webrtc::RtpTransceiver::mline_index() const
```

AST · строки 204–204

```
204 Возвращает mline_index_
```

<a id="sym-2019870"></a>

## webrtc::RtpTransceiver::set_mline_index

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 205 · function

```
void webrtc::RtpTransceiver::set_mline_index(absl::optional<size_t> mline_index)
```

Выполняет присваивание mline_index_ из mline_index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–207

```
206 Записывает в mline_index_ значение mline_index
```

<a id="sym-2019871"></a>

## webrtc::RtpTransceiver::set_mid

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 212 · function

```
void webrtc::RtpTransceiver::set_mid(const absl::optional<std::string> & mid)
```

Выполняет присваивание mid_ из mid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–212

```
212 Записывает в mid_ значение mid
```

<a id="sym-2019872"></a>

## webrtc::RtpTransceiver::set_direction

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 217 · function

```
void webrtc::RtpTransceiver::set_direction(RtpTransceiverDirection direction)
```

Выполняет присваивание direction_ из direction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–219

```
218 Записывает в direction_ значение direction
```

<a id="sym-2019873"></a>

## webrtc::RtpTransceiver::set_current_direction

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 224 · prototype

```
void webrtc::RtpTransceiver::set_current_direction(RtpTransceiverDirection direction)
```

Комментарий исходника

```
Sets the current direction for this transceiver as negotiated in an offer/
answer exchange. The current direction is null before an answer with this
transceiver has been set.
```

<a id="sym-2019874"></a>

## webrtc::RtpTransceiver::set_fired_direction

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 229 · prototype

```
void webrtc::RtpTransceiver::set_fired_direction(absl::optional<RtpTransceiverDirection> direction)
```

Комментарий исходника

```
Sets the fired direction for this transceiver. The fired direction is null
until SetRemoteDescription is called or an answer is set (either local or
remote) after which the only valid reason to go back to null is rollback.
```

<a id="sym-2019875"></a>

## webrtc::RtpTransceiver::set_created_by_addtrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 233 · function

```
void webrtc::RtpTransceiver::set_created_by_addtrack(bool created_by_addtrack)
```

Выполняет присваивание created_by_addtrack_ из created_by_addtrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–235

```
234 Записывает в created_by_addtrack_ значение created_by_addtrack
```

<a id="sym-2019876"></a>

## webrtc::RtpTransceiver::set_reused_for_addtrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 238 · function

```
void webrtc::RtpTransceiver::set_reused_for_addtrack(bool reused_for_addtrack)
```

Выполняет присваивание reused_for_addtrack_ из reused_for_addtrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–240

```
239 Записывает в reused_for_addtrack_ значение reused_for_addtrack
```

<a id="sym-2019877"></a>

## webrtc::RtpTransceiver::created_by_addtrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 242 · function

```
bool webrtc::RtpTransceiver::created_by_addtrack() const
```

AST · строки 242–242

```
242 Возвращает created_by_addtrack_
```

<a id="sym-2019878"></a>

## webrtc::RtpTransceiver::reused_for_addtrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 244 · function

```
bool webrtc::RtpTransceiver::reused_for_addtrack() const
```

AST · строки 244–244

```
244 Возвращает reused_for_addtrack_
```

<a id="sym-2019879"></a>

## webrtc::RtpTransceiver::has_ever_been_used_to_send

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 248 · function

```
bool webrtc::RtpTransceiver::has_ever_been_used_to_send() const
```

AST · строки 248–250

```
249 Возвращает has_ever_been_used_to_send_
```

<a id="sym-2019880"></a>

## webrtc::RtpTransceiver::SetPeerConnectionClosed

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 254 · prototype

```
void webrtc::RtpTransceiver::SetPeerConnectionClosed()
```

Комментарий исходника

```
Informs the transceiver that its owning
PeerConnection is closed.
```

<a id="sym-2019881"></a>

## webrtc::RtpTransceiver::StopTransceiverProcedure

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 258 · prototype

```
void webrtc::RtpTransceiver::StopTransceiverProcedure()
```

Комментарий исходника

```
Executes the "stop the RTCRtpTransceiver" procedure from
the webrtc-pc specification, described under the stop() method.
```

<a id="sym-2019882"></a>

## webrtc::RtpTransceiver::media_type

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 265 · prototype

```
cricket::MediaType webrtc::RtpTransceiver::media_type() const
```

Комментарий исходника

```
RtpTransceiverInterface implementation.
```

<a id="sym-2019883"></a>

## webrtc::RtpTransceiver::mid

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 266 · prototype

```
absl::optional<std::string> webrtc::RtpTransceiver::mid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019884"></a>

## webrtc::RtpTransceiver::sender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 267 · prototype

```
rtc::scoped_refptr<RtpSenderInterface> webrtc::RtpTransceiver::sender() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019885"></a>

## webrtc::RtpTransceiver::receiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 268 · prototype

```
rtc::scoped_refptr<RtpReceiverInterface> webrtc::RtpTransceiver::receiver() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019886"></a>

## webrtc::RtpTransceiver::stopped

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 269 · prototype

```
bool webrtc::RtpTransceiver::stopped() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019887"></a>

## webrtc::RtpTransceiver::stopping

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 270 · prototype

```
bool webrtc::RtpTransceiver::stopping() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019888"></a>

## webrtc::RtpTransceiver::direction

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 271 · prototype

```
RtpTransceiverDirection webrtc::RtpTransceiver::direction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019889"></a>

## webrtc::RtpTransceiver::SetDirectionWithError

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 272 · prototype

```
RTCError webrtc::RtpTransceiver::SetDirectionWithError(RtpTransceiverDirection new_direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019890"></a>

## webrtc::RtpTransceiver::current_direction

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 274 · prototype

```
absl::optional<RtpTransceiverDirection> webrtc::RtpTransceiver::current_direction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019891"></a>

## webrtc::RtpTransceiver::fired_direction

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 275 · prototype

```
absl::optional<RtpTransceiverDirection> webrtc::RtpTransceiver::fired_direction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019892"></a>

## webrtc::RtpTransceiver::StopStandard

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 276 · prototype

```
RTCError webrtc::RtpTransceiver::StopStandard()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019893"></a>

## webrtc::RtpTransceiver::StopInternal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 277 · prototype

```
void webrtc::RtpTransceiver::StopInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019894"></a>

## webrtc::RtpTransceiver::SetCodecPreferences

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 278 · prototype

```
RTCError webrtc::RtpTransceiver::SetCodecPreferences(rtc::ArrayView<RtpCodecCapability> codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019895"></a>

## webrtc::RtpTransceiver::codec_preferences

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 280 · function

```
std::vector<RtpCodecCapability> webrtc::RtpTransceiver::codec_preferences() const
```

AST · строки 280–282

```
281 Возвращает codec_preferences_
```

<a id="sym-2019896"></a>

## webrtc::RtpTransceiver::HeaderExtensionsToOffer

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 283 · prototype

```
std::vector<RtpHeaderExtensionCapability> webrtc::RtpTransceiver::HeaderExtensionsToOffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019897"></a>

## webrtc::RtpTransceiver::HeaderExtensionsNegotiated

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 285 · prototype

```
std::vector<RtpHeaderExtensionCapability> webrtc::RtpTransceiver::HeaderExtensionsNegotiated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019898"></a>

## webrtc::RtpTransceiver::SetOfferedRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 287 · prototype

```
RTCError webrtc::RtpTransceiver::SetOfferedRtpHeaderExtensions(rtc::ArrayView<const RtpHeaderExtensionCapability> header_extensions_to_offer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019899"></a>

## webrtc::RtpTransceiver::OnNegotiationUpdate

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 298 · prototype

```
void webrtc::RtpTransceiver::OnNegotiationUpdate(SdpType sdp_type,const cricket::MediaContentDescription * content)
```

Комментарий исходника

```
Called on the signaling thread when the local or remote content description
is updated. Used to update the negotiated header extensions.
TODO(tommi): The implementation of this method is currently very simple and
only used for updating the negotiated headers. However, we're planning to
move all the updates done on the channel from the transceiver into this
method. This will happen with the ownership of the channel object being
moved into the transceiver.
```

<a id="sym-2019900"></a>

## webrtc::RtpTransceiver::media_engine

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 302 · function

```
cricket::MediaEngineInterface * webrtc::RtpTransceiver::media_engine() const
```

Возвращает результат context_->media_engine без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–304

```
303 Возвращает context_->media_engine()
```

<a id="sym-2019901"></a>

## webrtc::RtpTransceiver::context

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 305 · function

```
ConnectionContext * webrtc::RtpTransceiver::context() const
```

AST · строки 305–305

```
305 Возвращает context_
```

<a id="sym-2019902"></a>

## webrtc::RtpTransceiver::OnFirstPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 306 · prototype

```
void webrtc::RtpTransceiver::OnFirstPacketReceived()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019903"></a>

## webrtc::RtpTransceiver::StopSendingAndReceiving

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 307 · prototype

```
void webrtc::RtpTransceiver::StopSendingAndReceiving()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019904"></a>

## webrtc::RtpTransceiver::PushNewMediaChannelAndDeleteChannel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 310 · prototype

```
void webrtc::RtpTransceiver::PushNewMediaChannelAndDeleteChannel(std::unique_ptr<cricket::ChannelInterface> channel_to_delete)
```

Комментарий исходника

```
Delete a channel, and ensure that references to its media channel
are updated before deleting it.
```

<a id="sym-2019905"></a>

## webrtc::RtpTransceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 324 · prototype

```
bool stopped_ webrtc::RtpTransceiver::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019906"></a>

## webrtc::RtpTransceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 325 · prototype

```
bool stopping_ webrtc::RtpTransceiver::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019907"></a>

## webrtc::RtpTransceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transceiver.h, строка 348 · prototype

```
cricket::RtpHeaderExtensions negotiated_header_extensions_ webrtc::RtpTransceiver::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019908"></a>

## webrtc::RtpSenderInfo::RtpSenderInfo

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 52 · function

```
webrtc::RtpSenderInfo::RtpSenderInfo()
```

AST · строки 52–52

```
52 Инициализирует — : first_ssrc(0)
52 Пустое тело функции.
```

<a id="sym-2019909"></a>

## webrtc::RtpSenderInfo::RtpSenderInfo

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 53 · function

```
webrtc::RtpSenderInfo::RtpSenderInfo(const std::string & stream_id,const std::string & sender_id,uint32_t ssrc)
```

AST · строки 53–56

```
56 Инициализирует — : stream_id(stream_id), sender_id(sender_id), first_ssrc(ssrc)
56 Пустое тело функции.
```

<a id="sym-2019910"></a>

## webrtc::RtpSenderInfo::operator ==

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 57 · function

```
bool webrtc::RtpSenderInfo::operator ==(const RtpSenderInfo & other)
```

AST · строки 57–61

```
58 Возвращает this->stream_id == other.stream_id && this->sender_id == other.sender_id && this->first_ssrc == other.first_ssrc
```

<a id="sym-2019911"></a>

## webrtc::RtpTransmissionManager::RtpTransmissionManager

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 74 · prototype

```
webrtc::RtpTransmissionManager::RtpTransmissionManager(bool is_unified_plan,ConnectionContext * context,UsagePattern * usage_pattern,PeerConnectionObserver * observer,LegacyStatsCollectorInterface * legacy_stats,std::function<void ()> on_negotiation_needed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019912"></a>

## webrtc::RtpTransmissionManager::RtpTransmissionManager

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 82 · prototype

```
webrtc::RtpTransmissionManager::RtpTransmissionManager(const RtpTransmissionManager &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2019913"></a>

## webrtc::RtpTransmissionManager::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 83 · prototype

```
RtpTransmissionManager & webrtc::RtpTransmissionManager::operator =(const RtpTransmissionManager &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2019914"></a>

## webrtc::RtpTransmissionManager::Close

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 86 · prototype

```
void webrtc::RtpTransmissionManager::Close()
```

Комментарий исходника

```
Stop activity. In particular, don't call observer_ any more.
```

<a id="sym-2019915"></a>

## webrtc::RtpTransmissionManager::OnSetStreams

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 89 · prototype

```
void webrtc::RtpTransmissionManager::OnSetStreams()
```

Комментарий исходника

```
RtpSenderBase::SetStreamsObserver override.
```

<a id="sym-2019916"></a>

## webrtc::RtpTransmissionManager::AddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 92 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::RtpTransmissionManager::AddTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids,const std::vector<RtpEncodingParameters> * init_send_encodings)
```

Комментарий исходника

```
Add a new track, creating transceiver if required.
```

<a id="sym-2019917"></a>

## webrtc::RtpTransmissionManager::CreateSender

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 99 · prototype

```
rtc::scoped_refptr<RtpSenderProxyWithInternal<RtpSenderInternal>> webrtc::RtpTransmissionManager::CreateSender(cricket::MediaType media_type,const std::string & id,rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids,const std::vector<RtpEncodingParameters> & send_encodings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019918"></a>

## webrtc::RtpTransmissionManager::CreateReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 107 · prototype

```
rtc::scoped_refptr<RtpReceiverProxyWithInternal<RtpReceiverInternal>> webrtc::RtpTransmissionManager::CreateReceiver(cricket::MediaType media_type,const std::string & receiver_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019919"></a>

## webrtc::RtpTransmissionManager::CreateAndAddTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 112 · prototype

```
rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> webrtc::RtpTransmissionManager::CreateAndAddTransceiver(rtc::scoped_refptr<RtpSenderProxyWithInternal<RtpSenderInternal>> sender,rtc::scoped_refptr<RtpReceiverProxyWithInternal<RtpReceiverInternal>> receiver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019920"></a>

## webrtc::RtpTransmissionManager::FindFirstTransceiverForAddedTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 120 · prototype

```
rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> webrtc::RtpTransmissionManager::FindFirstTransceiverForAddedTrack(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<RtpEncodingParameters> * init_send_encodings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019921"></a>

## webrtc::RtpTransmissionManager::GetSendersInternal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 127 · prototype

```
std::vector<rtc::scoped_refptr<RtpSenderProxyWithInternal<RtpSenderInternal>>> webrtc::RtpTransmissionManager::GetSendersInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019922"></a>

## webrtc::RtpTransmissionManager::GetReceiversInternal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 132 · prototype

```
std::vector<rtc::scoped_refptr<RtpReceiverProxyWithInternal<RtpReceiverInternal>>> webrtc::RtpTransmissionManager::GetReceiversInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019923"></a>

## webrtc::RtpTransmissionManager::GetAudioTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 136 · prototype

```
rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> webrtc::RtpTransmissionManager::GetAudioTransceiver() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019924"></a>

## webrtc::RtpTransmissionManager::GetVideoTransceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 139 · prototype

```
rtc::scoped_refptr<RtpTransceiverProxyWithInternal<RtpTransceiver>> webrtc::RtpTransmissionManager::GetVideoTransceiver() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019925"></a>

## webrtc::RtpTransmissionManager::AddAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 142 · prototype

```
void webrtc::RtpTransmissionManager::AddAudioTrack(AudioTrackInterface * track,MediaStreamInterface * stream)
```

Комментарий исходника

```
Add an audio track, reusing or creating the sender.
```

<a id="sym-2019926"></a>

## webrtc::RtpTransmissionManager::RemoveAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 144 · prototype

```
void webrtc::RtpTransmissionManager::RemoveAudioTrack(AudioTrackInterface * track,MediaStreamInterface * stream)
```

Комментарий исходника

```
Plan B: Remove an audio track, removing the sender.
```

<a id="sym-2019927"></a>

## webrtc::RtpTransmissionManager::AddVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 147 · prototype

```
void webrtc::RtpTransmissionManager::AddVideoTrack(VideoTrackInterface * track,MediaStreamInterface * stream)
```

Комментарий исходника

```
Add a video track, reusing or creating the sender.
```

<a id="sym-2019928"></a>

## webrtc::RtpTransmissionManager::RemoveVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 149 · prototype

```
void webrtc::RtpTransmissionManager::RemoveVideoTrack(VideoTrackInterface * track,MediaStreamInterface * stream)
```

Комментарий исходника

```
Plan B: Remove a video track, removing the sender.
```

<a id="sym-2019929"></a>

## webrtc::RtpTransmissionManager::OnRemoteSenderAdded

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 155 · prototype

```
void webrtc::RtpTransmissionManager::OnRemoteSenderAdded(const RtpSenderInfo & sender_info,MediaStreamInterface * stream,cricket::MediaType media_type)
```

Комментарий исходника

```
Triggered when a remote sender has been seen for the first time in a remote
session description. It creates a remote MediaStreamTrackInterface
implementation and triggers CreateAudioReceiver or CreateVideoReceiver.
```

<a id="sym-2019930"></a>

## webrtc::RtpTransmissionManager::OnRemoteSenderRemoved

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 162 · prototype

```
void webrtc::RtpTransmissionManager::OnRemoteSenderRemoved(const RtpSenderInfo & sender_info,MediaStreamInterface * stream,cricket::MediaType media_type)
```

Комментарий исходника

```
Triggered when a remote sender has been removed from a remote session
description. It removes the remote sender with id `sender_id` from a remote
MediaStream and triggers DestroyAudioReceiver or DestroyVideoReceiver.
```

<a id="sym-2019931"></a>

## webrtc::RtpTransmissionManager::OnLocalSenderAdded

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 171 · prototype

```
void webrtc::RtpTransmissionManager::OnLocalSenderAdded(const RtpSenderInfo & sender_info,cricket::MediaType media_type)
```

Комментарий исходника

```
Triggered when a local sender has been seen for the first time in a local
session description.
This method triggers CreateAudioSender or CreateVideoSender if the rtp
streams in the local SessionDescription can be mapped to a MediaStreamTrack
in a MediaStream in `local_streams_`
```

<a id="sym-2019932"></a>

## webrtc::RtpTransmissionManager::OnLocalSenderRemoved

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 179 · prototype

```
void webrtc::RtpTransmissionManager::OnLocalSenderRemoved(const RtpSenderInfo & sender_info,cricket::MediaType media_type)
```

Комментарий исходника

```
Triggered when a local sender has been removed from a local session
description.
This method triggers DestroyAudioSender or DestroyVideoSender if a stream
has been removed from the local SessionDescription and the stream can be
mapped to a MediaStreamTrack in a MediaStream in `local_streams_`.
```

<a id="sym-2019933"></a>

## webrtc::RtpTransmissionManager::GetRemoteSenderInfos

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 182 · prototype

```
std::vector<RtpSenderInfo> * webrtc::RtpTransmissionManager::GetRemoteSenderInfos(cricket::MediaType media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019934"></a>

## webrtc::RtpTransmissionManager::GetLocalSenderInfos

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 184 · prototype

```
std::vector<RtpSenderInfo> * webrtc::RtpTransmissionManager::GetLocalSenderInfos(cricket::MediaType media_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019935"></a>

## webrtc::RtpTransmissionManager::FindSenderInfo

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 186 · prototype

```
const RtpSenderInfo * webrtc::RtpTransmissionManager::FindSenderInfo(const std::vector<RtpSenderInfo> & infos,const std::string & stream_id,const std::string & sender_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019936"></a>

## webrtc::RtpTransmissionManager::FindSenderForTrack

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 192 · prototype

```
rtc::scoped_refptr<RtpSenderProxyWithInternal<RtpSenderInternal>> webrtc::RtpTransmissionManager::FindSenderForTrack(MediaStreamTrackInterface * track) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019937"></a>

## webrtc::RtpTransmissionManager::FindSenderById

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 196 · prototype

```
rtc::scoped_refptr<RtpSenderProxyWithInternal<RtpSenderInternal>> webrtc::RtpTransmissionManager::FindSenderById(const std::string & sender_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019938"></a>

## webrtc::RtpTransmissionManager::FindReceiverById

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 200 · prototype

```
rtc::scoped_refptr<RtpReceiverProxyWithInternal<RtpReceiverInternal>> webrtc::RtpTransmissionManager::FindReceiverById(const std::string & receiver_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019939"></a>

## webrtc::RtpTransmissionManager::transceivers

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 202 · function

```
TransceiverList * webrtc::RtpTransmissionManager::transceivers()
```

Применяет унарный оператор & к transceivers_ и возвращает результат.

AST · строки 202–202

```
202 Возвращает &transceivers_
```

<a id="sym-2019940"></a>

## webrtc::RtpTransmissionManager::transceivers

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 203 · function

```
const TransceiverList * webrtc::RtpTransmissionManager::transceivers() const
```

Применяет унарный оператор & к transceivers_ и возвращает результат.

AST · строки 203–203

```
203 Возвращает &transceivers_
```

<a id="sym-2019941"></a>

## webrtc::RtpTransmissionManager::voice_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 207 · prototype

```
cricket::VoiceMediaChannel * webrtc::RtpTransmissionManager::voice_media_channel() const
```

Комментарий исходника

```
Plan B helpers for getting the voice/video media channels for the single
audio/video transceiver, if it exists.
```

<a id="sym-2019942"></a>

## webrtc::RtpTransmissionManager::video_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 208 · prototype

```
cricket::VideoMediaChannel * webrtc::RtpTransmissionManager::video_media_channel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019943"></a>

## webrtc::RtpTransmissionManager::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 211 · function

```
rtc::Thread * webrtc::RtpTransmissionManager::signaling_thread() const
```

Возвращает результат context_->signaling_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает context_->signaling_thread()
```

<a id="sym-2019944"></a>

## webrtc::RtpTransmissionManager::worker_thread

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 212 · function

```
rtc::Thread * webrtc::RtpTransmissionManager::worker_thread() const
```

Возвращает результат context_->worker_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает context_->worker_thread()
```

<a id="sym-2019945"></a>

## webrtc::RtpTransmissionManager::IsUnifiedPlan

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 213 · function

```
bool webrtc::RtpTransmissionManager::IsUnifiedPlan() const
```

AST · строки 213–213

```
213 Возвращает is_unified_plan_
```

<a id="sym-2019946"></a>

## webrtc::RtpTransmissionManager::NoteUsageEvent

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 214 · function

```
void webrtc::RtpTransmissionManager::NoteUsageEvent(UsageEvent event)
```

Передаёт управление usage_pattern_->NoteUsageEvent с аргументами event. Сам вызов записан как отдельная инструкция.

AST · строки 214–216

```
215 Вызывает usage_pattern_->NoteUsageEvent(event)
```

<a id="sym-2019947"></a>

## webrtc::RtpTransmissionManager::AddTrackUnifiedPlan

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 219 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::RtpTransmissionManager::AddTrackUnifiedPlan(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids,const std::vector<RtpEncodingParameters> * init_send_encodings)
```

Комментарий исходника

```
AddTrack implementation when Unified Plan is specified.
```

<a id="sym-2019948"></a>

## webrtc::RtpTransmissionManager::AddTrackPlanB

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 224 · prototype

```
RTCErrorOr<rtc::scoped_refptr<RtpSenderInterface>> webrtc::RtpTransmissionManager::AddTrackPlanB(rtc::scoped_refptr<MediaStreamTrackInterface> track,const std::vector<std::string> & stream_ids,const std::vector<RtpEncodingParameters> * init_send_encodings)
```

Комментарий исходника

```
AddTrack implementation when Plan B is specified.
```

<a id="sym-2019949"></a>

## webrtc::RtpTransmissionManager::CreateAudioReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 230 · prototype

```
void webrtc::RtpTransmissionManager::CreateAudioReceiver(MediaStreamInterface * stream,const RtpSenderInfo & remote_sender_info)
```

Комментарий исходника

```
Create an RtpReceiver that sources an audio track.
```

<a id="sym-2019950"></a>

## webrtc::RtpTransmissionManager::CreateVideoReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 235 · prototype

```
void webrtc::RtpTransmissionManager::CreateVideoReceiver(MediaStreamInterface * stream,const RtpSenderInfo & remote_sender_info)
```

Комментарий исходника

```
Create an RtpReceiver that sources a video track.
```

<a id="sym-2019951"></a>

## webrtc::RtpTransmissionManager::RemoveAndStopReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 238 · prototype

```
rtc::scoped_refptr<RtpReceiverInterface> webrtc::RtpTransmissionManager::RemoveAndStopReceiver(const RtpSenderInfo & remote_sender_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019952"></a>

## webrtc::RtpTransmissionManager::Observer

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 241 · prototype

```
PeerConnectionObserver * webrtc::RtpTransmissionManager::Observer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019953"></a>

## webrtc::RtpTransmissionManager::OnNegotiationNeeded

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 242 · prototype

```
void webrtc::RtpTransmissionManager::OnNegotiationNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019954"></a>

## webrtc::RtpTransmissionManager::media_engine

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 244 · prototype

```
cricket::MediaEngineInterface * webrtc::RtpTransmissionManager::media_engine() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019955"></a>

## webrtc::RtpTransmissionManager::ssrc_generator

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 246 · function

```
rtc::UniqueRandomIdGenerator * webrtc::RtpTransmissionManager::ssrc_generator() const
```

Возвращает результат context_->ssrc_generator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает context_->ssrc_generator()
```

<a id="sym-2019956"></a>

## webrtc::RtpTransmissionManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 254 · prototype

```
std::vector<RtpSenderInfo> remote_audio_sender_infos_ webrtc::RtpTransmissionManager::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019957"></a>

## webrtc::RtpTransmissionManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 256 · prototype

```
std::vector<RtpSenderInfo> remote_video_sender_infos_ webrtc::RtpTransmissionManager::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019958"></a>

## webrtc::RtpTransmissionManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 258 · prototype

```
std::vector<RtpSenderInfo> local_audio_sender_infos_ webrtc::RtpTransmissionManager::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019959"></a>

## webrtc::RtpTransmissionManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 260 · prototype

```
std::vector<RtpSenderInfo> local_video_sender_infos_ webrtc::RtpTransmissionManager::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019960"></a>

## webrtc::RtpTransmissionManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transmission_manager.h, строка 270 · prototype

```
rtc::WeakPtrFactory<RtpTransmissionManager> weak_ptr_factory_ webrtc::RtpTransmissionManager::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2019961"></a>

## webrtc::RtpTransport::RtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 44 · prototype

```
webrtc::RtpTransport::RtpTransport(const RtpTransport &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2019962"></a>

## webrtc::RtpTransport::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 45 · prototype

```
RtpTransport & webrtc::RtpTransport::operator =(const RtpTransport &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2019963"></a>

## webrtc::RtpTransport::RtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 47 · function

```
webrtc::RtpTransport::RtpTransport(bool rtcp_mux_enabled)
```

AST · строки 47–48

```
48 Инициализирует — : rtcp_mux_enabled_(rtcp_mux_enabled)
48 Пустое тело функции.
```

<a id="sym-2019964"></a>

## webrtc::RtpTransport::rtcp_mux_enabled

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 50 · function

```
bool webrtc::RtpTransport::rtcp_mux_enabled() const
```

AST · строки 50–50

```
50 Возвращает rtcp_mux_enabled_
```

<a id="sym-2019965"></a>

## webrtc::RtpTransport::SetRtcpMuxEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 51 · prototype

```
void webrtc::RtpTransport::SetRtcpMuxEnabled(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019966"></a>

## webrtc::RtpTransport::transport_name

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 53 · prototype

```
const std::string & webrtc::RtpTransport::transport_name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019967"></a>

## webrtc::RtpTransport::SetRtpOption

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 55 · prototype

```
int webrtc::RtpTransport::SetRtpOption(rtc::Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019968"></a>

## webrtc::RtpTransport::SetRtcpOption

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 56 · prototype

```
int webrtc::RtpTransport::SetRtcpOption(rtc::Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019969"></a>

## webrtc::RtpTransport::rtp_packet_transport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 58 · function

```
rtc::PacketTransportInternal * webrtc::RtpTransport::rtp_packet_transport() const
```

AST · строки 58–60

```
59 Возвращает rtp_packet_transport_
```

<a id="sym-2019970"></a>

## webrtc::RtpTransport::SetRtpPacketTransport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 61 · prototype

```
void webrtc::RtpTransport::SetRtpPacketTransport(rtc::PacketTransportInternal * rtp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019971"></a>

## webrtc::RtpTransport::rtcp_packet_transport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 63 · function

```
rtc::PacketTransportInternal * webrtc::RtpTransport::rtcp_packet_transport() const
```

AST · строки 63–65

```
64 Возвращает rtcp_packet_transport_
```

<a id="sym-2019972"></a>

## webrtc::RtpTransport::SetRtcpPacketTransport

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 66 · prototype

```
void webrtc::RtpTransport::SetRtcpPacketTransport(rtc::PacketTransportInternal * rtcp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019973"></a>

## webrtc::RtpTransport::IsReadyToSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 68 · function

```
bool webrtc::RtpTransport::IsReadyToSend() const
```

AST · строки 68–68

```
68 Возвращает ready_to_send_
```

<a id="sym-2019974"></a>

## webrtc::RtpTransport::IsWritable

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 70 · prototype

```
bool webrtc::RtpTransport::IsWritable(bool rtcp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2019975"></a>

## webrtc::RtpTransport::SendRtpPacket

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 72 · prototype

```
bool webrtc::RtpTransport::SendRtpPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019976"></a>

## webrtc::RtpTransport::SendRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 76 · prototype

```
bool webrtc::RtpTransport::SendRtcpPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019977"></a>

## webrtc::RtpTransport::IsSrtpActive

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 80 · function

```
bool webrtc::RtpTransport::IsSrtpActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-2019978"></a>

## webrtc::RtpTransport::UpdateRtpHeaderExtensionMap

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 82 · prototype

```
void webrtc::RtpTransport::UpdateRtpHeaderExtensionMap(const cricket::RtpHeaderExtensions & header_extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019979"></a>

## webrtc::RtpTransport::RegisterRtpDemuxerSink

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 85 · prototype

```
bool webrtc::RtpTransport::RegisterRtpDemuxerSink(const RtpDemuxerCriteria & criteria,RtpPacketSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019980"></a>

## webrtc::RtpTransport::UnregisterRtpDemuxerSink

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 88 · prototype

```
bool webrtc::RtpTransport::UnregisterRtpDemuxerSink(RtpPacketSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019981"></a>

## webrtc::RtpTransport::DemuxPacket

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 92 · prototype

```
void webrtc::RtpTransport::DemuxPacket(rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Комментарий исходника

```
These methods will be used in the subclasses.
```

<a id="sym-2019982"></a>

## webrtc::RtpTransport::SendPacket

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 94 · prototype

```
bool webrtc::RtpTransport::SendPacket(bool rtcp,rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019983"></a>

## webrtc::RtpTransport::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 100 · prototype

```
void webrtc::RtpTransport::OnNetworkRouteChanged(absl::optional<rtc::NetworkRoute> network_route)
```

Комментарий исходника

```
Overridden by SrtpTransport.
```

<a id="sym-2019984"></a>

## webrtc::RtpTransport::OnRtpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 102 · prototype

```
void webrtc::RtpTransport::OnRtpPacketReceived(rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019985"></a>

## webrtc::RtpTransport::OnRtcpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 104 · prototype

```
void webrtc::RtpTransport::OnRtcpPacketReceived(rtc::CopyOnWriteBuffer packet,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019986"></a>

## webrtc::RtpTransport::OnWritableState

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 107 · prototype

```
void webrtc::RtpTransport::OnWritableState(rtc::PacketTransportInternal * packet_transport)
```

Комментарий исходника

```
Overridden by SrtpTransport and DtlsSrtpTransport.
```

<a id="sym-2019987"></a>

## webrtc::RtpTransport::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 110 · prototype

```
void webrtc::RtpTransport::OnReadyToSend(rtc::PacketTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019988"></a>

## webrtc::RtpTransport::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 111 · prototype

```
void webrtc::RtpTransport::OnSentPacket(rtc::PacketTransportInternal * packet_transport,const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019989"></a>

## webrtc::RtpTransport::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 113 · prototype

```
void webrtc::RtpTransport::OnReadPacket(rtc::PacketTransportInternal * transport,const char * data,size_t len,const int64_t & packet_time_us,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2019990"></a>

## webrtc::RtpTransport::SetReadyToSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 121 · prototype

```
void webrtc::RtpTransport::SetReadyToSend(bool rtcp,bool ready)
```

Комментарий исходника

```
Updates "ready to send" for an individual channel and fires
SignalReadyToSend.
```

<a id="sym-2019991"></a>

## webrtc::RtpTransport::MaybeSignalReadyToSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 123 · prototype

```
void webrtc::RtpTransport::MaybeSignalReadyToSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019992"></a>

## webrtc::RtpTransport::IsTransportWritable

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport.h, строка 125 · prototype

```
bool webrtc::RtpTransport::IsTransportWritable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2019993"></a>

## webrtc::RtpTransportInternal::~RtpTransportInternal

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 36 · prototype

```
webrtc::RtpTransportInternal::~RtpTransportInternal()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2019994"></a>

## webrtc::RtpTransportInternal::SetRtcpMuxEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 38 · prototype

```
void webrtc::RtpTransportInternal::SetRtcpMuxEnabled(bool enable)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019995"></a>

## webrtc::RtpTransportInternal::transport_name

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 40 · prototype

```
const std::string & webrtc::RtpTransportInternal::transport_name() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019996"></a>

## webrtc::RtpTransportInternal::SetRtpOption

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 43 · prototype

```
int webrtc::RtpTransportInternal::SetRtpOption(rtc::Socket::Option opt,int value)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019997"></a>

## webrtc::RtpTransportInternal::SetRtcpOption

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 44 · prototype

```
int webrtc::RtpTransportInternal::SetRtcpOption(rtc::Socket::Option opt,int value)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019998"></a>

## webrtc::RtpTransportInternal::rtcp_mux_enabled

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 46 · prototype

```
bool webrtc::RtpTransportInternal::rtcp_mux_enabled() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2019999"></a>

## webrtc::RtpTransportInternal::IsReadyToSend

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 48 · prototype

```
bool webrtc::RtpTransportInternal::IsReadyToSend() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2020000"></a>

## webrtc::RtpTransportInternal::IsWritable

Source/ThirdParty/WebRTC/5414/Include/pc/rtp_transport_internal.h, строка 70 · prototype

```
bool webrtc::RtpTransportInternal::IsWritable(bool rtcp) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

