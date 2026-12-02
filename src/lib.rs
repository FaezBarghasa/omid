//! Omid (Object-MIDI) Protocol core library.
//!
//! Predictable, low-overhead, zero-copy, highly parallelized, bare-metal friendly
//! digital music instrument protocol and driver transport system.

#![no_std]

#[cfg(any(feature = "std", test))]
extern crate std;

/// Structured library error types.
pub mod error;
/// Packet configuration and type definitions.
pub mod event;
/// Universal Foreign Function Interface C-bindings.
pub mod ffi;
/// MIDI 1.0 and 2.0 conversion utilities.
pub mod midi;
/// Packet layout and payload conversion APIs.
pub mod packet;
/// High-performance SPSC lock-free queues.
pub mod queue;
/// Spatial coordinate and topology layouts.
pub mod topology;
/// Unified Audio & Control multiplexed transport APIs.
pub mod uact;

/// Dispatcher loop and thread pinning tools.
#[cfg(feature = "std")]
pub mod dispatcher;
/// Physical and virtual device driver transports.
#[cfg(feature = "std")]
pub mod driver;

// Re-export core types for convenience
pub use error::OmidError;
pub use event::{ForceProfile, OmidEventType, OmidFlags};
pub use midi::{Midi1Translator, Midi2UmpTranslator};
pub use packet::OmidPacket;
pub use topology::TopologyDescriptor;
pub use uact::{ClockSynchronizer, UactDemuxer, UactFrame};

#[cfg(feature = "std")]
pub use dispatcher::{DispatcherStats, OmidHostDispatcher};
#[cfg(feature = "std")]
pub use driver::{
    BleDriver, LinuxDriver, MacosDriver, MockHardwareDriver, OmidDriver, WifiDriver, WindowsDriver,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::EventType;
    use crate::queue::SpscRingBuffer;
    #[cfg(feature = "std")]
    use std::sync::Arc;

    #[test]
    fn test_packet_f32_roundtrip() {
        let flags = OmidFlags::new(true, false, false, 15);
        let packet = OmidPacket::new_f32(0x1234, OmidEventType::AbsoluteChange, flags, 0.75f32);

        let bytes = packet.to_bytes();
        let parsed = OmidPacket::from_bytes(&bytes);

        assert_eq!(parsed.object_id, 0x1234);
        assert_eq!(
            parsed.typed_event_type(),
            Some(OmidEventType::AbsoluteChange)
        );
        assert!(parsed.typed_flags().is_touched());
        assert!(!parsed.typed_flags().is_raw_data());
        assert_eq!(parsed.typed_flags().timer_delta(), 15);
        assert_eq!(parsed.payload_as_f32(), 0.75f32);
    }

    #[test]
    fn test_packet_xy_roundtrip() {
        let flags = OmidFlags::new(false, true, true, 0);
        let packet = OmidPacket::new_xy(0xABCD, OmidEventType::AbsoluteChange, flags, 1000, 2000);

        let bytes = packet.to_bytes();
        let parsed = OmidPacket::from_bytes(&bytes);

        assert_eq!(parsed.object_id, 0xABCD);
        assert!(!parsed.typed_flags().is_touched());
        assert!(parsed.typed_flags().is_raw_data());
        assert!(parsed.typed_flags().direction());
        assert_eq!(parsed.payload_as_xy(), (1000, 2000));
    }

    #[test]
    fn test_topology_roundtrip() {
        let desc = TopologyDescriptor::new(0x4321, 0x02, 65000, 12000, 12);
        let bytes = desc.to_bytes();
        let parsed = TopologyDescriptor::from_bytes(&bytes);

        assert_eq!(parsed.object_id, 0x4321);
        assert_eq!(parsed.object_type, 0x02);
        assert_eq!(parsed.spatial_x, 65000);
        assert_eq!(parsed.spatial_y, 12000);
        assert_eq!(parsed.resolution, 12);
    }

    #[test]
    fn test_haptic_roundtrip() {
        let packet = OmidPacket::new_haptic(0x5678, ForceProfile::SpringTension, 0.85f32);
        let bytes = packet.to_bytes();
        let parsed = OmidPacket::from_bytes(&bytes);

        assert_eq!(parsed.object_id, 0x5678);
        assert_eq!(parsed.event(), EventType::HapticFeedback);
        assert_eq!(
            parsed.haptic_force_profile(),
            Ok(ForceProfile::SpringTension)
        );
        assert_eq!(parsed.haptic_intensity(), 0.85f32);
    }

    #[test]
    fn test_adc_roundtrips() {
        // Test 12-bit ADC fader (value 2048 / 4095)
        let flags = OmidFlags::new(false, false, false, 0);
        let packet12 = OmidPacket::new_adc12(1, EventType::AbsoluteChange, flags, 2048);
        assert!(packet12.is_raw_data());
        assert_eq!(packet12.payload_as_adc12(), 2048);
        let norm12 = packet12.payload_as_normalized_f32(12);
        assert!((norm12 - (2048.0 / 4095.0)).abs() < 1e-6);

        // Test 16-bit ADC key (value 32768 / 65535)
        let packet16 = OmidPacket::new_adc16(2, EventType::KeyPress, flags, 32768);
        assert!(packet16.is_raw_data());
        assert_eq!(packet16.payload_as_adc16(), 32768);
        let norm16 = packet16.payload_as_normalized_f32(16);
        assert!((norm16 - (32768.0 / 65535.0)).abs() < 1e-6);
    }

    #[test]
    #[cfg(feature = "std")]
    fn test_dispatcher_routing() {
        use crate::queue::SpscRingBuffer;
        use std::sync::Arc;
        use std::sync::atomic::Ordering;

        let stats = Arc::new(DispatcherStats::default());
        let q0 = Arc::new(SpscRingBuffer::new());
        let q1 = Arc::new(SpscRingBuffer::new());
        let queues = std::vec![q0.clone(), q1.clone()];
        let tx_queue = Arc::new(SpscRingBuffer::new());

        let dispatcher =
            OmidHostDispatcher::new(2, queues.clone(), tx_queue.clone(), stats.clone());

        // Dispatch a KeyPress on object_id 0 (should route to q0: 0 % 2 == 0)
        let flags = OmidFlags::new(false, false, false, 0);
        let p0 = OmidPacket::new_adc16(0, EventType::KeyPress, flags, 1000);
        dispatcher.dispatch(p0, &queues).unwrap();

        // Dispatch a KeyRelease on object_id 1 (should route to q1: 1 % 2 == 1)
        let p1 = OmidPacket::new(1, EventType::KeyRelease as u8, 0, 0);
        dispatcher.dispatch(p1, &queues).unwrap();

        // Let the threads process
        std::thread::sleep(std::time::Duration::from_millis(50));

        assert_eq!(stats.key_presses.load(Ordering::Relaxed), 1);
        assert_eq!(stats.key_releases.load(Ordering::Relaxed), 1);

        // Verify bidirectional VisualUpdate confirmation was sent to the tx_queue
        let feedback1 = tx_queue.pop().unwrap();
        assert_eq!(feedback1.event(), EventType::VisualUpdate);

        let feedback2 = tx_queue.pop().unwrap();
        assert_eq!(feedback2.event(), EventType::VisualUpdate);

        let mut ids = std::vec![feedback1.object_id, feedback2.object_id];
        ids.sort();
        assert_eq!(ids, std::vec![0, 1]);

        dispatcher.shutdown();
    }

    #[test]
    fn test_uact_stream_and_sync() {
        // Create a UactFrame with 2 audio channels and a key press event
        let flags = OmidFlags::new(false, false, false, 16); // 16 ticks delta
        let packet = OmidPacket::new_adc16(10, EventType::KeyPress, flags, 32768);
        let audio_data = [0.1f32, -0.2f32];
        let frame = UactFrame::new(audio_data, packet);

        // Serialize
        let mut buffer = [0u8; 16];
        frame.serialize(&mut buffer).unwrap();

        // Deserialize
        let parsed = UactFrame::<2>::from_bytes(&buffer).unwrap();
        assert_eq!(parsed.audio, audio_data);
        assert_eq!(parsed.control.object_id, 10);
        assert_eq!(parsed.control.payload_as_adc16(), 32768);
        assert_eq!(parsed.control.typed_flags().subsample_offset(), 16);

        // Test Demuxer with chunking
        let mut demuxer = UactDemuxer::<2>::new();
        let mut frames_parsed = std::vec![];
        // Feed in two halves
        demuxer
            .process_bytes(&buffer[..8], |f| frames_parsed.push(f))
            .unwrap();
        assert_eq!(frames_parsed.len(), 0); // shouldn't parse a full frame yet
        demuxer
            .process_bytes(&buffer[8..], |f| frames_parsed.push(f))
            .unwrap();
        assert_eq!(frames_parsed.len(), 1);
        assert_eq!(frames_parsed[0], frame);

        // Test Clock Synchronizer
        // Clock = 122.88 MHz, sample rate = 192000 Hz.
        let sync = ClockSynchronizer::new(192000, 122880000.0);
        let seconds = sync.timer_delta_to_seconds(16);
        let expected_seconds = 16.0 / 122880000.0;
        assert!((seconds - expected_seconds).abs() < 1e-12);

        let sample_offset = sync.sample_offset(16);
        let expected_sample_offset = expected_seconds * 192000.0;
        assert!((sample_offset - expected_sample_offset).abs() < 1e-12);
    }

    #[test]
    #[cfg(feature = "std")]
    fn test_driver_and_overflow() {
        let hardware = MockHardwareDriver::new();
        let driver = LinuxDriver::new(hardware);

        // Test submission of control packets (should route to ep1_out)
        let flags = OmidFlags::new(false, false, false, 0);
        let p = OmidPacket::new_adc12(5, EventType::AbsoluteChange, flags, 4000);
        driver.submit_control(p).unwrap();
        assert_eq!(
            driver.hardware.ep1_out.pop().unwrap().payload_as_adc12(),
            4000
        );

        // Test polling of control packets (should pop from ep1_in)
        driver.hardware.ep1_in.push(p).unwrap();
        let polled = driver.poll_control().unwrap();
        assert_eq!(polled.object_id, 5);
        assert_eq!(polled.payload_as_adc12(), 4000);

        // Test audio submission and polling
        driver.submit_audio(0.75f32).unwrap();
        // Since submit_audio pushes to ep3_out, let's verify it got queued
        assert_eq!(driver.hardware.ep3_out.pop(), Some(0.75f32));

        // Test high-throughput control queue saturation (capacity is 4096)
        for i in 0..4096 {
            let p_i = OmidPacket::new_adc12(i as u16, EventType::AbsoluteChange, flags, i as u16);
            // Push directly to ep1_in to test saturation
            driver.hardware.ep1_in.push(p_i).unwrap();
        }
        // Next push should fail due to saturation/overflow
        let p_overflow = OmidPacket::new_adc12(9999, EventType::AbsoluteChange, flags, 0);
        let res = driver.hardware.ep1_in.push(p_overflow);
        assert!(res.is_err());
        assert_eq!(res.unwrap_err(), OmidError::QueueOverflow);
    }

    #[test]
    #[cfg(feature = "std")]
    fn test_ble_driver() {
        let hardware = MockHardwareDriver::new();
        let mut driver = BleDriver::new(hardware, true, 256, true);

        // Assert initial state
        assert!(!driver.is_connected());
        assert_eq!(driver.mtu(), 256);
        assert!(driver.is_l2cap_coc_active());

        // When disconnected, submit should fail
        let flags = OmidFlags::new(false, false, false, 0);
        let p = OmidPacket::new_adc16(1, EventType::KeyPress, flags, 1000);
        assert!(driver.submit_control(p).is_err());

        // Connect and test
        driver.connect();
        assert!(driver.is_connected());
        driver.submit_control(p).unwrap();
        assert_eq!(
            driver.hardware.ep1_out.pop().unwrap().payload_as_adc16(),
            1000
        );

        // MTU negotiations
        assert_eq!(driver.negotiate_mtu(600), 512); // Clamped at 512
        assert_eq!(driver.negotiate_mtu(10), 23); // Clamped at 23
    }

    #[test]
    #[cfg(feature = "std")]
    fn test_wifi_driver() {
        let hardware = MockHardwareDriver::new();
        let driver = WifiDriver::new(
            hardware,
            true,
            std::string::String::from("127.0.0.1"),
            8000,
            true,
        );

        // Assert initial state
        assert!(!driver.is_connected());
        assert_eq!(driver.ip_address(), "127.0.0.1");
        assert_eq!(driver.port(), 8000);
        assert!(driver.tcp_nodelay());
        assert!(driver.is_tcp());

        // We don't try to connect here in unit tests as it would block/fail on actual networking,
        // but we can test using loopback or mock. To avoid network requirements in tests, we can test disconnected state.
        let flags = OmidFlags::new(false, false, false, 0);
        let p = OmidPacket::new_adc12(2, EventType::AbsoluteChange, flags, 2000);
        assert_eq!(driver.submit_control(p), Err(OmidError::NotConnected));
    }

    #[test]
    fn test_ring_buffer_push_pop_many() {
        let q = SpscRingBuffer::<i32, 16>::new();
        let items = [1, 2, 3, 4, 5];
        assert_eq!(q.push_many(&items), 5);

        let mut dest = [0i32; 8];
        assert_eq!(q.pop_many(&mut dest), 5);
        assert_eq!(&dest[..5], &items);
    }

    #[test]
    fn test_midi_translation() {
        let midi_msg = [0x92, 0x3C, 0x64]; // Note On, Channel 2, Note 60, Velocity 100
        let packet = Midi1Translator::to_omid(&midi_msg).unwrap();
        assert_eq!(packet.event(), EventType::KeyPress);
        assert_eq!(packet.object_id, (2 << 8) | 60);
        assert!((packet.payload_as_f32() - (100.0 / 127.0)).abs() < 1e-6);

        let mut out_msg = [0u8; 3];
        assert_eq!(Midi1Translator::to_midi1(packet, &mut out_msg).unwrap(), 3);
        assert_eq!(out_msg[0], 0x92);
        assert_eq!(out_msg[1], 60);
        assert!((out_msg[2] as i32 - 100).abs() <= 1);
    }

    #[test]
    fn test_midi2_ump_translation() {
        let packet = OmidPacket::new_f32(0x1234, EventType::AbsoluteChange, OmidFlags(0), 0.5);
        let ump = Midi2UmpTranslator::pack_to_sysex8(packet, 1, 0xAA);
        let unpacked = Midi2UmpTranslator::unpack_from_sysex8(ump).unwrap();
        assert_eq!(unpacked.object_id, 0x1234);
        assert_eq!(unpacked.event(), EventType::AbsoluteChange);
        assert_eq!(unpacked.payload_as_f32(), 0.5);
    }

    #[test]
    #[cfg(feature = "std")]
    fn test_osc_encoding() {
        let packet = OmidPacket::new_f32(12, EventType::AbsoluteChange, OmidFlags(0), 0.75);
        let mut buf = [0u8; 32];
        let size = OmidHostDispatcher::map_to_osc(packet, &mut buf).unwrap();
        assert_eq!(size, 20); // "/omid/12\0" (12 bytes) + ",f\0\0" (4 bytes) + float (4 bytes)
        assert_eq!(&buf[..9], b"/omid/12\0");
    }

    #[test]
    #[cfg(feature = "std")]
    fn test_dispatcher_callbacks_and_latency() {
        use std::sync::atomic::Ordering;
        let stats = Arc::new(DispatcherStats::default());
        let q0 = Arc::new(SpscRingBuffer::new());
        let queues = std::vec![q0.clone()];
        let tx_queue = Arc::new(SpscRingBuffer::new());

        let dispatcher =
            OmidHostDispatcher::new(1, queues.clone(), tx_queue.clone(), stats.clone());

        let called = Arc::new(core::sync::atomic::AtomicBool::new(false));
        let called_clone = Arc::clone(&called);
        dispatcher.register_callback(42, move |packet| {
            assert_eq!(packet.object_id, 42);
            called_clone.store(true, Ordering::Relaxed);
        });

        let flags = OmidFlags::new(false, false, false, 0);
        let p = OmidPacket::new_f32(42, EventType::AbsoluteChange, flags, 0.5);
        dispatcher.submit_to_device_with_timestamp(p).unwrap();

        // Dispatch it back to simulate the device response
        dispatcher.dispatch(p, &queues).unwrap();

        // Wait for worker processing
        std::thread::sleep(std::time::Duration::from_millis(50));

        assert!(called.load(Ordering::Relaxed));
        let _rtt = dispatcher.last_rtt_micros();

        dispatcher.shutdown();
    }
}
