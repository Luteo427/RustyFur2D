# Записи 2018001–2019000

[По модулям](README.md) · [Предыдущий том](symbols-2018.md) · [Следующий том](symbols-2020.md)

<a id="sym-2018001"></a>

## cricket::PortAllocatorSession::set_generation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 288 · prototype

```
void cricket::PortAllocatorSession::set_generation(uint32_t generation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018002"></a>

## cricket::PortAllocatorSession::UpdateIceParametersInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 297 · function

```
void cricket::PortAllocatorSession::UpdateIceParametersInternal()
```

AST · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-2018003"></a>

## cricket::PortAllocatorSession::username

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 301 · function

```
const std::string & cricket::PortAllocatorSession::username() const
```

Границы Ctags · строки 301–301

```
301 Возвращает ice_ufrag_
```

<a id="sym-2018004"></a>

## cricket::PortAllocatorSession::password

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 302 · function

```
const std::string & cricket::PortAllocatorSession::password() const
```

Границы Ctags · строки 302–302

```
302 Возвращает ice_pwd_
```

<a id="sym-2018005"></a>

## cricket::PortAllocatorSession::SetIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 305 · function

```
void cricket::PortAllocatorSession::SetIceParameters(absl::string_view content_name,int component,absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

AST · строки 305–314

```
309 Записывает в content_name_ значение std::string(content_name)
310 Записывает в component_ значение component
311 Записывает в ice_ufrag_ значение std::string(ice_ufrag)
312 Записывает в ice_pwd_ значение std::string(ice_pwd)
313 Вызывает UpdateIceParametersInternal()
```

<a id="sym-2018006"></a>

## cricket::PortAllocatorSession::set_pooled

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 316 · function

```
void cricket::PortAllocatorSession::set_pooled(bool value)
```

Выполняет присваивание pooled_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 316–316

```
316 Записывает в pooled_ значение value
```

<a id="sym-2018007"></a>

## cricket::PortAllocator::PortAllocator

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 342 · prototype

```
cricket::PortAllocator::PortAllocator()
```

Вхождение вызова · строки 342–342

```
342 В теле другой функции вызывается PortAllocator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2018008"></a>

## cricket::PortAllocator::Initialize

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 347 · prototype

```
void cricket::PortAllocator::Initialize()
```

Комментарий исходника

```
This MUST be called on the PortAllocator's thread after finishing
constructing and configuring the PortAllocator subclasses.
```

<a id="sym-2018009"></a>

## cricket::PortAllocator::set_restrict_ice_credentials_change

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 352 · prototype

```
void cricket::PortAllocator::set_restrict_ice_credentials_change(bool value)
```

Комментарий исходника

```
Set to true if some Ports need to know the ICE credentials when they are
created. This will ensure that the PortAllocator will only match pooled
allocator sessions to the ICE transport with the same credentials.
```

<a id="sym-2018010"></a>

## cricket::PortAllocator::SetConfiguration

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 367 · prototype

```
bool cricket::PortAllocator::SetConfiguration(const ServerAddresses & stun_servers,const std::vector<RelayServerConfig> & turn_servers,int candidate_pool_size,bool prune_turn_ports,webrtc::TurnCustomizer * turn_customizer=nullptr,const absl::optional<int> & stun_candidate_keepalive_interval=absl::nullopt)
```

Комментарий исходника

```
Set STUN and TURN servers to be used in future sessions, and set
candidate pool size, as described in JSEP.

If the servers are changing, and the candidate pool size is nonzero, and
FreezeCandidatePool hasn't been called, existing pooled sessions will be
destroyed and new ones created.

If the servers are not changing but the candidate pool size is, and
FreezeCandidatePool hasn't been called, pooled sessions will be either
created or destroyed as necessary.

Returns true if the configuration could successfully be changed.
Deprecated
```

<a id="sym-2018011"></a>

## cricket::PortAllocator::SetConfiguration

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 374 · prototype

```
bool cricket::PortAllocator::SetConfiguration(const ServerAddresses & stun_servers,const std::vector<RelayServerConfig> & turn_servers,int candidate_pool_size,webrtc::PortPrunePolicy turn_port_prune_policy,webrtc::TurnCustomizer * turn_customizer=nullptr,const absl::optional<int> & stun_candidate_keepalive_interval=absl::nullopt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018012"></a>

## cricket::PortAllocator::SetIceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 382 · prototype

```
void cricket::PortAllocator::SetIceTiebreaker(uint64_t tiebreaker)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018013"></a>

## cricket::PortAllocator::IceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 383 · function

```
uint64_t cricket::PortAllocator::IceTiebreaker() const
```

AST · строки 383–383

```
383 Возвращает tiebreaker_
```

<a id="sym-2018014"></a>

## cricket::PortAllocator::stun_servers

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 385 · function

```
const ServerAddresses & cricket::PortAllocator::stun_servers() const
```

Границы Ctags · строки 385–388

```
386 Вызывает CheckRunOnValidThreadIfInitialized()
387 Возвращает stun_servers_
```

<a id="sym-2018015"></a>

## cricket::PortAllocator::turn_servers

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 390 · function

```
const std::vector<RelayServerConfig> & cricket::PortAllocator::turn_servers() const
```

Границы Ctags · строки 390–393

```
391 Вызывает CheckRunOnValidThreadIfInitialized()
392 Возвращает turn_servers_
```

<a id="sym-2018016"></a>

## cricket::PortAllocator::candidate_pool_size

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 395 · function

```
int cricket::PortAllocator::candidate_pool_size() const
```

AST · строки 395–398

```
396 Вызывает CheckRunOnValidThreadIfInitialized()
397 Возвращает candidate_pool_size_
```

<a id="sym-2018017"></a>

## cricket::PortAllocator::stun_candidate_keepalive_interval

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 400 · function

```
const absl::optional<int> & cricket::PortAllocator::stun_candidate_keepalive_interval() const
```

Границы Ctags · строки 400–403

```
401 Вызывает CheckRunOnValidThreadIfInitialized()
402 Возвращает stun_candidate_keepalive_interval_
```

<a id="sym-2018018"></a>

## cricket::PortAllocator::SetNetworkIgnoreMask

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 410 · prototype

```
void cricket::PortAllocator::SetNetworkIgnoreMask(int network_ignore_mask)
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018019"></a>

## cricket::PortAllocator::SetVpnPreference

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 414 · function

```
void cricket::PortAllocator::SetVpnPreference(webrtc::VpnPreference preference)
```

Выполняет присваивание vpn_preference_ из preference. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 414–416

```
415 Записывает в vpn_preference_ значение preference
```

<a id="sym-2018020"></a>

## cricket::PortAllocator::SetVpnList

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 420 · function

```
void cricket::PortAllocator::SetVpnList(const std::vector<rtc::NetworkMask> & vpn_list)
```

AST · строки 420–420

```
420 Пустое тело функции.
```

<a id="sym-2018021"></a>

## cricket::PortAllocator::CreateSession

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 422 · prototype

```
std::unique_ptr<PortAllocatorSession> cricket::PortAllocator::CreateSession(absl::string_view content_name,int component,absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018022"></a>

## cricket::PortAllocator::TakePooledSession

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 435 · prototype

```
std::unique_ptr<PortAllocatorSession> cricket::PortAllocator::TakePooledSession(absl::string_view content_name,int component,absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

Комментарий исходника

```
Get an available pooled session and set the transport information on it.

Caller takes ownership of the returned session.

If restrict_ice_credentials_change is TRUE, then it will only
return a pooled session with matching ice credentials.
If no pooled sessions are available, returns null.
```

<a id="sym-2018023"></a>

## cricket::PortAllocator::GetPooledSession

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 443 · prototype

```
const PortAllocatorSession * cricket::PortAllocator::GetPooledSession(const IceParameters * ice_credentials=nullptr) const
```

Комментарий исходника

```
Returns the next session that would be returned by TakePooledSession
optionally restricting it to sessions with specified ice credentials.
```

<a id="sym-2018024"></a>

## cricket::PortAllocator::FreezeCandidatePool

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 453 · prototype

```
void cricket::PortAllocator::FreezeCandidatePool()
```

Комментарий исходника

```
After FreezeCandidatePool is called, changing the candidate pool size will
no longer be allowed, and changing ICE servers will not cause pooled
sessions to be recreated.

Expected to be called when SetLocalDescription is called on a
PeerConnection. Can be called safely on any thread as long as not
simultaneously with SetConfiguration.
```

<a id="sym-2018025"></a>

## cricket::PortAllocator::DiscardCandidatePool

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 456 · prototype

```
void cricket::PortAllocator::DiscardCandidatePool()
```

Комментарий исходника

```
Discard any remaining pooled sessions.
```

<a id="sym-2018026"></a>

## cricket::PortAllocator::SanitizeCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 463 · prototype

```
Candidate cricket::PortAllocator::SanitizeCandidate(const Candidate & c) const
```

Комментарий исходника

```
Clears the address and the related address fields of a local candidate to
avoid IP leakage. This is applicable in several scenarios:
1. Sanitization is configured via the candidate filter.
2. Sanitization is configured via the port allocator flags.
3. mDNS concealment of private IPs is enabled.
```

<a id="sym-2018027"></a>

## cricket::PortAllocator::flags

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 465 · function

```
uint32_t cricket::PortAllocator::flags() const
```

AST · строки 465–468

```
466 Вызывает CheckRunOnValidThreadIfInitialized()
467 Возвращает flags_
```

<a id="sym-2018028"></a>

## cricket::PortAllocator::set_flags

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 470 · function

```
void cricket::PortAllocator::set_flags(uint32_t flags)
```

AST · строки 470–473

```
471 Вызывает CheckRunOnValidThreadIfInitialized()
472 Записывает в flags_ значение flags
```

<a id="sym-2018029"></a>

## cricket::PortAllocator::user_agent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 478 · function

```
const std::string & cricket::PortAllocator::user_agent() const
```

Границы Ctags · строки 478–481

```
479 Вызывает CheckRunOnValidThreadIfInitialized()
480 Возвращает agent_
```

<a id="sym-2018030"></a>

## cricket::PortAllocator::proxy

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 483 · function

```
const rtc::ProxyInfo & cricket::PortAllocator::proxy() const
```

Границы Ctags · строки 483–486

```
484 Вызывает CheckRunOnValidThreadIfInitialized()
485 Возвращает proxy_
```

<a id="sym-2018031"></a>

## cricket::PortAllocator::set_proxy

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 488 · function

```
void cricket::PortAllocator::set_proxy(absl::string_view agent,const rtc::ProxyInfo & proxy)
```

AST · строки 488–492

```
489 Вызывает CheckRunOnValidThreadIfInitialized()
490 Записывает в agent_ значение std::string(agent)
491 Записывает в proxy_ значение proxy
```

<a id="sym-2018032"></a>

## cricket::PortAllocator::min_port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 495 · function

```
int cricket::PortAllocator::min_port() const
```

AST · строки 495–498

```
496 Вызывает CheckRunOnValidThreadIfInitialized()
497 Возвращает min_port_
```

<a id="sym-2018033"></a>

## cricket::PortAllocator::max_port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 500 · function

```
int cricket::PortAllocator::max_port() const
```

AST · строки 500–503

```
501 Вызывает CheckRunOnValidThreadIfInitialized()
502 Возвращает max_port_
```

<a id="sym-2018034"></a>

## cricket::PortAllocator::SetPortRange

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 505 · function

```
bool cricket::PortAllocator::SetPortRange(int min_port,int max_port)
```

AST · строки 505–514

```
506 Вызывает CheckRunOnValidThreadIfInitialized()
507 Если (min_port > max_port)
508   Возвращает false
511 Записывает в min_port_ значение min_port
512 Записывает в max_port_ значение max_port
513 Возвращает true
```

<a id="sym-2018035"></a>

## cricket::PortAllocator::set_max_ipv6_networks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 524 · function

```
void cricket::PortAllocator::set_max_ipv6_networks(int networks)
```

AST · строки 524–527

```
525 Вызывает CheckRunOnValidThreadIfInitialized()
526 Записывает в max_ipv6_networks_ значение networks
```

<a id="sym-2018036"></a>

## cricket::PortAllocator::max_ipv6_networks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 529 · function

```
int cricket::PortAllocator::max_ipv6_networks()
```

AST · строки 529–532

```
530 Вызывает CheckRunOnValidThreadIfInitialized()
531 Возвращает max_ipv6_networks_
```

<a id="sym-2018037"></a>

## cricket::PortAllocator::step_delay

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 540 · function

```
uint32_t cricket::PortAllocator::step_delay() const
```

AST · строки 540–543

```
541 Вызывает CheckRunOnValidThreadIfInitialized()
542 Возвращает step_delay_
```

<a id="sym-2018038"></a>

## cricket::PortAllocator::set_step_delay

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 545 · function

```
void cricket::PortAllocator::set_step_delay(uint32_t delay)
```

AST · строки 545–548

```
546 Вызывает CheckRunOnValidThreadIfInitialized()
547 Записывает в step_delay_ значение delay
```

<a id="sym-2018039"></a>

## cricket::PortAllocator::allow_tcp_listen

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 550 · function

```
bool cricket::PortAllocator::allow_tcp_listen() const
```

AST · строки 550–553

```
551 Вызывает CheckRunOnValidThreadIfInitialized()
552 Возвращает allow_tcp_listen_
```

<a id="sym-2018040"></a>

## cricket::PortAllocator::set_allow_tcp_listen

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 555 · function

```
void cricket::PortAllocator::set_allow_tcp_listen(bool allow_tcp_listen)
```

AST · строки 555–558

```
556 Вызывает CheckRunOnValidThreadIfInitialized()
557 Записывает в allow_tcp_listen_ значение allow_tcp_listen
```

<a id="sym-2018041"></a>

## cricket::PortAllocator::candidate_filter

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 560 · function

```
uint32_t cricket::PortAllocator::candidate_filter()
```

AST · строки 560–563

```
561 Вызывает CheckRunOnValidThreadIfInitialized()
562 Возвращает candidate_filter_
```

<a id="sym-2018042"></a>

## cricket::PortAllocator::SetCandidateFilter

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 577 · prototype

```
void cricket::PortAllocator::SetCandidateFilter(uint32_t filter)
```

Комментарий исходника

```
The new filter value will be populated to future allocation sessions, when
they are created via CreateSession, and also pooled sessions when one is
taken via TakePooledSession.

A change in the candidate filter also fires a signal
`SignalCandidateFilterChanged`, so that objects subscribed to this signal
can, for example, update the candidate filter for sessions created by this
allocator and already taken by the object.

Specifically for the session taken by the ICE transport, we currently do
not support removing candidate pairs formed with local candidates from this
session that are disabled by the new candidate filter.
```

<a id="sym-2018043"></a>

## cricket::PortAllocator::set_candidate_filter

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 580 · function

```
void cricket::PortAllocator::set_candidate_filter(uint32_t filter)
```

Передаёт управление SetCandidateFilter с аргументами filter. Сам вызов записан как отдельная инструкция.

AST · строки 580–580

```
580 Вызывает SetCandidateFilter(filter)
```

<a id="sym-2018044"></a>

## cricket::PortAllocator::prune_turn_ports

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 583 · function

```
bool cricket::PortAllocator::prune_turn_ports() const
```

AST · строки 583–586

```
584 Вызывает CheckRunOnValidThreadIfInitialized()
585 Возвращает turn_port_prune_policy_ == webrtc::PRUNE_BASED_ON_PRIORITY
```

<a id="sym-2018045"></a>

## cricket::PortAllocator::turn_port_prune_policy

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 588 · function

```
webrtc::PortPrunePolicy cricket::PortAllocator::turn_port_prune_policy() const
```

AST · строки 588–591

```
589 Вызывает CheckRunOnValidThreadIfInitialized()
590 Возвращает turn_port_prune_policy_
```

<a id="sym-2018046"></a>

## cricket::PortAllocator::turn_customizer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 593 · function

```
webrtc::TurnCustomizer * cricket::PortAllocator::turn_customizer()
```

AST · строки 593–596

```
594 Вызывает CheckRunOnValidThreadIfInitialized()
595 Возвращает turn_customizer_
```

<a id="sym-2018047"></a>

## cricket::PortAllocator::GetCandidateStatsFromPooledSessions

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 603 · prototype

```
void cricket::PortAllocator::GetCandidateStatsFromPooledSessions(CandidateStatsList * candidate_stats_list)
```

Комментарий исходника

```
Collect candidate stats from pooled allocator sessions. This can be used to
collect candidate stats without creating an offer/answer or setting local
description. After the local description is set, the ownership of the
pooled session is taken by P2PTransportChannel, and the
candidate stats can be collected from P2PTransportChannel::GetStats.
```

<a id="sym-2018048"></a>

## cricket::PortAllocator::GetPooledIceCredentials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 607 · prototype

```
std::vector<IceParameters> cricket::PortAllocator::GetPooledIceCredentials()
```

Комментарий исходника

```
Return IceParameters of the pooled sessions.
```

<a id="sym-2018049"></a>

## cricket::PortAllocator::CreateSessionInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 616 · prototype

```
PortAllocatorSession * cricket::PortAllocator::CreateSessionInternal(absl::string_view content_name,int component,absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018050"></a>

## cricket::PortAllocator::pooled_sessions

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 622 · function

```
const std::vector<std::unique_ptr<PortAllocatorSession>> & cricket::PortAllocator::pooled_sessions()
```

Границы Ctags · строки 622–624

```
623 Возвращает pooled_sessions_
```

<a id="sym-2018051"></a>

## cricket::PortAllocator::MdnsObfuscationEnabled

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 627 · function

```
bool cricket::PortAllocator::MdnsObfuscationEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 627–627

```
627 Возвращает false
```

<a id="sym-2018052"></a>

## cricket::PortAllocator::CheckRunOnValidThreadIfInitialized

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 631 · function

```
void cricket::PortAllocator::CheckRunOnValidThreadIfInitialized() const
```

AST · строки 631–633

```
632 Вызывает RTC_DCHECK(!initialized_ || thread_checker_.IsCurrent())
```

<a id="sym-2018053"></a>

## cricket::PortAllocator::CheckRunOnValidThreadAndInitialized

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 635 · function

```
void cricket::PortAllocator::CheckRunOnValidThreadAndInitialized() const
```

AST · строки 635–637

```
636 Вызывает RTC_DCHECK(initialized_ && thread_checker_.IsCurrent())
```

<a id="sym-2018054"></a>

## cricket::PortAllocator::FindPooledSession

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 675 · prototype

```
std::vector<std::unique_ptr<PortAllocatorSession>>::const_iterator cricket::PortAllocator::FindPooledSession(const IceParameters * ice_credentials=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018055"></a>

## cricket::PortInterface::~PortInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 50 · prototype

```
cricket::PortInterface::~PortInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018056"></a>

## cricket::PortInterface::Type

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 52 · prototype

```
const std::string & cricket::PortInterface::Type() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018057"></a>

## cricket::PortInterface::Network

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 53 · prototype

```
const rtc::Network * cricket::PortInterface::Network() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018058"></a>

## cricket::PortInterface::SetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 56 · prototype

```
void cricket::PortInterface::SetIceRole(IceRole role)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018059"></a>

## cricket::PortInterface::GetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 57 · prototype

```
IceRole cricket::PortInterface::GetIceRole() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018060"></a>

## cricket::PortInterface::SetIceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 59 · prototype

```
void cricket::PortInterface::SetIceTiebreaker(uint64_t tiebreaker)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018061"></a>

## cricket::PortInterface::IceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 60 · prototype

```
uint64_t cricket::PortInterface::IceTiebreaker() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018062"></a>

## cricket::PortInterface::SharedSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 62 · prototype

```
bool cricket::PortInterface::SharedSocket() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018063"></a>

## cricket::PortInterface::SupportsProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 64 · prototype

```
bool cricket::PortInterface::SupportsProtocol(absl::string_view protocol) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018064"></a>

## cricket::PortInterface::PrepareAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 71 · prototype

```
void cricket::PortInterface::PrepareAddress()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018065"></a>

## cricket::PortInterface::GetConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 74 · prototype

```
Connection * cricket::PortInterface::GetConnection(const rtc::SocketAddress & remote_addr)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018066"></a>

## cricket::PortInterface::CreateConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 78 · prototype

```
Connection * cricket::PortInterface::CreateConnection(const Candidate & remote_candidate,CandidateOrigin origin)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018067"></a>

## cricket::PortInterface::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 82 · prototype

```
int cricket::PortInterface::SetOption(rtc::Socket::Option opt,int value)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018068"></a>

## cricket::PortInterface::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 83 · prototype

```
int cricket::PortInterface::GetOption(rtc::Socket::Option opt,int * value)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018069"></a>

## cricket::PortInterface::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 84 · prototype

```
int cricket::PortInterface::GetError()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018070"></a>

## cricket::PortInterface::GetProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 86 · prototype

```
ProtocolType cricket::PortInterface::GetProtocol() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018071"></a>

## cricket::PortInterface::Candidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 88 · prototype

```
const std::vector<Candidate> & cricket::PortInterface::Candidates() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018072"></a>

## cricket::PortInterface::SendTo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 92 · prototype

```
int cricket::PortInterface::SendTo(const void * data,size_t size,const rtc::SocketAddress & addr,const rtc::PacketOptions & options,bool payload)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018073"></a>

## cricket::PortInterface::SendBindingErrorResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 111 · prototype

```
void cricket::PortInterface::SendBindingErrorResponse(StunMessage * message,const rtc::SocketAddress & addr,int error_code,absl::string_view reason)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018074"></a>

## cricket::PortInterface::SubscribePortDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 118 · prototype

```
void cricket::PortInterface::SubscribePortDestroyed(std::function<void (PortInterface *)> callback)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018075"></a>

## cricket::PortInterface::EnablePortPackets

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 128 · prototype

```
void cricket::PortInterface::EnablePortPackets()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018076"></a>

## cricket::PortInterface::ToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 136 · prototype

```
std::string cricket::PortInterface::ToString() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018077"></a>

## cricket::PortInterface::GetStunStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 138 · prototype

```
void cricket::PortInterface::GetStunStats(absl::optional<StunStats> * stats)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018078"></a>

## cricket::PortInterface::PortInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_interface.h, строка 141 · prototype

```
cricket::PortInterface::PortInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018079"></a>

## cricket::IPseudoTcpNotify::OnTcpOpen

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 34 · prototype

```
void cricket::IPseudoTcpNotify::OnTcpOpen(PseudoTcp * tcp)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018080"></a>

## cricket::IPseudoTcpNotify::OnTcpReadable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 35 · prototype

```
void cricket::IPseudoTcpNotify::OnTcpReadable(PseudoTcp * tcp)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018081"></a>

## cricket::IPseudoTcpNotify::OnTcpWriteable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 36 · prototype

```
void cricket::IPseudoTcpNotify::OnTcpWriteable(PseudoTcp * tcp)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018082"></a>

## cricket::IPseudoTcpNotify::OnTcpClosed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 37 · prototype

```
void cricket::IPseudoTcpNotify::OnTcpClosed(PseudoTcp * tcp,uint32_t error)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018083"></a>

## cricket::IPseudoTcpNotify::TcpWritePacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 41 · prototype

```
WriteResult cricket::IPseudoTcpNotify::TcpWritePacket(PseudoTcp * tcp,const char * buffer,size_t len)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018084"></a>

## cricket::IPseudoTcpNotify::~IPseudoTcpNotify

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 46 · function

```
cricket::IPseudoTcpNotify::~IPseudoTcpNotify()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-2018085"></a>

## cricket::PseudoTcp::Now

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 55 · prototype

```
uint32_t cricket::PseudoTcp::Now()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018086"></a>

## cricket::PseudoTcp::PseudoTcp

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 57 · prototype

```
cricket::PseudoTcp::PseudoTcp(IPseudoTcpNotify * notify,uint32_t conv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018087"></a>

## cricket::PseudoTcp::~PseudoTcp

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 58 · prototype

```
cricket::PseudoTcp::~PseudoTcp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018088"></a>

## cricket::PseudoTcp::Connect

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 60 · prototype

```
int cricket::PseudoTcp::Connect()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018089"></a>

## cricket::PseudoTcp::Recv

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 61 · prototype

```
int cricket::PseudoTcp::Recv(char * buffer,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018090"></a>

## cricket::PseudoTcp::Send

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 62 · prototype

```
int cricket::PseudoTcp::Send(const char * buffer,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018091"></a>

## cricket::PseudoTcp::Close

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 63 · prototype

```
void cricket::PseudoTcp::Close(bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018092"></a>

## cricket::PseudoTcp::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 64 · prototype

```
int cricket::PseudoTcp::GetError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018093"></a>

## cricket::PseudoTcp::State

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 73 · function

```
TcpState cricket::PseudoTcp::State() const
```

AST · строки 73–73

```
73 Возвращает m_state
```

<a id="sym-2018094"></a>

## cricket::PseudoTcp::NotifyMTU

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 76 · prototype

```
void cricket::PseudoTcp::NotifyMTU(uint16_t mtu)
```

Комментарий исходника

```
Call this when the PMTU changes.
```

<a id="sym-2018095"></a>

## cricket::PseudoTcp::NotifyClock

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 80 · prototype

```
void cricket::PseudoTcp::NotifyClock(uint32_t now)
```

Комментарий исходника

```
Call this based on timeout value returned from GetNextClock.
It's ok to call this too frequently.
```

<a id="sym-2018096"></a>

## cricket::PseudoTcp::NotifyPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 84 · prototype

```
bool cricket::PseudoTcp::NotifyPacket(const char * buffer,size_t len)
```

Комментарий исходника

```
Call this whenever a packet arrives.
Returns true if the packet was processed successfully.
```

<a id="sym-2018097"></a>

## cricket::PseudoTcp::GetNextClock

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 88 · prototype

```
bool cricket::PseudoTcp::GetNextClock(uint32_t now,long & timeout)
```

Комментарий исходника

```
Call this to determine the next time NotifyClock should be called.
Returns false if the socket is ready to be destroyed.
```

<a id="sym-2018098"></a>

## cricket::PseudoTcp::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 102 · prototype

```
void cricket::PseudoTcp::GetOption(Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018099"></a>

## cricket::PseudoTcp::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 103 · prototype

```
void cricket::PseudoTcp::SetOption(Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018100"></a>

## cricket::PseudoTcp::GetCongestionWindow

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 106 · prototype

```
uint32_t cricket::PseudoTcp::GetCongestionWindow() const
```

Комментарий исходника

```
Returns current congestion window in bytes.
```

<a id="sym-2018101"></a>

## cricket::PseudoTcp::GetBytesInFlight

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 110 · prototype

```
uint32_t cricket::PseudoTcp::GetBytesInFlight() const
```

Комментарий исходника

```
Returns amount of data in bytes that has been sent, but haven't
been acknowledged.
```

<a id="sym-2018102"></a>

## cricket::PseudoTcp::GetBytesBufferedNotSent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 114 · prototype

```
uint32_t cricket::PseudoTcp::GetBytesBufferedNotSent() const
```

Комментарий исходника

```
Returns number of bytes that were written in buffer and haven't
been sent.
```

<a id="sym-2018103"></a>

## cricket::PseudoTcp::GetRoundTripTimeEstimateMs

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 117 · prototype

```
uint32_t cricket::PseudoTcp::GetRoundTripTimeEstimateMs() const
```

Комментарий исходника

```
Returns current round-trip time estimate in milliseconds.
```

<a id="sym-2018104"></a>

## cricket::PseudoTcp::SSegment::SSegment

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 132 · function

```
cricket::PseudoTcp::SSegment::SSegment(uint32_t s,uint32_t l,bool c)
```

AST · строки 132–133

```
133 Инициализирует — : seq(s), len(l), /*tstamp(0),*/ xmit(0), bCtrl(c)
133 Пустое тело функции.
```

<a id="sym-2018105"></a>

## cricket::PseudoTcp::queue

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 145 · prototype

```
uint32_t cricket::PseudoTcp::queue(const char * data,uint32_t len,bool bCtrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018106"></a>

## cricket::PseudoTcp::packet

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 155 · prototype

```
IPseudoTcpNotify::WriteResult cricket::PseudoTcp::packet(uint32_t seq,uint8_t flags,uint32_t offset,uint32_t len)
```

Комментарий исходника

```
Creates a packet and submits it to the network. This method can either
send payload or just an ACK packet.

`seq` is the sequence number of this packet.
`flags` is the flags for sending this packet.
`offset` is the offset to read from `m_sbuf`.
`len` is the number of bytes to read from `m_sbuf` as payload. If this
value is 0 then this is an ACK packet, otherwise this packet has payload.
```

<a id="sym-2018107"></a>

## cricket::PseudoTcp::parse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 159 · prototype

```
bool cricket::PseudoTcp::parse(const uint8_t * buffer,uint32_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018108"></a>

## cricket::PseudoTcp::attemptSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 161 · prototype

```
void cricket::PseudoTcp::attemptSend(SendFlags sflags=sfNone)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018109"></a>

## cricket::PseudoTcp::closedown

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 163 · prototype

```
void cricket::PseudoTcp::closedown(uint32_t err=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018110"></a>

## cricket::PseudoTcp::clock_check

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 165 · prototype

```
bool cricket::PseudoTcp::clock_check(uint32_t now,long & nTimeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018111"></a>

## cricket::PseudoTcp::process

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 167 · prototype

```
bool cricket::PseudoTcp::process(Segment & seg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018112"></a>

## cricket::PseudoTcp::transmit

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 168 · prototype

```
bool cricket::PseudoTcp::transmit(const SList::iterator & seg,uint32_t now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018113"></a>

## cricket::PseudoTcp::adjustMTU

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 170 · prototype

```
void cricket::PseudoTcp::adjustMTU()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018114"></a>

## cricket::PseudoTcp::isReceiveBufferFull

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 174 · prototype

```
bool cricket::PseudoTcp::isReceiveBufferFull() const
```

Комментарий исходника

```
This method is used in test only to query receive buffer state.
```

<a id="sym-2018115"></a>

## cricket::PseudoTcp::disableWindowScale

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 178 · prototype

```
void cricket::PseudoTcp::disableWindowScale()
```

Комментарий исходника

```
This method is only used in tests, to disable window scaling
support for testing backward compatibility.
```

<a id="sym-2018116"></a>

## cricket::PseudoTcp::queueConnectMessage

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 182 · prototype

```
void cricket::PseudoTcp::queueConnectMessage()
```

Комментарий исходника

```
Queue the connect message with TCP options.
```

<a id="sym-2018117"></a>

## cricket::PseudoTcp::parseOptions

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 185 · prototype

```
void cricket::PseudoTcp::parseOptions(const char * data,uint32_t len)
```

Комментарий исходника

```
Parse TCP options in the header.
```

<a id="sym-2018118"></a>

## cricket::PseudoTcp::applyOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 188 · prototype

```
void cricket::PseudoTcp::applyOption(char kind,const char * data,uint32_t len)
```

Комментарий исходника

```
Apply a TCP option that has been read from the header.
```

<a id="sym-2018119"></a>

## cricket::PseudoTcp::applyWindowScaleOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 191 · prototype

```
void cricket::PseudoTcp::applyWindowScaleOption(uint8_t scale_factor)
```

Комментарий исходника

```
Apply window scale option.
```

<a id="sym-2018120"></a>

## cricket::PseudoTcp::resizeSendBuffer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 194 · prototype

```
void cricket::PseudoTcp::resizeSendBuffer(uint32_t new_size)
```

Комментарий исходника

```
Resize the send buffer with `new_size` in bytes.
```

<a id="sym-2018121"></a>

## cricket::PseudoTcp::resizeReceiveBuffer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 198 · prototype

```
void cricket::PseudoTcp::resizeReceiveBuffer(uint32_t new_size)
```

Комментарий исходника

```
Resize the receive buffer with `new_size` in bytes. This call adjusts
window scale factor `m_swnd_scale` accordingly.
```

<a id="sym-2018122"></a>

## cricket::PseudoTcp::LockedFifoBuffer::LockedFifoBuffer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 202 · prototype

```
cricket::PseudoTcp::LockedFifoBuffer::LockedFifoBuffer(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018123"></a>

## cricket::PseudoTcp::LockedFifoBuffer::~LockedFifoBuffer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 203 · prototype

```
cricket::PseudoTcp::LockedFifoBuffer::~LockedFifoBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018124"></a>

## cricket::PseudoTcp::LockedFifoBuffer::GetBuffered

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 205 · prototype

```
size_t cricket::PseudoTcp::LockedFifoBuffer::GetBuffered() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018125"></a>

## cricket::PseudoTcp::LockedFifoBuffer::SetCapacity

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 206 · prototype

```
bool cricket::PseudoTcp::LockedFifoBuffer::SetCapacity(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018126"></a>

## cricket::PseudoTcp::LockedFifoBuffer::ReadOffset

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 207 · prototype

```
bool cricket::PseudoTcp::LockedFifoBuffer::ReadOffset(void * buffer,size_t bytes,size_t offset,size_t * bytes_read)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018127"></a>

## cricket::PseudoTcp::LockedFifoBuffer::WriteOffset

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 211 · prototype

```
bool cricket::PseudoTcp::LockedFifoBuffer::WriteOffset(const void * buffer,size_t bytes,size_t offset,size_t * bytes_written)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018128"></a>

## cricket::PseudoTcp::LockedFifoBuffer::Read

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 215 · prototype

```
bool cricket::PseudoTcp::LockedFifoBuffer::Read(void * buffer,size_t bytes,size_t * bytes_read)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018129"></a>

## cricket::PseudoTcp::LockedFifoBuffer::Write

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 216 · prototype

```
bool cricket::PseudoTcp::LockedFifoBuffer::Write(const void * buffer,size_t bytes,size_t * bytes_written)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018130"></a>

## cricket::PseudoTcp::LockedFifoBuffer::ConsumeReadData

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 217 · prototype

```
void cricket::PseudoTcp::LockedFifoBuffer::ConsumeReadData(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018131"></a>

## cricket::PseudoTcp::LockedFifoBuffer::ConsumeWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 218 · prototype

```
void cricket::PseudoTcp::LockedFifoBuffer::ConsumeWriteBuffer(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018132"></a>

## cricket::PseudoTcp::LockedFifoBuffer::GetWriteRemaining

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 219 · prototype

```
bool cricket::PseudoTcp::LockedFifoBuffer::GetWriteRemaining(size_t * size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018133"></a>

## cricket::PseudoTcp::LockedFifoBuffer::ReadOffsetLocked

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 222 · prototype

```
bool cricket::PseudoTcp::LockedFifoBuffer::ReadOffsetLocked(void * buffer,size_t bytes,size_t offset,size_t * bytes_read)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018134"></a>

## cricket::PseudoTcp::LockedFifoBuffer::WriteOffsetLocked

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 227 · prototype

```
bool cricket::PseudoTcp::LockedFifoBuffer::WriteOffsetLocked(const void * buffer,size_t bytes,size_t offset,size_t * bytes_written)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018135"></a>

## cricket::PseudoTcp::LockedFifoBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 234 · prototype

```
std::unique_ptr<char[]> buffer_ cricket::PseudoTcp::LockedFifoBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
the allocated buffer
```

<a id="sym-2018136"></a>

## cricket::PseudoTcp::LockedFifoBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 236 · prototype

```
size_t buffer_length_ cricket::PseudoTcp::LockedFifoBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
size of the allocated buffer
```

<a id="sym-2018137"></a>

## cricket::PseudoTcp::LockedFifoBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 238 · prototype

```
size_t data_length_ cricket::PseudoTcp::LockedFifoBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
amount of readable data in the buffer
```

<a id="sym-2018138"></a>

## cricket::PseudoTcp::LockedFifoBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/pseudo_tcp.h, строка 240 · prototype

```
size_t read_position_ cricket::PseudoTcp::LockedFifoBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
offset to the readable data
```

<a id="sym-2018139"></a>

## webrtc::BasicRegatheringController::BasicRegatheringController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 51 · prototype

```
webrtc::BasicRegatheringController::BasicRegatheringController()
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018140"></a>

## webrtc::BasicRegatheringController::BasicRegatheringController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 52 · prototype

```
webrtc::BasicRegatheringController::BasicRegatheringController(const Config & config,cricket::IceTransportInternal * ice_transport,rtc::Thread * thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018141"></a>

## webrtc::BasicRegatheringController::Start

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 59 · prototype

```
void webrtc::BasicRegatheringController::Start()
```

Комментарий исходника

```
TODO(qingsi): Remove this method after implementing a new signal in
P2PTransportChannel and reacting to that signal for the initial schedules
of regathering.
```

<a id="sym-2018142"></a>

## webrtc::BasicRegatheringController::set_allocator_session

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 60 · function

```
void webrtc::BasicRegatheringController::set_allocator_session(cricket::PortAllocatorSession * allocator_session)
```

Выполняет присваивание allocator_session_ из allocator_session. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–62

```
61 Записывает в allocator_session_ значение allocator_session
```

<a id="sym-2018143"></a>

## webrtc::BasicRegatheringController::SetConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 68 · prototype

```
void webrtc::BasicRegatheringController::SetConfig(const Config & config)
```

Комментарий исходника

```
Setting a different config of the regathering interval range on all
networks cancels and reschedules the recurring schedules, if any, of
regathering on all networks. The same applies to the change of the
regathering interval on the failed networks. This rescheduling behavior is
seperately defined for the two config parameters.
```

<a id="sym-2018144"></a>

## webrtc::BasicRegatheringController::OnIceTransportStateChanged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 74 · function

```
void webrtc::BasicRegatheringController::OnIceTransportStateChanged(cricket::IceTransportInternal *)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-2018145"></a>

## webrtc::BasicRegatheringController::OnIceTransportWritableState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 75 · function

```
void webrtc::BasicRegatheringController::OnIceTransportWritableState(rtc::PacketTransportInternal *)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-2018146"></a>

## webrtc::BasicRegatheringController::OnIceTransportReceivingState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 76 · function

```
void webrtc::BasicRegatheringController::OnIceTransportReceivingState(rtc::PacketTransportInternal *)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-2018147"></a>

## webrtc::BasicRegatheringController::OnIceTransportNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 77 · function

```
void webrtc::BasicRegatheringController::OnIceTransportNetworkRouteChanged(absl::optional<rtc::NetworkRoute>)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-2018148"></a>

## webrtc::BasicRegatheringController::ScheduleRecurringRegatheringOnFailedNetworks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 82 · prototype

```
void webrtc::BasicRegatheringController::ScheduleRecurringRegatheringOnFailedNetworks()
```

Комментарий исходника

```
Schedules delayed and repeated regathering of local candidates on failed
networks, where the delay in milliseconds is given by the config. Each
repetition is separated by the same delay. When scheduled, all previous
schedules are canceled.
```

<a id="sym-2018149"></a>

## webrtc::BasicRegatheringController::CancelScheduledRecurringRegatheringOnAllNetworks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/regathering_controller.h, строка 84 · prototype

```
void webrtc::BasicRegatheringController::CancelScheduledRecurringRegatheringOnAllNetworks()
```

Комментарий исходника

```
Cancels regathering scheduled by ScheduleRecurringRegatheringOnAllNetworks.
```

<a id="sym-2018150"></a>

## cricket::UDPPort::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 36 · function

```
std::unique_ptr<UDPPort> cricket::UDPPort::Create(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,rtc::AsyncPacketSocket * socket,absl::string_view username,absl::string_view password,bool emit_local_for_anyaddress,absl::optional<int> stun_keepalive_interval,const webrtc::FieldTrialsView * field_trials=nullptr)
```

AST · строки 36–55

```
47 Объявляет — auto port = absl::WrapUnique( new UDPPort(thread, factory, network, socket, username, password, emit_local_for_anyaddress, field_trials));
50 Вызывает port->set_stun_keepalive_delay(stun_keepalive_interval)
51 Если (!port->Init())
52   Возвращает nullptr
54 Возвращает port
```

<a id="sym-2018151"></a>

## cricket::UDPPort::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 57 · function

```
std::unique_ptr<UDPPort> cricket::UDPPort::Create(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username,absl::string_view password,bool emit_local_for_anyaddress,absl::optional<int> stun_keepalive_interval,const webrtc::FieldTrialsView * field_trials=nullptr)
```

AST · строки 57–77

```
69 Объявляет — auto port = absl::WrapUnique( new UDPPort(thread, factory, network, min_port, max_port, username, password, emit_local_for_anyaddress, field_trials));
72 Вызывает port->set_stun_keepalive_delay(stun_keepalive_interval)
73 Если (!port->Init())
74   Возвращает nullptr
76 Возвращает port
```

<a id="sym-2018152"></a>

## cricket::UDPPort::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 81 · function

```
rtc::SocketAddress cricket::UDPPort::GetLocalAddress() const
```

Возвращает результат socket_->GetLocalAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает socket_->GetLocalAddress()
```

<a id="sym-2018153"></a>

## cricket::UDPPort::server_addresses

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 85 · function

```
const ServerAddresses & cricket::UDPPort::server_addresses() const
```

Границы Ctags · строки 85–85

```
85 Возвращает server_addresses_
```

<a id="sym-2018154"></a>

## cricket::UDPPort::set_server_addresses

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 86 · function

```
void cricket::UDPPort::set_server_addresses(const ServerAddresses & addresses)
```

Выполняет присваивание server_addresses_ из addresses. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–88

```
87 Записывает в server_addresses_ значение addresses
```

<a id="sym-2018155"></a>

## cricket::UDPPort::PrepareAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 90 · prototype

```
void cricket::UDPPort::PrepareAddress()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018156"></a>

## cricket::UDPPort::CreateConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 92 · prototype

```
Connection * cricket::UDPPort::CreateConnection(const Candidate & address,CandidateOrigin origin)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018157"></a>

## cricket::UDPPort::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 94 · prototype

```
int cricket::UDPPort::SetOption(rtc::Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018158"></a>

## cricket::UDPPort::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 95 · prototype

```
int cricket::UDPPort::GetOption(rtc::Socket::Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018159"></a>

## cricket::UDPPort::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 96 · prototype

```
int cricket::UDPPort::GetError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018160"></a>

## cricket::UDPPort::HandleIncomingPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 98 · prototype

```
bool cricket::UDPPort::HandleIncomingPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & remote_addr,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018161"></a>

## cricket::UDPPort::SupportsProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 104 · prototype

```
bool cricket::UDPPort::SupportsProtocol(absl::string_view protocol) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018162"></a>

## cricket::UDPPort::GetProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 105 · prototype

```
ProtocolType cricket::UDPPort::GetProtocol() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018163"></a>

## cricket::UDPPort::GetStunStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 107 · prototype

```
void cricket::UDPPort::GetStunStats(absl::optional<StunStats> * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018164"></a>

## cricket::UDPPort::set_stun_keepalive_delay

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 109 · prototype

```
void cricket::UDPPort::set_stun_keepalive_delay(const absl::optional<int> & delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018165"></a>

## cricket::UDPPort::stun_keepalive_delay

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 110 · function

```
int cricket::UDPPort::stun_keepalive_delay() const
```

AST · строки 110–110

```
110 Возвращает stun_keepalive_delay_
```

<a id="sym-2018166"></a>

## cricket::UDPPort::stun_keepalive_lifetime

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 113 · function

```
int cricket::UDPPort::stun_keepalive_lifetime() const
```

AST · строки 113–113

```
113 Возвращает stun_keepalive_lifetime_
```

<a id="sym-2018167"></a>

## cricket::UDPPort::set_stun_keepalive_lifetime

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 114 · function

```
void cricket::UDPPort::set_stun_keepalive_lifetime(int lifetime)
```

Выполняет присваивание stun_keepalive_lifetime_ из lifetime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–116

```
115 Записывает в stun_keepalive_lifetime_ значение lifetime
```

<a id="sym-2018168"></a>

## cricket::UDPPort::request_manager

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 118 · function

```
StunRequestManager & cricket::UDPPort::request_manager()
```

Границы Ctags · строки 118–118

```
118 Возвращает request_manager_
```

<a id="sym-2018169"></a>

## cricket::UDPPort::UDPPort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 121 · prototype

```
cricket::UDPPort::UDPPort(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username,absl::string_view password,bool emit_local_for_anyaddress,const webrtc::FieldTrialsView * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018170"></a>

## cricket::UDPPort::UDPPort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 131 · prototype

```
cricket::UDPPort::UDPPort(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,rtc::AsyncPacketSocket * socket,absl::string_view username,absl::string_view password,bool emit_local_for_anyaddress,const webrtc::FieldTrialsView * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018171"></a>

## cricket::UDPPort::Init

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 140 · prototype

```
bool cricket::UDPPort::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018172"></a>

## cricket::UDPPort::SendTo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 142 · prototype

```
int cricket::UDPPort::SendTo(const void * data,size_t size,const rtc::SocketAddress & addr,const rtc::PacketOptions & options,bool payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018173"></a>

## cricket::UDPPort::UpdateNetworkCost

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 148 · prototype

```
void cricket::UDPPort::UpdateNetworkCost()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018174"></a>

## cricket::UDPPort::StunDscpValue

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 150 · prototype

```
rtc::DiffServCodePoint cricket::UDPPort::StunDscpValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018175"></a>

## cricket::UDPPort::OnLocalAddressReady

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 152 · prototype

```
void cricket::UDPPort::OnLocalAddressReady(rtc::AsyncPacketSocket * socket,const rtc::SocketAddress & address)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018176"></a>

## cricket::UDPPort::PostAddAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 155 · prototype

```
void cricket::UDPPort::PostAddAddress(bool is_final)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018177"></a>

## cricket::UDPPort::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 157 · prototype

```
void cricket::UDPPort::OnReadPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & remote_addr,const int64_t & packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018178"></a>

## cricket::UDPPort::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 163 · prototype

```
void cricket::UDPPort::OnSentPacket(rtc::AsyncPacketSocket * socket,const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018179"></a>

## cricket::UDPPort::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 166 · prototype

```
void cricket::UDPPort::OnReadyToSend(rtc::AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018180"></a>

## cricket::UDPPort::MaybePrepareStunCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 169 · prototype

```
void cricket::UDPPort::MaybePrepareStunCandidate()
```

Комментарий исходника

```
This method will send STUN binding request if STUN server address is set.
```

<a id="sym-2018181"></a>

## cricket::UDPPort::SendStunBindingRequests

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 171 · prototype

```
void cricket::UDPPort::SendStunBindingRequests()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018182"></a>

## cricket::UDPPort::MaybeSetDefaultLocalAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 177 · prototype

```
bool cricket::UDPPort::MaybeSetDefaultLocalAddress(rtc::SocketAddress * addr) const
```

Комментарий исходника

```
Helper function which will set `addr`'s IP to the default local address if
`addr` is the "any" address and `emit_local_for_anyaddress_` is true. When
returning false, it indicates that the operation has failed and the
address shouldn't be used by any candidate.
```

<a id="sym-2018183"></a>

## cricket::UDPPort::AddressResolver::AddressResolver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 185 · prototype

```
cricket::UDPPort::AddressResolver::AddressResolver(rtc::PacketSocketFactory * factory,std::function<void (const rtc::SocketAddress &,int)> done_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018184"></a>

## cricket::UDPPort::AddressResolver::Resolve

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 189 · prototype

```
void cricket::UDPPort::AddressResolver::Resolve(const rtc::SocketAddress & address,int family,const webrtc::FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018185"></a>

## cricket::UDPPort::AddressResolver::GetResolvedAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 192 · prototype

```
bool cricket::UDPPort::AddressResolver::GetResolvedAddress(const rtc::SocketAddress & input,int family,rtc::SocketAddress * output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018186"></a>

## cricket::UDPPort::ResolveStunAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 212 · prototype

```
void cricket::UDPPort::ResolveStunAddress(const rtc::SocketAddress & stun_addr)
```

Комментарий исходника

```
DNS resolution of the STUN server.
```

<a id="sym-2018187"></a>

## cricket::UDPPort::OnResolveResult

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 213 · prototype

```
void cricket::UDPPort::OnResolveResult(const rtc::SocketAddress & input,int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018188"></a>

## cricket::UDPPort::SendStunBindingRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 218 · prototype

```
void cricket::UDPPort::SendStunBindingRequest(const rtc::SocketAddress & stun_addr)
```

Комментарий исходника

```
Send a STUN binding request to the given address. Calling this method may
cause the set of known server addresses to be modified, eg. by replacing an
unresolved server address with a resolved address.
```

<a id="sym-2018189"></a>

## cricket::UDPPort::OnStunBindingRequestSucceeded

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 221 · prototype

```
void cricket::UDPPort::OnStunBindingRequestSucceeded(int rtt_ms,const rtc::SocketAddress & stun_server_addr,const rtc::SocketAddress & stun_reflected_addr)
```

Комментарий исходника

```
Below methods handles binding request responses.
```

<a id="sym-2018190"></a>

## cricket::UDPPort::OnStunBindingOrResolveRequestFailed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 225 · prototype

```
void cricket::UDPPort::OnStunBindingOrResolveRequestFailed(const rtc::SocketAddress & stun_server_addr,int error_code,absl::string_view reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018191"></a>

## cricket::UDPPort::OnSendPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 231 · prototype

```
void cricket::UDPPort::OnSendPacket(const void * data,size_t size,StunRequest * req)
```

Комментарий исходника

```
Sends STUN requests to the server.
```

<a id="sym-2018192"></a>

## cricket::UDPPort::MaybeSetPortCompleteOrError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 235 · prototype

```
void cricket::UDPPort::MaybeSetPortCompleteOrError()
```

Комментарий исходника

```
TODO(mallinaht) - Move this up to cricket::Port when SignalAddressReady is
changed to SignalPortReady.
```

<a id="sym-2018193"></a>

## cricket::UDPPort::HasCandidateWithAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 237 · prototype

```
bool cricket::UDPPort::HasCandidateWithAddress(const rtc::SocketAddress & addr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018194"></a>

## cricket::UDPPort::GetStunKeepaliveLifetime

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 242 · function

```
int cricket::UDPPort::GetStunKeepaliveLifetime()
```

AST · строки 242–246

```
243 Возвращает (network_cost() >= rtc::kNetworkCostHigh) ? HIGH_COST_PORT_KEEPALIVE_LIFETIME : INFINITE_LIFETIME
```

<a id="sym-2018195"></a>

## cricket::StunPort::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 272 · prototype

```
std::unique_ptr<StunPort> cricket::StunPort::Create(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username,absl::string_view password,const ServerAddresses & servers,absl::optional<int> stun_keepalive_interval,const webrtc::FieldTrialsView * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018196"></a>

## cricket::StunPort::PrepareAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 284 · prototype

```
void cricket::StunPort::PrepareAddress()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018197"></a>

## cricket::StunPort::StunPort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_port.h, строка 287 · prototype

```
cricket::StunPort::StunPort(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username,absl::string_view password,const ServerAddresses & servers,const webrtc::FieldTrialsView * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018198"></a>

## cricket::StunRequestManager::StunRequestManager

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 42 · prototype

```
cricket::StunRequestManager::StunRequestManager(webrtc::TaskQueueBase * thread,std::function<void (const void *,size_t,StunRequest *)> send_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018199"></a>

## cricket::StunRequestManager::~StunRequestManager

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 45 · prototype

```
cricket::StunRequestManager::~StunRequestManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018200"></a>

## cricket::StunRequestManager::Send

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 48 · prototype

```
void cricket::StunRequestManager::Send(StunRequest * request)
```

Комментарий исходника

```
Starts sending the given request (perhaps after a delay).
```

<a id="sym-2018201"></a>

## cricket::StunRequestManager::SendDelayed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 49 · prototype

```
void cricket::StunRequestManager::SendDelayed(StunRequest * request,int delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018202"></a>

## cricket::StunRequestManager::FlushForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 56 · prototype

```
void cricket::StunRequestManager::FlushForTest(int msg_type)
```

Комментарий исходника

```
If `msg_type` is kAllRequestsForTest, sends all pending requests right
away. Otherwise, sends those that have a matching type right away. Only for
testing.
TODO(tommi): Remove this method and update tests that use it to simulate
production code.
```

<a id="sym-2018203"></a>

## cricket::StunRequestManager::HasRequestForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 62 · prototype

```
bool cricket::StunRequestManager::HasRequestForTest(int msg_type)
```

Комментарий исходника

```
Returns true if at least one request with `msg_type` is scheduled for
transmission. For testing only.
TODO(tommi): Remove this method and update tests that use it to simulate
production code.
```

<a id="sym-2018204"></a>

## cricket::StunRequestManager::Clear

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 65 · prototype

```
void cricket::StunRequestManager::Clear()
```

Комментарий исходника

```
Removes all stun requests that were added previously.
```

<a id="sym-2018205"></a>

## cricket::StunRequestManager::CheckResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 69 · prototype

```
bool cricket::StunRequestManager::CheckResponse(StunMessage * msg)
```

Комментарий исходника

```
Determines whether the given message is a response to one of the
outstanding requests, and if so, processes it appropriately.
```

<a id="sym-2018206"></a>

## cricket::StunRequestManager::CheckResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 70 · prototype

```
bool cricket::StunRequestManager::CheckResponse(const char * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018207"></a>

## cricket::StunRequestManager::OnRequestTimedOut

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 73 · prototype

```
void cricket::StunRequestManager::OnRequestTimedOut(StunRequest * request)
```

Комментарий исходника

```
Called from a StunRequest when a timeout occurs.
```

<a id="sym-2018208"></a>

## cricket::StunRequestManager::empty

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 75 · prototype

```
bool cricket::StunRequestManager::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018209"></a>

## cricket::StunRequestManager::network_thread

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 77 · function

```
webrtc::TaskQueueBase * cricket::StunRequestManager::network_thread() const
```

AST · строки 77–77

```
77 Возвращает thread_
```

<a id="sym-2018210"></a>

## cricket::StunRequestManager::SendPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 79 · prototype

```
void cricket::StunRequestManager::SendPacket(const void * data,size_t size,StunRequest * request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018211"></a>

## cricket::StunRequestManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 85 · prototype

```
RequestMap requests_ cricket::StunRequestManager::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018212"></a>

## cricket::StunRequest::StunRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 93 · prototype

```
cricket::StunRequest::StunRequest(StunRequestManager & manager)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018213"></a>

## cricket::StunRequest::StunRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 94 · prototype

```
cricket::StunRequest::StunRequest(StunRequestManager & manager,std::unique_ptr<StunMessage> message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018214"></a>

## cricket::StunRequest::~StunRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 96 · prototype

```
cricket::StunRequest::~StunRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018215"></a>

## cricket::StunRequest::manager

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 99 · function

```
StunRequestManager * cricket::StunRequest::manager()
```

Применяет унарный оператор & к manager_ и возвращает результат.

AST · строки 99–99

```
99 Возвращает &manager_
```

<a id="sym-2018216"></a>

## cricket::StunRequest::id

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 102 · function

```
const std::string & cricket::StunRequest::id() const
```

Возвращает результат msg_->transaction_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–102

```
102 Возвращает msg_->transaction_id()
```

<a id="sym-2018217"></a>

## cricket::StunRequest::reduced_transaction_id

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 105 · function

```
uint32_t cricket::StunRequest::reduced_transaction_id() const
```

Возвращает результат msg_->reduced_transaction_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает msg_->reduced_transaction_id()
```

<a id="sym-2018218"></a>

## cricket::StunRequest::type

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 110 · prototype

```
int cricket::StunRequest::type()
```

Комментарий исходника

```
Returns the STUN type of the request message.
```

<a id="sym-2018219"></a>

## cricket::StunRequest::msg

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 113 · prototype

```
const StunMessage * cricket::StunRequest::msg() const
```

Комментарий исходника

```
Returns a const pointer to `msg_`.
```

<a id="sym-2018220"></a>

## cricket::StunRequest::Elapsed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 116 · prototype

```
int cricket::StunRequest::Elapsed() const
```

Комментарий исходника

```
Time elapsed since last send (in ms)
```

<a id="sym-2018221"></a>

## cricket::StunRequest::Send

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 122 · prototype

```
void cricket::StunRequest::Send(webrtc::TimeDelta delay)
```

Комментарий исходника

```
Called by StunRequestManager.
```

<a id="sym-2018222"></a>

## cricket::StunRequest::ResetTasksForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 126 · prototype

```
void cricket::StunRequest::ResetTasksForTest()
```

Комментарий исходника

```
Called from FlushForTest.
TODO(tommi): Remove when FlushForTest gets removed.
```

<a id="sym-2018223"></a>

## cricket::StunRequest::mutable_msg

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 128 · function

```
StunMessage * cricket::StunRequest::mutable_msg()
```

Возвращает результат msg_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает msg_.get()
```

<a id="sym-2018224"></a>

## cricket::StunRequest::OnResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 131 · function

```
void cricket::StunRequest::OnResponse(StunMessage * response)
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-2018225"></a>

## cricket::StunRequest::OnErrorResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 132 · function

```
void cricket::StunRequest::OnErrorResponse(StunMessage * response)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-2018226"></a>

## cricket::StunRequest::OnTimeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 133 · function

```
void cricket::StunRequest::OnTimeout()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-2018227"></a>

## cricket::StunRequest::OnSent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 135 · prototype

```
void cricket::StunRequest::OnSent()
```

Комментарий исходника

```
Called when the message is sent.
```

<a id="sym-2018228"></a>

## cricket::StunRequest::resend_delay

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 137 · prototype

```
int cricket::StunRequest::resend_delay()
```

Комментарий исходника

```
Returns the next delay for resends in milliseconds.
```

<a id="sym-2018229"></a>

## cricket::StunRequest::network_thread

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 139 · function

```
webrtc::TaskQueueBase * cricket::StunRequest::network_thread() const
```

Возвращает результат manager_.network_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–141

```
140 Возвращает manager_.network_thread()
```

<a id="sym-2018230"></a>

## cricket::StunRequest::set_timed_out

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 143 · prototype

```
void cricket::StunRequest::set_timed_out()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018231"></a>

## cricket::StunRequest::SendInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 146 · prototype

```
void cricket::StunRequest::SendInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018232"></a>

## cricket::StunRequest::SendDelayed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 149 · prototype

```
void cricket::StunRequest::SendDelayed(webrtc::TimeDelta delay)
```

Комментарий исходника

```
Calls `PostDelayedTask` to queue up a call to SendInternal after the
specified timeout.
```

<a id="sym-2018233"></a>

## cricket::StunRequest::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 153 · prototype

```
int64_t tstamp_ cricket::StunRequest::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018234"></a>

## cricket::StunRequest::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 154 · prototype

```
int count_ cricket::StunRequest::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018235"></a>

## cricket::StunRequest::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_request.h, строка 155 · prototype

```
bool timeout_ cricket::StunRequest::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018236"></a>

## cricket::StunServer::StunServer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_server.h, строка 33 · prototype

```
cricket::StunServer::StunServer(rtc::AsyncUDPSocket * socket)
```

Комментарий исходника

```
Creates a STUN server, which will listen on the given socket.
```

<a id="sym-2018237"></a>

## cricket::StunServer::OnPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_server.h, строка 39 · prototype

```
void cricket::StunServer::OnPacket(rtc::AsyncPacketSocket * socket,const char * buf,size_t size,const rtc::SocketAddress & remote_addr,const int64_t & packet_time_us)
```

Комментарий исходника

```
Slot for Socket.PacketRead:
```

<a id="sym-2018238"></a>

## cricket::StunServer::OnBindingRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_server.h, строка 46 · prototype

```
void cricket::StunServer::OnBindingRequest(StunMessage * msg,const rtc::SocketAddress & addr)
```

Комментарий исходника

```
Handlers for the different types of STUN/TURN requests:
```

<a id="sym-2018239"></a>

## cricket::StunServer::OnAllocateRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_server.h, строка 48 · prototype

```
void cricket::StunServer::OnAllocateRequest(StunMessage * msg,const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018240"></a>

## cricket::StunServer::OnSharedSecretRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_server.h, строка 49 · prototype

```
void cricket::StunServer::OnSharedSecretRequest(StunMessage * msg,const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018241"></a>

## cricket::StunServer::OnSendRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_server.h, строка 50 · prototype

```
void cricket::StunServer::OnSendRequest(StunMessage * msg,const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018242"></a>

## cricket::StunServer::SendErrorResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_server.h, строка 53 · prototype

```
void cricket::StunServer::SendErrorResponse(const StunMessage & msg,const rtc::SocketAddress & addr,int error_code,absl::string_view error_desc)
```

Комментарий исходника

```
Sends an error response to the given message back to the user.
```

<a id="sym-2018243"></a>

## cricket::StunServer::SendResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_server.h, строка 59 · prototype

```
void cricket::StunServer::SendResponse(const StunMessage & msg,const rtc::SocketAddress & addr)
```

Комментарий исходника

```
Sends the given message to the appropriate destination.
```

<a id="sym-2018244"></a>

## cricket::StunServer::GetStunBindResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/stun_server.h, строка 62 · prototype

```
void cricket::StunServer::GetStunBindResponse(StunMessage * message,const rtc::SocketAddress & remote_addr,StunMessage * response) const
```

Комментарий исходника

```
A helper method to compose a STUN binding response.
```

<a id="sym-2018245"></a>

## cricket::TCPPort::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 38 · function

```
std::unique_ptr<TCPPort> cricket::TCPPort::Create(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username,absl::string_view password,bool allow_listen,const webrtc::FieldTrialsView * field_trials=nullptr)
```

AST · строки 38–52

```
49 Возвращает absl::WrapUnique(new TCPPort(thread, factory, network, min_port, max_port, username, password, allow_listen, field_trials))
```

<a id="sym-2018246"></a>

## cricket::TCPPort::CreateConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 55 · prototype

```
Connection * cricket::TCPPort::CreateConnection(const Candidate & address,CandidateOrigin origin)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018247"></a>

## cricket::TCPPort::PrepareAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 58 · prototype

```
void cricket::TCPPort::PrepareAddress()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018248"></a>

## cricket::TCPPort::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 63 · prototype

```
int cricket::TCPPort::GetOption(rtc::Socket::Option opt,int * value)
```

Комментарий исходника

```
Options apply to accepted sockets.
TODO(bugs.webrtc.org/13065): Apply also to outgoing and existing
connections.
```

<a id="sym-2018249"></a>

## cricket::TCPPort::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 64 · prototype

```
int cricket::TCPPort::SetOption(rtc::Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018250"></a>

## cricket::TCPPort::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 65 · prototype

```
int cricket::TCPPort::GetError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018251"></a>

## cricket::TCPPort::SupportsProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 66 · prototype

```
bool cricket::TCPPort::SupportsProtocol(absl::string_view protocol) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018252"></a>

## cricket::TCPPort::GetProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 67 · prototype

```
ProtocolType cricket::TCPPort::GetProtocol() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018253"></a>

## cricket::TCPPort::TCPPort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 70 · prototype

```
cricket::TCPPort::TCPPort(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username,absl::string_view password,bool allow_listen,const webrtc::FieldTrialsView * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018254"></a>

## cricket::TCPPort::SendTo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 81 · prototype

```
int cricket::TCPPort::SendTo(const void * data,size_t size,const rtc::SocketAddress & addr,const rtc::PacketOptions & options,bool payload)
```

Комментарий исходника

```
Handles sending using the local TCP socket.
```

<a id="sym-2018255"></a>

## cricket::TCPPort::OnNewConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 88 · prototype

```
void cricket::TCPPort::OnNewConnection(rtc::AsyncListenSocket * socket,rtc::AsyncPacketSocket * new_socket)
```

Комментарий исходника

```
Accepts incoming TCP connection.
```

<a id="sym-2018256"></a>

## cricket::TCPPort::TryCreateServerSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 97 · prototype

```
void cricket::TCPPort::TryCreateServerSocket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018257"></a>

## cricket::TCPPort::GetIncoming

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 99 · prototype

```
rtc::AsyncPacketSocket * cricket::TCPPort::GetIncoming(const rtc::SocketAddress & addr,bool remove=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018258"></a>

## cricket::TCPPort::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 103 · prototype

```
void cricket::TCPPort::OnReadPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & remote_addr,const int64_t & packet_time_us)
```

Комментарий исходника

```
Receives packet signal from the local TCP Socket.
```

<a id="sym-2018259"></a>

## cricket::TCPPort::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 109 · prototype

```
void cricket::TCPPort::OnSentPacket(rtc::AsyncPacketSocket * socket,const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018260"></a>

## cricket::TCPPort::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 112 · prototype

```
void cricket::TCPPort::OnReadyToSend(rtc::AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018261"></a>

## cricket::TCPConnection::TCPConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 131 · prototype

```
cricket::TCPConnection::TCPConnection(rtc::WeakPtr<Port> tcp_port,const Candidate & candidate,rtc::AsyncPacketSocket * socket=nullptr)
```

Комментарий исходника

```
Connection is outgoing unless socket is specified
```

<a id="sym-2018262"></a>

## cricket::TCPConnection::Send

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 136 · prototype

```
int cricket::TCPConnection::Send(const void * data,size_t size,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018263"></a>

## cricket::TCPConnection::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 139 · prototype

```
int cricket::TCPConnection::GetError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018264"></a>

## cricket::TCPConnection::socket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 141 · function

```
rtc::AsyncPacketSocket * cricket::TCPConnection::socket()
```

Возвращает результат socket_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает socket_.get()
```

<a id="sym-2018265"></a>

## cricket::TCPConnection::reconnection_timeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 144 · function

```
int cricket::TCPConnection::reconnection_timeout() const
```

AST · строки 144–144

```
144 Возвращает reconnection_timeout_
```

<a id="sym-2018266"></a>

## cricket::TCPConnection::set_reconnection_timeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 145 · function

```
void cricket::TCPConnection::set_reconnection_timeout(int timeout_in_ms)
```

Выполняет присваивание reconnection_timeout_ из timeout_in_ms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–147

```
146 Записывает в reconnection_timeout_ значение timeout_in_ms
```

<a id="sym-2018267"></a>

## cricket::TCPConnection::OnConnectionRequestResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 152 · prototype

```
void cricket::TCPConnection::OnConnectionRequestResponse(StunRequest * req,StunMessage * response)
```

Комментарий исходника

```
Set waiting_for_stun_binding_complete_ to false to allow data packets in
addition to what Port::OnConnectionRequestResponse does.
```

<a id="sym-2018268"></a>

## cricket::TCPConnection::MaybeReconnect

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 158 · prototype

```
void cricket::TCPConnection::MaybeReconnect()
```

Комментарий исходника

```
Helper function to handle the case when Ping or Send fails with error
related to socket close.
```

<a id="sym-2018269"></a>

## cricket::TCPConnection::CreateOutgoingTcpSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 160 · prototype

```
void cricket::TCPConnection::CreateOutgoingTcpSocket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018270"></a>

## cricket::TCPConnection::ConnectSocketSignals

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 162 · prototype

```
void cricket::TCPConnection::ConnectSocketSignals(rtc::AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018271"></a>

## cricket::TCPConnection::OnConnect

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 164 · prototype

```
void cricket::TCPConnection::OnConnect(rtc::AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018272"></a>

## cricket::TCPConnection::OnClose

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 165 · prototype

```
void cricket::TCPConnection::OnClose(rtc::AsyncPacketSocket * socket,int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018273"></a>

## cricket::TCPConnection::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 166 · prototype

```
void cricket::TCPConnection::OnReadPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & remote_addr,const int64_t & packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018274"></a>

## cricket::TCPConnection::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 171 · prototype

```
void cricket::TCPConnection::OnReadyToSend(rtc::AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018275"></a>

## cricket::TCPConnection::tcp_port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/tcp_port.h, строка 173 · function

```
TCPPort * cricket::TCPConnection::tcp_port()
```

AST · строки 173–176

```
174 Вызывает RTC_DCHECK_EQ(port()->GetProtocol(), PROTO_TCP)
175 Возвращает static_cast<TCPPort*>(port())
```

<a id="sym-2018276"></a>

## cricket::TestStunServer::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_stun_server.h, строка 25 · prototype

```
TestStunServer * cricket::TestStunServer::Create(rtc::SocketServer * ss,const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018277"></a>

## cricket::TestStunServer::set_fake_stun_addr

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_stun_server.h, строка 29 · function

```
void cricket::TestStunServer::set_fake_stun_addr(const rtc::SocketAddress & addr)
```

Выполняет присваивание fake_stun_addr_ из addr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–31

```
30 Записывает в fake_stun_addr_ значение addr
```

<a id="sym-2018278"></a>

## cricket::TestStunServer::TestStunServer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_stun_server.h, строка 34 · function

```
cricket::TestStunServer::TestStunServer(rtc::AsyncUDPSocket * socket)
```

AST · строки 34–34

```
34 Инициализирует — : StunServer(socket)
34 Пустое тело функции.
```

<a id="sym-2018279"></a>

## cricket::TestStunServer::OnBindingRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_stun_server.h, строка 36 · prototype

```
void cricket::TestStunServer::OnBindingRequest(StunMessage * msg,const rtc::SocketAddress & remote_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018280"></a>

## cricket::TestTurnCustomizer::TestTurnCustomizer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_customizer.h, строка 23 · function

```
cricket::TestTurnCustomizer::TestTurnCustomizer()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-2018281"></a>

## cricket::TestTurnCustomizer::~TestTurnCustomizer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_customizer.h, строка 24 · function

```
cricket::TestTurnCustomizer::~TestTurnCustomizer()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-2018282"></a>

## cricket::TestTurnCustomizer::MaybeModifyOutgoingStunMessage

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_customizer.h, строка 31 · function

```
void cricket::TestTurnCustomizer::MaybeModifyOutgoingStunMessage(cricket::PortInterface * port,cricket::StunMessage * message)
```

AST · строки 31–41

```
33 Операция — modify_cnt_++
35 Вызывает ASSERT_NE(0, message->type())
36 Если (add_counter_)
37   Вызывает message->AddAttribute(std::make_unique<cricket::StunUInt32Attribute>( STUN_ATTR_COUNTER, modify_cnt_))
40 Завершает вызов без значения
```

<a id="sym-2018283"></a>

## cricket::TestTurnCustomizer::AllowChannelData

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_customizer.h, строка 43 · function

```
bool cricket::TestTurnCustomizer::AllowChannelData(cricket::PortInterface * port,const void * data,size_t size,bool payload)
```

AST · строки 43–49

```
47 Операция — allow_channel_data_cnt_++
48 Возвращает allow_channel_data_
```

<a id="sym-2018284"></a>

## cricket::TestTurnRedirector::TestTurnRedirector

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 36 · function

```
cricket::TestTurnRedirector::TestTurnRedirector(const std::vector<rtc::SocketAddress> & addresses)
```

AST · строки 36–38

```
37 Инициализирует — : alternate_server_addresses_(addresses), iter_(alternate_server_addresses_.begin())
38 Пустое тело функции.
```

<a id="sym-2018285"></a>

## cricket::TestTurnRedirector::ShouldRedirect

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 40 · function

```
bool cricket::TestTurnRedirector::ShouldRedirect(const rtc::SocketAddress &,rtc::SocketAddress * out)
```

AST · строки 40–47

```
42 Если (!out || iter_ == alternate_server_addresses_.end())
43   Возвращает false
45 Записывает в *out значение *iter_++
46 Возвращает true
```

<a id="sym-2018286"></a>

## cricket::TestTurnServer::TestTurnServer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 56 · function

```
cricket::TestTurnServer::TestTurnServer(rtc::Thread * thread,rtc::SocketFactory * socket_factory,const rtc::SocketAddress & int_addr,const rtc::SocketAddress & udp_ext_addr,ProtocolType int_protocol=PROTO_UDP,bool ignore_bad_cert=true,absl::string_view common_name="test turn server")
```

AST · строки 56–70

```
63 Инициализирует — : server_(thread), socket_factory_(socket_factory)
64 Вызывает AddInternalSocket(int_addr, int_protocol, ignore_bad_cert, common_name)
65 Вызывает server_.SetExternalSocketFactory( new rtc::BasicPacketSocketFactory(socket_factory), udp_ext_addr)
67 Вызывает server_.set_realm(kTestRealm)
68 Вызывает server_.set_software(kTestSoftware)
69 Вызывает server_.set_auth_hook(this)
```

<a id="sym-2018287"></a>

## cricket::TestTurnServer::~TestTurnServer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 72 · function

```
cricket::TestTurnServer::~TestTurnServer()
```

AST · строки 72–72

```
72 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
```

<a id="sym-2018288"></a>

## cricket::TestTurnServer::set_enable_otu_nonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 74 · function

```
void cricket::TestTurnServer::set_enable_otu_nonce(bool enable)
```

AST · строки 74–77

```
75 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
76 Вызывает server_.set_enable_otu_nonce(enable)
```

<a id="sym-2018289"></a>

## cricket::TestTurnServer::server

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 79 · function

```
TurnServer * cricket::TestTurnServer::server()
```

AST · строки 79–82

```
80 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
81 Возвращает &server_
```

<a id="sym-2018290"></a>

## cricket::TestTurnServer::set_redirect_hook

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 84 · function

```
void cricket::TestTurnServer::set_redirect_hook(TurnRedirectInterface * redirect_hook)
```

AST · строки 84–87

```
85 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
86 Вызывает server_.set_redirect_hook(redirect_hook)
```

<a id="sym-2018291"></a>

## cricket::TestTurnServer::set_enable_permission_checks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 89 · function

```
void cricket::TestTurnServer::set_enable_permission_checks(bool enable)
```

AST · строки 89–92

```
90 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
91 Вызывает server_.set_enable_permission_checks(enable)
```

<a id="sym-2018292"></a>

## cricket::TestTurnServer::AddInternalSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 94 · function

```
void cricket::TestTurnServer::AddInternalSocket(const rtc::SocketAddress & int_addr,ProtocolType proto,bool ignore_bad_cert=true,absl::string_view common_name="test turn server")
```

AST · строки 94–127

```
98 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
99 Если (proto == cricket::PROTO_UDP)
100   Вызывает server_.AddInternalSocket( rtc::AsyncUDPSocket::Create(socket_factory_, int_addr), proto)
102 Иначе
102   Если (proto == cricket::PROTO_TCP || proto == cricket::PROTO_TLS)
105     Объявляет — rtc::Socket* socket = socket_factory_->CreateSocket(AF_INET, SOCK_STREAM);
106     Вызывает socket->Bind(int_addr)
107     Вызывает socket->Listen(5)
108     Если (proto == cricket::PROTO_TLS)
113       Объявляет — std::unique_ptr<rtc::SSLAdapterFactory> ssl_adapter_factory = rtc::SSLAdapterFactory::Create();
115       Вызывает ssl_adapter_factory->SetRole(rtc::SSL_SERVER)
116       Вызывает ssl_adapter_factory->SetIdentity( rtc::SSLIdentity::Create(common_name, rtc::KeyParams()))
118       Вызывает ssl_adapter_factory->SetIgnoreBadCert(ignore_bad_cert)
119       Вызывает server_.AddInternalServerSocket(socket, proto, std::move(ssl_adapter_factory))
121     Иначе
122       Вызывает server_.AddInternalServerSocket(socket, proto)
124   Иначе
125     Операция — RTC_DCHECK_NOTREACHED() << "Unknown protocol type: " << proto
```

<a id="sym-2018293"></a>

## cricket::TestTurnServer::FindAllocation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 131 · function

```
TurnServerAllocation * cricket::TestTurnServer::FindAllocation(const rtc::SocketAddress & src)
```

AST · строки 131–141

```
132 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
133 Объявляет — const TurnServer::AllocationMap& map = server_.allocations();
134 Цикл — for (TurnServer::AllocationMap::const_iterator it = map.begin(); it != map.end(); ++it)
136   Если (src == it->first.src())
137     Возвращает it->second.get()
140 Возвращает NULL
```

<a id="sym-2018294"></a>

## cricket::TestTurnServer::GetKey

Source/ThirdParty/WebRTC/5414/Include/p2p/base/test_turn_server.h, строка 146 · function

```
bool cricket::TestTurnServer::GetKey(absl::string_view username,absl::string_view realm,std::string * key)
```

AST · строки 146–152

```
149 Вызывает RTC_DCHECK(thread_checker_.IsCurrent())
150 Возвращает ComputeStunCredentialHash(std::string(username), std::string(realm), std::string(username), key)
```

<a id="sym-2018295"></a>

## cricket::IceParameters::Parse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 64 · prototype

```
RTC_EXPORT webrtc::RTCErrorOr<IceParameters> cricket::IceParameters::Parse(absl::string_view raw_ufrag,absl::string_view raw_pwd)
```

Комментарий исходника

```
Constructs an IceParameters from a user-provided ufrag/pwd combination.
Returns a SyntaxError if the ufrag or pwd are malformed.
```

<a id="sym-2018296"></a>

## cricket::IceParameters::IceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 74 · prototype

```
cricket::IceParameters::IceParameters()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2018297"></a>

## cricket::IceParameters::IceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 75 · function

```
cricket::IceParameters::IceParameters(absl::string_view ice_ufrag,absl::string_view ice_pwd,bool ice_renomination)
```

AST · строки 75–78

```
78 Инициализирует — : ufrag(ice_ufrag), pwd(ice_pwd), renomination(ice_renomination)
78 Пустое тело функции.
```

<a id="sym-2018298"></a>

## cricket::IceParameters::operator ==

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 80 · function

```
bool cricket::IceParameters::operator ==(const IceParameters & other) const
```

AST · строки 80–83

```
81 Возвращает ufrag == other.ufrag && pwd == other.pwd && renomination == other.renomination
```

<a id="sym-2018299"></a>

## cricket::IceParameters::operator !=

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 84 · function

```
bool cricket::IceParameters::operator !=(const IceParameters & other) const
```

AST · строки 84–86

```
85 Возвращает !(*this == other)
```

<a id="sym-2018300"></a>

## cricket::IceParameters::Validate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 90 · prototype

```
webrtc::RTCError cricket::IceParameters::Validate() const
```

Комментарий исходника

```
Validate IceParameters, returns a SyntaxError if the ufrag or pwd are
malformed.
```

<a id="sym-2018301"></a>

## cricket::StringToConnectionRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 101 · prototype

```
absl::optional<ConnectionRole> cricket::StringToConnectionRole(absl::string_view role_str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018302"></a>

## cricket::ConnectionRoleToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 103 · prototype

```
bool cricket::ConnectionRoleToString(const ConnectionRole & role,std::string * role_str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018303"></a>

## cricket::TransportDescription::TransportDescription

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 106 · prototype

```
cricket::TransportDescription::TransportDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018304"></a>

## cricket::TransportDescription::TransportDescription

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 107 · prototype

```
cricket::TransportDescription::TransportDescription(const std::vector<std::string> & transport_options,absl::string_view ice_ufrag,absl::string_view ice_pwd,IceMode ice_mode,ConnectionRole role,const rtc::SSLFingerprint * identity_fingerprint)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018305"></a>

## cricket::TransportDescription::TransportDescription

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 113 · prototype

```
cricket::TransportDescription::TransportDescription(absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018306"></a>

## cricket::TransportDescription::TransportDescription

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 114 · prototype

```
cricket::TransportDescription::TransportDescription(const TransportDescription & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018307"></a>

## cricket::TransportDescription::~TransportDescription

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 115 · prototype

```
cricket::TransportDescription::~TransportDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018308"></a>

## cricket::TransportDescription::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 117 · prototype

```
TransportDescription & cricket::TransportDescription::operator =(const TransportDescription & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018309"></a>

## cricket::TransportDescription::HasOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 120 · function

```
bool cricket::TransportDescription::HasOption(absl::string_view option) const
```

Возвращает результат absl::c_linear_search с аргументами transport_options, option. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–122

```
121 Возвращает absl::c_linear_search(transport_options, option)
```

<a id="sym-2018310"></a>

## cricket::TransportDescription::AddOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 123 · function

```
void cricket::TransportDescription::AddOption(absl::string_view option)
```

Передаёт управление transport_options.emplace_back с аргументами option. Сам вызов записан как отдельная инструкция.

AST · строки 123–125

```
124 Вызывает transport_options.emplace_back(option)
```

<a id="sym-2018311"></a>

## cricket::TransportDescription::secure

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 126 · function

```
bool cricket::TransportDescription::secure() const
```

Результат определяет оператор != для левого операнда identity_fingerprint и правого операнда nullptr.

AST · строки 126–126

```
126 Возвращает identity_fingerprint != nullptr
```

<a id="sym-2018312"></a>

## cricket::TransportDescription::GetIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 128 · function

```
IceParameters cricket::TransportDescription::GetIceParameters() const
```

AST · строки 128–131

```
129 Возвращает IceParameters(ice_ufrag, ice_pwd, HasOption(ICE_OPTION_RENOMINATION))
```

<a id="sym-2018313"></a>

## cricket::TransportDescription::CopyFingerprint

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description.h, строка 133 · function

```
rtc::SSLFingerprint * cricket::TransportDescription::CopyFingerprint(const rtc::SSLFingerprint * from)
```

AST · строки 133–138

```
134 Если (!from)
135   Возвращает NULL
137 Возвращает new rtc::SSLFingerprint(*from)
```

<a id="sym-2018314"></a>

## cricket::TransportDescriptionFactory::TransportDescriptionFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 42 · prototype

```
cricket::TransportDescriptionFactory::TransportDescriptionFactory(const webrtc::FieldTrialsView & field_trials)
```

Комментарий исходника

```
Default ctor; use methods below to set configuration.
```

<a id="sym-2018315"></a>

## cricket::TransportDescriptionFactory::~TransportDescriptionFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 44 · prototype

```
cricket::TransportDescriptionFactory::~TransportDescriptionFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018316"></a>

## cricket::TransportDescriptionFactory::secure

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 46 · function

```
SecurePolicy cricket::TransportDescriptionFactory::secure() const
```

AST · строки 46–46

```
46 Возвращает secure_
```

<a id="sym-2018317"></a>

## cricket::TransportDescriptionFactory::certificate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 48 · function

```
const rtc::scoped_refptr<rtc::RTCCertificate> & cricket::TransportDescriptionFactory::certificate() const
```

Границы Ctags · строки 48–50

```
49 Возвращает certificate_
```

<a id="sym-2018318"></a>

## cricket::TransportDescriptionFactory::set_secure

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 53 · function

```
void cricket::TransportDescriptionFactory::set_secure(SecurePolicy s)
```

Выполняет присваивание secure_ из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в secure_ значение s
```

<a id="sym-2018319"></a>

## cricket::TransportDescriptionFactory::set_certificate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 55 · function

```
void cricket::TransportDescriptionFactory::set_certificate(rtc::scoped_refptr<rtc::RTCCertificate> certificate)
```

AST · строки 55–57

```
56 Записывает в certificate_ значение std::move(certificate)
```

<a id="sym-2018320"></a>

## cricket::TransportDescriptionFactory::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 60 · prototype

```
std::unique_ptr<TransportDescription> cricket::TransportDescriptionFactory::CreateOffer(const TransportOptions & options,const TransportDescription * current_description,IceCredentialsIterator * ice_credentials) const
```

Комментарий исходника

```
Creates a transport description suitable for use in an offer.
```

<a id="sym-2018321"></a>

## cricket::TransportDescriptionFactory::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 71 · prototype

```
std::unique_ptr<TransportDescription> cricket::TransportDescriptionFactory::CreateAnswer(const TransportDescription * offer,const TransportOptions & options,bool require_transport_attributes,const TransportDescription * current_description,IceCredentialsIterator * ice_credentials) const
```

Комментарий исходника

```
Create a transport description that is a response to an offer.

If `require_transport_attributes` is true, then TRANSPORT category
attributes are expected to be present in `offer`, as defined by
sdp-mux-attributes, and null will be returned otherwise. It's expected
that this will be set to false for an m= section that's in a BUNDLE group
but isn't the first m= section in the group.
```

<a id="sym-2018322"></a>

## cricket::TransportDescriptionFactory::trials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 78 · function

```
const webrtc::FieldTrialsView & cricket::TransportDescriptionFactory::trials() const
```

Границы Ctags · строки 78–78

```
78 Возвращает field_trials_
```

<a id="sym-2018323"></a>

## cricket::TransportDescriptionFactory::SetSecurityInfo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_description_factory.h, строка 81 · prototype

```
bool cricket::TransportDescriptionFactory::SetSecurityInfo(TransportDescription * description,ConnectionRole role) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018324"></a>

## cricket::TransportInfo::TransportInfo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_info.h, строка 28 · function

```
cricket::TransportInfo::TransportInfo()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2018325"></a>

## cricket::TransportInfo::TransportInfo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/transport_info.h, строка 30 · function

```
cricket::TransportInfo::TransportInfo(const std::string & content_name,const TransportDescription & description)
```

AST · строки 30–32

```
32 Инициализирует — : content_name(content_name), description(description)
32 Пустое тело функции.
```

<a id="sym-2018326"></a>

## cricket::TurnPort::Validate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 56 · function

```
bool cricket::TurnPort::Validate(const CreateRelayPortArgs & args)
```

AST · строки 56–72

```
58 Если (args.config->credentials.username.size() > kMaxTurnUsernameLength)
59   Операция — RTC_LOG(LS_ERROR) << "Attempt to use TURN with a too long username " << "of length " << args.config->credentials.username.size()
62   Возвращает false
65 Если (!AllowedTurnPort(args.server_address->address.port(), args.field_trials))
67   Операция — RTC_LOG(LS_ERROR) << "Attempt to use TURN to connect to port " << args.server_address->address.port()
69   Возвращает false
71 Возвращает true
```

<a id="sym-2018327"></a>

## cricket::TurnPort::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 75 · function

```
std::unique_ptr<TurnPort> cricket::TurnPort::Create(const CreateRelayPortArgs & args,rtc::AsyncPacketSocket * socket)
```

AST · строки 75–88

```
77 Если (!Validate(args))
78   Возвращает nullptr
81 Возвращает absl::WrapUnique( new TurnPort(args.network_thread, args.socket_factory, args.network, socket, args.username, args.password, *args.server_address, args.config->credentials, args.relative_priority, args.config->tls_alpn_protocols, args.config->tls_elliptic_curves, args.turn_customizer, args.config->tls_cert_verifier, args.field_trials))
```

<a id="sym-2018328"></a>

## cricket::TurnPort::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 92 · function

```
std::unique_ptr<TurnPort> cricket::TurnPort::Create(const CreateRelayPortArgs & args,int min_port,int max_port)
```

AST · строки 92–106

```
95 Если (!Validate(args))
96   Возвращает nullptr
99 Возвращает absl::WrapUnique( new TurnPort(args.network_thread, args.socket_factory, args.network, min_port, max_port, args.username, args.password, *args.server_address, args.config->credentials, args.relative_priority, args.config->tls_alpn_protocols, args.config->tls_elliptic_curves, args.turn_customizer, args.config->tls_cert_verifier, args.field_trials))
```

<a id="sym-2018329"></a>

## cricket::TurnPort::server_address

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 110 · function

```
const ProtocolAddress & cricket::TurnPort::server_address() const
```

Границы Ctags · строки 110–110

```
110 Возвращает server_address_
```

<a id="sym-2018330"></a>

## cricket::TurnPort::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 112 · prototype

```
rtc::SocketAddress cricket::TurnPort::GetLocalAddress() const
```

Комментарий исходника

```
Returns an empty address if the local address has not been assigned.
```

<a id="sym-2018331"></a>

## cricket::TurnPort::ready

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 114 · function

```
bool cricket::TurnPort::ready() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда STATE_READY.

AST · строки 114–114

```
114 Возвращает state_ == STATE_READY
```

<a id="sym-2018332"></a>

## cricket::TurnPort::connected

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 115 · function

```
bool cricket::TurnPort::connected() const
```

AST · строки 115–117

```
116 Возвращает state_ == STATE_READY || state_ == STATE_CONNECTED
```

<a id="sym-2018333"></a>

## cricket::TurnPort::credentials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 118 · function

```
const RelayCredentials & cricket::TurnPort::credentials() const
```

Границы Ctags · строки 118–118

```
118 Возвращает credentials_
```

<a id="sym-2018334"></a>

## cricket::TurnPort::GetProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 120 · prototype

```
ProtocolType cricket::TurnPort::GetProtocol() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018335"></a>

## cricket::TurnPort::GetTlsCertPolicy

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 122 · prototype

```
TlsCertPolicy cricket::TurnPort::GetTlsCertPolicy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018336"></a>

## cricket::TurnPort::SetTlsCertPolicy

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 123 · prototype

```
void cricket::TurnPort::SetTlsCertPolicy(TlsCertPolicy tls_cert_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018337"></a>

## cricket::TurnPort::SetTurnLoggingId

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 125 · prototype

```
void cricket::TurnPort::SetTurnLoggingId(absl::string_view turn_logging_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018338"></a>

## cricket::TurnPort::GetTlsAlpnProtocols

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 127 · prototype

```
std::vector<std::string> cricket::TurnPort::GetTlsAlpnProtocols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018339"></a>

## cricket::TurnPort::GetTlsEllipticCurves

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 128 · prototype

```
std::vector<std::string> cricket::TurnPort::GetTlsEllipticCurves() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018340"></a>

## cricket::TurnPort::Release

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 132 · prototype

```
void cricket::TurnPort::Release()
```

Комментарий исходника

```
Release a TURN allocation by sending a refresh with lifetime 0.
Sets state to STATE_RECEIVEONLY.
```

<a id="sym-2018341"></a>

## cricket::TurnPort::PrepareAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 134 · prototype

```
void cricket::TurnPort::PrepareAddress()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018342"></a>

## cricket::TurnPort::CreateConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 135 · prototype

```
Connection * cricket::TurnPort::CreateConnection(const Candidate & c,PortInterface::CandidateOrigin origin)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018343"></a>

## cricket::TurnPort::SendTo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 137 · prototype

```
int cricket::TurnPort::SendTo(const void * data,size_t size,const rtc::SocketAddress & addr,const rtc::PacketOptions & options,bool payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018344"></a>

## cricket::TurnPort::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 142 · prototype

```
int cricket::TurnPort::SetOption(rtc::Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018345"></a>

## cricket::TurnPort::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 143 · prototype

```
int cricket::TurnPort::GetOption(rtc::Socket::Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018346"></a>

## cricket::TurnPort::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 144 · prototype

```
int cricket::TurnPort::GetError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018347"></a>

## cricket::TurnPort::HandleIncomingPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 146 · prototype

```
bool cricket::TurnPort::HandleIncomingPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & remote_addr,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018348"></a>

## cricket::TurnPort::CanHandleIncomingPacketsFrom

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 151 · prototype

```
bool cricket::TurnPort::CanHandleIncomingPacketsFrom(const rtc::SocketAddress & addr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018349"></a>

## cricket::TurnPort::SendBindingErrorResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 156 · prototype

```
void cricket::TurnPort::SendBindingErrorResponse(StunMessage * message,const rtc::SocketAddress & addr,int error_code,absl::string_view reason)
```

Комментарий исходника

```
Checks if a connection exists for `addr` before forwarding the call to
the base class.
```

<a id="sym-2018350"></a>

## cricket::TurnPort::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 161 · prototype

```
void cricket::TurnPort::OnReadPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & remote_addr,const int64_t & packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018351"></a>

## cricket::TurnPort::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 167 · prototype

```
void cricket::TurnPort::OnSentPacket(rtc::AsyncPacketSocket * socket,const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018352"></a>

## cricket::TurnPort::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 169 · prototype

```
void cricket::TurnPort::OnReadyToSend(rtc::AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018353"></a>

## cricket::TurnPort::SupportsProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 170 · prototype

```
bool cricket::TurnPort::SupportsProtocol(absl::string_view protocol) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018354"></a>

## cricket::TurnPort::OnSocketConnect

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 172 · prototype

```
void cricket::TurnPort::OnSocketConnect(rtc::AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018355"></a>

## cricket::TurnPort::OnSocketClose

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 173 · prototype

```
void cricket::TurnPort::OnSocketClose(rtc::AsyncPacketSocket * socket,int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018356"></a>

## cricket::TurnPort::hash

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 175 · function

```
const std::string & cricket::TurnPort::hash() const
```

Границы Ctags · строки 175–175

```
175 Возвращает hash_
```

<a id="sym-2018357"></a>

## cricket::TurnPort::nonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 176 · function

```
const std::string & cricket::TurnPort::nonce() const
```

Границы Ctags · строки 176–176

```
176 Возвращает nonce_
```

<a id="sym-2018358"></a>

## cricket::TurnPort::error

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 178 · function

```
int cricket::TurnPort::error() const
```

AST · строки 178–178

```
178 Возвращает error_
```

<a id="sym-2018359"></a>

## cricket::TurnPort::OnAllocateMismatch

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 180 · prototype

```
void cricket::TurnPort::OnAllocateMismatch()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018360"></a>

## cricket::TurnPort::socket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 182 · function

```
rtc::AsyncPacketSocket * cricket::TurnPort::socket() const
```

AST · строки 182–182

```
182 Возвращает socket_
```

<a id="sym-2018361"></a>

## cricket::TurnPort::request_manager

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 183 · function

```
StunRequestManager & cricket::TurnPort::request_manager()
```

Границы Ctags · строки 183–183

```
183 Возвращает request_manager_
```

<a id="sym-2018362"></a>

## cricket::TurnPort::HasRequests

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 185 · function

```
bool cricket::TurnPort::HasRequests()
```

AST · строки 185–185

```
185 Возвращает !request_manager_.empty()
```

<a id="sym-2018363"></a>

## cricket::TurnPort::set_credentials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 186 · function

```
void cricket::TurnPort::set_credentials(const RelayCredentials & credentials)
```

Выполняет присваивание credentials_ из credentials. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–188

```
187 Записывает в credentials_ значение credentials
```

<a id="sym-2018364"></a>

## cricket::TurnPort::SetEntryChannelId

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 191 · prototype

```
bool cricket::TurnPort::SetEntryChannelId(const rtc::SocketAddress & address,int channel_id)
```

Комментарий исходника

```
Finds the turn entry with `address` and sets its channel id.
Returns true if the entry is found.
```

<a id="sym-2018365"></a>

## cricket::TurnPort::HandleConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 193 · prototype

```
void cricket::TurnPort::HandleConnectionDestroyed(Connection * conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018366"></a>

## cricket::TurnPort::CloseForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 195 · function

```
void cricket::TurnPort::CloseForTest()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–195

```
195 Вызывает Close()
```

<a id="sym-2018367"></a>

## cricket::TurnPort::CallbacksForTest::~CallbacksForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 200 · function

```
cricket::TurnPort::CallbacksForTest::~CallbacksForTest()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-2018368"></a>

## cricket::TurnPort::CallbacksForTest::OnTurnCreatePermissionResult

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 201 · prototype

```
void cricket::TurnPort::CallbacksForTest::OnTurnCreatePermissionResult(int code)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018369"></a>

## cricket::TurnPort::CallbacksForTest::OnTurnRefreshResult

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 202 · prototype

```
void cricket::TurnPort::CallbacksForTest::OnTurnRefreshResult(int code)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018370"></a>

## cricket::TurnPort::CallbacksForTest::OnTurnPortClosed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 203 · prototype

```
void cricket::TurnPort::CallbacksForTest::OnTurnPortClosed()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018371"></a>

## cricket::TurnPort::SetCallbacksForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 205 · prototype

```
void cricket::TurnPort::SetCallbacksForTest(CallbacksForTest * callbacks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018372"></a>

## cricket::TurnPort::TurnPort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 208 · prototype

```
cricket::TurnPort::TurnPort(webrtc::TaskQueueBase * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,rtc::AsyncPacketSocket * socket,absl::string_view username,absl::string_view password,const ProtocolAddress & server_address,const RelayCredentials & credentials,int server_priority,const std::vector<std::string> & tls_alpn_protocols,const std::vector<std::string> & tls_elliptic_curves,webrtc::TurnCustomizer * customizer,rtc::SSLCertificateVerifier * tls_cert_verifier=nullptr,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018373"></a>

## cricket::TurnPort::TurnPort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 223 · prototype

```
cricket::TurnPort::TurnPort(webrtc::TaskQueueBase * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username,absl::string_view password,const ProtocolAddress & server_address,const RelayCredentials & credentials,int server_priority,const std::vector<std::string> & tls_alpn_protocols,const std::vector<std::string> & tls_elliptic_curves,webrtc::TurnCustomizer * customizer,rtc::SSLCertificateVerifier * tls_cert_verifier=nullptr,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018374"></a>

## cricket::TurnPort::CreateOrRefreshEntry

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 241 · prototype

```
bool cricket::TurnPort::CreateOrRefreshEntry(Connection * conn,int channel_number)
```

Комментарий исходника

```
NOTE: This method needs to be accessible for StunPort
return true if entry was created (i.e channel_number consumed).
```

<a id="sym-2018375"></a>

## cricket::TurnPort::StunDscpValue

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 243 · prototype

```
rtc::DiffServCodePoint cricket::TurnPort::StunDscpValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018376"></a>

## cricket::TurnPort::Close

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 246 · prototype

```
void cricket::TurnPort::Close()
```

Комментарий исходника

```
Shuts down the turn port, frees requests and deletes connections.
```

<a id="sym-2018377"></a>

## cricket::TurnPort::AllowedTurnPort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 252 · prototype

```
bool cricket::TurnPort::AllowedTurnPort(int port,const webrtc::FieldTrialsView * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018378"></a>

## cricket::TurnPort::TryAlternateServer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 254 · prototype

```
void cricket::TurnPort::TryAlternateServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018379"></a>

## cricket::TurnPort::CreateTurnClientSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 256 · prototype

```
bool cricket::TurnPort::CreateTurnClientSocket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018380"></a>

## cricket::TurnPort::set_nonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 258 · function

```
void cricket::TurnPort::set_nonce(absl::string_view nonce)
```

AST · строки 258–258

```
258 Записывает в nonce_ значение std::string(nonce)
```

<a id="sym-2018381"></a>

## cricket::TurnPort::set_realm

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 259 · function

```
void cricket::TurnPort::set_realm(absl::string_view realm)
```

AST · строки 259–264

```
260 Если (realm != realm_)
261   Записывает в realm_ значение std::string(realm)
262   Вызывает UpdateHash()
```

<a id="sym-2018382"></a>

## cricket::TurnPort::OnRefreshError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 266 · prototype

```
void cricket::TurnPort::OnRefreshError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018383"></a>

## cricket::TurnPort::HandleRefreshError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 267 · prototype

```
void cricket::TurnPort::HandleRefreshError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018384"></a>

## cricket::TurnPort::SetAlternateServer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 268 · prototype

```
bool cricket::TurnPort::SetAlternateServer(const rtc::SocketAddress & address)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018385"></a>

## cricket::TurnPort::ResolveTurnAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 269 · prototype

```
void cricket::TurnPort::ResolveTurnAddress(const rtc::SocketAddress & address)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018386"></a>

## cricket::TurnPort::OnResolveResult

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 270 · prototype

```
void cricket::TurnPort::OnResolveResult(rtc::AsyncResolverInterface * resolver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018387"></a>

## cricket::TurnPort::AddRequestAuthInfo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 272 · prototype

```
void cricket::TurnPort::AddRequestAuthInfo(StunMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018388"></a>

## cricket::TurnPort::OnSendStunPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 273 · prototype

```
void cricket::TurnPort::OnSendStunPacket(const void * data,size_t size,StunRequest * request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018389"></a>

## cricket::TurnPort::OnStunAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 276 · prototype

```
void cricket::TurnPort::OnStunAddress(const rtc::SocketAddress & address)
```

Комментарий исходника

```
Stun address from allocate success response.
Currently used only for testing.
```

<a id="sym-2018390"></a>

## cricket::TurnPort::OnAllocateSuccess

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 277 · prototype

```
void cricket::TurnPort::OnAllocateSuccess(const rtc::SocketAddress & address,const rtc::SocketAddress & stun_address)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018391"></a>

## cricket::TurnPort::OnAllocateError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 279 · prototype

```
void cricket::TurnPort::OnAllocateError(int error_code,absl::string_view reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018392"></a>

## cricket::TurnPort::OnAllocateRequestTimeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 280 · prototype

```
void cricket::TurnPort::OnAllocateRequestTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018393"></a>

## cricket::TurnPort::HandleDataIndication

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 282 · prototype

```
void cricket::TurnPort::HandleDataIndication(const char * data,size_t size,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018394"></a>

## cricket::TurnPort::HandleChannelData

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 285 · prototype

```
void cricket::TurnPort::HandleChannelData(int channel_id,const char * data,size_t size,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018395"></a>

## cricket::TurnPort::DispatchPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 289 · prototype

```
void cricket::TurnPort::DispatchPacket(const char * data,size_t size,const rtc::SocketAddress & remote_addr,ProtocolType proto,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018396"></a>

## cricket::TurnPort::ScheduleRefresh

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 295 · prototype

```
bool cricket::TurnPort::ScheduleRefresh(uint32_t lifetime)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018397"></a>

## cricket::TurnPort::SendRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 296 · prototype

```
void cricket::TurnPort::SendRequest(StunRequest * request,int delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018398"></a>

## cricket::TurnPort::Send

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 297 · prototype

```
int cricket::TurnPort::Send(const void * data,size_t size,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018399"></a>

## cricket::TurnPort::UpdateHash

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 298 · prototype

```
void cricket::TurnPort::UpdateHash()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 262](symbols-2019.md#sym-2018381)

<a id="sym-2018400"></a>

## cricket::TurnPort::UpdateNonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 299 · prototype

```
bool cricket::TurnPort::UpdateNonce(StunMessage * response)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018401"></a>

## cricket::TurnPort::ResetNonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 300 · prototype

```
void cricket::TurnPort::ResetNonce()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018402"></a>

## cricket::TurnPort::HasPermission

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 302 · prototype

```
bool cricket::TurnPort::HasPermission(const rtc::IPAddress & ipaddr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018403"></a>

## cricket::TurnPort::FindEntry

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 303 · prototype

```
TurnEntry * cricket::TurnPort::FindEntry(const rtc::SocketAddress & address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018404"></a>

## cricket::TurnPort::FindEntry

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 304 · prototype

```
TurnEntry * cricket::TurnPort::FindEntry(int channel_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018405"></a>

## cricket::TurnPort::FailAndPruneConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 308 · prototype

```
bool cricket::TurnPort::FailAndPruneConnection(const rtc::SocketAddress & address)
```

Комментарий исходника

```
Marks the connection with remote address `address` failed and
pruned (a.k.a. write-timed-out). Returns true if a connection is found.
```

<a id="sym-2018406"></a>

## cricket::TurnPort::ReconstructedServerUrl

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 311 · prototype

```
std::string cricket::TurnPort::ReconstructedServerUrl()
```

Комментарий исходника

```
Reconstruct the URL of the server which the candidate is gathered from.
```

<a id="sym-2018407"></a>

## cricket::TurnPort::MaybeAddTurnLoggingId

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 313 · prototype

```
void cricket::TurnPort::MaybeAddTurnLoggingId(StunMessage * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018408"></a>

## cricket::TurnPort::TurnCustomizerMaybeModifyOutgoingStunMessage

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 315 · prototype

```
void cricket::TurnPort::TurnCustomizerMaybeModifyOutgoingStunMessage(StunMessage * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018409"></a>

## cricket::TurnPort::TurnCustomizerAllowChannelData

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_port.h, строка 316 · prototype

```
bool cricket::TurnPort::TurnCustomizerAllowChannelData(const void * data,size_t size,bool payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018410"></a>

## cricket::TurnServerConnection::TurnServerConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 50 · function

```
cricket::TurnServerConnection::TurnServerConnection()
```

AST · строки 50–50

```
50 Инициализирует — : proto_(PROTO_UDP), socket_(NULL)
50 Пустое тело функции.
```

<a id="sym-2018411"></a>

## cricket::TurnServerConnection::TurnServerConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 51 · prototype

```
cricket::TurnServerConnection::TurnServerConnection(const rtc::SocketAddress & src,ProtocolType proto,rtc::AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018412"></a>

## cricket::TurnServerConnection::src

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 54 · function

```
const rtc::SocketAddress & cricket::TurnServerConnection::src() const
```

Границы Ctags · строки 54–54

```
54 Возвращает src_
```

<a id="sym-2018413"></a>

## cricket::TurnServerConnection::socket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 55 · function

```
rtc::AsyncPacketSocket * cricket::TurnServerConnection::socket()
```

AST · строки 55–55

```
55 Возвращает socket_
```

<a id="sym-2018414"></a>

## cricket::TurnServerConnection::operator ==

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 56 · prototype

```
bool cricket::TurnServerConnection::operator ==(const TurnServerConnection & t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018415"></a>

## cricket::TurnServerConnection::operator <

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 57 · prototype

```
bool cricket::TurnServerConnection::operator <(const TurnServerConnection & t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018416"></a>

## cricket::TurnServerConnection::ToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 58 · prototype

```
std::string cricket::TurnServerConnection::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018417"></a>

## cricket::TurnServerAllocation::TurnServerAllocation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 74 · prototype

```
cricket::TurnServerAllocation::TurnServerAllocation(TurnServer * server_,webrtc::TaskQueueBase * thread,const TurnServerConnection & conn,rtc::AsyncPacketSocket * server_socket,absl::string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018418"></a>

## cricket::TurnServerAllocation::conn

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 81 · function

```
TurnServerConnection * cricket::TurnServerAllocation::conn()
```

Применяет унарный оператор & к conn_ и возвращает результат.

AST · строки 81–81

```
81 Возвращает &conn_
```

<a id="sym-2018419"></a>

## cricket::TurnServerAllocation::key

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 82 · function

```
const std::string & cricket::TurnServerAllocation::key() const
```

Границы Ctags · строки 82–82

```
82 Возвращает key_
```

<a id="sym-2018420"></a>

## cricket::TurnServerAllocation::transaction_id

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 83 · function

```
const std::string & cricket::TurnServerAllocation::transaction_id() const
```

Границы Ctags · строки 83–83

```
83 Возвращает transaction_id_
```

<a id="sym-2018421"></a>

## cricket::TurnServerAllocation::username

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 84 · function

```
const std::string & cricket::TurnServerAllocation::username() const
```

Границы Ctags · строки 84–84

```
84 Возвращает username_
```

<a id="sym-2018422"></a>

## cricket::TurnServerAllocation::last_nonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 85 · function

```
const std::string & cricket::TurnServerAllocation::last_nonce() const
```

Границы Ctags · строки 85–85

```
85 Возвращает last_nonce_
```

<a id="sym-2018423"></a>

## cricket::TurnServerAllocation::set_last_nonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 86 · function

```
void cricket::TurnServerAllocation::set_last_nonce(absl::string_view nonce)
```

AST · строки 86–88

```
87 Записывает в last_nonce_ значение std::string(nonce)
```

<a id="sym-2018424"></a>

## cricket::TurnServerAllocation::ToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 90 · prototype

```
std::string cricket::TurnServerAllocation::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018425"></a>

## cricket::TurnServerAllocation::HandleTurnMessage

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 92 · prototype

```
void cricket::TurnServerAllocation::HandleTurnMessage(const TurnMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018426"></a>

## cricket::TurnServerAllocation::HandleChannelData

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 93 · prototype

```
void cricket::TurnServerAllocation::HandleChannelData(const char * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018427"></a>

## cricket::TurnServerAllocation::PostDeleteSelf

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 108 · prototype

```
void cricket::TurnServerAllocation::PostDeleteSelf(webrtc::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018428"></a>

## cricket::TurnServerAllocation::HandleAllocateRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 110 · prototype

```
void cricket::TurnServerAllocation::HandleAllocateRequest(const TurnMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018429"></a>

## cricket::TurnServerAllocation::HandleRefreshRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 111 · prototype

```
void cricket::TurnServerAllocation::HandleRefreshRequest(const TurnMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018430"></a>

## cricket::TurnServerAllocation::HandleSendIndication

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 112 · prototype

```
void cricket::TurnServerAllocation::HandleSendIndication(const TurnMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018431"></a>

## cricket::TurnServerAllocation::HandleCreatePermissionRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 113 · prototype

```
void cricket::TurnServerAllocation::HandleCreatePermissionRequest(const TurnMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018432"></a>

## cricket::TurnServerAllocation::HandleChannelBindRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 114 · prototype

```
void cricket::TurnServerAllocation::HandleChannelBindRequest(const TurnMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018433"></a>

## cricket::TurnServerAllocation::OnExternalPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 116 · prototype

```
void cricket::TurnServerAllocation::OnExternalPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & addr,const int64_t & packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018434"></a>

## cricket::TurnServerAllocation::ComputeLifetime

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 122 · prototype

```
webrtc::TimeDelta cricket::TurnServerAllocation::ComputeLifetime(const TurnMessage & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018435"></a>

## cricket::TurnServerAllocation::HasPermission

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 123 · prototype

```
bool cricket::TurnServerAllocation::HasPermission(const rtc::IPAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018436"></a>

## cricket::TurnServerAllocation::AddPermission

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 124 · prototype

```
void cricket::TurnServerAllocation::AddPermission(const rtc::IPAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018437"></a>

## cricket::TurnServerAllocation::FindPermission

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 125 · prototype

```
PermissionList::iterator cricket::TurnServerAllocation::FindPermission(const rtc::IPAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018438"></a>

## cricket::TurnServerAllocation::FindChannel

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 126 · prototype

```
ChannelList::iterator cricket::TurnServerAllocation::FindChannel(int channel_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018439"></a>

## cricket::TurnServerAllocation::FindChannel

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 127 · prototype

```
ChannelList::iterator cricket::TurnServerAllocation::FindChannel(const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018440"></a>

## cricket::TurnServerAllocation::SendResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 129 · prototype

```
void cricket::TurnServerAllocation::SendResponse(TurnMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018441"></a>

## cricket::TurnServerAllocation::SendBadRequestResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 130 · prototype

```
void cricket::TurnServerAllocation::SendBadRequestResponse(const TurnMessage * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018442"></a>

## cricket::TurnServerAllocation::SendErrorResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 131 · prototype

```
void cricket::TurnServerAllocation::SendErrorResponse(const TurnMessage * req,int code,absl::string_view reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018443"></a>

## cricket::TurnServerAllocation::SendExternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 134 · prototype

```
void cricket::TurnServerAllocation::SendExternal(const void * data,size_t size,const rtc::SocketAddress & peer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018444"></a>

## cricket::TurnAuthInterface::GetKey

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 157 · prototype

```
bool cricket::TurnAuthInterface::GetKey(absl::string_view username,absl::string_view realm,std::string * key)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018445"></a>

## cricket::TurnAuthInterface::~TurnAuthInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 160 · prototype

```
cricket::TurnAuthInterface::~TurnAuthInterface()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2018446"></a>

## cricket::TurnRedirectInterface::ShouldRedirect

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 166 · prototype

```
bool cricket::TurnRedirectInterface::ShouldRedirect(const rtc::SocketAddress & address,rtc::SocketAddress * out)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018447"></a>

## cricket::TurnRedirectInterface::~TurnRedirectInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 168 · function

```
cricket::TurnRedirectInterface::~TurnRedirectInterface()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-2018448"></a>

## cricket::StunMessageObserver::ReceivedMessage

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 173 · prototype

```
void cricket::StunMessageObserver::ReceivedMessage(const TurnMessage * msg)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018449"></a>

## cricket::StunMessageObserver::ReceivedChannelData

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 174 · prototype

```
void cricket::StunMessageObserver::ReceivedChannelData(const char * data,size_t size)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018450"></a>

## cricket::StunMessageObserver::~StunMessageObserver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 175 · function

```
cricket::StunMessageObserver::~StunMessageObserver()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-2018451"></a>

## cricket::TurnServer::TurnServer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 187 · prototype

```
cricket::TurnServer::TurnServer(webrtc::TaskQueueBase * thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018452"></a>

## cricket::TurnServer::realm

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 191 · function

```
const std::string & cricket::TurnServer::realm() const
```

Границы Ctags · строки 191–194

```
192 Вызывает RTC_DCHECK_RUN_ON(thread_)
193 Возвращает realm_
```

<a id="sym-2018453"></a>

## cricket::TurnServer::set_realm

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 195 · function

```
void cricket::TurnServer::set_realm(absl::string_view realm)
```

AST · строки 195–198

```
196 Вызывает RTC_DCHECK_RUN_ON(thread_)
197 Записывает в realm_ значение std::string(realm)
```

<a id="sym-2018454"></a>

## cricket::TurnServer::software

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 201 · function

```
const std::string & cricket::TurnServer::software() const
```

Границы Ctags · строки 201–204

```
202 Вызывает RTC_DCHECK_RUN_ON(thread_)
203 Возвращает software_
```

<a id="sym-2018455"></a>

## cricket::TurnServer::set_software

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 205 · function

```
void cricket::TurnServer::set_software(absl::string_view software)
```

AST · строки 205–208

```
206 Вызывает RTC_DCHECK_RUN_ON(thread_)
207 Записывает в software_ значение std::string(software)
```

<a id="sym-2018456"></a>

## cricket::TurnServer::allocations

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 210 · function

```
const AllocationMap & cricket::TurnServer::allocations() const
```

Границы Ctags · строки 210–213

```
211 Вызывает RTC_DCHECK_RUN_ON(thread_)
212 Возвращает allocations_
```

<a id="sym-2018457"></a>

## cricket::TurnServer::set_auth_hook

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 216 · function

```
void cricket::TurnServer::set_auth_hook(TurnAuthInterface * auth_hook)
```

AST · строки 216–219

```
217 Вызывает RTC_DCHECK_RUN_ON(thread_)
218 Записывает в auth_hook_ значение auth_hook
```

<a id="sym-2018458"></a>

## cricket::TurnServer::set_redirect_hook

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 221 · function

```
void cricket::TurnServer::set_redirect_hook(TurnRedirectInterface * redirect_hook)
```

AST · строки 221–224

```
222 Вызывает RTC_DCHECK_RUN_ON(thread_)
223 Записывает в redirect_hook_ значение redirect_hook
```

<a id="sym-2018459"></a>

## cricket::TurnServer::set_enable_otu_nonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 226 · function

```
void cricket::TurnServer::set_enable_otu_nonce(bool enable)
```

AST · строки 226–229

```
227 Вызывает RTC_DCHECK_RUN_ON(thread_)
228 Записывает в enable_otu_nonce_ значение enable
```

<a id="sym-2018460"></a>

## cricket::TurnServer::set_reject_private_addresses

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 232 · function

```
void cricket::TurnServer::set_reject_private_addresses(bool filter)
```

AST · строки 232–235

```
233 Вызывает RTC_DCHECK_RUN_ON(thread_)
234 Записывает в reject_private_addresses_ значение filter
```

<a id="sym-2018461"></a>

## cricket::TurnServer::set_enable_permission_checks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 237 · function

```
void cricket::TurnServer::set_enable_permission_checks(bool enable)
```

AST · строки 237–240

```
238 Вызывает RTC_DCHECK_RUN_ON(thread_)
239 Записывает в enable_permission_checks_ значение enable
```

<a id="sym-2018462"></a>

## cricket::TurnServer::AddInternalSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 243 · prototype

```
void cricket::TurnServer::AddInternalSocket(rtc::AsyncPacketSocket * socket,ProtocolType proto)
```

Комментарий исходника

```
Starts listening for packets from internal clients.
```

<a id="sym-2018463"></a>

## cricket::TurnServer::AddInternalServerSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 247 · prototype

```
void cricket::TurnServer::AddInternalServerSocket(rtc::Socket * socket,ProtocolType proto,std::unique_ptr<rtc::SSLAdapterFactory> ssl_adapter_factory=nullptr)
```

Комментарий исходника

```
Starts listening for the connections on this socket. When someone tries
to connect, the connection will be accepted and a new internal socket
will be added.
```

<a id="sym-2018464"></a>

## cricket::TurnServer::SetExternalSocketFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 252 · prototype

```
void cricket::TurnServer::SetExternalSocketFactory(rtc::PacketSocketFactory * factory,const rtc::SocketAddress & address)
```

Комментарий исходника

```
Specifies the factory to use for creating external sockets.
```

<a id="sym-2018465"></a>

## cricket::TurnServer::SetTimestampForNextNonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 255 · function

```
std::string cricket::TurnServer::SetTimestampForNextNonce(int64_t timestamp)
```

AST · строки 255–259

```
256 Вызывает RTC_DCHECK_RUN_ON(thread_)
257 Записывает в ts_for_next_nonce_ значение timestamp
258 Возвращает GenerateNonce(timestamp)
```

<a id="sym-2018466"></a>

## cricket::TurnServer::SetStunMessageObserver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 261 · function

```
void cricket::TurnServer::SetStunMessageObserver(std::unique_ptr<StunMessageObserver> observer)
```

AST · строки 261–264

```
262 Вызывает RTC_DCHECK_RUN_ON(thread_)
263 Записывает в stun_message_observer_ значение std::move(observer)
```

<a id="sym-2018467"></a>

## cricket::TurnServer::GenerateNonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 271 · prototype

```
std::string cricket::TurnServer::GenerateNonce(int64_t now) const
```

Комментарий исходника

```
All private member functions and variables should have access restricted to
thread_. But compile-time annotations are missing for members access from
TurnServerAllocation (via friend declaration), and the On* methods, which
are called via sigslot.
```

<a id="sym-2018468"></a>

## cricket::TurnServer::OnInternalPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 272 · prototype

```
void cricket::TurnServer::OnInternalPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & address,const int64_t & packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018469"></a>

## cricket::TurnServer::OnNewInternalConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 278 · prototype

```
void cricket::TurnServer::OnNewInternalConnection(rtc::Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018470"></a>

## cricket::TurnServer::AcceptConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 281 · prototype

```
void cricket::TurnServer::AcceptConnection(rtc::Socket * server_socket)
```

Комментарий исходника

```
Accept connections on this server socket.
```

<a id="sym-2018471"></a>

## cricket::TurnServer::OnInternalSocketClose

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 282 · prototype

```
void cricket::TurnServer::OnInternalSocketClose(rtc::AsyncPacketSocket * socket,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018472"></a>

## cricket::TurnServer::HandleStunMessage

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 284 · prototype

```
void cricket::TurnServer::HandleStunMessage(TurnServerConnection * conn,const char * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018473"></a>

## cricket::TurnServer::HandleBindingRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 287 · prototype

```
void cricket::TurnServer::HandleBindingRequest(TurnServerConnection * conn,const StunMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018474"></a>

## cricket::TurnServer::HandleAllocateRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 289 · prototype

```
void cricket::TurnServer::HandleAllocateRequest(TurnServerConnection * conn,const TurnMessage * msg,absl::string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018475"></a>

## cricket::TurnServer::GetKey

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 293 · prototype

```
bool cricket::TurnServer::GetKey(const StunMessage * msg,std::string * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018476"></a>

## cricket::TurnServer::CheckAuthorization

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 294 · prototype

```
bool cricket::TurnServer::CheckAuthorization(TurnServerConnection * conn,StunMessage * msg,const char * data,size_t size,absl::string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018477"></a>

## cricket::TurnServer::ValidateNonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 299 · prototype

```
bool cricket::TurnServer::ValidateNonce(absl::string_view nonce) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018478"></a>

## cricket::TurnServer::FindAllocation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 301 · prototype

```
TurnServerAllocation * cricket::TurnServer::FindAllocation(TurnServerConnection * conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018479"></a>

## cricket::TurnServer::CreateAllocation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 303 · prototype

```
TurnServerAllocation * cricket::TurnServer::CreateAllocation(TurnServerConnection * conn,int proto,absl::string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018480"></a>

## cricket::TurnServer::SendErrorResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 308 · prototype

```
void cricket::TurnServer::SendErrorResponse(TurnServerConnection * conn,const StunMessage * req,int code,absl::string_view reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018481"></a>

## cricket::TurnServer::SendErrorResponseWithRealmAndNonce

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 313 · prototype

```
void cricket::TurnServer::SendErrorResponseWithRealmAndNonce(TurnServerConnection * conn,const StunMessage * req,int code,absl::string_view reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018482"></a>

## cricket::TurnServer::SendErrorResponseWithAlternateServer

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 319 · prototype

```
void cricket::TurnServer::SendErrorResponseWithAlternateServer(TurnServerConnection * conn,const StunMessage * req,const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018483"></a>

## cricket::TurnServer::SendStun

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 324 · prototype

```
void cricket::TurnServer::SendStun(TurnServerConnection * conn,StunMessage * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018484"></a>

## cricket::TurnServer::Send

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 325 · prototype

```
void cricket::TurnServer::Send(TurnServerConnection * conn,const rtc::ByteBufferWriter & buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018485"></a>

## cricket::TurnServer::DestroyAllocation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 327 · prototype

```
void cricket::TurnServer::DestroyAllocation(TurnServerAllocation * allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018486"></a>

## cricket::TurnServer::DestroyInternalSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 328 · prototype

```
void cricket::TurnServer::DestroyInternalSocket(rtc::AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018487"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 341 · prototype

```
std::string realm_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018488"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 342 · prototype

```
std::string software_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018489"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 343 · prototype

```
TurnAuthInterface * auth_hook_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018490"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 344 · prototype

```
TurnRedirectInterface * redirect_hook_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018491"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 347 · prototype

```
bool enable_otu_nonce_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
otu - one-time-use. Server will respond with 438 if it's
sees the same nonce in next transaction.
```

<a id="sym-2018492"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 352 · prototype

```
InternalSocketMap server_sockets_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018493"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 353 · prototype

```
ServerSocketMap server_listen_sockets_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018494"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 355 · prototype

```
std::unique_ptr<rtc::PacketSocketFactory> external_socket_factory_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018495"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 356 · prototype

```
rtc::SocketAddress external_addr_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018496"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 358 · prototype

```
AllocationMap allocations_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018497"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 362 · prototype

```
int64_t ts_for_next_nonce_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018498"></a>

## cricket::TurnServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/turn_server.h, строка 366 · prototype

```
std::unique_ptr<StunMessageObserver> stun_message_observer_ cricket::TurnServer::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018499"></a>

## cricket::WrappingActiveIceController::WrappingActiveIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 38 · prototype

```
cricket::WrappingActiveIceController::WrappingActiveIceController(IceAgentInterface * ice_agent,std::unique_ptr<IceControllerInterface> wrapped)
```

Комментарий исходника

```
Constructs an active ICE controller wrapping an already constructed legacy
ICE controller. Does not take ownership of the ICE agent, which must
already exist and outlive the ICE controller.
```

<a id="sym-2018500"></a>

## cricket::WrappingActiveIceController::WrappingActiveIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 45 · prototype

```
cricket::WrappingActiveIceController::WrappingActiveIceController(IceAgentInterface * ice_agent,IceControllerFactoryInterface * wrapped_factory,const IceControllerFactoryArgs & wrapped_factory_args)
```

Комментарий исходника

```
Constructs an active ICE controller that wraps over a legacy ICE
controller. The legacy ICE controller is constructed through a factory, if
one is supplied. If not, a default BasicIceController is wrapped instead.
Does not take ownership of the ICE agent, which must already exist and
outlive the ICE controller.
```

<a id="sym-2018501"></a>

## cricket::WrappingActiveIceController::~WrappingActiveIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 49 · prototype

```
cricket::WrappingActiveIceController::~WrappingActiveIceController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018502"></a>

## cricket::WrappingActiveIceController::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 51 · prototype

```
void cricket::WrappingActiveIceController::SetIceConfig(const IceConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018503"></a>

## cricket::WrappingActiveIceController::GetUseCandidateAttribute

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 52 · prototype

```
bool cricket::WrappingActiveIceController::GetUseCandidateAttribute(const Connection * connection,NominationMode mode,IceMode remote_ice_mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018504"></a>

## cricket::WrappingActiveIceController::OnConnectionAdded

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 56 · prototype

```
void cricket::WrappingActiveIceController::OnConnectionAdded(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018505"></a>

## cricket::WrappingActiveIceController::OnConnectionPinged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 57 · prototype

```
void cricket::WrappingActiveIceController::OnConnectionPinged(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018506"></a>

## cricket::WrappingActiveIceController::OnConnectionUpdated

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 58 · prototype

```
void cricket::WrappingActiveIceController::OnConnectionUpdated(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018507"></a>

## cricket::WrappingActiveIceController::OnConnectionSwitched

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 59 · prototype

```
void cricket::WrappingActiveIceController::OnConnectionSwitched(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018508"></a>

## cricket::WrappingActiveIceController::OnConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 60 · prototype

```
void cricket::WrappingActiveIceController::OnConnectionDestroyed(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018509"></a>

## cricket::WrappingActiveIceController::OnSortAndSwitchRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 62 · prototype

```
void cricket::WrappingActiveIceController::OnSortAndSwitchRequest(IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018510"></a>

## cricket::WrappingActiveIceController::OnImmediateSortAndSwitchRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 63 · prototype

```
void cricket::WrappingActiveIceController::OnImmediateSortAndSwitchRequest(IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018511"></a>

## cricket::WrappingActiveIceController::OnImmediateSwitchRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 64 · prototype

```
bool cricket::WrappingActiveIceController::OnImmediateSwitchRequest(IceSwitchReason reason,const Connection * selected)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018512"></a>

## cricket::WrappingActiveIceController::FindNextPingableConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 68 · prototype

```
const Connection * cricket::WrappingActiveIceController::FindNextPingableConnection()
```

Комментарий исходника

```
Only for unit tests
```

<a id="sym-2018513"></a>

## cricket::WrappingActiveIceController::MaybeStartPinging

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 71 · prototype

```
void cricket::WrappingActiveIceController::MaybeStartPinging()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018514"></a>

## cricket::WrappingActiveIceController::SelectAndPingConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 72 · prototype

```
void cricket::WrappingActiveIceController::SelectAndPingConnection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018515"></a>

## cricket::WrappingActiveIceController::HandlePingResult

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 73 · prototype

```
void cricket::WrappingActiveIceController::HandlePingResult(IceControllerInterface::PingResult result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018516"></a>

## cricket::WrappingActiveIceController::SortAndSwitchToBestConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 75 · prototype

```
void cricket::WrappingActiveIceController::SortAndSwitchToBestConnection(IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018517"></a>

## cricket::WrappingActiveIceController::HandleSwitchResult

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 76 · prototype

```
void cricket::WrappingActiveIceController::HandleSwitchResult(IceSwitchReason reason_for_switch,IceControllerInterface::SwitchResult result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018518"></a>

## cricket::WrappingActiveIceController::UpdateStateOnConnectionsResorted

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 78 · prototype

```
void cricket::WrappingActiveIceController::UpdateStateOnConnectionsResorted()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018519"></a>

## cricket::WrappingActiveIceController::PruneConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 80 · prototype

```
void cricket::WrappingActiveIceController::PruneConnections()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018520"></a>

## cricket::WrappingActiveIceController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 85 · prototype

```
bool started_pinging_ cricket::WrappingActiveIceController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018521"></a>

## cricket::WrappingActiveIceController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 86 · prototype

```
bool sort_pending_ cricket::WrappingActiveIceController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018522"></a>

## cricket::WrappingActiveIceController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 87 · prototype

```
const Connection * selected_connection_ cricket::WrappingActiveIceController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018523"></a>

## cricket::WrappingActiveIceController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 91 · prototype

```
std::unique_ptr<IceControllerInterface> wrapped_ cricket::WrappingActiveIceController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018524"></a>

## cricket::WrappingActiveIceController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/wrapping_active_ice_controller.h, строка 92 · prototype

```
IceAgentInterface & agent_ cricket::WrappingActiveIceController::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018525"></a>

## cricket::BasicPortAllocator::BasicPortAllocator

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 39 · prototype

```
cricket::BasicPortAllocator::BasicPortAllocator(rtc::NetworkManager * network_manager,rtc::PacketSocketFactory * socket_factory,webrtc::TurnCustomizer * customizer=nullptr,RelayPortFactoryInterface * relay_port_factory=nullptr,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Комментарий исходника

```
The NetworkManager is a mandatory argument. The other arguments are
optional. All pointers are owned by caller and must have a life time
that exceeds that of BasicPortAllocator.
```

<a id="sym-2018526"></a>

## cricket::BasicPortAllocator::BasicPortAllocator

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 44 · prototype

```
cricket::BasicPortAllocator::BasicPortAllocator(rtc::NetworkManager * network_manager,std::unique_ptr<rtc::PacketSocketFactory> owned_socket_factory,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018527"></a>

## cricket::BasicPortAllocator::BasicPortAllocator

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 48 · prototype

```
cricket::BasicPortAllocator::BasicPortAllocator(rtc::NetworkManager * network_manager,std::unique_ptr<rtc::PacketSocketFactory> owned_socket_factory,const ServerAddresses & stun_servers,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018528"></a>

## cricket::BasicPortAllocator::BasicPortAllocator

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 53 · prototype

```
cricket::BasicPortAllocator::BasicPortAllocator(rtc::NetworkManager * network_manager,rtc::PacketSocketFactory * socket_factory,const ServerAddresses & stun_servers,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018529"></a>

## cricket::BasicPortAllocator::SetNetworkIgnoreMask

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 60 · prototype

```
void cricket::BasicPortAllocator::SetNetworkIgnoreMask(int network_ignore_mask)
```

Комментарий исходника

```
Set to kDefaultNetworkIgnoreMask by default.
```

<a id="sym-2018530"></a>

## cricket::BasicPortAllocator::GetNetworkIgnoreMask

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 61 · prototype

```
int cricket::BasicPortAllocator::GetNetworkIgnoreMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018531"></a>

## cricket::BasicPortAllocator::network_manager

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 63 · function

```
rtc::NetworkManager * cricket::BasicPortAllocator::network_manager() const
```

AST · строки 63–66

```
64 Вызывает CheckRunOnValidThreadIfInitialized()
65 Возвращает network_manager_
```

<a id="sym-2018532"></a>

## cricket::BasicPortAllocator::socket_factory

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 70 · function

```
rtc::PacketSocketFactory * cricket::BasicPortAllocator::socket_factory()
```

AST · строки 70–73

```
71 Вызывает CheckRunOnValidThreadIfInitialized()
72 Возвращает socket_factory_.get()
```

<a id="sym-2018533"></a>

## cricket::BasicPortAllocator::CreateSessionInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 75 · prototype

```
PortAllocatorSession * cricket::BasicPortAllocator::CreateSessionInternal(absl::string_view content_name,int component,absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018534"></a>

## cricket::BasicPortAllocator::AddTurnServerForTesting

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 82 · prototype

```
void cricket::BasicPortAllocator::AddTurnServerForTesting(const RelayServerConfig & turn_server)
```

Комментарий исходника

```
Convenience method that adds a TURN server to the configuration.
```

<a id="sym-2018535"></a>

## cricket::BasicPortAllocator::relay_port_factory

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 84 · function

```
RelayPortFactoryInterface * cricket::BasicPortAllocator::relay_port_factory()
```

AST · строки 84–87

```
85 Вызывает CheckRunOnValidThreadIfInitialized()
86 Возвращает relay_port_factory_
```

<a id="sym-2018536"></a>

## cricket::BasicPortAllocator::SetVpnList

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 89 · prototype

```
void cricket::BasicPortAllocator::SetVpnList(const std::vector<rtc::NetworkMask> & vpn_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018537"></a>

## cricket::BasicPortAllocator::field_trials

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 91 · function

```
const webrtc::FieldTrialsView * cricket::BasicPortAllocator::field_trials() const
```

Возвращает результат field_trials_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает field_trials_.get()
```

<a id="sym-2018538"></a>

## cricket::BasicPortAllocator::OnIceRegathering

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 96 · prototype

```
void cricket::BasicPortAllocator::OnIceRegathering(PortAllocatorSession * session,IceRegatheringReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018539"></a>

## cricket::BasicPortAllocator::Init

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 100 · prototype

```
void cricket::BasicPortAllocator::Init(RelayPortFactoryInterface * relay_port_factory)
```

Комментарий исходника

```
This function makes sure that relay_port_factory_ is set properly.
```

<a id="sym-2018540"></a>

## cricket::BasicPortAllocator::MdnsObfuscationEnabled

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 102 · prototype

```
bool cricket::BasicPortAllocator::MdnsObfuscationEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018541"></a>

## cricket::BasicPortAllocatorSession::BasicPortAllocatorSession

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 134 · prototype

```
cricket::BasicPortAllocatorSession::BasicPortAllocatorSession(BasicPortAllocator * allocator,absl::string_view content_name,int component,absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

Вхождение вызова · строки 134–138

```
134 В теле другой функции вызывается BasicPortAllocatorSession(BasicPortAllocator* allocator, absl::string_view content_name, int component, absl::string_view ice_ufrag, absl::string_view ice_pwd). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2018542"></a>

## cricket::BasicPortAllocatorSession::allocator

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 141 · prototype

```
BasicPortAllocator * cricket::BasicPortAllocatorSession::allocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018543"></a>

## cricket::BasicPortAllocatorSession::network_thread

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 142 · function

```
rtc::Thread * cricket::BasicPortAllocatorSession::network_thread()
```

AST · строки 142–142

```
142 Возвращает network_thread_
```

<a id="sym-2018544"></a>

## cricket::BasicPortAllocatorSession::socket_factory

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 143 · function

```
rtc::PacketSocketFactory * cricket::BasicPortAllocatorSession::socket_factory()
```

AST · строки 143–143

```
143 Возвращает socket_factory_
```

<a id="sym-2018545"></a>

## cricket::BasicPortAllocatorSession::SetCandidateFilter

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 154 · prototype

```
void cricket::BasicPortAllocatorSession::SetCandidateFilter(uint32_t filter)
```

Комментарий исходника

```
If the new filter allows new types of candidates compared to the previous
filter, gathered candidates that were discarded because of not matching the
previous filter will be signaled if they match the new one.

We do not perform any regathering since the port allocator flags decide
the type of candidates to gather and the candidate filter only controls the
signaling of candidates. As a result, with the candidate filter changed
alone, all newly allowed candidates for signaling should already be
gathered by the respective cricket::Port.
```

<a id="sym-2018546"></a>

## cricket::BasicPortAllocatorSession::StartGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 155 · prototype

```
void cricket::BasicPortAllocatorSession::StartGettingPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018547"></a>

## cricket::BasicPortAllocatorSession::StopGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 156 · prototype

```
void cricket::BasicPortAllocatorSession::StopGettingPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018548"></a>

## cricket::BasicPortAllocatorSession::ClearGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 157 · prototype

```
void cricket::BasicPortAllocatorSession::ClearGettingPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018549"></a>

## cricket::BasicPortAllocatorSession::IsGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 158 · prototype

```
bool cricket::BasicPortAllocatorSession::IsGettingPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018550"></a>

## cricket::BasicPortAllocatorSession::IsCleared

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 159 · prototype

```
bool cricket::BasicPortAllocatorSession::IsCleared() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018551"></a>

## cricket::BasicPortAllocatorSession::IsStopped

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 160 · prototype

```
bool cricket::BasicPortAllocatorSession::IsStopped() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018552"></a>

## cricket::BasicPortAllocatorSession::ReadyPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 162 · prototype

```
std::vector<PortInterface * > cricket::BasicPortAllocatorSession::ReadyPorts() const
```

Комментарий исходника

```
These will all be cricket::Ports.
```

<a id="sym-2018553"></a>

## cricket::BasicPortAllocatorSession::ReadyCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 163 · prototype

```
std::vector<Candidate> cricket::BasicPortAllocatorSession::ReadyCandidates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018554"></a>

## cricket::BasicPortAllocatorSession::CandidatesAllocationDone

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 164 · prototype

```
bool cricket::BasicPortAllocatorSession::CandidatesAllocationDone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018555"></a>

## cricket::BasicPortAllocatorSession::RegatherOnFailedNetworks

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 165 · prototype

```
void cricket::BasicPortAllocatorSession::RegatherOnFailedNetworks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018556"></a>

## cricket::BasicPortAllocatorSession::GetCandidateStatsFromReadyPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 166 · prototype

```
void cricket::BasicPortAllocatorSession::GetCandidateStatsFromReadyPorts(CandidateStatsList * candidate_stats_list) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018557"></a>

## cricket::BasicPortAllocatorSession::SetStunKeepaliveIntervalForReadyPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 168 · prototype

```
void cricket::BasicPortAllocatorSession::SetStunKeepaliveIntervalForReadyPorts(const absl::optional<int> & stun_keepalive_interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018558"></a>

## cricket::BasicPortAllocatorSession::PruneAllPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 170 · prototype

```
void cricket::BasicPortAllocatorSession::PruneAllPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018559"></a>

## cricket::BasicPortAllocatorSession::SelectIPv6Networks

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 171 · prototype

```
std::vector<const rtc::Network * > cricket::BasicPortAllocatorSession::SelectIPv6Networks(std::vector<const rtc::Network * > & all_ipv6_networks,int max_ipv6_networks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018560"></a>

## cricket::BasicPortAllocatorSession::UpdateIceParametersInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 176 · prototype

```
void cricket::BasicPortAllocatorSession::UpdateIceParametersInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018561"></a>

## cricket::BasicPortAllocatorSession::GetPortConfigurations

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 179 · prototype

```
void cricket::BasicPortAllocatorSession::GetPortConfigurations()
```

Комментарий исходника

```
Starts the process of getting the port configurations.
```

<a id="sym-2018562"></a>

## cricket::BasicPortAllocatorSession::ConfigReady

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 183 · prototype

```
void cricket::BasicPortAllocatorSession::ConfigReady(std::unique_ptr<PortConfiguration> config)
```

Комментарий исходника

```
Adds a port configuration that is now ready.  Once we have one for each
network (or a timeout occurs), we will start allocating ports.
```

<a id="sym-2018563"></a>

## cricket::BasicPortAllocatorSession::ConfigReady

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 187 · prototype

```
ABSL_DEPRECATED ("Use ConfigReady(std::unique_ptr<PortConfiguration>) instead!")void cricket::BasicPortAllocatorSession::ConfigReady(PortConfiguration * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018564"></a>

## cricket::BasicPortAllocatorSession::PortData::PortData

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 200 · function

```
cricket::BasicPortAllocatorSession::PortData::PortData()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-2018565"></a>

## cricket::BasicPortAllocatorSession::PortData::PortData

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 201 · function

```
cricket::BasicPortAllocatorSession::PortData::PortData(Port * port,AllocationSequence * seq)
```

AST · строки 201–202

```
202 Инициализирует — : port_(port), sequence_(seq)
202 Пустое тело функции.
```

<a id="sym-2018566"></a>

## cricket::BasicPortAllocatorSession::PortData::port

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 204 · function

```
Port * cricket::BasicPortAllocatorSession::PortData::port() const
```

AST · строки 204–204

```
204 Возвращает port_
```

<a id="sym-2018567"></a>

## cricket::BasicPortAllocatorSession::PortData::sequence

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 205 · function

```
AllocationSequence * cricket::BasicPortAllocatorSession::PortData::sequence() const
```

AST · строки 205–205

```
205 Возвращает sequence_
```

<a id="sym-2018568"></a>

## cricket::BasicPortAllocatorSession::PortData::has_pairable_candidate

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 206 · function

```
bool cricket::BasicPortAllocatorSession::PortData::has_pairable_candidate() const
```

AST · строки 206–206

```
206 Возвращает has_pairable_candidate_
```

<a id="sym-2018569"></a>

## cricket::BasicPortAllocatorSession::PortData::state

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 207 · function

```
State cricket::BasicPortAllocatorSession::PortData::state() const
```

AST · строки 207–207

```
207 Возвращает state_
```

<a id="sym-2018570"></a>

## cricket::BasicPortAllocatorSession::PortData::complete

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 208 · function

```
bool cricket::BasicPortAllocatorSession::PortData::complete() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда STATE_COMPLETE.

AST · строки 208–208

```
208 Возвращает state_ == STATE_COMPLETE
```

<a id="sym-2018571"></a>

## cricket::BasicPortAllocatorSession::PortData::error

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 209 · function

```
bool cricket::BasicPortAllocatorSession::PortData::error() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда STATE_ERROR.

AST · строки 209–209

```
209 Возвращает state_ == STATE_ERROR
```

<a id="sym-2018572"></a>

## cricket::BasicPortAllocatorSession::PortData::pruned

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 210 · function

```
bool cricket::BasicPortAllocatorSession::PortData::pruned() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда STATE_PRUNED.

AST · строки 210–210

```
210 Возвращает state_ == STATE_PRUNED
```

<a id="sym-2018573"></a>

## cricket::BasicPortAllocatorSession::PortData::inprogress

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 211 · function

```
bool cricket::BasicPortAllocatorSession::PortData::inprogress() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда STATE_INPROGRESS.

AST · строки 211–211

```
211 Возвращает state_ == STATE_INPROGRESS
```

<a id="sym-2018574"></a>

## cricket::BasicPortAllocatorSession::PortData::ready

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 213 · function

```
bool cricket::BasicPortAllocatorSession::PortData::ready() const
```

AST · строки 213–216

```
214 Возвращает has_pairable_candidate_ && state_ != STATE_ERROR && state_ != STATE_PRUNED
```

<a id="sym-2018575"></a>

## cricket::BasicPortAllocatorSession::PortData::Prune

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 218 · function

```
void cricket::BasicPortAllocatorSession::PortData::Prune()
```

AST · строки 218–223

```
219 Записывает в state_ значение STATE_PRUNED
220 Если (port())
221   Вызывает port()->Prune()
```

<a id="sym-2018576"></a>

## cricket::BasicPortAllocatorSession::PortData::set_has_pairable_candidate

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 224 · function

```
void cricket::BasicPortAllocatorSession::PortData::set_has_pairable_candidate(bool has_pairable_candidate)
```

AST · строки 224–229

```
225 Если (has_pairable_candidate)
226   Вызывает RTC_DCHECK(state_ == STATE_INPROGRESS)
228 Записывает в has_pairable_candidate_ значение has_pairable_candidate
```

<a id="sym-2018577"></a>

## cricket::BasicPortAllocatorSession::PortData::set_state

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 230 · function

```
void cricket::BasicPortAllocatorSession::PortData::set_state(State state)
```

AST · строки 230–233

```
231 Вызывает RTC_DCHECK(state != STATE_ERROR || state_ == STATE_INPROGRESS)
232 Записывает в state_ значение state
```

<a id="sym-2018578"></a>

## cricket::BasicPortAllocatorSession::OnConfigReady

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 242 · prototype

```
void cricket::BasicPortAllocatorSession::OnConfigReady(std::unique_ptr<PortConfiguration> config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018579"></a>

## cricket::BasicPortAllocatorSession::OnConfigStop

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 243 · prototype

```
void cricket::BasicPortAllocatorSession::OnConfigStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018580"></a>

## cricket::BasicPortAllocatorSession::AllocatePorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 244 · prototype

```
void cricket::BasicPortAllocatorSession::AllocatePorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018581"></a>

## cricket::BasicPortAllocatorSession::OnAllocate

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 245 · prototype

```
void cricket::BasicPortAllocatorSession::OnAllocate(int allocation_epoch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018582"></a>

## cricket::BasicPortAllocatorSession::DoAllocate

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 246 · prototype

```
void cricket::BasicPortAllocatorSession::DoAllocate(bool disable_equivalent_phases)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018583"></a>

## cricket::BasicPortAllocatorSession::OnNetworksChanged

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 247 · prototype

```
void cricket::BasicPortAllocatorSession::OnNetworksChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018584"></a>

## cricket::BasicPortAllocatorSession::OnAllocationSequenceObjectsCreated

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 248 · prototype

```
void cricket::BasicPortAllocatorSession::OnAllocationSequenceObjectsCreated()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018585"></a>

## cricket::BasicPortAllocatorSession::DisableEquivalentPhases

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 249 · prototype

```
void cricket::BasicPortAllocatorSession::DisableEquivalentPhases(const rtc::Network * network,PortConfiguration * config,uint32_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018586"></a>

## cricket::BasicPortAllocatorSession::AddAllocatedPort

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 252 · prototype

```
void cricket::BasicPortAllocatorSession::AddAllocatedPort(Port * port,AllocationSequence * seq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018587"></a>

## cricket::BasicPortAllocatorSession::OnCandidateReady

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 253 · prototype

```
void cricket::BasicPortAllocatorSession::OnCandidateReady(Port * port,const Candidate & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018588"></a>

## cricket::BasicPortAllocatorSession::OnCandidateError

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 254 · prototype

```
void cricket::BasicPortAllocatorSession::OnCandidateError(Port * port,const IceCandidateErrorEvent & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018589"></a>

## cricket::BasicPortAllocatorSession::OnPortComplete

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 255 · prototype

```
void cricket::BasicPortAllocatorSession::OnPortComplete(Port * port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018590"></a>

## cricket::BasicPortAllocatorSession::OnPortError

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 256 · prototype

```
void cricket::BasicPortAllocatorSession::OnPortError(Port * port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018591"></a>

## cricket::BasicPortAllocatorSession::OnProtocolEnabled

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 257 · prototype

```
void cricket::BasicPortAllocatorSession::OnProtocolEnabled(AllocationSequence * seq,ProtocolType proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018592"></a>

## cricket::BasicPortAllocatorSession::OnPortDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 258 · prototype

```
void cricket::BasicPortAllocatorSession::OnPortDestroyed(PortInterface * port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018593"></a>

## cricket::BasicPortAllocatorSession::MaybeSignalCandidatesAllocationDone

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 259 · prototype

```
void cricket::BasicPortAllocatorSession::MaybeSignalCandidatesAllocationDone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018594"></a>

## cricket::BasicPortAllocatorSession::OnPortAllocationComplete

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 260 · prototype

```
void cricket::BasicPortAllocatorSession::OnPortAllocationComplete()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018595"></a>

## cricket::BasicPortAllocatorSession::FindPort

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 261 · prototype

```
PortData * cricket::BasicPortAllocatorSession::FindPort(Port * port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018596"></a>

## cricket::BasicPortAllocatorSession::GetNetworks

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 262 · prototype

```
std::vector<const rtc::Network * > cricket::BasicPortAllocatorSession::GetNetworks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018597"></a>

## cricket::BasicPortAllocatorSession::GetFailedNetworks

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 263 · prototype

```
std::vector<const rtc::Network * > cricket::BasicPortAllocatorSession::GetFailedNetworks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018598"></a>

## cricket::BasicPortAllocatorSession::Regather

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 264 · prototype

```
void cricket::BasicPortAllocatorSession::Regather(const std::vector<const rtc::Network * > & networks,bool disable_equivalent_phases,IceRegatheringReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018599"></a>

## cricket::BasicPortAllocatorSession::CheckCandidateFilter

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 268 · prototype

```
bool cricket::BasicPortAllocatorSession::CheckCandidateFilter(const Candidate & c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018600"></a>

## cricket::BasicPortAllocatorSession::CandidatePairable

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 269 · prototype

```
bool cricket::BasicPortAllocatorSession::CandidatePairable(const Candidate & c,const Port * port) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018601"></a>

## cricket::BasicPortAllocatorSession::GetUnprunedPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 271 · prototype

```
std::vector<PortData * > cricket::BasicPortAllocatorSession::GetUnprunedPorts(const std::vector<const rtc::Network * > & networks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018602"></a>

## cricket::BasicPortAllocatorSession::PrunePortsAndRemoveCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 275 · prototype

```
void cricket::BasicPortAllocatorSession::PrunePortsAndRemoveCandidates(const std::vector<PortData * > & port_data_list)
```

Комментарий исходника

```
Prunes ports and signal the remote side to remove the candidates that
were previously signaled from these ports.
```

<a id="sym-2018603"></a>

## cricket::BasicPortAllocatorSession::GetCandidatesFromPort

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 279 · prototype

```
void cricket::BasicPortAllocatorSession::GetCandidatesFromPort(const PortData & data,std::vector<Candidate> * candidates) const
```

Комментарий исходника

```
Gets filtered and sanitized candidates generated from a port and
append to `candidates`.
```

<a id="sym-2018604"></a>

## cricket::BasicPortAllocatorSession::GetBestTurnPortForNetwork

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 281 · prototype

```
Port * cricket::BasicPortAllocatorSession::GetBestTurnPortForNetwork(absl::string_view network_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018605"></a>

## cricket::BasicPortAllocatorSession::PruneTurnPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 283 · prototype

```
bool cricket::BasicPortAllocatorSession::PruneTurnPorts(Port * newly_pairable_turn_port)
```

Комментарий исходника

```
Returns true if at least one TURN port is pruned.
```

<a id="sym-2018606"></a>

## cricket::BasicPortAllocatorSession::PruneNewlyPairableTurnPort

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 284 · prototype

```
bool cricket::BasicPortAllocatorSession::PruneNewlyPairableTurnPort(PortData * newly_pairable_turn_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018607"></a>

## cricket::BasicPortAllocatorSession::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 300 · prototype

```
int allocation_epoch_ cricket::BasicPortAllocatorSession::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018608"></a>

## cricket::PortConfiguration::PortConfiguration

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 319 · prototype

```
cricket::PortConfiguration::PortConfiguration(const ServerAddresses & stun_servers,absl::string_view username,absl::string_view password,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018609"></a>

## cricket::PortConfiguration::StunServers

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 326 · prototype

```
ServerAddresses cricket::PortConfiguration::StunServers()
```

Комментарий исходника

```
Returns addresses of both the explicitly configured STUN servers,
and TURN servers that should be used as STUN servers.
```

<a id="sym-2018610"></a>

## cricket::PortConfiguration::AddRelay

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 329 · prototype

```
void cricket::PortConfiguration::AddRelay(const RelayServerConfig & config)
```

Комментарий исходника

```
Adds another relay server, with the given ports and modifier, to the list.
```

<a id="sym-2018611"></a>

## cricket::PortConfiguration::SupportsProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 332 · prototype

```
bool cricket::PortConfiguration::SupportsProtocol(const RelayServerConfig & relay,ProtocolType type) const
```

Комментарий исходника

```
Determines whether the given relay server supports the given protocol.
```

<a id="sym-2018612"></a>

## cricket::PortConfiguration::SupportsProtocol

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 334 · prototype

```
bool cricket::PortConfiguration::SupportsProtocol(ProtocolType type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018613"></a>

## cricket::PortConfiguration::GetRelayServerAddresses

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 337 · prototype

```
ServerAddresses cricket::PortConfiguration::GetRelayServerAddresses(ProtocolType type) const
```

Комментарий исходника

```
Helper method returns the server addresses for the matching RelayType and
Protocol type.
```

<a id="sym-2018614"></a>

## cricket::AllocationSequence::AllocationSequence

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 363 · prototype

```
cricket::AllocationSequence::AllocationSequence(BasicPortAllocatorSession * session,const rtc::Network * network,PortConfiguration * config,uint32_t flags,std::function<void ()> port_allocation_complete_callback)
```

Комментарий исходника

```
`port_allocation_complete_callback` is called when AllocationSequence is
done with allocating ports. This signal is useful when port allocation
fails which doesn't result in any candidates. Using this signal
BasicPortAllocatorSession can send its candidate discovery conclusion
signal. Without this signal, BasicPortAllocatorSession doesn't have any
event to trigger signal. This can also be achieved by starting a timer in
BPAS, but this is less deterministic.
```

<a id="sym-2018615"></a>

## cricket::AllocationSequence::Init

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 368 · prototype

```
void cricket::AllocationSequence::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018616"></a>

## cricket::AllocationSequence::Clear

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 369 · prototype

```
void cricket::AllocationSequence::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018617"></a>

## cricket::AllocationSequence::OnNetworkFailed

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 370 · prototype

```
void cricket::AllocationSequence::OnNetworkFailed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018618"></a>

## cricket::AllocationSequence::state

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 372 · function

```
State cricket::AllocationSequence::state() const
```

AST · строки 372–372

```
372 Возвращает state_
```

<a id="sym-2018619"></a>

## cricket::AllocationSequence::network

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 373 · function

```
const rtc::Network * cricket::AllocationSequence::network() const
```

AST · строки 373–373

```
373 Возвращает network_
```

<a id="sym-2018620"></a>

## cricket::AllocationSequence::network_failed

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 375 · function

```
bool cricket::AllocationSequence::network_failed() const
```

AST · строки 375–375

```
375 Возвращает network_failed_
```

<a id="sym-2018621"></a>

## cricket::AllocationSequence::set_network_failed

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 376 · function

```
void cricket::AllocationSequence::set_network_failed()
```

Выполняет присваивание network_failed_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–376

```
376 Записывает в network_failed_ значение true
```

<a id="sym-2018622"></a>

## cricket::AllocationSequence::DisableEquivalentPhases

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 380 · prototype

```
void cricket::AllocationSequence::DisableEquivalentPhases(const rtc::Network * network,PortConfiguration * config,uint32_t * flags)
```

Комментарий исходника

```
Disables the phases for a new sequence that this one already covers for an
equivalent network setup.
```

<a id="sym-2018623"></a>

## cricket::AllocationSequence::Start

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 386 · prototype

```
void cricket::AllocationSequence::Start()
```

Комментарий исходника

```
Starts and stops the sequence.  When started, it will continue allocating
new ports on its own timed schedule.
```

<a id="sym-2018624"></a>

## cricket::AllocationSequence::Stop

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 387 · prototype

```
void cricket::AllocationSequence::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018625"></a>

## cricket::AllocationSequence::CreateTurnPort

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 390 · prototype

```
void cricket::AllocationSequence::CreateTurnPort(const RelayServerConfig & config,int relative_priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018626"></a>

## cricket::AllocationSequence::Process

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 394 · prototype

```
void cricket::AllocationSequence::Process(int epoch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018627"></a>

## cricket::AllocationSequence::IsFlagSet

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 395 · function

```
bool cricket::AllocationSequence::IsFlagSet(uint32_t flag)
```

AST · строки 395–395

```
395 Возвращает ((flags_ & flag) != 0)
```

<a id="sym-2018628"></a>

## cricket::AllocationSequence::CreateUDPPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 396 · prototype

```
void cricket::AllocationSequence::CreateUDPPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018629"></a>

## cricket::AllocationSequence::CreateTCPPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 397 · prototype

```
void cricket::AllocationSequence::CreateTCPPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018630"></a>

## cricket::AllocationSequence::CreateStunPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 398 · prototype

```
void cricket::AllocationSequence::CreateStunPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018631"></a>

## cricket::AllocationSequence::CreateRelayPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 399 · prototype

```
void cricket::AllocationSequence::CreateRelayPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018632"></a>

## cricket::AllocationSequence::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 401 · prototype

```
void cricket::AllocationSequence::OnReadPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & remote_addr,const int64_t & packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018633"></a>

## cricket::AllocationSequence::OnPortDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/client/basic_port_allocator.h, строка 407 · prototype

```
void cricket::AllocationSequence::OnPortDestroyed(PortInterface * port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018634"></a>

## cricket::RelayPortFactoryInterface::~RelayPortFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/client/relay_port_factory_interface.h, строка 57 · function

```
cricket::RelayPortFactoryInterface::~RelayPortFactoryInterface()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-2018635"></a>

## cricket::RelayPortFactoryInterface::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/client/relay_port_factory_interface.h, строка 61 · prototype

```
std::unique_ptr<Port> cricket::RelayPortFactoryInterface::Create(const CreateRelayPortArgs & args,rtc::AsyncPacketSocket * udp_socket)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018636"></a>

## cricket::RelayPortFactoryInterface::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/client/relay_port_factory_interface.h, строка 65 · prototype

```
std::unique_ptr<Port> cricket::RelayPortFactoryInterface::Create(const CreateRelayPortArgs & args,int min_port,int max_port)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018637"></a>

## cricket::TurnPortFactory::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/client/turn_port_factory.h, строка 27 · prototype

```
std::unique_ptr<Port> cricket::TurnPortFactory::Create(const CreateRelayPortArgs & args,rtc::AsyncPacketSocket * udp_socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018638"></a>

## cricket::TurnPortFactory::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/client/turn_port_factory.h, строка 30 · prototype

```
std::unique_ptr<Port> cricket::TurnPortFactory::Create(const CreateRelayPortArgs & args,int min_port,int max_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018639"></a>

## stunprober::StunProber::Observer::~Observer

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 63 · prototype

```
stunprober::StunProber::Observer::~Observer()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2018640"></a>

## stunprober::StunProber::Observer::OnPrepared

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 64 · prototype

```
void stunprober::StunProber::Observer::OnPrepared(StunProber * prober,StunProber::Status status)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018641"></a>

## stunprober::StunProber::Observer::OnFinished

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 65 · prototype

```
void stunprober::StunProber::Observer::OnFinished(StunProber * prober,StunProber::Status status)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018642"></a>

## stunprober::StunProber::Stats::Stats

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 69 · prototype

```
stunprober::StunProber::Stats::Stats()
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается Stats(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2018643"></a>

## stunprober::StunProber::Stats::~Stats

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 70 · prototype

```
stunprober::StunProber::Stats::~Stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018644"></a>

## stunprober::StunProber::StunProber

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 98 · prototype

```
stunprober::StunProber::StunProber(rtc::PacketSocketFactory * socket_factory,rtc::Thread * thread,std::vector<const rtc::Network * > networks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018645"></a>

## stunprober::StunProber::StunProber

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 103 · prototype

```
stunprober::StunProber::StunProber(const StunProber &)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018646"></a>

## stunprober::StunProber::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 104 · prototype

```
StunProber & stunprober::StunProber::operator =(const StunProber &)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2018647"></a>

## stunprober::StunProber::Start

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 119 · prototype

```
bool stunprober::StunProber::Start(const std::vector<rtc::SocketAddress> & servers,bool shared_socket_mode,int stun_ta_interval_ms,int requests_per_ip,int timeout_ms,AsyncCallback finish_callback)
```

Комментарий исходника

```
Begin performing the probe test against the `servers`. If
`shared_socket_mode` is false, each request will be done with a new socket.
Otherwise, a unique socket will be used for a single round of requests
against all resolved IPs. No single socket will be used against a given IP
more than once.  The interval of requests will be as close to the requested
inter-probe interval `stun_ta_interval_ms` as possible. After sending out
the last scheduled request, the probe will wait `timeout_ms` for request
responses and then call `finish_callback`.  `requests_per_ip` indicates how
many requests should be tried for each resolved IP address. In shared mode,
(the number of sockets to be created) equals to `requests_per_ip`. In
non-shared mode, (the number of sockets) equals to requests_per_ip * (the
number of resolved IP addresses). TODO(guoweis): Remove this once
everything moved to Prepare() and Run().
```

<a id="sym-2018648"></a>

## stunprober::StunProber::Prepare

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 128 · prototype

```
bool stunprober::StunProber::Prepare(const std::vector<rtc::SocketAddress> & servers,bool shared_socket_mode,int stun_ta_interval_ms,int requests_per_ip,int timeout_ms,StunProber::Observer * observer)
```

Комментарий исходника

```
TODO(guoweis): The combination of Prepare() and Run() are equivalent to the
Start() above. Remove Start() once everything is migrated.
```

<a id="sym-2018649"></a>

## stunprober::StunProber::Start

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 136 · prototype

```
bool stunprober::StunProber::Start(StunProber::Observer * observer)
```

Комментарий исходника

```
Start to send out the STUN probes.
```

<a id="sym-2018650"></a>

## stunprober::StunProber::GetStats

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 141 · prototype

```
bool stunprober::StunProber::GetStats(Stats * stats) const
```

Комментарий исходника

```
Method to retrieve the Stats once `finish_callback` is invoked. Returning
false when the result is inconclusive, for example, whether it's behind a
NAT or not.
```

<a id="sym-2018651"></a>

## stunprober::StunProber::estimated_execution_time

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 143 · function

```
int stunprober::StunProber::estimated_execution_time()
```

AST · строки 143–146

```
144 Возвращает static_cast<int>(requests_per_ip_ * all_servers_addrs_.size() * interval_ms_)
```

<a id="sym-2018652"></a>

## stunprober::StunProber::ObserverAdapter::ObserverAdapter

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 157 · prototype

```
stunprober::StunProber::ObserverAdapter::ObserverAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018653"></a>

## stunprober::StunProber::ObserverAdapter::set_callback

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 160 · function

```
void stunprober::StunProber::ObserverAdapter::set_callback(AsyncCallback callback)
```

Выполняет присваивание callback_ из callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–160

```
160 Записывает в callback_ значение callback
```

<a id="sym-2018654"></a>

## stunprober::StunProber::ObserverAdapter::OnPrepared

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 161 · prototype

```
void stunprober::StunProber::ObserverAdapter::OnPrepared(StunProber * stunprober,Status status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018655"></a>

## stunprober::StunProber::ObserverAdapter::OnFinished

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 162 · prototype

```
void stunprober::StunProber::ObserverAdapter::OnFinished(StunProber * stunprober,Status status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018656"></a>

## stunprober::StunProber::ResolveServerName

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 168 · prototype

```
bool stunprober::StunProber::ResolveServerName(const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018657"></a>

## stunprober::StunProber::OnServerResolved

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 169 · prototype

```
void stunprober::StunProber::OnServerResolved(rtc::AsyncResolverInterface * resolver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018658"></a>

## stunprober::StunProber::OnSocketReady

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 171 · prototype

```
void stunprober::StunProber::OnSocketReady(rtc::AsyncPacketSocket * socket,const rtc::SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018659"></a>

## stunprober::StunProber::CreateSockets

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 174 · prototype

```
void stunprober::StunProber::CreateSockets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018660"></a>

## stunprober::StunProber::Done

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 176 · function

```
bool stunprober::StunProber::Done()
```

AST · строки 176–178

```
177 Возвращает num_request_sent_ >= requests_per_ip_ * all_servers_addrs_.size()
```

<a id="sym-2018661"></a>

## stunprober::StunProber::total_socket_required

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 180 · function

```
size_t stunprober::StunProber::total_socket_required()
```

AST · строки 180–183

```
181 Возвращает (shared_socket_mode_ ? 1 : all_servers_addrs_.size()) * requests_per_ip_
```

<a id="sym-2018662"></a>

## stunprober::StunProber::should_send_next_request

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 185 · prototype

```
bool stunprober::StunProber::should_send_next_request(int64_t now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018663"></a>

## stunprober::StunProber::get_wake_up_interval_ms

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 186 · prototype

```
int stunprober::StunProber::get_wake_up_interval_ms()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018664"></a>

## stunprober::StunProber::SendNextRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 188 · prototype

```
bool stunprober::StunProber::SendNextRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018665"></a>

## stunprober::StunProber::MaybeScheduleStunRequests

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 192 · prototype

```
void stunprober::StunProber::MaybeScheduleStunRequests()
```

Комментарий исходника

```
Will be invoked in 1ms intervals and schedule the next request from the
`current_requester_` if the time has passed for another request.
```

<a id="sym-2018666"></a>

## stunprober::StunProber::ReportOnPrepared

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 194 · prototype

```
void stunprober::StunProber::ReportOnPrepared(StunProber::Status status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018667"></a>

## stunprober::StunProber::ReportOnFinished

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 195 · prototype

```
void stunprober::StunProber::ReportOnFinished(StunProber::Status status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018668"></a>

## stunprober::StunProber::CreateRequester

Source/ThirdParty/WebRTC/5414/Include/p2p/stunprober/stun_prober.h, строка 197 · prototype

```
Requester * stunprober::StunProber::CreateRequester()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018669"></a>

## webrtc::AudioRtpReceiver::AudioRtpReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 53 · prototype

```
webrtc::AudioRtpReceiver::AudioRtpReceiver(rtc::Thread * worker_thread,std::string receiver_id,std::vector<std::string> stream_ids,bool is_unified_plan,cricket::VoiceMediaChannel * voice_channel=nullptr)
```

Комментарий исходника

```
The constructor supports optionally passing the voice channel to the
instance at construction time without having to call `SetMediaChannel()`
on the worker thread straight after construction.
However, when using that, the assumption is that right after construction,
a call to either `SetupUnsignaledMediaChannel` or `SetupMediaChannel`
will be made, which will internally start the source on the worker thread.
```

<a id="sym-2018670"></a>

## webrtc::AudioRtpReceiver::AudioRtpReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 59 · prototype

```
webrtc::AudioRtpReceiver::AudioRtpReceiver(rtc::Thread * worker_thread,const std::string & receiver_id,const std::vector<rtc::scoped_refptr<MediaStreamInterface>> & streams,bool is_unified_plan,cricket::VoiceMediaChannel * media_channel=nullptr)
```

Комментарий исходника

```
TODO(https://crbug.com/webrtc/9480): Remove this when streams() is removed.
```

<a id="sym-2018671"></a>

## webrtc::AudioRtpReceiver::~AudioRtpReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 65 · prototype

```
webrtc::AudioRtpReceiver::~AudioRtpReceiver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018672"></a>

## webrtc::AudioRtpReceiver::OnChanged

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 68 · prototype

```
void webrtc::AudioRtpReceiver::OnChanged()
```

Комментарий исходника

```
ObserverInterface implementation
```

<a id="sym-2018673"></a>

## webrtc::AudioRtpReceiver::OnSetVolume

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 71 · prototype

```
void webrtc::AudioRtpReceiver::OnSetVolume(double volume)
```

Комментарий исходника

```
AudioSourceInterface::AudioObserver implementation
```

<a id="sym-2018674"></a>

## webrtc::AudioRtpReceiver::audio_track

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 73 · function

```
rtc::scoped_refptr<AudioTrackInterface> webrtc::AudioRtpReceiver::audio_track() const
```

AST · строки 73–73

```
73 Возвращает track_
```

<a id="sym-2018675"></a>

## webrtc::AudioRtpReceiver::track

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 76 · function

```
rtc::scoped_refptr<MediaStreamTrackInterface> webrtc::AudioRtpReceiver::track() const
```

AST · строки 76–78

```
77 Возвращает track_
```

<a id="sym-2018676"></a>

## webrtc::AudioRtpReceiver::dtls_transport

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 79 · prototype

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::AudioRtpReceiver::dtls_transport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018677"></a>

## webrtc::AudioRtpReceiver::stream_ids

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 80 · prototype

```
std::vector<std::string> webrtc::AudioRtpReceiver::stream_ids() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018678"></a>

## webrtc::AudioRtpReceiver::streams

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 81 · prototype

```
std::vector<rtc::scoped_refptr<MediaStreamInterface>> webrtc::AudioRtpReceiver::streams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018679"></a>

## webrtc::AudioRtpReceiver::media_type

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 84 · function

```
cricket::MediaType webrtc::AudioRtpReceiver::media_type() const
```

AST · строки 84–86

```
85 Возвращает cricket::MEDIA_TYPE_AUDIO
```

<a id="sym-2018680"></a>

## webrtc::AudioRtpReceiver::id

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 88 · function

```
std::string webrtc::AudioRtpReceiver::id() const
```

AST · строки 88–88

```
88 Возвращает id_
```

<a id="sym-2018681"></a>

## webrtc::AudioRtpReceiver::GetParameters

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 90 · prototype

```
RtpParameters webrtc::AudioRtpReceiver::GetParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018682"></a>

## webrtc::AudioRtpReceiver::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 92 · prototype

```
void webrtc::AudioRtpReceiver::SetFrameDecryptor(rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018683"></a>

## webrtc::AudioRtpReceiver::GetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 95 · prototype

```
rtc::scoped_refptr<FrameDecryptorInterface> webrtc::AudioRtpReceiver::GetFrameDecryptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018684"></a>

## webrtc::AudioRtpReceiver::Stop

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 99 · prototype

```
void webrtc::AudioRtpReceiver::Stop()
```

Комментарий исходника

```
RtpReceiverInternal implementation.
```

<a id="sym-2018685"></a>

## webrtc::AudioRtpReceiver::SetupMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 100 · prototype

```
void webrtc::AudioRtpReceiver::SetupMediaChannel(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018686"></a>

## webrtc::AudioRtpReceiver::SetupUnsignaledMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 101 · prototype

```
void webrtc::AudioRtpReceiver::SetupUnsignaledMediaChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018687"></a>

## webrtc::AudioRtpReceiver::ssrc

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 102 · prototype

```
uint32_t webrtc::AudioRtpReceiver::ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018688"></a>

## webrtc::AudioRtpReceiver::NotifyFirstPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 103 · prototype

```
void webrtc::AudioRtpReceiver::NotifyFirstPacketReceived()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018689"></a>

## webrtc::AudioRtpReceiver::set_stream_ids

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 104 · prototype

```
void webrtc::AudioRtpReceiver::set_stream_ids(std::vector<std::string> stream_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018690"></a>

## webrtc::AudioRtpReceiver::set_transport

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 105 · prototype

```
void webrtc::AudioRtpReceiver::set_transport(rtc::scoped_refptr<DtlsTransportInterface> dtls_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018691"></a>

## webrtc::AudioRtpReceiver::SetStreams

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 107 · prototype

```
void webrtc::AudioRtpReceiver::SetStreams(const std::vector<rtc::scoped_refptr<MediaStreamInterface>> & streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018692"></a>

## webrtc::AudioRtpReceiver::SetObserver

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 109 · prototype

```
void webrtc::AudioRtpReceiver::SetObserver(RtpReceiverObserverInterface * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018693"></a>

## webrtc::AudioRtpReceiver::SetJitterBufferMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 111 · prototype

```
void webrtc::AudioRtpReceiver::SetJitterBufferMinimumDelay(absl::optional<double> delay_seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018694"></a>

## webrtc::AudioRtpReceiver::SetMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 114 · prototype

```
void webrtc::AudioRtpReceiver::SetMediaChannel(cricket::MediaChannel * media_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018695"></a>

## webrtc::AudioRtpReceiver::GetSources

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 116 · prototype

```
std::vector<RtpSource> webrtc::AudioRtpReceiver::GetSources() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018696"></a>

## webrtc::AudioRtpReceiver::AttachmentId

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 117 · function

```
int webrtc::AudioRtpReceiver::AttachmentId() const
```

AST · строки 117–117

```
117 Возвращает attachment_id_
```

<a id="sym-2018697"></a>

## webrtc::AudioRtpReceiver::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 118 · prototype

```
void webrtc::AudioRtpReceiver::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<webrtc::FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018698"></a>

## webrtc::AudioRtpReceiver::RestartMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 123 · prototype

```
void webrtc::AudioRtpReceiver::RestartMediaChannel(absl::optional<uint32_t> ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018699"></a>

## webrtc::AudioRtpReceiver::RestartMediaChannel_w

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 125 · prototype

```
void webrtc::AudioRtpReceiver::RestartMediaChannel_w(absl::optional<uint32_t> ssrc,bool track_enabled,MediaSourceInterface::SourceState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018700"></a>

## webrtc::AudioRtpReceiver::Reconfigure

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 129 · prototype

```
void webrtc::AudioRtpReceiver::Reconfigure(bool track_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018701"></a>

## webrtc::AudioRtpReceiver::SetOutputVolume_w

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 130 · prototype

```
void webrtc::AudioRtpReceiver::SetOutputVolume_w(double volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018702"></a>

## webrtc::AudioRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 137 · prototype

```
cricket::VoiceMediaChannel * media_channel_ webrtc::AudioRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018703"></a>

## webrtc::AudioRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 139 · prototype

```
absl::optional<uint32_t> ssrc_ webrtc::AudioRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018704"></a>

## webrtc::AudioRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 143 · prototype

```
double cached_volume_ webrtc::AudioRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018705"></a>

## webrtc::AudioRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 150 · prototype

```
rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor_ webrtc::AudioRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018706"></a>

## webrtc::AudioRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 155 · prototype

```
JitterBufferDelay delay_ webrtc::AudioRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Stores and updates the playout delay. Handles caching cases if
`SetJitterBufferMinimumDelay` is called before start.
```

<a id="sym-2018707"></a>

## webrtc::AudioRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/audio_rtp_receiver.h, строка 157 · prototype

```
rtc::scoped_refptr<FrameTransformerInterface> frame_transformer_ webrtc::AudioRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018708"></a>

## webrtc::AudioTrack::AudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 32 · prototype

```
webrtc::AudioTrack::AudioTrack(absl::string_view label,const rtc::scoped_refptr<AudioSourceInterface> & source)
```

Комментарий исходника

```
Protected ctor to force use of factory method.
```

<a id="sym-2018709"></a>

## webrtc::AudioTrack::AudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 35 · prototype

```
webrtc::AudioTrack::AudioTrack()
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018710"></a>

## webrtc::AudioTrack::AudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 36 · prototype

```
webrtc::AudioTrack::AudioTrack(const AudioTrack &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018711"></a>

## webrtc::AudioTrack::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 37 · prototype

```
AudioTrack & webrtc::AudioTrack::operator =(const AudioTrack &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2018712"></a>

## webrtc::AudioTrack::Create

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 42 · prototype

```
rtc::scoped_refptr<AudioTrack> webrtc::AudioTrack::Create(absl::string_view id,const rtc::scoped_refptr<AudioSourceInterface> & source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018713"></a>

## webrtc::AudioTrack::kind

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 47 · prototype

```
std::string webrtc::AudioTrack::kind() const
```

Комментарий исходника

```
MediaStreamTrack implementation.
```

<a id="sym-2018714"></a>

## webrtc::AudioTrack::GetSource

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 50 · prototype

```
AudioSourceInterface * webrtc::AudioTrack::GetSource() const
```

Комментарий исходника

```
AudioTrackInterface implementation.
```

<a id="sym-2018715"></a>

## webrtc::AudioTrack::AddSink

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 52 · prototype

```
void webrtc::AudioTrack::AddSink(AudioTrackSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018716"></a>

## webrtc::AudioTrack::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 53 · prototype

```
void webrtc::AudioTrack::RemoveSink(AudioTrackSinkInterface * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018717"></a>

## webrtc::AudioTrack::OnChanged

Source/ThirdParty/WebRTC/5414/Include/pc/audio_track.h, строка 57 · prototype

```
void webrtc::AudioTrack::OnChanged()
```

Комментарий исходника

```
ObserverInterface implementation.
```

<a id="sym-2018718"></a>

## cricket::BaseChannel::BaseChannel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 82 · prototype

```
cricket::BaseChannel::BaseChannel(rtc::Thread * worker_thread,rtc::Thread * network_thread,rtc::Thread * signaling_thread,std::unique_ptr<MediaChannel> media_channel,absl::string_view mid,bool srtp_required,webrtc::CryptoOptions crypto_options,rtc::UniqueRandomIdGenerator * ssrc_generator)
```

Комментарий исходника

```
If `srtp_required` is true, the channel will not send or receive any
RTP/RTCP packets without using SRTP (either using SDES or DTLS-SRTP).
The BaseChannel does not own the UniqueRandomIdGenerator so it is the
responsibility of the user to ensure it outlives this object.
TODO(zhihuang:) Create a BaseChannel::Config struct for the parameter lists
which will make it easier to change the constructor.
```

<a id="sym-2018719"></a>

## cricket::BaseChannel::~BaseChannel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 90 · prototype

```
cricket::BaseChannel::~BaseChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018720"></a>

## cricket::BaseChannel::worker_thread

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 92 · function

```
rtc::Thread * cricket::BaseChannel::worker_thread() const
```

AST · строки 92–92

```
92 Возвращает worker_thread_
```

<a id="sym-2018721"></a>

## cricket::BaseChannel::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 93 · function

```
rtc::Thread * cricket::BaseChannel::network_thread() const
```

AST · строки 93–93

```
93 Возвращает network_thread_
```

<a id="sym-2018722"></a>

## cricket::BaseChannel::mid

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 94 · function

```
const std::string & cricket::BaseChannel::mid() const
```

Возвращает результат demuxer_criteria_.mid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–94

```
94 Возвращает demuxer_criteria_.mid()
```

<a id="sym-2018723"></a>

## cricket::BaseChannel::transport_name

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 96 · function

```
absl::string_view cricket::BaseChannel::transport_name() const
```

AST · строки 96–101

```
97 Вызывает RTC_DCHECK_RUN_ON(network_thread())
98 Если (rtp_transport_)
99   Возвращает rtp_transport_->transport_name()
100 Возвращает ""
```

<a id="sym-2018724"></a>

## cricket::BaseChannel::srtp_active

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 104 · function

```
bool cricket::BaseChannel::srtp_active() const
```

AST · строки 104–107

```
105 Вызывает RTC_DCHECK_RUN_ON(network_thread())
106 Возвращает rtp_transport_ && rtp_transport_->IsSrtpActive()
```

<a id="sym-2018725"></a>

## cricket::BaseChannel::SetRtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 113 · prototype

```
bool cricket::BaseChannel::SetRtpTransport(webrtc::RtpTransportInternal * rtp_transport)
```

Комментарий исходника

```
Set an RTP level transport which could be an RtpTransport without
encryption, an SrtpTransport for SDES or a DtlsSrtpTransport for DTLS-SRTP.
This can be called from any thread and it hops to the network thread
internally. It would replace the `SetTransports` and its variants.
```

<a id="sym-2018726"></a>

## cricket::BaseChannel::rtp_transport

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 115 · function

```
webrtc::RtpTransportInternal * cricket::BaseChannel::rtp_transport() const
```

AST · строки 115–118

```
116 Вызывает RTC_DCHECK_RUN_ON(network_thread())
117 Возвращает rtp_transport_
```

<a id="sym-2018727"></a>

## cricket::BaseChannel::SetLocalContent

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 121 · prototype

```
bool cricket::BaseChannel::SetLocalContent(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Комментарий исходника

```
Channel control
```

<a id="sym-2018728"></a>

## cricket::BaseChannel::SetRemoteContent

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 124 · prototype

```
bool cricket::BaseChannel::SetRemoteContent(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018729"></a>

## cricket::BaseChannel::SetPayloadTypeDemuxingEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 135 · prototype

```
bool cricket::BaseChannel::SetPayloadTypeDemuxingEnabled(bool enabled)
```

Комментарий исходника

```
Controls whether this channel will receive packets on the basis of
matching payload type alone. This is needed for legacy endpoints that
don't signal SSRCs or use MID/RID, but doesn't make sense if there is
more than channel of specific media type, As that creates an ambiguity.

This method will also remove any existing streams that were bound to this
channel on the basis of payload type, since one of these streams might
actually belong to a new channel. See: crbug.com/webrtc/11477
```

<a id="sym-2018730"></a>

## cricket::BaseChannel::Enable

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 137 · prototype

```
void cricket::BaseChannel::Enable(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018731"></a>

## cricket::BaseChannel::local_streams

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 139 · function

```
const std::vector<StreamParams> & cricket::BaseChannel::local_streams() const
```

Границы Ctags · строки 139–141

```
140 Возвращает local_streams_
```

<a id="sym-2018732"></a>

## cricket::BaseChannel::remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 142 · function

```
const std::vector<StreamParams> & cricket::BaseChannel::remote_streams() const
```

Границы Ctags · строки 142–144

```
143 Возвращает remote_streams_
```

<a id="sym-2018733"></a>

## cricket::BaseChannel::SetFirstPacketReceivedCallback

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 147 · prototype

```
void cricket::BaseChannel::SetFirstPacketReceivedCallback(std::function<void ()> callback)
```

Комментарий исходника

```
Used for latency measurements.
```

<a id="sym-2018734"></a>

## cricket::BaseChannel::OnTransportReadyToSend

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 150 · prototype

```
void cricket::BaseChannel::OnTransportReadyToSend(bool ready)
```

Комментарий исходника

```
From RtpTransport - public for testing only
```

<a id="sym-2018735"></a>

## cricket::BaseChannel::SetOption

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 153 · prototype

```
int cricket::BaseChannel::SetOption(SocketType type,rtc::Socket::Option o,int val)
```

Комментарий исходника

```
Only public for unit tests.  Otherwise, consider protected.
```

<a id="sym-2018736"></a>

## cricket::BaseChannel::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 156 · prototype

```
void cricket::BaseChannel::OnRtpPacket(const webrtc::RtpPacketReceived & packet)
```

Комментарий исходника

```
RtpPacketSinkInterface overrides.
```

<a id="sym-2018737"></a>

## cricket::BaseChannel::media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 158 · function

```
MediaChannel * cricket::BaseChannel::media_channel() const
```

Возвращает результат media_channel_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает media_channel_.get()
```

<a id="sym-2018738"></a>

## cricket::BaseChannel::video_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 161 · function

```
VideoMediaChannel * cricket::BaseChannel::video_media_channel() const
```

AST · строки 161–164

```
162 Операция — RTC_CHECK(false) << "Attempt to fetch video channel from non-video"
163 Возвращает nullptr
```

<a id="sym-2018739"></a>

## cricket::BaseChannel::voice_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 165 · function

```
VoiceMediaChannel * cricket::BaseChannel::voice_media_channel() const
```

AST · строки 165–168

```
166 Операция — RTC_CHECK(false) << "Attempt to fetch voice channel from non-voice"
167 Возвращает nullptr
```

<a id="sym-2018740"></a>

## cricket::BaseChannel::set_local_content_direction

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 171 · function

```
void cricket::BaseChannel::set_local_content_direction(webrtc::RtpTransceiverDirection direction)
```

Выполняет присваивание local_content_direction_ из direction. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 171–174

```
173 Записывает в local_content_direction_ значение direction
```

<a id="sym-2018741"></a>

## cricket::BaseChannel::local_content_direction

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 176 · function

```
webrtc::RtpTransceiverDirection cricket::BaseChannel::local_content_direction() const
```

Границы Ctags · строки 176–179

```
178 Возвращает local_content_direction_
```

<a id="sym-2018742"></a>

## cricket::BaseChannel::set_remote_content_direction

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 181 · function

```
void cricket::BaseChannel::set_remote_content_direction(webrtc::RtpTransceiverDirection direction)
```

Выполняет присваивание remote_content_direction_ из direction. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 181–184

```
183 Записывает в remote_content_direction_ значение direction
```

<a id="sym-2018743"></a>

## cricket::BaseChannel::remote_content_direction

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 186 · function

```
webrtc::RtpTransceiverDirection cricket::BaseChannel::remote_content_direction() const
```

Границы Ctags · строки 186–189

```
188 Возвращает remote_content_direction_
```

<a id="sym-2018744"></a>

## cricket::BaseChannel::extensions_filter

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 191 · function

```
webrtc::RtpExtension::Filter cricket::BaseChannel::extensions_filter() const
```

AST · строки 191–193

```
192 Возвращает extensions_filter_
```

<a id="sym-2018745"></a>

## cricket::BaseChannel::network_initialized

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 195 · function

```
bool cricket::BaseChannel::network_initialized()
```

Возвращает результат media_channel_->HasNetworkInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 195–197

```
196 Возвращает media_channel_->HasNetworkInterface()
```

<a id="sym-2018746"></a>

## cricket::BaseChannel::enabled

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 199 · function

```
bool cricket::BaseChannel::enabled() const
```

Границы Ctags · строки 199–199

```
199 Возвращает enabled_
```

<a id="sym-2018747"></a>

## cricket::BaseChannel::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 200 · function

```
rtc::Thread * cricket::BaseChannel::signaling_thread() const
```

AST · строки 200–200

```
200 Возвращает signaling_thread_
```

<a id="sym-2018748"></a>

## cricket::BaseChannel::IsReadyToSendMedia_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 211 · prototype

```
bool cricket::BaseChannel::IsReadyToSendMedia_w() const
```

Комментарий исходника

```
Call to verify that:
* The required content description directions have been set.
* The channel is enabled.
* The SRTP filter is active if it's needed.
* The transport has been writable before, meaning it should be at least
possible to succeed in sending a packet.

When any of these properties change, UpdateMediaSendRecvState_w should be
called.
```

<a id="sym-2018749"></a>

## cricket::BaseChannel::SendPacket

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 214 · prototype

```
bool cricket::BaseChannel::SendPacket(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options)
```

Комментарий исходника

```
NetworkInterface implementation, called by MediaEngine
```

<a id="sym-2018750"></a>

## cricket::BaseChannel::SendRtcp

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 216 · prototype

```
bool cricket::BaseChannel::SendRtcp(rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018751"></a>

## cricket::BaseChannel::OnWritableState

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 220 · prototype

```
void cricket::BaseChannel::OnWritableState(bool writable)
```

Комментарий исходника

```
From RtpTransportInternal
```

<a id="sym-2018752"></a>

## cricket::BaseChannel::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 222 · prototype

```
void cricket::BaseChannel::OnNetworkRouteChanged(absl::optional<rtc::NetworkRoute> network_route)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018753"></a>

## cricket::BaseChannel::SendPacket

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 224 · prototype

```
bool cricket::BaseChannel::SendPacket(bool rtcp,rtc::CopyOnWriteBuffer * packet,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018754"></a>

## cricket::BaseChannel::EnableMedia_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 228 · prototype

```
void cricket::BaseChannel::EnableMedia_w()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018755"></a>

## cricket::BaseChannel::DisableMedia_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 229 · prototype

```
void cricket::BaseChannel::DisableMedia_w()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018756"></a>

## cricket::BaseChannel::UpdateWritableState_n

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 234 · prototype

```
void cricket::BaseChannel::UpdateWritableState_n()
```

Комментарий исходника

```
Performs actions if the RTP/RTCP writable state changed. This should
be called whenever a channel's writable state changes or when RTCP muxing
becomes active/inactive.
```

<a id="sym-2018757"></a>

## cricket::BaseChannel::ChannelWritable_n

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 235 · prototype

```
void cricket::BaseChannel::ChannelWritable_n()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018758"></a>

## cricket::BaseChannel::ChannelNotWritable_n

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 236 · prototype

```
void cricket::BaseChannel::ChannelNotWritable_n()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018759"></a>

## cricket::BaseChannel::SetPayloadTypeDemuxingEnabled_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 238 · prototype

```
bool cricket::BaseChannel::SetPayloadTypeDemuxingEnabled_w(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018760"></a>

## cricket::BaseChannel::UpdateMediaSendRecvState_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 244 · prototype

```
void cricket::BaseChannel::UpdateMediaSendRecvState_w()
```

Комментарий исходника

```
Should be called whenever the conditions for
IsReadyToReceiveMedia/IsReadyToSendMedia are satisfied (or unsatisfied).
Updates the send/recv state of the media channel.
```

<a id="sym-2018761"></a>

## cricket::BaseChannel::UpdateLocalStreams_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 246 · prototype

```
bool cricket::BaseChannel::UpdateLocalStreams_w(const std::vector<StreamParams> & streams,webrtc::SdpType type,std::string & error_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018762"></a>

## cricket::BaseChannel::UpdateRemoteStreams_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 250 · prototype

```
bool cricket::BaseChannel::UpdateRemoteStreams_w(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018763"></a>

## cricket::BaseChannel::SetLocalContent_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 254 · prototype

```
bool cricket::BaseChannel::SetLocalContent_w(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018764"></a>

## cricket::BaseChannel::SetRemoteContent_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 258 · prototype

```
bool cricket::BaseChannel::SetRemoteContent_w(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018765"></a>

## cricket::BaseChannel::GetDeduplicatedRtpHeaderExtensions

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 266 · prototype

```
RtpHeaderExtensions cricket::BaseChannel::GetDeduplicatedRtpHeaderExtensions(const RtpHeaderExtensions & extensions)
```

Комментарий исходника

```
Returns a list of RTP header extensions where any extension URI is unique.
Encrypted extensions will be either preferred or discarded, depending on
the current crypto_options_.
```

<a id="sym-2018766"></a>

## cricket::BaseChannel::MaybeAddHandledPayloadType

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 273 · prototype

```
bool cricket::BaseChannel::MaybeAddHandledPayloadType(int payload_type)
```

Комментарий исходника

```
Add `payload_type` to `demuxer_criteria_` if payload type demuxing is
enabled.
Returns true if the demuxer payload type changed and a re-registration
is needed.
```

<a id="sym-2018767"></a>

## cricket::BaseChannel::ClearHandledPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 277 · prototype

```
bool cricket::BaseChannel::ClearHandledPayloadTypes()
```

Комментарий исходника

```
Returns true if the demuxer payload type criteria was non-empty before
clearing.
```

<a id="sym-2018768"></a>

## cricket::BaseChannel::MaybeUpdateDemuxerAndRtpExtensions_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 287 · prototype

```
bool cricket::BaseChannel::MaybeUpdateDemuxerAndRtpExtensions_w(bool update_demuxer,absl::optional<RtpHeaderExtensions> extensions,std::string & error_desc)
```

Комментарий исходника

```
Hops to the network thread to update the transport if an update is
requested. If `update_demuxer` is false and `extensions` is not set, the
function simply returns. If either of these is set, the function updates
the transport with either or both of the demuxer criteria and the supplied
rtp header extensions.
Returns `true` if either an update wasn't needed or one was successfully
applied. If the return value is `false`, then updating the demuxer criteria
failed, which needs to be treated as an error.
```

<a id="sym-2018769"></a>

## cricket::BaseChannel::RegisterRtpDemuxerSink_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 292 · prototype

```
bool cricket::BaseChannel::RegisterRtpDemuxerSink_w()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018770"></a>

## cricket::BaseChannel::ToString

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 295 · prototype

```
std::string cricket::BaseChannel::ToString() const
```

Комментарий исходника

```
Return description of media channel to facilitate logging
```

<a id="sym-2018771"></a>

## cricket::BaseChannel::ConnectToRtpTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 298 · prototype

```
bool cricket::BaseChannel::ConnectToRtpTransport_n()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018772"></a>

## cricket::BaseChannel::DisconnectFromRtpTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 299 · prototype

```
void cricket::BaseChannel::DisconnectFromRtpTransport_n()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018773"></a>

## cricket::BaseChannel::SignalSentPacket_n

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 300 · prototype

```
void cricket::BaseChannel::SignalSentPacket_n(const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018774"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 308 · prototype

```
std::function<void ()> on_first_packet_received_ cricket::BaseChannel::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018775"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 311 · prototype

```
webrtc::RtpTransportInternal * rtp_transport_ cricket::BaseChannel::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018776"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 314 · prototype

```
std::vector<std::pair<rtc::Socket::Option,int>> socket_options_ cricket::BaseChannel::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018777"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 316 · prototype

```
std::vector<std::pair<rtc::Socket::Option,int>> rtcp_socket_options_ cricket::BaseChannel::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018778"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 317 · prototype

```
bool writable_ cricket::BaseChannel::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018779"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 318 · prototype

```
bool was_ever_writable_n_ cricket::BaseChannel::RTC_GUARDED_BY(network_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018780"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 319 · prototype

```
bool was_ever_writable_ cricket::BaseChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018781"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 332 · prototype

```
bool enabled_ cricket::BaseChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Currently the `enabled_` flag is accessed from the signaling thread as
well, but it can be changed only when signaling thread does a synchronous
call to the worker thread, so it should be safe.
```

<a id="sym-2018782"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 333 · prototype

```
bool enabled_s_ cricket::BaseChannel::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018783"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 334 · prototype

```
bool payload_type_demuxing_enabled_ cricket::BaseChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018784"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 335 · prototype

```
std::vector<StreamParams> local_streams_ cricket::BaseChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018785"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 336 · prototype

```
std::vector<StreamParams> remote_streams_ cricket::BaseChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018786"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 337 · prototype

```
webrtc::RtpTransceiverDirection local_content_direction_ cricket::BaseChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018787"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 339 · prototype

```
webrtc::RtpTransceiverDirection remote_content_direction_ cricket::BaseChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018788"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 343 · prototype

```
webrtc::flat_set<uint8_t> payload_types_ cricket::BaseChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Cached list of payload types, used if payload type demuxing is re-enabled.
```

<a id="sym-2018789"></a>

## cricket::BaseChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 345 · prototype

```
RtpHeaderExtensions rtp_header_extensions_ cricket::BaseChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
A stored copy of the rtp header extensions as applied to the transport.
```

<a id="sym-2018790"></a>

## cricket::VoiceChannel::VoiceChannel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 360 · prototype

```
cricket::VoiceChannel::VoiceChannel(rtc::Thread * worker_thread,rtc::Thread * network_thread,rtc::Thread * signaling_thread,std::unique_ptr<VoiceMediaChannel> channel,absl::string_view mid,bool srtp_required,webrtc::CryptoOptions crypto_options,rtc::UniqueRandomIdGenerator * ssrc_generator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018791"></a>

## cricket::VoiceChannel::~VoiceChannel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 368 · prototype

```
cricket::VoiceChannel::~VoiceChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018792"></a>

## cricket::VoiceChannel::media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 371 · function

```
VoiceMediaChannel * cricket::VoiceChannel::media_channel() const
```

AST · строки 371–373

```
372 Возвращает static_cast<VoiceMediaChannel*>(BaseChannel::media_channel())
```

<a id="sym-2018793"></a>

## cricket::VoiceChannel::voice_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 375 · function

```
VoiceMediaChannel * cricket::VoiceChannel::voice_media_channel() const
```

AST · строки 375–377

```
376 Возвращает static_cast<VoiceMediaChannel*>(media_channel())
```

<a id="sym-2018794"></a>

## cricket::VoiceChannel::media_type

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 379 · function

```
cricket::MediaType cricket::VoiceChannel::media_type() const
```

AST · строки 379–381

```
380 Возвращает cricket::MEDIA_TYPE_AUDIO
```

<a id="sym-2018795"></a>

## cricket::VoiceChannel::UpdateMediaSendRecvState_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 385 · prototype

```
void cricket::VoiceChannel::UpdateMediaSendRecvState_w()
```

Комментарий исходника

```
overrides from BaseChannel
```

<a id="sym-2018796"></a>

## cricket::VoiceChannel::SetLocalContent_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 386 · prototype

```
bool cricket::VoiceChannel::SetLocalContent_w(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018797"></a>

## cricket::VoiceChannel::SetRemoteContent_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 390 · prototype

```
bool cricket::VoiceChannel::SetRemoteContent_w(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018798"></a>

## cricket::VoiceChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 397 · prototype

```
AudioSendParameters last_send_params_ cricket::VoiceChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Last AudioSendParameters sent down to the media_channel() via
SetSendParameters.
```

<a id="sym-2018799"></a>

## cricket::VoiceChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 400 · prototype

```
AudioRecvParameters last_recv_params_ cricket::VoiceChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Last AudioRecvParameters sent down to the media_channel() via
SetRecvParameters.
```

<a id="sym-2018800"></a>

## cricket::VideoChannel::VideoChannel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 406 · prototype

```
cricket::VideoChannel::VideoChannel(rtc::Thread * worker_thread,rtc::Thread * network_thread,rtc::Thread * signaling_thread,std::unique_ptr<VideoMediaChannel> media_channel,absl::string_view mid,bool srtp_required,webrtc::CryptoOptions crypto_options,rtc::UniqueRandomIdGenerator * ssrc_generator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018801"></a>

## cricket::VideoChannel::~VideoChannel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 414 · prototype

```
cricket::VideoChannel::~VideoChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018802"></a>

## cricket::VideoChannel::media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 417 · function

```
VideoMediaChannel * cricket::VideoChannel::media_channel() const
```

AST · строки 417–419

```
418 Возвращает static_cast<VideoMediaChannel*>(BaseChannel::media_channel())
```

<a id="sym-2018803"></a>

## cricket::VideoChannel::video_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 421 · function

```
VideoMediaChannel * cricket::VideoChannel::video_media_channel() const
```

AST · строки 421–423

```
422 Возвращает static_cast<cricket::VideoMediaChannel*>(media_channel())
```

<a id="sym-2018804"></a>

## cricket::VideoChannel::media_type

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 425 · function

```
cricket::MediaType cricket::VideoChannel::media_type() const
```

AST · строки 425–427

```
426 Возвращает cricket::MEDIA_TYPE_VIDEO
```

<a id="sym-2018805"></a>

## cricket::VideoChannel::UpdateMediaSendRecvState_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 431 · prototype

```
void cricket::VideoChannel::UpdateMediaSendRecvState_w()
```

Комментарий исходника

```
overrides from BaseChannel
```

<a id="sym-2018806"></a>

## cricket::VideoChannel::SetLocalContent_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 432 · prototype

```
bool cricket::VideoChannel::SetLocalContent_w(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018807"></a>

## cricket::VideoChannel::SetRemoteContent_w

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 436 · prototype

```
bool cricket::VideoChannel::SetRemoteContent_w(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018808"></a>

## cricket::VideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 443 · prototype

```
VideoSendParameters last_send_params_ cricket::VideoChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Last VideoSendParameters sent down to the media_channel() via
SetSendParameters.
```

<a id="sym-2018809"></a>

## cricket::VideoChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/channel.h, строка 446 · prototype

```
VideoRecvParameters last_recv_params_ cricket::VideoChannel::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Last VideoRecvParameters sent down to the media_channel() via
SetRecvParameters.
```

<a id="sym-2018810"></a>

## cricket::ChannelInterface::~ChannelInterface

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 47 · prototype

```
cricket::ChannelInterface::~ChannelInterface()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2018811"></a>

## cricket::ChannelInterface::media_type

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 48 · prototype

```
cricket::MediaType cricket::ChannelInterface::media_type() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018812"></a>

## cricket::ChannelInterface::media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 50 · prototype

```
MediaChannel * cricket::ChannelInterface::media_channel() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018813"></a>

## cricket::ChannelInterface::video_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 53 · prototype

```
VideoMediaChannel * cricket::ChannelInterface::video_media_channel() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018814"></a>

## cricket::ChannelInterface::voice_media_channel

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 54 · prototype

```
VoiceMediaChannel * cricket::ChannelInterface::voice_media_channel() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018815"></a>

## cricket::ChannelInterface::transport_name

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 60 · prototype

```
absl::string_view cricket::ChannelInterface::transport_name() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018816"></a>

## cricket::ChannelInterface::mid

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 63 · prototype

```
const std::string & cricket::ChannelInterface::mid() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018817"></a>

## cricket::ChannelInterface::Enable

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 66 · prototype

```
void cricket::ChannelInterface::Enable(bool enable)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018818"></a>

## cricket::ChannelInterface::SetFirstPacketReceivedCallback

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 69 · prototype

```
void cricket::ChannelInterface::SetFirstPacketReceivedCallback(std::function<void ()> callback)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018819"></a>

## cricket::ChannelInterface::SetLocalContent

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 73 · prototype

```
bool cricket::ChannelInterface::SetLocalContent(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018820"></a>

## cricket::ChannelInterface::SetRemoteContent

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 76 · prototype

```
bool cricket::ChannelInterface::SetRemoteContent(const MediaContentDescription * content,webrtc::SdpType type,std::string & error_desc)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018821"></a>

## cricket::ChannelInterface::SetPayloadTypeDemuxingEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 79 · prototype

```
bool cricket::ChannelInterface::SetPayloadTypeDemuxingEnabled(bool enabled)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018822"></a>

## cricket::ChannelInterface::local_streams

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 82 · prototype

```
const std::vector<StreamParams> & cricket::ChannelInterface::local_streams() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018823"></a>

## cricket::ChannelInterface::remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 83 · prototype

```
const std::vector<StreamParams> & cricket::ChannelInterface::remote_streams() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018824"></a>

## cricket::ChannelInterface::SetRtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/channel_interface.h, строка 90 · prototype

```
bool cricket::ChannelInterface::SetRtpTransport(webrtc::RtpTransportInternal * rtp_transport)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018825"></a>

## webrtc::ConnectionContext::Create

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 56 · prototype

```
rtc::scoped_refptr<ConnectionContext> webrtc::ConnectionContext::Create(PeerConnectionFactoryDependencies * dependencies)
```

Комментарий исходника

```
Creates a ConnectionContext. May return null if initialization fails.
The Dependencies class allows simple management of all new dependencies
being added to the ConnectionContext.
```

<a id="sym-2018826"></a>

## webrtc::ConnectionContext::ConnectionContext

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 60 · prototype

```
webrtc::ConnectionContext::ConnectionContext(const ConnectionContext &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018827"></a>

## webrtc::ConnectionContext::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 61 · prototype

```
ConnectionContext & webrtc::ConnectionContext::operator =(const ConnectionContext &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2018828"></a>

## webrtc::ConnectionContext::sctp_transport_factory

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 64 · function

```
SctpTransportFactoryInterface * webrtc::ConnectionContext::sctp_transport_factory() const
```

Возвращает результат sctp_factory_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает sctp_factory_.get()
```

<a id="sym-2018829"></a>

## webrtc::ConnectionContext::media_engine

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 68 · function

```
cricket::MediaEngineInterface * webrtc::ConnectionContext::media_engine() const
```

Возвращает результат media_engine_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает media_engine_.get()
```

<a id="sym-2018830"></a>

## webrtc::ConnectionContext::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 72 · function

```
rtc::Thread * webrtc::ConnectionContext::signaling_thread()
```

AST · строки 72–72

```
72 Возвращает signaling_thread_
```

<a id="sym-2018831"></a>

## webrtc::ConnectionContext::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 73 · function

```
const rtc::Thread * webrtc::ConnectionContext::signaling_thread() const
```

AST · строки 73–73

```
73 Возвращает signaling_thread_
```

<a id="sym-2018832"></a>

## webrtc::ConnectionContext::worker_thread

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 74 · function

```
rtc::Thread * webrtc::ConnectionContext::worker_thread()
```

Возвращает результат worker_thread_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает worker_thread_.get()
```

<a id="sym-2018833"></a>

## webrtc::ConnectionContext::worker_thread

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 75 · function

```
const rtc::Thread * webrtc::ConnectionContext::worker_thread() const
```

Возвращает результат worker_thread_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает worker_thread_.get()
```

<a id="sym-2018834"></a>

## webrtc::ConnectionContext::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 76 · function

```
rtc::Thread * webrtc::ConnectionContext::network_thread()
```

AST · строки 76–76

```
76 Возвращает network_thread_
```

<a id="sym-2018835"></a>

## webrtc::ConnectionContext::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 77 · function

```
const rtc::Thread * webrtc::ConnectionContext::network_thread() const
```

AST · строки 77–77

```
77 Возвращает network_thread_
```

<a id="sym-2018836"></a>

## webrtc::ConnectionContext::field_trials

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 83 · function

```
const FieldTrialsView & webrtc::ConnectionContext::field_trials() const
```

Границы Ctags · строки 83–83

```
83 Возвращает *trials_.get()
```

<a id="sym-2018837"></a>

## webrtc::ConnectionContext::default_network_manager

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 86 · function

```
rtc::NetworkManager * webrtc::ConnectionContext::default_network_manager()
```

AST · строки 86–89

```
87 Вызывает RTC_DCHECK_RUN_ON(signaling_thread_)
88 Возвращает default_network_manager_.get()
```

<a id="sym-2018838"></a>

## webrtc::ConnectionContext::default_socket_factory

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 90 · function

```
rtc::PacketSocketFactory * webrtc::ConnectionContext::default_socket_factory()
```

AST · строки 90–93

```
91 Вызывает RTC_DCHECK_RUN_ON(signaling_thread_)
92 Возвращает default_socket_factory_.get()
```

<a id="sym-2018839"></a>

## webrtc::ConnectionContext::call_factory

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 94 · function

```
CallFactoryInterface * webrtc::ConnectionContext::call_factory()
```

AST · строки 94–97

```
95 Вызывает RTC_DCHECK_RUN_ON(worker_thread())
96 Возвращает call_factory_.get()
```

<a id="sym-2018840"></a>

## webrtc::ConnectionContext::ssrc_generator

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 98 · function

```
rtc::UniqueRandomIdGenerator * webrtc::ConnectionContext::ssrc_generator()
```

Применяет унарный оператор & к ssrc_generator_ и возвращает результат.

AST · строки 98–98

```
98 Возвращает &ssrc_generator_
```

<a id="sym-2018841"></a>

## webrtc::ConnectionContext::use_rtx

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 103 · function

```
bool webrtc::ConnectionContext::use_rtx()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-2018842"></a>

## webrtc::ConnectionContext::ConnectionContext

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 106 · prototype

```
webrtc::ConnectionContext::ConnectionContext(PeerConnectionFactoryDependencies * dependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018843"></a>

## webrtc::ConnectionContext::~ConnectionContext

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 109 · prototype

```
webrtc::ConnectionContext::~ConnectionContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018844"></a>

## webrtc::ConnectionContext::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 117 · prototype

```
std::unique_ptr<rtc::Thread> owned_network_thread_ webrtc::ConnectionContext::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018845"></a>

## webrtc::ConnectionContext::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 133 · prototype

```
std::unique_ptr<rtc::NetworkMonitorFactory> const network_monitor_factory_ webrtc::ConnectionContext::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018846"></a>

## webrtc::ConnectionContext::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 135 · prototype

```
std::unique_ptr<rtc::NetworkManager> default_network_manager_ webrtc::ConnectionContext::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018847"></a>

## webrtc::ConnectionContext::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 137 · prototype

```
std::unique_ptr<webrtc::CallFactoryInterface> const call_factory_ webrtc::ConnectionContext::RTC_GUARDED_BY(worker_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018848"></a>

## webrtc::ConnectionContext::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/connection_context.h, строка 140 · prototype

```
std::unique_ptr<rtc::PacketSocketFactory> default_socket_factory_ webrtc::ConnectionContext::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018849"></a>

## webrtc::DataChannelController::DataChannelController

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 40 · function

```
webrtc::DataChannelController::DataChannelController(PeerConnectionInternal * pc)
```

AST · строки 40–40

```
40 Инициализирует — : pc_(pc)
40 Пустое тело функции.
```

<a id="sym-2018850"></a>

## webrtc::DataChannelController::~DataChannelController

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 41 · prototype

```
webrtc::DataChannelController::~DataChannelController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018851"></a>

## webrtc::DataChannelController::DataChannelController

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 44 · prototype

```
webrtc::DataChannelController::DataChannelController(DataChannelController &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018852"></a>

## webrtc::DataChannelController::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 45 · prototype

```
DataChannelController & webrtc::DataChannelController::operator =(const DataChannelController & other)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2018853"></a>

## webrtc::DataChannelController::DataChannelController

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 46 · prototype

```
webrtc::DataChannelController::DataChannelController(DataChannelController &&)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018854"></a>

## webrtc::DataChannelController::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 47 · prototype

```
DataChannelController & webrtc::DataChannelController::operator =(DataChannelController && other)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2018855"></a>

## webrtc::DataChannelController::SendData

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 51 · prototype

```
bool webrtc::DataChannelController::SendData(int sid,const SendDataParams & params,const rtc::CopyOnWriteBuffer & payload,cricket::SendDataResult * result)
```

Комментарий исходника

```
Implements
SctpDataChannelProviderInterface.
```

<a id="sym-2018856"></a>

## webrtc::DataChannelController::ConnectDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 55 · prototype

```
bool webrtc::DataChannelController::ConnectDataChannel(SctpDataChannel * webrtc_data_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018857"></a>

## webrtc::DataChannelController::DisconnectDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 56 · prototype

```
void webrtc::DataChannelController::DisconnectDataChannel(SctpDataChannel * webrtc_data_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018858"></a>

## webrtc::DataChannelController::AddSctpDataStream

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 57 · prototype

```
void webrtc::DataChannelController::AddSctpDataStream(int sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018859"></a>

## webrtc::DataChannelController::RemoveSctpDataStream

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 58 · prototype

```
void webrtc::DataChannelController::RemoveSctpDataStream(int sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018860"></a>

## webrtc::DataChannelController::ReadyToSendData

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 59 · prototype

```
bool webrtc::DataChannelController::ReadyToSendData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018861"></a>

## webrtc::DataChannelController::OnDataReceived

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 62 · prototype

```
void webrtc::DataChannelController::OnDataReceived(int channel_id,DataMessageType type,const rtc::CopyOnWriteBuffer & buffer)
```

Комментарий исходника

```
Implements DataChannelSink.
```

<a id="sym-2018862"></a>

## webrtc::DataChannelController::OnChannelClosing

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 65 · prototype

```
void webrtc::DataChannelController::OnChannelClosing(int channel_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018863"></a>

## webrtc::DataChannelController::OnChannelClosed

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 66 · prototype

```
void webrtc::DataChannelController::OnChannelClosed(int channel_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018864"></a>

## webrtc::DataChannelController::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 67 · prototype

```
void webrtc::DataChannelController::OnReadyToSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018865"></a>

## webrtc::DataChannelController::OnTransportClosed

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 68 · prototype

```
void webrtc::DataChannelController::OnTransportClosed(RTCError error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018866"></a>

## webrtc::DataChannelController::SetupDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 71 · prototype

```
void webrtc::DataChannelController::SetupDataChannelTransport_n()
```

Комментарий исходника

```
Called from PeerConnection::SetupDataChannelTransport_n
```

<a id="sym-2018867"></a>

## webrtc::DataChannelController::TeardownDataChannelTransport_n

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 73 · prototype

```
void webrtc::DataChannelController::TeardownDataChannelTransport_n()
```

Комментарий исходника

```
Called from PeerConnection::TeardownDataChannelTransport_n
```

<a id="sym-2018868"></a>

## webrtc::DataChannelController::OnTransportChanged

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 77 · prototype

```
void webrtc::DataChannelController::OnTransportChanged(DataChannelTransportInterface * data_channel_transport)
```

Комментарий исходника

```
Called from PeerConnection::OnTransportChanged
to make required changes to datachannels' transports.
```

<a id="sym-2018869"></a>

## webrtc::DataChannelController::GetDataChannelStats

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 81 · prototype

```
std::vector<DataChannelStats> webrtc::DataChannelController::GetDataChannelStats() const
```

Комментарий исходника

```
Called from PeerConnection::GetDataChannelStats on the signaling thread.
```

<a id="sym-2018870"></a>

## webrtc::DataChannelController::InternalCreateDataChannelWithProxy

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 85 · prototype

```
rtc::scoped_refptr<DataChannelInterface> webrtc::DataChannelController::InternalCreateDataChannelWithProxy(const std::string & label,const InternalDataChannelInit * config)
```

Комментарий исходника

```
Creates channel and adds it to the collection of DataChannels that will
be offered in a SessionDescription, and wraps it in a proxy object.
```

<a id="sym-2018871"></a>

## webrtc::DataChannelController::AllocateSctpSids

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 89 · prototype

```
void webrtc::DataChannelController::AllocateSctpSids(rtc::SSLRole role)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018872"></a>

## webrtc::DataChannelController::HasDataChannels

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 92 · prototype

```
bool webrtc::DataChannelController::HasDataChannels() const
```

Комментарий исходника

```
Checks if any data channel has been added.
```

<a id="sym-2018873"></a>

## webrtc::DataChannelController::HasSctpDataChannels

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 93 · function

```
bool webrtc::DataChannelController::HasSctpDataChannels() const
```

AST · строки 93–96

```
94 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
95 Возвращает !sctp_data_channels_.empty()
```

<a id="sym-2018874"></a>

## webrtc::DataChannelController::data_channel_transport

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 99 · prototype

```
DataChannelTransportInterface * webrtc::DataChannelController::data_channel_transport() const
```

Комментарий исходника

```
Accessors
```

<a id="sym-2018875"></a>

## webrtc::DataChannelController::set_data_channel_transport

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 100 · prototype

```
void webrtc::DataChannelController::set_data_channel_transport(DataChannelTransportInterface * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018876"></a>

## webrtc::DataChannelController::SignalSctpDataChannelCreated

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 102 · function

```
sigslot::signal1<SctpDataChannel * > & webrtc::DataChannelController::SignalSctpDataChannelCreated()
```

Границы Ctags · строки 102–105

```
103 Вызывает RTC_DCHECK_RUN_ON(signaling_thread())
104 Возвращает SignalSctpDataChannelCreated_
```

<a id="sym-2018877"></a>

## webrtc::DataChannelController::OnTransportChannelClosed

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 107 · prototype

```
void webrtc::DataChannelController::OnTransportChannelClosed(RTCError error)
```

Комментарий исходника

```
Called when the transport for the data channels is closed or destroyed.
```

<a id="sym-2018878"></a>

## webrtc::DataChannelController::OnSctpDataChannelClosed

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 109 · prototype

```
void webrtc::DataChannelController::OnSctpDataChannelClosed(SctpDataChannel * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018879"></a>

## webrtc::DataChannelController::InternalCreateSctpDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 112 · prototype

```
rtc::scoped_refptr<SctpDataChannel> webrtc::DataChannelController::InternalCreateSctpDataChannel(const std::string & label,const InternalDataChannelInit * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018880"></a>

## webrtc::DataChannelController::HandleOpenMessage_s

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 119 · prototype

```
bool webrtc::DataChannelController::HandleOpenMessage_s(const cricket::ReceiveDataParams & params,const rtc::CopyOnWriteBuffer & buffer)
```

Комментарий исходника

```
Parses and handles open messages.  Returns true if the message is an open
message, false otherwise.
```

<a id="sym-2018881"></a>

## webrtc::DataChannelController::OnDataChannelOpenMessage

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 123 · prototype

```
void webrtc::DataChannelController::OnDataChannelOpenMessage(const std::string & label,const InternalDataChannelInit & config)
```

Комментарий исходника

```
Called when a valid data channel OPEN message is received.
```

<a id="sym-2018882"></a>

## webrtc::DataChannelController::DataChannelSendData

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 128 · prototype

```
bool webrtc::DataChannelController::DataChannelSendData(int sid,const SendDataParams & params,const rtc::CopyOnWriteBuffer & payload,cricket::SendDataResult * result)
```

Комментарий исходника

```
Called from SendData when data_channel_transport() is true.
```

<a id="sym-2018883"></a>

## webrtc::DataChannelController::NotifyDataChannelsOfTransportCreated

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 135 · prototype

```
void webrtc::DataChannelController::NotifyDataChannelsOfTransportCreated()
```

Комментарий исходника

```
Called when all data channels need to be notified of a transport channel
(calls OnTransportChannelCreated on the signaling thread).
```

<a id="sym-2018884"></a>

## webrtc::DataChannelController::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 137 · prototype

```
rtc::Thread * webrtc::DataChannelController::network_thread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018885"></a>

## webrtc::DataChannelController::signaling_thread

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 138 · prototype

```
rtc::Thread * webrtc::DataChannelController::signaling_thread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018886"></a>

## webrtc::DataChannelController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 149 · prototype

```
bool data_channel_transport_ready_to_send_ webrtc::DataChannelController::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018887"></a>

## webrtc::DataChannelController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 153 · prototype

```
std::vector<rtc::scoped_refptr<SctpDataChannel>> sctp_data_channels_ webrtc::DataChannelController::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018888"></a>

## webrtc::DataChannelController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 155 · prototype

```
std::vector<rtc::scoped_refptr<SctpDataChannel>> sctp_data_channels_to_free_ webrtc::DataChannelController::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018889"></a>

## webrtc::DataChannelController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 162 · prototype

```
sigslot::signal1<bool> SignalDataChannelTransportWritable_s webrtc::DataChannelController::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018890"></a>

## webrtc::DataChannelController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 166 · prototype

```
sigslot::signal2<const cricket::ReceiveDataParams &,const rtc::CopyOnWriteBuffer &> SignalDataChannelTransportReceivedData_s webrtc::DataChannelController::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018891"></a>

## webrtc::DataChannelController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 168 · prototype

```
sigslot::signal1<int> SignalDataChannelTransportChannelClosing_s webrtc::DataChannelController::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018892"></a>

## webrtc::DataChannelController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 170 · prototype

```
sigslot::signal1<int> SignalDataChannelTransportChannelClosed_s webrtc::DataChannelController::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018893"></a>

## webrtc::DataChannelController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_controller.h, строка 173 · prototype

```
sigslot::signal1<SctpDataChannel * > SignalSctpDataChannelCreated_ webrtc::DataChannelController::RTC_GUARDED_BY(signaling_thread ())
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018894"></a>

## webrtc::PacketQueue::byte_count

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_utils.h, строка 30 · function

```
size_t webrtc::PacketQueue::byte_count() const
```

AST · строки 30–30

```
30 Возвращает byte_count_
```

<a id="sym-2018895"></a>

## webrtc::PacketQueue::Empty

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_utils.h, строка 32 · prototype

```
bool webrtc::PacketQueue::Empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018896"></a>

## webrtc::PacketQueue::PopFront

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_utils.h, строка 34 · prototype

```
std::unique_ptr<DataBuffer> webrtc::PacketQueue::PopFront()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018897"></a>

## webrtc::PacketQueue::PushFront

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_utils.h, строка 36 · prototype

```
void webrtc::PacketQueue::PushFront(std::unique_ptr<DataBuffer> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018898"></a>

## webrtc::PacketQueue::PushBack

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_utils.h, строка 37 · prototype

```
void webrtc::PacketQueue::PushBack(std::unique_ptr<DataBuffer> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018899"></a>

## webrtc::PacketQueue::Clear

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_utils.h, строка 39 · prototype

```
void webrtc::PacketQueue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018900"></a>

## webrtc::PacketQueue::Swap

Source/ThirdParty/WebRTC/5414/Include/pc/data_channel_utils.h, строка 41 · prototype

```
void webrtc::PacketQueue::Swap(PacketQueue * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018901"></a>

## webrtc::DtlsSrtpTransport::DtlsSrtpTransport

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 35 · prototype

```
webrtc::DtlsSrtpTransport::DtlsSrtpTransport(bool rtcp_mux_enabled,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018902"></a>

## webrtc::DtlsSrtpTransport::SetDtlsTransports

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 39 · prototype

```
void webrtc::DtlsSrtpTransport::SetDtlsTransports(cricket::DtlsTransportInternal * rtp_dtls_transport,cricket::DtlsTransportInternal * rtcp_dtls_transport)
```

Комментарий исходника

```
Set P2P layer RTP/RTCP DtlsTransports. When using RTCP-muxing,
`rtcp_dtls_transport` is null.
```

<a id="sym-2018903"></a>

## webrtc::DtlsSrtpTransport::SetRtcpMuxEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 42 · prototype

```
void webrtc::DtlsSrtpTransport::SetRtcpMuxEnabled(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018904"></a>

## webrtc::DtlsSrtpTransport::UpdateSendEncryptedHeaderExtensionIds

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 45 · prototype

```
void webrtc::DtlsSrtpTransport::UpdateSendEncryptedHeaderExtensionIds(const std::vector<int> & send_extension_ids)
```

Комментарий исходника

```
Set the header extension ids that should be encrypted.
```

<a id="sym-2018905"></a>

## webrtc::DtlsSrtpTransport::UpdateRecvEncryptedHeaderExtensionIds

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 48 · prototype

```
void webrtc::DtlsSrtpTransport::UpdateRecvEncryptedHeaderExtensionIds(const std::vector<int> & recv_extension_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018906"></a>

## webrtc::DtlsSrtpTransport::SetOnDtlsStateChange

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 51 · prototype

```
void webrtc::DtlsSrtpTransport::SetOnDtlsStateChange(std::function<void (void)> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018907"></a>

## webrtc::DtlsSrtpTransport::SetSrtpSendKey

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 53 · function

```
RTCError webrtc::DtlsSrtpTransport::SetSrtpSendKey(const cricket::CryptoParams & params)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Set SRTP keys for DTLS-SRTP is not supported.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
54 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Set SRTP keys for DTLS-SRTP is not supported.")
```

<a id="sym-2018908"></a>

## webrtc::DtlsSrtpTransport::SetSrtpReceiveKey

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 57 · function

```
RTCError webrtc::DtlsSrtpTransport::SetSrtpReceiveKey(const cricket::CryptoParams & params)
```

Возвращает результат RTCError с аргументами RTCErrorType::UNSUPPORTED_OPERATION, "Set SRTP keys for DTLS-SRTP is not supported.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
58 Возвращает RTCError(RTCErrorType::UNSUPPORTED_OPERATION, "Set SRTP keys for DTLS-SRTP is not supported.")
```

<a id="sym-2018909"></a>

## webrtc::DtlsSrtpTransport::SetActiveResetSrtpParams

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 64 · function

```
void webrtc::DtlsSrtpTransport::SetActiveResetSrtpParams(bool active_reset_srtp_params)
```

Выполняет присваивание active_reset_srtp_params_ из active_reset_srtp_params. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–66

```
65 Записывает в active_reset_srtp_params_ значение active_reset_srtp_params
```

<a id="sym-2018910"></a>

## webrtc::DtlsSrtpTransport::IsDtlsActive

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 69 · prototype

```
bool webrtc::DtlsSrtpTransport::IsDtlsActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018911"></a>

## webrtc::DtlsSrtpTransport::IsDtlsConnected

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 70 · prototype

```
bool webrtc::DtlsSrtpTransport::IsDtlsConnected()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018912"></a>

## webrtc::DtlsSrtpTransport::IsDtlsWritable

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 71 · prototype

```
bool webrtc::DtlsSrtpTransport::IsDtlsWritable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018913"></a>

## webrtc::DtlsSrtpTransport::DtlsHandshakeCompleted

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 72 · prototype

```
bool webrtc::DtlsSrtpTransport::DtlsHandshakeCompleted()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018914"></a>

## webrtc::DtlsSrtpTransport::MaybeSetupDtlsSrtp

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 73 · prototype

```
void webrtc::DtlsSrtpTransport::MaybeSetupDtlsSrtp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018915"></a>

## webrtc::DtlsSrtpTransport::SetupRtpDtlsSrtp

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 74 · prototype

```
void webrtc::DtlsSrtpTransport::SetupRtpDtlsSrtp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018916"></a>

## webrtc::DtlsSrtpTransport::SetupRtcpDtlsSrtp

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 75 · prototype

```
void webrtc::DtlsSrtpTransport::SetupRtcpDtlsSrtp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018917"></a>

## webrtc::DtlsSrtpTransport::ExtractParams

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 76 · prototype

```
bool webrtc::DtlsSrtpTransport::ExtractParams(cricket::DtlsTransportInternal * dtls_transport,int * selected_crypto_suite,rtc::ZeroOnFreeBuffer<unsigned char> * send_key,rtc::ZeroOnFreeBuffer<unsigned char> * recv_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018918"></a>

## webrtc::DtlsSrtpTransport::SetDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 80 · prototype

```
void webrtc::DtlsSrtpTransport::SetDtlsTransport(cricket::DtlsTransportInternal * new_dtls_transport,cricket::DtlsTransportInternal ** old_dtls_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018919"></a>

## webrtc::DtlsSrtpTransport::SetRtpDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 82 · prototype

```
void webrtc::DtlsSrtpTransport::SetRtpDtlsTransport(cricket::DtlsTransportInternal * rtp_dtls_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018920"></a>

## webrtc::DtlsSrtpTransport::SetRtcpDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 83 · prototype

```
void webrtc::DtlsSrtpTransport::SetRtcpDtlsTransport(cricket::DtlsTransportInternal * rtcp_dtls_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018921"></a>

## webrtc::DtlsSrtpTransport::OnDtlsState

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 86 · prototype

```
void webrtc::DtlsSrtpTransport::OnDtlsState(cricket::DtlsTransportInternal * dtls_transport,DtlsTransportState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018922"></a>

## webrtc::DtlsSrtpTransport::OnWritableState

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_srtp_transport.h, строка 90 · prototype

```
void webrtc::DtlsSrtpTransport::OnWritableState(rtc::PacketTransportInternal * packet_transport)
```

Комментарий исходника

```
Override the SrtpTransport::OnWritableState.
```

<a id="sym-2018923"></a>

## webrtc::DtlsTransport::DtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 39 · prototype

```
webrtc::DtlsTransport::DtlsTransport(std::unique_ptr<cricket::DtlsTransportInternal> internal)
```

Комментарий исходника

```
This object must be constructed and updated on a consistent thread,
the same thread as the one the cricket::DtlsTransportInternal object
lives on.
The Information() function can be called from a different thread,
such as the signalling thread.
```

<a id="sym-2018924"></a>

## webrtc::DtlsTransport::ice_transport

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 42 · prototype

```
rtc::scoped_refptr<IceTransportInterface> webrtc::DtlsTransport::ice_transport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018925"></a>

## webrtc::DtlsTransport::Information

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 43 · prototype

```
DtlsTransportInformation webrtc::DtlsTransport::Information()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018926"></a>

## webrtc::DtlsTransport::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 44 · prototype

```
void webrtc::DtlsTransport::RegisterObserver(DtlsTransportObserverInterface * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018927"></a>

## webrtc::DtlsTransport::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 45 · prototype

```
void webrtc::DtlsTransport::UnregisterObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018928"></a>

## webrtc::DtlsTransport::Clear

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 46 · prototype

```
void webrtc::DtlsTransport::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018929"></a>

## webrtc::DtlsTransport::internal

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 48 · function

```
cricket::DtlsTransportInternal * webrtc::DtlsTransport::internal()
```

AST · строки 48–51

```
49 Объявляет — MutexLock lock(&lock_);
50 Возвращает internal_dtls_transport_.get()
```

<a id="sym-2018930"></a>

## webrtc::DtlsTransport::internal

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 53 · function

```
const cricket::DtlsTransportInternal * webrtc::DtlsTransport::internal() const
```

AST · строки 53–56

```
54 Объявляет — MutexLock lock(&lock_);
55 Возвращает internal_dtls_transport_.get()
```

<a id="sym-2018931"></a>

## webrtc::DtlsTransport::~DtlsTransport

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 59 · prototype

```
webrtc::DtlsTransport::~DtlsTransport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018932"></a>

## webrtc::DtlsTransport::OnInternalDtlsState

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 62 · prototype

```
void webrtc::DtlsTransport::OnInternalDtlsState(cricket::DtlsTransportInternal * transport,DtlsTransportState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018933"></a>

## webrtc::DtlsTransport::UpdateInformation

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 64 · prototype

```
void webrtc::DtlsTransport::UpdateInformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018934"></a>

## webrtc::DtlsTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 69 · prototype

```
DtlsTransportInformation info_ webrtc::DtlsTransport::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018935"></a>

## webrtc::DtlsTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/dtls_transport.h, строка 71 · prototype

```
std::unique_ptr<cricket::DtlsTransportInternal> internal_dtls_transport_ webrtc::DtlsTransport::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018936"></a>

## webrtc::DtmfProviderInterface::CanInsertDtmf

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 39 · prototype

```
bool webrtc::DtmfProviderInterface::CanInsertDtmf()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018937"></a>

## webrtc::DtmfProviderInterface::InsertDtmf

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 43 · prototype

```
bool webrtc::DtmfProviderInterface::InsertDtmf(int code,int duration)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2018938"></a>

## webrtc::DtmfProviderInterface::~DtmfProviderInterface

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 46 · function

```
webrtc::DtmfProviderInterface::~DtmfProviderInterface()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-2018939"></a>

## webrtc::DtmfSender::Create

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 51 · prototype

```
rtc::scoped_refptr<DtmfSender> webrtc::DtmfSender::Create(TaskQueueBase * signaling_thread,DtmfProviderInterface * provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018940"></a>

## webrtc::DtmfSender::OnDtmfProviderDestroyed

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 54 · prototype

```
void webrtc::DtmfSender::OnDtmfProviderDestroyed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018941"></a>

## webrtc::DtmfSender::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 57 · prototype

```
void webrtc::DtmfSender::RegisterObserver(DtmfSenderObserverInterface * observer)
```

Комментарий исходника

```
Implements DtmfSenderInterface.
```

<a id="sym-2018942"></a>

## webrtc::DtmfSender::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 58 · prototype

```
void webrtc::DtmfSender::UnregisterObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018943"></a>

## webrtc::DtmfSender::CanInsertDtmf

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 59 · prototype

```
bool webrtc::DtmfSender::CanInsertDtmf()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018944"></a>

## webrtc::DtmfSender::InsertDtmf

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 60 · prototype

```
bool webrtc::DtmfSender::InsertDtmf(const std::string & tones,int duration,int inter_tone_gap,int comma_delay=kDtmfDefaultCommaDelayMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018945"></a>

## webrtc::DtmfSender::tones

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 64 · prototype

```
std::string webrtc::DtmfSender::tones() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018946"></a>

## webrtc::DtmfSender::duration

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 65 · prototype

```
int webrtc::DtmfSender::duration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018947"></a>

## webrtc::DtmfSender::inter_tone_gap

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 66 · prototype

```
int webrtc::DtmfSender::inter_tone_gap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018948"></a>

## webrtc::DtmfSender::comma_delay

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 67 · prototype

```
int webrtc::DtmfSender::comma_delay() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018949"></a>

## webrtc::DtmfSender::DtmfSender

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 70 · prototype

```
webrtc::DtmfSender::DtmfSender(TaskQueueBase * signaling_thread,DtmfProviderInterface * provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018950"></a>

## webrtc::DtmfSender::~DtmfSender

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 71 · prototype

```
webrtc::DtmfSender::~DtmfSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018951"></a>

## webrtc::DtmfSender::DtmfSender

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 73 · prototype

```
webrtc::DtmfSender::DtmfSender(const DtmfSender &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018952"></a>

## webrtc::DtmfSender::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 74 · prototype

```
DtmfSender & webrtc::DtmfSender::operator =(const DtmfSender &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2018953"></a>

## webrtc::DtmfSender::DtmfSender

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 77 · prototype

```
webrtc::DtmfSender::DtmfSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018954"></a>

## webrtc::DtmfSender::QueueInsertDtmf

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 79 · prototype

```
void webrtc::DtmfSender::QueueInsertDtmf(uint32_t delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018955"></a>

## webrtc::DtmfSender::DoInsertDtmf

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 82 · prototype

```
void webrtc::DtmfSender::DoInsertDtmf()
```

Комментарий исходника

```
The DTMF sending task.
```

<a id="sym-2018956"></a>

## webrtc::DtmfSender::StopSending

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 84 · prototype

```
void webrtc::DtmfSender::StopSending()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018957"></a>

## webrtc::DtmfSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 86 · prototype

```
DtmfSenderObserverInterface * observer_ webrtc::DtmfSender::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018958"></a>

## webrtc::DtmfSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 88 · prototype

```
DtmfProviderInterface * provider_ webrtc::DtmfSender::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018959"></a>

## webrtc::DtmfSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 89 · prototype

```
std::string tones_ webrtc::DtmfSender::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018960"></a>

## webrtc::DtmfSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 90 · prototype

```
int duration_ webrtc::DtmfSender::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018961"></a>

## webrtc::DtmfSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 91 · prototype

```
int inter_tone_gap_ webrtc::DtmfSender::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018962"></a>

## webrtc::DtmfSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 92 · prototype

```
int comma_delay_ webrtc::DtmfSender::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018963"></a>

## webrtc::DtmfSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 95 · prototype

```
rtc::scoped_refptr<PendingTaskSafetyFlag> safety_flag_ webrtc::DtmfSender::RTC_GUARDED_BY(signaling_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
For cancelling the tasks which feed the DTMF provider one tone at a time.
```

<a id="sym-2018964"></a>

## webrtc::PROXY_PRIMARY_THREAD_DESTRUCTOR

Source/ThirdParty/WebRTC/5414/Include/pc/dtmf_sender.h, строка 102 · prototype

```
DtmfSender webrtc::PROXY_PRIMARY_THREAD_DESTRUCTOR()
```

[Одноимённые определения макроса](macros.md#macro-1673)

<a id="sym-2018965"></a>

## external_hmac_alloc

Source/ThirdParty/WebRTC/5414/Include/pc/external_hmac.h, строка 48 · prototype

```
srtp_err_status_t external_hmac_alloc(srtp_auth_t ** a,int key_len,int out_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018966"></a>

## external_hmac_dealloc

Source/ThirdParty/WebRTC/5414/Include/pc/external_hmac.h, строка 52 · prototype

```
srtp_err_status_t external_hmac_dealloc(srtp_auth_t * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018967"></a>

## external_hmac_init

Source/ThirdParty/WebRTC/5414/Include/pc/external_hmac.h, строка 54 · prototype

```
srtp_err_status_t external_hmac_init(void * state,const uint8_t * key,int key_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018968"></a>

## external_hmac_start

Source/ThirdParty/WebRTC/5414/Include/pc/external_hmac.h, строка 58 · prototype

```
srtp_err_status_t external_hmac_start(void * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018969"></a>

## external_hmac_update

Source/ThirdParty/WebRTC/5414/Include/pc/external_hmac.h, строка 60 · prototype

```
srtp_err_status_t external_hmac_update(void * state,const uint8_t * message,int msg_octets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018970"></a>

## external_hmac_compute

Source/ThirdParty/WebRTC/5414/Include/pc/external_hmac.h, строка 64 · prototype

```
srtp_err_status_t external_hmac_compute(void * state,const uint8_t * message,int msg_octets,int tag_len,uint8_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018971"></a>

## external_crypto_init

Source/ThirdParty/WebRTC/5414/Include/pc/external_hmac.h, строка 70 · prototype

```
srtp_err_status_t external_crypto_init()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018972"></a>

## webrtc::ParseIceServersOrError

Source/ThirdParty/WebRTC/5414/Include/pc/ice_server_parsing.h, строка 31 · prototype

```
RTC_EXPORT RTCError webrtc::ParseIceServersOrError(const PeerConnectionInterface::IceServers & servers,cricket::ServerAddresses * stun_servers,std::vector<cricket::RelayServerConfig> * turn_servers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018973"></a>

## webrtc::ParseIceServers

Source/ThirdParty/WebRTC/5414/Include/pc/ice_server_parsing.h, строка 36 · prototype

```
RTC_EXPORT RTCErrorType webrtc::ParseIceServers(const PeerConnectionInterface::IceServers & servers,cricket::ServerAddresses * stun_servers,std::vector<cricket::RelayServerConfig> * turn_servers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018974"></a>

## webrtc::IceTransportWithPointer::IceTransportWithPointer

Source/ThirdParty/WebRTC/5414/Include/pc/ice_transport.h, строка 27 · function

```
webrtc::IceTransportWithPointer::IceTransportWithPointer(cricket::IceTransportInternal * internal)
```

AST · строки 27–30

```
28 Инициализирует — : creator_thread_(rtc::Thread::Current()), internal_(internal)
29 Вызывает RTC_DCHECK(internal_)
```

<a id="sym-2018975"></a>

## webrtc::IceTransportWithPointer::IceTransportWithPointer

Source/ThirdParty/WebRTC/5414/Include/pc/ice_transport.h, строка 32 · prototype

```
webrtc::IceTransportWithPointer::IceTransportWithPointer()
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018976"></a>

## webrtc::IceTransportWithPointer::IceTransportWithPointer

Source/ThirdParty/WebRTC/5414/Include/pc/ice_transport.h, строка 33 · prototype

```
webrtc::IceTransportWithPointer::IceTransportWithPointer(const IceTransportWithPointer &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018977"></a>

## webrtc::IceTransportWithPointer::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/ice_transport.h, строка 34 · prototype

```
IceTransportWithPointer & webrtc::IceTransportWithPointer::operator =(const IceTransportWithPointer &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2018978"></a>

## webrtc::IceTransportWithPointer::internal

Source/ThirdParty/WebRTC/5414/Include/pc/ice_transport.h, строка 36 · prototype

```
cricket::IceTransportInternal * webrtc::IceTransportWithPointer::internal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018979"></a>

## webrtc::IceTransportWithPointer::Clear

Source/ThirdParty/WebRTC/5414/Include/pc/ice_transport.h, строка 40 · prototype

```
void webrtc::IceTransportWithPointer::Clear()
```

Комментарий исходника

```
This call will ensure that the pointer passed at construction is
no longer in use by this object. Later calls to internal() will return
null.
```

<a id="sym-2018980"></a>

## webrtc::IceTransportWithPointer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/ice_transport.h, строка 47 · prototype

```
cricket::IceTransportInternal * internal_ webrtc::IceTransportWithPointer::RTC_GUARDED_BY(creator_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2018981"></a>

## webrtc::JitterBufferDelay::JitterBufferDelay

Source/ThirdParty/WebRTC/5414/Include/pc/jitter_buffer_delay.h, строка 28 · prototype

```
webrtc::JitterBufferDelay::JitterBufferDelay()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018982"></a>

## webrtc::JitterBufferDelay::Set

Source/ThirdParty/WebRTC/5414/Include/pc/jitter_buffer_delay.h, строка 30 · prototype

```
void webrtc::JitterBufferDelay::Set(absl::optional<double> delay_seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018983"></a>

## webrtc::JitterBufferDelay::GetMs

Source/ThirdParty/WebRTC/5414/Include/pc/jitter_buffer_delay.h, строка 31 · prototype

```
int webrtc::JitterBufferDelay::GetMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2018984"></a>

## cricket::JsepTransportDescription::JsepTransportDescription

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 59 · prototype

```
cricket::JsepTransportDescription::JsepTransportDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018985"></a>

## cricket::JsepTransportDescription::JsepTransportDescription

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 60 · prototype

```
cricket::JsepTransportDescription::JsepTransportDescription(bool rtcp_mux_enabled,const std::vector<CryptoParams> & cryptos,const std::vector<int> & encrypted_header_extension_ids,int rtp_abs_sendtime_extn_id,const TransportDescription & transport_description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018986"></a>

## cricket::JsepTransportDescription::JsepTransportDescription

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 66 · prototype

```
cricket::JsepTransportDescription::JsepTransportDescription(const JsepTransportDescription & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018987"></a>

## cricket::JsepTransportDescription::~JsepTransportDescription

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 67 · prototype

```
cricket::JsepTransportDescription::~JsepTransportDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018988"></a>

## cricket::JsepTransportDescription::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 69 · prototype

```
JsepTransportDescription & cricket::JsepTransportDescription::operator =(const JsepTransportDescription & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018989"></a>

## cricket::JsepTransport::JsepTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 93 · prototype

```
cricket::JsepTransport::JsepTransport(const std::string & mid,const rtc::scoped_refptr<rtc::RTCCertificate> & local_certificate,rtc::scoped_refptr<webrtc::IceTransportInterface> ice_transport,rtc::scoped_refptr<webrtc::IceTransportInterface> rtcp_ice_transport,std::unique_ptr<webrtc::RtpTransport> unencrypted_rtp_transport,std::unique_ptr<webrtc::SrtpTransport> sdes_transport,std::unique_ptr<webrtc::DtlsSrtpTransport> dtls_srtp_transport,std::unique_ptr<DtlsTransportInternal> rtp_dtls_transport,std::unique_ptr<DtlsTransportInternal> rtcp_dtls_transport,std::unique_ptr<SctpTransportInternal> sctp_transport,std::function<void ()> rtcp_mux_active_callback)
```

Комментарий исходника

```
`mid` is just used for log statements in order to identify the Transport.
Note that `local_certificate` is allowed to be null since a remote
description may be set before a local certificate is generated.
```

<a id="sym-2018990"></a>

## cricket::JsepTransport::~JsepTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 106 · prototype

```
cricket::JsepTransport::~JsepTransport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2018991"></a>

## cricket::JsepTransport::JsepTransport

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 108 · prototype

```
cricket::JsepTransport::JsepTransport(const JsepTransport &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2018992"></a>

## cricket::JsepTransport::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 109 · prototype

```
JsepTransport & cricket::JsepTransport::operator =(const JsepTransport &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2018993"></a>

## cricket::JsepTransport::mid

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 112 · function

```
const std::string & cricket::JsepTransport::mid() const
```

Границы Ctags · строки 112–112

```
112 Возвращает mid_
```

<a id="sym-2018994"></a>

## cricket::JsepTransport::SetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 116 · function

```
void cricket::JsepTransport::SetLocalCertificate(const rtc::scoped_refptr<rtc::RTCCertificate> & local_certificate)
```

AST · строки 116–120

```
118 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
119 Записывает в local_certificate_ значение local_certificate
```

<a id="sym-2018995"></a>

## cricket::JsepTransport::GetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 123 · function

```
rtc::scoped_refptr<rtc::RTCCertificate> cricket::JsepTransport::GetLocalCertificate() const
```

AST · строки 123–126

```
124 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
125 Возвращает local_certificate_
```

<a id="sym-2018996"></a>

## cricket::JsepTransport::SetLocalJsepTransportDescription

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 128 · prototype

```
webrtc::RTCError cricket::JsepTransport::SetLocalJsepTransportDescription(const JsepTransportDescription & jsep_description,webrtc::SdpType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018997"></a>

## cricket::JsepTransport::SetRemoteJsepTransportDescription

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 134 · prototype

```
webrtc::RTCError cricket::JsepTransport::SetRemoteJsepTransportDescription(const JsepTransportDescription & jsep_description,webrtc::SdpType type)
```

Комментарий исходника

```
Set the remote TransportDescription to be used by DTLS and ICE channels
that are part of this Transport.
```

<a id="sym-2018998"></a>

## cricket::JsepTransport::AddRemoteCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 137 · prototype

```
webrtc::RTCError cricket::JsepTransport::AddRemoteCandidates(const Candidates & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2018999"></a>

## cricket::JsepTransport::SetNeedsIceRestartFlag

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 144 · prototype

```
void cricket::JsepTransport::SetNeedsIceRestartFlag()
```

Комментарий исходника

```
Set the "needs-ice-restart" flag as described in JSEP. After the flag is
set, offers should generate new ufrags/passwords until an ICE restart
occurs.

This and `needs_ice_restart()` must be called on the network thread.
```

<a id="sym-2019000"></a>

## cricket::JsepTransport::needs_ice_restart

Source/ThirdParty/WebRTC/5414/Include/pc/jsep_transport.h, строка 149 · function

```
bool cricket::JsepTransport::needs_ice_restart() const
```

AST · строки 149–152

```
150 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
151 Возвращает needs_ice_restart_
```

