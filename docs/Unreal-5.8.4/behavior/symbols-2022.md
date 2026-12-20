# Записи 2021001–2022000

[По модулям](README.md) · [Предыдущий том](symbols-2021.md) · [Следующий том](symbols-2023.md)

<a id="sym-2021001"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrapperWithAlternateKey

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1585 · function

```
std::unique_ptr<PeerConnectionIntegrationWrapper> webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrapperWithAlternateKey()
```

AST · строки 1585–1596

```
1586 Объявляет — std::unique_ptr<FakeRTCCertificateGenerator> cert_generator( new FakeRTCCertificateGenerator());
1588 Вызывает cert_generator->use_alternate_key()
1590 Объявляет — webrtc::PeerConnectionDependencies dependencies(nullptr);
1591 Записывает в dependencies.cert_generator значение std::move(cert_generator)
1592 Возвращает CreatePeerConnectionWrapper("New Peer", nullptr, nullptr, std::move(dependencies), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false)
```

<a id="sym-2021002"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreateOneDirectionalPeerConnectionWrappers

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1598 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::CreateOneDirectionalPeerConnectionWrappers(bool caller_to_callee)
```

AST · строки 1598–1610

```
1599 Записывает в caller_ значение CreatePeerConnectionWrapper( "Caller", nullptr, nullptr, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/!caller_to_callee, /*reset_decoder_factory=*/caller_to_callee)
1604 Записывает в callee_ значение CreatePeerConnectionWrapper( "Callee", nullptr, nullptr, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/caller_to_callee, /*reset_decoder_factory=*/!caller_to_callee)
1609 Возвращает caller_ && callee_
```

<a id="sym-2021003"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithoutMediaEngine

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1612 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::CreatePeerConnectionWrappersWithoutMediaEngine()
```

AST · строки 1612–1626

```
1613 Записывает в caller_ значение CreatePeerConnectionWrapper( "Caller", nullptr, nullptr, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false, /*create_media_engine=*/false)
1619 Записывает в callee_ значение CreatePeerConnectionWrapper( "Callee", nullptr, nullptr, webrtc::PeerConnectionDependencies(nullptr), nullptr, /*reset_encoder_factory=*/false, /*reset_decoder_factory=*/false, /*create_media_engine=*/false)
1625 Возвращает caller_ && callee_
```

<a id="sym-2021004"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreateTurnServer

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1628 · function

```
cricket::TestTurnServer * webrtc::PeerConnectionIntegrationBaseTest::CreateTurnServer(rtc::SocketAddress internal_address,rtc::SocketAddress external_address,cricket::ProtocolType type=cricket::ProtocolType::PROTO_UDP,const std::string & common_name="test turn server")
```

AST · строки 1628–1644

```
1633 Объявляет — rtc::Thread* thread = network_thread();
1634 Объявляет — rtc::SocketFactory* socket_factory = fss_.get();
1635 Объявляет — std::unique_ptr<cricket::TestTurnServer> turn_server;
1636 Вызывает SendTask(network_thread(), [&] { turn_server = std::make_unique<cricket::TestTurnServer>( thread, socket_factory, internal_address, external_address, type, /*ignore_bad_certs=*/true, common_name); })
1641 Вызывает turn_servers_.push_back(std::move(turn_server))
1643 Возвращает turn_servers_.back().get()
```

<a id="sym-2021005"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreateTurnServer::__anon19cd08a10502

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1636 · function

```
webrtc::PeerConnectionIntegrationBaseTest::CreateTurnServer::__anon19cd08a10502
```

Лямбда AST · строки 1636–1640

```
1636 Захват лямбды — [&]
1637 Записывает в turn_server значение std::make_unique<cricket::TestTurnServer>( thread, socket_factory, internal_address, external_address, type, /*ignore_bad_certs=*/true, common_name)
```

<a id="sym-2021006"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreateTurnCustomizer

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1646 · function

```
cricket::TestTurnCustomizer * webrtc::PeerConnectionIntegrationBaseTest::CreateTurnCustomizer()
```

AST · строки 1646–1655

```
1647 Объявляет — std::unique_ptr<cricket::TestTurnCustomizer> turn_customizer;
1648 Вызывает SendTask(network_thread(), [&] { turn_customizer = std::make_unique<cricket::TestTurnCustomizer>(); })
1651 Вызывает turn_customizers_.push_back(std::move(turn_customizer))
1654 Возвращает turn_customizers_.back().get()
```

<a id="sym-2021007"></a>

## webrtc::PeerConnectionIntegrationBaseTest::CreateTurnCustomizer::__anon19cd08a10602

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1648 · function

```
webrtc::PeerConnectionIntegrationBaseTest::CreateTurnCustomizer::__anon19cd08a10602
```

Лямбда AST · строки 1648–1650

```
1648 Захват лямбды — [&]
1649 Записывает в turn_customizer значение std::make_unique<cricket::TestTurnCustomizer>()
```

<a id="sym-2021008"></a>

## webrtc::PeerConnectionIntegrationBaseTest::ExpectTurnCustomizerCountersIncremented

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1659 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::ExpectTurnCustomizerCountersIncremented(cricket::TestTurnCustomizer * turn_customizer)
```

AST · строки 1659–1665

```
1661 Вызывает SendTask(network_thread(), [turn_customizer] { EXPECT_GT(turn_customizer->allow_channel_data_cnt_, 0u); EXPECT_GT(turn_customizer->modify_cnt_, 0u); })
```

<a id="sym-2021009"></a>

## webrtc::PeerConnectionIntegrationBaseTest::ExpectTurnCustomizerCountersIncremented::__anon19cd08a10702

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1661 · function

```
webrtc::PeerConnectionIntegrationBaseTest::ExpectTurnCustomizerCountersIncremented::__anon19cd08a10702
```

Лямбда AST · строки 1661–1664

```
1661 Захват лямбды — [turn_customizer]
1662 Вызывает EXPECT_GT(turn_customizer->allow_channel_data_cnt_, 0u)
1663 Вызывает EXPECT_GT(turn_customizer->modify_cnt_, 0u)
```

<a id="sym-2021010"></a>

## webrtc::PeerConnectionIntegrationBaseTest::ConnectFakeSignaling

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1669 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::ConnectFakeSignaling()
```

AST · строки 1669–1672

```
1670 Вызывает caller_->set_signaling_message_receiver(callee_.get())
1671 Вызывает callee_->set_signaling_message_receiver(caller_.get())
```

<a id="sym-2021011"></a>

## webrtc::PeerConnectionIntegrationBaseTest::ConnectFakeSignalingForSdpOnly

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1677 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::ConnectFakeSignalingForSdpOnly()
```

AST · строки 1677–1680

```
1678 Вызывает ConnectFakeSignaling()
1679 Вызывает SetSignalIceCandidates(false)
```

<a id="sym-2021012"></a>

## webrtc::PeerConnectionIntegrationBaseTest::SetSignalingDelayMs

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1682 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::SetSignalingDelayMs(int delay_ms)
```

AST · строки 1682–1685

```
1683 Вызывает caller_->set_signaling_delay_ms(delay_ms)
1684 Вызывает callee_->set_signaling_delay_ms(delay_ms)
```

<a id="sym-2021013"></a>

## webrtc::PeerConnectionIntegrationBaseTest::SetSignalIceCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1687 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::SetSignalIceCandidates(bool signal)
```

AST · строки 1687–1690

```
1688 Вызывает caller_->set_signal_ice_candidates(signal)
1689 Вызывает callee_->set_signal_ice_candidates(signal)
```

<a id="sym-2021014"></a>

## webrtc::PeerConnectionIntegrationBaseTest::SendRtpDataWithRetries

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1694 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::SendRtpDataWithRetries(webrtc::DataChannelInterface * dc,const std::string & data,int retries)
```

AST · строки 1694–1700

```
1697 Цикл — for (int i = 0; i < retries; ++i)
1698   Вызывает dc->Send(DataBuffer(data))
```

<a id="sym-2021015"></a>

## webrtc::PeerConnectionIntegrationBaseTest::network_thread

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1702 · function

```
rtc::Thread * webrtc::PeerConnectionIntegrationBaseTest::network_thread()
```

Возвращает результат network_thread_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1702–1702

```
1702 Возвращает network_thread_.get()
```

<a id="sym-2021016"></a>

## webrtc::PeerConnectionIntegrationBaseTest::virtual_socket_server

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1704 · function

```
rtc::VirtualSocketServer * webrtc::PeerConnectionIntegrationBaseTest::virtual_socket_server()
```

Возвращает результат ss_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1704–1704

```
1704 Возвращает ss_.get()
```

<a id="sym-2021017"></a>

## webrtc::PeerConnectionIntegrationBaseTest::caller

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1706 · function

```
PeerConnectionIntegrationWrapper * webrtc::PeerConnectionIntegrationBaseTest::caller()
```

Возвращает результат caller_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1706–1706

```
1706 Возвращает caller_.get()
```

<a id="sym-2021018"></a>

## webrtc::PeerConnectionIntegrationBaseTest::DestroyPeerConnections

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1711 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::DestroyPeerConnections()
```

AST · строки 1711–1720

```
1712 Если (caller_)
1713   Вызывает caller_->pc()->Close()
1715 Если (callee_)
1716   Вызывает callee_->pc()->Close()
1718 Вызывает caller_.reset()
1719 Вызывает callee_.reset()
```

<a id="sym-2021019"></a>

## webrtc::PeerConnectionIntegrationBaseTest::SetCallerPcWrapperAndReturnCurrent

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1724 · function

```
PeerConnectionIntegrationWrapper * webrtc::PeerConnectionIntegrationBaseTest::SetCallerPcWrapperAndReturnCurrent(PeerConnectionIntegrationWrapper * wrapper)
```

AST · строки 1724–1729

```
1726 Объявляет — PeerConnectionIntegrationWrapper* old = caller_.release();
1727 Вызывает caller_.reset(wrapper)
1728 Возвращает old
```

<a id="sym-2021020"></a>

## webrtc::PeerConnectionIntegrationBaseTest::callee

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1731 · function

```
PeerConnectionIntegrationWrapper * webrtc::PeerConnectionIntegrationBaseTest::callee()
```

Возвращает результат callee_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1731–1731

```
1731 Возвращает callee_.get()
```

<a id="sym-2021021"></a>

## webrtc::PeerConnectionIntegrationBaseTest::SetCalleePcWrapperAndReturnCurrent

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1735 · function

```
PeerConnectionIntegrationWrapper * webrtc::PeerConnectionIntegrationBaseTest::SetCalleePcWrapperAndReturnCurrent(PeerConnectionIntegrationWrapper * wrapper)
```

AST · строки 1735–1740

```
1737 Объявляет — PeerConnectionIntegrationWrapper* old = callee_.release();
1738 Вызывает callee_.reset(wrapper)
1739 Возвращает old
```

<a id="sym-2021022"></a>

## webrtc::PeerConnectionIntegrationBaseTest::SetPortAllocatorFlags

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1742 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::SetPortAllocatorFlags(uint32_t caller_flags,uint32_t callee_flags)
```

AST · строки 1742–1749

```
1743 Вызывает SendTask(network_thread(), [this, caller_flags] { caller()->port_allocator()->set_flags(caller_flags); })
1746 Вызывает SendTask(network_thread(), [this, callee_flags] { callee()->port_allocator()->set_flags(callee_flags); })
```

<a id="sym-2021023"></a>

## webrtc::PeerConnectionIntegrationBaseTest::SetPortAllocatorFlags::__anon19cd08a10802

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1743 · function

```
webrtc::PeerConnectionIntegrationBaseTest::SetPortAllocatorFlags::__anon19cd08a10802
```

Лямбда AST · строки 1743–1745

```
1743 Захват лямбды — [this, caller_flags]
1744 Вызывает caller()->port_allocator()->set_flags(caller_flags)
```

<a id="sym-2021024"></a>

## webrtc::PeerConnectionIntegrationBaseTest::SetPortAllocatorFlags::__anon19cd08a10902

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1746 · function

```
webrtc::PeerConnectionIntegrationBaseTest::SetPortAllocatorFlags::__anon19cd08a10902
```

Лямбда AST · строки 1746–1748

```
1746 Захват лямбды — [this, callee_flags]
1747 Вызывает callee()->port_allocator()->set_flags(callee_flags)
```

<a id="sym-2021025"></a>

## webrtc::PeerConnectionIntegrationBaseTest::firewall

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1751 · function

```
rtc::FirewallSocketServer * webrtc::PeerConnectionIntegrationBaseTest::firewall() const
```

Возвращает результат fss_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1751–1751

```
1751 Возвращает fss_.get()
```

<a id="sym-2021026"></a>

## webrtc::PeerConnectionIntegrationBaseTest::ExpectNewFrames

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1757 · function

```
bool webrtc::PeerConnectionIntegrationBaseTest::ExpectNewFrames(const MediaExpectations & media_expectations)
```

AST · строки 1757–1859

```
1759 Вызывает caller()->RemoveUnusedVideoRenderers()
1760 Вызывает callee()->RemoveUnusedVideoRenderers()
1763 Объявляет — int total_caller_audio_frames_expected = caller()->audio_frames_received();
1764 Если (media_expectations.caller_audio_expectation_ == MediaExpectations::kExpectSomeFrames)
1766   Обновляет total_caller_audio_frames_expected операцией += с media_expectations.caller_audio_frames_expected_
1769 Объявляет — int total_caller_video_frames_expected = caller()->min_video_frames_received_per_track();
1771 Если (media_expectations.caller_video_expectation_ == MediaExpectations::kExpectSomeFrames)
1773   Обновляет total_caller_video_frames_expected операцией += с media_expectations.caller_video_frames_expected_
1776 Объявляет — int total_callee_audio_frames_expected = callee()->audio_frames_received();
1777 Если (media_expectations.callee_audio_expectation_ == MediaExpectations::kExpectSomeFrames)
1779   Обновляет total_callee_audio_frames_expected операцией += с media_expectations.callee_audio_frames_expected_
1782 Объявляет — int total_callee_video_frames_expected = callee()->min_video_frames_received_per_track();
1784 Если (media_expectations.callee_video_expectation_ == MediaExpectations::kExpectSomeFrames)
1786   Обновляет total_callee_video_frames_expected операцией += с media_expectations.callee_video_frames_expected_
1791 Вызывает EXPECT_TRUE_WAIT(caller()->audio_frames_received() >= total_caller_audio_frames_expected && caller()->min_video_frames_received_per_track() >= total_caller_video_frames_expected && callee()->audio_frames_received() >= total_callee_audio_frames_expected && callee()->min_video_frames_received_per_track() >= total_callee_video_frames_expected, kMaxWaitForFramesMs)
1800 Объявляет — bool expectations_correct = caller()->audio_frames_received() >= total_caller_audio_frames_expected && caller()->min_video_frames_received_per_track() >= total_caller_video_frames_expected && callee()->audio_frames_received() >= total_callee_audio_frames_expected && callee()->min_video_frames_received_per_track() >= total_callee_video_frames_expected;
1812 Вызывает EXPECT_GE(caller()->audio_frames_received(), total_caller_audio_frames_expected)
1814 Вызывает EXPECT_GE(caller()->min_video_frames_received_per_track(), total_caller_video_frames_expected)
1816 Вызывает EXPECT_GE(callee()->audio_frames_received(), total_callee_audio_frames_expected)
1818 Вызывает EXPECT_GE(callee()->min_video_frames_received_per_track(), total_callee_video_frames_expected)
1822 Если (media_expectations.caller_audio_expectation_ == MediaExpectations::kExpectNoFrames)
1824   Вызывает EXPECT_EQ(caller()->audio_frames_received(), total_caller_audio_frames_expected)
1826   Если (caller()->audio_frames_received() != total_caller_audio_frames_expected)
1828     Записывает в expectations_correct значение false
1831 Если (media_expectations.caller_video_expectation_ == MediaExpectations::kExpectNoFrames)
1833   Вызывает EXPECT_EQ(caller()->min_video_frames_received_per_track(), total_caller_video_frames_expected)
1835   Если (caller()->min_video_frames_received_per_track() != total_caller_video_frames_expected)
1837     Записывает в expectations_correct значение false
1840 Если (media_expectations.callee_audio_expectation_ == MediaExpectations::kExpectNoFrames)
1842   Вызывает EXPECT_EQ(callee()->audio_frames_received(), total_callee_audio_frames_expected)
1844   Если (callee()->audio_frames_received() != total_callee_audio_frames_expected)
1846     Записывает в expectations_correct значение false
1849 Если (media_expectations.callee_video_expectation_ == MediaExpectations::kExpectNoFrames)
1851   Вызывает EXPECT_EQ(callee()->min_video_frames_received_per_track(), total_callee_video_frames_expected)
1853   Если (callee()->min_video_frames_received_per_track() != total_callee_video_frames_expected)
1855     Записывает в expectations_correct значение false
1858 Возвращает expectations_correct
```

<a id="sym-2021027"></a>

## webrtc::PeerConnectionIntegrationBaseTest::ClosePeerConnections

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1861 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::ClosePeerConnections()
```

AST · строки 1861–1866

```
1862 Если (caller())
1863   Вызывает caller()->pc()->Close()
1864 Если (callee())
1865   Вызывает callee()->pc()->Close()
```

<a id="sym-2021028"></a>

## webrtc::PeerConnectionIntegrationBaseTest::TestNegotiatedCipherSuite

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1868 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::TestNegotiatedCipherSuite(const PeerConnectionFactory::Options & caller_options,const PeerConnectionFactory::Options & callee_options,int expected_cipher_suite)
```

AST · строки 1868–1885

```
1872 Вызывает ASSERT_TRUE(CreatePeerConnectionWrappersWithOptions(caller_options, callee_options))
1874 Вызывает ConnectFakeSignaling()
1875 Вызывает caller()->AddAudioVideoTracks()
1876 Вызывает callee()->AddAudioVideoTracks()
1877 Вызывает caller()->CreateAndSetAndSignalOffer()
1878 Вызывает ASSERT_TRUE_WAIT(DtlsConnected(), kDefaultTimeout)
1879 Вызывает EXPECT_EQ_WAIT(rtc::SrtpCryptoSuiteToName(expected_cipher_suite), caller()->OldGetStats()->SrtpCipher(), kDefaultTimeout)
1882 Вызывает EXPECT_METRIC_EQ(1, webrtc::metrics::NumEvents( "WebRTC.PeerConnection.SrtpCryptoSuite.Audio", expected_cipher_suite))
```

<a id="sym-2021029"></a>

## webrtc::PeerConnectionIntegrationBaseTest::TestGcmNegotiationUsesCipherSuite

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1887 · function

```
void webrtc::PeerConnectionIntegrationBaseTest::TestGcmNegotiationUsesCipherSuite(bool local_gcm_enabled,bool remote_gcm_enabled,bool aes_ctr_enabled,int expected_cipher_suite)
```

AST · строки 1887–1903

```
1891 Объявляет — PeerConnectionFactory::Options caller_options;
1892 Записывает в caller_options.crypto_options.srtp.enable_gcm_crypto_suites значение local_gcm_enabled
1894 Записывает в caller_options.crypto_options.srtp.enable_aes128_sha1_80_crypto_cipher значение aes_ctr_enabled
1896 Объявляет — PeerConnectionFactory::Options callee_options;
1897 Записывает в callee_options.crypto_options.srtp.enable_gcm_crypto_suites значение remote_gcm_enabled
1899 Записывает в callee_options.crypto_options.srtp.enable_aes128_sha1_80_crypto_cipher значение aes_ctr_enabled
1901 Вызывает TestNegotiatedCipherSuite(caller_options, callee_options, expected_cipher_suite)
```

<a id="sym-2021030"></a>

## webrtc::PeerConnectionIntegrationBaseTest::trials

Source/ThirdParty/WebRTC/5414/Include/pc/test/integration_test_helpers.h, строка 1905 · function

```
const FieldTrialsView & webrtc::PeerConnectionIntegrationBaseTest::trials() const
```

Границы Ctags · строки 1905–1905

```
1905 Возвращает *field_trials_.get()
```

<a id="sym-2021031"></a>

## webrtc::MockSctpDataChannel::MockSctpDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_data_channel.h, строка 23 · function

```
webrtc::MockSctpDataChannel::MockSctpDataChannel(int id,DataState state)
```

AST · строки 23–31

```
24 Инициализирует — : MockSctpDataChannel(id, "MockSctpDataChannel", state, "udp", 0, 0, 0, 0)
31 Пустое тело функции.
```

<a id="sym-2021032"></a>

## webrtc::MockSctpDataChannel::MockSctpDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_data_channel.h, строка 32 · function

```
webrtc::MockSctpDataChannel::MockSctpDataChannel(int id,const std::string & label,DataState state,const std::string & protocol,uint32_t messages_sent,uint64_t bytes_sent,uint32_t messages_received,uint64_t bytes_received,const InternalDataChannelInit & config=InternalDataChannelInit (),rtc::Thread * signaling_thread=rtc::Thread::Current (),rtc::Thread * network_thread=rtc::Thread::Current ())
```

AST · строки 32–60

```
44 Инициализирует — : SctpDataChannel(config, nullptr, label, signaling_thread, network_thread)
49 Вызывает EXPECT_CALL(*this, id()).WillRepeatedly(::testing::Return(id))
50 Вызывает EXPECT_CALL(*this, state()).WillRepeatedly(::testing::Return(state))
51 Вызывает EXPECT_CALL(*this, protocol()).WillRepeatedly(::testing::Return(protocol))
52 Вызывает EXPECT_CALL(*this, messages_sent()) .WillRepeatedly(::testing::Return(messages_sent))
54 Вызывает EXPECT_CALL(*this, bytes_sent()) .WillRepeatedly(::testing::Return(bytes_sent))
56 Вызывает EXPECT_CALL(*this, messages_received()) .WillRepeatedly(::testing::Return(messages_received))
58 Вызывает EXPECT_CALL(*this, bytes_received()) .WillRepeatedly(::testing::Return(bytes_received))
```

<a id="sym-2021033"></a>

## webrtc::MockPeerConnectionInternal::MockPeerConnectionInternal

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_internal.h, строка 27 · function

```
webrtc::MockPeerConnectionInternal::MockPeerConnectionInternal()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2021034"></a>

## webrtc::MockPeerConnectionInternal::~MockPeerConnectionInternal

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_internal.h, строка 28 · prototype

```
webrtc::MockPeerConnectionInternal::~MockPeerConnectionInternal()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021035"></a>

## webrtc::MockPeerConnectionObserver::AddTrackEvent::AddTrackEvent

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 33 · function

```
webrtc::MockPeerConnectionObserver::AddTrackEvent::AddTrackEvent(rtc::scoped_refptr<RtpReceiverInterface> event_receiver,std::vector<rtc::scoped_refptr<MediaStreamInterface>> event_streams)
```

AST · строки 33–48

```
36 Инициализирует — : receiver(std::move(event_receiver)), streams(std::move(event_streams))
38 Перебор — for (auto stream : streams)
39   Объявляет — std::vector<rtc::scoped_refptr<MediaStreamTrackInterface>> tracks;
40   Перебор — for (auto audio_track : stream->GetAudioTracks())
41     Вызывает tracks.push_back(audio_track)
43   Перебор — for (auto video_track : stream->GetVideoTracks())
44     Вызывает tracks.push_back(video_track)
46   Записывает в snapshotted_stream_tracks[stream] значение tracks
```

<a id="sym-2021036"></a>

## webrtc::MockPeerConnectionObserver::MockPeerConnectionObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 59 · function

```
webrtc::MockPeerConnectionObserver::MockPeerConnectionObserver()
```

AST · строки 59–59

```
59 Инициализирует — : remote_streams_(StreamCollection::Create())
59 Пустое тело функции.
```

<a id="sym-2021037"></a>

## webrtc::MockPeerConnectionObserver::~MockPeerConnectionObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 60 · function

```
webrtc::MockPeerConnectionObserver::~MockPeerConnectionObserver()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-2021038"></a>

## webrtc::MockPeerConnectionObserver::SetPeerConnectionInterface

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 61 · function

```
void webrtc::MockPeerConnectionObserver::SetPeerConnectionInterface(PeerConnectionInterface * pc)
```

AST · строки 61–66

```
62 Записывает в pc_ значение pc
63 Если (pc)
64   Записывает в state_ значение pc_->signaling_state()
```

<a id="sym-2021039"></a>

## webrtc::MockPeerConnectionObserver::OnSignalingChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 67 · function

```
void webrtc::MockPeerConnectionObserver::OnSignalingChange(PeerConnectionInterface::SignalingState new_state)
```

AST · строки 67–72

```
69 Вызывает RTC_DCHECK(pc_)
70 Вызывает RTC_DCHECK(pc_->signaling_state() == new_state)
71 Записывает в state_ значение new_state
```

<a id="sym-2021040"></a>

## webrtc::MockPeerConnectionObserver::RemoteStream

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 74 · function

```
MediaStreamInterface * webrtc::MockPeerConnectionObserver::RemoteStream(const std::string & label)
```

Возвращает результат remote_streams_->find с аргументами label. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает remote_streams_->find(label)
```

<a id="sym-2021041"></a>

## webrtc::MockPeerConnectionObserver::remote_streams

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 77 · function

```
StreamCollectionInterface * webrtc::MockPeerConnectionObserver::remote_streams() const
```

Возвращает результат remote_streams_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает remote_streams_.get()
```

<a id="sym-2021042"></a>

## webrtc::MockPeerConnectionObserver::OnAddStream

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 80 · function

```
void webrtc::MockPeerConnectionObserver::OnAddStream(rtc::scoped_refptr<MediaStreamInterface> stream)
```

AST · строки 80–83

```
81 Записывает в last_added_stream_ значение stream
82 Вызывает remote_streams_->AddStream(stream)
```

<a id="sym-2021043"></a>

## webrtc::MockPeerConnectionObserver::OnRemoveStream

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 84 · function

```
void webrtc::MockPeerConnectionObserver::OnRemoveStream(rtc::scoped_refptr<MediaStreamInterface> stream)
```

AST · строки 84–88

```
86 Записывает в last_removed_stream_ значение stream
87 Вызывает remote_streams_->RemoveStream(stream.get())
```

<a id="sym-2021044"></a>

## webrtc::MockPeerConnectionObserver::OnRenegotiationNeeded

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 89 · function

```
void webrtc::MockPeerConnectionObserver::OnRenegotiationNeeded()
```

Выполняет присваивание renegotiation_needed_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в renegotiation_needed_ значение true
```

<a id="sym-2021045"></a>

## webrtc::MockPeerConnectionObserver::OnNegotiationNeededEvent

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 90 · function

```
void webrtc::MockPeerConnectionObserver::OnNegotiationNeededEvent(uint32_t event_id)
```

Выполняет присваивание latest_negotiation_needed_event_ из event_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–92

```
91 Записывает в latest_negotiation_needed_event_ значение event_id
```

<a id="sym-2021046"></a>

## webrtc::MockPeerConnectionObserver::OnDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 93 · function

```
void webrtc::MockPeerConnectionObserver::OnDataChannel(rtc::scoped_refptr<DataChannelInterface> data_channel)
```

Выполняет присваивание last_datachannel_ из data_channel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в last_datachannel_ значение data_channel
```

<a id="sym-2021047"></a>

## webrtc::MockPeerConnectionObserver::OnIceConnectionChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 98 · function

```
void webrtc::MockPeerConnectionObserver::OnIceConnectionChange(PeerConnectionInterface::IceConnectionState new_state)
```

AST · строки 98–110

```
100 Вызывает RTC_DCHECK(pc_)
101 Вызывает RTC_DCHECK(pc_->ice_connection_state() == new_state)
106 Записывает в ice_connected_ значение (new_state == PeerConnectionInterface::kIceConnectionConnected) || (new_state == PeerConnectionInterface::kIceConnectionCompleted)
109 Записывает в callback_triggered_ значение true
```

<a id="sym-2021048"></a>

## webrtc::MockPeerConnectionObserver::OnIceGatheringChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 111 · function

```
void webrtc::MockPeerConnectionObserver::OnIceGatheringChange(PeerConnectionInterface::IceGatheringState new_state)
```

AST · строки 111–118

```
113 Вызывает RTC_DCHECK(pc_)
114 Вызывает RTC_DCHECK(pc_->ice_gathering_state() == new_state)
115 Записывает в ice_gathering_complete_ значение new_state == PeerConnectionInterface::kIceGatheringComplete
117 Записывает в callback_triggered_ значение true
```

<a id="sym-2021049"></a>

## webrtc::MockPeerConnectionObserver::OnIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 119 · function

```
void webrtc::MockPeerConnectionObserver::OnIceCandidate(const IceCandidateInterface * candidate)
```

AST · строки 119–125

```
120 Вызывает RTC_DCHECK(pc_)
121 Вызывает candidates_.push_back(std::make_unique<JsepIceCandidate>( candidate->sdp_mid(), candidate->sdp_mline_index(), candidate->candidate()))
124 Записывает в callback_triggered_ значение true
```

<a id="sym-2021050"></a>

## webrtc::MockPeerConnectionObserver::OnIceCandidatesRemoved

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 127 · function

```
void webrtc::MockPeerConnectionObserver::OnIceCandidatesRemoved(const std::vector<cricket::Candidate> & candidates)
```

AST · строки 127–131

```
129 Операция — num_candidates_removed_++
130 Записывает в callback_triggered_ значение true
```

<a id="sym-2021051"></a>

## webrtc::MockPeerConnectionObserver::OnIceConnectionReceivingChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 133 · function

```
void webrtc::MockPeerConnectionObserver::OnIceConnectionReceivingChange(bool receiving)
```

Выполняет присваивание callback_triggered_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–135

```
134 Записывает в callback_triggered_ значение true
```

<a id="sym-2021052"></a>

## webrtc::MockPeerConnectionObserver::OnAddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 137 · function

```
void webrtc::MockPeerConnectionObserver::OnAddTrack(rtc::scoped_refptr<RtpReceiverInterface> receiver,const std::vector<rtc::scoped_refptr<MediaStreamInterface>> & streams)
```

AST · строки 137–144

```
140 Вызывает RTC_DCHECK(receiver)
141 Операция — num_added_tracks_++
142 Записывает в last_added_track_label_ значение receiver->id()
143 Вызывает add_track_events_.push_back(AddTrackEvent(receiver, streams))
```

<a id="sym-2021053"></a>

## webrtc::MockPeerConnectionObserver::OnTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 146 · function

```
void webrtc::MockPeerConnectionObserver::OnTrack(rtc::scoped_refptr<RtpTransceiverInterface> transceiver)
```

Передаёт управление on_track_transceivers_.push_back с аргументами transceiver. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает on_track_transceivers_.push_back(transceiver)
```

<a id="sym-2021054"></a>

## webrtc::MockPeerConnectionObserver::OnRemoveTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 151 · function

```
void webrtc::MockPeerConnectionObserver::OnRemoveTrack(rtc::scoped_refptr<RtpReceiverInterface> receiver)
```

Передаёт управление remove_track_events_.push_back с аргументами receiver. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает remove_track_events_.push_back(receiver)
```

<a id="sym-2021055"></a>

## webrtc::MockPeerConnectionObserver::GetAddTrackReceivers

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 156 · function

```
std::vector<rtc::scoped_refptr<RtpReceiverInterface>> webrtc::MockPeerConnectionObserver::GetAddTrackReceivers()
```

AST · строки 156–162

```
157 Объявляет — std::vector<rtc::scoped_refptr<RtpReceiverInterface>> receivers;
158 Перебор — for (const AddTrackEvent& event : add_track_events_)
159   Вызывает receivers.push_back(event.receiver)
161 Возвращает receivers
```

<a id="sym-2021056"></a>

## webrtc::MockPeerConnectionObserver::CountAddTrackEventsForStream

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 164 · function

```
int webrtc::MockPeerConnectionObserver::CountAddTrackEventsForStream(const std::string & stream_id)
```

AST · строки 164–179

```
165 Объявляет — int found_tracks = 0;
166 Перебор — for (const AddTrackEvent& event : add_track_events_)
167   Объявляет — bool has_stream_id = false;
168   Перебор — for (auto stream : event.streams)
169     Если (stream->id() == stream_id)
170       Записывает в has_stream_id значение true
171       Выходит из ближайшего цикла или switch — break;
174   Если (has_stream_id)
175     Операция — ++found_tracks
178 Возвращает found_tracks
```

<a id="sym-2021057"></a>

## webrtc::MockPeerConnectionObserver::GetLastAddedStreamId

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 183 · function

```
std::string webrtc::MockPeerConnectionObserver::GetLastAddedStreamId()
```

AST · строки 183–187

```
184 Если (last_added_stream_.get())
185   Возвращает last_added_stream_->id()
186 Возвращает ""
```

<a id="sym-2021058"></a>

## webrtc::MockPeerConnectionObserver::GetLastRemovedStreamId

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 188 · function

```
std::string webrtc::MockPeerConnectionObserver::GetLastRemovedStreamId()
```

AST · строки 188–192

```
189 Если (last_removed_stream_.get())
190   Возвращает last_removed_stream_->id()
191 Возвращает ""
```

<a id="sym-2021059"></a>

## webrtc::MockPeerConnectionObserver::last_candidate

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 194 · function

```
IceCandidateInterface * webrtc::MockPeerConnectionObserver::last_candidate()
```

AST · строки 194–200

```
195 Если (candidates_.empty())
196   Возвращает nullptr
197 Иначе
198   Возвращает candidates_.back().get()
```

<a id="sym-2021060"></a>

## webrtc::MockPeerConnectionObserver::GetAllCandidates

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 202 · function

```
std::vector<const IceCandidateInterface * > webrtc::MockPeerConnectionObserver::GetAllCandidates()
```

AST · строки 202–208

```
203 Объявляет — std::vector<const IceCandidateInterface*> candidates;
204 Перебор — for (const auto& candidate : candidates_)
205   Вызывает candidates.push_back(candidate.get())
207 Возвращает candidates
```

<a id="sym-2021061"></a>

## webrtc::MockPeerConnectionObserver::GetCandidatesByMline

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 210 · function

```
std::vector<IceCandidateInterface * > webrtc::MockPeerConnectionObserver::GetCandidatesByMline(int mline_index)
```

AST · строки 210–218

```
211 Объявляет — std::vector<IceCandidateInterface*> candidates;
212 Перебор — for (const auto& candidate : candidates_)
213   Если (candidate->sdp_mline_index() == mline_index)
214     Вызывает candidates.push_back(candidate.get())
217 Возвращает candidates
```

<a id="sym-2021062"></a>

## webrtc::MockPeerConnectionObserver::legacy_renegotiation_needed

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 220 · function

```
bool webrtc::MockPeerConnectionObserver::legacy_renegotiation_needed() const
```

AST · строки 220–220

```
220 Возвращает renegotiation_needed_
```

<a id="sym-2021063"></a>

## webrtc::MockPeerConnectionObserver::clear_legacy_renegotiation_needed

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 221 · function

```
void webrtc::MockPeerConnectionObserver::clear_legacy_renegotiation_needed()
```

Выполняет присваивание renegotiation_needed_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–221

```
221 Записывает в renegotiation_needed_ значение false
```

<a id="sym-2021064"></a>

## webrtc::MockPeerConnectionObserver::has_negotiation_needed_event

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 223 · function

```
bool webrtc::MockPeerConnectionObserver::has_negotiation_needed_event()
```

Возвращает результат latest_negotiation_needed_event_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает latest_negotiation_needed_event_.has_value()
```

<a id="sym-2021065"></a>

## webrtc::MockPeerConnectionObserver::latest_negotiation_needed_event

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 226 · function

```
uint32_t webrtc::MockPeerConnectionObserver::latest_negotiation_needed_event()
```

Возвращает результат latest_negotiation_needed_event_.value_or с аргументами 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–228

```
227 Возвращает latest_negotiation_needed_event_.value_or(0u)
```

<a id="sym-2021066"></a>

## webrtc::MockPeerConnectionObserver::clear_latest_negotiation_needed_event

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 229 · function

```
void webrtc::MockPeerConnectionObserver::clear_latest_negotiation_needed_event()
```

Выполняет присваивание latest_negotiation_needed_event_ из absl::nullopt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–231

```
230 Записывает в latest_negotiation_needed_event_ значение absl::nullopt
```

<a id="sym-2021067"></a>

## webrtc::MockCreateSessionDescriptionObserver::MockCreateSessionDescriptionObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 259 · function

```
webrtc::MockCreateSessionDescriptionObserver::MockCreateSessionDescriptionObserver()
```

AST · строки 259–261

```
260 Инициализирует — : called_(false), error_("MockCreateSessionDescriptionObserver not called")
261 Пустое тело функции.
```

<a id="sym-2021068"></a>

## webrtc::MockCreateSessionDescriptionObserver::~MockCreateSessionDescriptionObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 262 · function

```
webrtc::MockCreateSessionDescriptionObserver::~MockCreateSessionDescriptionObserver()
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-2021069"></a>

## webrtc::MockCreateSessionDescriptionObserver::OnSuccess

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 263 · function

```
void webrtc::MockCreateSessionDescriptionObserver::OnSuccess(SessionDescriptionInterface * desc)
```

AST · строки 263–268

```
264 Объявляет — MutexLock lock(&mutex_);
265 Записывает в called_ значение true
266 Записывает в error_ значение ""
267 Вызывает desc_.reset(desc)
```

<a id="sym-2021070"></a>

## webrtc::MockCreateSessionDescriptionObserver::OnFailure

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 269 · function

```
void webrtc::MockCreateSessionDescriptionObserver::OnFailure(webrtc::RTCError error)
```

AST · строки 269–273

```
270 Объявляет — MutexLock lock(&mutex_);
271 Записывает в called_ значение true
272 Записывает в error_ значение error.message()
```

<a id="sym-2021071"></a>

## webrtc::MockCreateSessionDescriptionObserver::called

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 274 · function

```
bool webrtc::MockCreateSessionDescriptionObserver::called() const
```

AST · строки 274–277

```
275 Объявляет — MutexLock lock(&mutex_);
276 Возвращает called_
```

<a id="sym-2021072"></a>

## webrtc::MockCreateSessionDescriptionObserver::result

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 278 · function

```
bool webrtc::MockCreateSessionDescriptionObserver::result() const
```

AST · строки 278–281

```
279 Объявляет — MutexLock lock(&mutex_);
280 Возвращает error_.empty()
```

<a id="sym-2021073"></a>

## webrtc::MockCreateSessionDescriptionObserver::error

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 282 · function

```
const std::string & webrtc::MockCreateSessionDescriptionObserver::error() const
```

Границы Ctags · строки 282–285

```
283 Объявляет — MutexLock lock(&mutex_);
284 Возвращает error_
```

<a id="sym-2021074"></a>

## webrtc::MockCreateSessionDescriptionObserver::MoveDescription

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 286 · function

```
std::unique_ptr<SessionDescriptionInterface> webrtc::MockCreateSessionDescriptionObserver::MoveDescription()
```

AST · строки 286–289

```
287 Объявляет — MutexLock lock(&mutex_);
288 Возвращает std::move(desc_)
```

<a id="sym-2021075"></a>

## webrtc::MockCreateSessionDescriptionObserver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 293 · prototype

```
bool called_ webrtc::MockCreateSessionDescriptionObserver::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021076"></a>

## webrtc::MockCreateSessionDescriptionObserver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 294 · prototype

```
std::string error_ webrtc::MockCreateSessionDescriptionObserver::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021077"></a>

## webrtc::MockCreateSessionDescriptionObserver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 295 · prototype

```
std::unique_ptr<SessionDescriptionInterface> desc_ webrtc::MockCreateSessionDescriptionObserver::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021078"></a>

## webrtc::MockSetSessionDescriptionObserver::Create

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 301 · function

```
rtc::scoped_refptr<MockSetSessionDescriptionObserver> webrtc::MockSetSessionDescriptionObserver::Create()
```

AST · строки 301–303

```
302 Возвращает rtc::make_ref_counted<MockSetSessionDescriptionObserver>()
```

<a id="sym-2021079"></a>

## webrtc::MockSetSessionDescriptionObserver::MockSetSessionDescriptionObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 305 · function

```
webrtc::MockSetSessionDescriptionObserver::MockSetSessionDescriptionObserver()
```

AST · строки 305–307

```
306 Инициализирует — : called_(false), error_("MockSetSessionDescriptionObserver not called")
307 Пустое тело функции.
```

<a id="sym-2021080"></a>

## webrtc::MockSetSessionDescriptionObserver::~MockSetSessionDescriptionObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 308 · function

```
webrtc::MockSetSessionDescriptionObserver::~MockSetSessionDescriptionObserver()
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-2021081"></a>

## webrtc::MockSetSessionDescriptionObserver::OnSuccess

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 309 · function

```
void webrtc::MockSetSessionDescriptionObserver::OnSuccess()
```

AST · строки 309–314

```
310 Объявляет — MutexLock lock(&mutex_);
312 Записывает в called_ значение true
313 Записывает в error_ значение ""
```

<a id="sym-2021082"></a>

## webrtc::MockSetSessionDescriptionObserver::OnFailure

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 315 · function

```
void webrtc::MockSetSessionDescriptionObserver::OnFailure(webrtc::RTCError error)
```

AST · строки 315–319

```
316 Объявляет — MutexLock lock(&mutex_);
317 Записывает в called_ значение true
318 Записывает в error_ значение error.message()
```

<a id="sym-2021083"></a>

## webrtc::MockSetSessionDescriptionObserver::called

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 321 · function

```
bool webrtc::MockSetSessionDescriptionObserver::called() const
```

AST · строки 321–324

```
322 Объявляет — MutexLock lock(&mutex_);
323 Возвращает called_
```

<a id="sym-2021084"></a>

## webrtc::MockSetSessionDescriptionObserver::result

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 325 · function

```
bool webrtc::MockSetSessionDescriptionObserver::result() const
```

AST · строки 325–328

```
326 Объявляет — MutexLock lock(&mutex_);
327 Возвращает error_.empty()
```

<a id="sym-2021085"></a>

## webrtc::MockSetSessionDescriptionObserver::error

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 329 · function

```
const std::string & webrtc::MockSetSessionDescriptionObserver::error() const
```

Границы Ctags · строки 329–332

```
330 Объявляет — MutexLock lock(&mutex_);
331 Возвращает error_
```

<a id="sym-2021086"></a>

## webrtc::FakeSetLocalDescriptionObserver::called

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 343 · function

```
bool webrtc::FakeSetLocalDescriptionObserver::called() const
```

Возвращает результат error_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–343

```
343 Возвращает error_.has_value()
```

<a id="sym-2021087"></a>

## webrtc::FakeSetLocalDescriptionObserver::error

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 344 · function

```
RTCError & webrtc::FakeSetLocalDescriptionObserver::error()
```

Границы Ctags · строки 344–347

```
345 Вызывает RTC_DCHECK(error_.has_value())
346 Возвращает *error_
```

<a id="sym-2021088"></a>

## webrtc::FakeSetLocalDescriptionObserver::OnSetLocalDescriptionComplete

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 350 · function

```
void webrtc::FakeSetLocalDescriptionObserver::OnSetLocalDescriptionComplete(RTCError error)
```

AST · строки 350–352

```
351 Записывает в error_ значение std::move(error)
```

<a id="sym-2021089"></a>

## webrtc::FakeSetRemoteDescriptionObserver::called

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 362 · function

```
bool webrtc::FakeSetRemoteDescriptionObserver::called() const
```

Возвращает результат error_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает error_.has_value()
```

<a id="sym-2021090"></a>

## webrtc::FakeSetRemoteDescriptionObserver::error

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 363 · function

```
RTCError & webrtc::FakeSetRemoteDescriptionObserver::error()
```

Границы Ctags · строки 363–366

```
364 Вызывает RTC_DCHECK(error_.has_value())
365 Возвращает *error_
```

<a id="sym-2021091"></a>

## webrtc::FakeSetRemoteDescriptionObserver::OnSetRemoteDescriptionComplete

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 369 · function

```
void webrtc::FakeSetRemoteDescriptionObserver::OnSetRemoteDescriptionComplete(RTCError error)
```

AST · строки 369–371

```
370 Записывает в error_ значение std::move(error)
```

<a id="sym-2021092"></a>

## webrtc::MockDataChannelObserver::MockDataChannelObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 385 · function

```
webrtc::MockDataChannelObserver::MockDataChannelObserver(webrtc::DataChannelInterface * channel)
```

AST · строки 385–389

```
386 Инициализирует — : channel_(channel)
387 Вызывает channel_->RegisterObserver(this)
388 Вызывает states_.push_back(channel_->state())
```

<a id="sym-2021093"></a>

## webrtc::MockDataChannelObserver::~MockDataChannelObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 390 · function

```
webrtc::MockDataChannelObserver::~MockDataChannelObserver()
```

Передаёт управление channel_->UnregisterObserver без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 390–390

```
390 Вызывает channel_->UnregisterObserver()
```

<a id="sym-2021094"></a>

## webrtc::MockDataChannelObserver::OnBufferedAmountChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 392 · function

```
void webrtc::MockDataChannelObserver::OnBufferedAmountChange(uint64_t previous_amount)
```

AST · строки 392–392

```
392 Пустое тело функции.
```

<a id="sym-2021095"></a>

## webrtc::MockDataChannelObserver::OnStateChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 394 · function

```
void webrtc::MockDataChannelObserver::OnStateChange()
```

AST · строки 394–394

```
394 Вызывает states_.push_back(channel_->state())
```

<a id="sym-2021096"></a>

## webrtc::MockDataChannelObserver::OnMessage

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 395 · function

```
void webrtc::MockDataChannelObserver::OnMessage(const DataBuffer & buffer)
```

AST · строки 395–399

```
396 Вызывает messages_.push_back( {std::string(buffer.data.data<char>(), buffer.data.size()), buffer.binary})
```

<a id="sym-2021097"></a>

## webrtc::MockDataChannelObserver::IsOpen

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 401 · function

```
bool webrtc::MockDataChannelObserver::IsOpen() const
```

AST · строки 401–401

```
401 Возвращает state() == DataChannelInterface::kOpen
```

<a id="sym-2021098"></a>

## webrtc::MockDataChannelObserver::messages

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 402 · function

```
std::vector<Message> webrtc::MockDataChannelObserver::messages() const
```

AST · строки 402–402

```
402 Возвращает messages_
```

<a id="sym-2021099"></a>

## webrtc::MockDataChannelObserver::last_message

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 403 · function

```
std::string webrtc::MockDataChannelObserver::last_message() const
```

AST · строки 403–408

```
404 Если (messages_.empty())
405   Возвращает {}
407 Возвращает messages_.back().data
```

<a id="sym-2021100"></a>

## webrtc::MockDataChannelObserver::last_message_is_binary

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 409 · function

```
bool webrtc::MockDataChannelObserver::last_message_is_binary() const
```

AST · строки 409–413

```
410 Если (messages_.empty())
411   Возвращает false
412 Возвращает messages_.back().binary
```

<a id="sym-2021101"></a>

## webrtc::MockDataChannelObserver::received_message_count

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 414 · function

```
size_t webrtc::MockDataChannelObserver::received_message_count() const
```

Возвращает результат messages_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает messages_.size()
```

<a id="sym-2021102"></a>

## webrtc::MockDataChannelObserver::state

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 416 · function

```
DataChannelInterface::DataState webrtc::MockDataChannelObserver::state() const
```

Возвращает результат states_.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает states_.back()
```

<a id="sym-2021103"></a>

## webrtc::MockDataChannelObserver::states

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 417 · function

```
const std::vector<DataChannelInterface::DataState> & webrtc::MockDataChannelObserver::states() const
```

Границы Ctags · строки 417–419

```
418 Возвращает states_
```

<a id="sym-2021104"></a>

## webrtc::MockStatsObserver::MockStatsObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 429 · function

```
webrtc::MockStatsObserver::MockStatsObserver()
```

AST · строки 429–429

```
429 Инициализирует — : called_(false), stats_()
429 Пустое тело функции.
```

<a id="sym-2021105"></a>

## webrtc::MockStatsObserver::~MockStatsObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 430 · function

```
webrtc::MockStatsObserver::~MockStatsObserver()
```

AST · строки 430–430

```
430 Пустое тело функции.
```

<a id="sym-2021106"></a>

## webrtc::MockStatsObserver::OnComplete

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 432 · function

```
void webrtc::MockStatsObserver::OnComplete(const StatsReports & reports)
```

AST · строки 432–465

```
433 Вызывает RTC_CHECK(!called_)
434 Записывает в called_ значение true
435 Вызывает stats_.Clear()
436 Записывает в stats_.number_of_reports значение reports.size()
437 Перебор — for (const auto* r : reports)
438   Если (r->type() == StatsReport::kStatsReportTypeSsrc)
439     Записывает в stats_.timestamp значение r->timestamp()
440     Вызывает GetIntValue(r, StatsReport::kStatsValueNameAudioOutputLevel, &stats_.audio_output_level)
442     Вызывает GetIntValue(r, StatsReport::kStatsValueNameAudioInputLevel, &stats_.audio_input_level)
444     Вызывает GetIntValue(r, StatsReport::kStatsValueNameBytesReceived, &stats_.bytes_received)
446     Вызывает GetIntValue(r, StatsReport::kStatsValueNameBytesSent, &stats_.bytes_sent)
448     Вызывает GetInt64Value(r, StatsReport::kStatsValueNameCaptureStartNtpTimeMs, &stats_.capture_start_ntp_time)
450     Вызывает stats_.track_ids.emplace_back()
451     Вызывает GetStringValue(r, StatsReport::kStatsValueNameTrackId, &stats_.track_ids.back())
453   Иначе
453     Если (r->type() == StatsReport::kStatsReportTypeBwe)
454       Записывает в stats_.timestamp значение r->timestamp()
455       Вызывает GetIntValue(r, StatsReport::kStatsValueNameAvailableReceiveBandwidth, &stats_.available_receive_bandwidth)
457     Иначе
457       Если (r->type() == StatsReport::kStatsReportTypeComponent)
458         Записывает в stats_.timestamp значение r->timestamp()
459         Вызывает GetStringValue(r, StatsReport::kStatsValueNameDtlsCipher, &stats_.dtls_cipher)
461         Вызывает GetStringValue(r, StatsReport::kStatsValueNameSrtpCipher, &stats_.srtp_cipher)
```

<a id="sym-2021107"></a>

## webrtc::MockStatsObserver::called

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 467 · function

```
bool webrtc::MockStatsObserver::called() const
```

AST · строки 467–467

```
467 Возвращает called_
```

<a id="sym-2021108"></a>

## webrtc::MockStatsObserver::number_of_reports

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 468 · function

```
size_t webrtc::MockStatsObserver::number_of_reports() const
```

AST · строки 468–468

```
468 Возвращает stats_.number_of_reports
```

<a id="sym-2021109"></a>

## webrtc::MockStatsObserver::timestamp

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 469 · function

```
double webrtc::MockStatsObserver::timestamp() const
```

AST · строки 469–469

```
469 Возвращает stats_.timestamp
```

<a id="sym-2021110"></a>

## webrtc::MockStatsObserver::AudioOutputLevel

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 471 · function

```
int webrtc::MockStatsObserver::AudioOutputLevel() const
```

AST · строки 471–474

```
472 Вызывает RTC_CHECK(called_)
473 Возвращает stats_.audio_output_level
```

<a id="sym-2021111"></a>

## webrtc::MockStatsObserver::AudioInputLevel

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 476 · function

```
int webrtc::MockStatsObserver::AudioInputLevel() const
```

AST · строки 476–479

```
477 Вызывает RTC_CHECK(called_)
478 Возвращает stats_.audio_input_level
```

<a id="sym-2021112"></a>

## webrtc::MockStatsObserver::BytesReceived

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 481 · function

```
int webrtc::MockStatsObserver::BytesReceived() const
```

AST · строки 481–484

```
482 Вызывает RTC_CHECK(called_)
483 Возвращает stats_.bytes_received
```

<a id="sym-2021113"></a>

## webrtc::MockStatsObserver::BytesSent

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 486 · function

```
int webrtc::MockStatsObserver::BytesSent() const
```

AST · строки 486–489

```
487 Вызывает RTC_CHECK(called_)
488 Возвращает stats_.bytes_sent
```

<a id="sym-2021114"></a>

## webrtc::MockStatsObserver::CaptureStartNtpTime

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 491 · function

```
int64_t webrtc::MockStatsObserver::CaptureStartNtpTime() const
```

AST · строки 491–494

```
492 Вызывает RTC_CHECK(called_)
493 Возвращает stats_.capture_start_ntp_time
```

<a id="sym-2021115"></a>

## webrtc::MockStatsObserver::AvailableReceiveBandwidth

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 496 · function

```
int webrtc::MockStatsObserver::AvailableReceiveBandwidth() const
```

AST · строки 496–499

```
497 Вызывает RTC_CHECK(called_)
498 Возвращает stats_.available_receive_bandwidth
```

<a id="sym-2021116"></a>

## webrtc::MockStatsObserver::DtlsCipher

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 501 · function

```
std::string webrtc::MockStatsObserver::DtlsCipher() const
```

AST · строки 501–504

```
502 Вызывает RTC_CHECK(called_)
503 Возвращает stats_.dtls_cipher
```

<a id="sym-2021117"></a>

## webrtc::MockStatsObserver::SrtpCipher

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 506 · function

```
std::string webrtc::MockStatsObserver::SrtpCipher() const
```

AST · строки 506–509

```
507 Вызывает RTC_CHECK(called_)
508 Возвращает stats_.srtp_cipher
```

<a id="sym-2021118"></a>

## webrtc::MockStatsObserver::TrackIds

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 511 · function

```
std::vector<std::string> webrtc::MockStatsObserver::TrackIds() const
```

AST · строки 511–514

```
512 Вызывает RTC_CHECK(called_)
513 Возвращает stats_.track_ids
```

<a id="sym-2021119"></a>

## webrtc::MockStatsObserver::GetIntValue

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 517 · function

```
bool webrtc::MockStatsObserver::GetIntValue(const StatsReport * report,StatsReport::StatsValueName name,int * value)
```

AST · строки 517–526

```
520 Объявляет — const StatsReport::Value* v = report->FindValue(name);
521 Если (v)
523   Записывает в *value значение rtc::FromString<int>(v->ToString())
525 Возвращает v != nullptr
```

<a id="sym-2021120"></a>

## webrtc::MockStatsObserver::GetInt64Value

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 528 · function

```
bool webrtc::MockStatsObserver::GetInt64Value(const StatsReport * report,StatsReport::StatsValueName name,int64_t * value)
```

AST · строки 528–537

```
531 Объявляет — const StatsReport::Value* v = report->FindValue(name);
532 Если (v)
534   Записывает в *value значение rtc::FromString<int64_t>(v->ToString())
536 Возвращает v != nullptr
```

<a id="sym-2021121"></a>

## webrtc::MockStatsObserver::GetStringValue

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 539 · function

```
bool webrtc::MockStatsObserver::GetStringValue(const StatsReport * report,StatsReport::StatsValueName name,std::string * value)
```

AST · строки 539–546

```
542 Объявляет — const StatsReport::Value* v = report->FindValue(name);
543 Если (v)
544   Записывает в *value значение v->ToString()
545 Возвращает v != nullptr
```

<a id="sym-2021122"></a>

## webrtc::MockStatsObserver::__anon0f70584a0108::Clear

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 550 · function

```
void webrtc::MockStatsObserver::__anon0f70584a0108::Clear()
```

AST · строки 550–562

```
551 Записывает в number_of_reports значение 0
552 Записывает в timestamp значение 0
553 Записывает в audio_output_level значение 0
554 Записывает в audio_input_level значение 0
555 Записывает в bytes_received значение 0
556 Записывает в bytes_sent значение 0
557 Записывает в capture_start_ntp_time значение 0
558 Записывает в available_receive_bandwidth значение 0
559 Вызывает dtls_cipher.clear()
560 Вызывает srtp_cipher.clear()
561 Вызывает track_ids.clear()
```

<a id="sym-2021123"></a>

## webrtc::MockRTCStatsCollectorCallback::report

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 581 · function

```
rtc::scoped_refptr<const RTCStatsReport> webrtc::MockRTCStatsCollectorCallback::report()
```

AST · строки 581–581

```
581 Возвращает report_
```

<a id="sym-2021124"></a>

## webrtc::MockRTCStatsCollectorCallback::called

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 583 · function

```
bool webrtc::MockRTCStatsCollectorCallback::called() const
```

AST · строки 583–583

```
583 Возвращает called_
```

<a id="sym-2021125"></a>

## webrtc::MockRTCStatsCollectorCallback::OnStatsDelivered

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_peer_connection_observers.h, строка 586 · function

```
void webrtc::MockRTCStatsCollectorCallback::OnStatsDelivered(const rtc::scoped_refptr<const RTCStatsReport> & report)
```

AST · строки 586–590

```
588 Записывает в report_ значение report
589 Записывает в called_ значение true
```

<a id="sym-2021126"></a>

## webrtc::MockRtpSenderInternal::MOCK_METHOD1

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_rtp_sender_internal.h, строка 90 · prototype

```
webrtc::MockRtpSenderInternal::MOCK_METHOD1(SetMediaChannel,void (cricket::MediaChannel *))
```

[Одноимённые определения макроса](macros.md#macro-1551)

Комментарий исходника

```
RtpSenderInternal methods.
```

<a id="sym-2021127"></a>

## webrtc::MockRtpSenderInternal::MOCK_METHOD1

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_rtp_sender_internal.h, строка 91 · prototype

```
webrtc::MockRtpSenderInternal::MOCK_METHOD1(SetSsrc,void (uint32_t))
```

[Одноимённые определения макроса](macros.md#macro-1551)

<a id="sym-2021128"></a>

## webrtc::MockRtpSenderInternal::MOCK_METHOD1

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_rtp_sender_internal.h, строка 92 · prototype

```
webrtc::MockRtpSenderInternal::MOCK_METHOD1(set_stream_ids,void (const std::vector<std::string> &))
```

[Одноимённые определения макроса](macros.md#macro-1551)

<a id="sym-2021129"></a>

## webrtc::MockRtpSenderInternal::MOCK_METHOD1

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_rtp_sender_internal.h, строка 93 · prototype

```
webrtc::MockRtpSenderInternal::MOCK_METHOD1(SetStreams,void (const std::vector<std::string> &))
```

[Одноимённые определения макроса](macros.md#macro-1551)

<a id="sym-2021130"></a>

## webrtc::MockRtpSenderInternal::MOCK_METHOD1

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_rtp_sender_internal.h, строка 94 · prototype

```
webrtc::MockRtpSenderInternal::MOCK_METHOD1(set_init_send_encodings,void (const std::vector<RtpEncodingParameters> &))
```

[Одноимённые определения макроса](macros.md#macro-1551)

<a id="sym-2021131"></a>

## webrtc::MockRtpSenderInternal::MOCK_METHOD0

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_rtp_sender_internal.h, строка 96 · prototype

```
webrtc::MockRtpSenderInternal::MOCK_METHOD0(Stop,void ())
```

[Одноимённые определения макроса](macros.md#macro-1549)

<a id="sym-2021132"></a>

## webrtc::MockRtpSenderInternal::MOCK_CONST_METHOD0

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_rtp_sender_internal.h, строка 97 · prototype

```
webrtc::MockRtpSenderInternal::MOCK_CONST_METHOD0(AttachmentId,int ())
```

[Одноимённые определения макроса](macros.md#macro-1548)

<a id="sym-2021133"></a>

## webrtc::MockRtpSenderInternal::MOCK_METHOD1

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_rtp_sender_internal.h, строка 98 · prototype

```
webrtc::MockRtpSenderInternal::MOCK_METHOD1(DisableEncodingLayers,RTCError (const std::vector<std::string> &))
```

[Одноимённые определения макроса](macros.md#macro-1551)

<a id="sym-2021134"></a>

## webrtc::MockRtpSenderInternal::MOCK_METHOD0

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_rtp_sender_internal.h, строка 100 · prototype

```
webrtc::MockRtpSenderInternal::MOCK_METHOD0(SetTransceiverAsStopped,void ())
```

[Одноимённые определения макроса](macros.md#macro-1549)

<a id="sym-2021135"></a>

## cricket::MockVoiceMediaChannel::MockVoiceMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/mock_voice_media_channel.h, строка 29 · function

```
cricket::MockVoiceMediaChannel::MockVoiceMediaChannel(webrtc::TaskQueueBase * network_thread)
```

AST · строки 29–30

```
30 Инициализирует — : VoiceMediaChannel(network_thread)
30 Пустое тело функции.
```

<a id="sym-2021136"></a>

## PeerConnectionTestWrapper::Connect

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 39 · prototype

```
void PeerConnectionTestWrapper::Connect(PeerConnectionTestWrapper * caller,PeerConnectionTestWrapper * callee)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021137"></a>

## PeerConnectionTestWrapper::PeerConnectionTestWrapper

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 42 · prototype

```
PeerConnectionTestWrapper::PeerConnectionTestWrapper(const std::string & name,rtc::SocketServer * socket_server,rtc::Thread * network_thread,rtc::Thread * worker_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021138"></a>

## PeerConnectionTestWrapper::~PeerConnectionTestWrapper

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 46 · prototype

```
PeerConnectionTestWrapper::~PeerConnectionTestWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021139"></a>

## PeerConnectionTestWrapper::CreatePc

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 48 · prototype

```
bool PeerConnectionTestWrapper::CreatePc(const webrtc::PeerConnectionInterface::RTCConfiguration & config,rtc::scoped_refptr<webrtc::AudioEncoderFactory> audio_encoder_factory,rtc::scoped_refptr<webrtc::AudioDecoderFactory> audio_decoder_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021140"></a>

## PeerConnectionTestWrapper::pc_factory

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 53 · function

```
rtc::scoped_refptr<webrtc::PeerConnectionFactoryInterface> PeerConnectionTestWrapper::pc_factory() const
```

AST · строки 53–56

```
55 Возвращает peer_connection_factory_
```

<a id="sym-2021141"></a>

## PeerConnectionTestWrapper::pc

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 57 · function

```
webrtc::PeerConnectionInterface * PeerConnectionTestWrapper::pc()
```

Возвращает результат peer_connection_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает peer_connection_.get()
```

<a id="sym-2021142"></a>

## PeerConnectionTestWrapper::CreateDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 59 · prototype

```
rtc::scoped_refptr<webrtc::DataChannelInterface> PeerConnectionTestWrapper::CreateDataChannel(const std::string & label,const webrtc::DataChannelInit & init)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021143"></a>

## PeerConnectionTestWrapper::WaitForNegotiation

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 63 · prototype

```
void PeerConnectionTestWrapper::WaitForNegotiation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021144"></a>

## PeerConnectionTestWrapper::OnSignalingChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 66 · prototype

```
void PeerConnectionTestWrapper::OnSignalingChange(webrtc::PeerConnectionInterface::SignalingState new_state)
```

Комментарий исходника

```
Implements PeerConnectionObserver.
```

<a id="sym-2021145"></a>

## PeerConnectionTestWrapper::OnAddTrack

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 68 · prototype

```
void PeerConnectionTestWrapper::OnAddTrack(rtc::scoped_refptr<webrtc::RtpReceiverInterface> receiver,const std::vector<rtc::scoped_refptr<webrtc::MediaStreamInterface>> & streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021146"></a>

## PeerConnectionTestWrapper::OnDataChannel

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 72 · prototype

```
void PeerConnectionTestWrapper::OnDataChannel(rtc::scoped_refptr<webrtc::DataChannelInterface> data_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021147"></a>

## PeerConnectionTestWrapper::OnRenegotiationNeeded

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 74 · function

```
void PeerConnectionTestWrapper::OnRenegotiationNeeded()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-2021148"></a>

## PeerConnectionTestWrapper::OnIceConnectionChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 75 · function

```
void PeerConnectionTestWrapper::OnIceConnectionChange(webrtc::PeerConnectionInterface::IceConnectionState new_state)
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-2021149"></a>

## PeerConnectionTestWrapper::OnIceGatheringChange

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 77 · function

```
void PeerConnectionTestWrapper::OnIceGatheringChange(webrtc::PeerConnectionInterface::IceGatheringState new_state)
```

AST · строки 77–78

```
78 Пустое тело функции.
```

<a id="sym-2021150"></a>

## PeerConnectionTestWrapper::OnIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 79 · prototype

```
void PeerConnectionTestWrapper::OnIceCandidate(const webrtc::IceCandidateInterface * candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021151"></a>

## PeerConnectionTestWrapper::OnSuccess

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 82 · prototype

```
void PeerConnectionTestWrapper::OnSuccess(webrtc::SessionDescriptionInterface * desc)
```

Комментарий исходника

```
Implements CreateSessionDescriptionObserver.
```

<a id="sym-2021152"></a>

## PeerConnectionTestWrapper::OnFailure

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 83 · function

```
void PeerConnectionTestWrapper::OnFailure(webrtc::RTCError)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-2021153"></a>

## PeerConnectionTestWrapper::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 85 · prototype

```
void PeerConnectionTestWrapper::CreateOffer(const webrtc::PeerConnectionInterface::RTCOfferAnswerOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021154"></a>

## PeerConnectionTestWrapper::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 87 · prototype

```
void PeerConnectionTestWrapper::CreateAnswer(const webrtc::PeerConnectionInterface::RTCOfferAnswerOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021155"></a>

## PeerConnectionTestWrapper::ReceiveOfferSdp

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 89 · prototype

```
void PeerConnectionTestWrapper::ReceiveOfferSdp(const std::string & sdp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021156"></a>

## PeerConnectionTestWrapper::ReceiveAnswerSdp

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 90 · prototype

```
void PeerConnectionTestWrapper::ReceiveAnswerSdp(const std::string & sdp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021157"></a>

## PeerConnectionTestWrapper::AddIceCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 91 · prototype

```
void PeerConnectionTestWrapper::AddIceCandidate(const std::string & sdp_mid,int sdp_mline_index,const std::string & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021158"></a>

## PeerConnectionTestWrapper::WaitForCallEstablished

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 94 · prototype

```
void PeerConnectionTestWrapper::WaitForCallEstablished()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021159"></a>

## PeerConnectionTestWrapper::WaitForConnection

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 95 · prototype

```
void PeerConnectionTestWrapper::WaitForConnection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021160"></a>

## PeerConnectionTestWrapper::WaitForAudio

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 96 · prototype

```
void PeerConnectionTestWrapper::WaitForAudio()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021161"></a>

## PeerConnectionTestWrapper::WaitForVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 97 · prototype

```
void PeerConnectionTestWrapper::WaitForVideo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021162"></a>

## PeerConnectionTestWrapper::GetAndAddUserMedia

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 98 · prototype

```
void PeerConnectionTestWrapper::GetAndAddUserMedia(bool audio,const cricket::AudioOptions & audio_options,bool video)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021163"></a>

## PeerConnectionTestWrapper::SetLocalDescription

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 109 · prototype

```
void PeerConnectionTestWrapper::SetLocalDescription(webrtc::SdpType type,const std::string & sdp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021164"></a>

## PeerConnectionTestWrapper::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 110 · prototype

```
void PeerConnectionTestWrapper::SetRemoteDescription(webrtc::SdpType type,const std::string & sdp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021165"></a>

## PeerConnectionTestWrapper::CheckForConnection

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 111 · prototype

```
bool PeerConnectionTestWrapper::CheckForConnection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021166"></a>

## PeerConnectionTestWrapper::CheckForAudio

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 112 · prototype

```
bool PeerConnectionTestWrapper::CheckForAudio()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021167"></a>

## PeerConnectionTestWrapper::CheckForVideo

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 113 · prototype

```
bool PeerConnectionTestWrapper::CheckForVideo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021168"></a>

## PeerConnectionTestWrapper::GetUserMedia

Source/ThirdParty/WebRTC/5414/Include/pc/test/peer_connection_test_wrapper.h, строка 114 · prototype

```
rtc::scoped_refptr<webrtc::MediaStreamInterface> PeerConnectionTestWrapper::GetUserMedia(bool audio,const cricket::AudioOptions & audio_options,bool video)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021169"></a>

## webrtc::RTCStatsObtainer::Create

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtc_stats_obtainer.h, строка 24 · function

```
rtc::scoped_refptr<RTCStatsObtainer> webrtc::RTCStatsObtainer::Create(rtc::scoped_refptr<const RTCStatsReport> * report_ptr=nullptr)
```

AST · строки 24–27

```
26 Возвращает rtc::make_ref_counted<RTCStatsObtainer>(report_ptr)
```

<a id="sym-2021170"></a>

## webrtc::RTCStatsObtainer::OnStatsDelivered

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtc_stats_obtainer.h, строка 29 · function

```
void webrtc::RTCStatsObtainer::OnStatsDelivered(const rtc::scoped_refptr<const RTCStatsReport> & report)
```

AST · строки 29–35

```
31 Вызывает EXPECT_TRUE(thread_checker_.IsCurrent())
32 Записывает в report_ значение report
33 Если (report_ptr_)
34   Записывает в *report_ptr_ значение report_
```

<a id="sym-2021171"></a>

## webrtc::RTCStatsObtainer::report

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtc_stats_obtainer.h, строка 37 · function

```
rtc::scoped_refptr<const RTCStatsReport> webrtc::RTCStatsObtainer::report() const
```

AST · строки 37–40

```
38 Вызывает EXPECT_TRUE(thread_checker_.IsCurrent())
39 Возвращает report_
```

<a id="sym-2021172"></a>

## webrtc::RTCStatsObtainer::RTCStatsObtainer

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtc_stats_obtainer.h, строка 43 · function

```
webrtc::RTCStatsObtainer::RTCStatsObtainer(rtc::scoped_refptr<const RTCStatsReport> * report_ptr)
```

AST · строки 43–45

```
45 Инициализирует — : report_ptr_(report_ptr)
45 Пустое тело функции.
```

<a id="sym-2021173"></a>

## webrtc::TransportObserver::TransportObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 26 · function

```
webrtc::TransportObserver::TransportObserver()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-2021174"></a>

## webrtc::TransportObserver::TransportObserver

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 28 · function

```
webrtc::TransportObserver::TransportObserver(RtpTransportInternal * rtp_transport)
```

AST · строки 28–33

```
29 Вызывает rtp_transport->SignalRtcpPacketReceived.connect( this, &TransportObserver::OnRtcpPacketReceived)
31 Вызывает rtp_transport->SignalReadyToSend.connect(this, &TransportObserver::OnReadyToSend)
```

<a id="sym-2021175"></a>

## webrtc::TransportObserver::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 36 · function

```
void webrtc::TransportObserver::OnRtpPacket(const RtpPacketReceived & packet)
```

AST · строки 36–39

```
37 Операция — rtp_count_++
38 Записывает в last_recv_rtp_packet_ значение packet.Buffer()
```

<a id="sym-2021176"></a>

## webrtc::TransportObserver::OnRtcpPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 41 · function

```
void webrtc::TransportObserver::OnRtcpPacketReceived(rtc::CopyOnWriteBuffer * packet,int64_t packet_time_us)
```

AST · строки 41–45

```
43 Операция — rtcp_count_++
44 Записывает в last_recv_rtcp_packet_ значение *packet
```

<a id="sym-2021177"></a>

## webrtc::TransportObserver::rtp_count

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 47 · function

```
int webrtc::TransportObserver::rtp_count() const
```

AST · строки 47–47

```
47 Возвращает rtp_count_
```

<a id="sym-2021178"></a>

## webrtc::TransportObserver::rtcp_count

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 48 · function

```
int webrtc::TransportObserver::rtcp_count() const
```

AST · строки 48–48

```
48 Возвращает rtcp_count_
```

<a id="sym-2021179"></a>

## webrtc::TransportObserver::last_recv_rtp_packet

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 50 · function

```
rtc::CopyOnWriteBuffer webrtc::TransportObserver::last_recv_rtp_packet()
```

AST · строки 50–52

```
51 Возвращает last_recv_rtp_packet_
```

<a id="sym-2021180"></a>

## webrtc::TransportObserver::last_recv_rtcp_packet

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 54 · function

```
rtc::CopyOnWriteBuffer webrtc::TransportObserver::last_recv_rtcp_packet()
```

AST · строки 54–56

```
55 Возвращает last_recv_rtcp_packet_
```

<a id="sym-2021181"></a>

## webrtc::TransportObserver::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 58 · function

```
void webrtc::TransportObserver::OnReadyToSend(bool ready)
```

AST · строки 58–61

```
59 Операция — ready_to_send_signal_count_++
60 Записывает в ready_to_send_ значение ready
```

<a id="sym-2021182"></a>

## webrtc::TransportObserver::ready_to_send

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 63 · function

```
bool webrtc::TransportObserver::ready_to_send()
```

AST · строки 63–63

```
63 Возвращает ready_to_send_
```

<a id="sym-2021183"></a>

## webrtc::TransportObserver::ready_to_send_signal_count

Source/ThirdParty/WebRTC/5414/Include/pc/test/rtp_transport_test_util.h, строка 65 · function

```
int webrtc::TransportObserver::ready_to_send_signal_count()
```

AST · строки 65–65

```
65 Возвращает ready_to_send_signal_count_
```

<a id="sym-2021184"></a>

## rtc::rtp_auth_tag_len

Source/ThirdParty/WebRTC/5414/Include/pc/test/srtp_test_util.h, строка 26 · function

```
int rtc::rtp_auth_tag_len(const std::string & cs)
```

AST · строки 26–34

```
27 Если (cs == kCsAesCm128HmacSha1_32)
28   Возвращает 4
29 Иначе
29   Если (cs == kCsAeadAes128Gcm || cs == kCsAeadAes256Gcm)
30     Возвращает 16
31   Иначе
32     Возвращает 10
```

<a id="sym-2021185"></a>

## rtc::rtcp_auth_tag_len

Source/ThirdParty/WebRTC/5414/Include/pc/test/srtp_test_util.h, строка 35 · function

```
int rtc::rtcp_auth_tag_len(const std::string & cs)
```

AST · строки 35–41

```
36 Если (cs == kCsAeadAes128Gcm || cs == kCsAeadAes256Gcm)
37   Возвращает 16
38 Иначе
39   Возвращает 10
```

<a id="sym-2021186"></a>

## webrtc::TrackMediaInfoMap::TrackMediaInfoMap

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 52 · prototype

```
webrtc::TrackMediaInfoMap::TrackMediaInfoMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021187"></a>

## webrtc::TrackMediaInfoMap::Initialize

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 57 · prototype

```
void webrtc::TrackMediaInfoMap::Initialize(absl::optional<cricket::VoiceMediaInfo> voice_media_info,absl::optional<cricket::VideoMediaInfo> video_media_info,rtc::ArrayView<rtc::scoped_refptr<RtpSenderInternal>> rtp_senders,rtc::ArrayView<rtc::scoped_refptr<RtpReceiverInternal>> rtp_receivers)
```

Комментарий исходника

```
Takes ownership of the "infos". Does not affect the lifetime of the senders
or receivers, but TrackMediaInfoMap will keep their associated tracks alive
through reference counting until the map is destroyed.
```

<a id="sym-2021188"></a>

## webrtc::TrackMediaInfoMap::voice_media_info

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 63 · function

```
const absl::optional<cricket::VoiceMediaInfo> & webrtc::TrackMediaInfoMap::voice_media_info() const
```

Границы Ctags · строки 63–66

```
64 Вызывает RTC_DCHECK(is_initialized_)
65 Возвращает voice_media_info_
```

<a id="sym-2021189"></a>

## webrtc::TrackMediaInfoMap::video_media_info

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 67 · function

```
const absl::optional<cricket::VideoMediaInfo> & webrtc::TrackMediaInfoMap::video_media_info() const
```

Границы Ctags · строки 67–70

```
68 Вызывает RTC_DCHECK(is_initialized_)
69 Возвращает video_media_info_
```

<a id="sym-2021190"></a>

## webrtc::TrackMediaInfoMap::GetVoiceSenderInfos

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 72 · prototype

```
const std::vector<cricket::VoiceSenderInfo * > * webrtc::TrackMediaInfoMap::GetVoiceSenderInfos(const AudioTrackInterface & local_audio_track) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021191"></a>

## webrtc::TrackMediaInfoMap::GetVoiceReceiverInfo

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 74 · prototype

```
const cricket::VoiceReceiverInfo * webrtc::TrackMediaInfoMap::GetVoiceReceiverInfo(const AudioTrackInterface & remote_audio_track) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021192"></a>

## webrtc::TrackMediaInfoMap::GetVideoSenderInfos

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 76 · prototype

```
const std::vector<cricket::VideoSenderInfo * > * webrtc::TrackMediaInfoMap::GetVideoSenderInfos(const VideoTrackInterface & local_video_track) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021193"></a>

## webrtc::TrackMediaInfoMap::GetVideoReceiverInfo

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 78 · prototype

```
const cricket::VideoReceiverInfo * webrtc::TrackMediaInfoMap::GetVideoReceiverInfo(const VideoTrackInterface & remote_video_track) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021194"></a>

## webrtc::TrackMediaInfoMap::GetVoiceSenderInfoBySsrc

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 81 · prototype

```
const cricket::VoiceSenderInfo * webrtc::TrackMediaInfoMap::GetVoiceSenderInfoBySsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021195"></a>

## webrtc::TrackMediaInfoMap::GetVoiceReceiverInfoBySsrc

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 82 · prototype

```
const cricket::VoiceReceiverInfo * webrtc::TrackMediaInfoMap::GetVoiceReceiverInfoBySsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021196"></a>

## webrtc::TrackMediaInfoMap::GetVideoSenderInfoBySsrc

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 84 · prototype

```
const cricket::VideoSenderInfo * webrtc::TrackMediaInfoMap::GetVideoSenderInfoBySsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021197"></a>

## webrtc::TrackMediaInfoMap::GetVideoReceiverInfoBySsrc

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 85 · prototype

```
const cricket::VideoReceiverInfo * webrtc::TrackMediaInfoMap::GetVideoReceiverInfoBySsrc(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021198"></a>

## webrtc::TrackMediaInfoMap::GetAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 88 · prototype

```
rtc::scoped_refptr<AudioTrackInterface> webrtc::TrackMediaInfoMap::GetAudioTrack(const cricket::VoiceSenderInfo & voice_sender_info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021199"></a>

## webrtc::TrackMediaInfoMap::GetAudioTrack

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 90 · prototype

```
rtc::scoped_refptr<AudioTrackInterface> webrtc::TrackMediaInfoMap::GetAudioTrack(const cricket::VoiceReceiverInfo & voice_receiver_info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021200"></a>

## webrtc::TrackMediaInfoMap::GetVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 92 · prototype

```
rtc::scoped_refptr<VideoTrackInterface> webrtc::TrackMediaInfoMap::GetVideoTrack(const cricket::VideoSenderInfo & video_sender_info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021201"></a>

## webrtc::TrackMediaInfoMap::GetVideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 94 · prototype

```
rtc::scoped_refptr<VideoTrackInterface> webrtc::TrackMediaInfoMap::GetVideoTrack(const cricket::VideoReceiverInfo & video_receiver_info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021202"></a>

## webrtc::TrackMediaInfoMap::GetAttachmentIdByTrack

Source/ThirdParty/WebRTC/5414/Include/pc/track_media_info_map.h, строка 101 · prototype

```
absl::optional<int> webrtc::TrackMediaInfoMap::GetAttachmentIdByTrack(const MediaStreamTrackInterface * track) const
```

Комментарий исходника

```
TODO(hta): Remove this function, and redesign the callers not to need it.
It is not going to work if a track is attached multiple times, and
it is not going to work if a received track is attached as a sending
track (loopback).
```

<a id="sym-2021203"></a>

## webrtc::TransceiverStableState::TransceiverStableState

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 42 · function

```
webrtc::TransceiverStableState::TransceiverStableState()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-2021204"></a>

## webrtc::TransceiverStableState::set_newly_created

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 43 · prototype

```
void webrtc::TransceiverStableState::set_newly_created()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021205"></a>

## webrtc::TransceiverStableState::SetMSectionIfUnset

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 44 · prototype

```
void webrtc::TransceiverStableState::SetMSectionIfUnset(absl::optional<std::string> mid,absl::optional<size_t> mline_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021206"></a>

## webrtc::TransceiverStableState::SetRemoteStreamIds

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 46 · prototype

```
void webrtc::TransceiverStableState::SetRemoteStreamIds(const std::vector<std::string> & ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021207"></a>

## webrtc::TransceiverStableState::SetInitSendEncodings

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 47 · prototype

```
void webrtc::TransceiverStableState::SetInitSendEncodings(const std::vector<RtpEncodingParameters> & encodings)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021208"></a>

## webrtc::TransceiverStableState::SetFiredDirection

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 49 · function

```
void webrtc::TransceiverStableState::SetFiredDirection(absl::optional<RtpTransceiverDirection> fired_direction)
```

Выполняет присваивание fired_direction_ из fired_direction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в fired_direction_ значение fired_direction
```

<a id="sym-2021209"></a>

## webrtc::TransceiverStableState::mid

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 53 · function

```
absl::optional<std::string> webrtc::TransceiverStableState::mid() const
```

AST · строки 53–53

```
53 Возвращает mid_
```

<a id="sym-2021210"></a>

## webrtc::TransceiverStableState::mline_index

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 54 · function

```
absl::optional<size_t> webrtc::TransceiverStableState::mline_index() const
```

AST · строки 54–54

```
54 Возвращает mline_index_
```

<a id="sym-2021211"></a>

## webrtc::TransceiverStableState::remote_stream_ids

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 55 · function

```
absl::optional<std::vector<std::string>> webrtc::TransceiverStableState::remote_stream_ids() const
```

AST · строки 55–57

```
56 Возвращает remote_stream_ids_
```

<a id="sym-2021212"></a>

## webrtc::TransceiverStableState::init_send_encodings

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 58 · function

```
absl::optional<std::vector<RtpEncodingParameters>> webrtc::TransceiverStableState::init_send_encodings() const
```

AST · строки 58–61

```
60 Возвращает init_send_encodings_
```

<a id="sym-2021213"></a>

## webrtc::TransceiverStableState::has_m_section

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 62 · function

```
bool webrtc::TransceiverStableState::has_m_section() const
```

AST · строки 62–62

```
62 Возвращает has_m_section_
```

<a id="sym-2021214"></a>

## webrtc::TransceiverStableState::newly_created

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 63 · function

```
bool webrtc::TransceiverStableState::newly_created() const
```

AST · строки 63–63

```
63 Возвращает newly_created_
```

<a id="sym-2021215"></a>

## webrtc::TransceiverStableState::did_set_fired_direction

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 64 · function

```
bool webrtc::TransceiverStableState::did_set_fired_direction() const
```

Возвращает результат fired_direction_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает fired_direction_.has_value()
```

<a id="sym-2021216"></a>

## webrtc::TransceiverStableState::fired_direction

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 67 · function

```
absl::optional<RtpTransceiverDirection> webrtc::TransceiverStableState::fired_direction() const
```

AST · строки 67–70

```
68 Вызывает RTC_DCHECK(did_set_fired_direction())
69 Возвращает fired_direction_.value()
```

<a id="sym-2021217"></a>

## webrtc::TransceiverList::List

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 99 · function

```
std::vector<RtpTransceiverProxyRefPtr> webrtc::TransceiverList::List() const
```

AST · строки 99–102

```
100 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
101 Возвращает transceivers_
```

<a id="sym-2021218"></a>

## webrtc::TransceiverList::UnsafeList

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 105 · function

```
std::vector<RtpTransceiverProxyRefPtr> webrtc::TransceiverList::UnsafeList() const
```

AST · строки 105–107

```
106 Возвращает transceivers_
```

<a id="sym-2021219"></a>

## webrtc::TransceiverList::ListInternal

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 112 · prototype

```
std::vector<RtpTransceiver * > webrtc::TransceiverList::ListInternal() const
```

Комментарий исходника

```
Returns a list of the internal() pointers of the currently active list
of transceivers. These raw pointers are not thread-safe, so need to
be consumed on the same thread.
```

<a id="sym-2021220"></a>

## webrtc::TransceiverList::Add

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 114 · function

```
void webrtc::TransceiverList::Add(RtpTransceiverProxyRefPtr transceiver)
```

AST · строки 114–117

```
115 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
116 Вызывает transceivers_.push_back(transceiver)
```

<a id="sym-2021221"></a>

## webrtc::TransceiverList::Remove

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 118 · function

```
void webrtc::TransceiverList::Remove(RtpTransceiverProxyRefPtr transceiver)
```

AST · строки 118–123

```
119 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
120 Вызывает transceivers_.erase( std::remove(transceivers_.begin(), transceivers_.end(), transceiver), transceivers_.end())
```

<a id="sym-2021222"></a>

## webrtc::TransceiverList::FindBySender

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 124 · prototype

```
RtpTransceiverProxyRefPtr webrtc::TransceiverList::FindBySender(rtc::scoped_refptr<RtpSenderInterface> sender) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021223"></a>

## webrtc::TransceiverList::FindByMid

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 126 · prototype

```
RtpTransceiverProxyRefPtr webrtc::TransceiverList::FindByMid(const std::string & mid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021224"></a>

## webrtc::TransceiverList::FindByMLineIndex

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 127 · prototype

```
RtpTransceiverProxyRefPtr webrtc::TransceiverList::FindByMLineIndex(size_t mline_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021225"></a>

## webrtc::TransceiverList::StableState

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 130 · function

```
TransceiverStableState * webrtc::TransceiverList::StableState(RtpTransceiverProxyRefPtr transceiver)
```

AST · строки 130–133

```
131 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
132 Возвращает &(transceiver_stable_states_by_transceivers_[transceiver])
```

<a id="sym-2021226"></a>

## webrtc::TransceiverList::DiscardStableStates

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 135 · function

```
void webrtc::TransceiverList::DiscardStableStates()
```

AST · строки 135–138

```
136 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
137 Вызывает transceiver_stable_states_by_transceivers_.clear()
```

<a id="sym-2021227"></a>

## webrtc::TransceiverList::StableStates

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 140 · function

```
std::map<RtpTransceiverProxyRefPtr,TransceiverStableState> & webrtc::TransceiverList::StableStates()
```

Границы Ctags · строки 140–143

```
141 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
142 Возвращает transceiver_stable_states_by_transceivers_
```

<a id="sym-2021228"></a>

## webrtc::TransceiverList::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 154 · prototype

```
std::map<RtpTransceiverProxyRefPtr,TransceiverStableState> transceiver_stable_states_by_transceivers_ webrtc::TransceiverList::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021229"></a>

## webrtc::TransceiverList::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/transceiver_list.h, строка 157 · prototype

```
std::map<RtpTransceiverProxyRefPtr,std::vector<std::string>> remote_stream_ids_by_transceivers_ webrtc::TransceiverList::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021230"></a>

## cricket::TransportChannelStats::TransportChannelStats

Source/ThirdParty/WebRTC/5414/Include/pc/transport_stats.h, строка 26 · prototype

```
cricket::TransportChannelStats::TransportChannelStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021231"></a>

## cricket::TransportChannelStats::TransportChannelStats

Source/ThirdParty/WebRTC/5414/Include/pc/transport_stats.h, строка 27 · prototype

```
cricket::TransportChannelStats::TransportChannelStats(const TransportChannelStats &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021232"></a>

## cricket::TransportChannelStats::~TransportChannelStats

Source/ThirdParty/WebRTC/5414/Include/pc/transport_stats.h, строка 28 · prototype

```
cricket::TransportChannelStats::~TransportChannelStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021233"></a>

## webrtc::UsagePattern::NoteUsageEvent

Source/ThirdParty/WebRTC/5414/Include/pc/usage_pattern.h, строка 69 · prototype

```
void webrtc::UsagePattern::NoteUsageEvent(UsageEvent event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021234"></a>

## webrtc::UsagePattern::ReportUsagePattern

Source/ThirdParty/WebRTC/5414/Include/pc/usage_pattern.h, строка 70 · prototype

```
void webrtc::UsagePattern::ReportUsagePattern(PeerConnectionObserver * observer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021235"></a>

## cricket::UsedIds::UsedIds

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 25 · function

```
cricket::UsedIds::UsedIds(int min_allowed_id,int max_allowed_id)
```

AST · строки 25–28

```
26 Инициализирует — : min_allowed_id_(min_allowed_id), max_allowed_id_(max_allowed_id), next_id_(max_allowed_id)
28 Пустое тело функции.
```

<a id="sym-2021236"></a>

## cricket::UsedIds::~UsedIds

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 29 · function

```
cricket::UsedIds::~UsedIds()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-2021237"></a>

## cricket::UsedIds::FindAndSetIdUsed

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 36 · function

```
void cricket::UsedIds::FindAndSetIdUsed(std::vector<Id> * ids)
```

AST · строки 36–40

```
37 Перебор — for (const Id& id : *ids)
38   Вызывает FindAndSetIdUsed(&id)
```

<a id="sym-2021238"></a>

## cricket::UsedIds::FindAndSetIdUsed

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 43 · function

```
void cricket::UsedIds::FindAndSetIdUsed(IdStruct * idstruct)
```

AST · строки 43–59

```
44 Объявляет — const int original_id = idstruct->id;
45 Объявляет — int new_id = idstruct->id;
47 Если (original_id > max_allowed_id_ || original_id < min_allowed_id_)
50   Завершает вызов без значения
53 Если (IsIdUsed(original_id))
54   Записывает в new_id значение FindUnusedId()
56   Записывает в idstruct->id значение new_id
58 Вызывает SetIdUsed(new_id)
```

<a id="sym-2021239"></a>

## cricket::UsedIds::IsIdUsed

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 62 · function

```
bool cricket::UsedIds::IsIdUsed(int new_id)
```

AST · строки 62–64

```
63 Возвращает id_set_.find(new_id) != id_set_.end()
```

<a id="sym-2021240"></a>

## cricket::UsedIds::FindUnusedId

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 73 · function

```
int cricket::UsedIds::FindUnusedId()
```

AST · строки 73–79

```
74 Цикл с условием — while (IsIdUsed(next_id_) && next_id_ >= min_allowed_id_)
75   Операция — --next_id_
77 Вызывает RTC_DCHECK(next_id_ >= min_allowed_id_)
78 Возвращает next_id_
```

<a id="sym-2021241"></a>

## cricket::UsedIds::SetIdUsed

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 81 · function

```
void cricket::UsedIds::SetIdUsed(int new_id)
```

AST · строки 81–86

```
82 Вызывает RTC_DCHECK(new_id >= min_allowed_id_)
83 Вызывает RTC_DCHECK(new_id <= max_allowed_id_)
84 Вызывает RTC_DCHECK(!IsIdUsed(new_id))
85 Вызывает id_set_.insert(new_id)
```

<a id="sym-2021242"></a>

## cricket::UsedPayloadTypes::UsedPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 95 · function

```
cricket::UsedPayloadTypes::UsedPayloadTypes()
```

AST · строки 95–97

```
96 Инициализирует — : UsedIds<Codec>(kFirstDynamicPayloadTypeLowerRange, kLastDynamicPayloadTypeUpperRange)
97 Пустое тело функции.
```

<a id="sym-2021243"></a>

## cricket::UsedPayloadTypes::IsIdUsed

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 100 · function

```
bool cricket::UsedPayloadTypes::IsIdUsed(int new_id)
```

AST · строки 100–106

```
102 Если (new_id > kLastDynamicPayloadTypeLowerRange && new_id < kFirstDynamicPayloadTypeUpperRange)
104   Возвращает true
105 Возвращает UsedIds<Codec>::IsIdUsed(new_id)
```

<a id="sym-2021244"></a>

## cricket::UsedRtpHeaderExtensionIds::UsedRtpHeaderExtensionIds

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 128 · function

```
cricket::UsedRtpHeaderExtensionIds::UsedRtpHeaderExtensionIds(IdDomain id_domain)
```

AST · строки 128–136

```
129 Инициализирует — : UsedIds<webrtc::RtpExtension>( webrtc::RtpExtension::kMinId, id_domain == IdDomain::kTwoByteAllowed ? webrtc::RtpExtension::kMaxId : webrtc::RtpExtension::kOneByteHeaderExtensionMaxId), id_domain_(id_domain), next_extension_id_(webrtc::RtpExtension::kOneByteHeaderExtensionMaxId)
135 Пустое тело функции.
```

<a id="sym-2021245"></a>

## cricket::UsedRtpHeaderExtensionIds::FindUnusedId

Source/ThirdParty/WebRTC/5414/Include/pc/used_ids.h, строка 144 · function

```
int cricket::UsedRtpHeaderExtensionIds::FindUnusedId()
```

AST · строки 144–174

```
145 Если (next_extension_id_ <= webrtc::RtpExtension::kOneByteHeaderExtensionMaxId)
149   Цикл с условием — while (IsIdUsed(next_extension_id_) && next_extension_id_ >= min_allowed_id_)
151     Операция — --next_extension_id_
155 Если (id_domain_ == IdDomain::kTwoByteAllowed)
156   Если (next_extension_id_ < min_allowed_id_)
159     Записывает в next_extension_id_ значение webrtc::RtpExtension::kOneByteHeaderExtensionMaxId + 1
163   Если (next_extension_id_ > webrtc::RtpExtension::kOneByteHeaderExtensionMaxId)
165     Цикл с условием — while (IsIdUsed(next_extension_id_) && next_extension_id_ <= max_allowed_id_)
167       Операция — ++next_extension_id_
171 Вызывает RTC_DCHECK(next_extension_id_ >= min_allowed_id_)
172 Вызывает RTC_DCHECK(next_extension_id_ <= max_allowed_id_)
173 Возвращает next_extension_id_
```

<a id="sym-2021246"></a>

## webrtc::VideoRtpReceiver::VideoRtpReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 49 · prototype

```
webrtc::VideoRtpReceiver::VideoRtpReceiver(rtc::Thread * worker_thread,std::string receiver_id,std::vector<std::string> streams_ids)
```

Комментарий исходника

```
An SSRC of 0 will create a receiver that will match the first SSRC it
sees. Must be called on signaling thread.
```

<a id="sym-2021247"></a>

## webrtc::VideoRtpReceiver::VideoRtpReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 54 · prototype

```
webrtc::VideoRtpReceiver::VideoRtpReceiver(rtc::Thread * worker_thread,const std::string & receiver_id,const std::vector<rtc::scoped_refptr<MediaStreamInterface>> & streams)
```

Комментарий исходника

```
TODO(hbos): Remove this when streams() is removed.
https://crbug.com/webrtc/9480
```

<a id="sym-2021248"></a>

## webrtc::VideoRtpReceiver::~VideoRtpReceiver

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 59 · prototype

```
webrtc::VideoRtpReceiver::~VideoRtpReceiver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021249"></a>

## webrtc::VideoRtpReceiver::video_track

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 61 · function

```
rtc::scoped_refptr<VideoTrackInterface> webrtc::VideoRtpReceiver::video_track() const
```

AST · строки 61–61

```
61 Возвращает track_
```

<a id="sym-2021250"></a>

## webrtc::VideoRtpReceiver::track

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 64 · function

```
rtc::scoped_refptr<MediaStreamTrackInterface> webrtc::VideoRtpReceiver::track() const
```

AST · строки 64–66

```
65 Возвращает track_
```

<a id="sym-2021251"></a>

## webrtc::VideoRtpReceiver::dtls_transport

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 67 · prototype

```
rtc::scoped_refptr<DtlsTransportInterface> webrtc::VideoRtpReceiver::dtls_transport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021252"></a>

## webrtc::VideoRtpReceiver::stream_ids

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 68 · prototype

```
std::vector<std::string> webrtc::VideoRtpReceiver::stream_ids() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021253"></a>

## webrtc::VideoRtpReceiver::streams

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 69 · prototype

```
std::vector<rtc::scoped_refptr<MediaStreamInterface>> webrtc::VideoRtpReceiver::streams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021254"></a>

## webrtc::VideoRtpReceiver::media_type

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 71 · function

```
cricket::MediaType webrtc::VideoRtpReceiver::media_type() const
```

AST · строки 71–73

```
72 Возвращает cricket::MEDIA_TYPE_VIDEO
```

<a id="sym-2021255"></a>

## webrtc::VideoRtpReceiver::id

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 75 · function

```
std::string webrtc::VideoRtpReceiver::id() const
```

AST · строки 75–75

```
75 Возвращает id_
```

<a id="sym-2021256"></a>

## webrtc::VideoRtpReceiver::GetParameters

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 77 · prototype

```
RtpParameters webrtc::VideoRtpReceiver::GetParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021257"></a>

## webrtc::VideoRtpReceiver::SetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 79 · prototype

```
void webrtc::VideoRtpReceiver::SetFrameDecryptor(rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021258"></a>

## webrtc::VideoRtpReceiver::GetFrameDecryptor

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 82 · prototype

```
rtc::scoped_refptr<FrameDecryptorInterface> webrtc::VideoRtpReceiver::GetFrameDecryptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021259"></a>

## webrtc::VideoRtpReceiver::SetDepacketizerToDecoderFrameTransformer

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 85 · prototype

```
void webrtc::VideoRtpReceiver::SetDepacketizerToDecoderFrameTransformer(rtc::scoped_refptr<FrameTransformerInterface> frame_transformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021260"></a>

## webrtc::VideoRtpReceiver::Stop

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 89 · prototype

```
void webrtc::VideoRtpReceiver::Stop()
```

Комментарий исходника

```
RtpReceiverInternal implementation.
```

<a id="sym-2021261"></a>

## webrtc::VideoRtpReceiver::SetupMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 90 · prototype

```
void webrtc::VideoRtpReceiver::SetupMediaChannel(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021262"></a>

## webrtc::VideoRtpReceiver::SetupUnsignaledMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 91 · prototype

```
void webrtc::VideoRtpReceiver::SetupUnsignaledMediaChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021263"></a>

## webrtc::VideoRtpReceiver::ssrc

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 92 · prototype

```
uint32_t webrtc::VideoRtpReceiver::ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021264"></a>

## webrtc::VideoRtpReceiver::NotifyFirstPacketReceived

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 93 · prototype

```
void webrtc::VideoRtpReceiver::NotifyFirstPacketReceived()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021265"></a>

## webrtc::VideoRtpReceiver::set_stream_ids

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 94 · prototype

```
void webrtc::VideoRtpReceiver::set_stream_ids(std::vector<std::string> stream_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021266"></a>

## webrtc::VideoRtpReceiver::set_transport

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 95 · prototype

```
void webrtc::VideoRtpReceiver::set_transport(rtc::scoped_refptr<DtlsTransportInterface> dtls_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021267"></a>

## webrtc::VideoRtpReceiver::SetStreams

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 97 · prototype

```
void webrtc::VideoRtpReceiver::SetStreams(const std::vector<rtc::scoped_refptr<MediaStreamInterface>> & streams)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021268"></a>

## webrtc::VideoRtpReceiver::SetObserver

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 100 · prototype

```
void webrtc::VideoRtpReceiver::SetObserver(RtpReceiverObserverInterface * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021269"></a>

## webrtc::VideoRtpReceiver::SetJitterBufferMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 102 · prototype

```
void webrtc::VideoRtpReceiver::SetJitterBufferMinimumDelay(absl::optional<double> delay_seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021270"></a>

## webrtc::VideoRtpReceiver::SetMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 105 · prototype

```
void webrtc::VideoRtpReceiver::SetMediaChannel(cricket::MediaChannel * media_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021271"></a>

## webrtc::VideoRtpReceiver::AttachmentId

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 107 · function

```
int webrtc::VideoRtpReceiver::AttachmentId() const
```

AST · строки 107–107

```
107 Возвращает attachment_id_
```

<a id="sym-2021272"></a>

## webrtc::VideoRtpReceiver::GetSources

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 109 · prototype

```
std::vector<RtpSource> webrtc::VideoRtpReceiver::GetSources() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021273"></a>

## webrtc::VideoRtpReceiver::SetupMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 113 · prototype

```
void webrtc::VideoRtpReceiver::SetupMediaChannel(absl::optional<uint32_t> ssrc,cricket::MediaChannel * media_channel)
```

Комментарий исходника

```
Combines SetMediaChannel, SetupMediaChannel and
SetupUnsignaledMediaChannel.
```

<a id="sym-2021274"></a>

## webrtc::VideoRtpReceiver::RestartMediaChannel

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 117 · prototype

```
void webrtc::VideoRtpReceiver::RestartMediaChannel(absl::optional<uint32_t> ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021275"></a>

## webrtc::VideoRtpReceiver::RestartMediaChannel_w

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 119 · prototype

```
void webrtc::VideoRtpReceiver::RestartMediaChannel_w(absl::optional<uint32_t> ssrc,MediaSourceInterface::SourceState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021276"></a>

## webrtc::VideoRtpReceiver::SetSink

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 122 · prototype

```
void webrtc::VideoRtpReceiver::SetSink(rtc::VideoSinkInterface<VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021277"></a>

## webrtc::VideoRtpReceiver::SetMediaChannel_w

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 124 · prototype

```
void webrtc::VideoRtpReceiver::SetMediaChannel_w(cricket::MediaChannel * media_channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021278"></a>

## webrtc::VideoRtpReceiver::OnGenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 128 · prototype

```
void webrtc::VideoRtpReceiver::OnGenerateKeyFrame()
```

Комментарий исходника

```
VideoRtpTrackSource::Callback
```

<a id="sym-2021279"></a>

## webrtc::VideoRtpReceiver::OnEncodedSinkEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 129 · prototype

```
void webrtc::VideoRtpReceiver::OnEncodedSinkEnabled(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021280"></a>

## webrtc::VideoRtpReceiver::SetEncodedSinkEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 131 · prototype

```
void webrtc::VideoRtpReceiver::SetEncodedSinkEnabled(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021281"></a>

## webrtc::VideoRtpReceiver::SourceCallback::SourceCallback

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 135 · function

```
webrtc::VideoRtpReceiver::SourceCallback::SourceCallback(VideoRtpReceiver * receiver)
```

AST · строки 135–135

```
135 Инициализирует — : receiver_(receiver)
135 Пустое тело функции.
```

<a id="sym-2021282"></a>

## webrtc::VideoRtpReceiver::SourceCallback::~SourceCallback

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 136 · prototype

```
webrtc::VideoRtpReceiver::SourceCallback::~SourceCallback()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021283"></a>

## webrtc::VideoRtpReceiver::SourceCallback::OnGenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 139 · function

```
void webrtc::VideoRtpReceiver::SourceCallback::OnGenerateKeyFrame()
```

Передаёт управление receiver_->OnGenerateKeyFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–139

```
139 Вызывает receiver_->OnGenerateKeyFrame()
```

<a id="sym-2021284"></a>

## webrtc::VideoRtpReceiver::SourceCallback::OnEncodedSinkEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 140 · function

```
void webrtc::VideoRtpReceiver::SourceCallback::OnEncodedSinkEnabled(bool enable)
```

Передаёт управление receiver_->OnEncodedSinkEnabled с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 140–142

```
141 Вызывает receiver_->OnEncodedSinkEnabled(enable)
```

<a id="sym-2021285"></a>

## webrtc::VideoRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 151 · prototype

```
cricket::VideoMediaChannel * media_channel_ webrtc::VideoRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021286"></a>

## webrtc::VideoRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 153 · prototype

```
absl::optional<uint32_t> ssrc_ webrtc::VideoRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021287"></a>

## webrtc::VideoRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 166 · prototype

```
rtc::scoped_refptr<FrameDecryptorInterface> frame_decryptor_ webrtc::VideoRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021288"></a>

## webrtc::VideoRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 170 · prototype

```
rtc::scoped_refptr<FrameTransformerInterface> frame_transformer_ webrtc::VideoRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021289"></a>

## webrtc::VideoRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 173 · prototype

```
JitterBufferDelay delay_ webrtc::VideoRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Stores the minimum jitter buffer delay. Handles caching cases
if `SetJitterBufferMinimumDelay` is called before start.
```

<a id="sym-2021290"></a>

## webrtc::VideoRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 177 · prototype

```
bool saved_generate_keyframe_ webrtc::VideoRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Records if we should generate a keyframe when `media_channel_` gets set up
or switched.
```

<a id="sym-2021291"></a>

## webrtc::VideoRtpReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_receiver.h, строка 178 · prototype

```
bool saved_encoded_sink_enabled_ webrtc::VideoRtpReceiver::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021292"></a>

## webrtc::VideoRtpTrackSource::Callback::~Callback

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 34 · prototype

```
webrtc::VideoRtpTrackSource::Callback::~Callback()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021293"></a>

## webrtc::VideoRtpTrackSource::Callback::OnGenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 37 · prototype

```
void webrtc::VideoRtpTrackSource::Callback::OnGenerateKeyFrame()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021294"></a>

## webrtc::VideoRtpTrackSource::Callback::OnEncodedSinkEnabled

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 42 · prototype

```
void webrtc::VideoRtpTrackSource::Callback::OnEncodedSinkEnabled(bool enable)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021295"></a>

## webrtc::VideoRtpTrackSource::VideoRtpTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 45 · prototype

```
webrtc::VideoRtpTrackSource::VideoRtpTrackSource(Callback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021296"></a>

## webrtc::VideoRtpTrackSource::VideoRtpTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 47 · prototype

```
webrtc::VideoRtpTrackSource::VideoRtpTrackSource(const VideoRtpTrackSource &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021297"></a>

## webrtc::VideoRtpTrackSource::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 48 · prototype

```
VideoRtpTrackSource & webrtc::VideoRtpTrackSource::operator =(const VideoRtpTrackSource &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021298"></a>

## webrtc::VideoRtpTrackSource::ClearCallback

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 53 · prototype

```
void webrtc::VideoRtpTrackSource::ClearCallback()
```

Комментарий исходника

```
Call before the object implementing Callback finishes it's destructor. No
more callbacks will be fired after completion. Must be called on the
worker thread
```

<a id="sym-2021299"></a>

## webrtc::VideoRtpTrackSource::BroadcastRecordableEncodedFrame

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 57 · prototype

```
void webrtc::VideoRtpTrackSource::BroadcastRecordableEncodedFrame(const RecordableEncodedFrame & frame) const
```

Комментарий исходника

```
Call to broadcast an encoded frame to registered sinks.
This method can be called on any thread or queue.
```

<a id="sym-2021300"></a>

## webrtc::VideoRtpTrackSource::source

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 61 · prototype

```
rtc::VideoSourceInterface<VideoFrame> * webrtc::VideoRtpTrackSource::source()
```

Комментарий исходника

```
VideoTrackSource
```

<a id="sym-2021301"></a>

## webrtc::VideoRtpTrackSource::sink

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 62 · prototype

```
rtc::VideoSinkInterface<VideoFrame> * webrtc::VideoRtpTrackSource::sink()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021302"></a>

## webrtc::VideoRtpTrackSource::SupportsEncodedOutput

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 65 · prototype

```
bool webrtc::VideoRtpTrackSource::SupportsEncodedOutput() const
```

Комментарий исходника

```
Returns true. This method can be called on any thread.
```

<a id="sym-2021303"></a>

## webrtc::VideoRtpTrackSource::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 68 · prototype

```
void webrtc::VideoRtpTrackSource::GenerateKeyFrame()
```

Комментарий исходника

```
Generates a key frame. Must be called on the worker thread.
```

<a id="sym-2021304"></a>

## webrtc::VideoRtpTrackSource::AddEncodedSink

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 71 · prototype

```
void webrtc::VideoRtpTrackSource::AddEncodedSink(rtc::VideoSinkInterface<RecordableEncodedFrame> * sink)
```

Комментарий исходника

```
Adds an encoded sink. Must be called on the worker thread.
```

<a id="sym-2021305"></a>

## webrtc::VideoRtpTrackSource::RemoveEncodedSink

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 75 · prototype

```
void webrtc::VideoRtpTrackSource::RemoveEncodedSink(rtc::VideoSinkInterface<RecordableEncodedFrame> * sink)
```

Комментарий исходника

```
Removes an encoded sink. Must be called on the worker thread.
```

<a id="sym-2021306"></a>

## webrtc::VideoRtpTrackSource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 86 · prototype

```
std::vector<rtc::VideoSinkInterface<RecordableEncodedFrame> * > encoded_sinks_ webrtc::VideoRtpTrackSource::RTC_GUARDED_BY(mu_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021307"></a>

## webrtc::VideoRtpTrackSource::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_rtp_track_source.h, строка 87 · prototype

```
Callback * callback_ webrtc::VideoRtpTrackSource::RTC_GUARDED_BY(worker_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021308"></a>

## webrtc::VideoTrack::Create

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 40 · prototype

```
rtc::scoped_refptr<VideoTrack> webrtc::VideoTrack::Create(absl::string_view label,rtc::scoped_refptr<VideoTrackSourceInterface> source,rtc::Thread * worker_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021309"></a>

## webrtc::VideoTrack::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 45 · prototype

```
void webrtc::VideoTrack::AddOrUpdateSink(rtc::VideoSinkInterface<VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021310"></a>

## webrtc::VideoTrack::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 47 · prototype

```
void webrtc::VideoTrack::RemoveSink(rtc::VideoSinkInterface<VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021311"></a>

## webrtc::VideoTrack::RequestRefreshFrame

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 48 · prototype

```
void webrtc::VideoTrack::RequestRefreshFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021312"></a>

## webrtc::VideoTrack::GetSource

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 49 · prototype

```
VideoTrackSourceInterface * webrtc::VideoTrack::GetSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021313"></a>

## webrtc::VideoTrack::content_hint

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 51 · prototype

```
ContentHint webrtc::VideoTrack::content_hint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021314"></a>

## webrtc::VideoTrack::set_content_hint

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 52 · prototype

```
void webrtc::VideoTrack::set_content_hint(ContentHint hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021315"></a>

## webrtc::VideoTrack::set_enabled

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 53 · prototype

```
bool webrtc::VideoTrack::set_enabled(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021316"></a>

## webrtc::VideoTrack::enabled

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 54 · prototype

```
bool webrtc::VideoTrack::enabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021317"></a>

## webrtc::VideoTrack::state

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 55 · prototype

```
MediaStreamTrackInterface::TrackState webrtc::VideoTrack::state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021318"></a>

## webrtc::VideoTrack::kind

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 56 · prototype

```
std::string webrtc::VideoTrack::kind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021319"></a>

## webrtc::VideoTrack::GetSourceInternal

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 59 · prototype

```
VideoTrackSourceInterface * webrtc::VideoTrack::GetSourceInternal() const
```

Комментарий исходника

```
Direct access to the non-proxied source object for internal implementation.
```

<a id="sym-2021320"></a>

## webrtc::VideoTrack::VideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 62 · prototype

```
webrtc::VideoTrack::VideoTrack(absl::string_view id,rtc::scoped_refptr<VideoTrackSourceProxyWithInternal<VideoTrackSourceInterface>> source,rtc::Thread * worker_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021321"></a>

## webrtc::VideoTrack::~VideoTrack

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 67 · prototype

```
webrtc::VideoTrack::~VideoTrack()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021322"></a>

## webrtc::VideoTrack::OnChanged

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 71 · prototype

```
void webrtc::VideoTrack::OnChanged()
```

Комментарий исходника

```
Implements ObserverInterface. Observes `video_source_` state.
```

<a id="sym-2021323"></a>

## webrtc::VideoTrack::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/pc/video_track.h, строка 83 · prototype

```
bool enabled_w_ webrtc::VideoTrack::RTC_GUARDED_BY(worker_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Cached `enabled` state for the worker thread. This is kept in sync with
the state maintained on the signaling thread via set_enabled() but can
be queried without blocking on the worker thread by callers that don't
use an api proxy to call the `enabled()` method.
```

<a id="sym-2021324"></a>

## webrtc::VideoTrackSource::VideoTrackSource

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 34 · prototype

```
webrtc::VideoTrackSource::VideoTrackSource(bool remote)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021325"></a>

## webrtc::VideoTrackSource::SetState

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 35 · prototype

```
void webrtc::VideoTrackSource::SetState(SourceState new_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021326"></a>

## webrtc::VideoTrackSource::state

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 37 · function

```
SourceState webrtc::VideoTrackSource::state() const
```

AST · строки 37–40

```
38 Вызывает RTC_DCHECK_RUN_ON(&signaling_thread_checker_)
39 Возвращает state_
```

<a id="sym-2021327"></a>

## webrtc::VideoTrackSource::remote

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 41 · function

```
bool webrtc::VideoTrackSource::remote() const
```

AST · строки 41–41

```
41 Возвращает remote_
```

<a id="sym-2021328"></a>

## webrtc::VideoTrackSource::is_screencast

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 43 · function

```
bool webrtc::VideoTrackSource::is_screencast() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-2021329"></a>

## webrtc::VideoTrackSource::needs_denoising

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 44 · function

```
absl::optional<bool> webrtc::VideoTrackSource::needs_denoising() const
```

AST · строки 44–46

```
45 Возвращает absl::nullopt
```

<a id="sym-2021330"></a>

## webrtc::VideoTrackSource::GetStats

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 48 · function

```
bool webrtc::VideoTrackSource::GetStats(Stats * stats)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-2021331"></a>

## webrtc::VideoTrackSource::AddOrUpdateSink

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 50 · prototype

```
void webrtc::VideoTrackSource::AddOrUpdateSink(rtc::VideoSinkInterface<VideoFrame> * sink,const rtc::VideoSinkWants & wants)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021332"></a>

## webrtc::VideoTrackSource::RemoveSink

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 52 · prototype

```
void webrtc::VideoTrackSource::RemoveSink(rtc::VideoSinkInterface<VideoFrame> * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021333"></a>

## webrtc::VideoTrackSource::SupportsEncodedOutput

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 54 · function

```
bool webrtc::VideoTrackSource::SupportsEncodedOutput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-2021334"></a>

## webrtc::VideoTrackSource::GenerateKeyFrame

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 55 · function

```
void webrtc::VideoTrackSource::GenerateKeyFrame()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-2021335"></a>

## webrtc::VideoTrackSource::AddEncodedSink

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 56 · function

```
void webrtc::VideoTrackSource::AddEncodedSink(rtc::VideoSinkInterface<RecordableEncodedFrame> * sink)
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-2021336"></a>

## webrtc::VideoTrackSource::RemoveEncodedSink

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 58 · function

```
void webrtc::VideoTrackSource::RemoveEncodedSink(rtc::VideoSinkInterface<RecordableEncodedFrame> * sink)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-2021337"></a>

## webrtc::VideoTrackSource::source

Source/ThirdParty/WebRTC/5414/Include/pc/video_track_source.h, строка 62 · prototype

```
rtc::VideoSourceInterface<VideoFrame> * webrtc::VideoTrackSource::source()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021338"></a>

## webrtc::SdpSerialize

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_sdp.h, строка 54 · prototype

```
std::string webrtc::SdpSerialize(const JsepSessionDescription & jdesc)
```

Комментарий исходника

```
Serializes the passed in JsepSessionDescription.
Serialize SessionDescription including candidates if
JsepSessionDescription has candidates.
jdesc - The JsepSessionDescription object to be serialized.
unified_plan_sdp - If set to true, include "a=msid" lines where appropriate.
return - SDP string serialized from the arguments.
```

<a id="sym-2021339"></a>

## webrtc::SdpSerializeCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_sdp.h, строка 58 · prototype

```
std::string webrtc::SdpSerializeCandidate(const IceCandidateInterface & candidate)
```

Комментарий исходника

```
Serializes the passed in IceCandidateInterface to a SDP string.
candidate - The candidate to be serialized.
```

<a id="sym-2021340"></a>

## webrtc::SdpSerializeCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_sdp.h, строка 62 · prototype

```
RTC_EXPORT std::string webrtc::SdpSerializeCandidate(const cricket::Candidate & candidate)
```

Комментарий исходника

```
Serializes a cricket Candidate.
candidate - The candidate to be serialized.
```

<a id="sym-2021341"></a>

## webrtc::SdpDeserialize

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_sdp.h, строка 70 · prototype

```
bool webrtc::SdpDeserialize(absl::string_view message,JsepSessionDescription * jdesc,SdpParseError * error)
```

Комментарий исходника

```
Deserializes the passed in SDP string to a JsepSessionDescription.
message - SDP string to be Deserialized.
jdesc - The JsepSessionDescription deserialized from the SDP string.
error - The detail error information when parsing fails.
return - true on success, false on failure.
```

<a id="sym-2021342"></a>

## webrtc::SdpDeserializeCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_sdp.h, строка 81 · prototype

```
RTC_EXPORT bool webrtc::SdpDeserializeCandidate(absl::string_view message,JsepIceCandidate * candidate,SdpParseError * error)
```

Комментарий исходника

```
Deserializes the passed in SDP string to one JsepIceCandidate.
The first line must be a=candidate line and only the first line will be
parsed.
message - The SDP string to be Deserialized.
candidates - The JsepIceCandidate from the SDP string.
error - The detail error information when parsing fails.
return - true on success, false on failure.
```

<a id="sym-2021343"></a>

## webrtc::SdpDeserializeCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_sdp.h, строка 93 · prototype

```
RTC_EXPORT bool webrtc::SdpDeserializeCandidate(absl::string_view transport_name,absl::string_view message,cricket::Candidate * candidate,SdpParseError * error)
```

Комментарий исходника

```
Deserializes the passed in SDP string to a cricket Candidate.
The first line must be a=candidate line and only the first line will be
parsed.
transport_name - The transport name (MID) of the candidate.
message - The SDP string to be deserialized.
candidate - The cricket Candidate from the SDP string.
error - The detail error information when parsing fails.
return - true on success, false on failure.
```

<a id="sym-2021344"></a>

## webrtc::ParseCandidate

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_sdp.h, строка 104 · prototype

```
RTC_EXPORT bool webrtc::ParseCandidate(absl::string_view message,cricket::Candidate * candidate,SdpParseError * error,bool is_raw)
```

Комментарий исходника

```
Parses `message` according to the grammar defined in RFC 5245, Section 15.1
and, if successful, stores the result in `candidate` and returns true.
If unsuccessful, returns false and stores error information in `error` if
`error` is not null.
If `is_raw` is false, `message` is expected to be prefixed with "a=".
If `is_raw` is true, no prefix is expected in `messaage`.
```

<a id="sym-2021345"></a>

## webrtc::WriteFmtpParameters

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_sdp.h, строка 113 · prototype

```
bool webrtc::WriteFmtpParameters(const cricket::CodecParameterMap & parameters,rtc::StringBuilder * os)
```

Комментарий исходника

```
Generates an FMTP line based on `parameters`. Please note that some
parameters are not considered to be part of the FMTP line, see the function
IsFmtpParam(). Returns true if the set of FMTP parameters is nonempty, false
otherwise.
```

<a id="sym-2021346"></a>

## webrtc::WebRtcSessionDescriptionFactory::WebRtcSessionDescriptionFactory

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 47 · prototype

```
webrtc::WebRtcSessionDescriptionFactory::WebRtcSessionDescriptionFactory(ConnectionContext * context,const SdpStateProvider * sdp_info,const std::string & session_id,bool dtls_enabled,std::unique_ptr<rtc::RTCCertificateGeneratorInterface> cert_generator,rtc::scoped_refptr<rtc::RTCCertificate> certificate,std::function<void (const rtc::scoped_refptr<rtc::RTCCertificate> &)> on_certificate_ready,const FieldTrialsView & field_trials)
```

Комментарий исходника

```
Can specify either a `cert_generator` or `certificate` to enable DTLS. If
a certificate generator is given, starts generating the certificate
asynchronously. If a certificate is given, will use that for identifying
over DTLS. If neither is specified, DTLS is disabled.
```

<a id="sym-2021347"></a>

## webrtc::WebRtcSessionDescriptionFactory::~WebRtcSessionDescriptionFactory

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 57 · prototype

```
webrtc::WebRtcSessionDescriptionFactory::~WebRtcSessionDescriptionFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021348"></a>

## webrtc::WebRtcSessionDescriptionFactory::WebRtcSessionDescriptionFactory

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 59 · prototype

```
webrtc::WebRtcSessionDescriptionFactory::WebRtcSessionDescriptionFactory(const WebRtcSessionDescriptionFactory &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021349"></a>

## webrtc::WebRtcSessionDescriptionFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 61 · prototype

```
WebRtcSessionDescriptionFactory & webrtc::WebRtcSessionDescriptionFactory::operator =(const WebRtcSessionDescriptionFactory &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021350"></a>

## webrtc::WebRtcSessionDescriptionFactory::CopyCandidatesFromSessionDescription

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 64 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::CopyCandidatesFromSessionDescription(const SessionDescriptionInterface * source_desc,const std::string & content_name,SessionDescriptionInterface * dest_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021351"></a>

## webrtc::WebRtcSessionDescriptionFactory::CreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 69 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::CreateOffer(CreateSessionDescriptionObserver * observer,const PeerConnectionInterface::RTCOfferAnswerOptions & options,const cricket::MediaSessionOptions & session_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021352"></a>

## webrtc::WebRtcSessionDescriptionFactory::CreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 73 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::CreateAnswer(CreateSessionDescriptionObserver * observer,const cricket::MediaSessionOptions & session_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021353"></a>

## webrtc::WebRtcSessionDescriptionFactory::SetSdesPolicy

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 76 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::SetSdesPolicy(cricket::SecurePolicy secure_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021354"></a>

## webrtc::WebRtcSessionDescriptionFactory::SdesPolicy

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 77 · prototype

```
cricket::SecurePolicy webrtc::WebRtcSessionDescriptionFactory::SdesPolicy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021355"></a>

## webrtc::WebRtcSessionDescriptionFactory::set_enable_encrypted_rtp_header_extensions

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 79 · function

```
void webrtc::WebRtcSessionDescriptionFactory::set_enable_encrypted_rtp_header_extensions(bool enable)
```

Передаёт управление session_desc_factory_.set_enable_encrypted_rtp_header_extensions с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает session_desc_factory_.set_enable_encrypted_rtp_header_extensions(enable)
```

<a id="sym-2021356"></a>

## webrtc::WebRtcSessionDescriptionFactory::set_is_unified_plan

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 83 · function

```
void webrtc::WebRtcSessionDescriptionFactory::set_is_unified_plan(bool is_unified_plan)
```

Передаёт управление session_desc_factory_.set_is_unified_plan с аргументами is_unified_plan. Сам вызов записан как отдельная инструкция.

AST · строки 83–85

```
84 Вызывает session_desc_factory_.set_is_unified_plan(is_unified_plan)
```

<a id="sym-2021357"></a>

## webrtc::WebRtcSessionDescriptionFactory::waiting_for_certificate_for_testing

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 88 · function

```
bool webrtc::WebRtcSessionDescriptionFactory::waiting_for_certificate_for_testing() const
```

Результат определяет оператор == для левого операнда certificate_request_state_ и правого операнда CERTIFICATE_WAITING.

AST · строки 88–90

```
89 Возвращает certificate_request_state_ == CERTIFICATE_WAITING
```

<a id="sym-2021358"></a>

## webrtc::WebRtcSessionDescriptionFactory::CreateSessionDescriptionRequest::CreateSessionDescriptionRequest

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 106 · function

```
webrtc::WebRtcSessionDescriptionFactory::CreateSessionDescriptionRequest::CreateSessionDescriptionRequest(Type type,CreateSessionDescriptionObserver * observer,const cricket::MediaSessionOptions & options)
```

AST · строки 106–109

```
109 Инициализирует — : type(type), observer(observer), options(options)
109 Пустое тело функции.
```

<a id="sym-2021359"></a>

## webrtc::WebRtcSessionDescriptionFactory::InternalCreateOffer

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 116 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::InternalCreateOffer(CreateSessionDescriptionRequest request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021360"></a>

## webrtc::WebRtcSessionDescriptionFactory::InternalCreateAnswer

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 117 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::InternalCreateAnswer(CreateSessionDescriptionRequest request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021361"></a>

## webrtc::WebRtcSessionDescriptionFactory::FailPendingRequests

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 119 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::FailPendingRequests(const std::string & reason)
```

Комментарий исходника

```
Posts failure notifications for all pending session description requests.
```

<a id="sym-2021362"></a>

## webrtc::WebRtcSessionDescriptionFactory::PostCreateSessionDescriptionFailed

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 120 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::PostCreateSessionDescriptionFailed(CreateSessionDescriptionObserver * observer,const std::string & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021363"></a>

## webrtc::WebRtcSessionDescriptionFactory::PostCreateSessionDescriptionSucceeded

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 123 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::PostCreateSessionDescriptionSucceeded(CreateSessionDescriptionObserver * observer,std::unique_ptr<SessionDescriptionInterface> description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021364"></a>

## webrtc::WebRtcSessionDescriptionFactory::Post

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 128 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::Post(absl::AnyInvocable<void ()&&> callback)
```

Комментарий исходника

```
Posts `callback` to `signaling_thread_`, and ensures it will be called no
later than in the destructor.
```

<a id="sym-2021365"></a>

## webrtc::WebRtcSessionDescriptionFactory::OnCertificateRequestFailed

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 130 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::OnCertificateRequestFailed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021366"></a>

## webrtc::WebRtcSessionDescriptionFactory::SetCertificate

Source/ThirdParty/WebRTC/5414/Include/pc/webrtc_session_description_factory.h, строка 131 · prototype

```
void webrtc::WebRtcSessionDescriptionFactory::SetCertificate(rtc::scoped_refptr<rtc::RTCCertificate> certificate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021367"></a>

## ArraySizeHelper

Source/ThirdParty/WebRTC/5414/Include/rtc_base/arraysize.h, строка 28 · prototype

```
char (&)[N] ArraySizeHelper(T (& array)[N])
```

Комментарий исходника

```
This template function declaration is used in defining arraysize.
Note that the function doesn't need an implementation, as we only
use its type.
```

<a id="sym-2021368"></a>

## rtc::PacketTimeUpdateParams::PacketTimeUpdateParams

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 32 · prototype

```
rtc::PacketTimeUpdateParams::PacketTimeUpdateParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021369"></a>

## rtc::PacketTimeUpdateParams::PacketTimeUpdateParams

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 33 · prototype

```
rtc::PacketTimeUpdateParams::PacketTimeUpdateParams(const PacketTimeUpdateParams & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021370"></a>

## rtc::PacketTimeUpdateParams::~PacketTimeUpdateParams

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 34 · prototype

```
rtc::PacketTimeUpdateParams::~PacketTimeUpdateParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021371"></a>

## rtc::PacketOptions::PacketOptions

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 45 · prototype

```
rtc::PacketOptions::PacketOptions()
```

Вхождение вызова · строки 45–45

```
45 В теле другой функции вызывается PacketOptions(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2021372"></a>

## rtc::PacketOptions::PacketOptions

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 46 · prototype

```
rtc::PacketOptions::PacketOptions(DiffServCodePoint dscp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021373"></a>

## rtc::PacketOptions::PacketOptions

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 47 · prototype

```
rtc::PacketOptions::PacketOptions(const PacketOptions & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021374"></a>

## rtc::PacketOptions::~PacketOptions

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 48 · prototype

```
rtc::PacketOptions::~PacketOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021375"></a>

## rtc::AsyncPacketSocket::AsyncPacketSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 71 · prototype

```
rtc::AsyncPacketSocket::AsyncPacketSocket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021376"></a>

## rtc::AsyncPacketSocket::AsyncPacketSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 74 · prototype

```
rtc::AsyncPacketSocket::AsyncPacketSocket(const AsyncPacketSocket &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021377"></a>

## rtc::AsyncPacketSocket::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 75 · prototype

```
AsyncPacketSocket & rtc::AsyncPacketSocket::operator =(const AsyncPacketSocket &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021378"></a>

## rtc::AsyncPacketSocket::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 79 · prototype

```
SocketAddress rtc::AsyncPacketSocket::GetLocalAddress() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021379"></a>

## rtc::AsyncPacketSocket::GetRemoteAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 82 · prototype

```
SocketAddress rtc::AsyncPacketSocket::GetRemoteAddress() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021380"></a>

## rtc::AsyncPacketSocket::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 85 · prototype

```
int rtc::AsyncPacketSocket::Send(const void * pv,size_t cb,const PacketOptions & options)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021381"></a>

## rtc::AsyncPacketSocket::SendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 86 · prototype

```
int rtc::AsyncPacketSocket::SendTo(const void * pv,size_t cb,const SocketAddress & addr,const PacketOptions & options)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021382"></a>

## rtc::AsyncPacketSocket::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 92 · prototype

```
int rtc::AsyncPacketSocket::Close()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021383"></a>

## rtc::AsyncPacketSocket::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 95 · prototype

```
State rtc::AsyncPacketSocket::GetState() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021384"></a>

## rtc::AsyncPacketSocket::GetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 98 · prototype

```
int rtc::AsyncPacketSocket::GetOption(Socket::Option opt,int * value)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021385"></a>

## rtc::AsyncPacketSocket::SetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 99 · prototype

```
int rtc::AsyncPacketSocket::SetOption(Socket::Option opt,int value)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021386"></a>

## rtc::AsyncPacketSocket::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 103 · prototype

```
int rtc::AsyncPacketSocket::GetError() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021387"></a>

## rtc::AsyncPacketSocket::SetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 104 · prototype

```
void rtc::AsyncPacketSocket::SetError(int error)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021388"></a>

## rtc::AsyncPacketSocket::SubscribeClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 107 · prototype

```
void rtc::AsyncPacketSocket::SubscribeClose(const void * removal_tag,std::function<void (AsyncPacketSocket *,int)> callback)
```

Комментарий исходника

```
Register a callback to be called when the socket is closed.
```

<a id="sym-2021389"></a>

## rtc::AsyncPacketSocket::UnsubscribeClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 109 · prototype

```
void rtc::AsyncPacketSocket::UnsubscribeClose(const void * removal_tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021390"></a>

## rtc::AsyncPacketSocket::NotifyClosedForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 137 · function

```
void rtc::AsyncPacketSocket::NotifyClosedForTest(int err)
```

Передаёт управление NotifyClosed с аргументами err. Сам вызов записан как отдельная инструкция.

AST · строки 137–137

```
137 Вызывает NotifyClosed(err)
```

<a id="sym-2021391"></a>

## rtc::AsyncPacketSocket::SignalClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 141 · function

```
void rtc::AsyncPacketSocket::SignalClose(AsyncPacketSocket * s,int err)
```

AST · строки 141–144

```
142 Вызывает RTC_DCHECK_EQ(s, this)
143 Вызывает NotifyClosed(err)
```

<a id="sym-2021392"></a>

## rtc::AsyncPacketSocket::NotifyClosed

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 146 · function

```
void rtc::AsyncPacketSocket::NotifyClosed(int err)
```

AST · строки 146–149

```
147 Вызывает RTC_DCHECK_RUN_ON(&network_checker_)
148 Вызывает on_close_.Send(this, err)
```

<a id="sym-2021393"></a>

## rtc::AsyncListenSocket::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 167 · prototype

```
State rtc::AsyncListenSocket::GetState() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021394"></a>

## rtc::AsyncListenSocket::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 171 · prototype

```
SocketAddress rtc::AsyncListenSocket::GetLocalAddress() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021395"></a>

## rtc::CopySocketInformationToPacketInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_packet_socket.h, строка 176 · prototype

```
void rtc::CopySocketInformationToPacketInfo(size_t packet_size_bytes,const AsyncPacketSocket & socket_from,bool is_connectionless,rtc::PacketInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021396"></a>

## rtc::AsyncResolver::AsyncResolver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 44 · prototype

```
rtc::AsyncResolver::AsyncResolver()
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается AsyncResolver(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2021397"></a>

## rtc::AsyncResolver::Start

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 47 · prototype

```
void rtc::AsyncResolver::Start(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021398"></a>

## rtc::AsyncResolver::Start

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 48 · prototype

```
void rtc::AsyncResolver::Start(const SocketAddress & addr,int family)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021399"></a>

## rtc::AsyncResolver::GetResolvedAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 49 · prototype

```
bool rtc::AsyncResolver::GetResolvedAddress(int family,SocketAddress * addr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021400"></a>

## rtc::AsyncResolver::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 50 · prototype

```
int rtc::AsyncResolver::GetError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021401"></a>

## rtc::AsyncResolver::Destroy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 51 · prototype

```
void rtc::AsyncResolver::Destroy(bool wait)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021402"></a>

## rtc::AsyncResolver::addresses

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 53 · prototype

```
const std::vector<IPAddress> & rtc::AsyncResolver::addresses() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021403"></a>

## rtc::AsyncResolver::ResolveDone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 59 · prototype

```
void rtc::AsyncResolver::ResolveDone(std::vector<IPAddress> addresses,int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021404"></a>

## rtc::AsyncResolver::MaybeSelfDestruct

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 61 · prototype

```
void rtc::AsyncResolver::MaybeSelfDestruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021405"></a>

## rtc::AsyncResolver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 63 · prototype

```
SocketAddress addr_ rtc::AsyncResolver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021406"></a>

## rtc::AsyncResolver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 64 · prototype

```
std::vector<IPAddress> addresses_ rtc::AsyncResolver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021407"></a>

## rtc::AsyncResolver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver.h, строка 65 · prototype

```
int error_ rtc::AsyncResolver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021408"></a>

## rtc::AsyncResolverInterface::AsyncResolverInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver_interface.h, строка 24 · prototype

```
rtc::AsyncResolverInterface::AsyncResolverInterface()
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается AsyncResolverInterface(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2021409"></a>

## rtc::AsyncResolverInterface::~AsyncResolverInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver_interface.h, строка 25 · prototype

```
rtc::AsyncResolverInterface::~AsyncResolverInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021410"></a>

## rtc::AsyncResolverInterface::Start

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver_interface.h, строка 28 · prototype

```
void rtc::AsyncResolverInterface::Start(const SocketAddress & addr)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021411"></a>

## rtc::AsyncResolverInterface::Start

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver_interface.h, строка 30 · prototype

```
void rtc::AsyncResolverInterface::Start(const SocketAddress & addr,int family)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021412"></a>

## rtc::AsyncResolverInterface::GetResolvedAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver_interface.h, строка 35 · prototype

```
bool rtc::AsyncResolverInterface::GetResolvedAddress(int family,SocketAddress * addr) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021413"></a>

## rtc::AsyncResolverInterface::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver_interface.h, строка 37 · prototype

```
int rtc::AsyncResolverInterface::GetError() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021414"></a>

## rtc::AsyncResolverInterface::Destroy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver_interface.h, строка 39 · prototype

```
void rtc::AsyncResolverInterface::Destroy(bool wait)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021415"></a>

## rtc::AsyncResolverInterface::address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_resolver_interface.h, строка 42 · function

```
SocketAddress rtc::AsyncResolverInterface::address() const
```

AST · строки 42–46

```
43 Объявляет — SocketAddress addr;
44 Вызывает GetResolvedAddress(AF_INET, &addr)
45 Возвращает addr
```

<a id="sym-2021416"></a>

## rtc::AsyncSocketAdapter::AsyncSocketAdapter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 29 · prototype

```
rtc::AsyncSocketAdapter::AsyncSocketAdapter(Socket * socket)
```

Комментарий исходника

```
Takes ownership of the passed in socket.
TODO(bugs.webrtc.org/6424): Change to unique_ptr here and in callers.
```

<a id="sym-2021417"></a>

## rtc::AsyncSocketAdapter::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 31 · prototype

```
SocketAddress rtc::AsyncSocketAdapter::GetLocalAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021418"></a>

## rtc::AsyncSocketAdapter::GetRemoteAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 32 · prototype

```
SocketAddress rtc::AsyncSocketAdapter::GetRemoteAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021419"></a>

## rtc::AsyncSocketAdapter::Bind

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 33 · prototype

```
int rtc::AsyncSocketAdapter::Bind(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021420"></a>

## rtc::AsyncSocketAdapter::Connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 34 · prototype

```
int rtc::AsyncSocketAdapter::Connect(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021421"></a>

## rtc::AsyncSocketAdapter::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 35 · prototype

```
int rtc::AsyncSocketAdapter::Send(const void * pv,size_t cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021422"></a>

## rtc::AsyncSocketAdapter::SendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 36 · prototype

```
int rtc::AsyncSocketAdapter::SendTo(const void * pv,size_t cb,const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021423"></a>

## rtc::AsyncSocketAdapter::Recv

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 37 · prototype

```
int rtc::AsyncSocketAdapter::Recv(void * pv,size_t cb,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021424"></a>

## rtc::AsyncSocketAdapter::RecvFrom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 38 · prototype

```
int rtc::AsyncSocketAdapter::RecvFrom(void * pv,size_t cb,SocketAddress * paddr,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021425"></a>

## rtc::AsyncSocketAdapter::Listen

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 42 · prototype

```
int rtc::AsyncSocketAdapter::Listen(int backlog)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021426"></a>

## rtc::AsyncSocketAdapter::Accept

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 43 · prototype

```
Socket * rtc::AsyncSocketAdapter::Accept(SocketAddress * paddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021427"></a>

## rtc::AsyncSocketAdapter::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 44 · prototype

```
int rtc::AsyncSocketAdapter::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021428"></a>

## rtc::AsyncSocketAdapter::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 45 · prototype

```
int rtc::AsyncSocketAdapter::GetError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021429"></a>

## rtc::AsyncSocketAdapter::SetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 46 · prototype

```
void rtc::AsyncSocketAdapter::SetError(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021430"></a>

## rtc::AsyncSocketAdapter::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 47 · prototype

```
ConnState rtc::AsyncSocketAdapter::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021431"></a>

## rtc::AsyncSocketAdapter::GetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 48 · prototype

```
int rtc::AsyncSocketAdapter::GetOption(Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021432"></a>

## rtc::AsyncSocketAdapter::SetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 49 · prototype

```
int rtc::AsyncSocketAdapter::SetOption(Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021433"></a>

## rtc::AsyncSocketAdapter::OnConnectEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 52 · prototype

```
void rtc::AsyncSocketAdapter::OnConnectEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021434"></a>

## rtc::AsyncSocketAdapter::OnReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 53 · prototype

```
void rtc::AsyncSocketAdapter::OnReadEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021435"></a>

## rtc::AsyncSocketAdapter::OnWriteEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 54 · prototype

```
void rtc::AsyncSocketAdapter::OnWriteEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021436"></a>

## rtc::AsyncSocketAdapter::OnCloseEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 55 · prototype

```
void rtc::AsyncSocketAdapter::OnCloseEvent(Socket * socket,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021437"></a>

## rtc::AsyncSocketAdapter::GetSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_socket.h, строка 57 · function

```
Socket * rtc::AsyncSocketAdapter::GetSocket() const
```

Возвращает результат socket_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает socket_.get()
```

<a id="sym-2021438"></a>

## rtc::AsyncTCPSocketBase::AsyncTCPSocketBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 30 · prototype

```
rtc::AsyncTCPSocketBase::AsyncTCPSocketBase(Socket * socket,size_t max_packet_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021439"></a>

## rtc::AsyncTCPSocketBase::AsyncTCPSocketBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 33 · prototype

```
rtc::AsyncTCPSocketBase::AsyncTCPSocketBase(const AsyncTCPSocketBase &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021440"></a>

## rtc::AsyncTCPSocketBase::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 34 · prototype

```
AsyncTCPSocketBase & rtc::AsyncTCPSocketBase::operator =(const AsyncTCPSocketBase &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021441"></a>

## rtc::AsyncTCPSocketBase::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 37 · prototype

```
int rtc::AsyncTCPSocketBase::Send(const void * pv,size_t cb,const rtc::PacketOptions & options)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021442"></a>

## rtc::AsyncTCPSocketBase::ProcessInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 40 · prototype

```
void rtc::AsyncTCPSocketBase::ProcessInput(char * data,size_t * len)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2021443"></a>

## rtc::AsyncTCPSocketBase::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 42 · prototype

```
SocketAddress rtc::AsyncTCPSocketBase::GetLocalAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021444"></a>

## rtc::AsyncTCPSocketBase::GetRemoteAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 43 · prototype

```
SocketAddress rtc::AsyncTCPSocketBase::GetRemoteAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021445"></a>

## rtc::AsyncTCPSocketBase::SendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 44 · prototype

```
int rtc::AsyncTCPSocketBase::SendTo(const void * pv,size_t cb,const SocketAddress & addr,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021446"></a>

## rtc::AsyncTCPSocketBase::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 48 · prototype

```
int rtc::AsyncTCPSocketBase::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021447"></a>

## rtc::AsyncTCPSocketBase::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 50 · prototype

```
State rtc::AsyncTCPSocketBase::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021448"></a>

## rtc::AsyncTCPSocketBase::GetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 51 · prototype

```
int rtc::AsyncTCPSocketBase::GetOption(Socket::Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021449"></a>

## rtc::AsyncTCPSocketBase::SetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 52 · prototype

```
int rtc::AsyncTCPSocketBase::SetOption(Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021450"></a>

## rtc::AsyncTCPSocketBase::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 53 · prototype

```
int rtc::AsyncTCPSocketBase::GetError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021451"></a>

## rtc::AsyncTCPSocketBase::SetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 54 · prototype

```
void rtc::AsyncTCPSocketBase::SetError(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021452"></a>

## rtc::AsyncTCPSocketBase::ConnectSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 60 · prototype

```
Socket * rtc::AsyncTCPSocketBase::ConnectSocket(Socket * socket,const SocketAddress & bind_address,const SocketAddress & remote_address)
```

Комментарий исходника

```
Binds and connects `socket` and creates AsyncTCPSocket for
it. Takes ownership of `socket`. Returns null if bind() or
connect() fail (`socket` is destroyed in that case).
```

<a id="sym-2021453"></a>

## rtc::AsyncTCPSocketBase::FlushOutBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 63 · prototype

```
int rtc::AsyncTCPSocketBase::FlushOutBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021454"></a>

## rtc::AsyncTCPSocketBase::AppendToOutBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 65 · prototype

```
void rtc::AsyncTCPSocketBase::AppendToOutBuffer(const void * pv,size_t cb)
```

Комментарий исходника

```
Add data to `outbuf_`.
```

<a id="sym-2021455"></a>

## rtc::AsyncTCPSocketBase::IsOutBufferEmpty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 68 · function

```
bool rtc::AsyncTCPSocketBase::IsOutBufferEmpty() const
```

AST · строки 68–68

```
68 Возвращает outbuf_.size() == 0
```

<a id="sym-2021456"></a>

## rtc::AsyncTCPSocketBase::ClearOutBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 69 · function

```
void rtc::AsyncTCPSocketBase::ClearOutBuffer()
```

Передаёт управление outbuf_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает outbuf_.Clear()
```

<a id="sym-2021457"></a>

## rtc::AsyncTCPSocketBase::OnConnectEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 73 · prototype

```
void rtc::AsyncTCPSocketBase::OnConnectEvent(Socket * socket)
```

Комментарий исходника

```
Called by the underlying socket
```

<a id="sym-2021458"></a>

## rtc::AsyncTCPSocketBase::OnReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 74 · prototype

```
void rtc::AsyncTCPSocketBase::OnReadEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021459"></a>

## rtc::AsyncTCPSocketBase::OnWriteEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 75 · prototype

```
void rtc::AsyncTCPSocketBase::OnWriteEvent(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021460"></a>

## rtc::AsyncTCPSocketBase::OnCloseEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 76 · prototype

```
void rtc::AsyncTCPSocketBase::OnCloseEvent(Socket * socket,int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021461"></a>

## rtc::AsyncTCPSocket::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 90 · prototype

```
AsyncTCPSocket * rtc::AsyncTCPSocket::Create(Socket * socket,const SocketAddress & bind_address,const SocketAddress & remote_address)
```

Комментарий исходника

```
Binds and connects `socket` and creates AsyncTCPSocket for
it. Takes ownership of `socket`. Returns null if bind() or
connect() fail (`socket` is destroyed in that case).
```

<a id="sym-2021462"></a>

## rtc::AsyncTCPSocket::AsyncTCPSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 93 · prototype

```
rtc::AsyncTCPSocket::AsyncTCPSocket(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021463"></a>

## rtc::AsyncTCPSocket::~AsyncTCPSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 94 · function

```
rtc::AsyncTCPSocket::~AsyncTCPSocket()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-2021464"></a>

## rtc::AsyncTCPSocket::AsyncTCPSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 96 · prototype

```
rtc::AsyncTCPSocket::AsyncTCPSocket(const AsyncTCPSocket &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021465"></a>

## rtc::AsyncTCPSocket::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 97 · prototype

```
AsyncTCPSocket & rtc::AsyncTCPSocket::operator =(const AsyncTCPSocket &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021466"></a>

## rtc::AsyncTCPSocket::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 99 · prototype

```
int rtc::AsyncTCPSocket::Send(const void * pv,size_t cb,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021467"></a>

## rtc::AsyncTCPSocket::ProcessInput

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 102 · prototype

```
void rtc::AsyncTCPSocket::ProcessInput(char * data,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021468"></a>

## rtc::AsyncTcpListenSocket::AsyncTcpListenSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 107 · prototype

```
rtc::AsyncTcpListenSocket::AsyncTcpListenSocket(std::unique_ptr<Socket> socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021469"></a>

## rtc::AsyncTcpListenSocket::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 109 · prototype

```
State rtc::AsyncTcpListenSocket::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021470"></a>

## rtc::AsyncTcpListenSocket::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 110 · prototype

```
SocketAddress rtc::AsyncTcpListenSocket::GetLocalAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021471"></a>

## rtc::AsyncTcpListenSocket::HandleIncomingConnection

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 112 · prototype

```
void rtc::AsyncTcpListenSocket::HandleIncomingConnection(rtc::Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021472"></a>

## rtc::AsyncTcpListenSocket::OnReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_tcp_socket.h, строка 116 · prototype

```
void rtc::AsyncTcpListenSocket::OnReadEvent(Socket * socket)
```

Комментарий исходника

```
Called by the underlying socket
```

<a id="sym-2021473"></a>

## rtc::AsyncUDPSocket::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 36 · prototype

```
AsyncUDPSocket * rtc::AsyncUDPSocket::Create(Socket * socket,const SocketAddress & bind_address)
```

Комментарий исходника

```
Binds `socket` and creates AsyncUDPSocket for it. Takes ownership
of `socket`. Returns null if bind() fails (`socket` is destroyed
in that case).
```

<a id="sym-2021474"></a>

## rtc::AsyncUDPSocket::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 40 · prototype

```
AsyncUDPSocket * rtc::AsyncUDPSocket::Create(SocketFactory * factory,const SocketAddress & bind_address)
```

Комментарий исходника

```
Creates a new socket for sending asynchronous UDP packets using an
asynchronous socket from the given factory.
```

<a id="sym-2021475"></a>

## rtc::AsyncUDPSocket::AsyncUDPSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 42 · prototype

```
rtc::AsyncUDPSocket::AsyncUDPSocket(Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021476"></a>

## rtc::AsyncUDPSocket::~AsyncUDPSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 43 · prototype

```
rtc::AsyncUDPSocket::~AsyncUDPSocket()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021477"></a>

## rtc::AsyncUDPSocket::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 45 · prototype

```
SocketAddress rtc::AsyncUDPSocket::GetLocalAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021478"></a>

## rtc::AsyncUDPSocket::GetRemoteAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 46 · prototype

```
SocketAddress rtc::AsyncUDPSocket::GetRemoteAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021479"></a>

## rtc::AsyncUDPSocket::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 47 · prototype

```
int rtc::AsyncUDPSocket::Send(const void * pv,size_t cb,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021480"></a>

## rtc::AsyncUDPSocket::SendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 50 · prototype

```
int rtc::AsyncUDPSocket::SendTo(const void * pv,size_t cb,const SocketAddress & addr,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021481"></a>

## rtc::AsyncUDPSocket::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 54 · prototype

```
int rtc::AsyncUDPSocket::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021482"></a>

## rtc::AsyncUDPSocket::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 56 · prototype

```
State rtc::AsyncUDPSocket::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021483"></a>

## rtc::AsyncUDPSocket::GetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 57 · prototype

```
int rtc::AsyncUDPSocket::GetOption(Socket::Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021484"></a>

## rtc::AsyncUDPSocket::SetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 58 · prototype

```
int rtc::AsyncUDPSocket::SetOption(Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021485"></a>

## rtc::AsyncUDPSocket::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 59 · prototype

```
int rtc::AsyncUDPSocket::GetError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021486"></a>

## rtc::AsyncUDPSocket::SetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 60 · prototype

```
void rtc::AsyncUDPSocket::SetError(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021487"></a>

## rtc::AsyncUDPSocket::OnReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 64 · prototype

```
void rtc::AsyncUDPSocket::OnReadEvent(Socket * socket)
```

Комментарий исходника

```
Called when the underlying socket is ready to be read from.
```

<a id="sym-2021488"></a>

## rtc::AsyncUDPSocket::OnWriteEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 66 · prototype

```
void rtc::AsyncUDPSocket::OnWriteEvent(Socket * socket)
```

Комментарий исходника

```
Called when the underlying socket is ready to send.
```

<a id="sym-2021489"></a>

## rtc::AsyncUDPSocket::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 71 · prototype

```
char buf_[BUF_SIZE] rtc::AsyncUDPSocket::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021490"></a>

## rtc::AsyncUDPSocket::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/async_udp_socket.h, строка 72 · prototype

```
absl::optional<int64_t> socket_time_offset_ rtc::AsyncUDPSocket::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021491"></a>

## rtc::BitBufferWriter::BitBufferWriter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 26 · prototype

```
rtc::BitBufferWriter::BitBufferWriter(uint8_t * bytes,size_t byte_count)
```

Комментарий исходника

```
Constructs a bit buffer for the writable buffer of `bytes`.
```

<a id="sym-2021492"></a>

## rtc::BitBufferWriter::BitBufferWriter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 28 · prototype

```
rtc::BitBufferWriter::BitBufferWriter(const BitBufferWriter &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021493"></a>

## rtc::BitBufferWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 29 · prototype

```
BitBufferWriter & rtc::BitBufferWriter::operator =(const BitBufferWriter &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021494"></a>

## rtc::BitBufferWriter::GetCurrentOffset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 33 · prototype

```
void rtc::BitBufferWriter::GetCurrentOffset(size_t * out_byte_offset,size_t * out_bit_offset)
```

Комментарий исходника

```
Gets the current offset, in bytes/bits, from the start of the buffer. The
bit offset is the offset into the current byte, in the range [0,7].
```

<a id="sym-2021495"></a>

## rtc::BitBufferWriter::RemainingBitCount

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 36 · prototype

```
uint64_t rtc::BitBufferWriter::RemainingBitCount() const
```

Комментарий исходника

```
The remaining bits in the byte buffer.
```

<a id="sym-2021496"></a>

## rtc::BitBufferWriter::ConsumeBytes

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 40 · prototype

```
bool rtc::BitBufferWriter::ConsumeBytes(size_t byte_count)
```

Комментарий исходника

```
Moves current position `byte_count` bytes forward. Returns false if
there aren't enough bytes left in the buffer.
```

<a id="sym-2021497"></a>

## rtc::BitBufferWriter::ConsumeBits

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 43 · prototype

```
bool rtc::BitBufferWriter::ConsumeBits(size_t bit_count)
```

Комментарий исходника

```
Moves current position `bit_count` bits forward. Returns false if
there aren't enough bits left in the buffer.
```

<a id="sym-2021498"></a>

## rtc::BitBufferWriter::Seek

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 47 · prototype

```
bool rtc::BitBufferWriter::Seek(size_t byte_offset,size_t bit_offset)
```

Комментарий исходника

```
Sets the current offset to the provied byte/bit offsets. The bit
offset is from the given byte, in the range [0,7].
```

<a id="sym-2021499"></a>

## rtc::BitBufferWriter::WriteUInt8

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 51 · prototype

```
bool rtc::BitBufferWriter::WriteUInt8(uint8_t val)
```

Комментарий исходника

```
Writes byte-sized values from the buffer. Returns false if there isn't
enough data left for the specified type.
```

<a id="sym-2021500"></a>

## rtc::BitBufferWriter::WriteUInt16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 52 · prototype

```
bool rtc::BitBufferWriter::WriteUInt16(uint16_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021501"></a>

## rtc::BitBufferWriter::WriteUInt32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 53 · prototype

```
bool rtc::BitBufferWriter::WriteUInt32(uint32_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021502"></a>

## rtc::BitBufferWriter::WriteBits

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 57 · prototype

```
bool rtc::BitBufferWriter::WriteBits(uint64_t val,size_t bit_count)
```

Комментарий исходника

```
Writes bit-sized values to the buffer. Returns false if there isn't enough
room left for the specified number of bits.
```

<a id="sym-2021503"></a>

## rtc::BitBufferWriter::WriteNonSymmetric

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 63 · prototype

```
bool rtc::BitBufferWriter::WriteNonSymmetric(uint32_t val,uint32_t num_values)
```

Комментарий исходника

```
Writes value in range [0, num_values - 1]
See ReadNonSymmetric documentation for the format,
Call SizeNonSymmetricBits to get number of bits needed to store the value.
Returns false if there isn't enough room left for the value.
```

<a id="sym-2021504"></a>

## rtc::BitBufferWriter::SizeNonSymmetricBits

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 65 · prototype

```
size_t rtc::BitBufferWriter::SizeNonSymmetricBits(uint32_t val,uint32_t num_values)
```

Комментарий исходника

```
Returns number of bits required to store `val` with NonSymmetric encoding.
```

<a id="sym-2021505"></a>

## rtc::BitBufferWriter::WriteExponentialGolomb

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 69 · prototype

```
bool rtc::BitBufferWriter::WriteExponentialGolomb(uint32_t val)
```

Комментарий исходника

```
Writes the exponential golomb encoded version of the supplied value.
Returns false if there isn't enough room left for the value.
```

<a id="sym-2021506"></a>

## rtc::BitBufferWriter::WriteSignedExponentialGolomb

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bit_buffer.h, строка 73 · prototype

```
bool rtc::BitBufferWriter::WriteSignedExponentialGolomb(int32_t val)
```

Комментарий исходника

```
Writes the signed exponential golomb version of the supplied value.
Signed exponential golomb values are just the unsigned values mapped to the
sequence 0, 1, -1, 2, -2, etc. in order.
```

<a id="sym-2021507"></a>

## webrtc::BitstreamReader::BitstreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 32 · prototype

```
webrtc::BitstreamReader::BitstreamReader(rtc::ArrayView<const uint8_t> bytes ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021508"></a>

## webrtc::BitstreamReader::BitstreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 34 · prototype

```
webrtc::BitstreamReader::BitstreamReader(absl::string_view bytes ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021509"></a>

## webrtc::BitstreamReader::BitstreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 36 · prototype

```
webrtc::BitstreamReader::BitstreamReader(const BitstreamReader &)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021510"></a>

## webrtc::BitstreamReader::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 37 · prototype

```
BitstreamReader & webrtc::BitstreamReader::operator =(const BitstreamReader &)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2021511"></a>

## webrtc::BitstreamReader::~BitstreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 38 · prototype

```
webrtc::BitstreamReader::~BitstreamReader()
```

[Разбор связанной реализации](symbols-2022.md#sym-2021526)

<a id="sym-2021512"></a>

## webrtc::BitstreamReader::RemainingBitCount

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 42 · prototype

```
int webrtc::BitstreamReader::RemainingBitCount() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021528)

Комментарий исходника

```
Return number of unread bits in the buffer, or negative number if there
was a reading error.
```

<a id="sym-2021513"></a>

## webrtc::BitstreamReader::Ok

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 45 · function

```
bool webrtc::BitstreamReader::Ok() const
```

AST · строки 45–45

```
45 Возвращает RemainingBitCount() >= 0
```

<a id="sym-2021514"></a>

## webrtc::BitstreamReader::Invalidate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 48 · function

```
void webrtc::BitstreamReader::Invalidate()
```

Выполняет присваивание remaining_bits_ из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в remaining_bits_ значение -1
```

<a id="sym-2021515"></a>

## webrtc::BitstreamReader::ConsumeBits

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 51 · prototype

```
void webrtc::BitstreamReader::ConsumeBits(int bits)
```

Комментарий исходника

```
Moves current read position forward. `bits` must be non-negative.
```

<a id="sym-2021516"></a>

## webrtc::BitstreamReader::ReadBit

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 54 · prototype

```
ABSL_MUST_USE_RESULT int webrtc::BitstreamReader::ReadBit()
```

Комментарий исходника

```
Reads single bit. Returns 0 or 1.
```

<a id="sym-2021517"></a>

## webrtc::BitstreamReader::ReadBits

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 59 · prototype

```
ABSL_MUST_USE_RESULT uint64_t webrtc::BitstreamReader::ReadBits(int bits)
```

Комментарий исходника

```
Reads `bits` from the bitstream. `bits` must be in range [0, 64].
Returns an unsigned integer in range [0, 2^bits - 1].
On failure sets `BitstreamReader` into the failure state and returns 0.
```

<a id="sym-2021518"></a>

## webrtc::BitstreamReader::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 66 · function

```
ABSL_MUST_USE_RESULT T webrtc::BitstreamReader::Read()
```

AST · строки 66–68

```
67 Возвращает rtc::dchecked_cast<T>(ReadBits(sizeof(T) * 8))
```

<a id="sym-2021519"></a>

## webrtc::BitstreamReader::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 74 · function

```
ABSL_MUST_USE_RESULT bool webrtc::BitstreamReader::Read()
```

AST · строки 74–76

```
75 Возвращает ReadBit() != 0
```

<a id="sym-2021520"></a>

## webrtc::BitstreamReader::ReadNonSymmetric

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 87 · prototype

```
uint32_t webrtc::BitstreamReader::ReadNonSymmetric(uint32_t num_values)
```

Комментарий исходника

```
Reads value in range [0, `num_values` - 1].
This encoding is similar to ReadBits(val, Ceil(Log2(num_values)),
but reduces wastage incurred when encoding non-power of two value ranges
Non symmetric values are encoded as:
1) n = bit_width(num_values)
2) k = (1 << n) - num_values
Value v in range [0, k - 1] is encoded in (n-1) bits.
Value v in range [k, num_values - 1] is encoded as (v+k) in n bits.
https://aomediacodec.github.io/av1-spec/#nsn
```

<a id="sym-2021521"></a>

## webrtc::BitstreamReader::ReadExponentialGolomb

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 98 · prototype

```
uint32_t webrtc::BitstreamReader::ReadExponentialGolomb()
```

Комментарий исходника

```
Reads exponential golomb encoded value.
On failure sets `BitstreamReader` into the failure state and returns
unspecified value.
Exponential golomb values are encoded as:
1) x = source val + 1
2) In binary, write [bit_width(x) - 1] 0s, then x
To decode, we count the number of leading 0 bits, read that many + 1 bits,
and increment the result by 1.
Fails the parsing if the value wouldn't fit in a uint32_t.
```

<a id="sym-2021522"></a>

## webrtc::BitstreamReader::ReadSignedExponentialGolomb

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 105 · prototype

```
int webrtc::BitstreamReader::ReadSignedExponentialGolomb()
```

Комментарий исходника

```
Reads signed exponential golomb values at the current offset. Signed
exponential golomb values are just the unsigned values mapped to the
sequence 0, 1, -1, 2, -2, etc. in order.
On failure sets `BitstreamReader` into the failure state and returns
unspecified value.
```

<a id="sym-2021523"></a>

## webrtc::BitstreamReader::set_last_read_is_verified

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 108 · prototype

```
void webrtc::BitstreamReader::set_last_read_is_verified(bool value) const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021527)

<a id="sym-2021524"></a>

## webrtc::BitstreamReader::BitstreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 120 · function

```
webrtc::BitstreamReader::BitstreamReader(rtc::ArrayView<const uint8_t> bytes)
```

AST · строки 120–121

```
121 Инициализирует — : bytes_(bytes.data()), remaining_bits_(bytes.size() * 8)
121 Пустое тело функции.
```

<a id="sym-2021525"></a>

## webrtc::BitstreamReader::BitstreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 123 · function

```
webrtc::BitstreamReader::BitstreamReader(absl::string_view bytes)
```

AST · строки 123–125

```
124 Инициализирует — : bytes_(reinterpret_cast<const uint8_t*>(bytes.data())), remaining_bits_(bytes.size() * 8)
125 Пустое тело функции.
```

<a id="sym-2021526"></a>

## webrtc::BitstreamReader::~BitstreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 127 · function

```
webrtc::BitstreamReader::~BitstreamReader()
```

AST · строки 127–130

```
128 Операция — RTC_DCHECK(last_read_is_verified_) << "Latest calls to Read or ConsumeBit " "were not checked with Ok function."
```

<a id="sym-2021527"></a>

## webrtc::BitstreamReader::set_last_read_is_verified

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 132 · function

```
void webrtc::BitstreamReader::set_last_read_is_verified(bool value) const
```

AST · строки 132–136

```
133 Ветка препроцессора — #ifdef RTC_DCHECK_IS_ON
134   Записывает в last_read_is_verified_ значение value
```

<a id="sym-2021528"></a>

## webrtc::BitstreamReader::RemainingBitCount

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bitstream_reader.h, строка 138 · function

```
int webrtc::BitstreamReader::RemainingBitCount() const
```

AST · строки 138–141

```
139 Вызывает set_last_read_is_verified(true)
140 Возвращает remaining_bits_
```

<a id="sym-2021529"></a>

## rtc::BoringSSLCertificate::BoringSSLCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 36 · prototype

```
rtc::BoringSSLCertificate::BoringSSLCertificate(bssl::UniquePtr<CRYPTO_BUFFER> cert_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021530"></a>

## rtc::BoringSSLCertificate::Generate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 38 · prototype

```
std::unique_ptr<BoringSSLCertificate> rtc::BoringSSLCertificate::Generate(OpenSSLKeyPair * key_pair,const SSLIdentityParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021531"></a>

## rtc::BoringSSLCertificate::FromPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 41 · prototype

```
std::unique_ptr<BoringSSLCertificate> rtc::BoringSSLCertificate::FromPEMString(absl::string_view pem_string)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021532"></a>

## rtc::BoringSSLCertificate::BoringSSLCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 46 · prototype

```
rtc::BoringSSLCertificate::BoringSSLCertificate(const BoringSSLCertificate &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021533"></a>

## rtc::BoringSSLCertificate::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 47 · prototype

```
BoringSSLCertificate & rtc::BoringSSLCertificate::operator =(const BoringSSLCertificate &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021534"></a>

## rtc::BoringSSLCertificate::Clone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 49 · prototype

```
std::unique_ptr<SSLCertificate> rtc::BoringSSLCertificate::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021535"></a>

## rtc::BoringSSLCertificate::cert_buffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 51 · function

```
CRYPTO_BUFFER * rtc::BoringSSLCertificate::cert_buffer() const
```

Возвращает результат cert_buffer_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает cert_buffer_.get()
```

<a id="sym-2021536"></a>

## rtc::BoringSSLCertificate::ToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 53 · prototype

```
std::string rtc::BoringSSLCertificate::ToPEMString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021537"></a>

## rtc::BoringSSLCertificate::ToDER

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 54 · prototype

```
void rtc::BoringSSLCertificate::ToDER(Buffer * der_buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021538"></a>

## rtc::BoringSSLCertificate::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 55 · prototype

```
bool rtc::BoringSSLCertificate::operator ==(const BoringSSLCertificate & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021539"></a>

## rtc::BoringSSLCertificate::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 56 · prototype

```
bool rtc::BoringSSLCertificate::operator !=(const BoringSSLCertificate & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021540"></a>

## rtc::BoringSSLCertificate::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 59 · prototype

```
bool rtc::BoringSSLCertificate::ComputeDigest(absl::string_view algorithm,unsigned char * digest,size_t size,size_t * length) const
```

Комментарий исходника

```
Compute the digest of the certificate given `algorithm`.
```

<a id="sym-2021541"></a>

## rtc::BoringSSLCertificate::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 65 · prototype

```
bool rtc::BoringSSLCertificate::ComputeDigest(const CRYPTO_BUFFER * cert_buffer,absl::string_view algorithm,unsigned char * digest,size_t size,size_t * length)
```

Комментарий исходника

```
Compute the digest of a certificate as a CRYPTO_BUFFER.
```

<a id="sym-2021542"></a>

## rtc::BoringSSLCertificate::GetSignatureDigestAlgorithm

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 71 · prototype

```
bool rtc::BoringSSLCertificate::GetSignatureDigestAlgorithm(std::string * algorithm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021543"></a>

## rtc::BoringSSLCertificate::CertificateExpirationTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_certificate.h, строка 73 · prototype

```
int64_t rtc::BoringSSLCertificate::CertificateExpirationTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021544"></a>

## rtc::BoringSSLIdentity::CreateWithExpiration

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 33 · prototype

```
std::unique_ptr<BoringSSLIdentity> rtc::BoringSSLIdentity::CreateWithExpiration(absl::string_view common_name,const KeyParams & key_params,time_t certificate_lifetime)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021545"></a>

## rtc::BoringSSLIdentity::CreateForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 37 · prototype

```
std::unique_ptr<BoringSSLIdentity> rtc::BoringSSLIdentity::CreateForTest(const SSLIdentityParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021546"></a>

## rtc::BoringSSLIdentity::CreateFromPEMStrings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 39 · prototype

```
std::unique_ptr<SSLIdentity> rtc::BoringSSLIdentity::CreateFromPEMStrings(absl::string_view private_key,absl::string_view certificate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021547"></a>

## rtc::BoringSSLIdentity::CreateFromPEMChainStrings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 42 · prototype

```
std::unique_ptr<SSLIdentity> rtc::BoringSSLIdentity::CreateFromPEMChainStrings(absl::string_view private_key,absl::string_view certificate_chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021548"></a>

## rtc::BoringSSLIdentity::BoringSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 47 · prototype

```
rtc::BoringSSLIdentity::BoringSSLIdentity(const BoringSSLIdentity &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021549"></a>

## rtc::BoringSSLIdentity::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 48 · prototype

```
BoringSSLIdentity & rtc::BoringSSLIdentity::operator =(const BoringSSLIdentity &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021550"></a>

## rtc::BoringSSLIdentity::certificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 50 · prototype

```
const BoringSSLCertificate & rtc::BoringSSLIdentity::certificate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021551"></a>

## rtc::BoringSSLIdentity::cert_chain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 51 · prototype

```
const SSLCertChain & rtc::BoringSSLIdentity::cert_chain() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021552"></a>

## rtc::BoringSSLIdentity::ConfigureIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 54 · prototype

```
bool rtc::BoringSSLIdentity::ConfigureIdentity(SSL_CTX * ctx)
```

Комментарий исходника

```
Configure an SSL context object to use our key and certificate.
```

<a id="sym-2021553"></a>

## rtc::BoringSSLIdentity::PrivateKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 56 · prototype

```
std::string rtc::BoringSSLIdentity::PrivateKeyToPEMString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021554"></a>

## rtc::BoringSSLIdentity::PublicKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 57 · prototype

```
std::string rtc::BoringSSLIdentity::PublicKeyToPEMString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021555"></a>

## rtc::BoringSSLIdentity::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 58 · prototype

```
bool rtc::BoringSSLIdentity::operator ==(const BoringSSLIdentity & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021556"></a>

## rtc::BoringSSLIdentity::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 59 · prototype

```
bool rtc::BoringSSLIdentity::operator !=(const BoringSSLIdentity & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021557"></a>

## rtc::BoringSSLIdentity::BoringSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 62 · prototype

```
rtc::BoringSSLIdentity::BoringSSLIdentity(std::unique_ptr<OpenSSLKeyPair> key_pair,std::unique_ptr<BoringSSLCertificate> certificate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021558"></a>

## rtc::BoringSSLIdentity::BoringSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 64 · prototype

```
rtc::BoringSSLIdentity::BoringSSLIdentity(std::unique_ptr<OpenSSLKeyPair> key_pair,std::unique_ptr<SSLCertChain> cert_chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021559"></a>

## rtc::BoringSSLIdentity::CloneInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 66 · prototype

```
std::unique_ptr<SSLIdentity> rtc::BoringSSLIdentity::CloneInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2021560"></a>

## rtc::BoringSSLIdentity::CreateInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/boringssl_identity.h, строка 68 · prototype

```
std::unique_ptr<BoringSSLIdentity> rtc::BoringSSLIdentity::CreateInternal(const SSLIdentityParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021561"></a>

## webrtc::BoundedInlineVector::BoundedInlineVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 41 · prototype

```
webrtc::BoundedInlineVector::BoundedInlineVector()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021562"></a>

## webrtc::BoundedInlineVector::BoundedInlineVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 42 · prototype

```
webrtc::BoundedInlineVector::BoundedInlineVector(const BoundedInlineVector &)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021563"></a>

## webrtc::BoundedInlineVector::BoundedInlineVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 43 · prototype

```
webrtc::BoundedInlineVector::BoundedInlineVector(BoundedInlineVector &&)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021564"></a>

## webrtc::BoundedInlineVector::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 44 · prototype

```
BoundedInlineVector & webrtc::BoundedInlineVector::operator =(const BoundedInlineVector &)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2021565"></a>

## webrtc::BoundedInlineVector::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 45 · prototype

```
BoundedInlineVector & webrtc::BoundedInlineVector::operator =(BoundedInlineVector &&)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2021566"></a>

## webrtc::BoundedInlineVector::~BoundedInlineVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 46 · prototype

```
webrtc::BoundedInlineVector::~BoundedInlineVector()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021567"></a>

## webrtc::BoundedInlineVector::BoundedInlineVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 61 · function

```
webrtc::BoundedInlineVector::BoundedInlineVector(Ts &&...elements)
```

AST · строки 61–64

```
62 Инициализирует — : storage_(std::forward<Ts>(elements)...)
63 Операция — static_assert(sizeof...(Ts) <= fixed_capacity, "");
```

<a id="sym-2021568"></a>

## webrtc::BoundedInlineVector::BoundedInlineVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 69 · function

```
webrtc::BoundedInlineVector::BoundedInlineVector(const BoundedInlineVector<T,other_capacity> & other)
```

AST · строки 69–73

```
70 Вызывает RTC_DCHECK_LE(other.size(), fixed_capacity)
71 Вызывает bounded_inline_vector_impl::CopyElements(other.data(), other.size(), storage_.data, &storage_.size)
```

<a id="sym-2021569"></a>

## webrtc::BoundedInlineVector::BoundedInlineVector

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 78 · function

```
webrtc::BoundedInlineVector::BoundedInlineVector(BoundedInlineVector<T,other_capacity> && other)
```

AST · строки 78–82

```
79 Вызывает RTC_DCHECK_LE(other.size(), fixed_capacity)
80 Вызывает bounded_inline_vector_impl::MoveElements(other.data(), other.size(), storage_.data, &storage_.size)
```

<a id="sym-2021570"></a>

## webrtc::BoundedInlineVector::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 87 · function

```
BoundedInlineVector & webrtc::BoundedInlineVector::operator =(const BoundedInlineVector<T,other_capacity> & other)
```

Границы Ctags · строки 87–94

```
89 Вызывает bounded_inline_vector_impl::DestroyElements(storage_.data, storage_.size)
90 Вызывает RTC_DCHECK_LE(other.size(), fixed_capacity)
91 Вызывает bounded_inline_vector_impl::CopyElements(other.data(), other.size(), storage_.data, &storage_.size)
93 Возвращает *this
```

<a id="sym-2021571"></a>

## webrtc::BoundedInlineVector::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 99 · function

```
BoundedInlineVector & webrtc::BoundedInlineVector::operator =(BoundedInlineVector<T,other_capacity> && other)
```

Границы Ctags · строки 99–106

```
101 Вызывает bounded_inline_vector_impl::DestroyElements(storage_.data, storage_.size)
102 Вызывает RTC_DCHECK_LE(other.size(), fixed_capacity)
103 Вызывает bounded_inline_vector_impl::MoveElements(other.data(), other.size(), storage_.data, &storage_.size)
105 Возвращает *this
```

<a id="sym-2021572"></a>

## webrtc::BoundedInlineVector::empty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 108 · function

```
bool webrtc::BoundedInlineVector::empty() const
```

Результат определяет оператор == для левого операнда storage_.size и правого операнда 0.

AST · строки 108–108

```
108 Возвращает storage_.size == 0
```

<a id="sym-2021573"></a>

## webrtc::BoundedInlineVector::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 109 · function

```
int webrtc::BoundedInlineVector::size() const
```

AST · строки 109–109

```
109 Возвращает storage_.size
```

<a id="sym-2021574"></a>

## webrtc::BoundedInlineVector::capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 110 · function

```
int webrtc::BoundedInlineVector::capacity() const
```

AST · строки 110–110

```
110 Возвращает fixed_capacity
```

<a id="sym-2021575"></a>

## webrtc::BoundedInlineVector::resize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 115 · function

```
void webrtc::BoundedInlineVector::resize(int new_size)
```

AST · строки 115–126

```
116 Вызывает RTC_DCHECK_GE(new_size, 0)
117 Вызывает RTC_DCHECK_LE(new_size, fixed_capacity)
118 Если (new_size > storage_.size)
119   Вызывает bounded_inline_vector_impl::DefaultInitializeElements( storage_.data + storage_.size, new_size - storage_.size)
121 Иначе
121   Если (new_size < storage_.size)
122     Вызывает bounded_inline_vector_impl::DestroyElements(storage_.data + new_size, storage_.size - new_size)
125 Записывает в storage_.size значение new_size
```

<a id="sym-2021576"></a>

## webrtc::BoundedInlineVector::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 128 · function

```
const T * webrtc::BoundedInlineVector::data() const
```

AST · строки 128–128

```
128 Возвращает storage_.data
```

<a id="sym-2021577"></a>

## webrtc::BoundedInlineVector::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 129 · function

```
T * webrtc::BoundedInlineVector::data()
```

AST · строки 129–129

```
129 Возвращает storage_.data
```

<a id="sym-2021578"></a>

## webrtc::BoundedInlineVector::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 131 · function

```
const T & webrtc::BoundedInlineVector::operator [](int index) const
```

Границы Ctags · строки 131–135

```
132 Вызывает RTC_DCHECK_GE(index, 0)
133 Вызывает RTC_DCHECK_LT(index, storage_.size)
134 Возвращает storage_.data[index]
```

<a id="sym-2021579"></a>

## webrtc::BoundedInlineVector::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 136 · function

```
T & webrtc::BoundedInlineVector::operator [](int index)
```

Границы Ctags · строки 136–140

```
137 Вызывает RTC_DCHECK_GE(index, 0)
138 Вызывает RTC_DCHECK_LT(index, storage_.size)
139 Возвращает storage_.data[index]
```

<a id="sym-2021580"></a>

## webrtc::BoundedInlineVector::begin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 142 · function

```
T * webrtc::BoundedInlineVector::begin()
```

AST · строки 142–142

```
142 Возвращает storage_.data
```

<a id="sym-2021581"></a>

## webrtc::BoundedInlineVector::end

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 143 · function

```
T * webrtc::BoundedInlineVector::end()
```

AST · строки 143–143

```
143 Возвращает storage_.data + storage_.size
```

<a id="sym-2021582"></a>

## webrtc::BoundedInlineVector::begin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 144 · function

```
const T * webrtc::BoundedInlineVector::begin() const
```

AST · строки 144–144

```
144 Возвращает storage_.data
```

<a id="sym-2021583"></a>

## webrtc::BoundedInlineVector::end

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 145 · function

```
const T * webrtc::BoundedInlineVector::end() const
```

AST · строки 145–145

```
145 Возвращает storage_.data + storage_.size
```

<a id="sym-2021584"></a>

## webrtc::BoundedInlineVector::cbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 146 · function

```
const T * webrtc::BoundedInlineVector::cbegin() const
```

AST · строки 146–146

```
146 Возвращает storage_.data
```

<a id="sym-2021585"></a>

## webrtc::BoundedInlineVector::cend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector.h, строка 147 · function

```
const T * webrtc::BoundedInlineVector::cend() const
```

AST · строки 147–147

```
147 Возвращает storage_.data + storage_.size
```

<a id="sym-2021586"></a>

## webrtc::bounded_inline_vector_impl::InitializeElements

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 40 · function

```
void webrtc::bounded_inline_vector_impl::InitializeElements(T * data)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-2021587"></a>

## webrtc::bounded_inline_vector_impl::InitializeElements

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 42 · function

```
void webrtc::bounded_inline_vector_impl::InitializeElements(T * data,U && element,Us &&...elements)
```

AST · строки 42–46

```
44 Операция — ::new (data) T(std::forward<U>(element))
45 Вызывает InitializeElements(data + 1, std::forward<Us>(elements)...)
```

<a id="sym-2021588"></a>

## webrtc::bounded_inline_vector_impl::DefaultInitializeElements

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 51 · function

```
void webrtc::bounded_inline_vector_impl::DefaultInitializeElements(T * data,int size)
```

AST · строки 51–56

```
52 Цикл — for (int i = 0; i < size; ++i)
54   Операция — ::new (&data[i]) T
```

<a id="sym-2021589"></a>

## webrtc::bounded_inline_vector_impl::CopyElements

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 61 · function

```
void webrtc::bounded_inline_vector_impl::CopyElements(const T * src_data,int src_size,T * dst_data,int * dst_size)
```

AST · строки 61–68

```
62 Если (std::is_trivially_copy_constructible<T>::value)
63   Вызывает std::memcpy(dst_data, src_data, src_size * sizeof(T))
64 Иначе
65   Вызывает std::uninitialized_copy_n(src_data, src_size, dst_data)
67 Записывает в *dst_size значение src_size
```

<a id="sym-2021590"></a>

## webrtc::bounded_inline_vector_impl::MoveElements

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 73 · function

```
void webrtc::bounded_inline_vector_impl::MoveElements(T * src_data,int src_size,T * dst_data,int * dst_size)
```

AST · строки 73–85

```
74 Если (std::is_trivially_move_constructible<T>::value)
75   Вызывает std::memcpy(dst_data, src_data, src_size * sizeof(T))
76 Иначе
78   Цикл — for (int i = 0; i < src_size; ++i)
81     Операция — ::new (&dst_data[i]) T(std::move(src_data[i]))
84 Записывает в *dst_size значение src_size
```

<a id="sym-2021591"></a>

## webrtc::bounded_inline_vector_impl::DestroyElements

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 89 · function

```
void webrtc::bounded_inline_vector_impl::DestroyElements(T * data,int size)
```

AST · строки 89–95

```
90 Если (!std::is_trivially_destructible<T>::value)
91   Цикл — for (int i = 0; i < size; ++i)
92     Вызывает data[i].~T()
```

<a id="sym-2021592"></a>

## webrtc::bounded_inline_vector_impl::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 129 · function

```
webrtc::bounded_inline_vector_impl::Storage::Storage(Ts &&...elements)
```

AST · строки 129–131

```
129 Инициализирует — : size(sizeof...(Ts))
130 Вызывает InitializeElements(data, std::forward<Ts>(elements)...)
```

<a id="sym-2021593"></a>

## webrtc::bounded_inline_vector_impl::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 133 · function

```
webrtc::bounded_inline_vector_impl::Storage::Storage(const Storage & other)
```

Передаёт управление CopyElements с аргументами other.data, other.size, data, &size. Сам вызов записан как отдельная инструкция.

AST · строки 133–135

```
134 Вызывает CopyElements(other.data, other.size, data, &size)
```

<a id="sym-2021594"></a>

## webrtc::bounded_inline_vector_impl::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 137 · function

```
webrtc::bounded_inline_vector_impl::Storage::Storage(Storage && other)
```

Передаёт управление MoveElements с аргументами other.data, other.size, data, &size. Сам вызов записан как отдельная инструкция.

AST · строки 137–139

```
138 Вызывает MoveElements(other.data, other.size, data, &size)
```

<a id="sym-2021595"></a>

## webrtc::bounded_inline_vector_impl::Storage::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 141 · function

```
Storage & webrtc::bounded_inline_vector_impl::Storage::operator =(const Storage & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef RTC_BASE_BOUNDED_INLINE_VECTOR_IMPL_H_
```

Границы Ctags · строки 141–147

```
142 Если (this != &other)
143   Вызывает DestroyElements(data, size)
144   Вызывает CopyElements(other.data, other.size, data, &size)
146 Возвращает *this
```

<a id="sym-2021596"></a>

## webrtc::bounded_inline_vector_impl::Storage::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 149 · function

```
Storage & webrtc::bounded_inline_vector_impl::Storage::operator =(Storage && other)
```

Границы Ctags · строки 149–154

```
150 Вызывает DestroyElements(data, size)
151 Записывает в size значение 0
152 Вызывает MoveElements(other.data, other.size, data, &size)
153 Возвращает *this
```

<a id="sym-2021597"></a>

## webrtc::bounded_inline_vector_impl::Storage::~Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 156 · function

```
webrtc::bounded_inline_vector_impl::Storage::~Storage()
```

Передаёт управление DestroyElements с аргументами data, size. Сам вызов записан как отдельная инструкция.

AST · строки 156–156

```
156 Вызывает DestroyElements(data, size)
```

<a id="sym-2021598"></a>

## webrtc::bounded_inline_vector_impl::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 176 · function

```
webrtc::bounded_inline_vector_impl::Storage::Storage(Ts &&...elements)
```

AST · строки 176–178

```
176 Инициализирует — : size(sizeof...(Ts))
177 Вызывает InitializeElements(data, std::forward<Ts>(elements)...)
```

<a id="sym-2021599"></a>

## webrtc::bounded_inline_vector_impl::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 180 · prototype

```
webrtc::bounded_inline_vector_impl::Storage::Storage(const Storage &)
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021600"></a>

## webrtc::bounded_inline_vector_impl::Storage::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 181 · prototype

```
Storage & webrtc::bounded_inline_vector_impl::Storage::operator =(const Storage &)
```

Явное объявление · строки 181–181

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2021601"></a>

## webrtc::bounded_inline_vector_impl::Storage::~Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 182 · prototype

```
webrtc::bounded_inline_vector_impl::Storage::~Storage()
```

[Разбор связанной реализации](symbols-2022.md#sym-2021597)

<a id="sym-2021602"></a>

## webrtc::bounded_inline_vector_impl::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 198 · function

```
webrtc::bounded_inline_vector_impl::Storage::Storage(Ts &&...elements)
```

AST · строки 198–200

```
198 Инициализирует — : size(sizeof...(Ts))
199 Вызывает InitializeElements(data, std::forward<Ts>(elements)...)
```

<a id="sym-2021603"></a>

## webrtc::bounded_inline_vector_impl::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 202 · function

```
webrtc::bounded_inline_vector_impl::Storage::Storage(const Storage & other)
```

AST · строки 202–204

```
202 Инициализирует — : size(other.size)
203 Вызывает std::memcpy(data, other.data, other.size * sizeof(T))
```

<a id="sym-2021604"></a>

## webrtc::bounded_inline_vector_impl::Storage::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 206 · function

```
Storage & webrtc::bounded_inline_vector_impl::Storage::operator =(const Storage & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef RTC_BASE_BOUNDED_INLINE_VECTOR_IMPL_H_
```

Границы Ctags · строки 206–212

```
207 Если (this != &other)
208   Записывает в size значение other.size
209   Вызывает std::memcpy(data, other.data, other.size * sizeof(T))
211 Возвращает *this
```

<a id="sym-2021605"></a>

## webrtc::bounded_inline_vector_impl::Storage::~Storage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/bounded_inline_vector_impl.h, строка 214 · prototype

```
webrtc::bounded_inline_vector_impl::Storage::~Storage()
```

[Разбор связанной реализации](symbols-2022.md#sym-2021597)

<a id="sym-2021606"></a>

## rtc::BufferT::BufferT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 71 · function

```
rtc::BufferT::BufferT()
```

AST · строки 71–73

```
71 Инициализирует — : size_(0), capacity_(0), data_(nullptr)
72 Вызывает RTC_DCHECK(IsConsistent())
```

<a id="sym-2021607"></a>

## rtc::BufferT::BufferT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 77 · prototype

```
rtc::BufferT::BufferT(const BufferT &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021608"></a>

## rtc::BufferT::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 78 · prototype

```
BufferT & rtc::BufferT::operator =(const BufferT &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021609"></a>

## rtc::BufferT::BufferT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 80 · function

```
rtc::BufferT::BufferT(BufferT && buf)
```

AST · строки 80–86

```
81 Инициализирует — : size_(buf.size()), capacity_(buf.capacity()), data_(std::move(buf.data_))
84 Вызывает RTC_DCHECK(IsConsistent())
85 Вызывает buf.OnMovedFrom()
```

<a id="sym-2021610"></a>

## rtc::BufferT::BufferT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 89 · function

```
rtc::BufferT::BufferT(size_t size)
```

AST · строки 89–89

```
89 Инициализирует — : BufferT(size, size)
89 Пустое тело функции.
```

<a id="sym-2021611"></a>

## rtc::BufferT::BufferT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 91 · function

```
rtc::BufferT::BufferT(size_t size,size_t capacity)
```

AST · строки 91–96

```
92 Инициализирует — : size_(size), capacity_(std::max(size, capacity)), data_(capacity_ > 0 ? new T[capacity_] : nullptr)
95 Вызывает RTC_DCHECK(IsConsistent())
```

<a id="sym-2021612"></a>

## rtc::BufferT::BufferT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 102 · function

```
rtc::BufferT::BufferT(const U * data,size_t size)
```

AST · строки 102–102

```
102 Инициализирует — : BufferT(data, size, size)
102 Пустое тело функции.
```

<a id="sym-2021613"></a>

## rtc::BufferT::BufferT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 107 · function

```
rtc::BufferT::BufferT(U * data,size_t size,size_t capacity)
```

AST · строки 107–113

```
107 Инициализирует — : BufferT(size, capacity)
108 Операция — static_assert(sizeof(T) == sizeof(U), "");
109 Если (size > 0)
110   Вызывает RTC_DCHECK(data)
111   Вызывает std::memcpy(data_.get(), data, size * sizeof(U))
```

<a id="sym-2021614"></a>

## rtc::BufferT::BufferT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 120 · function

```
rtc::BufferT::BufferT(U (& array)[N])
```

AST · строки 120–120

```
120 Инициализирует — : BufferT(array, N)
120 Пустое тело функции.
```

<a id="sym-2021615"></a>

## rtc::BufferT::~BufferT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 122 · function

```
rtc::BufferT::~BufferT()
```

Передаёт управление MaybeZeroCompleteBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает MaybeZeroCompleteBuffer()
```

<a id="sym-2021616"></a>

## rtc::BufferT::operator typename std::enable_if<internal::BufferCompat<U,char>::value,absl::string_view>::type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 126 · function

```
rtc::BufferT::operator typename std::enable_if<internal::BufferCompat<U,char>::value,absl::string_view>::type() const
```

Границы Ctags · строки 126–129

```
128 Возвращает absl::string_view(data<char>(), size())
```

<a id="sym-2021617"></a>

## rtc::BufferT::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 137 · function

```
const U * rtc::BufferT::data() const
```

AST · строки 137–140

```
138 Вызывает RTC_DCHECK(IsConsistent())
139 Возвращает reinterpret_cast<U*>(data_.get())
```

<a id="sym-2021618"></a>

## rtc::BufferT::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 145 · function

```
U * rtc::BufferT::data()
```

AST · строки 145–148

```
146 Вызывает RTC_DCHECK(IsConsistent())
147 Возвращает reinterpret_cast<U*>(data_.get())
```

<a id="sym-2021619"></a>

## rtc::BufferT::empty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 150 · function

```
bool rtc::BufferT::empty() const
```

AST · строки 150–153

```
151 Вызывает RTC_DCHECK(IsConsistent())
152 Возвращает size_ == 0
```

<a id="sym-2021620"></a>

## rtc::BufferT::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 155 · function

```
size_t rtc::BufferT::size() const
```

AST · строки 155–158

```
156 Вызывает RTC_DCHECK(IsConsistent())
157 Возвращает size_
```

<a id="sym-2021621"></a>

## rtc::BufferT::capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 160 · function

```
size_t rtc::BufferT::capacity() const
```

AST · строки 160–163

```
161 Вызывает RTC_DCHECK(IsConsistent())
162 Возвращает capacity_
```

<a id="sym-2021622"></a>

## rtc::BufferT::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 165 · function

```
BufferT & rtc::BufferT::operator =(BufferT && buf)
```

Границы Ctags · строки 165–175

```
166 Вызывает RTC_DCHECK(buf.IsConsistent())
167 Вызывает MaybeZeroCompleteBuffer()
168 Записывает в size_ значение buf.size_
169 Записывает в capacity_ значение buf.capacity_
170 Объявляет — using std::swap;
171 Вызывает swap(data_, buf.data_)
172 Вызывает buf.data_.reset()
173 Вызывает buf.OnMovedFrom()
174 Возвращает *this
```

<a id="sym-2021623"></a>

## rtc::BufferT::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 177 · function

```
bool rtc::BufferT::operator ==(const BufferT & buf) const
```

AST · строки 177–192

```
178 Вызывает RTC_DCHECK(IsConsistent())
179 Если (size_ != buf.size_)
180   Возвращает false
182 Если (std::is_integral<T>::value)
184   Возвращает std::memcmp(data_.get(), buf.data_.get(), size_ * sizeof(T)) == 0
186 Цикл — for (size_t i = 0; i < size_; ++i)
187   Если (data_[i] != buf.data_[i])
188     Возвращает false
191 Возвращает true
```

<a id="sym-2021624"></a>

## rtc::BufferT::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 194 · function

```
bool rtc::BufferT::operator !=(const BufferT & buf) const
```

AST · строки 194–194

```
194 Возвращает !(*this == buf)
```

<a id="sym-2021625"></a>

## rtc::BufferT::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 196 · function

```
T & rtc::BufferT::operator [](size_t index)
```

Границы Ctags · строки 196–199

```
197 Вызывает RTC_DCHECK_LT(index, size_)
198 Возвращает data()[index]
```

<a id="sym-2021626"></a>

## rtc::BufferT::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 201 · function

```
T rtc::BufferT::operator [](size_t index) const
```

AST · строки 201–204

```
202 Вызывает RTC_DCHECK_LT(index, size_)
203 Возвращает data()[index]
```

<a id="sym-2021627"></a>

## rtc::BufferT::begin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 206 · function

```
T * rtc::BufferT::begin()
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает data()
```

<a id="sym-2021628"></a>

## rtc::BufferT::end

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 207 · function

```
T * rtc::BufferT::end()
```

AST · строки 207–207

```
207 Возвращает data() + size()
```

<a id="sym-2021629"></a>

## rtc::BufferT::begin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 208 · function

```
const T * rtc::BufferT::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает data()
```

<a id="sym-2021630"></a>

## rtc::BufferT::end

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 209 · function

```
const T * rtc::BufferT::end() const
```

AST · строки 209–209

```
209 Возвращает data() + size()
```

<a id="sym-2021631"></a>

## rtc::BufferT::cbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 210 · function

```
const T * rtc::BufferT::cbegin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает data()
```

<a id="sym-2021632"></a>

## rtc::BufferT::cend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 211 · function

```
const T * rtc::BufferT::cend() const
```

AST · строки 211–211

```
211 Возвращает data() + size()
```

<a id="sym-2021633"></a>

## rtc::BufferT::SetData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 218 · function

```
void rtc::BufferT::SetData(const U * data,size_t size)
```

AST · строки 218–226

```
219 Вызывает RTC_DCHECK(IsConsistent())
220 Объявляет — const size_t old_size = size_;
221 Записывает в size_ значение 0
222 Вызывает AppendData(data, size)
223 Если (ZeroOnFree && size_ < old_size)
224   Вызывает ZeroTrailingData(old_size - size_)
```

<a id="sym-2021634"></a>

## rtc::BufferT::SetData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 232 · function

```
void rtc::BufferT::SetData(const U (& array)[N])
```

Передаёт управление SetData с аргументами array, N. Сам вызов записан как отдельная инструкция.

AST · строки 232–234

```
233 Вызывает SetData(array, N)
```

<a id="sym-2021635"></a>

## rtc::BufferT::SetData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 239 · function

```
void rtc::BufferT::SetData(const W & w)
```

AST · строки 239–241

```
240 Вызывает SetData(w.data(), w.size())
```

<a id="sym-2021636"></a>

## rtc::BufferT::SetData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 256 · function

```
size_t rtc::BufferT::SetData(size_t max_elements,F && setter)
```

AST · строки 256–265

```
257 Вызывает RTC_DCHECK(IsConsistent())
258 Объявляет — const size_t old_size = size_;
259 Записывает в size_ значение 0
260 Объявляет — const size_t written = AppendData<U>(max_elements, std::forward<F>(setter));
261 Если (ZeroOnFree && size_ < old_size)
262   Вызывает ZeroTrailingData(old_size - size_)
264 Возвращает written
```

<a id="sym-2021637"></a>

## rtc::BufferT::AppendData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 272 · function

```
void rtc::BufferT::AppendData(const U * data,size_t size)
```

AST · строки 272–284

```
273 Если (size == 0)
274   Завершает вызов без значения
276 Вызывает RTC_DCHECK(data)
277 Вызывает RTC_DCHECK(IsConsistent())
278 Объявляет — const size_t new_size = size_ + size;
279 Вызывает EnsureCapacityWithHeadroom(new_size, true)
280 Операция — static_assert(sizeof(T) == sizeof(U), "");
281 Вызывает std::memcpy(data_.get() + size_, data, size * sizeof(U))
282 Записывает в size_ значение new_size
283 Вызывает RTC_DCHECK(IsConsistent())
```

<a id="sym-2021638"></a>

## rtc::BufferT::AppendData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 290 · function

```
void rtc::BufferT::AppendData(const U (& array)[N])
```

Передаёт управление AppendData с аргументами array, N. Сам вызов записан как отдельная инструкция.

AST · строки 290–292

```
291 Вызывает AppendData(array, N)
```

<a id="sym-2021639"></a>

## rtc::BufferT::AppendData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 297 · function

```
void rtc::BufferT::AppendData(const W & w)
```

AST · строки 297–299

```
298 Вызывает AppendData(w.data(), w.size())
```

<a id="sym-2021640"></a>

## rtc::BufferT::AppendData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 304 · function

```
void rtc::BufferT::AppendData(const U & item)
```

Передаёт управление AppendData с аргументами &item, 1. Сам вызов записан как отдельная инструкция.

AST · строки 304–306

```
305 Вызывает AppendData(&item, 1)
```

<a id="sym-2021641"></a>

## rtc::BufferT::AppendData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 321 · function

```
size_t rtc::BufferT::AppendData(size_t max_elements,F && setter)
```

AST · строки 321–332

```
322 Вызывает RTC_DCHECK(IsConsistent())
323 Объявляет — const size_t old_size = size_;
324 Вызывает SetSize(old_size + max_elements)
325 Объявляет — U* base_ptr = data<U>() + old_size;
326 Объявляет — size_t written_elements = setter(rtc::ArrayView<U>(base_ptr, max_elements));
328 Вызывает RTC_CHECK_LE(written_elements, max_elements)
329 Записывает в size_ значение old_size + written_elements
330 Вызывает RTC_DCHECK(IsConsistent())
331 Возвращает written_elements
```

<a id="sym-2021642"></a>

## rtc::BufferT::SetSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 338 · function

```
void rtc::BufferT::SetSize(size_t size)
```

AST · строки 338–345

```
339 Объявляет — const size_t old_size = size_;
340 Вызывает EnsureCapacityWithHeadroom(size, true)
341 Записывает в size_ значение size
342 Если (ZeroOnFree && size_ < old_size)
343   Вызывает ZeroTrailingData(old_size - size_)
```

<a id="sym-2021643"></a>

## rtc::BufferT::EnsureCapacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 350 · function

```
void rtc::BufferT::EnsureCapacity(size_t capacity)
```

Передаёт управление EnsureCapacityWithHeadroom с аргументами capacity, false. Сам вызов записан как отдельная инструкция.

AST · строки 350–354

```
353 Вызывает EnsureCapacityWithHeadroom(capacity, false)
```

<a id="sym-2021644"></a>

## rtc::BufferT::Clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 358 · function

```
void rtc::BufferT::Clear()
```

AST · строки 358–362

```
359 Вызывает MaybeZeroCompleteBuffer()
360 Записывает в size_ значение 0
361 Вызывает RTC_DCHECK(IsConsistent())
```

<a id="sym-2021645"></a>

## rtc::swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 365 · function

```
void rtc::swap(BufferT & a,BufferT & b)
```

AST · строки 365–370

```
366 Объявляет — using std::swap;
367 Вызывает swap(a.size_, b.size_)
368 Вызывает swap(a.capacity_, b.capacity_)
369 Вызывает swap(a.data_, b.data_)
```

<a id="sym-2021646"></a>

## rtc::BufferT::EnsureCapacityWithHeadroom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 373 · function

```
void rtc::BufferT::EnsureCapacityWithHeadroom(size_t capacity,bool extra_headroom)
```

AST · строки 373–395

```
374 Вызывает RTC_DCHECK(IsConsistent())
375 Если (capacity <= capacity_)
376   Завершает вызов без значения
383 Объявляет — const size_t new_capacity = extra_headroom ? std::max(capacity, capacity_ + capacity_ / 2) : capacity;
387 Объявляет — std::unique_ptr<T[]> new_data(new T[new_capacity]);
388 Если (data_ != nullptr)
389   Вызывает std::memcpy(new_data.get(), data_.get(), size_ * sizeof(T))
391 Вызывает MaybeZeroCompleteBuffer()
392 Записывает в data_ значение std::move(new_data)
393 Записывает в capacity_ значение new_capacity
394 Вызывает RTC_DCHECK(IsConsistent())
```

<a id="sym-2021647"></a>

## rtc::BufferT::MaybeZeroCompleteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 398 · function

```
void rtc::BufferT::MaybeZeroCompleteBuffer()
```

AST · строки 398–405

```
399 Если (ZeroOnFree && capacity_ > 0)
403   Вызывает ExplicitZeroMemory(data_.get(), capacity_ * sizeof(T))
```

<a id="sym-2021648"></a>

## rtc::BufferT::ZeroTrailingData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 408 · function

```
void rtc::BufferT::ZeroTrailingData(size_t count)
```

AST · строки 408–412

```
409 Вызывает RTC_DCHECK(IsConsistent())
410 Вызывает RTC_DCHECK_LE(count, capacity_ - size_)
411 Вызывает ExplicitZeroMemory(data_.get() + size_, count * sizeof(T))
```

<a id="sym-2021649"></a>

## rtc::BufferT::IsConsistent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 418 · function

```
bool rtc::BufferT::IsConsistent() const
```

AST · строки 418–420

```
419 Возвращает (data_ || capacity_ == 0) && capacity_ >= size_
```

<a id="sym-2021650"></a>

## rtc::BufferT::OnMovedFrom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer.h, строка 424 · function

```
void rtc::BufferT::OnMovedFrom()
```

AST · строки 424–436

```
425 Вызывает RTC_DCHECK(!data_)
426 Ветка препроцессора — #if RTC_DCHECK_IS_ON
428   Записывает в size_ значение 1
429   Записывает в capacity_ значение 0
430   Ветка препроцессора — #else
433     Записывает в size_ значение 0
434     Записывает в capacity_ значение 0
```

<a id="sym-2021651"></a>

## rtc::BufferQueue::BufferQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 29 · prototype

```
rtc::BufferQueue::BufferQueue(size_t capacity,size_t default_size)
```

Комментарий исходника

```
Creates a buffer queue with a given capacity and default buffer size.
```

<a id="sym-2021652"></a>

## rtc::BufferQueue::~BufferQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 30 · prototype

```
rtc::BufferQueue::~BufferQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021653"></a>

## rtc::BufferQueue::BufferQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 32 · prototype

```
rtc::BufferQueue::BufferQueue(const BufferQueue &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021654"></a>

## rtc::BufferQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 33 · prototype

```
BufferQueue & rtc::BufferQueue::operator =(const BufferQueue &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021655"></a>

## rtc::BufferQueue::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 36 · prototype

```
size_t rtc::BufferQueue::size() const
```

Комментарий исходника

```
Return number of queued buffers.
```

<a id="sym-2021656"></a>

## rtc::BufferQueue::Clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 39 · prototype

```
void rtc::BufferQueue::Clear()
```

Комментарий исходника

```
Clear the BufferQueue by moving all Buffers from `queue_` to `free_list_`.
```

<a id="sym-2021657"></a>

## rtc::BufferQueue::ReadFront

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 44 · prototype

```
bool rtc::BufferQueue::ReadFront(void * data,size_t bytes,size_t * bytes_read)
```

Комментарий исходника

```
ReadFront will only read one buffer at a time and will truncate buffers
that don't fit in the passed memory.
Returns true unless no data could be returned.
```

<a id="sym-2021658"></a>

## rtc::BufferQueue::WriteBack

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 48 · prototype

```
bool rtc::BufferQueue::WriteBack(const void * data,size_t bytes,size_t * bytes_written)
```

Комментарий исходника

```
WriteBack always writes either the complete memory or nothing.
Returns true unless no data could be written.
```

<a id="sym-2021659"></a>

## rtc::BufferQueue::is_writable

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 50 · function

```
bool rtc::BufferQueue::is_writable() const
```

AST · строки 50–53

```
51 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
52 Возвращает queue_.size() < capacity_
```

<a id="sym-2021660"></a>

## rtc::BufferQueue::is_readable

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 55 · function

```
bool rtc::BufferQueue::is_readable() const
```

AST · строки 55–58

```
56 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
57 Возвращает !queue_.empty()
```

<a id="sym-2021661"></a>

## rtc::BufferQueue::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 64 · prototype

```
std::deque<Buffer * > queue_ rtc::BufferQueue::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021662"></a>

## rtc::BufferQueue::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/buffer_queue.h, строка 65 · prototype

```
std::vector<Buffer * > free_list_ rtc::BufferQueue::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2021663"></a>

## rtc::ByteBufferWriterT::ByteBufferWriterT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 29 · function

```
rtc::ByteBufferWriterT::ByteBufferWriterT()
```

Передаёт управление Construct с аргументами nullptr, kDefaultCapacity. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает Construct(nullptr, kDefaultCapacity)
```

<a id="sym-2021664"></a>

## rtc::ByteBufferWriterT::ByteBufferWriterT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 30 · function

```
rtc::ByteBufferWriterT::ByteBufferWriterT(const char * bytes,size_t len)
```

Передаёт управление Construct с аргументами bytes, len. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает Construct(bytes, len)
```

<a id="sym-2021665"></a>

## rtc::ByteBufferWriterT::ByteBufferWriterT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 32 · prototype

```
rtc::ByteBufferWriterT::ByteBufferWriterT(const ByteBufferWriterT &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021666"></a>

## rtc::ByteBufferWriterT::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 33 · prototype

```
ByteBufferWriterT & rtc::ByteBufferWriterT::operator =(const ByteBufferWriterT &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021667"></a>

## rtc::ByteBufferWriterT::Data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 35 · function

```
const char * rtc::ByteBufferWriterT::Data() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает buffer_.data()
```

<a id="sym-2021668"></a>

## rtc::ByteBufferWriterT::Length

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 36 · function

```
size_t rtc::ByteBufferWriterT::Length() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает buffer_.size()
```

<a id="sym-2021669"></a>

## rtc::ByteBufferWriterT::Capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 37 · function

```
size_t rtc::ByteBufferWriterT::Capacity() const
```

Возвращает результат buffer_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает buffer_.capacity()
```

<a id="sym-2021670"></a>

## rtc::ByteBufferWriterT::WriteUInt8

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 41 · function

```
void rtc::ByteBufferWriterT::WriteUInt8(uint8_t val)
```

AST · строки 41–43

```
42 Вызывает WriteBytes(reinterpret_cast<const char*>(&val), 1)
```

<a id="sym-2021671"></a>

## rtc::ByteBufferWriterT::WriteUInt16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 44 · function

```
void rtc::ByteBufferWriterT::WriteUInt16(uint16_t val)
```

AST · строки 44–47

```
45 Объявляет — uint16_t v = HostToNetwork16(val);
46 Вызывает WriteBytes(reinterpret_cast<const char*>(&v), 2)
```

<a id="sym-2021672"></a>

## rtc::ByteBufferWriterT::WriteUInt24

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 48 · function

```
void rtc::ByteBufferWriterT::WriteUInt24(uint32_t val)
```

AST · строки 48–53

```
49 Объявляет — uint32_t v = HostToNetwork32(val);
50 Объявляет — char* start = reinterpret_cast<char*>(&v);
51 Операция — ++start
52 Вызывает WriteBytes(start, 3)
```

<a id="sym-2021673"></a>

## rtc::ByteBufferWriterT::WriteUInt32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 54 · function

```
void rtc::ByteBufferWriterT::WriteUInt32(uint32_t val)
```

AST · строки 54–57

```
55 Объявляет — uint32_t v = HostToNetwork32(val);
56 Вызывает WriteBytes(reinterpret_cast<const char*>(&v), 4)
```

<a id="sym-2021674"></a>

## rtc::ByteBufferWriterT::WriteUInt64

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 58 · function

```
void rtc::ByteBufferWriterT::WriteUInt64(uint64_t val)
```

AST · строки 58–61

```
59 Объявляет — uint64_t v = HostToNetwork64(val);
60 Вызывает WriteBytes(reinterpret_cast<const char*>(&v), 8)
```

<a id="sym-2021675"></a>

## rtc::ByteBufferWriterT::WriteUVarint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 65 · function

```
void rtc::ByteBufferWriterT::WriteUVarint(uint64_t val)
```

AST · строки 65–75

```
66 Цикл с условием — while (val >= 0x80)
69   Объявляет — char byte = static_cast<char>(val) | 0x80;
70   Вызывает WriteBytes(&byte, 1)
71   Обновляет val операцией >>= с 7
73 Объявляет — char last_byte = static_cast<char>(val);
74 Вызывает WriteBytes(&last_byte, 1)
```

<a id="sym-2021676"></a>

## rtc::ByteBufferWriterT::WriteString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 76 · function

```
void rtc::ByteBufferWriterT::WriteString(absl::string_view val)
```

AST · строки 76–78

```
77 Вызывает WriteBytes(val.data(), val.size())
```

<a id="sym-2021677"></a>

## rtc::ByteBufferWriterT::WriteBytes

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 79 · function

```
void rtc::ByteBufferWriterT::WriteBytes(const char * val,size_t len)
```

Передаёт управление buffer_.AppendData с аргументами val, len. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает buffer_.AppendData(val, len)
```

<a id="sym-2021678"></a>

## rtc::ByteBufferWriterT::ReserveWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 84 · function

```
char * rtc::ByteBufferWriterT::ReserveWriteBuffer(size_t len)
```

AST · строки 84–87

```
85 Вызывает buffer_.SetSize(buffer_.size() + len)
86 Возвращает buffer_.data()
```

<a id="sym-2021679"></a>

## rtc::ByteBufferWriterT::Resize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 90 · function

```
void rtc::ByteBufferWriterT::Resize(size_t size)
```

Передаёт управление buffer_.SetSize с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает buffer_.SetSize(size)
```

<a id="sym-2021680"></a>

## rtc::ByteBufferWriterT::Clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 93 · function

```
void rtc::ByteBufferWriterT::Clear()
```

Передаёт управление buffer_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает buffer_.Clear()
```

<a id="sym-2021681"></a>

## rtc::ByteBufferWriterT::Construct

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 98 · function

```
void rtc::ByteBufferWriterT::Construct(const char * bytes,size_t size)
```

AST · строки 98–104

```
99 Если (bytes)
100   Вызывает buffer_.AppendData(bytes, size)
101 Иначе
102   Вызывает buffer_.EnsureCapacity(size)
```

<a id="sym-2021682"></a>

## rtc::ByteBufferWriter::ByteBufferWriter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 114 · prototype

```
rtc::ByteBufferWriter::ByteBufferWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021683"></a>

## rtc::ByteBufferWriter::ByteBufferWriter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 115 · prototype

```
rtc::ByteBufferWriter::ByteBufferWriter(const char * bytes,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021684"></a>

## rtc::ByteBufferWriter::ByteBufferWriter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 117 · prototype

```
rtc::ByteBufferWriter::ByteBufferWriter(const ByteBufferWriter &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021685"></a>

## rtc::ByteBufferWriter::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 118 · prototype

```
ByteBufferWriter & rtc::ByteBufferWriter::operator =(const ByteBufferWriter &)
```

Явное объявление · строки 118–118

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021686"></a>

## rtc::ByteBufferReader::ByteBufferReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 125 · prototype

```
rtc::ByteBufferReader::ByteBufferReader(const char * bytes,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021687"></a>

## rtc::ByteBufferReader::ByteBufferReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 128 · prototype

```
rtc::ByteBufferReader::ByteBufferReader(const char * bytes)
```

Комментарий исходника

```
Initializes buffer from a zero-terminated string.
```

<a id="sym-2021688"></a>

## rtc::ByteBufferReader::ByteBufferReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 130 · prototype

```
rtc::ByteBufferReader::ByteBufferReader(const Buffer & buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021689"></a>

## rtc::ByteBufferReader::ByteBufferReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 132 · prototype

```
rtc::ByteBufferReader::ByteBufferReader(const ByteBufferWriter & buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021690"></a>

## rtc::ByteBufferReader::ByteBufferReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 134 · prototype

```
rtc::ByteBufferReader::ByteBufferReader(const ByteBufferReader &)
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021691"></a>

## rtc::ByteBufferReader::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 135 · prototype

```
ByteBufferReader & rtc::ByteBufferReader::operator =(const ByteBufferReader &)
```

Явное объявление · строки 135–135

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021692"></a>

## rtc::ByteBufferReader::Data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 138 · function

```
const char * rtc::ByteBufferReader::Data() const
```

AST · строки 138–138

```
138 Возвращает bytes_ + start_
```

<a id="sym-2021693"></a>

## rtc::ByteBufferReader::Length

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 140 · function

```
size_t rtc::ByteBufferReader::Length() const
```

AST · строки 140–140

```
140 Возвращает end_ - start_
```

<a id="sym-2021694"></a>

## rtc::ByteBufferReader::ReadUInt8

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 144 · prototype

```
bool rtc::ByteBufferReader::ReadUInt8(uint8_t * val)
```

Комментарий исходника

```
Read a next value from the buffer. Return false if there isn't
enough data left for the specified type.
```

<a id="sym-2021695"></a>

## rtc::ByteBufferReader::ReadUInt16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 145 · prototype

```
bool rtc::ByteBufferReader::ReadUInt16(uint16_t * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021696"></a>

## rtc::ByteBufferReader::ReadUInt24

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 146 · prototype

```
bool rtc::ByteBufferReader::ReadUInt24(uint32_t * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021697"></a>

## rtc::ByteBufferReader::ReadUInt32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 147 · prototype

```
bool rtc::ByteBufferReader::ReadUInt32(uint32_t * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021698"></a>

## rtc::ByteBufferReader::ReadUInt64

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 148 · prototype

```
bool rtc::ByteBufferReader::ReadUInt64(uint64_t * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021699"></a>

## rtc::ByteBufferReader::ReadUVarint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 149 · prototype

```
bool rtc::ByteBufferReader::ReadUVarint(uint64_t * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021700"></a>

## rtc::ByteBufferReader::ReadBytes

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 150 · prototype

```
bool rtc::ByteBufferReader::ReadBytes(char * val,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021701"></a>

## rtc::ByteBufferReader::ReadString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 154 · prototype

```
bool rtc::ByteBufferReader::ReadString(std::string * val,size_t len)
```

Комментарий исходника

```
Appends next `len` bytes from the buffer to `val`. Returns false
if there is less than `len` bytes left.
```

<a id="sym-2021702"></a>

## rtc::ByteBufferReader::Consume

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 160 · prototype

```
bool rtc::ByteBufferReader::Consume(size_t size)
```

Комментарий исходника

```
Moves current position `size` bytes forward. Returns false if
there is less than `size` bytes left in the buffer. Consume doesn't
permanently remove data, so remembered read positions are still valid
after this call.
```

<a id="sym-2021703"></a>

## rtc::ByteBufferReader::Construct

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_buffer.h, строка 163 · prototype

```
void rtc::ByteBufferReader::Construct(const char * bytes,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021704"></a>

## rtc::Set8

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 101 · function

```
void rtc::Set8(void * memory,size_t offset,uint8_t v)
```

AST · строки 101–103

```
102 Записывает в static_cast<uint8_t*>(memory)[offset] значение v
```

<a id="sym-2021705"></a>

## rtc::Get8

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 105 · function

```
uint8_t rtc::Get8(const void * memory,size_t offset)
```

AST · строки 105–107

```
106 Возвращает static_cast<const uint8_t*>(memory)[offset]
```

<a id="sym-2021706"></a>

## rtc::SetBE16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 109 · function

```
void rtc::SetBE16(void * memory,uint16_t v)
```

AST · строки 109–111

```
110 Записывает в *static_cast<uint16_t*>(memory) значение htobe16(v)
```

<a id="sym-2021707"></a>

## rtc::SetBE32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 113 · function

```
void rtc::SetBE32(void * memory,uint32_t v)
```

AST · строки 113–115

```
114 Записывает в *static_cast<uint32_t*>(memory) значение htobe32(v)
```

<a id="sym-2021708"></a>

## rtc::SetBE64

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 117 · function

```
void rtc::SetBE64(void * memory,uint64_t v)
```

AST · строки 117–119

```
118 Записывает в *static_cast<uint64_t*>(memory) значение htobe64(v)
```

<a id="sym-2021709"></a>

## rtc::GetBE16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 121 · function

```
uint16_t rtc::GetBE16(const void * memory)
```

AST · строки 121–123

```
122 Возвращает be16toh(*static_cast<const uint16_t*>(memory))
```

<a id="sym-2021710"></a>

## rtc::GetBE32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 125 · function

```
uint32_t rtc::GetBE32(const void * memory)
```

AST · строки 125–127

```
126 Возвращает be32toh(*static_cast<const uint32_t*>(memory))
```

<a id="sym-2021711"></a>

## rtc::GetBE64

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 129 · function

```
uint64_t rtc::GetBE64(const void * memory)
```

AST · строки 129–131

```
130 Возвращает be64toh(*static_cast<const uint64_t*>(memory))
```

<a id="sym-2021712"></a>

## rtc::SetLE16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 133 · function

```
void rtc::SetLE16(void * memory,uint16_t v)
```

AST · строки 133–135

```
134 Записывает в *static_cast<uint16_t*>(memory) значение htole16(v)
```

<a id="sym-2021713"></a>

## rtc::SetLE32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 137 · function

```
void rtc::SetLE32(void * memory,uint32_t v)
```

AST · строки 137–139

```
138 Записывает в *static_cast<uint32_t*>(memory) значение htole32(v)
```

<a id="sym-2021714"></a>

## rtc::SetLE64

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 141 · function

```
void rtc::SetLE64(void * memory,uint64_t v)
```

AST · строки 141–143

```
142 Записывает в *static_cast<uint64_t*>(memory) значение htole64(v)
```

<a id="sym-2021715"></a>

## rtc::GetLE16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 145 · function

```
uint16_t rtc::GetLE16(const void * memory)
```

AST · строки 145–147

```
146 Возвращает le16toh(*static_cast<const uint16_t*>(memory))
```

<a id="sym-2021716"></a>

## rtc::GetLE32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 149 · function

```
uint32_t rtc::GetLE32(const void * memory)
```

AST · строки 149–151

```
150 Возвращает le32toh(*static_cast<const uint32_t*>(memory))
```

<a id="sym-2021717"></a>

## rtc::GetLE64

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 153 · function

```
uint64_t rtc::GetLE64(const void * memory)
```

AST · строки 153–155

```
154 Возвращает le64toh(*static_cast<const uint64_t*>(memory))
```

<a id="sym-2021718"></a>

## rtc::IsHostBigEndian

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 158 · function

```
bool rtc::IsHostBigEndian()
```

AST · строки 158–164

```
159 Ветка препроцессора — #if defined(WEBRTC_ARCH_BIG_ENDIAN)
160   Возвращает true
161   Ветка препроцессора — #else
162     Возвращает false
```

<a id="sym-2021719"></a>

## rtc::HostToNetwork16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 166 · function

```
uint16_t rtc::HostToNetwork16(uint16_t n)
```

Возвращает результат htobe16 с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–168

```
167 Возвращает htobe16(n)
```

<a id="sym-2021720"></a>

## rtc::HostToNetwork32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 170 · function

```
uint32_t rtc::HostToNetwork32(uint32_t n)
```

Возвращает результат htobe32 с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает htobe32(n)
```

<a id="sym-2021721"></a>

## rtc::HostToNetwork64

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 174 · function

```
uint64_t rtc::HostToNetwork64(uint64_t n)
```

Возвращает результат htobe64 с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает htobe64(n)
```

<a id="sym-2021722"></a>

## rtc::NetworkToHost16

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 178 · function

```
uint16_t rtc::NetworkToHost16(uint16_t n)
```

Возвращает результат be16toh с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает be16toh(n)
```

<a id="sym-2021723"></a>

## rtc::NetworkToHost32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 182 · function

```
uint32_t rtc::NetworkToHost32(uint32_t n)
```

Возвращает результат be32toh с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–184

```
183 Возвращает be32toh(n)
```

<a id="sym-2021724"></a>

## rtc::NetworkToHost64

Source/ThirdParty/WebRTC/5414/Include/rtc_base/byte_order.h, строка 186 · function

```
uint64_t rtc::NetworkToHost64(uint64_t n)
```

Возвращает результат be64toh с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает be64toh(n)
```

<a id="sym-2021725"></a>

## webrtc::callback_list_impl::CallbackListReceivers::CallbackListReceivers

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 29 · prototype

```
webrtc::callback_list_impl::CallbackListReceivers::CallbackListReceivers()
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается CallbackListReceivers(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2021726"></a>

## webrtc::callback_list_impl::CallbackListReceivers::CallbackListReceivers

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 30 · prototype

```
webrtc::callback_list_impl::CallbackListReceivers::CallbackListReceivers(const CallbackListReceivers &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021727"></a>

## webrtc::callback_list_impl::CallbackListReceivers::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 31 · prototype

```
CallbackListReceivers & webrtc::callback_list_impl::CallbackListReceivers::operator =(const CallbackListReceivers &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021728"></a>

## webrtc::callback_list_impl::CallbackListReceivers::CallbackListReceivers

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 32 · prototype

```
webrtc::callback_list_impl::CallbackListReceivers::CallbackListReceivers(CallbackListReceivers &&)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021729"></a>

## webrtc::callback_list_impl::CallbackListReceivers::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 33 · prototype

```
CallbackListReceivers & webrtc::callback_list_impl::CallbackListReceivers::operator =(CallbackListReceivers &&)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021730"></a>

## webrtc::callback_list_impl::CallbackListReceivers::~CallbackListReceivers

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 34 · prototype

```
webrtc::callback_list_impl::CallbackListReceivers::~CallbackListReceivers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021731"></a>

## webrtc::callback_list_impl::CallbackListReceivers::AddReceiver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 37 · function

```
RTC_NO_INLINE void webrtc::callback_list_impl::CallbackListReceivers::AddReceiver(const void * removal_tag,UntypedFunctionArgsT args)
```

AST · строки 37–42

```
39 Вызывает RTC_CHECK(!send_in_progress_)
40 Вызывает RTC_DCHECK(removal_tag != nullptr)
41 Вызывает receivers_.push_back({removal_tag, UntypedFunction::Create(args)})
```

<a id="sym-2021732"></a>

## webrtc::callback_list_impl::CallbackListReceivers::AddReceiver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 45 · function

```
RTC_NO_INLINE void webrtc::callback_list_impl::CallbackListReceivers::AddReceiver(UntypedFunctionArgsT args)
```

AST · строки 45–48

```
46 Вызывает RTC_CHECK(!send_in_progress_)
47 Вызывает receivers_.push_back({nullptr, UntypedFunction::Create(args)})
```

<a id="sym-2021733"></a>

## webrtc::callback_list_impl::CallbackListReceivers::RemoveReceivers

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 50 · prototype

```
void webrtc::callback_list_impl::CallbackListReceivers::RemoveReceivers(const void * removal_tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021734"></a>

## webrtc::callback_list_impl::CallbackListReceivers::Foreach

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 52 · prototype

```
void webrtc::callback_list_impl::CallbackListReceivers::Foreach(rtc::FunctionView<void (UntypedFunction &)> fv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021735"></a>

## webrtc::callback_list_impl::CallbackListReceivers::pending_removal_tag

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 60 · function

```
const void * webrtc::callback_list_impl::CallbackListReceivers::pending_removal_tag() const
```

Применяет унарный оператор & к send_in_progress_ и возвращает результат.

AST · строки 60–60

```
60 Возвращает &send_in_progress_
```

<a id="sym-2021736"></a>

## webrtc::CallbackList::CallbackList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 173 · prototype

```
webrtc::CallbackList::CallbackList()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021737"></a>

## webrtc::CallbackList::CallbackList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 174 · prototype

```
webrtc::CallbackList::CallbackList(const CallbackList &)
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021738"></a>

## webrtc::CallbackList::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 175 · prototype

```
CallbackList & webrtc::CallbackList::operator =(const CallbackList &)
```

Явное объявление · строки 175–175

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021739"></a>

## webrtc::CallbackList::CallbackList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 176 · prototype

```
webrtc::CallbackList::CallbackList(CallbackList &&)
```

Явное объявление · строки 176–176

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021740"></a>

## webrtc::CallbackList::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 177 · prototype

```
CallbackList & webrtc::CallbackList::operator =(CallbackList &&)
```

Явное объявление · строки 177–177

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021741"></a>

## webrtc::CallbackList::AddReceiver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 186 · function

```
void webrtc::CallbackList::AddReceiver(const void * removal_tag,F && f)
```

AST · строки 186–190

```
187 Вызывает receivers_.AddReceiver( removal_tag, UntypedFunction::PrepareArgs<void(ArgT...)>(std::forward<F>(f)))
```

<a id="sym-2021742"></a>

## webrtc::CallbackList::AddReceiver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 194 · function

```
void webrtc::CallbackList::AddReceiver(F && f)
```

AST · строки 194–197

```
195 Вызывает receivers_.AddReceiver( UntypedFunction::PrepareArgs<void(ArgT...)>(std::forward<F>(f)))
```

<a id="sym-2021743"></a>

## webrtc::CallbackList::RemoveReceivers

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 200 · function

```
void webrtc::CallbackList::RemoveReceivers(const void * removal_tag)
```

Передаёт управление receivers_.RemoveReceivers с аргументами removal_tag. Сам вызов записан как отдельная инструкция.

AST · строки 200–202

```
201 Вызывает receivers_.RemoveReceivers(removal_tag)
```

<a id="sym-2021744"></a>

## webrtc::CallbackList::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 211 · function

```
void webrtc::CallbackList::Send(ArgU &&...args)
```

AST · строки 211–215

```
212 Вызывает receivers_.Foreach([&](UntypedFunction& f) { f.Call<void(ArgT...)>(std::forward<ArgU>(args)...); })
```

<a id="sym-2021745"></a>

## webrtc::CallbackList::Send::__anone66d13950102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/callback_list.h, строка 212 · function

```
webrtc::CallbackList::Send::__anone66d13950102(UntypedFunction& f)
```

Лямбда AST · строки 212–214

```
212 Захват лямбды — [&]
213 Вызывает f.Call<void(ArgT...)>(std::forward<ArgU>(args)...)
```

<a id="sym-2021746"></a>

## rtc_FatalMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 35 · prototype

```
RTC_NORETURN void rtc_FatalMessage(const char * file,int line,const char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021747"></a>

## rtc_SetFatalLogCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 62 · prototype

```
void rtc_SetFatalLogCallback(rtc_OnFatalLogCallback_t callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021748"></a>

## rtc::webrtc_checks_impl::WriteFatalLog

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 143 · prototype

```
RTC_NORETURN void rtc::webrtc_checks_impl::WriteFatalLog(const char * file,int line,absl::string_view output)
```

Комментарий исходника

```
These two functions are public so they can be overridden from
webrtc_overrides in chromium.
```

<a id="sym-2021749"></a>

## rtc::webrtc_checks_impl::WriteFatalLog

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 146 · prototype

```
RTC_NORETURN void rtc::webrtc_checks_impl::WriteFatalLog(absl::string_view output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021750"></a>

## rtc::webrtc_checks_impl::FatalLog

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 149 · prototype

```
RTC_NORETURN RTC_EXPORT void rtc::webrtc_checks_impl::FatalLog(const char * file,int line,const char * message,const CheckArgType * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021751"></a>

## rtc::webrtc_checks_impl::FatalLog

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 155 · prototype

```
RTC_NORETURN RTC_EXPORT void rtc::webrtc_checks_impl::FatalLog(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021752"></a>

## rtc::webrtc_checks_impl::Val::Type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 162 · function

```
CheckArgType rtc::webrtc_checks_impl::Val::Type()
```

AST · строки 162–162

```
162 Возвращает N
```

<a id="sym-2021753"></a>

## rtc::webrtc_checks_impl::Val::GetVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 163 · function

```
T rtc::webrtc_checks_impl::Val::GetVal() const
```

AST · строки 163–163

```
163 Возвращает val
```

<a id="sym-2021754"></a>

## rtc::webrtc_checks_impl::ToStringVal::Type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 171 · function

```
CheckArgType rtc::webrtc_checks_impl::ToStringVal::Type()
```

AST · строки 171–171

```
171 Возвращает CheckArgType::kStdString
```

<a id="sym-2021755"></a>

## rtc::webrtc_checks_impl::ToStringVal::GetVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 172 · function

```
const std::string * rtc::webrtc_checks_impl::ToStringVal::GetVal() const
```

Применяет унарный оператор & к val и возвращает результат.

AST · строки 172–172

```
172 Возвращает &val
```

<a id="sym-2021756"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 176 · function

```
Val<CheckArgType::kInt,int> rtc::webrtc_checks_impl::MakeVal(int x)
```

AST · строки 176–178

```
177 Возвращает {x}
```

<a id="sym-2021757"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 179 · function

```
Val<CheckArgType::kLong,long> rtc::webrtc_checks_impl::MakeVal(long x)
```

AST · строки 179–181

```
180 Возвращает {x}
```

<a id="sym-2021758"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 182 · function

```
Val<CheckArgType::kLongLong,long long> rtc::webrtc_checks_impl::MakeVal(long long x)
```

AST · строки 182–184

```
183 Возвращает {x}
```

<a id="sym-2021759"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 185 · function

```
Val<CheckArgType::kUInt,unsigned int> rtc::webrtc_checks_impl::MakeVal(unsigned int x)
```

AST · строки 185–187

```
186 Возвращает {x}
```

<a id="sym-2021760"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 188 · function

```
Val<CheckArgType::kULong,unsigned long> rtc::webrtc_checks_impl::MakeVal(unsigned long x)
```

AST · строки 188–190

```
189 Возвращает {x}
```

<a id="sym-2021761"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 191 · function

```
Val<CheckArgType::kULongLong,unsigned long long> rtc::webrtc_checks_impl::MakeVal(unsigned long long x)
```

AST · строки 191–194

```
193 Возвращает {x}
```

<a id="sym-2021762"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 196 · function

```
Val<CheckArgType::kDouble,double> rtc::webrtc_checks_impl::MakeVal(double x)
```

AST · строки 196–198

```
197 Возвращает {x}
```

<a id="sym-2021763"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 199 · function

```
Val<CheckArgType::kLongDouble,long double> rtc::webrtc_checks_impl::MakeVal(long double x)
```

AST · строки 199–201

```
200 Возвращает {x}
```

<a id="sym-2021764"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 203 · function

```
Val<CheckArgType::kCharP,const char * > rtc::webrtc_checks_impl::MakeVal(const char * x)
```

AST · строки 203–205

```
204 Возвращает {x}
```

<a id="sym-2021765"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 206 · function

```
Val<CheckArgType::kStdString,const std::string * > rtc::webrtc_checks_impl::MakeVal(const std::string & x)
```

AST · строки 206–209

```
208 Возвращает {&x}
```

<a id="sym-2021766"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 210 · function

```
Val<CheckArgType::kStringView,const absl::string_view * > rtc::webrtc_checks_impl::MakeVal(const absl::string_view & x)
```

AST · строки 210–213

```
212 Возвращает {&x}
```

<a id="sym-2021767"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 215 · function

```
Val<CheckArgType::kVoidP,const void * > rtc::webrtc_checks_impl::MakeVal(const void * x)
```

AST · строки 215–217

```
216 Возвращает {x}
```

<a id="sym-2021768"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 220 · function

```
Val<CheckArgType::kVoidP,const void * > rtc::webrtc_checks_impl::MakeVal(const rtc::scoped_refptr<T> & p)
```

AST · строки 220–223

```
222 Возвращает {p.get()}
```

<a id="sym-2021769"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 229 · function

```
decltype() MakeVal (T x) rtc::webrtc_checks_impl::MakeVal(std::declval<absl::underlying_type_t<T>> ())
```

AST · строки 229–232

```
231 Возвращает {static_cast<absl::underlying_type_t<T>>(x)}
```

<a id="sym-2021770"></a>

## rtc::webrtc_checks_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 235 · function

```
ToStringVal rtc::webrtc_checks_impl::MakeVal(const T & x)
```

AST · строки 235–237

```
236 Возвращает {ToLogString(x)}
```

<a id="sym-2021771"></a>

## rtc::webrtc_checks_impl::LogStreamer::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 251 · function

```
RTC_FORCE_INLINE LogStreamer<V> rtc::webrtc_checks_impl::LogStreamer::operator <<(U arg) const
```

AST · строки 251–253

```
252 Возвращает LogStreamer<V>(MakeVal(arg), this)
```

<a id="sym-2021772"></a>

## rtc::webrtc_checks_impl::LogStreamer::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 259 · function

```
RTC_FORCE_INLINE LogStreamer<V> rtc::webrtc_checks_impl::LogStreamer::operator <<(const U & arg) const
```

AST · строки 259–261

```
260 Возвращает LogStreamer<V>(MakeVal(arg), this)
```

<a id="sym-2021773"></a>

## rtc::webrtc_checks_impl::LogStreamer::Call

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 265 · function

```
RTC_NORETURN RTC_FORCE_INLINE void rtc::webrtc_checks_impl::LogStreamer::Call(const char * file,const int line,const char * message,const Us &...args)
```

AST · строки 265–271

```
269 Объявляет — static constexpr CheckArgType t[] = {Us::Type()..., CheckArgType::kEnd};
270 Вызывает FatalLog(file, line, message, t, args.GetVal()...)
```

<a id="sym-2021774"></a>

## rtc::webrtc_checks_impl::LogStreamer::CallCheckOp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 274 · function

```
RTC_NORETURN RTC_FORCE_INLINE void rtc::webrtc_checks_impl::LogStreamer::CallCheckOp(const char * file,const int line,const char * message,const Us &...args)
```

AST · строки 274–281

```
278 Объявляет — static constexpr CheckArgType t[] = {CheckArgType::kCheckOp, Us::Type()..., CheckArgType::kEnd};
280 Вызывает FatalLog(file, line, message, t, args.GetVal()...)
```

<a id="sym-2021775"></a>

## rtc::webrtc_checks_impl::LogStreamer::Call

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 284 · function

```
RTC_NORETURN RTC_FORCE_INLINE void rtc::webrtc_checks_impl::LogStreamer::Call(const char * file,const int line)
```

Передаёт управление FatalLog с аргументами file, line. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает FatalLog(file, line)
```

<a id="sym-2021776"></a>

## rtc::webrtc_checks_impl::LogStreamer::LogStreamer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 296 · function

```
RTC_FORCE_INLINE rtc::webrtc_checks_impl::LogStreamer::LogStreamer(T arg,const LogStreamer<Ts...> * prior)
```

Границы Ctags · строки 296–297

```
297 Пустое тело функции.
```

<a id="sym-2021777"></a>

## rtc::webrtc_checks_impl::LogStreamer::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 303 · function

```
RTC_FORCE_INLINE LogStreamer<V,T,Ts...> rtc::webrtc_checks_impl::LogStreamer::operator <<(U arg) const
```

AST · строки 303–305

```
304 Возвращает LogStreamer<V, T, Ts...>(MakeVal(arg), this)
```

<a id="sym-2021778"></a>

## rtc::webrtc_checks_impl::LogStreamer::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 311 · function

```
RTC_FORCE_INLINE LogStreamer<V,T,Ts...> rtc::webrtc_checks_impl::LogStreamer::operator <<(const U & arg) const
```

AST · строки 311–313

```
312 Возвращает LogStreamer<V, T, Ts...>(MakeVal(arg), this)
```

<a id="sym-2021779"></a>

## rtc::webrtc_checks_impl::LogStreamer::Call

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 317 · function

```
RTC_NORETURN RTC_FORCE_INLINE void rtc::webrtc_checks_impl::LogStreamer::Call(const char * file,const int line,const char * message,const Us &...args) const
```

Передаёт управление prior_->Call с аргументами file, line, message, arg_, args.... Сам вызов записан как отдельная инструкция.

AST · строки 317–322

```
321 Вызывает prior_->Call(file, line, message, arg_, args...)
```

<a id="sym-2021780"></a>

## rtc::webrtc_checks_impl::LogStreamer::CallCheckOp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 325 · function

```
RTC_NORETURN RTC_FORCE_INLINE void rtc::webrtc_checks_impl::LogStreamer::CallCheckOp(const char * file,const int line,const char * message,const Us &...args) const
```

Передаёт управление prior_->CallCheckOp с аргументами file, line, message, arg_, args.... Сам вызов записан как отдельная инструкция.

AST · строки 325–330

```
329 Вызывает prior_->CallCheckOp(file, line, message, arg_, args...)
```

<a id="sym-2021781"></a>

## rtc::webrtc_checks_impl::LogStreamer::Call

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 333 · function

```
RTC_NORETURN RTC_FORCE_INLINE void rtc::webrtc_checks_impl::LogStreamer::Call(const char * file,const int line) const
```

Передаёт управление prior_->Call с аргументами file, line. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает prior_->Call(file, line)
```

<a id="sym-2021782"></a>

## rtc::webrtc_checks_impl::FatalLogCall::FatalLogCall

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 350 · function

```
rtc::webrtc_checks_impl::FatalLogCall::FatalLogCall(const char * file,int line,const char * message)
```

AST · строки 350–351

```
351 Инициализирует — : file_(file), line_(line), message_(message)
351 Пустое тело функции.
```

<a id="sym-2021783"></a>

## rtc::webrtc_checks_impl::FatalLogCall::operator &

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 355 · function

```
RTC_NORETURN RTC_FORCE_INLINE void rtc::webrtc_checks_impl::FatalLogCall::operator &(const LogStreamer<Ts...> & streamer)
```

AST · строки 355–363

```
357 Ветка препроцессора — #if RTC_CHECK_MSG_ENABLED
358   Операция — isCheckOp ? streamer.CallCheckOp(file_, line_, message_) : streamer.Call(file_, line_, message_)
360   Ветка препроцессора — #else
361     Вызывает streamer.Call(file_, line_)
```

<a id="sym-2021784"></a>

## rtc::webrtc_checks_impl::UnreachableCodeReached

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 376 · prototype

```
RTC_NORETURN RTC_EXPORT void rtc::webrtc_checks_impl::UnreachableCodeReached(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021785"></a>

## rtc::webrtc_checks_impl::UnreachableCodeReached

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 383 · prototype

```
RTC_NORETURN RTC_EXPORT void rtc::webrtc_checks_impl::UnreachableCodeReached()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021786"></a>

## rtc::CheckedDivExact

Source/ThirdParty/WebRTC/5414/Include/rtc_base/checks.h, строка 495 · function

```
T rtc::CheckedDivExact(T a,T b)
```

AST · строки 495–498

```
496 Операция — RTC_CHECK_EQ(a % b, 0) << a << " is not evenly divisible by " << b
497 Возвращает a / b
```

<a id="sym-2021787"></a>

## webrtc::flat_containers_internal::GetFirst::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 32 · function

```
const Key & webrtc::flat_containers_internal::GetFirst::operator ()(const std::pair<Key,Mapped> & p) const
```

Границы Ctags · строки 32–34

```
33 Возвращает p.first
```

<a id="sym-2021788"></a>

## webrtc::flat_map::at

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 223 · prototype

```
mapped_type & webrtc::flat_map::at(const K & key)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021798)

Комментарий исходника

```
Out-of-bound calls to at() will CHECK.
```

<a id="sym-2021789"></a>

## webrtc::flat_map::at

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 225 · prototype

```
const mapped_type & webrtc::flat_map::at(const K & key) const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021799)

<a id="sym-2021790"></a>

## webrtc::flat_map::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 235 · prototype

```
mapped_type & webrtc::flat_map::operator [](const key_type & key)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021800)

<a id="sym-2021791"></a>

## webrtc::flat_map::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 236 · prototype

```
mapped_type & webrtc::flat_map::operator [](key_type && key)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021801)

<a id="sym-2021792"></a>

## webrtc::flat_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 239 · prototype

```
std::pair<iterator,bool> webrtc::flat_map::insert_or_assign(K && key,M && obj)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021802)

<a id="sym-2021793"></a>

## webrtc::flat_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 241 · prototype

```
iterator webrtc::flat_map::insert_or_assign(const_iterator hint,K && key,M && obj)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021803)

<a id="sym-2021794"></a>

## webrtc::flat_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 246 · prototype

```
std::enable_if_t<std::is_constructible<key_type,K &&>::value,std::pair<iterator,bool>> webrtc::flat_map::try_emplace(K && key,Args &&...args)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021804)

<a id="sym-2021795"></a>

## webrtc::flat_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 250 · prototype

```
std::enable_if_t<std::is_constructible<key_type,K &&>::value,iterator> webrtc::flat_map::try_emplace(const_iterator hint,K && key,Args &&...args)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021805)

<a id="sym-2021796"></a>

## webrtc::flat_map::swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 257 · prototype

```
void webrtc::flat_map::swap(flat_map & other)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021806)

<a id="sym-2021797"></a>

## webrtc::swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 259 · function

```
void webrtc::swap(flat_map & lhs,flat_map & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 259–259

```
259 Вызывает lhs.swap(rhs)
```

<a id="sym-2021798"></a>

## webrtc::flat_map::at

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 267 · function

```
mapped_type & webrtc::flat_map::at(const K & key)
```

AST · строки 267–272

```
269 Объявляет — iterator found = tree::find(key);
270 Вызывает RTC_CHECK(found != tree::end())
271 Возвращает found->second
```

<a id="sym-2021799"></a>

## webrtc::flat_map::at

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 276 · function

```
const mapped_type & webrtc::flat_map::at(const K & key) const
```

AST · строки 276–281

```
278 Объявляет — const_iterator found = tree::find(key);
279 Вызывает RTC_CHECK(found != tree::cend())
280 Возвращает found->second
```

<a id="sym-2021800"></a>

## webrtc::flat_map::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 287 · function

```
mapped_type & webrtc::flat_map::operator [](const key_type & key)
```

AST · строки 287–293

```
289 Объявляет — iterator found = tree::lower_bound(key);
290 Если (found == tree::end() || tree::key_comp()(key, found->first))
291   Записывает в found значение tree::unsafe_emplace(found, key, mapped_type())
292 Возвращает found->second
```

<a id="sym-2021801"></a>

## webrtc::flat_map::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 296 · function

```
mapped_type & webrtc::flat_map::operator [](key_type && key)
```

AST · строки 296–302

```
298 Объявляет — iterator found = tree::lower_bound(key);
299 Если (found == tree::end() || tree::key_comp()(key, found->first))
300   Записывает в found значение tree::unsafe_emplace(found, std::move(key), mapped_type())
301 Возвращает found->second
```

<a id="sym-2021802"></a>

## webrtc::flat_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 306 · function

```
std::pair<iterator,bool> webrtc::flat_map::insert_or_assign(K && key,M && obj)
```

AST · строки 306–314

```
309 Объявляет — auto result = tree::emplace_key_args(key, std::forward<K>(key), std::forward<M>(obj));
311 Если (!result.second)
312   Записывает в result.first->second значение std::forward<M>(obj)
313 Возвращает result
```

<a id="sym-2021803"></a>

## webrtc::flat_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 318 · function

```
iterator webrtc::flat_map::insert_or_assign(const_iterator hint,K && key,M && obj)
```

AST · строки 318–327

```
322 Объявляет — auto result = tree::emplace_hint_key_args(hint, key, std::forward<K>(key), std::forward<M>(obj));
324 Если (!result.second)
325   Записывает в result.first->second значение std::forward<M>(obj)
326 Возвращает result.first
```

<a id="sym-2021804"></a>

## webrtc::flat_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 331 · function

```
std::enable_if_t<std::is_constructible<key_type,K &&>::value,std::pair<iterator,bool>> webrtc::flat_map::try_emplace(K && key,Args &&...args)
```

AST · строки 331–339

```
335 Возвращает tree::emplace_key_args( key, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(key)), std::forward_as_tuple(std::forward<Args>(args)...))
```

<a id="sym-2021805"></a>

## webrtc::flat_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 343 · function

```
std::enable_if_t<std::is_constructible<key_type,K &&>::value,iterator> webrtc::flat_map::try_emplace(const_iterator hint,K && key,Args &&...args)
```

AST · строки 343–352

```
347 Возвращает tree::emplace_hint_key_args( hint, key, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(key)), std::forward_as_tuple(std::forward<Args>(args)...)) .first
```

<a id="sym-2021806"></a>

## webrtc::flat_map::swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_map.h, строка 358 · function

```
void webrtc::flat_map::swap(flat_map & other)
```

Передаёт управление tree::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 358–360

```
359 Вызывает tree::swap(other)
```

<a id="sym-2021807"></a>

## webrtc::sorted_unique_t::sorted_unique_t

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 31 · prototype

```
webrtc::sorted_unique_t::sorted_unique_t()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021808"></a>

## webrtc::flat_containers_internal::is_sorted_and_unique

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 40 · function

```
bool webrtc::flat_containers_internal::is_sorted_and_unique(const Range & range,Comp comp)
```

AST · строки 40–45

```
44 Возвращает absl::c_adjacent_find(range, std::not_fn(comp)) == std::end(range)
```

<a id="sym-2021809"></a>

## webrtc::flat_containers_internal::ToArrayImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 70 · function

```
std::array<U,N> webrtc::flat_containers_internal::ToArrayImpl(const T (& data)[N],std::index_sequence<I...>)
```

AST · строки 70–73

```
72 Возвращает {{data[I]...}}
```

<a id="sym-2021810"></a>

## webrtc::flat_containers_internal::ToArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 76 · function

```
std::array<U,N> webrtc::flat_containers_internal::ToArray(const T (& data)[N])
```

AST · строки 76–78

```
77 Возвращает ToArrayImpl<U>(data, std::make_index_sequence<N>())
```

<a id="sym-2021811"></a>

## webrtc::flat_containers_internal::Assign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 83 · function

```
void webrtc::flat_containers_internal::Assign(T & lhs,T && rhs)
```

AST · строки 83–85

```
84 Записывает в lhs значение std::move(rhs)
```

<a id="sym-2021812"></a>

## webrtc::flat_containers_internal::Assign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 88 · function

```
void webrtc::flat_containers_internal::Assign(std::pair<T,U> & lhs,std::pair<T,U> && rhs)
```

AST · строки 88–91

```
89 Вызывает Assign(lhs.first, std::move(rhs.first))
90 Вызывает Assign(lhs.second, std::move(rhs.second))
```

<a id="sym-2021813"></a>

## webrtc::flat_containers_internal::Swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 95 · function

```
void webrtc::flat_containers_internal::Swap(T & lhs,T & rhs)
```

AST · строки 95–99

```
96 Объявляет — T tmp = std::move(lhs);
97 Вызывает Assign(lhs, std::move(rhs))
98 Вызывает Assign(rhs, std::move(tmp))
```

<a id="sym-2021814"></a>

## webrtc::flat_containers_internal::Prev

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 103 · function

```
BidirIt webrtc::flat_containers_internal::Prev(BidirIt it)
```

AST · строки 103–105

```
104 Возвращает --it
```

<a id="sym-2021815"></a>

## webrtc::flat_containers_internal::Next

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 109 · function

```
InputIt webrtc::flat_containers_internal::Next(InputIt it)
```

AST · строки 109–111

```
110 Возвращает ++it
```

<a id="sym-2021816"></a>

## webrtc::flat_containers_internal::InsertionSort

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 118 · function

```
void webrtc::flat_containers_internal::InsertionSort(BidirIt first,BidirIt last,const Compare & comp)
```

AST · строки 118–126

```
119 Если (first == last)
120   Завершает вызов без значения
122 Цикл — for (auto it = Next(first); it != last; ++it)
123   Цикл — for (auto curr = it; curr != first && comp(*curr, *Prev(curr)); --curr)
124     Вызывает Swap(*curr, *Prev(curr))
```

<a id="sym-2021817"></a>

## webrtc::flat_containers_internal::flat_tree::value_compare::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 153 · function

```
bool webrtc::flat_containers_internal::flat_tree::value_compare::operator ()(const value_type & left,const value_type & right) const
```

AST · строки 153–157

```
155 Объявляет — GetKeyFromValue extractor;
156 Возвращает comp(extractor(left), extractor(right))
```

<a id="sym-2021818"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 190 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021819"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 191 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(const flat_tree &)
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021820"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 192 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(flat_tree &&)
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021821"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 194 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(const key_compare & comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021822"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 197 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(InputIterator first,InputIterator last,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2021823"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 201 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(const container_type & items,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2021824"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 204 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(container_type && items,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2021825"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 207 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(std::initializer_list<value_type> ilist,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2021826"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 211 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(sorted_unique_t,InputIterator first,InputIterator last,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2021827"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 216 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(sorted_unique_t,const container_type & items,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2021828"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 220 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(sorted_unique_t,container_type && items,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2021829"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 224 · prototype

```
webrtc::flat_containers_internal::flat_tree::flat_tree(sorted_unique_t,std::initializer_list<value_type> ilist,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2021830"></a>

## webrtc::flat_containers_internal::flat_tree::~flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 228 · prototype

```
webrtc::flat_containers_internal::flat_tree::~flat_tree()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2021831"></a>

## webrtc::flat_containers_internal::flat_tree::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 235 · prototype

```
flat_tree & webrtc::flat_containers_internal::flat_tree::operator =(const flat_tree &)
```

Явное объявление · строки 235–235

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2021832"></a>

## webrtc::flat_containers_internal::flat_tree::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 236 · prototype

```
flat_tree & webrtc::flat_containers_internal::flat_tree::operator =(flat_tree &&)
```

Явное объявление · строки 236–236

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2021833"></a>

## webrtc::flat_containers_internal::flat_tree::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 238 · prototype

```
flat_tree & webrtc::flat_containers_internal::flat_tree::operator =(std::initializer_list<value_type> ilist)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021908)

Комментарий исходника

```
Takes the first if there are duplicates in the initializer list.
```

<a id="sym-2021834"></a>

## webrtc::flat_containers_internal::flat_tree::reserve

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 249 · prototype

```
void webrtc::flat_containers_internal::flat_tree::reserve(size_type new_capacity)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021909)

<a id="sym-2021835"></a>

## webrtc::flat_containers_internal::flat_tree::capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 250 · prototype

```
size_type webrtc::flat_containers_internal::flat_tree::capacity() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021910)

<a id="sym-2021836"></a>

## webrtc::flat_containers_internal::flat_tree::shrink_to_fit

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 251 · prototype

```
void webrtc::flat_containers_internal::flat_tree::shrink_to_fit()
```

[Разбор связанной реализации](symbols-2022.md#sym-2021911)

<a id="sym-2021837"></a>

## webrtc::flat_containers_internal::flat_tree::clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 258 · prototype

```
void webrtc::flat_containers_internal::flat_tree::clear()
```

[Разбор связанной реализации](symbols-2022.md#sym-2021912)

<a id="sym-2021838"></a>

## webrtc::flat_containers_internal::flat_tree::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 260 · prototype

```
size_type webrtc::flat_containers_internal::flat_tree::size() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021913)

<a id="sym-2021839"></a>

## webrtc::flat_containers_internal::flat_tree::max_size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 261 · prototype

```
size_type webrtc::flat_containers_internal::flat_tree::max_size() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021914)

<a id="sym-2021840"></a>

## webrtc::flat_containers_internal::flat_tree::empty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 262 · prototype

```
bool webrtc::flat_containers_internal::flat_tree::empty() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021915)

<a id="sym-2021841"></a>

## webrtc::flat_containers_internal::flat_tree::begin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 270 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::begin()
```

[Разбор связанной реализации](symbols-2022.md#sym-2021916)

<a id="sym-2021842"></a>

## webrtc::flat_containers_internal::flat_tree::begin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 271 · prototype

```
const_iterator webrtc::flat_containers_internal::flat_tree::begin() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021917)

<a id="sym-2021843"></a>

## webrtc::flat_containers_internal::flat_tree::cbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 272 · prototype

```
const_iterator webrtc::flat_containers_internal::flat_tree::cbegin() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021918)

<a id="sym-2021844"></a>

## webrtc::flat_containers_internal::flat_tree::end

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 274 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::end()
```

[Разбор связанной реализации](symbols-2022.md#sym-2021919)

<a id="sym-2021845"></a>

## webrtc::flat_containers_internal::flat_tree::end

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 275 · prototype

```
const_iterator webrtc::flat_containers_internal::flat_tree::end() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021920)

<a id="sym-2021846"></a>

## webrtc::flat_containers_internal::flat_tree::cend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 276 · prototype

```
const_iterator webrtc::flat_containers_internal::flat_tree::cend() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021921)

<a id="sym-2021847"></a>

## webrtc::flat_containers_internal::flat_tree::rbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 278 · prototype

```
reverse_iterator webrtc::flat_containers_internal::flat_tree::rbegin()
```

[Разбор связанной реализации](symbols-2022.md#sym-2021922)

<a id="sym-2021848"></a>

## webrtc::flat_containers_internal::flat_tree::rbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 279 · prototype

```
const_reverse_iterator webrtc::flat_containers_internal::flat_tree::rbegin() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021923)

<a id="sym-2021849"></a>

## webrtc::flat_containers_internal::flat_tree::crbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 280 · prototype

```
const_reverse_iterator webrtc::flat_containers_internal::flat_tree::crbegin() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021924)

<a id="sym-2021850"></a>

## webrtc::flat_containers_internal::flat_tree::rend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 282 · prototype

```
reverse_iterator webrtc::flat_containers_internal::flat_tree::rend()
```

[Разбор связанной реализации](symbols-2022.md#sym-2021925)

<a id="sym-2021851"></a>

## webrtc::flat_containers_internal::flat_tree::rend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 283 · prototype

```
const_reverse_iterator webrtc::flat_containers_internal::flat_tree::rend() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021926)

<a id="sym-2021852"></a>

## webrtc::flat_containers_internal::flat_tree::crend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 284 · prototype

```
const_reverse_iterator webrtc::flat_containers_internal::flat_tree::crend() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021927)

<a id="sym-2021853"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 296 · prototype

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::insert(const value_type & val)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021928)

<a id="sym-2021854"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 297 · prototype

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::insert(value_type && val)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021929)

<a id="sym-2021855"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 299 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::insert(const_iterator position_hint,const value_type & x)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021930)

<a id="sym-2021856"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 300 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::insert(const_iterator position_hint,value_type && x)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021931)

<a id="sym-2021857"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 305 · prototype

```
void webrtc::flat_containers_internal::flat_tree::insert(InputIterator first,InputIterator last)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021932)

Комментарий исходника

```
This method inserts the values from the range [first, last) into the
current tree.
```

<a id="sym-2021858"></a>

## webrtc::flat_containers_internal::flat_tree::emplace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 308 · prototype

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::emplace(Args &&...args)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021934)

<a id="sym-2021859"></a>

## webrtc::flat_containers_internal::flat_tree::emplace_hint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 311 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::emplace_hint(const_iterator position_hint,Args &&...args)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021935)

<a id="sym-2021860"></a>

## webrtc::flat_containers_internal::flat_tree::extract

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 320 · prototype

```
container_type webrtc::flat_containers_internal::flat_tree::extract()
```

Комментарий исходника

```
Extracts the container_type and returns it to the caller. Ensures that
`this` is `empty()` afterwards.
```

<a id="sym-2021861"></a>

## webrtc::flat_containers_internal::flat_tree::replace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 324 · prototype

```
void webrtc::flat_containers_internal::flat_tree::replace(container_type && body)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021937)

Комментарий исходника

```
Replaces the container_type with `body`. Expects that `body` is sorted
and has no repeated elements with regard to value_comp().
```

<a id="sym-2021862"></a>

## webrtc::flat_containers_internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 337 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::erase(iterator position)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021938)

<a id="sym-2021863"></a>

## webrtc::flat_containers_internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 341 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::erase(const_iterator position)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021939)

Комментарий исходника

```
Artificially templatized to break ambiguity if `iterator` and
`const_iterator` are the same type.
```

<a id="sym-2021864"></a>

## webrtc::flat_containers_internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 342 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::erase(const_iterator first,const_iterator last)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021941)

<a id="sym-2021865"></a>

## webrtc::flat_containers_internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 344 · prototype

```
size_type webrtc::flat_containers_internal::flat_tree::erase(const K & key)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021940)

<a id="sym-2021866"></a>

## webrtc::flat_containers_internal::flat_tree::key_comp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 349 · prototype

```
key_compare webrtc::flat_containers_internal::flat_tree::key_comp() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021942)

<a id="sym-2021867"></a>

## webrtc::flat_containers_internal::flat_tree::value_comp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 350 · prototype

```
value_compare webrtc::flat_containers_internal::flat_tree::value_comp() const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021943)

<a id="sym-2021868"></a>

## webrtc::flat_containers_internal::flat_tree::count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 358 · prototype

```
size_type webrtc::flat_containers_internal::flat_tree::count(const K & key) const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021944)

<a id="sym-2021869"></a>

## webrtc::flat_containers_internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 361 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::find(const K & key)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021945)

<a id="sym-2021870"></a>

## webrtc::flat_containers_internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 364 · prototype

```
const_iterator webrtc::flat_containers_internal::flat_tree::find(const K & key) const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021946)

<a id="sym-2021871"></a>

## webrtc::flat_containers_internal::flat_tree::contains

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 367 · prototype

```
bool webrtc::flat_containers_internal::flat_tree::contains(const K & key) const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021947)

<a id="sym-2021872"></a>

## webrtc::flat_containers_internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 370 · prototype

```
std::pair<iterator,iterator> webrtc::flat_containers_internal::flat_tree::equal_range(const K & key)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021948)

<a id="sym-2021873"></a>

## webrtc::flat_containers_internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 373 · prototype

```
std::pair<const_iterator,const_iterator> webrtc::flat_containers_internal::flat_tree::equal_range(const K & key) const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021949)

<a id="sym-2021874"></a>

## webrtc::flat_containers_internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 376 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::lower_bound(const K & key)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021950)

<a id="sym-2021875"></a>

## webrtc::flat_containers_internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 379 · prototype

```
const_iterator webrtc::flat_containers_internal::flat_tree::lower_bound(const K & key) const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021951)

<a id="sym-2021876"></a>

## webrtc::flat_containers_internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 382 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::upper_bound(const K & key)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021952)

<a id="sym-2021877"></a>

## webrtc::flat_containers_internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 385 · prototype

```
const_iterator webrtc::flat_containers_internal::flat_tree::upper_bound(const K & key) const
```

[Разбор связанной реализации](symbols-2022.md#sym-2021953)

<a id="sym-2021878"></a>

## webrtc::flat_containers_internal::flat_tree::swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 398 · prototype

```
void webrtc::flat_containers_internal::flat_tree::swap(flat_tree & other)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021954)

<a id="sym-2021879"></a>

## webrtc::flat_containers_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 400 · function

```
bool webrtc::flat_containers_internal::operator ==(const flat_tree & lhs,const flat_tree & rhs)
```

Результат определяет оператор == для левого операнда lhs.body_ и правого операнда rhs.body_.

AST · строки 400–402

```
401 Возвращает lhs.body_ == rhs.body_
```

<a id="sym-2021880"></a>

## webrtc::flat_containers_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 404 · function

```
bool webrtc::flat_containers_internal::operator !=(const flat_tree & lhs,const flat_tree & rhs)
```

AST · строки 404–406

```
405 Возвращает !(lhs == rhs)
```

<a id="sym-2021881"></a>

## webrtc::flat_containers_internal::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 408 · function

```
bool webrtc::flat_containers_internal::operator <(const flat_tree & lhs,const flat_tree & rhs)
```

Результат определяет оператор < для левого операнда lhs.body_ и правого операнда rhs.body_.

AST · строки 408–410

```
409 Возвращает lhs.body_ < rhs.body_
```

<a id="sym-2021882"></a>

## webrtc::flat_containers_internal::operator >

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 412 · function

```
bool webrtc::flat_containers_internal::operator >(const flat_tree & lhs,const flat_tree & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 412–414

```
413 Возвращает rhs < lhs
```

<a id="sym-2021883"></a>

## webrtc::flat_containers_internal::operator >=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 416 · function

```
bool webrtc::flat_containers_internal::operator >=(const flat_tree & lhs,const flat_tree & rhs)
```

AST · строки 416–418

```
417 Возвращает !(lhs < rhs)
```

<a id="sym-2021884"></a>

## webrtc::flat_containers_internal::operator <=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 420 · function

```
bool webrtc::flat_containers_internal::operator <=(const flat_tree & lhs,const flat_tree & rhs)
```

AST · строки 420–422

```
421 Возвращает !(lhs > rhs)
```

<a id="sym-2021885"></a>

## webrtc::flat_containers_internal::swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 424 · function

```
void webrtc::flat_containers_internal::swap(flat_tree & lhs,flat_tree & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 424–424

```
424 Вызывает lhs.swap(rhs)
```

<a id="sym-2021886"></a>

## webrtc::flat_containers_internal::flat_tree::unsafe_emplace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 430 · prototype

```
iterator webrtc::flat_containers_internal::flat_tree::unsafe_emplace(const_iterator position,Args &&...args)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021955)

Комментарий исходника

```
Emplaces a new item into the tree that is known not to be in it. This
is for implementing map operator[].
```

<a id="sym-2021887"></a>

## webrtc::flat_containers_internal::flat_tree::emplace_key_args

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 437 · prototype

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::emplace_key_args(const K & key,Args &&...args)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021956)

Комментарий исходника

```
Attempts to emplace a new element with key `key`. Only if `key` is not yet
present, construct value_type from `args` and insert it. Returns an
iterator to the element with key `key` and a bool indicating whether an
insertion happened.
```

<a id="sym-2021888"></a>

## webrtc::flat_containers_internal::flat_tree::emplace_hint_key_args

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 442 · prototype

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::emplace_hint_key_args(const_iterator hint,const K & key,Args &&...args)
```

[Разбор связанной реализации](symbols-2022.md#sym-2021957)

Комментарий исходника

```
Similar to `emplace_key_args`, but checks `hint` first as a possible
insertion position.
```

<a id="sym-2021889"></a>

## webrtc::flat_containers_internal::flat_tree::KeyValueCompare::KeyValueCompare

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 451 · function

```
webrtc::flat_containers_internal::flat_tree::KeyValueCompare::KeyValueCompare(const key_compare & comp)
```

AST · строки 451–451

```
451 Инициализирует — : comp_(comp)
451 Пустое тело функции.
```

<a id="sym-2021890"></a>

## webrtc::flat_containers_internal::flat_tree::KeyValueCompare::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 454 · function

```
bool webrtc::flat_containers_internal::flat_tree::KeyValueCompare::operator ()(const T & lhs,const U & rhs) const
```

AST · строки 454–456

```
455 Возвращает comp_(extract_if_value_type(lhs), extract_if_value_type(rhs))
```

<a id="sym-2021891"></a>

## webrtc::flat_containers_internal::flat_tree::KeyValueCompare::extract_if_value_type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 459 · function

```
const key_type & webrtc::flat_containers_internal::flat_tree::KeyValueCompare::extract_if_value_type(const value_type & v) const
```

Границы Ctags · строки 459–462

```
460 Объявляет — GetKeyFromValue extractor;
461 Возвращает extractor(v)
```

<a id="sym-2021892"></a>

## webrtc::flat_containers_internal::flat_tree::KeyValueCompare::extract_if_value_type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 465 · function

```
const K & webrtc::flat_containers_internal::flat_tree::KeyValueCompare::extract_if_value_type(const K & k) const
```

Границы Ctags · строки 465–467

```
466 Возвращает k
```

<a id="sym-2021893"></a>

## webrtc::flat_containers_internal::flat_tree::const_cast_it

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 472 · function

```
iterator webrtc::flat_containers_internal::flat_tree::const_cast_it(const_iterator c_it)
```

AST · строки 472–475

```
473 Объявляет — auto distance = std::distance(cbegin(), c_it);
474 Возвращает std::next(begin(), distance)
```

<a id="sym-2021894"></a>

## webrtc::flat_containers_internal::flat_tree::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 483 · function

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::insert_or_assign(V && val)
```

AST · строки 483–491

```
484 Объявляет — auto position = lower_bound(GetKeyFromValue()(val));
486 Если (position == end() || value_comp()(val, *position))
487   Возвращает {body_.emplace(position, std::forward<V>(val)), true}
489 Записывает в *position значение std::forward<V>(val)
490 Возвращает {position, false}
```

<a id="sym-2021895"></a>

## webrtc::flat_containers_internal::flat_tree::append_or_assign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 499 · function

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::append_or_assign(iterator first,iterator last,V && val)
```

AST · строки 499–514

```
502 Объявляет — auto position = std::lower_bound(first, last, val, value_comp());
504 Если (position == last || value_comp()(val, *position))
507   Объявляет — const difference_type distance = std::distance(begin(), position);
508   Вызывает body_.emplace_back(std::forward<V>(val))
509   Возвращает {std::next(begin(), distance), true}
512 Записывает в *position значение std::forward<V>(val)
513 Возвращает {position, false}
```

<a id="sym-2021896"></a>

## webrtc::flat_containers_internal::flat_tree::append_unique

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 522 · function

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::append_unique(iterator first,iterator last,V && val)
```

AST · строки 522–536

```
525 Объявляет — auto position = std::lower_bound(first, last, val, value_comp());
527 Если (position == last || value_comp()(val, *position))
530   Объявляет — const difference_type distance = std::distance(begin(), position);
531   Вызывает body_.emplace_back(std::forward<V>(val))
532   Возвращает {std::next(begin(), distance), true}
535 Возвращает {position, false}
```

<a id="sym-2021897"></a>

## webrtc::flat_containers_internal::flat_tree::sort_and_unique

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 538 · function

```
void webrtc::flat_containers_internal::flat_tree::sort_and_unique(iterator first,iterator last)
```

AST · строки 538–545

```
540 Вызывает std::stable_sort(first, last, value_comp())
543 Объявляет — auto equal_comp = std::not_fn(value_comp());
544 Вызывает erase(std::unique(first, last, equal_comp), last)
```

<a id="sym-2021898"></a>

## webrtc::flat_containers_internal::flat_tree::sort_and_unique

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 547 · function

```
void webrtc::flat_containers_internal::flat_tree::sort_and_unique()
```

AST · строки 547–547

```
547 Вызывает sort_and_unique(begin(), end())
```

<a id="sym-2021899"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 567 · function

```
webrtc::flat_containers_internal::flat_tree::flat_tree(const KeyCompare & comp)
```

AST · строки 567–569

```
569 Инициализирует — : comp_(comp)
569 Пустое тело функции.
```

<a id="sym-2021900"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 573 · function

```
webrtc::flat_containers_internal::flat_tree::flat_tree(InputIterator first,InputIterator last,const KeyCompare & comp)
```

AST · строки 573–579

```
577 Инициализирует — : comp_(comp), body_(first, last)
578 Вызывает sort_and_unique()
```

<a id="sym-2021901"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 582 · function

```
webrtc::flat_containers_internal::flat_tree::flat_tree(const container_type & items,const KeyCompare & comp)
```

AST · строки 582–587

```
585 Инициализирует — : comp_(comp), body_(items)
586 Вызывает sort_and_unique()
```

<a id="sym-2021902"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 590 · function

```
webrtc::flat_containers_internal::flat_tree::flat_tree(container_type && items,const KeyCompare & comp)
```

AST · строки 590–595

```
593 Инициализирует — : comp_(comp), body_(std::move(items))
594 Вызывает sort_and_unique()
```

<a id="sym-2021903"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 598 · function

```
webrtc::flat_containers_internal::flat_tree::flat_tree(std::initializer_list<value_type> ilist,const KeyCompare & comp)
```

AST · строки 598–601

```
601 Инициализирует — : flat_tree(std::begin(ilist), std::end(ilist), comp)
601 Пустое тело функции.
```

<a id="sym-2021904"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 605 · function

```
webrtc::flat_containers_internal::flat_tree::flat_tree(sorted_unique_t,InputIterator first,InputIterator last,const KeyCompare & comp)
```

AST · строки 605–612

```
610 Инициализирует — : comp_(comp), body_(first, last)
611 Вызывает RTC_DCHECK(is_sorted_and_unique(*this, value_comp()))
```

<a id="sym-2021905"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 615 · function

```
webrtc::flat_containers_internal::flat_tree::flat_tree(sorted_unique_t,const container_type & items,const KeyCompare & comp)
```

AST · строки 615–621

```
619 Инициализирует — : comp_(comp), body_(items)
620 Вызывает RTC_DCHECK(is_sorted_and_unique(*this, value_comp()))
```

<a id="sym-2021906"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 624 · function

```
webrtc::flat_containers_internal::flat_tree::flat_tree(sorted_unique_t,container_type && items,const KeyCompare & comp)
```

AST · строки 624–630

```
628 Инициализирует — : comp_(comp), body_(std::move(items))
629 Вызывает RTC_DCHECK(is_sorted_and_unique(*this, value_comp()))
```

<a id="sym-2021907"></a>

## webrtc::flat_containers_internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 633 · function

```
webrtc::flat_containers_internal::flat_tree::flat_tree(sorted_unique_t,std::initializer_list<value_type> ilist,const KeyCompare & comp)
```

AST · строки 633–637

```
637 Инициализирует — : flat_tree(sorted_unique, std::begin(ilist), std::end(ilist), comp)
637 Пустое тело функции.
```

<a id="sym-2021908"></a>

## webrtc::flat_containers_internal::flat_tree::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 643 · function

```
flat_tree & webrtc::flat_containers_internal::flat_tree::operator =(std::initializer_list<value_type> ilist)
```

AST · строки 643–648

```
645 Записывает в body_ значение ilist
646 Вызывает sort_and_unique()
647 Возвращает *this
```

<a id="sym-2021909"></a>

## webrtc::flat_containers_internal::flat_tree::reserve

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 654 · function

```
void webrtc::flat_containers_internal::flat_tree::reserve(size_type new_capacity)
```

Передаёт управление body_.reserve с аргументами new_capacity. Сам вызов записан как отдельная инструкция.

AST · строки 654–657

```
656 Вызывает body_.reserve(new_capacity)
```

<a id="sym-2021910"></a>

## webrtc::flat_containers_internal::flat_tree::capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 660 · function

```
size_type webrtc::flat_containers_internal::flat_tree::capacity() const
```

Возвращает результат body_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает body_.capacity()
```

<a id="sym-2021911"></a>

## webrtc::flat_containers_internal::flat_tree::shrink_to_fit

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 666 · function

```
void webrtc::flat_containers_internal::flat_tree::shrink_to_fit()
```

Передаёт управление body_.shrink_to_fit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 666–668

```
667 Вызывает body_.shrink_to_fit()
```

<a id="sym-2021912"></a>

## webrtc::flat_containers_internal::flat_tree::clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 674 · function

```
void webrtc::flat_containers_internal::flat_tree::clear()
```

Передаёт управление body_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 674–676

```
675 Вызывает body_.clear()
```

<a id="sym-2021913"></a>

## webrtc::flat_containers_internal::flat_tree::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 679 · function

```
size_type webrtc::flat_containers_internal::flat_tree::size() const
```

Возвращает результат body_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает body_.size()
```

<a id="sym-2021914"></a>

## webrtc::flat_containers_internal::flat_tree::max_size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 686 · function

```
size_type webrtc::flat_containers_internal::flat_tree::max_size() const
```

Возвращает результат body_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает body_.max_size()
```

<a id="sym-2021915"></a>

## webrtc::flat_containers_internal::flat_tree::empty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 692 · function

```
bool webrtc::flat_containers_internal::flat_tree::empty() const
```

Возвращает результат body_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает body_.empty()
```

<a id="sym-2021916"></a>

## webrtc::flat_containers_internal::flat_tree::begin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 701 · function

```
iterator webrtc::flat_containers_internal::flat_tree::begin()
```

Возвращает результат body_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–704

```
703 Возвращает body_.begin()
```

<a id="sym-2021917"></a>

## webrtc::flat_containers_internal::flat_tree::begin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 707 · function

```
const_iterator webrtc::flat_containers_internal::flat_tree::begin() const
```

Возвращает результат std::begin с аргументами body_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает std::begin(body_)
```

<a id="sym-2021918"></a>

## webrtc::flat_containers_internal::flat_tree::cbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 713 · function

```
const_iterator webrtc::flat_containers_internal::flat_tree::cbegin() const
```

Возвращает результат body_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает body_.cbegin()
```

<a id="sym-2021919"></a>

## webrtc::flat_containers_internal::flat_tree::end

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 719 · function

```
iterator webrtc::flat_containers_internal::flat_tree::end()
```

Возвращает результат body_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 719–721

```
720 Возвращает body_.end()
```

<a id="sym-2021920"></a>

## webrtc::flat_containers_internal::flat_tree::end

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 724 · function

```
const_iterator webrtc::flat_containers_internal::flat_tree::end() const
```

Возвращает результат std::end с аргументами body_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–727

```
726 Возвращает std::end(body_)
```

<a id="sym-2021921"></a>

## webrtc::flat_containers_internal::flat_tree::cend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 730 · function

```
const_iterator webrtc::flat_containers_internal::flat_tree::cend() const
```

Возвращает результат body_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–733

```
732 Возвращает body_.cend()
```

<a id="sym-2021922"></a>

## webrtc::flat_containers_internal::flat_tree::rbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 736 · function

```
reverse_iterator webrtc::flat_containers_internal::flat_tree::rbegin()
```

Возвращает результат body_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–739

```
738 Возвращает body_.rbegin()
```

<a id="sym-2021923"></a>

## webrtc::flat_containers_internal::flat_tree::rbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 742 · function

```
const_reverse_iterator webrtc::flat_containers_internal::flat_tree::rbegin() const
```

Возвращает результат body_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–745

```
744 Возвращает body_.rbegin()
```

<a id="sym-2021924"></a>

## webrtc::flat_containers_internal::flat_tree::crbegin

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 748 · function

```
const_reverse_iterator webrtc::flat_containers_internal::flat_tree::crbegin() const
```

Возвращает результат body_.crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–751

```
750 Возвращает body_.crbegin()
```

<a id="sym-2021925"></a>

## webrtc::flat_containers_internal::flat_tree::rend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 754 · function

```
reverse_iterator webrtc::flat_containers_internal::flat_tree::rend()
```

Возвращает результат body_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–757

```
756 Возвращает body_.rend()
```

<a id="sym-2021926"></a>

## webrtc::flat_containers_internal::flat_tree::rend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 760 · function

```
const_reverse_iterator webrtc::flat_containers_internal::flat_tree::rend() const
```

Возвращает результат body_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает body_.rend()
```

<a id="sym-2021927"></a>

## webrtc::flat_containers_internal::flat_tree::crend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 766 · function

```
const_reverse_iterator webrtc::flat_containers_internal::flat_tree::crend() const
```

Возвращает результат body_.crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–769

```
768 Возвращает body_.crend()
```

<a id="sym-2021928"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 778 · function

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::insert(const value_type & val)
```

AST · строки 778–781

```
780 Возвращает emplace_key_args(GetKeyFromValue()(val), val)
```

<a id="sym-2021929"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 784 · function

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::insert(value_type && val)
```

AST · строки 784–787

```
786 Возвращает emplace_key_args(GetKeyFromValue()(val), std::move(val))
```

<a id="sym-2021930"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 790 · function

```
iterator webrtc::flat_containers_internal::flat_tree::insert(const_iterator position_hint,const value_type & val)
```

AST · строки 790–795

```
793 Возвращает emplace_hint_key_args(position_hint, GetKeyFromValue()(val), val) .first
```

<a id="sym-2021931"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 798 · function

```
iterator webrtc::flat_containers_internal::flat_tree::insert(const_iterator position_hint,value_type && val)
```

AST · строки 798–804

```
801 Возвращает emplace_hint_key_args(position_hint, GetKeyFromValue()(val), std::move(val)) .first
```

<a id="sym-2021932"></a>

## webrtc::flat_containers_internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 808 · function

```
void webrtc::flat_containers_internal::flat_tree::insert(InputIterator first,InputIterator last)
```

AST · строки 808–844

```
811 Если (first == last)
812   Завершает вызов без значения
816 Если (is_multipass<InputIterator>() && std::next(first) == last)
817   Вызывает insert(end(), *first)
818   Завершает вызов без значения
823 Объявляет — auto middle = [this, size = size()] { return std::next(begin(), size); };
826 Объявляет — difference_type pos_first_new = size();
830 Цикл — for (; first != last; ++first)
831   Объявляет — std::pair<iterator, bool> result = append_unique(begin(), middle(), *first);
832   Если (result.second)
833     Записывает в pos_first_new значение std::min(pos_first_new, std::distance(begin(), result.first))
841 Вызывает sort_and_unique(middle(), end())
842 Вызывает std::inplace_merge(std::next(begin(), pos_first_new), middle(), end(), value_comp())
```

<a id="sym-2021933"></a>

## webrtc::flat_containers_internal::flat_tree::insert::__anon9be2ee080102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 823 · function

```
webrtc::flat_containers_internal::flat_tree::insert::__anon9be2ee080102
```

Лямбда AST · строки 823–823

```
823 Захват лямбды — [this, size = size()]
823 Возвращает std::next(begin(), size)
```

<a id="sym-2021934"></a>

## webrtc::flat_containers_internal::flat_tree::emplace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 848 · function

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::emplace(Args &&...args)
```

AST · строки 848–851

```
850 Возвращает insert(value_type(std::forward<Args>(args)...))
```

<a id="sym-2021935"></a>

## webrtc::flat_containers_internal::flat_tree::emplace_hint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 855 · function

```
iterator webrtc::flat_containers_internal::flat_tree::emplace_hint(const_iterator position_hint,Args &&...args)
```

AST · строки 855–859

```
858 Возвращает insert(position_hint, value_type(std::forward<Args>(args)...))
```

<a id="sym-2021936"></a>

## webrtc::flat_containers_internal::flat_tree::extract

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 866 · function

```
auto webrtc::flat_containers_internal::flat_tree::extract()
```

AST · строки 866–868

```
867 Возвращает std::exchange(body_, container_type())
```

<a id="sym-2021937"></a>

## webrtc::flat_containers_internal::flat_tree::replace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 871 · function

```
void webrtc::flat_containers_internal::flat_tree::replace(container_type && body)
```

AST · строки 871–877

```
875 Вызывает RTC_DCHECK(is_sorted_and_unique(body, value_comp()))
876 Записывает в body_ значение std::move(body)
```

<a id="sym-2021938"></a>

## webrtc::flat_containers_internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 883 · function

```
iterator webrtc::flat_containers_internal::flat_tree::erase(iterator position)
```

AST · строки 883–887

```
885 Вызывает RTC_CHECK(position != body_.end())
886 Возвращает body_.erase(position)
```

<a id="sym-2021939"></a>

## webrtc::flat_containers_internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 891 · function

```
iterator webrtc::flat_containers_internal::flat_tree::erase(const_iterator position)
```

AST · строки 891–895

```
893 Вызывает RTC_CHECK(position != body_.end())
894 Возвращает body_.erase(position)
```

<a id="sym-2021940"></a>

## webrtc::flat_containers_internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 899 · function

```
size_type webrtc::flat_containers_internal::flat_tree::erase(const K & val)
```

AST · строки 899–905

```
901 Объявляет — auto eq_range = equal_range(val);
902 Объявляет — auto res = std::distance(eq_range.first, eq_range.second);
903 Вызывает erase(eq_range.first, eq_range.second)
904 Возвращает res
```

<a id="sym-2021941"></a>

## webrtc::flat_containers_internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 908 · function

```
iterator webrtc::flat_containers_internal::flat_tree::erase(const_iterator first,const_iterator last)
```

Возвращает результат body_.erase с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 908–912

```
911 Возвращает body_.erase(first, last)
```

<a id="sym-2021942"></a>

## webrtc::flat_containers_internal::flat_tree::key_comp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 919 · function

```
key_compare webrtc::flat_containers_internal::flat_tree::key_comp() const
```

AST · строки 919–922

```
921 Возвращает comp_
```

<a id="sym-2021943"></a>

## webrtc::flat_containers_internal::flat_tree::value_comp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 926 · function

```
value_compare webrtc::flat_containers_internal::flat_tree::value_comp() const
```

AST · строки 926–929

```
928 Возвращает value_compare{comp_}
```

<a id="sym-2021944"></a>

## webrtc::flat_containers_internal::flat_tree::count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 936 · function

```
size_type webrtc::flat_containers_internal::flat_tree::count(const K & key) const
```

AST · строки 936–940

```
938 Объявляет — auto eq_range = equal_range(key);
939 Возвращает std::distance(eq_range.first, eq_range.second)
```

<a id="sym-2021945"></a>

## webrtc::flat_containers_internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 944 · function

```
iterator webrtc::flat_containers_internal::flat_tree::find(const K & key)
```

AST · строки 944–947

```
946 Возвращает const_cast_it(std::as_const(*this).find(key))
```

<a id="sym-2021946"></a>

## webrtc::flat_containers_internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 951 · function

```
const_iterator webrtc::flat_containers_internal::flat_tree::find(const K & key) const
```

AST · строки 951–955

```
953 Объявляет — auto eq_range = equal_range(key);
954 Возвращает (eq_range.first == eq_range.second) ? end() : eq_range.first
```

<a id="sym-2021947"></a>

## webrtc::flat_containers_internal::flat_tree::contains

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 959 · function

```
bool webrtc::flat_containers_internal::flat_tree::contains(const K & key) const
```

AST · строки 959–963

```
961 Объявляет — auto lower = lower_bound(key);
962 Возвращает lower != end() && !comp_(key, GetKeyFromValue()(*lower))
```

<a id="sym-2021948"></a>

## webrtc::flat_containers_internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 967 · function

```
std::pair<iterator,iterator> webrtc::flat_containers_internal::flat_tree::equal_range(const K & key)
```

AST · строки 967–971

```
969 Объявляет — auto res = std::as_const(*this).equal_range(key);
970 Возвращает {const_cast_it(res.first), const_cast_it(res.second)}
```

<a id="sym-2021949"></a>

## webrtc::flat_containers_internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 975 · function

```
std::pair<const_iterator,const_iterator> webrtc::flat_containers_internal::flat_tree::equal_range(const K & key) const
```

AST · строки 975–984

```
977 Объявляет — auto lower = lower_bound(key);
979 Объявляет — KeyValueCompare comp(comp_);
980 Если (lower == end() || comp(key, *lower))
981   Возвращает {lower, lower}
983 Возвращает {lower, std::next(lower)}
```

<a id="sym-2021950"></a>

## webrtc::flat_containers_internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 988 · function

```
iterator webrtc::flat_containers_internal::flat_tree::lower_bound(const K & key)
```

AST · строки 988–991

```
990 Возвращает const_cast_it(std::as_const(*this).lower_bound(key))
```

<a id="sym-2021951"></a>

## webrtc::flat_containers_internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 995 · function

```
const_iterator webrtc::flat_containers_internal::flat_tree::lower_bound(const K & key) const
```

AST · строки 995–1005

```
997 Операция — static_assert(std::is_convertible<const KeyTypeOrK<K>&, const K&>::value, "Requested type cannot be bound to the container's key_type " "which is required for a non-transparent compare.");
1001 Объявляет — const KeyTypeOrK<K>& key_ref = key;
1003 Объявляет — KeyValueCompare comp(comp_);
1004 Возвращает absl::c_lower_bound(*this, key_ref, comp)
```

<a id="sym-2021952"></a>

## webrtc::flat_containers_internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 1009 · function

```
iterator webrtc::flat_containers_internal::flat_tree::upper_bound(const K & key)
```

AST · строки 1009–1012

```
1011 Возвращает const_cast_it(std::as_const(*this).upper_bound(key))
```

<a id="sym-2021953"></a>

## webrtc::flat_containers_internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 1016 · function

```
const_iterator webrtc::flat_containers_internal::flat_tree::upper_bound(const K & key) const
```

AST · строки 1016–1026

```
1018 Операция — static_assert(std::is_convertible<const KeyTypeOrK<K>&, const K&>::value, "Requested type cannot be bound to the container's key_type " "which is required for a non-transparent compare.");
1022 Объявляет — const KeyTypeOrK<K>& key_ref = key;
1024 Объявляет — KeyValueCompare comp(comp_);
1025 Возвращает absl::c_upper_bound(*this, key_ref, comp)
```

<a id="sym-2021954"></a>

## webrtc::flat_containers_internal::flat_tree::swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 1032 · function

```
void webrtc::flat_containers_internal::flat_tree::swap(flat_tree & other)
```

Передаёт управление std::swap с аргументами *this, other. Сам вызов записан как отдельная инструкция.

AST · строки 1032–1035

```
1034 Вызывает std::swap(*this, other)
```

<a id="sym-2021955"></a>

## webrtc::flat_containers_internal::flat_tree::unsafe_emplace

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 1039 · function

```
iterator webrtc::flat_containers_internal::flat_tree::unsafe_emplace(const_iterator position,Args &&...args)
```

AST · строки 1039–1043

```
1042 Возвращает body_.emplace(position, std::forward<Args>(args)...)
```

<a id="sym-2021956"></a>

## webrtc::flat_containers_internal::flat_tree::emplace_key_args

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 1047 · function

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::emplace_key_args(const K & key,Args &&...args)
```

AST · строки 1047–1054

```
1050 Объявляет — auto lower = lower_bound(key);
1051 Если (lower == end() || comp_(key, GetKeyFromValue()(*lower)))
1052   Возвращает {unsafe_emplace(lower, std::forward<Args>(args)...), true}
1053 Возвращает {lower, false}
```

<a id="sym-2021957"></a>

## webrtc::flat_containers_internal::flat_tree::emplace_hint_key_args

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 1059 · function

```
std::pair<iterator,bool> webrtc::flat_containers_internal::flat_tree::emplace_hint_key_args(const_iterator hint,const K & key,Args &&...args)
```

AST · строки 1059–1074

```
1061 Объявляет — KeyValueCompare comp(comp_);
1062 Если ((hint == begin() || comp(*std::prev(hint), key)))
1063   Если (hint == end() || comp(key, *hint))
1065     Возвращает {unsafe_emplace(hint, std::forward<Args>(args)...), true}
1067   Если (!comp(*hint, key))
1069     Возвращает {const_cast_it(hint), false}
1073 Возвращает emplace_key_args(key, std::forward<Args>(args)...)
```

<a id="sym-2021958"></a>

## webrtc::flat_containers_internal::EraseIf

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/flat_tree.h, строка 1085 · function

```
size_t webrtc::flat_containers_internal::EraseIf(webrtc::flat_containers_internal::flat_tree<Key,GetKeyFromValue,KeyCompare,Container> & container,Predicate pred)
```

AST · строки 1085–1094

```
1089 Объявляет — auto it = std::remove_if(container.begin(), container.end(), std::forward<Predicate>(pred));
1091 Объявляет — size_t removed = std::distance(it, container.end());
1092 Вызывает container.erase(it, container.end())
1093 Возвращает removed
```

<a id="sym-2021959"></a>

## webrtc::identity::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/identity.h, строка 27 · function

```
T && webrtc::identity::operator ()(T && t) const
```

Границы Ctags · строки 27–29

```
28 Возвращает std::forward<T>(t)
```

<a id="sym-2021960"></a>

## webrtc::invoke_internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/invoke.h, строка 72 · function

```
decltype(auto) webrtc::invoke_internal::InvokeImpl(F && f,T1 && t1,Args &&...args)
```

AST · строки 72–74

```
73 Возвращает (std::forward<T1>(t1).*f)(std::forward<Args>(args)...)
```

<a id="sym-2021961"></a>

## webrtc::invoke_internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/invoke.h, строка 84 · function

```
decltype(auto) webrtc::invoke_internal::InvokeImpl(F && f,T1 && t1,Args &&...args)
```

AST · строки 84–86

```
85 Возвращает (t1.get().*f)(std::forward<Args>(args)...)
```

<a id="sym-2021962"></a>

## webrtc::invoke_internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/invoke.h, строка 97 · function

```
decltype(auto) webrtc::invoke_internal::InvokeImpl(F && f,T1 && t1,Args &&...args)
```

AST · строки 97–99

```
98 Возвращает ((*std::forward<T1>(t1)).*f)(std::forward<Args>(args)...)
```

<a id="sym-2021963"></a>

## webrtc::invoke_internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/invoke.h, строка 108 · function

```
decltype(auto) webrtc::invoke_internal::InvokeImpl(F && f,T1 && t1)
```

AST · строки 108–110

```
109 Возвращает std::forward<T1>(t1).*f
```

<a id="sym-2021964"></a>

## webrtc::invoke_internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/invoke.h, строка 119 · function

```
decltype(auto) webrtc::invoke_internal::InvokeImpl(F && f,T1 && t1)
```

AST · строки 119–121

```
120 Возвращает t1.get().*f
```

<a id="sym-2021965"></a>

## webrtc::invoke_internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/invoke.h, строка 131 · function

```
decltype(auto) webrtc::invoke_internal::InvokeImpl(F && f,T1 && t1)
```

AST · строки 131–133

```
132 Возвращает (*std::forward<T1>(t1)).*f
```

<a id="sym-2021966"></a>

## webrtc::invoke_internal::InvokeImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/invoke.h, строка 140 · function

```
decltype(auto) webrtc::invoke_internal::InvokeImpl(F && f,Args &&...args)
```

AST · строки 140–142

```
141 Возвращает std::forward<F>(f)(std::forward<Args>(args)...)
```

<a id="sym-2021967"></a>

## webrtc::invoke

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/invoke.h, строка 155 · function

```
decltype(auto) webrtc::invoke(F && f,Args &&...args)
```

AST · строки 155–158

```
156 Возвращает invoke_internal::InvokeImpl(std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2021968"></a>

## webrtc::MoveOnlyInt::MoveOnlyInt

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 22 · function

```
webrtc::MoveOnlyInt::MoveOnlyInt(int data=1)
```

AST · строки 22–22

```
22 Инициализирует — : data_(data)
22 Пустое тело функции.
```

<a id="sym-2021969"></a>

## webrtc::MoveOnlyInt::MoveOnlyInt

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 23 · prototype

```
webrtc::MoveOnlyInt::MoveOnlyInt(const MoveOnlyInt & other)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2021970"></a>

## webrtc::MoveOnlyInt::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 24 · prototype

```
MoveOnlyInt & webrtc::MoveOnlyInt::operator =(const MoveOnlyInt & other)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2021971"></a>

## webrtc::MoveOnlyInt::MoveOnlyInt

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 25 · function

```
webrtc::MoveOnlyInt::MoveOnlyInt(MoveOnlyInt && other)
```

AST · строки 25–25

```
25 Инициализирует — : data_(other.data_)
25 Записывает в other.data_ значение 0
```

<a id="sym-2021972"></a>

## webrtc::MoveOnlyInt::~MoveOnlyInt

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 26 · function

```
webrtc::MoveOnlyInt::~MoveOnlyInt()
```

Выполняет присваивание data_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в data_ значение 0
```

<a id="sym-2021973"></a>

## webrtc::MoveOnlyInt::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 28 · function

```
MoveOnlyInt & webrtc::MoveOnlyInt::operator =(MoveOnlyInt && other)
```

Границы Ctags · строки 28–32

```
29 Записывает в data_ значение other.data_
30 Записывает в other.data_ значение 0
31 Возвращает *this
```

<a id="sym-2021974"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 34 · function

```
bool webrtc::operator ==(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

Результат определяет оператор == для левого операнда lhs.data_ и правого операнда rhs.data_.

AST · строки 34–36

```
35 Возвращает lhs.data_ == rhs.data_
```

<a id="sym-2021975"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 38 · function

```
bool webrtc::operator !=(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

AST · строки 38–40

```
39 Возвращает !operator==(lhs, rhs)
```

<a id="sym-2021976"></a>

## webrtc::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 42 · function

```
bool webrtc::operator <(const MoveOnlyInt & lhs,int rhs)
```

Результат определяет оператор < для левого операнда lhs.data_ и правого операнда rhs.

AST · строки 42–44

```
43 Возвращает lhs.data_ < rhs
```

<a id="sym-2021977"></a>

## webrtc::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 46 · function

```
bool webrtc::operator <(int lhs,const MoveOnlyInt & rhs)
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.data_.

AST · строки 46–48

```
47 Возвращает lhs < rhs.data_
```

<a id="sym-2021978"></a>

## webrtc::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 50 · function

```
bool webrtc::operator <(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

Результат определяет оператор < для левого операнда lhs.data_ и правого операнда rhs.data_.

AST · строки 50–52

```
51 Возвращает lhs.data_ < rhs.data_
```

<a id="sym-2021979"></a>

## webrtc::operator >

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 54 · function

```
bool webrtc::operator >(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 54–56

```
55 Возвращает rhs < lhs
```

<a id="sym-2021980"></a>

## webrtc::operator <=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 58 · function

```
bool webrtc::operator <=(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

AST · строки 58–60

```
59 Возвращает !(rhs < lhs)
```

<a id="sym-2021981"></a>

## webrtc::operator >=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 62 · function

```
bool webrtc::operator >=(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

AST · строки 62–64

```
63 Возвращает !(lhs < rhs)
```

<a id="sym-2021982"></a>

## webrtc::MoveOnlyInt::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/containers/move_only_int.h, строка 66 · function

```
int webrtc::MoveOnlyInt::data() const
```

AST · строки 66–66

```
66 Возвращает data_
```

<a id="sym-2021983"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 35 · prototype

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer()
```

Комментарий исходника

```
An empty buffer.
```

<a id="sym-2021984"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 37 · prototype

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer(const CopyOnWriteBuffer & buf)
```

Комментарий исходника

```
Share the data with an existing buffer.
```

<a id="sym-2021985"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 39 · prototype

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer(CopyOnWriteBuffer && buf)
```

Комментарий исходника

```
Move contents from an existing buffer.
```

<a id="sym-2021986"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 42 · prototype

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer(absl::string_view s)
```

Комментарий исходника

```
Construct a buffer from a string, convenient for unittests.
```

<a id="sym-2021987"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 45 · prototype

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer(size_t size)
```

Комментарий исходника

```
Construct a buffer with the specified number of uninitialized bytes.
```

<a id="sym-2021988"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 46 · prototype

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer(size_t size,size_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2021989"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 53 · function

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer(const T * data,size_t size)
```

AST · строки 53–54

```
54 Инициализирует — : CopyOnWriteBuffer(data, size, size)
54 Пустое тело функции.
```

<a id="sym-2021990"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 58 · function

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer(const T * data,size_t size,size_t capacity)
```

AST · строки 58–65

```
59 Инициализирует — : CopyOnWriteBuffer(size, capacity)
60 Если (buffer_)
61   Вызывает std::memcpy(buffer_->data(), data, size)
62   Записывает в offset_ значение 0
63   Записывает в size_ значение size
```

<a id="sym-2021991"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 72 · function

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer(const T (& array)[N])
```

AST · строки 72–73

```
73 Инициализирует — : CopyOnWriteBuffer(array, N)
73 Пустое тело функции.
```

<a id="sym-2021992"></a>

## rtc::CopyOnWriteBuffer::CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 83 · function

```
rtc::CopyOnWriteBuffer::CopyOnWriteBuffer(const VecT & v)
```

AST · строки 83–84

```
84 Инициализирует — : CopyOnWriteBuffer(v.data(), v.size())
84 Пустое тело функции.
```

<a id="sym-2021993"></a>

## rtc::CopyOnWriteBuffer::~CopyOnWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 86 · prototype

```
rtc::CopyOnWriteBuffer::~CopyOnWriteBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2021994"></a>

## rtc::CopyOnWriteBuffer::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 93 · function

```
const T * rtc::CopyOnWriteBuffer::data() const
```

AST · строки 93–95

```
94 Возвращает cdata<T>()
```

<a id="sym-2021995"></a>

## rtc::CopyOnWriteBuffer::MutableData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 102 · function

```
T * rtc::CopyOnWriteBuffer::MutableData()
```

AST · строки 102–109

```
103 Вызывает RTC_DCHECK(IsConsistent())
104 Если (!buffer_)
105   Возвращает nullptr
107 Вызывает UnshareAndEnsureCapacity(capacity())
108 Возвращает buffer_->data<T>() + offset_
```

<a id="sym-2021996"></a>

## rtc::CopyOnWriteBuffer::cdata

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 116 · function

```
const T * rtc::CopyOnWriteBuffer::cdata() const
```

AST · строки 116–122

```
117 Вызывает RTC_DCHECK(IsConsistent())
118 Если (!buffer_)
119   Возвращает nullptr
121 Возвращает buffer_->data<T>() + offset_
```

<a id="sym-2021997"></a>

## rtc::CopyOnWriteBuffer::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 124 · function

```
size_t rtc::CopyOnWriteBuffer::size() const
```

AST · строки 124–127

```
125 Вызывает RTC_DCHECK(IsConsistent())
126 Возвращает size_
```

<a id="sym-2021998"></a>

## rtc::CopyOnWriteBuffer::capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 129 · function

```
size_t rtc::CopyOnWriteBuffer::capacity() const
```

AST · строки 129–132

```
130 Вызывает RTC_DCHECK(IsConsistent())
131 Возвращает buffer_ ? buffer_->capacity() - offset_ : 0
```

<a id="sym-2021999"></a>

## rtc::CopyOnWriteBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 134 · function

```
CopyOnWriteBuffer & rtc::CopyOnWriteBuffer::operator =(const CopyOnWriteBuffer & buf)
```

Границы Ctags · строки 134–143

```
135 Вызывает RTC_DCHECK(IsConsistent())
136 Вызывает RTC_DCHECK(buf.IsConsistent())
137 Если (&buf != this)
138   Записывает в buffer_ значение buf.buffer_
139   Записывает в offset_ значение buf.offset_
140   Записывает в size_ значение buf.size_
142 Возвращает *this
```

<a id="sym-2022000"></a>

## rtc::CopyOnWriteBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 145 · function

```
CopyOnWriteBuffer & rtc::CopyOnWriteBuffer::operator =(CopyOnWriteBuffer && buf)
```

Границы Ctags · строки 145–154

```
146 Вызывает RTC_DCHECK(IsConsistent())
147 Вызывает RTC_DCHECK(buf.IsConsistent())
148 Записывает в buffer_ значение std::move(buf.buffer_)
149 Записывает в offset_ значение buf.offset_
150 Записывает в size_ значение buf.size_
151 Записывает в buf.offset_ значение 0
152 Записывает в buf.size_ значение 0
153 Возвращает *this
```

