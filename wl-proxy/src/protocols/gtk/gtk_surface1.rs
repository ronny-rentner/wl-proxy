use crate::protocol_helpers::prelude::*;
use super::super::all_types::*;

/// A gtk_surface1 object.
///
/// See the documentation of [the module][self] for the interface description.
pub struct GtkSurface1 {
    core: ObjectCore,
    handler: HandlerHolder<dyn GtkSurface1Handler>,
}

struct DefaultHandler;

impl GtkSurface1Handler for DefaultHandler { }

impl ConcreteObject for GtkSurface1 {
    const XML_VERSION: u32 = 5;
    const INTERFACE: ObjectInterface = ObjectInterface::GtkSurface1;
    const INTERFACE_NAME: &str = "gtk_surface1";
}

impl GtkSurface1 {
    /// Sets a new handler.
    pub fn set_handler(&self, handler: impl GtkSurface1Handler) {
        self.set_boxed_handler(Box::new(handler));
    }

    /// Sets a new, already boxed handler.
    pub fn set_boxed_handler(&self, handler: Box<dyn GtkSurface1Handler>) {
        if self.core.state.destroyed.get() {
            return;
        }
        self.handler.set(Some(handler));
    }
}

impl Debug for GtkSurface1 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GtkSurface1")
            .field("server_obj_id", &self.core.server_obj_id.get())
            .field("client_id", &self.core.client_id.get())
            .field("client_obj_id", &self.core.client_obj_id.get())
            .finish()
    }
}

impl GtkSurface1 {
    /// Since when the set_dbus_properties message is available.
    pub const MSG__SET_DBUS_PROPERTIES__SINCE: u32 = 1;

    /// # Arguments
    ///
    /// - `application_id`:
    /// - `app_menu_path`:
    /// - `menubar_path`:
    /// - `window_object_path`:
    /// - `application_object_path`:
    /// - `unique_bus_name`:
    #[inline]
    pub fn try_send_set_dbus_properties(
        &self,
        application_id: Option<&str>,
        app_menu_path: Option<&str>,
        menubar_path: Option<&str>,
        window_object_path: Option<&str>,
        application_object_path: Option<&str>,
        unique_bus_name: Option<&str>,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
            arg1,
            arg2,
            arg3,
            arg4,
            arg5,
        ) = (
            application_id,
            app_menu_path,
            menubar_path,
            window_object_path,
            application_object_path,
            unique_bus_name,
        );
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: Option<&str>, arg1: Option<&str>, arg2: Option<&str>, arg3: Option<&str>, arg4: Option<&str>, arg5: Option<&str>) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_surface1#{}.set_dbus_properties(application_id: {:?}, app_menu_path: {:?}, menubar_path: {:?}, window_object_path: {:?}, application_object_path: {:?}, unique_bus_name: {:?})\n", id, arg0, arg1, arg2, arg3, arg4, arg5);
                state.log(args);
            }
            log(&self.core.state, id, arg0, arg1, arg2, arg3, arg4, arg5);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            0,
        ]);
        if let Some(arg0) = arg0 {
            fmt.string(arg0);
        } else {
            fmt.words([0]);
        }
        if let Some(arg1) = arg1 {
            fmt.string(arg1);
        } else {
            fmt.words([0]);
        }
        if let Some(arg2) = arg2 {
            fmt.string(arg2);
        } else {
            fmt.words([0]);
        }
        if let Some(arg3) = arg3 {
            fmt.string(arg3);
        } else {
            fmt.words([0]);
        }
        if let Some(arg4) = arg4 {
            fmt.string(arg4);
        } else {
            fmt.words([0]);
        }
        if let Some(arg5) = arg5 {
            fmt.string(arg5);
        } else {
            fmt.words([0]);
        }
        Ok(())
    }

    /// # Arguments
    ///
    /// - `application_id`:
    /// - `app_menu_path`:
    /// - `menubar_path`:
    /// - `window_object_path`:
    /// - `application_object_path`:
    /// - `unique_bus_name`:
    #[inline]
    pub fn send_set_dbus_properties(
        &self,
        application_id: Option<&str>,
        app_menu_path: Option<&str>,
        menubar_path: Option<&str>,
        window_object_path: Option<&str>,
        application_object_path: Option<&str>,
        unique_bus_name: Option<&str>,
    ) {
        let res = self.try_send_set_dbus_properties(
            application_id,
            app_menu_path,
            menubar_path,
            window_object_path,
            application_object_path,
            unique_bus_name,
        );
        if let Err(e) = res {
            log_send("gtk_surface1.set_dbus_properties", &e);
        }
    }

    /// Since when the set_modal message is available.
    pub const MSG__SET_MODAL__SINCE: u32 = 1;

    #[inline]
    pub fn try_send_set_modal(
        &self,
    ) -> Result<(), ObjectError> {
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_surface1#{}.set_modal()\n", id);
                state.log(args);
            }
            log(&self.core.state, id);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            1,
        ]);
        Ok(())
    }

    #[inline]
    pub fn send_set_modal(
        &self,
    ) {
        let res = self.try_send_set_modal(
        );
        if let Err(e) = res {
            log_send("gtk_surface1.set_modal", &e);
        }
    }

    /// Since when the unset_modal message is available.
    pub const MSG__UNSET_MODAL__SINCE: u32 = 1;

    #[inline]
    pub fn try_send_unset_modal(
        &self,
    ) -> Result<(), ObjectError> {
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_surface1#{}.unset_modal()\n", id);
                state.log(args);
            }
            log(&self.core.state, id);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            2,
        ]);
        Ok(())
    }

    #[inline]
    pub fn send_unset_modal(
        &self,
    ) {
        let res = self.try_send_unset_modal(
        );
        if let Err(e) = res {
            log_send("gtk_surface1.unset_modal", &e);
        }
    }

    /// Since when the present message is available.
    pub const MSG__PRESENT__SINCE: u32 = 1;

    /// # Arguments
    ///
    /// - `time`:
    #[inline]
    pub fn try_send_present(
        &self,
        time: u32,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            time,
        );
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_surface1#{}.present(time: {})\n", id, arg0);
                state.log(args);
            }
            log(&self.core.state, id, arg0);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            3,
            arg0,
        ]);
        Ok(())
    }

    /// # Arguments
    ///
    /// - `time`:
    #[inline]
    pub fn send_present(
        &self,
        time: u32,
    ) {
        let res = self.try_send_present(
            time,
        );
        if let Err(e) = res {
            log_send("gtk_surface1.present", &e);
        }
    }

    /// Since when the configure message is available.
    pub const MSG__CONFIGURE__SINCE: u32 = 1;

    /// # Arguments
    ///
    /// - `states`:
    #[inline]
    pub fn try_send_configure(
        &self,
        states: &[u8],
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            states,
        );
        let core = self.core();
        let client_ref = core.client.borrow();
        let Some(client) = &*client_ref else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoClient));
        };
        let id = core.client_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, client_id: u64, id: u32, arg0: &[u8]) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= gtk_surface1#{}.configure(states: {})\n", client_id, id, debug_array(arg0));
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id, arg0);
        }
        let endpoint = &client.endpoint;
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, Some(client));
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            0,
        ]);
        fmt.array(arg0);
        Ok(())
    }

    /// # Arguments
    ///
    /// - `states`:
    #[inline]
    pub fn send_configure(
        &self,
        states: &[u8],
    ) {
        let res = self.try_send_configure(
            states,
        );
        if let Err(e) = res {
            log_send("gtk_surface1.configure", &e);
        }
    }

    /// Since when the configure_edges message is available.
    pub const MSG__CONFIGURE_EDGES__SINCE: u32 = 2;

    /// # Arguments
    ///
    /// - `constraints`:
    #[inline]
    pub fn try_send_configure_edges(
        &self,
        constraints: &[u8],
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            constraints,
        );
        let core = self.core();
        let client_ref = core.client.borrow();
        let Some(client) = &*client_ref else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoClient));
        };
        let id = core.client_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, client_id: u64, id: u32, arg0: &[u8]) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= gtk_surface1#{}.configure_edges(constraints: {})\n", client_id, id, debug_array(arg0));
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id, arg0);
        }
        let endpoint = &client.endpoint;
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, Some(client));
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            1,
        ]);
        fmt.array(arg0);
        Ok(())
    }

    /// # Arguments
    ///
    /// - `constraints`:
    #[inline]
    pub fn send_configure_edges(
        &self,
        constraints: &[u8],
    ) {
        let res = self.try_send_configure_edges(
            constraints,
        );
        if let Err(e) = res {
            log_send("gtk_surface1.configure_edges", &e);
        }
    }

    /// Since when the request_focus message is available.
    pub const MSG__REQUEST_FOCUS__SINCE: u32 = 3;

    /// # Arguments
    ///
    /// - `startup_id`:
    #[inline]
    pub fn try_send_request_focus(
        &self,
        startup_id: Option<&str>,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            startup_id,
        );
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: Option<&str>) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_surface1#{}.request_focus(startup_id: {:?})\n", id, arg0);
                state.log(args);
            }
            log(&self.core.state, id, arg0);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            4,
        ]);
        if let Some(arg0) = arg0 {
            fmt.string(arg0);
        } else {
            fmt.words([0]);
        }
        Ok(())
    }

    /// # Arguments
    ///
    /// - `startup_id`:
    #[inline]
    pub fn send_request_focus(
        &self,
        startup_id: Option<&str>,
    ) {
        let res = self.try_send_request_focus(
            startup_id,
        );
        if let Err(e) = res {
            log_send("gtk_surface1.request_focus", &e);
        }
    }

    /// Since when the release message is available.
    pub const MSG__RELEASE__SINCE: u32 = 4;

    #[inline]
    pub fn try_send_release(
        &self,
    ) -> Result<(), ObjectError> {
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_surface1#{}.release()\n", id);
                state.log(args);
            }
            log(&self.core.state, id);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            5,
        ]);
        self.core.handle_server_destroy();
        Ok(())
    }

    #[inline]
    pub fn send_release(
        &self,
    ) {
        let res = self.try_send_release(
        );
        if let Err(e) = res {
            log_send("gtk_surface1.release", &e);
        }
    }

    /// Since when the titlebar_gesture message is available.
    pub const MSG__TITLEBAR_GESTURE__SINCE: u32 = 5;

    /// # Arguments
    ///
    /// - `serial`:
    /// - `seat`:
    /// - `gesture`:
    #[inline]
    pub fn try_send_titlebar_gesture(
        &self,
        serial: u32,
        seat: &Rc<WlSeat>,
        gesture: GtkSurface1Gesture,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
            arg1,
            arg2,
        ) = (
            serial,
            seat,
            gesture,
        );
        let arg1 = arg1.core();
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        let arg1_id = match arg1.server_obj_id.get() {
            None => return Err(ObjectError(ObjectErrorKind::ArgNoServerId("seat"))),
            Some(id) => id,
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: u32, arg1: u32, arg2: GtkSurface1Gesture) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_surface1#{}.titlebar_gesture(serial: {}, seat: wl_seat#{}, gesture: {:?})\n", id, arg0, arg1, arg2);
                state.log(args);
            }
            log(&self.core.state, id, arg0, arg1_id, arg2);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            6,
            arg0,
            arg1_id,
            arg2.0,
        ]);
        Ok(())
    }

    /// # Arguments
    ///
    /// - `serial`:
    /// - `seat`:
    /// - `gesture`:
    #[inline]
    pub fn send_titlebar_gesture(
        &self,
        serial: u32,
        seat: &Rc<WlSeat>,
        gesture: GtkSurface1Gesture,
    ) {
        let res = self.try_send_titlebar_gesture(
            serial,
            seat,
            gesture,
        );
        if let Err(e) = res {
            log_send("gtk_surface1.titlebar_gesture", &e);
        }
    }
}

/// A message handler for [`GtkSurface1`] proxies.
pub trait GtkSurface1Handler: Any {
    /// Event handler for wl_display.delete_id messages deleting the ID of this object.
    ///
    /// The default handler forwards the event to the client, if any.
    #[inline]
    fn delete_id(&mut self, slf: &Rc<GtkSurface1>) {
        slf.core.delete_id();
    }

    /// # Arguments
    ///
    /// - `application_id`:
    /// - `app_menu_path`:
    /// - `menubar_path`:
    /// - `window_object_path`:
    /// - `application_object_path`:
    /// - `unique_bus_name`:
    #[inline]
    fn handle_set_dbus_properties(
        &mut self,
        slf: &Rc<GtkSurface1>,
        application_id: Option<&str>,
        app_menu_path: Option<&str>,
        menubar_path: Option<&str>,
        window_object_path: Option<&str>,
        application_object_path: Option<&str>,
        unique_bus_name: Option<&str>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_set_dbus_properties(
            application_id,
            app_menu_path,
            menubar_path,
            window_object_path,
            application_object_path,
            unique_bus_name,
        );
        if let Err(e) = res {
            log_forward("gtk_surface1.set_dbus_properties", &e);
        }
    }

    #[inline]
    fn handle_set_modal(
        &mut self,
        slf: &Rc<GtkSurface1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_set_modal(
        );
        if let Err(e) = res {
            log_forward("gtk_surface1.set_modal", &e);
        }
    }

    #[inline]
    fn handle_unset_modal(
        &mut self,
        slf: &Rc<GtkSurface1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_unset_modal(
        );
        if let Err(e) = res {
            log_forward("gtk_surface1.unset_modal", &e);
        }
    }

    /// # Arguments
    ///
    /// - `time`:
    #[inline]
    fn handle_present(
        &mut self,
        slf: &Rc<GtkSurface1>,
        time: u32,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_present(
            time,
        );
        if let Err(e) = res {
            log_forward("gtk_surface1.present", &e);
        }
    }

    /// # Arguments
    ///
    /// - `states`:
    #[inline]
    fn handle_configure(
        &mut self,
        slf: &Rc<GtkSurface1>,
        states: &[u8],
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_configure(
            states,
        );
        if let Err(e) = res {
            log_forward("gtk_surface1.configure", &e);
        }
    }

    /// # Arguments
    ///
    /// - `constraints`:
    #[inline]
    fn handle_configure_edges(
        &mut self,
        slf: &Rc<GtkSurface1>,
        constraints: &[u8],
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_configure_edges(
            constraints,
        );
        if let Err(e) = res {
            log_forward("gtk_surface1.configure_edges", &e);
        }
    }

    /// # Arguments
    ///
    /// - `startup_id`:
    #[inline]
    fn handle_request_focus(
        &mut self,
        slf: &Rc<GtkSurface1>,
        startup_id: Option<&str>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_request_focus(
            startup_id,
        );
        if let Err(e) = res {
            log_forward("gtk_surface1.request_focus", &e);
        }
    }

    #[inline]
    fn handle_release(
        &mut self,
        slf: &Rc<GtkSurface1>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_release(
        );
        if let Err(e) = res {
            log_forward("gtk_surface1.release", &e);
        }
    }

    /// # Arguments
    ///
    /// - `serial`:
    /// - `seat`:
    /// - `gesture`:
    ///
    /// All borrowed proxies passed to this function are guaranteed to be
    /// immutable and non-null.
    #[inline]
    fn handle_titlebar_gesture(
        &mut self,
        slf: &Rc<GtkSurface1>,
        serial: u32,
        seat: &Rc<WlSeat>,
        gesture: GtkSurface1Gesture,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_titlebar_gesture(
            serial,
            seat,
            gesture,
        );
        if let Err(e) = res {
            log_forward("gtk_surface1.titlebar_gesture", &e);
        }
    }
}

impl ObjectPrivate for GtkSurface1 {
    fn new(state: &Rc<State>, version: u32) -> Rc<Self> {
        Rc::<Self>::new_cyclic(|slf| Self {
            core: ObjectCore::new(state, slf.clone(), ObjectInterface::GtkSurface1, version),
            handler: Default::default(),
        })
    }

    fn delete_id(self: Rc<Self>) -> Result<(), (ObjectError, Rc<dyn Object>)> {
        let Some(mut handler) = self.handler.try_borrow_mut() else {
            return Err((ObjectError(ObjectErrorKind::HandlerBorrowed), self));
        };
        if let Some(handler) = &mut *handler {
            handler.delete_id(&self);
        } else {
            self.core.delete_id();
        }
        Ok(())
    }

    fn handle_request(self: Rc<Self>, client: &Rc<Client>, msg: &[u32], fds: &mut VecDeque<Rc<OwnedFd>>) -> Result<(), ObjectError> {
        let Some(mut handler) = self.handler.try_borrow_mut() else {
            return Err(ObjectError(ObjectErrorKind::HandlerBorrowed));
        };
        let handler = &mut *handler;
        match msg[1] & 0xffff {
            0 => {
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_string::<NullableString>(msg, offset, "application_id")?;
                let arg1;
                (arg1, offset) = parse_string::<NullableString>(msg, offset, "app_menu_path")?;
                let arg2;
                (arg2, offset) = parse_string::<NullableString>(msg, offset, "menubar_path")?;
                let arg3;
                (arg3, offset) = parse_string::<NullableString>(msg, offset, "window_object_path")?;
                let arg4;
                (arg4, offset) = parse_string::<NullableString>(msg, offset, "application_object_path")?;
                let arg5;
                (arg5, offset) = parse_string::<NullableString>(msg, offset, "unique_bus_name")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: Option<&str>, arg1: Option<&str>, arg2: Option<&str>, arg3: Option<&str>, arg4: Option<&str>, arg5: Option<&str>) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_surface1#{}.set_dbus_properties(application_id: {:?}, app_menu_path: {:?}, menubar_path: {:?}, window_object_path: {:?}, application_object_path: {:?}, unique_bus_name: {:?})\n", client_id, id, arg0, arg1, arg2, arg3, arg4, arg5);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0, arg1, arg2, arg3, arg4, arg5);
                }
                if let Some(handler) = handler {
                    (**handler).handle_set_dbus_properties(&self, arg0, arg1, arg2, arg3, arg4, arg5);
                } else {
                    DefaultHandler.handle_set_dbus_properties(&self, arg0, arg1, arg2, arg3, arg4, arg5);
                }
            }
            1 => {
                if msg.len() != 2 {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 8)));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_surface1#{}.set_modal()\n", client_id, id);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0]);
                }
                if let Some(handler) = handler {
                    (**handler).handle_set_modal(&self);
                } else {
                    DefaultHandler.handle_set_modal(&self);
                }
            }
            2 => {
                if msg.len() != 2 {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 8)));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_surface1#{}.unset_modal()\n", client_id, id);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0]);
                }
                if let Some(handler) = handler {
                    (**handler).handle_unset_modal(&self);
                } else {
                    DefaultHandler.handle_unset_modal(&self);
                }
            }
            3 => {
                let [
                    arg0,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 12)));
                };
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_surface1#{}.present(time: {})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_present(&self, arg0);
                } else {
                    DefaultHandler.handle_present(&self, arg0);
                }
            }
            4 => {
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_string::<NullableString>(msg, offset, "startup_id")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: Option<&str>) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_surface1#{}.request_focus(startup_id: {:?})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_request_focus(&self, arg0);
                } else {
                    DefaultHandler.handle_request_focus(&self, arg0);
                }
            }
            5 => {
                if msg.len() != 2 {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 8)));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_surface1#{}.release()\n", client_id, id);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0]);
                }
                self.core.handle_client_destroy();
                if let Some(handler) = handler {
                    (**handler).handle_release(&self);
                } else {
                    DefaultHandler.handle_release(&self);
                }
            }
            6 => {
                let [
                    arg0,
                    arg1,
                    arg2,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 20)));
                };
                let arg2 = GtkSurface1Gesture(arg2);
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: u32, arg1: u32, arg2: GtkSurface1Gesture) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_surface1#{}.titlebar_gesture(serial: {}, seat: wl_seat#{}, gesture: {:?})\n", client_id, id, arg0, arg1, arg2);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0, arg1, arg2);
                }
                let arg1_id = arg1;
                let Some(arg1) = client.endpoint.lookup(arg1_id) else {
                    return Err(ObjectError(ObjectErrorKind::NoClientObject(client.endpoint.id, arg1_id)));
                };
                let Ok(arg1) = (arg1 as Rc<dyn Any>).downcast::<WlSeat>() else {
                    let o = client.endpoint.lookup(arg1_id).unwrap();
                    return Err(ObjectError(ObjectErrorKind::WrongObjectType("seat", o.core().interface, ObjectInterface::WlSeat)));
                };
                let arg1 = &arg1;
                if let Some(handler) = handler {
                    (**handler).handle_titlebar_gesture(&self, arg0, arg1, arg2);
                } else {
                    DefaultHandler.handle_titlebar_gesture(&self, arg0, arg1, arg2);
                }
            }
            n => {
                let _ = client;
                let _ = msg;
                let _ = fds;
                let _ = handler;
                return Err(ObjectError(ObjectErrorKind::UnknownMessageId(n)));
            }
        }
        Ok(())
    }

    fn handle_event(self: Rc<Self>, server: &Endpoint, msg: &[u32], fds: &mut VecDeque<Rc<OwnedFd>>) -> Result<(), ObjectError> {
        let Some(mut handler) = self.handler.try_borrow_mut() else {
            return Err(ObjectError(ObjectErrorKind::HandlerBorrowed));
        };
        let handler = &mut *handler;
        match msg[1] & 0xffff {
            0 => {
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_array(msg, offset, "states")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: &[u8]) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> gtk_surface1#{}.configure(states: {})\n", id, debug_array(arg0));
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_configure(&self, arg0);
                } else {
                    DefaultHandler.handle_configure(&self, arg0);
                }
            }
            1 => {
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_array(msg, offset, "constraints")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: &[u8]) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> gtk_surface1#{}.configure_edges(constraints: {})\n", id, debug_array(arg0));
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_configure_edges(&self, arg0);
                } else {
                    DefaultHandler.handle_configure_edges(&self, arg0);
                }
            }
            n => {
                let _ = server;
                let _ = msg;
                let _ = fds;
                let _ = handler;
                return Err(ObjectError(ObjectErrorKind::UnknownMessageId(n)));
            }
        }
        Ok(())
    }

    fn get_request_name(&self, id: u32) -> Option<&'static str> {
        let name = match id {
            0 => "set_dbus_properties",
            1 => "set_modal",
            2 => "unset_modal",
            3 => "present",
            4 => "request_focus",
            5 => "release",
            6 => "titlebar_gesture",
            _ => return None,
        };
        Some(name)
    }

    fn get_event_name(&self, id: u32) -> Option<&'static str> {
        let name = match id {
            0 => "configure",
            1 => "configure_edges",
            _ => return None,
        };
        Some(name)
    }

    fn create_zombie(&self) -> Rc<dyn Object> {
        let slf = Self::new(&self.core.state, self.core.version);
        slf.core.make_zombie();
        slf
    }
}

impl Object for GtkSurface1 {
    fn core(&self) -> &ObjectCore {
        &self.core
    }

    fn unset_handler(&self) {
        self.handler.set(None);
    }

    fn get_handler_any_ref(&self) -> Result<HandlerRef<'_, dyn Any>, HandlerAccessError> {
        let borrowed = self.handler.try_borrow().ok_or(HandlerAccessError::AlreadyBorrowed)?;
        if borrowed.is_none() {
            return Err(HandlerAccessError::NoHandler);
        }
        Ok(HandlerRef::map(borrowed, |handler| &**handler.as_ref().unwrap() as &dyn Any))
    }

    fn get_handler_any_mut(&self) -> Result<HandlerMut<'_, dyn Any>, HandlerAccessError> {
        let borrowed = self.handler.try_borrow_mut().ok_or(HandlerAccessError::AlreadyBorrowed)?;
        if borrowed.is_none() {
            return Err(HandlerAccessError::NoHandler);
        }
        Ok(HandlerMut::map(borrowed, |handler| &mut **handler.as_mut().unwrap() as &mut dyn Any))
    }
}

impl GtkSurface1 {
    /// Since when the state.tiled enum variant is available.
    pub const ENM__STATE_TILED__SINCE: u32 = 1;
    /// Since when the state.tiled_top enum variant is available.
    pub const ENM__STATE_TILED_TOP__SINCE: u32 = 2;
    /// Since when the state.tiled_right enum variant is available.
    pub const ENM__STATE_TILED_RIGHT__SINCE: u32 = 2;
    /// Since when the state.tiled_bottom enum variant is available.
    pub const ENM__STATE_TILED_BOTTOM__SINCE: u32 = 2;
    /// Since when the state.tiled_left enum variant is available.
    pub const ENM__STATE_TILED_LEFT__SINCE: u32 = 2;

    /// Since when the edge_constraint.resizable_top enum variant is available.
    pub const ENM__EDGE_CONSTRAINT_RESIZABLE_TOP__SINCE: u32 = 1;
    /// Since when the edge_constraint.resizable_right enum variant is available.
    pub const ENM__EDGE_CONSTRAINT_RESIZABLE_RIGHT__SINCE: u32 = 1;
    /// Since when the edge_constraint.resizable_bottom enum variant is available.
    pub const ENM__EDGE_CONSTRAINT_RESIZABLE_BOTTOM__SINCE: u32 = 1;
    /// Since when the edge_constraint.resizable_left enum variant is available.
    pub const ENM__EDGE_CONSTRAINT_RESIZABLE_LEFT__SINCE: u32 = 1;

    /// Since when the gesture.double_click enum variant is available.
    pub const ENM__GESTURE_DOUBLE_CLICK__SINCE: u32 = 1;
    /// Since when the gesture.right_click enum variant is available.
    pub const ENM__GESTURE_RIGHT_CLICK__SINCE: u32 = 1;
    /// Since when the gesture.middle_click enum variant is available.
    pub const ENM__GESTURE_MIDDLE_CLICK__SINCE: u32 = 1;

    /// Since when the error.invalid_gesture enum variant is available.
    pub const ENM__ERROR_INVALID_GESTURE__SINCE: u32 = 1;
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct GtkSurface1State(pub u32);

impl GtkSurface1State {
    pub const TILED: Self = Self(1);

    pub const TILED_TOP: Self = Self(2);

    pub const TILED_RIGHT: Self = Self(3);

    pub const TILED_BOTTOM: Self = Self(4);

    pub const TILED_LEFT: Self = Self(5);
}

impl Debug for GtkSurface1State {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::TILED => "TILED",
            Self::TILED_TOP => "TILED_TOP",
            Self::TILED_RIGHT => "TILED_RIGHT",
            Self::TILED_BOTTOM => "TILED_BOTTOM",
            Self::TILED_LEFT => "TILED_LEFT",
            _ => return Debug::fmt(&self.0, f),
        };
        f.write_str(name)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct GtkSurface1EdgeConstraint(pub u32);

impl GtkSurface1EdgeConstraint {
    pub const RESIZABLE_TOP: Self = Self(1);

    pub const RESIZABLE_RIGHT: Self = Self(2);

    pub const RESIZABLE_BOTTOM: Self = Self(3);

    pub const RESIZABLE_LEFT: Self = Self(4);
}

impl Debug for GtkSurface1EdgeConstraint {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::RESIZABLE_TOP => "RESIZABLE_TOP",
            Self::RESIZABLE_RIGHT => "RESIZABLE_RIGHT",
            Self::RESIZABLE_BOTTOM => "RESIZABLE_BOTTOM",
            Self::RESIZABLE_LEFT => "RESIZABLE_LEFT",
            _ => return Debug::fmt(&self.0, f),
        };
        f.write_str(name)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct GtkSurface1Gesture(pub u32);

impl GtkSurface1Gesture {
    pub const DOUBLE_CLICK: Self = Self(1);

    pub const RIGHT_CLICK: Self = Self(2);

    pub const MIDDLE_CLICK: Self = Self(3);
}

impl Debug for GtkSurface1Gesture {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::DOUBLE_CLICK => "DOUBLE_CLICK",
            Self::RIGHT_CLICK => "RIGHT_CLICK",
            Self::MIDDLE_CLICK => "MIDDLE_CLICK",
            _ => return Debug::fmt(&self.0, f),
        };
        f.write_str(name)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct GtkSurface1Error(pub u32);

impl GtkSurface1Error {
    pub const INVALID_GESTURE: Self = Self(0);
}

impl Debug for GtkSurface1Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::INVALID_GESTURE => "INVALID_GESTURE",
            _ => return Debug::fmt(&self.0, f),
        };
        f.write_str(name)
    }
}
