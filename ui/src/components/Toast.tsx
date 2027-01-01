import { AnimatePresence, motion } from "framer-motion";

export function Toast({ message, onDone }: { message: string | null; onDone: () => void }) {
  return (
    <AnimatePresence onExitComplete={onDone}>
      {message && (
        <motion.div
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 10 }}
          transition={{ duration: 0.2, ease: [0.2, 0.8, 0.2, 1] }}
          role="status"
          className="absolute bottom-[150px] left-1/2 max-w-[520px] -translate-x-1/2 rounded-xl border border-[color:var(--border)] bg-[#0d0f14]/95 px-4 py-2.5 text-[13px] text-[color:var(--text)] shadow-[0_18px_40px_rgba(0,0,0,0.5)]"
        >
          {message}
        </motion.div>
      )}
    </AnimatePresence>
  );
}
