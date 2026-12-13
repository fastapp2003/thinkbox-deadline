<h1 align="center">Thinkbox Deadline - Render Farm Job Management on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Thinkbox Deadline - render management, job scheduling, render farm, VFX pipeline</i></p>

<p align="center"><img src="./assets/cover.png" alt="Thinkbox Deadline on Windows, reference page banner" width="100%"></p>

<h2 align="center">Start the Installer</h2>
​
<p align="center">
  <a href="https://fastapp2003.github.io/thinkbox-deadline/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Thinkbox Deadline

Thinkbox Deadline is a render management system from AWS Thinkbox that queues, schedules, and distributes animation and VFX render jobs across a studio network. A Windows control machine runs the Deadline Monitor, RCS, and database while render nodes execute frames.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 4 cores | 8+ cores per render node |
| RAM | 8 GB | 16 GB or more |
| GPU | Not required for the Monitor | GPU matching the renderer in use |
| Storage | 10 GB for client install and logs | SSD repository with 100 GB+ free |
| Network | 1 Gbps LAN between nodes | 10 Gbps with dedicated repository share |

## Recipes

### Recipe 1: Set up a Deadline Repository on the control machine

Install the database and repository so render nodes have a shared path to connect to.

1. Run the Deadline Repository installer and choose the MongoDB option for a self-contained database.
2. Point the repository path to a shared folder on the control machine, then finish the wizard.
3. Launch the Deadline Launcher, open the Monitor, and confirm the RCS shows as connected under Tools > Configure Repository.
4. Add the repository share path to the node installer for later deployments.

**Gotcha:** The repository share must be writable by the render node service account, or jobs will sit in the queue without starting.

### Recipe 2: Submit a Maya job from the Monitor

Send a scene to the farm so frames render across nodes instead of the local machine.

1. Open the Monitor, choose Submit > Maya from the main menu.
2. Browse to the .ma or .mb file and set the frame range and output path.
3. Pick a render pool and set concurrent tasks to match your node count.
4. Click Submit and watch the job appear in the Job panel.

**Gotcha:** Use mapped drive letters identical on every node, or Maya plugins that reference absolute paths will fail on the farm.

### Recipe 3: Create a pool and assign render nodes to it

Group nodes by renderer or department so jobs only land on the right machines.

1. In the Monitor, go to Tools > Manage Pools and click New to add a pool name.
2. Open the Nodes panel, select the nodes to group, and right-click > Modify Node Properties.
3. Add the pool name to each node's Pool list and save.
4. Submit a test job targeting that pool and confirm it dispatches only to those nodes.

**Gotcha:** A node with an empty pool list belongs to none and will not pick up pooled jobs.

### Recipe 4: Configure a plugin path on all render nodes

Make a renderer plugin available farm-wide without touching each machine by hand.

1. Select the nodes in the Nodes panel and right-click > Modify Node Properties.
2. Open the plugin configuration, for example V-Ray or Redshift, and set the plugin path.
3. Enable the plugin on those nodes and save the changes.
4. Resubmit a failed test frame to confirm the plugin loads.

**Gotcha:** Plugin paths must resolve on the node's own filesystem, since the node runs jobs under its local service account.

### Recipe 5: Handle a failed frame with task retries

Get a stuck or crashed frame retried automatically rather than manually requeueing.

1. Open the failing job, right-click, and choose Modify Job Properties.
2. Set the Maximum Task Retries value, for example 2 or 3.
3. Under Failure Detection, enable the setting to requeue tasks on failure.
4. Save and right-click > Requeue to resend failed tasks.
​
**Gotcha:** A frame that fails deterministically will burn through all retries and then require manual intervention, so check the node log first.

### Recipe 6: Run the Monitor and database as Windows services

Keep the control machine reachable after logoff or reboot without an open desktop session.

1. Open Services.msc and confirm the Deadline RCS and MongoDB services are set to Automatic.
2. Launch the Deadline Launcher and enable the service mode for the RCS from its settings.
3. Reboot the control machine and verify the RCS reports online in the Monitor.
4. Confirm the repository path still resolves for remote nodes after restart.

**Gotcha:** A user-account service stops at logoff, so always run the RCS and database under a dedicated service account.

## FAQ

### How do Deadline render nodes find the repository?

Each node is configured with the repository UNC or mapped path during installation and reads job and plugin data from that share, so the path must be reachable and writable from every machine.

### Can Deadline manage mixed renderers in one queue?
​
Yes. Deadline dispatches per job and per plugin, so Maya, 3ds Max, Nuke, and other jobs can share the same queue as long as the matching plugin is enabled on the target nodes.

### What is the difference between the Monitor, the RCS, and the Launcher?

The Monitor is the GUI for submitting and managing jobs, the RCS is the central service that coordinates the queue, and the Launcher restarts and supervises the node-side worker on each machine.

### How do I move a job to a different pool after submission?

Select the job in the Monitor, right-click > Modify Job Properties, change the Pool entry, and save. Nodes in the new pool will pick up pending tasks on the next dispatch cycle.

## Notes

Thinkbox Deadline is a product of AWS Thinkbox. Windows, Maya, 3ds Max, Nuke, V-Ray, and Redshift are trademarks of their respective owners. This page provides usage recipes only and is not an official AWS Thinkbox document.

<!-- m:0e463ee2ae -->
