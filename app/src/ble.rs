use defmt::{info, unwrap, warn};
use embassy_executor::Spawner;
use static_cell::StaticCell;
use trouble_host::prelude::*;
use trouble_host::gatt::GattEvent;

pub const L2CAP_MTU: usize = 27;
pub const L2CAP_TXQ: u8 = 10;
pub const L2CAP_RXQ: u8 = 10;

type NrfController = nrf_sdc::SoftdeviceController<'static>;

#[gatt_service(uuid = service::BATTERY)]
struct BatteryService {
    #[descriptor(uuid = descriptors::VALID_RANGE, read, value = [0, 100])]
    #[descriptor(uuid = descriptors::MEASUREMENT_DESCRIPTION, read, value = "Battery Level")]
    #[characteristic(uuid = characteristic::BATTERY_LEVEL, read, notify)]
    level: u8,
}

#[gatt_server]
pub struct BleServer {
    battery: BatteryService,
}

const CONNECTIONS_MAX: usize = 1;
const L2CAP_CHANNELS_MAX: usize = 2;
type BleResources = HostResources<CONNECTIONS_MAX, L2CAP_CHANNELS_MAX, L2CAP_MTU>;
static RESOURCES: StaticCell<BleResources> = StaticCell::new();
static STACK: StaticCell<Stack<'static, NrfController>> = StaticCell::new();

fn ble_addr() -> Address {
    let ficr = embassy_nrf::pac::FICR;
    let high = u64::from((ficr.deviceaddr(1).read() & 0x0000ffff) | 0x0000c000);
    let addr = high << 32 | u64::from(ficr.deviceaddr(0).read());
    Address::random(unwrap!(addr.to_le_bytes()[..6].try_into()))
}

const NAME: &str = "nRF52840-App";

pub fn start(spawner: Spawner, controller: NrfController) {
    let resources = RESOURCES.init(BleResources::new());
    let stack = STACK.init(trouble_host::new(controller, resources).set_random_address(ble_addr()));

    let Host { peripheral, runner, .. } = stack.build();

    let gatt = unwrap!(BleServer::new_with_config(GapConfig::Peripheral(
        PeripheralConfig {
            name: NAME,
            appearance: &appearance::computer::DESKTOP_WORKSTATION,
        }
    ),));
    static SERVER: StaticCell<BleServer<'static>> = StaticCell::new();
    let server = SERVER.init(gatt);

    spawner.must_spawn(ble_runner_task(runner));
    spawner.must_spawn(advertise_task(peripheral, server));
}

#[embassy_executor::task]
async fn ble_runner_task(mut runner: Runner<'static, NrfController>) {
    unwrap!(runner.run().await);
}

#[embassy_executor::task]
async fn advertise_task(mut peripheral: Peripheral<'static, NrfController>, server: &'static BleServer<'static>) {
    const BAS: [u8; 2] = [0x0F, 0x18];
    let mut advertiser_data = [0; 31];
    unwrap!(AdStructure::encode_slice(
        &[
            AdStructure::Flags(LE_GENERAL_DISCOVERABLE | BR_EDR_NOT_SUPPORTED),
            AdStructure::ServiceUuids16(&[Uuid::Uuid16(BAS)]),
            AdStructure::CompleteLocalName(NAME.as_bytes()),
        ],
        &mut advertiser_data[..],
    ));
    loop {
        info!("Advertising...");
        let advertiser = unwrap!(
            peripheral
                .advertise(
                    &Default::default(),
                    Advertisement::ConnectableScannableUndirected {
                        adv_data: &advertiser_data[..],
                        scan_data: &[],
                    },
                )
                .await
        );
        match advertiser.accept().await {
            Ok(conn) => {
                info!("Connection established");
                process_connection(conn, server).await;
                info!("Connection closed");
            }
            Err(e) => {
                info!("Error accepting connection: {:?}", e);
            }
        }
    }
}

async fn process_connection(connection: Connection<'static>, server: &'static BleServer<'_>) {
    loop {
        let event = connection.next().await;
        match event {
            ConnectionEvent::Disconnected { reason } => {
                info!("Disconnected: {:?}", reason);
                break;
            }
            ConnectionEvent::Gatt { data } => match data.process(server).await {
                Ok(Some(GattEvent::Read(event))) => {
                    let handle = event.handle();
                    if handle == server.battery.level.handle {
                        let value = 87u8;
                        if let Err(_) = server.battery.level.set(server, &value) {
                            warn!("Error updating battery level");
                        }
                    }
                    let reply = unwrap!(event.accept());
                    reply.send().await;
                }
                Ok(Some(GattEvent::Write(event))) => {
                    let reply = unwrap!(event.accept());
                    reply.send().await;
                }
                _ => {}
            },
        }
    }
}
